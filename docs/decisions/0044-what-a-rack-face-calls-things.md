# What a rack face calls things

Status: accepted · 2026-12-02

## Context
With the rack's front and rear apart (ADR 0041) the front lost its jacks, and with them much of
what said what a control was: knobs no one could tell (VOLUME? GAIN?), frames with only a meter
(empty, SIG of what?), MIDI frames with nothing in them, a torn frame's second part with no name,
BYPASS running into VOICE into GROUP, and frames named three ways (TX, VOICE, RNNOISE). The rear
had a plate saying nothing a user needed.

## Decision
The rules of docs/design/naming (`names.py`; the front's variant A):

- **N1. A frame is named only where its device can have more than one**: a card (HEADPHONES,
  MIC), an app (INPUT, OUTPUT 1…), a surround node's parts, ON AIR (TX, NOTICE), anything
  PipeWire has (a MIDI bridge's clients too). A unit Patchcord makes of one frame (WAVEMAKER,
  DENOISE, MIMIC) has none: its plate says what it is (`face::named`). AMBIENCE's NATURE stays:
  it is its switch's heading. The same on the front and the rear.
- **N2. Every control says what it does, on its frame's band, over it**: VOLUME or GAIN, BAL
  (`MixGeo.heads`), and a unit's own (FREQ, RANGE, WAVE, NATURE, THRESHOLD, HOLD, GROUP, PRESET,
  AMOUNT, TAIL, MODE…). On the rack's front the band carries these only: **a frame's name is in a
  field inside it at its left** (`Geometry.names`; docs/design/naming, front-4, 2026-12-03),
  unfilled under the band, a word a line in the middle of its height, a rule in the frame's colour
  after it; its controls after the field. A NOTICE's field comes before its block.
- **N3. Every meter says which way the sound it measures goes**, on the band over it: IN on what
  comes in (a sink's, a recording's, an effect's input), OUT on what goes out. No SIG: one word
  for every meter.
- **N4. A side shows only what it has** (`face::shown`): jacks, a volume, a meter or a unit's
  block. A frame with only a meter is as narrow as its name and meter. MIDI is not on the front
  (its device shows its screen, which says MIDI); a surround node's MASTER (no ports) is not on the
  rear.
- **N5. A frame torn onto the next unit says its name once**, at its start: not again on its
  next part (it was, at first; one frame, one name).
- **N6. A key and text on a band never share room**: SPLIT at a frame's right end (the rear);
  MIMIC's BYPASS on the front at its band's right end, before OUT, its OUT section keeping room
  for it.
- **A device's tooltip is its full name only**: what it is and its state are on its screen.

## Rejected
- **Variant B** (a second, darker band under the name with every heading in it): drawn
  (`front-b.png`); A reads as gear does, each knob printed over.
- **VOLUME and BAL inside, the rest on the band** (the first code of A): two places for headings
  read patchy. **The name on the band with the headings** (`front-2.png`, coded a day): long names
  (Easy Effects' frames) spread the band and pushed the controls right. **All inside the frame**
  (`front-1.png`, coded a day and put back): the bands empty
  on units, their controls moved down for it. **No band** (`front-3.png`).
- **SIG on a meter alone in its frame**: SIG here, IN and OUT there read as two systems.
- **BYPASS at the band's left** (the mockup's): it covered the IN meter's label once labels were
  on the band.
- **A torn frame's name on every part**: two names read as two frames.
- **Frame names on every frame**, a unit's one too: RNNOISE, VOICE, TONE said nothing its plate
  didn't.

## Links
docs/design/naming (front-a.png, front-b.png, rear.png, rear-split.png); ADR 0041.
