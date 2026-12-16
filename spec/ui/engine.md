# Engine

The view of the graph as a block diagram, for seeing and changing what is linked to what:
audio, MIDI and video. What is deeper (system objects, metadata, problems, events) is in a
panel under the graph, Under the hood, shown or hidden; with it, Engine leaves out nothing
(P-1).

## What it is for

- See what is linked where now: a microphone, a program.
- Link two microphones into one program that records.
- Link each microphone to its own track of a program that records.
- Send one microphone through an effect and another straight on.
- Look deeper into PipeWire, in Under the hood.

## What is shown

### UI-ENGINE-SHOWN-01 — Every node with a port

The graph MUST show every node that has at least one port, whatever its media class, a node
with no media class included. A node with no ports MUST NOT be on the graph; it is in Under the hood.

Cases:
- a filter's node with no media class and with ports: on the graph;
- `Dummy-Driver`, `Freewheel-Driver` (no ports): in Under the hood, not on the graph;
- Patchcord's own nodes: on the graph, as any other;
- a node that is suspended or not running: shown.

Acceptance: test `ui_engine_shown_01`.

### UI-ENGINE-SHOWN-02 — Every port

Engine MUST show every port of every node it shows.

Cases:
- a sink's monitor ports: shown.

Acceptance: test `ui_engine_shown_02` on the test graphs.

### UI-ENGINE-SHOWN-03 — Every link

Engine MUST show every link PipeWire lists, whatever its state.

Cases:
- a link that is paused or failed: shown;
- a link between two ports of the same node: shown.

Acceptance: test `ui_engine_shown_03` on the test graphs.

### UI-ENGINE-SHOWN-04 — Every kind of media

Engine MUST show nodes, ports and links of every media type: audio, MIDI, video, and a type
it doesn't know.

Acceptance: test `ui_engine_shown_04`.

### UI-ENGINE-SHOWN-05 — Live

A change in the graph MUST appear in Engine within `graph-update` (tokens.md) of PipeWire
reporting it, without the user doing anything.

Cases:
- a node, port or link added or removed;
- a property or parameter changed.

Acceptance: test `ui_engine_shown_05`.

### UI-ENGINE-SHOWN-06 — The user's own action at once

What the user does in Engine (a link carried, a selection, the graph zoomed or moved) MUST be
seen in the next drawn frame, without waiting for `graph-update`. A link the user makes or takes
away MUST be seen as PipeWire reports it, made or gone, within `graph-update`
(UI-ENGINE-SHOWN-05): Patchcord never shows a link PipeWire doesn't list, nor hides one it
does (P-1).

Cases:
- a link carried to a port: the carried line and the ring at once; the link itself once
  PipeWire lists it;
- Delete on a link: the selection cleared at once; the line gone once PipeWire no longer lists
  it.

Acceptance: test `ui_engine_shown_06`.

### UI-ENGINE-SHOWN-07 — Still when nothing changes

When the graph doesn't change and the user does nothing, Engine MUST NOT draw the window again,
but for what moves by itself (QUALITY-PERFORMANCE-IDLE-01).

Cases:
- a program starts and its node, ports and links come in a burst: drawn once or a few times,
  not once a change.

Acceptance: test `ui_engine_shown_07`: frames drawn are counted.

### UI-ENGINE-SHOWN-08 — What is inferred is told

Engine MUST show as fact only what PipeWire reports (P-2). What it shows inferred MUST be
listed here, and where it is shown the user MUST be told that it is inferred and from what:

- a node's origin, its block's frame colour (MODEL-GRAPH-ORIGIN-01): told in the inspector, as
  UI-ENGINE-INSPECT-01 words it;
- how sound goes inside a group, its arrows (MODEL-GRAPH-REL-02, UI-ENGINE-AREA-03): told by
  the pointer over an arrow.

Acceptance: test `ui_engine_shown_08`: each place listed tells it; reference
`design/ui/engine/layout.png`, «a group», and `design/ui/engine/inspector.png`, «1».

## The toolbar

### UI-ENGINE-TOOLBAR-01 — A strip over the window

The toolbar MUST stand at the window's top, its whole width, `toolbar-height` high, with no box
round anything in it; the graph, the inspector and Under the hood stand under it. From the
left: the view; undo and redo; arrange, fit and 1:1; the zoom, − its number +; the find field;
and at the right Devices, Under the hood, then the inspector, rightmost, as it stands at the
window's right. A line in `area-line` parts each group from the next, and the strip from what is under
it; its ground is `panel-ground`. The graph's room is the window less the toolbar, the
inspector, Under the hood, and Devices where it is a band (UI-ENGINE-DEVICES-01):
the graph fits that room, zooms about its middle, and is moved by a carried link near its edges
(BEHAVIOR-ENGINE-NAV-01, NAV-03, EDGE-01).

Cases:
- Mixer and Rack not made yet: the view is Engine alone.

Acceptance: test `ui_engine_toolbar_01`; reference `design/ui/engine/toolbar.png`, «1», «5»,
«6»; `design/ui/engine/devices.png`, «A».

### UI-ENGINE-TOOLBAR-02 — Icons and words

The view, each panel and Devices MUST show an icon, `toolbar-icon` across, and its word; undo, redo, −
and + an icon alone; arrange, fit and 1:1 a word; the find field, closed, a magnifier and «Find a
node», the magnifier in `text-dim`. Words in `font-mono`, `size-toolbar`; «Find a node» and what is typed in `font-sans`,
`size-field`, as the find field's (BEHAVIOR-ENGINE-FIND-01). What is on, the view shown, a panel or Devices on, MUST be in `selected`, icon and word; a
panel or Devices off, the zoom's number and «Find a node» in `text-dim`; undo with nothing to undo, redo
with nothing to do again, both while the connection to PipeWire is lost, − at `zoom-min` and +
at `zoom-max`, in `area-line`, their tooltips as ever; the rest in `text`. The zoom is said as a whole
percent, rounded, no space: «64%»; its number MUST end at one place, room for `zoom-max` left of
it, so − and + never move.

Acceptance: test `ui_engine_toolbar_02`; reference `design/ui/engine/toolbar.png`, «1», «4».

### UI-ENGINE-TOOLBAR-03 — What each says

