//! PipeWire's profiler, read as `pw-top` reads it (UI-ENGINE-UTH-04, 06, UI-ENGINE-AREA-02):
//! for each driver's cycle, its clock, its own times and those of the nodes it runs. The
//! binding has no profiler of its own, so it is bound here through PipeWire's C interface; only
//! a profiler PipeWire already has is read: Patchcord loads none.

use super::pod::{each_pod, header, i32_at, u32_at};
use super::{Shared, Update};
use pipewire as pw;
use pw::spa::sys as spa;
use pw::sys as pws;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ffi::CString;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// A driver's clock in a cycle (`spa_io_clock`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clock {
    pub id: u32,
    pub name: String,
    /// Its rate, as a fraction: 1/48000.
    pub rate: (u32, u32),
    /// How many samples a cycle is: the quantum.
    pub duration: i64,
    /// Whether its transport runs: `SPA_IO_POSITION_STATE_*`, when PipeWire says.
    pub transport: Option<u32>,
}

/// The driver's own counts: how many cycles, its load, its xruns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    pub count: i64,
    pub cpu_load: [f32; 3],
    pub xruns: u32,
}

/// A node's times in a cycle, in nanoseconds: when it was signalled, woke and finished.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub id: u32,
    pub name: String,
    pub prev_signal: i64,
    pub signal: i64,
    pub awake: i64,
    pub finish: i64,
    pub status: i32,
    /// Its latency, as a fraction: quantum/rate.
    pub latency: (u32, u32),
    /// Its xruns, when PipeWire counts them for it.
    pub xruns: Option<u32>,
    /// It runs on its own, not in step (` = ` in `pw-top`).
    pub asynchronous: bool,
}

/// One driver's cycle: its clock and counts, its block, the blocks of the nodes it runs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Point {
    pub info: Info,
    pub clock: Clock,
    pub driver: Block,
    pub followers: Vec<Block>,
}

/// A struct's fields, read one after another by type, as `spa_pod_parse_struct` reads them.
struct Fields<'a> {
    pods: Box<dyn Iterator<Item = (u32, &'a [u8])> + 'a>,
}

impl<'a> Fields<'a> {
    fn of(kind: u32, body: &'a [u8]) -> Option<Fields<'a>> {
        (kind == spa::SPA_TYPE_Struct).then(|| Fields {
            pods: Box::new(each_pod(body)),
        })
    }

    fn next(&mut self, kind: u32) -> Option<&'a [u8]> {
        self.pods.next().filter(|(k, _)| *k == kind).map(|(_, b)| b)
    }

    fn int(&mut self) -> Option<i32> {
        i32_at(self.next(spa::SPA_TYPE_Int)?, 0)
    }

    fn long(&mut self) -> Option<i64> {
        Some(i64::from_ne_bytes(
            self.next(spa::SPA_TYPE_Long)?.get(..8)?.try_into().ok()?,
        ))
    }

    fn float(&mut self) -> Option<f32> {
        Some(f32::from_ne_bytes(
            self.next(spa::SPA_TYPE_Float)?.get(..4)?.try_into().ok()?,
        ))
    }

    fn double(&mut self) -> Option<f64> {
        Some(f64::from_ne_bytes(
            self.next(spa::SPA_TYPE_Double)?.get(..8)?.try_into().ok()?,
        ))
    }

    fn string(&mut self) -> Option<String> {
        let b = self.next(spa::SPA_TYPE_String)?;
        let text = std::ffi::CStr::from_bytes_until_nul(b).ok()?;
        Some(text.to_string_lossy().into_owned())
    }

    fn fraction(&mut self) -> Option<(u32, u32)> {
        let b = self.next(spa::SPA_TYPE_Fraction)?;
        Some((u32_at(b, 0)?, u32_at(b, 4)?))
    }

    fn boolean(&mut self) -> Option<bool> {
        Some(i32_at(self.next(spa::SPA_TYPE_Bool)?, 0)? != 0)
    }
}

fn info(kind: u32, body: &[u8]) -> Option<Info> {
    let mut f = Fields::of(kind, body)?;
    Some(Info {
        count: f.long()?,
        cpu_load: [f.float()?, f.float()?, f.float()?],
        xruns: f.int()? as u32,
    })
}

fn clock(kind: u32, body: &[u8]) -> Option<Clock> {
    let mut f = Fields::of(kind, body)?;
    let _flags = f.int()?;
    let id = f.int()? as u32;
    let name = f.string()?;
    let _nsec = f.long()?;
    let rate = f.fraction()?;
    let _position = f.long()?;
    let duration = f.long()?;
    let _delay = f.long()?;
    let _rate_diff = f.double()?;
    let _next_nsec = f.long()?;
    Some(Clock {
        id,
        name,
        rate,
        duration,
        transport: f.int().map(|t| t as u32),
    })
}

