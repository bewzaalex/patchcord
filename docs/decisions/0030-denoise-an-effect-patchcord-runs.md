# DENOISE: an effect Patchcord runs itself

Status: accepted · 2026-11-30

## Context
Effects on a microphone were asked for: not only an equaliser or a noise gate, but noise taken
out, a radio's or a phone's voice, street noise behind, another timbre. The tools there are
(Easy Effects, Carla with LV2 plugins, NoiseTorch) each do part of it, apart from the patchbay
(docs/research). Three ways to run one were weighed:
- PipeWire's `filter-chain`, loaded in Patchcord's process or as `filter-chain.service`: its
  builtin blocks (filters, delay, convolver, mixer) and LADSPA/LV2/ffmpeg plugins where installed.
  A chain's shape is fixed when it is made: a preset changed is the module made again (its nodes
  anew, their links gone, a gap in the sound); and what it can do depends on the distribution
  (ffmpeg's filters are mostly built out, plugins are packages of their own).
- Hosting LV2 plugins as Easy Effects does: a node a plugin, made with `pw_filter`, the plugin
  loaded through lilv. A C library and its bindings more; the effect is there only where the
  plugin package is. A plugin's own window can't be laid into the rack (an X11 or GTK window in
  a wgpu one, on Wayland), only beside it.
- The sound worked out by Patchcord itself, in a node made with `pw_filter`, as Easy Effects'
  nodes are made: the same everywhere, nothing to install, and every knob the face's own.

The first effect chosen is noise taken out of a microphone, with rnnoise (Xiph's, the one Easy
Effects and NoiseTorch use), through `nnnoiseless`, its port to Rust: no system library, its
model inside the crate. A beginner can't tell what a noise gate's threshold is, so the face shows
how to set it, as one tunes gear with a scope.

## Decision
- **A node of Patchcord's own.** (2026-11-30: made from ADD DEVICE ▾ on the rack's free unit, ADR
  0033, no more from ENGINE.) ENGINE's DIAGNOSTICS had **ADD ▾** (beside SAVE REPORT), a list:
  TEST TONE, DENOISE (one key for all Patchcord makes: a key each would be too many). DENOISE is
  a node Patchcord makes with `pw_filter` (pipewire-rs has no binding for it: the C interface):
  `patchcord.denoise.N`, `node.description` Denoise (Denoise 2…), `media.category` Filter,
  `media.role` DSP, marked `patchcord.made` = denoise (ADR 0029).
- **A recording stream to WirePlumber**, a filter to it (2026-12-02): `media.class`
  Stream/Input/Audio in a `node.link-group` of its own, `node.autoconnect` false. With the link
  group a Bluetooth headset switches to its microphone's profile only when something records
  what comes out of DENOISE (WirePlumber follows that app's link up through filters, link group
  by link group, to the MIC); without it, DENOISE patched to the MIC held the headset in its
  headset profile all the time, no call needed. WirePlumber counts only a Stream/Input/Audio
  (autoswitch-bluetooth-profile.lua): with no class at all, as first made, a DENOISE taking the
  MIC put the headset back to A2DP (2026-11-30). Not autoconnected: the
  user patches it. Its frame is therefore a recording stream's, green: no exception for it
  (ADR 0014). Patchcord shows it at once, known by its mark (not held back as a young stream).
- **Mono.** One input and one output (`MONO`): rnnoise works on one channel. A stereo mic's cord
  sums into it, and its OUT plays in both sides of a stereo input (a cord between a mono and a
  stereo jack links all with all). A channel apart, or more channels, is a DENOISE each, each with
  its own settings: so there is no SPLIT.
- **Its sound** (`denoise.rs`), on PipeWire's real-time thread: rnnoise a frame at a time (480
  samples, 10 ms at 48 kHz), and on its voice certainty a gate (THRESHOLD: below it the gate
  shuts). Its knobs: HOLD (how long it stays open after a voice, 0 … 1 s, 200 ms to start),
  RANGE (how far the shut gate turns the sound down, −∞ … 0 dB, −∞ to start: silence), MIX (the
  cleaned sound against the raw one, DRY … WET, lined up with it; WET to start). BYPASS gives the
  sound as it came in, as late, so nothing jumps. The gate, RANGE and BYPASS change over a frame,
  not at once. Its latency is 20 ms: a frame gathered, a frame rnnoise's own. The knobs come in as
  atomics and the points go out into a ring of atomics: nothing allocates, locks or waits there.
  rnnoise knows 48 kHz only: at another rate the sound goes through as it is, and the screen says
  OFF: NEEDS 48 kHz.
