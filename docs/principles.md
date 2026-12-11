# Principles

What every requirement and every change keeps to. A requirement that would break a principle
is wrong, or the principle is changed first (PROC-1, PROC-2).

## P-1 — The graph is honest

Patchcord shows what PipeWire has, and makes sound go only where the graph shows it going.

- It never hides a node, a port or a link to make a picture tidier. A view may leave out
  what its purpose doesn't need, but Engine, with Under the hood, leaves out nothing.
- Every way sound goes is a link one can see. Patchcord never passes sound inside itself
  from one of its nodes to another: that would be a way with no link.
- A link is never drawn to something that isn't shown.

## P-2 — Only what PipeWire says

Names, kinds, grouping, roles and icons come from what PipeWire reports: the objects'
properties, parameters and links. Patchcord doesn't look at the system beside it to learn
about the graph or to show it: no desktop files, no process lists, no guessing from other
sources. Where PipeWire can't tell two things apart, Patchcord shows them as they are, and
doesn't guess.

What PipeWire reports is shown as fact. What Patchcord infers from it, PipeWire not saying it,
is shown only where the specification names that inference, and then the user is told that it
is inferred and from what, where it is shown or where the object is inspected.

## P-3 — Sound flows left to right

In every view, sound goes from left to right, as the user hears it: on the left where it
comes in, on the right where it goes out. A microphone or a program that plays is where sound
comes in; speakers or a program that records is where it goes out. This is the user's view,
not the computer's: to the computer a microphone is an input, to the user it is where sound
starts.

## P-4 — A program, not a service

Patchcord runs only while it is open: nothing of it is left running in the background. When
it closes, the nodes it made close with it, and with them every link to and from them.

Whatever can live without Patchcord stays: a link between nodes it didn't make, a program
moved from headphones to speakers, a volume, a profile, a route, the default sink and source.

Nothing is left behind that no longer works: no link to a node that's gone, no memory in
WirePlumber of a node that's gone.

## P-5 — No routing of its own

Patchcord makes or removes a link only when the user does. It never links a new stream by
itself, never puts back a link that went, and keeps no rules of its own about what goes
where: that is WirePlumber's work. When Patchcord is to remember where something plays, it
asks WirePlumber to remember it.
The links to and from Patchcord's own nodes are the one exception: Patchcord makes and takes
them away itself, as it runs those nodes (BEHAVIOR-ENGINE-LINK-05).

## P-6 — Private by default

What Patchcord makes for others to see (a picture, a report, a log, a screenshot in the
repository) shows no private data: no MAC addresses, no serial numbers, no host name, no names
the user gave their devices, and no name of the user. A device's make and model, as its maker
names it («WH-1000XM4», «Scarlett 2i2 4th Gen»), is not private: many people own one.

## P-7 — Measure before making faster

What is slow is found by measuring, not by guessing. A change made for speed names what was
measured before it and after it.
