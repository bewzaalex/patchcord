//! The PipeWire connection. PipeWire runs its own loop on a thread of its own; what it sees goes
//! to the app over a channel, and the app sends commands back (see docs/research/pipewire).
//!
//! Besides the registry (objects appearing and going away) it binds every node and device, for
//! their full properties and the nodes' state, and runs the signal meters: small passive capture
//! streams that Patchcord links to the ports it wants to measure.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use pipewire as pw;
use pw::spa;
use pw::types::ObjectType;

pub type Props = BTreeMap<String, String>;

/// The prefix of the meter streams' node names: Patchcord hides its own nodes.
pub const METER_PREFIX: &str = "patchcord-meter-";
/// The cue: what is listened to goes into its recording side (`patchcord-cue`) and comes out of
/// its playing side (`patchcord-cue-out`) in the default output. Both are hidden on the desk.
pub const CUE_NODE: &str = "patchcord-cue";
const CUE_OUT: &str = "patchcord-cue-out";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Device,
    Node,
    Port,
    Link,
    /// a program connected to PipeWire: which process its streams belong to
    Client,
    /// everything else PipeWire lists (the core, modules, factories, metadata, the profiler…),
    /// for the ENGINE screen; its interface is in its props as `object.type`
    Other,
}

/// Whether a card's profile can work now (an HDMI output with nothing plugged in can't).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Avail {
    Yes,
    No,
    Unknown,
}

/// One of a card's profiles: which inputs and outputs it has (PipeWire's device `Profile`).
#[derive(Clone, PartialEq, Debug)]
pub struct Profile {
    pub index: u32,
    pub name: String,
    pub description: String,
    pub available: Avail,
    pub priority: i32,
}

/// One of a card's ports, as PipeWire calls them routes: where its sound goes (Speakers,
/// Headphones) or comes from (Internal Microphone). The ones in use (`device` set) carry the
/// card's real volume, mute and latency offset.
#[derive(Clone, PartialEq, Debug)]
pub struct Route {
    pub index: u32,
    pub output: bool,
    /// the card's device (its sink or source, `card.profile.device`) it is in use for
    pub device: Option<i32>,
    pub name: String,
    pub description: String,
    pub available: Avail,
    /// the devices and profiles it can be used with
    pub devices: Vec<i32>,
    pub profiles: Vec<i32>,
    pub volumes: Option<Vec<f32>>,
    pub mute: bool,
    pub latency_ns: i64,
}

/// An output port listened to: its node, the port, and its channel (0 left, 1 right, None both).
pub type CueSource = (u32, u32, Option<usize>);

/// One node's cycles over the last half second, as the profiler reports them (what pw-top
/// shows, but every cycle counted, not only the last): how long it waited to start after it was
/// signalled and how long it was busy, on average and at worst; its own quantum and rate; its
/// xruns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeTiming {
    pub id: u32,
    pub name: String,
    pub wait_ns: i64,
    pub busy_ns: i64,
    pub wait_max_ns: i64,
    pub busy_max_ns: i64,
    /// the latency it runs at: quantum / rate
    pub latency: (u32, u32),
    pub xruns: i32,
    /// cycles counted (while summing, wait and busy are totals)
    pub cycles: u32,
    /// when it was signalled and finished, in the last cycle (to find when the graph finished)
    signal_ns: i64,
    finish_ns: i64,
    /// the last cycle as the profiler gave it, for the inspector (ADR 0024): its blocks by kind
    /// (info, clock, driverBlock for a driver; followerBlock, followerClock for a follower), each
    /// field named as spa/param/profiler.h names it
    pub raw: Vec<(String, PVal)>,
}

/// A driver's cycles over the last half second: its clock (quantum and rate), the DSP load, when
/// the whole graph had finished (from the start of the cycle, on average and at worst: how close
/// it comes to the deadline, the period), and the nodes it clocks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverTiming {
    pub node: NodeTiming,
    pub quantum: u64,
    pub rate: u32,
    /// CPU load of the cycle, 0…1 (the profiler's fast average)
    pub load: f32,
    pub end_ns: i64,
    pub end_max_ns: i64,
    pub followers: Vec<NodeTiming>,
}

impl NodeTiming {
    /// Adds a cycle (its values as totals and peaks).
    fn add(&mut self, n: &NodeTiming) {
        self.wait_ns += n.wait_ns;
        self.busy_ns += n.busy_ns;
        self.wait_max_ns = self.wait_max_ns.max(n.wait_ns);
        self.busy_max_ns = self.busy_max_ns.max(n.busy_ns);
        self.cycles += 1;
        (self.name, self.latency, self.xruns) = (n.name.clone(), n.latency, n.xruns);
        self.raw = n.raw.clone();
    }

    /// Totals into averages.
    fn averaged(&self) -> NodeTiming {
        let k = self.cycles.max(1) as i64;
        NodeTiming { wait_ns: self.wait_ns / k, busy_ns: self.busy_ns / k, ..self.clone() }
    }
}

impl DriverTiming {
    /// Adds a cycle of the same driver.
    fn add(&mut self, d: &DriverTiming) {
        self.node.add(&d.node);
        for f in &d.followers {
            match self.followers.iter_mut().find(|x| x.id == f.id) {
                Some(x) => x.add(f),
                None => self.followers.push(f.clone()),
            }
        }
        self.end_ns += d.end_ns;
        self.end_max_ns = self.end_max_ns.max(d.end_ns);
        (self.quantum, self.rate, self.load) = (d.quantum, d.rate, d.load);
    }

    fn averaged(&self) -> DriverTiming {
        DriverTiming {
            node: self.node.averaged(),
            end_ns: self.end_ns / self.node.cycles.max(1) as i64,
            followers: self.followers.iter().map(NodeTiming::averaged).collect(),
            ..self.clone()
        }
    }
}

/// A value as PipeWire gives it, for ENGINE's inspector (ADR 0024): a plain one written as pw-dump
/// writes it (a string quoted, a number, an id by its short name: F32P, audio), a list, or an
/// object's keys in their order.
#[derive(Clone, Debug, PartialEq)]
pub enum PVal {
    Text(String),
    List(Vec<PVal>),
    Obj(Vec<(String, PVal)>),
}

impl PVal {
    /// The same with every plain value passed through `f` (MAC addresses masked, for pictures).
    pub fn map(&self, f: &dyn Fn(&str) -> String) -> PVal {
        match self {
            PVal::Text(t) => PVal::Text(f(t)),
            PVal::List(l) => PVal::List(l.iter().map(|v| v.map(f)).collect()),
            PVal::Obj(o) => PVal::Obj(o.iter().map(|(k, v)| (k.clone(), v.map(f))).collect()),
        }
    }
}

/// From PipeWire to the app.
pub enum Event {
    Added { id: u32, kind: Kind, props: Props },
    Removed(u32),
    /// A node's or device's full properties, and a node's state ("running", "idle", …).
    Info { id: u32, props: Props, state: Option<&'static str> },
    /// Why a node or a link is in error, as PipeWire says it (sent with its "error" state).
    Failed { id: u32, why: String },
    /// A card's profiles (in PipeWire's order) and the one it is in.
    Profiles { id: u32, list: Vec<Profile>, current: Option<u32> },
    /// A card's ports (`all`, in PipeWire's order) and the ones in use, with their volumes.
    Routes { id: u32, all: Vec<Route>, active: Vec<Route> },
    /// An app stream's volume (playing) or gain (recording): each channel's, linear as PipeWire
    /// keeps them, and its mute.
    Mix { id: u32, volumes: Vec<f32>, mute: bool },
    /// A node's own volume (`volume`: one for all its channels, beside each channel's).
    NodeVolume { id: u32, volume: f32 },
    /// A WAVEMAKER made (ADR 0032): its node, and what its face shares with its sound.
    Wave { id: u32, shared: Arc<crate::wave::Shared> },
    /// An AMBIENCE made (ADR 0034): its node, and what its face shares with its sound.
    Ambience { id: u32, shared: Arc<crate::ambience::Shared> },
    /// An ON AIR made (ADR 0036): its input's node, and its number (its key is tied to it).
    OnAir { id: u32, n: u32 },
    /// A DENOISE made (ADR 0030): its node, and what its face shares with its sound (the knobs,
    /// the scope's points).
    Denoise { id: u32, shared: Arc<crate::denoise::Shared> },
    /// A MIMIC made: its node, and what its face shares with its sound (its character, its knobs).
    Mimic { id: u32, shared: Arc<crate::mimic::Shared> },
    /// Peak level of each meter's channels since the last report, 0…1.
    Levels(Vec<(u32, Vec<f32>)>),
    /// A value of PipeWire's "settings" metadata (clock.rate, clock.quantum…).
    Setting { key: String, value: String },
    /// The PipeWire version.
    Version(String),
    /// A value of one of the metadata (`settings`, `default`, `sm-settings`…), for ENGINE: the
    /// metadata's id, the subject, the key (None: all of that subject's are cleared), its type
    /// and its value (None: removed).
    Meta { id: u32, subject: u32, key: Option<String>, ty: Option<String>, value: Option<String> },
    /// Each driver's last cycle, twice a second while the profiler runs (ENGINE is open).
    Profile(Vec<DriverTiming>),
    /// One of a node's, port's or device's params, asked for by ENGINE's inspector: its kind
    /// (Format, Props…), its index and its value as PipeWire gives it.
    Param { id: u32, kind: String, index: u32, value: PVal },
    /// An object's info fields as PipeWire gives them (state, error, n-input-ports, direction,
    /// format, filename, args, version…: all but its properties), each time they change.
    Fields { id: u32, fields: Vec<(String, PVal)> },
    /// An object as the registry gives it: its type, version and permissions (pw-cli's r-x-).
    Object { id: u32, ty: String, version: u32, perms: String },
    /// Everything that existed when we connected has been reported.
    Synced,
    Error(String),
}

/// From the app to PipeWire.
pub enum Cmd {
    Link { out_node: u32, out_port: u32, in_node: u32, in_port: u32 },
    Unlink(u32),
    /// Measure these output ports, (node, port) in channel order, as meter `id`; `name` what it
    /// measures (a device and frame), as other programs' volume panels show it.
    Meter { id: u32, ports: Vec<(u32, u32)>, channels: Vec<String>, name: String },
    Unmeter(u32),
    /// Switch card `device` to its profile `index` (remembered by PipeWire for next time).
    SetProfile { device: u32, index: u32 },
    /// Set a node's channel volumes (linear; none: as they are) and mute, and its own volume
    /// (`master`, ADR 0025: a surround node's MASTER).
    SetMix { node: u32, volumes: Vec<f32>, mute: bool, master: Option<f32> },
    /// Switch card `device`'s sink or source `route_device` to its port `index`, or set that
    /// port's volumes, mute or latency offset (remembered by PipeWire).
    SetRoute { device: u32, index: u32, route_device: i32, volumes: Option<Vec<f32>>, mute: Option<bool>, latency_ns: Option<i64> },
    /// Make a node the default output or input (`default.configured.audio.sink` / `.source`).
    SetDefault { key: String, node_name: String },
    /// Listen: these output ports (node, port, channel: 0 left, 1 right, None both) in the
    /// default output, at `level` (linear). No sources: nothing is heard, and the cue goes.
    Cue { sources: Vec<CueSource>, level: f32 },
    /// Run the profiler (ENGINE is open) or stop it: it costs a little on every cycle.
    Profile(bool),
    /// Read a node's, port's or device's params (all it has) for ENGINE's inspector.
    Params(u32),
    /// Make a WAVEMAKER (ADR 0032): a playing stream of Patchcord's own, while Patchcord runs.
    MakeWave,
    /// Make an AMBIENCE (ADR 0034): a playing stream of Patchcord's own, stereo, while Patchcord
    /// runs.
    MakeAmbience,
    /// Make an ON AIR (ADR 0036): a virtual input and its NOTICE, while Patchcord runs.
    MakeOnAir,
    /// An ON AIR's gate opened or shut (its input's node), its NOTICE sounding or not.
    OnAirGate { node: u32, open: bool, click: bool },
    /// An ON AIR's NOTICE sound chosen (its input's node), and tried once.
    OnAirSound { node: u32, sound: usize },
    /// Make a DENOISE (ADR 0030): a node of Patchcord's own, rnnoise on one channel, while
    /// Patchcord runs.
    MakeDenoise,
    /// Make a MIMIC: a node of Patchcord's own, voice characters on a pair, while Patchcord runs.
    MakeMimic,
    /// Take an object away (a WAVEMAKER's, AMBIENCE's, DENOISE's or MIMIC's node is Patchcord's
    /// own: let go here).
    Destroy(u32),
    Quit,
}

pub struct Connection {
    pub events: mpsc::Receiver<Event>,
    cmds: pw::channel::Sender<Cmd>,
    thread: Option<JoinHandle<()>>,
}

impl Connection {
    /// `wake` is called after every event, so the app's event loop can pick it up.
    pub fn start(wake: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (ev_tx, events) = mpsc::channel();
        let (cmds, cmd_rx) = pw::channel::channel();
        let thread = thread::Builder::new()
            .name("pipewire".into())
            .spawn(move || run(Sender { tx: ev_tx, wake }, cmd_rx))
            .expect("PipeWire thread");
        Connection { events, cmds, thread: Some(thread) }
    }

