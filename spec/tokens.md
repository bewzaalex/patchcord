# Tokens

Every number and colour the specification names. Sizes are in pixels at a scale of 1; on
screen they are multiplied by the window's scale; the graph's, by its zoom too
(«Navigation»); what the window shows over the graph, by `font-size`'s share of
`font-size-base` (INTEGRATION-DESKTOP-FONTS-03). The window's size and a panel's width or
height are the window's pixels, followed by neither.

| Token | Value | Meaning |
|---|---|---|
| `graph-update` | 100 ms | the longest a change in the graph may take to appear |
| `layout-stop` | 1 s | past this, a layout's search stops where it is, so a graph too big never holds the window up |
| `message-time` | 6 s | how long a notice stays, when the configuration doesn't say |
| `undo-steps` | 100 | how many steps of undo are kept, when the configuration doesn't say |
| `smooth-samples` | 4 | samples a pixel when edges are smoothed |
| `toast-count` | 3 | the most messages at once; past it the oldest goes, but the lost connection's (BEHAVIOR-MESSAGES-STACK-01) |
| `events-kept` | 1000 | the most events Under the hood keeps |
| `messages-kept` | 1000 | the most messages Under the hood keeps |
| `reread-after` | 1 s | how long the graph is still before nodes are read again |
| `reconnect-time` | 3 s | between tries to connect to PipeWire again |
| `codec-switch-wait` | 90 s | the longest Patchcord waits for a Bluetooth device's codec switch to end: bluez5's longest for A2DP, a dropped switch's D-Bus reply (25 s) and two endpoints each after BlueZ's 3 s pause with a 25 s reply, 81 s; HFP's own 20 s within it; BAP's, varying by device, not bounded by bluez5 |
| `read-depth` | 128 levels | how deep a param or a metadata value is read |
| `zoom-min` | 25 % | the least Engine zooms out |
| `zoom-max` | 300 % | the most Engine zooms in |

## Budgets

| Token | Value | Meaning |
|---|---|---|
| `graph-typical` | 60 nodes, 150 ports, 60 links | the graph `typical` |
| `graph-stress` | 300 nodes, 1500 ports, 1000 links | the graph `stress` |
| `idle-cpu` | 0.5 % of one core | the most Patchcord uses while nothing changes |
| `idle-span` | 10 s | the time `idle-cpu` is averaged over |
| `frame-time` | 16 ms | the longest a drawn frame may take on a GPU |
| `frame-time-soft` | 33 ms | the longest 95 drawn frames in 100 may take on the software renderer |
| `frame-time-soft-smoothed` | 45 ms | the longest 95 drawn frames in 100 may take on the software renderer, smoothed: some 22 a second |
| `layout-time` | 50 ms | the longest laying a graph out afresh may take |
| `soft-window` | 1920×1080 px | the window the software renderer is measured in |
| `render-alike` | 0.1 % of pixels, 8 levels | two renderers' pictures are alike when at most this share of pixels has a channel more than this many levels apart |
| `start-time` | 500 ms | from start to the first drawn frame with the graph |
| `start-check` | 10 s | how long a package's check waits for Patchcord to start in its container |
| `memory-anon` | 64 MiB | Patchcord's own memory at most |
| `gpu-memory` | 192 MiB | VRAM and GTT together at most |
| `memory-drift` | 10 MiB | the most its own memory may grow over `drift-span` |
| `drift-span` | 30 min | the time `memory-drift` is measured over |

## Colours

The palette's source is `design/tokens/palette.json`; these are its values.

