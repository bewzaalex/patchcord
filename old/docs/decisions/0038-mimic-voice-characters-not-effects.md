# MIMIC: voice characters, not effects to set up

Status: accepted · 2026-12-01

## Context
A voice that sounds like a radio, a phone, a robot or a cave is wanted in calls, games and
streams. The tools for it are effect chains (a band-pass, a drive, a reverb, a pitch shifter),
each with its knobs: a flanger or a reverb means nothing to most people, and a radio's voice is
five of them set just so. Voice changers (Voicemod, Clownfish) offer voices by name instead, each
with sliders of its own that come and go; hardware voice processors (Roland VT-4) keep the same
few knobs for every voice and change only what they do.

## Decision
- **MIMIC**, a device Patchcord makes (ADD DEVICE ▾, ADR 0033), as DENOISE (ADR 0030): an effect,
  a node of Patchcord's own (`pw_filter`), its sound worked out by Patchcord (no crate, no
  samples). A mic patched into its IN, its OUT where the voice goes (an app, ON AIR). Linked
  nowhere when made, as DENOISE (ADR 0035: autoconnected, a Bluetooth headset would switch to its
  headset profile). It goes when Patchcord does, as every unit.
- **Stereo**: microphones may be. Each side goes through the same character; a SPACE's reverb is
  wider in two. A mono mic patched in goes into both sides, as any mono into a stereo jack.
- **Characters, not effects**: twenty, in five groups of four, each a chain set inside (filters,
  drive, delay, pitch), the user seeing only its name:
  - STUDIO: BROADCAST, CLEAR, WHISPER, ANON;
  - LINE: PHONE, RADIO, MEGAPHONE, INTERCOM (a tank's: a carbon mic driven to breaking, static,
    the engine's rumble under the voice, its CHARACTER ENGINE);
  - SPACE: ROOM, HALL, CAVE, STADIUM;
  - CREATURE: ROBOT, GIANT, CHIPMUNK, MONSTER;
  - RETRO: GRAMOPHONE, VINYL, CASSETTE, 8-BIT.
  A space round the voice (a reverb, an echo) is SPACE's only: no other character has one (GIANT
  boomed round a hall for a day). A change of character fades, so it doesn't click. A new one is LINE · RADIO: heard at once.
- **The same three knobs for every character**, as a hardware voice processor's: the face never
  grows or loses a knob (its jacks would move, and the cords with them; its width would change in
  the rack). AMOUNT: how much, HINT … MAX; CHARACTER: one knob of the character's own, what it
  does its name on the band (RADIO's NOISE, a SPACE's SIZE, GIANT's PITCH…; CHARACTER where a
  character has no use for it, a dash under it), its value under it, its two ends changing with it (RADIO: CLEAN … HISS, CAVE: SHORT …
  LONG, its DECAY in seconds; the table is `mimic::CHARACTERS`); MIX: DRY … WET. The knobs 90
  apart, as AMBIENCE's: CHARACTER's ends need the room.
- **Its face** (docs/design/mimic, A): EFFECT on its screen, then STEREO · its group · its
  character; its frame VOICE, a recording stream's green as DENOISE's, SPLIT on its band (stereo,
  no volume): IN, then GROUP on a vertical switch (its five named beside it) and PRESET on a
  second (four positions), the group's four names on a small amber window beside it, the chosen
  one dark on amber (a radio's band switch and its dial: the second switch's names change with
  the first); then the three knobs, then OUT. BYPASS on the band over OUT, centred on its jacks
  (as SPLIT on the band's left): the voice as it came in, to hear the difference, lit red while on
  as DENOISE's; it fades both ways.
- **A look of its own** (docs/design/mimic, f.png, drawn by the maintainer, 2026-12-01), so it is
  known at once, not by its paint alone: steel blue #435465; inside its frame a light panel
  (#cdc7bd) printed dark, its band navy (#243c4e) lettered light, its outline light, whatever the
  frames' colours (ACCENTS) say; its screen light, its lines dark, PRESET's window too, the chosen one light on a dark bar (2026-12-02; amber first); its knobs' pointers cream, a switch's lit position a darker amber
  (read on the panel); a red stripe at the name's height, each side of the name and over the
  grille; the grille long slots in rows, under the band, for the honeycomb. The jacks keep their
  kind's rings. (`face::Panel`; INDIGO #262446 for a day, ADR 0037's way: five tried,
  docs/design/unit-paint/mimic.png.)
- **Its name**: MIMIC (it speaks in another's voice); other programs see Mimic, Mimic 2…
  (docs/design/mimic, names.png, names-2.png).

## Rejected
- Effects with their own knobs (a flanger, a reverb, a pitch shifter as such): what a voice
  changer saves the user from.
- A face that grows or loses knobs with the character: no gear does, and the jacks would move.
- The whole matrix printed, a horizontal switch under its columns (B): the widest, twenty names at
  once. Four keys with their names on amber strips (C): two kinds of control for one choice.
- One switch of twenty characters: too long for a unit's height.
- BYPASS a column of its own after MIX (D): the face wider for one key; at the band's right end:
  over OUT it says what it lets through.
- Mono, as DENOISE: microphones may be stereo.
- An icon by its name (docs/design/unit-icons: a mask, theatre's masks, speech bubbles, lips, a
  head): at the name's size a mask was a smudge or a smiley; the look of its own says more. The
  paint alone (INDIGO): one more dark paint among the others.
- Names: VOICE (dry, and its frame's), VOICEBOX, MASK, ALTER EGO, CHAMELEON, VOICE CHANGER,
  MORPH, MOUTHPIECE, PERSONA, DISGUISE, SHAPESHIFTER, VOICE FX, TRANSFORMER. Paints: RUST,
  ESPRESSO, WINE (near ON AIR's maroon), OCHRE (near PipeWire's olive).

## Links
Code: `mimic.rs`, `pw.rs` (`Cmd::MakeMimic`, `Event::Mimic`), `graph::Made::Mimic`,
`graph::Finish::Mimic`, `face.rs` (`MimGeo`, `mim_panel`, `mim_pic`, `mim_knobs_pic`, `Panel`,
`inks`), `scene.rs`
(`mim_at`, `set_mim_*`), `app.rs`, `panel::Unit::Mimic`; tests in `mimic.rs`,
`a_mimic_is_a_unit_of_its_own`; the rack's picture with `PATCHCORD_PIC_MIMIC=1`.
docs/design/mimic (f.png), docs/design/unit-paint (mimic.png), docs/design/unit-icons, ADR 0030, 0033, 0035, 0037.