The pointer over each button of the toolbar MUST show a tooltip of what it does and its key, and
the ground under the button, icon or word, MUST turn `sheet`. The key is the one `spec/behavior/keys.md` gives
that action, never written again here: «WHAT · KEY»; with no key, «WHAT». What each does: the
view, «Engine: every node, port and link as a block diagram», no key; «Arrange the graph afresh»,
«Fit the whole graph in the window», «Zoom 100%», «Zoom out», «Zoom in», «Find a node»,
«Devices», «Under the hood», «Inspector». Over undo and redo it MUST say exactly the step they undo or do again,
its nodes named as their blocks name them and its ports by `port.name`:

| Step | Undo | Redo |
|---|---|---|
| a link made | «Undo · take the link Firefox output_FL → Speakers EQ playback_FL away» | «Redo · link Firefox output_FL → Speakers EQ playback_FL again» |
| a link taken away | «Undo · link … again» | «Redo · take the link … away» |
| a link's end moved | «Undo · move the link back to Speakers EQ playback_FL» | «Redo · move the link to Scarlett playback_FL» |
| none | «Nothing to undo» | «Nothing to redo» |
| the connection lost (INTEGRATION-PIPEWIRE-LOST-02) | «Can't undo while the connection to PipeWire is lost» | «Can't redo while the connection to PipeWire is lost» |

each followed by « · » and its key.

Cases:
- Arrange, its key A: «Arrange the graph afresh · A».
- the view, Engine: «Engine: every node, port and link as a block diagram»; clicked, nothing
  (BEHAVIOR-ENGINE-TOOLBAR-01).

Acceptance: test `ui_engine_toolbar_03`; reference `design/ui/engine/toolbar.png`, «2», «3», «4».

### UI-ENGINE-TOOLBAR-04 — A narrow window

Where all of the toolbar doesn't fit the window's width, its parts MUST give up room in this
order, each only while it still doesn't fit: the find field, closed, its magnifier alone; then
arrange, fit and 1:1 their icons; then the panels' buttons their icons alone. The find field, open, is no
wider than the room left to it, nor narrower than `find-min`; where that room is less than
`find-min`, it MUST stand over the panels' buttons. The window MUST NOT be made
narrower than the toolbar at its narrowest with the find field closed, nor than the find
field opened there needs to stand whole in it, `find-min` wide.

Cases:
- the window at its narrowest, the find field opened: `find-min` wide, over the panels'
  buttons, whole in the window;
- typing on in it: it stays that wide, what is typed cut at its start (BEHAVIOR-ENGINE-FIND-01).

Acceptance: test `ui_engine_toolbar_04`; reference `design/ui/engine/toolbar.png`, «7», «8», «9»,
«10»;
`design/ui/engine/devices.png`, «G».

## Tooltips

### UI-ENGINE-TIP-01 — A tooltip in the window

A tooltip MUST stand `tip-offset` right of and below the pointer, on `tip-ground`, and be seen
whole: where it would cross the window's right edge, it MUST move left as far as it must;
where it would cross the bottom edge, it MUST stand above the pointer instead.

Cases:
- the pointer over the inspector's button, at the window's right: the tooltip moved left;
- a cut name on the lowest block, near the window's bottom: its tooltip above the pointer;
- a tooltip wider than the window: from the window's left edge.

Acceptance: test `ui_engine_tip_01`.

## Lines

### UI-ENGINE-LINE-01 — One kind of line between Engine's parts

Every line parting Engine's parts MUST be one line, `area-line`, `line-width` thick: under the toolbar and
between its groups, under «not linked», and between the graph and a panel. A panel's edge that
drags (BEHAVIOR-ENGINE-INSPECT-02, UTH-02) MUST be that line too, with three dots in its middle,
`grip-inset` inside the panel from it, in `text-dim`; with the pointer over it, the dots in
`text`; while it is dragged, the line in `selected`. A panel MUST have no line at the window's
edges: only the one parting it from the graph, or from another panel.

Acceptance: test `ui_engine_line_01`; reference `design/ui/engine/edges.png`, «1», «2», «3».

### UI-ENGINE-LINE-02 — The panels' shadow

The panels, Devices over the graph's room and the inspector and Under the hood beside it, MUST cast one `shadow` on
it, as one shape: no drop, the same at every edge that faces the graph, and one where two panels
meet, never two over each other. Where `render.shadows` is false, none.

Cases:
- the inspector and Under the hood on: their shadow round the corner where they meet, one;
- Devices alone: its shadow at its right and bottom.

Acceptance: test `ui_engine_line_02`; reference `design/ui/engine/devices.png`, «B», «D», «K».

### UI-ENGINE-LIGHT-01 — The graph's room lit

The graph's room MUST be lit by `scene-light`: brightest at `scene-light-middle`, darker toward
its edges, reaching `scene-light-reach`; an oval as the room is, so it looks the same in any
window. Its colour MUST change smoothly, with no ring where one shade the screen shows meets the
next: each pixel's shade moved by less than one step, in a pattern too fine to be seen. It MUST
be fixed to the room, not to the graph: the graph moved or zoomed, it stays; the
room changed (the window resized, a panel shown or hidden, its edge dragged), it is the new
room's. The panels are not lit. What on the graph is drawn in the ground's
colour, so nothing under it shows through, MUST take the light where it stands: a dimmed block's
body, `block` faded onto it (UI-ENGINE-SELECT); the ground under a dimmed port's dot; an error
mark's ring and cross. Where `render.scene_light` is false, the room is `background` alone, and
they take `background`.

Cases:
- the graph moved and zoomed: the light where it was;
- the inspector shown: the light the narrower room's, its middle moved with it;
- a dimmed block at the light's middle and one at its edge: each its body the light where it
  stands, faded with `block`;
- `render.scene_light` false: `background`, no light.

Acceptance: test `ui_engine_light_01`; `ui_engine_light_01_drawn`: on a GPU, the light as
tokens.md gives it within a step, and no run of one shade along it as long as a ring is wide;
reference `design/ui/engine/devices.png`, «B»;
`design/ui/engine/inspector.png`, «1», dimmed blocks on the light.

## The block

### UI-ENGINE-BLOCK-01 — One block a node

