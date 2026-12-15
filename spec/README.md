# Specification

What Patchcord does and how it looks, written as requirements that can be checked. Code is
made from it (PROC-6); a change to it is a change to rules (PROC-1, PROC-2).

## Layout

- `model/` — how PipeWire's graph becomes what Patchcord shows: where a node comes from, what
  it is called, what it carries, which nodes belong together.
- `ui/` — what is on screen and how it looks.
- `behavior/` — what happens when the user acts, and when the graph changes.
- `integration/` — what Patchcord reads from PipeWire and WirePlumber, what it writes, and
  what it never touches; and how it works with the desktop: windows, scale, file dialogs,
  the clipboard, typing; and how it is packaged.
- `quality/` — how fast and how light Patchcord is: time, memory and load, each measured on
  a named graph.
- `tokens.md` — every number and colour: sizes, gaps, fonts, timings. A requirement names a
  token, never a bare number.

Each section of a file holds requirements of one or more topics; a requirement's ID names its
topic in one word (`NAME`, `ORIGIN`, …). Terms are used
as `docs/glossary.md` defines them.

## A requirement

The example below shows the form only; it is not a rule of Patchcord. The prefix `EXAMPLE`
is kept for it and is never a layer.

    ### EXAMPLE-FORM-LABEL-01 — A label fits its field

    A label MUST fit inside its field, at `label-size` from `tokens.md`.

    Cases:
    - the longest label the field can hold: it fits;
    - an empty label: the field stays.

    Acceptance: test `example_form_label_01`; reference `design/example/form/labels.png`,
    «long labels».

- **ID**: `LAYER-FILE-TOPIC-NN`, the path to the requirement: the folder (`MODEL`, `UI`,
  `BEHAVIOR`, `INTEGRATION`, `QUALITY`), the file without `.md`, the section's topic, and a
  two-digit number counted within the topic. A test is named the same, in lower case with `_`. An ID
  is never reused: a requirement removed keeps its number, marked *Removed* with the reason.
  When a file is renamed or moved, its IDs change with it, as a change to rules.
- **Title**: the rule in a few words.
- **Statement**: what is required of one thing, checked as one, with MUST, MUST NOT, SHOULD or
  MAY as in RFC 2119. Several MUSTs about one thing, such as how one part of the screen looks,
  MAY stand in one requirement; rules about two things are two requirements.
- **Cases**: examples of what it means, the edge cases first.
- **Acceptance**: how it is checked: a test, a reference image, or both. «On the test graphs»
  means `typical`, `stress` and `showcase` in `tests/graphs/`, made up as a real computer's
  graph is (P-6); «the largest test graph» is `stress`. A test that checks a rule's cases on
  small graphs of its own names no test graph. A requirement no
  one can check is not finished. A reference image is an approved mockup under `design/` at
  its specification file's own path (PROC-8): `spec/ui/engine.md`'s in `design/ui/engine/`,
  `spec/tokens.md`'s in `design/tokens/`. One sheet may show many requirements, so a requirement
  names the sheet and, in «», the panel on it that shows the case; a sheet that is one panel
  (an icon, the palette) is named alone.
  Where no program can check it (the desktop's own dialog, an input method, how sharp the
  screen shows it), it is checked by hand: `Acceptance: by hand:`, then the steps, each to be
  done as written, and what is seen when it holds. A check by hand is done before a release.
  What only a release can show is checked by the release workflow: `Acceptance: the release
  workflow`, then what it checks. What is a matter of judgement (a message's words, what a
  test graph holds) is the maintainer's: `Acceptance: the maintainer's review`, then of what.

## Non-goals

An area MAY end with what Patchcord does not do there, and why, so it isn't proposed again:
written once it is decided, not ahead.
