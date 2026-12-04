# 0001 — The stack

Status: proposed

## Question

What Patchcord is written in, and what it draws with. Engine is the simplest view; the views
to come draw equipment, with light on it, at any width (a rackmount 1U wide may grow to
1U+), so no stock look and no pictures rendered beforehand.

The answer must meet:

- the budgets: QUALITY-PERFORMANCE-*;
- the desktop: INTEGRATION-DESKTOP-*, the software renderer among them;
- criteria of its own:
  1. every control is Patchcord's own: nothing in a stock look;
  2. shapes, shadows, transparency, light and text are drawn on the GPU, and the same
     shaders run on the software renderer;
  3. a picture can be drawn with no window, to a PNG: for the tests against reference
     images, and for the mockups of what SVG can't show (light);
  4. a free licence that lets Patchcord stay MIT;
  5. it builds into deb, rpm and Flatpak;
  6. the code it leads to keeps to CODE-1.

Where several meet them all, the choice is by, in order: what was measured, how mature and
kept up it is, how much it leaves for Patchcord to write, how many dependencies it brings,
the size of the program and the time to build it.

## Options

What is written here before measuring is what the projects say of themselves, not yet
checked.

- **A. Rust, `wgpu`, a renderer of its own.** Shapes, shadows and frames worked out in
  shaders; text through `cosmic-text`. All in Patchcord's hands; the most to write: text
  fields, scrolling, tables.
- **B. Rust, Skia on the GPU (`skia-safe`).** Mature 2D: shadows, blur, paths, text on the
  GPU. A large dependency, a long build; light still needs shaders of its own.
- **C. Rust, Vello, passes of its own for light.** Vector drawing on the GPU through compute
  shaders. Young; whether compute shaders run on the software renderer is to be measured.
- **D1. C++, Qt 6 Quick and Quick 3D.** A scene on the GPU (RHI: Vulkan, OpenGL); Wayland,
  scale, input methods, clipboard and portals ready; controls of its own in QML; light
  through shader effects and Quick 3D. Qt Quick's `software` mode drops shaders, so the
  software renderer is RHI on OpenGL's `llvmpipe`. The QML engine costs memory.
- **D2. Rust and Qt 6 Quick through `cxx-qt`.** As D1, with Patchcord's logic in Rust: two
  languages and a bridge between them.

How they are measured, in two steps:

1. The riskiest first, for each: a lit panel (one shader) on the software renderer, its
   frame time against `frame-time-soft`; the program's own memory at rest against
   `memory-anon`. One that fails is left.
2. The rest get the whole prototype: Engine on `typical` and `stress` (zoom, pan, select,
   the find field typed in Cyrillic), a lit rackmount with a knob and a cord that stretches
   from 1U to 1U+, a file dialog, the same on the software renderer; every budget measured,
   and the size of the program and the time to build it.

Prototypes are kept in `research/`, not in the repository.

### Step 1, measured

One shader lit the whole window (1920×1080 pixels), worked out per pixel with nothing
cached: plates, knobs, jacks, screws, a soft shadow; the rackmounts stretching for 10 s,
60 frames a second, then 10 s at rest. Each run three times on the reference machine; the
median. With no GPU, Patchcord is to draw through Vulkan on lavapipe; OpenGL on llvmpipe
is the fallback.

| | Frame, GPU | Frame, lavapipe | CPU animating, lavapipe | Own memory, lavapipe | GPU memory |
|---|---|---|---|---|---|
| A | 2.0 ms | 5.8 ms | 357 % | 19 MB | 46 MB ¹ |
| B | 1.7 ms | 5.4 ms | 463 % | 19 MB | 29 MB |
| C | 2.1 ms | 13.1 ms | 715 % | 81–125 MB | 260–291 MB |
| D1, D2 | — ² | — ² | 288 % | 26 MB | 51 MB ³ |

1. Only with `wgpu`'s `MemoryHints::MemoryUsage`; with its default, 226 MB.
2. Qt reports only its render thread's time, which on Vulkan doesn't wait for the GPU;
   the CPU taken while animating compares them instead.
3. Through OpenGL; through Vulkan, 134 MB. On a GPU, Qt is to draw through OpenGL.

At rest, every one took 0–0.1 % of a core. On OpenGL's llvmpipe every one took two to
three times the own memory it took on lavapipe.

B draws through Skia, but Skia leaves the window to the program: on Vulkan, the device and
the swapchain are made by another library (`vulkano` in the prototype).

- **C is left**: over `gpu-memory` on every run on a GPU, over `memory-anon` on lavapipe.
- **A, B, D1 and D2** go to step 2. D1 and D2 measured the same to a tenth: the bridge costs
  nothing at run time; they differ in the code only.

## Decision

To be written once measured.

## Consequences

To be written with the decision.