| Token | Value | Meaning |
|---|---|---|
| `background` | #1d1f23 | behind the graph, where `render.scene_light` is false |
| `scene-light` | #302f31 at its middle, #1e1f22 at 55 % of its reach, #111214 at its reach and beyond | the graph's room lit: a warm light a little above its middle, darker toward its edges (UI-ENGINE-LIGHT-01) |
| `block` | #2b2e34 | inside a block |
| `text` | #e3e5e8 | names, port names |
| `text-dim` | #8b9098 | id and class, what a node carries, a nameless node's id |
| `selected` | #f5bf5b | what is selected; in the toolbar, what is on |
| `selected-ink` | #2a1d05 | text on `selected` |
| `error` | #ff3b3b | a link or a node in error |
| `pill` | #363a41 | a port's click area |
| `tip-ground` | #0f1013 | under a tooltip, and under a reason in error |
| `field-ground` | #16181b | under the find field and a toast |
| `panel-ground` | #202226 | the inspector's, Under the hood's and the toolbar's ground |
| `sheet` | #2a2d33 | a panel's tab shown, and its heading; under a toolbar button the pointer is over |
| `tab-behind` | #1c1e22 | a panel's tab not shown |
| `scrollbar` | #4a4e56 | a scrollbar's thumb |
| `shadow` | #000000 at 80 %, its edge soft as a Gaussian blur of deviation `shadow-blur`; where `render.shadows` is false, none | under what stands over the graph: the panels, with no drop (UI-ENGINE-LINE-02); Devices' lists, `shadow-drop` below |
| `own-note` | #2a2618 | under the inspector's note that Patchcord runs what is selected |
| `port-dot-ring` | #111215 | the ring round a port's dot |
| `group-line` | #8b9098 | a group frame |
| `area-title` | #d99a3c | an area's title |
| `area-line` | #3a3e46 | the line under an area's title; the toolbar's lines; undo or redo with nothing to do |
| `origin-hardware` | #6ab1f3 | |
| `origin-program` | #be95ec | |
| `origin-virtual` | #4dcbc4 | |
| `origin-network` | #f19e6a | |
| `origin-internal` | #a4a4a4 | |
| `origin-patchcord` | #79c77c | |
| `origin-unknown` | #ef7d88 | |
| `port-front` | #f6aca0 | FL, FR |
| `port-center` | #db8916 | FC |
| `port-lfe` | #d9d85a | LFE |
| `port-rear` | #54edb7 | RL, RR |
| `port-side` | #63b092 | SL, SR |
| `port-mono` | #75e6fa | MONO |
| `port-other` | #a8b5f9 | AUX…, any other, none |
| `port-midi` | #f8b8f3 | MIDI |
| `port-video` | #d979b5 | video |

## Opacity

| Token | Value | Meaning |
|---|---|---|
| `link-paused` | 38 % | a paused link |
| `dim` | 25 % | what isn't tied to the selection, also grey and dotted |

## Fonts

| Token | Value | Meaning |
|---|---|---|
| `font-sans` | the system's `sans-serif`, or `font.sans` (INTEGRATION-DESKTOP-FONTS-01) | names, what a node carries, tooltips |
| `font-mono` | the system's `monospace`, or `font.mono` (INTEGRATION-DESKTOP-FONTS-01) | ids, classes, ports, titles |
| `font-size` | `font-size-base`, or `font.size` (INTEGRATION-DESKTOP-FONTS-03) | the window's text |
| `font-size-base` | 11 px | the size the window's parts' tokens are given for: at `font-size` they are drawn at its share of this (INTEGRATION-DESKTOP-FONTS-03) |
| `font-size-least`, `font-size-most` | 6 px, 32 px | the smallest and largest `font.size` takes |
| `size-name` | 12.5 px, semibold | a node's name |
| `size-detail` | 9 px | id and class; what the find field found |
| `size-carries` | 10 px, italic | what a node carries |
| `size-port` | 9.5 px | a port's name |
| `size-title` | 9 px | a group's title |
| `size-area` | 10 px | an area's title |
| `size-toolbar` | 9.5 px | a word in the toolbar |
| `size-field` | 11 px | words in a field: the find field's, Devices' |
| `size-heading` | 9 px, `font-mono`, its letters spread a tenth of its size | a table's column titles: Under the hood's, Devices'; «not available» in Devices' lists |

## Sizes

