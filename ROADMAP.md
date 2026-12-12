# Roadmap

Ideas and work put off, so none is lost. Nothing here is a rule or a promise: an item becomes
work only when it goes into the specification (PROC-6). An item done or dropped is taken out;
git keeps its history.

## Desktop checks by hand, put off

- INTEGRATION-DESKTOP-TEXT-01 with an input method that composes a word first (fcitx5 or
  IBus): none is installed yet.
- INTEGRATION-DESKTOP-CLIPBOARD-01 and the file dialog: Patchcord copies, pastes and asks for
  no file yet; checked with the first action that does.

## Specifications to write

- Cue in Engine: listening to a port (docs/vision.md).
- Rack, with meters: Patchcord's own meters, the links to them passive (`link.passive`);
  other programs' meters (`stream.monitor`). Until then a meter is laid out as any node.
- Mixer.
- AppStream metainfo.
- The fonts: Inter and JetBrains Mono built into the binary as now (`font-sans`, `font-mono` in
  spec/tokens.md; the mockups and the picture tests are drawn with them), their OFL licences
  shipped beside it; or always the system's own, the packages depending on the distribution's
  font packages. A change to the specification, then to packaging.
- Packaging, beside spec/integration/packaging.md:
  - The install checks (deb-installed, rpm-installed) take the version from prepare only to
    compare `patchcord --version` with it, so GitHub draws a line from prepare to each across
    the graph: they could take it from the package itself (`dpkg-deb -f`, `rpm -qp`), each
    then needing only its own package's job.
  - The release workflow doesn't yet check each package's file list against
    INTEGRATION-PACKAGING-CONTENT-01's table, as its acceptance says: to be added before the
    next release.
  - Later: PipeWire, WirePlumber and a headless Wayland compositor inside the container, so
    INTEGRATION-PACKAGING-CONTENT-02 is checked without a hand.
  - Later: the PKGBUILD published to the AUR, the Flatpak to Flathub.

## The repository

- A rule for mockups, to be proposed (PROC-1): a mockup's script says every size and colour it
  draws with that isn't a token in spec/tokens.md, named and in one place, so what goes into the
  specification from it is seen at once and nothing is taken from it by eye.
- Patchcord's own licence, chosen knowingly: MIT now, taken as the default, never weighed.
  To weigh: may someone make a closed program of it (MIT, MIT OR Apache-2.0: yes; MPL-2.0: its
  files stay open; GPL-3.0-or-later: no), a patent grant (Apache-2.0, MPL-2.0, GPL-3.0 have one),
  what its neighbours use (Helvum, Easy Effects GPL-3.0; qpwgraph, pavucontrol GPL-2.0+;
  PipeWire, WirePlumber MIT). Every crate and font is permissive, so any of them fits. Cheapest
  while all the code is the maintainer's.
- A GIF of Patchcord at work, at the top of the README.

## Engine layout

- Long Easy Effects chains are drawn very wide.
- Small chains could stand side by side instead of a row each.
- Two groups' frames in one column, one row apart, stand 6 px apart: `frame-clear` holds
  only against blocks.
- A node whose `node.link-group` is a list (in several groups): in no group until one is seen.

## Engine, from use (2026-12)

- Find goes through the graph's matches from top to bottom; its order to be looked at again.
- Under the hood's OBJECTS: choosing groups of objects.
- EVENTS shown so they read plainly: what they say now is hard to follow.
- Many events at Patchcord's start.
- Find and filter in Under the hood and in the inspector.
- Copying text from Under the hood and from the inspector.
- The background with a glow.
- A way to hide a panel.
- The inspector and Under the hood have frames more than they need.
- The inspector's and Under the hood's content in a narrow window: how it fits and reads there,
  to be looked at.
- The panels' sizes as shared tokens, not constants in code, and alike where they are alike: the
  inspector's tabs 26 high, Under the hood's 24; a tab's words 10, the sheet's 9.5; a table row
  17, a sheet's line 14. Devices takes what there is: titles as Under the hood's columns' (9,
  mono), words 11 (as the find field's, a tooltip's), a field 20 high (as the find field), a
  line 24.