Each node on the graph MUST be drawn as one block in `block`, on the graph's ground
(UI-ENGINE-LIGHT-01), `block-width` wide (tokens.md): `block-head` for what it says
(UI-ENGINE-BLOCK-03), then `port-row` a row of ports.

Acceptance: test `ui_engine_block_01` on the test graphs.

### UI-ENGINE-BLOCK-02 — The block frame shows the origin

A block's frame MUST be drawn in its node's origin colour (MODEL-GRAPH-ORIGIN-01; `origin-*`,
tokens.md), `frame-line` thick, with corners of `frame-radius`.

Cases:
- a sound card's sink: the hardware colour;
- each effect of EasyEffects: the program colour; its sink: the virtual colour.

Acceptance: test `ui_engine_block_02`; reference `design/ui/engine/layout.png`, «cases».

### UI-ENGINE-BLOCK-03 — What a block says

A block MUST show, top to bottom: the node's name (MODEL-GRAPH-NAME-01), in `font-sans`,
`size-name`, `text`; its id and its `media.class` as PipeWire spells it, or `no media class`, in
`font-mono`, `size-detail`, `text-dim`; and, where there is one, what it carries
(MODEL-GRAPH-NAME-02), in `font-sans`, `size-carries`, `text-dim`.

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
`RL`, `RR`, `SL`, `SR`, `MONO`, then `AUX0`, `AUX1`, …, then the rest in natural order of
their names.

Cases:
- a 7.1 sink: eight inputs in that order, its eight monitors in the same order on the right;
- a JACK client with `in_1`, `in_2`, `midi_in`: by name;
- REAPER with `in1`, `in2`, `in10`, `MIDI Input 2`: in that order, not `MIDI Input 2` first
  nor `in10` before `in2`.

Acceptance: test `ui_engine_block_06`.

### UI-ENGINE-BLOCK-07 — Room under the last port

Under a block's last row of ports MUST be `frame-radius` of room, no more, so a port's click
area never reaches into the block frame's rounded corner.

Acceptance: test `ui_engine_block_07`; reference `design/ui/engine/layout.png`, «the graph».

## Ports

### UI-ENGINE-PORT-01 — A port's dot

Each port MUST have a dot on its block's edge, where its row meets the block frame: `port-dot`
across, in its port colour (UI-ENGINE-PORT-02), ringed in `port-dot-ring`.

Acceptance: test `ui_engine_port_01`; reference `design/ui/engine/layout.png`, «the graph».

### UI-ENGINE-PORT-02 — Port colours

A port MUST be drawn in its port colour (`port-*`, tokens.md), by its channel position or its
media type; left and right of a pair alike:

- front: `FL`, `FR`; center: `FC`; LFE: `LFE`; rear: `RL`, `RR`; side: `SL`, `SR`;
  mono: `MONO`;
- MIDI and video: by the port's media type (MODEL-GRAPH-KIND-01);
- AUX / other: `AUX0`, `AUX1`, …, any other channel position, and an audio port with none.
- a port of unknown media type: by its channel position as an audio port, AUX / other with
  none; its channel position is PipeWire's `audio.channel`, so nothing is inferred.

Cases:
- a stereo output: both dots the front colour;
- a pro-audio card's `capture_AUX0`…: AUX / other;
- a JACK client's `in_1`: AUX / other; its `midi_in`: MIDI;
- a program's own position, such as `PROBE_FL`: AUX / other.
- a port whose formats aren't known yet, `audio.channel` `FL`: front, as it will be once known.

Acceptance: test `ui_engine_port_02`; reference `design/tokens/palette.png`.

### UI-ENGINE-PORT-03 — Where a port is clicked

Each port MUST show the place to click it: a pill from the inside of the block frame's line to
`pill-pad` past the end of its name, in `pill` for every port; square where it meets the
block frame, round at its other end, never over the block frame's line.

Acceptance: test `ui_engine_port_03`; reference `design/ui/engine/layout.png`, «the graph».

### UI-ENGINE-PORT-04 — A port's name

A port's name (MODEL-GRAPH-NAME-04) MUST be in its pill, in `font-mono`, `size-port`. A pill
MUST be no wider than (`block-width` − `pill-gap`) / 2 when its node has ports on both sides,
and than the block less `pill-far` when on one side only; a name that doesn't fit MUST be cut, ending in
`…`, and with the pointer over it, the whole name MUST be shown in a tooltip.

Cases:
- the MIDI bridge (outputs only): its long port name runs to `pill-far` from the block frame's
  left side;
- Bitwig (inputs and outputs): each pill at most half the block.

Acceptance: test `ui_engine_port_04`; reference `design/ui/engine/layout.png`, «cases».

## Links

### UI-ENGINE-LINK-01 — A link's line

A link MUST be drawn as one smooth curve, `link-width` thick, from its output port's dot,
leaving it to the right, to its input port's dot, entering it from the left.

Acceptance: test `ui_engine_link_01`; reference `design/ui/engine/layout.png`, «the graph».

### UI-ENGINE-LINK-02 — A link's colour

A link MUST be drawn in its output port's colour (UI-ENGINE-PORT-02).

Cases:
- Firefox's `output_FL` to a sink: the front colour;
- a microphone's `capture_MONO` to OBS's `input_FL` and `input_FR`: the mono colour.

Acceptance: test `ui_engine_link_02`.

### UI-ENGINE-LINK-03 — A link's state

A link MUST be drawn by its state:
- `active`: as UI-ENGINE-LINK-01 and 02;
- `paused`, and the passing states `init`, `negotiating`, `allocating`, `unlinked`: dimmed to
  `link-paused`;
- `error`: in `error`, with an error mark at its middle and PipeWire's reason under it, as
  UI-ENGINE-AREA-04 has them for a link.

Cases:
- a link to a sink whose card is asleep: paused;
- a link between ports with no common format: in error, «no common format».

Acceptance: test `ui_engine_link_03`; reference `design/ui/engine/layout.png`,
«links».

### UI-ENGINE-LINK-04 — A passive link

A passive link (`link.passive`, or a passive port at either end) MUST be dashed, `link-dash`,
in whatever state it is.

Cases:
- a sink's monitor to a recorder, only listening: dashed; dashed and dimmed while paused.

