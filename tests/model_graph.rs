//! `spec/model/graph.md`: each requirement's cases, on small made-up graphs in `pw-dump`'s
//! form. Names, ids and devices are invented (P-6).

mod common;

use common::Dump;
use patchcord::model::{Graph, Media, Objects, Origin};
use serde_json::json;

const WIREPLUMBER: u32 = 30;
const PIPEWIRE: u32 = 31;
const FIREFOX: u32 = 40;
const EASYEFFECTS: u32 = 41;

/// The system's two clients and two programs.
fn clients() -> Dump {
    Dump::new()
        .client(
            WIREPLUMBER,
            json!({ "application.name": "WirePlumber", "wireplumber.daemon": true }),
        )
        .client(
            PIPEWIRE,
            json!({ "application.name": "pipewire", "application.process.binary": "pipewire" }),
        )
        .client(
            FIREFOX,
            json!({ "application.name": "Firefox", "application.process.binary": "firefox" }),
        )
        .client(
            EASYEFFECTS,
            json!({ "application.process.binary": "easyeffects" }),
        )
}

fn origin_of(g: &Graph, id: u32) -> Origin {
    g.nodes[&id].origin
}

#[test]
fn model_graph_origin_01() {
    let g = clients()
        // a sound card's sink and source, a camera, the MIDI bridge: hardware
        .node(100, json!({ "device.id": 50, "media.class": "Audio/Sink", "client.id": WIREPLUMBER }))
        .node(101, json!({ "device.id": 50, "media.class": "Audio/Source", "client.id": WIREPLUMBER }))
        .node(102, json!({ "factory.name": "api.v4l2.source", "media.class": "Video/Source", "client.id": WIREPLUMBER }))
        .node(103, json!({ "media.class": "Midi/Bridge", "client.id": PIPEWIRE }))
        // a card in pro-audio, its nodes in one group: hardware
        .node(104, json!({ "device.id": 51, "node.link-group": "pro-audio-1", "media.class": "Audio/Sink" }))
        // a headset's microphone with device.id: hardware; its internal half: internal
        .node(105, json!({ "device.id": 52, "media.class": "Audio/Source", "node.link-group": "loopback-7-1" }))
        .node(106, json!({ "node.name": "bluez_capture_internal", "media.class": "Stream/Input/Audio/Internal", "node.link-group": "loopback-7-1" }))
        // a phone playing into the computer over Bluetooth: hardware
        .node(107, json!({ "device.id": 53, "media.class": "Stream/Output/Audio" }))
        // an AirPlay speaker: network
        .node(108, json!({ "node.network": true, "media.class": "Audio/Sink", "client.id": PIPEWIRE }))
        // EasyEffects' sink, a null sink: virtual
        .node(109, json!({ "factory.name": "support.null-audio-sink", "media.class": "Audio/Sink", "client.id": EASYEFFECTS }))
        .node(110, json!({ "media.class": "Audio/Sink", "client.id": PIPEWIRE }))
        // a screen-cast source: a device's class, nothing behind it: virtual
        .node(111, json!({ "media.class": "Video/Source", "client.id": FIREFOX }))
        // both halves of a loopback made by the configuration: virtual
        .node(112, json!({ "media.class": "Stream/Input/Audio", "node.link-group": "loopback-9", "client.id": PIPEWIRE }))
        .node(113, json!({ "media.class": "Stream/Output/Audio", "node.link-group": "loopback-9", "client.id": PIPEWIRE }))
        // Firefox's stream, an effect of EasyEffects, a JACK client (no class): program
        .node(114, json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }))
        .node(115, json!({ "client.id": EASYEFFECTS }))
        // a node whose client can't be seen: unknown
        .node(116, json!({ "media.class": "Stream/Output/Audio", "client.id": 999 }))
        // the rules' order: internal before hardware, hardware before network, network before
        // virtual
        .node(117, json!({ "device.id": 54, "media.class": "Stream/Input/Audio/Internal" }))
        .node(118, json!({ "device.id": 55, "node.network": true, "media.class": "Audio/Sink" }))
        .node(119, json!({ "node.network": true, "factory.name": "support.null-audio-sink", "media.class": "Audio/Sink" }))
        .graph();
    use Origin::*;
    for (id, want) in [
        (100, Hardware),
        (101, Hardware),
        (102, Hardware),
        (103, Hardware),
        (104, Hardware),
        (105, Hardware),
        (106, Internal),
        (107, Hardware),
        (108, Network),
        (109, Virtual),
        (110, Virtual),
        (111, Virtual),
        (112, Virtual),
        (113, Virtual),
        (114, Program),
        (115, Program),
        (116, Unknown),
        (117, Internal),
        (118, Hardware),
        (119, Network),
    ] {
        assert_eq!(origin_of(&g, id), want, "node {id}");
    }

    {
        let objects = Objects::from_dump(&json!([
            { "id": 60, "type": "PipeWire:Interface:Client", "info": { "props": { "application.name": "Patchcord" } } },
            { "id": 61, "type": "PipeWire:Interface:Node", "info": { "props": { "client.id": 60, "media.class": "Stream/Input/Audio" } } }
        ]).to_string()).unwrap();
        assert_eq!(
            Graph::from_objects(&objects, Some(60)).nodes[&61].origin,
            Origin::Patchcord
        );
        assert_eq!(
            Graph::from_objects(&objects, None).nodes[&61].origin,
            Origin::Program
        );
    }

    // as Patchcord goes: its own client is the one PipeWire tells its connection, never one by
    // the process id a client says of itself, as every Flatpak program's is 2
    let me = std::process::id().to_string();
    let mut r = common::Running::new(
        Dump::new()
            .client(
                70,
                json!({ "application.name": "Telegram", "application.process.id": me }),
            )
            .node(
                71,
                json!({ "media.class": "Stream/Output/Audio", "client.id": 70 }),
            )
            .audio(72, 71, "output", "output_FL", "FL")
            .client(
                80,
                json!({ "application.name": "Patchcord", "application.process.id": me }),
            )
            .node(
                81,
                json!({ "media.class": "Stream/Input/Audio", "client.id": 80 }),
            )
            .audio(82, 81, "input", "input_MONO", "MONO"),
    );
    let origin = |r: &common::Running, id: u32| r.app.graph().nodes[&id].origin;
    assert_eq!(
        origin(&r, 71),
        Origin::Program,
        "not told: none Patchcord's"
    );
    assert_eq!(origin(&r, 81), Origin::Program);
    r.send(patchcord::pipewire::Update::Own(80));
    assert_eq!(
        origin(&r, 81),
        Origin::Patchcord,
        "the client PipeWire told"
    );
    assert_eq!(
        origin(&r, 71),
        Origin::Program,
        "its process id the same: another program's"
    );
    // the connection lost: its client gone with it, none Patchcord's till PipeWire tells again
    r.send(patchcord::pipewire::Update::Gone("restarted".into()));
    r.send(patchcord::pipewire::Update::Put(
        Dump::new()
            .node(
                81,
                json!({ "media.class": "Stream/Input/Audio", "client.id": 80 }),
            )
            .0
            .remove(0),
    ));
    assert_eq!(origin(&r, 81), Origin::Program, "lost: no client told");
}

