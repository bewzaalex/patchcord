# Architecture

Patchcord is one Rust binary: winit for the window, wgpu for the screen, resvg/tiny-skia for the
pictures, and the `pipewire` crate on a thread of its own.

## The flow

```
PipeWire ──(pw.rs thread)── Event ──► Graph (graph.rs) ──devices()──► Scene (ui/scene.rs) ──► App (ui/app.rs) ──► GPU (ui/gpu.rs)
             ▲                                                                                       │
             └──────────────────────────────── Cmd (link, unlink, volume, profile…) ◄──────────────────┘
```

- **`pw.rs`** owns the PipeWire connection. It runs PipeWire's loop on its own thread, sends what
  it sees as `Event`s and carries out `Cmd`s. Patchcord's own streams live here too: the level
  meters (`patchcord-meter-N`) and the cue (two streams of its own). A stream or proxy drops its
  listener first.
- **`graph.rs`** keeps the raw objects and turns them into panel **devices**. A device is a card
  (nodes sharing `device.id`), a program (every node it made, see `Graph::program`), or a system
  node of its own. A device's ports are **groups**: a node's ports one way (and monitor or not;
  on a MIDI bridge, of one `client`). Each group has a `label` (its frame's name), a `role`
  (`port_role`: PLAYBACK, CAPTURE, MONITOR, INPUT, OUTPUT, MIDI, VIDEO: its jacks' colour) and a
  `kind` (`block_kind`: its node's kind, its frame's colour). Code that needs to know what a
  group *is* looks at `role` or `kind`, never at `label`. ENGINE colours its blocks and ports by
  the same two functions (ADR 0014). A node of more than two channels with a volume each is
  split by its channels' positions (`by_position`, ADR 0025): a group a `part` (MASTER, FRONT,
  REAR…), each its own frame; a frame is a node and a part (`face::sections`).
- **`ui/scene.rs`** is everything on the field without a window: devices and their places, cords
  and their physics, meters, cue sources, and the layout of the desk and the rack. The one light
  over all the devices (`light_layer`, `rack_light`) is a small picture stretched over them and
  laid on each device as it is drawn; no face has a light of its own. `--render` uses it too.
- **`ui/face.rs`** draws a device's face as SVG: plate, name, LCD, keys, frames, jacks. A frame
  is a node (`face::sections`: its groups side by side, a MON inside the input it copies).
  It computes the face's `Geometry` (where jacks, keys, knobs and each frame's name, a click on which opens ENGINE, are)
  for hit-testing.
  In the rack a device has two sides (ADR 0041, `face::Side`): `face::geometry` and `face::face`
  lay out the front without jacks and the rear on `face::rear_of` (the device without its
  front's controls), each as many units as the other (`Side::units`). `Scene.rear` says which
  shows (Tab, `Key::Rear`); `Scene::cords_shown` keeps cords off the front. What a side shows
  and calls things (ADR 0044): `face::shown` (a frame only with something on that side),
  `face::named` (a frame's name only where its device can have more), `face::vol` (no volumes
  laid out on the rear, `Device.rear`).
- **`ui/app.rs`** is the window: input, the top panel, drop-down lists (PROFILE, PORT),
  and switching between MIXER, RACK (its two views, rails and desk) and ENGINE.
- **`ui/engine.rs`** is ENGINE: the real graph (nodes, ports, links by driver), the inspector,
  and the diagnostics tables. The inspector (`insp_svg`, laid out by `IBody`) shows what
  `pw.rs` sends as it came: properties (`Event::Info`), info fields (`Event::Fields`), the
  registry's type and permissions (`Event::Object`) and params (`Event::Param`, a `PVal` tree),
  ADR 0024.
- **`ui/mixer.rs`** is MIXER: a module for each strip of the scene (a device's input or output,
  an app's; `mixer::role_of` says which groups are strips; a surround node's MASTER, its parts
  beside it in the same module while its SPLIT is lit, ADR 0026), drawn as one picture each on the
  painter's threads, the faders' caps, knobs, lit LEDs and numbers as small pictures over it. Its keys go through `Scene` (`reroute` for
  PLAY ON, `set_default`, `set_volume`, `set_channels`, `toggle_mute`).
- **`ui/panel.rs`** holds the top panel, the status bar and the amber lists; whether the panel
  is hidden (`panel::hidden`, the field's top `panel::top()`, ADR 0028).
- **`ui/cord.rs`** is the cords' physics (Verlet). **`ui/mesh.rs`** draws cords as GPU
  triangles, and **`ui/paint.rs`** draws them on the CPU for pictures only.
- **`ui/painter.rs`** draws pictures on threads, so a frame never waits. **`ui/gpu.rs`** puts
  textures and meshes on screen.
- Small helpers shared by the UI: `ui::inside` (a point in a rectangle), `ui::pixel`;
  `text::cut` (a text cut to n characters with "…"), `text::rgb` and `text::hex` (colours).
- WAVEMAKER, Patchcord's signal generator (ADR 0032): **`wave.rs`** is its sound (`Gen`: sine,
  square, saw, white and pink noise) and settings (`Shared`: FREQ, RANGE, WAVE as atomics),
  testable without PipeWire. `pw.rs` plays it in a `pw_stream` of its own (`Player::generator`,
  `Event::Wave` with the shared settings once its node has an id; its VOLUME and MUTE, from
  `Cmd::SetMix`, on the stream with `set_stream_mix`); `graph.rs` knows it by
  `patchcord.made` (`graph::is_wave`, `Group.wave`), `face.rs` lays out its block before its OUT
  (`GenGeo`, `gen_panel`, `gen_pic`), `scene.rs` sets it (`gen_at`, `set_wave_*`).
- **`dsp.rs`** is what the sounds Patchcord makes have in common (WAVEMAKER, AMBIENCE, NOTICE):
  their rate, a noise (`Rng`), pink noise (`Pink`), a one-pole filter (`Lp`).
- The vertical switches on the units' faces (RANGE, WAVE, SCENE, MODE, SOUND) are one
  `face::Lever`, each drawn its way by a `LeverLook`.
- AMBIENCE, Patchcord's background sounds (ADR 0034): **`ambience.rs`** is its sound (`Gen`: wind,
  sea, rain, a stream, fire, crickets, worked out from noise and random events, stereo) and
  settings (`Shared`: the scene, INTENSITY, TONE, WIDTH as atomics), testable without PipeWire.
  `pw.rs` plays it in a `Player` as WAVEMAKER's (`Player::generator`, `Event::Ambience`);
  `graph.rs` knows it by `patchcord.made` (`graph::is_ambience`, `Group.ambience`), `face.rs`
  lays out its block before its OUT (`AmbGeo`, `amb_panel`, `amb_pic`), `scene.rs` sets it
  (`amb_at`, `set_amb_scene`, `set_amb_knob`).
