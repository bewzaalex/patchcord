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
- The README: what it says and shows (what Patchcord is, its screenshots, how to install and
  start it, its settings), and how it is kept in step with the program.
- Packaging, beside spec/integration/packaging.md:
  - Later: the PKGBUILD published to the AUR, the Flatpak to Flathub.

## The repository

- The CI and release workflows looked at again: their jobs, stages, what each needs and what it
  gives; the release made plainer to follow, what it checks and where it stands seen at a
  glance.
- A rule for mockups, to be proposed (PROC-1): a mockup's script says every size and colour it
  draws with that isn't a token in spec/tokens.md, named and in one place, so what goes into the
  specification from it is seen at once and nothing is taken from it by eye.
  Found so far: a toast's text 12 px, the inspector's name 14, tab labels 10, column titles
  spread 1 px where `size-heading` says 0.9 (review of 21dfcf9, 4.29); a port dot's ring
  1.8 px, a pill 16 px high (round 8), a tooltip's text 11 px, 22 high, corners 4, inset 10,
  Devices' radio ring r 5, its line 1.3, its dot r 2.4, a field's corners 3 and a list's 4,
  the grip's dots r 1.4, 6 apart, sheet.py's ring fill #0e0f11 (review f753bca 4.48). The code
  has taken most of them as constants of its own (TIP_SIZE, DOT, RING_LINE, GRIP_DOT,
  GRIP_STEP), the pill's round and the dot's ring as bare numbers in picture.rs: tokens to be.
  To settle with it: spec/README.md and tokens.md say tokens.md holds every number, yet the
  code names 147 sizes of its own outside src/tokens.rs, most from the approved mockups (a
  panel's paddings, its text's sizes, its tabs' heights): either they become tokens, or the
  rule says a panel's inner sizes are its mockup's, named in the code with the mockup they are
  from (review f753bca 5.52).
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

- Under the hood's OBJECTS: choosing groups of objects.
- EVENTS shown so they read plainly: what they say now is hard to follow.
- Many events at Patchcord's start.
- Find and filter in Under the hood and in the inspector.
- Copying text from Under the hood and from the inspector.
- A way to hide a panel.
- The inspector's and Under the hood's content in a narrow window: how it fits and reads there,
  to be looked at.
- The panels' sizes as shared tokens, not constants in code, and alike where they are alike: the
  inspector's tabs 26 high, Under the hood's 24; a tab's words 10, the sheet's 9.5; a table row
  17, a sheet's line 14. Devices takes what there is: titles as Under the hood's columns' (9,
  mono), words 11 (as the find field's, a tooltip's), a field 20 high (as the find field), a
  line 24. Also the code's own bare insets and gaps (sheet.rs, inspector.rs, the link's error
  mark's 1.8 that is LINK_WIDTH's), named or taken from the name they repeat (review of
  21dfcf9, 4.28, 5.37).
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
  UI-ENGINE-INSPECT-01 then says the origin Patchcord as inferred, or settles it as a fact
  (review of 21dfcf9, 1.2).
- What each of Patchcord's own nodes is for (a meter, a cue, a filter of its own): a property
  of Patchcord's own on them, such as `patchcord.role` = `meter`, `cue` or `filter`, read only
  on objects already Patchcord's own by `client.id` (MODEL-GRAPH-ORIGIN-01). Another's node with
  that property is never taken as Patchcord's, nor hidden, so P-1 holds. The graph's filters,
  to take that noise away or show it again, then go by it.

## Code, to be looked at

- Under the hood, open, makes every object's row each frame though it draws only those in
  view, and counts PROBLEMS each frame, a String a node or link to compare; Devices, with
  shadows on, lays itself out twice a frame, each time measuring every name, profile and
  route. Every budget held when measured (review of 21dfcf9, area 6), so left: to be measured
  again, on an idle machine, when either is next worked on (5.33, 5.34).
- Functions doing more than one thing: `window_picture` (103 lines), `picture::block` (120),
  `devices::device_line` (117); each reads top to bottom with nothing done twice, so left. Split
  only as the maintainer agrees (REVIEW-7) (5.38; review f753bca 5.56, which split
  `UnderTheHood::draw`, and 5.50, which made `read_settings`' true-or-false settings one loop).

## Ideas

- The specification written in ASD-STE100 (Simplified Technical English): one word one meaning,
  short sentences, active voice, so it reads one way to every reader and every model; how much
  it takes, in stages, weighed first.
- Patchcord as a host of audio plugins (LV2, CLAP, VST3, LADSPA), as Carla is: a plugin loaded
  as a node of its own in PipeWire's graph, its ports linked as any node's, its controls and its
  own window at hand.
- The review measured: known faults planted in the code, the specification and the tests, the
  review run, how many it finds counted, so a review's recall is a figure, not a guess; run again
  after any change to how the review works.
- The specification, the code and the review in pieces, as services are: each piece one part of
  Patchcord (the model, PipeWire's connection, the layout, drawing the graph, each panel, the
  settings, packaging) with its own requirements, code, tests and mockups, and a contract saying
  what it takes from the others and gives them; one shared piece of principles and the shared
  glossary, a piece's own terms its own two-word ones. A reviewer then sees one piece whole, and
  a review of the contracts sees where pieces meet, where faults gather. To weigh: requirement IDs
  follow a file's path, and tests are named by them; the code split into modules along the same
  lines (App in src/ui/mod.rs knows everything now). First the review measured, then one piece
  tried (the layout) and measured against it.
