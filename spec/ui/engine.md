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

### ENG-1 — Every node with a port

The graph MUST show every node that has at least one port, whatever its media class, and
nodes with none. A node with no ports MUST NOT be on the graph; it is in Under the hood.

Cases:
- a filter's node with no media class and with ports: on the graph;
- `Dummy-Driver`, `Freewheel-Driver` (no ports): in Under the hood, not on the graph;
- Patchcord's own nodes, its level meters and cue included: on the graph, as any other;
- a node that is suspended or not running: shown.

Acceptance: test `eng_1` on the test graph.

### ENG-2 — Every port

Engine MUST show every port of every node it shows.

Cases:
- a sink's monitor ports: shown;
- a node with no ports: shown, with none.

Acceptance: test `eng_2` on the test graph.

### ENG-3 — Every link

Engine MUST show every link PipeWire lists, whatever its state.

Cases:
- a link that is paused or failed: shown;
- a link between two ports of the same node: shown.

Acceptance: test `eng_3` on the test graph.

### ENG-4 — Every kind of media

Engine MUST show nodes, ports and links of every media type: audio, MIDI, video, and a type
it doesn't know.

Acceptance: test `eng_4` on the test graph.

### ENG-5 — Live

A change in the graph MUST appear in Engine within `graph-update` (tokens.md) of PipeWire
reporting it, without the user doing anything.

Cases:
- a node, port or link added or removed;
- a property or parameter changed.

Acceptance: test `eng_5` on the test graph.

### ENG-6 — The user's own action at once

What the user does in Engine (a cord dragged, a link made or removed) MUST be seen in the next
frame, without waiting for `graph-update`.

Acceptance: test `eng_6` on the test graph.

### ENG-7 — Still when nothing changes

When the graph doesn't change and the user does nothing, Engine MUST NOT draw frames.

Cases:
- a program starts and its node, ports and links come in a burst: drawn once or a few times,
  not once a change.

Acceptance: test `eng_7` on the test graph: frames drawn are counted.
