//! On the running PipeWire: what Patchcord's PipeWire thread reads against what `pw-dump` gives
//! at the same time. Ignored by default; run with
//! `cargo test --test pipewire_live -- --ignored --nocapture`.

use patchcord::model::{Graph, Kind, Objects};
use patchcord::pipewire::{Update, start};
use serde_json::Value;
use std::collections::BTreeSet;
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
            Update::Done { .. }
            | Update::Has { .. }
            | Update::Event(_)
            | Update::Profile(_)
            | Update::Own(_)
            | Update::Connected => {}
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
/// the same values (UI-ENGINE-INSPECT-02); after the graph has changed too, what PipeWire
/// changed without telling read again (INTEGRATION-PIPEWIRE-READ-01). Two are left aside:
/// `pw-dump`'s own client, which only it sees; and a metadata with no entries, which `pw-dump`
/// doesn't write at all. PATCHCORD_WATCH=seconds keeps Patchcord reading that long first, for
/// the graph to be changed by hand meanwhile; it is still read only. A change mask is left
/// out of the comparison then: it says what the last event changed, not what the object is,
/// and `pw-dump`, reading afresh, always sees a first event that names everything. So are
/// permissions: PipeWire changes them without telling, and Patchcord doesn't read them again
/// (INTEGRATION-PIPEWIRE-READ-01).
#[test]
#[ignore = "needs a running PipeWire"]
fn integration_pipewire_read_01() {
    let watch = std::env::var("PATCHCORD_WATCH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2);
    let (ours, theirs) = read_both(Duration::from_secs(watch));
    let mut found = Vec::new();
    let without_mask = |raw: &Value| {
        let mut raw = raw.clone();
        if let Some(info) = raw["info"].as_object_mut() {
            info.remove("change-mask");
        }
        if let Some(object) = raw.as_object_mut() {
            object.remove("permissions");
        }
        raw
    };
    for t in theirs.all() {
        match ours.get(t.id) {
            Some(o) => differences(
                &format!("{}", t.id),
                &without_mask(&o.raw),
                &without_mask(&t.raw),
                &mut found,
            ),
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

/// PipeWire restarted by hand while Patchcord reads it: the connection lost, said once,
/// connected again, and everything read afresh: the same objects as `pw-dump` then gives
/// (INTEGRATION-PIPEWIRE-LOST-01).
#[test]
#[ignore = "changes the live graph: PipeWire is restarted by hand while it runs"]
fn integration_pipewire_lost_01_live() {
    let (tx, rx) = channel();
    let _commands = start(tx, || {});
    let mut objects = Objects::default();
    let (mut gone, mut connected) = (0, false);
    eprintln!("restart PipeWire now: systemctl --user restart pipewire");
    let until = Instant::now() + Duration::from_secs(60);
    while !connected {
        let update = rx
            .recv_timeout(until.saturating_duration_since(Instant::now()))
            .expect("connected again within a minute");
        match update {
            Update::Put(v) => objects.put(v),
            Update::Remove(id) => objects.remove(id),
            Update::Gone(why) => {
                eprintln!("lost: {why}");
                gone += 1;
            }
            // the first, as the graph is first read whole, is not the one after the loss
            Update::Connected => connected = gone > 0,
            _ => {}
        }
    }
    assert_eq!(gone, 1, "the loss said once");
    // what comes after being connected, then pw-dump
    let settle = Instant::now() + Duration::from_secs(2);
    while let Ok(update) = rx.recv_timeout(settle.saturating_duration_since(Instant::now())) {
        match update {
            Update::Put(v) => objects.put(v),
            Update::Remove(id) => objects.remove(id),
            _ => {}
        }
    }
    let dump = std::process::Command::new("pw-dump")
        .output()
        .expect("pw-dump");
    let theirs = Objects::from_dump(&String::from_utf8_lossy(&dump.stdout)).unwrap();
    let graph = |o: &Objects| -> BTreeSet<u32> {
        o.all()
            .filter(|x| matches!(x.kind, Kind::Node | Kind::Port | Kind::Link))
            .map(|x| x.id)
            .collect()
    };
    assert_eq!(
        graph(&objects),
        graph(&theirs),
        "the graph read afresh, nothing of the old one left"
    );
}

/// Taking away a link by an id that names no link: PipeWire isn't asked, and the request is
/// done at once, as the link is gone already and its id may be another object's (P-5; since
/// 064176d Patchcord takes away only the link it saw). Two such ids: one that names no object,
/// and 0, PipeWire's core, which PipeWire would refuse to destroy, so a request that reached it
/// would come back as an error. Nothing in the graph changes.
#[test]
#[ignore = "needs a running PipeWire; asks to take away what is no link, which reaches it not"]
fn pipewire_live_an_unlink_of_no_link_asks_nothing() {
    use patchcord::pipewire::Command;
    let (tx, rx) = channel();
    let commands = start(tx, || {});
    let mut ids = BTreeSet::new();
    let until = Instant::now() + Duration::from_secs(10);
    // read whole first, so the id asked for is surely none of PipeWire's
    loop {
        match rx
            .recv_timeout(until.saturating_duration_since(Instant::now()))
            .expect("read whole within ten seconds")
        {
            Update::Put(v) => {
                ids.insert(v["id"].as_u64().unwrap_or(0) as u32);
            }
            Update::Connected => break,
            _ => {}
        }
    }
    assert!(ids.contains(&0), "the core listed");
    let nowhere = (1_000_000..).find(|id| !ids.contains(id)).unwrap();
    for (request, link) in [(7, nowhere), (8, 0)] {
        commands
            .send(Command::Unlink {
                request,
                link,
                serial: None,
            })
            .unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        let answer = loop {
            match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Update::Done { request: r, result }) if r == request => break result,
                Ok(_) => {}
                Err(_) => panic!("no answer to the unlink of {link} within five seconds"),
            }
        };
        eprintln!("the unlink of {link}: {answer:?}");
        assert_eq!(answer, Ok(None), "{link}: done, PipeWire not asked");
    }
}

/// The profiler bound and let go again and again, as Under the hood's PW-TOP opened and closed:
/// its figures come while bound, none after, and nothing breaks on letting it go (its hook off
/// the proxy first). Only reads; needs PipeWire's profiler module loaded.
#[test]
#[ignore = "needs a running PipeWire with its profiler module"]
fn pipewire_live_the_profiler_let_go() {
    use patchcord::pipewire::Command;
    let (tx, rx) = channel();
    let commands = start(tx, || {});
    let until = Instant::now() + Duration::from_secs(10);
    while !matches!(
        rx.recv_timeout(until.saturating_duration_since(Instant::now()))
            .expect("read whole within ten seconds"),
        Update::Connected
    ) {}
    for round in 0..5 {
        commands.send(Command::Profiler(true)).unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Update::Profile(_)) => break,
                Ok(Update::Gone(why)) => panic!("PipeWire: {why}"),
                Ok(_) => {}
                Err(_) => panic!("round {round}: no figures while bound"),
            }
        }
        commands.send(Command::Profiler(false)).unwrap();
        // what was on its way goes by; then nothing more
        std::thread::sleep(Duration::from_millis(300));
        while rx.try_recv().is_ok() {}
        let quiet = Instant::now() + Duration::from_millis(1500);
        while let Ok(update) = rx.recv_timeout(quiet.saturating_duration_since(Instant::now())) {
            assert!(
                !matches!(update, Update::Profile(_)),
                "round {round}: figures after letting it go"
            );
            assert!(!matches!(update, Update::Gone(_)), "round {round}: lost");
        }
    }
}

