# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 7b29c55 (main; the story work came from story-branches in ~/Documents/ChumMayCryStory/chum-may-cry, fast-forwarded, R41.1)

## Where the build is

T41 story kit steps 2-9 (all 21 missions, `card:mine` for "Story kit" in HANDOFF.md), T42 (defaults CS-Q31..36 A; Undertow string), T43 (TikZ portraits, the TikZ city map opening as fights are reached, Training menu) built; check.sh then deploy under way. CS-Q37 A: "!" allowed in data/story/story.json (copy.rs ALLOWED).

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh (CS-19). CS-Q31..CS-Q37 A. Open for Sam: CS-Q29 / R31.1, CS-Q30 / R31.7, R1.16, R41.3 (three scenes for story-lab).

## What is next

Deployed 8b67976 (journal live entry 2026-12-01-story-live; artifact Version 35). Now act three (T42), plan:
- data/act3.json: a route per ending (6), each 3 new arenas (act3_<ending>_<n>, chapter per route, world 3 "Act three") and an epilogue; words mine, listed in SECOND-ORDER.
- 8 new variants on the old bodies (combat.json, pilots.json trees copied from the base, text enemy.*): ember_dog, ash_pup, tide_caster, hollow_stalker, bulwark_brute, brood_mother, reef_whelp, lamp_warden.
- StorySave.act3_next (save VERSION 2, tests/saves/v2), story_play plays the route after the ending; act-three fights keep Try again; the won card goes on; an epilogue screen after the third; revealed() opens a route's stops only when reached.
- Tests + break rows; bot_clears_each_arena must clear the new arenas; check.sh; deploy.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
