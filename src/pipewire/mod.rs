//! PipeWire, on a thread of its own: every object it lists, kept in `pw-dump`'s form and sent
//! on whole each time it changes, so the model (`crate::model::Objects`) sees what PipeWire
//! has, as it has it (UI-ENGINE-SHOWN-05); what PipeWire changes without telling read again
//! once the graph is still (INTEGRATION-PIPEWIRE-READ-02); connected again when the connection
//! is lost (INTEGRATION-PIPEWIRE-LOST-01); and what the user asks of it done there: a link made
//! or taken away (BEHAVIOR-ENGINE-LINK-03, 04, BEHAVIOR-ENGINE-UNLINK-01); a device's profile or
//! route, or the default, set as Devices asks, and nothing else (BEHAVIOR-ENGINE-DEVICES-02..04,
//! INTEGRATION-PIPEWIRE-WRITE-01).

mod bind;
pub mod events;
mod params;
mod pod;
pub mod profiler;
mod spelling;

use pipewire as pw;
use pw::proxy::ProxyT;
use pw::spa::param::ParamType;
use pw::spa::utils::dict::DictRef;
use pw::types::ObjectType;
use serde_json::{Map, Value, json};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::Instant;

/// A link asked to be taken away: the request, and the number of the message that asked it,
/// which a refusal comes back with.
struct Unlinking {
    request: u64,
    seq: i32,
}

/// What the PipeWire thread tells the rest of Patchcord.
#[derive(Debug)]
pub enum Update {
    /// An object, whole, as it is now: new, or changed.
    Put(Value),
    /// An object PipeWire no longer lists.
    Remove(u32),
    /// PipeWire can't be reached, or went away; said once, until it is connected again.
    Gone(String),
    /// The id PipeWire gave Patchcord's own connection as its client's, as it connected: what
    /// that client makes is Patchcord's own (MODEL-GRAPH-ORIGIN-01).
    Own(u32),
    /// Everything PipeWire lists read whole, each object's info with it: at the first
    /// connection (BEHAVIOR-ENGINE-NAV-04), and again after `Gone`, objects it no longer lists
    /// removed (INTEGRATION-PIPEWIRE-LOST-01).
    Connected,
    /// Something PipeWire reported, for Under the hood's EVENTS.
    Event(events::Event),
    /// The profiler's latest cycles, a driver each (UI-ENGINE-UTH-04).
    Profile(Vec<profiler::Point>),
    /// What became of a request: the new link's id when one was made; PipeWire's reason when
    /// it wasn't done.
    Done {
        request: u64,
        result: Result<Option<u32>, String>,
    },
    /// A device's param read back not as asked: what it has now, by its description, «none»
    /// where it has none; said as such, not as a refusal (BEHAVIOR-ENGINE-DEVICES-02, 03,
    /// UI-MESSAGES-TEXT-18, 19).
    Has { request: u64, now: String },
}

/// What Patchcord asks PipeWire to do, each with a number its answer comes back with.
#[derive(Debug)]
pub enum Command {
    /// A link from an output port to an input port. It lingers: it stays when Patchcord closes,
    /// as anything that can live without Patchcord does (P-4).
    /// Only between the ports of these `object.serial`s, where given: PipeWire's link factory
    /// takes a port by id, never by serial, so a port whose id is another's by now is refused
    /// here (BEHAVIOR-ENGINE-UNDO-02, P-5).
    Link {
        request: u64,
        output_port: u32,
        input_port: u32,
        output_serial: Option<u64>,
        input_serial: Option<u64>,
    },
    /// A link taken away: the one with this id and this `object.serial`, as the user saw it.
    /// PipeWire gives a freed id to the next object, never a serial again (1.6.9 map.h,
    /// global.c `pw_global_get_serial`); without the serial, the id alone (P-5).
    Unlink {
        request: u64,
        link: u32,
        serial: Option<u64>,
    },
    /// The profiler listened to, or not (UI-ENGINE-UTH-04).
    Profiler(bool),
    /// A device given a profile, by its index, for WirePlumber to keep
    /// (BEHAVIOR-ENGINE-DEVICES-02).
    Profile {
        request: u64,
        device: u32,
        index: u32,
    },
    /// A device's node, at its place on the device (`card.profile.device`), given a route, by
    /// its index, for WirePlumber to keep (BEHAVIOR-ENGINE-DEVICES-03).
    Route {
        request: u64,
        device: u32,
        index: u32,
        place: u32,
    },
    /// A node made the default output (`sink`) or input, by its `node.name`
    /// (BEHAVIOR-ENGINE-DEVICES-04).
    Default {
        request: u64,
        sink: bool,
        node_name: String,
    },
}

/// Starts the thread. Each update is sent on `updates`, then `wake` is called so the window
/// looks at them; several close together may be looked at once (UI-ENGINE-SHOWN-07).
/// The commands go on the returned sender.
pub fn start(
    updates: Sender<Update>,
    wake: impl Fn() + Send + 'static,
) -> pw::channel::Sender<Command> {
    let (commands, receiver) = pw::channel::channel::<Command>();
    std::thread::Builder::new()
        .name("pipewire".into())
        .spawn(move || {
            pw::init();
            let tell = Tell {
                updates,
                wake: Rc::new(wake),
            };
            let connection = Connection::default();
            let mut commands = Some(receiver);
            connected_again(
                || {
                    let (back, lost) =
                        run(&tell, commands.take().expect("the commands"), &connection);
                    commands = Some(back);
                    // said once, until connected again; then tried again and again
                    if !connection.told_lost.replace(true) {
                        tell.send(Update::Gone(lost));
                    }
                    std::ops::ControlFlow::Continue(())
                },
                std::thread::sleep,
            );
        })
        .expect("a thread for PipeWire");
    commands
}

/// What a command writes to PipeWire, worked out before anything is asked: the one place that
/// says which object, param or metadata key Patchcord changes (INTEGRATION-PIPEWIRE-WRITE-01).
#[derive(Debug, PartialEq)]
enum Written {
    /// A link made by the link factory, between these ports, of these serials.
    Link {
        request: u64,
        ends: [(u32, Option<u64>); 2],
    },
    /// A link destroyed, the one of this serial.
    Unlink {
        request: u64,
        link: u32,
        serial: Option<u64>,
    },
    /// Nothing written: the profiler listened to, or not.
    Listening(bool),
    /// A device's param set; what is to be read back once PipeWire has it.
    Param {
        request: u64,
        device: u32,
        id: ParamType,
        pod: Option<Vec<u8>>,
        wanted: Wanted,
    },
    /// A key of a metadata set, of a type, to a value.
    Metadata {
        request: u64,
        metadata: &'static str,
        key: &'static str,
        kind: &'static str,
        value: String,
    },
}

fn written(command: Command) -> Written {
    match command {
        Command::Link {
            request,
            output_port,
            input_port,
            output_serial,
            input_serial,
        } => Written::Link {
            request,
            ends: [(output_port, output_serial), (input_port, input_serial)],
        },
        Command::Unlink {
            request,
            link,
            serial,
        } => Written::Unlink {
            request,
            link,
            serial,
        },
        Command::Profiler(on) => Written::Listening(on),
        Command::Profile {
            request,
            device,
            index,
        } => Written::Param {
            request,
            device,
            id: ParamType::Profile,
            pod: profile_pod(index),
            wanted: Wanted::Profile(index),
        },
        Command::Route {
            request,
            device,
            index,
            place,
        } => Written::Param {
            request,
            device,
            id: ParamType::Route,
            pod: route_pod(index, place),
            wanted: Wanted::Route { index, place },
        },
        // the default output or input: its `node.name` in the `default` metadata's configured
        // entry, which WirePlumber follows and keeps
        Command::Default {
            request,
            sink,
            node_name,
        } => Written::Metadata {
            request,
            metadata: "default",
            key: if sink {
                "default.configured.audio.sink"
            } else {
                "default.configured.audio.source"
            },
            kind: "Spa:String:JSON",
            value: json!({ "name": node_name }).to_string(),
        },
    }
}

