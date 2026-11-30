//! Global keys, through the desktop's XDG portal GlobalShortcuts (ADR 0036: an ON AIR's key). The
//! user chooses the key in the desktop's own dialog or settings; the portal says when it is pressed
//! (`Activated`) and let go (`Deactivated`), wherever the focus is, and what key it is (its
//! `trigger_description`). On a thread of its own: the portal's calls wait on its answers.
//!
//! A session holds the keys Patchcord asks for; when the ones wanted change (an ON AIR made or
//! taken away), it is closed and another made with them, the desktop keeping each key by its id
//! (`talk-1`), so an ON AIR made again finds its key.

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::Arc;

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

const DESKTOP: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const IFACE: &str = "org.freedesktop.portal.GlobalShortcuts";
/// Patchcord's app id, as its desktop file's: the desktop keeps its keys by it
const APP_ID: &str = "io.github.bewzaalex.patchcord";

/// What Patchcord asks.
pub enum Ask {
    /// these keys wanted (id, description): a session with them
    Keys(Vec<(String, String)>),
    /// the desktop's own place to choose them
    Choose,
}

/// What the portal says.
#[derive(Debug, PartialEq)]
pub enum Said {
    Pressed(String),
    Released(String),
    /// each key's id and what the desktop calls its key (empty: none chosen)
    Keys(Vec<(String, String)>),
    /// no portal for it, or it failed: why
    Failed(String),
    /// the portal can't open the desktop's place to choose keys (its version 1: no
    /// ConfigureShortcuts): the desktop's settings are to be opened instead
    NoChooser,
}

/// The keys' thread: asked through `ask`, its answers in `said` (`wake` called with each).
pub struct Shortcuts {
    ask: mpsc::Sender<Ask>,
    pub said: mpsc::Receiver<Said>,
}

impl Shortcuts {
    pub fn start(wake: Arc<dyn Fn() + Send + Sync>) -> Shortcuts {
        let (ask, asks) = mpsc::channel();
        let (tell, said) = mpsc::channel();
        let _ = std::thread::Builder::new().name("patchcord-keys".into()).spawn(move || {
            let tell = Tell { tx: tell, wake };
            if let Err(e) = run(&asks, &tell) {
                tell.send(Said::Failed(e.to_string()));
            }
        });
        Shortcuts { ask, said }
    }

    pub fn ask(&self, a: Ask) {
        let _ = self.ask.send(a);
    }
}

