# What people want from pavucontrol and qpwgraph

Research of 2026-11-29: why Linux users look for and install **pavucontrol** (PulseAudio Volume
Control, used with PipeWire through pipewire-pulse) and **qpwgraph** (rncbc's Qt PipeWire
patchbay; Helvum, Carla, QjackCtl for comparison). It covers what they ask on forums before
someone says "install pavucontrol" or "use qpwgraph", and which features they use. It is meant
to steer the ROADMAP: what Patchcord already does of it, and what it lacks.

## How it was made

- **Sample:** about 100 pages, roughly 60 for pavucontrol and 43 for qpwgraph:
  - the Arch BBS and wiki, Manjaro, Fedora, openSUSE, Mint, EndeavourOS, Zorin, Garuda;
  - Launchpad, the KDE and GNOME bug trackers, freedesktop GitLab (read through the GitHub
    mirror), the rncbc/qpwgraph issues and rncbc.org;
  - Lemmy, the OBS, Ardour, Audacity and Framework forums, the Debian lists;
  - System76, It's FOSS and Baeldung guides, Fedora's and Audacity's docs.
- **Gaps:** the search tool gave next to nothing from reddit.com, Ask Ubuntu, Super User,
  linuxmusicians.com or Unix & Linux StackExchange, so those are under-represented. Many threads
  are from the PulseAudio years (2012–2022).
- **Counts:** a count is roughly how many of the sampled threads the need came up in, from
  snippets more than full reads. Read them as an order, not as numbers.

## The needs, most frequent first

| # | Need | ≈ threads | From | Patchcord (2026-11-29) |
|---|---|---|---|---|
| 1 | **Send an app's sound where it should go**: a game in the headphones and music in the speakers; a game or music into Discord or a call; separate OBS tracks | ~23 | both | yes: cords, MIXER's PLAY ON / RECORD FROM |
| 2 | **Links that stay** after a reboot, an app's restart or a device plugged in again. qpwgraph's top reason to be installed and its top complaint: WirePlumber links streams again its own way | ~20 | qpwgraph, pavucontrol | partly: presets; WirePlumber relinking is an open problem (ROADMAP); a preset loaded at start is issue #9 |
| 3 | **A card's profile**: HDMI or DisplayPort silent, "no sound", a card in Off. The desktops' settings show ports, not profiles | ~14 | pavucontrol | yes: PROFILE; a card that is off stays, with its PROFILE |
| 4 | **A Bluetooth headset's mic**: none in A2DP; in HSP/HFP the sound turns poor and mono | ~10 | pavucontrol | yes: its profile, and the README explains it |
| 5 | **Virtual devices**: a null sink, a loopback, a bus, hearing your own mic. Neither tool makes nodes, so people use `pactl` or config files | ~10 | both | no: ROADMAP, "Virtual devices from the rack" |
| 6 | **Pro audio**: an interface's channels into a DAW or JACK apps, the Pro Audio profile (AUX0…n) | ~10 | both | yes: ports by channel, surround and AUX frames (0.7.4) |
| 7 | **Is the mic working**: detected, muted, the right port, a live level meter | ~9 | pavucontrol | yes: meters on inputs |
| 8 | **The default device, and mute**: the first step of every "no sound" guide | ~9 | pavucontrol | yes: MAIN, MUTE |
| 9 | **Recording what the computer plays** through a monitor source ("Monitor of …") for Audacity, OBS, ffmpeg | ~8 | pavucontrol | yes on the rack: the MON jacks; MIXER's RECORD FROM not checked for monitors |
| 10 | **Two outputs at once**: speakers and headphones, stereo to the front and rear of 5.1 | ~7 | qpwgraph | yes: several cords, or PLAY ON on several |
| 11 | **The port**: headphones or speakers, the front jack, when jack detection fails | ~7 | pavucontrol | yes: PORT ▾, unplugged ones marked |
| 12 | **Where does my sound go**: looking at the graph to debug | ~6 | qpwgraph | yes: ENGINE, DIAGNOSTICS and ISSUES |
| 13 | **Volume above 100%** for quiet sources | ~5 | pavucontrol | yes: up to 150% |
| 14 | **An effects chain in the path**: EasyEffects, Carla, rnnoise | ~5 | qpwgraph | patching it, yes; effects of our own, no (ROADMAP) |
| 15 | **One app's volume and mute** | ~4 | pavucontrol | yes |
| 16 | **Left/right balance** | ~4 | pavucontrol | yes: BAL |
| 17 | **A port's latency offset** (Bluetooth and video in sync) | ~4 | pavucontrol | yes: in the PORT list |
| 18 | **MIDI**: a keyboard into a synth or a DAW | ~3–4 | qpwgraph | patching it, yes; an activity blink is issue #7 |

## What people complain about

### pavucontrol

- **The Off trap** (~6): a card set to Off vanishes from every mixer, and users can't find how to
  bring it back.
- **Choices don't survive a reboot** (~7): the default sink, the fallback device, volumes and
  balance come back as they were, and it is unclear whether pavucontrol or WirePlumber keeps
  what.
- **Confusing names**: fallback vs default, "Monitor of …", profile names, "unplugged" on a port
  that works.
- **Streams show only while they play or record**, so users think an app is missing. A mic's
  meter may not move until something records.
- **Small losses**: the channel lock isn't remembered, and a volume brought to 0 loses the
  balance.
- **Missing**: no loopback, no auto-mute switch.
- **Clutter**: the Recording tab fills with Plasma's volume-meter streams and peak detectors.
- **Breakage**: it hangs on "Establishing connection" when pipewire-pulse is down, and the
  latency offset sometimes does nothing on PipeWire.