/// Connected, again and again: each time the connection is lost, the next try after
/// `reconnect-time` (INTEGRATION-PIPEWIRE-LOST-01). `connect` runs a connection until it is
/// lost; Patchcord's always goes on.
fn connected_again(
    mut connect: impl FnMut() -> std::ops::ControlFlow<()>,
    mut wait: impl FnMut(std::time::Duration),
) {
    while connect().is_continue() {
        wait(crate::tokens::RECONNECT_TIME);
    }
}

/// What outlives one connection to PipeWire: the objects the window has from the last, whether
/// it was told the connection is lost, and whether it wants the profiler.
/// The types of the objects the graph is made of: a change in them is a change of the graph
/// (INTEGRATION-PIPEWIRE-READ-02).
/// What Patchcord's connection says of it: a manager, as PipeWire names the category; in a
/// Flatpak WirePlumber gives all permissions only so (INTEGRATION-PIPEWIRE-WRITE-02).
const CONNECTION: [(&str, &str); 1] = [("media.category", "Manager")];

const NODE_TYPE: &str = "PipeWire:Interface:Node";
const LINK_TYPE: &str = "PipeWire:Interface:Link";
const GRAPH_TYPES: [&str; 3] = [NODE_TYPE, "PipeWire:Interface:Port", LINK_TYPE];

#[derive(Default)]
struct Connection {
    known: RefCell<HashSet<u32>>,
    /// Whether the window has been told the connection is lost.
    told_lost: Cell<bool>,
    profiler_wanted: Cell<bool>,
}

#[derive(Clone)]
struct Tell {
    updates: Sender<Update>,
    wake: Rc<dyn Fn()>,
}

impl Tell {
    fn send(&self, update: Update) {
        if self.updates.send(update).is_ok() {
            (self.wake)();
        }
    }
}

/// Every object as it is now, in `pw-dump`'s form, and what is still being asked for.
#[derive(Default)]
struct Store {
    objects: HashMap<u32, Value>,
    /// The core's info, which comes on the core, not with its object in the registry.
    core_info: Option<Value>,
    params: params::Params,
    /// Objects whose coming is over: a change of them now is an event. An object with an info
    /// comes with its first info; a metadata with its entries up to a sync after it is bound.
    settled: HashSet<u32>,
    /// Metadata still coming: the sync that ends it.
    quiet: HashMap<u32, i32>,
    /// Parameters that have come once: a later list of one is a change.
    filled: HashSet<(u32, u32)>,
}

impl Store {
    /// Changes an object's info, then sends the whole object on.
    fn change(&mut self, id: u32, tell: &Tell, edit: impl FnOnce(&mut Map<String, Value>)) {
        self.edit(id, tell, |object| {
            if !object["info"].is_object() {
                object["info"] = json!({});
            }
            edit(object["info"].as_object_mut().expect("info is an object"));
        });
    }

    /// Changes an object, then sends it on whole; once it has come, what changed as an event.
    fn edit(&mut self, id: u32, tell: &Tell, edit: impl FnOnce(&mut Value)) {
        let Some(object) = self.objects.get_mut(&id) else {
            return;
        };
        let before = object.clone();
        edit(object);
        tell.send(Update::Put(object.clone()));
        if self.quiet.contains_key(&id) {
            return;
        }
        if !self.settled.insert(id)
            && let Some(event) = events::changed(&before, object, None)
        {
            tell.send(Update::Event(event));
        }
    }

    /// Parameters that came whole after a sync, set on their objects; those that had come
    /// before are changes, said as events.
    fn params_done(&mut self, sync: i32, tell: &Tell) {
        let complete = self.params.done(sync);
        let mut by_object: HashMap<u32, Vec<(u32, Vec<Value>)>> = HashMap::new();
        for (object, id, values) in complete {
            by_object.entry(object).or_default().push((id, values));
        }
        for (object, lists) in by_object {
            let Some(o) = self.objects.get_mut(&object) else {
                continue;
            };
            let before = o.clone();
            let mut again = BTreeSet::new();
            for (id, values) in lists {
                if !self.filled.insert((object, id)) {
                    again.insert(pod::param_name(id));
                }
                o["info"]["params"][pod::param_name(id)] = Value::Array(values);
            }
            tell.send(Update::Put(o.clone()));
            if !again.is_empty()
                && let Some(event) = events::changed(&before, o, Some(&again))
            {
                tell.send(Update::Event(event));
            }
        }
        // metadata whose first entries are all in
        let settled: Vec<u32> = self
            .quiet
            .iter()
            .filter(|(_, s)| **s == sync)
            .map(|(o, _)| *o)
            .collect();
        for o in settled {
            self.quiet.remove(&o);
            self.settled.insert(o);
        }
    }

    fn forget(&mut self, id: u32) {
        self.objects.remove(&id);
        self.params.forget(id);
        self.settled.remove(&id);
        self.quiet.remove(&id);
        self.filled.retain(|(o, _)| *o != id);
    }
}

/// The profiler: its id once PipeWire lists it, whether the window wants it, and its binding
/// while it is wanted and there.
#[derive(Default)]
struct ProfilerState {
    id: Option<u32>,
    wanted: bool,
    bound: Option<profiler::Profiler>,
}

/// What every listener shares: the objects, the way to tell the window, and the core, to sync.
struct Shared {
    store: RefCell<Store>,
    tell: Tell,
    core: pw::core::CoreRc,
    /// When the graph last changed, until its nodes are read again (INTEGRATION-PIPEWIRE-READ-02).
    changed_at: Cell<Option<Instant>>,
}

impl Shared {
    /// An object added or removed, or a node's or a link's state changed.
    fn graph_changed(&self) {
        self.changed_at.set(Some(Instant::now()));
    }
}

/// The kinds `pw-dump` writes with an `info`; the others carry their properties on themselves.
fn has_info(t: &ObjectType) -> bool {
    matches!(
        t,
        ObjectType::Core
            | ObjectType::Client
            | ObjectType::Module
            | ObjectType::Factory
            | ObjectType::Device
            | ObjectType::Node
            | ObjectType::Port
            | ObjectType::Link
    )
}

fn type_name(t: &ObjectType) -> String {
    format!(
        "PipeWire:Interface:{}",
        crate::model::short_type(t.to_str())
    )
}

/// An object as the registry first lists it, in `pw-dump`'s form; its info comes once bound.
fn as_listed(global: &pw::registry::GlobalObject<&DictRef>, core_info: Option<&Value>) -> Value {
    let mut object = json!({
        "id": global.id,
        "type": type_name(&global.type_),
        "version": global.version,
        "permissions": spelling::permissions(global.permissions.bits()),
    });
    let props = spelling::dict(global.props);
    if global.id == 0
        && let Some(info) = core_info
    {
        object["info"] = info.clone();
    } else if has_info(&global.type_) {
        object["info"] = json!({ "props": props });
    } else {
        object["props"] = props;
    }
    if global.type_ == ObjectType::Metadata {
        object["metadata"] = json!([]);
    }
    object
}

