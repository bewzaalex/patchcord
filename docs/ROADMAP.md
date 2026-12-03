# Roadmap

What we would like Patchcord to do next, and what is waiting. GitHub issues are for users' bug
reports and requests; this file is the maintainer's own list. Nothing here is a promise or has a
date. When something is decided it gets an ADR (`docs/decisions/`) and leaves this file once it
ships; what was turned down goes under **Not now** with the ADR that says why.

## Next

- **ON AIR made plainer** (2026-12-02, first). Now two of the server's null sinks: its input
  side's `monitor` linked into the virtual source's `input`, a link Patchcord keeps; GAIN is the
  virtual source's volume, on what apps get, not on what comes in. Tested live: one node can't
  be both a microphone apps can choose (`Audio/Source`) and what WirePlumber switches a Bluetooth
  headset for (a `Stream/Input/Audio` in its link group): a lone virtual source leaves the
  headset in A2DP, its microphone silent, and WirePlumber undoes a profile set by hand as soon as
  something records; a lone recording stream isn't in programs' lists of microphones. Easy
  Effects has the same: its source (a null sink) and its filters (`pw_filter`, no class), and
  recording from it leaves a headset in A2DP. The way found (C): two streams of Patchcord's own,
  an input stream (`Stream/Input/Audio`, GAIN its volume) and a virtual source, one link group,
  the sound passed between them in Patchcord, no link between them; tested with `pw-loopback`:
  the source is a microphone to programs, GAIN and the source's level and MUTE each work, a
  headset switches while something records and back after. Still to check: a voice through it
  (a quiet room), `Audio/Source/Virtual` made by our code (`pw-loopback` 1.6.9 crashes on it;
  tested with `Audio/Source` and `node.virtual`), volumes set from our own process
  (`pw_stream_set_control`), the delay it adds. But C hides the sound's way: the microphone goes
  into the input and comes out of the source with no link between them in the graph, magic the
  maintainer doesn't want (the graph is honest). Not taken as it is. To test instead: keep the
  two null sinks and their visible link, and make GAIN the input side's own volume (does its
  volume reach its monitor with `monitor.channel-volumes`?); name both nodes and their frames
  for what they are. Mockup and ADR before code.
- **Turning the rack round with the mouse** (2026-12-02): front and rear switch with Tab or the
  FRONT ⇄ REAR key in the top panel (ADR 0041); something in the rack itself to do it by mouse is
  wanted. Mockup first.
- **One meter stream for one set of ports** (2026-12-02, right after ON AIR). A filter's input
  can't be listened to, so its IN frame's meter taps the ports feeding it, the same ones the
  frame before it already taps for its OUT: with Easy Effects running, 5 of 17 meter streams
  measured what another did. Share one stream for each set of ports among the frames that show
  it.

- **The rack's view switch, a new look**: RAILS ⇄ DESK works (ADR 0016), but the two-position
  knob in VIEW isn't liked. Find another form for it. Mockup first.

## Later