#[test]
fn model_graph_origin_02() {
    let g = clients()
        .node(
            120,
            json!({ "media.class": "Stream/Output/Audio", "client.id": WIREPLUMBER }),
        )
        .node(
            121,
            json!({ "media.class": "Stream/Output/Audio", "client.id": PIPEWIRE }),
        )
        .node(
            122,
            json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }),
        )
        .graph();
    assert_eq!(origin_of(&g, 120), Origin::Virtual, "made by WirePlumber");
    assert_eq!(origin_of(&g, 121), Origin::Virtual, "made by PipeWire");
    assert_eq!(origin_of(&g, 122), Origin::Program);
}

#[test]
fn model_graph_rel_01() {
    let g = clients()
        .node(
            130,
            json!({ "device.id": 70, "media.class": "Audio/Sink", "client.id": WIREPLUMBER }),
        )
        .node(
            131,
            json!({ "device.id": 70, "media.class": "Audio/Source", "client.id": PIPEWIRE }),
        )
        .node(132, json!({ "device.id": 71, "media.class": "Audio/Sink" }))
        .graph();
    let devices = g.devices();
    assert_eq!(
        devices[&70].iter().copied().collect::<Vec<_>>(),
        [130, 131],
        "one headset, nodes by two clients"
    );
    assert_eq!(devices.len(), 2);
}

