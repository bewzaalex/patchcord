# What Patchcord makes to play comes linked and muted

Status: accepted · 2026-11-30 · changes ADR 0032 (WAVEMAKER) and 0034 (AMBIENCE), which came
linked nowhere

## Context
WAVEMAKER and AMBIENCE came linked nowhere (ADR 0029, 0032: a tone that sounds in the speakers by
itself is an unpleasant surprise), so every new one had to be patched before it was heard. For
AMBIENCE, a sound to listen to, that is a step for nothing: it nearly always goes to the default
output. Not linking it kept it from sounding by itself; muting it does the same, with the cord
already in place.

## Decision
- **A device Patchcord makes to play (WAVEMAKER, AMBIENCE) comes linked and muted.** Its stream
  is autoconnected (`node.autoconnect` true, `PW_STREAM_FLAG_AUTOCONNECT`): WirePlumber links it
  to the default output, and moves it with the default output as any app's stream (no
  `node.dont-reconnect`). It starts at 50% with MUTE on, set on the stream before anything
  sounds (`pw::Player`, `set_stream_mix`): nothing is heard until MUTE is pressed. WirePlumber
  still gives it back no volume, mute or target it remembers (`state.restore-props`,
  `state.restore-target` false): a new one always comes the same way, to where the sound goes
  now.
- **DENOISE stays linked nowhere.** Autoconnected, WirePlumber would link the default microphone
  into its IN. (A Bluetooth headset switched to its headset profile, worse sound in the ears, as
  soon as a DENOISE took its MIC, until 2026-12-02: an effect is now a filter to WirePlumber, and
  the headset switches only when something records what comes out of it, ADR 0030.) Its OUT would go nowhere by itself anyway. It is patched by hand.
- The status bar says so when one is made: in the default output, muted, press MUTE to hear it.

## Rejected
- Linked nowhere (as before): a step for every AMBIENCE.
- Linked and playing at once: a tone or a noise sounding by itself.
- DENOISE autoconnected too: the headset switching profile when it is made.

## Links
Code: `pw.rs` (`Player::make`, its `control_info`), `app.rs` (`add_unit`).
ADR 0029, 0032, 0034, 0030 (DENOISE).
