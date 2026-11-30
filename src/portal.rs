//! The desktop's own file dialog, through the XDG Desktop Portal (issue #17, ADR 0027): KDE's on
//! KDE, GNOME's on GNOME, and in the Flatpak too, where the chosen file is writable through the
//! document portal. The call waits for the user's answer: make it on a thread of its own.

use std::collections::HashMap;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

/// The portal's bus name and object (the file dialog's, the global keys', `shortcuts.rs`).
pub(crate) const DESKTOP: &str = "org.freedesktop.portal.Desktop";
pub(crate) const PATH: &str = "/org/freedesktop/portal/desktop";

/// What the dialog answered.
#[derive(Debug, PartialEq)]
pub enum Saved {
    /// a file chosen: write it there
    Chosen(PathBuf),
    /// the user closed it
    Cancelled,
    /// no portal, or it failed: why
    Failed(String),
}

/// Asks where to save a file, in the desktop's dialog: `name` the file's name to start from, in
/// `folder`. `parent`: the window it belongs to, as the portal spells it (`x11:<id>`), or "".
pub fn save_file(parent: &str, title: &str, name: &str, folder: &Path) -> Saved {
    match ask(parent, title, name, folder) {
        Ok(s) => s,
        Err(e) => Saved::Failed(e.to_string()),
    }
}

fn ask(parent: &str, title: &str, name: &str, folder: &Path) -> zbus::Result<Saved> {
    let conn = Connection::session()?;
    let token = format!("patchcord{}", std::process::id());
    let chooser = Proxy::new(&conn, DESKTOP, PATH, "org.freedesktop.portal.FileChooser")?;
    // (the folder as bytes, NUL-ended: a path need not be UTF-8)
    let mut dir = folder.as_os_str().as_encoded_bytes().to_vec();
    dir.push(0);
    let mut options: HashMap<&str, Value> = HashMap::new();
    options.insert("handle_token", Value::from(token.as_str()));
    options.insert("current_name", Value::from(name));
    options.insert("current_folder", Value::from(dir));
    options.insert("modal", Value::from(true));
    options.insert("filters", Value::from(vec![("Text files", vec![(0u32, "*.txt")])]));
    let (code, results) = request(&conn, &token, || chooser.call("SaveFile", &(parent, title, options)))?;
    Ok(match code {
        0 => {
            let uri = results.get("uris").and_then(|v| Vec::<String>::try_from(v.try_clone().ok()?).ok()).and_then(|u| u.into_iter().next());
            match uri.as_deref().and_then(path_of_uri) {
                Some(p) => Saved::Chosen(p),
                None => Saved::Failed(format!("no file in the answer: {uri:?}")),
            }
        }
        1 => Saved::Cancelled,
        _ => Saved::Failed("the dialog failed".into()),
    })
}

/// A portal request's answer (its code, its results). The answer comes as a signal on a request
/// object whose path the portal makes from our name and a token of ours: it is listened on before
/// asking (`call`), so the answer can't come first.
pub(crate) fn request(conn: &Connection, token: &str, call: impl FnOnce() -> zbus::Result<OwnedObjectPath>) -> zbus::Result<(u32, HashMap<String, OwnedValue>)> {
    let sender = conn.unique_name().map(|n| n.trim_start_matches(':').replace('.', "_")).unwrap_or_default();
    let path = format!("{PATH}/request/{sender}/{token}");
    let req = Proxy::new(conn, DESKTOP, path.as_str(), "org.freedesktop.portal.Request")?;
    let mut answers = req.receive_signal("Response")?;
    let made = call()?;
    // (an old portal makes its own path: listen there instead)
    let msg = if made.as_str() == path {
        answers.next()
    } else {
        let req = Proxy::new(conn, DESKTOP, made.as_str(), "org.freedesktop.portal.Request")?;
        req.receive_signal("Response")?.next()
    };
    let Some(msg) = msg else { return Err(zbus::Error::Failure("the portal didn't answer".into())) };
    msg.body().deserialize()
}

/// A `file://` URI as a path: percent-escapes undone (a space, a letter of any language).
pub fn path_of_uri(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    // (a host before the path: none, or localhost)
    let rest = &rest[rest.find('/')?..];
    let b = rest.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    // (a path is any bytes)
    Some(PathBuf::from(std::ffi::OsString::from_vec(out)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_uri_is_a_path() {
        assert_eq!(path_of_uri("file:///home/a/patchcord-report.txt"), Some(PathBuf::from("/home/a/patchcord-report.txt")));
        assert_eq!(path_of_uri("file:///home/a/My%20Reports/%D0%B7%D0%B2%D1%96%D1%82.txt"), Some(PathBuf::from("/home/a/My Reports/звіт.txt")));
        assert_eq!(path_of_uri("file://localhost/tmp/x.txt"), Some(PathBuf::from("/tmp/x.txt")));
        assert_eq!(path_of_uri("https://example.org/x"), None);
        assert_eq!(path_of_uri("file:///bad%2"), None);
    }
}
