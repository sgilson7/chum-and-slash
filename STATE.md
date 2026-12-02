# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 4554848 (main; live e0e68ad)

## Where the build is

Live at e0e68ad (2026-12-02): the story (T41), act three (T42), the burrower and air strings, openings, cutscenes, the story's state (T44, T45 drills, T47). Journal pages added: Burrower, Hero (T46 mockup; T49/T50 five heroes, three bulky and two slim, overlaps counted by drafts/t46/overlap.py; CS-Q42 re-posed), Weapons (T45 plan), Steam (T48). All of T41 to T48 recorded in TRIAGE.md as done.

## Decisions in force

CS-1..CS-20; CS-19; CS-Q31..CS-Q41 at their defaults. Open for Sam: CS-Q29, CS-Q30, CS-Q42 (which of five heroes), CS-Q43/44 (weapons), CS-Q45/46 (name, music for sale), R1.16, R41.3, R47.3 (a flaky reload in the browser check).

## What is next

Sam reviews the Hero page's round three (five heroes, three bulky and two slim; journal drafts/t46/heroes.py, overlap counter drafts/t46/overlap.py). Then, on his answers: put the chosen hero into tools/models.py hero() and rewrite CS-20 (CS-Q42), the first weapon (CS-Q44), act three's own scenes, stop 2's proofs (R41.5).

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