- **A program's patch kept, between calls and between runs** (2026-12-02): a call app (Teams)
  makes new streams for each call, so what was patched to them is lost. Through WirePlumber, not
  routing of Patchcord's own (ADR 0042): its memory of where a program plays (`target.object` in
  the `default` metadata, kept per program by `node.stream.restore-target`, WirePlumber 0.5).
  What was found: a target must be a device-like node (Audio/Sink, Audio/Source, …/Virtual): ON
  AIR is, DENOISE and MIMIC (one `Stream/Input/Audio` node each) aren't, they would need a
  source side as ON AIR has; one target a program and direction (all of Teams' outputs one); a
  stream that names its device itself (Teams' and ocenaudio's input, `target.object` in its
  properties) isn't given WirePlumber's remembered one; WirePlumber's memory outlives
  Patchcord, so a patch kept so is kept between runs too.

- **Faces drawn more on the GPU** (docs/research/how-gear-like-programs-are-drawn.md), measured
  first with `PATCHCORD_FRAMES=1`: moving parts (knobs, keys, lamps) as sprites rasterized once a
  scale and composed on the GPU, not rasterized again as they move; shadows blurred by a shader
  (the "at its best" row of docs/design/unit-skins, ADR 0040); hammertone and brushed aluminium as
  tiles, as the noise is. Later, if not enough: vello for resvg / tiny-skia.

- **A printed border round a rack face**: a line through its four screws' middles, as the tags
  are outlined, broken wherever something is on the face (its name, screen, keys, frames, vents,
  the screws), a little room round each: the face reads as one piece of gear. Tried 2026-11-27
  (an SVG mask with a hole round each thing, `face_border`) and put away for now; its sides
  only, a line down each from screw to screw, are in since the same day.
- **One look for RACK and MIXER**: MIXER found its own forms (frames on the module's edge with a
  two-line band, clear lit keys, amber LCDs for choices, titles between rules, keys that don't
  latch); bring the rack's faces to the same, or settle where they differ and why. Mockups first.

Features beyond what pavucontrol does, roughly in the order they fit "a rack of gear".

- **Virtual devices from the rack**: WAVEMAKER, a signal generator (ADR 0032), AMBIENCE,
  background sounds (ADR 0034), DENOISE (ADR 0030), ON AIR, a virtual input with push-to-talk
  (ADR 0036), and MIMIC, voice characters (ADR 0038), are in, nodes of Patchcord's own, marked `patchcord.made`; next a null sink (a bus apps
  play into, patched on) and a loopback (one device into another, a mic into headphones) first.
- **A sample of one's own with AMBIENCE**: a file mixed with its scene (a SAMPLE block and MIX
  in its frame) or a LOOPER of its own patched into the same input (docs/design/ambience, d.png,
  e.png): to decide. Formats past WAV need a decoder (`symphonia`); the file resampled to 48 kHz
  as it is opened, its loop's seam crossfaded.
