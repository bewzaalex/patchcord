# The graph

What Patchcord reads from PipeWire: where each node comes from, what ties nodes together, and
how each is named. Every view uses this. The rules were checked against real graphs of many
setups; PipeWire leaves most properties to whoever makes a node, so every rule says what
happens when a property is missing.

## Origin

### MODEL-GRAPH-ORIGIN-01 — Every node has one origin

A node's origin MUST be the first of these that holds, checked in this order:

1. **Patchcord**: the node is Patchcord's own: made by the client
   PipeWire gives Patchcord's own connection: the node's `client.id` is the id PipeWire tells
   that connection as its client's when it connects. PipeWire sets `client.id` on what a client
   makes, over what the client says of itself (1.6.9 `module-adapter.c`, `client-node.c`); a
   process id a client says of itself, as `application.process.id`, can be another program's
   (in a Flatpak every program's is 2).
2. **Internal**: its `media.class` ends in `/Internal`.
3. **Hardware**: it has `device.id`, or its `factory.name` begins with `api.`, or its
   `media.class` is `Midi/Bridge`.
4. **Network**: its `node.network` is true.
5. **Virtual**: its `factory.name` is `support.null-audio-sink`, or it has a `media.class`
   that doesn't begin with `Stream/`, or it was made by the system (MODEL-GRAPH-ORIGIN-02).
6. **Program**: it was made by a client that is a program: known, and not the system.
7. **Unknown**: none of the above.

Cases:
- a node whose `client.id` is Patchcord's connection's client: Patchcord;
- another program's node, its client's `application.process.id` the same as Patchcord's process
  (in a Flatpak, 2): not Patchcord's own, its origin as any program's;
- a sound card's sink and source, a camera, the MIDI bridge: hardware;
- a card in its pro-audio profile, whose nodes share a `node.link-group`: hardware;
- a Bluetooth headset's microphone, half of a loopback but with `device.id`: hardware; the
  other half, `bluez_capture_internal`: internal;
- a phone playing into the computer over Bluetooth (`Stream/Output/Audio`, `device.id`):
  hardware;
- an AirPlay speaker: network;
- EasyEffects' sink and source, a null sink from the configuration: virtual;
- a WiVRn headset's sink, a screen-cast source: virtual (a device's class, nothing behind it);
- both halves of a loopback made by the configuration: virtual;
- Firefox's stream, each EasyEffects effect, a JACK client: program;
- a node whose client can't be seen: unknown;
- a loopback sound card (`snd_aloop`), a virtual machine's card, a virtual camera: hardware,
  as PipeWire reports them.

Acceptance: test `model_graph_origin_01`; on the running PipeWire, only reading it,
`pipewire_live_own_client`: the client id PipeWire tells Patchcord's connection is a client the
graph lists, and that client's `application.process.id` is Patchcord's process, outside a
sandbox.

### MODEL-GRAPH-ORIGIN-02 — The system

A client MUST count as the system when it is PipeWire's own (`application.process.binary` is
`pipewire`) or WirePlumber (`wireplumber.daemon` is true).

Acceptance: test `model_graph_origin_02`.

## Relations

Three relations tie nodes together. None of them changes a node's origin.

### MODEL-GRAPH-REL-01 — The same device

Nodes with the same `device.id` MUST be known as one device's.

Cases:
- a card with 13 outputs and 27 inputs: one device;
- a Bluetooth headset whose nodes were made by different clients: one device.

Acceptance: test `model_graph_rel_01`.

### MODEL-GRAPH-REL-02 — The same group

Nodes with the same `node.link-group` MUST be known as one group: as PipeWire documents it,
they are linked internally, and the session manager doesn't link them to each other. A node
whose `node.link-group` is a list, which PipeWire allows and no graph seen yet has, MUST be in
no group until one is seen.

How sound goes inside, PipeWire doesn't tell; it MAY only be inferred, from the group's
members on the graph (UI-ENGINE-SHOWN-01), and never shown as fact (P-2, UI-ENGINE-SHOWN-08):

- **Sound goes on**: no member's `factory.name` begins with `api.` (a device's own node);
  each member either takes sound in (its `media.class` begins with `Stream/Input`, or one of
  its `/`-separated parts is `Sink`) or sends it on (begins with `Stream/Output`, or a part is
  `Source`), not both; and one takes it in and the others send it on, or one sends it on and
  the others take it in (one of each: one arrow): it goes from each that takes it in to each
  that sends it on.
