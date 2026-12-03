# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: (T66 commit follows 3a41eec; main; live 048c840, T66 not deployed)

## Where the build is

Live at 048c840 (T65, 2026-12-03): acts one to four, act four merged from branch `act4` (Part A T60: waves, drifter, hush, Arenas 22-30, the swarm's mother; Part B T64: interludes, the kit's story, save version 5). T63 grab clip fix live. T66 (not deployed): `tools/fight_score.py` scores each fight's uniqueness (distance to its nearest peer in the act) and cohesion (role entropy), and plans drifter swaps; drifters now in Arenas 4, 11, 13 (in the mudfish's place, R66.4) and 18; act one's variety 0.584 to 0.721, act two's 0.739 to 0.866; test `drifters_fly_in_four_fights_of_acts_one_and_two`; fingerprints of those four printed again (R66.5). Journal tab "Fight score" (entry 2026-12-03-t66-drifters, figures from journal drafts/t66/score.py).

## Decisions in force

CS-Q47 A to CS-Q50 A; CS-1..CS-20; CS-Q31..CS-Q46 as before. Swaps keep the enemies Sam's story words name (R66.3, `KEEP` in fight_score.py). Open for Sam: deploy T66; R66.6 (Arena 22's intro meets the drifter as new), R66.7 (act three variety 0.295, act four 6 of 9 muddled), R64.12, R60.19, R60.14, CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

Sam reads the Fight score tab and says whether T66 deploys; if so, publish.sh, the live check, a live entry. Later: drawn shots for act four's endings (R64.9); Astra's arena words (R60.19, R66.6); maybe the same search for acts three and four (R66.7). The worktree `hack-and-slash-act4` is merged and can be removed when Sam says.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
