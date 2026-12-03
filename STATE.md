# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 20c0e29 (branch `cutscenes`, worktree `hack-and-slash-cutscenes`, off b519195; main live at bb6d490)

## Where the build is

Live at bb6d490 (T73, 2026-12-03; live browser check passed): T68 to T73. T68 to T71 (2026-12-03): A beast tossed up is air-suplexed by the Updraft string: the air grab takes a body flying from a toss up, and the string's grab reaches as high as its strikes (R68.1). Throw lockouts on the body thrown: light 300, slam 420, toss up 540 ticks (`grab.lockout`); a locked throw is refused and named on the HUD while held (R68.2). New strings: the Waterspout (`world/sling.rs`, R68.3, R68.4), the Comet and the Geyser, strings that start with an ability (`opens_with_ability`, `combo.opened`; R69.1, R69.2, R70.1). Five drills after Arena 30 and two Moves entries with videos (R71.1). Arena 8's fingerprint printed again for the lockout (R68.5). Merged from branch `side` (T72, T73): the story menu's act-four line keeps "Fight 4 of 9" whole; Arena 22's c2 meets the drifter as known (R66.6); `fight_score.py` scores act three within its route and muddle wave by wave (R72.1: act three 1.149, act four 0 muddled); shore 2 is a stalker and two drifters (R72.2, CS-Q51 A, test `two_drifters_hang_over_the_broken_pier`, fingerprint printed again). Earlier: acts one to four live (T65), drifters in Arenas 4, 11, 13, 18 (T66).

## Decisions in force

CS-Q47 A to CS-Q51 A; CS-1..CS-20; CS-Q31..CS-Q46 as before. Swaps keep the enemies Sam's story words name (R66.3, `KEEP` in fight_score.py). Open for Sam: R71.3 (person), R64.12, R60.19, R60.14, CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

T74, the cutscene kit, is done on branch `cutscenes` and stopped for Sam to play (journal page Cutscenes, 2026-12-03-t74-ready; artifact Version 59). In it: the Arena 22 patch (story-lab 8d993f5); `data/transitions/` and 306 stills, matched to the kit's manifest (`cutscene_files_match_the_kit_manifest`); `crates/core/src/game/bridge.rs` (`Screen::Bridge`, keys `answer:`/`arrive:`/`edge:`, `next_arena()`, `bridges_on`, intro lines dropped per `data/transitions/intro.json`); save version 6; ten tests in `crates/core/tests/cutscenes.rs` (Enter now reads a cutscene on, R74.8), all breaks proven; the page draws `ui.bridge` like `ui.ending` (`web/app.js`); the browser check meets one cutscene per act by keyboard, pad and touch (`cutscenes_by_touch`, also run alone on the iPhone profile). Rows R74.1 to R74.10. Waiting on Sam: R74.3 (person), CS-Q52 (optional cards, default off), whether it merges. Never deploy or push this branch unless Sam says.

T75, T76 (Raycoon's splash by a link, and the usual splash remade sharp, both recorded with Sam's HyperFrames lab, `~/Documents/HyperFramesLab/hyperframes-lab`): intake on journal page Raycoon, CS-Q53 to CS-Q58 open. Nothing built. When Sam answers: record with `decisions.py --answers`, an agreed entry, then work on a new branch `splash` off main (not off `cutscenes`). The current splash came from Sam's website's `tools/splash/chum-may-cry/` (LICENSES.md); story people Halvard, Tamsin, Dell, Pim have no 3D models yet.

T77 next (Sam: "the tutorials for all the new stuffs tarting from meteor are kind of broken"): the eight drills drill_meteor to drill_lockout, on a new branch off main (worktree off bb6d490). Play each with real key presses through `Game::step`, find what breaks, fix with a test that plays it by its inputs (break proven), browser check, journal entry; deploy only when Sam says.

Earlier: T68 to T73 live (bb6d490). Sam reads R71.3. Open: R68.6, R68.7, R71.2, R64.9, R60.19.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
