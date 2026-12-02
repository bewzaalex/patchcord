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
- **N2. Every control says what it does.** On the front each knob's name is over it inside its
  frame: VOLUME or GAIN, BAL (`MixGeo.heads`, the knobs 4 lower for it); a unit's controls keep
  their headings on its band (FREQ, RANGE, TAIL…).
- **N3. Every meter says what it measures**, on the band over it: IN or OUT in a frame of more
  than one section (an effect's, ON AIR's TX), SIG in one of one. Where it would run into the
  frame's name it goes a little right; past that, none.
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
- **Meter labels inside the frame, as the mockup drew them**: the meters reach up to the band in
  the code; on the band over each meter they say the same.
- **BYPASS at the band's left** (the mockup's): it covered the IN meter's label once labels were
  on the band.
- **A torn frame's name on every part**: two names read as two frames.
- **Frame names on every frame**, a unit's one too: RNNOISE, VOICE, TONE said nothing its plate
  didn't.

## Links
docs/design/naming (front-a.png, front-b.png, rear.png, rear-split.png); ADR 0041.
