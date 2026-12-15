# Engine: what the user does

How Engine answers the user. How it looks is in `spec/ui/engine.md`.

## Selecting

### BEHAVIOR-ENGINE-SELECT-01 — A click selects

A click MUST select what is under the pointer and seen there: a port, on its pill or dot; a
node, anywhere else on its block; a link, within `link-hit` (tokens.md) of its line where the
line is seen, not where it passes under a block. A press that moves less than `drag-from`
before it is let go is a click; past it, a drag (BEHAVIOR-ENGINE-NAV-02, LINK-01).

Cases:
- a click on `playback_FL`'s pill: that port;
- a click on a block where a link passes under it: the node;
- a click on a link between two blocks: the link;
- a selected link, drawn over a block (UI-ENGINE-SELECT-03): a click on it there keeps it.

Acceptance: test `behavior_engine_select_01`.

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
the port lit as selected (UI-ENGINE-SELECT-02). Held to no port, the line leaves the port's
side and goes on to the pointer, pulled out half the way there and no more than `carry-pull`:
a short carry is near straight, one back past the port turns in one bend. It MAY start from an
output or from an input. A port of Patchcord's own MUST NOT start one.

Acceptance: test `behavior_engine_link_01`; reference `design/ui/engine/drag.png`, «1».

### BEHAVIOR-ENGINE-LINK-02 — Ports that can take it

While a link is carried, the ports that can take it and the links the carried port already
has MUST stay as they are; everything else MUST be dimmed (UI-ENGINE-SELECT). A port can take
it when it goes the other way, carries the same media type (MODEL-GRAPH-KIND-01), isn't
linked to the carried port already, and isn't Patchcord's own.

Cases:
- from Firefox's `output_FL`: every audio input not linked to it, its own node's too;
- from a MIDI output: MIDI inputs only;
- from a port of unknown media type: only inputs of unknown media type; whether they carry the
  same, PipeWire tells, making the link or refusing it (BEHAVIOR-ENGINE-LINK-03);
- Patchcord's level meter: never takes it.

Acceptance: test `behavior_engine_link_02`; reference
`design/ui/engine/drag.png`, «1».

### BEHAVIOR-ENGINE-LINK-03 — Making it

Within `link-snap` of a port that can take it, the pointer and the port's dot both in the
graph's room (UI-ENGINE-TOOLBAR-01) and neither under Devices' panel or a list of it
(UI-ENGINE-DEVICES-01, 04), the carried link MUST hold to that port, of two or more the
nearest, and show as it will be, a ring in `selected` round its dot; let go there, Patchcord MUST ask PipeWire for the
link. Let go anywhere else, or Esc, Patchcord MUST NOT make a link.

Cases:
- the pointer over the toolbar or a panel, a port under it: the link holds to no port; let go
  there, nothing is made;
- PipeWire refuses to make it: there is no link to show; Patchcord says so, with PipeWire's
  reason (UI-MESSAGES-TEXT-03);
- PipeWire makes it, then puts it in error, as for no common format: it shows in error, with
  PipeWire's reason (UI-ENGINE-LINK-03), and Patchcord says so (UI-MESSAGES-TEXT-14); a link
  moved is the same (BEHAVIOR-ENGINE-LINK-04).

Acceptance: test `behavior_engine_link_03`; reference `design/ui/engine/drag.png`, «2».

### BEHAVIOR-ENGINE-LINK-04 — Moving an end of a link

Pressing on a port at an end of the selected link, and moving, MUST carry that end: the old
line in `selected`, dashed `link-dash`, the new one from the other end to the pointer in
`selected`, solid; both ports of the old link stay lit. Ports take the end as
BEHAVIOR-ENGINE-LINK-02 and 03 have them for a new link carried from its other, fixed end. Let
go on a port that takes it, Patchcord MUST ask PipeWire for
the new link first, and take the old one away as soon as PipeWire has made the new one, whatever
its state: a move never waits for sound to flow. Where PipeWire refuses to make it, the old one
MUST stay, and Patchcord says so (UI-MESSAGES-TEXT-04). Where PipeWire puts the new one in
`error` later, it is as any link in error: shown so, with PipeWire's reason, and said
(UI-MESSAGES-TEXT-14); Ctrl+Z moves it back (BEHAVIOR-ENGINE-UNDO-01). Let go anywhere
else, or Esc, Patchcord MUST NOT change a link. Once the new link is made, it MUST be the one selected, so
what was changed stays in sight.

