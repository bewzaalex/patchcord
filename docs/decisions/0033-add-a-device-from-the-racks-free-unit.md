# Add a device from the rack's free unit

Status: accepted · 2026-11-30 · ENGINE's ADD ▾ (ADR 0029, 0030, 0032) goes

## Context
What Patchcord makes (a WAVEMAKER, a DENOISE) was made from ENGINE's DIAGNOSTICS, ADD ▾, beside
SAVE REPORT, until it had a place of its own. ENGINE is the plain truth of the graph, not where
devices are made; and a device made there showed up on the desk and the rack, away from where it
was asked for.

## Decision
- **The rack's free unit**: under its last device, the next unit as it is, no panel (the rack's
  dark between its rails), its outline in dashed lines, two more where a device's ears would end,
  and in its middle one key, **ADD DEVICE ▾** (docs/design/add-unit, variant D). It goes down the
  racks as a device of one unit would (`Scene::place_rack`), so it is always where the next device
  would go; the rack is a unit longer for it.
- **ADD DEVICE ▾ opens a list**, as a card's PROFILE list: a row a device, its name and a line of
  what it does (WAVEMAKER: a sine, square or saw, or noise; DENOISE: a microphone without its
  noise). A row makes it; a click anywhere else, or Esc, closes the list. One key and a list, not a
  key a device: there will be more.
- ENGINE's ADD ▾ goes.
- Later: favourites in the list (devices made as set up before).

## Rejected
- ADD ▾ on the top panel, a key in the status bar, the key A, a catalogue drawn aside to drag
  from, a right-click menu (rejected for good for hiding: an unseen function).
- A blank panel in the free unit, as a device of its own (variants A–C): it read as a device.
- A key a device on it (A), cards with a picture of each (C).

## Links
`face::free_unit`, `free_unit_key`, `Scene::slot`, `slot_layer`, `slot_key_at`, `panel::Unit`,
`add_menu`, `App::adding`. docs/design/add-unit, ADR 0004 (the rack), ADR 0030, ADR 0032.
