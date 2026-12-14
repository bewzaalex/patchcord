//! Binding an object PipeWire lists, to hear what it says of itself: its info, its parameters,
//! a metadata's entries; each written into the object as `pw-dump` writes it. An info event
//! carries only what its change mask names; the rest of it may be empty, so only that is taken.

use super::params::Changed;
use super::{Shared, pod, spelling};
use pipewire as pw;
use pw::proxy::Listener;
use pw::registry::{GlobalObject, RegistryRc};
use pw::spa::param::{ParamInfo, ParamType};
use pw::spa::utils::dict::DictRef;
use pw::types::ObjectType;
use serde_json::{Map, Value, json};
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

/// A bound object's proxy and what listens to it. The listener comes first, so it is dropped
/// before the proxy it hangs on.
pub struct Bound {
    _listener: Box<dyn Listener>,
    _proxy: Rc<dyn Any>,
}

impl Bound {
    fn new(listener: impl Listener + 'static, proxy: Rc<dyn Any>) -> Bound {
        Bound {
            _listener: Box::new(listener),
            _proxy: proxy,
        }
    }

    /// Its proxy, as the kind it is: a device's to set a parameter on, a metadata's to set an
    /// entry in (INTEGRATION-PIPEWIRE-WRITE-01).
    pub fn proxy<T: 'static>(&self) -> Option<Rc<T>> {
        self._proxy.clone().downcast::<T>().ok()
    }
}

/// Binds an object of a kind that says more of itself than the registry does; None for the
/// others (a profiler, bound only when wanted, in mod.rs; a security context), which are listed
/// only.
pub fn bind(
    registry: &RegistryRc,
    global: &GlobalObject<&DictRef>,
    shared: &Rc<Shared>,
) -> Option<Bound> {
    match global.type_ {
        ObjectType::Node => node(registry.bind(global).ok()?, global.id, shared),
        ObjectType::Port => port(registry.bind(global).ok()?, global.id, shared),
        ObjectType::Link => link(registry.bind(global).ok()?, global.id, shared),
        ObjectType::Device => device(registry.bind(global).ok()?, global.id, shared),
        ObjectType::Client => client(registry.bind(global).ok()?, global.id, shared),
        ObjectType::Module => module(registry.bind(global).ok()?, global.id, shared),
        ObjectType::Factory => factory(registry.bind(global).ok()?, global.id, shared),
        ObjectType::Metadata => metadata(registry.bind(global).ok()?, global.id, shared),
        _ => None,
    }
}

