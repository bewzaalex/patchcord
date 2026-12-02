# How programs like Patchcord are drawn, and how our stack compares

2026-12-02. What other patchbays and gear-looking audio programs are built with, and whether
Patchcord's stack is the right one for the look it has taken (looks of their own per unit, ADR
0030, 0038, 0040; the "at its best" mockup in docs/design/unit-skins).

## What others use

**Patchbays for PipeWire and JACK** (drawn as diagrams, not gear):

| Program | Stack |
|---|---|
| qpwgraph | C++, Qt (QGraphicsView), libpipewire |
| Helvum | Rust, GTK4, pipewire-rs |
| coppwr | Rust, egui |
| Patchage, Catia, Carla | GTK or Qt, mostly for JACK |

They need no photoreal faces, and draw with what their toolkit has.

**Gear-looking audio programs** (Reason's rack, VST/AU plug-ins, Bitwig, Ableton's devices): almost
always **baked pictures**. A panel is drawn once beforehand, in 3D or an image editor, its
shadows, glints and texture in it; a knob is a filmstrip, tens of frames of it turned, and the
program shows the one it is at. Little is drawn in code at run time, so the picture is rich and
cheap. Plug-ins: JUCE (C++) or iPlug2, vector drawing or image strips; Reason: bitmaps of its own.

**GPU toolkits** (Qt Quick, GTK4, Slint): a blurred shadow is an operation of theirs, done on the
GPU, nearly free.

## Ours

| Part | What it is | How it does |
|---|---|---|
| Language, sound | Rust, pipewire-rs, `pw_filter` for the effects (through the C interface) | Right: native, safe on the real-time thread, no layers between |
| Window, input | winit | Right for drawing of our own; its cost is menus, dialogs and text input made by us (some through the desktop's portals) |
| On screen | wgpu | Right: the GPU, and we already have it |
| Faces | SVG strings → resvg / tiny-skia on the CPU (the painter threads) → a texture | **The bottleneck** |

`PATCHCORD_FRAMES=1` shows it: the `faces` part 60 … 200 ms while a device appears or the scale
changes, the painter threads rasterizing SVG. This is why docs/principles.md says no blur in what
is drawn often: a blur on the CPU is dear; on the GPU it would be nearly free.

## What would be worth changing

Not the stack: Rust, PipeWire, winit and wgpu are the right choice. More of the work could go to
the GPU we already have:

1. **Moving parts as sprites.** A knob rasterized once at a scale, its pointer turned, a key's
   state, a lamp lit, composed on the GPU; now a knob is rasterized again whenever it moves. The
   most for smoothness.
2. **Shadows blurred by a shader on the GPU**: a layer of shadows, blurred by a cheap separable
   blur on wgpu. The "at its best" row of docs/design/unit-skins, without losing speed; the rule
   about blur could then be looked at again.
3. **Textures as tiles** (or a procedural shader), not thousands of SVG shapes: as the noise is
   (`assets/noise.png`), so hammertone and brushed aluminium.
4. **Later, if 1–3 aren't enough**: vello (linebender's GPU vector renderer, Rust on wgpu, blurred
   rounded rectangles as an operation of its own) for resvg / tiny-skia. A big change.

Before any of these: measure what takes the time (`PATCHCORD_FRAMES=1`), as docs/principles.md
asks. Items 1–3 are in docs/ROADMAP.md.

## Sources

The programs' own repositories and documentation (qpwgraph, Helvum, coppwr, Patchage, Carla), the
Rack Extension SDK (filmstrips), JUCE and iPlug2's documentation, vello's README. Known to the
author; not checked again on this date.
