# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 2a45dfe

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at 71f673a: T1-T15, T17-T21 (relaunch timer, air grab), T24 (title splash), T16 part 1 (grass, path, rim, hill/spit). check.sh and the live check passed in three engines; 177 tests, 116 breaks. Journal Version 16 adds 2026-11-19-live-stage-part1.

## In progress: T16, the stage (CS-Q28 A: four parts in order, an entry with pictures after each)

Part 1 done: `crates/core/src/stage.rs` (`floor`, `path`, `rim`, `railings`, `lamps`, `sea_wall`, `land`), numbers in `data/stage.json`, `Mesh::Tuft`; `setting` hill/spit per arena in `data/arenas.json` (spit drop 3 m); grass left out when the page reports a software renderer (`act("software")`, `?detail=full` keeps it); tree-frame bug fixed (R16.3). Tools: `tools/stage_shots.py <tag> [arenas]` (journal `img/stage/<tag>/`), `tools/frame_time.py N`. Pictures `before` and `part1` taken; journal entry 2026-11-19-stage-part1 published (Version 15, journal 320472d). Next:
Part 2 (wind): STYLE_SWAY = 3; core advances wave phases each tick and sends one uniform (add to `numbers()` uniforms list in game.rs and `uniforms()`); scene.vert bends by local y (aPos.y) for that style; tufts and tree crowns use it. Port CHUMWORLD `chumworld/crates/core/src/wind.rs` 80-140 with credit.
Part 3 (water and froth, Ape Race ideas only): foam collars of broken flecks at waterlines (the spit's wall, the far shore), rocks with pale skirts, drifting flecks from the core's clock, boats and a pier.
Part 4 (outer ring): stacked buildings with setbacks and roofs, window bands lit with dark skies, landmarks (needle, cranes, dome), sea wall and piers, a second tree band, terraced hills, far haze.
T24 done: splash on the title (`web/art/splash*.webp`, LICENSES.md row); R24.1 asks Sam which name.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (grades between visits, T22), CS-Q27 B with "I have permission to use for non monetized usage" (T23: commit `web/music/theme.mp3` once Sam saves it, record the permission in LICENSES.md), CS-Q28 A. Person rows: R1.16, R5.1, R17.1 (MP3 to save), R24.1 (which name).

## What is next

Part 2 (wind), then 3, 4, T22, check.sh, deploy.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