Cases:
- Firefox playing to HDMI, its HDMI end carried to the Scarlett: Firefox plays to the
  Scarlett, never to neither on the way, to both for about the time PipeWire takes to make one
  link and take another away (1 to 3 ms, measured on its PipeWire thread, the window's turn
  not counted); the link to the Scarlett selected;
- Firefox paused, its link moved: moved at once; the new link stays `init` until Firefox plays
  again, as PipeWire keeps a paused program's links (1.6.9 `impl-link.c`);
- PipeWire refuses the new link: the old one stays, «PipeWire didn't move the link: … The old
  link stays.»;
- the new link put in `error` once sound flows, for no common format: it is shown in error,
  Patchcord says so, and Ctrl+Z puts the old one back;
- a link of Patchcord's own: its ends don't move (BEHAVIOR-ENGINE-LINK-05).

Acceptance: test `behavior_engine_link_04`; `behavior_engine_link_04_another_link_under_its_id`:
a link's id given to another link, that one not taken away in its place; reference
`design/ui/engine/drag.png`, «3», «4».

### BEHAVIOR-ENGINE-LINK-05 — Patchcord's own links

Every link to or from a node of Patchcord's own is made and taken away by Patchcord itself:
Patchcord runs those nodes and their links. The user MUST be able to see such a link and
select it, and MUST NOT be able to make, move or take one away by hand; with one selected,
the inspector says that Patchcord runs it.

Cases:
- a level meter's links: shown, selectable, never moved or taken away;
- dragging a new link onto a meter's input: it doesn't take it (BEHAVIOR-ENGINE-LINK-02).

Acceptance: test `behavior_engine_link_05`.

## Taking links away

### BEHAVIOR-ENGINE-UNLINK-01 — Delete takes the selected link away

With a link selected, Delete MUST ask PipeWire to take it away, and the selection is cleared.
Nothing asks to confirm: Ctrl+Z puts it back (BEHAVIOR-ENGINE-UNDO). Delete is the only key
that takes the selected link away; Backspace does nothing.

Cases:
- a link of Patchcord's own selected: nothing is taken away, the inspector says why
  (BEHAVIOR-ENGINE-LINK-05);
- PipeWire refuses: the link stays, and Patchcord says why (UI-MESSAGES-TEXT-05);
- a port or a node selected: Delete does nothing;
- an end of the selected link carried and let go on an empty place: nothing changes
  (BEHAVIOR-ENGINE-LINK-04).

Acceptance: test `behavior_engine_unlink_01`.

## Undo

### BEHAVIOR-ENGINE-UNDO-01 — What can be undone

Ctrl+Z MUST undo the last change the user made to links in Patchcord, and Ctrl+Shift+Z MUST
do it again: making a link, moving an end of one (one step, though it is two to PipeWire),
taking one away. Selection, layout and what others change (WirePlumber, programs) are not
steps. The steps last while Patchcord runs and stays connected to the same PipeWire; it starts
with none (P-4), and a connection lost and made again leaves none, as PipeWire's objects are
then new ones (INTEGRATION-PIPEWIRE-LOST-01). How many steps are kept is the setting
`undo.steps` (`spec/behavior/config.md`).

Cases:
- a link made, then Ctrl+Z: it is taken away; Ctrl+Shift+Z: made again;
- a link moved from HDMI to the Scarlett, then Ctrl+Z: it plays to HDMI again;
- WirePlumber links a new stream: Ctrl+Z doesn't touch it.
- PipeWire restarted while Patchcord runs: once connected again, Ctrl+Z has nothing to undo.
- PipeWire refuses a change: no step;
- a link PipeWire has made is a step at once, whatever its state, so one from a paused program
  is undone as any other; put in error later, Ctrl+Z takes it away, as Delete does
  (UI-MESSAGES-TEXT-14).

