# Engine

The view of the graph as a block diagram, for seeing and changing what is linked to what:
audio, MIDI and video. What is deeper (system objects, metadata, problems, events) is in a
panel beside the graph, Under the hood, shown or hidden; with it, Engine leaves out nothing
(P-1). Under the hood has a specification of its own.

## What it is for

- See what is linked where now: a microphone, a program.
- Link two microphones into one program that records.
- Link each microphone to its own track of a program that records.
- Send one microphone through an effect and another straight on.
- Look deeper into PipeWire, in Under the hood.

## What is shown

### UI-ENGINE-SHOWN-01 — Every node with a port

The graph MUST show every node that has at least one port, whatever its media class, and
nodes with none. A node with no ports MUST NOT be on the graph; it is in Under the hood.

Cases:
- a filter's node with no media class and with ports: on the graph;
- `Dummy-Driver`, `Freewheel-Driver` (no ports): in Under the hood, not on the graph;
- Patchcord's own nodes, its level meters and cue included: on the graph, as any other;
- a node that is suspended or not running: shown.

Acceptance: test `ui_engine_shown_01` on the test graph.

### UI-ENGINE-SHOWN-02 — Every port

Engine MUST show every port of every node it shows.

Cases:
- a sink's monitor ports: shown;
- a node with no ports: shown, with none.

Acceptance: test `ui_engine_shown_02` on the test graph.

### UI-ENGINE-SHOWN-03 — Every link

Engine MUST show every link PipeWire lists, whatever its state.

Cases:
- a link that is paused or failed: shown;
- a link between two ports of the same node: shown.

Acceptance: test `ui_engine_shown_03` on the test graph.

### UI-ENGINE-SHOWN-04 — Every kind of media

Engine MUST show nodes, ports and links of every media type: audio, MIDI, video, and a type
it doesn't know.

Acceptance: test `ui_engine_shown_04` on the test graph.

### UI-ENGINE-SHOWN-05 — Live

A change in the graph MUST appear in Engine within `graph-update` (tokens.md) of PipeWire
reporting it, without the user doing anything.

Cases:
- a node, port or link added or removed;
- a property or parameter changed.

Acceptance: test `ui_engine_shown_05` on the test graph.

### UI-ENGINE-SHOWN-06 — The user's own action at once

What the user does in Engine (a cord dragged, a link made or removed) MUST be seen in the next
frame, without waiting for `graph-update`.

Acceptance: test `ui_engine_shown_06` on the test graph.

### UI-ENGINE-SHOWN-07 — Still when nothing changes

When the graph doesn't change and the user does nothing, Engine MUST NOT draw frames.

Cases:
- a program starts and its node, ports and links come in a burst: drawn once or a few times,
  not once a change.

Acceptance: test `ui_engine_shown_07` on the test graph: frames drawn are counted.
