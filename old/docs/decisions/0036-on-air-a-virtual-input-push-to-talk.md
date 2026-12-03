# ON AIR: a virtual input, push-to-talk built in

Status: accepted · 2026-11-30

## Context
Push-to-talk is wanted in games and in work calls. On Linux under Wayland it is broken nearly
everywhere: Discord's key works only while its window has the focus, Vesktop can't tell a key's
press from its release, TeamSpeak has the same trouble. The tools there are (push2talk, pttman,
inpulse-to-talk) read `/dev/input` (the `input` group: every key seen) or have the compositor run a
command (no release, so a toggle only), and all of them mute the microphone itself, for every app.
Easy Effects has none.

Apps record from a source (`Audio/Source…`), never from another app's output; Easy Effects bridges
that with a virtual source (`support.null-audio-sink`, `Audio/Source/Virtual`) its chain plays
into. A virtual input in the rack does the same, but patched: anything plugged into it, summed by
PipeWire, and push-to-talk where it goes out, so the mic stays the mic for everything else.

## Decision
- **ON AIR**, a device Patchcord makes (ADD DEVICE ▾, ADR 0033): a virtual input apps see as a
  microphone (`Patchcord On Air`, `Patchcord On Air 2`… in their lists: no program's name
  stands before a device there, so its own says whose it is; ON AIR on its face), stereo. Its
  NOTICE's stream is `On Air — Notice` (Patchcord's name before it in volume panels). Anything patched into its IN (a mic,
  an app, AMBIENCE, WAVEMAKER) is summed by PipeWire: a simple mixer, its levels set at the
  sources. Apps record from its OUT. It isn't made the default input: that is chosen on the top
  panel. It goes when Patchcord does, as every unit.
- **Its node**: made by PipeWire's server for Patchcord, as Easy Effects makes its source
  (`create_object("adapter")`, `support.null-audio-sink`, `Audio/Source/Virtual`,
  `node.virtual`), owned by Patchcord's client so it goes with it; `patchcord.onair.N`, marked
  `patchcord.made` = onair. With `monitor.channel-volumes` true: a virtual source's output is its
  monitor, and without it its own mute and volume don't reach what apps record (2026-11-30, tried:
  a tone through one, `mute` and `channelVolumes` did nothing, `monitorMute` silenced it; with it,
  `mute` and `channelVolumes` work, and `monitorMute` still on its own).
- **Its input side** (2026-12-02): a microphone is patched into a second null sink of the server's,
  a recording stream (`Stream/Input/Audio`, `patchcord.onair.N.in`, `patchcord.made` = onair-in,
  `node.autoconnect` false: nothing links it but the user), its monitor linked into the virtual
  source by Patchcord as soon as both have their ports (`Scene::onair_inner`; by name in the link
  factory, as they were made, it made nothing), the two one `node.link-group`.
  So WirePlumber knows ON AIR as a filter, and a Bluetooth headset's microphone patched into it
  while an app records from ON AIR is switched to its headset profile, as when the app records
  from the headset itself (`autoswitch-bluetooth-profile.lua` follows a recording stream back
  through a filter's link group; one node, a virtual source, it didn't: the headset stayed in A2DP,
  its microphone silent). On its face nothing changes: TX's IN is the input side's inputs, the
  link between the two inside it, on no face (ENGINE shows it).
- **Its gate is `monitorMute`**; its MUTE and GAIN · BAL are PipeWire's own `mute` and volume, as
  any source's (other programs' panels show them). MUTE comes first: muted, nothing is heard,
  TALK held or not, and the sign stays dark.
- **Its modes**: OPEN (always on air), PTT (on air while the key is held), PTM (on air but while
  it is held). Off is MUTE (an OFF mode was the same thing twice). It starts in OPEN, on air (2026-12-02; PTT first, shut, which left a new ON AIR silent until a key was chosen and held). TAIL
  keeps it on air 0 … 1 s after the key is let go in PTT (250 ms to start), so the last word isn't
  cut.
