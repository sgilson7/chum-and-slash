# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: c3e0e2e

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at c3e0e2e (T1-T15, T17-T20): Chapter 3 (R15.1); music controls (the track waits on R17.1); finishers, glow and name banner (R18.1); grab and throw in `crates/core/src/world/grab.rs` (R19.1, R19.2); d-pad targeting (R20.1). check.sh passed; live browser check passed in three engines; 170 tests, 102 breaks. Journal Version 12: entries 2026-11-19-fixes-t17-t20 and 2026-11-19-live-t15-t20, Live now rewritten.

## In progress

T16 stage plan: written (journal 2026-11-19-stage-plan), waiting on CS-Q28. Research pointers: CHUMWORLD `scatter.rs` tufts 410-447, blades 776+, band 157-173, sink 237-272, `wind.rs` 80-140; Ape Race `ruinsscape.rs` 228-261, `foam()` 1409-1480, `baymodels.rs` 3125-3160. Our backdrop `scene.rs` 138-295.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. Person rows: R1.16 (strings at the foot of SECOND-ORDER.md), R5.1, R14.2/CS-Q26, R17.1/CS-Q27. Sam: guard size and brute timing fine; running is enough defence.

## What is next

Sam plays the build; T16 once CS-Q28 is answered.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
