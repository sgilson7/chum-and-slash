# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: cb46b6b (branch act4, worktree hack-and-slash-act4; never pushed; main merged in at 1bb25ed, live at f57dba7; the handoff commit follows it)

## Where the build is

Act four built on branch `act4`, Parts A and B. Part A (T60): waves, the drifter, the hush, Arenas 22 to 30 (World 9), the swarm's mother; R60.1 to R60.21. Part B (T64): interludes ported from story-lab 686b55c with its walk (`story/check.rs`, `tests/interlude.rs`); the kit's story data whole (`data/story/`, `data/act3_text.json`); the flow Arena 21's scene, its interlude as a cutscene (`run::INTERLUDE`), act three by `StorySave::interlude`, its epilogue, Arenas 22 to 30 with scenes, act four's ending; save version 5; act three's 48 rewritten words; the story menu's act-four line. Tests in `story.rs`, `story_run.rs`, `old_saves.rs`, `interlude.rs`; R64.1 to R64.13; HANDOFF "Act-four kit", Part B. check.sh passed (notes/runs/20261203-002356-check.sh-.log). Local play: `./scripts/build.sh && python3 scripts/serve.py 8000`, then `/?playtest`.

## Decisions in force

CS-Q47 A (skins earned at the interlude of the same name), CS-Q48 A, CS-Q49 A, CS-Q50 A. CS-1..CS-20; CS-19; CS-Q31..CS-Q46 as before. Open for Sam: R64.12 (act four's story strings; the coordinator's journal entry names it), R60.19, R60.14, CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

Sam plays acts three and four locally and says whether the branch merges and deploys. The coordinator writes the journal entries for Part B (this session may not edit the journal). Later: drawn shots for act four's five endings (R64.9); Astra's arena words for 22 to 30 (R60.19).

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
