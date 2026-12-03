# Hiding the top panel

Status: accepted · 2026-11-29

## Context
The top panel takes 60 units of the window over the desk, the rack, MIXER and ENGINE, and once it
is learned it is mostly not needed: the keyboard does what its keys do (M, R, E, V, C, G, L…).
`docs/design/panel/` drew three ways to hide it:
- A: an edge of it left, the panel showing over the content when pointed at;
- B: a slim bar with the LCD's lines;
- C: nothing left.

The maintainer chose C. Hidden wholly, the panel still needs one key to come back.

## Decision
- **The panel hides wholly.** The field takes the whole window down to the status bar. Its keys,
  MORE (narrow windows, ADR 0011) and its open lists are gone with it.
- **One key, at the status bar's right end**, always there and always in one place:
  - HIDE PANEL while the panel shows;
  - SHOW PANEL while it is hidden.

  Its hint says what it does. **P** does the same.
- **The content doesn't jump.** The desk and the rack keep their place on the screen: up into the
  panel's room as it hides, down from under it as it comes back. MIXER and ENGINE start where the
  panel ended, or at the top while it is hidden.
- **It is remembered across restarts**: `panel = hidden` or `shown` in `settings.txt`.
- **No animation** (principles): the panel is there or not. It never shows by itself when the
  pointer nears the top: it would cover the rack's first unit while you patch it.

## Rejected
- A, the edge with the panel over the content: it comes and goes with the pointer.
- B, a slim bar: 24 units kept for what the status bar and the keyboard can say.
- A tab hanging from the top edge, at the right or the middle: it stands over the content.
- A HIDE key on the panel and a SHOW tab elsewhere: two places for one thing.

## Links
`docs/design/panel/` (index.html, variant C). Code: `panel::set_hidden`, `hidden`, `top`,
`status_key`, `panel::status` (`ui/panel.rs`); `App::toggle_panel`, `over_status_key`
(`ui/app.rs`); `Settings::panel_hidden` (`config.rs`).