- ON AIR, a virtual input with push-to-talk (ADR 0036): **`onair.rs`** is when it is heard
  (`Gate`: MODE, its key, TALK, TAIL) and its NOTICE's sounds (`Click`, `SOUNDS`), testable without PipeWire;
  **`shortcuts.rs`** the desktop's global keys (the XDG portal GlobalShortcuts, on a thread of its
  own: a key's press and release). `pw.rs` makes its nodes on the server (`OnAir`: a virtual source,
  its gate `monitorMute`, and its input side, a recording stream in its link group so WirePlumber
  knows it as a filter, linked into it by `Scene::onair_inner`) and its NOTICE as a `Player`; both marked `patchcord.unit`, which
  `graph.rs` makes one device of (`graph::UNIT`, `Group.onair`; TX's inputs the input side's,
  `is_onair_in`); `face.rs` lays out its block
  after its IN and its key under the screen (`AirGeo`, `air_panel`, `air_pic`, `hotkey_pic`),
  `scene.rs` sets it (`air_at`, `air_key`, `air_talk`, `set_air_mode`, `set_air_tail`), `app.rs`
  asks the keys for each ON AIR (`sync_keys`, `keys_said`).
- DENOISE, an effect Patchcord runs (ADR 0030): **`denoise.rs`** is its sound (rnnoise through
  `nnnoiseless`, the gate, MIX) and what its face shows (the scope's points in a ring of atomics,
  the lamps' `verdict`, `learn`), testable without PipeWire. `pw.rs` makes its node with
  `pw_filter` through the C interface (`Effect`, as MIMIC's: its `process` on the real-time thread,
  `Event::Denoise` with the shared state once its node has an id; `Cmd::Destroy` lets it go).
  `graph.rs` knows it by `patchcord.made` (`graph::is_denoise`, `Group.denoise`), `face.rs` lays
  out and prints its block (`FxGeo`, `fx_panel`, `fx_keys_pic`, `fx_knobs_pic`), `scene.rs` draws its scope
  (`scope_layer`), its screen's lines (`fx_lines`) and runs LEARN (`learnt`).
- MIMIC, voice characters (ADR 0038): **`mimic.rs`** is its sound (`Dsp`: twenty characters in
  five groups, each a chain of filters, drive, delay, reverb and pitch, stereo, planar, nothing
  allocated as it runs; a change fades) and settings (`Shared`: GROUP, PRESET, AMOUNT, CHARACTER,
  MIX as atomics; `CHARACTERS`: what CHARACTER does for each), testable without PipeWire. `pw.rs`
  makes its node as DENOISE's (`Effect::mimic`, `Cmd::MakeMimic`, `Event::Mimic`); `graph.rs`
  knows it by `patchcord.made` (`graph::is_mimic`, `Group.mimic`), `face.rs` lays out its two
  pieces after its IN (`MimGeo`, `mim_panel`, `mim_pic`, `mim_knobs_pic`; its look, `Panel`, `inks`), `scene.rs` sets it
  (`mim_at`, `set_mim_group`, `set_mim_preset`, `set_mim_knob`). The filters, delay lines and
  reverb's combs it and AMBIENCE use are `dsp.rs`'s.
- The rack's free unit (ADR 0033): `Scene::place_rack` puts it after the last device
  (`Scene::slot`), `face::free_unit` draws it, its ADD DEVICE ▾ opens `panel::add_menu`
  (`App::adding`), whose rows (`panel::Unit`) make a WAVEMAKER, an AMBIENCE, a DENOISE, an ON AIR or a MIMIC.
- The units' looks (ADR 0030, 0038, 0040): `face::Panel` per unit (`MIMIC_PANEL`, `DENOISE_PANEL`,
  `WAVEMAKER_PANEL`, `AMBIENCE_PANEL`, `ONAIR_PANEL`, each from `LOOK`): its frames (`FrameLook`:
  light, raised, sunk, a cast `ridge`), its grille (`Grille`: `honeycomb`, slots, `diagonal`,
  `holes`, `louvres`, `bars`), its screen (`ScreenFrame`, `screen_of`, `lcd_ink`), a `badge`,
  DENOISE's `bezel_pic` and `raised_title`, a `texture`, walnut `cheeks`; what its frames are drawn
  in, `Inks` (`face::inks`), which the controls' pictures take (`gen_pic`, `amb_pic`, `air_pic`,
  `note_pic`, `mim_pic`, `mim_knobs_pic`, `fx_knobs_pic`, a VOLUME's `mix_pic`). A torn frame's edge
  stops short of its tear (`frame_part`, ADR 0031).