- **Its key**: each ON AIR its own, chosen by the user in the desktop's own dialog: the XDG portal
  GlobalShortcuts, which tells a key's press (`Activated`) from its release (`Deactivated`),
  wherever the focus is (KDE, GNOME 48+, Hyprland). Through `zbus`, already there for the file
  dialog: no crate more. Its id is `talk-N`, N the ON AIR's number, and a new unit takes the
  lowest free number of its kind (e568e8e), so an ON AIR made again finds its key. Patchcord
  registers itself with the portal as `io.github.bewzaalex.patchcord` (the desktop keeps keys by
  it). A key is whatever the desktop can bind: a mouse's side button is first made a key (F13) in
  the desktop's settings. Where there is no portal, TALK with the mouse still works. The desktop's
  dialog comes when a key is first asked for (an ON AIR made); to change it, its key under the
  screen asks the portal's ConfigureShortcuts (version 2), and where the portal is older (KDE's
  here: 1, its dialog only the first time) opens the desktop's own keys settings instead (KDE's
  Shortcuts, `systemsettings kcm_keys`; GNOME's Keyboard), the status bar saying where. The portal's
  presses, lets go and changed keys are read from one queue, in the order it sent them (on a queue
  each, a quick press's let-go came first and the key seemed dead). Patchcord's own Ctrl keys
  (Ctrl+Z, Ctrl+S…) take Ctrl alone: a key as Ctrl+Alt+Z reached the window too and undid the
  last cord.
- **Its NOTICE** (CLICK first: one click, the frame named for it): a sound in your own ears as it
  goes on and off air (by its key or TALK), chosen on a vertical switch, each tried as it is chosen
  (on air, then off): CLICK (a radio's key, up on, down off), SQUELCH (a radio's harsh rush of
  noise in its band, 300 Hz … 3 kHz, fluttering, a little overdriven, held and cut: short on, its
  squelch's tail off; a soft fading hiss first wasn't a radio's), ROGER (a short beep on, a
  two-tone beep at the end; nothing on air first, and pressing went unheard), QUINDAR (Apollo's tones, 2525 Hz on,
  2475 Hz off), BLIP (two soft notes); worked out as they play, no samples. Played by a stream of
  its own, stereo (the same in both sides: PipeWire keeps a volume a side, so
  its BAL works; mono, WirePlumber spread it over two jacks with one volume, and BAL did nothing): a
  node more, so a frame more, NOTICE, the same device (both nodes
  marked `patchcord.unit` = `onair.N`, which puts them into one, as a card's `device.id` does). Its
  OUT is linked by WirePlumber to the default output (ADR 0035), patched elsewhere at will; it comes
  unmuted, at 100% (an exception to ADR 0035's muted: it sounds only when its key is pressed, which
  is asked for), its MUTE the sound off, its VOLUME how loud: set on its stream, as WAVEMAKER's
  (ADR 0032; through the node's proxy, a first build hung Patchcord's PipeWire thread).
- **Its face** (docs/design/on-air, a.png): black (Patchcord's node) (a look of its own since 2026-12-02, ADR 0040), VIRTUAL INPUT on its screen,
  its state ON AIR or MUTED, then STEREO · its mode, its links. Two frames: TX (a virtual
  source's blue; not ON AIR again): IN, then its block: a sign, ON AIR in red behind dark glass,
  lit while it is heard; TALK under it, a key as MUTE lit blue (CUE's glass) while it or the key
  is held; TAIL, a small knob; MODE on a vertical switch, as WAVEMAKER's WAVE; then OUT with GAIN ·
  BAL, SPLIT, MUTE. Then NOTICE (a playing stream's brown): its sound on a vertical switch, each
  named with a little picture of it (the frame's name over it, no heading of its own), then OUT,
  VOLUME · BAL, SPLIT, MUTE, SIG. Under the
  screen: REMOVE, then its key, the two as wide (2026-12-02; REMOVE narrower first), a dark key as
  REMOVE saying KEY: and the key's name (KEY: SET while
  it has none; KEY printed beside it first; a click opens
  the desktop's place to choose it; first, REMOVE after it).

## Rejected
- Muting the microphone itself (as push2talk): every app loses it, and the MUTE shown blinks with
  every press.
- PTT on the node's `mute`: MUTE would flicker with TALK and couldn't come first.
- Reading `/dev/input`, or a compositor's command: the `input` group (every key seen), or a toggle
  without a release.
- OFF as a mode (MUTE), a rotary MODE switch, a big red round TALK key, a white keyboard keycap for
  the key on the face, the key in a window as the screen's: in the mockups (docs/design/on-air).
- Living on when Patchcord closes (an app would fall back to the open mic, or a muted one stay):
  one scheme for every unit for now (ROADMAP).
- Variant C (as WAVEMAKER's compact block): its ON AIR a small window, lost.
- Switching a Bluetooth headset's profile by Patchcord itself, for ON AIR: WirePlumber switches
  it back as soon as it looks again and sees no recording stream on the headset's microphone.
- A loopback (`libpipewire-module-loopback`) in Patchcord's process for the input: its nodes ours,
  their params set from our own proxies fail; the gate and GAIN would have to move into our code.

## Links
Code: `onair.rs` (`Gate`, `Click`), `shortcuts.rs` (the portal), `pw.rs` (`OnAir`, `Cmd::MakeOnAir`,
`Cmd::OnAirGate`, `Event::OnAir`), `graph::is_onair`, `is_onair_in`, `ONAIR_IN`, `UNIT`, `Group.onair`, `face::AirGeo`,
`air_panel`, `air_pic`, `hotkey_pic`, `scene.rs` (`air_at`, `hotkey_at`, `air_key`, `air_talk`,
`set_air_mode`, `set_air_tail`), `app.rs` (`sync_keys`, `keys_said`, `choose_key`),
`panel::Unit::OnAir`; tests in `onair.rs`, `an_on_air_is_a_unit_of_two_nodes`; the rack's picture
with `PATCHCORD_PIC_ONAIR=1`.
docs/design/on-air, ADR 0033, ADR 0035, ADR 0014.