- **Patchcord's units without its window**: WAVEMAKER, AMBIENCE, DENOISE, ON AIR and MIMIC go
  when Patchcord closes (an app recording from ON AIR then falls back to another input). A
  service of Patchcord's (its units, no window) would keep them, and make them again at the next
  start, with their settings.
  - A combine sink (one output to several) comes last: playing on two outputs is a few links
    already (MIXER's PLAY ON keys). It earns its place only for what links can't do: being the
    default, so every new stream goes to all of them (WirePlumber gives a new stream one target);
    a target WirePlumber remembers; one volume and MUTE for them all; their latencies evened out
    (`combine.latency-compensate`: Bluetooth lags wired speakers by 150–250 ms); several devices as
    the channels of one (two cards as front and rear). Keeping the clocks together is no reason:
    PipeWire resamples a follower on links just the same.
- **Effects as rack units**: DENOISE (rnnoise on a mic, its scope and LEARN) and MIMIC (a voice's
  characters: a radio, a phone, a room, a robot, another pitch) are in (ADR 0030, 0038: nodes of
  Patchcord's own, `pw_filter`, the sound worked out by Patchcord). Next, the same way, street or
  café noise behind a voice, a parametric EQ, WebRTC echo cancelling. Each a
  device with its own face, patched between a mic or an app and where it goes. Also wanted:
  favourites in ADD DEVICE ▾'s list on the
  rack's free unit (ADR 0033: devices made as set up before); a face drawn from an LV2 plugin's description, for a plugin
  without a face of Patchcord's.
- **The engine's clock**: buffer size and sample rate (`clock.force-quantum`, `clock.force-rate`)
  as a knob; the panel's screen already shows them.
- **Load and xruns per device** (what `pw-top` shows): a light or a counter on each face, to find
  what crackles.
- **Routing rules**: pin an app to a device (WirePlumber rules), so it stays when the default
  changes.
- **MIXER on its side**: a second view of MIXER with the modules lying across, one under another
  (keys and the fader running left to right), for a tall, narrow window. Mockup first.
- **WirePlumber's settings**: what `wpctl settings` changes, through its `sm-settings` metadata
  (live, kept across restarts when saved): a Bluetooth headset switching to its headset profile
  when an app takes its mic, the profile it prefers, remembering a card's profile and port, apps
  following the default output, moving streams, pausing playback when an output goes, new
  streams' volume. Rules in `~/.config/wireplumber` (renaming, disabling, priorities) are
  something else: files beside PipeWire, applied only on a restart, an ADR of their own.
- **Screenshots by release**: a doc of its own with each release's pictures (DESK, RACK, MIXER,
  ENGINE), so how Patchcord looked stays on record when the README moves on. Made with
  `patchcord-dev --render` on a graph without private data, as the README's.
- **Other kinds of devices**: video on the rack (cameras, screen sharing: which app uses the
  camera; only in ENGINE until then, ADR 0019), network
  audio (AirPlay, RTP/AES67, ROC, remote PulseAudio), a Bluetooth headset's battery on its screen.

## Open problems

- **An effect keeps a Bluetooth headset in its headset profile** (2026-12-02, not decided).
  WirePlumber 0.5 switches it to HSP/HFP while both hold: its MIC is running, and a recording
  app's stream is linked to it (through filters, by `node.link-group`). DENOISE and MIMIC run
  all the time, so they keep MIC running; an app that opens its input as it starts and keeps it
  linked without recording (ocenaudio) then holds the headset in HSP/HFP for as long as it is
  open; MIC → DENOISE alone, or that app alone, doesn't. Calls are fine either way. Two ways:
  - **Passive inputs**, as PipeWire's own `filter-chain/source-rnnoise.conf` (its capture side
    `node.passive`): `port.passive` on the effects' input ports, so an effect wakes MIC only
    while something reads what comes out of it. The headset is in HSP/HFP only while something
    really records. The cost: an effect is still until then: its scope and meters empty, LEARN
    hears nothing; to set it, record, call, or listen with CUE (the cue wakes the chain). To
    check live that `port.passive` on a `pw_filter`'s ports works as on `filter-chain`'s node.
  - **As it is**: an effect live all the time (its scope, LEARN), the headset in HSP/HFP while
    such an app is open.

- **WirePlumber links an app again** that Patchcord unplugged, on its next rescan (any new node):
  an unplug doesn't last.
- **Meters' monitor ports**: WirePlumber gives every audio input node monitor ports
  (`node.features.audio.monitor-ports`), Patchcord's meters too. Hiding them would break "the
  graph is honest"; untried: asking for none on our own streams and seeing whether WirePlumber
  puts them back.
- **The cue**: its clock drifts from the device's over a long listen; its node is found by name
  only, so a second Patchcord clashes.
- **ENGINE**: a link between two bands may pass through a port's dot; a node linked to itself;
  a sink's input port is heard from raw links, where the desk uses its monitor.
- A preset whose name has " | " in it doesn't load back.
- A DIAGNOSTICS hint when a Bluetooth device follows an ALSA clock (xruns).

## Tidying

- Long functions read hard: `frame`, `press`, `insp_svg`, `run`.
- ENGINE's panels build their SVG every frame; a profile event rebuilds all of ENGINE twice a
  second; the cords' mesh is built every frame. All measured as cheap for now
  (`PATCHCORD_FRAMES=1`): only if a slow frame says so.

## Not now

- From KDE's Audio Volume, for MIXER: renaming devices, volume-control settings, app icons, TEST,
  MUTE ALL, VIRTUAL, MAX 150% (ADR 0015).
- MIXER's MASTER module: removed (ADR 0015); commit 7b3f74a has it.
- Routed links in ENGINE (ADR 0002).