/// One connection to PipeWire, until it is lost: the commands' receiver given back, and why it
/// was lost.
fn run(
    tell: &Tell,
    commands: pw::channel::Receiver<Command>,
    connection: &Connection,
) -> (pw::channel::Receiver<Command>, String) {
    let main_loop = match pw::main_loop::MainLoopRc::new(None) {
        Ok(l) => l,
        Err(e) => return (commands, e.to_string()),
    };
    let context = match pw::context::ContextRc::new(&main_loop, None) {
        Ok(c) => c,
        Err(e) => return (commands, e.to_string()),
    };
    if !profiler::load_protocol(&context) {
        crate::stderr::say(crate::stderr::NO_PROFILER_PROTOCOL);
    }
    let mut props = pw::properties::PropertiesBox::new();
    for (key, value) in CONNECTION {
        props.insert(key, value);
    }
    let core = match context.connect_rc(Some(props)) {
        Ok(c) => c,
        Err(e) => return (commands, e.to_string()),
    };
    let registry = match core.get_registry_rc() {
        Ok(r) => r,
        Err(e) => return (commands, e.to_string()),
    };
    let session = Rc::new(Session::new(tell, core, registry, connection));

    let _core_listener = listen_to_core(&session, main_loop.downgrade());
    let s = session.clone();
    let commands = commands.attach(main_loop.loop_(), move |command| s.obey(command));
    let _timer = read_again_when_still(&main_loop, &session);
    let _registry_listener = listen_to_registry(&session);

    main_loop.run();

    session.hand_over(connection);
    let why = session.lost.borrow().clone();
    (commands.deattach(), why)
}

/// A setting asked, waiting for the sync after it.
struct Setting {
    /// The proxy it was asked of: an error PipeWire says for it is the refusal.
    proxy: u32,
    request: u64,
    sync: i32,
    /// A device's param: the device, and what is to be read back.
    check: Option<(u32, Wanted)>,
    /// Whether `sync` is the read back's.
    read_back: bool,
    /// How many times the device had told its param changed when it was asked.
    told: u64,
}

/// A Bluetooth device's profile read back while its codec switches: judged when it tells its
/// `Profile` changed and that is read, or at `until` (BEHAVIOR-ENGINE-DEVICES-02).
struct Waiting {
    request: u64,
    device: u32,
    wanted: Wanted,
    told: u64,
    until: Instant,
}

/// What a device was asked for, to be read back: a profile by its index, or a route by its
/// index for the node at a place on the device (BEHAVIOR-ENGINE-DEVICES-02, 03).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wanted {
    Profile(u32),
    Route { index: u32, place: u32 },
}

impl Wanted {
    fn param(self) -> ParamType {
        match self {
            Wanted::Profile(_) => ParamType::Profile,
            Wanted::Route { .. } => ParamType::Route,
        }
    }
}

/// Whether a device, read back, has what it was asked for; where not, what it has, by its
/// description, «none» where it has none (BEHAVIOR-ENGINE-DEVICES-02, 03, UI-MESSAGES-TEXT-18,
/// 19).
fn taken_as_asked(device: Option<&Value>, wanted: Wanted) -> Result<(), String> {
    let params = device.map_or(&Value::Null, |d| &d["info"]["params"]);
    let index = |v: &Value| v["index"].as_u64();
    let now = match wanted {
        Wanted::Profile(_) => params["Profile"].as_array().and_then(|p| p.first()),
        Wanted::Route { place, .. } => params["Route"].as_array().and_then(|r| {
            r.iter()
                .find(|r| r["device"].as_u64() == Some(u64::from(place)))
        }),
    };
    let want = match wanted {
        Wanted::Profile(want) | Wanted::Route { index: want, .. } => want,
    };
    match now {
        Some(p) if index(p) == Some(u64::from(want)) => Ok(()),
        Some(p) => Err(p["description"]
            .as_str()
            .or_else(|| p["name"].as_str())
            .unwrap_or("none")
            .to_string()),
        None => Err("none".to_string()),
    }
}

/// Whether a profile read back not as asked may still be on its way: a Bluetooth device that has
/// told nothing of its `Profile` since it was asked is switching codec, telling the end when it
/// comes (BEHAVIOR-ENGINE-DEVICES-02; 1.6.9 `bluez5-device.c` `set_profile`, `codec_switched`).
fn switching(device: Option<&Value>, wanted: Wanted, told_since: bool) -> bool {
    matches!(wanted, Wanted::Profile(_))
        && !told_since
        && device.is_some_and(|d| d["info"]["props"]["device.api"] == "bluez5")
}

/// A `Profile` parameter: the profile by its index, to be saved (BEHAVIOR-ENGINE-DEVICES-02,
/// INTEGRATION-PIPEWIRE-WRITE-01).
fn profile_pod(index: u32) -> Option<Vec<u8>> {
    use pw::spa::pod::{Object, Property, Value};
    use pw::spa::sys as spa;
    param_pod(Object {
        type_: spa::SPA_TYPE_OBJECT_ParamProfile,
        id: spa::SPA_PARAM_Profile,
        properties: vec![
            Property::new(spa::SPA_PARAM_PROFILE_index, Value::Int(index as i32)),
            Property::new(spa::SPA_PARAM_PROFILE_save, Value::Bool(true)),
        ],
    })
}

/// A `Route` parameter: the route by its index, for the device's node at its place, to be saved
/// (BEHAVIOR-ENGINE-DEVICES-03, INTEGRATION-PIPEWIRE-WRITE-01).
fn route_pod(index: u32, place: u32) -> Option<Vec<u8>> {
    use pw::spa::pod::{Object, Property, Value};
    use pw::spa::sys as spa;
    param_pod(Object {
        type_: spa::SPA_TYPE_OBJECT_ParamRoute,
        id: spa::SPA_PARAM_Route,
        properties: vec![
            Property::new(spa::SPA_PARAM_ROUTE_index, Value::Int(index as i32)),
            Property::new(spa::SPA_PARAM_ROUTE_device, Value::Int(place as i32)),
            Property::new(spa::SPA_PARAM_ROUTE_save, Value::Bool(true)),
        ],
    })
}

fn param_pod(object: pw::spa::pod::Object) -> Option<Vec<u8>> {
    use pw::spa::pod::serialize::PodSerializer;
    let (cursor, _) = PodSerializer::serialize(
        std::io::Cursor::new(Vec::new()),
        &pw::spa::pod::Value::Object(object),
    )
    .ok()?;
    Some(cursor.into_inner())
}

/// One connection's state, which its listeners share. Its proxies come first, so they go
/// before the registry and the core they were made with.
struct Session {
    /// What is bound to tell its info and parameters, by object.
    bound: RefCell<HashMap<u32, bind::Bound>>,
    /// The bindings of the last reading again (INTEGRATION-PIPEWIRE-READ-02), by node.
    read_again: RefCell<HashMap<u32, bind::Bound>>,
    /// Nodes read again whose info has come, their bindings to go at the timer's next look.
    read_done: Rc<RefCell<Vec<u32>>>,
    /// Links being made, until PipeWire binds them or refuses.
    making: RefCell<HashMap<u64, Making>>,
    /// Requests PipeWire has answered, whose proxies go at the next command.
    finished: Rc<RefCell<Vec<u64>>>,
    /// Unlinks asked, by link.
    unlinking: RefCell<HashMap<u32, Unlinking>>,
    /// A parameter or a metadata entry asked to be set, until the sync after it: refused, PipeWire
    /// says so before it, as an error on the core for the asking proxy (1.6.9 impl-device.c
    /// device_set_param, resource.c pw_resource_errorv_id).
    setting: RefCell<Vec<Setting>>,
    /// Bluetooth profiles waited for while their codec switches.
    waiting: RefCell<Vec<Waiting>>,
    /// The profiler PipeWire lists, bound only while the window wants it.
    profiler: RefCell<ProfilerState>,
    registry: pw::registry::RegistryRc,
    shared: Rc<Shared>,
    /// What the window had from the last connection, to be checked against this one's listing.
    known: HashSet<u32>,
    /// Whether the window has been told the connection is lost.
    told_lost: Cell<bool>,
    /// The sync that ends the first listing.
    all_listed: Option<i32>,
    /// The sync after it: what was bound on the way has told its info by then.
    read_whole: Cell<Option<i32>>,
    /// Why the connection was lost.
    lost: RefCell<String>,
}