Acceptance: test `ui_engine_link_04`; reference `design/ui/engine/layout.png`,
«links».

### UI-ENGINE-LINK-05 — Under blocks, clear of other ports

*Removed* (2026-12-05): a link may pass by other ports' dots. A selected link shows where it
goes, and keeping links clear of other dots took most of a layout's search.

### UI-ENGINE-LINK-06 — A loop

A link whose input is left of its output, or right of it by no more than `loop-reach` (it
is drawn as a loop: a link that closes one, UI-ENGINE-LAYOUT-01, stands so), MUST be drawn as
the same kind of curve, leaving to the right, swinging round
below, and entering from the left; nothing else marks it. Its lowest point is `loop-gap` below
the lower of its own two blocks; on its way it may pass across other blocks, as any link may.
An input nearer than `loop-reach` is taken as a loop because a link leaving to the right and
entering from the left has no room there to bend forward without turning back on itself.

Cases:
- Bitwig's send to an EQ and the EQ's return to Bitwig: the return swings round below.
- the return's two blocks stand far apart in one column: it swings round just under the lower.

Acceptance: test `ui_engine_link_06`: the loop's lowest point, sampled, against the lower of
its two blocks' bottoms; reference `design/ui/engine/layout.png`, «the graph».

## Chains and groups

### UI-ENGINE-AREA-01 — Chains, then not linked

The graph MUST be laid out as chains, in rows: a chain is the nodes joined by links, either
way. The chains of more nodes come first, then by the lowest id; each
stands beside the one before it, a column left empty between, while the row stays as wide as
the widest chain, else it begins the next row, `chain-gap` from the lowest block or group frame of
the row before to the highest of its own. Under them, under a line in `area-line` titled «NOT
LINKED» in `font-mono`, `size-area`, `area-title`, its title at least `block-gap` under the lowest
block or group frame, MUST
stand the nodes with no link, in rows as wide as the widest chain, or, with no chain at all,
`not-linked-columns` columns wide; by id where the graph is laid out afresh (as the graph
changes, UI-ENGINE-LAYOUT-06 places them), each row as many
`slot`s under the one before as its tallest block takes; their first row `block-gap` under the
line. Whether a node
runs is not shown by where it stands: its links show it (UI-ENGINE-LINK-03).

A group (MODEL-GRAPH-REL-02) on the graph, two or more of its nodes (UI-ENGINE-AREA-03), counts
as linked, so it is never split.

Cases:
- Firefox playing into an EQ that plays to the Scarlett, and Spotify paused into HDMI: two
  chains, Firefox's first, as the bigger;
- Spotify starts playing: nothing moves;
- five pairs of OBS's audio streams under a chain seven columns wide: two pairs a row;
- a microphone nothing records from: not linked;
- a filter-chain whose sink a program plays into and whose output goes nowhere yet: one chain,
  in one group frame.

Acceptance: test `ui_engine_area_01`; reference `design/ui/engine/layout.png`,
«the graph».

### UI-ENGINE-AREA-02 — Drivers are not drawn

The graph MUST NOT group nodes by their driver: who clocks a node is for finding a fault, not
for following the sound, and grouping by it pulled one chain apart across the graph. A node's
driver is in the inspector and in PW-TOP (UI-ENGINE-INSPECT-*, UI-ENGINE-UTH-04).

Acceptance: test `ui_engine_area_02`: two drivers' nodes linked in one chain stand in it.

### UI-ENGINE-AREA-03 — A group in a group frame

The nodes of one group (MODEL-GRAPH-REL-02) on the graph, two or more, MUST be put together in
a frame in `group-line`, dashed `group-dash`, `group-top` above its blocks, `group-margin`
beside them and `group-bottom` under them, titled on its top line in `font-mono`, `size-title`,
`text-dim`, the line broken for the title: «MAKER · KIND · INTERNALLY
LINKED», MAKER being the group's maker and KIND its `node.link-group` with the `-`-separated
words that are only digits left out, both in capitals; «MAKER · » left out where there is none.
Where sound goes on, an arrow dashed `group-dash` MUST go from each node that takes the sound in
to each that
sends it on, which stands right of it (UI-ENGINE-LAYOUT-01); the pointer over an arrow tells
that it is inferred, naming its two ends: «inferred from their classes: ID · CLASS takes the
sound in, ID · CLASS sends it on». Where it isn't known, the frame alone. A group's frame is
inside its chain.

Cases:
- a filter-chain from PipeWire's configuration, «PIPEWIRE · FILTER-CHAIN · INTERNALLY
  LINKED»: its sink, an arrow, its output stream;
- a combined sink and its five outputs: one arrow to each;
- a Bluetooth headset's microphone, «WIREPLUMBER · LOOPBACK · INTERNALLY LINKED»: its
  internal capture stream, an arrow, its source;
- an echo canceller of three nodes: an arrow from its capture and from its reference stream to
  its source; of four: the group frame alone;
- Easy Effects' sink and its effects, «EASYEFFECTS · EE_SINK_GROUP · INTERNALLY LINKED»: the
  group frame alone;
- a card in its pro-audio profile, «WIREPLUMBER [EXPORT] · PRO-AUDIO · INTERNALLY LINKED»: its
  sink and its source in one group frame, no arrow;
- a group of which one node has ports: no group frame.

Acceptance: test `ui_engine_area_03`; reference `design/ui/engine/layout.png`,
«the graph», «a group», «a group of six».

### UI-ENGINE-AREA-04 — A node in error

A node in `error` MUST have its block frame in `error`, and over everything in its block an error
mark at its middle: a disc in `error` with a cross in the ground's colour, `error-mark-node`,
ringed in the ground's colour; under it PipeWire's reason (`info.error`) on one line,
`size-error-node`, in `error`, on an `error-box`, cut to fit ending in `…`, whole in a tooltip
with the pointer over it. A link's mark is as a node's, `error-mark-link`, not ringed, its
reason `size-error-link` on no box (UI-ENGINE-LINK-03).

Cases:
- «error changing node state: Device or resource busy».

Acceptance: test `ui_engine_area_04`; reference `design/ui/engine/layout.png`,
«the graph».

## Layout

### UI-ENGINE-LAYOUT-01 — Columns by the sound

