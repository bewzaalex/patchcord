# Area 5: the code itself

Role: sweeper for the sweep through `src/`, judge for weighing what it finds.

Look for:
- what CODE-1 asks (docs/code.md): names not in the glossary's and the specification's words, a
  function doing more than one thing, a comment saying what instead of why;
- functions done twice, whole or nearly, that one would serve;
- work done slowly where a plain way is as fast: something built again each frame that doesn't
  change, a search through all where a map serves, a copy where a borrow serves. Say what it
  would cost on `stress`; measure it where it may matter (P-7);
- code no one calls; a token in `src/tokens.rs` no code uses;
- a number or a colour written in the code where a token of `spec/tokens.md` belongs, or a size
  of its own not named as a constant;
- a panic, an `unwrap` or an `expect` where what comes in (from PipeWire, a file, the user) can
  be wrong;
- `unsafe` code and calls into C: what keeps each sound.

Proof: the file and line, and for a duplicate both places; for speed, the figure.
