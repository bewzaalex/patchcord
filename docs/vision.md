# Vision

Patchcord makes managing PipeWire understandable, simple and beautiful. With it one can:

- link and unlink nodes;
- set volumes, balance and mute;
- choose what plays where and what records from where, and the default sink and source;
- choose a device's profile and route;
- see the level of sound where it matters to the user, such as a microphone's;
- listen to any port (cue);
- add effects built into Patchcord, linked into the graph like any other node;
- read everything PipeWire knows: every node, port, link and parameter.

## Three views of one graph

Each view is for a different need. All three show the same PipeWire graph, and a change made
in one is seen in the others.

- **Mixer**: for someone who only wants to set volumes and choose what plays where and what
  records from where.
- **Rack**: for connections beyond that, such as several effects or devices in a row. The
  graph is drawn as a rack of rackmounts, linked with patch cords.
- **Engine**: for a full and exact understanding of what happens in PipeWire. The graph as a
  block diagram of every node that has ports, with its ports and links, linked entirely by
  hand. Beside it, Under the hood: everything else PipeWire knows, every parameter readable.

## Not doing

Added one by one, each with why.