impl Session {
    fn new(
        tell: &Tell,
        core: pw::core::CoreRc,
        registry: pw::registry::RegistryRc,
        connection: &Connection,
    ) -> Session {
        Session {
            bound: RefCell::default(),
            read_again: RefCell::default(),
            read_done: Rc::default(),
            making: RefCell::default(),
            finished: Rc::default(),
            unlinking: RefCell::default(),
            setting: RefCell::default(),
            waiting: RefCell::default(),
            profiler: RefCell::new(ProfilerState {
                wanted: connection.profiler_wanted.get(),
                ..Default::default()
            }),
            registry,
            all_listed: core.sync(0).map(|s| s.raw()).ok(),
            shared: Rc::new(Shared {
                store: RefCell::default(),
                tell: tell.clone(),
                core,
                changed_at: Cell::new(None),
            }),
            known: connection.known.take(),
            told_lost: Cell::new(connection.told_lost.get()),
            read_whole: Cell::new(None),
            lost: RefCell::default(),
        }
    }

    /// The core's info, kept in `pw-dump`'s form on the core's object.
    fn core_info(&self, info: &pw::core::Info) {
        let mut store = self.shared.store.borrow_mut();
        let mut i = store.core_info.take().unwrap_or_else(|| json!({}));
        i["cookie"] = json!(info.cookie());
        i["user-name"] = json!(info.user_name());
        i["host-name"] = json!(info.host_name());
        i["version"] = json!(info.version());
        i["name"] = json!(info.name());
        i["change-mask"] = spelling::flags(
            info.change_mask().bits(),
            &[("props", pw::core::ChangeMask::PROPS.bits())],
        );
        if info.change_mask().contains(pw::core::ChangeMask::PROPS) {
            i["props"] = spelling::dict(info.props());
        }
        store.core_info = Some(i.clone());
        store.edit(0, &self.shared.tell, |object| object["info"] = i);
    }

    /// A sync done: once everything is listed, what the window had and PipeWire no longer lists
    /// goes; once the sync after it is done, the window is told the graph is read whole; and
    /// parameters asked before it are in.
    fn sync_done(&self, seq: i32) {
        let shared = &self.shared;
        if Some(seq) == self.all_listed {
            // told as it connected, before the first sync's done: its own client's id
            if let Some(id) = own_client(&shared.core) {
                shared.tell.send(Update::Own(id));
            }
            let store = shared.store.borrow();
            for id in self
                .known
                .iter()
                .filter(|id| !store.objects.contains_key(id))
            {
                shared.tell.send(Update::Remove(*id));
            }
            self.told_lost.set(false);
            self.read_whole
                .set(shared.core.sync(0).map(|s| s.raw()).ok());
        } else if Some(seq) == self.read_whole.get() {
            shared.tell.send(Update::Connected);
        }
        shared.store.borrow_mut().params_done(seq, &shared.tell);
        // a setting with no error before its sync: PipeWire took it
        let taken: Vec<Setting> = {
            let mut setting = self.setting.borrow_mut();
            let (taken, waiting) = setting.drain(..).partition(|s| s.sync == seq);
            *setting = waiting;
            taken
        };
        for s in taken {
            let result = match s.check {
                // a device's param: read back first, as PipeWire passes on no refusal of a device
                // a session manager exports (BEHAVIOR-ENGINE-DEVICES-02, 03)
                Some((device, wanted)) if !s.read_back => match self.read_again(device, wanted) {
                    Some(sync) => {
                        self.setting.borrow_mut().push(Setting {
                            sync,
                            read_back: true,
                            ..s
                        });
                        continue;
                    }
                    None => Err("the device is gone".to_string()),
                },
                Some((device, wanted)) => {
                    let store = shared.store.borrow();
                    let object = store.objects.get(&device);
                    match taken_as_asked(object, wanted) {
                        Ok(()) => Ok(None),
                        Err(now) => {
                            let told = store.params.told(device, wanted.param().as_raw());
                            if switching(object, wanted, told != s.told) {
                                self.waiting.borrow_mut().push(Waiting {
                                    request: s.request,
                                    device,
                                    wanted,
                                    told,
                                    until: Instant::now() + crate::tokens::CODEC_SWITCH_WAIT,
                                });
                            } else {
                                shared.tell.send(Update::Has {
                                    request: s.request,
                                    now,
                                });
                            }
                            continue;
                        }
                    }
                }
                None => Ok(None),
            };
            shared.tell.send(Update::Done {
                request: s.request,
                result,
            });
        }
        self.judge_waiting(Instant::now());
    }

    /// The Bluetooth profiles waited for, judged where their device has told its `Profile`
    /// changed and that is read, or where `codec-switch-wait` is past; gone with their device
    /// (BEHAVIOR-ENGINE-DEVICES-02).
    fn judge_waiting(&self, now: Instant) {
        let shared = &self.shared;
        let judged: Vec<(u64, Result<(), String>, bool)> = {
            let store = shared.store.borrow();
            let mut waiting = self.waiting.borrow_mut();
            let mut judged = Vec::new();
            waiting.retain(|w| {
                let id = w.wanted.param().as_raw();
                let Some(object) = store.objects.get(&w.device) else {
                    judged.push((w.request, Err(String::new()), true));
                    return false;
                };
                let told = store.params.told(w.device, id) != w.told;
                if (told && !store.params.pending(w.device, id)) || now >= w.until {
                    judged.push((w.request, taken_as_asked(Some(object), w.wanted), false));
                    return false;
                }
                true
            });
            judged
        };
        for (request, result, gone) in judged {
            match (result, gone) {
                (_, true) => self.answer(request, Err("the device is gone".into())),
                (Ok(()), _) => self.answer(request, Ok(None)),
                (Err(now), _) => shared.tell.send(Update::Has { request, now }),
            }
        }
    }

    /// A profile asked of a device again: the one before, not yet judged, is no longer, and
    /// nothing is said of it, as bluez5 drops its switch for the new one (BEHAVIOR-ENGINE-
    /// DEVICES-02, `codec_switch_cancel`).
    fn drop_profiles_asked_before(&self, device: u32) {
        let is_profile = |check: Option<(u32, Wanted)>| matches!(check, Some((d, Wanted::Profile(_))) if d == device);
        let mut dropped: Vec<u64> = Vec::new();
        self.setting.borrow_mut().retain(|s| {
            let keep = !is_profile(s.check);
            if !keep {
                dropped.push(s.request);
            }
            keep
        });
        self.waiting.borrow_mut().retain(|w| {
            let keep = !is_profile(Some((w.device, w.wanted)));
            if !keep {
                dropped.push(w.request);
            }
            keep
        });
        for request in dropped {
            self.answer(request, Ok(None));
        }
    }

