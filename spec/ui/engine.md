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

## The block

### UI-ENGINE-BLOCK-01 — One block a node

Each node on the graph MUST be drawn as one block, `block-width` wide (tokens.md), as tall as
its rows of ports need.

Acceptance: test `ui_engine_block_01` on the test graphs.

### UI-ENGINE-BLOCK-02 — The frame shows the origin

A block's frame MUST be drawn in its node's origin colour (MODEL-GRAPH-ORIGIN-01; `origin-*`,
tokens.md), `frame-line` thick, with corners of `frame-radius`.

Cases:
- a sound card's sink: the hardware colour;
- each effect of EasyEffects: the program colour; its sink: the virtual colour.

Acceptance: test `ui_engine_block_02`; reference `design/ui/engine/layout.png`, «cases».

### UI-ENGINE-BLOCK-03 — What a block says

A block MUST show, top to bottom: the node's name (MODEL-GRAPH-NAME-01); its id and its
`media.class` as PipeWire spells it, or `no media class`; and, where there is one, what it
carries (MODEL-GRAPH-NAME-02).

Cases:
- OBS: «OBS Studio» / «120 · Stream/Input/Audio» / «OBS Audio Capture»;
- Bitwig, a JACK client: «130 · no media class».

Acceptance: test `ui_engine_block_03`; reference `design/ui/engine/layout.png`, «cases».

### UI-ENGINE-BLOCK-04 — A name that doesn't fit

A name longer than the block MUST be cut to fit, ending in `…`; with the pointer over it, the
whole name MUST be shown in a tooltip.

Acceptance: test `ui_engine_block_04`; reference `design/ui/engine/layout.png`, «a group of six».

### UI-ENGINE-BLOCK-05 — A node with no name

A node with no name (MODEL-GRAPH-NAME-01) MUST show its id where the name would be, in
`text-dim`.

Acceptance: test `ui_engine_block_05`; reference `design/ui/engine/layout.png`, «cases».

### UI-ENGINE-BLOCK-06 — Ports on the sides

A block MUST show its input ports on its left edge and its output ports on its right edge
(P-3), one row a port, in the order of their channel positions: `FL`, `FR`, `FC`, `LFE`,
`RL`, `RR`, `SL`, `SR`, `MONO`, then `AUX0`, `AUX1`, …, then the rest by name.

Cases:
- a 7.1 sink: eight inputs in that order, its eight monitors in the same order on the right;
- a JACK client with `in_1`, `in_2`, `midi_in`: by name.

Acceptance: test `ui_engine_block_06` on the test graphs.

### UI-ENGINE-BLOCK-07 — Room under the last port

Under a block's last row of ports MUST be `frame-radius` of room, no more, so a port's click
area never reaches into the frame's rounded corner.

Acceptance: test `ui_engine_block_07`; reference `design/ui/engine/layout.png`.

## Ports

### UI-ENGINE-PORT-01 — A port's dot

Each port MUST have a dot on its block's edge, where its row meets the frame: `port-dot`
across, in its port group's colour (UI-ENGINE-PORT-02), ringed in `port-dot-ring`.

Acceptance: test `ui_engine_port_01`; reference `design/ui/engine/layout.png`.

### UI-ENGINE-PORT-02 — Port groups and their colours

A port's colour MUST be its group's (`port-*`, tokens.md); left and right of a pair alike:

- front: `FL`, `FR`; center: `FC`; LFE: `LFE`; rear: `RL`, `RR`; side: `SL`, `SR`;
  mono: `MONO`;
- MIDI and video: by the port's media type (MODEL-GRAPH-KIND-01);
- AUX / other: `AUX0`, `AUX1`, …, any other channel position, and an audio port with none.

Cases:
- a stereo output: both dots the front colour;
- a pro-audio card's `capture_AUX0`…: AUX / other;
- a JACK client's `in_1`: AUX / other; its `midi_in`: MIDI;
- a program's own position, such as `PROBE_FL`: AUX / other.

Acceptance: test `ui_engine_port_02` on the test graphs; reference `design/tokens/palette.png`.

### UI-ENGINE-PORT-03 — Where a port is clicked

Each port MUST show the place to click it: a pill from the inside of the frame's line to
`pill-pad` past the end of its name, in `pill` for every port; square where it meets the
frame, round at its other end, never over the frame's line.

Acceptance: test `ui_engine_port_03`; reference `design/ui/engine/layout.png`.

### UI-ENGINE-PORT-04 — A port's name

