# Specification

What Patchcord does and how it looks, written as requirements that can be checked. Code is
made from it (PROC-6); a change to it is a change to rules (PROC-1, PROC-2).

## Layout

- `model/` — how PipeWire's graph becomes what Patchcord shows: which objects become which
  devices, frames and ports.
- `ui/` — what is on screen and how it looks.
- `behavior/` — what happens when the user acts, and when the graph changes.
- `integration/` — what Patchcord reads from PipeWire and WirePlumber, what it writes, and
  what it never touches.
- `tokens.md` — every number and colour: sizes, gaps, fonts, timings. A requirement names a
  token, never a bare number.

Each file covers one area and has its own ID prefix (`FRAME`, `JACK`, `CORD`, …). Terms are
used as `docs/glossary.md` defines them.

## A requirement

The example below shows the form only; it is not a rule of Patchcord. The prefix `EXAMPLE`
is kept for it and is never an area.

    ### EXAMPLE-1 — A label fits its field

    A label MUST fit inside its field, at `label-size` from `tokens.md`.

    Cases:
    - the longest label the field can hold: it fits;
    - an empty label: the field stays.

    Acceptance: test `example_1`; reference image `design/ui/example-1.png`.

- **ID**: the area's prefix and a number. An ID is never reused: a requirement removed keeps
  its number, marked *Removed* with the reason.
- **Title**: the rule in a few words.
- **Statement**: one rule that can be checked, with MUST, MUST NOT, SHOULD or MAY as in
  RFC 2119. Two rules are two requirements.
- **Cases**: examples of what it means, the edge cases first.
- **Acceptance**: how it is checked: a test, a reference image, or both. A requirement no
  one can check is not finished.

## Non-goals

Each area ends with what Patchcord does not do there, and why, so it isn't proposed again.
