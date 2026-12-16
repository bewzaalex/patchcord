Version 0.9.2
-------------
Released: 2026-12-17

Patchcord 0.9.2 tells its own nodes from others' in a Flatpak, and draws the graph's light and a selection more cleanly.

- In a Flatpak, other programs' nodes are no longer taken for Patchcord's own: it knows its own by the client PipeWire gives its connection, not by a process id every Flatpak program shares, so their ports can be linked and their links moved and taken away
- The graph's room's light changes smoothly, with no rings where one shade meets the next
- A selected port's pill stops against its block's line; a selected node's dots are drawn over its frame, their rings whole

Version 0.9.1
-------------
Released: 2026-12-16

Patchcord 0.9.1 fixes what its second review found, and a Bluetooth headset's codec switch.

- A Bluetooth headset's profile changed is waited for while it switches codec, up to codec-switch-wait; a device that ends with another profile or route than asked is said to have it, not to have refused
- A node whose ports come after it appears, as Carla's do, is as tall as its ports where it stands, nothing drawn over it
- Under the hood: a cell its tables cut is whole in a tooltip; EVENTS and MESSAGES scrolled up stay where they are as their oldest go
- Undo and redo are dimmed while the connection to PipeWire is lost, their tooltips saying why
- Past toast-count the oldest message goes, an error too, but the lost connection's
- A group's arrows are dimmed only with its frame
- What Patchcord writes on standard error says what it does instead; a failure drawing text is written once, not each frame
- PW-TOP's profiler costs less: only the cycle shown is read

Version 0.9.0
-------------
Released: 2026-12-14

Patchcord 0.9.0 looks and reads more as the desktop around it, and says what PipeWire leaves unsaid.

- The system's fonts, as fontconfig chooses them; font.sans, font.mono and font.size in the settings, the window's parts drawn as large as font.size asks
- The graph's room lit, brighter a little above its middle (render.scene_light); the panels cast one soft shadow
- Devices a panel in the graph's corner, scrolling where its lines don't fit; in a narrow window a band under the toolbar
- In a small window one panel at a time, those that were on coming back as it grows
- A profile or a route a device refuses without a word is now said: PipeWire passes on no such refusal, so Patchcord reads the device back
- A link PipeWire turns to init as its node suspends, untold, is read again and shown as it is
- Undo and redo never touch another program's ports that took the ids of ports gone
- Find goes through its matches as text is read; 1:1 is exactly 1; F keeps a wide graph's left in sight; the toolbar's groups each parted by a line
- A metainfo for software centres; in a Flatpak, Devices can change profiles, routes and the default as elsewhere

Version 0.8.0
-------------
Released: 2026-12-12

Patchcord 0.8.0 is a new start, built from a specification: Engine, the graph of every PipeWire node, port and link, made and taken away by hand; Devices, for each audio device's profile, routes and the default input and output; Under the hood and the inspector, for all PipeWire has, as it has it. Rack and Mixer, which 0.7 had, are not in it yet. Packages for Ubuntu 24.04 and 26.04, Debian 13, Fedora 44 and 45, Arch (PKGBUILD) and a Flatpak, amd64 and arm64.

Version 0.7.7
-------------
Released: 2026-11-30

Fixes: Patchcord no longer crashes as it quits on Wayland.

Version 0.7.6
-------------
Released: 2026-11-30

Devices Patchcord makes itself, from the rack's free unit: ADD DEVICE.

- WAVEMAKER, a signal generator: sine, square, saw, white or pink noise, FREQ across the decade RANGE chooses. It comes in the default output, muted: press MUTE to hear where the sound goes
- AMBIENCE, background sounds worked out as they play, no samples: wind, sea, rain, a stream, fire or crickets, in stereo, with INTENSITY, TONE and WIDTH
- DENOISE takes the noise out of a microphone (rnnoise): a scope of the last 8 s, THRESHOLD, HOLD, RANGE, MIX, BYPASS, and LEARN to set it for you
- ON AIR, a microphone for apps made of whatever you patch into it, push-to-talk built in: OPEN, PTT or PTM, its own key from the desktop's global shortcuts (KDE, GNOME 48 and later) that works in games too, TAIL, and a NOTICE sound in your ears as it goes on and off air
- Each kind of unit has a paint of its own, and is named so in other programs' volume panels (Patchcord On Air, Wavemaker…)
- In the rack, a frame too long for a unit is torn over two, as a real one would be cut
- Fixes: a virtual source (Easy Effects Source) can be chosen as the default input; a new unit takes the lowest free number of its kind; a node's stereo pairs without a volume share one frame; frames no longer run past a narrow window's faces