Acceptance: test `behavior_engine_undo_01`.

### BEHAVIOR-ENGINE-UNDO-02 — A step that can't be done any more

Where a step can't be undone or done again because a port it needs is gone (its program
closed, its device unplugged), Patchcord MUST say so (UI-MESSAGES-TEXT-01, 02) and drop that
step, changing nothing.
Where it can't because the link it takes away is gone already, taken away by another
program, Patchcord MUST say so (UI-MESSAGES-TEXT-12, 13) and drop that step, changing nothing.
A step MUST know its ports as they were when it was made: by id and `object.serial`. PipeWire
gives a freed id to the next new object, but never a serial again (1.6.9 `map.h`
`pw_map_insert_new`, `global.c` `pw_global_get_serial`). So a port whose id is now another
object's is gone, as a port with no object under its id is; a step never links, nor takes away
a link of, a port that isn't the one it was made with (P-5).

Cases:
- a link to a Bluetooth headset taken away, the headset switched off, then Ctrl+Z: «Can't undo
  the last change: WH-1000XM4 playback_FL is no longer in PipeWire…»;
- a card's profile changed, its port gone but the card still there: the port named the same;
- a link taken away, its program closed, another program started whose ports take the freed
  ids, then Ctrl+Z: «…is no longer in PipeWire», and the new program's ports left as they are;
  where the two new ports are linked to each other, that link stays;
- a link made, then taken away in qpwgraph, then Ctrl+Z: «the link is already gone».

Acceptance: test `behavior_engine_undo_02`; `behavior_engine_undo_02_another_port_under_its_id`:
a port's id given to another port, no link asked to that one in its place.

### BEHAVIOR-ENGINE-UNDO-03 — A new change ends the way forward

A new change after an undo MUST drop the steps that could have been done again.

Acceptance: test `behavior_engine_undo_03`.

## Laying out afresh

### BEHAVIOR-ENGINE-RELAYOUT-01 — On the user's asking

The user MUST be able to have the whole graph laid out afresh (UI-ENGINE-LAYOUT-06) by the A
key (arrange); nodes then may move.

Acceptance: test `behavior_engine_relayout_01`.

## Carrying near the edge

### BEHAVIOR-ENGINE-EDGE-01 — The graph follows a carried link

While a link or a link's end is carried within `edge-zone` of the edge of the graph's room
(UI-ENGINE-TOOLBAR-01), the graph MUST move that way, faster the nearer the edge, so a port out
of sight can be reached: `edge-speed` at the edge, nothing at `edge-zone`'s inner end.

Acceptance: test `behavior_engine_edge_01`.

## Navigation

### BEHAVIOR-ENGINE-NAV-01 — Zoom

The graph MUST zoom with the mouse wheel and with a touchpad's pinch, about the point under the
pointer, and with Ctrl+= and Ctrl+-, about the middle of the graph's room
(UI-ENGINE-TOOLBAR-01), by `zoom-step` a step; between `zoom-min` and `zoom-max` (tokens.md).

Cases:
- the wheel's steps come as lines; a touchpad's swipe comes as pixels and moves the graph
  (BEHAVIOR-ENGINE-NAV-02), it doesn't zoom.

Acceptance: test `behavior_engine_nav_01`.

### BEHAVIOR-ENGINE-NAV-02 — Moving the graph

The graph MUST move by dragging an empty place, and with a touchpad's two-finger swipe, any
way.

Acceptance: test `behavior_engine_nav_02`.

### BEHAVIOR-ENGINE-NAV-03 — The whole graph in sight

F (fit) MUST zoom and move so the whole graph fits the graph's room (UI-ENGINE-TOOLBAR-01),
under Devices' panel where it is one, not a band, so no block is fitted under it (UI-ENGINE-DEVICES-01);
where the panel reaches the room's bottom, beside it,
the zoom within `zoom-min` and `zoom-max` (BEHAVIOR-ENGINE-NAV-01);
a graph wider or taller than the room holds even at `zoom-min` MUST keep its left, or its top,
in sight, where it begins as text is read: its first column, its first row;
Ctrl+0 MUST set the zoom to 100 %, a scale of 1 (tokens.md), about the middle of the graph's
room, as Ctrl+= and Ctrl+- zoom (BEHAVIOR-ENGINE-NAV-01).

