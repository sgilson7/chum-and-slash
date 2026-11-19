# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 1c66935

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at a893597 (T27, the theme; T26, the name CHUM MAY CRY; on top of e771f71): T1-T21, T24, T25 (hit stun, super armor, Dash Strike 8 m) and the whole stage (T16). check.sh and the live check passed in three engines. Journal entry 2026-11-19-live-t25.

## In progress

T28, the training branch: built; a subagent played all 23 in Chromium by the prompts and all passed (R28.6), and its script passed again after the fixes; being deployed. Drills are `drill: true` arenas in `data/arenas.json` (map rows from (540, 820); `from: "arena3"`), engine in `tutorial.rs` (`Tutorial::drill`, triggers Ready/Stunned/TargetAir/Holding/Far, `DRILL_RAMP` 4, `DRILL_HOLD` 6, `DRILL_RETRY` 150, `answers`), game side in `game.rs` (`drill_done`, `continue` within a line, branching road, `number` T1..). Tests pass, including `bot_clears_each_arena` over all 34. Next: playtest fixes, quick-check, commit, check.sh, deploy, journal entry with `img/build/training-menu.png`. Then T22 (card:kits.saves.files).

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (grades between visits, T22), CS-Q27 B with "I have permission to use for non monetized usage" (T23: commit `web/music/theme.mp3` once Sam saves it, record the permission in LICENSES.md), CS-Q28 A. Person rows: R1.16, R5.1, R24.1 done (CHUM MAY CRY).

## What is next

Part 2 (wind), then 3, 4, T22, check.sh, deploy.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