A port's name (MODEL-GRAPH-NAME-04) MUST be in its pill, in the mono face. A pill MUST be no
wider than half the block less `pill-gap` when its node has ports on both sides, and than the
block less `pill-far` when on one side only; a name that doesn't fit MUST be cut, ending in
`…`, and with the pointer over it, the whole name MUST be shown in a tooltip.

Cases:
- the MIDI bridge (outputs only): its long port name runs to `pill-far` from the left frame;
- Bitwig (inputs and outputs): each pill at most half the block.

Acceptance: test `ui_engine_port_04`; reference `design/ui/engine/layout.png`, «cases».

## Links

### UI-ENGINE-LINK-01 — A link's line

A link MUST be drawn as one smooth curve, `link-width` thick, from its output port's dot,
leaving it to the right, to its input port's dot, entering it from the left.

Acceptance: test `ui_engine_link_01`; reference `design/ui/engine/layout.png`.

### UI-ENGINE-LINK-02 — A link's colour

A link MUST be drawn in its output port's colour (UI-ENGINE-PORT-02).

Cases:
- Firefox's `output_FL` to a sink: the front colour;
- a microphone's `capture_MONO` to OBS's `input_FL` and `input_FR`: the mono colour.

Acceptance: test `ui_engine_link_02` on the test graphs.

### UI-ENGINE-LINK-03 — A link's state

A link MUST be drawn by its state:
- `active`: as UI-ENGINE-LINK-01 and 02;
- `paused`, and the passing states `init`, `negotiating`, `allocating`, `unlinked`: dimmed to
  `link-paused`;
- `error`: in `error`, with a cross at its middle and PipeWire's reason under it on one line,
  cut to fit ending in `…`, whole in a tooltip with the pointer over it.

Cases:
- a link to a sink whose card is asleep: paused;
- a link between ports with no common format: in error, «no common format».

Acceptance: test `ui_engine_link_03` on the test graphs; reference `design/ui/engine/layout.png`,
«links».

### UI-ENGINE-LINK-04 — A passive link

A passive link (`link.passive`, or a passive port at either end) MUST be dashed, `link-dash`,
in whatever state it is.

Cases:
- a sink's monitor to a recorder, only listening: dashed; dashed and dimmed while paused.

Acceptance: test `ui_engine_link_04` on the test graphs; reference `design/ui/engine/layout.png`,
«links».

### UI-ENGINE-LINK-05 — Under blocks, clear of other ports

A link MAY pass under a block. It SHOULD NOT pass nearer than `link-clearance` to the dot of a
port it doesn't end at, so it doesn't look linked there; as few as the layout can find do
(UI-ENGINE-LAYOUT-04).

Acceptance: test `ui_engine_link_05` on the test graphs: every link's curve, sampled, against
every dot, counted; reference `design/ui/engine/layout.py`, its clearance check.

### UI-ENGINE-LINK-06 — A loop

A link whose input is left of its output (it closes a loop) MUST be drawn as the same kind of
curve, leaving to the right, swinging round below, and entering from the left; nothing else
marks it.

Cases:
- Bitwig's send to an EQ and the EQ's return to Bitwig: the return swings round below.

Acceptance: test `ui_engine_link_06`; reference `design/ui/engine/layout.png`, «the graph».

## Areas, drivers and groups

### UI-ENGINE-AREA-01 — Three areas

The graph MUST be laid out in three areas, top to bottom, each under its title:
- active: nodes a driver runs now (`running`);
- asleep: nodes with at least one link that no driver runs now (`idle`, `suspended`,
  `creating`, `error`);
- not linked: nodes with no link, whatever their state.

Sound passing inside a group (MODEL-GRAPH-REL-02) counts as a link, so a group's nodes are
never apart in «not linked» and «asleep».

Cases:
- Spotify paused, linked to an HDMI output: asleep;
- a microphone nothing records from: not linked;
- a USB card in error, a program linked to it: asleep;
- a filter-chain whose sink a program plays into and whose output goes nowhere yet: both
  asleep, in one frame.

Acceptance: test `ui_engine_area_01` on the test graphs; reference `design/ui/engine/layout.png`,
«the graph».

### UI-ENGINE-AREA-02 — A driver's nodes together

In the active area, the nodes one driver runs (`node.driver-id`) MUST be in a frame of their
own, `driver-line`, titled «DRIVER · id · name»; one driver's nodes never mixed with another's.
Its rate and quantum are not in the title: only the profiler tells them, and Patchcord listens
to it only while they are shown in PW-TOP (UI-ENGINE-UTH-04). Running
nodes whose driver PipeWire doesn't name (no `node.driver-id`) MUST be in a frame of their own,
titled «DRIVER · unknown»: their driver is not guessed (P-1). A running node that other nodes
name as their driver is that driver's, whether or not it names itself.

