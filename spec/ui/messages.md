# Messages

What Patchcord says itself: that something it was asked didn't happen, or happened otherwise.
PipeWire's own errors have their places (a link or a node in error, PROBLEMS); these are ours.

### UI-MESSAGES-TOAST-01 — A toast

A message MUST show as a toast at the window's bottom middle, over the graph and above Under the
hood: `toast-share` of the window's width, within `toast-min` and `toast-max`, every toast that
one width; its text left-aligned and wrapped, so a long one grows in height; a close cross at its
right; a spine `toast-spine` wide down its whole left edge in its severity's colour: `error` for
an error, `text-dim` for a notice. No frame of colour.

Acceptance: test `ui_messages_toast_01`; reference `design/ui/messages/messages.png`.

### UI-MESSAGES-TOAST-02 — The time left

A notice MUST show the time left before it goes as a ring round its close cross, its arc
shrinking as the time does. An error has none.

Acceptance: test `ui_messages_toast_02`; reference `design/ui/messages/messages.png`, «1».

## Every message

Each message Patchcord says, in one place; a requirement that needs one names it from here.
`{reason}` is PipeWire's own words, as it gives them.

| ID | Severity | Text | Requirement |
|---|---|---|---|
| UI-MESSAGES-TEXT-01 | error | Can't put the link back: {node} is gone. | BEHAVIOR-ENGINE-UNDO-02 |
| UI-MESSAGES-TEXT-02 | error | Can't do it again: {node} is gone. | BEHAVIOR-ENGINE-UNDO-02 |
| UI-MESSAGES-TEXT-03 | error | PipeWire didn't make the link from {node} {port} to {node} {port}: {reason}. | BEHAVIOR-ENGINE-LINK-03 |
| UI-MESSAGES-TEXT-04 | error | PipeWire didn't move the link: {reason}. The old link stays. | BEHAVIOR-ENGINE-LINK-04 |
| UI-MESSAGES-TEXT-05 | error | PipeWire didn't take the link away: {reason}. | BEHAVIOR-ENGINE-UNLINK-01 |
| UI-MESSAGES-TEXT-06 | notice | The configuration's {key} = {value} was set aside: {default} is used. | BEHAVIOR-CONFIG-BAD-01 |
| UI-MESSAGES-TEXT-07 | notice | {file} can't be read as TOML: its defaults are used. | BEHAVIOR-CONFIG-BAD-01 |
