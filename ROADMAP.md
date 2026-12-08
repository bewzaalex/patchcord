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
- Packaging, decided so far (2026-12-08):
  - Native packages, built in containers by each distribution's own compiler and libraries,
    nothing of ours carried: `.deb` for every Ubuntu LTS still supported (22.04 left out for
    now: PipeWire 0.3.48, too old for the pipewire crate 0.10) and Debian stable; `.rpm` for
    every Fedora still supported. A PKGBUILD for Arch. A Flatpak for every other.
  - Built and handed out with every release, by CI on its tag.
  - The list is the CI workflow's matrix itself: a row a release, its image, its format, when
    its support ends as the distribution announces it, and where it needs them, its
    compiler's command names. 22.04 a comment there, with why. No script beside it: the
    workflow's steps install what `debian/control` and the `.spec` ask (the compiler as
    alternatives, `cargo-web | cargo-1.97 | cargo (>= 1.93)`), then `dpkg-buildpackage` or
    `rpmbuild`.
  - A release stops when a release in the matrix is past its support's end. A new release of a
    distribution is added by hand.
  - Checked by building in containers here (2026-12-08): Ubuntu 24.04 with `rustc-1.97` (and
    `RUSTDOC=rustdoc-1.97`, or doctests take 1.75), 26.04 (1.93), Debian 13 with `rustc-web`
    (1.96; its `rustc` 1.85 can't), Fedora 42–45 (1.95–1.100): built, tests pass. Ubuntu 22.04
    doesn't build (`libspa` 0.10 against PipeWire 0.3.48). `rust-version` can come down to 1.93;
    cargo 1.100 warns `serde` is an unused dependency.
  - Crates vendored (decided 2026-12-08): the release's first job, with the network, runs
    `cargo vendor --locked vendor` and packs the source, `vendor/` and its
    `.cargo/config.toml` as `patchcord-X.Y.Z.tar.xz`, put on the release; every package is built
    from it with `cargo build --release --offline --frozen`, no network. Tried here: 300
    crates, 471 MB unpacked (238 MB of it Windows crates, kept: no filtering tool), 47 MB
    packed; built in `fedora:45` with the network cut. Licences of the crates listed from
    `cargo metadata` for `debian/copyright` and the `.spec`'s `License:`.
  - What a package holds (decided 2026-12-08): `/usr/bin/patchcord`; the `.desktop` and the
    SVG icon from `assets/`; the metainfo once written; a short man page, `patchcord.1`
    (starting it, its keys, its files); Patchcord's licence, the fonts' OFL licences, the
    README. Depends on what it opens itself, which the tools don't see: `libwayland-client`,
    `libwayland-egl`, `libxkbcommon` (winit), `libvulkan`, `libEGL` (wgpu); recommends a Vulkan
    driver (Mesa's, or the user's own) and the `pipewire` server. Wayland only, as now, said so
    in the package's description and the metainfo.
  - To decide: the fonts (Inter, JetBrains Mono) built into the binary as now, their OFL
    licences shipped beside it, or always the system's own, the packages depending on
    the distribution's font packages.
  - Decided 2026-12-08: a package named `patchcord`, versioned `X.Y.Z-1` (the package's own
    revision after the dash); built for amd64 and arm64, arm64 natively on GitHub's arm64
    runners (not tried yet: no arm64 machine here); handed out as files on the GitHub
    Release, no apt or dnf repository; the PKGBUILD and the Flatpak built and put on the
    release too, not published to the AUR or Flathub for now.
  - Before a release, by hand in a virtual machine of each: the package installed into a real
    desktop, the checks by hand of the specification.

## The repository

- A GIF of Patchcord at work, at the top of the README.

## Engine layout

- Long Easy Effects chains are drawn very wide.
- Small chains could stand side by side instead of a row each.
- Two groups' frames in one column, one row apart, stand 6 px apart: `frame-clear` holds
  only against blocks.
- A node whose `node.link-group` is a list (in several groups): in no group until one is seen.

## Engine, from use (2026-12)

- Find goes through the graph's matches from top to bottom; its order to be looked at again.
- The find field stops taking keys when something else is clicked.
- Under the hood's OBJECTS: choosing groups of objects.
- EVENTS shown so they read plainly: what they say now is hard to follow.
- Many events at Patchcord's start.
- Find and filter in Under the hood and in the inspector.
- Copying text from Under the hood and from the inspector.
- The background with a glow.
- A way to hide a panel.
- A filter for the graph: choosing which nodes it shows. P-1 has Engine leave out nothing, so
  how it stays honest (what is hidden, and that it is) to be settled first.

## Performance

- The software renderer, smoothed, takes up to 37.5 ms a frame on `stress`, over
  `frame-time-soft` (QUALITY-PERFORMANCE-FRAME-02). Measured on the GPU's frame test, what costs
  most each frame: Under the hood's OBJECTS rows built again (about 5.6 % of the time) and
  whether each element is dimmed (about 4 %). The looks table written again, the window
  picture's buffer made again and text measured without a cache cost under 1 % each.

## Put off from the review (2026-12)

- A test of INTEGRATION-PIPEWIRE-READ-02 as it happens: it needs a live PipeWire whose node
  moves to another driver without telling; only the reading's diff is tested now.
- A value nested very deep in what a client gives PipeWire (metadata, a parameter) is read by
  recursion with no limit, and could overflow the PipeWire thread's stack.
- The channel from the PipeWire thread to the window has no bound: a window that stalls while
  the graph keeps changing lets it grow.
- 1:1 (`View::actual_size`) sometimes gives a zoom of 0.99999994, not exactly 1.
- Fit on a graph too wide even at `zoom-min` keeps it centred, cutting its left: its first
  column and «not linked» out of sight. A graph too tall keeps its top.
- The find field draws its magnifier itself, its line 1.3 wide where the toolbar's icons have
  1.4: one drawing for both would change its look a little.

## Ideas
