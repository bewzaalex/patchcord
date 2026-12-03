# A test tone: the first device Patchcord makes

Status: superseded by [0032](0032-wavemaker-patchcords-own-generator.md) (its test tone; Patchcord making nodes stays) · 2026-11-30 · changes ADR 0015's "MIXER creates no node" for the rack: Patchcord
now makes one kind of node itself

## Context
**Virtual devices** come first among what people miss in pavucontrol and qpwgraph:
- null sinks, loopbacks, a combined output;
- neither tool makes them, so people turn to `pactl` and config files;
- `docs/research/what-people-want-from-pavucontrol-and-qpwgraph.md`.

Patchcord showed and patched what others made, and made nothing itself. We start with the
simplest device PipeWire has: a test tone. It is PipeWire's own `audiotestsrc` in an `adapter`:
- **one node**, made by any client through the factory;
- **settings fixed by the plugin:** the frequency and its own level, set while it plays (its
  `waveType`, sine or square, is taken and kept but never used: its code plays a sine only);
- **no module, no rules, no session manager in the way.**

The loopback was looked at first, and put off: it is a module of two nodes, with rules of its own.

## Decision
- **What it is.** ENGINE's DIAGNOSTICS has **ADD TEST TONE**, beside SAVE REPORT, until an ADD
  UNIT key has a place of its own (a mockup to come). (2026-11-30: one key, ADD ▾, a list of what
  Patchcord makes: TEST TONE, DENOISE, ADR 0030.) It makes a test tone in PipeWire:
  - `audiotestsrc` in an `adapter`, `media.class` Audio/Source;
  - stereo, as PipeWire sets it up: one sine in both channels. It was asked for mono (one
    output: a jack is a mult), but `audiotestsrc` in PipeWire 1.6 doesn't take `audio.channels`,
    and WirePlumber sets its port up as FL + FR; kept so (2026-11-30): BAL, and SPLIT for an L
    and an R jack, test one side at a time;
  - `priority.session` and `priority.driver` 0, so it is never made the default input, nor a
    driver before a device.
- **Lifetime.** It is made by PipeWire's server, not in Patchcord: `object.linger`. It stays when
  Patchcord closes, until PipeWire restarts or its REMOVE takes it away.
- **The user's config.** The stock `pipewire.conf` has `audiotestsrc` commented out of
  `context.spa-libs`: the server can't make it ("can't create node: No such file or directory").
  Switching it on is the user's one line, in a file of their own in
  `~/.config/pipewire/pipewire.conf.d/`, then a PipeWire restart (the README says how).
  Patchcord writes no config. When the server can't make the tone, Patchcord says so in a notice,
  and prints that line on the terminal (`Event::ToneFailed`, `pw::TONE_LINE`).
- **Start.** It starts at 30% (10% was too quiet to hear at once, 2026-11-30), linked nowhere.
- **Patchcord's mark.** Its nodes say they are Patchcord's: `patchcord.made` = `test-tone`
  (`meter` and `cue` on its meters and its cue).
  - PipeWire has no standard key for an object's maker. An application's own keys go under its
    name, as `alsa.*` and `pulse.*` do.
  - `client.id` is lost once Patchcord closes, and is another number when it runs again.
- **How it shows.** A test tone is PipeWire's own node, olive, whether Patchcord still runs or
  not (not a program, though Patchcord's client made it). A unit **TEST TONE**:
  - **its screen** says what it plays: `440 Hz · 30%`; its first line GENERATOR, what kind of
    device it is (2026-11-30: TEST TONE, its name again, before);
  - **REMOVE** is under the screen, where a card has PROFILE;
  - **its frame TONE** (docs/design/testtone, variant A):
    - the OUT jack;
    - the **FREQ** block: its knob in the middle of the frame under its band (no keys under it),
      its values in two columns either side;
    - **VOLUME** and MUTE as any frame's; the meter.
- **The FREQ knob.** It runs from 20 Hz to 20 kHz on VOLUME's even scale of 13 ticks.
  - **The values** 20, 100, 440, 1k, 5k and 20k stand on every second tick but the top, so their
    lines run level to the columns. The one it is at is lit.
  - **Between two values** it goes on a log scale.
  - **Controls:**
    - drag it, or the wheel over it (a fifth of a tick a click, Shift finer); it rests on a value
      for a moment on the way;
    - a double click gives 440 Hz;
    - a click on a value goes there.
- **What it plays** comes from its props (`frequency`) and is set through them.
- **A sine only, no SINE and SQUARE keys** (2026-11-30): they were under the knob, and SQUARE was
  taken but sounded the same: `audiotestsrc`'s `render.c` has sine code only, and chooses it by
  the sample format alone, never reading `waveType`. A key that changes nothing is no key.
  Patchcord shows a change at once and sends it.

## Rejected
- **A loopback first:** a module, two nodes and rules: not the simplest.
- **Living only while Patchcord runs:** a device made should not depend on the program that made
  it.
- **Run in Patchcord's own context and given to the graph** (`pw_core_export`, as `pw-cli` does a
  local node; tried 2026-11-30): the graph never started it (it stayed suspended, linked or
  not), and once Patchcord's own data loop started for it, PipeWire stopped taking Patchcord's
  `set_param` for every other node (MUTE and volumes went back after a moment).
- **That config line written by Patchcord:** the user's files are theirs; for now they add it.
- **A generator of Patchcord's own** (as the cue's streams): not PipeWire's official module.
- **Channels to choose:** PipeWire sets it up stereo, and one stereo jack patches to anything.
- **Forcing it mono** (its PortConfig set by Patchcord after it is made): WirePlumber may set
  it back; stereo has BAL and SPLIT to test L and R.
- **Variant B's keys** (SINE and SQUARE left of the knob): there is no square. Its knob in the
  middle of the frame is what is left of A once its keys went.
- **Knowing our nodes by `client.id` or by name alone:** lost or ambiguous.

## Links
`docs/design/testtone/` (from_code.py, variant A; its `code/` from `PATCHCORD_PIC_TONE`), the
research above, ADR 0015 (MIXER made no node), issue #7 (MIDI).

**Code:**
- `pw.rs`: `make_tone`, `TONE_LINE`, `Cmd::MakeTone`, `SetTone`, `Destroy`, `Event::Tone`,
  `ToneFailed`, `tone_of` (the frequency only);
- `graph.rs`: `graph::MADE`, `TEST_TONE`, `is_tone`, `Tone`;
- `face.rs`: `FREQ_W`, `TONE_STOPS`, `freq_angle`, `freq_at`, `MixGeo::tone_hits`, REMOVE;
- `scene.rs`: `Scene::tone_at`, `set_tone`, `remove_unit`;
- `app.rs`: `App::add_tone`;
- **tests:** `a_test_tone_is_a_unit_of_its_own`, `the_freq_knob_goes_by_its_values`.
