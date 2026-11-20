# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: decb61a

## Where the build is

T36 (the keeper's finisher: world/finish.rs, data/finisher.json from tools/finisher.py, film tools/finisher_film.py) deployed after check.sh passed. T37 (Step-Grandma as the second track, Sam confirmed permission) open: the headless tab recording stalled; data/music.json lists it, build.sh drops it until web/music/step-grandma.mp3 exists.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (T22 saves, still to do). Open for Sam: CS-Q29 / R31.1 (parry key F, grab moved to the tap), CS-Q30 / R31.7 (should leaps stop at the hero), R28.6, R1.16.

## What is next

Record Step-Grandma (scratchpad rec_tab.py drives Sam's converter's Choose the tab), add it to LICENSES.md, close R37.1, deploy. Then T22.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
