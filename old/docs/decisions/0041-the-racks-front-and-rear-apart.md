# The rack's front and rear apart

Status: accepted · 2026-12-02

## Context
With a few devices patched (a headset, ON AIR and a call app with six outputs) the rack became a
tangle: cords hung over the knobs, keys and screens, and the controls were hard to reach. Real
racks have this solved: the controls are on the front, the jacks on the rear.

## Decision
- **In the rack only** (RAILS). The desk stays as it is: each device whole, jacks and controls on
  one face.
- **Two sides**, `face::Side` (`Whole` on the desk, `Front` and `Rear` in the rack), switched with
  **Tab** or the **FRONT ⇄ REAR** key in the top panel's VIEW group (lit on the rear). At once:
  no animation, the cords come at rest. The side is kept in the settings (`side = front | rear`).
- **The front**: each device as on the desk but without its jacks and SPLIT: its screen, keys,
  knobs, meters and its units' blocks. No cords: none drawn, none to take
  (`Scene::cords_shown`), the links all still there. HIDE stays away while a device has cords, as
  before. What its controls and meters are called: ADR 0044.
- **The rear** (docs/design/rear-panel, REAR B, `rear-b.png`; docs/design/naming, `rear.png`):
  plain metal (#34373b), no vents, no screws (gear is screwed to the rack at its front); the device's name as big as the front's, stencilled, the
  screen's first line small under it (what it is, its state: APP · RUNNING), and where the
  front's screen is, plain metal (a plate there, PATCHCORD, SEE THE FRONT FOR ITS
  CONTROLS, until 2026-12-02); each frame only printed (dashed, its name in it, no band) round
  its jacks, centred in it, packed from the left, sound still left to right. The frames are the
  device's without its front's controls (`face::rear_of`: its volumes known, not laid out, so a
  frame is named and its MONITOR placed as on the front), so only their jacks are laid out. No
  keys under a screen. SPLIT is here, where the jacks it splits are: a dark key as those under a
  screen at the right end of a stereo frame's top, the top panel's red LED at its left, lit while
  split (`rear-split.png`). Cords are patched here.
- **A device takes as many units on either side** (`Side::units`): the more of the two. Turned
  round, each device is where it was; on the front the rest of its units are vents, on the rear
  plain metal.
- **No lamps on the front** for patched ports (`front-lamps.png`): the screen already says how
  many links a device has.

## Rejected
- **REAR A**: the jacks where their frames are on the front, moved on where a frame before needs
  more room. It keeps the front's gaps, so the rear is wide and its cords long; B packs them.
- **Lamps on the front's bands**, lit in the cords' colour: more to look at, nothing the screen
  doesn't say.
- **The desk with two sides too**: on the desk devices are spread out and cords hang between
  them, not over them; one face is clearer there.
- **Cords on the front too** (faded, or round the edges): the tangle stays, only dimmer.

## Links
docs/design/rear-panel (`rear.py`: front.png, front-lamps.png, rear-a.png, rear-b.png, key.png).