| Token | Value | Meaning |
|---|---|---|
| `block-width` | 230 px | a block |
| `block-head` | 46 px | a block's name, id and class, what it carries |
| `port-row` | 17 px | a row of ports |
| `frame-line` | 1.6 px | a block frame |
| `frame-line-selected` | 2.6 px | the block frame of a selected block |
| `frame-radius` | 6 px | a block's corners; the room under its last port |
| `port-dot` | 9.2 px | a port's dot, across |
| `pill-pad` | 12 px | a pill past the end of its port's name |
| `pill-gap` | 16 px | between a row's input and output pills |
| `pill-far` | 48 px | room a one-sided block's pill leaves to the block frame across |
| `link-width` | 1.8 px | a link |
| `link-width-selected` | 2.6 px | a selected link |
| `link-dash` | 6 px, 4 px | a passive link's dashes |
| `group-dash` | 5 px, 4 px | a group's frame's dashes, and its arrows'; unlike `dim-dash`, so a group dimmed reads as a group |
| `dim-dash` | 2 px, 3 px | the dotted lines of what is dimmed |
| `column-pitch` | 290 px | from a column's left edge to the next's |
| `block-gap` | 26 px | between two blocks in a column |
| `chain-gap` | 52 px | between two rows of chains: twice `block-gap`, so another chain reads as such |
| `loop-gap` | 13 px | from the lower of a loop's two blocks to its lowest point |
| `loop-reach` | 40 px | how far right of its output a link's input must be for the link to go forward, not loop |
| `group-top` | 12 px | above a group's blocks: its group frame's line, its title on it |
| `group-margin` | 8 px | a group's frame beside its blocks |
| `group-bottom` | 8 px | a group's frame under its blocks |
| `not-linked-columns` | 4 | how many columns wide the nodes with no link stand, with no chain to take the width from (UI-ENGINE-AREA-01) |
| `slot` | 112 px | from one whole position in a column to the next: a two-row block and `block-gap` |
| `slot-up` | 0.35 px | how much link one position up is worth: room used, not kept |
| `frame-clear` | 12 px | the least room between a group's frame and a block outside it |
| `toolbar-height` | 24 px | the toolbar |
| `toolbar-icon` | 14 px | an icon in the toolbar, across |
| `find-min` | 140 px | the find field, empty or short |
| `find-max` | 360 px | the find field at its widest |
| `find-edge` | 1.2 px | the open find field's edge |
| `window-size` | 1280 × 800 px | the window as it opens (INTEGRATION-DESKTOP-WINDOW-03) |
| `window-least-height` | 200 px | the lowest the window may be made |
| `inspector-width` | 460 px | the inspector, the first time it opens |
| `inspector-min` | 320 px | the inspector at its narrowest |
| `inspector-max` | half the window's width | the inspector at its widest |
| `uth-height` | 330 px | Under the hood, the first time it opens |
| `uth-min` | 160 px | Under the hood at its lowest |
| `uth-max` | half the window's height under the toolbar and Devices' band | Under the hood at its highest |
| `toast-share` | 40 % of the window | a toast's width |
| `toast-min` | 360 px | a toast at its narrowest |
| `toast-max` | 640 px | a toast at its widest |
| `toast-spine` | 9 px | the spine down a toast's left edge |
| `error-mark-link` | 14 px across; its cross 6 px, 1.8 px thick | a link's error mark: a disc in `error`, its cross in the ground's colour (UI-ENGINE-AREA-04) |
| `error-mark-node` | 22 px across; its cross 9 px, 2.4 px thick; ringed 2 px | a node's error mark: as a link's, larger, ringed in the ground's colour |
| `size-error-link`, `size-error-node` | 8.5 px `font-mono`, 10 px `font-sans` | the reason under a link's mark, a node's |
| `error-box` | 17 px high, corners 4 px, 8 px each side of the reason | the box a node's reason stands on, in `tip-ground`, edged in `error` |
| `link-hit` | 6 px | how far from a link's line a click still selects it |
| `link-snap` | 14 px | how near a port a carried link holds to it |
| `carry-pull` | 80 px | the most a carried link held to no port reaches out of its port's side |
| `line-width` | 1 px | a line parting Engine's parts (UI-ENGINE-LINE-01) |
| `panel-radius` | 6 px | Devices' free corner (UI-ENGINE-DEVICES-01) |
| `grip-inset` | 5 px | how far inside a panel from its edge the three dots that say it drags stand |
| `edge-zone` | 40 px | how near the edge of the graph's room a carried link moves the graph |
| `edge-speed` | 12 px each 16 ms | how fast the graph moves with a link carried at the very edge of its room; nothing at `edge-zone`'s inner end, evenly between |
| `zoom-step` | × 1.197 | how much one step of the wheel, or Ctrl+= or Ctrl+-, zooms: 1.0015 for each 120th of a step |
| `drag-from` | 4 px | how far a press must move before it is a drag, not a click |
| `tip-offset` | 14 px, 18 px | a tooltip right of and below the pointer |
| `field-height` | 20 px | a field: the find field, a field to choose from in Devices |
| `devices-row` | 24 px | a line in Devices, and in its lists: as `toolbar-height` |
| `devices-name-min` | 90 px | Devices' DEVICE column at its narrowest |
| `devices-profile-min` | 130 px | its PROFILE at its narrowest |
| `devices-route-min` | 100 px | each of its DEFAULT INPUT and OUTPUT at its narrowest |
| `devices-band-max` | half the window's height | Devices as a band at its highest (UI-ENGINE-DEVICES-01) |
| `small-width` | 700 px | a window narrower is small: one panel at a time (BEHAVIOR-ENGINE-PANELS-01) |
| `small-height` | 450 px | a window lower is small, as above |
| `shadow-blur` | 10 px | how soft a shadow is: its blur's standard deviation |
| `shadow-drop` | 6 px | how far below a list of Devices its shadow falls |
| `scene-light-middle` | 50 %, 45 % | where `scene-light` is brightest: across the graph's room's width, down its height |
| `scene-light-reach` | 70 % | how far `scene-light` reaches from its middle: of the room's width across, of its height up and down |
