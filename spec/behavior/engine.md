# Engine: what the user does

How Engine answers the user. How it looks is in `spec/ui/engine.md`.

## Selecting

### BEHAVIOR-ENGINE-SELECT-01 — A click selects

A click MUST select what is under the pointer and seen there: a port, on its pill or dot; a
node, anywhere else on its block; a link, within `link-hit` (tokens.md) of its line where the
line is seen, not where it passes under a block.

Cases:
- a click on `playback_FL`'s pill: that port;
- a click on a block where a link passes under it: the node;
- a click on a link between two blocks: the link;
- a selected link, drawn over a block (UI-ENGINE-SELECT-03): a click on it there keeps it.

Acceptance: test `behavior_engine_select_01` on the test graphs.

### BEHAVIOR-ENGINE-SELECT-02 — Letting go of a selection

A click on an empty place, or Esc, MUST clear the selection. A click on what is selected
MUST keep it selected.

Acceptance: test `behavior_engine_select_02`.

## Linking

Pressing on a port and moving carries a link: a new one from any port, or an end of the
selected link from one of its ports.

### BEHAVIOR-ENGINE-LINK-01 — Carrying a new link

Pressing on a port that isn't an end of the selected link, and moving, MUST carry a new link
from it: a line in `selected`, `link-width-selected` thick, from the port's dot to the pointer,
the port lit as selected (UI-ENGINE-SELECT-02). It MAY start from an output or from an input.
A port of Patchcord's own MUST NOT start one.

Acceptance: test `behavior_engine_link_01`; reference `design/ui/engine/drag.png`, «1».

### BEHAVIOR-ENGINE-LINK-02 — Ports that can take it

While a link is carried, the ports that can take it and the links the carried port already
has MUST stay as they are; everything else MUST be dimmed (UI-ENGINE-SELECT). A port can take
it when it goes the other way, carries the same media type (MODEL-GRAPH-KIND-01), isn't
linked to the carried port already, and isn't Patchcord's own.

Cases:
- from Firefox's `output_FL`: every audio input not linked to it, its own node's too;
- from a MIDI output: MIDI inputs only;
- Patchcord's level meter: never takes it.

Acceptance: test `behavior_engine_link_02` on the test graphs; reference
`design/ui/engine/drag.png`, «1».

### BEHAVIOR-ENGINE-LINK-03 — Making it

Within `link-snap` of a port that can take it, the carried link MUST hold to that port and show
as it will be, a ring in `selected` round its dot; let go there, Patchcord MUST ask PipeWire for
the link. Let go anywhere else, or Esc, nothing MUST be made.

Cases:
- PipeWire refuses it: the link shows in error, with PipeWire's reason (UI-ENGINE-LINK-03).

Acceptance: test `behavior_engine_link_03`; reference `design/ui/engine/drag.png`, «2».

### BEHAVIOR-ENGINE-LINK-04 — Moving an end of a link

Pressing on a port at an end of the selected link, and moving, MUST carry that end: the old
line in `selected`, dashed `link-dash`, the new one from the other end to the pointer in
`selected`, solid; both ports of the old link stay lit. Ports take the end as in
BEHAVIOR-ENGINE-LINK-02 and 03. Let go on a port that takes it, Patchcord MUST ask PipeWire for
the new link first and take the old one away once the new one is made; if the new one isn't
made, the old one MUST stay. Let go anywhere else, or Esc, nothing MUST change.

Cases:
- Firefox playing to HDMI, its HDMI end carried to the Scarlett: Firefox plays to the
  Scarlett, never to neither on the way;
- a link of Patchcord's own: its ends don't move (BEHAVIOR-ENGINE-LINK-05).

Acceptance: test `behavior_engine_link_04`; reference `design/ui/engine/drag.png`, «3», «4».

### BEHAVIOR-ENGINE-LINK-05 — Patchcord's own links

Every link to or from a node of Patchcord's own is made and taken away by Patchcord itself:
Patchcord runs those nodes and their links. The user MUST be able to see such a link and
select it, and MUST NOT be able to make, move or take one away by hand; with one selected,
the inspector says that Patchcord runs it.

Cases:
- a level meter's links: shown, selectable, never moved or taken away;
- dragging a new link onto a meter's input: it doesn't take it (BEHAVIOR-ENGINE-LINK-02).

Acceptance: test `behavior_engine_link_05`.
