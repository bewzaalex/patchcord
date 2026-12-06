//! Small made-up graphs in `pw-dump`'s form, for the tests (P-6: nothing real in them).

#![allow(dead_code)]

use patchcord::model::{Graph, Objects};
use serde_json::{Value, json};

/// A graph built object by object.
pub struct Dump(pub Vec<Value>);

impl Dump {
    pub fn new() -> Dump {
        Dump(Vec::new())
    }
    pub fn object(mut self, id: u32, kind: &str, props: Value, info: Value) -> Dump {
        let mut i = info.as_object().cloned().unwrap_or_default();
        i.insert("props".into(), props);
        self.0
            .push(json!({ "id": id, "type": format!("PipeWire:Interface:{kind}"), "info": i }));
        self
    }
    pub fn client(self, id: u32, props: Value) -> Dump {
        self.object(id, "Client", props, json!({}))
    }
    pub fn node(self, id: u32, props: Value) -> Dump {
        self.object(id, "Node", props, json!({ "state": "suspended" }))
    }
    /// A node a driver runs now.
    pub fn running(self, id: u32, driver: Option<u32>, mut props: Value) -> Dump {
        if let Some(d) = driver {
            props["node.driver-id"] = json!(d);
        }
        self.object(id, "Node", props, json!({ "state": "running" }))
    }
    pub fn port(self, id: u32, node: u32, direction: &str, name: &str, media: Value) -> Dump {
        self.object(
            id,
            "Port",
            json!({ "node.id": node, "port.name": name }),
            json!({ "direction": direction, "params": { "EnumFormat": [media] } }),
        )
    }
    /// A port with properties of its own beside its node and name.
    pub fn port_with(self, id: u32, direction: &str, props: Value, media: Value) -> Dump {
        self.object(
            id,
            "Port",
            props,
            json!({ "direction": direction, "params": { "EnumFormat": [media] } }),
        )
    }
    /// An audio port with its channel position.
    pub fn audio(self, id: u32, node: u32, direction: &str, name: &str, channel: &str) -> Dump {
        self.object(
            id,
            "Port",
            json!({ "node.id": node, "port.name": name, "audio.channel": channel }),
            json!({ "direction": direction, "params": { "EnumFormat": [{ "mediaType": "audio", "mediaSubtype": "dsp" }] } }),
        )
    }
    pub fn link(self, id: u32, from: (u32, u32), to: (u32, u32), state: &str) -> Dump {
        self.object(id, "Link", json!({}), json!({ "output-node-id": from.0, "output-port-id": from.1, "input-node-id": to.0, "input-port-id": to.1, "state": state }))
    }
    #[allow(dead_code)]
    pub fn objects(&self) -> Objects {
        Objects::from_dump(&Value::Array(self.0.clone()).to_string()).unwrap()
    }
    pub fn graph(self) -> Graph {
        let objects = Objects::from_dump(&Value::Array(self.0).to_string()).unwrap();
        Graph::from_objects(&objects, None)
    }
    /// The graph, with the client `own` as Patchcord's own.
    pub fn graph_with_own(self, own: u32) -> Graph {
        let objects = Objects::from_dump(&Value::Array(self.0).to_string()).unwrap();
        Graph::from_objects(&objects, Some(own))
    }
}

/// The objects of one of the test graphs in tests/graphs.
#[allow(dead_code)]
pub fn test_objects(name: &str) -> Objects {
    let text = std::fs::read_to_string(format!(
        "{}/tests/graphs/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    Objects::from_dump(&text).unwrap()
}

/// One of the test graphs in tests/graphs.
#[allow(dead_code)]
pub fn test_graph(name: &str) -> Graph {
    Graph::from_objects(&test_objects(name), None)
}

/// The smallest rectangle round some points: left, top, right, bottom.
#[allow(dead_code)]
pub fn bounds(points: &[[f32; 2]]) -> [f32; 4] {
    points.iter().fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |[l, t, r, b], p| [l.min(p[0]), t.min(p[1]), r.max(p[0]), b.max(p[1])],
    )
}

/// Two lengths the same, to a hundredth of a pixel.
#[allow(dead_code)]
pub fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}
