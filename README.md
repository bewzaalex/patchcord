# Patchcord

A PipeWire patchbay for Linux: see what is linked to what in PipeWire, and change it.

Patchcord is being built again from its specification. Today it has one view, **Engine**:
PipeWire's graph as a block diagram of every node with ports, its ports and its links, linked
by hand, with everything else PipeWire knows a panel away. The other views, Mixer and Rack,
are planned ([docs/vision.md](docs/vision.md)). There is no release of it yet.

![Engine: chains of nodes laid out left to right, groups in dashed frames](docs/screenshots/engine.png)

## What it does

- Shows every node that has ports, every port and every link, live, as PipeWire reports them:
  audio, MIDI and video, laid out so sound goes from left to right.
- Links two ports by dragging from one to the other; moves an end of a link the same way;
  takes a link away with Delete. Every change can be undone (Ctrl+Z) and done again
  (Ctrl+Shift+Z).
- Finds a node by what its block shows (Ctrl+F).
- The inspector (I): everything PipeWire gives for the selected node, port or link, as
  PipeWire spells it.
- Under the hood (U): every other object PipeWire has, its load (as `pw-top`), problems and
  events.
- Devices (D): every sound device's profile, its routes and the default input and output, seen
  at once and chosen there.
- Says what it only infers, and from what: a node's origin, how sound goes inside a group.

![A node selected, its links yellow; the inspector beside the graph](docs/screenshots/inspector.png)

![Under the hood: every object PipeWire has](docs/screenshots/under-the-hood.png)

It shows only what PipeWire reports, and never passes sound inside itself: every way sound
goes is a link you can see ([docs/principles.md](docs/principles.md)).

## Keys

| Key | What it does |
|---|---|
| Ctrl+F | find a node |
| Esc | clear the selection; close the find field or a list in Devices; drop a carried link |
| Delete | take the selected link away |
| Ctrl+Z / Ctrl+Shift+Z | undo / do again |
| A | lay the graph out afresh |
| F | fit the whole graph in the window |
| Ctrl+0 | zoom 100 % |
| Ctrl+= / Ctrl+- | zoom in / out |
| I | the inspector, on and off |
| U | Under the hood, on and off |
| D | Devices, on and off |
| Ctrl+Q | quit |

All of them: [spec/behavior/keys.md](spec/behavior/keys.md).

## What it needs

- Linux with PipeWire, on a Wayland desktop.
- A GPU with Vulkan; where there is none, OpenGL; where there is no GPU, a software renderer.

## Building

You need Rust 1.93 or later, PipeWire's development headers, libclang and pkg-config. On
Debian or Ubuntu:

```sh
sudo apt install libpipewire-0.3-dev libclang-dev pkg-config
```

Then:

```sh
cargo run --release
```

Tests: `cargo test`. Some tests need a running PipeWire or a GPU and are left out unless asked
for with `--ignored`; those that change the live audio graph say so.

## Settings

Settings are read from `~/.config/patchcord/config.toml`; what Patchcord keeps between runs (a
panel on or off, its size) is in `~/.local/state/patchcord/state.toml`
([spec/behavior/config.md](spec/behavior/config.md)).

## Screenshots

The screenshots are drawn without a window, by Patchcord's own renderer, from a made-up graph
kept in the repository, so they can be taken again as Patchcord changes:

```sh
python3 tools/showcase.py      # the graph: tests/graphs/showcase.json
python3 tools/screenshots.py   # the pictures: docs/screenshots/
python3 tools/social_preview.py  # GitHub's social preview: docs/social-preview.png
```

## How it is made

Every change starts in the specification, then the code follows it, naming the requirements it
meets:

- [docs/process.md](docs/process.md): how the rules are made and changed;
- [docs/principles.md](docs/principles.md), [docs/vision.md](docs/vision.md),
  [docs/glossary.md](docs/glossary.md);
- [spec/](spec/README.md): the requirements, each with how it is checked;
- [design/](design/): the approved mockups.

## Licence

MIT: see [LICENSE](LICENSE).
