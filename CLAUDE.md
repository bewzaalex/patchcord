# Patchcord

A PipeWire patchbay for Linux, drawn as a rack of hardware: devices are gear with 6.3 mm jacks,
links are patch cords with physics.

## Where the project is (2026-12-03)

Patchcord starts again, **spec-driven**: the specifications are written first, then the code is
made from clearly stated rules. The first Patchcord (Rust: winit, wgpu, resvg, the `pipewire`
crate; up to 0.8.0, never released) is archived in **`old/`**: its code, ADRs, principles,
mockups, research and docs. `old/` is **read-only information**, not built or run: take what it
learned (decisions, findings tested live, what was rejected and why), never copy it as it is.
How the specifications are organised is being decided; nothing in the root is settled yet.

## Rules that always hold

- **Everything written into the repository is in English**: code, comments, commit messages,
  docs, specifications, ADRs, mockups and their text, issues and release notes. Conversation
  with the maintainer may be in another language; what lands in the repo is not.
- Tests and checks must not change the live audio graph (no test sinks or links) unless the
  person asks.
- The first Patchcord's principles (`old/docs/principles.md`) stand as reference until new ones
  are written.
