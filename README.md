<div align="center">

<img src="assets/icons/io.github.bewzaalex.patchcord.svg" width="96" alt="">

# Patchcord

**A PipeWire patchbay that looks like a rack of real gear.**<br>
Every device is a hardware panel with 6.3 mm jacks, and every connection is a patch cord that
hangs, swings and settles like a real one.

[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![Rust 2024](https://img.shields.io/badge/Rust-2024_edition-dea584?logo=rust&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-Wayland_%7C_X11-fcc624?logo=linux&logoColor=black)
![PipeWire](https://img.shields.io/badge/PipeWire-1.0+-4a86c5)

<img src="docs/screenshots/demo.gif" width="900" alt="Patching cords between devices on the desk, dragging a device into line, the rack, MIXER, and ENGINE with an app's details">

<a href="docs/screenshots/rack.png"><img src="docs/screenshots/rack.png" width="440" alt="The devices in a 19-inch rack"></a>
<a href="docs/screenshots/engine.png"><img src="docs/screenshots/engine.png" width="440" alt="ENGINE: PipeWire's real nodes, ports and links, grouped by driver, with an app's details and the TOP table"></a>

</div>

Patchcord shows the live PipeWire graph, audio and MIDI, with signal meters and the state of each
device. You patch it with the mouse, on a desk or in a 19" rack, and keep your setups as presets.
It also does what pavucontrol does, built into the panels: the volume (or recording gain),
balance and mute of each app and each device beside its jacks, a sound card's profile and ports,
and the default output and input on the top panel. ENGINE shows what PipeWire really has under
the panels: every node, port and link, grouped by the driver that clocks them, with timings,
xruns and what looks wrong. It makes devices of its own too: WAVEMAKER, AMBIENCE, DENOISE, ON AIR and MIMIC, each with a look
of its own. What comes next is in the [issues](https://github.com/bewzaalex/patchcord/issues). How
it looks and why is in [docs/design](docs/design/README.md).

## Installation

Every [release](https://github.com/bewzaalex/patchcord/releases/latest) has packages for x86_64
PCs. Download the one for your system from the release's **Assets** and install it as below.
Patchcord needs PipeWire running, and a GPU with Vulkan (OpenGL is the fallback).

### Flatpak

Works on any Linux distribution with Flatpak. It fetches the freedesktop runtime from Flathub if
you don't have it yet:

```sh
flatpak install --user patchcord-*-x86_64.flatpak
```

The Flatpak reaches PipeWire through its socket, so it can see and connect every device and
program. To uninstall: `flatpak uninstall --user io.github.bewzaalex.patchcord`.

### Debian and Ubuntu

For Ubuntu 24.04 and Debian 13 or newer (older ones: use the Flatpak).

```sh
sudo apt install ./patchcord_*_amd64.deb
```

To uninstall: `sudo apt remove patchcord`.

### Fedora and openSUSE

For Fedora 40 and openSUSE Leap 16 or newer, and Tumbleweed (older ones: use the Flatpak).

```sh
sudo dnf install ./patchcord-*.x86_64.rpm        # Fedora
sudo zypper install ./patchcord-*.x86_64.rpm     # openSUSE
```

To uninstall: `sudo dnf remove patchcord` or `sudo zypper remove patchcord`.

### Other Linux

The `.tar.gz` holds the program, which runs on any distribution with glibc 2.39 and PipeWire
1.0 or newer (2024 and later), with its icon and desktop entry:

```sh
tar -xzf patchcord-*-x86_64-linux.tar.gz
./patchcord-*-x86_64-linux/patchcord
```

To add it to the application launcher, see [below](#add-it-to-the-application-launcher).

With every package, Patchcord appears in the application launcher with its icon (the `.tar.gz`
once you add it). There are no automatic updates yet: to update, install the package from a newer
release the same way.

### From source

You need [Rust](https://rustup.rs) 1.87 or newer, the PipeWire development files and libclang
(the `pipewire` crate generates its bindings at build time): `pipewire` and `clang` on Arch,
`media-video/pipewire` and `llvm-core/clang` on Gentoo, `libpipewire-0.3-dev` and `libclang-dev`
on Debian and Ubuntu, `pipewire-devel` and `clang-devel` on Fedora.

```sh
git clone https://github.com/bewzaalex/patchcord.git
cd patchcord
cargo run --release
```

The first build downloads the dependencies and takes a minute or two. After that you can start
the program directly with `./target/release/patchcord`.

### Add it to the application launcher

The packages do this for you. For the `.tar.gz` or a build from source, install Patchcord for
your user with its icon and launcher entry (on Wayland the desktop shows an application's icon
only once its desktop entry is installed).

From the unpacked `.tar.gz`:

```sh
cd patchcord-*-x86_64-linux
install -Dm755 patchcord ~/.local/bin/patchcord
install -Dm644 -t ~/.local/share/applications io.github.bewzaalex.patchcord.desktop
install -Dm644 -t ~/.local/share/icons/hicolor/scalable/apps io.github.bewzaalex.patchcord.svg
```

From the source folder:

```sh
cargo build --release
install -Dm755 target/release/patchcord ~/.local/bin/patchcord
install -Dm644 -t ~/.local/share/applications assets/io.github.bewzaalex.patchcord.desktop
install -Dm644 -t ~/.local/share/icons/hicolor/scalable/apps assets/icons/io.github.bewzaalex.patchcord.svg
```

To uninstall, delete those three files.

## Using it

### Devices and their frames

Every device is a panel; each of its nodes is one frame, as it is one block in ENGINE: every port
of the node in it, its inputs at the left, its outputs at the right, a monitor beside the input it
copies, each group of ports with its jacks and, for audio, its own SIG meter (what comes in, or
what goes out, after its volume or gain).

| | |
| --- | --- |
| Programs | everything one program makes in PipeWire is one device, APP on its screen, under the program's own name (`application.name`): its streams, its own sinks and sources, its effects (Easy Effects), a DAW's engine (Bitwig). A program is known by its name, binary and process, as PipeWire gives them; PipeWire's own processes and WirePlumber are not programs, their nodes stay devices of their own. Two programs of one name (two VLCs): the first keeps it, the next is numbered (VLC MEDIA PLAYER 2) |
| On a program's face | all its nodes, nothing hidden: a program that wires its own nodes together (Easy Effects) shows them in the order its sound goes through them, each node's IN then its OUT, its own cords running between them on the face; any of them can be patched by hand. A program whose nodes aren't linked among themselves (an app's streams) has its inputs at the left and outputs at the right, as every face |
| Frame names | an app's say which way the sound goes: INPUT, OUTPUT; a program with several nodes names each frame as it named the node (EASY EFFECTS SINK, SPECTRUM), two of a name kept so. A sound card's say what it is, from the port in use, and follow it: SPEAKERS, HEADPHONES, HDMI, BUILT-IN MIC, MIC. Where that word doesn't tell two frames apart (a laptop with three HDMI outputs), the name PipeWire gives the output (HDMI 1, DIGITAL MICROPHONE, or one you gave it in your desktop's sound settings); SOUND OUT / SOUND IN when nothing tells. A Bluetooth headset has HEADPHONES and MIC. WirePlumber's MIDI bridge is one frame, a jack for each MIDI client on it, named in its tag (IN · MIDI THROUGH, OUT · HYDROGEN) |
| A frame's name | on its band, at its left: a click opens ENGINE with that block chosen and in view; the status bar over it says the node's number (#180) |
| Screen | three lines, the same on every device: what kind of device it is (SOUND CARD, APP, EFFECT, GENERATOR…) and its state (RUNNING); a card's profile (scrolling when long) or what it carries (STEREO, MONO, MIDI, or 2 CH for channels that don't say they're L and R), or a state it is in for a while (LEARN); what it takes of PipeWire and its cords (2 NODES 6 PORTS 2 LINKS). While you turn or set something, the second line says what (HEADPHONES · VOLUME) and the third its value |
| IN / OUT / MON tags | under the jacks, what each port is: into it (IN), out of it (OUT), a copy of what goes in (MON, the monitor), each outlined; a split pair's rows are IN L, IN R; of several jacks side by side, each its channel in its tag (OUT · OUT5, IN · FC) |
| MONITOR | beside the input it copies, after a dotted rule (a sound card's, a virtual sink's, an app's recording stream's): to record or listen to it (PipeWire's monitor) |
| OUTPUT 1, OUTPUT 2… | an app with several streams of a kind (Teams in a call records on two and plays on six) is one device with a numbered frame for each, each with its own controls and meter |
| Units | up to four frames side by side; more make the device two or three units high, the frames spread evenly (eight: two units of four), inputs first and outputs last, vents (a fine honeycomb, running on from one unit into the next) where a unit has nothing to show. In the rack a frame too wide for what is left of a unit goes whole to the next one when the device is that high anyway; where whole it would need a unit more, it goes on into the next unit at its left, its edge torn like paper at the break, the same rip on both parts |
| ADD DEVICE ▾ | in the rack, under its last device, its next unit free, outlined in dashed lines: a list of what Patchcord can make there (a WAVEMAKER, an AMBIENCE, a DENOISE, an ON AIR, a MIMIC), each with a line of what it does |
| WAVEMAKER | a signal generator Patchcord makes (the rack's free unit: ADD DEVICE ▾, WAVEMAKER): stereo, the same in both sides, its OUT with VOLUME, BAL and MUTE; it comes in the default output at 50% and muted: press MUTE to hear it, or patch it elsewhere. FREQ: drag it (Shift: fine) or the wheel, click a value round it, a double click for the middle; it goes across the decade RANGE chooses (20–200, 200–2k, 2k–20k), evenly; what it is at is under it. WAVE: SINE, SQUARE, SAW, WHITE or PINK noise (no pitch: FREQ does nothing). VOLUME and MUTE are PipeWire's, as any stream's (other programs' volume panels show them too). It plays in Patchcord, so it goes when Patchcord closes; REMOVE takes it away. Nodes Patchcord makes say so: `patchcord.made` in their properties (ENGINE's PROPS) |
| AMBIENCE | background sounds Patchcord makes (the rack's free unit: ADD DEVICE ▾, AMBIENCE), worked out as they play, no samples: WIND, SEA, RAIN, STREAM, FIRE or CRICKETS on its switch (click or drag the lever, or the wheel). INTENSITY: how much of it (a breeze … a gale, a drizzle … a downpour); TONE: far (darker) … near (brighter); WIDTH: mono … wide; drag them (Shift: fine) or the wheel, a double click as they start. Stereo, its OUT as any stream's (VOLUME, BAL, SPLIT, MUTE: PipeWire's); it comes in the default output at 50% and muted: press MUTE to hear it. It plays in Patchcord, so it goes when Patchcord closes; REMOVE takes it away |
| ON AIR | a microphone for apps made of whatever you patch into its IN (a mic, music, AMBIENCE: summed), push-to-talk built in, made by Patchcord (the rack's free unit: ADD DEVICE ▾, ON AIR). Choose Patchcord On Air as the microphone in Discord, Zoom or OBS. MODE: OPEN (always on air), PTT (on air while its key is held), PTM (on air but while it is held); it starts in OPEN. Its key: chosen in the desktop's own dialog when the first ON AIR is made (KDE, GNOME 48 and later), changed with a click on KEY under its screen (where the desktop's portal can't open that dialog again, as KDE's, its keyboard shortcuts settings open: Patchcord, On Air: talk): it works wherever you are, in a game too; a mouse's side button first made a key (F13) in the desktop's settings; TALK on its face does the same with the mouse. TAIL keeps it on air a moment after the key is let go (0 … 1 s), so the last word isn't cut. The sign says ON AIR in red while you are heard; MUTE comes first (muted, nothing is heard), GAIN · BAL as any input's. NOTICE: a sound in your own ears as it goes on and off air, on its switch: CLICK (a radio's key), SQUELCH (a radio's rush of noise), ROGER (a beep, and two at the end), QUINDAR (Apollo's tones), BLIP; each heard once as it is chosen; its OUT in the default output, its MUTE the sound off. It goes when Patchcord closes |
| DENOISE | takes the noise out of a microphone (rnnoise), made by Patchcord (the rack's free unit: ADD DEVICE ▾, DENOISE): one channel, IN and OUT; patch the mic into IN and OUT where the voice goes (a stereo mic sums into it; a channel apart is a DENOISE of its own). It is a recording stream to PipeWire, a filter to WirePlumber: a Bluetooth headset switches to its microphone when an app records what comes out of DENOISE, not merely when DENOISE takes its MIC. Its scope shows the last 8 s: the sound dim, how sure rnnoise is that it hears a voice bright, and THRESHOLD a dashed line across it with its %: drag it (or the wheel) under the words and over the pauses; what the gate shuts is shaded, and the strip under it is lit where the sound passes. The lamps say which way to go: CUTS WORDS (too high), OK, NOISE LEAKS (too low). LEARN sets it for you: stay quiet 3 s, then speak 5 s, as the screen says. BYPASS: the sound as it came in, to hear the difference. HOLD: how long the sound stays on after a word; RANGE: how far it is turned down between words (−∞: silence); MIX: the cleaned sound against the raw, DRY … WET. 20 ms late; 48 kHz only. It runs in Patchcord, so it goes when Patchcord closes; REMOVE takes it away |
| Surround | a node of more than two channels with a volume each (an HDMI output in 5.1, a 7.1 card) is a frame for each part, by the channels' positions: MASTER (the node's own VOLUME and MUTE, and a meter of the loudest channel), a stereo frame for each pair (FRONT: FL + FR, REAR: RL + RR, SIDE: SL + SR… with VOLUME, BAL, SPLIT) and a mono one for each channel without a partner (CENTER, LFE, AUX0…). Without a volume each (a JACK client, a DAW): one frame, as any. Such a node starts a unit of its own. In MIXER it is one strip, whose SPLIT opens its parts beside it |
| Colours (K) | a frame's band and outline in its block's kind, as in ENGINE: a sink teal, a source blue, a playback stream brown, a recording stream green, MIDI plum, a duplex block magenta, a node without a class sand; or plain frames. A jack's ring is what its port is for, either way: a sink's input teal, a source's output blue, a monitor violet, any other input green and output brown, MIDI plum, a port of a format Patchcord doesn't know sand |
| MIMIC | voice characters for calls and streams, made by Patchcord (the rack's free unit: ADD DEVICE ▾, MIMIC): patch a mic into IN and OUT where the voice goes (an app, ON AIR); stereo (a mono mic goes into both sides). Choose the GROUP on its switch (STUDIO, LINE, SPACE, CREATURE, RETRO), then the PRESET on the second, its names on the light window beside it: STUDIO's BROADCAST, CLEAR, WHISPER, ANON; LINE's PHONE, RADIO, MEGAPHONE, INTERCOM; SPACE's ROOM, HALL, CAVE, STADIUM; CREATURE's ROBOT, GIANT, CHIPMUNK, MONSTER; RETRO's GRAMOPHONE, VINYL, CASSETTE, 8-BIT (click a position or its name, drag the lever, or the wheel). The same three knobs for every one: AMOUNT (a hint … a caricature), CHARACTER (the character's own: what it does is its name over it, RADIO's NOISE, CAVE's DECAY, GIANT's PITCH…, its value under it; INTERCOM is a tank's, its ENGINE how loud the engine is under the voice), MIX (DRY … WET); drag them (Shift: fine) or the wheel, a double click as they start. BYPASS, on its band over OUT (on the rack's front, at the band's left): the voice as it came in, to hear the difference. It is a recording stream to PipeWire, as DENOISE, so it comes linked nowhere. It runs in Patchcord, so it goes when Patchcord closes; REMOVE takes it away |
| Paint | who owns the device: hardware navy, a program black, a node of PipeWire's or WirePlumber's own (a MIDI bridge) dark olive; a unit Patchcord makes a look of its own kind: WAVEMAKER a 1960s lab generator's grey with a green screen, AMBIENCE a 1970s receiver's brushed aluminium between walnut cheeks, ON AIR a 1950s studio's hammertone with cast ridges, each its own grille (round holes, louvres, a radio's chrome bars); MIMIC: steel blue, a light panel in its frame, a light screen, a red stripe, a grille of slots; DENOISE: gunmetal sunk in a rim, its name in raised letters on a plate, a black screen, its frame raised, cyan where it shows the voice, a grille of slanting slots |
| HIDE key | the struck-through eye at the left of the keys under a device's screen, on every device (or H over it), hides a device without cords (it, and every key under a screen and ADD DEVICE ▾, acts when let go over it); a device with cords has no HIDE key (pull them out first, or press H over it to be told so). Hidden devices stay hidden after a restart and come back by themselves when something connects to them |
| HIDDEN key | the eye on the top panel (or H over the desk), with how many are hidden: click one to show it again. It also lists, dimmed and marked SYSTEM, what Patchcord always leaves out: other programs' level meters and its own, and the plumbing behind a Bluetooth headset's MIC |

### Patching

| | |
| --- | --- |
| Drag from a jack's free slot | pull out a cord; drop its end on a jack to link (the jacks it fits glow, the others fade; a jack already patched to it takes no second cord). A cord pulled out falls; one whose link went by itself (its device gone, another program unlinked it) goes at once |
| Drag a cord's end | move it to another jack, or drop it in empty space to unlink |
| Closing Patchcord | every cord you patched goes with it: the graph is as it would be without Patchcord (open your programs again and they are where WirePlumber puts them). Cords aren't kept between runs yet |
| Double-click a cord or its end | pull it out (unlink) |
| Drag a cord | grab it and swing it |
| SPLIT | a frame's key, lit amber while split, as MIXER's: under its volume, left of MUTE, or on its band before the name when it has no volume (in the rack: on the rear's bands, where the jacks are; none on the front). One stereo jack, or separate L and R jacks, L above R, for every stereo pair in the frame (an effect's IN and OUT, an input and the MONITOR inside it) together; the stereo jacks its cords lead to follow, and theirs in turn, and so does a new stream that starts playing into a split pair. The cords are replaced at once, nothing falls |
| FLOW key (W) | which way each cord goes: a light runs inside every plugged-in cord from its output to its input, one at a time; on by default |
| Hover a jack, cord or device | its cords stand out (even with CABLES on fade or hide) and the others fade; after a moment a tooltip gives the full names |
| Ctrl+Z / Ctrl+Shift+Z | undo / redo |

### Volume, balance, mute

| | |
| --- | --- |
| VOLUME / GAIN knob | in each frame with controls: VOLUME on what plays (an app's OUTPUT, a card's SPEAKERS), GAIN on what comes in (an app's INPUT, a MIC). A sound card's are its own hardware volume, as pavucontrol sets it. From silence to 150% (red past 100%: it can clip): drag up or down (Shift: fine), or the wheel (5%, Shift: 1%); it rests at 100% for a moment, and a double-click sets 100%. The screen shows the value in % and dB while it changes (on a device with more than one such frame, the frame's name on the line above it) |
| BAL knob | on stereo with a volume a side in PipeWire (a mono stream spread over L and R has one volume for both: no BAL): the balance between L and R. A push-push knob, as on an old car stereo: click to pop it out, then turn it like VOLUME; click again to push it back in, where it can't be turned by accident |
| MUTE key | silences it, when let go over it; a key flush with the panel, as MIXER's, lit red while muted |

### Sound cards

| | |
| --- | --- |
| PROFILE ▾ | which inputs and outputs the card has (analog or HDMI, Bluetooth hi-fi or headset) and, for Bluetooth, its codec; profiles with nothing plugged in are marked. The list stays open to try another; a click elsewhere, Esc or the wheel closes it. A card that is off shows too, so it can be switched on |
| PORT ▾ | where an output plays (speakers, headphones) or an input records from (built-in or plugged-in microphone), unplugged ones marked, and each port's latency offset (− and +, 10 ms with Shift) |
| OUT ▸ / IN ▸ | on the top panel's screen: the default output and input, where new apps play and record. Click for the list (a virtual one too, as Easy Effects Sink and Source, each by its own name): click one to make it the default, or ⌖ to glide to it |

### Listening (cue)

| | |
| --- | --- |
| CUE key · LEVEL | CUE mode (LED lit): the jack under the pointer gets a thin ring; click it to listen to it, in the default output (filled cyan; as many as you like, mixed), click again to stop; CUE again or Esc stops them all. What is listened to wakes if it was asleep (a mic), as a cord into it would, and sleeps again after. LEVEL sets how loud, without touching any app's or device's volume. The output you listen on, and its MONITOR, can't be heard (they would feed back) |
| Patching in CUE mode | a jack's black hole still patches (the pointer turns into a crosshair): pull a cord out, move it, plug a new one; the ring round it listens. What is heard follows the new patch |
| In ENGINE | in CUE mode click a port to hear it, again to stop (the port a click would take is framed; red where it would feed back). One port is one channel: FL in the left ear, FR in the right, the rest in both; an input port hears what comes into it. A jack and its ports are one sound: kept on in either place, it stops in either; one channel of a stereo jack kept on fills half of its disc |

### The desk and the rack

| | |
| --- | --- |
| Drag a device | on the desk it stops at other devices and slides along them, and sticks lightly to their edges and centres, with a guide line (G: place freely; ALIGN is off in the rack). In the rack it takes another slot (into the other rack too), the rest making room; near the window's top or bottom the rack scrolls under it |
| RACK · V, or RAILS / DESK | RACK (R) shows the devices, screwed into a 19" rack or anywhere on a desk: the switch in VIEW (V) takes the other view; each keeps its desk place. Each LAYOUT key has its own key on the keyboard, M MIXER, R RACK, E ENGINE, and shows its screen; pressed again it stays there |
| The rack | the window is the rack, always at 100%: its rails at the window's sides, units numbered from the top. Every face is as wide as the rack: vents take what its frames don't need (all of it on a card that is off), and frames that don't fit go on to another unit (2U, 3U…): the lower units fill first, the whole width (under the name and screen too), the unit beside the name takes only what is left over; in each unit the frames go from the left (inputs, then outputs), vents after them. A face is at least as wide as its name and screen, or its widest frame (on a unit of its own): only a narrower window scrolls sideways (Shift+wheel, or drag). When the devices don't fit the window's height in one rack, racks stand side by side, as many as it takes (each still as wide as its widest device needs), the devices going down the first and on into the next, split so the racks come out evenest. ARRANGE puts the devices in the order of the signal flow (sources at the top). It goes no higher than its first device; below, as far as its last device or the lowest cord (further while the window is taller) |
| FRONT ⇄ REAR · Tab | the rack seen from the front or from behind, as a real one: the front has each device's controls (screen, keys, knobs, meters) and no jacks or cords, so nothing hangs over them; the rear has the jacks and cords on plain metal, each frame printed round its jacks, packed from the left, and cords are patched there. At once, no animation; a device takes as many units on either side. In the rack only: the desk shows each device whole |
| Wheel in the rack | scrolls it up and down (the rack doesn't zoom); bars at the window's edges show there is more. While it scrolls, a knob passing under the pointer isn't turned. Carrying a plug near the top or bottom edge scrolls the rack that way, to reach a device out of sight, down to one empty unit past the last device |
| MORE ▾ | in a narrow window the top panel makes room: the logo goes first, then groups fold into MORE from the right. Keys the screen can't use aren't on it at all. MORE drops them below the panel as they are |
| A, or ARRANGE | devices with cords in columns by signal flow (sources left), ordered so cords cross less; the unused ones after them, kind by kind (sound cards, apps, MIDI), in rows shaped to the window so the faces come out as big as they can |
| F | fit everything in the window; in the rack, back to its top |
| L | lock devices in place |
| C, or CABLES | cords shown, faded or hidden |
| Drag empty space, or right/middle drag · wheel | pan · zoom |
| Ctrl+S or SAVE / Ctrl+O or the LCD | save a new preset / pick one from the list (the LCD shows the one in use) |
| P, or HIDE PANEL / SHOW PANEL | hide the top panel, the window all desk, rack, MIXER or ENGINE, and bring it back: the key at the status bar's right end, or P, in every screen. Remembered across restarts |
| Esc · Ctrl+Q | close a list, leave CUE mode · quit |

### MIXER: a console

MIXER (M) shows what the rack shows as a mixing console, for setting volumes and choosing where
things play without cords. Left to right, as on a hardware console: INPUTS (the microphones),
APPS (each app's INPUT and OUTPUT) and OUTPUTS (the default one too, MAIN lit on it); each
group by name, A to Z (the defaults too: nothing jumps when they change).

| | |
| --- | --- |
| Module | one strip in a frame of its kind's colour: a device's input or output, or an app's. Its band says whose it is and which frame; a click on the device's name opens ENGINE with the frame's block (the status bar says its #id), or, on a card that is off, with the card's device. The keys are in titled groups: PLAY ON / RECORD FROM on an app, SETUP on a device; then VOLUME (GAIN). All modules are as tall as the tallest; in a low window the faders become the rack's knobs. A card that is off has a grey band saying OFF and its PROFILE |
| PLAY ON / RECORD FROM | on an app's strip, a key for each output (input) shown, its red LED lit where the app plays (records). Click to link it there or not: as many at once as you like. Ctrl+Z undoes it |
| MAIN | on an output's (input's) strip, lit amber on the default: make it the default, where new apps play (record) |
| ALL HERE | every app that plays (records) moves here, and it becomes the default |
| PROFILE · PORT | small amber screens with the card's profile and port: click for the list |
| CUE · MUTE · SPLIT | listen to it in the default output (CUE mode, as on the rack); mute it; a fader for L and one for R (on a surround node, its parts: FRONT, REAR, CENTER, LFE… beside its MASTER, each with its fader and CUE, a pair its own SPLIT; no MUTE on a part, PipeWire mutes only the whole node). Keys flush with the panel, side by side in one hole, ivory, lit from behind in their colour while on. No key stays pushed in: each goes down while you hold it and does what it does when you let go over it. Each key has its own place; a key that would do nothing isn't there |
| VOLUME / GAIN fader | the volume (GAIN on what comes in), as the rack's knob, on its cap (0 to 150%, red past 100%): drag, or the wheel over it (Shift: finer); double-click: 100%. Beside it the meter, after the volume. An app without a volume in PipeWire (a DAW's engine) says so. In a low window, the rack's VOLUME and BAL knobs instead |
| Drag empty space · wheel · scroll bars | scroll the console; the bars show where it goes on beyond the window, and their thumbs can be dragged |

### ENGINE: what PipeWire really has

ENGINE (E) shows PipeWire's own graph, for when you want to know what is really going on: what
the panels leave out, which clock drives what, and why something crackles. Links can be made and
taken away there too.

| | |
| --- | --- |
| Blocks | a block per node, grouped under the driver that clocks it (NOT RUNNING: nothing clocks it now, no CPU used). Coloured by its kind, as its frame on the rack (sink, source, playback, recording, MIDI, duplex, no class; video, a camera or a shared screen, is only here: ADR 0019), Patchcord's own meters and cue too (tagged PATCHCORD): its head is a band of that colour with its name, as a frame's. Its ports are ears on its edges, inputs left, outputs right, each in its group's colour, as its jack's ring; a light shows if it runs, idles, sleeps or had xruns |
| Where they go | by their links as they are now, left to right: no links; only links out; links in and out, a column further for each step along; only links in, then Patchcord's meters and cue. Each group takes as many columns as fit a wide view, and no link runs through another block's port. When the graph changes, the blocks glide to their new places |
| Links | one curve each, in the colour of the port they come out of; faded when paused, dashed when they only listen (meters, the cue), red when the ends share no format |
| Click | a node, port or link turns amber with what belongs to it, and its details open on the right, PipeWire's data as it is: INFO (the object, its info fields: state, error, direction, a link's format…, and what points to it: a node's ports with their links, a device's nodes), PROPS (every property, by namespace), PARAMS (every param, folded: a click opens one), TIMING (the profiler's fields for a node), CONN (a port: what it can link to). A search over PROPS, PARAMS and CONN; an id is a link to its object; a click on a row copies its value (Ctrl+click: key = value; Ctrl+click on a param: all of it), on Wayland. What Patchcord adds (where it is on the desk, SHOW ON DESK; numbers worked out from the profiler's) is apart, under PATCHCORD |
| Making links | drag from a port to another (the ones that take it get a ring; near the edge the graph follows), or a block's head onto another block (all its channels, FL to FL, FR to FR, mono to both); or click a port: its details' CONN tab lists every port it can go to, a click on one links it or unlinks it (LINKED, in amber). A chosen link goes with Delete, but not Patchcord's own (its meters' and its cue's): they stay, and a notice says so; one taken away by another program comes back. Ctrl+Z undoes it, as a cord |
| FIND · SHOW or Ctrl+F | a card over the graph: type a name, an id, a class or a port's name, and the blocks that match turn amber, the rest fade; Enter (Shift+Enter, the arrows) goes to the next (previous) one and opens its details. A match hidden by a switch below is said, with a key to show it. ALSO SHOW's switches: Patchcord's meters, MIDI, what isn't running, PipeWire's internal drivers, each with how many it shows. The key says how many blocks are hidden; Esc closes the card |
| DIAGNOSTICS | the tables below: SERVER (what PipeWire itself is doing: the clock, the quantum, the DSP load with its last 45 seconds, xruns, drivers, version, session manager, allowed rates, objects, and HEALTH: how many errors and warnings), TOP (as `pw-top`: each driver and its nodes, the last half second's timings), ISSUES (only what is wrong, worst first, each ERROR in red or WARNING in amber: a node or a link in error with PipeWire's own reason, xruns, a cycle over 70% busy, a stream resampled), OBJECTS, METADATA, EVENTS. **SAVE REPORT** writes it all to a text file for a bug report, asking where in your desktop's own file dialog (without one, into your home folder), volumes, cards' profiles and ports too, without your user and host names, MAC addresses or the titles of what plays. |
| ? or LEGEND | how to read the graph: colours, lights, links, tags, groups |
| D or DIAGNOSTICS | shows the tables below or puts them away (its arrow says which way); it counts the issues |
| Drag · wheel · F · Esc | pan · zoom · fit · deselect; R, M or RACK / MIXER leave it |

Settings and presets are plain text files in `~/.config/patchcord`: `settings.txt` (cords, lock,
lining up, colours, the cord lights, the screen it was closed on (MIXER, ENGINE, the rack on its rails or the desk), window size, where devices sit, the rack's order, hidden devices) and `presets.txt` (each preset's links, split jacks, layout, volumes, the
cards' profiles and ports, and the default output and input, by PipeWire's names). Loading a
preset takes away the links between devices it knows that it doesn't have; devices started later
keep theirs. The Flatpak keeps them in `~/.var/app/io.github.bewzaalex.patchcord/config/patchcord`
instead.

`patchcord --render out.png [rack [rear]] [demo] [split] [hover | held] [save | presets | defaults | hidden] [profile[=NAME]] [port[=NAME]] [only=NAME,…] [size=WxH]`
draws the current graph to a PNG without opening a window, with its live signal levels: in the
rack (its front; `rear` from behind, its jacks and cords), with a few cords added to the picture only (`demo`, for screenshots), every stereo jack
split, the pointer on a jack, a cord's end in the hand, a drop-down or a card's list open, only
some devices, or at a given size (`PATCHCORD_SCALE` sets the scale, 1.5 by default).
`patchcord --render out.png engine [select=NODE|ID] [tab=server|top|issues|objects|metadata|events]
[itab=info|conn|props|params|timing] [shut=bottom] [legend] [size=WxH] [report=FILE]` draws ENGINE
the same way, after letting PipeWire's profiler run for two seconds (`report` also writes what SAVE
REPORT would); MAC addresses in names are masked. `patchcord --render out.png engine specimen`
draws every kind of block, link and band ENGINE draws, from a made-up graph.
`patchcord --render out.png mixer [size=WxH]` draws MIXER, its meters measuring for a second.
`patchcord --record DIR` plays a short scripted session on the current graph and saves it as
frames for the README's animation; neither changes anything in PipeWire. `PATCHCORD_DEBUG=1`
prints which GPU it uses and PipeWire's errors that are otherwise expected noise;
`PATCHCORD_FRAMES=1` prints every slow frame and what took the time (or `PATCHCORD_FRAMES=FILE`
writes it to a file), for reports about the app feeling slow.
`patchcord --report REPORT.txt` draws a saved report's rack and MIXER as its sender's Patchcord
showed them (`REPORT-rack.png`, `REPORT-mixer.png`), and
`python3 tools/report_graph.py REPORT.txt [OUT.svg|OUT.png]` draws it as a
schematic: every node, its ports and how they are linked, its state and volume, and the
report's ISSUES; it reads only the report.

### Bluetooth headsets: when the microphone switches on

A Bluetooth headset can't play in high quality and use its microphone at the same time: its
hi-fi profile (A2DP) has no microphone, and its headset profile (HSP/HFP) has one but sounds
like a phone call. Its MIC is there in every profile, and PipeWire's session manager,
WirePlumber, switches the profile by itself. It goes to the headset profile while both hold:
something is reading sound from MIC, and an app's recording stream is connected to it (through
Patchcord's DENOISE, MIMIC and ON AIR too: WirePlumber takes them for filters and follows the
cord on up to MIC). When either stops, it goes back to hi-fi a couple of seconds later. (Behind
MIC is WirePlumber's own plumbing, the real microphone and a capture stream, listed under SYSTEM
in the HIDDEN list.) Patchcord leaves this to WirePlumber, and shows each switch on the card's
screen and in its PROFILE list. Patchcord's own meters never switch it: they only listen.

This is why the profile can seem to change by itself. Many recording apps, DAWs and sound editors
among them, open their input as soon as they start and keep it connected, without recording. The
headset then stays in hi-fi until something wakes MIC: the app starting to record, but also
another program only measuring it, such as the desktop's volume panel showing input levels.
While that panel is open the headset switches to its headset profile, and back once it closes.
To keep hi-fi, choose another input in that app, or pull the cord out of the app's INPUT.

## Development

Bugs and plans are [issues on GitHub](https://github.com/bewzaalex/patchcord/issues), the Flatpak build in
[packaging/flatpak](packaging/flatpak/README.md), and how releases are made in
[docs/RELEASING.md](docs/RELEASING.md).

## License

MIT, see [LICENSE](LICENSE). The Noto fonts in `assets/fonts` are under the SIL Open Font License
(`assets/fonts/OFL.txt`).
