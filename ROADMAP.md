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
- The MESSAGES tab.
- Non-goals: what Patchcord doesn't do, and ideas weighed and turned down, with why.
- AppStream metainfo.
- Packaging.

## The repository

- A generator for GitHub's social preview, drawn from Patchcord as it is.
- A GIF of Patchcord at work, at the top of the README.

## Engine layout

- Long Easy Effects chains are drawn very wide.
- Small chains could stand side by side instead of a row each.
- Two groups' frames in one column, one row apart, stand 6 px apart: `frame-clear` holds
  only against blocks.
- A node whose `node.link-group` is a list (in several groups): in no group until one is seen.

## Performance

- The software renderer, smoothed, takes up to 37.5 ms a frame on `stress`, over
  `frame-time-soft` (QUALITY-PERFORMANCE-FRAME-02). Measured on the GPU's frame test, what costs
  most each frame: Under the hood's OBJECTS rows built again (about 5.6 % of the time) and
  whether each element is dimmed (about 4 %). The looks table written again, the window
  picture's buffer made again and text measured without a cache cost under 1 % each.

## Ideas