#[test]
fn model_graph_rel_02() {
    let g = clients()
        // a filter-chain from PipeWire's configuration: sound goes on, made by «pipewire»
        .node(140, json!({ "node.link-group": "filter-chain-3", "media.class": "Audio/Sink", "client.id": PIPEWIRE }))
        .node(141, json!({ "node.link-group": "filter-chain-3", "media.class": "Stream/Output/Audio", "client.id": PIPEWIRE }))
        // a pro-audio card, made by the card: one group, nothing known inside
        .node(142, json!({ "node.link-group": "pro-audio-2", "device.id": 72, "factory.name": "api.alsa.pcm.sink", "media.class": "Audio/Sink" }))
        .node(143, json!({ "node.link-group": "pro-audio-2", "device.id": 72, "factory.name": "api.alsa.pcm.source", "media.class": "Audio/Source" }))
        // a Bluetooth headset's microphone: the source has device.id, yet sound goes on
        .node(144, json!({ "node.link-group": "loopback-1-20", "media.class": "Stream/Input/Audio/Internal", "client.id": WIREPLUMBER }))
        .node(145, json!({ "node.link-group": "loopback-1-20", "media.class": "Audio/Source", "device.id": 73, "client.id": WIREPLUMBER }))
        // an echo canceller of four nodes: two take sound in, two send it on: not known
        .node(146, json!({ "node.link-group": "echo-cancel-1", "media.class": "Stream/Input/Audio" }))
        .node(147, json!({ "node.link-group": "echo-cancel-1", "media.class": "Audio/Sink" }))
        .node(148, json!({ "node.link-group": "echo-cancel-1", "media.class": "Audio/Source" }))
        .node(149, json!({ "node.link-group": "echo-cancel-1", "media.class": "Stream/Output/Audio" }))
        // Easy Effects' sink and an effect with no media.class: not known
        .node(150, json!({ "node.link-group": "ee_sink_group", "media.class": "Audio/Sink", "client.id": EASYEFFECTS }))
        .node(151, json!({ "node.link-group": "ee_sink_group", "client.id": EASYEFFECTS }))
        // a list: in no group until one is seen
        .node(152, json!({ "node.link-group": ["a", "b"], "media.class": "Audio/Sink" }))
        // a list of one, in its brackets: a list still
        .node(158, json!({ "node.link-group": ["x"], "media.class": "Audio/Sink" }))
        // a list without its brackets, as PipeWire reads one too; one name in quotes: a group
        .node(153, json!({ "node.link-group": "a b", "media.class": "Audio/Sink" }))
        .node(154, json!({ "node.link-group": "a,b", "media.class": "Audio/Sink" }))
        .node(155, json!({ "node.link-group": "\"one group\"", "media.class": "Audio/Sink" }))
        .node(156, json!({ "node.link-group": "a:b", "media.class": "Audio/Sink" }))
        .node(157, json!({ "node.link-group": "a=b", "media.class": "Audio/Sink" }))
        .graph();
    let groups = g.groups();
    assert_eq!(groups["filter-chain-3"].len(), 2);
    assert_eq!(groups["pro-audio-2"].len(), 2);
    assert_eq!(g.sound_inside(&[140, 141]), [(140, 141)]);
    assert_eq!(g.group_maker(&[140, 141]).as_deref(), Some("pipewire"));
    assert!(g.sound_inside(&[142, 143]).is_empty(), "made by a device");
    assert_eq!(g.sound_inside(&[144, 145]), [(144, 145)]);
    assert!(
        g.sound_inside(&[146, 147, 148, 149]).is_empty(),
        "two on each side"
    );
    assert_eq!(
        g.sound_inside(&[146, 147, 148]),
        [(146, 148), (147, 148)],
        "an echo canceller of three: from each stream to the source"
    );
    assert!(g.sound_inside(&[150, 151]).is_empty(), "no media.class");
    assert_eq!(g.group_maker(&[144, 145]).as_deref(), Some("WirePlumber"));
    assert_eq!(
        g.group_maker(&[150, 151]),
        None,
        "its client tells no application.name"
    );
    assert_eq!(g.group_maker(&[142, 143]), None, "no client listed");
    assert_eq!(g.group_maker(&[140, 150]), None, "two clients");
    assert_eq!(g.nodes[&152].group, None);
    assert_eq!(g.nodes[&158].group, None, "a list of one, in brackets");
    assert_eq!(
        g.nodes[&153].group, None,
        "a list, its items parted by a space"
    );
    assert_eq!(g.nodes[&154].group, None, "a list, by a comma");
    assert_eq!(g.nodes[&155].group.as_deref(), Some("one group"));
    // a colon and an equals sign part a list too (pw_strv_parse)
    assert_eq!(g.nodes[&156].group, None, "a list, by a colon");
    assert_eq!(g.nodes[&157].group, None, "a list, by an equals sign");
}

