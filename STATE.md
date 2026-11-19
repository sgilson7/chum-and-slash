# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 4cb3442

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at c3e0e2e (T1-T15, T17-T20). Built since, not deployed: T21 at 4cb3442: a 240-tick relaunch timer per enemy (`Enemy.lift_wait`, `stun.relaunch`; holds in the air, runs down on the ground; the launcher hits without lifting while it runs; the toss up is refused and also starts it), a blue Relaunch bar in the target bar (`hud.target.lift`), and the air grab (`world/grab.rs`: stunned or airborne body within 1.6 m of height, cuts an air move from its cancel tick, hangs the hero 45 ticks). 178 tests, 113 breaks (all new ones caught). Journal Version 14: entries 2026-11-19-agreed and 2026-11-19-fixes-t21.

## In progress: T16, the stage (CS-Q28 answered A: all four parts in order, an entry with screenshots after each)

Done so far (uncommitted beyond this STATE commit): `Mesh::Tuft` (mesh 16, four blades, `push_blade` rewritten from CHUMWORLD `chumworld/crates/core/src/scatter.rs` `blade_lit` 776-800, MIT, credit in LICENSES.md still to add) with test `a_tuft_is_four_blades_facing_out_and_lit_from_above`; `tools/stage_shots.py <tag> [arenas]` writes journal `img/stage/<tag>/arenaN-{vista,fight}.png`; `before` set taken for arenas 1, 6, 9, 11.

Next, part 1 (floor and edge), in a new `crates/core/src/stage.rs` called from `scene::backdrop` (scene.rs 147-295): `Backdrop` gains `#[serde(default)] setting` ("hill" for arenas 1-4, 7, 8; "spit" for 5, 6, 9-11; spit arenas get a low drop and land only behind, away from the city). Tufts on a jittered grid (0.8 m cells, about 55%), colour mix(grass, blade, 45%) at 96%, shorter toward the rim (sink, not dither); a flower (Octa on a thin Cyl) in about one in eleven; a gravel path of flat slabs 2 cm above the floor (no coplanar faces) crossing perpendicular to the city, grass kept off it; kerb stones and rocks at the rim, props outside 20 m; hill: railings and lamp posts (glow style); spit: a low sea wall. Raise the backdrop budget test (scene.rs tests, now <400) to a measured number and record it in MEASUREMENTS.md. Note: `V3::scale` takes Q16 (scale(3) is 3/65536).
Part 2 (wind): STYLE_SWAY = 3; core advances wave phases each tick and sends one uniform (add to `numbers()` uniforms list, game.rs 1130, and `uniforms()` 725); scene.vert bends by local y (aPos.y) for that style; tufts and tree crowns use it. Port CHUMWORLD `wind.rs` 80-140 with credit.
Part 3 (water and froth, Ape Race ideas only, no code): foam collars of broken flecks at waterlines, rocks with pale skirts, drifting flecks from the core's clock, boats and a pier.
Part 4 (outer ring): stacked buildings with setbacks and roofs, window bands lit with dark skies, landmarks (needle, cranes, dome), sea wall and piers, a second tree band, terraced hills, far haze.
After each part: `.venv/bin/python tools/stage_shots.py partN`, a journal entry on the build page with before/after pictures, commit, republish. Then T22 (CS-Q26 B: keep best grades in browser storage; `Game::save` exists, game.rs ~770; lift D17 for that one line) and deploy after check.sh.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (grades between visits, T22), CS-Q27 B with "I have permission to use for non monetized usage" (T23: commit `web/music/theme.mp3` once Sam saves it, record the permission in LICENSES.md), CS-Q28 A. Person rows: R1.16, R5.1, R17.1 (MP3 to save).

## What is next

Part 1 of the stage, as above.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
