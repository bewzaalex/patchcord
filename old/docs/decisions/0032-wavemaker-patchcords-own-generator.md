# WAVEMAKER: Patchcord's own signal generator

Status: accepted · 2026-11-30 · supersedes ADR 0029's test tone (PipeWire's `audiotestsrc`)

## Context
The test tone (ADR 0029) was PipeWire's `audiotestsrc`, made by its server, lingering after
Patchcord closed. Its weak points:
- PipeWire's stock config has `audiotestsrc` switched off: it worked only after a line in the
  user's config and a restart of PipeWire;
- it plays a sine only (its `waveType` is kept but never used), and is stereo whatever is asked;
- it was a path of its own (made by the server, its frequency through its props), apart from
  DENOISE (ADR 0030), Patchcord's own node.

With DENOISE Patchcord makes sound itself; the generator can too, the same way, and simpler.

## Decision
- **Its own sound, in Patchcord's process**: a `pw_stream` of its own (`Stream/Output/Audio`),
  stereo, the same in both sides (2026-11-30: mono first; WirePlumber spread its one port over a
  stereo output's two with one volume for both, so it had no BAL), 48 kHz (PipeWire resamples it to
  the graph's rate), `patchcord.wavemaker.N`, Wavemaker
  (Wavemaker 2…), marked `patchcord.made` = wavemaker, linked by WirePlumber to the default output and muted
  as it comes (ADR 0035; it came linked nowhere before), WirePlumber not giving
  it back a volume or a target it remembers (`state.restore-props`, `state.restore-target`
  false). Nothing in PipeWire's config.
- **Its VOLUME and MUTE are PipeWire's**, on its node, as any stream's: other programs' volume
  panels show and set them too. Patchcord sets them on the stream itself (`pw_stream_set_control`,
  channelVolumes and mute), not with a set_param from its proxy of the node: a set_param from
  Patchcord's own proxy to its own node isn't applied, and sent just after the node came it hung
  Patchcord's PipeWire thread (WirePlumber then waited on the node, and the WAVEMAKER never came
  on the rack). It starts at 50% and muted (ADR 0035), set when the stream first says it has a volume control (set
  before, it is lost). `pw_stream_set_control` is called directly: pipewire-rs's
  `Stream::set_control` leaves out the 0 that ends its arguments. For a day VOLUME and MUTE were
  its own, applied in its sound, on the belief that PipeWire's volume didn't take (2026-11-30).
- **Its name: WAVEMAKER** (it plays noise too, not a tone only); its kind on the screen GENERATOR,
  its frame TONE (not its name again). ADD DEVICE ▾ on the rack's free unit makes one (ADR 0033;
  ENGINE's ADD ▾ before).
- **Its sound** (`wave.rs`): SINE, SQUARE, SAW (band-limited with polyBLEP: no aliasing up high),
  WHITE and PINK noise (Paul Kellet's filter), at −6 dBFS before VOLUME. Its settings come in as
  atomics: nothing allocates, locks or waits on the real-time thread.
- **Its face** (docs/design/testtone, `freq-3.png`): black (Patchcord's node) (a look of its own since 2026-12-02, ADR 0040), its frame a
  playback stream's brown: FREQ, RANGE, WAVE, then its OUT, VOLUME with MUTE, its meter, as every
  frame has a port's controls.
  - **FREQ**: the big knob, across the decade RANGE chose, on an even scale; its values round it
    beside their ticks (a click goes there: a decade's sixths, 200, 500, 800, 1.4k, 1.7k, 2k), the
    one it is at lit; what it is at under it (440 Hz, 1.25 kHz, 63.5 Hz). Drag, Shift for fine,
    the wheel; a double click: the decade's middle. Dimmed for a noise (no pitch).
  - **RANGE**: a vertical switch of three decades, 2k–20k, 200–2k, 20–200 (as a function
    generator's range); switched, the frequency stays if it is in the new decade, else goes to its
    nearer end.
  - **WAVE**: a vertical switch of five positions, each named with a little picture of its wave
    beside it, the one it is at lit. A switch, not keys: four keys for five waves made one key do
    two things.
  - its screen, by ADR 0005's rules: GENERATOR and its state; STEREO · SINE; its links. While set:
    TONE · FREQ / 440 Hz, TONE · RANGE / 200–2k, TONE · WAVE / SQUARE.
  - REMOVE under the screen.
- **It lives while Patchcord runs**, as DENOISE: closing Patchcord takes it away (ADR 0029 asked
  for the opposite; a service keeping Patchcord's units without its window is on the ROADMAP, for
  all of them).

## Rejected
- VOLUME and MUTE of its own, applied in its sound: hidden from other programs, whose panels
  showed it at 100% whatever it played at.
- Keeping `audiotestsrc`: a line in the user's config, a sine only, a path of its own.
- The waves as keys (four keys, the last two noises in turn), as a WAVE ▾ list, as a knob with
  five positions; the frequency set exactly with a readout of digits, COARSE and FINE, notes,
  typed on the screen, more values round a log knob (docs/design/testtone, waves-*.png,
  freq-*.png): RANGE and an even FREQ were chosen.
- Its frame named WAVEMAKER (its name again) or nothing.

## Links
Code: `wave.rs` (`Shared`, `Gen`, `stops`, `hz_text`), `pw.rs` (`Player::generator`, `Cmd::MakeWave`,
`Event::Wave`, `set_stream_mix`), `graph::is_wave`, `Group.wave`, `face::GenGeo`, `gen_panel`, `gen_pic`,
`scene.rs` (`gen_at`, `set_wave_*`), `engine::Unit::Wavemaker`; tests in `wave.rs`,
`a_wavemaker_is_a_unit_of_its_own`; the rack's picture with `PATCHCORD_PIC_WAVE=1`.
docs/design/testtone, ADR 0029, ADR 0030, ADR 0005.
