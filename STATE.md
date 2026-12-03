# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 4747481 (branch `cutscenes`, worktree `hack-and-slash-cutscenes`, off b519195; main live at bb6d490)

## Where the build is

Live at bb6d490 (T73, 2026-12-03; live browser check passed): T68 to T73. T68 to T71 (2026-12-03): A beast tossed up is air-suplexed by the Updraft string: the air grab takes a body flying from a toss up, and the string's grab reaches as high as its strikes (R68.1). Throw lockouts on the body thrown: light 300, slam 420, toss up 540 ticks (`grab.lockout`); a locked throw is refused and named on the HUD while held (R68.2). New strings: the Waterspout (`world/sling.rs`, R68.3, R68.4), the Comet and the Geyser, strings that start with an ability (`opens_with_ability`, `combo.opened`; R69.1, R69.2, R70.1). Five drills after Arena 30 and two Moves entries with videos (R71.1). Arena 8's fingerprint printed again for the lockout (R68.5). Merged from branch `side` (T72, T73): the story menu's act-four line keeps "Fight 4 of 9" whole; Arena 22's c2 meets the drifter as known (R66.6); `fight_score.py` scores act three within its route and muddle wave by wave (R72.1: act three 1.149, act four 0 muddled); shore 2 is a stalker and two drifters (R72.2, CS-Q51 A, test `two_drifters_hang_over_the_broken_pier`, fingerprint printed again). Earlier: acts one to four live (T65), drifters in Arenas 4, 11, 13, 18 (T66).

## Decisions in force

CS-Q47 A to CS-Q51 A; CS-1..CS-20; CS-Q31..CS-Q46 as before. Swaps keep the enemies Sam's story words name (R66.3, `KEEP` in fight_score.py). Open for Sam: R71.3 (person), R64.12, R60.19, R60.14, CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

T74, the cutscene kit (`~/Documents/ChumMayCryStory/story-lab/handoff/chum-may-cry-cutscenes/`; its README's rules win for this work: own branch, never deployed, lines and images word for word, no cutscene in a fight). Done at 4747481 (all core tests pass): the Arena 22 patch copied (story-lab 8d993f5, `story_files_match_the_kit_manifest` names it); kit binding `data/transitions/cutscenes.json` + MANIFEST, 306 stills in `web/art/cutscenes/`; core phase `crates/core/src/game/bridge.rs` (`Screen::Bridge`, "bridge" since `Screen::Cutscene` is the arena intro; `next_arena()` the one progression rule; keys `answer:`/`arrive:`/`edge:`; `bridges_on`; intro lines dropped after a cutscene from `data/transitions/intro.json`, 36 arenas drop line 0); save version 6 (`StorySave::cutscene`, `CutsceneSave`, DROPPED row, `tests/saves/v6-cutscene.json`); the kit's eight tests in `crates/core/tests/cutscenes.rs`, all pass; six old flow tests in story_run.rs run with `bridges_on = false`. After the interlude/opening and after the epilogue a cutscene now goes straight to the next arena, not the story menu.

Still to do, in order: break rows for the eight tests (and intro drop) in tests/breaks.json, proven; a test that data/transitions and the stills match the kit MANIFEST; page: `ui.bridge` drawn like `ui.ending` in web/app.js (shot + talk panel); browser check: interactions.py flows now meet cutscenes, plus one cutscene per act by keyboard and touch, text within limits on a phone; copy/glossary/tone pass over the kit lines, reported not fixed; SECOND-ORDER rows R74.1 (patch), R74.2 (menu skipped after interlude/epilogue), R74.3 (intro drop list, person), R74.4 (kit disagrees: arena11 arrival says two scouts, game has drifters since T66; shore_2 arrival says two young beasts, game has two drifters since T73), R74.5 (old tests with cutscenes off), R74.6 (kit rules win); chip CS-Q52 optional cards on? (default no); journal "ready for you" entry with one screenshot per act; HANDOFF, check.sh; stop for Sam. Never deploy this branch.

Earlier: T68 to T73 live (bb6d490). Sam reads R71.3. Open: R68.6, R68.7, R71.2, R64.9, R60.19.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
