//! PipeWire, on a thread of its own: every object it lists, kept in `pw-dump`'s form and sent
//! on whole each time it changes, so the model (`crate::model::Objects`) sees what PipeWire
//! has, as it has it (UI-ENGINE-SHOWN-05); and what the user asks of it done there: a link made
//! or taken away (BEHAVIOR-ENGINE-LINK-03, 04, BEHAVIOR-ENGINE-UNLINK-01).

use pipewire as pw;
use pw::proxy::{Listener, ProxyT};
use pw::spa::param::ParamType;
use pw::spa::param::format::{MediaSubtype, MediaType};
use pw::spa::param::format_utils::parse_format;
use pw::spa::pod::Pod;
use pw::spa::utils::dict::DictRef;
use pw::types::ObjectType;
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc::Sender;

/// What the PipeWire thread tells the rest of Patchcord.
#[derive(Debug)]
pub enum Update {
    /// An object, whole, as it is now: new, or changed.
    Put(Value),
    /// An object PipeWire no longer lists.
    Remove(u32),
    /// PipeWire can't be reached, or went away.
    Gone(String),
    /// What became of a request: the new link's id when one was made; PipeWire's reason when
    /// it wasn't done.
    Done {
        request: u64,
        result: Result<Option<u32>, String>,
    },
}

/// What Patchcord asks PipeWire to do, each with a number its answer comes back with.
#[derive(Debug)]
pub enum Command {
    /// A link from an output port to an input port. It lingers: it stays when Patchcord closes,
    /// as anything that can live without Patchcord does (P-4).
    Link {
        request: u64,
        output_port: u32,
        input_port: u32,
    },
    /// A link taken away.
    Unlink { request: u64, link: u32 },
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
            let tell = Rc::new(Tell {
                updates,
                wake: Box::new(wake),
            });
            if let Err(e) = run(tell.clone(), receiver) {
                tell.send(Update::Gone(e.to_string()));
            }
        })
        .expect("a thread for PipeWire");
    commands
}

struct Tell {
    updates: Sender<Update>,
    wake: Box<dyn Fn()>,
}

impl Tell {
    fn send(&self, update: Update) {
        if self.updates.send(update).is_ok() {
            (self.wake)();
        }
    }
}

/// A bound object's proxy and what listens to it. The listener comes first, so it is dropped
/// before the proxy it hangs on.
struct Bound {
    _listener: Box<dyn Listener>,
    _proxy: Box<dyn ProxyT>,
}

/// Every object as it is now, in `pw-dump`'s form.
#[derive(Default)]
struct Store {
    objects: HashMap<u32, Value>,
}

impl Store {
    /// Changes an object's info, then sends the whole object on.
    fn change(&mut self, id: u32, tell: &Tell, edit: impl FnOnce(&mut Map<String, Value>)) {
        let Some(object) = self.objects.get_mut(&id) else {
            return;
        };
        if !object["info"].is_object() {
            object["info"] = json!({});
        }
        edit(object["info"].as_object_mut().expect("info is an object"));
        tell.send(Update::Put(object.clone()));
    }
}

fn props(dict: Option<&DictRef>) -> Value {
    let mut map = Map::new();
    for (k, v) in dict.into_iter().flat_map(|d| d.iter()) {
        map.insert(k.to_string(), Value::String(v.to_string()));
    }
    Value::Object(map)
}

/// A format as `pw-dump` writes its media type: `{ "mediaType": "audio", … }`.
fn format_json(pod: &Pod) -> Option<Value> {
    let (t, s) = parse_format(pod).ok()?;
    let media_type = match t {
        MediaType::Audio => "audio",
        MediaType::Video => "video",
        MediaType::Image => "image",
        MediaType::Binary => "binary",
        MediaType::Stream => "stream",
        MediaType::Application => "application",
        _ => "unknown",
    };
    let media_subtype = match s {
        MediaSubtype::Raw => "raw",
        MediaSubtype::Dsp => "dsp",
        MediaSubtype::Control => "control",
        MediaSubtype::Midi => "midi",
        _ => "other",
    };
    Some(json!({ "mediaType": media_type, "mediaSubtype": media_subtype }))
}