In each chain, a node MUST stand in a column, columns `column-pitch` apart, by how
far the sound has come: a node no link comes into is in the first column; any other is one
column right of the furthest node linking into it. A link that closes a loop doesn't count:
following the sound through the chain from its nodes in turn, first those no link comes
into, then those outside a group, then by the lowest id, a link that leads back to a node
the sound is still on its way from closes a loop. Where sound goes on inside a group
(MODEL-GRAPH-REL-02), it
counts as a link from each node that takes it in to each that sends it on, as its arrow
(UI-ENGINE-AREA-03), so a group's nodes stand left to right too.

Cases:
- a microphone, Bitwig recording it, the Scarlett playing Bitwig: three columns;
- Bitwig sends to an EQ that returns to Bitwig and plays to the Scarlett: Bitwig, then the
  EQ's sink, then its output, then the Scarlett; every node has a link coming in, so the
  sound is followed from Bitwig, outside the EQ's group; the return is the loop, whichever
  of them has the lower id;
- a Bluetooth headset's internal stream, then its microphone, then what records it.

Acceptance: test `ui_engine_layout_01`.

### UI-ENGINE-LAYOUT-02 — A group stays together

A group's nodes MUST stand next to each other, with nothing else inside its group frame, and no
block outside it nearer than `frame-clear` to its line.

Acceptance: test `ui_engine_layout_02` on the test graphs.

### UI-ENGINE-LAYOUT-03 — Places

In each column of the chains, a block MUST stand at a whole position, `slot` below the last; a taller block
takes as many as it needs. Each MUST stand where its links are shortest, a link's length being
how far apart up and down its two ports' dots are, and its chain highest, a position up worth
`slot-up` of that length; no block where a link it doesn't end at, and that isn't a loop
(UI-ENGINE-LINK-06), passes under it: a loop may pass across blocks. Found within its whole
search, the same on any machine, so one graph is laid out alike
everywhere; only past `layout-stop` does the search stop where it is
(QUALITY-PERFORMANCE-LAYOUT-01), and then a slower machine may stop it sooner.

Cases:
- the Scarlett, Bitwig recording it, Bitwig playing to the speakers: one row, straight links;
- sixteen recorders on one chain: each in the free place nearest what it records, none where
  another's link passes under it.
- Bitwig's return from an EQ, a loop: it may pass across a block on its way back.

Acceptance: test `ui_engine_layout_03` on the test graphs: every block at a whole position,
no link that isn't a loop under a block it doesn't end at; no block that, moved alone to
another free whole position of its column with no wrong made, would have its links shorter
or its chain higher; the graph's objects given in another order, the same places.

### UI-ENGINE-LAYOUT-04 — Clear of other ports

*Removed* (2026-12-05), with UI-ENGINE-LINK-05.

### UI-ENGINE-LAYOUT-05 — A big graph

A graph bigger than the graph's room MUST be laid out the same; it is zoomed and moved
(«Navigation»).

Acceptance: test `ui_engine_layout_05` on the largest test graph.

### UI-ENGINE-LAYOUT-06 — Blocks stay where they are

When the graph changes, nodes already on it MUST keep their places, and chains their order and
rows; a new node MUST be put in the nearest place in its chain that keeps
UI-ENGINE-LAYOUT-01 to 03. Where its chain's row has no such place, the rows under it MUST
move down by whole positions, each as it is, to make one. A node left with no link MUST move
under «not linked» (UI-ENGINE-AREA-01); the others stay. A node under «not linked» that gets a
link MUST be put in its chain as a new node is, its place under the line left empty. A new
node with no link MUST stand in the first free place under «not linked», left to right and
down, the others staying where they are. A chain all of new nodes, or of nodes that stood
under «not linked», MUST stand as a row of its own under the others, `chain-gap` under their
lowest block or group frame. A node whose ports come or go MUST keep its place and be as tall as
its ports make it; where it then reaches a block under it, the rows under it MUST move down by
whole positions, each as it is, as for a new node; under «not linked», the rows under its own.
The whole graph is laid out afresh, in
the order of UI-ENGINE-AREA-01, only when the user asks (BEHAVIOR-ENGINE-RELAYOUT-01), when
Patchcord is connected to PipeWire again (INTEGRATION-PIPEWIRE-LOST-01), or when the rules can't
be kept otherwise.

Cases:
- a program starts and plays to the Scarlett: its block appears, nothing else moves;
- the same, no free place in the Scarlett's row: the rows under it move down, as they are;
- OBS starts recording a microphone that stood under «not linked»: the microphone goes to OBS's
  chain, its place under the line stays empty;
- a program's stream appears before it is linked: it stands in the first free place under «not
  linked»;
- a program starts and records a microphone, both new: a row of their own under the others;
- Carla's equalizer appears with its events ports, its audio ports a moment later: it stays
  where it stands, as tall as all its ports; what stands under it moves down if it must;
- a chain grows bigger than the one before it: both stay where they are, until A;
- a node goes away: the others stay, its place left empty until the graph is laid out afresh;
- the EQ between Firefox and the Scarlett goes away: Firefox and the Scarlett, left with no
  link, move under «not linked»; the others stay;
- a node joins two chains into one, or comes before a chain's first column: the rules can't
  be kept with the places as they are; the graph is laid out afresh.

Acceptance: test `ui_engine_layout_06` on the test graphs and on each case: nodes added and
removed, the others' places compared.

## Selection

One thing is selected at a time: a node, a port or a link; or, from Under the hood, an object
the graph doesn't show (BEHAVIOR-ENGINE-UTH-03), seen in the inspector only, the graph left
as with nothing selected. What isn't tied to a node, a port or a link selected is dimmed,
blocks, links, group frames and their arrows alike: faded to `dim`, its lines and dots in `text-dim`, its lines dotted
(`dim-dash`), but a group frame and its arrows, which keep their dashes (`group-dash`), so a
group dimmed still reads as a group; a dimmed block's body and its ports' dots stay solid, so
nothing under them shows through. A group's frame that holds a node left as it is stays as it is, and its arrows. The selection's colour
is `selected`.

### UI-ENGINE-SELECT-01 — A node selected