Cases:
- a Bluetooth headset and a USB interface, each with its own clock: two frames;
- «DRIVER · 47 · Scarlett 2i2 USB Analog Stereo»;
- an older PipeWire that gives no `node.driver-id`: its running nodes in «DRIVER · unknown»;
- PipeWire 1.6, which gives `node.driver-id` to the followers only: the driver in its own
  frame.

Acceptance: test `ui_engine_area_02` on the test graphs; reference `design/ui/engine/layout.png`,
«the graph».

### UI-ENGINE-AREA-03 — A group in a frame

The nodes of one group (MODEL-GRAPH-REL-02) MUST be put together in a dashed frame, titled
«GROUP · kind · SOUND PASSES INSIDE», the kind being `node.link-group` without its numbers. Where
the group's nodes tell which takes the sound in and which send it on, a dashed arrow MUST go
from the one to each of the others; where they don't, the frame alone. A group's frame is
inside its driver's.

Cases:
- a filter-chain: its sink, an arrow, its output stream;
- a combined sink and its five outputs: one arrow to each;
- a Bluetooth headset's internal stream and its microphone;
- a loopback of two streams only: the frame, no arrow.

Acceptance: test `ui_engine_area_03` on the test graphs; reference `design/ui/engine/layout.png`,
«the graph», «a group of six».

### UI-ENGINE-AREA-04 — A node in error

A node in `error` MUST have its frame in `error`, and over everything in its block a cross at
its middle with PipeWire's reason (`info.error`) under it on one line, cut to fit ending in `…`,
whole in a tooltip with the pointer over it.

Cases:
- «error changing node state: Device or resource busy».

Acceptance: test `ui_engine_area_04` on the test graphs; reference `design/ui/engine/layout.png`,
«the graph».

## Layout

### UI-ENGINE-LAYOUT-01 — Columns by the sound

In each driver's frame and in each of the other two areas, a node MUST stand in a column by how
far the sound has come: a node no link comes into is in the first column; any other is one
column right of the furthest node linking into it. A link that closes a loop
(UI-ENGINE-LINK-06) doesn't count. Sound passing inside a group counts as a link from the node
that takes it in to each that sends it on (UI-ENGINE-AREA-03), so a group's nodes stand left to
right too.

Cases:
- a microphone, Bitwig recording it, the Scarlett playing Bitwig: three columns;
- Bitwig sends to an EQ that returns to Bitwig and plays to the Scarlett: Bitwig, then the
  EQ's sink, then its output, then the Scarlett; the return is the loop;
- a Bluetooth headset's internal stream, then its microphone, then what records it.

Acceptance: test `ui_engine_layout_01` on the test graphs.

### UI-ENGINE-LAYOUT-02 — A group stays together

A group's nodes MUST stand next to each other, with nothing else inside its frame.

Acceptance: test `ui_engine_layout_02` on the test graphs.

### UI-ENGINE-LAYOUT-03 — Order in a column

In each column, nodes MUST be ordered so that links cross as little as can be found within
`layout-time` (tokens.md).

Acceptance: test `ui_engine_layout_03` on the test graphs: crossings counted against a
reference order.

### UI-ENGINE-LAYOUT-04 — Clear of other ports

Where a link would pass too near another port's dot (UI-ENGINE-LINK-05), the nodes in the
columns MUST be reordered, and moved down by at most `most-moved`, so that as few links do as
can be found within `layout-time`. On a dense graph some may still: a link crossing a column of
blocks can pass clear only between them.

Cases:
- Firefox playing into an EQ that stands beside Bitwig, its links passing Bitwig's `out_3`:
  the EQ moved below Bitwig.

Acceptance: test `ui_engine_layout_04` on the test graphs: the links too near a port counted,
no more than the count recorded for each graph.

### UI-ENGINE-LAYOUT-05 — A big graph

A graph bigger than the window MUST be laid out the same; it is zoomed and moved
(«Navigation»).

Acceptance: test `ui_engine_layout_05` on the largest test graph.

### UI-ENGINE-LAYOUT-06 — Blocks stay where they are

When the graph changes, nodes already on it MUST keep their places; a new node MUST be put in
the nearest place that keeps UI-ENGINE-LAYOUT-01 to 04. The whole graph is laid out afresh
only when the user asks, or when the rules can't be kept otherwise.

