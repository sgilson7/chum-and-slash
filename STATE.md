# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: d107ee9

## Where the build is

Live at a6d3755 (T1-T30). T31 built and committed (see the commit line): the beast (Arena 13, The brood pit; four-armed skeleton, nine clips, two slashes a leap, catches any ground launcher, a throw lifts it), the parry on LT / L2 / F (grab now L1 / LB / Q tap), drills T28 Parry and T29 Throw the beast. All tests pass; all 29 drills pass in the browser (playtest script in the scratchpad, play3.py); 14 stale break rows repaired (R31.8).

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (T22 saves, still to do). Open for Sam: CS-Q29 / R31.1 (parry key F, grab moved to the tap), CS-Q30 / R31.7 (should leaps stop at the hero), R28.6, R1.16.

## What is next

Journal entry for T31 with CS-Q29 and CS-Q30 as chips, check.sh, deploy, live check; then T22 (card:kits.saves.files).

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
