# Glossary

One term, one meaning. The specification uses these words exactly as defined here.

A word PipeWire already uses keeps PipeWire's meaning. Something of Patchcord's own gets a
word of its own, never one of PipeWire's.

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
- **Stream**: a program's node that plays (`Stream/Output/Audio`) or records
  (`Stream/Input/Audio`).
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
- **Under the hood**: the panel beside Engine's graph, shown or hidden, with everything
  PipeWire knows, as tables: every object, its properties and parameters, the processing
  load (as `pw-top`), problems and events.
- **Rackmount**: one piece of equipment in the rack. What it stands for in the graph is set
  by the specification.
- **Patch cord**: a link drawn in the rack.
- **Cue**: listening to a port.
