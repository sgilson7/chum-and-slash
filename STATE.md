# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: PENDING (main: `cutscenes` and `drills` merged, T74 and T77; live bb6d490)

## Where the build is

Live at bb6d490 (T73, 2026-12-03; live browser check passed): T68 to T73. T68 to T71 (2026-12-03): A beast tossed up is air-suplexed by the Updraft string: the air grab takes a body flying from a toss up, and the string's grab reaches as high as its strikes (R68.1). Throw lockouts on the body thrown: light 300, slam 420, toss up 540 ticks (`grab.lockout`); a locked throw is refused and named on the HUD while held (R68.2). New strings: the Waterspout (`world/sling.rs`, R68.3, R68.4), the Comet and the Geyser, strings that start with an ability (`opens_with_ability`, `combo.opened`; R69.1, R69.2, R70.1). Five drills after Arena 30 and two Moves entries with videos (R71.1). Arena 8's fingerprint printed again for the lockout (R68.5). Merged from branch `side` (T72, T73): the story menu's act-four line keeps "Fight 4 of 9" whole; Arena 22's c2 meets the drifter as known (R66.6); `fight_score.py` scores act three within its route and muddle wave by wave (R72.1: act three 1.149, act four 0 muddled); shore 2 is a stalker and two drifters (R72.2, CS-Q51 A, test `two_drifters_hang_over_the_broken_pier`, fingerprint printed again). Earlier: acts one to four live (T65), drifters in Arenas 4, 11, 13, 18 (T66).

## Decisions in force

CS-Q47 A to CS-Q51 A; CS-1..CS-20; CS-Q31..CS-Q46 as before. Swaps keep the enemies Sam's story words name (R66.3, `KEEP` in fight_score.py). Open for Sam: R71.3 (person), R64.12, R60.19, R60.14, CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

T74, the cutscene kit, merged into main 2026-12-03 for deploy (Sam: "go then deploy to live asap before and after raccoon"); R74.3 and CS-Q52 stay on their defaults (journal page Cutscenes, 2026-12-03-t74-ready; artifact Version 59). In it: the Arena 22 patch (story-lab 8d993f5); `data/transitions/` and 306 stills, matched to the kit's manifest (`cutscene_files_match_the_kit_manifest`); `crates/core/src/game/bridge.rs` (`Screen::Bridge`, keys `answer:`/`arrive:`/`edge:`, `next_arena()`, `bridges_on`, intro lines dropped per `data/transitions/intro.json`); save version 6; ten tests in `crates/core/tests/cutscenes.rs` (Enter now reads a cutscene on, R74.8), all breaks proven; the page draws `ui.bridge` like `ui.ending` (`web/app.js`); the browser check meets one cutscene per act by keyboard, pad and touch (`cutscenes_by_touch`, also run alone on the iPhone profile). Rows R74.1 to R74.10. Waiting on Sam: R74.3 (person), CS-Q52 (optional cards, default off), whether it merges. Never deploy or push this branch unless Sam says.

T77 (drills) merged into main 2026-12-03 with T74, for deploy: `crates/core/tests/drills.rs` plays the eight drills by the keys each prompt names (keyboard and pad, three styles); the Meteor Kick and Waterspout prompts name their buttons (`data/glyphs.json`); a grab prompt grabs by its press (`tutorial.rs`). Three breaks proven. Browser check passed alone (it plays the Waterspout drill). check.sh step 8 fails only because the shared journal cites `cutscenes` rows (R77.7, person). Open: CS-Q61 (lock-on off, default A leave), R77.5 (drill texts, Sam's words). Journal page Drills.

T75, T76 (Raycoon's splash, the usual splash remade sharp) agreed on the defaults CS-Q53 to CS-Q58 A; T78 (a hidden raccoon hero, CS-Q59 A only in `?for=raycoon`, CS-Q60 A a third taller, fights the same) recorded on `cutscenes`' TRIAGE. Next: build T75, T76, T78 on a new branch `splash` off main. Plan: a hero skin `raccoon` in `tools/skins.py` (hero's joints); Halvard, Tamsin, Dell, Pim from primitives; a scene page drawn by the game's core and gl.js exposing `window.__hf = {duration, seek}` so HyperFrames (lab `~/Documents/HyperFramesLab/hyperframes-lab`, kit `proposal/kits/hyperframes/`, `tools/hyperframes/hf.sh`) seeks it frame by frame; the first splash's framing from `~/Documents/website/tools/splash/chum-may-cry/` (Chumbles from Long Time Comin's `tools/chumbles/`). Never deploy without Sam.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