#[test]
fn model_graph_rel_03() {
    let g = clients()
        .node(
            150,
            json!({ "media.class": "Audio/Sink", "client.id": EASYEFFECTS }),
        )
        .node(
            151,
            json!({ "media.class": "Audio/Source", "client.id": EASYEFFECTS }),
        )
        .node(152, json!({ "client.id": EASYEFFECTS }))
        .node(
            153,
            json!({ "media.class": "Audio/Sink", "client.id": WIREPLUMBER }),
        )
        .node(
            154,
            json!({ "media.class": "Audio/Source", "client.id": WIREPLUMBER }),
        )
        .graph();
    // EasyEffects' sink and source are virtual (a device's class), its effect a program's; all
    // three are the one program's only where the client is a program
    let programs = g.programs();
    assert_eq!(
        programs[&EASYEFFECTS].iter().copied().collect::<Vec<_>>(),
        [150, 151, 152],
        "its sink, its source and its effect"
    );
    assert!(
        !programs.contains_key(&WIREPLUMBER),
        "the system's nodes are not tied by this"
    );
}

#[test]
fn model_graph_name_01() {
    let g = clients()
        .client(42, json!({ "application.process.binary": "plasmashell" }))
        .node(160, json!({ "device.id": 80, "node.description": "Built-in Audio Analog Stereo", "node.nick": "HDA", "node.name": "alsa_output.x" }))
        .node(161, json!({ "media.class": "Midi/Bridge", "node.name": "Midi-Bridge", "client.id": PIPEWIRE }))
        .node(162, json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX, "application.name": "Firefox" }))
        .node(163, json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }))
        .node(164, json!({ "media.class": "Stream/Input/Audio", "client.id": 42, "node.name": "peak" }))
        .node(165, json!({ "node.network": true, "node.description": "Kitchen", "media.class": "Audio/Sink" }))
        .node(166, json!({ "media.class": "Audio/Sink", "client.id": PIPEWIRE }))
        .node(167, json!({ "device.id": 81, "node.description": "", "node.nick": "Nick" }))
        // the last way, by origin: a program known by nothing but its node.name; another
        // origin's with no description
        .client(45, json!({}))
        .node(168, json!({ "media.class": "Stream/Output/Audio", "client.id": 45, "node.name": "pw-cat" }))
        .node(169, json!({ "media.class": "Audio/Sink", "client.id": PIPEWIRE, "node.name": "null-sink" }))
        .graph();
    let name = |id: u32| g.nodes[&id].name.clone();
    assert_eq!(name(160).as_deref(), Some("Built-in Audio Analog Stereo"));
    assert_eq!(name(161).as_deref(), Some("Midi-Bridge"), "no description");
    assert_eq!(name(162).as_deref(), Some("Firefox"));
    assert_eq!(name(163).as_deref(), Some("Firefox"), "only on its client");
    assert_eq!(
        name(164).as_deref(),
        Some("plasmashell"),
        "only the client's binary"
    );
    assert_eq!(name(165).as_deref(), Some("Kitchen"));
    assert_eq!(name(166), None, "no name anywhere: known by its id");
    assert_eq!(
        name(167).as_deref(),
        Some("Nick"),
        "an empty description is not set"
    );
    assert_eq!(
        name(168).as_deref(),
        Some("pw-cat"),
        "a program: its node.name last"
    );
    assert_eq!(
        name(169).as_deref(),
        Some("null-sink"),
        "virtual: its node.name last"
    );
}

