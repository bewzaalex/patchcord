# Process

How Patchcord's rules are made and changed. These rules come before every other.

## What the rules are

The rules are what is written in the repository: `CLAUDE.md`, everything in `docs/` and
`spec/`, the decisions (ADRs) and `spec/tokens.md`. Nothing outside the repository is a rule:
an AI assistant's memory or notes are not, and where they disagree with the repository, the
repository is right.

## PROC-1 — Rules are the maintainer's

AI may propose a rule or a change to one, as a draft in conversation; it enters the repository
only after the maintainer approves it. AI never adds, changes or removes a rule on its own,
even to fix a contradiction it finds: it reports it.

## PROC-2 — A change to rules is a commit of its own

A change to rules is a commit of its own, touching only rule files. Its message says what
changed and why it is needed. Code that follows a rule change comes in later commits that name
the requirement IDs.
