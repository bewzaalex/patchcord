# Messages

What Patchcord says itself: that something it was asked didn't happen, or happened otherwise.
PipeWire's own errors have their places (a link or a node in error, PROBLEMS); these are ours.
Each toast is also listed in Under the hood's MESSAGES, after it is gone (UI-ENGINE-UTH-07);
what goes on standard error (INTEGRATION-DESKTOP-STDERR-01) is neither a toast nor listed.

### UI-MESSAGES-TOAST-01 — A toast

A message MUST show as a toast on `field-ground` at the window's bottom middle, over the graph
and above Under the hood: `toast-share` of the window's width, within `toast-min` and
`toast-max`, every toast that one width; its text left-aligned and wrapped, so a long one grows
in height; a close cross at its right, but on the lost connection's (UI-MESSAGES-TEXT-10); a
spine `toast-spine` wide down its whole left edge in its severity's colour: `error` for an error,
`text-dim` for a notice. No outline of colour.

Acceptance: test `ui_messages_toast_01`; reference `design/ui/messages/messages.png`, «5» for the
lost connection's, «2» for an error's spine, «4» for a narrower window.

### UI-MESSAGES-TOAST-02 — The time left

A notice MUST show the time left before it goes as a ring round its close cross, its arc
shrinking as the time does. An error has none.

Acceptance: test `ui_messages_toast_02`; reference `design/ui/messages/messages.png`, «1», and
«2» for an error's, with none.

## Every message

### UI-MESSAGES-WORDS-01 — Plain about what is wrong and what to do

Every message MUST say in plain words, without Patchcord's inner terms: what went wrong or what
happened; what it was about (the link, the node, the file, the setting and its value); and what
the user can do about it, or, where there is nothing for the user to do, what Patchcord does
instead. A reason PipeWire gives is quoted as it gives it; the message round it says the rest.

Acceptance: the maintainer's review of every text below; a new text is reviewed as it is added.

Each message Patchcord says, in one place; a requirement that needs one names it from here.
`{reason}` is the words of whoever refused, as they give them: PipeWire's, the TOML reader's
(with its line and column), the system's; or, where Patchcord can't even ask PipeWire, its own:
«the device is gone», «the parameter couldn't be made», «PipeWire's default metadata isn't
there», «a port is gone», «the connection to PipeWire was lost», «Patchcord's PipeWire thread
stopped»; `{file}` is the file's
whole path, the home directory
written «~» (P-6); `{node}` a node's
name, as its block names it; `{device}` a device's name, as Devices names it
(UI-ENGINE-DEVICES-02); `{profile}` a profile's description, as its `Profile` gives it;
`{input or output}` «input» or «output», by the node's direction; `{port}` a port's `port.name`; `{route}` a route's description, as
its `Route` gives it; `{key}` and `{value}` a key and its
value as the file has them; `{allowed}` what values the key takes; `{default}` what is used
instead; `{reconnect-time}` that token; `{now}` the profile or the route a device has as it is
read back, by its description, «none» where it has none.

