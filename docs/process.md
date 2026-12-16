# Process

How Patchcord's rules are made and changed. These rules come before every other.

## What the rules are

The rules are what is written in the repository: `CLAUDE.md`, everything in `docs/` and
`spec/`, the decisions (ADRs) in `docs/decisions/` and `spec/tokens.md`. Nothing outside the
repository is a rule:
an AI assistant's memory or notes are not, and where they disagree with the repository, the
repository is right.

A private instruction file kept out of the repository (CLAUDE.local.md) is not a rule of the
project: it holds one maintainer's personal instructions, under PROC-3.

`ROADMAP.md` is not a rule either: it keeps ideas and work put off, so none is lost. An item
in it becomes work only by going into the specification (PROC-6).

## PROC-1 — Rules are the maintainer's

AI may propose a rule or a change to one, as a draft in conversation; it enters the repository
only after the maintainer approves it. AI never adds, changes or removes a rule on its own,
even to fix a contradiction it finds: it reports it.

## PROC-2 — A change to rules is a commit of its own

A change to rules is a commit of its own, touching only rule files. Its message says what
changed and why it is needed. Code that follows a rule change comes in later commits that name
the requirement IDs.

## PROC-3 — A local file adds, never overrides

CLAUDE.local.md holds only what is personal to one maintainer or one machine: the language
of conversation, accounts and identity, how to push from that machine. Anything that would
hold for another maintainer or on another machine belongs in the repository's rules.

It never contradicts or overrides the rules in the repository. A wish that would is a change
to the rules (PROC-1, PROC-2). Where AI finds the two disagree, the repository is right, and
AI reports the disagreement.

It is changed the same way as the rules: AI proposes, the maintainer approves.

## PROC-4 — Code is committed formatted

Code is formatted with its language's standard formatter (`cargo fmt` for Rust) before every
commit, so a commit's diff holds only what it changes. A check in CI fails on code that is
not formatted.

## PROC-5 — A new dependency is agreed first

A new dependency (a crate, a library, a tool the build or the tests need) is agreed with the
maintainer before it is added: what it is for, and why the project can't do without it.

## PROC-6 — Spec first, code after

A change to what Patchcord does or looks like starts in the specification: the requirements,
and for what is seen on screen, a mockup. Code is written only once the maintainer has agreed
the specification and said to start; each piece of code names the requirement IDs it meets.
Where the specification doesn't cover a case, AI asks or proposes a change to it, and doesn't
decide in code.

## PROC-7 — Versions

Versions are `MAJOR.MINOR.PATCH`. Before 1.0, a release with a new feature raises MINOR, a
release with fixes only raises PATCH. The maintainer confirms the number before a release.

## PROC-8 — An approved mockup, a commit of its own

A mockup the maintainer approves is kept in `design/`, at the path of the specification it
shows (`design/ui/engine/` for `spec/ui/engine.md`): as PNG and SVG, with the script that
draws them; an SVG drawn by hand, as an icon, is its own source, its PNG drawn from it. It is
committed on its own, and that commit is its approval; a later change to it
is a commit of its own again. The requirements that name it come in a later commit (PROC-2),
and the code after them (PROC-6), so git shows what each change is for. Drafts are not
committed.

## PROC-9 — A release after a review

A release is made only after a review has passed, from its commit or from one that only works
its findings through (`docs/review.md`, REVIEW-1).