Cases:
- a chain far wider than the room at `zoom-min`: its first column at the room's left;
- a graph far taller: its top at the room's top;
- one that fits: centred, as before.

Acceptance: test `behavior_engine_nav_03`; `behavior_engine_nav_03_beside_devices`: with Devices
down to the room's bottom, the graph fitted beside it, not under it.

### BEHAVIOR-ENGINE-NAV-04 — Where Engine starts

The first time Engine is shown after Patchcord starts, the graph MUST be laid out afresh and
fit the graph's room, as A then F, once PipeWire's graph is read whole: not on the first of its
objects to come. From then on, while Patchcord runs, the zoom and the place stay as
the user left them, Engine hidden and shown again included; nodes are placed only as the graph
changes (UI-ENGINE-LAYOUT-06), on A (BEHAVIOR-ENGINE-RELAYOUT-01), or when connected to PipeWire
again (INTEGRATION-PIPEWIRE-LOST-01).

Acceptance: test `behavior_engine_nav_04`.

## Finding

### BEHAVIOR-ENGINE-FIND-01 — Opening it

The find field (its keys: `spec/behavior/keys.md`) MUST open in the toolbar, where «Find a node»
stands (UI-ENGINE-TOOLBAR-02), on `field-ground`, `field-height` high, its edge `find-edge` wide
in `selected`, ready to type: a magnifier, what is typed in `font-sans`, `size-field`, and what
is found in `font-mono`, `size-detail`. It is as wide as it needs, between `find-min` and `find-max`, and no wider than
the toolbar has room for (UI-ENGINE-TOOLBAR-04); what is typed and doesn't fit is cut at its
start, so the shown text ends where it is being typed.

Acceptance: test `behavior_engine_find_01`; reference `design/ui/engine/find.png`, «1», «3».

### BEHAVIOR-ENGINE-FIND-02 — What matches

Only nodes are found. A node MUST match when what is typed is found, whatever the case, in what
its block shows of it: its name, its id, its media class, or what it carries. Matching nodes
MUST stay as they are; everything else MUST be dimmed (UI-ENGINE-SELECT). The field MUST say how
many match: «2 found»; with none, «none».

