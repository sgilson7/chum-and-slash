# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: (see git log)

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at 71f673a: T1-T15, T17-T21 (relaunch timer, air grab), T24 (title splash), T16 part 1 (grass, path, rim, hill/spit). check.sh and the live check passed in three engines; 177 tests, 116 breaks. Journal Version 16 adds 2026-11-19-live-stage-part1.

## In progress: T16, the stage (CS-Q28 A: four parts, an entry with pictures after each)

Parts 1 (live), 2 and 3 done in `crates/core/src/stage.rs` with numbers in `data/stage.json`: `floor`, `wind` (uniforms uWave0-3, uPhase, uSway, uBend; STYLE_SWAY 3, STYLE_SWAY_CROWN 4 in `scene.vert`), `shore`, `water(b, detail)`, `drift` (per frame from `Game::render`). On a software renderer (`low_detail`) the grass, collar and drifting foam are left out. Budgets (scene.rs tests): under 750 shapes without grass, under 2300 with; MEASUREMENTS.md has frame times. Findings R16.4 (foam hidden by the floor edge, draw order, depth) and R16.5 (a float test committed; `half` reserved in GLSL).
Next, part 4 (outer ring) in `scene.rs` ring 2 (the skyline loop) and ring 3: stacked buildings with setbacks and roofs (wedge, spire, dome), window bands lit with dark skies (a glow-style band, brighter as the sky darkens), landmarks (needle tower, cranes, dome), a city sea wall and piers, a second tree band on hills, terraced far hills, far haze. Keep the software path near today's count. Then its entry (`tools/stage_shots.py part4`), T22, check.sh, deploy.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (grades between visits, T22), CS-Q27 B with "I have permission to use for non monetized usage" (T23: commit `web/music/theme.mp3` once Sam saves it, record the permission in LICENSES.md), CS-Q28 A. Person rows: R1.16, R5.1, R17.1 (MP3 to save), R24.1 (which name).

## What is next

Part 2 (wind), then 3, 4, T22, check.sh, deploy.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