    pub fn send(&self, cmd: Cmd) {
        let _ = self.cmds.send(cmd);
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.send(Cmd::Quit);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[derive(Clone)]
struct Sender {
    tx: mpsc::Sender<Event>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl Sender {
    fn send(&self, ev: Event) {
        if self.tx.send(ev).is_ok() {
            (self.wake)();
        }
    }
}

fn props_of(d: &spa::utils::dict::DictRef) -> Props {
    d.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect()
}

/// An object's properties from its info or the registry (none: empty).
fn info_props(d: Option<&spa::utils::dict::DictRef>) -> Props {
    d.map(props_of).unwrap_or_default()
}

/// A change mask as pw-dump writes it: its flags' names (input-ports, state, params…).
fn mask_names(m: &dyn std::fmt::Debug) -> PVal {
    let d = format!("{m:?}");
    let inner = d.split_once('(').map_or("", |(_, r)| r.trim_end_matches(')'));
    PVal::List(inner.split(" | ").filter(|n| !n.is_empty() && !n.starts_with("0x")).map(|n| PVal::Text(format!("{:?}", n.to_lowercase().replace('_', "-")))).collect())
}

/// The params an object says it has, as pw-cli writes them: each id and whether it can be read
/// and written (EnumFormat r-, Props rw).
fn params_list(ps: &[spa::param::ParamInfo]) -> PVal {
    use spa::param::ParamInfoFlags as F;
    PVal::List(
        ps.iter()
            .map(|p| PVal::Text(format!("{} {}{}", param_name(p.id()), if p.flags().contains(F::READ) { 'r' } else { '-' }, if p.flags().contains(F::WRITE) { 'w' } else { '-' })))
            .collect(),
    )
}

/// The params of these that can be read.
fn readable(ps: &[spa::param::ParamInfo]) -> Vec<spa::param::ParamType> {
    ps.iter().filter(|p| p.flags().contains(spa::param::ParamInfoFlags::READ)).map(|p| p.id()).collect()
}

/// A param id's name (EnumFormat, Props, Route…).
fn param_name(id: spa::param::ParamType) -> String {
    format!("{id:?}").trim_start_matches("ParamType::").to_owned()
}

/// A plain value for the inspector: a number or a word as it is, a string quoted.
fn num(n: impl std::fmt::Display) -> PVal {
    PVal::Text(n.to_string())
}
fn quoted(s: &str) -> PVal {
    PVal::Text(format!("{s:?}"))
}

// keys of a profile object (spa/param/profile.h) and the availability values
const PROFILE_INDEX: u32 = 1;
const PROFILE_NAME: u32 = 2;
const PROFILE_DESCRIPTION: u32 = 3;
const PROFILE_PRIORITY: u32 = 4;
const PROFILE_AVAILABLE: u32 = 5;
const PROFILE_SAVE: u32 = 8;

/// A param's object, as PipeWire sends it (None: it is no object).
fn object_of(pod: &spa::pod::Pod) -> Option<spa::pod::Object> {
    match spa::pod::deserialize::PodDeserializer::deserialize_any_from(pod.as_bytes()).ok()?.1 {
        spa::pod::Value::Object(obj) => Some(obj),
        _ => None,
    }
}

/// An object's property, no flags.
fn prop(key: u32, value: spa::pod::Value) -> spa::pod::Property {
    spa::pod::Property { key, flags: spa::pod::PropertyFlags::empty(), value }
}

/// A profile's or route's availability (spa/param/param.h: unknown, no, yes).
fn avail_of(id: u32) -> Avail {
    [Avail::Unknown, Avail::No, Avail::Yes].get(id as usize).copied().unwrap_or(Avail::Unknown)
}

/// A profile param, as PipeWire sends it.
fn profile_of(pod: &spa::pod::Pod) -> Option<Profile> {
    use spa::pod::Value;
    let obj = object_of(pod)?;
    let mut p = Profile { index: u32::MAX, name: String::new(), description: String::new(), available: Avail::Unknown, priority: 0 };
    for prop in obj.properties {
        match (prop.key, prop.value) {
            (PROFILE_INDEX, Value::Int(v)) => p.index = v as u32,
            (PROFILE_NAME, Value::String(v)) => p.name = v,
            (PROFILE_DESCRIPTION, Value::String(v)) => p.description = v,
            (PROFILE_PRIORITY, Value::Int(v)) => p.priority = v,
            (PROFILE_AVAILABLE, Value::Id(id)) => p.available = avail_of(id.0),
            _ => {}
        }
    }
    (p.index != u32::MAX).then_some(p)
}

/// The profile param that switches a card to profile `index`, and has PipeWire remember it.
fn profile_param(index: u32) -> Option<Vec<u8>> {
    use spa::pod::Value;
    let obj = spa::pod::Object {
        type_: spa::utils::SpaTypes::ObjectParamProfile.as_raw(),
        id: spa::param::ParamType::Profile.as_raw(),
        properties: vec![prop(PROFILE_INDEX, Value::Int(index as i32)), prop(PROFILE_SAVE, Value::Bool(true))],
    };
    pod_bytes(obj)
}

// keys of a props object (spa/param/props.h)
const PROP_VOLUME: u32 = 0x10003;
const PROP_MUTE: u32 = 0x10004;
const PROP_CHANNEL_VOLUMES: u32 = 0x10008;
const PROP_LATENCY_OFFSET: u32 = 0x1000e;

// keys of a route object (spa/param/route.h)
const ROUTE_INDEX: u32 = 1;
const ROUTE_DIRECTION: u32 = 2;
const ROUTE_DEVICE: u32 = 3;
const ROUTE_NAME: u32 = 4;
const ROUTE_DESCRIPTION: u32 = 5;
const ROUTE_AVAILABLE: u32 = 7;
const ROUTE_PROFILES: u32 = 9;
const ROUTE_PROPS: u32 = 10;
const ROUTE_DEVICES: u32 = 11;
const ROUTE_SAVE: u32 = 13;

/// A route param, as PipeWire sends it.
fn route_of(pod: &spa::pod::Pod) -> Option<Route> {
    use spa::pod::{Value, ValueArray};
    let obj = object_of(pod)?;
    let mut r = Route { index: u32::MAX, output: false, device: None, name: String::new(), description: String::new(), available: Avail::Unknown, devices: Vec::new(), profiles: Vec::new(), volumes: None, mute: false, latency_ns: 0 };
    for prop in obj.properties {
        match (prop.key, prop.value) {
            (ROUTE_INDEX, Value::Int(v)) => r.index = v as u32,
            // SPA_DIRECTION_OUTPUT is 1
            (ROUTE_DIRECTION, Value::Id(id)) => r.output = id.0 == 1,
            (ROUTE_DEVICE, Value::Int(v)) => r.device = Some(v),
            (ROUTE_NAME, Value::String(v)) => r.name = v,
            (ROUTE_DESCRIPTION, Value::String(v)) => r.description = v,
            (ROUTE_AVAILABLE, Value::Id(id)) => r.available = avail_of(id.0),
            (ROUTE_PROFILES, Value::ValueArray(ValueArray::Int(v))) => r.profiles = v,
            (ROUTE_DEVICES, Value::ValueArray(ValueArray::Int(v))) => r.devices = v,
            (ROUTE_PROPS, Value::Object(props)) => {
                for p in props.properties {
                    match (p.key, p.value) {
                        (PROP_CHANNEL_VOLUMES, Value::ValueArray(ValueArray::Float(v))) if !v.is_empty() => r.volumes = Some(v),
                        (PROP_MUTE, Value::Bool(m)) => r.mute = m,
                        (PROP_LATENCY_OFFSET, Value::Long(n)) => r.latency_ns = n,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    (r.index != u32::MAX).then_some(r)
}

/// The route param that switches a card's sink or source to a port, or sets its volume, mute or
/// latency offset, and has PipeWire remember it.
fn route_param(index: u32, device: i32, volumes: Option<Vec<f32>>, mute: Option<bool>, latency_ns: Option<i64>) -> Option<Vec<u8>> {
    use spa::pod::{Value, ValueArray};
    let mut props = Vec::new();
    if let Some(v) = volumes {
        props.push(prop(PROP_CHANNEL_VOLUMES, Value::ValueArray(ValueArray::Float(v))));
    }
    if let Some(m) = mute {
        props.push(prop(PROP_MUTE, Value::Bool(m)));
    }
    if let Some(n) = latency_ns {
        props.push(prop(PROP_LATENCY_OFFSET, Value::Long(n)));
    }
    let mut properties = vec![prop(ROUTE_INDEX, Value::Int(index as i32)), prop(ROUTE_DEVICE, Value::Int(device))];
    if !props.is_empty() {
        properties.push(prop(ROUTE_PROPS, Value::Object(spa::pod::Object { type_: spa::utils::SpaTypes::ObjectParamProps.as_raw(), id: spa::param::ParamType::Route.as_raw(), properties: props })));
    }
    properties.push(prop(ROUTE_SAVE, Value::Bool(true)));
    let obj = spa::pod::Object { type_: spa::utils::SpaTypes::ObjectParamRoute.as_raw(), id: spa::param::ParamType::Route.as_raw(), properties };
    pod_bytes(obj)
}

/// A node's volumes and mute, and its own volume (`volume`, one for all its channels), from its
/// props param, read once (None when it has no channel volumes).
fn mix_of(pod: &spa::pod::Pod) -> Option<(Vec<f32>, bool, Option<f32>)> {
    use spa::pod::{Value, ValueArray};
    let (mut vols, mut mute, mut volume) = (None, false, None);
    for prop in object_of(pod)?.properties {
        match (prop.key, prop.value) {
            (PROP_CHANNEL_VOLUMES, Value::ValueArray(ValueArray::Float(v))) if !v.is_empty() => vols = Some(v),
            (PROP_MUTE, Value::Bool(m)) => mute = m,
            (PROP_VOLUME, Value::Float(v)) if volume.is_none() => volume = Some(v),
            _ => {}
        }
    }
    Some((vols?, mute, volume))
}

/// A props param of these properties, to set on a node.
fn props_param(properties: Vec<spa::pod::Property>) -> Option<Vec<u8>> {
    pod_bytes(spa::pod::Object { type_: spa::utils::SpaTypes::ObjectParamProps.as_raw(), id: spa::param::ParamType::Props.as_raw(), properties })
}

/// The props param that sets a node's channel volumes (none: left as they are), its mute, and
/// its own volume (`master`, when given).
fn mix_param(volumes: Vec<f32>, mute: bool, master: Option<f32>) -> Option<Vec<u8>> {
    use spa::pod::{Value, ValueArray};
    let mut properties = vec![prop(PROP_MUTE, Value::Bool(mute))];
    if !volumes.is_empty() {
        properties.push(prop(PROP_CHANNEL_VOLUMES, Value::ValueArray(ValueArray::Float(volumes))));
    }
    if let Some(v) = master {
        properties.push(prop(PROP_VOLUME, Value::Float(v)));
    }
    props_param(properties)
}

/// The cue: two streams of Patchcord's, made while something is listened to. The recording
/// one (`CUE_NODE`) takes in what is heard on active links: what is listened to wakes, and it
/// runs on the clock of what it hears. The playing one (`CUE_OUT`) plays
/// into the default output on that output's clock. Between them a little buffer: the playing
/// side takes from it what it has and plays silence when it has nothing, so it never waits on
/// the other (PipeWire's loopback did: its playing side, made to wait for its recording side,
/// held the output up for a whole cycle when what it heard had no clock running), and the two
/// clocks never join. Both sides at 48 kHz, PipeWire resampling each to its own clock. Both run
/// on PipeWire's real-time thread (on Patchcord's main loop the playing side missed cycles: xruns),
/// the buffer shared through a lock neither holds for more than a cycle's copy.
#[derive(Default)]
struct Cue {
    /// the links into its recording side (dropped first)
    links: HashMap<(u32, u32), pw::link::Link>,
    /// one of its links was taken away: when to make it again
    relink: Option<Instant>,
    streams: Option<CueStreams>,
    /// its recording side's node and input ports (by channel: 0 left, 1 right)
    node: Option<u32>,
    inputs: BTreeMap<u32, u32>,
    /// what is wanted heard
    want: Vec<CueSource>,
    /// how loud, as the playing side multiplies it in (linear, as f32 bits)
    level: Arc<std::sync::atomic::AtomicU32>,
    /// what the two sides share (emptied when what is heard changes: no sound of the last)
    buf: Option<Arc<std::sync::Mutex<CueBuf>>>,
    /// a side went wrong (its format not agreed, its node gone): it is made again
    failed: Rc<std::cell::Cell<bool>>,
    /// when it was last made again after going wrong (at most every two seconds)
    retried: Option<Instant>,
}

/// The cue's two streams, alive together.
struct CueStreams {
    _capture: OwnStream,
    _playback: OwnStream,
}

/// A stream of Patchcord's own and its listener (a side of the cue, a `Player`'s): the listener
/// goes first (see `Bound`), also when the cue's other side fails to start and this one is
/// dropped on its own.
struct OwnStream {
    listener: Option<pw::stream::StreamListener<()>>,
    stream: pw::stream::StreamRc,
}

impl Drop for OwnStream {
    /// Off the real-time thread first (its process callback can't run while it goes), then the
    /// listener, then the stream.
    fn drop(&mut self) {
        let _ = self.stream.disconnect();
        self.listener.take();
    }
}

/// What the cue's recording side heard, for its playing side: stereo frames, and whether it is
/// playing them out (it waits for a cushion of two of its cycles first, and again after it ran
/// dry, so that the two sides' jitter doesn't break the sound up).
#[derive(Default)]
struct CueBuf {
    frames: std::collections::VecDeque<[f32; 2]>,
    playing: bool,
    /// how much the recording side brings at once (its own clock's quantum, which may be
    /// bigger than the playing side's): the cushion and the catching up allow for it
    chunk: usize,
}

/// At most this much heard and not yet played (half a second at 48 kHz): beyond it the oldest
/// goes (the two clocks drift apart, or the playing side stalled).
const CUE_MAX: usize = 24_000;

impl Cue {
    /// Makes its streams if it has none (or a side went wrong: both again), and links what is
    /// wanted into them.
    fn run(&mut self, core: &pw::core::CoreRc, events: &Sender) {
        if self.failed.get() {
            self.retried = Some(Instant::now());
            self.links.clear();
            self.streams = None;
            (self.node, self.buf) = (None, None);
            self.inputs.clear();
        }
        if self.streams.is_none()
            && let Err(e) = self.start(core)
        {
            events.send(Event::Error(format!("cannot start the cue: {e}")));
        }
        self.reconcile(core);
    }

    /// Makes its two streams.
    fn start(&mut self, core: &pw::core::CoreRc) -> Result<(), pw::Error> {
        // room for all it may hold, made here: the real-time thread never allocates
        let buf = Arc::new(std::sync::Mutex::new(CueBuf { frames: std::collections::VecDeque::with_capacity(CUE_MAX + 8192), playing: false, chunk: 0 }));
        self.buf = Some(buf.clone());
        self.failed.set(false);
        let capture = {
            let props = pw::properties::properties! {
                "media.type" => "Audio",
                "media.category" => "Capture",
                "node.name" => CUE_NODE,
                "node.description" => "Patchcord cue in",
                "media.name" => "Cue — listening",
                crate::graph::MADE => "cue",
                // not remembered by WirePlumber (its volume, its target): Patchcord's own, made
                // afresh each run, kept out of its memory of programs (ADR 0042)
                "state.restore-props" => "false",
                "state.restore-target" => "false",
                // never moved by the session; not passive: a passive node makes every link into it
                // passive, and what is listened to must wake (ADR 0009)
                "stream.monitor" => "true",
                "node.dont-reconnect" => "true",
            };
            let stream = pw::stream::StreamRc::new(core.clone(), CUE_NODE, props)?;
            let listener = stream
                .add_local_listener_with_user_data(())
                .state_changed(failed(&self.failed))
                .process({
                    let buf = buf.clone();
                    move |stream, _| {
                        let Some(mut buffer) = stream.dequeue_buffer() else { return };
                        let Some(d) = buffer.datas_mut().first_mut() else { return };
                        let Some(bytes) = chunk_bytes(d) else { return };
                        let Ok(mut b) = buf.lock() else { return };
                        // the oldest goes first, so it never holds more than CUE_MAX
                        b.chunk = bytes.len() / 8;
                        let over = (b.frames.len() + bytes.len() / 8).saturating_sub(CUE_MAX).min(b.frames.len());
                        b.frames.drain(..over);
                        for f in bytes.chunks_exact(8).take(CUE_MAX) {
                            b.frames.push_back([f32::from_le_bytes([f[0], f[1], f[2], f[3]]), f32::from_le_bytes([f[4], f[5], f[6], f[7]])]);
                        }
                    }
                })
                .register()?;
            let pod = stereo_format()?;
            let mut params = [spa::pod::Pod::from_bytes(&pod).ok_or(pw::Error::CreationFailed)?];
            let side = OwnStream { listener: Some(listener), stream };
            side.stream.connect(spa::utils::Direction::Input, None, pw::stream::StreamFlags::MAP_BUFFERS | pw::stream::StreamFlags::RT_PROCESS, &mut params)?;
            side
        };
        let playback = {
            let props = pw::properties::properties! {
                "media.type" => "Audio",
                "media.category" => "Playback",
                "node.name" => CUE_OUT,
                "node.description" => "Patchcord cue out",
                "media.name" => "Cue — to your output",
                crate::graph::MADE => "cue",
                // not remembered by WirePlumber (its volume, its target): Patchcord's own, made
                // afresh each run, kept out of its memory of programs (ADR 0042)
                "state.restore-props" => "false",
                "state.restore-target" => "false",
            };
            let stream = pw::stream::StreamRc::new(core.clone(), CUE_OUT, props)?;
            let level = self.level.clone();
            let listener = stream
                .add_local_listener_with_user_data(())
                .state_changed(failed(&self.failed))
                .process({
                    // the level it played at last: a change goes over a whole cycle, not at once
                    // (a step at a cycle's edge clicks, and a turned knob crackles)
                    let mut was: Option<f32> = None;
                    move |stream, _| {
                    let Some(mut buffer) = stream.dequeue_buffer() else { return };
                    let asked = buffer.requested() as usize;
                    let Some(d) = buffer.datas_mut().first_mut() else { return };
                    let n = {
                        let Some(bytes) = d.data() else {
                            *d.chunk_mut().size_mut() = 0;
                            return;
                        };
                        let room = bytes.len() / 8;
                        let n = if asked > 0 { asked.min(room) } else { room.min(1024) };
                        let Ok(mut b) = buf.lock() else { return };
                        // what to keep in hand: two of its cycles, or one and what the recording side
                        // brings at once if that is more (it may run at a bigger quantum)
                        let cushion = (2 * n).max(n + b.chunk);
                        // far behind (the clocks drifted, or a stall): catch up to the cushion
                        if b.frames.len() > 3 * cushion.max(256) {
                            let extra = b.frames.len() - cushion;
                            b.frames.drain(..extra);
                        }
                        if !b.playing && b.frames.len() >= cushion {
                            b.playing = true;
                        } else if b.playing && b.frames.len() < n {
                            b.playing = false;
                        }
                        let to = f32::from_bits(level.load(std::sync::atomic::Ordering::Relaxed));
                        let from = was.unwrap_or(to);
                        was = Some(to);
                        for i in 0..n {
                            let g = from + (to - from) * (i + 1) as f32 / n as f32;
                            let f = if b.playing { b.frames.pop_front().unwrap_or([0.0; 2]) } else { [0.0; 2] };
                            bytes[i * 8..i * 8 + 4].copy_from_slice(&(f[0] * g).to_le_bytes());
                            bytes[i * 8 + 4..i * 8 + 8].copy_from_slice(&(f[1] * g).to_le_bytes());
                        }
                        n
                    };
                    let c = d.chunk_mut();
                    *c.offset_mut() = 0;
                    *c.stride_mut() = 8;
                    *c.size_mut() = (n * 8) as u32;
                    }
                })
                .register()?;
            let pod = stereo_format()?;
            let mut params = [spa::pod::Pod::from_bytes(&pod).ok_or(pw::Error::CreationFailed)?];
            let side = OwnStream { listener: Some(listener), stream };
            side.stream.connect(spa::utils::Direction::Output, None, pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS | pw::stream::StreamFlags::RT_PROCESS, &mut params)?;
            side
        };
        self.streams = Some(CueStreams { _capture: capture, _playback: playback });
        Ok(())
    }

    /// Links what is wanted into its recording side, once its ports exist, and unlinks the rest.
    fn reconcile(&mut self, core: &pw::core::CoreRc) {
        let want: Vec<(u32, u32, u32, u32)> = match self.node {
            Some(me) if self.inputs.len() >= 2 => {
                let ins: Vec<u32> = self.inputs.values().copied().collect();
                let mut v = Vec::new();
                for &(node, port, ch) in &self.want {
                    for c in ch.map_or(vec![0, 1], |c| vec![c.min(1)]) {
                        v.push((node, port, me, ins[c]));
                    }
                }
                v
            }
            _ => Vec::new(),
        };
        self.links.retain(|(o, i), _| want.iter().any(|w| w.1 == *o && w.3 == *i));
        for (on, op, inn, ip) in want {
            if self.links.contains_key(&(op, ip)) {
                continue;
            }
            // active: what is listened to wakes, as a cord into it would (a mic asleep), and
            // sleeps again when it is let go (ADR 0009)
            if let Ok(l) = make_link(core, (on, op), (inn, ip), Linked::Active) {
                self.links.insert((op, ip), l);
            }
        }
    }
}

/// A playing stream of Patchcord's own (`Stream/Output/Audio`), at 48 kHz, its sound worked out on
/// PipeWire's real-time thread: a WAVEMAKER (ADR 0032, mono, `wave::Gen`) or an AMBIENCE (ADR
/// 0034, stereo, `ambience::Gen`). Its VOLUME and MUTE are PipeWire's own on its node, set on the
/// stream. It comes linked and muted (ADR 0035): WirePlumber links it to the default output (and
/// moves it with it), at 50% and MUTE on, so nothing sounds until it is unmuted. It goes when
/// Patchcord does.
struct Player {
    own: OwnStream,
    /// its node's id, once PipeWire has given it
    id: Rc<std::cell::Cell<Option<u32>>>,
    /// what it is (its mark, `patchcord.made`) and its number among those (Wavemaker 2)
    made: &'static str,
    n: u32,
}

/// The lowest number from 1 that isn't one of `used`: a new unit's, among those of its kind there
/// are (a number freed by REMOVE is taken again).
fn lowest_free(used: impl IntoIterator<Item = u32>) -> u32 {
    let used: Vec<u32> = used.into_iter().collect();
    let mut n = 1;
    while used.contains(&n) {
        n += 1;
    }
    n
}

/// Drops the first of `list` that `is`; false when none is.
fn take<T>(list: &mut Vec<T>, is: impl Fn(&T) -> bool) -> bool {
    list.iter().position(is).map(|i| drop(list.remove(i))).is_some()
}

/// A unit's name by its number: the first plain (Wavemaker), the rest numbered (Wavemaker 2).
fn numbered(base: &str, n: u32) -> String {
    if n > 1 { format!("{base} {n}") } else { base.to_owned() }
}

/// Sets a stream of ours' channels' volumes (linear, as PipeWire keeps them) and mute, on the
/// stream itself: a set_param from Patchcord's own proxy to its own node isn't applied (and just
/// after the node came it hung this thread, ADR 0032). `pw_stream_set_control` is called here, not
/// through pipewire-rs's `Stream::set_control`, which leaves out the 0 that ends its arguments (C
/// varargs: PipeWire read on past them).
fn set_stream_mix(stream: &pw::stream::Stream, volumes: &[f32], mute: bool) {
    let mut v: Vec<f32> = volumes.to_vec();
    let mut m = if mute { 1.0f32 } else { 0.0 };
    // SAFETY: a live stream; the volumes and the mute alive for the call, the list ended with 0
    unsafe {
        if v.is_empty() {
            pw::sys::pw_stream_set_control(stream.as_raw_ptr(), spa::sys::SPA_PROP_mute, 1, &mut m, 0u32);
        } else {
            pw::sys::pw_stream_set_control(stream.as_raw_ptr(), spa::sys::SPA_PROP_channelVolumes, v.len() as u32, v.as_mut_ptr(), spa::sys::SPA_PROP_mute, 1u32, &mut m as *mut f32, 0u32);
        }
    }
}

/// What a Player plays: its node's name and description, its mark (`patchcord.made`), its
/// channels.
struct Plays<'a> {
    name: String,
    description: String,
    made: &'static str,
    n: u32,
    channels: &'a [&'a str],
    /// the unit it is part of (`patchcord.unit`: an ON AIR's CLICK, with its input)
    unit: Option<String>,
    /// whether it starts muted (what plays to be heard: ADR 0035; an ON AIR's NOTICE not), and how
    /// loud (linear: 50% for what plays to be heard, 100% for NOTICE)
    muted: bool,
    volume: f32,
}

impl Player {
    /// A player `p`, `render` filling a cycle's samples (its channels interleaved) on the real-time
    /// thread; `came` told its node's id once it has one.
    fn make(core: &pw::core::CoreRc, p: Plays, mut render: impl FnMut(&mut [f32]) + 'static, came: impl Fn(u32) + 'static) -> Result<Player, pw::Error> {
        let props = pw::properties::properties! {
            "media.type" => "Audio",
            "media.category" => "Playback",
            "node.name" => p.name.as_str(),
            "node.description" => p.description.as_str(),
            "media.name" => p.description.as_str(),
            // linked by WirePlumber to the default output, as any app's stream (ADR 0035)
            "node.autoconnect" => "true",
            // WirePlumber gives a stream back the volume, mute and target it had last time (by
            // its app's name): a new one came at 100%, or unmuted, or to where an old one was
            // moved
            "state.restore-props" => "false",
            "state.restore-target" => "false",
            crate::graph::MADE => p.made,
            // not remembered by WirePlumber (its volume, its target): Patchcord's own, made
            // afresh each run, kept out of its memory of programs (ADR 0042)
            "state.restore-props" => "false",
            "state.restore-target" => "false",
        };
        let mut props = props;
        if let Some(u) = &p.unit {
            props.insert(crate::graph::UNIT, u.as_str());
        }
        let stream = pw::stream::StreamRc::new(core.clone(), &p.name, props)?;
        let (muted, start) = (p.muted, p.volume);
        let ch = p.channels.len().max(1);
        let id: Rc<std::cell::Cell<Option<u32>>> = Default::default();
        let listener = stream
            .add_local_listener_with_user_data(())
            .state_changed({
                let id = id.clone();
                move |stream, _, _, new| {
                    if id.get().is_none() && matches!(new, pw::stream::StreamState::Paused | pw::stream::StreamState::Streaming) {
                        let n = stream.node_id();
                        if n != spa::sys::SPA_ID_INVALID {
                            id.set(Some(n));
                            came(n);
                        }
                    }
                }
            })
            .control_info({
                // it starts at 50% and muted (ADR 0035): set once the stream knows it has a volume
                // control (before that a control set is lost; it has no values yet, its channels
                // not yet agreed)
                let mut started = false;
                move |stream, _, control, _| {
                    if !started && control == spa::sys::SPA_PROP_channelVolumes {
                        started = true;
                        set_stream_mix(stream, &[start; 2][..ch.min(2)], muted);
                    }
                }
            })
            .process({
                // (made here: the real-time thread never allocates)
                let mut scratch = vec![0.0f32; 8192 * ch];
                move |stream, _| {
                    let Some(mut buffer) = stream.dequeue_buffer() else { return };
                    let asked = buffer.requested() as usize;
                    let Some(d) = buffer.datas_mut().first_mut() else { return };
                    let n = {
                        let Some(bytes) = d.data() else {
                            *d.chunk_mut().size_mut() = 0;
                            return;
                        };
                        let room = (bytes.len() / 4 / ch).min(scratch.len() / ch);
                        let n = if asked > 0 { asked.min(room) } else { room.min(1024) };
                        render(&mut scratch[..n * ch]);
                        for (i, v) in scratch[..n * ch].iter().enumerate() {
                            bytes[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
                        }
                        n
                    };
                    let c = d.chunk_mut();
                    *c.offset_mut() = 0;
                    *c.stride_mut() = (4 * ch) as i32;
                    *c.size_mut() = (n * ch * 4) as u32;
                }
            })
            .register()?;
        let names: Vec<String> = p.channels.iter().map(|c| (*c).to_owned()).collect();
        let pod = audio_format(&names, Some(crate::dsp::RATE))?;
        let mut params = [spa::pod::Pod::from_bytes(&pod).ok_or(pw::Error::CreationFailed)?];
        stream.connect(spa::utils::Direction::Output, None, pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS | pw::stream::StreamFlags::RT_PROCESS, &mut params)?;
        Ok(Player { own: OwnStream { listener: Some(listener), stream }, id, made: p.made, n: p.n })
    }

    /// A generator of Patchcord's own, the `n`th of its kind (`made`, named `base`): a WAVEMAKER
    /// (ADR 0032) or an AMBIENCE (ADR 0034). Its sound `G` plays what its face sets in `S`
    /// (`run`); `event` tells the app of it once it has its node.
    fn generator<S: Default + 'static, G: Default + 'static>(core: &pw::core::CoreRc, n: u32, events: &Sender, made: &'static str, base: &str, run: fn(&mut G, &S, &mut [f32]), event: fn(u32, Arc<S>) -> Event) -> Result<Player, pw::Error> {
        let shared = Arc::new(S::default());
        let (mut g, sh, events) = (G::default(), shared.clone(), events.clone());
        let p = Plays { name: format!("patchcord.{made}.{n}"), description: numbered(base, n), made, n, channels: &["FL", "FR"], unit: None, muted: true, volume: crate::wave::START_VOLUME };
        Player::make(core, p, move |out| run(&mut g, &sh, out), move |id| events.send(event(id, shared.clone())))
    }
}

/// ON AIR (ADR 0036): a virtual input apps record from as from a microphone, push-to-talk built in.
/// Its input is a virtual source made by PipeWire's server for Patchcord (`support.null-audio-sink`,
/// `Audio/Source/Virtual`, as Easy Effects Source), owned by this client, so it goes when Patchcord
/// does; with `monitor.channel-volumes`, so its own mute and volume (PipeWire's, as any source's)
/// reach what apps record from it, its monitor. Its gate is that monitor's mute (`monitorMute`,
/// apart from its mute: 2026-11-30, tried on a virtual source). Its CLICK is a `Player` of its own,
/// the same unit (`patchcord.unit`).
///
/// A microphone is patched into its input side (`rx`), another null sink but a recording stream
/// (`Stream/Input/Audio`, linked by nobody but the user), its monitor linked into the virtual
/// source (by the app, once their ports are there: `Scene::onair_inner`; by name in the link
/// factory, it made nothing): the two one `node.link-group`, so WirePlumber knows them as a filter and, a Bluetooth
/// headset's microphone patched in while an app records from ON AIR, switches it to its headset
/// profile, as when the app records from it (2026-12-02: one node, it didn't).
struct OnAir {
    /// its input's proxy (dropped, the server takes it away), and the listener telling its id
    _tx_listener: pw::proxy::ProxyListener,
    tx: pw::node::Node,
    /// its input side (its monitor linked into the virtual source by the app: `Scene::onair_inner`)
    _rx: pw::node::Node,
    id: Rc<std::cell::Cell<Option<u32>>>,
    n: u32,
    click: Player,
    clicks: Arc<crate::onair::ClickShared>,
}

impl OnAir {
    /// The `n`th ON AIR: its input (shut: `monitorMute` on as it comes) and its NOTICE.
    fn make(core: &pw::core::CoreRc, n: u32, events: &Sender) -> Result<OnAir, pw::Error> {
        // (as other programs' device lists show it, with no program's name before it: Patchcord's
        // own, so it is plain whose it is)
        let description = numbered("Patchcord On Air", n);
        let short = numbered("On Air", n);
        let unit = format!("onair.{n}");
        let name = format!("patchcord.onair.{n}");
        let props = pw::properties::properties! {
            "factory.name" => "support.null-audio-sink",
            "node.name" => name.as_str(),
            "node.description" => description.as_str(),
            "media.class" => "Audio/Source/Virtual",
            "audio.position" => "FL,FR",
            "node.virtual" => "true",
            "monitor.channel-volumes" => "true",
            "node.link-group" => name.as_str(),
            crate::graph::MADE => crate::graph::ONAIR,
            // not remembered by WirePlumber (its volume, its target): Patchcord's own, made
            // afresh each run, kept out of its memory of programs (ADR 0042)
            "state.restore-props" => "false",
            "state.restore-target" => "false",
            crate::graph::UNIT => unit.as_str(),
        };
        let tx: pw::node::Node = core.create_object("adapter", &props)?;
        // its input side: a recording stream nothing links of itself, in the same link group
        let rx_name = format!("{name}.in");
        let rx_description = format!("{description} Input");
        let rx_props = pw::properties::properties! {
            "factory.name" => "support.null-audio-sink",
            "node.name" => rx_name.as_str(),
            "node.description" => rx_description.as_str(),
            "media.class" => "Stream/Input/Audio",
            "audio.position" => "FL,FR",
            "node.autoconnect" => "false",
            "node.link-group" => name.as_str(),
            crate::graph::MADE => crate::graph::ONAIR_IN,
            // not remembered by WirePlumber (its volume, its target): Patchcord's own, made
            // afresh each run, kept out of its memory of programs (ADR 0042)
            "state.restore-props" => "false",
            "state.restore-target" => "false",
            crate::graph::UNIT => unit.as_str(),
        };
        let rx: pw::node::Node = core.create_object("adapter", &rx_props)?;
        let id: Rc<std::cell::Cell<Option<u32>>> = Default::default();
        let tx_listener = pw::proxy::ProxyT::upcast_ref(&tx)
            .add_listener_local()
            .bound({
                let (id, events) = (id.clone(), events.clone());
                move |n_id| {
                    if id.get().is_none() {
                        id.set(Some(n_id));
                        events.send(Event::OnAir { id: n_id, n });
                    }
                }
            })
            .register();
        // as its mode starts (OPEN: on air; else shut until its key opens it)
        with_pod(monitor_mute_param(crate::onair::START_MODE != 0), |pod| tx.set_param(spa::param::ParamType::Props, 0, pod));
        let clicks = Arc::new(crate::onair::ClickShared::default());
        let mut g = crate::onair::Click::default();
        let sh = clicks.clone();
        let p = Plays { name: format!("patchcord.onair.{n}.notice"), description: format!("{short} — Notice"), made: crate::graph::ONAIR_CLICK, n, channels: &["FL", "FR"], unit: Some(unit), muted: false, volume: 1.0 };
        let click = Player::make(core, p, move |out| g.run_stereo(&sh, out), |_| {})?;
        Ok(OnAir { _tx_listener: tx_listener, tx, _rx: rx, id, n, click, clicks })
    }

    /// The ON AIR whose input is `node`.
    fn find(list: &[OnAir], node: u32) -> Option<&OnAir> {
        list.iter().find(|o| o.id.get() == Some(node))
    }

    /// Its gate opened or shut (and its NOTICE sounds, if it is to).
    fn gate(&self, open: bool, click: bool) {
        with_pod(monitor_mute_param(!open), |pod| self.tx.set_param(spa::param::ParamType::Props, 0, pod));
        if click {
            self.clicks.click(open);
        }
    }
}

/// The props param that mutes a node's monitor (an ON AIR's gate).
fn monitor_mute_param(mute: bool) -> Option<Vec<u8>> {
    props_param(vec![prop(spa::sys::SPA_PROP_monitorMute, spa::pod::Value::Bool(mute))])
}

/// An effect Patchcord runs (DENOISE, ADR 0030; MIMIC): a node of Patchcord's own, made with
/// `pw_filter` (pipewire-rs has no binding for it: the C interface, as the profiler's), its inputs
/// and outputs one port a channel, its sound between them on PipeWire's real-time thread. It goes
/// when Patchcord does.
///
/// Two listeners, each with what it alone touches: the real-time one (`process`: the sound) and
/// the main loop's (`state_changed`: its node's id, once PipeWire gives it, to the app).
struct Effect {
    filter: *mut pw::sys::pw_filter,
    rt: *mut EffectRt,
    main: *mut EffectMain,
    // (where PipeWire keeps the listeners: they stay put until the filter goes)
    _hooks: [Box<spa::sys::spa_hook>; 2],
    /// what it is (its mark, `patchcord.made`) and its number among those (Denoise 2)
    made: &'static str,
    n: u32,
}

/// An effect's sound: DENOISE's (one channel) or MIMIC's (a pair), each boxed (their sizes far
/// apart).
enum EffectDsp {
    Denoise(Box<crate::denoise::Dsp>),
    Mimic(Box<crate::mimic::Dsp>),
}

/// What an effect's face shares with its sound, sent to the app once its node has an id.
#[derive(Clone)]
enum EffectShared {
    Denoise(Arc<crate::denoise::Shared>),
    Mimic(Arc<crate::mimic::Shared>),
}

impl EffectShared {
    fn event(&self, id: u32) -> Event {
        match self {
            EffectShared::Denoise(shared) => Event::Denoise { id, shared: shared.clone() },
            EffectShared::Mimic(shared) => Event::Mimic { id, shared: shared.clone() },
        }
    }
}

/// What the real-time side has: the sound, its ports (in channel order), silence for an input
/// nothing plays into, room for an output PipeWire gives no buffer.
struct EffectRt {
    dsp: EffectDsp,
    ins: Vec<*mut std::ffi::c_void>,
    outs: Vec<*mut std::ffi::c_void>,
    zeros: Vec<f32>,
    spare: Vec<f32>,
}

/// What the main loop's side has.
struct EffectMain {
    filter: *mut pw::sys::pw_filter,
    shared: EffectShared,
    /// its name in errors (DENOISE)
    what: &'static str,
    events: Sender,
    id: Option<u32>,
}

static EFFECT_RT: pw::sys::pw_filter_events = pw::sys::pw_filter_events {
    version: pw::sys::PW_VERSION_FILTER_EVENTS,
    destroy: None,
    state_changed: None,
    io_changed: None,
    param_changed: None,
    add_buffer: None,
    remove_buffer: None,
    process: Some(effect_process),
    drained: None,
    command: None,
};

static EFFECT_MAIN: pw::sys::pw_filter_events = pw::sys::pw_filter_events {
    version: pw::sys::PW_VERSION_FILTER_EVENTS,
    destroy: None,
    state_changed: Some(effect_state),
    io_changed: None,
    param_changed: None,
    add_buffer: None,
    remove_buffer: None,
    process: None,
    drained: None,
    command: None,
};

/// A cycle of an effect's sound, on the real-time thread.
unsafe extern "C" fn effect_process(data: *mut std::ffi::c_void, position: *mut spa::sys::spa_io_position) {
    // SAFETY: `data` is the `EffectRt` given with this listener, alive until the filter goes, and
    // touched by this thread alone; `position` is PipeWire's for this cycle; each port's buffer is
    // its own (no two slices over one)
    unsafe {
        let Some(rt) = (data as *mut EffectRt).as_mut() else { return };
        let Some(pos) = position.as_ref() else { return };
        let n = pos.clock.duration as usize;
        let rate = pos.clock.rate.denom;
        if n == 0 || n > rt.zeros.len() {
            return;
        }
        /// An input port's `n` samples (silence when nothing plays into it).
        unsafe fn input(port: *mut std::ffi::c_void, n: usize, zeros: &[f32]) -> &[f32] {
            // SAFETY: a port of a live filter, in its process; PipeWire's buffer holds `n`
            unsafe {
                let i = pw::sys::pw_filter_get_dsp_buffer(port, n as u32) as *const f32;
                if i.is_null() { &zeros[..n] } else { std::slice::from_raw_parts(i, n) }
            }
        }
        /// An output port's room for `n` samples, if PipeWire gave it some.
        unsafe fn output<'a>(port: *mut std::ffi::c_void, n: usize) -> Option<&'a mut [f32]> {
            // SAFETY: as `input`; each port's buffer its own
            unsafe {
                let o = pw::sys::pw_filter_get_dsp_buffer(port, n as u32) as *mut f32;
                (!o.is_null()).then(|| std::slice::from_raw_parts_mut(o, n))
            }
        }
        match &mut rt.dsp {
            EffectDsp::Denoise(dsp) => {
                let Some(out) = output(rt.outs[0], n) else { return };
                dsp.run(input(rt.ins[0], n, &rt.zeros), out, rate);
            }
            EffectDsp::Mimic(dsp) => {
                // (an output without a buffer: played into the spare room, and lost)
                let (l, r) = (output(rt.outs[0], n), output(rt.outs[1], n));
                let (spare, zeros) = (&mut rt.spare[..n], &rt.zeros);
                let (l, r) = match (l, r) {
                    (Some(l), Some(r)) => (l, r),
                    (Some(l), None) => (l, spare),
                    (None, Some(r)) => (spare, r),
                    (None, None) => return,
                };
                dsp.run([input(rt.ins[0], n, zeros), input(rt.ins[1], n, zeros)], [l, r], rate);
            }
        }
    }
}

/// An effect's state, on the main loop: its node's id to the app once PipeWire has given it.
unsafe extern "C" fn effect_state(data: *mut std::ffi::c_void, _old: pw::sys::pw_filter_state, state: pw::sys::pw_filter_state, error: *const std::ffi::c_char) {
    // SAFETY: `data` is the `EffectMain` given with this listener, alive until the filter goes,
    // touched on the main loop alone; `error` is PipeWire's string or null
    unsafe {
        let Some(m) = (data as *mut EffectMain).as_mut() else { return };
        if state == pw::sys::pw_filter_state_PW_FILTER_STATE_ERROR {
            let why = if error.is_null() { "?".into() } else { std::ffi::CStr::from_ptr(error).to_string_lossy().into_owned() };
            m.events.send(Event::Error(format!("{}: {why}", m.what)));
        }
        if m.id.is_none() && (state == pw::sys::pw_filter_state_PW_FILTER_STATE_PAUSED || state == pw::sys::pw_filter_state_PW_FILTER_STATE_STREAMING) {
            let id = pw::sys::pw_filter_get_node_id(m.filter);
            if id != spa::sys::SPA_ID_INVALID {
                m.id = Some(id);
                m.events.send(m.shared.event(id));
            }
        }
    }
}

impl Effect {
    /// Makes DENOISE number `n` (ADR 0030): rnnoise on one channel. Its id comes later
    /// (`Event::Denoise`).
    fn denoise(core: &pw::core::CoreRc, n: u32, events: &Sender) -> Result<Effect, String> {
        let shared = Arc::new(crate::denoise::Shared::default());
        let dsp = EffectDsp::Denoise(Box::new(crate::denoise::Dsp::new(shared.clone())));
        Effect::make(core, n, events, crate::graph::DENOISE, "Denoise", &["MONO"], dsp, EffectShared::Denoise(shared))
    }

    /// Makes MIMIC number `n`: voice characters on a pair. Its id comes later (`Event::Mimic`).
    fn mimic(core: &pw::core::CoreRc, n: u32, events: &Sender) -> Result<Effect, String> {
        let shared = Arc::new(crate::mimic::Shared::default());
        let dsp = EffectDsp::Mimic(Box::new(crate::mimic::Dsp::new(shared.clone())));
        Effect::make(core, n, events, crate::graph::MIMIC, "Mimic", &["FL", "FR"], dsp, EffectShared::Mimic(shared))
    }

    /// Makes effect `made` number `n` (named `base`, as other programs see it): its node and its
    /// ports in and out, a pair for each of `channels`, connected.
    #[allow(clippy::too_many_arguments)]
    fn make(core: &pw::core::CoreRc, n: u32, events: &Sender, made: &'static str, base: &str, channels: &[&str], dsp: EffectDsp, shared: EffectShared) -> Result<Effect, String> {
        let name = format!("patchcord.{made}.{n}");
        let description = numbered(base, n);
        // a recording stream to WirePlumber in a link group of its own: a filter to it, so a
        // Bluetooth headset goes to its microphone's profile when something records what comes
        // out of it (WirePlumber follows a recording app's link up through filters to the MIC),
        // not merely because it takes the MIC (2026-12-02); linked by nobody but the user (ADR
        // 0030, 0035)
        let props = pw::properties::properties! {
            "media.type" => "Audio",
            "media.class" => "Stream/Input/Audio",
            "node.link-group" => name.as_str(),
            "media.category" => "Filter",
            "media.role" => "DSP",
            "node.autoconnect" => "false",
            "node.name" => name.as_str(),
            "node.description" => description.as_str(),
            "media.name" => description.as_str(),
            crate::graph::MADE => made,
            // not remembered by WirePlumber (its volume, its target): Patchcord's own, made
            // afresh each run, kept out of its memory of programs (ADR 0042)
            "state.restore-props" => "false",
            "state.restore-target" => "false",
        };
        let cname = std::ffi::CString::new(name).map_err(|e| e.to_string())?;
        let what = match made {
            crate::graph::MIMIC => "MIMIC",
            _ => "DENOISE",
        };
        // SAFETY: the core is alive; the filter takes the properties; the listeners' data and
        // hooks are boxed and outlive the filter (`Drop` destroys it first)
        unsafe {
            let filter = pw::sys::pw_filter_new(core.as_raw_ptr(), cname.as_ptr(), props.into_raw());
            if filter.is_null() {
                return Err("PipeWire made no filter".into());
            }
            let port = |dir: spa::sys::spa_direction, name: &str, channel: &str| {
                let props = pw::properties::properties! {
                    "format.dsp" => "32 bit float mono audio",
                    "port.name" => name,
                    "audio.channel" => channel,
                };
                pw::sys::pw_filter_add_port(filter, dir, pw::sys::pw_filter_port_flags_PW_FILTER_PORT_FLAG_MAP_BUFFERS, 8, props.into_raw(), std::ptr::null_mut(), 0)
            };
            let ins: Vec<_> = channels.iter().map(|c| port(spa::sys::SPA_DIRECTION_INPUT, &format!("input_{c}"), c)).collect();
            let outs: Vec<_> = channels.iter().map(|c| port(spa::sys::SPA_DIRECTION_OUTPUT, &format!("output_{c}"), c)).collect();
            let ported = ins.iter().chain(&outs).all(|p| !p.is_null());
            let main = Box::into_raw(Box::new(EffectMain { filter, shared, what, events: events.clone(), id: None }));
            let rt = Box::into_raw(Box::new(EffectRt { dsp, ins, outs, zeros: vec![0.0; 16_384], spare: vec![0.0; 16_384] }));
            let mut hooks: [Box<spa::sys::spa_hook>; 2] = [Box::new(std::mem::zeroed()), Box::new(std::mem::zeroed())];
            pw::sys::pw_filter_add_listener(filter, &mut *hooks[0], &EFFECT_MAIN, main as *mut std::ffi::c_void);
            pw::sys::pw_filter_add_listener(filter, &mut *hooks[1], &EFFECT_RT, rt as *mut std::ffi::c_void);
            let me = Effect { filter, rt, main, _hooks: hooks, made, n };
            if !ported {
                return Err("PipeWire made no ports".into());
            }
            let r = pw::sys::pw_filter_connect(me.filter, pw::sys::pw_filter_flags_PW_FILTER_FLAG_RT_PROCESS, std::ptr::null_mut(), 0);
            if r < 0 {
                return Err(format!("cannot connect it ({r})"));
            }
            Ok(me)
        }
    }

    /// Its node's id, once PipeWire has given it.
    fn id(&self) -> Option<u32> {
        // SAFETY: alive until `Drop`, touched on this (the main) loop alone
        unsafe { (*self.main).id }
    }
}

impl Drop for Effect {
    fn drop(&mut self) {
        // SAFETY: the filter goes first (off the real-time thread, its listeners with it), then
        // what they were given
        unsafe {
            pw::sys::pw_filter_destroy(self.filter);
            drop(Box::from_raw(self.rt));
            drop(Box::from_raw(self.main));
        }
    }
}

/// Binds the profiler `id` (its protocol comes with its module, loaded into our context once, as
/// pw-top does it).
fn start_profiler(context: &pw::context::ContextRc, registry: &pw::registry::RegistryRc, id: u32, loaded: &std::cell::Cell<bool>, events: &Sender) -> Option<Profiler> {
    if !loaded.get() {
        let name = std::ffi::CString::new("libpipewire-module-profiler").expect("name");
        // SAFETY: the context is alive and the name outlives the call
        let m = unsafe { pw::sys::pw_context_load_module(context.as_raw_ptr(), name.as_ptr(), std::ptr::null(), std::ptr::null_mut()) };
        loaded.set(!m.is_null());
    }
    let p = Profiler::bind(registry, id);
    if p.is_none() {
        events.send(Event::Error("cannot start the profiler".into()));
    }
    p
}

/// A POD object as bytes, to send.
fn pod_bytes(obj: spa::pod::Object) -> Option<Vec<u8>> {
    Some(spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &spa::pod::Value::Object(obj)).ok()?.0.into_inner())
}

/// How a link of Patchcord's is made.
enum Linked {
    /// it only listens (a meter): never keeps anything awake
    Passive,
    /// it wakes what it comes from while it is there (the cue, a cord), and goes with Patchcord:
    /// closed, the graph is as it would be without it (ADR 0042)
    Active,
}

/// A cord's link, kept while it is there: a link Patchcord makes lives as long as its proxy
/// (`Linked::Active`), so all go when Patchcord closes. Let go once the server has removed it.
struct Cord {
    _link: pw::link::Link,
    _listener: pw::proxy::ProxyListener,
    gone: Rc<Cell<bool>>,
}

/// Links an output port to an input port: (node, port) each.
fn make_link(core: &pw::core::CoreRc, (on, op): (u32, u32), (inn, ip): (u32, u32), how: Linked) -> Result<pw::link::Link, pw::Error> {
    let mut props = pw::properties::properties! {
        "link.output.node" => on.to_string(),
        "link.output.port" => op.to_string(),
        "link.input.node" => inn.to_string(),
        "link.input.port" => ip.to_string(),
    };
    match how {
        Linked::Passive => props.insert("link.passive", "true"),
        Linked::Active => {}
    }
    core.create_object::<pw::link::Link>("link-factory", &props)
}

/// What a buffer's data holds: its chunk (offset and size), within what is mapped.
fn chunk_bytes(d: &mut spa::buffer::Data) -> Option<&[u8]> {
    let (off, size) = (d.chunk().offset() as usize, d.chunk().size() as usize);
    let bytes = d.data()?;
    let end = off.saturating_add(size).min(bytes.len());
    Some(&bytes[off.min(end)..end])
}

/// A cue stream's state listener: an error marks the cue to be made again.
fn failed(flag: &Rc<std::cell::Cell<bool>>) -> impl Fn(&pw::stream::Stream, &mut (), pw::stream::StreamState, pw::stream::StreamState) + 'static {
    let flag = flag.clone();
    move |_, _, _, new| {
        if matches!(new, pw::stream::StreamState::Error(_)) {
            flag.set(true);
        }
    }
}

/// The format of the cue's streams: 32-bit float stereo (left, right) at 48 kHz.
fn stereo_format() -> Result<Vec<u8>, pw::Error> {
    audio_format(&["FL".into(), "FR".into()], Some(crate::dsp::RATE))
}

/// 32-bit float audio of these channels (by name: MONO, FL, FR…; AUX for the rest), at a rate
/// or at any.
fn audio_format(channels: &[String], rate: Option<u32>) -> Result<Vec<u8>, pw::Error> {
    let mut info = spa::param::audio::AudioInfoRaw::new();
    info.set_format(spa::param::audio::AudioFormat::F32LE);
    info.set_channels(channels.len().max(1) as u32);
    if let Some(r) = rate {
        info.set_rate(r);
    }
    let mut pos = [0u32; 64];
    for (i, c) in channels.iter().enumerate().take(64) {
        // SPA channel positions by name (MONO 2, FL 3, FR 4…); AUX0 4096… for the rest
        pos[i] = channel_id(c).unwrap_or(4096 + i as u32);
    }
    info.set_position(pos);
    let obj = spa::pod::Object { type_: spa::utils::SpaTypes::ObjectParamFormat.as_raw(), id: spa::param::ParamType::EnumFormat.as_raw(), properties: info.into() };
    pod_bytes(obj).ok_or(pw::Error::CreationFailed)
}

/// A node or device bound to keep its info coming: its listener and its proxy, dropped in that
/// order (a struct drops its fields as they are declared). Destroyed, a proxy (or a stream)
/// frees the list its listeners' hooks are linked into, and a hook removed after that writes
/// into freed memory: it corrupted the heap, and something else crashed later, anywhere.
struct Bound {
    _listener: Box<dyn Any>,
    proxy: Box<dyn Any>,
}
/// A meter's stream, its listener and the peaks it measures.
type MeterStream = (pw::stream::StreamRc, pw::stream::StreamListener<()>, Rc<RefCell<Vec<f32>>>);

/// A signal meter: a capture stream, its ports once they exist, and the passive links to them.
struct Meter {
    /// the links to the ports, by (the port measured, its own port), and which ports (global ids)
    /// they were made to; dropped before the stream, whose going takes its links with it on the
    /// server (one made again replaces the one taken away)
    links: HashMap<(u32, u32), pw::link::Link>,
    linked: Vec<u32>,
    /// (the listener before the stream: see `Bound`)
    _listener: pw::stream::StreamListener<()>,
    _stream: pw::stream::StreamRc,
    targets: Vec<(u32, u32)>,
    node: Option<u32>,
    /// our input ports now, by channel (`port.id`): their global ids. A stream's ports can go
    /// and come back with new ids while its format is set up, so this keeps the latest of each.
    ports: BTreeMap<u32, u32>,
    peaks: Rc<RefCell<Vec<f32>>>,
    /// one of its links was taken away (in ENGINE, or by another program): when to see which
    /// are missing, a moment later, and make those again while what it measures is there
    relink: Option<Instant>,
}

impl Meter {
    /// Links its ports, channel by channel, to what it measures, once it has a port for each
    /// (again if they changed). A meter never keeps a device awake: its links are passive.
    fn link(&mut self, core: &pw::core::CoreRc) {
        let Some(me) = self.node else { return };
        let now: Vec<u32> = self.ports.values().copied().collect();
        if now.len() != self.targets.len() || now == self.linked {
            return;
        }
        self.links.clear();
        self.linked = now.clone();
        for (&(tn, tp), &mine) in self.targets.iter().zip(&now) {
            if let Ok(l) = make_link(core, (tn, tp), (me, mine), Linked::Passive) {
                self.links.insert((tp, mine), l);
            }
        }
    }

    /// Makes again the links it should have and hasn't (`have`: every link's output and input
    /// port), leaving the ones there as they are.
    fn mend(&mut self, core: &pw::core::CoreRc, have: &HashMap<u32, (u32, u32)>) {
        let Some(me) = self.node else { return };
        let mine: Vec<u32> = self.ports.values().copied().collect();
        if mine.len() != self.targets.len() {
            return;
        }
        for (&(tn, tp), &p) in self.targets.iter().zip(&mine) {
            if !have.values().any(|&(o, i)| o == tp && i == p)
                && let Ok(l) = make_link(core, (tn, tp), (me, p), Linked::Passive)
            {
                self.links.insert((tp, p), l);
            }
        }
    }
}

/// Keeps a bound object's proxy and its listener, so its info keeps coming.
fn keep(bound: &RefCell<HashMap<u32, Bound>>, id: u32, proxy: impl Any, listener: impl Any) {
    bound.borrow_mut().insert(id, Bound { _listener: Box::new(listener), proxy: Box::new(proxy) });
}

/// A param of a node's, port's or device's, to the inspector if it asked for that object's.
fn send_param(events: &Sender, inspect: &RefCell<std::collections::HashSet<u32>>, id: u32, kind: spa::param::ParamType, index: u32, pod: Option<&spa::pod::Pod>) {
    if let Some(pod) = pod
        && inspect.borrow().contains(&id)
    {
        events.send(Event::Param { id, kind: param_name(kind), index, value: pod_value(pod) });
    }
}

/// An object whose params changed, to be asked for them again on the next tick.
fn mark_stale(stale: &RefCell<Vec<u32>>, id: u32) {
    let mut s = stale.borrow_mut();
    if !s.contains(&id) {
        s.push(id);
    }
}

/// A param's bytes as a pod, given to `f`; false when there are none to give.
fn with_pod(bytes: Option<Vec<u8>>, f: impl FnOnce(&spa::pod::Pod)) -> bool {
    bytes.as_deref().and_then(spa::pod::Pod::from_bytes).map(f).is_some()
}

fn run(events: Sender, cmds: pw::channel::Receiver<Cmd>) {
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None).expect("PipeWire main loop");
    let context = pw::context::ContextRc::new(&mainloop, None).expect("PipeWire context");
    // who Patchcord is to PipeWire, and so to every volume panel: its name, its desktop id and icon
    // (not the binary's name, patchcord)
    let me = pw::properties::properties! {
        "application.name" => "Patchcord",
        "application.id" => "io.github.bewzaalex.patchcord",
        "application.icon-name" => "io.github.bewzaalex.patchcord",
    };
    let core = match context.connect_rc(Some(me)) {
        Ok(core) => core,
        Err(e) => return events.send(Event::Error(format!("cannot connect to PipeWire: {e}"))),
    };
    let registry = core.get_registry_rc().expect("PipeWire registry");

    // bound nodes and devices (proxy and listener), so their info keeps coming
    let bound: Rc<RefCell<HashMap<u32, Bound>>> = Default::default();
    // devices whose profiles changed and app streams whose volume changed, to ask again
    let stale: Rc<RefCell<Vec<u32>>> = Default::default();
    let meters: Rc<RefCell<HashMap<u32, Meter>>> = Default::default();
    // the "default" metadata, to set the default output and input
    let default_md: Rc<std::cell::Cell<Option<u32>>> = Default::default();
    let cue: Rc<RefCell<Cue>> = Default::default();
    // the profiler (bound while ENGINE is open) and the nodes whose params ENGINE asked for
    let profiler_id: Rc<std::cell::Cell<Option<u32>>> = Default::default();
    let profiler: Rc<RefCell<Option<Profiler>>> = Default::default();
    // ENGINE wants the profiler (it may ask before PipeWire has said where it is: it is started
    // when it comes), and whether its module is loaded into our context yet
    let want_profiler: Rc<std::cell::Cell<bool>> = Default::default();
    let profiler_module: Rc<std::cell::Cell<bool>> = Default::default();
    let inspect: Rc<RefCell<std::collections::HashSet<u32>>> = Default::default();
    // the params each node, port and device says it has and can be read (from its info): what
    // the inspector asks for, one kind at a time (asking for all at once, PipeWire refuses)
    let param_ids: Rc<RefCell<HashMap<u32, Vec<spa::param::ParamType>>>> = Default::default();
    // the core's properties, from its info, sent once the registry has added it
    let core_props: Rc<RefCell<Option<Props>>> = Default::default();
    // every link's output and input port, and every port there is: a meter's link gone is made
    // again while what it measures is there
    let link_in: Rc<RefCell<HashMap<u32, (u32, u32)>>> = Default::default();
    let ports_now: Rc<RefCell<std::collections::HashSet<u32>>> = Default::default();

    let _registry_listener = registry
        .add_listener_local()
        .global({
            let events = events.clone();
            let registry = registry.clone();
            let bound = bound.clone();
            let core_props = core_props.clone();
            let param_ids = param_ids.clone();
            let meters = meters.clone();
            let stale = stale.clone();
            let core = core.clone();
            let default_md = default_md.clone();
            let cue = cue.clone();
            let profiler_id = profiler_id.clone();
            let inspect = inspect.clone();
            let link_in = link_in.clone();
            let ports_now = ports_now.clone();
            let context = context.clone();
            let profiler = profiler.clone();
            let want_profiler = want_profiler.clone();
            let profiler_module = profiler_module.clone();
            move |g| {
                // every metadata, for ENGINE; the "settings" one (the clock rate and quantum) and
                // the "default" one (the default output and input) for the panel too
                let md_name = g.props.and_then(|p| p.get("metadata.name"));
                if g.type_ == ObjectType::Metadata
                    && let Ok(md) = registry.bind::<pw::metadata::Metadata, _>(g)
                {
                    if md_name == Some("default") {
                        default_md.set(Some(g.id));
                    }
                    let setting = matches!(md_name, Some("settings" | "default"));
                    let ev = events.clone();
                    let mid = g.id;
                    let l = md
                        .add_listener_local()
                        .property(move |subject, key, ty, value| {
                            if setting && let Some(key) = key {
                                ev.send(Event::Setting { key: key.to_owned(), value: value.unwrap_or("").to_owned() });
                            }
                            ev.send(Event::Meta { id: mid, subject, key: key.map(str::to_owned), ty: ty.map(str::to_owned), value: value.map(str::to_owned) });
                            0
                        })
                        .register();
                    keep(&bound, g.id, md, l);
                }
                if g.type_ == ObjectType::Profiler {
                    profiler_id.set(Some(g.id));
                    if want_profiler.get() && profiler.borrow().is_none() {
                        *profiler.borrow_mut() = start_profiler(&context, &registry, g.id, &profiler_module, &events);
                    }
                }
                let kind = match g.type_ {
                    ObjectType::Device => Kind::Device,
                    ObjectType::Node => Kind::Node,
                    ObjectType::Port => Kind::Port,
                    ObjectType::Link => Kind::Link,
                    ObjectType::Client => Kind::Client,
                    _ => Kind::Other,
                };
                let mut props = info_props(g.props);
                if kind == Kind::Other {
                    props.insert("object.type".into(), g.type_.to_str().to_owned());
                }
                let id = g.id;
                match kind {
                    Kind::Node => {
                        if props.get("node.name").is_some_and(|n| n == CUE_NODE) {
                            cue.borrow_mut().node = Some(id);
                        }
                        if let Some(n) = props.get("node.name").and_then(|n| n.strip_prefix(METER_PREFIX)).and_then(|n| n.parse::<u32>().ok())
                            && let Some(m) = meters.borrow_mut().get_mut(&n)
                        {
                            m.node = Some(id);
                        }
                        if let Ok(node) = registry.bind::<pw::node::Node, _>(g) {
                            let ev = events.clone();
                            // an app that plays or records, or a device's output or input: its volume and
                            // mute, now and whenever they change (a card's real ones are on its routes)
                            // (a virtual source too, `Audio/Source/Virtual`: Easy Effects Source, ON AIR;
                            // without its volume it was no default input to choose)
                            // (not an effect Patchcord runs, DENOISE, MIMIC: a filter, it has no volume
                            // of its own, and asking for it only got PipeWire's "failed")
                            let effect = props.get(crate::graph::MADE).is_some_and(|m| m == crate::graph::DENOISE || m == crate::graph::MIMIC);
                            let app = !effect && props.get("media.class").is_some_and(|c| matches!(c.as_str(), "Stream/Output/Audio" | "Stream/Input/Audio" | "Audio/Sink" | "Audio/Source" | "Audio/Source/Virtual"));
                            let mev = events.clone();
                            let stale = stale.clone();
                            let inspect = inspect.clone();
                            let param_ids = param_ids.clone();
                            let l = node
                                .add_listener_local()
                                .param(move |_, kind, index, _, pod| {
                                    if kind == spa::param::ParamType::Props
                                        && let Some((volumes, mute, volume)) = pod.and_then(mix_of)
                                    {
                                        mev.send(Event::Mix { id, volumes, mute });
                                        if let Some(volume) = volume {
                                            mev.send(Event::NodeVolume { id, volume });
                                        }
                                    }
                                    // the inspector asked for this node's params
                                    send_param(&mev, &inspect, id, kind, index, pod);
                                })
                                .info(move |info| {
                                    if app && info.change_mask().contains(pw::node::NodeChangeMask::PARAMS) && info.params().iter().any(|p| p.id() == spa::param::ParamType::Props) {
                                        mark_stale(&stale, id);
                                    }
                                    let state = match info.state() {
                                        pw::node::NodeState::Running => "running",
                                        pw::node::NodeState::Idle => "idle",
                                        pw::node::NodeState::Suspended => "suspended",
                                        pw::node::NodeState::Creating => "creating",
                                        pw::node::NodeState::Error(_) => "error",
                                    };
                                    ev.send(Event::Info { id, props: info_props(info.props()), state: Some(state) });
                                    let error = match info.state() {
                                        pw::node::NodeState::Error(why) => {
                                            ev.send(Event::Failed { id, why: why.to_owned() });
                                            quoted(why)
                                        }
                                        _ => num("null"),
                                    };
                                    param_ids.borrow_mut().insert(id, readable(info.params()));
                                    ev.send(Event::Fields {
                                        id,
                                        fields: vec![
                                            ("max-input-ports".into(), num(info.max_input_ports())),
                                            ("max-output-ports".into(), num(info.max_output_ports())),
                                            ("change-mask".into(), mask_names(&info.change_mask())),
                                            ("n-input-ports".into(), num(info.n_input_ports())),
                                            ("n-output-ports".into(), num(info.n_output_ports())),
                                            ("state".into(), quoted(state)),
                                            ("error".into(), error),
                                            ("params".into(), params_list(info.params())),
                                        ],
                                    });
                                })
                                .register();
                            if app {
                                node.subscribe_params(&[spa::param::ParamType::Props]);
                            }
                            keep(&bound, id, node, l);
                        }
                    }
                    Kind::Device => {
                        if let Ok(dev) = registry.bind::<pw::device::Device, _>(g) {
                            let ev = events.clone();
                            // its profiles, as they come (one param each) and whenever they change
                            let profiles: RefCell<(BTreeMap<u32, Profile>, Option<u32>)> = Default::default();
                            // its ports, and the ones in use by sink or source
                            let routes: RefCell<(BTreeMap<u32, Route>, BTreeMap<i32, Route>)> = Default::default();
                            let pev = events.clone();
                            let stale = stale.clone();
                            let dinspect = inspect.clone();
                            let dparam_ids = param_ids.clone();
                            let l = dev
                                .add_listener_local()
                                .info(move |info| {
                                    // its profile changed (or what is plugged in): ask again, on the
                                    // next tick (a listener can't reach its own device)
                                    let profile = |p: &spa::param::ParamInfo| matches!(p.id(), spa::param::ParamType::Profile | spa::param::ParamType::EnumProfile | spa::param::ParamType::Route | spa::param::ParamType::EnumRoute);
                                    if info.change_mask().contains(pw::device::DeviceChangeMask::PARAMS) && info.params().iter().any(profile) {
                                        mark_stale(&stale, id);
                                    }
                                    ev.send(Event::Info { id, props: info_props(info.props()), state: None });
                                    dparam_ids.borrow_mut().insert(id, readable(info.params()));
                                    ev.send(Event::Fields { id, fields: vec![("change-mask".into(), mask_names(&info.change_mask())), ("params".into(), params_list(info.params()))] });
                                })
                                .param(move |_, kind, index, _, pod| {
                                    // the inspector asked for this device's params
                                    send_param(&pev, &dinspect, id, kind, index, pod);
                                    if matches!(kind, spa::param::ParamType::EnumRoute | spa::param::ParamType::Route) {
                                        let Some(r) = pod.and_then(route_of) else { return };
                                        let mut s = routes.borrow_mut();
                                        if kind == spa::param::ParamType::EnumRoute {
                                            if index == 0 {
                                                s.0.clear();
                                            }
                                            s.0.insert(r.index, r);
                                        } else {
                                            if index == 0 {
                                                s.1.clear();
                                            }
                                            s.1.insert(r.device.unwrap_or(-1), r);
                                        }
                                        pev.send(Event::Routes { id, all: s.0.values().cloned().collect(), active: s.1.values().cloned().collect() });
                                        return;
                                    }
                                    let Some(p) = pod.and_then(profile_of) else { return };
                                    let mut s = profiles.borrow_mut();
                                    match kind {
                                        spa::param::ParamType::EnumProfile => {
                                            // a new round of the list: what is gone goes
                                            if index == 0 {
                                                s.0.clear();
                                            }
                                            s.0.insert(p.index, p);
                                        }
                                        spa::param::ParamType::Profile => s.1 = Some(p.index),
                                        _ => return,
                                    }
                                    pev.send(Event::Profiles { id, list: s.0.values().cloned().collect(), current: s.1 });
                                })
                                .register();
                            dev.subscribe_params(&[spa::param::ParamType::EnumProfile, spa::param::ParamType::Profile, spa::param::ParamType::EnumRoute, spa::param::ParamType::Route]);
                            keep(&bound, id, dev, l);
                        }
                    }
                    Kind::Port => {
                        // one of our meters' input ports: once each channel has one, link them,
                        // channel by channel, to what they measure (again if they changed)
                        let node: Option<u32> = props.get("node.id").and_then(|n| n.parse().ok());
                        let index: u32 = props.get("port.id").and_then(|n| n.parse().ok()).unwrap_or(0);
                        let input = props.get("port.direction").is_some_and(|d| d == "in");
                        // the cue's ports: once it has them, it is linked
                        {
                            let mut c = cue.borrow_mut();
                            if c.node.is_some() && c.node == node && input {
                                c.inputs.insert(index, id);
                                c.reconcile(&core);
                            }
                        }
                        ports_now.borrow_mut().insert(id);
                        for m in meters.borrow_mut().values_mut() {
                            if m.node.is_some() && m.node == node && input {
                                m.ports.insert(index, id);
                                m.link(&core);
                            }
                        }
                        // its full properties, its direction, and its params when the inspector
                        // asks (ADR 0024)
                        if let Ok(port) = registry.bind::<pw::port::Port, _>(g) {
                            let ev = events.clone();
                            let pev = events.clone();
                            let inspect = inspect.clone();
                            let pparam_ids = param_ids.clone();
                            let l = port
                                .add_listener_local()
                                .info(move |info| {
                                    ev.send(Event::Info { id, props: info_props(info.props()), state: None });
                                    let dir = if info.direction() == spa::utils::Direction::Input { "input" } else { "output" };
                                    pparam_ids.borrow_mut().insert(id, readable(info.params()));
                                    ev.send(Event::Fields { id, fields: vec![("direction".into(), quoted(dir)), ("change-mask".into(), mask_names(&info.change_mask())), ("params".into(), params_list(info.params()))] });
                                })
                                .param(move |_, kind, index, _, pod| send_param(&pev, &inspect, id, kind, index, pod))
                                .register();
                            keep(&bound, id, port, l);
                        }
                    }
                    Kind::Link => {
                        let port = |k: &str| props.get(k).and_then(|p| p.parse::<u32>().ok());
                        if let (Some(o), Some(i)) = (port("link.output.port"), port("link.input.port")) {
                            link_in.borrow_mut().insert(id, (o, i));
                        }
                        // its state (active, paused…) and full properties (passive or not), for ENGINE
                        if let Ok(link) = registry.bind::<pw::link::Link, _>(g) {
                            let ev = events.clone();
                            let l = link
                                .add_listener_local()
                                .info(move |info| {
                                    let state = match info.state() {
                                        pw::link::LinkState::Active => "active",
                                        pw::link::LinkState::Paused => "paused",
                                        pw::link::LinkState::Allocating => "allocating",
                                        pw::link::LinkState::Negotiating => "negotiating",
                                        pw::link::LinkState::Init => "init",
                                        pw::link::LinkState::Unlinked => "unlinked",
                                        pw::link::LinkState::Error(_) => "error",
                                    };
                                    ev.send(Event::Info { id, props: info_props(info.props()), state: Some(state) });
                                    let error = match info.state() {
                                        pw::link::LinkState::Error(why) => {
                                            ev.send(Event::Failed { id, why: why.to_owned() });
                                            quoted(why)
                                        }
                                        _ => num("null"),
                                    };
                                    ev.send(Event::Fields {
                                        id,
                                        fields: vec![
                                            ("output-node-id".into(), num(info.output_node_id())),
                                            ("output-port-id".into(), num(info.output_port_id())),
                                            ("input-node-id".into(), num(info.input_node_id())),
                                            ("input-port-id".into(), num(info.input_port_id())),
                                            ("change-mask".into(), mask_names(&info.change_mask())),
                                            ("state".into(), quoted(state)),
                                            ("error".into(), error),
                                            ("format".into(), info.format().map_or(num("null"), pod_value)),
                                        ],
                                    });
                                })
                                .register();
                            keep(&bound, id, link, l);
                        }
                    }
                    Kind::Client => {
                        // its full properties: the registry gives only its name and socket, not
                        // its process (binary, pid) nor whether it is WirePlumber, which tell
                        // programs apart (graph::Graph::program)
                        if let Ok(client) = registry.bind::<pw::client::Client, _>(g) {
                            let ev = events.clone();
                            let l = client
                                .add_listener_local()
                                .info(move |info| {
                                    ev.send(Event::Info { id, props: info_props(info.props()), state: None });
                                    ev.send(Event::Fields { id, fields: vec![("change-mask".into(), mask_names(&info.change_mask()))] });
                                })
                                .register();
                            keep(&bound, id, client, l);
                        }
                    }
                    Kind::Other => {
                        // a module's and a factory's info (its file and arguments; what it makes):
                        // the registry gives little of them (ADR 0024)
                        if g.type_ == ObjectType::Module
                            && let Ok(module) = registry.bind::<pw::module::Module, _>(g)
                        {
                            let ev = events.clone();
                            let l = module
                                .add_listener_local()
                                .info(move |info| {
                                    ev.send(Event::Info { id, props: info_props(info.props()), state: None });
                                    ev.send(Event::Fields {
                                        id,
                                        fields: vec![("name".into(), quoted(info.name())), ("filename".into(), quoted(info.filename())), ("args".into(), info.args().map_or(num("null"), quoted)), ("change-mask".into(), mask_names(&info.change_mask()))],
                                    });
                                })
                                .register();
                            keep(&bound, id, module, l);
                        }
                        if g.type_ == ObjectType::Factory
                            && let Ok(factory) = registry.bind::<pw::factory::Factory, _>(g)
                        {
                            let ev = events.clone();
                            let l = factory
                                .add_listener_local()
                                .info(move |info| {
                                    ev.send(Event::Info { id, props: info_props(info.props()), state: None });
                                    // SAFETY: the info's own name, a C string while the info lives
                                    let name = unsafe { std::ffi::CStr::from_ptr(info.as_raw().name).to_string_lossy().into_owned() };
                                    ev.send(Event::Fields {
                                        id,
                                        fields: vec![("name".into(), quoted(&name)), ("type".into(), quoted(info.type_().to_str())), ("version".into(), num(info.version())), ("change-mask".into(), mask_names(&info.change_mask()))],
                                    });
                                })
                                .register();
                            keep(&bound, id, factory, l);
                        }
                    }
                }
                let p = g.permissions;
                use pw::permissions::PermissionFlags as P;
                let perms: String = [(P::R, 'r'), (P::W, 'w'), (P::X, 'x'), (P::M, 'm')].iter().map(|(f, c)| if p.contains(*f) { *c } else { '-' }).collect();
                events.send(Event::Object { id, ty: g.type_.to_str().to_owned(), version: g.version, perms });
                events.send(Event::Added { id, kind, props });
                // the core's full properties came with its info, before it was added
                if g.type_ == ObjectType::Core
                    && let Some(p) = core_props.borrow_mut().take()
                {
                    events.send(Event::Info { id, props: p, state: None });
                }
            }
        })
        .global_remove({
            let events = events.clone();
            let bound = bound.clone();
            let param_ids = param_ids.clone();
            let meters = meters.clone();
            let cue = cue.clone();
            let inspect = inspect.clone();
            let link_in = link_in.clone();
            let ports_now = ports_now.clone();
            let profiler_id = profiler_id.clone();
            move |id| {
                bound.borrow_mut().remove(&id);
                param_ids.borrow_mut().remove(&id);
                if profiler_id.get() == Some(id) {
                    profiler_id.set(None);
                }
                ports_now.borrow_mut().remove(&id);
                // a link into a meter gone: the meter is linked again (on the next tick, once
                // what went with it has gone too)
                if let Some((o, p)) = link_in.borrow_mut().remove(&id) {
                    for m in meters.borrow_mut().values_mut().filter(|m| m.ports.values().any(|&q| q == p)) {
                        m.relink = Some(Instant::now() + Duration::from_millis(300));
                    }
                    // one into the cue taken away (in ENGINE, by another program): made again, a
                    // moment later, while it is wanted
                    let mut c = cue.borrow_mut();
                    if c.links.remove(&(o, p)).is_some() {
                        c.relink = Some(Instant::now() + Duration::from_millis(300));
                    }
                }
                // (ids come back: a new node at this one isn't inspected)
                inspect.borrow_mut().remove(&id);
                {
                    let mut c = cue.borrow_mut();
                    c.inputs.retain(|_, p| *p != id);
                    if c.node == Some(id) {
                        c.node = None;
                    }
                }
                // a meter's port gone: it is linked again when a new one comes
                for m in meters.borrow_mut().values_mut() {
                    m.ports.retain(|_, p| *p != id);
                }
                events.send(Event::Removed(id));
            }
        })
        .register();

    // the answer to the first sync arrives after every object that already exists; the answer
    // to a second one, after the full properties of the nodes and devices bound meanwhile
    let pending = Rc::new(RefCell::new((core.sync(0).expect("PipeWire sync"), 0u8)));
    let _core_listener = core
        .add_listener_local()
        .done({
            let events = events.clone();
            let core = core.clone();
            move |id, seq| {
                let mut p = pending.borrow_mut();
                if id != pw::core::PW_ID_CORE || seq != p.0 || p.1 >= 2 {
                    return;
                }
                p.1 += 1;
                if p.1 == 1 {
                    if let Ok(next) = core.sync(0) {
                        p.0 = next;
                    }
                } else {
                    events.send(Event::Synced);
                }
            }
        })
        .error({
            let events = events.clone();
            move |id, _seq, res, message| {
                // the meters' links are made again while PipeWire sets up their ports: a link
                // made a moment too early fails to agree a format, one already gone is destroyed
                // twice, and a meter of a stream not playing can't set its format until it plays;
                // an object gone a moment before it was bound has "no global". Harmless (they are
                // made again, set up once there is sound, or gone); shown only when debugging
                let noise = (res == -2 && (message.starts_with("unknown resource") || message.starts_with("no global"))) || (res == -22 && (message.contains("format") || message.contains("negotiation")));
                if !noise || std::env::var_os("PATCHCORD_DEBUG").is_some() {
                    events.send(Event::Error(format!("object {id}: {message} ({res})")));
                }
            }
        })
        .info({
            let events = events.clone();
            let core_props = core_props.clone();
            move |info| {
                events.send(Event::Version(info.version().to_owned()));
                *core_props.borrow_mut() = info.props().map(props_of);
                events.send(Event::Fields {
                    id: info.id(),
                    fields: vec![
                        ("cookie".into(), num(info.cookie())),
                        ("user-name".into(), quoted(info.user_name())),
                        ("host-name".into(), quoted(info.host_name())),
                        ("version".into(), quoted(info.version())),
                        ("name".into(), quoted(info.name())),
                        ("change-mask".into(), mask_names(&info.change_mask())),
                    ],
                });
            }
        })
        .register();

    // meter levels go out 25 times a second, while there is something to show; devices whose
    // profiles changed are asked for them again
    let quiet = Rc::new(RefCell::new(true));
    let ticks = std::cell::Cell::new(0u32);
    let timer = mainloop.loop_().add_timer({
        let meters = meters.clone();
        let cue = cue.clone();
        let core = core.clone();
        let events = events.clone();
        let bound = bound.clone();
        let profiler = profiler.clone();
        move |_| {
            // a meter whose link was taken away: what is missing linked again, while what it
            // measures is there (gone, the rack measures something else, or nothing)
            let now = Instant::now();
            for m in meters.borrow_mut().values_mut().filter(|m| m.relink.is_some_and(|t| t <= now)) {
                m.relink = None;
                let alive = ports_now.borrow();
                if m.targets.iter().all(|(_, tp)| alive.contains(tp)) && m.ports.values().all(|p| alive.contains(p)) {
                    m.mend(&core, &link_in.borrow());
                }
            }
            // a side of the cue went wrong while something is heard: it is made again
            {
                let mut c = cue.borrow_mut();
                if c.failed.get() && !c.want.is_empty() && c.retried.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
                    c.run(&core, &events);
                }
                if c.relink.is_some_and(|t| t <= now) {
                    c.relink = None;
                    c.reconcile(&core);
                }
            }
            // each driver's cycles of the last half second, averaged, with their peaks (drivers
            // that stopped reporting are left out); then counting starts again
            ticks.set(ticks.get().wrapping_add(1));
            if ticks.get().is_multiple_of(12)
                && let Some(p) = profiler.borrow().as_ref()
            {
                let now = Instant::now();
                let mut l = p.latest.borrow_mut();
                l.retain(|_, (t, _, _)| now.duration_since(*t) < Duration::from_millis(1500));
                events.send(Event::Profile(l.values().map(|(_, d, _)| d.averaged()).collect()));
                for (_, _, open) in l.values_mut() {
                    *open = false;
                }
            }
            for id in std::mem::take(&mut *stale.borrow_mut()) {
                let b = bound.borrow();
                let Some(Bound { proxy, .. }) = b.get(&id) else { continue };
                if let Some(dev) = proxy.downcast_ref::<pw::device::Device>() {
                    for kind in [spa::param::ParamType::EnumProfile, spa::param::ParamType::Profile, spa::param::ParamType::EnumRoute, spa::param::ParamType::Route] {
                        dev.enum_params(0, Some(kind), 0, u32::MAX);
                    }
                } else if let Some(node) = proxy.downcast_ref::<pw::node::Node>() {
                    node.enum_params(0, Some(spa::param::ParamType::Props), 0, u32::MAX);
                }
            }
            let meters = meters.borrow();
            let loud = meters.values().any(|m| m.peaks.borrow().iter().any(|v| *v > 0.0005));
            // one report of silence after the sound stops, then nothing until it comes back
            if loud || !*quiet.borrow() {
                events.send(Event::Levels(meters.iter().map(|(id, m)| (*id, m.peaks.borrow().clone())).collect()));
            }
            for m in meters.values() {
                m.peaks.borrow_mut().fill(0.0);
            }
            *quiet.borrow_mut() = !loud;
        }
    });
    timer.update_timer(Some(Duration::from_millis(40)), Some(Duration::from_millis(40)));

    // the cords' links we made: each lives while its proxy is kept, and goes when Patchcord closes
    let made: RefCell<Vec<Cord>> = Default::default();
    // the WAVEMAKERs and AMBIENCEs there are (ADR 0032, 0034), and the effects (DENOISE, ADR
    // 0030; MIMIC); a new one takes the lowest number its kind has free (Wavemaker 2 again once it
    // is removed)
    let players: RefCell<Vec<Player>> = Default::default();
    let effects: RefCell<Vec<Effect>> = Default::default();
    let free_effect = |effects: &RefCell<Vec<Effect>>, made: &str| lowest_free(effects.borrow().iter().filter(|e| e.made == made).map(|e| e.n));
    let onairs: RefCell<Vec<OnAir>> = Default::default();
    let free_player = |players: &RefCell<Vec<Player>>, made: &str| lowest_free(players.borrow().iter().filter(|p| p.made == made).map(|p| p.n));
    let _commands = cmds.attach(mainloop.loop_(), {
        let mainloop = mainloop.clone();
        move |cmd| match cmd {
            Cmd::Link { out_node, out_port, in_node, in_port } => {
                match make_link(&core, (out_node, out_port), (in_node, in_port), Linked::Active) {
                    Ok(link) => {
                        let mut made = made.borrow_mut();
                        made.retain(|c| !c.gone.get());
                        let gone = Rc::new(Cell::new(false));
                        let _listener = pw::proxy::ProxyT::upcast_ref(&link)
                            .add_listener_local()
                            .removed({
                                let gone = gone.clone();
                                move || gone.set(true)
                            })
                            .register();
                        made.push(Cord { _link: link, _listener, gone });
                    }
                    Err(e) => events.send(Event::Error(format!("cannot create link: {e}"))),
                }
            }
            Cmd::Unlink(id) => {
                registry.destroy_global(id);
            }
            Cmd::Destroy(id) => {
                // an effect (DENOISE, MIMIC) is ours: its filter goes (and its node with it);
                // anything else the server takes away
                // (an ON AIR's input and its NOTICE together)
                let ours = take(&mut effects.borrow_mut(), |x| x.id() == Some(id))
                    || take(&mut players.borrow_mut(), |x| x.id.get() == Some(id))
                    || take(&mut onairs.borrow_mut(), |x| x.id.get() == Some(id) || x.click.id.get() == Some(id));
                if !ours {
                    registry.destroy_global(id);
                }
            }
            Cmd::MakeWave => {
                let n = free_player(&players, crate::graph::WAVEMAKER);
                match Player::generator(&core, n, &events, crate::graph::WAVEMAKER, "Wavemaker", crate::wave::Gen::run, |id, shared| Event::Wave { id, shared }) {
                    Ok(w) => players.borrow_mut().push(w),
                    Err(e) => events.send(Event::Error(format!("cannot make a WAVEMAKER: {e}"))),
                }
            }
            Cmd::MakeAmbience => {
                let n = free_player(&players, crate::graph::AMBIENCE);
                match Player::generator(&core, n, &events, crate::graph::AMBIENCE, "Ambience", crate::ambience::Gen::run, |id, shared| Event::Ambience { id, shared }) {
                    Ok(a) => players.borrow_mut().push(a),
                    Err(e) => events.send(Event::Error(format!("cannot make an AMBIENCE: {e}"))),
                }
            }
            Cmd::MakeOnAir => {
                let n = lowest_free(onairs.borrow().iter().map(|o| o.n));
                match OnAir::make(&core, n, &events) {
                    Ok(o) => onairs.borrow_mut().push(o),
                    Err(e) => events.send(Event::Error(format!("cannot make an ON AIR: {e}"))),
                }
            }
            Cmd::OnAirGate { node, open, click } => {
                if let Some(o) = OnAir::find(&onairs.borrow(), node) {
                    o.gate(open, click);
                }
            }
            Cmd::OnAirSound { node, sound } => {
                if let Some(o) = OnAir::find(&onairs.borrow(), node) {
                    o.clicks.choose(sound);
                }
            }
            Cmd::MakeDenoise => {
                let n = free_effect(&effects, crate::graph::DENOISE);
                match Effect::denoise(&core, n, &events) {
                    Ok(d) => effects.borrow_mut().push(d),
                    Err(e) => events.send(Event::Error(format!("cannot make a DENOISE: {e}"))),
                }
            }
            Cmd::MakeMimic => {
                let n = free_effect(&effects, crate::graph::MIMIC);
                match Effect::mimic(&core, n, &events) {
                    Ok(m) => effects.borrow_mut().push(m),
                    Err(e) => events.send(Event::Error(format!("cannot make a MIMIC: {e}"))),
                }
            }
            Cmd::Meter { id, ports, channels, name } => match meter(&core, id, &channels, &name) {
                Ok((stream, listener, peaks)) => {
                    meters.borrow_mut().insert(id, Meter { _stream: stream, _listener: listener, targets: ports, node: None, ports: BTreeMap::new(), links: HashMap::new(), linked: Vec::new(), peaks, relink: None });
                }
                Err(e) => events.send(Event::Error(format!("cannot start meter: {e}"))),
            },
            Cmd::Unmeter(id) => {
                meters.borrow_mut().remove(&id);
            }
            Cmd::SetProfile { device, index } => {
                let b = bound.borrow();
                let dev = b.get(&device).and_then(|b| b.proxy.downcast_ref::<pw::device::Device>());
                if !dev.is_some_and(|dev| with_pod(profile_param(index), |pod| dev.set_param(spa::param::ParamType::Profile, 0, pod))) {
                    events.send(Event::Error(format!("cannot switch the profile of device {device}")));
                }
            }
            Cmd::SetRoute { device, index, route_device, volumes, mute, latency_ns } => {
                let b = bound.borrow();
                let dev = b.get(&device).and_then(|b| b.proxy.downcast_ref::<pw::device::Device>());
                if !dev.is_some_and(|dev| with_pod(route_param(index, route_device, volumes, mute, latency_ns), |pod| dev.set_param(spa::param::ParamType::Route, 0, pod))) {
                    events.send(Event::Error(format!("cannot set the port of device {device}")));
                }
            }
            Cmd::SetDefault { key, node_name } => {
                let b = bound.borrow();
                match default_md.get().and_then(|id| b.get(&id)).and_then(|b| b.proxy.downcast_ref::<pw::metadata::Metadata>()) {
                    Some(md) => {
                        let name = node_name.replace('\\', "\\\\").replace('"', "\\\"");
                        md.set_property(0, &key, Some("Spa:String:JSON"), Some(&format!("{{\"name\":\"{name}\"}}")));
                    }
                    None => events.send(Event::Error("cannot set the default device".into())),
                }
            }
            Cmd::SetMix { node, volumes, mute, master } => {
                // a WAVEMAKER or an AMBIENCE of ours: on its stream (a set_param from our own proxy to our own
                // node isn't applied, and just after it is made it hung this thread)
                if let Some(w) = players.borrow().iter().find(|w| w.id.get() == Some(node)) {
                    set_stream_mix(&w.own.stream, &volumes, mute);
                    return;
                }
                // (an ON AIR's CLICK too: a stream of ours, ADR 0036; it went the proxy's way, and
                // hung this thread)
                if let Some(o) = onairs.borrow().iter().find(|o| o.click.id.get() == Some(node)) {
                    set_stream_mix(&o.click.own.stream, &volumes, mute);
                    return;
                }
                let b = bound.borrow();
                let n = b.get(&node).and_then(|b| b.proxy.downcast_ref::<pw::node::Node>());
                if !n.is_some_and(|n| with_pod(mix_param(volumes, mute, master), |pod| n.set_param(spa::param::ParamType::Props, 0, pod))) {
                    events.send(Event::Error(format!("cannot set the volume of node {node}")));
                }
            }
            Cmd::Cue { sources, level } => {
                let mut c = cue.borrow_mut();
                if sources.is_empty() {
                    // nothing to hear: its links and its streams go
                    *c = Cue::default();
                    return;
                }
                c.level.store(level.to_bits(), std::sync::atomic::Ordering::Relaxed);
                if c.want != sources
                    && let Some(Ok(mut b)) = c.buf.as_ref().map(|b| b.lock())
                {
                    b.frames.clear();
                    b.playing = false;
                }
                c.want = sources;
                c.run(&core, &events);
            }
            Cmd::Profile(on) => {
                want_profiler.set(on);
                let mut p = profiler.borrow_mut();
                if !on {
                    *p = None;
                } else if p.is_none()
                    && let Some(id) = profiler_id.get()
                {
                    *p = start_profiler(&context, &registry, id, &profiler_module, &events);
                }
            }
            Cmd::Params(id) => {
                // every param it has (no id: all of them)
                let b = bound.borrow();
                let Some(p) = b.get(&id).map(|b| &b.proxy) else { return };
                inspect.borrow_mut().insert(id);
                for kind in param_ids.borrow().get(&id).into_iter().flatten().copied() {
                    if let Some(n) = p.downcast_ref::<pw::node::Node>() {
                        n.enum_params(0, Some(kind), 0, u32::MAX);
                    } else if let Some(n) = p.downcast_ref::<pw::port::Port>() {
                        n.enum_params(0, Some(kind), 0, u32::MAX);
                    } else if let Some(n) = p.downcast_ref::<pw::device::Device>() {
                        n.enum_params(0, Some(kind), 0, u32::MAX);
                    }
                }
            }
            Cmd::Quit => mainloop.quit(),
        }
    });

    mainloop.run();
}

/// PipeWire's profiler, bound while ENGINE is open: each driver's last cycle, as pw-top shows it.
/// pipewire-rs has no binding for it, so it is bound and listened to through the C interface.
struct Profiler {
    proxy: *mut pw::sys::pw_proxy,
    _hook: Box<spa::sys::spa_hook>,
    _events: Box<pw::sys::pw_profiler_events>,
    /// each driver's latest cycle and when it came, by driver
    latest: Box<ProfileLatest>,
}

/// Each driver's cycles since the last report: when the last came, their sum, and whether the
/// sum is still being added to (false: the next cycle starts a new one).
type ProfileLatest = RefCell<BTreeMap<u32, (Instant, DriverTiming, bool)>>;

impl Profiler {
    fn bind(registry: &pw::registry::RegistryRc, id: u32) -> Option<Self> {
        // SAFETY: the registry is alive on this thread; the hook, the events and the data the
        // listener is given are boxed, so they stay put, and live as long as the proxy (Drop
        // destroys the proxy first)
        unsafe {
            let ty: *const std::os::raw::c_char = pw::sys::PW_TYPE_INTERFACE_Profiler.as_ptr().cast();
            let raw: *mut pw::sys::pw_registry = registry.as_raw_ptr();
            let proxy: *mut pw::sys::pw_proxy = spa::spa_interface_call_method!(raw, pw::sys::pw_registry_methods, bind, id, ty, pw::sys::PW_VERSION_PROFILER, 0).cast();
            if proxy.is_null() {
                return None;
            }
            let mut hook: Box<spa::sys::spa_hook> = Box::new(std::mem::zeroed());
            let events = Box::new(pw::sys::pw_profiler_events { version: pw::sys::PW_VERSION_PROFILER_EVENTS, profile: Some(on_profile) });
            let latest: Box<ProfileLatest> = Box::default();
            let hook_ptr: *mut spa::sys::spa_hook = &mut *hook;
            let data: *const ProfileLatest = &*latest;
            spa::spa_interface_call_method!(proxy, pw::sys::pw_profiler_methods, add_listener, hook_ptr.cast(), &*events, data.cast_mut().cast());
            Some(Profiler { proxy, _hook: hook, _events: events, latest })
        }
    }
}

impl Drop for Profiler {
    fn drop(&mut self) {
        // SAFETY: bound by `bind` on this thread, destroyed once; its listener goes with it
        unsafe { pw::sys::pw_proxy_destroy(self.proxy) };
    }
}

unsafe extern "C" fn on_profile(data: *mut std::os::raw::c_void, pod: *const spa::sys::spa_pod) {
    if data.is_null() || pod.is_null() {
        return;
    }
    // SAFETY: `data` is the profiler's boxed `latest`, alive while the proxy is; the pod is valid
    // for the call
    let (latest, pod) = unsafe { (&*(data as *const ProfileLatest), spa::pod::Pod::from_raw(pod)) };
    let now = Instant::now();
    if let Ok(mut l) = latest.try_borrow_mut() {
        for d in timings_of(pod) {
            match l.get_mut(&d.node.id) {
                Some((t, sum, open)) if *open => {
                    sum.add(&d);
                    *t = now;
                }
                _ => {
                    let mut sum = DriverTiming { node: NodeTiming { id: d.node.id, ..Default::default() }, end_ns: 0, end_max_ns: 0, followers: Vec::new(), ..d.clone() };
                    sum.add(&d);
                    l.insert(d.node.id, (now, sum, true));
                }
            }
        }
    }
}

/// The profiler's follower clock block (spa/param/profiler.h: SPA_PROFILER_START_Follower + 2),
/// by its number: PipeWire 1.0's headers, which the release is built with, don't have it.
const PROFILER_FOLLOWER_CLOCK: u32 = 0x20002;

/// A profile: a struct of objects, one per driver: its info (load, xruns), its clock (quantum,
/// rate), its own block and its followers' (see spa/param/profiler.h).
fn timings_of(pod: &spa::pod::Pod) -> Vec<DriverTiming> {
    use spa::pod::Value;
    let Ok((_, v)) = spa::pod::deserialize::PodDeserializer::deserialize_any_from(pod.as_bytes()) else { return Vec::new() };
    let objects = match v {
        Value::Struct(items) => items,
        o @ Value::Object(_) => vec![o],
        _ => return Vec::new(),
    };
    let int = |v: Option<&Value>| match v {
        Some(Value::Int(i)) => *i as i64,
        Some(Value::Long(l)) => *l,
        _ => 0,
    };
    let block = |f: &[Value]| {
        let (signal, awake, finish) = (int(f.get(3)), int(f.get(4)), int(f.get(5)));
        let latency = match f.get(7) {
            Some(Value::Fraction(r)) => (r.num, r.denom),
            _ => (0, 0),
        };
        NodeTiming {
            id: int(f.first()) as u32,
            name: match f.get(1) {
                Some(Value::String(s)) => s.clone(),
                _ => String::new(),
            },
            wait_ns: if signal > 0 && awake >= signal { awake - signal } else { 0 },
            busy_ns: if awake > 0 && finish >= awake { finish - awake } else { 0 },
            latency,
            xruns: int(f.get(8)) as i32,
            signal_ns: signal,
            finish_ns: finish,
            ..Default::default()
        }
    };
    // each block's fields by the names spa/param/profiler.h gives them; one it doesn't name, by its
    // place
    const INFO: &[&str] = &["counter", "cpu_load fast", "cpu_load medium", "cpu_load slow", "xrun-count"];
    const CLOCK: &[&str] = &["clock flags", "clock id", "clock name", "clock nsec", "clock rate", "clock position", "clock duration", "clock delay", "clock rate_diff", "clock next_nsec", "transport_state", "clock cycle", "xrun duration"];
    const DRIVER: &[&str] = &["driver_id", "name", "driver prev_signal", "driver signal", "driver awake", "driver finish", "driver status", "latency", "xrun_count"];
    const FOLLOWER: &[&str] = &["id", "name", "prev_signal", "signal", "awake", "finish", "status", "latency", "xrun_count"];
    const FOLLOWER_CLOCK: &[&str] = &["clock id", "clock name", "clock nsec", "clock rate", "clock position", "clock duration", "clock delay", "clock rate_diff", "clock next_nsec", "transport_state", "clock cycle", "xrun duration"];
    let named = |f: &[Value], names: &[&str]| PVal::Obj(f.iter().enumerate().map(|(i, v)| (names.get(i).map_or_else(|| format!("[{i}]"), |n| (*n).to_owned()), value_of(v, std::ptr::null()))).collect());
    let mut out = Vec::new();
    for o in objects {
        let Value::Object(o) = o else { continue };
        let mut d = DriverTiming::default();
        let mut driver = false;
        let mut raw = Vec::new();
        for p in o.properties {
            let Value::Struct(f) = p.value else { continue };
            match p.key {
                spa::sys::SPA_PROFILER_info => raw.push(("info".to_owned(), named(&f, INFO))),
                spa::sys::SPA_PROFILER_clock => raw.push(("clock".to_owned(), named(&f, CLOCK))),
                spa::sys::SPA_PROFILER_driverBlock => raw.push(("driverBlock".to_owned(), named(&f, DRIVER))),
                _ => {}
            }
            match p.key {
                spa::sys::SPA_PROFILER_info => {
                    d.load = match f.get(1) {
                        Some(Value::Float(x)) => *x,
                        Some(Value::Double(x)) => *x as f32,
                        _ => 0.0,
                    };
                    // (its xruns are counted per node: ENGINE adds them up)
                }
                spa::sys::SPA_PROFILER_clock => {
                    if let Some(Value::Fraction(r)) = f.get(4) {
                        d.rate = r.denom;
                    }
                    d.quantum = int(f.get(6)).max(0) as u64;
                }
                spa::sys::SPA_PROFILER_driverBlock => {
                    d.node = block(&f);
                    driver = true;
                }
                spa::sys::SPA_PROFILER_followerBlock => {
                    let mut b = block(&f);
                    b.raw.push(("followerBlock".to_owned(), named(&f, FOLLOWER)));
                    d.followers.push(b);
                }
                PROFILER_FOLLOWER_CLOCK => {
                    if let Some(b) = d.followers.last_mut() {
                        b.raw.push(("followerClock".to_owned(), named(&f, FOLLOWER_CLOCK)));
                    }
                }
                _ => {}
            }
        }
        if driver {
            d.node.raw = raw;
            // when the last of its nodes finished, from the start of the cycle
            let start = d.node.signal_ns;
            d.end_ns = std::iter::once(&d.node).chain(&d.followers).filter(|n| start > 0 && n.finish_ns >= start).map(|n| n.finish_ns - start).max().unwrap_or(0);
            out.push(d);
        }
    }
    out
}

/// A param (or a link's format) as PipeWire gives it, for ENGINE's inspector (ADR 0024).
pub fn pod_value(pod: &spa::pod::Pod) -> PVal {
    match spa::pod::deserialize::PodDeserializer::deserialize_any_from(pod.as_bytes()) {
        Ok((_, v)) => value_of(&v, std::ptr::null()),
        Err(_) => PVal::Text("(cannot read)".into()),
    }
}

/// The short name of `id` in a SPA type table, if it has one.
fn type_name(table: *const spa::sys::spa_type_info, id: u32) -> Option<String> {
    if table.is_null() {
        return None;
    }
    // SAFETY: the tables are libspa's static ones, ending in a zeroed entry
    unsafe {
        let n = spa::sys::spa_debug_type_find_short_name(table, id);
        (!n.is_null()).then(|| std::ffi::CStr::from_ptr(n).to_string_lossy().into_owned())
    }
}

/// A channel position's id from its short name (MONO, FL, RR…), from libspa's table.
fn channel_id(name: &str) -> Option<u32> {
    // SAFETY: libspa's static table, ending in an entry without a name
    unsafe {
        let mut t = spa::sys::spa_type_audio_channel;
        while !t.is_null() && !(*t).name.is_null() {
            let n = spa::sys::spa_debug_type_short_name((*t).name);
            if !n.is_null() && std::ffi::CStr::from_ptr(n).to_str().is_ok_and(|n| n == name) {
                return Some((*t).type_);
            }
            t = t.add(1);
        }
    }
    None
}

/// A float as pw-dump writes it: always with its decimal point (1.0, not 1).
fn float(f: f64) -> String {
    format!("{f:?}")
}

/// A value as PipeWire gives it (ADR 0024): an object's keys by name (rate, channels,
/// channelVolumes…) in their order, ids by name (audio, raw, F32P), a choice as pw-dump writes it
/// ({ default, min, max }, { default, alt1, alt2… }), a fraction and a rectangle as pw-cli writes
/// them (1/48000, 640x480). `enums`: the table an Id value is named from (the property's own).
fn value_of(v: &spa::pod::Value, enums: *const spa::sys::spa_type_info) -> PVal {
    use spa::pod::{Value, ValueArray as A};
    let t = |s: String| PVal::Text(s);
    let id = |i: u32| type_name(enums, i).unwrap_or_else(|| i.to_string());
    match v {
        Value::Object(o) => {
            // SAFETY: libspa's static type tables
            let props_table = unsafe {
                let t = spa::sys::spa_debug_type_find(spa::sys::spa_types, o.type_);
                if t.is_null() { std::ptr::null() } else { (*t).values }
            };
            let mut keys = Vec::new();
            for p in &o.properties {
                // SAFETY: as above
                let (name, values) = unsafe {
                    let t = if props_table.is_null() { std::ptr::null() } else { spa::sys::spa_debug_type_find(props_table, p.key) };
                    if t.is_null() {
                        (p.key.to_string(), std::ptr::null())
                    } else {
                        let n = spa::sys::spa_debug_type_short_name((*t).name);
                        (if n.is_null() { p.key.to_string() } else { std::ffi::CStr::from_ptr(n).to_string_lossy().into_owned() }, (*t).values)
                    }
                };
                // channel positions are arrays of ids: named from the channel table
                // SAFETY: libspa's static table
                let values = if name == "position" || name == "channelMap" { unsafe { spa::sys::spa_type_audio_channel } } else { values };
                keys.push((name, value_of(&p.value, values)));
            }
            PVal::Obj(keys)
        }
        Value::Struct(items) => PVal::List(items.iter().map(|i| value_of(i, std::ptr::null())).collect()),
        Value::None => t("null".into()),
        Value::Id(i) => t(id(i.0)),
        Value::String(s) => t(format!("{s:?}")),
        Value::Bool(b) => t(b.to_string()),
        Value::Int(i) => t(i.to_string()),
        Value::Long(l) => t(l.to_string()),
        Value::Float(f) => t(float(*f as f64)),
        Value::Double(f) => t(float(*f)),
        Value::Fraction(f) => t(format!("{}/{}", f.num, f.denom)),
        Value::Rectangle(r) => t(format!("{}x{}", r.width, r.height)),
        Value::ValueArray(a) => PVal::List(match a {
            A::None(v) => v.iter().map(|_| t("null".into())).collect(),
            A::Bool(v) => v.iter().map(|x| t(x.to_string())).collect(),
            A::Id(v) => v.iter().map(|x| t(id(x.0))).collect(),
            A::Int(v) => v.iter().map(|x| t(x.to_string())).collect(),
            A::Long(v) => v.iter().map(|x| t(x.to_string())).collect(),
            A::Float(v) => v.iter().map(|x| t(float(*x as f64))).collect(),
            A::Double(v) => v.iter().map(|x| t(float(*x))).collect(),
            A::Rectangle(v) => v.iter().map(|r| t(format!("{}x{}", r.width, r.height))).collect(),
            A::Fraction(v) => v.iter().map(|f| t(format!("{}/{}", f.num, f.denom))).collect(),
            A::Fd(v) => v.iter().map(|f| t(format!("{f:?}"))).collect(),
        }),
        Value::Choice(c) => choice_of(c, enums),
        other => t(format!("{other:?}")),
    }
}

/// A choice as pw-dump writes it: the value alone when there is no choice; else its default and
/// its range ({ default, min, max[, step] }) or its alternatives ({ default, alt1, alt2… }).
fn choice_of(c: &spa::pod::ChoiceValue, enums: *const spa::sys::spa_type_info) -> PVal {
    use spa::pod::ChoiceValue as C;
    use spa::utils::ChoiceEnum as E;
    fn of<T: spa::pod::CanonicalFixedSizedPod>(e: &E<T>, f: &dyn Fn(&T) -> String) -> PVal {
        let o = |kv: Vec<(String, &T)>| PVal::Obj(kv.into_iter().map(|(k, v)| (k, PVal::Text(f(v)))).collect());
        match e {
            E::None(v) => PVal::Text(f(v)),
            E::Range { default, min, max } => o(vec![("default".into(), default), ("min".into(), min), ("max".into(), max)]),
            E::Step { default, min, max, step } => o(vec![("default".into(), default), ("min".into(), min), ("max".into(), max), ("step".into(), step)]),
            E::Enum { default, alternatives } => o(std::iter::once(("default".to_owned(), default)).chain(alternatives.iter().enumerate().map(|(i, a)| (format!("alt{}", i + 1), a))).collect()),
            E::Flags { default, flags } => o(std::iter::once(("default".to_owned(), default)).chain(flags.iter().enumerate().map(|(i, a)| (format!("alt{}", i + 1), a))).collect()),
        }
    }
    match c {
        C::Bool(ch) => of(&ch.1, &|v| v.to_string()),
        C::Int(ch) => of(&ch.1, &|v| v.to_string()),
        C::Long(ch) => of(&ch.1, &|v| v.to_string()),
        C::Float(ch) => of(&ch.1, &|v| float(*v as f64)),
        C::Double(ch) => of(&ch.1, &|v| float(*v)),
        C::Id(ch) => of(&ch.1, &|v| type_name(enums, v.0).unwrap_or_else(|| v.0.to_string())),
        C::Rectangle(ch) => of(&ch.1, &|r| format!("{}x{}", r.width, r.height)),
        C::Fraction(ch) => of(&ch.1, &|f| format!("{}/{}", f.num, f.denom)),
        other => PVal::Text(format!("{other:?}")),
    }
}

/// A passive capture stream with one channel per measured port, not connected to anything:
/// Patchcord links it itself once its ports appear.
fn meter(core: &pw::core::CoreRc, id: u32, channels: &[String], name: &str) -> Result<MeterStream, pw::Error> {
    // (as a desktop's volume panel shows it: Patchcord: Level meter — JLab GO Work 2, Mic)
    let media = if name.is_empty() { "Level meter".to_owned() } else { format!("Level meter — {name}") };
    let props = pw::properties::properties! {
        "media.name" => media.as_str(),
        "media.type" => "Audio",
        "media.category" => "Capture",
        "media.role" => "Production",
        "node.name" => format!("{METER_PREFIX}{id}"),
        "node.description" => "Patchcord signal meter",
        crate::graph::MADE => "meter",
        // not remembered by WirePlumber (its volume, its target): Patchcord's own, made
        // afresh each run, kept out of its memory of programs (ADR 0042)
        "state.restore-props" => "false",
        "state.restore-target" => "false",
        // tells PipeWire (and desktop volume panels) it only watches, like their peak meters
        "stream.monitor" => "true",
        "node.passive" => "true",
        "node.dont-reconnect" => "true",
    };
    let stream = pw::stream::StreamRc::new(core.clone(), &format!("{METER_PREFIX}{id}"), props)?;
    let n = channels.len().max(1);
    let peaks = Rc::new(RefCell::new(vec![0.0f32; n]));
    let listener = stream
        .add_local_listener_with_user_data(())
        .process({
            let peaks = peaks.clone();
            move |stream, _| {
                let Some(mut buffer) = stream.dequeue_buffer() else { return };
                let datas = buffer.datas_mut();
                let Some(d) = datas.first_mut() else { return };
                let Some(bytes) = chunk_bytes(d) else { return };
                let mut pk = peaks.borrow_mut();
                for (i, s) in bytes.chunks_exact(4).enumerate() {
                    let v = f32::from_le_bytes([s[0], s[1], s[2], s[3]]).abs();
                    let c = i % n;
                    if v > pk[c] {
                        pk[c] = v;
                    }
                }
            }
        })
        .register()?;

    let values = audio_format(channels, None)?;
    let mut params = [spa::pod::Pod::from_bytes(&values).ok_or(pw::Error::CreationFailed)?];
    stream.connect(spa::utils::Direction::Input, None, pw::stream::StreamFlags::MAP_BUFFERS, &mut params)?;
    Ok((stream, listener, peaks))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit's number: the lowest free one of its kind, a removed one's taken again.
    #[test]
    fn a_new_unit_takes_the_lowest_free_number() {
        assert_eq!(lowest_free([]), 1);
        assert_eq!(lowest_free([1, 2, 3]), 4);
        assert_eq!(lowest_free([1, 3]), 2);
        assert_eq!(lowest_free([2, 3]), 1);
    }

    #[test]
    fn channels_are_named_from_libspa() {
        assert_eq!([channel_id("MONO"), channel_id("FL"), channel_id("FR"), channel_id("nope")], [Some(2), Some(3), Some(4), None]);
    }

    #[test]
    fn a_route_sent_reads_back_the_same() {
        let bytes = route_param(2, 3, Some(vec![0.25, 0.5]), Some(true), Some(-20_000_000)).expect("serialized");
        let r = route_of(spa::pod::Pod::from_bytes(&bytes).expect("a pod")).expect("a route");
        assert_eq!((r.index, r.device, r.volumes, r.mute, r.latency_ns), (2, Some(3), Some(vec![0.25, 0.5]), true, -20_000_000));
    }

    #[test]
    fn a_volume_sent_reads_back_the_same() {
        let bytes = mix_param(vec![0.6141, 0.1327], true, None).expect("serialized");
        let pod = spa::pod::Pod::from_bytes(&bytes).expect("a pod");
        assert_eq!(mix_of(pod), Some((vec![0.6141, 0.1327], true, None)));
    }
}
