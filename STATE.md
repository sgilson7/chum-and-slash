# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 519887b (branch act4, worktree hack-and-slash-act4; never pushed; main merged in at 1bb25ed, live at f57dba7)

## Where the build is

Act four Part A (T60) built on branch `act4`, stop A: waves (`world/waves.rs`, `ArenaSpec::waves`), the kneel per wave (the old rule), the drifter (`FlySpec`, model and clips), the hush (`HushSpec`, its field drawn in `scene.rs`), Arenas 22 to 30 as World 9 (indices 79-87, `number` 22-30), the swarm's mother (`swarm_mother`, `_dig`, `_rear`, CS-Q48 A), the fights menu and a HUD wave counter; `?playtest` pause card clears a wave. Tests in `crates/core/tests/waves.rs`; R60.1 to R60.21; HANDOFF "Act-four kit" has the steps, tuned numbers, strings and the local play command (`./scripts/build.sh && python3 scripts/serve.py 8000`, then `/?playtest`). Live (main, 620cc3c): T51 to T58 as before.

## Decisions in force

CS-Q47 A, CS-Q48 A, CS-Q49 A, CS-Q50 A. CS-1..CS-20; CS-19; CS-Q31..CS-Q46 as before. Open for Sam: R60.19 (act four's strings), R60.14 (tuned counts), CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

Sam said go on to Part B (T64, 2026-12-02), and main is merged in (T63's grab clip fix; fingerprints printed again on main at fe7c059, R60.2). Part B on the same branch: B1 interludes (port story-lab's code with its tests), B2 the kit's story data, B3 playthroughs, B4 the flow, B5 save version 5, B6 act three's words, B7 the story menu and the HANDOFF section's story part. Nothing deploys until Sam says. The journal's "ready for you" entry for stop A is still to write (this session was told not to edit the journal).

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
