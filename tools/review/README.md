# The review

How the review `docs/review.md` asks for is run: `review.js` starts an agent for each area of
REVIEW-2, each following its file in `areas/`, then has each finding checked by another agent
set to disprove it (REVIEW-5). It finds and proposes; it changes nothing in the repository.

Run it from Claude Code at the repository's root, on a clean tree at the commit to review:
ask for the review to be run with the Workflow tool from `tools/review/review.js`. It returns the
findings that held, by area, the heaviest first; the report of REVIEW-7 is written from them
in the conversation, never committed.

The areas run side by side, except speed (area 6), which runs alone after them, so that no
other agent's build or tests weigh on what it measures. The tests' area (3) breaks code to see
a test fail, so it works in a git worktree of its own.

While it runs, whoever started it watches the disk's free room and stops the review before it
runs out; a stopped review is resumed from its run, what was done kept. Before speed starts,
the review is stopped so the maintainer can close every other program, then resumed.

## Roles

Each agent is given a role (REVIEW-3); `review.js` names, in one place, the model each role
runs on now:

- judge: the most capable model at hand, for judgement;
- sees: a capable model that sees images;
- sweeper: a faster model for sweeps through many files, what it finds weighed by a judge.

## What every agent keeps to

- The rules come first: `docs/process.md`, `docs/principles.md`, `docs/code.md`,
  `spec/README.md`, `docs/glossary.md`, and `docs/review.md` above all.
- A finding has proof (REVIEW-4): where it is (a file and a line, a requirement's ID, a mockup's
  panel) and how to see it (the steps, the test that fails, the figure measured; for PipeWire,
  the source file and line and the graphs of the base that bear it out). What is guessed, or
  holds only on this machine, is not a finding: it is given as a question.
- Its weight is as REVIEW-6 says: blocker, major or minor.
- It changes nothing in the repository: no edit, no commit. What it builds or breaks to check
  something it does in a scratch directory or its own worktree, and puts back; and it removes
  what it made there before it ends.
- It builds in the repository's own `target/`, shared by every agent, with
  `CARGO_INCREMENTAL=0`, so the agents' builds don't pile up beside each other (one debug build
  of the tests is some 10 GB); only area 3's worktree builds in a target of its own, inside the
  worktree, removed with it. No build goes to `/tmp`: it is in memory, smaller than a build.
- It never breaks code in the repository's own tree, which every agent reads and builds at
  once: a check that breaks code to see a test fail does it in a git worktree of its own, with
  a target of its own inside it, both removed when done.
- It changes nothing in the live audio graph: only the tests that read run live.
- The graph base, `research/graphs/raw/`, is kept on the maintainer's machine only: it holds
  private data, and none of it is quoted in a finding (P-6); a graph is named by its file.
- Each finding says what is proposed, in a sentence: the review proposes, the maintainer
  decides.