- The dark keys (ADR 0039): those under a screen are `face::DarkKey` (HIDE, PROFILE, PORT, REMOVE, an
  ON AIR's KEY; and ADD DEVICE ▾), each in its hole (`key_hole`, `key_face`, `dark_face`, `GKEY`); one
  held down is a picture over the face (`dark_key_pic`, `DevView::dark_held`, `Scene::slot_held`),
  found by `scene::dark_key_at`, done in `App::release` when let go over it (`Drag::DarkKey`,
  `Drag::AddKey`).
- In the rack, `face.rs` lays a face's frames out in pieces (`pieces`: sections and a unit's
  block): whole where they fit (`from_below`, `from_above`), torn over two units only where that
  takes fewer units (`torn_rows`), each part drawn with its torn edge (`frame_part`, `rip`,
  ADR 0031).
- **`config.rs`** holds settings and presets as text files in `~/.config/patchcord`.
- **`portal.rs`** asks the desktop's own file dialog where to save (the XDG Desktop Portal over
  D-Bus, `zbus`): SAVE REPORT, on a thread of its own (ADR 0027). Its `request` (a portal's call
  and its answer) serves `shortcuts.rs` too.
- **`lib.rs`** is the crate: `run` is the program (`main.rs`, the `patchcord` binary). The
  developer's tool is a binary of its own, `bin/patchcord-dev.rs`, built only with
  `--features dev` and never packaged (ADR 0043).
