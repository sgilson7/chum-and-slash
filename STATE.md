# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: (set below) on branch `side` (worktree `hack-and-slash-side`, off bc91352), T72 and T73, not merged; main has T68-T71 from the background agent; live 4ee8451

## Where the build is

Live at 048c840 (T65, 2026-12-03): acts one to four, act four merged from branch `act4` (Part A T60: waves, drifter, hush, Arenas 22-30, the swarm's mother; Part B T64: interludes, the kit's story, save version 5). T63 grab clip fix live. T66 (live at 4ee8451, T67): `tools/fight_score.py` scores each fight's uniqueness (distance to its nearest peer in the act) and cohesion (role entropy), and plans drifter swaps; drifters now in Arenas 4, 11, 13 (in the mudfish's place, R66.4) and 18; act one's variety 0.584 to 0.721, act two's 0.739 to 0.866; test `drifters_fly_in_four_fights_of_acts_one_and_two`; fingerprints of those four printed again (R66.5). Journal tab "Fight score" (entry 2026-12-03-t66-drifters, figures from journal drafts/t66/score.py). T72 (branch `side`, while T68-T71 run on main): the story menu keeps each part of act four's line whole (page only, `drawJournal`); Arena 22's c2 meets the drifter as known (R66.6 done); the score judges act three within its route and muddle wave by wave (R72.1: act three 1.109, act four 0 muddled); T73: Sam chose R72.2 (CS-Q51 A): shore 2 is a stalker and two drifters, test `two_drifters_hang_over_the_broken_pier`, act three 1.149; its fingerprint is printed again after the merge; worktree `hack-and-slash-act4` removed.

## Decisions in force

CS-Q47 A to CS-Q50 A; CS-1..CS-20; CS-Q31..CS-Q46 as before. Swaps keep the enemies Sam's story words name (R66.3, `KEEP` in fight_score.py). Open for Sam: R64.12, R60.19, R60.14, CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

When the agent reports T68-T71: check main, merge `side` into main (STATE, HANDOFF, TRIAGE, SECOND-ORDER, breaks.json will conflict: keep both), print act3_shore_2's fingerprint again (and the agent's explained ones), run the bot, check.sh, then deploy everything at once (T73: Sam said deploy when all is done), live check, journal. Later: drawn shots for act four's endings (R64.9); Astra's arena words (R60.19).

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