/// An object's parameters as its info lists them: every one listed is there, those that
/// changed and can't be read emptied; those that changed and can be read are returned, to be
/// asked for again.
/// Until a new list comes whole, the old one stays.
fn list_params(
    changed: Vec<Changed>,
    infos: &[ParamInfo],
    info: &mut Map<String, Value>,
) -> Vec<u32> {
    let old = info
        .shift_remove("params")
        .and_then(|p| match p {
            Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default();
    let mut params = Map::new();
    for p in infos {
        let name = pod::param_name(p.id().as_raw());
        let unreadable = changed
            .iter()
            .any(|c| c.id == p.id().as_raw() && !c.readable);
        let values = match old.get(&name) {
            Some(v) if !unreadable => v.clone(),
            _ => json!([]),
        };
        params.insert(name, values);
    }
    info.insert("params".into(), Value::Object(params));
    changed
        .into_iter()
        .filter(|c| c.readable)
        .map(|c| c.id)
        .collect()
}

/// Asks for parameters again, then syncs: when the sync is done, they have all come.
fn ask_params(shared: &Shared, id: u32, ids: &[u32], enum_params: impl Fn(ParamType)) {
    if ids.is_empty() {
        return;
    }
    for p in ids {
        enum_params(ParamType::from_raw(*p));
    }
    let Ok(sync) = shared.core.sync(0) else {
        return;
    };
    let mut store = shared.store.borrow_mut();
    for p in ids {
        store.params.ask(id, *p, sync.raw());
    }
}

/// One value of a parameter that was asked for.
fn arrived(shared: &Shared, id: u32, param: ParamType, pod: Option<&pw::spa::pod::Pod>) {
    if let Some(pod) = pod {
        shared
            .store
            .borrow_mut()
            .params
            .arrived(id, param.as_raw(), pod.as_bytes());
    }
}

/// What every info event of a node, a port or a device does: in its info, what `before` writes,
/// its change mask as `pw-dump` writes it by `mask`, what `after` writes, and, where its
/// parameters changed (`params`), their list again. The parameters to ask PipeWire for.
fn info_changed(
    shared: &Shared,
    id: u32,
    (bits, mask): (u64, &[(&str, u64)]),
    params: Option<&[ParamInfo]>,
    before: impl FnOnce(&mut Map<String, Value>),
    after: impl FnOnce(&mut Map<String, Value>),
) -> Vec<u32> {
    let changed = params.map(|p| shared.store.borrow_mut().params.changed(id, p));
    let mut ask = Vec::new();
    shared.store.borrow_mut().change(id, &shared.tell, |i| {
        before(i);
        i.insert("change-mask".into(), spelling::flags(bits, mask));
        after(i);
        if let (Some(changed), Some(infos)) = (changed, params) {
            ask = list_params(changed, infos, i);
        }
    });
    ask
}

fn node(node: pw::node::Node, id: u32, shared: &Rc<Shared>) -> Option<Bound> {
    let node = Rc::new(node);
    let (for_info, for_params, weak) = (shared.clone(), shared.clone(), Rc::downgrade(&node));
    let listener = node
        .add_listener_local()
        .info(move |info| {
            use pw::node::NodeChangeMask as M;
            let changed = info.change_mask();
            if changed.contains(M::STATE) {
                for_info.graph_changed();
            }
            let mask = [
                ("input-ports", M::INPUT_PORTS.bits()),
                ("output-ports", M::OUTPUT_PORTS.bits()),
                ("state", M::STATE.bits()),
                ("props", M::PROPS.bits()),
                ("params", M::PARAMS.bits()),
            ];
            let params = changed.contains(M::PARAMS).then(|| info.params());
            let ask = info_changed(
                &for_info,
                id,
                (changed.bits(), &mask),
                params,
                |_| {},
                |i| node_fields(info, changed, i),
            );
            if let Some(node) = weak.upgrade() {
                ask_params(&for_info, id, &ask, |p| {
                    node.enum_params(0, Some(p), 0, u32::MAX)
                });
            }
        })
        .param(move |_seq, param, _index, _next, pod| arrived(&for_params, id, param, pod))
        .register();
    Some(Bound::new(listener, node))
}

/// A node's info, the fields its change mask names, as `pw-dump` writes them; its change mask
/// and parameters are the caller's.
fn node_fields(
    info: &pw::node::NodeInfoRef,
    changed: pw::node::NodeChangeMask,
    i: &mut Map<String, Value>,
) {
    use pw::node::NodeChangeMask as M;
    i.insert("max-input-ports".into(), json!(info.max_input_ports()));
    i.insert("max-output-ports".into(), json!(info.max_output_ports()));
    if changed.intersects(M::INPUT_PORTS | M::OUTPUT_PORTS) {
        i.insert("n-input-ports".into(), json!(info.n_input_ports()));
        i.insert("n-output-ports".into(), json!(info.n_output_ports()));
    }
    if changed.contains(M::STATE) {
        let (state, error) = match info.state() {
            pw::node::NodeState::Error(e) => ("error", json!(e)),
            pw::node::NodeState::Creating => ("creating", Value::Null),
            pw::node::NodeState::Suspended => ("suspended", Value::Null),
            pw::node::NodeState::Idle => ("idle", Value::Null),
            pw::node::NodeState::Running => ("running", Value::Null),
        };
        i.insert("state".into(), json!(state));
        i.insert("error".into(), error);
    }
    if changed.contains(M::PROPS) {
        i.insert("props".into(), spelling::dict(info.props()));
    }
}

/// A node, or a link (`link`), read again: bound anew, PipeWire sends its info whole, as it is
/// now. Where it differs from what PipeWire told before, what it changed without telling, it is
/// taken and said as corrected (INTEGRATION-PIPEWIRE-READ-01, 02). Its parameters are not read
/// again. Its first info read, it is marked `done`, to be let go: kept, it would bring every
/// later info of it a second time.
pub fn read_again(
    registry: &RegistryRc,
    id: u32,
    link: bool,
    shared: &Rc<Shared>,
    done: &Rc<RefCell<Vec<u32>>>,
) -> Option<Bound> {
    let global = GlobalObject {
        id,
        permissions: pw::permissions::PermissionFlags::empty(),
        type_: if link {
            ObjectType::Link
        } else {
            ObjectType::Node
        },
        version: 0,
        props: None::<&DictRef>,
    };
    // its first info written over what Patchcord has; differing, said as corrected
    let take = {
        let (s, read, done) = (shared.clone(), std::cell::Cell::new(false), done.clone());
        move |write: &dyn Fn(&mut Map<String, Value>)| {
            if read.replace(true) {
                return;
            }
            done.borrow_mut().push(id);
            let mut store = s.store.borrow_mut();
            let Some(object) = store.objects.get_mut(&id) else {
                return;
            };
            let before = object.clone();
            if let Some(i) = object["info"].as_object_mut() {
                write(i);
            }
            if let Some(event) = super::events::corrected(&before, object) {
                s.tell.send(super::Update::Put(object.clone()));
                s.tell.send(super::Update::Event(event));
            }
        }
    };
    if link {
        // its state and error, which PipeWire changes untold as an end's node suspends
        let link: pw::link::Link = registry.bind(&global).ok()?;
        let link = Rc::new(link);
        let listener = link
            .add_listener_local()
            .info(move |info| take(&|i| link_state(info, i)))
            .register();
        return Some(Bound::new(listener, link));
    }
    let node: pw::node::Node = registry.bind(&global).ok()?;
    let node = Rc::new(node);
    let listener = node
        .add_listener_local()
        .info(move |info| take(&|i| node_fields(info, pw::node::NodeChangeMask::all(), i)))
        .register();
    Some(Bound::new(listener, node))
}

fn port(port: pw::port::Port, id: u32, shared: &Rc<Shared>) -> Option<Bound> {
    let port = Rc::new(port);
    let (for_info, for_params, weak) = (shared.clone(), shared.clone(), Rc::downgrade(&port));
    let listener = port
        .add_listener_local()
        .info(move |info| {
            use pw::port::PortChangeMask as M;
            let changed = info.change_mask();
            let mask = [("props", M::PROPS.bits()), ("params", M::PARAMS.bits())];
            let params = changed.contains(M::PARAMS).then(|| info.params());
            // its direction first, as `pw-dump` writes it
            let direction = |i: &mut Map<String, Value>| {
                let input = info.direction() == pw::spa::utils::Direction::Input;
                i.insert(
                    "direction".into(),
                    json!(if input { "input" } else { "output" }),
                );
            };
            let props = |i: &mut Map<String, Value>| {
                if changed.contains(M::PROPS) {
                    i.insert("props".into(), spelling::dict(info.props()));
                }
            };
            let ask = info_changed(
                &for_info,
                id,
                (changed.bits(), &mask),
                params,
                direction,
                props,
            );
            if let Some(port) = weak.upgrade() {
                ask_params(&for_info, id, &ask, |p| {
                    port.enum_params(0, Some(p), 0, u32::MAX)
                });
            }
        })
        .param(move |_seq, param, _index, _next, pod| arrived(&for_params, id, param, pod))
        .register();
    Some(Bound::new(listener, port))
}

fn device(device: pw::device::Device, id: u32, shared: &Rc<Shared>) -> Option<Bound> {
    let device = Rc::new(device);
    let (for_info, for_params, weak) = (shared.clone(), shared.clone(), Rc::downgrade(&device));
    let listener = device
        .add_listener_local()
        .info(move |info| {
            use pw::device::DeviceChangeMask as M;
            let changed = info.change_mask();
            let mask = [("props", M::PROPS.bits()), ("params", M::PARAMS.bits())];
            let params = changed.contains(M::PARAMS).then(|| info.params());
            let props = |i: &mut Map<String, Value>| {
                if changed.contains(M::PROPS) {
                    i.insert("props".into(), spelling::dict(info.props()));
                }
            };
            let ask = info_changed(
                &for_info,
                id,
                (changed.bits(), &mask),
                params,
                |_| {},
                props,
            );
            if let Some(device) = weak.upgrade() {
                ask_params(&for_info, id, &ask, |p| {
                    device.enum_params(0, Some(p), 0, u32::MAX)
                });
            }
        })
        .param(move |_seq, param, _index, _next, pod| arrived(&for_params, id, param, pod))
        .register();
    Some(Bound::new(listener, device))
}

/// A link's `state` and `error`, as `pw-dump` writes them.
fn link_state(info: &pw::link::LinkInfoRef, i: &mut Map<String, Value>) {
    let (state, error) = match info.state() {
        pw::link::LinkState::Error(e) => ("error", json!(e)),
        pw::link::LinkState::Unlinked => ("unlinked", Value::Null),
        pw::link::LinkState::Init => ("init", Value::Null),
        pw::link::LinkState::Negotiating => ("negotiating", Value::Null),
        pw::link::LinkState::Allocating => ("allocating", Value::Null),
        pw::link::LinkState::Paused => ("paused", Value::Null),
        pw::link::LinkState::Active => ("active", Value::Null),
    };
    i.insert("state".into(), json!(state));
    i.insert("error".into(), error);
}

fn link(link: pw::link::Link, id: u32, shared: &Rc<Shared>) -> Option<Bound> {
    let s = shared.clone();
    let listener = link
        .add_listener_local()
        .info(move |info| {
            use pw::link::LinkChangeMask as M;
            let changed = info.change_mask();
            if changed.contains(M::STATE) {
                s.graph_changed();
            }
            s.store.borrow_mut().change(id, &s.tell, |i| {
                i.insert("output-node-id".into(), json!(info.output_node_id()));
                i.insert("output-port-id".into(), json!(info.output_port_id()));
                i.insert("input-node-id".into(), json!(info.input_node_id()));
                i.insert("input-port-id".into(), json!(info.input_port_id()));
                i.insert(
                    "change-mask".into(),
                    spelling::flags(
                        changed.bits(),
                        &[
                            ("state", M::STATE.bits()),
                            ("format", M::FORMAT.bits()),
                            ("props", M::PROPS.bits()),
                        ],
                    ),
                );
                if changed.contains(M::STATE) {
                    link_state(info, i);
                }
                if changed.contains(M::FORMAT) {
                    let format = info
                        .format()
                        .map_or(Value::Null, |f| pod::to_json(f.as_bytes()));
                    i.insert("format".into(), format);
                }
                if changed.contains(M::PROPS) {
                    i.insert("props".into(), spelling::dict(info.props()));
                }
            })
        })
        .register();
    Some(Bound::new(listener, Rc::new(link)))
}

fn client(client: pw::client::Client, id: u32, shared: &Rc<Shared>) -> Option<Bound> {
    let s = shared.clone();
    let listener = client
        .add_listener_local()
        .info(move |info| {
            use pw::client::ClientChangeMask as M;
            let changed = info.change_mask();
            s.store.borrow_mut().change(id, &s.tell, |i| {
                i.insert(
                    "change-mask".into(),
                    spelling::flags(changed.bits(), &[("props", M::PROPS.bits())]),
                );
                if changed.contains(M::PROPS) {
                    i.insert("props".into(), spelling::dict(info.props()));
                }
            })
        })
        .register();
    Some(Bound::new(listener, Rc::new(client)))
}

fn module(module: pw::module::Module, id: u32, shared: &Rc<Shared>) -> Option<Bound> {
    let s = shared.clone();
    let listener = module
        .add_listener_local()
        .info(move |info| {
            use pw::module::ModuleChangeMask as M;
            let changed = info.change_mask();
            s.store.borrow_mut().change(id, &s.tell, |i| {
                // read from PipeWire's own fields: the binding's `filename()` gives the name
                let raw = info.as_raw();
                i.insert("name".into(), text(raw.name));
                i.insert("filename".into(), text(raw.filename));
                i.insert("args".into(), spelling::simple(info.args()));
                i.insert(
                    "change-mask".into(),
                    spelling::flags(changed.bits(), &[("props", M::PROPS.bits())]),
                );
                if changed.contains(M::PROPS) {
                    i.insert("props".into(), spelling::dict(info.props()));
                }
            })
        })
        .register();
    Some(Bound::new(listener, Rc::new(module)))
}

/// A C string of PipeWire's, or null where it gives none.
fn text(raw: *const std::os::raw::c_char) -> Value {
    if raw.is_null() {
        return Value::Null;
    }
    // SAFETY: PipeWire's info strings are 0-terminated and live through the event.
    let s = unsafe { std::ffi::CStr::from_ptr(raw) };
    Value::String(s.to_string_lossy().into_owned())
}

fn factory(factory: pw::factory::Factory, id: u32, shared: &Rc<Shared>) -> Option<Bound> {
    let s = shared.clone();
    let listener = factory
        .add_listener_local()
        .info(move |info| {
            use pw::factory::FactoryChangeMask as M;
            let changed = info.change_mask();
            let raw = info.as_raw();
            s.store.borrow_mut().change(id, &s.tell, |i| {
                i.insert("name".into(), text(raw.name));
                i.insert("type".into(), text(raw.type_));
                i.insert("version".into(), json!(info.version()));
                i.insert(
                    "change-mask".into(),
                    spelling::flags(changed.bits(), &[("props", M::PROPS.bits())]),
                );
                if changed.contains(M::PROPS) {
                    i.insert("props".into(), spelling::dict(info.props()));
                }
            })
        })
        .register();
    Some(Bound::new(listener, Rc::new(factory)))
}

/// A metadata entry, as PipeWire sets it.
struct Entry {
    subject: u32,
    key: String,
    kind: Option<String>,
    value: String,
}

/// A metadata's entries, in the order they were set; one set again goes to the end, as in
/// `pw-dump`.
fn metadata(metadata: pw::metadata::Metadata, id: u32, shared: &Rc<Shared>) -> Option<Bound> {
    let s = shared.clone();
    let entries: RefCell<Vec<Entry>> = RefCell::default();
    let listener = metadata
        .add_listener_local()
        .property(move |subject, key, kind, value| {
            let mut entries = entries.borrow_mut();
            // a key of none takes every entry of the subject away
            entries.retain(|e| e.subject != subject || key.is_some_and(|k| k != e.key));
            if let (Some(key), Some(value)) = (key, value) {
                entries.push(Entry {
                    subject,
                    key: key.to_string(),
                    kind: kind.map(str::to_string),
                    value: value.to_string(),
                });
            }
            let list: Vec<Value> = entries
                .iter()
                .map(|e| {
                    json!({
                        "subject": e.subject,
                        "key": spelling::simple(Some(&e.key)),
                        "type": spelling::simple(e.kind.as_deref()),
                        "value": spelling::metadata_value(e.kind.as_deref(), &e.value),
                    })
                })
                .collect();
            s.store
                .borrow_mut()
                .edit(id, &s.tell, |o| o["metadata"] = Value::Array(list));
            0
        })
        .register();
    // its first entries come before this sync is done: they are its coming, not changes
    if let Ok(sync) = shared.core.sync(0) {
        shared.store.borrow_mut().quiet.insert(id, sync.raw());
    }
    Some(Bound::new(listener, Rc::new(metadata)))
}
