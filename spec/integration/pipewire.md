# PipeWire

How Patchcord reads PipeWire, and keeps what it shows as PipeWire has it.

### INTEGRATION-PIPEWIRE-READ-01 — What PipeWire doesn't tell

Patchcord MUST show what PipeWire reports: objects as its registry adds and removes them, each
object's info and params as PipeWire sends them, metadata as it changes. Where PipeWire changes
a field without telling its clients, Patchcord MUST read it again (READ-02). The fields known
to be so, found in PipeWire's source:

| Field | Changed without telling when | PipeWire |
|---|---|---|
| a node's `node.driver-id` | the node moves to another driver | 1.6.9 |
| a node's `n-input-ports`, `n-output-ports` | a port is added or removed | 1.6.9 |

A field found so later is added here.

An object's `permissions` change without telling too, where they change but leave it seen, as
when a client's are set after it comes (PipeWire 1.6.9). They are the one exception: they come
with the registry, not with the object's info, and only the registry listing all objects again
could read them, so Patchcord doesn't, and the inspector MAY show them as they were.

Cases:
- nodes 201 and 202 move from driver 91, which goes away, to driver 374: PipeWire tells no
  one; Patchcord reads them again.

Acceptance: test `integration_pipewire_read_01`, live and read only, run after the graph has
changed and with each new PipeWire: what Patchcord has against `pw-dump`, the same.

### INTEGRATION-PIPEWIRE-READ-02 — Read again once the graph is still

When the graph changes (an object added or removed, a node's or a link's state changed) and is
then still for `reread-after`, Patchcord MUST read again the info of each node, without its
params. Where it differs from what Patchcord had, Patchcord MUST take what it read, and EVENTS
MUST list it as corrected, with the fields and their new values (UI-ENGINE-UTH-05).

Acceptance: test `integration_pipewire_read_02`: a node's driver changed without a report,
read again, corrected and listed.

### INTEGRATION-PIPEWIRE-LOST-01 — Connected again

When its connection to PipeWire is lost, Patchcord MUST try to connect again every
`reconnect-time`. Connected, it reads everything afresh; nodes still there keep their places
(UI-ENGINE-LAYOUT-06). The message that the connection was lost goes, and Patchcord says it
is connected again (UI-MESSAGES-TEXT-11).

Acceptance: test `integration_pipewire_lost_01`: the connection dropped, connected again, the
graph read afresh with its places kept; test `ui_messages_text_11`: the loss's message gone,
the new one said.

### INTEGRATION-PIPEWIRE-LOST-02 — While it is lost

While the connection is lost, Patchcord MUST show the graph as it was then and ask PipeWire
nothing: a link carried is dropped, nothing made; pressing on a port and moving carries no
link; Delete, Ctrl+Z and Ctrl+Shift+Z do nothing, the undo steps kept as they are. Selecting,
zooming, moving the graph, finding and the panels work as ever.

Cases:
- PipeWire restarted, a link selected, Delete: the link stays selected, nothing asked;
- connected again: the undo steps gone, nothing selected (BEHAVIOR-ENGINE-UNDO-01).

Acceptance: test `integration_pipewire_lost_02`.

### INTEGRATION-PIPEWIRE-WRITE-01 — What Patchcord writes

Patchcord MUST write to PipeWire only: a link made or taken away (BEHAVIOR-ENGINE-LINK,
UNLINK); a device's `Profile`, and a device's `Route` for one of its nodes, each marked to be
saved, for WirePlumber to keep (BEHAVIOR-ENGINE-DEVICES-02, 03); and
`default.configured.audio.sink` and `default.configured.audio.source` in the `default` metadata
(BEHAVIOR-ENGINE-DEVICES-04). It changes no other object, param or metadata.

Acceptance: test `integration_pipewire_write_01`: every request Patchcord makes, among these.
