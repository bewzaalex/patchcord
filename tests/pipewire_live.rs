//! On the running PipeWire, read only: what Patchcord's PipeWire thread reads against what
//! `pw-dump` gives at the same time. Ignored by default; run with
//! `cargo test --test pipewire_live -- --ignored`.

use patchcord::model::{Graph, Objects};
use patchcord::pipewire::{Update, start};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

#[test]
#[ignore = "needs a running PipeWire"]
fn pipewire_live_reads_what_pw_dump_reads() {
    let (tx, rx) = channel();
    let _commands = start(tx, || {});
    let mut objects = Objects::default();
    let until = Instant::now() + Duration::from_secs(2);
    while let Ok(update) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
        match update {
            Update::Put(v) => objects.put(v),
            Update::Remove(id) => objects.remove(id),
            Update::Gone(why) => panic!("PipeWire: {why}"),
            Update::Done { .. } => {}
        }
    }
    let ours = Graph::from_objects(&objects, None);
    let dump = std::process::Command::new("pw-dump")
        .output()
        .expect("pw-dump");
    let theirs = Graph::from_objects(
        &Objects::from_dump(&String::from_utf8_lossy(&dump.stdout)).unwrap(),
        None,
    );

    let ids = |g: &Graph| {
        (
            g.nodes.keys().copied().collect::<Vec<_>>(),
            g.ports.len(),
            g.links.len(),
        )
    };
    let (our_nodes, our_ports, our_links) = ids(&ours);
    let (their_nodes, their_ports, their_links) = ids(&theirs);
    eprintln!(
        "ours: {} nodes, {our_ports} ports, {our_links} links; pw-dump: {} nodes, {their_ports} ports, {their_links} links",
        our_nodes.len(),
        their_nodes.len()
    );
    assert_eq!(our_nodes, their_nodes);
    assert_eq!((our_ports, our_links), (their_ports, their_links));
    for (id, n) in &theirs.nodes {
        let o = &ours.nodes[id];
        assert_eq!(
            (o.origin, &o.name, &o.carries, &o.state),
            (n.origin, &n.name, &n.carries, &n.state),
            "node {id}"
        );
    }
    for (id, p) in &theirs.ports {
        let o = &ours.ports[id];
        assert_eq!(
            (o.direction, &o.name, &o.channel, o.media),
            (p.direction, &p.name, &p.channel, p.media),
            "port {id}"
        );
    }
    for (id, l) in &theirs.links {
        let o = &ours.links[id];
        assert_eq!(
            (o.output_port, o.input_port, &o.state, o.passive, o.media),
            (l.output_port, l.input_port, &l.state, l.passive, l.media),
            "link {id}"
        );
    }
}