- **Not known**: anything else.

The group's maker MUST be the client that made its members, by its `application.name`; none
where they were made by different clients, the client isn't listed, or it has no
`application.name`.

Cases:
- a loopback, a filter-chain, a combined sink: sound goes on;
- an echo canceller of three nodes, its capture and its reference stream and its source:
  sound goes on, from each stream to the source;
- an echo canceller of four nodes, two taking sound in and two sending it on: not known;
- a Bluetooth headset's microphone: its internal capture stream takes the sound in, its
  source sends it on, though the source has `device.id`; made by WirePlumber;
- a filter-chain from PipeWire's configuration: made by «pipewire»;
- a card's nodes in its pro-audio profile, their factories the card's (`api.alsa.pcm.sink`,
  `api.alsa.pcm.source`): one group; not known, though one takes sound in and one sends it on;
  made by «WirePlumber [export]»;
- Easy Effects' sink and its effects, which have no `media.class`: not known; made by
  «easyeffects».

Acceptance: test `model_graph_rel_02`.

### MODEL-GRAPH-REL-03 — The same program

Nodes made by the same client, when the client is a program (MODEL-GRAPH-ORIGIN-01, 6), MUST
be known as one program's. Nothing shows it yet: it is kept for the views that will (the Rack,
the Mixer), and its test checks the model alone.

Cases:
- EasyEffects: its sink, its source and every effect, in every version;
- the system's nodes: not tied together by this relation.

Acceptance: test `model_graph_rel_03`.

## Names

### MODEL-GRAPH-NAME-01 — A node's name

A node's name MUST be the first of these that is set, by its origin (MODEL-GRAPH-ORIGIN-01):
- hardware: `node.description`, `node.nick`, `node.name`;
- program: its `application.name`, its client's `application.name`, its client's
  `application.process.binary`, `node.name`;
- any other: `node.description`, `node.name`.

A node with none of them has no name, and is known by its id (MODEL-GRAPH-NAME-03).

Cases:
- a card's sink: "Ryzen HD Audio Controller Analog Stereo";
- the MIDI bridge (no description): "Midi-Bridge";
- Firefox's stream: "Firefox"; a program whose name is only on its client: the client's;
- KDE's volume meters (no name anywhere but the client's binary): "plasmashell";
- an AirPlay speaker: "Kitchen";
- a node with no name at all (PipeWire allows it; none seen in the test graphs): its id only.

Acceptance: test `model_graph_name_01`.

### MODEL-GRAPH-NAME-02 — What a node carries

Below a node's name MUST be the first of `node.description` and `media.name` that is set and
differs from the name; if neither does, nothing.

Cases:
- OBS: "OBS Studio", below it "OBS Audio Capture";
- mpv: "mpv", below it what it plays;
- Teams: "Teams for Linux", below it the call;
- a headset's sink whose `media.name` is its name again: nothing below;
- mpv whose description and media name are "mpv" too: nothing below.

Acceptance: test `model_graph_name_02`.

### MODEL-GRAPH-NAME-03 — A node's id

Every node MUST be shown with its id, so two nodes with the same name are told apart.

Cases:
- six streams of Teams, all "Teams for Linux": six ids;
- two cameras, both "Integrated RGB Camera (V4L2)": two ids.

Acceptance: test `model_graph_name_03`.

### MODEL-GRAPH-NAME-04 — A port's name

A port's name MUST be its `port.name`, as PipeWire spells it.

Cases:
- a sink's port: "playback_FL"; its monitor: "monitor_FL";
- a MIDI port: "Midi Through: Port-0 (playback)".

Acceptance: test `model_graph_name_04`.

## Kinds

### MODEL-GRAPH-KIND-01 — A port's media type

A port's media type MUST be read from the `mediaType` of its `EnumFormat` parameter: `audio`
is audio, `video` is video, `application` with `control` is MIDI. Any other, or none, is
unknown.

Cases:
- a sink's `playback_FL`: audio;
- the MIDI bridge's ports: MIDI;
- a camera's `capture_1`: video;
- a port whose formats aren't known yet: unknown, until they are.

Acceptance: test `model_graph_kind_01`.

### MODEL-GRAPH-KIND-02 — A link's media type

A link's media type MUST be the media type of its output port.

Acceptance: test `model_graph_kind_02`.
