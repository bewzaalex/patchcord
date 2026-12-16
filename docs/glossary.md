# Glossary

One term, one meaning. The specification uses these words exactly as defined here.

A word PipeWire already uses keeps PipeWire's meaning. Something of Patchcord's own gets a
word of its own, never one of PipeWire's. A word that many things have, such as frame, never
stands alone as a term: it is named with whose it is (block frame, group frame), so a new one
gets its own name and takes none from the others.

## PipeWire

- **Object**: anything PipeWire lists, with an id and properties: a node, a port, a link, a
  device, a client, metadata.
- **Graph**: all the nodes, ports and links at one moment.
- **Node**: an object that takes in or gives out media through its ports, such as a sound
  card's output or a program's playback.
- **Media class** (`media.class`): what kind of node it is, such as `Audio/Sink`,
  `Audio/Source`, `Stream/Output/Audio`. Some nodes have none.
- **Sink**: a node that takes in sound to play it (`Audio/Sink`).
- **Source**: a node that gives out sound it captures (`Audio/Source`).
- **Stream**: a node whose media class begins with `Stream/`: most often a program's that plays
  (`Stream/Output/Audio`) or records (`Stream/Input/Audio`), but a device or the session
  manager makes some too, as a Bluetooth phone's or WirePlumber's internal capture.
- **Port**: one input or output of a node. For audio, a port usually carries one channel; a
  node in passthrough mode has one port for all its channels.
- **Channel position**: which channel a port carries (`audio.channel`): `FL`, `FR`, `MONO`, ….
  A node lists its channels in `audio.position`.
- **Monitor port**: an output port of a sink that gives out what the sink plays.
- **Link**: a connection from one output port to one input port.
- **Device**: what makes nodes for a piece of hardware, such as a sound card, a Bluetooth
  headset or a camera. It has profiles and routes.
- **Profile**: which set of nodes a device offers at a time, such as a card's
  `output:analog-stereo+input:analog-stereo` or `off`, or a headset's `a2dp-sink` or
  `headset-head-unit`.
- **Route**: the destination a device's node plays to or records from, such as speakers or
  headphones. PulseAudio and its tools call it a port; here "port" is only a node's port.
- **Client**: a program connected to PipeWire.
- **Metadata**: an object holding keys and values; the one named `default` holds the names
  of the default sink and source.
- **Default sink / source**: where a new stream plays or records from unless it asks for
  another.
- **Driver**: a node that starts each cycle of processing, by its own clock (a sound card, a
  Bluetooth headset) or a timer; the nodes linked with it run in its cycles
  (`node.driver-id`). A node can be one when `node.driver` is true; of those linked
  together, PipeWire picks the one with the highest `priority.driver`.
- **Quantum**: how many samples one cycle of a driver takes; with the rate it gives the
  latency, such as 1024 at 48 kHz: 21.3 ms.
- **WirePlumber**: the session manager: it links new streams and chooses profiles and routes.
  What the user chose (the default sink and source, a device's profile and route, where a
  program plays) it keeps between runs.

## Patchcord

Patchcord's own terms are added here as the vision and the specification name them.

- **Mixer**: the view for setting volumes and choosing what plays and records where.
- **Rack**: the view where the graph is drawn as a rack of rackmounts linked with patch
  cords.
- **Engine**: the view of the graph as a block diagram: every node that has ports, with its
  ports and links as PipeWire has them, linked by hand.
- **Under the hood**: the panel under Engine's graph, shown or hidden, with everything
  PipeWire knows, as tables: every object, its properties and parameters, the processing
  load (as `pw-top`), problems and events; and what Patchcord said.
- **Rackmount**: one piece of equipment in the rack. What it stands for in the graph is set
  by the specification.
- **Patch cord**: a link drawn in the rack.
- **Cue**: listening to a port.
- **Origin**: where a node comes from: Patchcord, internal, hardware, network, virtual,
  program or unknown (MODEL-GRAPH-ORIGIN-01).
- **Patchcord's own**: a node made by Patchcord's own client (MODEL-GRAPH-ORIGIN-01), and
  its ports and links. Patchcord makes none yet; its first, the level meters, come with the
  Rack.
- **Group**: nodes with the same `node.link-group`: linked internally, as PipeWire documents
  it, with no link between them; how sound goes inside is inferred (MODEL-GRAPH-REL-02). Its
  maker is the client that made its members, where one did.
- **Block**: a node as Engine draws it.
- **Block frame**: a block's outline, in its node's origin colour.
- **Group frame**: the dashed outline round a group's blocks, its title on its top line.
- **Drawn frame**: one picture of the window, as Patchcord draws it on screen.
- **Pill**: the place on a block where a port's name stands and where the port is clicked.
- **Port colour**: the colour a port, its dot and its links are drawn in, by its channel
  position or its media type: front, center, LFE, rear, side, mono, MIDI, video, AUX / other
  (UI-ENGINE-PORT-02).
- **Passive link**: a link that doesn't keep what it joins running (`link.passive`, or a
  passive port at an end); drawn dashed.
- **Carried link**: a new link, or an end of the selected one, pressed on a port and moved, not
  yet let go (BEHAVIOR-ENGINE-LINK-01, 04).
- **Panel**: a part of the window with a toolbar button of its own, over the graph's room or
  beside it: Devices, Under the hood and the inspector.
- **Inspector**: the panel at Engine's right that shows everything PipeWire gives for what is
  selected, and what Patchcord infers of it, said to be inferred.
- **Toolbar**: the strip at the window's top: the view, undo and redo, arrange, fit, 1:1, the
  zoom, the find field, Devices and the panels.
- **Graph's room**: the part of the window Engine's graph is seen in: the window less the
  toolbar, the inspector and Under the hood shown, and Devices where it is a band; Devices in
  its corner stands over the room, taking none of it (UI-ENGINE-TOOLBAR-01).
- **Devices**: the panel in the graph's corner, or the band under the toolbar where the panel
  doesn't fit, where every audio device's profile, its nodes' routes, and the default input
  and output are seen and chosen. In its corner it stands over the graph's room, as the inspector
  and Under the hood stand beside it; the toolbar names it apart from them.
- **Find field**: the field in the toolbar where nodes are found by what their blocks show.
- **Toast**: a message over the window's bottom: an error stays until closed, or until what it
  says is no longer so; a notice goes by itself.
- **Chain**: nodes joined by links, either way, or by being in one group, which counts as
  linked; Engine lays each out as one, left to right as the sound goes.
- **Natural order**: names in order with no difference between capital and small letters, and
  a number in a name taken as a number: «Card 2» before «Card 10».
- **Area**: one of Engine's two parts of the graph, top to bottom: the chains, and not linked.
- **Key context**: what a key is pressed in: Patchcord as a whole («anywhere»), or a view
  (Engine, Rack, Mixer) and, within it, what is going on (the graph, a link carried, a field
  being typed in, a list open). A key means one thing in a key context; the same key may mean
  another in another.
