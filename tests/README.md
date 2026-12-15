# The tests

A test is named as the requirement it checks, in lower case with `_` (spec/README.md): its
acceptance names it, and it checks every case the requirement gives. A case checked in a test
of its own is named as the requirement with what it checks after it
(`integration_pipewire_lost_01_every_reconnect_time`), and the acceptance names it too, with
what it checks. A test is here, in `tests/`, driving Patchcord as the user does where it can;
one that needs what Patchcord doesn't make public (the PipeWire thread's own reading and
deciding) sits beside that code in `src/`. The tests below check no single requirement, so
they carry names of their own; each says in its comment what it is for.

Helpers, beside the tests that drive Patchcord whole:

- `engine_link.rs` `own_ports_and_links`: which ports and links are Patchcord's own, as
  `behavior_engine_link_05` takes them.
- `quality_performance.rs` `fdinfo_sizes_read_in_kib`: the kernel's sizes read as it writes them,
  for the GPU memory measured (QUALITY-PERFORMANCE-MEMORY-03).

Run with the rest, checking no single requirement:

- `ui_engine_layout.rs` `a_long_chain_on_a_small_stack`: a chain far longer than any real one,
  laid out on a small stack: the layout's walk never overflows its thread's (review of d62c290).
- `every_test.rs` `every_test_named`: every `#[test]` in `src/` and `tests/` named in an
  acceptance or here, so none is there without saying what it is for (review f753bca 3.40).

Run by hand, `#[ignore]`d, as each one's reason says:

- `integration_desktop_render.rs` `the_selection_drawn_over_the_graph`: what turns `selected`,
  drawn on a GPU over the graph and its text (UI-ENGINE-SELECT-01, 03).
- `integration_desktop_fonts.rs` `integration_desktop_fonts_01_system`: on the system's own
  fontconfig, the fonts `fc-match` names and what they lack from the fonts sorted after them;
  it needs a desktop font with Chinese and one with an emoji, as CI installs.
- `model_graph.rs` `model_graph_on_the_graph_base`: the model on every graph of the graph base,
  on the maintainer's machine only (review area 7).
- `pipewire_live.rs` `pipewire_live_*`: on the running PipeWire, only reading it, or asking what
  changes nothing; `integration_pipewire_read_02_live`: two null sinks of its own and a silent
  stream moved between them, for some ten seconds, taken away at its end;
  `integration_pipewire_lost_01_live`: PipeWire restarted by hand while it runs, Patchcord
  connected again (INTEGRATION-PIPEWIRE-LOST-01; `integration_pipewire_lost_01` checks the same
  without PipeWire);
  `integration_pipewire_read_02_live_link`: a null sink of its own and a silent stream paused,
  till the sink suspends and its link goes to `init`, taken away at its end;
  `behavior_engine_devices_02_live`: each ACP or Bluetooth device asked for its own profile and
  for one it refuses, changing none; with `PATCHCORD_LIVE_SWITCH=<device>:<profile>`, that device
  given that profile and its own again, put back however the test ends.
- `quality_performance.rs` `quality_performance_idle_01_running`: IDLE-01 on the desktop, with
  Patchcord's window open on the live graph; `a_change_on_stress_within_graph_update`: a change
  on `stress` drawn within `graph-update` (UI-ENGINE-SHOWN-05).
- `ui_engine_picture.rs` `ui_engine_picture`: a picture of Engine to look at, as `PICTURE_*` says.
- `ui_engine_light.rs` `ui_engine_light_01_drawn`: the light on the graph's room drawn on a GPU,
  pixel by pixel as the specification gives it (UI-ENGINE-LIGHT-01).
