# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: f7033af (main: `cutscenes` and `drills` merged, T74 and T77; live bb6d490)

## Where the build is

Live at d754d8b (T74 cutscenes, T77 drills, 2026-12-03; live browser check passed); before it bb6d490 (T68 to T73: the beast suplex, throw lockouts, the Comet, Geyser and Waterspout and their drills, the fight score). T78, the raccoon (a skin held by a link: `SkinSpec.link`, `scale_pct`, `act("for")`, `World.hero_scale`; `crates/core/tests/raccoon.rs`), built on branch `splash` and merged for the second deploy.

## Decisions in force

CS-Q47 A to CS-Q60 A; CS-1..CS-20; CS-Q31..CS-Q46 as before. Swaps keep the enemies Sam's story words name (R66.3, `KEEP` in fight_score.py). Open for Sam: R78.3 (person, the raccoon's look), CS-Q61, R77.5, R71.3 (person), R64.12, R60.19, R60.14, CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

T74 (cutscenes) and T77 (drills) live at d754d8b. T78 (the raccoon, R78.1 to R78.5) on branch `splash`, worktree `hack-and-slash-splash`; Sam asked for a deploy after it ("go then deploy to live asap before and after raccoon").

Next: T75, T76 on branch `splash`: the core chooses the splash from the `?for=` word; a scene page drawn by the core and gl.js exposing `window.__hf = {duration, seek}`, recorded with the HyperFrames lab's `hf.sh` (`HYPERFRAMES_NO_TELEMETRY=1 DO_NOT_TRACK=1`) as a sharp ~6 s loop; Raycoon's splash: the raccoon crying, looking down, the hero ringed by about 13 enemy body shapes, Halvard, Tamsin, Dell and Pim watching from the edge (CS-Q53 to CS-Q57 A); the usual splash re-recorded sharp with Chum, the hero and the dogs (CS-Q58 A). The old splash: `~/Documents/website/tools/splash/chum-may-cry/` (`shoot_hero.py`), shipped as `web/art/splash.webp` and `splash-still.webp`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