fn type_name(t: &ObjectType) -> String {
    format!(
        "PipeWire:Interface:{}",
        t.to_str().rsplit(':').next().unwrap_or("Unknown")
    )
}

fn run(tell: Rc<Tell>, commands: pw::channel::Receiver<Command>) -> Result<(), pw::Error> {
    let main_loop = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&main_loop, None)?;
    let core = context.connect_rc(None)?;
    let registry = core.get_registry_rc()?;

    let store = Rc::new(RefCell::new(Store::default()));
    let bound: Rc<RefCell<HashMap<u32, Bound>>> = Rc::default();

    // links being made, until PipeWire binds them or refuses; unlinks asked, by link
    let making: Rc<RefCell<HashMap<u64, Making>>> = Rc::default();
    let finished: Rc<RefCell<Vec<u64>>> = Rc::default();
    let unlinking: Rc<RefCell<HashMap<u32, u64>>> = Rc::default();

    let main_loop_weak = main_loop.downgrade();
    let (gone, unlinking_e) = (tell.clone(), unlinking.clone());
    let _core_listener = core
        .add_listener_local()
        .error(move |id, _seq, _res, message| {
            if id == 0 {
                gone.send(Update::Gone(message.to_string()));
                if let Some(l) = main_loop_weak.upgrade() {
                    l.quit();
                }
            } else if let Some(request) = unlinking_e.borrow_mut().remove(&id) {
                gone.send(Update::Done {
                    request,
                    result: Err(message.to_string()),
                });
            }
        })
        .register();

    let (core_c, registry_c, store_c, tell_c, making_c, unlinking_c, finished_c) = (
        core.clone(),
        registry.clone(),
        store.clone(),
        tell.clone(),
        making.clone(),
        unlinking.clone(),
        finished.clone(),
    );
    let _commands = commands.attach(main_loop.loop_(), move |command| {
        // proxies of links PipeWire has answered for go now, outside their own calls
        let done: Vec<u64> = finished_c.borrow_mut().drain(..).collect();
        let gone: Vec<Making> = done
            .iter()
            .filter_map(|r| making_c.borrow_mut().remove(r))
            .collect();
        drop(gone);
        match command {
            Command::Link {
                request,
                output_port,
                input_port,
            } => {
                make_link(
                    &core_c,
                    &store_c.borrow(),
                    &tell_c,
                    &making_c,
                    &finished_c,
                    request,
                    output_port,
                    input_port,
                );
            }
            Command::Unlink { request, link } => {
                unlinking_c.borrow_mut().insert(link, request);
                let result = registry_c.destroy_global(link);
                if let Err(e) = result.into_result() {
                    unlinking_c.borrow_mut().remove(&link);
                    tell_c.send(Update::Done {
                        request,
                        result: Err(e.to_string()),
                    });
                }
            }
        }
    });

    let registry_weak = registry.downgrade();
    let (store_g, bound_g, tell_g) = (store.clone(), bound.clone(), tell.clone());
    let (store_r, bound_r, tell_r) = (store.clone(), bound.clone(), tell.clone());
    let _registry_listener = registry
        .add_listener_local()
        .global(move |global| {
            let Some(registry) = registry_weak.upgrade() else {
                return;
            };
            let id = global.id;
            let object = json!({
                "id": id,
                "type": type_name(&global.type_),
                "version": global.version,
                "info": { "props": props(global.props) },
            });
            store_g.borrow_mut().objects.insert(id, object.clone());
            tell_g.send(Update::Put(object));
            if let Some(b) = bind(&registry, global, &store_g, &tell_g) {
                bound_g.borrow_mut().insert(id, b);
            }
        })
        .global_remove(move |id| {
            // taken out first, dropped after: dropping a proxy may call back into PipeWire
            let gone = bound_r.borrow_mut().remove(&id);
            drop(gone);
            store_r.borrow_mut().objects.remove(&id);
            tell_r.send(Update::Remove(id));
            if let Some(request) = unlinking.borrow_mut().remove(&id) {
                tell_r.send(Update::Done {
                    request,
                    result: Ok(None),
                });
            }
        })
        .register();

    main_loop.run();
    Ok(())
}

