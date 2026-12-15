# Messages: how they behave

How Patchcord's messages (`spec/ui/messages.md`) come and go.

### BEHAVIOR-MESSAGES-LIFE-01 — A notice goes by itself

A notice MUST go after `messages.time` (`spec/behavior/config.md`; `message-time` when not
set); with the pointer on it, its time MUST stand still, and its ring with it.

Acceptance: test `behavior_messages_life_01`.

### BEHAVIOR-MESSAGES-LIFE-02 — An error stays

An error MUST stay until it is closed, or until what it says is no longer so: the lost
connection to PipeWire (UI-MESSAGES-TEXT-10) goes once it is connected again; or until newer
messages send it away (BEHAVIOR-MESSAGES-STACK-01), still in MESSAGES.

Acceptance: test `behavior_messages_life_02`.

### BEHAVIOR-MESSAGES-LIFE-03 — Closing

Its close cross MUST close a message at once. The lost connection's has none: it stays as long
as the connection is lost (BEHAVIOR-MESSAGES-LIFE-02), so what can't be done is never left
unexplained.

Acceptance: test `behavior_messages_life_03`.

### BEHAVIOR-MESSAGES-STACK-01 — Several

Messages MUST stand one over another, the newest at the bottom, at most `toast-count` at once:
a new one past that MUST send away the oldest, notice or error, but the lost connection's
(UI-MESSAGES-TEXT-10), which stays while it is so (BEHAVIOR-MESSAGES-LIFE-03). What is sent
away stays in MESSAGES (UI-ENGINE-UTH-07).

Cases:
- `toast-count` errors shown, a notice comes: the oldest error goes, the notice shows;
- twenty links put in error at once: the last `toast-count` shown, every one in MESSAGES;
- the connection lost, then more errors: the lost connection's stays, the others turn over
  beside it.

Acceptance: test `behavior_messages_stack_01`; reference `design/ui/messages/messages.png`, «3».
