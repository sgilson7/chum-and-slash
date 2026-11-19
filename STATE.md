# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 9840627

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at 044b31a: T1-T21, T24, and the whole stage (T16 parts 1-4). check.sh and the live check passed in three engines. Journal entries 2026-11-19-stage-part4 and 2026-11-19-live-stage.

## In progress

T16 finished: all four parts in `crates/core/src/stage.rs` (`floor`, `wind`, `water`, `drift`, `building`, `outer`), numbers in `data/stage.json`; software path (`low_detail`) leaves out grass, collar, drift and the new skyline. Deployed at 044b31a. Next: T22 with Builder's saves kit (card:kits.saves.files, card:kits.saves.what-it-changes): copy `save.rs`, `storage_fence.rs` (replaces `no_storage.rs`), `web/save/store.js`, `tests/saves/`; keep `Game::save`/`load` (game.rs ~814) as the stored text; BUILDER-SPEC.md D17 row.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (grades between visits, T22), CS-Q27 B with "I have permission to use for non monetized usage" (T23: commit `web/music/theme.mp3` once Sam saves it, record the permission in LICENSES.md), CS-Q28 A. Person rows: R1.16, R5.1, R17.1 (MP3 to save), R24.1 (which name).

## What is next

Part 2 (wind), then 3, 4, T22, check.sh, deploy.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
