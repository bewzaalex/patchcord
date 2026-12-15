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
| a link's `state`, `error` | a node at one end suspends: the link goes to `init` (`impl-link.c` `link_update_state` tells only `error`, `paused` and `active`) | 1.6.9 |

A field found so later is added here.

An object's `permissions` change without telling too, where they change but leave it seen, as
when a client's are set after it comes (PipeWire 1.6.9). They are the one exception: they come
with the registry, not with the object's info, and only the registry listing all objects again
could read them, so Patchcord doesn't, and the inspector MAY show them as they were.

A param or a metadata value nested deeper than `read-depth` MUST be read down to it, what lies
deeper read as null: any client gives PipeWire such values, and one nested without end must not
overflow the thread that reads it. No real graph comes near it; `serde_json` stops there too.

Cases:
- nodes 201 and 202 move from driver 91, which goes away, to driver 374: PipeWire tells no
  one; Patchcord reads them again.

Acceptance: test `integration_pipewire_read_01`, live and read only, run after the graph has
changed and with each new PipeWire: what Patchcord has against `pw-dump`, the same; tests
`integration_pipewire_read_01_depth` and `integration_pipewire_read_01_metadata_depth`: a param
and a metadata value nested past `read-depth`, read down to it.

### INTEGRATION-PIPEWIRE-READ-02 — Read again once the graph is still

When the graph changes (an object added or removed, a node's or a link's state changed) and is
then still for `reread-after`, Patchcord MUST read again the info of each node and each link,
without their params. Where it differs from what Patchcord had, Patchcord MUST take what it read, and EVENTS
MUST list it as corrected, with the fields and their new values (UI-ENGINE-UTH-05).

Cases:
- a node suspends: its links, told `paused`, are `init` once read again;
- a node moved to another driver with no object added or removed and no state changed, as
  PipeWire may do when it works the graph out again (1.6.9 `context.c`, `impl-node.c`
  `pw_impl_node_set_driver`, which tells the driver's listeners, not the node's: it leaves the
  change pending, so the node's clients learn its new `node.driver-id` with its next info only
  where no client bound the node meanwhile, as binding sends it whole and clears what is
  pending (`global_bind`); only reading it again is sure):
  not read again until the graph next changes; Patchcord reads nothing again on a timer of its
  own;
- a stream moved from one sink to another by its links: cut from the one first, its state
  changes as it moves, so PipeWire tells its new driver itself; linked to the other first, it
  is never without a link, its state stays, and PipeWire tells nothing: read again, corrected
  and listed.

Acceptance: test `integration_pipewire_read_02`: a node's driver changed without a report,
read again, corrected and listed; on the running PipeWire, by hand,
`integration_pipewire_read_02_live`: a stream linked to the second of two null sinks of its own
before it is cut from the first, its new driver read again, corrected and listed, as `pw-dump`
has it; `integration_pipewire_read_02_once_still`: read again once the graph is still for
`reread-after`, and not again until it changes.

### INTEGRATION-PIPEWIRE-LOST-01 — Connected again

When its connection to PipeWire is lost, Patchcord MUST try to connect again every
`reconnect-time`. Connected, it reads everything afresh and lays the graph out afresh, as A
does (BEHAVIOR-ENGINE-RELAYOUT-01): PipeWire's objects are then new ones, their ids given out
again, so no node can be known for the one it was; nothing is selected, and no undo step is
left (BEHAVIOR-ENGINE-UNDO-01). The message that the connection was lost goes, and Patchcord
says it is connected again (UI-MESSAGES-TEXT-11).

Cases:
- PipeWire restarted, Firefox's node 71 before, 80 now, and Spotify given 71: the graph laid
  out afresh, neither in the other's place.

Acceptance: test `integration_pipewire_lost_01`: the connection dropped, connected again, the
graph read and laid out afresh, nothing selected; test `ui_messages_text_11`: the loss's message gone,
the new one said; `integration_pipewire_lost_01_every_reconnect_time`: tried again each
`reconnect-time`; `integration_pipewire_lost_01_while_listing`: lost while PipeWire listed its
objects, those not listed yet still known, so they can be told gone.

### INTEGRATION-PIPEWIRE-LOST-02 — While it is lost

While the connection is lost, Patchcord MUST show the graph as it was then and ask PipeWire
nothing: a link carried is dropped, nothing made; pressing on a port and moving carries no
link; Delete, Ctrl+Z and Ctrl+Shift+Z do nothing, the undo steps kept as they are; in Devices a
list opens, but a profile, a route or a default clicked asks nothing and the list closes; undo and
redo are in `area-line`, as with nothing to undo (UI-ENGINE-TOOLBAR-02), their tooltips saying
why (UI-ENGINE-TOOLBAR-03). Selecting, zooming, moving the graph, finding and the panels work as
ever.

Cases:
- PipeWire restarted, a link selected, Delete: the link stays selected, nothing asked;
- PipeWire restarted, a link made just before: undo in `area-line`, «Can't undo while the
  connection to PipeWire is lost»; connected again, the steps gone (as below);
- connected again: the undo steps gone, nothing selected (BEHAVIOR-ENGINE-UNDO-01).

Acceptance: test `integration_pipewire_lost_02`.

### INTEGRATION-PIPEWIRE-WRITE-01 — What Patchcord writes

Patchcord MUST write to PipeWire only: a link made or taken away (BEHAVIOR-ENGINE-LINK,
UNLINK); a device's `Profile`, and a device's `Route` for one of its nodes, each marked to be
saved, for WirePlumber to keep (BEHAVIOR-ENGINE-DEVICES-02, 03); and
`default.configured.audio.sink` and `default.configured.audio.source` in the `default` metadata
(BEHAVIOR-ENGINE-DEVICES-04). It changes no other object, param or metadata.

Acceptance: test `integration_pipewire_write_01`: every request Patchcord makes, among these.

### INTEGRATION-PIPEWIRE-WRITE-02 — Connected as a manager

Patchcord's connection to PipeWire MUST say it is a manager: `media.category` = `Manager`, as
PipeWire names the category (1.6.9 `keys.h`). In a Flatpak, WirePlumber gives a client all
permissions only so (0.5.15 `find-flatpak-access.lua`); without them every write but a link is
refused (`protocol-native.c`: a device's `set_param` and a metadata's `set_property` need W).
Elsewhere WirePlumber reads it nowhere else (0.5.15).

Acceptance: test `integration_pipewire_write_02`: the connection's properties.
