# 0001 — The stack

Status: accepted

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

### Step 2, measured

Each candidate drew Engine from the same laid-out scene (blocks, ports, links, frames, the
text in them), the find field typed in Cyrillic, a button that opens the desktop's file
dialog, and a rack lit by one shader that stretches from 1U to 1U+ with a knob that turns and
a cord that casts a shadow. A run of 20 s zoomed out, panned, selected four blocks a second,
typed into the find field and stretched the rack, then rested 10 s. Each run three times on
the reference machine, on the GPU and on lavapipe; the median. The find field in Cyrillic and
the file dialog were checked by hand.

D2 was left by the maintainer before step 2: Engine in Qt needs an item of its own written
in C++, and then D2 is three languages for nothing.

On `stress` (frames as average / 95th percentile):

| | A | B | D1 | Budget |
|---|---|---|---|---|
| Zoom, GPU | 12 / 13 ms | 12 / 14 ms | ~0 ms ¹ | `frame-time` |
| Select, GPU | 1.7 / 2 ms | 11 / 12 ms | 8 / 17 ms | `frame-time` |
| Pan, lavapipe | 20 / 24 ms | 59 / 89 ms | 15 / 19 ms ¹ | `frame-time-soft` |
| Select, lavapipe | 25 / 26 ms | 215 / 223 ms | 30 / 37 ms ¹ | `frame-time-soft` |
| Own memory, GPU | 26 MB | 35 MB | 94 MB | `memory-anon` |
| Own memory, lavapipe | 58 MB | 150 MB | 117 MB | `memory-anon` |
| GPU memory | 100 MB | 343 MB | 168 MB | `gpu-memory` |

1. Qt reports its render thread's time, which on Vulkan doesn't wait for the GPU.

On `typical` all three kept the frame budgets, B's own memory on lavapipe aside (223 MB). The
first frame came in 105–290 ms, every one at rest took 0–0.1 % of a core.

- **A** kept every budget. Its geometry goes to the GPU once with no copy kept, each vertex
  saying only whose it is; the selection rewrites a small table of colours and dashes; text
  out of the window isn't prepared.
- **B is left**: fast on a GPU only with Skia's cache of 256 MB, over `gpu-memory`; on
  lavapipe its anti-aliased curves miss `frame-time-soft` several times over.
- **D1 is left**: with an item of QML for each block, port and link, `stress` took 176–276 MB
  and selecting took up to 220 ms; Qt 6.11's curve renderer with dashes grew to 5 GB on each
  selection. Written again as one item of its own in C++, it still holds a copy of all the
  geometry in memory, over `memory-anon` and `gpu-memory`.

These were made by one hand with like effort, each made faster until the next step would have
been a renderer of its own inside it. That a better B or D1 can't be made is not shown.

## Decision

**A: Rust, `wgpu`, a renderer of its own.** It is the only option that kept every budget on
both graphs, on a GPU and on lavapipe, and it leaves the light of the views to come entirely
in Patchcord's hands. With no GPU, it draws through Vulkan on lavapipe.

How Engine is drawn follows the prototype: geometry sent once, a table of looks the selection
rewrites, dashes cut in the shader. Each library it uses is agreed on its own (PROC-5).

## Consequences

- Every control is Patchcord's own to write: the text field and its input method, scrolling,
  tables, the clipboard's use, and in time what screen readers need.
- Text is shaped by HarfBuzz through `cosmic-text`, with the system's fonts behind Patchcord's
  own for what they lack.
- `wgpu` must be told to save memory (`MemoryHints::MemoryUsage`); its default holds 226 MB.
- Zooming draws the text again at each new size; on `stress` it is the frame nearest the
  budget (12 / 13 ms on a GPU).
- The prototype brought 183 crates and a program of 14 MB; the real one is to be measured
  again (QUALITY-PERFORMANCE-*).
- One language, Rust, for all of Patchcord's code (CODE-1).
