# The graph

What Patchcord reads from PipeWire, and how it names it. Every view uses this.

## Names

### MODEL-GRAPH-NAME-01 — A node's name

A node's name MUST be the first of these properties that is set: `node.description`,
`application.name`, `node.name`.

Cases:
- a card's sink: `node.description`, "Ryzen HD Audio Controller Analog Stereo";
- a program's stream: `application.name`, "Teams for Linux";
- a stream with neither, such as KDE's video streams: `node.name`, "plasmashell";
- the MIDI bridge: `node.name`, "Midi-Bridge".

Acceptance: test `model_graph_name_01` on the test graph.

### MODEL-GRAPH-NAME-02 — What a node carries

A node's `media.name`, where it is set and differs from the node's name, MUST be shown with
it, below it.

Cases:
- fooyin's stream: "fooyin", below it "Playback";
- a headset's sink whose `media.name` is its name again: nothing below.

Acceptance: test `model_graph_name_02` on the test graph.

### MODEL-GRAPH-NAME-03 — A node's id

Every node MUST be shown with its id, so two nodes with the same name are told apart.

Cases:
- six streams of Teams, all "Teams for Linux": six ids;
- two cameras, both "Integrated RGB Camera (V4L2)": two ids.

Acceptance: test `model_graph_name_03` on the test graph.

### MODEL-GRAPH-NAME-04 — A port's name

A port's name MUST be its `port.name`, as PipeWire spells it.

Cases:
- a sink's port: "playback_FL"; its monitor: "monitor_FL";
- a MIDI port: "Midi Through: Port-0 (playback)".

Acceptance: test `model_graph_name_04` on the test graph.