Version 0.7.5
-------------
Released: 2026-11-29

The top panel can be hidden, and SAVE REPORT asks where to save.

- HIDE PANEL at the status bar's right end, or P, hides the top panel wholly, so the desk, the rack, MIXER or ENGINE take the whole window. SHOW PANEL, in the same place, or P again brings it back. It is remembered across restarts
- SAVE REPORT asks where to save the report, in your desktop's own file dialog (KDE's, GNOME's), the Flatpak too. Without one, it goes into the home folder as before
- Fixes: a card's outputs come in its own order (HDMI 0 before HDMI 1), not as PipeWire happened to number them, on the rack and in MIXER

Version 0.7.4
-------------
Released: 2026-11-28

Surround: every channel of a 5.1 or 7.1 device or stream can be set, on the rack and in MIXER.

- A node of more than two channels with a volume each (an HDMI output in 5.1, a 7.1 card, a 5.1 stream, a mic array, a card's Pro Audio profile) is a frame for each part, by its channels' positions: MASTER (the node's own volume and mute, and a meter of its loudest channel), a stereo frame for each pair (FRONT, REAR, SIDE…, with VOLUME, BAL and SPLIT) and a mono one for each channel without a partner (CENTER, LFE, AUX0…)
- Such a node starts a unit of its own, its frames wrapping onto more units one at a time; channels of the same position (UNK, none) are a frame each, numbered
- MIXER: such a node is one strip, its MASTER; its SPLIT opens its parts beside it, each with its fader and CUE, a pair with its own L and R
- The rack: a device of three units or more puts frames beside its name and screen; a device whose first unit has no frames has its name in full across it; narrow room beside a frame gets vents where the field runs on

Version 0.7.3
-------------
Released: 2026-11-27

ENGINE's inspector shows PipeWire's data as it is, and the rack's vents are a honeycomb.

- ENGINE's inspector shows what PipeWire gives, as it gives it: every object's info fields (state, error, a link's format, a module's file and arguments), all its properties, and every param of nodes, ports and devices (a card's profiles and routes too), folded until opened, with PropInfo's own descriptions beside the Props they describe
- Its tabs in one order everywhere (INFO, PROPS, PARAMS, TIMING, CONN); a search over properties and params, properties by namespace, an id a link to its object; what Patchcord adds stands apart under PATCHCORD
- A click on a row copies its value (Ctrl: key = value), on Wayland
- The rack's vents are a fine honeycomb, as high as the frames, running on from one unit into the next, so a device of several units reads as one; a line down each side between the screws
- Frames without a darker inside, so their colours sit well on every paint
- Fixes: a card whose profile is off says OFF, not SUSPENDED, and its screen no longer runs off at the bottom; SPLIT replaces the cords at once, none falls; a volume note with its frame's name no longer runs off the screen; a touchpad scrolls ENGINE's details and tables as far as the fingers move

Version 0.7.2
-------------
Released: 2026-11-27

One light over everything, orange outputs, steadier dragging in the rack, and a cleaner, quicker inside.

- One light falls over all the devices, in the rack, on the desk and in MIXER: the corner nearer it as the paint is, the far one in shade; no device has a light of its own any more, so a stack no longer looks wavy
- A device carried in the rack casts its shadow over everything under it; its neighbours make room only once it passes their middle
- Cords' shadows go into the jacks with them; knobs, faders and screws cast their shadows the same way
- MIXER: a click on a device's name opens ENGINE; on a card that is off, with its device chosen
- Outputs in orange instead of brown; PipeWire's own nodes in a dark olive; the rules in a frame printed, the one before its knobs in the frame's colour
- No screws on the desk: a device there isn't screwed to anything
- Fixes: ENGINE no longer rebuilds 25 times a second while sound plays; a cue link taken away is made again; the profiler starts when ENGINE is the screen opened at start; the status bar in CUE says only what is heard

Version 0.7.1
-------------
Released: 2026-11-26

A lighter, quieter look; ENGINE's diagnostics in tabs; CUE that wakes what it listens to.

- Devices more compact: a three-line screen, keys level with the frames, less room above and below; jacks without the hex nut, all nickel
- Hardware painted navy, PipeWire's own nodes graphite green; thinner cords, all alike
- MUTE, SPLIT, CUE and MAIN are keys flush with the panel, side by side in one hole, lit from behind in their colour; on the rack they act when let go, as in MIXER
- A frame's name opens its block in ENGINE (no #id key); no HIDE key on a device with cords
- CUE listens only to the jacks you click, and wakes a sleeping source (a microphone) while it listens; no listening on hover or Alt
- ENGINE: the strip above the graph becomes DIAGNOSTICS' SERVER tab; FIND · SHOW to search and choose what shows; ISSUES lists only what is wrong, as ERROR or WARNING
- Meters light red only past 0 dBFS; the balance on the screen as each channel's volume, nothing jumping as it turns
- Patchcord's own links (meters, the cue) can't be deleted, and a meter's link mends itself
- The screen last open (rack, MIXER or ENGINE) opens again next time

Version 0.7.0
-------------
Released: 2026-11-25

MIXER, every device and app as a mixing console; links made in ENGINE; reports that keep the whole state.

- MIXER (M): every device and app as a module of a console, by what it does: faders, MUTE, CUE, where each app plays or records from, the defaults, a card's profile and port
- DESK is now one of RACK's two views, on a switch in VIEW; a key a screen can't use is left off the panel
- ENGINE links ports: drag from a port to another, or pick from a port's LINK FROM / LINK TO lists in its new CONN tab; undo works
- SAVE REPORT keeps volumes, mute, cards' profiles and ports, still without your user and host names, MAC addresses or the titles of what plays
- A sound card's frames are named so they can be told apart: a laptop's three HDMI outputs are HDMI 1, HDMI 2, HDMI 3, its microphones by their names
- Video (a camera, a shared screen) is shown in ENGINE only, for now
- Fixes: MIDI bridges shown as apps on newer PipeWire (1.6.11), names lost from reports

Version 0.6.0
-------------
Released: 2026-11-20

Listening that wakes nothing up and works in ENGINE too; ENGINE laid out by how things are linked.

- Listening (cue) has streams of its own: it no longer wakes sleeping devices or adds xruns, and LEVEL is remembered
- In ENGINE, CUE mode: click a port to hear it, one channel in its own ear; the port a click would take is framed, and what is heard is filled cyan
- In CUE mode a jack's hole still patches: pull a cord out, move it, plug a new one, and hear the result; the ring round it listens
- A jack kept on fills its disc, half of it for one channel; a split pair gets one mark round both
- ENGINE lays blocks out by their links: what only sends on the left, chains in the middle, what only takes on the right; no link runs through another's port, and blocks glide when the graph changes
- ENGINE's tables and details scroll smoothly, with a scrollbar
- Signal meters are left out for muted frames
- Faster: cords no longer settle again on every frame while devices glide
- Fixes: a crash some time after streams came and went, a touchpad running knobs to their end, lists opening off the bottom of the window, MAC addresses in pictures

Version 0.5.0
-------------
Released: 2026-11-19

ENGINE shows what PipeWire really has; and the app is faster, lighter and fits narrow windows.

- ENGINE (E): PipeWire's real nodes, ports and links, grouped by the driver that clocks them and coloured by what they are; click one for its details, its timing and where it is on the desk
- A strip with the clock, quantum, DSP load, xruns and health, and diagnostics below: TOP as pw-top, ISSUES with what to do about them, OBJECTS, METADATA and EVENTS
- SAVE REPORT writes all of it to a text file for a bug report, without your user and host names, MAC addresses or the titles of what plays
- A legend (?) explains ENGINE's colours, lights, links and tags
- Narrow windows: the top panel folds what doesn't fit into MORE, and ENGINE shows what matters most first
- Faster: cords are drawn by the GPU, sharp at any zoom; pictures are drawn in the background, so zooming, dragging and switching screens no longer stall; the desk and the rack switch at once
- Less memory: it is given back after big pictures
- Signal meters show the signal itself, before the software volume
- The hover and found glows are gone, and ALIGN is off in the rack, where it does nothing
- PATCHCORD_FRAMES=1 prints slow frames and what took the time, for reports about speed

Version 0.4.0
-------------
Released: 2026-11-18

Easier to read: plain names, sound flowing left to right, and a light in the cords.

- A sound card's inputs and outputs are named by what they are, following the port in use: SPEAKERS, HEADPHONES, HDMI, BUILT-IN MIC, MIC
- REC OUT, a copy of what an output plays, sits inside that output's frame
- On every device what makes sound is on the left and what takes it on the right, so sound flows left to right
- Every audio input and output has its own signal meter
- FLOW: a light runs inside every cord from its output to its input
- Hide devices you don't use with their HIDE key; the HIDDEN list shows them again, and what Patchcord always leaves out
- Bigger apps spread over two or three units, balanced, with vents where a unit has nothing to show
- A Bluetooth headset shows one MIC; WirePlumber's plumbing behind it is left out, as are apps' monitors
- ARRANGE packs the desk to fit the window
- Fixes: a face now redraws when its port changes (plugging in headphones)

Version 0.3.0
-------------
Released: 2026-11-18

A mixer on every device, and listening to any jack.

- VOLUME or GAIN, a push-push BAL knob and MUTE beside the jacks of each app stream and each device's output and input, as in pavucontrol
- Sound cards: their hardware volume, a PORT list (speakers, headphones, microphones) with latency offsets, beside PROFILE
- The default output and input on the top panel's screen, with a list to change them and find them on the desk
- Cue: hold Alt over a jack to hear it in the default output, or turn on CUE mode to keep several playing, with its own LEVEL
- An app with several streams (Teams, a browser's tabs) is one device with a numbered frame for each stream, each with its own controls and meter
- At most three frames side by side: bigger devices grow to two or three units
- Coloured bands by kind of group (K), meters in each frame, and a slimmer rack
- Presets also keep volumes, profiles, ports and the defaults

Version 0.2.2
-------------
Released: 2026-11-17

Stereo signal meters again.

- The signal meters show both channels: sometimes only the left one moved, with an app's right channel measured as its left, when PipeWire changed a meter's ports while setting it up

Version 0.2.1
-------------
Released: 2026-11-17

A fix for patching, and an animation in the README.

- While a cord's end is in the hand, a jack already patched to its other end no longer glows as a place it fits: it takes no second cord, and the cord used to fall out there
- The README shows Patchcord in use: cords patched, a device dragged into line, the rack and back

Version 0.2.0
-------------
Released: 2026-11-17

Lighter cords that hang like real ones, as in Reason; devices that line up and never lie over one another; and fixes for hovering, SPLIT and JOIN.

- Cords end straight in their jacks instead of in right-angle plugs: they simply hang between their jacks in smooth curves, with no loops, kinks or turning plugs
- Cords hang in deep, calm curves like real cords, dropping out of their jacks; the SAG knob is gone
- A cord pulled out of a jack comes out in a smooth curve, instead of a coil that unrolls
- Cords follow their devices smoothly when they move, as when switching between desk and rack
- When a cord is dropped, the jack its other end is still in keeps its place until the cord has gone
- A split stereo jack shows its L jack above its R jack, both keeping the stereo jack's gold ring
- SPLIT and JOIN carry over to every stereo jack patched to it, and on from there, so a stereo jack is never patched to a split one by two cords that each carry one channel
- Devices on the desk line up: a dragged device's edges and centre stick lightly to those of the others, with a guide line, and it sits neatly right beside, above or below one; a button on the panel (G) turns this off to place devices freely
- Devices on the desk never lie over one another: they can't be dragged over each other, they make room when one grows, and a device that comes back no longer lands on top of another one that took its place
- JOIN on a split input jack joins the app output it is patched to as well, like JOIN on the output did
- Hovering a jack, cord or device no longer makes the cords blink, and hovering one without cords leaves the others as they are

Version 0.1.0
-------------
Released: 2026-11-16

First release.

- The live PipeWire graph as device panels with jacks, signal meters and state
- Patch cords with physics, and right-angle plugs drawn to scale
- Patching with the mouse: pull out, move and drop plugs; undo and redo
- SPLIT and JOIN for stereo jacks, carried over to the jacks at the other end
- Desk and rack layouts, presets, and settings kept as plain text files
- The jacks a plug fits glow while it is in the hand; hover for tooltips
