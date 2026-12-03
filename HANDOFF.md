# Handoff

Stage 9, written by the agent. `C5 Consolidate in your own words`. A fresh session starts from this file, not from memory.

Commit: 101a72f

## What this is

Chum and Slash: a third-person sci-fi hack and slash for the browser, after Devil May Cry 5 and Dragon's Dogma 2, with characters built from primitives. The MVP: the prologue's three arenas (tutorials, checkpoints, skippable cutscenes) and a sandbox. Live at https://sgilson7.github.io/chum-and-slash/ from the public repository sgilson7/chum-and-slash. Keyboard and mouse, or a standard-mapped PS5 or Xbox pad with rumble.

## Rules that hold it up

CS-1 to CS-20 (CLAUDE.md, "Rules agreed"). Sam's combat rules each have a core test in `crates/core/tests/combat.rs`; CS-2 `every_landed_hit_is_told_four_ways`; CS-11 `no_joint_jumps_between_ticks` and `no_joint_jumps_through_a_change_of_clip`; CS-12 `prompt_resumes_only_on_its_input_and_performs_it`; CS-13 `checkpoint_before_each_fight`, `every_cutscene_skips`; M7.3 `bot_clears_each_arena`. 158 breaks in `tests/breaks.json` each turn a test red.

## Shape of the code