#[test]
fn model_graph_name_02() {
    let g = clients()
        .client(43, json!({ "application.name": "OBS Studio" }))
        .client(44, json!({ "application.name": "mpv" }))
        .node(170, json!({ "media.class": "Stream/Input/Audio", "client.id": 43, "node.description": "OBS Audio Capture" }))
        .node(171, json!({ "media.class": "Stream/Output/Audio", "client.id": 44, "media.name": "a film.mkv" }))
        .node(172, json!({ "device.id": 82, "node.description": "Headset", "media.name": "Headset" }))
        .node(173, json!({ "media.class": "Stream/Output/Audio", "client.id": 44, "node.description": "mpv", "media.name": "mpv" }))
        // both set and differing from the name: the description first
        .node(174, json!({ "media.class": "Stream/Output/Audio", "client.id": 44, "node.description": "mpv video", "media.name": "a film.mkv" }))
        .graph();
    let carries = |id: u32| g.nodes[&id].carries.clone();
    assert_eq!(carries(170).as_deref(), Some("OBS Audio Capture"));
    assert_eq!(carries(171).as_deref(), Some("a film.mkv"));
    assert_eq!(carries(172), None, "its media name is its name again");
    assert_eq!(carries(173), None);
    assert_eq!(
        carries(174).as_deref(),
        Some("mpv video"),
        "the description first"
    );
}

#[test]
fn model_graph_name_03() {
    let g = clients()
        .node(
            180,
            json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }),
        )
        .audio(182, 180, "output", "output_FL", "FL")
        .node(
            181,
            json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }),
        )
        .audio(183, 181, "output", "output_FL", "FL")
        .graph();
    assert_eq!(g.nodes[&180].name, g.nodes[&181].name);
    // the same name, told apart by the id each block shows
    let (_, pic) = common::picture(&g);
    for id in [180, 181] {
        let shown = format!("{id} · Stream/Output/Audio");
        assert!(
            pic.labels.iter().any(|l| l.text == shown),
            "«{shown}» on its block"
        );
    }
}