/// Binds an object PipeWire lists, to hear its info and, for a port, its formats; None for the
/// kinds Engine doesn't need yet. An info event carries only what its change mask names; the
/// rest of it may be empty, so only that is taken.
fn bind(
    registry: &pw::registry::RegistryRc,
    global: &pw::registry::GlobalObject<&DictRef>,
    store: &Rc<RefCell<Store>>,
    tell: &Rc<Tell>,
) -> Option<Bound> {
    let id = global.id;
    let (s, t) = (store.clone(), tell.clone());
    let (proxy, listener): (Box<dyn ProxyT>, Box<dyn Listener>) = match global.type_ {
        ObjectType::Node => {
            let node: pw::node::Node = registry.bind(global).ok()?;
            let listener = node
                .add_listener_local()
                .info(move |info| {
                    let changed = info.change_mask();
                    s.borrow_mut().change(id, &t, |i| {
                        use pw::node::NodeChangeMask as M;
                        let (state, error) = match info.state() {
                            pw::node::NodeState::Error(e) => {
                                ("error", Value::String(e.to_string()))
                            }
                            pw::node::NodeState::Creating => ("creating", Value::Null),
                            pw::node::NodeState::Suspended => ("suspended", Value::Null),
                            pw::node::NodeState::Idle => ("idle", Value::Null),
                            pw::node::NodeState::Running => ("running", Value::Null),
                        };
                        if changed.contains(M::STATE) {
                            i.insert("state".into(), json!(state));
                            i.insert("error".into(), error);
                        }
                        if changed.intersects(M::INPUT_PORTS | M::OUTPUT_PORTS) {
                            i.insert("n-input-ports".into(), json!(info.n_input_ports()));
                            i.insert("n-output-ports".into(), json!(info.n_output_ports()));
                        }
                        if changed.contains(M::PROPS) {
                            i.insert("props".into(), props(info.props()));
                        }
                    })
                })
                .register();
            (Box::new(node), Box::new(listener))
        }
        ObjectType::Port => {
            let port: pw::port::Port = registry.bind(global).ok()?;
            port.subscribe_params(&[ParamType::EnumFormat]);
            let (s2, t2) = (s.clone(), t.clone());
            let listener = port
                .add_listener_local()
                .info(move |info| {
                    let changed = info.change_mask();
                    s.borrow_mut().change(id, &t, |i| {
                        let input = info.direction() == pw::spa::utils::Direction::Input;
                        i.insert(
                            "direction".into(),
                            json!(if input { "input" } else { "output" }),
                        );
                        if changed.contains(pw::port::PortChangeMask::PROPS) {
                            i.insert("props".into(), props(info.props()));
                        }
                    })
                })
                .param(move |_seq, kind, index, _next, pod| {
                    let Some(format) = pod.and_then(format_json) else {
                        return;
                    };
                    if kind != ParamType::EnumFormat {
                        return;
                    }
                    s2.borrow_mut().change(id, &t2, |i| {
                        let params = i.entry("params").or_insert_with(|| json!({}));
                        let list = params
                            .as_object_mut()
                            .expect("params is an object")
                            .entry("EnumFormat")
                            .or_insert_with(|| json!([]));
                        let list = list.as_array_mut().expect("EnumFormat is a list");
                        if index == 0 {
                            list.clear();
                        }
                        list.push(format);
                    })
                })
                .register();
            (Box::new(port), Box::new(listener))
        }
        ObjectType::Link => {
            let link: pw::link::Link = registry.bind(global).ok()?;
            let listener = link
                .add_listener_local()
                .info(move |info| {
                    let changed = info.change_mask();
                    s.borrow_mut().change(id, &t, |i| {
                        use pw::link::LinkChangeMask as M;
                        let (state, error) = match info.state() {
                            pw::link::LinkState::Error(e) => {
                                ("error", Value::String(e.to_string()))
                            }
                            pw::link::LinkState::Unlinked => ("unlinked", Value::Null),
                            pw::link::LinkState::Init => ("init", Value::Null),
                            pw::link::LinkState::Negotiating => ("negotiating", Value::Null),
                            pw::link::LinkState::Allocating => ("allocating", Value::Null),
                            pw::link::LinkState::Paused => ("paused", Value::Null),
                            pw::link::LinkState::Active => ("active", Value::Null),
                        };
                        i.insert("output-node-id".into(), json!(info.output_node_id()));
                        i.insert("output-port-id".into(), json!(info.output_port_id()));
                        i.insert("input-node-id".into(), json!(info.input_node_id()));
                        i.insert("input-port-id".into(), json!(info.input_port_id()));
                        if changed.contains(M::STATE) {
                            i.insert("state".into(), json!(state));
                            i.insert("error".into(), error);
                        }
                        if changed.contains(M::PROPS) {
                            i.insert("props".into(), props(info.props()));
                        }
                    })
                })
                .register();
            (Box::new(link), Box::new(listener))
        }
        ObjectType::Client => {
            let client: pw::client::Client = registry.bind(global).ok()?;
            let listener = client
                .add_listener_local()
                .info(move |info| {
                    if info
                        .change_mask()
                        .contains(pw::client::ClientChangeMask::PROPS)
                    {
                        s.borrow_mut().change(id, &t, |i| {
                            i.insert("props".into(), props(info.props()));
                        })
                    }
                })
                .register();
            (Box::new(client), Box::new(listener))
        }
        ObjectType::Device => {
            let device: pw::device::Device = registry.bind(global).ok()?;
            let listener = device
                .add_listener_local()
                .info(move |info| {
                    if info
                        .change_mask()
                        .contains(pw::device::DeviceChangeMask::PROPS)
                    {
                        s.borrow_mut().change(id, &t, |i| {
                            i.insert("props".into(), props(info.props()));
                        })
                    }
                })
                .register();
            (Box::new(device), Box::new(listener))
        }
        _ => return None,
    };
    Some(Bound {
        _listener: listener,
        _proxy: proxy,
    })
}

