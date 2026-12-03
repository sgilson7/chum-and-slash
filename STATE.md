# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: f57dba7 (main; live f57dba7; branch act4 at 519887b)

## Where the build is

T63: R56.2's grab clip fix live at f57dba7 (2026-12-02, live browser check passed): the grab and the ground throws play their own clips. Act four Part A done on `act4` at stop A (journal 2026-12-02-act4-ready), and Sam said go on (T64): Part B, steps B1 to B7, in progress on `act4` by one agent; main merged into act4 and the fingerprints printed again on main at fe7c059 (R60.2). T58 live at 620cc3c (2026-12-02, live browser check passed; Controllers screen: pair a controller so Steam's virtual pad can't take its place; `game/pads.rs`, save version 4, R58.1; R58.3 open). T56 and T57 live at d337b04 (2026-12-02, live browser check passed): the Air Suplex flies two jumps high, flips and corkscrews down head first (`world/suplex.rs`, R56.1); the pause card's Moves screen lists every move and string with buttons, a line and a looping video (`game/moves.rs`, `tools/move_videos.py`, R57.1). Open: R56.2 (ground throw clips may be overwritten by idle; the body swings wide at the apex). T51 live at 263efa1 (2026-12-02, live browser check passed): the hero and five skins on the fights menu, each earned at an ending (tools/skins.py into models.json; `model::dressed`, `World::dress`, `Game::look_ui`); Tamsin's staff earned at A shared shore (`weapons.staff` in combat.json, its drill T36); save version 3 (endings, skin, weapon; tests/saves/v3-look.json). Live before it: e0e68ad (T41-T47). Journal Hero page: rounds one to three of the mockups; answers recorded.

## Decisions in force

CS-Q47 A (skins and the staff earned at the interlude of the same name), CS-Q48 A (the swarm's mother ends as the Light Keeper), CS-Q49 A (Part A played locally from the branch), CS-Q50 A (one agent). CS-1..CS-20 (CS-20's green coat stays the hero's own look; the skins sit beside it); CS-19; CS-Q31..CS-Q41 at defaults; CS-Q42 G (six to choose, each new one at an ending), CS-Q43 A, CS-Q44 A, CS-Q45 A, CS-Q46 A. Open for Sam: CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3 (the bot's thin margin), R56.2, R58.3.

## What is next

CS-Q47 to CS-Q50 answered A by default (T62): the act-four kit (story-lab 686b55c, at `~/Documents/ChumMayCryStory/chum-may-cry-act4-kit.zip`) is built on branch `act4` by that page's steps A0 to A7 (stop A), then B1 to B7; never deployed until Sam says. Meanwhile Sam playtests T51 to T58 (T58: Controllers on the title and pause cards; pair yours) (T57: Moves on the pause card) (T56: the Air Suplex flight) (T55: the corner window of story numbers) (T54: high in the air, small bodies' blows miss) (`?playtest` unlocks everything; the story menu's map and picker; Main menu and B back on every menu). Then the pike and the knives (CS-Q44's order), each with its ending, model, drill and the bot winning every arena with it.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
