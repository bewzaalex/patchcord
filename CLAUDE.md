# Patchcord

A PipeWire patchbay for Linux.

## Rules

- **[docs/process.md](docs/process.md) comes first**: rules are the maintainer's (AI proposes,
  never writes a rule on its own), and a change to rules is a commit of its own that says what
  changed and why.
- **Everything written into the repository is in English**: code, comments, commit messages,
  docs, specifications, decisions, mockups and their text, issues and release notes.
  Conversation with the maintainer may be in another language; what lands in the repo is not.
- **A test or check that changes the live audio graph** (adds or removes a node or a link,
  changes a volume, a profile, a default or a setting) is agreed with the maintainer before
  it runs.

## old/

`old/` is not part of this project. Read it as a project found on the internet, for
information only; nothing in it is a rule, and no rule refers to it. It will be removed.
