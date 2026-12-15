# Keys

Every key Patchcord answers, in one place, by key context (docs/glossary.md). A requirement that
needs a key names it from here; a new key, or a key that changes, is a change to this file.

### BEHAVIOR-KEYS-RULES-01 — One meaning a key in a key context

In one key context a key MUST mean one thing; in another it MAY mean another.

Acceptance: test `behavior_keys_rules_01`: no key twice in one key context below.

### BEHAVIOR-KEYS-RULES-02 — The innermost key context answers

Where key contexts sit in one another (a field in Engine), the innermost MUST answer the key; a
key it doesn't name goes to the one around it, but where a text field has the keyboard, every
key that types, and the field's own editing keys, go to the field; and where a link is carried,
it has the keyboard, as «Engine / a link carried» says.

Cases:
- the find field open, A pressed: an «a» typed, the graph not arranged;
- the find field open, Ctrl+Z: undoes typing in the field, not a link.
- the find field open, a link selected, Delete: the link stays.
- a link carried, Ctrl+= or I: nothing; Esc drops it; Ctrl+Q quits.

Acceptance: test `behavior_keys_rules_02`.

### BEHAVIOR-KEYS-RULES-03 — A key in any layout

A key MUST be answered by the character the keyboard's layout gives it; where the layout gives
that key no Latin character, as a Cyrillic one does, by the character that key has on a US
layout.

Cases:
- a Ukrainian layout, Ctrl and the key of «я»: Ctrl+Z, undoes; Ctrl and «й»: Ctrl+Q, quits;
- a French layout (AZERTY): Ctrl+Z is the key marked Z, where a US layout has W;
- the find field open, a Ukrainian layout, the key of «ф»: «ф» typed, nothing arranged
  (BEHAVIOR-KEYS-RULES-02).

Acceptance: test `behavior_keys_rules_03`.

### BEHAVIOR-KEYS-RULES-04 — A key held

A key held MUST act once, as pressed once; but Ctrl+= and Ctrl+- go on zooming while held, and
in a text field every key repeats as the desktop repeats it.

Cases:
- I held: the inspector turned on, not on and off;
- Delete held, a link selected: that link taken away, nothing more;
- Ctrl+Z held: one step undone;
- Ctrl+= held: zoomed in step by step, to `zoom-max`;
- Backspace held in the find field: its letters taken away one by one.

Acceptance: test `behavior_keys_rules_04`.

## Patchcord / anywhere

| Key | What it does | Requirement |
|---|---|---|
| Ctrl+Q | quits, as closing the window does | INTEGRATION-DESKTOP-WINDOW-02 |

## Engine / the graph

| Key | What it does | Requirement |
|---|---|---|
| Esc | clears the selection | BEHAVIOR-ENGINE-SELECT-02 |
| Delete | takes the selected link away | BEHAVIOR-ENGINE-UNLINK-01 |
| Ctrl+Z | undoes | BEHAVIOR-ENGINE-UNDO-01 |
| Ctrl+Shift+Z | does again | BEHAVIOR-ENGINE-UNDO-01 |
| A | lays the graph out afresh (arrange) | BEHAVIOR-ENGINE-RELAYOUT-01 |
| F | fits the whole graph in the graph's room | BEHAVIOR-ENGINE-NAV-03 |
| Ctrl+0 | zoom 100 % | BEHAVIOR-ENGINE-NAV-03 |
| Ctrl+= or Ctrl++ / Ctrl+- | zoom in / out, about the middle; «+» as typed with Shift or on the number pad | BEHAVIOR-ENGINE-NAV-01 |
| Ctrl+F | opens the find field, the keyboard in it | BEHAVIOR-ENGINE-FIND-01 |
| I | turns the inspector on and off; in a small window, it alone | BEHAVIOR-ENGINE-INSPECT-01, BEHAVIOR-ENGINE-PANELS-01 |
| U | turns Under the hood on and off; in a small window, it alone | BEHAVIOR-ENGINE-UTH-01, BEHAVIOR-ENGINE-PANELS-01 |
| D | turns Devices on and off; in a small window, it alone | BEHAVIOR-ENGINE-DEVICES-01, BEHAVIOR-ENGINE-PANELS-01 |

## Engine / a list open in Devices

| Key | What it does | Requirement |
|---|---|---|
| Esc | closes it, nothing chosen | BEHAVIOR-ENGINE-DEVICES-02 |

## Engine / a link carried

While a link is carried, it has the keyboard: every key but Esc does nothing, Ctrl+Q aside,
which quits from anywhere (BEHAVIOR-KEYS-RULES-02). Nothing moves under the link in the hand:
no undo, no arrange, no zoom, no panel opened or closed.

| Key | What it does | Requirement |
|---|---|---|
| Esc | drops it: nothing made or moved | BEHAVIOR-ENGINE-LINK-03, 04 |

## Engine / the find field

While open, the find field has the keyboard (BEHAVIOR-KEYS-RULES-02).
Its caret stays at the end of what is typed, and it pastes nothing yet
(INTEGRATION-DESKTOP-CLIPBOARD-01).

| Key | What it does | Requirement |
|---|---|---|
| Enter | selects the next match | BEHAVIOR-ENGINE-FIND-03 |
| Shift+Enter | selects the one before | BEHAVIOR-ENGINE-FIND-03 |
| Backspace | takes away the letter before the caret | BEHAVIOR-KEYS-RULES-02 |
| Delete | takes away the letter after the caret; the caret stands at the end of what is typed, so nothing; never a link | BEHAVIOR-KEYS-RULES-02 |
| Ctrl+Z | undoes the last typing in the field, never a link | BEHAVIOR-KEYS-RULES-02 |
| Ctrl+Shift+Z | nothing: the field doesn't do typing again, and never a link | BEHAVIOR-KEYS-RULES-02 |
| Ctrl+F | nothing: the keyboard is in the field already | BEHAVIOR-ENGINE-FIND-04 |
| Esc | closes the field: nothing dimmed by it any more; a node Enter selected stays selected | BEHAVIOR-ENGINE-FIND-04 |