/// A link being made: its proxy kept until PipeWire binds it or refuses, and what listens.
struct Making {
    _listener: pw::proxy::ProxyListener,
    _link: pw::link::Link,
}

/// Asks PipeWire for a link through its link factory; the answer comes back as `Done`.
#[allow(clippy::too_many_arguments)]
fn make_link(
    core: &pw::core::CoreRc,
    store: &Store,
    tell: &Rc<Tell>,
    making: &Rc<RefCell<HashMap<u64, Making>>>,
    finished: &Rc<RefCell<Vec<u64>>>,
    request: u64,
    output_port: u32,
    input_port: u32,
) {
    let node_of = |port: u32| {
        store
            .objects
            .get(&port)
            .and_then(|p| p["info"]["props"]["node.id"].as_str().map(str::to_string))
    };
    let (Some(output_node), Some(input_node)) = (node_of(output_port), node_of(input_port)) else {
        tell.send(Update::Done {
            request,
            result: Err("a port is gone".into()),
        });
        return;
    };
    let props = pw::properties::properties! {
        "link.output.port" => output_port.to_string(),
        "link.input.port" => input_port.to_string(),
        "link.output.node" => output_node,
        "link.input.node" => input_node,
        "object.linger" => "true"
    };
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
    let (tell_b, tell_e) = (tell.clone(), tell.clone());
    let (finished_b, finished_e) = (finished.clone(), finished.clone());
    let listener = link
        .upcast_ref()
        .add_listener_local()
        .bound(move |id| {
            tell_b.send(Update::Done {
                request,
                result: Ok(Some(id)),
            });
            finished_b.borrow_mut().push(request);
        })
        .error(move |_seq, _res, message| {
            tell_e.send(Update::Done {
                request,
                result: Err(message.to_string()),
            });
            finished_e.borrow_mut().push(request);
        })
        .register();
    making.borrow_mut().insert(
        request,
        Making {
            _listener: listener,
            _link: link,
        },
    );
}
