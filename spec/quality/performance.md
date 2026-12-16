# Performance

How fast and how light Patchcord is. Each budget is a token (`tokens.md`), measured on a
named graph on the reference machine. What breaks a budget is found by measuring (P-7).

## GRAPH

### QUALITY-PERFORMANCE-GRAPH-01 — The test graphs

Budgets MUST be measured on two graphs kept with the tests, made up, with no private data
(P-6):
- `typical`, of `graph-typical`: as large as the largest graph seen, with groups, two
  drivers, a passive link and a node in error;
- `stress`, of `graph-stress`.

A third, `showcase`, made up likewise, MUST hold for the README's screenshots a case of every
kind the graph base has seen, each object with an id of its own that stays as cases are added,
so a screenshot taken again shows the same numbers. Budgets are not measured on it.

Acceptance: the maintainer's review of the three graphs and the scripts that make them
(`tools/graphs.py`, `tools/showcase.py`).

### QUALITY-PERFORMANCE-GRAPH-02 — The reference machine

Budgets MUST be met on the reference machine: a laptop of 2023 with an 8-core processor and
the GPU built into it (Vulkan), a 2560×1600 screen at scale 1.7, a Wayland session.
Elsewhere they are a guide.

Acceptance: the maintainer's review: each measurement names the machine it ran on.

## IDLE

### QUALITY-PERFORMANCE-IDLE-01 — Nothing changes, nothing is drawn

While the graph doesn't change and the user does nothing, Patchcord MUST NOT draw the window
again and MUST use at most `idle-cpu` of one core, averaged over `idle-span`; but for what
moves by itself while shown: a notice's ring as its time runs (UI-MESSAGES-TOAST-02), and
Under the hood's tab that updates by itself, drawn when it updates. With PW-TOP or PROBLEMS
shown, the profiler they listen to costs more than `idle-cpu` (UI-ENGINE-UTH-04): it is
measured with them closed.

Cases:
- a selection, the inspector open: the same;
- the window hidden or on another workspace: no drawn frame;
- Under the hood open on EVENTS: a drawn frame when an event comes, none between.

Acceptance: test `quality_performance_idle_01`, on `typical` and `stress`: no frame drawn,
nothing to wake for; the core used, test `quality_performance_idle_01_running`, on the live
graph.

## FRAME

### QUALITY-PERFORMANCE-FRAME-01 — Every drawn frame in time

While the user zooms, pans, drags, carries a link or resizes the window, every drawn frame MUST
be drawn within `frame-time`, with `text.hinting` as it is by default: hinted, a zoom step
MAY take longer (INTEGRATION-DESKTOP-FONTS-02).

Cases:
- `stress`, zoomed out to show it all;
- the window resized from its narrowest to the whole screen.

Acceptance: test `quality_performance_frame_01`.

### QUALITY-PERFORMANCE-FRAME-02 — In time on the software renderer

With no GPU, on the software renderer, 95 of every 100 drawn frames of FRAME-01 (their p95) MUST be
drawn within `frame-time-soft`, in a window of `soft-window`, with `render.smoothing` off;
smoothed, as Patchcord starts, within `frame-time-soft-smoothed`. The slowest few are left out:
the software renderer draws on the processor, shared with all the system runs, and one drawn frame
of a run is now and then twice as slow as the rest, whatever Patchcord does (measured on
`stress` with llvmpipe: 30 ms drawn frames one run, 63 ms the next, nothing changed). A user with no
GPU whose drawn frames are slow turns smoothing off (INTEGRATION-DESKTOP-RENDER-02).

Acceptance: test `quality_performance_frame_02`, on the software renderer, not smoothed and
smoothed.

## START

### QUALITY-PERFORMANCE-START-01 — Up quickly

From the start of Patchcord to the first drawn frame showing the graph MUST take at most
`start-time`, on `typical`.

Acceptance: test `quality_performance_start_01`.

## LAYOUT

### QUALITY-PERFORMANCE-LAYOUT-01 — Laid out quickly

Laying `stress` out afresh, its whole search, MUST take at most `layout-time` on the
reference machine.

Acceptance: test `quality_performance_layout_01`.

## MEMORY

### QUALITY-PERFORMANCE-MEMORY-01 — Little memory

Patchcord's own memory (anonymous, without the libraries it maps) MUST stay within
`memory-anon` on `stress`, with the inspector and Under the hood open.

Acceptance: test `quality_performance_memory_01`, reading `RssAnon` of the process.

### QUALITY-PERFORMANCE-MEMORY-02 — Memory doesn't creep

Over `drift-span` of the graph changing and the panels opening and closing, Patchcord's own
memory MUST grow by at most `memory-drift`.

Acceptance: test `quality_performance_memory_02`.

### QUALITY-PERFORMANCE-MEMORY-03 — Little GPU memory

The GPU memory Patchcord holds, VRAM and GTT together, MUST stay within `gpu-memory` on
`stress`.

Acceptance: test `quality_performance_memory_03`, reading the DRM `fdinfo` of the process; it
draws with no window, so it holds no swapchain, which a window's driver sizes as it will. By
hand: Patchcord full screen on the reference machine, its process's `drm-total-vram` and
`drm-total-gtt` in `fdinfo` read while it shows the graph: together within `gpu-memory`.