fn block(kind: u32, body: &[u8]) -> Option<Block> {
    let mut f = Fields::of(kind, body)?;
    let mut b = Block {
        id: f.int()? as u32,
        name: f.string()?,
        prev_signal: f.long()?,
        signal: f.long()?,
        awake: f.long()?,
        finish: f.long()?,
        status: f.int()?,
        latency: f.fraction()?,
        ..Block::default()
    };
    b.xruns = f.int().map(|x| x as u32);
    b.asynchronous = f.boolean().unwrap_or(false);
    Some(b)
}

/// A profile as PipeWire sends it: a struct of profiler objects, a driver's cycle each.
pub fn points(pod: &[u8]) -> Vec<Point> {
    let Some((size, kind, body)) = header(pod) else {
        return Vec::new();
    };
    if kind != spa::SPA_TYPE_Struct || body.len() < size {
        return Vec::new();
    }
    let mut found = Vec::new();
    for (kind, object) in each_pod(&body[..size]) {
        if kind != spa::SPA_TYPE_Object || u32_at(object, 0) != Some(spa::SPA_TYPE_OBJECT_Profiler)
        {
            continue;
        }
        let mut point = Point::default();
        let mut whole = true;
        let mut props = object.get(8..).unwrap_or(&[]);
        // each property: its key, its flags, then a POD padded to 8
        while let Some(key) = u32_at(props, 0)
            && let Some((size, kind, rest)) = props.get(8..).and_then(header)
            && let Some(value) = rest.get(..size)
        {
            let read = match key {
                spa::SPA_PROFILER_info => info(kind, value).map(|i| point.info = i),
                spa::SPA_PROFILER_clock => clock(kind, value).map(|c| point.clock = c),
                spa::SPA_PROFILER_driverBlock => block(kind, value).map(|b| point.driver = b),
                spa::SPA_PROFILER_followerBlock => {
                    block(kind, value).map(|b| point.followers.push(b))
                }
                _ => Some(()),
            };
            // a part that can't be read spoils the cycle, as in pw-top; a follower's doesn't
            if read.is_none() && key != spa::SPA_PROFILER_followerBlock {
                whole = false;
                break;
            }
            props = rest.get(size.next_multiple_of(8)..).unwrap_or(&[]);
        }
        if whole && point.driver.id != 0 {
            found.push(point);
        }
    }
    found
}

/// The profiler's protocol, loaded into Patchcord's own connection so it can talk to the
/// profiler PipeWire has, as `pw-top` does; it adds nothing to PipeWire (UI-ENGINE-UTH-04).
/// False when it can't be loaded: PW-TOP then has no figures.
pub(super) fn load_protocol(context: &pw::context::ContextRc) -> bool {
    let Ok(name) = CString::new("libpipewire-module-profiler") else {
        return false;
    };
    // SAFETY: the context is alive; the module it loads is its own, freed with it.
    let module = unsafe {
        pws::pw_context_load_module(
            context.as_raw_ptr(),
            name.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
        )
    };
    !module.is_null()
}

/// The profiler bound: its proxy, and what listens to it, alive until it is dropped.
pub struct Profiler {
    proxy: *mut pws::pw_proxy,
    _hook: Box<spa::spa_hook>,
    _data: Box<Listening>,
}

/// How often the profiler's figures go on to the window: as often as `pw-top` shows them. The
/// profiler sends a driver's every cycle, hundreds a second.
const SEND_EVERY: Duration = Duration::from_secs(1);

/// What the C callback is handed: where to send what it reads, and the latest cycle of each
/// driver since it last sent.
struct Listening {
    shared: Rc<Shared>,
    latest: RefCell<BTreeMap<u32, Point>>,
    sent: Cell<Option<Instant>>,
}

impl Drop for Profiler {
    fn drop(&mut self) {
        // the hook taken off the proxy's list first: destroyed, the proxy lives on until
        // PipeWire answers, its events no longer sent to it (1.6.9 proxy.c:229-233,
        // module-protocol-native.c:1048), but the hook would stay linked there after it goes
        pw::spa::utils::hook::remove(*self._hook);
        // SAFETY: the proxy is ours, made by `bind`, and destroyed once.
        unsafe { pws::pw_proxy_destroy(self.proxy) };
    }
}

unsafe extern "C" fn on_profile(data: *mut std::os::raw::c_void, pod: *const spa::spa_pod) {
    if data.is_null() || pod.is_null() {
        return;
    }
    // SAFETY: `data` is the `Listening` boxed in `bind`, alive while the proxy is; the pod is
    // PipeWire's for the length of this call, its header saying how long it is.
    let listening = unsafe { &*(data as *const Listening) };
    let bytes = unsafe {
        let size = (*pod).size as usize + std::mem::size_of::<spa::spa_pod>();
        std::slice::from_raw_parts(pod as *const u8, size)
    };
    let mut latest = listening.latest.borrow_mut();
    for point in points(bytes) {
        latest.insert(point.driver.id, point);
    }
    let now = Instant::now();
    if listening.sent.get().is_none_or(|t| now - t >= SEND_EVERY) && !latest.is_empty() {
        listening.sent.set(Some(now));
        let points = std::mem::take(&mut *latest).into_values().collect();
        listening.shared.tell.send(Update::Profile(points));
    }
}

