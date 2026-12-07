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

- Engine toolbar.
- Cue in Engine: listening to a port (docs/vision.md).
- Rack, with meters: Patchcord's own meters, the links to them passive (`link.passive`);
  other programs' meters (`stream.monitor`). Until then a meter is laid out as any node.
- Mixer.
- The MESSAGES tab.
- Non-goals: what Patchcord doesn't do, and ideas weighed and turned down, with why.
- AppStream metainfo.
- Packaging.

## The repository

- README: what Patchcord is, how to build and run it.
- A generator for GitHub's social preview, drawn from Patchcord as it is.
- A GIF of Patchcord at work, at the top of the README.

## Engine layout

- Long Easy Effects chains are drawn very wide.
- Small chains could stand side by side instead of a row each.
- Two groups' frames in one column, one row apart, stand 6 px apart: `frame-clear` holds
  only against blocks.
- A node whose `node.link-group` is a list (in several groups): in no group until one is seen.

## Ideas