| Where | What |
| --- | --- |
| `crates/core/src/world.rs` | the fight: combo machine, stamina, stun, launch, air, hits, hit-stop, shake, flinch, sounds and rumbles as events |
| `clip.rs`, `model.rs` | keyed clips and the two-level rig (data from `tools/clips.py`, `tools/models.py`) |
| `pilot.rs` | Vagrancy's trees and the pack's tokens (`data/pilots.json`) |
| `tutorial.rs`, `game.rs` | prompts; screens, arenas, checkpoints, input mapping, camera, view model |
| `scene.rs`, `render.rs`, `mesh.rs` | the draw list and the vista rings (after POTS and Long Time Comin') |
| `web/` | app.js (input, loop, UI), gl.js (POTS's WebGL), audio.js |
| `crates/core/examples/harness.rs` | the text harness; `tutorial_trace.rs` for the journal |

## Commands

`cargo test` (see count-tests.sh); `./scripts/build.sh`; `PATH=$PWD/.venv/bin:$PATH ./scripts/check.sh` (passes, three engines); `python3 scripts/break_tests.py` (116 of 116 caught); `cargo run -q --example harness -- data/scenarios/first_combo.txt [--json out.json]`; `.venv/bin/python tools/shots.py`; `python3 tools/journal_anim.py`; `./scripts/publish.sh` then `BUILDER_ORIGIN=https://sgilson7.github.io/chum-and-slash .venv/bin/python tests/browser/check.py`.

## What will bite within the hour

`cargo fmt` rewraps long lines, so scripted edits must match the formatted text. Q16 products must go through `fx::mul` (three overflows came from `int(n) * scale`). The harness prints the top three joints only: a feel change it cannot print is a change playtesters cannot see (R3.1). publish.sh needs the repository's local git identity, now set.

## The journal

`../hack-and-slash-journal/index.html`, private at https://claude.ai/artifact/HFNKrsPgkiULwcmrmEADUx. 37 entries; newest 2026-11-19-live-t15-t20, 2026-11-19-fixes-t17-t20 and 2026-11-19-stage-plan (CS-Q28). Pages: How I read this, The brief, Research (7 reviews), Plan (2), The build (21), Feel rounds (5), Moving parts (6 animations from the harness), Live now.

## Open for the person

Every `SECOND-ORDER.md` row with status *person*, by number, with what the person has to decide or supply. `scripts/notebook_check.py` fails while one is missing.

- CS-Q42 to CS-Q46 answered (T51): the hero and five skins, each skin earned at an ending; the staff earned at A shared shore and built first; rename and licensed music only for a paid release. R51.3: the scripted player's margin is thin in the late fights, which matters for the next weapons (pike, knives).
- R31.1: the keyboard parry is F (and O); LT / L2 moved from the grab to the parry, the grab staying on L1 / LB / Q tapped. Say if you want another key, or LT to grab when a stunned body is in reach.
- R31.7: a leap from under a metre carries the enemy through the hero and its bite misses; say whether leaps should stop at the hero (every fight gets harder).
- R60.19: read the arena names, chapter names and intro lines I wrote for Arenas 22 to 30, World 9 and the new HUD and menu strings (listed at the foot of `SECOND-ORDER.md`, under the act-four rows); Astra rewrites the arena words later (ST-Q74 A). Also R60.14: the counts I tuned down from the kit's drafts, and R60.9 and R60.11, two rules without a test of their own.
- R64.12: read the strings I wrote for act four's story (the five ending names, the interlude's heading, the story menu's act-four line, Where you stand's allies and truth), at the foot of `SECOND-ORDER.md`.
- R71.3: read the names Comet, Geyser and Waterspout and the drill, Moves and HUD lines I wrote for T68 to T71, at the foot of `SECOND-ORDER.md`.
- R1.16: read and rewrite the story text, arena names and prompts in `data/text.json` (listed at the foot of `SECOND-ORDER.md`).
- R41.3: three scenes do not match their arena (arena1 gutter, arena17 pups, arena11 caster): for story-lab.

## Story kit

From story-lab's kit at commit 7b4cb75 (`data/story/MANIFEST.json`), with Sam's T42 (all defaults, CS-Q31 to CS-Q36 A; the run open to Arena 21; deployed) and T43.

| Step | Done | Tests |
| --- | --- | --- |
| 1 harness | not restored; the on/off proof is a core test (R41.5) | `world_is_identical_with_story_on_and_off` |
| 2 data | `data/story/` read with `include_str!`; `data/story_actions.json` | `story_loads_from_data_and_names_no_model`, `story_files_match_the_kit_manifest`, `sha256_matches_the_standard_examples`, `story_asks_only_for_actions_the_game_has` |
| 3 port | `crates/core/src/story/` (cond, check, play) | `story_replays_every_story_lab_playthrough` (1,000 runs, all 6 endings), cond's three tests |
| 4 fight log | from the world's events: brutal (finished, overkill), spared, bitten | `brutal_counts_only_optional_acts` |
| 5 spare | the last enemy kneels (`dog_spent` and the rest, new clips); 6 m for 120 ticks spares it and it limps off; a hit finishes it | `walking_away_from_a_kneeling_enemy_spares_it`, `only_the_last_enemy_kneels`, `striking_a_kneeling_enemy_finishes_it_and_counts_brutal`, `the_light_keeper_cannot_be_spared` |
| 6 losing | Go on in the story; Try again for the Light Keeper; the fights menu untouched | `a_lost_story_mission_goes_on`, `only_the_light_keeper_retries_in_the_story`, `replays_never_change_the_story` |
| 7 talk screen | names from the canon, a colour and (T43) a portrait per speaker; keys 1 to 4, arrows or d-pad, mouse; skip held reaches the answers; the ending; the story menu; title Story / Fights / Training | `a_story_scene_plays_its_lines_then_its_answers`, `the_pad_and_skip_reach_the_answers`; browser check |
| 8 saves | Builder's saves kit, version 1 | `a_reload_mid_scene_plays_the_scene_again`, the kit's save and old-save tests |
| 9 words | Light Keeper; the cast in GLOSSARY.md; the story through copy.rs | `no_text_uses_a_phrase_the_tone_file_rules_out`: 14 lines use "!", allowed in the story by Sam (CS-Q37, R41.2) |

- Spare: `data/combat.json` `spare`: 6000 mm, 120 ticks, limp 1.4 m/s.
- Tests the spare changed: `bot_clears_each_arena` (R41.5).
- Lines that fail a game test, by scene: arena2.won.wait, arena2.lost.dell, arena3.spared, arena6.won.pim, arena6.won.route, arena7.won.dell, arena7.lost.dell, arena8.won.stragglers, arena8.won.convoy, arena8.lost.stragglers, arena12.convoy_pim, arena12.convoy, arena15.lost.tamsin_lost and the ending leave_together: each uses "!".
- Lines that read wrongly on screen: R41.3.
- Strings written: the foot of `SECOND-ORDER.md`, from `title.story` on.
- Not done: the harness, the frame-time run on and off, one scripted run per ending (stop 2's proofs).
- T44-T47 (R44.1-R47.2): act three's openings after each ending; the story's state in the story menu; the burrower (a sand fish on its own body) and the mudfish; four burrower fights; the Meteor and Air Suplex air strings and their drills (and the Undertow's); cutscenes from twelve TikZ shots. Tests in `crates/core/tests/combat.rs` (`a_burrower_*`, `the_meteor_*`, `the_updraft_*`) and `story_run.rs` (`the_story_menu_shows_*`, `the_ending_goes_on_*`, `an_ending_plays_over_*`, `a_route_has_its_own_map`).
- Act three (T42, R42.3-R42.5): after the ending, a route of three new fights for that ending (`data/act3.json`, arenas in worlds 3 to 8), eight new variants, an epilogue; save version 2 (`act3_next`). Tests `act_three_differs_by_ending`, `act_three_follows_the_ending`, `the_epilogue_follows_the_last_fight`, `a_route_opens_only_after_its_ending`; the bot clears every new fight. Not yet: scenes with answers in act three.
- Tokens: | 2026-12-01 23:33 | 4a864793 | 615 | 136k (call 31) | 321k | 154k | 6 | 92.8M | 4% |

## Mistakes so far

T46's first hero mockup built its coat from the "facet" mesh, which in the game is a faceted ball, not a box; it read thin (T49). Use "cube" and "taper" for boxy parts.

Feel: round 2 measured nothing because the harness printed no poses (R3.1). Core: a buffer that aged before it was tried (R3.2); tokens acted on after the pack moved them (R2.7); Q16 overflows in tests and tutorial (fixed with `fx::mul`). Tests: breaks that a second guard masked (R1.14, R2.6).

## What passed

2026-12-03, T68 to T71: 331 tests pass (2 ignored); 27 new planted breaks caught and 10 older rows repaired (R68.7). check.sh passed steps 1 to 7 and failed step 8 only because the journal cites T72, T73, R72.1 and R72.2, which the coordinator's journal holds (its commits c75d3d3, 9667f15) and main's TRIAGE.md and SECOND-ORDER.md do not yet (`notes/runs/20261203-124905-check.sh-.log`); step 9, the browser check, run on its own, passed in chromium, firefox and webkit, opening the Waterspout's Moves entry and drill (`notes/runs/20261203-125040-python-.log`).

2026-12-03, T64 Part B (act four's story, branch `act4`): 318 tests pass (2 ignored); 16 new planted breaks caught; check.sh passed in three engines with the act-four scene played by key and by pad (`notes/runs/20261203-002356-check.sh-.log`); no InvalidStateError this run.

2026-12-02, T60 Part A (act four's combat, branch `act4`): 310 tests pass (2 ignored: the fingerprint printer and the bot's report); 31 new planted breaks caught (one missed and replaced, R60.20) and six older rows repaired (R60.18); check.sh passed in three engines with the act-four browser step.

2026-11-20, T35 (the keeper holds its ground): all tests pass; two new breaks caught; check.sh passed.

2026-11-19, T33 and T34 (worlds, the keeper): all tests pass; the new breaks caught; check.sh passed; the live browser check passed in chromium, firefox and webkit at 145d156 on its first run, and the live wasm matches the build.

2026-11-19, T32 (Arenas 14-20, five variants): all tests pass; the new breaks caught; check.sh passed; the live browser check passed in chromium, firefox and webkit at f9109a1 on its second run (the first hit R24.2's console error), and the live wasm matches the build.

2026-11-19, T31 (the beast, the parry): all tests pass; 14 new breaks and 14 repaired stale ones caught (158 rows); the 29 drills pass in the browser with the playtest script; check.sh passed; the live browser check passed in chromium, firefox and webkit at b7a5260 on its first run, and the live wasm matches the build.

2026-11-19, T30 (the warden, the kick): all tests pass; six new breaks caught; the 27 drills pass in the browser with the playtest script; check.sh passed; the live browser check passed in chromium, firefox and webkit at a6d3755 on its second run (the first hit R24.2's console error).

## After the first deploy

- T40: three dive kick drills, T30-T32 (R40.1).

- T38, T39: the strings read Alien Slayer and Pick and Axe, and a launcher never caps its string (R38.1); the dive kick, LB / L1 / Q + jump in the air, at the locked target, an air kick after it giving back the Updraft (R39.1).

- T36, T37: the keeper's finisher (beaten, it kneels; the grab beside it plays a 9 s scene with its own shots, the cut in two, skip ends it; R36.1-R36.4); a second music track, played after the theme (R37.1).

- T35: the keeper's chain stops 1.15 m from the hero and holds its ground through the parries; it walks back in only when a landed strike knocked the hero away (R35.1).

- T33, T34: two worlds on the story menu (World 1 to the warden; World 2 from the brood pit), and the keeper, the boss of World 2 in Arena 21: parry its five-strike chain to break it, and strike with a button its stance does not reflect (R33.1-R33.3).

- T32: Chapter 5, The docks, Arenas 14-20; five variants made from old kinds (R32.1-R32.3).

- T31: the beast (Arena 13, The brood pit: a beast and two dogs), on its own four-armed skeleton with nine clips; its leap slashes twice; it catches any ground launcher (the hero reels) and only a grab's toss up lifts it. LT / L2 / F parries: a blow or bolt turned aside, 3 strain on the attacker's guard (a guardless body stunned), a riposte. Drills T28 Parry, T29 Throw the beast (R31.1-R31.5).

- T30: the warden (Arena 12, The hive, one on one); the kick and air kick on the ability + launcher, with jumps given back; drills T24-T27 (R30.1-R30.4).

- T29: every menu by pad alone (`menu_step` in game.rs; R29.1); sound still needs one click or key (R29.2).

- T28: the training branch, 23 drills from Arena 3 (`drill: true` in `data/arenas.json`; `Tutorial::drill` and its triggers in `tutorial.rs`; partners `dummy`, `sparring_dog`, `dummy_brute`); the scripted player clears them by the prompts alone (R28.1-R28.5).

- T25: hit stun by weight (light, heavy, down) with three new hero clips, no stun-lock (grace), super armor on the heavy moves with a blue flash, the Dash Strike 8 m (R25.1-R25.3).

- T21: a relaunch timer (240 ticks on the ground after a launch; blue bar in the target bar) and the air grab (R21.1, R21.2).
- T16 part 1 (live at 71f673a): grass, flowers, path, rim, railings and lamps or a sea wall (`stage.rs`, `data/stage.json`; R16.1-R16.3); no grass on a software renderer.
- T16 parts 2, 3 and 4: wind bending tufts and crowns (`stage::wind`, `scene.vert`); foam collar, shore rocks, drifting foam, a pier and boats (`stage::water`, `drift`; R16.4); the spit's lake 1 m down; part 4: stepped buildings, roofs, window bands lit at dusk, a needle, cranes, a dome, the city's sea wall and piers, trees down the hill, terraced hills, a haze (`stage::building`, `outer`).
- T24: the website's CHUM MAY CRY splash behind the title (R24.1: the game is CHUM MAY CRY, T26).

- T15: Chapter 3, the lakeshore: Arenas 9-11 with the heavy brute and the scout (R15.1).
- T17: music on or off and its volume, on the title, menu and pause card; the track waits on R17.1 / CS-Q27.
- T18: each named string ends in two moves of its own (Spin Slash and Crescent; Crescent and Skybreaker; Hook and Cleave), the hero glows and the string's name shows at the top (R18.1).
- T19: grab and throw: LT / L2, or Q tapped alone, grabs a stunned body; light throws where the stick points, heavy slams, the launcher tosses up; landing and impact damage, impact strain on guards (`crates/core/src/world/grab.rs`, R19.1, R19.2).
- T20: the d-pad switches targets, right and down clockwise, left and up back (R20.1).
- T10-T14: the brute and the stalker on their own skeletons, with guards a string breaks (R10.1-R10.3); a bar for the locked target; Dash Strike, Updraft, Pick and Axe (R13.1); Arenas 7 and 8 (R11.1); a story menu after Choomstar's (R14.1). Person: CS-Q26 on keeping grades between visits (R14.2).
- T1: the camera sits up and to the hero's side (6 m back, 1.2 m aside, 1.5 m up, `data/look.json`), and the mouse or right stick steers it; lock-on turns it toward the target only after 90 quiet ticks.
- T6: air combos (an air hit opens the next air move; the hero hangs while the chain holds; the air launcher slams) and a per-fight style grade (R6.1, R6.2).
- T9: a live style meter on the right that fills as style is earned and drains when it stops (R9.1); the end-of-fight grade stays.
- T7: Arena 5, the caster (R7.1, R7.2): bolts with a glowing wind-up, flees within 7 m, every hit staggers it. T8: Arena 6, a caster and two large dogs; the pack holds two tokens there (R8.1 for the scripted player).
- T5: Tab cycles the lock-on target clockwise; middle click and I toggle lock-on; `tab_cycles_the_lock_clockwise`. Pads unchanged (R1 and R3 toggle).
- T4: Arena 4, four dogs and a fighting large dog at once (`large_dog`, R5.1). Person: whether the sandbox's "Spawn a large dog" should spawn the fighting kind (R5.1).
- T3: the sandbox's spawn tools were out of reach of the locked mouse. Escape now opens a pause card that carries them; `sandbox_pause_card_spawns`.
- T2: mashing light could not reach the cap's recovery (a capped move was cancellable). A capped move now plays out; `mashing_light_still_reaches_the_cap`.

## Act-four kit

The kit is story-lab's act-four kit at commit 686b55c (`MANIFEST.json`), built on branch `act4` in the worktree `hack-and-slash-act4`, never pushed or deployed. Part A (combat) and Part B (the story, T64) are done. Sam plays both locally (CS-Q49 A); nothing merges or deploys until Sam says.

How to play it locally, from the worktree: `cd ~/Documents/HackAndSlash/hack-and-slash-act4 && ./scripts/build.sh && python3 scripts/serve.py 8000`, then open http://127.0.0.1:8000/?playtest . The playtest button under Your hero on the fights menu opens every fight; World 9 is act four. In a playtest the pause card of a fight in waves has "Playtest: clear this wave" to reach Arena 30's later phases quickly. Without `?playtest`, Arena 22 opens once Arena 21 is won.

| Step | Done | Tests |
| --- | --- | --- |
| A1 waves | `spawn` is the first wave, `waves` the later ones (`game::ArenaSpec`); the next arrives `waves.gap` (60) ticks after the last body falls or is spared, round the hero (`world/waves.rs`); a retry restores the checkpoint, so wave 1; the fight is won only when no wave waits | `wave_two_arrives_only_after_wave_one_is_gone`, `a_retry_starts_from_the_first_wave`, `an_arena_without_waves_plays_as_before` (79 fights' fingerprints from 6d18941, R60.2) |
| A2 the kneel per wave | the existing rule gives it (R60.5); spares count merciful, finishes brutal | `the_last_enemy_of_each_wave_kneels`, `sparing_a_waves_last_enemy_calls_the_next_wave`; `only_the_last_enemy_kneels` still passes |
| A3 the drifter | new model and clips (`tools/models.py` `drifter()`, `tools/clips.py` `drifter()`: idle and strafe hover, lunge the swoop and bite, tumble the drop); flight in the core (`FlySpec`, R60.6-7); lock-on and camera take it as any body; T54's reach 1 m over it; the bot jumps to it | `a_drifter_hovers_out_of_ground_reach`, `an_air_hit_drops_a_drifter_stunned`; the bot clears every drifter fight |
| A4 the hush | new model and clips; field drawn by `scene.rs` from what the core lists, its colour, tint and ring in `combat.json` (`hush.rgb`, `tint_pct`, `ring_mm`); slows sprint and Dash Strike, halves stagger, flees, broken by a throw or a dive (R60.8-9) | `the_hush_field_slows_the_dash_and_halves_stagger`, `a_thrown_body_breaks_the_hush_field`, `the_hush_never_strikes` |
| A5 Arenas 22 to 30 | World 9, chapters `act4_wall` (22-24), `act4_streets` (25-27), `act4_centre` (28-30), appended after `drill_staff` (indices 79-87); own skies, backdrops and map stops; `number` shows 22-30 | `bot_clears_each_arena`, `bot_clears_each_arena_with_the_staff` |
| A6 the swarm's mother | three kinds on one model on the beast's skeleton (`swarm_mother` chain, `swarm_mother_dig` burrows, `swarm_mother_rear` air-only guard), a wave between each; she goes under between phases and kneels for the Light Keeper's finisher at the end (CS-Q48 A, R60.10-12) | `the_mother_moves_through_three_phases_in_order`, `a_wave_comes_between_the_mothers_phases`, `the_reared_mother_breaks_only_to_air_hits`, `the_mother_kneels_and_cannot_be_spared`; the bot beats it with the tool and the staff |
| A7 the fights menu | World 9's fights open in turn from Arena 21; the HUD shows "Wave n of m" | `the_fights_menu_lists_act_four_once_reached`, `the_hud_counts_the_waves`; the browser check opens Arena 22 from the fights menu, clears wave 1 and sees wave 2 arrive |

Numbers tuned (R60.14): one attacker at a time in act four; Arena 24 wave 2 two tide casters (no reef whelps), wave 3 a lamp warden and 1 drifter; Arena 27 wave 1 one burrower and 3 ash pups, wave 2 a hush, 1 mudfish, 2 drifters; Arena 28 wave 1 three ember dogs and 2 drifters, wave 2 a hush and a hollow stalker, wave 3 a bulwark brute and a drifter, wave 4 a hush and 3 ash pups; Arena 29 split into three waves (the old beast and a hush; the lamp warden; the brood mother). Arenas 22, 23, 25, 26 and 30 as drafted. Drifter: health 140, bite 9 (kit), hover 3000 mm, swoop to 700 mm up, grounded 150 ticks. Hush: field 5000 mm, broken 360 ticks (kit), health 80, flee 3 m/s, slow 50%, stagger 50%. Mother: 500 / 400 / 450 health, guard 14 / 8 / 5, scale 180%, reared bite 10. Strings written: the act-four rows at the foot of `SECOND-ORDER.md` (world.9, three chapter names, nine arena titles and 27 intro lines, five enemy names, the wave counter, Clear this wave, two sandbox spawns). No story line was put in or failed a test: Part B is not started. The journal's "ready for you" entry was not written: this session was told not to edit the journal.

Tokens (rule 23, `python3 tools/tokens.py`): | 2026-12-02 23:13 | 07850e6c | 2628 | 155k (call 31) | 738k | 301k | 15 | 783.9M | 42% |

### Part B: the story (T64)

Built on the same branch, never pushed or deployed. Commits: 5e8cde5 (B1), cb46b6b (B2 to B7), and the handoff commit after it. The kit's data is at story-lab 686b55c (`data/story/MANIFEST.json`).

| Step | Done | Tests |
| --- | --- | --- |
| B1 interludes | `Interlude`, `interlude_when`, `has_interlude`, `choose_interlude`, `apply_interlude` and `Step::interlude` ported from story-lab 686b55c with its walk (R64.1); credited in the module headers | `interludes_play_as_story_lab_worked_them` (9 walk states, "trusted" from trust 2 only, steps `[None, "trusted", None]`, vars `[2, 2]`, ending "stay"), `the_walk_reports_a_missing_or_unreached_interlude` |
| B2 data | the kit's `story.json`, `canon.json`, `actions.json`, `MANIFEST.json` replace `data/story/` whole; playthroughs in `crates/core/tests/fixtures/story_playthroughs.json`; `data/act3_text.json` (R64.2) | `story_files_match_the_kit_manifest` (5 hashes), `story_loads_from_data_and_names_no_model` (10, 30, 113, 6, 5), `story_asks_only_for_actions_the_game_has` (interludes too) |
| B3 playthroughs | 1,000 replay exactly, 30 steps each, only Arena 21's naming its interlude; endings as the kit counts them (R64.3) | `story_replays_every_story_lab_playthrough` |
| B4 the flow | Arena 21's scene, then its interlude as a skippable cutscene ("The end of act two", then act three's opening, over the T47 shots), the story menu, act three's route by `interlude`, its epilogue, then Arenas 22 to 30 with their scenes on the talk screen, then act four's ending ("The end", no shot, R64.9) and the story menu; Arena 30 lost is tried again (`can_lose: false`); playable_to 30 | `act_three_follows_the_interlude`, `act_four_follows_the_epilogue`, `the_ending_follows_arena_30`; the browser check plays arena22.route4 by key and by pad from a version 5 save |
| B5 saves | version 5: `interlude` new, `ending` act four's, `next` is act-four progress, the ten variables by name; version 3 and 4 saves at act two's ending load into act three with the interlude's effects applied (R64.4); `Loaded::Ready` boxed for clippy | `a_save_from_before_act_four_loads_into_act_three`, the kit's old-save tests; `tests/saves/v5-act4.json` (played, not hand-written) |
| B6 act three's words | the 48 from `act3_text.json` under the keys the game used; Stay and clear's ships line gone | `act_three_shows_the_kits_rewritten_words`; the manifest's hash of act3_text.json |
| B7 the story menu | under the next fight, "Act four: <chapter> · Fight n of 9"; Where you stand adds who answers your call (allies) and what you know (truth); after the ending, the ending's name and a line that the story is over | `act_four_follows_the_epilogue`, `the_ending_follows_arena_30` |

- CS-Q47 A: an interlude played is reached, so the skins and the staff stay earned at act two's endings of the same names, and old saves keep theirs; act four's endings are kept too (R64.10). CS-Q48 A was built in Part A.
- Divergences: R64.1 to R64.11 (the walk ported; act3_text.json beside data/story; save fields; the interlude's heading and label; "If the story ended now" before and after Arena 21; the corner window leaves out the interlude's fold; Arena 22 after the epilogue; act four's endings have no drawn shots; tests the kit changed).
- Story lines that fail a game test (R64.13): the same 14 lines with "!" as before (allowed, CS-Q37): arena2.won.wait, arena2.lost.dell, arena3.spared, arena6.won.pim, arena6.won.route, arena7.won.dell, arena7.lost.dell, arena8.won.stragglers, arena8.won.convoy, arena8.lost.stragglers, arena12.convoy_pim, arena12.convoy, arena15.lost.tamsin_lost and the interlude leave_together. None in acts three or four. No line read wrongly in the screenshots (`notes/act4-shots/1-` to `7-`).
- Strings written (R64.12, a person row): five act-four ending names, the interlude's heading and story-menu label, "Fight {n} of {of}", the line after the ending, and seven Where-you-stand lines; at the foot of `SECOND-ORDER.md` after `sandbox.spawn_hush`.
- 16 new planted breaks, all caught (`python3 scripts/break_tests.py T64`).
- Play it locally as for Part A. A run from the start reaches act four after Arena 21 and act three; to reach act four quickly, play act three's fights from the story menu (no `?playtest` shortcut skips the story).

Tokens after Part B (rule 23): | 2026-12-03 00:24 | 07850e6c | 2682 | 155k (call 31) | 738k | 297k | 15 | 790.8M | 41% |

Tokens after T68 to T71 (rule 23): | 2026-12-03 12:48 | 07850e6c | 2832 | 155k (call 31) | 738k | 291k | 16 | 816.3M | 40% |

## The next action

T74 (branch `cutscenes`, worktree `hack-and-slash-cutscenes`, never deployed or pushed): the cutscene kit from story-lab, done and waiting for Sam to play it (journal page Cutscenes, entry 2026-12-03-t74-ready). Ten cutscene tests (the kit's eight, Enter, the manifest), each break proven; the browser check meets a cutscene in every act by keyboard, pad and touch. Sam reads R74.3 (person: the 36 arena introductions that drop their first line after a cutscene) and answers CS-Q52 (the kit's optional cards, default off). Open: R74.4 (two kit lines name the wrong enemies, for story-lab), R74.9 (iPhone profile: the act-four fights tab is off screen), R74.10 ("Left click: Go on" on a phone).

T75, T76 (Raycoon's splash, the usual splash made sharp with HyperFrames): intake only, journal page Raycoon, CS-Q53 to CS-Q58 open. Nothing built; to start on its own branch `splash` off main once Sam answers.

Check at the T74 stop: `./scripts/check.sh` passed (notes/runs/20261203-180123-check.sh-.log), browser check in chromium, firefox and webkit.

T77 (drills): fixed on branch `drills`, not deployed (R77.1 to R77.7; journal page Drills). check.sh steps 1 to 7 passed (`notes/runs/20261203-181644-check.sh-.log`); step 8 fails only on rows held by branch `cutscenes` (R77.7, person: Sam picks the merge order); the browser check run alone passed in chromium, firefox and webkit. Open: CS-Q61, R77.5. Tokens: `| 2026-12-03 18:24 | 07850e6c | 3103 | 155k (call 31) | 738k | 278k | 19 | 856.0M | 38% |`. Next: T75, T76, T78 on a branch `splash` off main (STATE).

T73: T68 to T73 deployed together at Sam's word, live at bb6d490 (2026-12-03). check.sh passed (`notes/runs/20261203-125816-check.sh-.log`, again in publish.sh), and the browser check against the live address passed in Chromium, Firefox and WebKit, opening the Waterspout drill and its Moves video (`notes/runs/20261203-130944-python-.log`).

T68 to T71 (on main, not pushed or deployed): a beast tossed up is air-suplexed by the Updraft string (R68.1); each throw locks itself out on the body it threw, 300, 420 and 540 ticks, the locked press refused and named on the HUD while held (R68.2); three new strings, the Waterspout in the air (heavy, heavy, L1 + Square, L1 + Circle, L1 + Cross; R68.3, R68.4), the Comet from the Dash Strike (R69.1, R69.2) and the Geyser from the Whirlwind Strike (R70.1); five drills after Arena 30 and two Moves entries, with videos (R71.1). Arena 8's fingerprint was printed again for the lockout, no other (R68.5). Next: Sam plays them locally, reads the names and lines (R71.3), and says deploy. Open: R68.6 (the air kick's hop bumps the dive kick's and Meteor Kick's bodies), R68.7 (five break rows rotted before this work), R71.2 (the staff has no Comet or Geyser).
T72 (branch `side`, not merged or deployed): the story menu's act-four line breaks only between its parts ("Fight 4 of 9" stays whole); Arena 22's c2 rewritten as a draft (R66.6, listed at the foot of `SECOND-ORDER.md`); `tools/fight_score.py` scores act three within each route and muddle one wave at a time (R72.1); R72.2: Sam chose two drifters for shore 2 (CS-Q51 A, T73), applied on `side`; its fingerprint is printed again after the merge. T73: deploy T68 to T73 together once all of it passes.

T66 (live at 4ee8451, T67): drifters in Arenas 4, 11, 13 and 18, chosen by `tools/fight_score.py --plan` (uniqueness against the act's other fights, cohesion as role entropy; R66.1 to R66.7; journal tab Fight score). Deployed at Sam's word (T67); live browser check passed.

T65: Sam said deploy, so `act4` is merged into main and live at 048c840 (2026-12-03, live browser check passed; journal 2026-12-03-t65-live). Act four, Parts A and B (T60, T64), were built on branch `act4`; the coordinator writes the journal entries for Part B and names R64.12 (then sets it to person). Main is merged in: T63, R56.2's grab clip fix, live at f57dba7. Earlier context: Act four (T59 to T62): story-lab's act-four kit (686b55c, `~/Documents/ChumMayCryStory/chum-may-cry-act4-kit.zip`) is being built on branch `act4`, never pushed or deployed until Sam says (the kit's rule 1). The plan is the journal's Act four page, steps A0 to A7 (combat, then stop A for Sam to play locally, CS-Q49 A) and B1 to B7 (the story). CS-Q47 A: skins and the staff stay earned at the interlude of the same name. CS-Q48 A: the swarm's mother ends as the Light Keeper. Save version 5. T58: the Controllers screen on the title and pause cards (`game/pads.rs`): the core picks which controller it reads (paired by id, then slot; else the first standard one), the page passes every pad through the shim's `pads`; the pairing is in the save (version 4, tests/saves/v4-pad.json). T57: the Moves screen on the pause card (`game/moves.rs`, `data/movelist.json`); its 26 videos come from `tools/move_videos.py` (rerun one with `./scripts/build.sh && .venv/bin/python tools/move_videos.py <id> && ./scripts/build.sh`; re-record a move's video whenever its motion changes). T56: the Air Suplex flight (`world/suplex.rs`, `grab.suplex` in combat.json; whole-body tilt drawn by `scene.rs`). T55: the corner window of the story's numbers after each fight's scene and answer (`stat_pop_ui`). T54: blows miss a hero higher than the body reaches (`reach_up_mm`). T53: the story menu shows the map and the hero picker; every menu has Main menu and Circle / B back; Start opens the picker on the fights menu. T52: `?playtest` on the live address shows a button that unlocks every ending, skin, weapon and fight, for Sam's playtests. T51 is live once deployed: skins (tools/skins.py into models.json, `model::dressed`, `World::dress`), save version 3 (endings, skin, weapon), the picker on the fights menu (`look_ui`), Tamsin's staff (`weapons.staff` in combat.json) and its drill. Next by CS-Q44's order: the pike, then the knives; each needs its model in tools/skins.py, a `weapons` entry with its ending, a drill, and the bot winning every arena with it (R51.3).
