# Closed, Patchcord leaves the graph as it would be without it

Status: accepted · 2026-12-02

## Context
A user who doesn't understand what happened should be able to close Patchcord, open their
programs again, and have everything as it was before Patchcord. Cords were made with
`object.linger`: they stayed in PipeWire after Patchcord closed, so what it patched lived on
without it, unseen. Its units (WAVEMAKER, AMBIENCE, DENOISE, MIMIC, ON AIR) already go with it.

## Decision
- **Every link Patchcord makes goes when it closes.** A cord's link is made without
  `object.linger` (`Linked::Active`) and lives as long as Patchcord keeps its proxy
  (`pw::Cord`), let go once the server removes the link.
- **Patchcord does no routing of its own.** It doesn't make links the user didn't patch, and
  doesn't put back links that went (a program's stream made again for a new call). What a
  program's new stream is linked to is WirePlumber's (its default, its own memory of where a
  program plays, the program's own choice of device).
- **WirePlumber doesn't remember Patchcord's own nodes**: its meters, the cue, its units
  (`state.restore-props` and `state.restore-target` false on each). They are made afresh each
  run (a meter's name is the device it measures: WirePlumber's memory had a row for every one
  ever made), and Patchcord sets what they start at itself.
- **Nothing is kept between runs yet**: cords aren't restored when Patchcord opens again. Kept
  for later in docs/ROADMAP.md.

## Rejected
- **Lingering cords** (until now): what Patchcord patched stayed, unseen, after it closed; the
  graph wasn't what it would be without Patchcord.
- **Patchcord putting a program's cords back** each time its stream comes again: Patchcord
  would route behind WirePlumber's back, the two racing for each new stream (WirePlumber links
  it first).

## Links
docs/ROADMAP.md (a patch kept between runs); ADR 0036 (ON AIR goes when Patchcord closes).