/// A shell command run to its end; its output, or a panic naming it where it fails.
fn sh(command: &str) -> String {
    let out = std::process::Command::new("sh")
        .arg("-c")
        .arg(command)
        .output()
        .unwrap_or_else(|e| panic!("{command}: {e}"));
    assert!(
        out.status.success(),
        "{command}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The id of the node `pw-dump` lists by that `node.name`, and its `node.driver-id`.
fn dumped(name: &str) -> Option<(u32, Option<u64>)> {
    let dump: Value = serde_json::from_str(&sh("pw-dump")).ok()?;
    dump.as_array()?.iter().find_map(|o| {
        let props = &o["info"]["props"];
        (props["node.name"] == name).then(|| {
            (
                o["id"].as_u64().unwrap_or(0) as u32,
                props["node.driver-id"].as_u64(),
            )
        })
    })
}

/// What a live test made, taken away again however it ends: the nodes it made, by name, and
/// the player.
struct Made {
    nodes: Vec<&'static str>,
    player: Option<std::process::Child>,
}

impl Drop for Made {
    fn drop(&mut self) {
        if let Some(mut p) = self.player.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
        for name in &self.nodes {
            if let Some((id, _)) = dumped(name) {
                let _ = std::process::Command::new("pw-cli")
                    .args(["destroy", &id.to_string()])
                    .output();
            }
        }
    }
}

/// A node moved to another driver with PipeWire telling nothing (INTEGRATION-PIPEWIRE-READ-02):
/// two sinks of its own made, a stream playing silence linked to one, then linked to the other
/// before it is cut from the first, so it is never without a link and its state stays (1.6.9
/// `impl-node.c` `pw_impl_node_set_driver` tells the driver's listeners, not the node's); once the
/// graph is still, Patchcord reads it again, takes its driver as `pw-dump` has it, and lists it
/// as corrected. Nothing is heard and no device is touched: the sinks are
/// null sinks of the lowest priority, taken away at its end. Run with
/// `cargo test --test pipewire_live integration_pipewire_read_02_live -- --ignored --nocapture`.
#[test]
#[ignore = "changes the live graph: two null sinks and a silent stream, for some ten seconds"]
fn integration_pipewire_read_02_live() {
    let (tx, rx) = channel();
    let _commands = start(tx, || {});
    let mut objects = Objects::default();
    let mut events: Vec<String> = Vec::new();
    let take = |secs: f32, objects: &mut Objects, events: &mut Vec<String>| {
        let until = Instant::now() + Duration::from_secs_f32(secs);
        while let Ok(update) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            match update {
                Update::Put(v) => objects.put(v),
                Update::Remove(id) => objects.remove(id),
                Update::Gone(why) => panic!("PipeWire: {why}"),
                Update::Event(e) => events.push(format!(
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
    take(2.0, &mut objects, &mut events);
    let mut made = Made {
        nodes: vec![
            "patchcord-test-a",
            "patchcord-test-b",
            "patchcord-test-stream",
        ],
        player: None,
    };
    for name in ["patchcord-test-a", "patchcord-test-b"] {
        sh(&format!(
            "pw-cli create-node adapter '{{ factory.name=support.null-audio-sink node.name={name} \
             media.class=Audio/Sink object.linger=true audio.position=[FL FR] \
             priority.session=0 priority.driver=0 }}'"
        ));
    }
    // a stream playing silence, linked by hand, not by the session manager
    made.player = Some(
        std::process::Command::new("sh")
            .arg("-c")
            .arg(
                "head -c 3840000 /dev/zero | pw-cat --playback --raw --format s16 --rate 48000 \
                 --channels 2 -P '{ node.name=patchcord-test-stream node.autoconnect=false }' -",
            )
            .spawn()
            .expect("pw-cat"),
    );
    take(1.5, &mut objects, &mut events);
    let link = |to: &str, cut: bool| {
        for ch in ["FL", "FR"] {
            sh(&format!(
                "pw-link {} patchcord-test-stream:output_{ch} {to}:playback_{ch}",
                if cut { "-d" } else { "" }
            ));
        }
    };
    link("patchcord-test-a", false);
    take(2.5, &mut objects, &mut events);
    let (a, _) = dumped("patchcord-test-a").expect("sink a");
    let (b, _) = dumped("patchcord-test-b").expect("sink b");
    let (stream, on_a) = dumped("patchcord-test-stream").expect("the stream");
    eprintln!("sinks {a} and {b}; the stream {stream}, its driver {on_a:?}");
    // moved to b; still for reread-after, and some
    events.clear();
    // linked to b before cut from a: never without a link, so its state needn't change
    link("patchcord-test-b", false);
    link("patchcord-test-a", true);
    take(3.5, &mut objects, &mut events);
    let (_, theirs) = dumped("patchcord-test-stream").expect("the stream");
    let ours = objects
        .get(stream)
        .and_then(|o| o.raw["info"]["props"]["node.driver-id"].as_u64());
    for e in &events {
        eprintln!("{e}");
    }
    eprintln!("its driver after the move: pw-dump {theirs:?}, Patchcord {ours:?}");
    assert_ne!(on_a, theirs, "the stream moved to another driver");
    assert_eq!(ours, theirs, "Patchcord has its driver as pw-dump has it");
    // how Patchcord came to it: PipeWire told it, with the stream's state; or, where it told
    // nothing, reading it again found it
    let found = |word: &str| {
        events
            .iter()
            .any(|e| e.starts_with(&format!("{word} Node {stream} node.driver-id")))
    };
    eprintln!(
        "PipeWire told it: {}; read again and corrected: {}",
        found("changed"),
        found("corrected")
    );
    assert!(
        found("corrected"),
        "read again, corrected and listed: PipeWire told nothing, its state unchanged"
    );
    drop(made);
}

/// A stream playing silence into `target`, made inactive after `pause` as a player paused, for
/// `run` in all, on a thread and a PipeWire connection of its own.
fn pausing_stream(
    target: &'static str,
    pause: Duration,
    run: Duration,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        use pipewire as pw;
        use pw::spa::pod::{Value, serialize::PodSerializer};
        let main = pw::main_loop::MainLoopRc::new(None).expect("a loop");
        let ctx = pw::context::ContextRc::new(&main, None).expect("a context");
        let core = ctx.connect_rc(None).expect("PipeWire");
        let props = pw::properties::properties! {
            "media.type" => "Audio", "media.category" => "Playback",
            "node.name" => "patchcord-test-stream", "target.object" => target,
        };
        let stream =
            pw::stream::StreamRc::new(core, "patchcord-test-stream", props).expect("a stream");
        let _listener = stream
            .add_local_listener::<()>()
            .process(|s, _| {
                if let Some(mut b) = s.dequeue_buffer() {
                    let d = &mut b.datas_mut()[0];
                    let n = d.data().map_or(0, |x| {
                        x.fill(0);
                        x.len()
                    });
                    let c = d.chunk_mut();
                    *c.offset_mut() = 0;
                    *c.stride_mut() = 4;
                    *c.size_mut() = n as u32;
                }
            })
            .register()
            .expect("its listener");
        let mut info = pw::spa::param::audio::AudioInfoRaw::new();
        info.set_format(pw::spa::param::audio::AudioFormat::F32LE);
        info.set_rate(48000);
        info.set_channels(1);
        let format = pw::spa::pod::Object {
            type_: pw::spa::sys::SPA_TYPE_OBJECT_Format,
            id: pw::spa::sys::SPA_PARAM_EnumFormat,
            properties: info.into(),
        };
        let bytes =
            PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &Value::Object(format))
                .expect("its format")
                .0
                .into_inner();
        let mut params = [pw::spa::pod::Pod::from_bytes(&bytes).expect("its format")];
        stream
            .connect(
                pw::spa::utils::Direction::Output,
                None,
                pw::stream::StreamFlags::AUTOCONNECT
                    | pw::stream::StreamFlags::MAP_BUFFERS
                    | pw::stream::StreamFlags::RT_PROCESS,
                &mut params,
            )
            .expect("connected");
        let paused = stream.clone();
        let pause_timer = main.loop_().add_timer(move |_| {
            let _ = paused.set_active(false);
        });
        pause_timer
            .update_timer(Some(pause), None)
            .into_result()
            .expect("a timer");
        let quit = main.clone();
        let end = main.loop_().add_timer(move |_| quit.quit());
        end.update_timer(Some(run), None)
            .into_result()
            .expect("a timer");
        main.run();
    })
}

/// A link PipeWire turns to `init` untold (INTEGRATION-PIPEWIRE-READ-01, 02): a null sink of its
/// own, a stream playing silence into it, paused as a player is; the sink, left with nothing to
/// do, suspended by the session manager; PipeWire tells the link `paused` last, and moves it to
/// `init` as the sink's ports suspend (1.6.9 `impl-link.c` `link_update_state`). Once the graph
/// is still, Patchcord reads the link again, has it `init` as `pw-dump` does, and lists it as
/// corrected. Nothing is heard and no device is touched; the sink is taken away at its end. Run
/// with `cargo test --test pipewire_live integration_pipewire_read_02_live_link -- --ignored
/// --nocapture`.
#[test]
#[ignore = "changes the live graph: a null sink and a silent stream, paused, for some fifteen seconds"]
fn integration_pipewire_read_02_live_link() {
    let (tx, rx) = channel();
    let _commands = start(tx, || {});
    let mut objects = Objects::default();
    let mut events: Vec<String> = Vec::new();
    let take = |secs: f32, objects: &mut Objects, events: &mut Vec<String>| {
        let until = Instant::now() + Duration::from_secs_f32(secs);
        while let Ok(update) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            match update {
                Update::Put(v) => objects.put(v),
                Update::Remove(id) => objects.remove(id),
                Update::Gone(why) => panic!("PipeWire: {why}"),
                Update::Event(e) => events.push(format!(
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
    take(2.0, &mut objects, &mut events);
    let made = Made {
        nodes: vec!["patchcord-test-a"],
        player: None,
    };
    sh(
        "pw-cli create-node adapter '{ factory.name=support.null-audio-sink \
        node.name=patchcord-test-a media.class=Audio/Sink object.linger=true \
        audio.position=[FL FR] priority.session=0 priority.driver=0 }'",
    );
    take(1.0, &mut objects, &mut events);
    // played into it for 3 s, then paused; the session manager suspends what is idle for 5 s
    let player = pausing_stream(
        "patchcord-test-a",
        Duration::from_secs(3),
        Duration::from_secs(16),
    );
    take(13.0, &mut objects, &mut events);
    let (stream, _) = dumped("patchcord-test-stream").expect("the stream");
    let dump: Value = serde_json::from_str(&sh("pw-dump")).expect("pw-dump");
    let theirs = dump
        .as_array()
        .and_then(|all| {
            all.iter().find(|o| {
                o["type"] == "PipeWire:Interface:Link" && o["info"]["output-node-id"] == stream
            })
        })
        .expect("the stream's link");
    let link = theirs["id"].as_u64().expect("its id") as u32;
    let ours = objects.get(link).map(|o| o.raw["info"]["state"].clone());
    for e in events.iter().filter(|e| e.contains(&format!(" {link} "))) {
        eprintln!("{e}");
    }
    eprintln!(
        "link {link}: pw-dump {}, Patchcord {ours:?}",
        theirs["info"]["state"]
    );
    assert_eq!(
        theirs["info"]["state"], "init",
        "the sink suspended, the link init"
    );
    assert_eq!(
        ours.as_ref(),
        Some(&theirs["info"]["state"]),
        "Patchcord has it as pw-dump"
    );
    assert!(
        events
            .iter()
            .any(|e| e.starts_with(&format!("corrected Link {link} state"))),
        "read again, corrected and listed: PipeWire told paused last"
    );
    let _ = player.join();
    drop(made);
}

/// A device refusing a profile without a word, found by reading it back
/// (BEHAVIOR-ENGINE-DEVICES-02): on every audio device of ACP or Bluetooth, its profile asked
/// again, taken; then a profile neither has, which each refuses and PipeWire passes on no
/// error. Neither changes anything. That index: ACP refuses one past its profiles (1.6.9
/// `acp.c` `acp_card_set_profile`), Bluetooth takes its upper 16 bits as the profile and refuses
/// one it doesn't know (`bluez5-device.c` `get_profile_from_index`: 999 there is «off»).
/// With `PATCHCORD_LIVE_SWITCH=<device>:<profile>`, that device is given that profile too, then
/// its own again, both taken: a change seen only by reading back after the sync. Pick a device
/// nothing plays through. Run with `cargo test --test pipewire_live behavior_engine_devices_02_live --
/// --ignored --nocapture`.
#[test]
#[ignore = "needs a running PipeWire with an audio device; asks for profiles, changing none"]
fn behavior_engine_devices_02_live() {
    use patchcord::pipewire::Command;
    let (tx, rx) = channel();
    let commands = start(tx, || {});
    let mut objects = Objects::default();
    let mut answers = Vec::new();
    let take = |secs: f32,
                objects: &mut Objects,
                answers: &mut Vec<(u64, Result<Option<u32>, String>)>| {
        let until = Instant::now() + Duration::from_secs_f32(secs);
        while let Ok(update) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            match update {
                Update::Put(v) => objects.put(v),
                Update::Remove(id) => objects.remove(id),
                Update::Done { request, result } => answers.push((request, result)),
                // what a device has, read back not as asked (UI-MESSAGES-TEXT-18)
                Update::Has { request, now } => answers.push((request, Err(format!("has {now}")))),
                _ => {}
            }
        }
    };
    take(2.0, &mut objects, &mut answers);
    let devices: Vec<(u32, u32)> = objects
        .all()
        .filter(|o| o.raw["info"]["props"]["media.class"] == "Audio/Device")
        .filter(|o| {
            let api = &o.raw["info"]["props"]["device.api"];
            *api == "alsa" && o.raw["info"]["props"]["api.alsa.use-acp"] != false
                || *api == "bluez5"
        })
        .filter_map(|o| {
            let profile = o.raw["info"]["params"]["Profile"][0]["index"].as_u64()?;
            Some((o.id, profile as u32))
        })
        .collect();
    assert!(
        !devices.is_empty(),
        "an audio device of ACP or Bluetooth with a profile"
    );
    let mut request = 0;
    let answer_of = |answers: &[(u64, Result<Option<u32>, String>)], request: u64| {
        answers
            .iter()
            .find(|(r, _)| *r == request)
            .map(|(_, a)| a.clone())
    };
    for (device, profile) in devices.clone() {
        let bluez = objects.get(device).unwrap().raw["info"]["props"]["device.api"] == "bluez5";
        for index in [profile, 0x7fff_0000] {
            request += 1;
            commands
                .send(Command::Profile {
                    request,
                    device,
                    index,
                })
                .expect("PipeWire's thread");
            take(1.0, &mut objects, &mut answers);
            let answer = answer_of(&answers, request);
            eprintln!("device {device}, profile {index}: {answer:?}");
            if index == profile {
                assert_eq!(answer, Some(Ok(None)), "its own profile taken");
            } else if !bluez {
                // ACP: refused without a word, found at once, said as what it has
                assert!(
                    matches!(&answer, Some(Err(has)) if has.starts_with("has ")),
                    "what it has said: {answer:?}"
                );
            } else {
                // bluez5 tells nothing of a refused profile, as of one switching codec: waited
                // for; its own asked again drops that wait, nothing said of it
                assert_eq!(answer, None, "waited for");
                request += 1;
                commands
                    .send(Command::Profile {
                        request,
                        device,
                        index: profile,
                    })
                    .expect("PipeWire's thread");
                take(1.0, &mut objects, &mut answers);
                assert_eq!(
                    answer_of(&answers, request - 1),
                    Some(Ok(None)),
                    "the one before dropped, nothing said"
                );
                assert_eq!(
                    answer_of(&answers, request),
                    Some(Ok(None)),
                    "its own taken"
                );
            }
        }
    }
    // a change the device takes: given, then its own again, each read back as taken
    if let Ok(switch) = std::env::var("PATCHCORD_LIVE_SWITCH") {
        let (device, index) = switch.split_once(':').expect("<device>:<profile>");
        let (device, index): (u32, u32) = (device.parse().unwrap(), index.parse().unwrap());
        let own =
            objects.get(device).expect("that device").raw["info"]["params"]["Profile"][0]["index"]
                .as_u64()
                .expect("its profile") as u32;
        // its own profile put back however the test ends
        struct PutBack(u32, u32);
        impl Drop for PutBack {
            fn drop(&mut self) {
                let _ = std::process::Command::new("pw-cli")
                    .args(["s", &self.0.to_string(), "Profile"])
                    .arg(format!("{{ index: {}, save: true }}", self.1))
                    .output();
            }
        }
        let _put_back = PutBack(device, own);
        for index in [index, own] {
            request += 1;
            commands
                .send(Command::Profile {
                    request,
                    device,
                    index,
                })
                .expect("PipeWire's thread");
            // a Bluetooth codec switch answered when it ends, within codec-switch-wait
            let until = Instant::now() + patchcord::tokens::CODEC_SWITCH_WAIT;
            let started = Instant::now();
            while answer_of(&answers, request).is_none() && Instant::now() < until {
                take(0.2, &mut objects, &mut answers);
            }
            eprintln!("answered after {:?}", started.elapsed());
            let answer = answer_of(&answers, request);
            eprintln!("device {device}, profile {index}, a change: {answer:?}");
            assert_eq!(answer, Some(Ok(None)), "taken, as read back");
        }
    }
}

/// The client id PipeWire tells Patchcord's connection is a client the graph lists, made by this
/// process: Patchcord's own, outside a sandbox (MODEL-GRAPH-ORIGIN-01). Only reads PipeWire.
#[test]
#[ignore = "needs a running PipeWire"]
fn pipewire_live_own_client() {
    let (tx, rx) = channel();
    let _commands = start(tx, || {});
    let mut objects = Objects::default();
    let mut own = None;
    let until = Instant::now() + Duration::from_secs(5);
    while let Ok(update) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
        match update {
            Update::Put(v) => objects.put(v),
            Update::Remove(id) => objects.remove(id),
            Update::Own(id) => own = Some(id),
            Update::Gone(why) => panic!("PipeWire: {why}"),
            Update::Connected => break,
            _ => {}
        }
    }
    let own = own.expect("PipeWire told the connection its client");
    let client = objects
        .of(Kind::Client)
        .find(|c| c.id == own)
        .unwrap_or_else(|| panic!("client {own} listed"));
    assert_eq!(
        client.prop("application.process.id").as_deref(),
        Some(std::process::id().to_string().as_str()),
        "client {own}: this process's"
    );
}
