//! On the running PipeWire, read only: what Patchcord's PipeWire thread reads against what
//! `pw-dump` gives at the same time. Ignored by default; run with
//! `cargo test --test pipewire_live -- --ignored --nocapture`.

use patchcord::model::{Graph, Kind, Objects};
use patchcord::pipewire::{Update, start};
use serde_json::Value;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

/// Every object as Patchcord's thread has it after `wait`, and as `pw-dump` then gives it.
fn read_both(wait: Duration) -> (Objects, Objects) {
    let (tx, rx) = channel();
    let _commands = start(tx, || {});
    let mut objects = Objects::default();
    let until = Instant::now() + wait;
    while let Ok(update) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
        match update {
            Update::Put(v) => objects.put(v),
            Update::Remove(id) => objects.remove(id),
            Update::Gone(why) => panic!("PipeWire: {why}"),
            Update::Done { .. } | Update::Event(_) | Update::Profile(_) => {}
        }
    }
    let dump = std::process::Command::new("pw-dump")
        .output()
        .expect("pw-dump");
    let theirs = Objects::from_dump(&String::from_utf8_lossy(&dump.stdout)).unwrap();
    (objects, theirs)
}

/// Where two values differ, by path.
fn differences(path: &str, ours: &Value, theirs: &Value, out: &mut Vec<String>) {
    match (ours, theirs) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in b {
                let p = format!("{path}.{k}");
                match a.get(k) {
                    Some(o) => differences(&p, o, v, out),
                    None => out.push(format!("{p}: missing, pw-dump has {v}")),
                }
            }
            for k in a.keys().filter(|k| !b.contains_key(*k)) {
                out.push(format!("{path}.{k}: ours only"));
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (o, t)) in a.iter().zip(b).enumerate() {
                differences(&format!("{path}[{i}]"), o, t, out);
            }
        }
        (a, b) if a == b => {}
        (a, b) => {
            let cut = |v: &Value| v.to_string().chars().take(160).collect::<String>();
            out.push(format!("{path}: ours {} / pw-dump {}", cut(a), cut(b)));
        }
    }
}

/// Every object PipeWire lists, read as `pw-dump` writes it: the same objects, the same keys,
/// the same values (UI-ENGINE-INSPECT-02). Two are left aside: `pw-dump`'s own client, which
/// only it sees; and a metadata with no entries, which `pw-dump` doesn't write at all.
#[test]
#[ignore = "needs a running PipeWire"]
fn pipewire_live_reads_every_object_as_pw_dump_does() {
    let (ours, theirs) = read_both(Duration::from_secs(2));
    let mut found = Vec::new();
    for t in theirs.all() {
        match ours.get(t.id) {
            Some(o) => differences(&format!("{}", t.id), &o.raw, &t.raw, &mut found),
            None if t.kind == Kind::Client => {}
            None => found.push(format!("{} {:?}: pw-dump only", t.id, t.kind)),
        }
    }
    for o in ours.all().filter(|o| theirs.get(o.id).is_none()) {
        let no_entries = o.raw["metadata"].as_array().is_some_and(Vec::is_empty);
        if !(o.kind == Kind::Metadata && no_entries) {
            found.push(format!("{} {:?}: ours only", o.id, o.kind));
        }
    }
    for f in &found {
        eprintln!("{f}");
    }
    eprintln!(
        "{} objects ours, {} pw-dump's",
        ours.all().count(),
        theirs.all().count()
    );
    assert!(found.is_empty(), "{} differences", found.len());
}

#[test]
#[ignore = "needs a running PipeWire"]
fn pipewire_live_reads_what_pw_dump_reads() {
    let (ours, theirs) = read_both(Duration::from_secs(2));
    let ours = Graph::from_objects(&ours, None);
    let theirs = Graph::from_objects(&theirs, None);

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

/// A node that comes and goes while Patchcord reads: it, its ports and its links go from what
/// Patchcord has too. CHANGES THE LIVE GRAPH (agreed with the maintainer): `pw-cat` plays two
/// seconds of silence (zeros) to the default output, then ends. Run with
/// `cargo test --test pipewire_live pipewire_live_a_node_that_goes -- --ignored --nocapture`.
#[test]
#[ignore = "changes the live graph: a node playing silence for two seconds"]
fn pipewire_live_a_node_that_goes() {
    let (tx, rx) = channel();
    let _commands = start(tx, || {});
    let mut objects = Objects::default();
    let mut log = Vec::new();
    let take = |secs: f32, objects: &mut Objects, log: &mut Vec<String>| {
        let until = Instant::now() + Duration::from_secs_f32(secs);
        while let Ok(update) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            match update {
                Update::Put(v) => objects.put(v),
                Update::Remove(id) => objects.remove(id),
                Update::Gone(why) => panic!("PipeWire: {why}"),
                Update::Event(e) if e.kind.word() != "changed" => log.push(format!(
                    "{} {} {} {}",
                    e.kind.word(),
                    e.type_name,
                    e.id,
                    e.what
                )),
                _ => {}
            }
        }
    };
    take(2.0, &mut objects, &mut log);
    log.clear();
    let before: Vec<u32> = objects.all().map(|o| o.id).collect();
    let mut silence = std::process::Command::new("sh")
        .arg("-c")
        .arg("head -c 384000 /dev/zero | pw-cat --playback --raw --format s16 --rate 48000 --channels 2 -")
        .spawn()
        .expect("pw-cat");
    take(4.0, &mut objects, &mut log);
    silence.wait().expect("pw-cat ends");
    take(2.0, &mut objects, &mut log);
    for line in &log {
        eprintln!("{line}");
    }
    let left: Vec<u32> = objects
        .all()
        .map(|o| o.id)
        .filter(|id| !before.contains(id))
        .collect();
    assert!(
        log.iter().any(|l| l.starts_with("added Node")),
        "the node came: {log:?}"
    );
    assert!(left.is_empty(), "still there after it ended: {left:?}");
}