#[test]
fn model_graph_name_04() {
    let g = clients()
        .node(190, json!({ "device.id": 83, "media.class": "Audio/Sink" }))
        .port(
            191,
            190,
            "input",
            "playback_FL",
            json!({ "mediaType": "audio" }),
        )
        .port(
            192,
            190,
            "output",
            "monitor_FL",
            json!({ "mediaType": "audio" }),
        )
        .port(
            193,
            190,
            "input",
            "Midi Through: Port-0 (playback)",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .graph();
    assert_eq!(g.ports[&191].name, "playback_FL");
    assert_eq!(g.ports[&192].name, "monitor_FL");
    assert_eq!(g.ports[&193].name, "Midi Through: Port-0 (playback)");
}

#[test]
fn model_graph_kind_01() {
    let g = clients()
        .node(200, json!({ "device.id": 84 }))
        .port(
            201,
            200,
            "input",
            "playback_FL",
            json!({ "mediaType": "audio", "mediaSubtype": "raw" }),
        )
        .port(
            202,
            200,
            "output",
            "out",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .port(
            203,
            200,
            "output",
            "capture_1",
            json!({ "mediaType": "video", "mediaSubtype": "raw" }),
        )
        .port(204, 200, "output", "later", json!(null))
        .port(
            205,
            200,
            "output",
            "other",
            json!({ "mediaType": "application", "mediaSubtype": "octet-stream" }),
        )
        .graph();
    assert_eq!(g.ports[&201].media, Media::Audio);
    assert_eq!(g.ports[&202].media, Media::Midi);
    assert_eq!(g.ports[&203].media, Media::Video);
    assert_eq!(g.ports[&204].media, Media::Unknown, "formats not known yet");
    assert_eq!(
        g.ports[&205].media,
        Media::Unknown,
        "application, not control"
    );
}

#[test]
fn model_graph_kind_02() {
    let g = clients()
        .node(210, json!({ "device.id": 85 }))
        .port(211, 210, "output", "out", json!({ "mediaType": "application", "mediaSubtype": "control" }))
        .node(212, json!({ "device.id": 86 }))
        .port(213, 212, "input", "in", json!({ "mediaType": "audio" }))
        .object(214, "Link", json!({}), json!({ "output-node-id": 210, "output-port-id": 211, "input-node-id": 212, "input-port-id": 213, "state": "active" }))
        .graph();
    assert_eq!(g.links[&214].media, Media::Midi, "its output port's");
}

/// The graph base in research/graphs: real setups, private, kept out of the repository, on the
/// maintainer's machine only; run there before a release (docs/review.md, area 7). Every dump
/// (each `.json`) must read, and every link a dump gives with both its ports must be in the
/// model; a link a dump gives without its ports, as one converted from `pw-cli` may, is left out.
#[test]
#[ignore = "needs the graph base, research/graphs/raw, kept out of the repository"]
fn model_graph_on_the_graph_base() {
    let dir = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/research/graphs/raw"))
        .expect("the graph base in research/graphs/raw");
    let (mut dumps, mut nodes, mut links) = (0, 0, 0);
    for entry in dir.flatten() {
        let path = entry.path();
        // the base holds a report or two beside its dumps: no dump, nothing to read
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a dump read");
        let objects =
            Objects::from_dump(&text).unwrap_or_else(|e| panic!("{path:?} isn't a dump: {e}"));
        let g = Graph::from_objects(&objects, None);
        dumps += 1;
        nodes += g.nodes.len();
        // the links whose ports the dump lists, read from the dump itself
        let raw: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
        let ports: std::collections::HashSet<u64> = raw
            .iter()
            .filter(|o| o["type"] == "PipeWire:Interface:Port")
            .filter_map(|o| o["id"].as_u64())
            .collect();
        for link in raw
            .iter()
            .filter(|o| o["type"] == "PipeWire:Interface:Link")
        {
            let info = &link["info"];
            let ends = [&info["output-port-id"], &info["input-port-id"]];
            if ends
                .iter()
                .all(|p| p.as_u64().is_some_and(|p| ports.contains(&p)))
            {
                let id = link["id"].as_u64().unwrap() as u32;
                assert!(
                    g.links.contains_key(&id),
                    "{path:?}: link {id}, both its ports listed, not in the model"
                );
                links += 1;
            }
        }
    }
    eprintln!("graph base: {dumps} dumps, {nodes} nodes, {links} links read");
}
