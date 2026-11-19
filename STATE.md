# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 4763e99

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at bad06b1 (T1-T14). Committed, not deployed (4763e99): T15 Chapter 3 (Arenas 9-11, heavy_brute and scout, R15.1); T17 core (music on/volume, `ui.music`; the track waits on R17.1); T18 finishers (Spin Slash, Crescent, Skybreaker, Hook; `finishers` in combat.json; glow 36 ticks drawn in scene.rs; `hud.combo` banner 100 ticks, R18.1); T19 grab and throw in `crates/core/src/world/grab.rs` (B_GRAB on pad 6, Q tap; toss/slam/up; landing and impact damage, R19.1, R19.2); T20 d-pad cycles targets (B_CYCLE_BACK, R20.1). 102 break rows; every new row run and caught; quick check passed in three engines.

## In progress

Full `./scripts/check.sh`, then `./scripts/publish.sh`, the live check, journal entries (T15 live, T17-T20, deploy) and republish with files for img/build/*.png; HANDOFF.md "What passed" and counts from `./scripts/count-tests.sh`.

T16 stage plan: written (journal 2026-11-19-stage-plan), waiting on CS-Q28. Research pointers: CHUMWORLD `scatter.rs` tufts 410-447, blades 776+, band 157-173, sink 237-272, `wind.rs` 80-140; Ape Race `ruinsscape.rs` 228-261, `foam()` 1409-1480, `baymodels.rs` 3125-3160. Our backdrop `scene.rs` 138-295.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. Person rows: R1.16 (strings at the foot of SECOND-ORDER.md), R5.1, R14.2/CS-Q26, R17.1/CS-Q27. Sam: guard size and brute timing fine; running is enough defence.

## What is next

Check, deploy, live check, journal; then T16 once CS-Q28 is answered.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