| ID | Severity | Text | Requirement |
|---|---|---|---|
| UI-MESSAGES-TEXT-01 | error | Can't undo the last change: {node} {port} is no longer in PipeWire. The change is taken off the undo list. | BEHAVIOR-ENGINE-UNDO-02 |
| UI-MESSAGES-TEXT-02 | error | Can't redo the change: {node} {port} is no longer in PipeWire. The change is taken off the redo list. | BEHAVIOR-ENGINE-UNDO-02 |
| UI-MESSAGES-TEXT-03 | error | PipeWire didn't make the link from {node} {port} to {node} {port}: {reason}. | BEHAVIOR-ENGINE-LINK-03 |
| UI-MESSAGES-TEXT-04 | error | PipeWire didn't move the link: {reason}. The old link stays. | BEHAVIOR-ENGINE-LINK-04 |
| UI-MESSAGES-TEXT-05 | error | PipeWire didn't take the link away: {reason}. | BEHAVIOR-ENGINE-UNLINK-01 |
| UI-MESSAGES-TEXT-06 | notice | In {file}, {key} = {value} can't be used: it must be {allowed}. Patchcord uses {default} until you change it. | BEHAVIOR-CONFIG-BAD-01 |
| UI-MESSAGES-TEXT-07 | notice | {file} can't be read: {reason}. Patchcord uses its default settings until you fix the file. | BEHAVIOR-CONFIG-BAD-01 |
| UI-MESSAGES-TEXT-08 | notice | Patchcord's saved state in {file} has {key} = {value}, which it can't use: {default} is used, and the state is written anew when Patchcord quits. | BEHAVIOR-CONFIG-BAD-01 |
| UI-MESSAGES-TEXT-09 | notice | Patchcord's saved state in {file} can't be read: {reason}. It starts as on its first run, and writes the state anew when it quits. | BEHAVIOR-CONFIG-BAD-01 |
| UI-MESSAGES-TEXT-10 | error | Patchcord lost its connection to PipeWire: {reason}. What is shown is as it was then, and changes can't be made until it connects again; it tries every {reconnect-time}. | INTEGRATION-PIPEWIRE-LOST-01 |
| UI-MESSAGES-TEXT-11 | notice | Patchcord is connected to PipeWire again. The graph is read afresh, and changes can be made. | INTEGRATION-PIPEWIRE-LOST-01 |
| UI-MESSAGES-TEXT-12 | error | Can't undo the last change: the link from {node} {port} to {node} {port} is already gone. The change is taken off the undo list. | BEHAVIOR-ENGINE-UNDO-02 |
| UI-MESSAGES-TEXT-13 | error | Can't redo the change: the link from {node} {port} to {node} {port} is already gone. The change is taken off the redo list. | BEHAVIOR-ENGINE-UNDO-02 |
| UI-MESSAGES-TEXT-14 | error | PipeWire made the link from {node} {port} to {node} {port}, but put it in error: {reason}. It stays, drawn in error, until you take it away. | BEHAVIOR-ENGINE-LINK-03 |
| UI-MESSAGES-TEXT-15 | error | PipeWire didn't give {device} the profile {profile}: {reason}. | BEHAVIOR-ENGINE-DEVICES-02 |
| UI-MESSAGES-TEXT-16 | error | PipeWire didn't give {node} the route {route}: {reason}. | BEHAVIOR-ENGINE-DEVICES-03 |
| UI-MESSAGES-TEXT-17 | error | PipeWire didn't make {node} the default {input or output}: {reason}. | BEHAVIOR-ENGINE-DEVICES-04 |
| UI-MESSAGES-TEXT-18 | error | {device} has the profile {now}, not {profile} as asked. | BEHAVIOR-ENGINE-DEVICES-02 |
| UI-MESSAGES-TEXT-19 | error | {node} has the route {now}, not {route} as asked. | BEHAVIOR-ENGINE-DEVICES-03 |

## On standard error

What Patchcord writes on its standard error (INTEGRATION-DESKTOP-STDERR-01), in words as plain
as a toast's (UI-MESSAGES-WORDS-01). `{what failed}` is one of: «no window: {reason}», «no
surface to draw on: {reason}», «no GPU, nor a software renderer, can draw in its window», «the
GPU can't be used: {reason}», «the GPU can't draw in its window», «the Wayland display can't be
reached: {reason}», «no fonts were chosen», «fontconfig can't be opened: {reason}», «fontconfig
has no font for {family}», «fontconfig loads no configuration», «fontconfig can't read {file}».

| ID | Text | Requirement |
|---|---|---|
| UI-MESSAGES-STDERR-01 | Patchcord can't start: {what failed} | INTEGRATION-DESKTOP-WINDOW-01 |
| UI-MESSAGES-STDERR-02 | Patchcord needs Wayland: WAYLAND_DISPLAY is not set. | INTEGRATION-DESKTOP-WINDOW-01 |
| UI-MESSAGES-STDERR-03 | {file} can't be written: {reason}. Patchcord uses its default settings, and tries to write the file again when it next starts. | BEHAVIOR-CONFIG-SETTINGS-01 |
| UI-MESSAGES-STDERR-04 | Patchcord's state can't be written to {file}: {reason}. It next starts from the state written there before, or as on its first run if there is none. | BEHAVIOR-CONFIG-STATE-01 |
| UI-MESSAGES-STDERR-05 | Patchcord can't load PipeWire's profiler protocol into its connection: PW-TOP shows no figures, and PROBLEMS no driver's errors. | UI-ENGINE-UTH-04 |
| UI-MESSAGES-STDERR-06 | Patchcord can't draw its text: {reason} | INTEGRATION-DESKTOP-STDERR-01 |