Cases:
- a program starts and plays to the Scarlett: its block appears, nothing else moves;
- a node goes away: the others stay, its place left empty until the graph is laid out afresh.

Acceptance: test `ui_engine_layout_06` on the test graphs: nodes added and removed, the
others' places compared.

## Selection

One thing is selected at a time: a node, a port or a link. What isn't tied to it is dimmed,
blocks, links and frames alike: faded to `dim`, its colours turned grey, its lines dotted
(`dim-dash`); a dimmed block's body stays solid, so nothing under it shows through. A group's
or a driver's frame that holds a node left as it is stays as it is. The selection's colour is
`selected`.

### UI-ENGINE-SELECT-01 — A node selected

A selected node's frame MUST be in `selected`, `frame-line-selected` thick; its ports' dots
in `selected`; every link of it, in and out, in `selected` and `link-width-selected`. The
nodes it is linked to MUST stay as they are; everything else MUST be dimmed.

Acceptance: test `ui_engine_select_01`; reference `design/ui/engine/layout.png`, «a node
selected».

### UI-ENGINE-SELECT-02 — A port selected

A selected port's pill MUST be in `selected`, over the frame's line, its name in
`selected-ink`, bold; its dot in `selected`. Nothing else turns `selected`. Its node, its
links and the nodes they reach MUST stay as they are; everything else MUST be dimmed.

Acceptance: test `ui_engine_select_02`; reference `design/ui/engine/layout.png`, «a port
selected».

### UI-ENGINE-SELECT-03 — A link selected

A selected link MUST be in `selected` and `link-width-selected`, drawn over the blocks it
passes under; the ports at both its ends as a selected port (UI-ENGINE-SELECT-02). The two
nodes it joins MUST stay as they are; everything else MUST be dimmed.

Acceptance: test `ui_engine_select_03`; reference `design/ui/engine/layout.png`, «a link
selected».

### UI-ENGINE-SELECT-04 — The pointer changes nothing

With the pointer over a node, a port or a link, and nothing pressed, nothing MUST change on
the graph, but for the tooltips of UI-ENGINE-BLOCK-04, UI-ENGINE-PORT-04, UI-ENGINE-LINK-03
and UI-ENGINE-AREA-04.

Acceptance: test `ui_engine_select_04`.

## Inspector

Everything PipeWire has on the selected object, as it has it. This is its first form; more will
come in later versions.

### UI-ENGINE-INSPECT-01 — Beside the graph

The inspector, when on, MUST stand at the graph's right, `inspector-width` wide at first, the
window's whole height; above Under the hood when that is on (UI-ENGINE-UTH-01). Under its
header, the object's name, and under it what the object is: its type, its id, then what tells
it apart; values as PipeWire spells them:

| Selected | Name | Under it |
|---|---|---|
| a node | as its block says (UI-ENGINE-BLOCK-03): «Scarlett 2i2 USB Analog Stereo» | «node 47 · Audio/Sink» |
| a port | its node's name and `port.name`: «Scarlett 2i2 USB Analog Stereo · playback_FL» | «port 167 · input» |
| a link | its two nodes' names: «Firefox → Speakers EQ» | «link 85 · output_FL → playback_FL» |
| a device | `device.description`: «Scarlett 2i2 USB» | «device 52 · Audio/Device» |
| a client | `application.name`: «Firefox» | «client 33» |
| a module | `module.name`: «libpipewire-module-rt» | «module 1» |
| a factory | `factory.name`: «support.node.driver» | «factory 14 · PipeWire:Interface:Node» |
| metadata | `metadata.name`: «default» | «metadata 38» |
| the core | `core.name`: «pipewire-0» | «core 0» |
| anything else | its type: «Profiler» | «profiler 5» |

An object without the name its row asks for MUST be named by its type, as the last row.

Acceptance: test `ui_engine_inspect_01`; reference `design/ui/engine/inspector.png`, «1», «3».

### UI-ENGINE-INSPECT-02 — As PipeWire has it

The inspector MUST show every key and value PipeWire gives for the object, spelled as PipeWire
spells them: no key renamed, no value turned into a nicer one, nothing explained of our own. It
MAY only lay them out: in tabs, folded, wrapped.

Cases:
- `error` with no error: «null»; `node.driver`: «true».

Acceptance: test `ui_engine_inspect_02` on the test graphs: every key of the object found.

### UI-ENGINE-INSPECT-03 — Three tabs