static EVENTS: pws::pw_profiler_events = pws::pw_profiler_events {
    version: pws::PW_VERSION_PROFILER_EVENTS,
    profile: Some(on_profile),
};

/// Binds the profiler PipeWire lists as `id`, to hear its profiles.
pub(super) fn bind(
    registry: &pw::registry::RegistryRc,
    id: u32,
    shared: &Rc<Shared>,
) -> Option<Profiler> {
    let type_ = CString::new("PipeWire:Interface:Profiler").ok()?;
    // SAFETY: the registry's own bind method, as the binding calls it for the kinds it knows.
    let proxy: *mut pws::pw_proxy = unsafe {
        pw::spa::spa_interface_call_method!(
            registry.as_raw_ptr(),
            pws::pw_registry_methods,
            bind,
            id,
            type_.as_ptr(),
            pws::PW_VERSION_PROFILER,
            0
        )
    }
    .cast();
    if proxy.is_null() {
        return None;
    }
    // SAFETY: an all-zero spa_hook is a valid one, linked to nothing yet
    let mut hook: Box<spa::spa_hook> = Box::new(unsafe { std::mem::zeroed() });
    let data = Box::new(Listening {
        shared: shared.clone(),
        latest: RefCell::default(),
        sent: Cell::new(None),
    });
    // SAFETY: the proxy is a profiler; the hook, the events and the data outlive it (dropped
    // after it is destroyed).
    unsafe {
        pw::spa::spa_interface_call_method!(
            proxy,
            pws::pw_profiler_methods,
            add_listener,
            (&mut *hook as *mut spa::spa_hook).cast(),
            &EVENTS,
            (&*data as *const Listening).cast_mut().cast()
        );
    }
    Some(Profiler {
        proxy,
        _hook: hook,
        _data: data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pipewire::spa::pod::serialize::PodSerializer;
    use pipewire::spa::pod::{Object, Property, PropertyFlags, Value};
    use pipewire::spa::utils::Fraction;
    use std::io::Cursor;

    fn property(key: u32, fields: Vec<Value>) -> Property {
        Property {
            key,
            flags: PropertyFlags::empty(),
            value: Value::Struct(fields),
        }
    }

    fn block(id: i32, name: &str, times: [i64; 4], more: Vec<Value>) -> Vec<Value> {
        let mut fields = vec![Value::Int(id), Value::String(name.into())];
        fields.extend(times.map(Value::Long));
        fields.push(Value::Int(0));
        fields.push(Value::Fraction(Fraction {
            num: 1024,
            denom: 48000,
        }));
        fields.extend(more);
        fields
    }

    #[test]
    fn a_cycle_read_as_pw_top_reads_it() {
        let cycle = Value::Struct(vec![Value::Object(Object {
            type_: spa::SPA_TYPE_OBJECT_Profiler,
            id: 0,
            properties: vec![
                property(
                    spa::SPA_PROFILER_info,
                    vec![
                        Value::Long(7),
                        Value::Float(0.1),
                        Value::Float(0.2),
                        Value::Float(0.3),
                        Value::Int(3),
                    ],
                ),
                property(
                    spa::SPA_PROFILER_clock,
                    vec![
                        Value::Int(0),
                        Value::Int(47),
                        Value::String("api.alsa.0".into()),
                        Value::Long(1),
                        Value::Fraction(Fraction {
                            num: 1,
                            denom: 48000,
                        }),
                        Value::Long(2),
                        Value::Long(1024),
                        Value::Long(0),
                        Value::Double(1.0),
                        Value::Long(3),
                        Value::Int(2),
                    ],
                ),
                property(
                    spa::SPA_PROFILER_driverBlock,
                    block(47, "sink", [0, 100, 63_700, 74_900], vec![]),
                ),
                property(
                    spa::SPA_PROFILER_followerBlock,
                    block(
                        71,
                        "Firefox",
                        [0, 100, 35_900, 40_100],
                        vec![Value::Int(1), Value::Bool(true)],
                    ),
                ),
            ],
        })]);
        let bytes = PodSerializer::serialize(Cursor::new(Vec::new()), &cycle)
            .unwrap()
            .0
            .into_inner();
        let points = points(&bytes);
        assert_eq!(points.len(), 1);
        let p = &points[0];
        assert_eq!(p.info.xruns, 3);
        assert_eq!(
            (p.clock.rate, p.clock.duration, p.clock.transport),
            ((1, 48000), 1024, Some(2))
        );
        assert_eq!(
            (p.driver.id, p.driver.awake, p.driver.xruns),
            (47, 63_700, None)
        );
        assert_eq!(p.followers.len(), 1);
        let f = &p.followers[0];
        assert_eq!(
            (f.id, f.name.as_str(), f.xruns, f.asynchronous),
            (71, "Firefox", Some(1), true)
        );
    }
}