A selected node's block frame MUST be in `selected`, `frame-line-selected` thick; its ports'
dots in `selected`, over its line, their rings whole; every link of it, in and out, in
`selected` and `link-width-selected`, under the blocks as any link: only a link selected itself
is drawn over them (UI-ENGINE-SELECT-03). The nodes it is linked to MUST stay as they are;
everything else MUST be dimmed, another node of its group with no link to it too, while the
group's frame and arrows stay as they are.

Acceptance: test `ui_engine_select_01`; reference `design/ui/engine/layout.png`, «a node
selected».

### UI-ENGINE-SELECT-02 — A port selected

A selected port's pill MUST be in `selected`, from the inside of the block frame's line as any
pill, never over it; its name in `selected-ink`, semibold; its dot in `selected`. Nothing else
turns `selected`. Its node, its links and the nodes they reach MUST stay as they are; everything
else MUST be dimmed.

Acceptance: test `ui_engine_select_02`; reference `design/ui/engine/layout.png`, «a port
selected».

### UI-ENGINE-SELECT-03 — A link selected

A selected link MUST be in `selected` and `link-width-selected`, drawn over the blocks it
passes under and under the dots at its ends, their rings whole; the ports at both its ends as a
selected port (UI-ENGINE-SELECT-02). The two
nodes it joins MUST stay as they are; everything else MUST be dimmed.

Acceptance: test `ui_engine_select_03`; reference `design/ui/engine/layout.png`, «a link
selected».

### UI-ENGINE-SELECT-04 — The pointer changes nothing

With the pointer over a node, a port, a link or a group's arrow, and nothing pressed, nothing
MUST change on the graph, but for the tooltips of UI-ENGINE-BLOCK-04, UI-ENGINE-PORT-04,
UI-ENGINE-LINK-03, UI-ENGINE-AREA-03 and UI-ENGINE-AREA-04.

Acceptance: test `ui_engine_select_04`.

## Inspector

Everything PipeWire has on the selected object, as it has it. This is its first form; more will
come in later versions.

### UI-ENGINE-INSPECT-01 — Beside the graph

The inspector, when on, MUST stand at the graph's right, `inspector-width` wide at first, the
window's whole height under the toolbar (UI-ENGINE-TOOLBAR-01), and under Devices where it is a
band (UI-ENGINE-DEVICES-01); above Under the hood when that
is on (UI-ENGINE-UTH-01). At its top, with no caption over it (the toolbar's button names the
panel), the object's name, and under it what the object is: its type, its id, then what tells
it apart; values as PipeWire spells them:

| Selected | Name | Under it |
|---|---|---|
| a node | as its block says (UI-ENGINE-BLOCK-03): «Scarlett 2i2 USB Analog Stereo» | «node 47 · Audio/Sink», and under it its origin (UI-ENGINE-SHOWN-08): «origin: hardware · inferred from device.id» |
| a port | its node's name and `port.name`: «Speakers EQ · playback_FL» | «port 167 · input» |
| a link | its two nodes' names: «Firefox → Speakers EQ» | «link 85 · output_FL → playback_FL» |
| a device | `device.description`: «Scarlett 2i2 USB» | «device 52 · Audio/Device» |
| a client | `application.name`: «Firefox» | «client 33» |
| a module | `module.name`: «libpipewire-module-rt» | «module 1» |
| a factory | `factory.name`: «support.node.driver» | «factory 14 · PipeWire:Interface:Node» |
| metadata | `metadata.name`: «default» | «metadata 38» |
| the core | `core.name`: «pipewire-0» | «core 0» |
| anything else | its type: «Profiler» | «profiler 5» |

An object without the name its row asks for MUST be named by its type, as the last row; a
node, as its block names it, by its id (UI-ENGINE-BLOCK-05).

A node's origin (MODEL-GRAPH-ORIGIN-01) MUST name the condition that decided it, the first in
that requirement's order:

| Origin | Said |
|---|---|
| Patchcord | «origin: Patchcord», a fact |
| internal | «origin: internal · inferred from media.class» |
| hardware | «origin: hardware · inferred from device.id», «… from factory.name» or «… from media.class» |
| network | «origin: network · inferred from node.network» |
| virtual | «origin: virtual · inferred from factory.name», «… from media.class» or «… from its client, the system» |
| program | «origin: program · inferred from its client» |
| unknown | «origin: unknown · nothing told it» |

Acceptance: test `ui_engine_inspect_01`; reference `design/ui/engine/inspector.png`, «1», «3».

### UI-ENGINE-INSPECT-02 — As PipeWire has it

The inspector MUST show every key and value PipeWire gives for the object, spelled as PipeWire
spells them: no key renamed, no value turned into a nicer one, nothing explained of our own. It
MAY only lay them out: in tabs, folded, wrapped. Above its tabs alone it MAY say what Patchcord
adds: what it infers (UI-ENGINE-SHOWN-08), and that it runs the object (UI-ENGINE-INSPECT-04).

Cases:
- `error` with no error: «null»; `node.driver`: «true».

Acceptance: test `ui_engine_inspect_02` on the test graphs: every key of the object found;
as `pw-dump` has them, `ui_engine_inspect_02_values_spelled`: a property's value;
`ui_engine_inspect_02_spa_json`: a metadata value in SPA JSON; `ui_engine_inspect_02_a_format`:
a param's format; `ui_engine_inspect_02_in_a_line`: a list or an object in one line.

### UI-ENGINE-INSPECT-03 — Three tabs