The inspector MUST show three classic tabs, each with how many it holds, the one shown joined to
the sheet under it, the others behind: INFO (the object's own fields), PROPS (its properties),
PARAMS (its parameters). INFO and PROPS MUST be a line a key, the key then its value; PARAMS a
folding heading a parameter («EnumFormat · 1»), its content as JSON, indented, as `pw-dump`
gives it. A value too long for a line MUST go on to the next.

Acceptance: test `ui_engine_inspect_03`; reference `design/ui/engine/inspector.png`, «1», «2».

### UI-ENGINE-INSPECT-04 — Patchcord's own

For a node or a link Patchcord runs, the inspector MUST say so first, above the tabs: that
Patchcord makes and takes it away itself, so it can't be changed by hand.

Acceptance: test `ui_engine_inspect_04`; reference `design/ui/engine/inspector.png`, «4».

### UI-ENGINE-INSPECT-05 — Nothing selected

With nothing selected, the inspector MUST be empty but for «Select a node, a port or a link».

Acceptance: test `ui_engine_inspect_05`; reference `design/ui/engine/inspector.png`, «5».

## Under the hood

What is deeper than the graph: all PipeWire knows, as it has it, in tables. This is its first
form; more will come.

### UI-ENGINE-UTH-01 — Under the graph

Under the hood, when on, MUST stand at the window's bottom, its whole width, under the graph and
under the inspector, which are made shorter by it; `uth-height` high at first, with classic
tabs as the inspector's (UI-ENGINE-INSPECT-03): SYSTEM, OBJECTS, PW-TOP, EVENTS, PROBLEMS, each
but SYSTEM and PW-TOP with how many it holds. Keys and values MUST be as PipeWire spells them
(UI-ENGINE-INSPECT-02); a value too long MUST go on to the next line.

Acceptance: test `ui_engine_uth_01`; reference `design/ui/engine/uth.png`.

### UI-ENGINE-UTH-02 — SYSTEM

SYSTEM MUST show PipeWire's core (its fields and properties), the `settings` and `default`
metadata, and the session manager's client (its name and versions). Nothing else of the system
is shown (P-2).

Acceptance: test `ui_engine_uth_02`; reference `design/ui/engine/uth.png`, «1».

### UI-ENGINE-UTH-03 — OBJECTS

OBJECTS MUST list every object PipeWire lists, a row each: its id, type, version, serial and
name, the name being what PipeWire calls it for its type: `node.name`, `port.name`,
`module.name`, `factory.name`, a client's `application.name`, `metadata.name`, `device.name`;
a link has none. The selected object's row MUST be marked in `selected`.

Acceptance: test `ui_engine_uth_03` on the test graphs; reference `design/ui/engine/uth.png`, «2».

### UI-ENGINE-UTH-04 — PW-TOP

PW-TOP MUST show what `pw-top` shows, from PipeWire's profiler: each driver, the nodes it runs
under it, and for each its state, id, quantum, rate, wait, busy, W/Q, B/Q, errors, format and
name. With no profiler loaded in PipeWire (none in the objects PipeWire lists), it MUST say so;
Patchcord doesn't load one into PipeWire. To read the one there is, Patchcord loads the
profiler's protocol into its own connection, as `pw-top` does: nothing in PipeWire changes by
it.

Patchcord MUST listen to the profiler only while Under the hood shows PW-TOP or PROBLEMS: while
a driver runs, the profiler sends every one of its cycles, hundreds a second, and taking them
cost 1 % of a core, measured, over `idle-cpu` (QUALITY-PERFORMANCE-IDLE-01). Elsewhere it
doesn't listen, and nothing of the profiler is shown.

Acceptance: test `ui_engine_uth_04`; reference `design/ui/engine/uth.png`, «3», «6».

### UI-ENGINE-UTH-05 — EVENTS

EVENTS MUST list what PipeWire reports, as it comes: the time, added, changed or removed, the
type, the id, and for a change the fields PipeWire names as changed with their new values. It
MUST keep the last `events-kept`; past them the oldest goes, so its memory doesn't grow while
Patchcord runs (QUALITY-PERFORMANCE-MEMORY-02).

Acceptance: test `ui_engine_uth_05`; reference `design/ui/engine/uth.png`, «4».

### UI-ENGINE-UTH-06 — PROBLEMS

PROBLEMS MUST list only what PipeWire itself calls one: a node or a link in `error`, with its
reason, and a driver's errors from the profiler, while it is listened to (UI-ENGINE-UTH-04).
Patchcord adds no judgement of its own.

Acceptance: test `ui_engine_uth_06`; reference `design/ui/engine/uth.png`, «5».