#[derive(Clone)]
struct Tell {
    tx: mpsc::Sender<Said>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl Tell {
    fn send(&self, s: Said) {
        if self.tx.send(s).is_ok() {
            (self.wake)();
        }
    }
}

/// A key's id for the `n`th ON AIR.
pub fn talk_id(n: u32) -> String {
    format!("talk-{n}")
}

/// The ON AIR a key's id is for.
pub fn talk_of(id: &str) -> Option<u32> {
    id.strip_prefix("talk-")?.parse().ok()
}

/// A portal request's answer: listened for before asking (its path made from our name and a token
/// of ours), as the file dialog's (`portal.rs`).
fn request(conn: &Connection, token: &str, call: impl FnOnce() -> zbus::Result<OwnedObjectPath>) -> zbus::Result<(u32, HashMap<String, OwnedValue>)> {
    let sender = conn.unique_name().map(|n| n.trim_start_matches(':').replace('.', "_")).unwrap_or_default();
    let path = format!("{PATH}/request/{sender}/{token}");
    let req = Proxy::new(conn, DESKTOP, path.as_str(), "org.freedesktop.portal.Request")?;
    let mut answers = req.receive_signal("Response")?;
    let made = call()?;
    let msg = if made.as_str() == path {
        answers.next()
    } else {
        let req = Proxy::new(conn, DESKTOP, made.as_str(), "org.freedesktop.portal.Request")?;
        req.receive_signal("Response")?.next()
    };
    let Some(msg) = msg else { return Err(zbus::Error::Failure("the portal didn't answer".into())) };
    msg.body().deserialize()
}

/// Each key's id and its trigger, from a portal's list of shortcuts.
fn keys_of(v: Option<&OwnedValue>) -> Vec<(String, String)> {
    let Some(v) = v.and_then(|v| v.try_clone().ok()) else { return Vec::new() };
    let Ok(list) = Vec::<(String, HashMap<String, OwnedValue>)>::try_from(v) else { return Vec::new() };
    list.into_iter()
        .map(|(id, d)| {
            let t = d.get("trigger_description").and_then(|v| String::try_from(v.try_clone().ok()?).ok()).unwrap_or_default();
            (id, t)
        })
        .collect()
}

fn run(asks: &mpsc::Receiver<Ask>, tell: &Tell) -> zbus::Result<()> {
    let conn = Connection::session()?;
    // (an app outside a sandbox says who it is first, so the desktop keeps its keys by its id;
    // an older portal hasn't this: it is let be)
    if let Ok(reg) = Proxy::new(&conn, DESKTOP, PATH, "org.freedesktop.host.portal.Registry") {
        let _: zbus::Result<()> = reg.call("Register", &(APP_ID, HashMap::<&str, Value>::new()));
    }
    let gs = Proxy::new(&conn, DESKTOP, PATH, IFACE)?;
    // presses and lets go, wherever the focus is, and keys changed in the desktop's settings: all
    // three from one queue, in the order the desktop sent them (on a queue each, a quick press's
    // let-go could come before its press, and the key seemed not to work)
    let rule = zbus::MatchRule::builder().msg_type(zbus::message::Type::Signal).sender(DESKTOP)?.interface(IFACE)?.build();
    let it = zbus::blocking::MessageIterator::for_match_rule(rule, &conn, None)?;
    let heard = tell.clone();
    let _ = std::thread::Builder::new().name("patchcord-keys-in".into()).spawn(move || {
        for msg in it {
            let Ok(msg) = msg else { continue };
            let member = msg.header().member().map(|m| m.to_string()).unwrap_or_default();
            match member.as_str() {
                "Activated" | "Deactivated" => {
                    if let Ok((_, id, _, _)) = msg.body().deserialize::<(OwnedObjectPath, String, u64, HashMap<String, OwnedValue>)>() {
                        heard.send(if member == "Activated" { Said::Pressed(id) } else { Said::Released(id) });
                    }
                }
                "ShortcutsChanged" => {
                    if let Ok((_, list)) = msg.body().deserialize::<(OwnedObjectPath, Vec<(String, HashMap<String, OwnedValue>)>)>() {
                        let keys = list.into_iter().map(|(id, d)| (id, d.get("trigger_description").and_then(|v| String::try_from(v.try_clone().ok()?).ok()).unwrap_or_default())).collect();
                        heard.send(Said::Keys(keys));
                    }
                }
                _ => {}
            }
        }
    });
    let mut session: Option<OwnedObjectPath> = None;
    let mut count = 0u32;
    let mut token = || {
        count += 1;
        format!("patchcord_keys_{}_{count}", std::process::id())
    };
    for a in asks.iter() {
        match a {
            Ask::Keys(want) => {
                // the session there was goes, and one with the keys wanted now is made
                if let Some(old) = session.take()
                    && let Ok(s) = Proxy::new(&conn, DESKTOP, old.as_str(), "org.freedesktop.portal.Session")
                {
                    let _: zbus::Result<()> = s.call("Close", &());
                }
                if want.is_empty() {
                    continue;
                }
                let (t, st) = (token(), token());
                let (code, res) = request(&conn, &t, || {
                    let mut o: HashMap<&str, Value> = HashMap::new();
                    o.insert("handle_token", Value::from(t.as_str()));
                    o.insert("session_handle_token", Value::from(st.as_str()));
                    gs.call("CreateSession", &(o,))
                })?;
                let handle = res.get("session_handle").and_then(|v| String::try_from(v.try_clone().ok()?).ok());
                let Some(handle) = handle.filter(|_| code == 0) else {
                    tell.send(Said::Failed("the desktop gave no session for global keys".into()));
                    continue;
                };
                let handle = OwnedObjectPath::try_from(handle).map_err(zbus::Error::from)?;
                session = Some(handle.clone());
                let list: Vec<(String, HashMap<&str, Value>)> = want.iter().map(|(id, what)| (id.clone(), HashMap::from([("description", Value::from(what.as_str()))]))).collect();
                let t = token();
                let (code, res) = request(&conn, &t, || {
                    let mut o: HashMap<&str, Value> = HashMap::new();
                    o.insert("handle_token", Value::from(t.as_str()));
                    gs.call("BindShortcuts", &(&handle, list, "", o))
                })?;
                if code == 0 {
                    tell.send(Said::Keys(keys_of(res.get("shortcuts"))));
                } else {
                    tell.send(Said::Failed("the desktop didn't take the keys".into()));
                }
            }
            Ask::Choose => {
                // the desktop's own place for them (version 2 of the portal: KDE's here is 1, and
                // its dialog comes only when a key is first asked for), else its settings
                let version: u32 = gs.get_property("version").unwrap_or(1);
                let done = version >= 2
                    && session.as_ref().is_some_and(|handle| {
                        let r: zbus::Result<()> = gs.call("ConfigureShortcuts", &(handle, "", HashMap::<&str, Value>::new()));
                        r.is_ok()
                    });
                if !done {
                    tell.send(Said::NoChooser);
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keys_id_is_its_on_airs_number() {
        assert_eq!(talk_id(2), "talk-2");
        assert_eq!(talk_of("talk-2"), Some(2));
        assert_eq!(talk_of("other"), None);
    }
}