The inspector MUST show three classic tabs, each with how many it holds, the one shown in
`sheet`, joined to the sheet under it, the others behind in `tab-behind`: INFO (the object's own fields), PROPS (its properties),
PARAMS (its parameters). INFO and PROPS MUST be a line a key, the key then its value; PARAMS a
folding heading a parameter («EnumFormat · 1»), its content as JSON, indented, as `pw-dump`
gives it. A value too long for a line MUST go on to the next.

Acceptance: test `ui_engine_inspect_03`; reference `design/ui/engine/inspector.png`, «1», «2».

### UI-ENGINE-INSPECT-04 — Patchcord's own

For a node or a link Patchcord runs, the inspector MUST say so first, above the tabs, on
`own-note`: that Patchcord makes and takes it away itself, so it can't be changed by hand.

Acceptance: test `ui_engine_inspect_04`; reference `design/ui/engine/inspector.png`, «4».

### UI-ENGINE-INSPECT-05 — Nothing selected

With nothing selected, the inspector MUST be empty but for its caption, «INSPECTOR», and under
it «Select a node, a port or a link», both centred in it. Its caption MUST be shown only then.
An object selected in Under the hood is shown as any other (UI-ENGINE-INSPECT-01).

Acceptance: test `ui_engine_inspect_05`; reference `design/ui/engine/inspector.png`, «5».

## Under the hood

What is deeper than the graph: all PipeWire knows, as it has it, in tables. This is its first
form; more will come.

### UI-ENGINE-UTH-01 — Under the graph

Under the hood, when on, MUST stand at the window's bottom, its whole width, under the graph and
under the inspector, which are made shorter by it; `uth-height` high at first, with classic
tabs as the inspector's (UI-ENGINE-INSPECT-03): SYSTEM, OBJECTS, PW-TOP, EVENTS, PROBLEMS,
MESSAGES, each but SYSTEM and PW-TOP with how many it holds, at its top with no caption over
them: the toolbar's button names the panel, and it is never empty. Keys and values MUST be as PipeWire spells them
(UI-ENGINE-INSPECT-02); in SYSTEM a value too long MUST go on to the next line; in a table, a
cell too long MUST be cut with «…», and the pointer over it show it whole in a tooltip
(UI-ENGINE-TIP-01). A table's column titles MUST be in `font-mono`, `size-heading`,
`text-dim`.

Cases:
- a long PipeWire error in EVENTS: cut with «…» in its row; the pointer over it, whole in a
  tooltip;
- a value not cut: no tooltip.

Acceptance: test `ui_engine_uth_01`; `ui_engine_uth_01_a_long_value`: a value too long goes on
under itself, broken after a comma where it can; reference `design/ui/engine/uth.png`, «1».

### UI-ENGINE-UTH-02 — SYSTEM

SYSTEM MUST show PipeWire's core (its fields and properties), the `settings` and `default`
metadata, and the session manager's client (its name and versions). Nothing else of the system
is shown (P-2).

Acceptance: test `ui_engine_uth_02`; reference `design/ui/engine/uth.png`, «1».

### UI-ENGINE-UTH-03 — OBJECTS

OBJECTS MUST list every object PipeWire lists, a row each: its id, type, version, serial and
name, the name being what PipeWire calls it for its type: `node.name`, `port.name`,
`module.name`, `factory.name`, a client's `application.name`, `metadata.name`, `device.name`,
the core's `core.name`; a link has none, nor has a type with no name of its own
(UI-ENGINE-INSPECT-01). The selected object's row MUST be marked in `selected`.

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

Acceptance: tests `ui_engine_uth_04`, and `ui_engine_uth_04_profiler` for the profiler
listened to only while PW-TOP or PROBLEMS is shown; reference `design/ui/engine/uth.png`, «3»,
«6»; `ui_engine_uth_04_a_cycle`: a profiler's cycle read as `pw-top` reads it.

### UI-ENGINE-UTH-05 — EVENTS

EVENTS MUST list what PipeWire reports, as it comes: the time, added, changed or removed, the
type, the id, and for a change the fields PipeWire names as changed with their new values; and
what Patchcord corrects on reading again (INTEGRATION-PIPEWIRE-READ-02), as corrected. It
MUST keep the last `events-kept`; past them the oldest goes, so its memory doesn't grow while
Patchcord runs (QUALITY-PERFORMANCE-MEMORY-02).

Acceptance: test `ui_engine_uth_05`; `ui_engine_uth_05_a_link_added`: a link added said by its
ends; `ui_engine_uth_05_the_time`: the time a clock's, to the millisecond; reference
`design/ui/engine/uth.png`, «4».

### UI-ENGINE-UTH-06 — PROBLEMS

PROBLEMS MUST list only what PipeWire itself calls one: a node or a link in `error`, with its
reason, and a driver's errors from the profiler, while it is listened to (UI-ENGINE-UTH-04).
Patchcord adds no judgement of its own. Its tab says how many it lists: while the profiler isn't
listened to, the nodes and links in `error` alone.

Acceptance: test `ui_engine_uth_06`; reference `design/ui/engine/uth.png`, «5».

### UI-ENGINE-UTH-07 — MESSAGES

MESSAGES MUST list what Patchcord said (`spec/ui/messages.md`), as it said it: the time, its
severity, the message word for word, whole in a tooltip where its row cuts it
(UI-ENGINE-UTH-01); the oldest first. Every message is listed, the notices said
before the window showed and the toasts closed or gone included. It MUST keep the last
`messages-kept`; past them the oldest goes, so its memory doesn't grow while Patchcord runs
(QUALITY-PERFORMANCE-MEMORY-02). Nothing of it is kept between runs.

Acceptance: test `ui_engine_uth_07`; reference `design/ui/engine/uth.png`, «7».

## Devices

Every audio device's profile, its nodes' routes, and the default input and output, seen at once
and chosen off the graph, so nothing on it moves as they are chosen.

### UI-ENGINE-DEVICES-01 — A panel in the graph's corner

Devices, when on, MUST be a panel over the graph's upper left corner, against the graph's room's
left and top edges, as wide as its columns and as high as its lines, no lower than the room's
bottom, its lines scrolling under its titles where they don't fit (BEHAVIOR-ENGINE-DEVICES-06),
fixed to the window: the graph
moves and zooms under it, and a wheel or a touchpad's pinch over the panel MUST NOT move or zoom
it. Its ground `panel-ground`; one line in `area-line` at its right and bottom
(UI-ENGINE-LINE-01); its free corner, the lower right, rounded `panel-radius`, square where the
panel reaches another, the line there that panel's own; its shadow the panels' (UI-ENGINE-LINE-02).
Where the panel with each column at its least (UI-ENGINE-DEVICES-03) is wider than the graph's
room, Devices MUST instead be a band across the window's whole width under the toolbar, as
Under the hood is at its bottom: as high as its lines, no higher than `devices-band-max`, scrolled
as the panel is, its ground `panel-ground`, one line in
`area-line` under it, its columns as wide as they need from its left; the graph, the inspector
and Under the hood under it. It MUST list every device
whose `media.class` is `Audio/Device`, a line each, in natural order of their names, case not
counting, then of their `device.name`, which a device keeps from run to run; columns DEVICE,
PROFILE, DEFAULT INPUT, DEFAULT OUTPUT, their titles as Under the hood's columns'
(UI-ENGINE-UTH-01); input left of
output, as sound goes (P-3).

Cases:
- no audio device: the panel with its titles alone;
- the inspector and Under the hood on: the panel in the corner of the graph's room, over neither;
- the inspector dragged wider: the panel narrower, until it is as wide as the room left and
  meets the inspector, one line between, no corner rounded; once its least no longer fits, a
  band at the top, the inspector under it;
- more lines than the room holds: the panel down to the room's bottom, meeting Under the hood
  there, no corner rounded; its titles at its top, its lines under them scrolled, a scrollbar
  at its right;
- a band with more lines than half the window holds: half the window high, scrolled the same.

Acceptance: test `ui_engine_devices_01`; reference `design/ui/engine/devices.png`, «B», «D»,
«I», «K», «L», «M», «N».

### UI-ENGINE-DEVICES-02 — A device's line

A device's line MUST say its name, as the inspector names a device (UI-ENGINE-INSPECT-01); where
another device has that name too, after it « · » and its `device.nick`, or where that is the same
too, its `device.name`, in `text-dim`, not semibold; its profile, the description of its `Profile`
param, in a field to choose from (UI-ENGINE-DEVICES-04); and for each of its nodes that is a sink
or a source (`Audio/Sink`, `Audio/Source`), under DEFAULT INPUT
or DEFAULT OUTPUT by the node's direction, a radio button (UI-ENGINE-DEVICES-05), then its route,
the description of its `Route`: in a field where the node has more than one route to choose, else
its words alone. A route chooses which of a device's connectors a node's sound goes through; a
node with none (its profile has no routes, as Pro Audio; its device has no connectors; or none of
them is available, as HDMI with no screen) still takes and gives sound, so it MUST be shown: in
its route's place its name as its block says (UI-ENGINE-BLOCK-03), in `text-dim`, in a field where
it has routes to choose. A device with more nodes of one direction than one MUST take a line
more for each, `devices-row` high; its name and profile on the first. A device whose profile is
off MUST show its name and profile in `text-dim`, and nothing more. Words in `font-sans`,
`size-field`; a name in its semibold; a field `field-height` high.

Cases:
- a card with analog and HDMI outputs in one profile: two lines, a route and a radio button each;
- Bluetooth headphones in their headset profile: an input and an output, one route each, words alone;
- a computer's sound and its HDMI, both «Built-in Audio»: «Built-in Audio · HDA Intel PCH»,
  «Built-in Audio · HDA Intel HDMI»;
- two halves of one USB device, both «SMSL USB AUDIO», their nicks alike: told apart by
  `device.name`;
- a card in Pro Audio, its outputs with no route: each its radio button and its name, dim;
- HDMI with no screen: its output's field says its name, dim, its routes in the list not
  available.

Acceptance: test `ui_engine_devices_02`; reference `design/ui/engine/devices.png`, «B», «E», «H»,
«J».

### UI-ENGINE-DEVICES-03 — As wide as it may ever need

Each column MUST be as wide as the longest it may ever show, not what is chosen now, so that
choosing never moves it: DEVICE every device's name, with what tells it from another of its
name (UI-ENGINE-DEVICES-02); PROFILE every profile any device offers (`EnumProfile`); DEFAULT
INPUT and DEFAULT OUTPUT every route either direction offers (`EnumRoute`), and a routeless
node's name in its route's place, the two one width. The panel MUST be no wider than the graph's room: where it would be, each column MUST give up room by its share of what it has over its
least (`devices-name-min`, `devices-profile-min`, `devices-route-min`), words that don't fit cut
with «…» and whole in a tooltip (UI-ENGINE-TIP-01).
The band MUST be no wider than the window: where its columns at their least still don't fit,
each MUST give up room below its least by its share of its width, words cut as above.

Cases:
- headphones' profile switched from HFP to A2DP, a longer name: no column moves;
- a device plugged in with a longer name: the panel grows, a change of the graph;
- a narrow window: the columns narrower, cut words whole under the pointer;
- the window at its narrowest, Devices a band: every column in the window, narrower than its
  least, nothing past the window's right edge.

Acceptance: test `ui_engine_devices_03`; reference `design/ui/engine/devices.png`, «B», «G».

### UI-ENGINE-DEVICES-04 — A list to choose from

A field to choose from MUST be on `sheet`, its edge `area-line`, its value then ▾. Clicked, its
list MUST open under it, or over it where the window ends first, its left edge at the field's,
moved left as far as it must where it would cross the window's right edge, on `panel-ground`
with `shadow`,
a line `devices-row` high, as wide as its field, wider only where a profile or a route, with
«not available» beside it where it is not available, wouldn't fit in it; every profile the device offers, Off among them, or every route the node
offers; the one chosen now in `selected`, the one under the pointer on `sheet`. A profile or a
route PipeWire says is not available (`available` no) MUST be in `text-dim`, «not available» at its
right in `font-mono`, `size-heading`, `text-dim`, and MUST NOT be on `sheet` under the pointer: it can't be
chosen (BEHAVIOR-ENGINE-DEVICES-02, 03). One chosen now that is not available is in `selected`
as any chosen, but as any not available under the pointer, not on `sheet`; one whose
availability is unknown is as any other.

Cases:
- the output's route list wider than the room right of its field: moved left, whole in the
  window;
- the profile column narrowed in a narrow window, a profile longer than it: the list wider, the
  profile whole.

Acceptance: test `ui_engine_devices_04`; reference `design/ui/engine/devices.png`, «C», «F».

### UI-ENGINE-DEVICES-05 — The default input and output

Before each node's route MUST stand a radio button: the node that is the default output, or the
default input, as PipeWire's `default` metadata says (`default.audio.sink`,
`default.audio.source`), a ring with its dot in `selected`; every other a ring in `text-dim`.
One at most is on in each column.

Acceptance: test `ui_engine_devices_05`; reference `design/ui/engine/devices.png`, «B».
