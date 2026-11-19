# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 9a610f5

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at bad06b1 (T1-T14). Committed, not deployed: T15, Chapter 3 "the lakeshore" (Arenas 9-11) with the variants `heavy_brute` (guard 8) and `scout` (guard 3); the scripted player locks a caster first and plays Pick and Axe on a guard (R15.1). 160 tests, 80/80 breaks caught, quick check passes in three engines. Journal https://claude.ai/artifact/HFNKrsPgkiULwcmrmEADUx: entries 2026-11-19-fixes-t15 and 2026-11-19-stage-plan (CS-Q27, CS-Q28 on a `<!--DECIDE page=stage-->` marker); republish after each entry, with files for img/build/*.png.

## In progress (TRIAGE.md T16-T19)

- T16 stage plan: written, waiting on CS-Q28 (default A: build all four parts). Research digest: CHUMWORLD grass in `/Users/samgilson/Documents/CHUMWORLD/chumworld/crates/core/src/scatter.rs` (tufts 410-447, blades 776+, band 157-173, sink 237-272), `wind.rs` 80-140, `data/land.json` 212-275; Ape Race (ideas only) `ruinsscape.rs` 228-261 (rock skirt), `foam()` 1409-1480, `baymodels.rs` 3125-3160 (foam ring). Our backdrop: `scene.rs` 138-295, budget test 318-327.
- T17 music: page side done (`#music` in `web/index.html`, `drawMusic` in `web/app.js`, CSS at the foot of `style.css`; `data/music.json` src/ship; `build.sh` blanks src without the file; `publish.sh` strips the track unless ship). TODO core: `Game` fields music_on (default true) and music_volume (0..max, max 100 in data), acts "music" (toggle) and "volume" (value), `ui.music = {shown (title, menu, paused), label, on, on_label, off_label, volume, max, volume_label, missing}` from text keys music.*; a test and a break row. Person: R17.1 / CS-Q27.
- T18 combo finishers: page banner done (`#combo`, `drawCombo` reads `ui.hud.combo = {name, serial}`). TODO core: `NamedCombo.finisher` becomes the last two presses' moves: first = l,h,l,[spin_slash],[crescent]; first_launch = ...,[crescent],[skybreaker launcher]; pick_and_axe = l,l,[hook],[cleave]. Lookup in `world.rs` `start` (~line 928): next == presses → last, next == presses[..len-1] → second-to-last. New clips in `tools/clips.py` hero() (after cleave ~268) and moves in combat.json; on the "combo" event (~line 1007) a hero glow (ticks from data) drawn with the glow style in scene.rs, and the banner serial in hud.
- T19 grab and throw: Q is B_MOD (16); pad button 6 (LT/L2) unmapped in `data/pads.json`. Plan: new B_GRAB bit on pad 6; a Q tap (released within a few ticks with no attack while down) also grabs. Grab a stunned enemy in reach: hero.held = Some(id), the enemy pinned before the hero with stun refreshed. Throws: light where the stick points, heavy a slam, launcher up. Thrown enemy is Airborne with a thrown marker; `enemy_step` Airborne branch (~1320) lands it: landing damage; a pass after enemy steps checks it against other enemies: both take damage, the struck one strain. Glyphs, strings, tests, breaks.

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. Person rows: R1.16 (strings at the foot of SECOND-ORDER.md), R5.1, R14.2/CS-Q26, R17.1/CS-Q27. Sam: guard size and brute timing fine; running (lock-on sprint strafes 8 ways) is enough defence.

## What is next

T18, then T19, then the T17 core; full check, deploy, live check, journal entries and republish. Then T16 when CS-Q28 is answered.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