    /// An error about one request: a refused unlink, or a refused setting, said as its answer.
    fn refused(&self, proxy: u32, seq: i32, message: &str) {
        let setting = {
            let mut setting = self.setting.borrow_mut();
            let at = setting.iter().position(|s| s.proxy == proxy);
            at.map(|i| setting.remove(i))
        };
        if let Some(s) = setting {
            self.shared.tell.send(Update::Done {
                request: s.request,
                result: Err(message.to_string()),
            });
            return;
        }
        // a refused unlink is told on the registry, by the number of the message that asked
        // it, not by the link (PipeWire 1.6.9 impl-core.c registry_destroy)
        let refused = self
            .unlinking
            .borrow()
            .iter()
            .find(|(_, u)| u.seq == seq)
            .map(|(link, _)| *link);
        if let Some(u) = refused.and_then(|link| self.unlinking.borrow_mut().remove(&link)) {
            self.shared.tell.send(Update::Done {
                request: u.request,
                result: Err(message.to_string()),
            });
        }
    }

    /// Does what the window asks.
    fn obey(&self, command: Command) {
        // proxies of links PipeWire has answered for go now, outside their own calls
        let done: Vec<u64> = self.finished.borrow_mut().drain(..).collect();
        let dropped: Vec<Making> = done
            .iter()
            .filter_map(|r| self.making.borrow_mut().remove(r))
            .collect();
        drop(dropped);
        match written(command) {
            Written::Link { request, ends } => self.make_link(request, ends),
            Written::Unlink {
                request,
                link,
                serial,
            } => self.unlink(request, link, serial),
            Written::Listening(on) => self.want_profiler(on),
            Written::Param {
                request,
                device,
                id,
                pod,
                wanted,
            } => self.set_device(request, device, id, pod, wanted),
            Written::Metadata {
                request,
                metadata,
                key,
                kind,
                value,
            } => self.set_metadata(request, metadata, key, kind, &value),
        }
    }

    /// A device's parameter set, marked to be saved; the answer comes as `Done`
    /// (BEHAVIOR-ENGINE-DEVICES-02, 03, INTEGRATION-PIPEWIRE-WRITE-01).
    fn set_device(
        &self,
        request: u64,
        device: u32,
        id: ParamType,
        pod: Option<Vec<u8>>,
        wanted: Wanted,
    ) {
        let proxy = self
            .bound
            .borrow()
            .get(&device)
            .and_then(|b| b.proxy::<pw::device::Device>());
        let (Some(proxy), Some(bytes)) = (proxy, pod) else {
            self.answer(request, Err("the device is gone".into()));
            return;
        };
        let Some(pod) = pw::spa::pod::Pod::from_bytes(&bytes) else {
            self.answer(request, Err("the parameter couldn't be made".into()));
            return;
        };
        if matches!(wanted, Wanted::Profile(_)) {
            self.drop_profiles_asked_before(device);
        }
        proxy.set_param(id, 0, pod);
        self.wait_for(request, proxy.upcast_ref().id(), Some((device, wanted)));
    }

    /// A key of a metadata set, as `written` gives it (BEHAVIOR-ENGINE-DEVICES-04).
    fn set_metadata(&self, request: u64, metadata: &str, key: &str, kind: &str, value: &str) {
        let id = self
            .shared
            .store
            .borrow()
            .objects
            .iter()
            .find(|(_, o)| {
                o["type"] == "PipeWire:Interface:Metadata"
                    && o["props"]["metadata.name"] == metadata
            })
            .map(|(id, _)| *id);
        let proxy = id.and_then(|id| {
            self.bound
                .borrow()
                .get(&id)
                .and_then(|b| b.proxy::<pw::metadata::Metadata>())
        });
        let Some(proxy) = proxy else {
            self.answer(
                request,
                Err("PipeWire's default metadata isn't there".into()),
            );
            return;
        };
        proxy.set_property(0, key, Some(kind), Some(value));
        self.wait_for(request, proxy.upcast_ref().id(), None);
    }

    /// A setting asked of a proxy: answered at the sync after it, unless an error for that
    /// proxy comes first.
    /// `check`: a device's param, read back once PipeWire has it (BEHAVIOR-ENGINE-DEVICES-02,
    /// 03).
    fn wait_for(&self, request: u64, proxy: u32, check: Option<(u32, Wanted)>) {
        let told = check.map_or(0, |(device, wanted)| {
            let store = self.shared.store.borrow();
            store.params.told(device, wanted.param().as_raw())
        });
        match self.shared.core.sync(0) {
            Ok(sync) => self.setting.borrow_mut().push(Setting {
                proxy,
                request,
                sync: sync.raw(),
                check,
                read_back: false,
                told,
            }),
            Err(e) => self.answer(request, Err(e.to_string())),
        }
    }

    /// A device's param asked of PipeWire again, set in the store at the sync returned.
    fn read_again(&self, device: u32, wanted: Wanted) -> Option<i32> {
        let proxy = self
            .bound
            .borrow()
            .get(&device)
            .and_then(|b| b.proxy::<pw::device::Device>())?;
        let id = wanted.param();
        proxy.enum_params(0, Some(id), 0, u32::MAX);
        let sync = self.shared.core.sync(0).ok()?.raw();
        self.shared
            .store
            .borrow_mut()
            .params
            .ask(device, id.as_raw(), sync);
        Some(sync)
    }

    fn answer(&self, request: u64, result: Result<Option<u32>, String>) {
        self.shared.tell.send(Update::Done { request, result });
    }

    /// Asks PipeWire for a link through its link factory; the answer comes back as `Done`.
    fn make_link(&self, request: u64, ends: [(u32, Option<u64>); 2]) {
        let [(output_port, output_serial), (input_port, input_serial)] = ends;
        let (shared, finished) = (&self.shared, &self.finished);
        let (core, tell) = (&shared.core, &shared.tell);
        let store = shared.store.borrow();
        // a port's node, while the port under its id is still the one asked for
        let node_of = |port: u32, serial: Option<u64>| {
            store
                .objects
                .get(&port)
                .filter(|p| still_the_port(p, serial))
                .and_then(|p| match &p["info"]["props"]["node.id"] {
                    Value::Null => None,
                    Value::String(s) => Some(s.clone()),
                    other => Some(other.to_string()),
                })
        };
        let (Some(output_node), Some(input_node)) = (
            node_of(output_port, output_serial),
            node_of(input_port, input_serial),
        ) else {
            tell.send(Update::Done {
                request,
                result: Err("a port is gone".into()),
            });
            return;
        };
        drop(store);
        let mut props = pw::properties::PropertiesBox::new();
        for (key, value) in link_properties([output_port, input_port], [output_node, input_node]) {
            props.insert(key, value);
        }
        let link = match core.create_object::<pw::link::Link>("link-factory", &props) {
            Ok(link) => link,
            Err(e) => {
                tell.send(Update::Done {
                    request,
                    result: Err(e.to_string()),
                });
                return;
            }
        };
        // the answer marks the request finished; its proxy is dropped later, outside its own call
        // (a link lingers, so the proxy can go once PipeWire has it)
        let (tell_bound, tell_error) = (shared.clone(), shared.clone());
        let (finished_bound, finished_error) = (finished.clone(), finished.clone());
        let listener = link
            .upcast_ref()
            .add_listener_local()
            .bound(move |id| {
                tell_bound.tell.send(Update::Done {
                    request,
                    result: Ok(Some(id)),
                });
                finished_bound.borrow_mut().push(request);
            })
            .error(move |_seq, _res, message| {
                tell_error.tell.send(Update::Done {
                    request,
                    result: Err(message.to_string()),
                });
                finished_error.borrow_mut().push(request);
            })
            .register();
        self.making.borrow_mut().insert(
            request,
            Making {
                _listener: listener,
                _link: link,
            },
        );
    }

