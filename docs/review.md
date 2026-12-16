# Review

How Patchcord is checked as a whole before a release: that its specification holds together,
that its code, tests and mockups do what the specification says, and that the code is ready.
The review finds and proposes; it changes nothing itself.

## REVIEW-1 — Before every release

A release is made only after a review, with no blocker and no major finding open (REVIEW-6),
and with what REVIEW-8 runs done. Its commit is the one the review looked at, or a later one
whose every change since is a finding worked through, or a bug found meanwhile fixed: each
agreed with the maintainer, checked by a test that fails without it (found by breaking it), and
named in its commit as REVIEW-7 says. Anything else since, a feature or a change no finding
asks, needs a review again. A review MAY be run at any other time too.

## REVIEW-2 — What it looks at

Each area is looked at by an agent of its own, as `tools/review/` instructs it:

1. The specification alone: requirements that contradict each other, or a case its statement;
   what can be read two ways; terms not as the glossary defines them; a bare number where a
   token belongs; an ID referred to that doesn't exist; a requirement with no acceptance.
2. The code against the specification: a requirement not met; code that does what no
   requirement asks (PROC-6); code that does it otherwise than written; code that names no
   requirement it meets.
3. The tests against the specification: a requirement with no test its acceptance names; a test
   that doesn't fail when what it checks is broken, found by breaking that code and putting it
   back; a test that passes or fails by chance.
4. The mockups against the specification: a sheet or a panel a requirement names that isn't
   there; a panel's caption or picture that says otherwise than the requirement; a size or a
   colour not among the tokens.
5. The code itself: what CODE-1 asks; functions done twice, or done slowly where a plain way is
   as fast; code no one calls; a number or a colour written in the code, not a token; a panic
   or an unwrap where what comes in can be wrong; unsafe code and calls into C.
6. Speed: the quality tests run, every budget in `spec/quality/performance.md` held; a finding
   names what was measured (P-7).
7. PipeWire: what Patchcord reads and writes, and what it shows of it, grounded in the source of
   PipeWire and WirePlumber at the versions the specification names, and checked against the
   graph base; the live tests that only read run.
8. The principles: each of P-1 to P-7 held, the pictures, reports and logs Patchcord makes
   showing nothing private (P-6) among them.
9. Documents and the build: README, the man page and the keys as the specification has them;
   everything in the repository in English; CI, the packages, the licences of what is built in,
   the least Rust version.

## REVIEW-3 — Agents by role

An area's agent is chosen by what the area needs, named by role, not by model: the most capable
at hand for judgement (areas 1, 2, 7 and checking findings, REVIEW-5); a capable one that sees
images for the mockups (4); a faster one for sweeps through many files (parts of 5 and 9), what
it finds weighed by a capable one.

## REVIEW-4 — A finding has proof

A finding names where it is (a file and a line, a requirement's ID, a mockup's panel) and how to
see it: the steps that show it, the test that fails, the figure measured; for PipeWire, the
source file and line and the graphs of the base that bear it out. What is guessed, or holds
only on one machine, is not a finding: it is said as a question.

## REVIEW-5 — Each finding checked by another

Each finding is checked by an agent that did not make it, set to disprove it. Only what holds
is reported.

## REVIEW-6 — How much it weighs

- Blocker: Patchcord crashes, loses or sends sound where the graph doesn't show it, breaks a
  principle, or does what the specification forbids.
- Major: code, a test or a mockup says otherwise than the specification; the specification
  contradicts itself; a requirement untested, or its test unable to fail; a budget not held.
- Minor: what is hard to read, done twice, written as a bare number, or worded loosely.

## REVIEW-7 — The report, and after it

The report gives the findings by area, the heaviest first, each with its proof and what is
proposed. The maintainer decides each. A fix follows the rules as any change does: the
specification first, in a commit of its own (PROC-2, PROC-6), then the code; a refactoring the
review proposes is done only as the maintainer agrees. A minor finding left as it is goes to
`ROADMAP.md` with why. The report itself is not committed.

Every commit that works a finding through names it at the end of its subject: `(review
<commit> <area>.<number>)`, the commit the review looked at and the finding's number in the
report, each finding it works through where it is more than one, as `(review f753bca 4.44,
4.46)`. A bug found while the findings are worked through, fixed then, is named the same way
as `(bug found in review f753bca)`. So what changed since the review, and why, is read from
git alone (REVIEW-1).

## REVIEW-8 — What runs only before a release

What a plain `cargo test` and CI leave out is run before a release, on the reference machine
(QUALITY-PERFORMANCE-GRAPH-02):

- every test marked `#[ignore]`, as its reason says, the speed tests in release and alone, as
  area 6 runs them; `quality_performance_memory_02` once over the whole `drift-span`;
- of those, a test that changes the live graph (its reason says so) only as the maintainer
  agrees, each time (CLAUDE.md);
- every `Acceptance: by hand:`, its steps done as written;
- the release workflow rehearsed (`workflow_dispatch`): every package built and checked, its
  licences' file made, each distribution's image used, nothing released.

What fails is a finding, weighed as REVIEW-6.
