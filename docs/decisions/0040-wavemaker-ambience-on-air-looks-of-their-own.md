# WAVEMAKER, AMBIENCE and ON AIR: looks of their own

Status: accepted · 2026-12-02 · supersedes ADR 0037's paints for WAVEMAKER, AMBIENCE, ON AIR

## Context
MIMIC (ADR 0038) and DENOISE (ADR 0030) got looks of their own: known at once in the rack, yet at
home in it. WAVEMAKER, AMBIENCE and ON AIR still wore the common look, told apart only by their
paints (ADR 0037).

## Decision
- Each a look after gear of an era (docs/design/unit-skins, `skins.py`, the second row: the
  shadows hard, as the code draws them; the third row, blurred, glints and light, is what it could
  be and isn't drawn):
  - **WAVEMAKER**, a 1960s lab signal generator: instrument grey (#b7b4aa), printed dark; its
    frame a field sunk in the face (the face's edge throwing a shadow in at its top and left, its
    bottom edge lit) under a black band; its name on a black badge; a green phosphor screen
    sunk in the face; white pointers.
  - **AMBIENCE**, a 1970s hi-fi receiver: brushed aluminium (#c3c6c9) between walnut cheeks; its
    frame black glass set in the metal, printed light; a tuner dial's blue-lit screen sunk in the
    face; silver pointers.
  - **ON AIR**, a 1950s broadcast studio: hammertone green-grey (#4a5a50), cream print; its
    frames and its screen in cast frames (the face inside them as outside, at one level): a band of
    metal the same width all round, its edges crisp, a dark line along each and a light one inside
    its outer edge, its shadow straight down (ridge-ref-2.png; its slopes shaded across it first,
    uneven and soft, and small screws in the frames' corners); black bands; its name on a cream
    enamel badge; a nixie-orange screen; cream pointers.
- **A grille of its own each** (docs/design/unit-skins, vents.png), on through the units a field
  goes on through, as MIMIC's and DENOISE's: WAVEMAKER round holes in rows and columns (a lab
  instrument's perforation), AMBIENCE tall louvres (a hi-fi receiver's), ON AIR chrome bars over a
  dark opening (an old radio's speaker grille); hammertone's dimples scattered evenly.
- A badge (WAVEMAKER's, ON AIR's) apart from the screen's frame under it, its shadow straight down
  between them: it stands above the frame (it looked level with it, touching it).
- All three: the face's top edge lit, its bottom edge in shadow. What says what a port is stays
  as it is: the jacks' rings, the meters, the lit keys, the keys under the screen, ON AIR's sign.
  The screen a look's own colours, as DENOISE's and MIMIC's (ADR 0005's exceptions).
- In code a `face::Panel` each, as MIMIC's and DENOISE's: `FrameLook::Sunk` and `Ridge`, a
  badge, `ScreenFrame`, a `Texture` (brushed, hammertone; drawn in the face, which is drawn on the
  painter threads only when it changes), walnut `cheeks`, `edges`; their controls' pictures
  (`gen_pic`, `amb_pic`, `air_pic`, `note_pic`, a VOLUME's `mix_pic`) in its `Inks`.

## Rejected
- Only their colours changed (the first try): flat.
- The name's plate and the screen's frame one piece, a tab the name is on: the screen's frame
  liked less than two.
- Cast ridges on all three: ON AIR's only.
- Blurred shadows, glints and light over the face (the third row): not without measuring
  (docs/principles.md: no blur in what is drawn often); shadows in layers are the way if wanted.

## Links
docs/design/unit-skins (skins.py, skins.png, ridge-ref.png, ridge-ref-2.png, vents.py, vents.png), ADR 0005, 0030, 0032, 0034, 0036,
0037, 0038. Code: `face::Panel`, `WAVEMAKER_PANEL`, `AMBIENCE_PANEL`, `ONAIR_PANEL`, `frame_part`,
`ridge`, `texture`, `cheeks`, `inks`, `Grille`, `holes`, `louvres`, `bars`.