    /// The profiler bound when wanted and listed, let go when not wanted.
    fn want_profiler(&self, on: bool) {
        let mut p = self.profiler.borrow_mut();
        p.wanted = on;
        let found = p.id;
        if !on {
            // taken out first, dropped after: dropping a proxy may call back
            let dropped = p.bound.take();
            drop(p);
            drop(dropped);
        } else if let Some(id) = found
            && p.bound.is_none()
        {
            drop(p);
            let bound = profiler::bind(&self.registry, id, &self.shared);
            self.profiler.borrow_mut().bound = bound;
        }
    }

    /// Asks PipeWire to take a link away; the answer comes when the link goes, or as an error.
    /// Where its id is no longer that link's (not a link, or a link of another `object.serial`),
    /// the link is gone already, and the id is another object's now, as PipeWire gives a freed
    /// id again: nothing is taken away, and the request is done (P-5).
    fn unlink(&self, request: u64, link: u32, serial: Option<u64>) {
        let same = still_the_link(self.shared.store.borrow().objects.get(&link), serial);
        if !same {
            self.shared.tell.send(Update::Done {
                request,
                result: Ok(None),
            });
            return;
        }
        match self.registry.destroy_global(link).into_async_result() {
            Ok(seq) => {
                let seq = seq.seq();
                self.unlinking
                    .borrow_mut()
                    .insert(link, Unlinking { request, seq });
            }
            Err(e) => self.shared.tell.send(Update::Done {
                request,
                result: Err(e.to_string()),
            }),
        }
    }

    /// Nodes and links read again once the graph has been still for `reread-after`; the
    /// bindings of the last reading go first.
    fn read_again_if_still(&self) {
        // a Bluetooth profile waited for past codec-switch-wait, judged (BEHAVIOR-ENGINE-DEVICES-02)
        self.judge_waiting(Instant::now());
        // the bindings read already go now, outside their own calls
        let done: Vec<u32> = self.read_done.borrow_mut().drain(..).collect();
        let dropped: Vec<bind::Bound> = done
            .iter()
            .filter_map(|id| self.read_again.borrow_mut().remove(id))
            .collect();
        drop(dropped);
        let shared = &self.shared;
        let (still, changed_at) = still_since(shared.changed_at.get(), Instant::now());
        shared.changed_at.set(changed_at);
        if !still {
            return;
        }
        let last = std::mem::take(&mut *self.read_again.borrow_mut());
        drop(last);
        // each node and each link (INTEGRATION-PIPEWIRE-READ-01, 02)
        let read: Vec<(u32, bool)> = shared
            .store
            .borrow()
            .objects
            .iter()
            .filter(|(_, o)| o["type"] == NODE_TYPE || o["type"] == LINK_TYPE)
            .map(|(id, o)| (*id, o["type"] == LINK_TYPE))
            .collect();
        for (id, link) in read {
            if let Some(b) = bind::read_again(&self.registry, id, link, shared, &self.read_done) {
                self.read_again.borrow_mut().insert(id, b);
            }
        }
    }

    /// An object PipeWire lists: kept, sent on, and bound to tell its info.
    fn listed(&self, global: &pw::registry::GlobalObject<&DictRef>) {
        let shared = &self.shared;
        let id = global.id;
        if matches!(
            global.type_,
            ObjectType::Node | ObjectType::Port | ObjectType::Link
        ) {
            shared.graph_changed();
        }
        let object = as_listed(global, shared.store.borrow().core_info.as_ref());
        shared.store.borrow_mut().objects.insert(id, object.clone());
        shared.tell.send(Update::Event(events::added(&object)));
        shared.tell.send(Update::Put(object));
        if global.type_ == ObjectType::Profiler {
            let wanted = {
                let mut p = self.profiler.borrow_mut();
                p.id = Some(id);
                p.wanted
            };
            if wanted {
                let bound = profiler::bind(&self.registry, id, shared);
                self.profiler.borrow_mut().bound = bound;
            }
        } else if let Some(b) = bind::bind(&self.registry, global, shared) {
            self.bound.borrow_mut().insert(id, b);
        }
    }

    /// An object PipeWire no longer lists: let go, forgotten, and an unlink asked of it answered.
    fn unlisted(&self, id: u32) {
        let shared = &self.shared;
        // taken out first, dropped after: dropping a proxy may call back into PipeWire
        let dropped = self.bound.borrow_mut().remove(&id);
        drop(dropped);
        let dropped = self.read_again.borrow_mut().remove(&id);
        drop(dropped);
        let dropped = {
            let mut p = self.profiler.borrow_mut();
            if p.id == Some(id) {
                p.id = None;
                p.bound.take()
            } else {
                None
            }
        };
        drop(dropped);
        {
            let mut store = shared.store.borrow_mut();
            if let Some(object) = store.objects.get(&id) {
                if object["type"]
                    .as_str()
                    .is_some_and(|t| GRAPH_TYPES.contains(&t))
                {
                    shared.graph_changed();
                }
                shared.tell.send(Update::Event(events::removed(object)));
            }
            store.forget(id);
        }
        shared.tell.send(Update::Remove(id));
        if let Some(u) = self.unlinking.borrow_mut().remove(&id) {
            shared.tell.send(Update::Done {
                request: u.request,
                result: Ok(None),
            });
        }
    }

    /// What outlives the connection kept for the next, and requests asked and never answered
    /// answered: they can't be now.
    fn hand_over(&self, connection: &Connection) {
        *connection.known.borrow_mut() = known_after(
            self.read_whole.get().is_some(),
            &self.known,
            self.shared.store.borrow().objects.keys().copied(),
        );
        connection.told_lost.set(self.told_lost.get());
        connection
            .profiler_wanted
            .set(self.profiler.borrow().wanted);
        let unanswered: Vec<u64> = self
            .making
            .borrow()
            .keys()
            .copied()
            .chain(self.unlinking.borrow().values().map(|u| u.request))
            .collect();
        for request in unanswered {
            self.shared.tell.send(Update::Done {
                request,
                result: Err("the connection to PipeWire was lost".into()),
            });
        }
    }
}

/// Listens to the core: its info, the syncs done, and errors; a broken connection ends the loop.
fn listen_to_core(
    session: &Rc<Session>,
    main_loop: pw::main_loop::MainLoopWeak,
) -> pw::core::Listener {
    let (on_info, on_done, on_error) = (session.clone(), session.clone(), session.clone());
    session
        .shared
        .core
        .add_listener_local()
        .info(move |info| on_info.core_info(info))
        .done(move |id, seq| {
            if id == pw::core::PW_ID_CORE {
                on_done.sync_done(seq.raw());
            }
        })
        .error(move |id, seq, res, message| {
            // only a broken connection ends it, as pw-dump takes it; any other error on the core
            // is about one request: one for an object gone a moment before, say «unknown
            // resource» for its parameters, asked as it went
            if id == pw::core::PW_ID_CORE && res == -libc::EPIPE {
                *on_error.lost.borrow_mut() = message.to_string();
                if let Some(l) = main_loop.upgrade() {
                    l.quit();
                }
            } else {
                on_error.refused(id, seq, message);
            }
        })
        .register()
}