- A group's dashed frame and the dashed arrow inside it, between its nodes, drawn in one
  style: their dashes differ now.
- Devices' panel taller than the graph's room (many devices, Under the hood tall): it should
  scroll within the room, as the panels do; now it is drawn on over Under the hood and takes
  its clicks (review question 9).
- A filter for the graph: choosing which nodes it shows. P-1 has Engine leave out nothing, so
  how it stays honest (what is hidden, and that it is) to be settled first.
- A legend: what Engine's colours, lines and marks mean (origins, media types, dashed and
  passive links, errors, groups' frames), at hand in the window.
- A report for diagnostics: what Patchcord sees of PipeWire saved to a file for a bug report,
  with nothing private in it (P-6).
- Telling Patchcord's own nodes and links from others' (MODEL-GRAPH-ORIGIN-01 rule 1, now a
  placeholder), to be settled with the meters. Found so far: `application.process.id` is set
  by the client itself, and in Flatpak it is 2 for every program (seen live: a Flatpak
  Patchcord and Telegram both 2). PipeWire sets `client.id` on what a client makes, over what
  the client gives (1.6.9 `client-node.c:1767`, `module-adapter.c:197-200`,
  `module-link-factory.c:491-494`), not on what lingers; and gives the client its own id when
  it binds it (`impl-core.c` `core_hello`, `global.c:262`, `core.c` `core_event_bound_props`;
  `pw_core_get_client`, `pw_proxy_get_bound_id`). Seen live: a Flatpak Patchcord's meters and
  their links all carry its client's `client.id`. To be settled before a Flatpak release.
- What each of Patchcord's own nodes is for (a meter, a cue, a filter of its own): a property
  of Patchcord's own on them, such as `patchcord.role` = `meter`, `cue` or `filter`, read only
  on objects already Patchcord's own by `client.id` (MODEL-GRAPH-ORIGIN-01). Another's node with
  that property is never taken as Patchcord's, nor hidden, so P-1 holds. The graph's filters,
  to take that noise away or show it again, then go by it.

## Performance

- The software renderer, smoothed, takes up to 37.5 ms a frame on `stress`, over
  `frame-time-soft` (QUALITY-PERFORMANCE-FRAME-02). Measured on the GPU's frame test, what costs
  most each frame: Under the hood's OBJECTS rows built again (about 5.6 % of the time) and
  whether each element is dimmed (about 4 %). The looks table written again, the window
  picture's buffer made again and text measured without a cache cost under 1 % each.

## Put off from the review (2026-12)

- Less GPU memory: drawn full screen, the window holds 117 MiB on a graph of 10 nodes, near
  `gpu-memory` (128 MiB); the multisampled texture is the largest part (review of d62c290).

- A test of INTEGRATION-PIPEWIRE-READ-02 as it happens: it needs a live PipeWire whose node
  moves to another driver without telling; only the reading's diff is tested now.
- The channel from the PipeWire thread to the window has no bound: a window that stalls while
  the graph keeps changing lets it grow.
- 1:1 (`View::actual_size`) sometimes gives a zoom of 0.99999994, not exactly 1.
- No test fails when `Layout::kept` no longer refuses a change that brings a block nearer a
  group's frame; no graph found yet where that breaks UI-ENGINE-LAYOUT-02: a group's case for
  ui_engine_layout_06, once one is (review of d62c290).
- Recursion with no limit: `layout::walk` as deep as a chain goes, `pod::value` and the reading
  of metadata as deep as what a client gives PipeWire nests; a chain of many thousands of nodes,
  or a value nested very deep, could overflow a thread's stack. No real graph is near it
  (review of d62c290).
- Fit on a graph too wide even at `zoom-min` keeps it centred, cutting its left: its first
  column and «not linked» out of sight. A graph too tall keeps its top.
- The find field draws its magnifier itself, its line 1.3 wide where the toolbar's icons have
  1.4: one drawing for both would change its look a little.

## Ideas
