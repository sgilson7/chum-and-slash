# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: d107ee9

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at b7a5260 (T1-T31): T31 the beast (Arena 13), the parry on LT / L2 / F (grab on the tap), drills T28-T29. check.sh and the live check passed in three engines; journal entry 2026-11-19-live-beast-parry.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (T22 saves, still to do). Open for Sam: CS-Q29 / R31.1 (parry key F, grab moved to the tap), CS-Q30 / R31.7 (should leaps stop at the hero), R28.6, R1.16.

## What is next

T22 (card:kits.saves.files); read CS-Q29 and CS-Q30 answers from the journal when Sam says they are in.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