Cases:
- «teams»: the six streams of Teams;
- «47»: the node with id 47;
- «monitor_FL»: none (ports aren't found).

Acceptance: test `behavior_engine_find_02` on the test graphs; reference
`design/ui/engine/find.png`, «1».

### BEHAVIOR-ENGINE-FIND-03 — Going from one to the next

Enter MUST select the next match, Shift+Enter the one before, round from the last to the first;
the graph moves to show it, dimmed as for any selection (UI-ENGINE-SELECT-01), the other matches
with the rest. The matches MUST go as text is read: by their blocks' tops, top first, a block
level with another by its left, left first. Typing MUST drop the selection, so what is found
shows again. The field MUST then say which one it is: «1 of 2».

Cases:
- three matches, two level, one lower: the left of the two, the right, then the lower, wherever
  it stands across;
- Shift+Enter from the first: the lower one, the last.

Acceptance: test `behavior_engine_find_03`; reference
`design/ui/engine/find.png`, «2».

### BEHAVIOR-ENGINE-FIND-04 — Closing it

Esc MUST close the find field, and so MUST a press anywhere outside it but on the toolbar's
buttons (BEHAVIOR-ENGINE-TOOLBAR-01), the press doing there what it does. Closed, nothing is
dimmed by it any more, and a node Enter selected stays selected. Ctrl+F while it is open MUST do
nothing: the keyboard is in it already.

Cases:
- «firefox» typed, a click on an empty place of the graph: the field closes, nothing selected;
- «firefox» typed, a click on +: zoomed in, the field open, the keyboard in it;
- «firefox» typed, Enter, Esc: the field closed, Firefox selected.

Acceptance: test `behavior_engine_find_04`.

## The inspector

### BEHAVIOR-ENGINE-INSPECT-01 — On and off

I MUST turn the inspector on and off (`spec/behavior/keys.md`); while on, it shows what is
selected, and changes as the selection does.

Acceptance: test `behavior_engine_inspect_01`.

### BEHAVIOR-ENGINE-INSPECT-02 — Its width

Dragging the inspector's left edge MUST change its width, between `inspector-min` and
`inspector-max`.

Acceptance: test `behavior_engine_inspect_02`.

### BEHAVIOR-ENGINE-INSPECT-03 — The same tab

Selecting another object MUST keep the tab that was shown.

Acceptance: test `behavior_engine_inspect_03`.

### BEHAVIOR-ENGINE-INSPECT-04 — Its own scrolling

What doesn't fit MUST scroll with the wheel over the inspector, apart from the graph, which
doesn't zoom then; a scrollbar at its right, its thumb in `scrollbar`.

Acceptance: test `behavior_engine_inspect_04`.

### BEHAVIOR-ENGINE-INSPECT-05 — Live

A change PipeWire reports on the shown object MUST appear in the inspector within
`graph-update`.

Acceptance: test `behavior_engine_inspect_05`.

### BEHAVIOR-ENGINE-INSPECT-06 — Kept between runs

Whether the inspector is on, its width and its tab MUST be kept while Patchcord runs and written
to Patchcord's state when it quits (`spec/behavior/config.md`); the next start takes them from
there. With nothing kept, it starts off, `inspector-width` wide, on INFO.

Acceptance: test `behavior_engine_inspect_06`.

## Under the hood

### BEHAVIOR-ENGINE-UTH-01 — On and off

U MUST turn Under the hood on and off (`spec/behavior/keys.md`).

Acceptance: test `behavior_engine_uth_01`.

### BEHAVIOR-ENGINE-UTH-02 — Its height

Dragging its top edge MUST change its height, between `uth-min` and `uth-max`.

Acceptance: test `behavior_engine_uth_02`.

### BEHAVIOR-ENGINE-UTH-03 — A row selects

A click on a row in OBJECTS MUST select that object: on the graph, if it is there, and in the
inspector; so are selected objects the graph doesn't show (nodes with no port, clients,
metadata).

Acceptance: test `behavior_engine_uth_03`.

### BEHAVIOR-ENGINE-UTH-04 — Tab, scrolling, live

The tab shown MUST stay as it was when Under the hood is shown again; what doesn't fit MUST
scroll on its own with a scrollbar, as the inspector's (BEHAVIOR-ENGINE-INSPECT-04); what
PipeWire reports MUST appear within `graph-update`. EVENTS and MESSAGES, scrolled to their end,
MUST stay at it as rows come, so the newest is in sight; scrolled up, they MUST stay where they
are.

Acceptance: test `behavior_engine_uth_04`.

### BEHAVIOR-ENGINE-UTH-05 — Kept between runs

Whether it is on, its height and its tab MUST be kept as the inspector's are
(BEHAVIOR-ENGINE-INSPECT-06); with nothing kept, it starts off, `uth-height` high, on SYSTEM.

Acceptance: test `behavior_engine_uth_05`.

## Devices

### BEHAVIOR-ENGINE-DEVICES-01 — On and off

D MUST turn Devices on and off (`spec/behavior/keys.md`). Whether it is on MUST be kept as
the inspector's is (BEHAVIOR-ENGINE-INSPECT-06); with nothing kept, it starts off.

Acceptance: test `behavior_engine_devices_01`.

### BEHAVIOR-ENGINE-DEVICES-02 — A profile chosen