- **No graph**: it is a mixer without links. Routing and saving connections send people to
  qpwgraph or Helvum; pwvucontrol is the PipeWire-native alternative.

### qpwgraph

- **Links don't stick, and it fights WirePlumber**: WirePlumber relinks streams to the default,
  which gives doubled or late links. Its author says pinned links that clash with WirePlumber's
  rules are WirePlumber's to solve.
- **Activate and Exclusive are blunt**: Exclusive is global. It cut a music player, broke
  screen sharing after an update, and fights DAWs. People ask for it per node, or as "negative"
  routing.
- **No rules**: people want "if OBS runs, link X", "if the Focusrite is there, link Y", and regex
  for new instances (Firefox-2, Firefox-3). New instances and replugged interfaces aren't patched
  again.
- **No virtual devices**: it pairs with `pactl` or config files, and nodes vanish when an app
  stops playing.
- **The rest of a mixer is missing**: no per-link or per-device volume, no default device, no
  meters, so pavucontrol stays open beside it.
- **Clutter and layout**: nodes move by themselves, there is no hiding by type, OBS shows
  several confusing entries, and the filter's regex is buggy.
- **Mixing into a mic is crude**: the far end can't balance the music against your voice, and
  you cut links by hand to stop sharing.

### Helvum and the others

- **Helvum** is simple but not obvious (links are hard to delete) and saves nothing. Debian
  testing dropped it in 2025-10.
- **Carla** is recommended for effects; **coppwr** for low-level inspection.

## What it means for Patchcord

- **Already its strength**: it is pavucontrol and qpwgraph in one: cords, volumes, meters,
  profiles, ports, the default device. qpwgraph users keep pavucontrol open beside it.
- **Wanted most and missing**, all three on the ROADMAP or in issues, but higher in demand than
  their place there says:
  1. Links that stay: across restarts, without fighting WirePlumber; a preset at start (#9).
  2. Virtual devices: a null sink and a loopback.
  3. Routing rules.

## Sources (a selection)

pavucontrol:
- https://bbs.archlinux.org/viewtopic.php?id=221063
- https://forums.opensuse.org/t/hdmi-sound-device-is-not-detected/128750
- https://bugzilla.gnome.org/show_bug.cgi?id=707944
- https://wiki.archlinux.org/title/Bluetooth_headset
- https://forum.manjaro.org/t/bluetooth-handsfree-head-unit-hfp-profile-with-pipewire/114090
- https://gitlab.freedesktop.org/pulseaudio/pavucontrol/issues/40
- https://bbs.archlinux.org/viewtopic.php?id=305443
- https://community.frame.work/t/fedora-41-13th-gen-intel-core-microphone-not-working/64010/1
- https://fedoraproject.org/wiki/QA:Testcase_PipeWire_Pavucontrol_Basics
- https://wiki.archlinux.org/title/PulseAudio/Troubleshooting
- https://help.ubuntu.com/community/SoundTroubleshootingProcedure
- https://support.system76.com/articles/audio
- https://gitlab.gnome.org/GNOME/gnome-control-center/-/issues/262
- https://discussion.fedoraproject.org/t/app-volume-mixer-to-control-output-device-specific-app/74856
- https://manual.audacityteam.org/man/tutorial_recording_computer_playback_on_linux.html
- https://bugs.kde.org/show_bug.cgi?id=245741
- https://trac.ffmpeg.org/wiki/Capture/PulseAudio
- https://forum.manjaro.org/t/headphones-are-not-detected-but-can-be-selected-in-pavucontrol/106806
- https://www.baeldung.com/linux/boost-sound-volume-above-max
- https://wiki.archlinux.org/title/PipeWire
- https://forum.endeavouros.com/t/pipewire-pro-audio-a-sorta-guide/26544
- https://gitlab.freedesktop.org/pipewire/pipewire/-/issues/3888
- https://bugs.kde.org/show_bug.cgi?id=410230
- https://bugs.launchpad.net/ubuntu/+source/pavucontrol/+bug/1053013
- https://gitlab.freedesktop.org/pipewire/pipewire/-/issues/2053
- https://gitlab.freedesktop.org/pulseaudio/pavucontrol/-/issues/152
- https://bbs.archlinux.org/viewtopic.php?id=274312

qpwgraph and the others:
- https://www.rncbc.org/drupal/node/2921
- https://forum.manjaro.org/t/qpwgraph-keeps-forgetting-some-connections-to-bitwig-using-pipewire-jack/119175
- https://bbs.archlinux.org/viewtopic.php?id=311271
- https://lemmy.nekusoul.de/post/4281
- https://forum.endeavouros.com/t/using-qpwgraph-with-obs/49006
- https://sunshinestream.readthedocs.io/en/latest/about/guides/linux/discord_calls.html
- https://discussion.fedoraproject.org/t/how-do-i-get-audio-simultaneously-to-2-devices-with-volume-controls-for-both/177683
- https://github.com/rncbc/qpwgraph/issues
- https://docs.fedoraproject.org/ca/quick-docs/how-to-troubleshoot-sound-problems/
- https://discourse.ardour.org/t/qpwgraph-cant-find-ardour/112186
- https://bbs.archlinux.org/viewtopic.php?id=307367
- https://forum.endeavouros.com/t/qpwgraph-an-amazing-patchbay-you-should-be-using/37065
- https://www.gamingonlinux.com/2026/04/streaming-or-recording-on-linux-check-out-the-audio-management-tool-pipeweaver/
- https://lists.debian.org/debian-user/2025/10/msg00641.html
