# Dark keys sit in holes

Status: accepted · 2026-12-02

## Context
The dark keys under a device's screen (HIDE, REMOVE, PROFILE ▾, PORT ▾, an ON AIR's KEY) and ADD
DEVICE on the rack's free unit were flat dark rectangles outlined light: printed on the panel more
than keys in it, beside the lit keys (SPLIT, MUTE, BYPASS) that sit in holes.

## Decision
- Every dark key, on every device: a cap sitting in a dark hole a little bigger than it, the
  panel's lip under the hole catching the light; the cap's face lighter at the top than at the
  bottom, its top edge lit, its bottom edge dark, its corners rounder (docs/design/keys, after the
  maintainer's drawing, keys-ref.png). The lettering as it was (Noto Sans bold 6.8, #e6e7e8).
- **Pressed, then done when let go**, as MUTE and SPLIT: a key held down sinks in its hole (its
  cap darker, its top edge in shadow, its bottom edge lit, what is on it a little lower) and does
  what it does (hides, removes, opens PROFILE's or PORT's list, the desktop's dialog for an ON
  AIR's key; ADD DEVICE ▾ its list) only when let go over it; let go elsewhere, nothing. (They
  did it at once on the press first.) ADD DEVICE ▾ is one of them, drawn by the same function.
- `face::key_hole` and `key_face` draw them; the keys under a screen and ADD DEVICE are
  `face::DarkKey`, drawn by `dark_face`, a held one a picture of its own over the face's
  (`dark_key_pic`); an ON AIR's key, a picture of its own as its name changes, is its cap, its hole
  the face's.
- ON AIR's REMOVE and KEY as wide as each other, the row shared as PROFILE and PORT share it
  (ADR 0036).

## Rejected
- Keeping the flat keys: they read as print, not as keys.

## Links
docs/design/keys (keys.py, keys.png, keys-ref.png). Code: `face::key_hole`,
`key_face`, `DarkKey`, `dark_face`, `dark_key_pic`, `GKEY`, `hotkey_pic`, `free_unit`;
`scene::dark_key_at`, `DevView::dark_held`, `Scene::slot_held`, `app::Drag::DarkKey`, `Drag::AddKey`.