A profile clicked in a device's list MUST ask PipeWire to give the device that profile, for
WirePlumber to keep (P-5), and the list closes. A profile PipeWire says is not available MUST
NOT be asked for: clicked, nothing is asked and the list stays open, the one chosen now too. As WirePlumber, of itself,
chooses none that is not available (0.5.15 `find-best-profile.lua`, `state-profile.lua`; only
the user's own profile rules may name one), neither does the user here: HDMI with no screen has
no route, and what plays to it goes nowhere. Esc, or a click anywhere else, MUST close a list with nothing
chosen; a click on a toolbar's button does what it does too (BEHAVIOR-ENGINE-TOOLBAR-01). Where PipeWire refuses, nothing changes and Patchcord says why (UI-MESSAGES-TEXT-15).
PipeWire 1.6.9 passes on no refusal of a device a session manager exports through
`client-device`, as WirePlumber exports almost every device (`module-client-device`
`device_marshal_set_param` answers at once, `impl-device.c` `device_set_param` then sends no
error), and ACP takes a profile it can't give without a word (`alsa-acp-device.c`). So once
PipeWire has answered the request's sync, Patchcord MUST read the device's `Profile` again,
and where it isn't the one asked, say what it is (UI-MESSAGES-TEXT-18): not that it was
refused, as another (the session manager's own switch to a headset, say) may have changed it
since. A Bluetooth device (`device.api` `bluez5`) may give a
profile that needs another codec only later: it asks the headset over BlueZ for A2DP and BAP,
or by an AT command for HFP, telling nothing of its `Profile` until the switch ends, taken or
not, when it tells its `Profile` changed (1.6.9 `bluez5-device.c` `set_profile`,
`codec_switched`; `bluez5-dbus.c`; `backend-native.c`). So for one, where what is read after
the sync isn't the profile asked and the device has told no change of its `Profile` since it
was asked, Patchcord MUST wait for that change, at most `codec-switch-wait`, and judge by
what it is then. A profile asked of the same device before the one before is judged ends that
wait, nothing said of the one before: bluez5 drops a switch for a newer one.

Cases:
- Off chosen: the device's nodes go from the graph, its line stays, dim;
- a profile the device refuses without a word: «Built-in Audio has the profile Analog Stereo
  Duplex, not Pro Audio as asked.»;
- the headphones' A2DP codec changed, AAC to SBC: nothing said while it switches; taken
  when its `Profile` changes;
- a codec the headset can't take: said when bluez5 tells the profile it fell back to;
- another profile asked before the first is judged: nothing said of the first;
- oFono or hsphfpd behind HFP: given at once, judged after the sync as any;
- a device PipeWire makes without ACP or Bluetooth (ALSA with `api.alsa.use-acp` false, JACK,
  compress-offload): its `Profile` carries no `save`, so WirePlumber doesn't keep the profile
  chosen (0.5.15 `state-profile.lua`); it lasts until WirePlumber chooses again;
- the profile it has chosen again, available: nothing asked, the list closes;
- HDMI's profile chosen while its screen was plugged in, the screen now gone, not available:
  clicked, nothing asked, the list stays open;
- no list open, a click on the panel where nothing is to be chosen: nothing; with one open, it
  closes, nothing chosen;
- HDMI's profile with no screen plugged in, not available: nothing asked, the list open.

Acceptance: test `behavior_engine_devices_02`; `behavior_engine_devices_02_read_back`: a device
read back as asked, or not and what it has (UI-MESSAGES-TEXT-18, 19);
`behavior_engine_devices_02_codec_switch`: waited for only where a Bluetooth device switches
codec.

### BEHAVIOR-ENGINE-DEVICES-03 — A route chosen

A route clicked in a node's list MUST ask PipeWire to make it the node's route, for WirePlumber
to keep; the list closes. A route PipeWire says is not available MUST NOT be asked for: clicked,
nothing is asked and the list stays open, the one chosen now too. Where PipeWire refuses, Patchcord says why
(UI-MESSAGES-TEXT-16); a refusal PipeWire doesn't pass on is found as for a profile
(BEHAVIOR-ENGINE-DEVICES-02): the device's `Route` for that node read again, and where it isn't
the one asked, said what it is (UI-MESSAGES-TEXT-19). A Bluetooth device gives a route at once:
bluez5 sets only its volume and mute (1.6.9 `bluez5-device.c`), so no wait.

Cases:
- the route it has chosen again, available: nothing asked, the list closes;
- the headphones' route chosen, the headphones then unplugged, not available: clicked,
  nothing asked, the list stays open;
- headphones not plugged in, their route not available: nothing asked, the list open.

Acceptance: test `behavior_engine_devices_03`.

### BEHAVIOR-ENGINE-DEVICES-04 — The default chosen

A click on a radio button that is off MUST ask for its node to be the default output, or input:
its `node.name` written to `default.configured.audio.sink`, or `default.configured.audio.source`,
in the `default` metadata, which WirePlumber follows and keeps (P-5). The button turns on as
PipeWire says so. Where PipeWire refuses, Patchcord says why (UI-MESSAGES-TEXT-17).

Cases:
- a click on a radio button that is on: nothing asked.

Acceptance: test `behavior_engine_devices_04`.

### BEHAVIOR-ENGINE-DEVICES-05 — Live, and not undone

A change PipeWire reports to a device, its nodes or the defaults MUST show within
`graph-update`. A profile, a route or a default chosen is not a step Ctrl+Z undoes
(BEHAVIOR-ENGINE-UNDO-01): a profile makes and takes away nodes, and their links can't be had back.
A list open MUST show its device's or its node's choices as they are now, and MUST close,
nothing chosen, when that device or node goes. A press MUST choose what was shown under it
when it was pressed, of the device or node shown there, never another's.

Cases:
- a list open on a device's profiles, another device unplugged: the list stays, on the same
  device;
- a list open on a node's routes, its device switched to Off elsewhere: the list closes;
- a press after a device went and before the panel is drawn again: it chooses what was under
  it, or nothing where its device is gone.

Acceptance: test `behavior_engine_devices_05`.

### BEHAVIOR-ENGINE-DEVICES-06 — Its own scrolling

Where Devices' lines don't fit (UI-ENGINE-DEVICES-01), they MUST scroll under its titles with
the wheel over it, apart from the graph, which doesn't zoom then, as the inspector's do
(BEHAVIOR-ENGINE-INSPECT-04): a scrollbar at its right, its thumb in `scrollbar`, dragged as
theirs is; no further than its last line. A line scrolled out of sight MUST take no press.

Cases:
- the wheel down over it: its lines up under its titles, the graph as it was;
- scrolled to its last line: the wheel down again does nothing;
- a press where a line is hidden under the titles: the titles', not the line's.

Acceptance: test `behavior_engine_devices_06`.

## The panels together

### BEHAVIOR-ENGINE-PANELS-01 — One at a time in a small window

A window narrower than `small-width` or lower than `small-height` is small. In a small window
at most one of Devices, Under the hood and the inspector MUST be on: its button or key (D, U, I)
turns that panel on and the others off, as a radio button does; pressed again, it turns it off.
When the window becomes small, every panel on MUST go off, and which were on MUST be kept.
When it is no longer small, they MUST come back on where no panel was turned on or off while it
was small; where one was, the panels stay as they are. Patchcord started in a small window
starts as one made small. Quitting while the window is small, it MUST write the panels that
would come back (BEHAVIOR-ENGINE-INSPECT-06), or, where one was turned on or off, those on.

Cases:
- the inspector, Under the hood and Devices on, the window made small: all three off; made
  large again: all three on, each as wide or high as it was;
- made small, D: Devices alone; I then: the inspector alone, Devices off; made large: the
  inspector alone;
- made small, D, then D again: none on; made large: none on;
- made small and large again many times, nothing pressed: each time the panels as they were;
- quitting small, nothing pressed: the next start, in a large window, has the three on.

Acceptance: test `behavior_engine_panels_01`.

## The toolbar

### BEHAVIOR-ENGINE-TOOLBAR-01 — A click does what its key does

A click on undo, redo, arrange, fit, 1:1, −, +, Devices, Under the hood or the inspector MUST do what
its key does in Engine (`spec/behavior/keys.md`), whatever has the keyboard: the find field, open,
stays as it is, the keyboard in it. A click on the find field MUST do what Ctrl+F does: open it;
open, nothing (BEHAVIOR-ENGINE-FIND-01).
Undo with nothing to undo, or redo with nothing to do again, does nothing; the view shown,
clicked, does nothing.

Acceptance: test `behavior_engine_toolbar_01`.