/// Looks each `reread-after` whether the graph has been still that long, and reads its nodes
/// again then (INTEGRATION-PIPEWIRE-READ-02).
fn read_again_when_still<'l>(
    main_loop: &'l pw::main_loop::MainLoopRc,
    session: &Rc<Session>,
) -> pw::loop_::TimerSource<'l> {
    let s = session.clone();
    let timer = main_loop
        .loop_()
        .add_timer(move |_| s.read_again_if_still());
    let _ = timer.update_timer(
        Some(crate::tokens::REREAD_AFTER),
        Some(crate::tokens::REREAD_AFTER),
    );
    timer
}

/// Listens to the registry: objects listed, and objects no longer listed.
fn listen_to_registry(session: &Rc<Session>) -> pw::registry::Listener {
    let (on_global, on_remove) = (session.clone(), session.clone());
    session
        .registry
        .add_listener_local()
        .global(move |global| on_global.listed(global))
        .global_remove(move |id| on_remove.unlisted(id))
        .register()
}

/// A link being made: its proxy kept until PipeWire binds it or refuses, and what listens.
struct Making {
    _listener: pw::proxy::ProxyListener,
    _link: pw::link::Link,
}

/// What the window has, for the next connection to check against its listing
/// (INTEGRATION-PIPEWIRE-LOST-01): what this one listed; and, where it was lost before its
/// listing was whole, also what the window had before it, which this one never got to list, or
/// to say was gone.
fn known_after(
    listed_whole: bool,
    known: &HashSet<u32>,
    listed: impl Iterator<Item = u32>,
) -> HashSet<u32> {
    let mut after: HashSet<u32> = listed.collect();
    if !listed_whole {
        after.extend(known);
    }
    after
}

/// The id PipeWire told this connection as its client's: the connection's own client proxy,
/// bound to its client as the core says hello (1.6.9 `core.c:367`, `impl-core.c:190`); none
/// before that (MODEL-GRAPH-ORIGIN-01).
fn own_client(core: &pw::core::CoreRc) -> Option<u32> {
    // SAFETY: the core is alive while it is borrowed; its client is a proxy of its own, made
    // with it and freed with it.
    let client = unsafe { pw::sys::pw_core_get_client(core.as_raw_ptr()) };
    if client.is_null() {
        return None;
    }
    // SAFETY: as above; a pw_client of the core's is its proxy (`core.c:367`).
    let id = unsafe { pw::sys::pw_proxy_get_bound_id(client.cast()) };
    (id != pw::spa::sys::SPA_ID_INVALID).then_some(id)
}

/// Whether the object under a link's id is still that link: a link, of the `object.serial` it
/// had when it was seen, where that is known (P-5).
fn still_the_link(object: Option<&Value>, serial: Option<u64>) -> bool {
    object.is_some_and(|o| {
        o["type"] == "PipeWire:Interface:Link" && serial.is_none_or(|s| object_serial(o) == Some(s))
    })
}

/// Whether the graph, last changed at `changed_at`, has been still for `reread-after` by `now`,
/// so its nodes are read again; and when it last changed after: never, once they are, so
/// nothing is read again until it changes again, on no timer of Patchcord's own
/// (INTEGRATION-PIPEWIRE-READ-02).
fn still_since(changed_at: Option<Instant>, now: Instant) -> (bool, Option<Instant>) {
    match changed_at {
        Some(at) if now.duration_since(at) >= crate::tokens::REREAD_AFTER => (true, None),
        other => (false, other),
    }
}

