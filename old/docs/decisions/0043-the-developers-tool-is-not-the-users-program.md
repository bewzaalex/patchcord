# The developer's tool is not the user's program

Status: accepted · 2026-12-02

## Context
`patchcord` took `--render`, `--record` and `--report`: pictures of the live graph without a
window (the README's screenshots and animation, checking how things are drawn) and a user's
report drawn as their Patchcord drew it. They are the maintainer's, not the user's, yet every
user got them in the program, the README told them about them, and their code shipped in every
package.

## Decision
- **The crate is a library and two binaries.** `src/lib.rs` holds the code (`run` is the
  program); `src/main.rs` is `patchcord`, the user's, which only runs it and takes no options.
- **`patchcord-dev`** (`src/bin/patchcord-dev.rs`) is the developer's tool: `--render`, `--record`,
  `--report`, as before. It is built only with `--features dev` (`required-features`), so a plain
  `cargo build`, the release workflow, the .deb, .rpm, tarball and Flatpak never build or ship it.
- **The README speaks to users**: what the developer's tool does is in docs/architecture.md, its
  use for releases in docs/RELEASING.md. What a user turns on to report a problem stays in the
  README (`PATCHCORD_DEBUG`, `PATCHCORD_FRAMES`, SAVE REPORT).
- **Checking how things are drawn** without PipeWire is done by tests (`rack_picture` and the
  like, `#[ignore]`), which are never in a binary.
- Checks: `cargo clippy --all-targets` and `cargo clippy --all-targets --features dev`.

## Rejected
- **The options in `patchcord` behind a cargo feature** (`#[cfg(feature = "dev")]` in its
  argument parsing): one binary that is two programs depending on how it was built.
- **Keeping them in the user's program, undocumented**: still shipped, and found by whoever reads
  the code.

## Links
ADR 0018 (reports drawn back), docs/architecture.md (The developer's tool), docs/RELEASING.md.