- **`shot.rs`** makes pictures without a window, for `patchcord-dev` (`--render`, `--record`,
  `--report`).
- **`report.rs`** reads a SAVE REPORT file back as PipeWire's events; `shot::from_report` draws
  its rack and MIXER (`patchcord-dev --report`). **`tools/report_graph.py`** draws one as a
  schematic (ADR 0018). Both read only the report.

## Checking a change

| What | How |
|---|---|
| Lint | `cargo clippy --all-targets` and `cargo clippy --all-targets --features dev` (both clean) |
| Tests | `cargo test` |
| The rack offline, no PipeWire | `PATCHCORD_PIC=out.png [PATCHCORD_PIC_SIZE=WxH] cargo test rack_picture -- --ignored` |
| The live graph as a picture | `patchcord-dev --render out.png [rack [rear]] …` (below). It starts level meters in PipeWire. |
| A user's report as pictures | `patchcord-dev --report REPORT.txt` (rack and MIXER), `python3 tools/report_graph.py REPORT.txt [OUT.svg\|OUT.png] [--meters]` (the graph) |
| Slow frames | `PATCHCORD_FRAMES=1 target/release/patchcord` |

## The developer's tool

`patchcord-dev` (ADR 0043) is not the user's: it is built with
`cargo build --release --features dev` (or `cargo run --release --features dev --bin
patchcord-dev -- …`), never packaged, and neither of its pictures changes anything in PipeWire.

- `patchcord-dev --render out.png [rack [rear]] [demo] [split] [hover | held] [save | presets |
  defaults | hidden] [profile[=NAME]] [port[=NAME]] [only=NAME,…] [size=WxH]` draws the current
  graph to a PNG without opening a window, with its live signal levels: in the rack (its front;
  `rear` from behind, its jacks and cords), with a few cords added to the picture only (`demo`,
  for screenshots), every stereo jack split, the pointer on a jack, a cord's end in the hand, a
  drop-down or a card's list open, only some devices, or at a given size (`PATCHCORD_SCALE` sets
  the scale, 1.5 by default).
- `patchcord-dev --render out.png engine [select=NODE|ID] [tab=server|top|issues|objects|metadata|events]
  [itab=info|conn|props|params|timing] [shut=bottom] [legend] [size=WxH] [report=FILE]` draws
  ENGINE the same way, after letting PipeWire's profiler run for two seconds (`report` also writes
  what SAVE REPORT would); MAC addresses in names are masked. `patchcord-dev --render out.png
  engine specimen` draws every kind of block, link and band ENGINE draws, from a made-up graph.
- `patchcord-dev --render out.png mixer [size=WxH]` draws MIXER, its meters measuring for a
  second.
- `patchcord-dev --record DIR` plays a short scripted session on the current graph and saves it
  as frames for the README's animation.
- `patchcord-dev --report REPORT.txt` draws a saved report's rack and MIXER as its sender's
  Patchcord showed them (`REPORT-rack.png`, `REPORT-mixer.png`).

Releases: see [RELEASING.md](RELEASING.md).