/// What the link factory is asked for a link: its ports and their nodes, and that it lingers,
/// staying when Patchcord quits, as anything that can live without it does (P-4,
/// INTEGRATION-DESKTOP-WINDOW-02).
fn link_properties(
    [output_port, input_port]: [u32; 2],
    [output_node, input_node]: [String; 2],
) -> [(&'static str, String); 5] {
    [
        ("link.output.port", output_port.to_string()),
        ("link.input.port", input_port.to_string()),
        ("link.output.node", output_node),
        ("link.input.node", input_node),
        ("object.linger", "true".into()),
    ]
}

/// Whether the object under a port's id is still that port: a port, of the `object.serial` it
/// was asked by, where one was given (BEHAVIOR-ENGINE-UNDO-02).
fn still_the_port(object: &Value, serial: Option<u64>) -> bool {
    object["type"] == "PipeWire:Interface:Port"
        && serial.is_none_or(|s| object_serial(object) == Some(s))
}

/// An object's `object.serial`, as the registry or its info gives it: a number, or its words.
fn object_serial(o: &Value) -> Option<u64> {
    let serial = |v: &Value| v.as_u64().or_else(|| v.as_str()?.parse().ok());
    serial(&o["info"]["props"]["object.serial"]).or_else(|| serial(&o["props"]["object.serial"]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The connection lost, tried again after `reconnect-time`, each time.
    #[test]
    fn integration_pipewire_lost_01_every_reconnect_time() {
        use std::ops::ControlFlow;
        use std::time::Duration;
        assert_eq!(
            crate::tokens::RECONNECT_TIME,
            Duration::from_secs(3),
            "`reconnect-time`"
        );
        let (mut tries, mut waits) = (0, Vec::new());
        connected_again(
            || {
                tries += 1;
                if tries < 4 {
                    ControlFlow::Continue(())
                } else {
                    ControlFlow::Break(())
                }
            },
            |d| waits.push(d),
        );
        assert_eq!(tries, 4);
        assert_eq!(
            waits,
            [Duration::from_secs(3); 3],
            "between each try and the next"
        );
    }

    /// Read again once still for `reread-after`, then not again until the graph changes.
    #[test]
    fn integration_pipewire_read_02_once_still() {
        use std::time::Duration;
        assert_eq!(
            crate::tokens::REREAD_AFTER,
            Duration::from_secs(1),
            "`reread-after`"
        );
        let t = Instant::now();
        let after = |ms: u64| t + Duration::from_millis(ms);
        assert_eq!(
            still_since(None, after(5000)),
            (false, None),
            "never changed: nothing"
        );
        assert_eq!(
            still_since(Some(t), after(999)),
            (false, Some(t)),
            "not still yet"
        );
        assert_eq!(
            still_since(Some(t), after(1000)),
            (true, None),
            "still: read again"
        );
        // the next tick, nothing changed since: nothing read again
        let (_, since) = still_since(Some(t), after(1000));
        assert_eq!(still_since(since, after(2500)), (false, None));
    }

    /// Patchcord connects as a manager.
    #[test]
    fn integration_pipewire_write_02() {
        assert_eq!(CONNECTION, [("media.category", "Manager")]);
    }

    /// A device read back after its sync: as asked, or what it has (UI-MESSAGES-TEXT-18, 19).
    #[test]
    fn behavior_engine_devices_02_read_back() {
        let device = |params: Value| json!({ "info": { "params": params } });
        let profile = device(json!({ "Profile": [
            { "index": 7, "name": "pro-audio", "description": "Pro Audio" } ] }));
        assert_eq!(taken_as_asked(Some(&profile), Wanted::Profile(7)), Ok(()));
        assert_eq!(
            taken_as_asked(Some(&profile), Wanted::Profile(999)),
            Err("Pro Audio".to_string()),
            "what it has, by its description"
        );
        assert_eq!(
            taken_as_asked(None, Wanted::Profile(7)),
            Err("none".to_string()),
            "gone meanwhile"
        );
        let routes = device(json!({ "Route": [
            { "index": 2, "device": 4, "description": "Speakers" },
            { "index": 1, "device": 5, "description": "Microphone" } ] }));
        assert_eq!(
            taken_as_asked(Some(&routes), Wanted::Route { index: 1, place: 5 }),
            Ok(())
        );
        for (index, place, now) in [(1, 4, "Speakers"), (2, 5, "Microphone"), (3, 6, "none")] {
            assert_eq!(
                taken_as_asked(Some(&routes), Wanted::Route { index, place }),
                Err(now.to_string()),
                "{index} at {place}"
            );
        }
    }

    /// A profile read back not as asked waited for only where a Bluetooth device has told
    /// nothing of its `Profile` since it was asked: it switches codec (BEHAVIOR-ENGINE-DEVICES-02).
    #[test]
    fn behavior_engine_devices_02_codec_switch() {
        let device = |api: &str| json!({ "info": { "props": { "device.api": api } } });
        let (bluez, acp) = (device("bluez5"), device("alsa"));
        assert!(switching(Some(&bluez), Wanted::Profile(131073), false));
        assert!(
            !switching(Some(&bluez), Wanted::Profile(131073), true),
            "it told its Profile changed since: judged now"
        );
        assert!(
            !switching(Some(&acp), Wanted::Profile(3), false),
            "ACP gives a profile before the sync"
        );
        assert!(
            !switching(Some(&bluez), Wanted::Route { index: 1, place: 1 }, false),
            "bluez5 sets a route at once"
        );
        assert!(!switching(None, Wanted::Profile(131073), false), "gone");
    }

    /// A link Patchcord makes lingers: it stays when Patchcord quits (P-4); asked between the
    /// ports and nodes given.
    #[test]
    fn integration_desktop_window_02_a_made_link_lingers() {
        let props = link_properties([11, 21], ["10".into(), "20".into()]);
        let get = |key: &str| {
            props
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.as_str())
        };
        assert_eq!(get("object.linger"), Some("true"));
        assert_eq!(get("link.output.port"), Some("11"));
        assert_eq!(get("link.input.port"), Some("21"));
        assert_eq!(get("link.output.node"), Some("10"));
        assert_eq!(get("link.input.node"), Some("20"));
    }

    /// A port's id given to another port after it went: no link asked to it in its place
    /// (BEHAVIOR-ENGINE-UNDO-02).
    #[test]
    fn behavior_engine_undo_02_another_port_under_its_id() {
        let port = |serial: Value| {
            json!({ "id": 11, "type": "PipeWire:Interface:Port",
                    "info": { "props": { "object.serial": serial } } })
        };
        assert!(still_the_port(&port(json!("111")), Some(111)));
        assert!(still_the_port(&port(json!(111)), Some(111)));
        assert!(
            !still_the_port(&port(json!("311")), Some(111)),
            "another port"
        );
        assert!(
            still_the_port(&port(json!("311")), None),
            "no serial: the id alone"
        );
        let link = json!({ "id": 11, "type": "PipeWire:Interface:Link", "info": { "props": {} } });
        assert!(!still_the_port(&link, None), "not a port");
    }

    /// A link's id given to another link after it went: not taken away in its place (P-5).
    #[test]
    fn behavior_engine_link_04_another_link_under_its_id() {
        let link = |serial: Value| {
            json!({ "id": 50, "type": "PipeWire:Interface:Link",
                    "props": { "object.serial": serial }, "info": { "props": {} } })
        };
        assert!(still_the_link(Some(&link(json!(500))), Some(500)));
        assert!(still_the_link(Some(&link(json!("500"))), Some(500)));
        assert!(
            !still_the_link(Some(&link(json!(900))), Some(500)),
            "another link now"
        );
        let node = json!({ "id": 50, "type": "PipeWire:Interface:Node" });
        assert!(!still_the_link(Some(&node), None), "not a link now");
        assert!(!still_the_link(None, Some(500)), "gone");
    }

    /// Lost while PipeWire listed its objects: those not listed yet still known, so they can
    /// be told gone (INTEGRATION-PIPEWIRE-LOST-01).
    #[test]
    fn integration_pipewire_lost_01_while_listing() {
        let known = HashSet::from([1, 2]);
        // listed whole: what it listed, 2 told gone already
        assert_eq!(
            known_after(true, &known, [1, 3].into_iter()),
            HashSet::from([1, 3])
        );
        // lost before it listed 2: 2 still known, so the next can say it is gone
        assert_eq!(
            known_after(false, &known, [1].into_iter()),
            HashSet::from([1, 2])
        );
    }

    #[test]
    fn integration_pipewire_write_01() {
        // a command of every kind; a new kind doesn't build until it is here
        let every = [
            Command::Link {
                request: 1,
                output_port: 11,
                input_port: 21,
                output_serial: Some(111),
                input_serial: None,
            },
            Command::Unlink {
                request: 2,
                link: 50,
                serial: Some(500),
            },
            Command::Profiler(true),
            Command::Profile {
                request: 3,
                device: 40,
                index: 3,
            },
            Command::Route {
                request: 4,
                device: 40,
                index: 2,
                place: 4,
            },
            Command::Default {
                request: 5,
                sink: true,
                node_name: "alsa_output.pci".into(),
            },
            Command::Default {
                request: 6,
                sink: false,
                node_name: "alsa_input.pci".into(),
            },
        ];
        for command in &every {
            match command {
                Command::Link { .. }
                | Command::Unlink { .. }
                | Command::Profiler(_)
                | Command::Profile { .. }
                | Command::Route { .. }
                | Command::Default { .. } => {}
            }
        }
        let written: Vec<Written> = every.into_iter().map(written).collect();
        // a link made or taken away, as asked
        assert_eq!(
            written[0],
            Written::Link {
                request: 1,
                ends: [(11, Some(111)), (21, None)]
            }
        );
        assert_eq!(
            written[1],
            Written::Unlink {
                request: 2,
                link: 50,
                serial: Some(500)
            }
        );
        // the profiler listened to: nothing written
        assert_eq!(written[2], Written::Listening(true));
        // a device's Profile and Route, by index, each to be saved (BEHAVIOR-ENGINE-DEVICES-02,
        // 03), as PipeWire would hand them on
        let param = |w: &Written| match w {
            Written::Param {
                device,
                id,
                pod,
                wanted,
                ..
            } => (*device, *id, pod::to_json(pod.as_ref().unwrap()), *wanted),
            other => panic!("a param: {other:?}"),
        };
        assert_eq!(
            param(&written[3]),
            (
                40,
                ParamType::Profile,
                json!({ "index": 3, "save": true }),
                Wanted::Profile(3)
            )
        );
        assert_eq!(
            param(&written[4]),
            (
                40,
                ParamType::Route,
                json!({ "index": 2, "device": 4, "save": true }),
                Wanted::Route { index: 2, place: 4 }
            )
        );
        // the configured default output and input in the `default` metadata, by node.name, as
        // JSON (BEHAVIOR-ENGINE-DEVICES-04)
        for (w, key, name) in [
            (
                &written[5],
                "default.configured.audio.sink",
                "alsa_output.pci",
            ),
            (
                &written[6],
                "default.configured.audio.source",
                "alsa_input.pci",
            ),
        ] {
            let Written::Metadata {
                metadata,
                key: k,
                kind,
                value,
                ..
            } = w
            else {
                panic!("a metadata key: {w:?}");
            };
            assert_eq!((*metadata, *k, *kind), ("default", key, "Spa:String:JSON"));
            assert_eq!(
                serde_json::from_str::<Value>(value).unwrap(),
                json!({ "name": name })
            );
        }
    }
}