- **Its face** (docs/design/denoise, variant G with RANGE, as drawn in docs/design/frame-break):
  black (a program's node: Patchcord's), its frame green, named RNNOISE (for what does its
  work; DENOISE, the unit's name again, for a day): IN, the scope's piece,
  the knobs' piece, OUT. A frame wider than its unit goes on into the next between these pieces
  (ADR 0031).
  - a **scope** of the last 8 s (points of 40 ms), THRESHOLD on the band over it: the input's level dim, rnnoise's voice
    certainty bright, what the gate shut shaded, THRESHOLD a dashed line across it with its % by
    the handle at the right (pressed or dragged anywhere on the scope, or the wheel); under it a
    strip lit where OUT was open;
  - under it **BYPASS** (lit red while on) and **LEARN**, and three **lamps**, which way to go,
    from the last 4 s: CUTS WORDS (the gate shut on loud sound rnnoise thought likely a voice: the
    threshold too high), OK, NOISE LEAKS (it opened on sound rnnoise was unsure of: too low); none
    before it has heard a voice. LEARN: stay quiet 3 s, then speak 5 s; the threshold is set
    between how sure rnnoise was in the quiet and in the words; the scope tints what it took, the
    status bar says what it set, or that it heard no words;
  - **HOLD, RANGE, MIX**: their names on the band over them, their ends round them (0 … 1 s, −∞ …
    0, DRY … WET), what they are at under them (200 ms, −∞ dB, 100%); the big size, as VOLUME (a
    size of their own, 12, was tried for a day: knobs have two sizes, docs/principles.md);
  - REMOVE under the screen, as the test tone's;
  - the screen, by ADR 0005's rules: EFFECT and its state; MONO · 48 kHz (BYPASS · AS IT CAME
    IN while bypassed); its links. While a knob or the threshold is set: what (THRESHOLD, HOLD,
    RANGE, MIX) and its value; while LEARN runs: LEARN · STAY QUIET or NOW SPEAK, and how long
    yet. (It said THRESHOLD 50% · OK at rest for a day: the scope and the lamps say that already.
    Its first line said DENOISE, its name again, for a day: it says what kind of device it is, as
    SOUND CARD or APP; a test tone's says GENERATOR.)
- **A look of its own** (2026-12-02, docs/design/denoise, skin-3.png, D; the style drawn by the
  maintainer, skin-ref*.png), so it is known at once, as MIMIC (ADR 0038): gunmetal (#272c30;
  petrol first, ADR 0037), sunk in a rim, the rim one piece with a plate along its top whose right
  cut slants down into the face, its corners rounded; on the plate the name in raised letters
  (wide, as an extended face: Noto Sans drawn 1.3 wider; lit from the top left as their shadow
  says, their faces near flat), from the screen's left, in the plate's middle; the screen black
  glass, its lines light (an exception to ADR 0005's amber LCD); its frame a raised plate (no
  coloured band or outline: the frames' colours, ACCENTS, don't show on it), its headings on the
  plate, the rest a well sunk in it; the scope cyan on black (the voice's trace, THRESHOLD, the
  strip), its knobs' pointers cyan; its grille slots slanting at 45°, each on a line
  through the whole face, so on a face of several units they go on from one unit's field into the
  next one's (E, skin-4.png, vents-2u.png; a honeycomb of bigger holes first). (`face::Panel`: B the amber
  screen kept, C the frame raised first; a cyan outline round the frame first, A, B.)
  The scope is drawn again every 40 ms while there is a DENOISE (with tiny-skia, a small layer of
  its own, as the meters'); the keys and lamps, and the knobs, are two more small layers.
- **It lives while Patchcord runs.** Its node is Patchcord's: closing Patchcord takes it away, and
  it isn't made again at the next start (yet). Nothing goes into PipeWire's config.

## Rejected
- `filter-chain` (in our process or as `filter-chain.service`): a chain made again for every
  change, and effects that are there or not by distribution.
- Hosting LV2 plugins (lilv): a dependency more and plugins to install; their own windows only
  beside the rack. A face drawn from a plugin's description (its control ports) may come later as
  the fallback for a plugin with no face of Patchcord's.
- Stereo (two rnnoises in one node behind one SPLIT): the left and right couldn't be set apart,
  and more channels not at all.
- A DENOISE the whole width of a second unit, the scope across it (variant E): two units for one
  effect, and a frame without jacks, a kind of its own.
- Knobs set blind (variants A–C): THRESHOLD is a certainty, not a level; without seeing it a
  beginner can't set it.
- Its jacks and its settings as two frames (variant I): two frames for one node; a frame goes on
  into the next unit instead (ADR 0031).
- No `media.class` (as first made): a Bluetooth headset fell back to A2DP; NO CLASS's sand kept
  as an exception once it was a recording stream: the frame says what PipeWire says.
- MIX's ends as RAW … CLEAN, or the knob named CLEAN: DRY … WET is what studio gear says.

## Links
Code: `denoise.rs` (`Dsp`, `Shared`, `KNOBS`, `verdict`, `learn`), `pw.rs` (`Effect::denoise`, `Cmd::MakeDenoise`,
`Event::Denoise`, `Cmd::Destroy` letting it go), `graph::is_denoise`, `Group.denoise`,
`face::FxGeo`, `fx_panel`, `fx_keys_pic`, `fx_knobs_pic`, `scene.rs` (`fx_at`, `scope_layer`, `fx_lines`, `learnt`),
`panel::Unit` (ADD DEVICE ▾, ADR 0033); tests in `denoise.rs`, `a_denoise_is_a_unit_of_its_own`; the rack's
picture with `PATCHCORD_PIC_DENOISE=1`.
docs/design/denoise (variant D), ADR 0029 (what Patchcord makes, `patchcord.made`), ADR 0014.
