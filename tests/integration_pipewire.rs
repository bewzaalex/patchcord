//! How Patchcord reads PipeWire (spec/integration/pipewire.md), what can be judged without it;
//! on the running PipeWire, in `pipewire_live.rs`.

use patchcord::pipewire::events::{EventKind, corrected};
use serde_json::json;

#[test]
fn integration_pipewire_read_02() {
    // what PipeWire told: driver 91; what reading the node again finds: driver 374
    let told = json!({ "id": 201, "type": "PipeWire:Interface:Node", "info": {
        "change-mask": ["state"], "state": "running", "error": null, "n-input-ports": 2,
        "props": { "node.name": "patchcord-meter-507", "node.driver-id": 91 } } });
    let mut read = told.clone();
    read["info"]["props"]["node.driver-id"] = json!(374);
    let event = corrected(&told, &read).expect("a correction");
    assert_eq!(event.kind, EventKind::Corrected);
    assert_eq!(event.kind.word(), "corrected");
    assert_eq!((event.type_name.as_str(), event.id), ("Node", 201));
    assert_eq!(event.what, "node.driver-id → 374");
    assert!(corrected(&told, &told).is_none(), "the same: nothing said");

    // a port count PipeWire left as it was
    let mut read = told.clone();
    read["info"]["n-input-ports"] = json!(3);
    assert_eq!(corrected(&told, &read).unwrap().what, "n-input-ports → 3");
}
