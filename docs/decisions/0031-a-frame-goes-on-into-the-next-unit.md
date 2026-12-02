# A frame goes on into the next unit

Status: accepted · 2026-11-30

## Context
A frame is a node (ADR 0014), and a frame stayed whole on one unit. DENOISE's frame (its IN, its
scope and knobs, its OUT, ADR 0030) is wider than a narrow rack's unit: it ran past the right
rail, then the rack was made as wide as the frame and scrolled sideways. Splitting it into two
frames would break the rule that a frame is one block in the graph.

## Decision
- **A frame is made of pieces** that are never cut: its sections (a group's jacks and controls)
  and a unit's blocks (DENOISE's, MIMIC's, WAVEMAKER's, AMBIENCE's, ON AIR's). A frame goes from left to right; what doesn't fit at a unit's right goes
  on into the next unit at its left, a piece at a time (`face::pieces`, `torn_rows`). A frame
  whose first piece doesn't fit beside the name and screen starts on the next unit, that one left
  to the name (2026-11-30: in a narrow window a WAVEMAKER's block went beside the name anyway, past
  the face's edge).
- **Where it breaks, its edge is torn**, as paper: the frame's outline and band on each part, the
  torn side an uneven line, the same rip on both parts (seeded by its node) so the eye joins them
  (docs/design/frame-break, variant B; `face::frame_part`, `rip`). A tear is a tear, not the
  frame's edge (2026-12-02): the frame's edge (its outline, a cast ridge, a raised plate's rim)
  stops a little short of it, and the tear is a thin dark rough line of its own (it was drawn in
  the frame's colour, and a look's edge went along it). Its name
  is on its first part only; a part that starts its unit has no rule before it.
- **Whole is better than torn**, and no small tails: of the layouts with the fewest units, the one
  with the fewest tears. A face that takes two units anyway, whose frame fits only in part on the
  first but whole on the second, has it whole on the second. A frame is torn only where whole it
  would need a unit more, or is wider than a unit.
- The narrowest a rack can be is now its widest piece, not its widest frame: a narrow window's
  rack grows down rather than scrolling sideways (it scrolls only for a piece wider than it).

## Rejected
- A frame per section, or per piece (DENOISE's jacks and its settings as two frames, docs/design/
  denoise variant I): two frames for one node.
- An even zigzag for the rip (variant A): it read as a pattern printed on the frame, not a tear.
- Tearing wherever a unit is full (as text wraps): small tails of frames on the next unit.

## Links
`face::pieces`, `piece_w`, `piece_gap`, `torn_rows` (`Tear`), `frame_part`, `rip`,
`rack_min_w`; tests `a_frame_is_torn_only_where_whole_it_needs_another_unit` (`face.rs`),
`a_frame_too_wide_for_its_unit_goes_on_into_the_next` (`scene.rs`).
docs/design/frame-break, ADR 0004 (the rack), ADR 0014 (a frame is a block), ADR 0030.
