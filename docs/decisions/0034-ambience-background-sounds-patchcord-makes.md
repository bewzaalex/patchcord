# AMBIENCE: background sounds Patchcord makes

Status: accepted · 2026-11-30

## Context
WAVEMAKER (ADR 0032) plays white and pink noise, but a background to work, rest or record to is
wanted too: wind, the sea, rain. Natural sounds are themselves mostly filtered noise and random
events, so they can be worked out as they play, without samples (as Andy Farnell's *Designing
Sound* does): nothing to ship or install, and every knob is real. The scenes that come out
convincing were chosen: WIND, SEA, RAIN, STREAM, FIRE, CRICKETS. A street, a café, a crowd need
voices and sounds one knows (steps, horns): without samples they come out a hum, so they were left
out. A background sound wants two sides apart: a mono rain sounds like a radio.

## Decision
- **A device of its own, AMBIENCE**, not more positions on WAVEMAKER's WAVE: its knobs aren't a
  pitch's. ADD DEVICE ▾ on the rack's free unit makes one (ADR 0033), as WAVEMAKER.
- **Its own sound, in Patchcord's process**: a `pw_stream` of its own (`Stream/Output/Audio`),
  **stereo** (FL, FR), 48 kHz, `patchcord.ambience.N`, Ambience (Ambience 2…), marked
  `patchcord.made` = ambience, linked by WirePlumber to the default output and muted as it
  comes (ADR 0035; it came linked nowhere for a day), WirePlumber not giving it back a volume or
  a target it remembers. The same `Player` in `pw.rs` as WAVEMAKER's. Its VOLUME, BAL and MUTE are
  PipeWire's, set on the stream (ADR 0032: a set_param from Patchcord's own proxy to its own node
  isn't applied); it starts at 50% and muted. It lives while Patchcord runs.
- **Its sound** (`ambience.rs`), each side on its own noise:
  - WIND: pink noise through a band-pass whose pitch, loudness and sharpness gusts wander, a low
    rumble under it;
  - SEA: waves, each swelling and breaking over 6–14 s, the roar opening as it breaks, the foam's
    hiss on its crest;
  - RAIN: a soft hiss, and drops: short rings at random, up to some 1600 a second a side;
  - STREAM: a low wash, and bubbles: short rings that rise as they close;
  - FIRE: a low roar that flickers, a hiss, and crackles, now and then a pop;
  - CRICKETS: one to twelve, each its own pitch, chirp and place between the sides, over a quiet
    night.
  The scenes are levelled to about −24 dBFS RMS as they start (the crickets lower), never past
  full scale (rounded off over 0.8). A scene switched fades out over 20 ms and the next in over
  50 ms; a knob's turn goes over some ms. Its settings come in as atomics, its voices are a fixed
  pool: nothing allocates, locks or waits on the real-time thread.
- **Its face** (docs/design/ambience, `a.png`): black (Patchcord's node) (a look of its own since 2026-12-02, ADR 0040), GENERATOR on its screen,
  its frame a playback stream's brown, named NATURE (not AMBIENCE again):
  - the scene on a vertical switch, as WAVEMAKER's WAVE: six positions, each named with a little
    picture of it beside it, the one it is at lit;
  - INTENSITY (LOW … HIGH: a breeze … a gale, a drizzle … a downpour, a few crickets … a field of
    them), TONE (FAR … NEAR: darker or brighter), WIDTH (MONO … WIDE: how far apart the sides
    are), the big knobs, their names on the band, their ends round them, what they are at under
    them; a double click: as they start;
  - then its OUT as any stereo stream's: one jack (OUT), VOLUME · BAL, SPLIT and MUTE, SIG;
  - its screen, by ADR 0005's rules: GENERATOR and its state; STEREO · SEA; its links. While set:
    NATURE · SCENE / RAIN, NATURE · INTENSITY / 60%.
  - REMOVE under the screen.

## Rejected
- More positions on WAVEMAKER's WAVE: knobs that aren't a pitch's, and mono.
- Mono: a background without width.
- A street, a café, a crowd: without samples, a hum.
- The scene on six lit keys (`b.png`) or a rotary switch (`c.png`): the vertical switch is the
  same make as WAVEMAKER's, its pictures say what each is.
- A sample of the user's own, mixed in (`d.png`: a SAMPLE block and MIX in the same frame; `e.png`:
  a LOOPER of its own, patched with AMBIENCE into the same input): not decided yet (ROADMAP).

## Links
Code: `ambience.rs` (`Shared`, `Gen`, `SCENES`, `KNOBS`), `pw.rs` (`Player::generator`,
`Cmd::MakeAmbience`, `Event::Ambience`, `set_stream_mix`), `graph::is_ambience`, `Group.ambience`,
`face::AmbGeo`, `amb_panel`, `amb_pic`, `scene.rs` (`amb_at`, `set_amb_scene`, `set_amb_knob`),
`panel::Unit::Ambience`; tests in `ambience.rs`, `an_ambience_is_a_unit_of_its_own`; the rack's
picture with `PATCHCORD_PIC_AMBIENCE=1`.
docs/design/ambience, ADR 0032, ADR 0033, ADR 0005.
