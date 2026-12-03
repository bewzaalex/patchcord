# A paint for each kind of unit Patchcord makes

Status: superseded by 0030 (DENOISE), 0038 (MIMIC), 0040 (WAVEMAKER, AMBIENCE, ON AIR): each unit a look
of its own, its own paint in it · 2026-11-30 · adds to ADR 0014's paints

## Context
A device's paint says who owns it (ADR 0014): hardware navy, a program black, PipeWire's own
olive. The units Patchcord makes (WAVEMAKER, AMBIENCE, DENOISE, ON AIR) wore a program's black, so
among the apps they were hard to find in the rack, and one couldn't be told from another at a
glance.

## Decision
- **Each kind of unit a paint of its own**, chosen against its frames' colours (the bands and the
  jacks stand out, all of it goes together) and apart from the three paints there are, the light
  print kept (#d5d7d9), five tried for each (docs/design/unit-paint):
  - WAVEMAKER **slate** #3a3f46 (its TONE frame a playback stream's brown; a look of its own since
    2026-12-02, ADR 0040);
  - AMBIENCE **dusk** #2c2540 (its NATURE frame brown; a look of its own since 2026-12-02, ADR 0040);
  - DENOISE **petrol** #1a3340 (its RNNOISE frame a recording stream's green; a look of its own
    since 2026-12-02, gunmetal, ADR 0030);
  - ON AIR **maroon** #3d1a1c (its TX frame a virtual source's blue, its NOTICE brown; a look of its
    own since 2026-12-02, ADR 0040).
- `graph::Finish` has a paint each (`Wavemaker`, `Ambience`, `Denoise`, `OnAir`), set by the
  node's `patchcord.made`; `face::fin` holds their colours, MIXER's modules wear them too.
  ARRANGE puts them after PipeWire's own.

## Rejected
- Keeping a program's black: the units lost among the apps.
- One paint for all of Patchcord's units: one couldn't be told from another.
- Brown paints under the brown frames, greens near PipeWire's olive, blues near hardware's navy.

## Links
Code: `graph::Finish`, `face::fin`, `scene.rs` (ARRANGE's order). docs/design/unit-paint, ADR 0014.
