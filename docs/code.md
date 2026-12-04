# Code

How Patchcord's code is written. These rules hold for the program's own code, what is built
into Patchcord, and for its tests. Tools, scripts and mockups (`tools/`, `design/`,
`research/`) don't fall under them.

## CODE-1 — Written for a person to read

Patchcord's code is written so that a person reads it and understands it:

- names say what a thing is or does, in the words of the glossary and the specification;
- a function does one thing, and is understood from itself and the names of what it calls,
  without reading far away;
- the plain way is taken over the clever one; where speed needs a less plain way, a comment
  says why and what was measured (P-7);
- a comment says why, not what the code already says.

Code the maintainer finds hard to follow is rewritten until it reads plainly, not explained
in conversation.
