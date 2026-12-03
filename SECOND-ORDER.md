# Second-order notebook

Stage 6, kept by the agent as the work happens, not afterwards. `B3 Build in self-questioning`.

The code and tests are the work; this file is the record about the work. It is where a decision the agent made alone, an assumption that turned out wrong, or something only the person can do becomes visible to the person. With the plan approved in advance, it is the main place those decisions surface before the person uses the tool. [`docs/procedure.md`](https://github.com/sgilson7/builder-setting/blob/main/docs/procedure.md#the-second-order-notebook) says why.

One row per assumption, surprise or open item. **Kind** is *divergence* (what was assumed, what turned out to be true, what changed), *finding*, or *worklist* (the person's to do). Number rows by round (R1.1, R1.2, then R2.1 after the first triage) so a later round does not renumber an earlier one. **Rule** is the rule the row produced for later sessions, and where it now lives (`CLAUDE.md`, a test, `tests/breaks.json`), or blank. **Status** is *done*, *open*, or *person*; every *person* row is named in `HANDOFF.md`. `scripts/notebook_check.py` checks the form of each row and that the notebook is not empty once `PLAN.md` holds a decision, not what the rows say.

| # | Kind | Assumed or found | What is true | What changed | Rule | Status |
| --- | --- | --- | --- | --- | --- | --- |
| R1.1 | finding | Vagrancy's digest (`refs/vagrancy.md`) would point to its behaviour trees | It names only the road and the chart; the trees live in `crates/pilot` (1,734 lines) | The trees review adds a "What to copy" bullet to the digest before any port (rule 20) | | open |
| R1.2 | divergence | Every reference in the brief has a digest | Protection of the Spheres and Pursuer had none | Shallow clones in `../refs-src/`; digests drafted with `tools/digest.py`; the animation and vistas reviews fill their "What to copy" | | open |
| R1.3 | worklist | Chumworld Arena's code comes under a licence | Its repository has no licence file and GitHub reports none | CS-Q22 A grants it under MIT (DECISIONS.md); credited in LICENSES.md | | done |
| R1.4 | worklist | The browser check runs on this Mac | Playwright is not installed, so step 9 of `check.sh` fails on the untouched template | Installed with `scripts/setup.sh` into `.venv` (Sam: build through to publishing) | | done |
| R1.5 | finding | Sam's note quotes cue 191 as "plays it low noise. Bullshit." | The transcript reads "have it play low noise. Bullshit." | The brief matches the transcript's words and keeps Sam's reading beside it (CS-Q6) | | done |
| R1.6 | finding | The repository can be named "Chum and Slash" | GitHub repository names hold no spaces | Asked as CS-Q10; default `chum-and-slash` | | open |
| R1.7 | divergence | Sam's distant rings come from Chumworld Arena | Its rings are stone stands within 32 m; the building rings far off are Long Time Comin's (`arena.rs:1061-1158`) | Asked as CS-Q24; the plan takes ring placement from Long Time Comin' and depth ranges and haze from Chumworld Arena | | open |
| R1.8 | divergence | Protection of the Spheres' ability animations are keyframed | A pose is seven hinge angles written in Rust: no keys, blends, events or root motion (animation review) | The plan ports its meshes and renderer and builds keyed clips new (M1.1, M2) | | done |
| R1.9 | finding | Vagrancy's trees port into a Q16.16 core as they are | They use Q20.12 and measure distance along x only; about eleven changes, most already made in Chumworld Arena's `pilot.rs` | Asked as CS-Q23 | | open |
| R1.10 | divergence | The realtime kit's `fx.rs` would be the core's fixed point | POTS's `fx.rs`, `geom.rs`, `mesh.rs` and `render.rs` are written against POTS's own `fx` (same Q16.16, same 65,536 units a turn) | POTS's `fx.rs` is the base, with the kit's `sqrt`, `length` and `Fx` added (crates/core/src/fx.rs) | | done |
| R1.11 | finding | The transition test could walk every pair of clips from every tick | 77 jumps over 45°, all from changes the game never makes (cancelling before the cancel tick, a tumbling dog lunging) | The test walks the allowed graph (`clip::allowed`); one real case left (launcher into launcher, 46°) fixed by an 8-tick blend in | `clip::allowed`, `no_joint_jumps_through_a_change_of_clip` | done |
| R1.12 | finding | Chumworld Arena's `feel.rs` ports whole | It is driven by blade speed and contact (sparks, blood, a physics arm); this game's hit-stop comes from the move | Only the camera knock and its ring to exactly zero were ported, with Chumworld Arena's own test sequence | `the_camera_knock_rings_to_exactly_nothing` | done |
| R1.13 | divergence | A parity test replays a recorded Vagrancy fight through the port | Vagrancy's conditions read a 2D sword world (tip near head, x-only gap); no dog fight exists to record | Parity is held where the engine is the same: xorshift64* draws (printed by Vagrancy's own `Rng`), node numbering, reaction delay, interrupts | `parity_with_vagrancy_rng` and three ported tree tests | done |
| R1.14 | finding | Each behaviour has one guard | Breaking the injured dog's `attacks` flag, or a stunned dog's tree rule, left their tests passing: two guards each | The world always asks the tree (CS-10), so the tree alone holds the injured dog; the stunned-dog test uses a lunge-only tree so the core's gate is what it tests | `tests/breaks.json` | done |
| R1.15 | finding | 0.1 m a tick is ONE/10 | Interpolated keys give 32768 − 26214 = 6554 (0.1 m is 6553.6 in Q16) | The hand-worked test uses the interpolated values | | done |
| R1.16 | worklist | Story text, arena names and prompts are the person's (BRIEF: decisions that stay with the person) | The agent wrote all of `data/text.json` to make the prologue playable | Listed below under Strings written by the agent, for Sam to read and rewrite | | person |
| R2.1 | divergence | Dogs strafe, then lunge "every once in a while" | Round 1 (newcomer): one dog chain-lunged, given the token again the moment its lunge ended | A 60-tick rest after each lunge before the pack offers the token again | `a_dog_rests_between_lunges` | done |
| R2.2 | finding | A bitten hero plays the hurt clip | Round 1 (newcomer): locomotion replaced it with idle after the 3-tick hit-stop | Locomotion waits for the hurt clip to end | `a_bite_plays_the_hurt_clip_through` | done |
| R2.3 | finding | A jump is taken like an attack | Round 1 (veteran): a jump pressed two ticks before the launcher's cancel tick was dropped; jumps had no buffer | Jumps wait in the 8-tick buffer | `an_early_jump_waits_for_the_cancel` | done |
| R2.4 | finding | Hit-stop stops both bodies on each hit | Round 1 (veteran): a whirl reaching dogs on different ticks stalled the spin twice | The attacker stops once per move | `the_whirl_stops_the_hero_once` | done |
| R2.5 | divergence | The injured large dog is an ordinary enemy that does not attack | Round 2's before run: it stood up into the idle clip, and with its poise it was never stunned, so the launcher could never lift it | It lies stunned for good; hits never shorten that stun | `the_injured_dog_stays_down_and_stunned` | done |
| R2.6 | finding | Each break isolates one guard | After R2.1 and R2.5, the injured dog and the one-lunge rule each have two guards (a lasting stun and a tree without a lunge; the pack's holder and the token gate) | Two breaks retired; the remaining breaks target the core gates | `tests/breaks.json` | done |
| R2.7 | finding | Dogs decide on a token they hold | With reaction delay, a dog acted on a token seen 12 ticks ago, after the pack had moved it: two dogs lunged at once | A dog lunges only on a token it holds now | `pack_gives_one_token_normally` | done |
| R3.1 | finding | The text harness shows what a feel change changes | Round 2's change moved only joint angles; the harness printed clip names and frames, so before and after were byte-identical and all three playtesters said so. I had also told one that transitions were printed, which was false | Each body's line names its three most-turned joints, and the flinch is printed beside the shake | the harness (`World::describe`) | done |
| R3.2 | finding | A buffered press lasts its 8 ticks | It aged before it was tried, so a press made exactly 8 ticks before a cancel tick was dropped on the tick it could start (the lesson's launcher) | Tried first, then aged | `a_press_the_buffer_length_early_still_comes_out` | done |
| R4.1 | finding | The cap tests prove the cap | They pressed each button only after the move allowed it, so none mashed; mashing cancelled the capped fourth light and skipped the recovery for good (T2) | A capped move cannot be cancelled; a mashing test | `mashing_light_still_reaches_the_cap` | done |
| R5.1 | divergence | Arena 4's "large dog" is the kind Arena 3 already has | `big_dog` is Arena 3's injured dog: it never attacks, lies stunned and dies on the first launch. A large dog in a pack fight has to fight back | A new kind, `large_dog` (170% size, 200 health, poise 2, bite 14) with its own tree (slower reaction 24, lunges from further off). The sandbox's "Spawn a large dog" still spawns the injured `big_dog` | `data/combat.json`, `data/pilots.json`; `arena4_is_four_dogs_and_a_large_dog_at_once` Sam to say whether the sandbox button should spawn the fighting one | person |
| R5.2 | finding | Five dogs at once is beatable | The scripted player clears Arena 4 in 1,201 ticks (20 s) with 48 of 100 health left; it loses none in Arenas 1 to 3. Only one dog holds the attack token at a time, so the five take turns | Nothing; the numbers are for Sam to judge in play | `bot_clears_each_arena` | done |
| R6.1 | divergence | Air moves count toward the ground string's caps (4 light, 3 heavy, 6 total) | Under those caps an air combo would stop at four lights and then recover in mid-air, which cuts across "maintain the airtime until you drop the combo" | Air moves stand outside the ground caps; their stamina cost (600 a light, 1,200 a heavy, 1,500 a slam, of 10,000) bounds an air combo. The slam hangs through its wind-up (7 ticks), then dives at 300 mm a tick | `world.rs` `start`, `hero_motion`; `data/combat.json` `air` | done |
| R6.2 | divergence | How a style grade should weigh things | Sam named multi-enemy hits, air time and not repeating a combo | Each hit scores its damage at 100%, +50% for an air move, +25% on an airborne target, +50% for a move's second and later targets, +100% for a slam, halved when the string repeats one of the last 3; +30 a named combo; +1 per 4 ticks of air combo; a bite costs twice its damage. Grade = points per damage dealt: S 180%, A 140%, B 110%, C 80%. The ground-only scripted player grades C, D, A, D in Arenas 1 to 4 | `data/style.json`, `crates/core/src/style.rs` | done |
| R7.1 | divergence | What a caster looks like | Sam named a caster but not its body | A slim violet-and-cyan dog on the shared dog skeleton, so stunned, tumble, down and dead clips serve it; one new clip, `dog_cast`. A humanoid caster would need its own skeleton and clip set | `data/combat.json` `caster`, `tools/clips.py` | done |
| R7.2 | finding | A tree's `ready` condition gates a caster's bolts | Trees see 14 ticks late, so a caster recast every 50 ticks; then the rest was set on a tick `think` never reached | The rest starts with the cast (clip plus gap) and the cast is gated on the rest now, as the lunge is on its token | `a_caster_rests_between_bolts` | done |
| R8.1 | divergence | The scripted player clears every arena by mashing | It died in Arena 6 to two large dogs biting together, and side-stepping the crouch was too slow | It whirls when a dog leaps at it from within 4.5 m and it has the stamina; Arena 6 then ends with 45 of 100 health | `bot_clears_each_arena` | done |
| R9.1 | divergence | The style grade is one measure | A meter that "fills up as you accrue style" needs points that drain; the T6 grade is points per damage | Two measures: the live meter (fills with each hit's style points, holds 90 ticks, drains 1 every 3; ranks D 0, C 40, B 100, A 180, S 280 of 400; a bite takes 5x its damage) and the fight's grade at the end, which also reports the best rank the meter reached | `data/style.json` `meter` | done |
| R10.1 | divergence | Every enemy wears the dog's skeleton and its `dog_*` clips | The brute and the stalker need their own bodies | Enemy clips are named `<model>_<role>`; an enemy plays its own model's roles (idle, strafe, lunge, hurt, stunned, tumble, down, dead) with the dog's timings, so the trees and the pack drive all three alike | `crates/core/src/clip.rs` `ENEMY_MODELS`, `enemy_role`; `Enemy::clip`, `Enemy::doing` | done |
| R10.2 | divergence | "Require a combo to stagger" means a guard that a string breaks | Poise alone either staggers on one hit or never | A guarded enemy adds each hit's stagger (light 1, heavy 2, Dash 3, Cleave 4) to its strain; at its guard (brute 6, stalker 5) the guard breaks: it is stunned and can be launched. Strain clears after 70 ticks (brute) or 60 (stalker) without a hit, so the hits must come in one string. Until then a hit shakes it and its swing goes on. The whirl only adds strain to these two | `data/combat.json` `guard`, `guard_reset`; test `a_guard_breaks_only_to_a_string` | done |
| R10.3 | finding | The brute hits for 16, like a large dog | The scripted player lost Arena 7 with the second brute at 39 of 360: a guarded swing goes through the whirl, so its counter to a lunge fails on a brute | The brute hits for 12; the scripted player clears Arena 7 and Arena 8 | `data/combat.json` `brute.bite`; test `bot_clears_each_arena` | done |
| R11.1 | divergence | The new enemies need fights to appear in | Sam asked for the enemies, not arenas | Arena 7 "The quarry road" (two brutes and a young dog) and Arena 8 "The ridge" (two stalkers and a brute), in a new Chapter 2 | `data/arenas.json` | done |
| R13.1 | divergence | "One more move, an air extender move, and another combo" | Sam named none of them | Dash Strike (ability + heavy on the ground: 3 m to a thrust, stagger 3); Updraft (ability + heavy in the air, once a jump: lifts the target and the hero 1.8 m and starts the air string over); Pick and Axe (light, light, heavy, heavy: the second heavy becomes the Cleave, stagger 4) | `data/combat.json` `dash`, `air_lift`, `cleave`, combo `pick_and_axe` | done |
| R14.1 | divergence | The menu is a card of buttons | Sam asked for an overhaul after Choomstar's menu | A story menu after Choomstar's missions screen: a route map, the fights by chapter, and a briefing (story lines, foes, best grade, moves). Every fight stays open: Sam replays and tests any of them | `crates/core/src/game.rs` `story`; `web/app.js` `drawStory` | done |
| R14.2 | worklist | Best grades would last between visits | D17 bars browser storage unless the brief allows it (`crates/core/tests/no_storage.rs`) | Best grades last for the session: they show on the menu until the page reloads. The core already writes and reads a save string (`Game::save`, `act("load")`); keeping it between visits needs Sam to allow browser storage in the brief | `Game::save`, `Game::load` | person |
| R15.1 | divergence | "Different combinations and variations of the enemies that exist" | Sam named no fights or variants | Two variants as data on the existing skeletons: the heavy brute (scale 150, health 480, guard 8, rust and blue) and the scout (scale 85, health 160, guard 3, teal and gold). Arena 9 the pumphouse (brute, two scouts, caster), Arena 10 the pier (heavy brute, two large dogs, two attackers), Arena 11 the gasworks (heavy brute, two scouts, caster). The finale was first a heavy brute, a stalker, two scouts and a caster with two attackers; the scripted player lost every version with a stalker beside the heavy brute, so I cut it to what it clears. The scripted player now turns its lock to a live caster first and plays Pick and Axe against a guard, as the briefings tell the player to | `data/combat.json`, `data/arenas.json`; `game.rs` `bot_clears_each_arena` | done |
| R17.1 | worklist | Sam asked for "Ba-Da-Ba" from YouTube as the background track | The track is a 2 Mello label release: a recording under someone else's rights. LICENSES.md keeps a recording out of git until the person decides; the converter records a shared Chrome tab, which only Sam can do | The player is built (on or off, a volume, on the title, menu and pause card). `web/music/` is not in git; `build.sh` names the track only when the file is there; `publish.sh` leaves it out unless `data/music.json` says `ship`. Sam answers CS-Q27 and saves the MP3 as `web/music/theme.mp3`. T27: Sam said "theme is good deploy that as well" and "try automating it with the converter"; I drove the live converter in Playwright's Chromium with --auto-accept-this-tab-capture (as its own capture test does). The first take was 277 s for a 237 s song: YouTube's adverts came first (their loudness and a silence at 31.25 s; music steady from 38.25 s). I cut the first 37.9 s with ffmpeg, leaving 239.4 s; Sam to listen to the start. Two more takes failed (one stopped early, one never stopped) | `web/music/theme.mp3`, `data/music.json`, `LICENSES.md` | done |
| R18.1 | divergence | "the final two moves of the string should have unique animations" | Sam named no numbers for the new moves | Four new moves with their own clips: Spin Slash (a full turn into a backhand), Crescent (a rising arc from the left hip), Skybreaker (a crouch into a two-handed uppercut), Hook (a low hooking pull). Each keeps the damage and stagger of the move it replaces, so the strings' balance and the scripted player's fights hold; they get wider arcs and bigger shakes. The finisher list is now the last two presses' moves (`finishers` in `data/combat.json`). The scripted player lost Arena 7 with the brute on 1 health when the Hook carried 0.9 m instead of heavy_1's 1 m; at 1 m it wins again, so that margin is thin | `data/combat.json`, `tools/clips.py`, `world.rs` `start` | done |
| R19.1 | divergence | "lt on controller and q on keyboard ... grab stunned enemies" | Q is already the ability modifier (with light, the Whirlwind; with heavy, the Dash Strike), and so is L1 / LB | A tap of the modifier on its own (released within 12 ticks, no attack while it was down) grabs. So L1 / LB tapped alone grabs too, as well as LT / L2. Holding Q with an attack is unchanged | `world/grab.rs` `grab_step` | done |
| R19.2 | divergence | "input a throw command kind of like super smash bros melee ... or street fighter" | No throws were named | While holding, the hero stands and turns with the stick; light throws the way the stick points, heavy slams at the feet, the launcher tosses straight up (a juggle starter). A hold lasts 150 ticks, then the body breaks free; a bite or bolt makes the hero let go. Numbers in `data/combat.json` `grab`. Only stunned or downed bodies may be grabbed | `world/grab.rs`, `data/combat.json` | done |
| R20.1 | divergence | "use the dpad on controller to switch targets" | One direction or two? | Right and down cycle clockwise (as Tab); left and up anticlockwise. The keyboard keeps Tab only | `data/pads.json`, `world.rs` `next_target` | done |
| R21.1 | divergence | "a timer for when they can be knocked up again" | When the timer starts, how long, and whether the toss up counts | The timer starts at the launch, holds while the body is in the air, and runs 240 ticks (4 s) on the ground, so a whole juggle does not use it up. The toss up throw starts it too and is refused while it runs, else grab and toss would be the same loop. The Updraft (an air extender on a body already up) is not a knock up and is untouched. The bar is in the locked target's bar only, as there are no bars over bodies | `data/combat.json` `stun.relaunch`, `world.rs` hit and `enemy_step`, `world/grab.rs` | done |
| R21.2 | divergence | "you should also be able to grab in the air" | Which bodies, and what the hero does | From the air the grab takes a stunned body or one in the air (not one already thrown) within reach across and 1.6 m in height; it may cut an air move short from its cancel tick. The hero hangs while holding, for 45 ticks (a ground hold is 150), then the body drops. The three throws are unchanged; from height the toss carries further | `world/grab.rs`, `data/combat.json` `grab` | done |
| R16.1 | divergence | "still hae the stage look like its on a hill oerlooking the city or on a park jutting into a lake gasworks style" | Which arenas are which | Hill: Arenas 1-4, 7, 8 and the sandbox; spit: 5, 6, 9-11, their lake 1 m below the grass (it was 20 to 100 m; 3 m at first, lowered to 1 m in part 3 so the foam at the wall's foot shows) behind a stone sea wall, with land only behind, away from the city. Set per arena as `setting` in `data/arenas.json` | `data/arenas.json`, `stage.rs` | done |
| R16.2 | finding | (part 1) | The grass is 1,250 shapes; in software WebGL (SwiftShader) a fight's frame went from 17.6 ms to 40.6 ms | The page reports a software renderer once (`act("software")`), and the core then builds the stage without its grass: 22.7 ms. `?detail=full` keeps the grass, for the journal's pictures. Backdrop budget: under 650 shapes without grass, under 2000 with (MEASUREMENTS.md) | `game.rs` `low_detail`, `scene.rs` tests | done |
| R16.3 | finding | (part 1) | The tree ring placed trees by (cos, sin) of an angle it compared with the city's angle, which is placed by (sin, -cos), so the gap it kept for the view was in the wrong place and trees stood in front of the skyline | The trees now use the city's frame | `scene.rs` `backdrop` | done |
| R24.1 | worklist | "use the chum may cry splash screen made for the website" | The splash's logo says CHUM MAY CRY; the game's title, page title and menus say Chum and Slash | On the title screen the card's heading is hidden (still read by screen readers) so the two names do not sit together. Person: say which name the game uses, and I make the rest match. Sam, 2026-11-19: "the game is named CHUM MAY CRY". The title, page title, README and browser check say CHUM MAY CRY; the repository and address keep chum-and-slash | `web/style.css`, `data/text.json`, `web/index.html` | done |
| R24.2 | finding | (check before the deploy) | The first check.sh run after T24 failed once on a console error, "InvalidStateError: Navigated away from page", with nothing else wrong; the second run passed in all three engines | Likely the check navigating while the 1.5 MB animated splash was still loading. Not changed; if it comes back, the title should load the still first. Seen a second time in the live check at a6d3755 (Firefox), clean on the rerun: if it comes a third time, load the still first | `web/index.html` `#splash` | done |
| R16.4 | finding | (part 3) | Ape Race's foam sits at waterlines its low camera sees. Here the fight's camera stands on a raised floor, and its edge hides the water for about 14 m past the wall, so a collar at the wall's foot shows only when the hero is at the edge. Two other things hid the foam while I built it: see-through shapes draw grouped by mesh, so a fleck drawn as the ground quad came before the lake's sheet, which washed over it; and with the far plane kilometres out, 20 cm of height did not keep it clear of the water at 30 m | Flecks are flat cards (drawn after the sheet), 50 cm over the water; the drifting foam is 6 to 40 m out on a spit (12 to 80 m on a hill), where it shows, and the collar stays for the edge and the pans | `stage.rs` `fleck`, `water`, `drift` | done |
| R16.5 | finding | (part 2) | Commit 8a4a599 (wind) went in with a unit test written in floats, which the core's boundary test forbids; I had run only the wind's own test, not the quick check, before committing. Also a shader name, `half`, is reserved in GLSL ES and stopped the page loading; the picture tool caught it, the core tests could not | The test is in Q16 integers since part 3's commit; run `./scripts/quick-check.sh` before each commit, and load the page once after a shader change | `stage.rs` tests, `scene.vert` | done |
| R25.1 | divergence | "add more animations / hit stun to your own character when he gets hit" | How hard each enemy hits, and what a knockdown is | Each enemy's attack has a weight in `data/combat.json` (`hit`): brutes, heavy brutes and stalkers heavy; dogs, large dogs, scouts and bolts light. Any hit in the air knocks down. Stun 12 / 24 / 72 ticks, push 0.4 / 0.9 / 2.8 m. I started at 22 / 38 ticks and the large dogs heavy, and lowered them (R25.3) | `data/combat.json` `hurt`, `world.rs` `hurt` | done |
| R25.2 | divergence | "give some moves super armor" | Which moves | The three heavies of the strings, Crescent, Hook, Cleave, Skybreaker and the Dash Strike: the slow, committed hits. Lights, air moves, the whirl and the launcher stay interruptible. Armor holds for the whole move; the hit's damage still lands | `data/combat.json` (`armor`) | done |
| R25.3 | finding | (the bot) | With hit stun on, the scripted player lost Arena 6 and Arena 10 (M7.3): two large dogs and a brute could keep the hero reeling, and its death tick did not move as I shortened the stun, so the result was chaotic rather than tuned | Three changes: a hit during a stagger or 30 ticks after it hurts but does not stagger again (no stun-lock, which would be unfair to a player too); large dogs bite light; and the bot closes distance with the 8 m Dash Strike instead of walking, and meets a lunge with an armored heavy when too tired to whirl, as a player would. All eleven arenas clear | `world.rs` `grace`, `game.rs` `bot_clears_each_arena` | done |
| R28.1 | divergence | "a tutorial mission for every single input in the game, and every single combo, and combo chains" | What counts as every input | 23 drills, one idea each, in `data/arenas.json` (`drill: true`, generated from a list): every button and modifier (move, sprint, jump, light, heavy, launcher, lock-on, switch target, Whirlwind, Dash Strike, Updraft, grab by LT and by tap, each throw), every named string, the air string, air heavies, slam, a long air chain, the air grab, super armor, a guard break and one drill chaining ground, air and grab. Left out: the camera (it is not a press), pause, and d-pad left (the keyboard has no key for it). The partners are new kinds that never fall: a training dog, a sparring dog that leaps, a training brute | `data/arenas.json`, `data/combat.json`, `data/pilots.json` | done |
| R28.2 | divergence | "use the slow down to force people to do the button inputs" | How a drill differs from the prologue's lessons | A drill's steps come strictly in order and pass only by their prompt (a move done unprompted does not count); each waits for its moment (the hero free to act; a stunned body in reach; both in the air; a body held; the target far) and slows for 4 + 6 ticks, not 10 + 30, so the pause lands on the moment; a step whose moment does not come in 150 ticks starts its chain again with a hint. Won a second after the last step. The prompt accepts LT / L2 or a tap of Q / L1 for the grab, as the game does | `tutorial.rs` (`Tutorial::drill`, `Trigger`), `game.rs` | done |
| R28.3 | finding | (building the drills) | Three rules stopped the scripted player: a ground grab needed the hero wholly still, so a grab after a light missed; a capped string cannot be cancelled into a jump, so the first string launched could not lead into an air string; and a slam cannot be cut short by a grab | A ground grab may now cancel a move from its cancel tick, as other moves do and as the air grab did; a drill step waits out a capped move or a slam; the last drill opens with light, light, launcher instead of the six-press string | `world/grab.rs`, `tutorial.rs` | done |
| R28.4 | finding | (prompts) | The keyboard prompt for lock-on read "Tab", which switches targets; lock-on is middle click or I | `data/glyphs.json` keyboard lock: "Middle click or I" | `data/glyphs.json` | done |
| R28.5 | divergence | (rule 25) | `data/arenas.json` was rewritten whole (by a script: the drills appended and the file re-indented), not edited | It is data, written by `json.dumps` with indent 1; the story's arenas are unchanged in value | `data/arenas.json` | done |
| R28.6 | finding | (the subagent's playtest, all 23 drills passed in Chromium) | A player would notice: the training dog hidden behind the hero at the first prompt; the grab prompt's label a paragraph; "Lock-on on or off", "Launcher in the air: the slam" and "(once a jump)" reading oddly; the prompt box over the middle of the fight; the style meter reading D, DULL through a drill | Partners stand 0.7 m to the side; the five labels shortened. Not changed: the prompt's place (all lessons share it) and the meter in drills; for Sam to say | `data/arenas.json`, `data/text.json` | done |
| R29.1 | divergence | "control the menus with your controller" | Which buttons do what | Cross / A is "yes" everywhere (as the jump it already is); Circle / B leaves the pause card; on the story menu the other face buttons take its other buttons (Square skip to the fight, Triangle sandbox, L1 story from the start); R1, R2, L2 the music where its controls show. Up and left step back, down and right forward; a stick push moves once until it returns to the middle; the list stops at its ends, a card's buttons wrap. The page draws the focus the core marks; it decides nothing | `game.rs` `menu_step`, `card_buttons`, `card_json`; `web/app.js` | done |
| R29.2 | finding | "never have to use the keyboard" | Browsers start sound only after a click, a tap or a key; a pad press does not count, so a player who never touches mouse or keyboard plays in silence until they do | The page tries to start the sound at every change of screen (it works once any click or key has happened), and the title now says so: "A controller works from its first press. Sound starts after a click or a key: browsers do not let a controller start it." Not fixable from the page | `web/app.js`, `data/text.json` `start_note` | done |
| R29.3 | finding | (T28) | The drills' "sprint" button name became "R2 + Left stick", and the menu's volume hint picked it up | The menu names its own buttons (`louder`, `quieter` in `data/glyphs.json`) | `data/glyphs.json` | done |
| R30.1 | divergence | "a faster, smarter version of the stalker / scout bug enemy, that you fight in a one on one" | What faster and smarter mean | The warden: the stalker's body in purple and pink, 120% size, health 900, guard 7 clearing after 45 ticks, bite 16 (a heavy hit); `speed_pct` 170 (its pace and leap) and `rest_pct` 45 (its rest after a leap); a tree reacting in 8 ticks (the stalker 14) with a new sense, `opp_attacking`, that steps back out of the hero's swing half the time when within 3.2 m. Alone in Chapter 4, The hive (Arena 12), after Arena 11. The scripted player wins in about 41 s, left with 36 of 100 health | `data/combat.json` `warden`, `data/pilots.json` `warden`, `pilot.rs` (`OppAttacking`, pace and rest), `data/arenas.json` `arena12` | done |
| R30.2 | divergence | "kick off of someone to get space between you and them" | CS-9 says every attack carries its attacker forward | The kicks carry the hero back, as asked: the ground kick 3.5 m from its first hit tick (landing or not), the air kick 0.6 m. The CS-9 test now exempts the two kicks by name and checks they carry back, and that no other move does | `crates/core/tests/combat.rs` `every_attack_moves_its_attacker_forward` | done |
| R30.3 | divergence | "disrupt their attack and to dodge ... hop off the enemy and give you another jump in the air, resetting your jump after every kick" | How the kick works | Ground (L1 / LB / Q + launcher): no hit lands for its first 14 ticks; at its first hit tick it pushes off 3.5 m; a hit breaks a lunge or a cast, guard or no guard. Air: only with an enemy within reach; landing, it lifts the hero 1.6 m, carries them back 0.6 m, bumps the body up 0.8 m and lets it hang 90 ticks, and gives back one jump, 1.6 m (lower than a ground jump); every kick gives it back | `data/combat.json` `kick`, `air_kick`; `world.rs` `hits`, `kick_back`, `hurt` | done |
| R30.4 | finding | (playing the kick drills) | The scripted player answered a prompt as soon as it showed, during the slow-down; a player (and the browser playtest) answers once the game has stopped, a few ticks later. Kick and jump again passed in the core and failed in the browser: by the second kick the dummy had fallen 2 m below the hero | Three changes: the kicked body hangs (above); an air kick's step waits until the two are level within 1.2 m; and the scripted player now answers only at the pause. All 27 drills pass in the browser with the playtest script, and in the core | `tutorial.rs` `TargetAir`, `game.rs` `bot_clears_each_arena` | done |
| R31.1 | divergence | "you should have a parry button on lt" | LT / L2 was the grab (T19), and L2 also turns the music down in menus | LT / L2 is now the parry; the grab stays on L1 / LB or Q tapped on its own, which already grabbed, so no button does two jobs in a fight; the menus keep L2 for quieter. The keyboard parry is F (and O beside J, K, L): my choice, nothing asked for one. Tell me if you want a different key, or LT to grab when a stunned body is in reach | `data/pads.json`, `data/glyphs.json`, `game.rs` `action_bit` | person |
| R31.2 | divergence | "deflects attacks and deals guard damage if the parry is successful" | What a parry does and how wide it is | Open from tick 1 to 16 of the parry (about a quarter second); a blow or bolt that reaches the hero then does nothing. The attacker's lunge ends; its guard takes 3 strain (half a beast's or brute's 6), and at its guard it breaks and is stunned; a body with no guard (the dogs, the caster) is stunned at once, as one hit stuns it. A guard that holds staggers back 30 ticks and rests 60 before leaping again. The hero stops 10 ticks, flashes gold, scores 40 style and ripostes (free to strike from tick 6). Missed, the parry holds the hero to tick 28. Ground only. All numbers are estimates for a feel round | `data/combat.json` `parry` (both), `world.rs` `parried`, `parry_lands`, `parrying` | done |
| R31.3 | divergence | "can only be launched with a throw, and will parry the normal launcher" | Which launchers, and in what state | The beast catches every launcher on the ground, the Skybreaker too, stunned or not, even lying down: nothing lands, its stun and strain clear, and the hero reels as from a heavy blow (no damage). Grabbed while stunned, the launcher's toss up lifts it as any body. The air slam and Updraft work on it once it is up | `world.rs` `catch_launcher`, `data/combat.json` `beast` `parries_launcher` | done |
| R31.4 | finding | (testing the beast's two slashes) | The first slash pushes the hero 0.9 m back, out of reach of the second; and from 1.5 m the leap carries the beast through the hero (as every leaper's does; its tree leaps from inside 4.2 m) | The beast steps 1.2 m on between its slashes; the test leaps from 3.6 m | `tools/clips.py` `beast_lunge`, `the_beast_strikes_twice_in_a_leap` | done |
| R31.5 | finding | (the parry drill) | A drill's step passes on the press, so a drill whose last step was a parry was won before the parry met the bite | Each parry in the parry drill is followed by a strike on the stunned dog; a game test plays both new drills at their pauses and checks the parries, the guard break and the toss up happened | `data/arenas.json` `drill_parry`, `game.rs` `the_parry_drills_parry_and_throw` | done |
| R31.6 | finding | (the browser playtest of T28) | Waiting for the sparring dog's second leap, the drill said "The moment passed" and started a chain that was only that step: a first step's retry pointed at itself | A step whose retry is itself now waits for its moment without a word; the parry drill now passes in the browser without a restart | `tutorial.rs` (retry), `game.rs` `a_first_step_waits_for_its_moment` | done |
| R31.7 | finding | (the browser playtest of T28, again) | The leap prompt fired for any leap within 5 m, and a dog leaping from under a metre is carried through the hero and past, its bite landing behind them: the parry met nothing, the dog was not stunned, and the next step timed out. Stopping every leap at the hero's body fixed it but made every fight harder (the scripted player lost Arena 8), so I left the leaps alone | The prompt now waits for a leap whose bite will meet the hero, measured along its line of travel; T28 passes with no restart. Whether leaps should stop at the hero in every fight is yours to say: it would make the dogs, stalkers and the beast land more bites | `tutorial.rs` `DogLeaps`, `a_leap_is_asked_about_only_if_its_bite_will_meet_the_hero` | person |
| R31.8 | finding | (checking the break list after `cargo fmt`) | Thirteen rows of `tests/breaks.json` no longer found their text: the code they broke had moved in earlier rounds (T15-T30), and the runner reports such a row as rotted, so those behaviours had gone unproved; earlier runs checked only the new rows. One more (LT) moved with T31 | All fourteen now point at today's code and are caught; "locomotion cuts the hurt clip" breaks both of its guards, since T25's stagger timer guards the clip a second time (as R1.14). I now count every row's text before a run | `tests/breaks.json` | done |
| R32.1 | divergence | "make levels 13 - 20" | Arena 13, The brood pit, already exists (T31) | I kept it and added seven, Arenas 14-20, as Chapter 5, The docks, after it, so the story runs to 20. Say if you meant eight new ones after it | `data/arenas.json` `arena14`-`arena20` | done |
| R32.2 | divergence | "variations on placement of enemies, types of enemies, variations on enemies; dont create new ones" | Which variants, and what may change | No new skeleton, clip or code path: five variants change only numbers and colours. Pack leader (dog: 130% size and pace, poise 2, gold and black), storm caster (faster, more frequent, weaker bolts, ice blue), iron brute (guard 10, slow, iron and white), young beast (85%, quicker, guard 4), old beast (135%, health 820, guard 8, two slashes of 14, bone and blue). Placements: a ring of six pups 7 m round you (14), beasts ahead and a caster far back (15), stalkers on both flanks (16), pups behind you (17), a line of scouts with casters far out (18), a beast behind you (19), the warden with two young beasts (20) | `data/combat.json`, `data/pilots.json` (each variant has its kind's tree) | done |
| R32.3 | finding | (the scripted player) | It lost the dry dock (two stalkers and the iron brute, two attacking at once), the slipway (the old beast) and the ferry ramp (two pack leaders, a heavy brute and a young beast, two at once) | The dry dock and the ferry ramp now let one enemy attack at a time; the scripted player now parries a guarded enemy's leap instead of whirling at it, as the briefings tell a player to, and clears all twenty | `data/arenas.json`, `game.rs` `bot_clears_each_arena` | done |
| R33.1 | divergence | "there should be different worlds, world 1 finishes after the boss against the warden, then current world 2 is everything after that" | How worlds show and how the story moves between them | Each chapter names its world. World 1 is Arenas 1-12 and the Training branch, which leaves Arena 3; World 2 is the brood pit (now Chapter 5, Under the hive), the docks (Chapter 6) and the lamp room (Chapter 7). The story menu shows one world: tabs above the map switch it, and the map, list and labels show only that world. The d-pad still walks the whole list across worlds, so a pad reaches everything. Winning the warden opens the menu on World 2's first fight rather than running on. World 1's map is back to its layout before T31; World 2 has a map of its own | `data/arenas.json` (`worlds`, chapter `world`), `game.rs` `world_of`, `story`, `"world"`, `"continue"`; `web/app.js` tabs | done |
| R33.2 | divergence | "a new boss fight that involves parrying a chain of attacks in order, and only attacking the enemy with the correct move based on their stance (glowing with dots = reflects launcher, exhuding purple smoke = reflects light attacks, etc)" | The boss's shape and the rules | The keeper, Arena 21, The lamp room, alone. A new body (robe, mask, gold halo, four bladed arms) on the beast's joints, and so a fifth skeleton name; its clips are the beast's but for its attack. The attack is a chain of five strikes, one arm after another, 22 ticks apart, each drawn back 8 ticks before it lands. Parrying all five breaks it open (stunned 90 ticks); any strike that lands spoils that chain. It holds three stances in turn, 7 s each: glowing dots circling it reflect the launcher, purple smoke reflects light attacks, and for the "etc" red embers reflect heavy attacks. A move pressed with the reflected button does not land: the hero takes 8 and reels (super armor takes the 8 without reeling). The target bar names the stance. Health 900, guard 14 clearing after 40 ticks | `data/combat.json` `keeper`, `world.rs` `parried` (chain), `reflect`, stance timer; `scene.rs` marks; `tools/models.py` `keeper`, `tools/clips.py` `keeper` | done |
| R33.3 | finding | (testing the chain) | A strike that lands staggers the hero 16 ticks; the strikes come 22 apart, so the next can still be parried, but only pressed late. Heavy attacks have super armor, so a reflected heavy costs the 8 without the reel | Kept as is: a missed strike should cost something. The scripted player now parries each strike of a chain and never presses the button the target's stance reflects; it beats the keeper | `game.rs` `bot_clears_each_arena` | done |
| R35.1 | divergence | "the boss should not do that and as you parry it it should stay in place" | How the keeper keeps its place | The chain's step-in now covers up to 3 m and the core stops it at 1000 mm at scale 100 (1150 mm for the keeper, inside its 1495 mm reach); the clip no longer edges forward between strikes, so through the parries it does not move. It keeps turning to face the hero. A landed strike pushes the hero back out of reach, so then, and only then, it walks back in at trotting pace to arm's length; without that, one landed strike made the rest of the chain miss. Only chain kinds (the keeper) do this; other leaps are unchanged (CS-Q30 still open) | `pilot.rs` `act` (Lunge, `CHAIN_STAND_MM`), `tools/clips.py` `keeper` | done |
| R36.1 | divergence | "it falls over into a downed state and then you have to walk up and press the grab button" | How a beaten keeper waits | A blow that would kill a kind with a finisher leaves it kneeling spent instead (health 0, Down, not hit again, its stance marks gone, a slow gold glow round it). Within 1.3 m of its edge the grab (L1 / LB / Q tapped) starts the finisher, and the prompt "Finish it" shows. The fight is won only after the finisher. Only the keeper has one | `world.rs` kill path, `world/finish.rs` `kneel`, `finish_ready`, `start_finish`; `data/combat.json` keeper `finisher` | done |
| R36.2 | divergence | "make sure the shot composition is aura farming. look at metal gear revengance" | The scene and its shots | I did not copy any game's scene; the shots are mine in the manner of finishing scenes generally: low angles that make the keeper tower, a close two-shot of both faces over the crossed blades, a slow push and a tilt as the hero sinks, a high shot down on the hero at bay, a worm's eye of the leap against the sky, the cut in silhouette with a white flash and a streak of light, and the hero landing with its back to the falling halves, then rising and flicking the blade. Black bars slide in. 540 ticks (9 s), ten shots, all in `data/finisher.json` (generated by `tools/finisher.py`); the core moves both bodies along keyed tracks and the camera along keyed shots. Skip ends it at once (CS-13) | `world/finish.rs`, `scene.rs` `finish_marks`, `split_of`; `game.rs` `camera`; `web/` bars and flash | done |
| R36.3 | finding | (filming it) | A finisher must own the hero's tick: the first version started in the grab and then the walk code set the hero's clip back to idle in the same tick, so the hero stood straight through the whole scene. Also, Playwright's clock must be paused, or each screenshot lets real time through and the film runs ahead; and a CSS animation for the flash runs on the browser's own clock, so the flash is now drawn from the frame's time | Fixed: the tick ends when a finisher starts (a break row holds it); the film pauses the clock; the flash follows the frame clock | `world.rs` `step`, `tools/finisher_film.py`, `web/app.js` `drawFlash` | done |
| R36.4 | finding | (filming it) | The lamp room's tutorial prompt pauses the world, so the demo film is made in the sandbox with "Spawn a beaten keeper" (the same keeper, the park behind it instead of the lamp room). The film is silent: a headless browser records no sound | Kept: the sandbox button also lets the person replay the finisher | `tools/finisher_film.py` | done |
| R37.1 | worklist | "pull https://www.youtube.com/watch?v=StYkb5kbM3o ... i have approval to use for non-monetized use cases" | A second track | "Step-Grandma" by Salvatore Ganacci. Its owner does not let it play inside other sites, so Sam's converter recorded it from the video's own tab ("Choose the tab"), Chromium picking the tab by title. It plays after the theme; the list starts over after the last. Sam confirmed on 2026-11-20: "permission covers step grandma by salvatore ganacci" (LICENSES.md). The first headless recording stalled 40 s in; the finisher shipped without waiting for it | `data/music.json`, `web/app.js`, `scripts/build.sh`, `scripts/publish.sh`, `LICENSES.md` | open |
| R38.1 | divergence | "the combos should be \"Pick and Axe\" and \"Alien Slayer\"" | Which names change | "First string, launched" is now "Alien Slayer" and "Pick and Axe (ends in the Cleave)" is "Pick and Axe"; the drill for it is titled Alien Slayer. The plain first string (light, heavy, light, light, heavy) keeps "First string", as Sam named only two. The pause after it came from the cap: six presses is the cap (cap_total 6), so the Skybreaker played out uncut and then 24 ticks of recovery ran. Now a move that launches never caps its string: it ends it, and from its cancel tick (24) the hero may jump after the body. The same holds for the plain launcher at the end of any six-press string | `data/text.json`, `world.rs` `capped` | done |
| R39.1 | divergence | "maybe lb + jump when in the air does the downwards strike, emphasising hitting whoever you are locked on to, with the ability to chain into an air kick" | The dive kick's shape | LB / L1 / Q with jump in the air (a press that is then not a jump). After a 6-tick tuck the hero flies at 15 m/s down the line to the locked target's middle, or ahead and 35 degrees down without one or when the target is not below enough. 14 damage, a heavy hit; a body in the air is driven into the ground as the slam does. On the first hit the hero springs 0.7 m up off it, and the flight may be cut from tick 8, so the air kick follows; an air kick after a dive kick that struck gives the Updraft back. 1200 stamina. No drill for it yet | `world.rs` `dive_line`, motion, hit; `data/combat.json` `dive`; `tools/clips.py` `dive` | done |
| R40.1 | divergence | "add training drills for all usages of dive kick" | Which usages | Three drills on the dummy, after the Throw the beast drill: T30 Dive kick (jump; at the top of the jump, dive at the locked target), T31 Dive kick down (light, launcher, jump, air light, dive: the body is driven back down), T32 Dive kick and Updraft (jump, Updraft, dive at the top, air kick off the struck body, the jump it gives, Updraft again). Two new prompt moments: the top of a jump (`apex`) and a dive kick that has struck (`dive_hit`). The drill map now lays 11 to a row, 46 apart, to fit 32 stops in three rows | `data/arenas.json`, `tutorial.rs` `Trigger::Apex`, `Trigger::DiveHit` | done |
| R41.1 | divergence | The kit's rule 1: work only on `story-branches`, never merge or deploy it | Sam's T42 says "dont stop working until the new version is deployed"; the kit's rules win over CLAUDE.md for this work, and Sam's later word wins over the kit | The work was done on `story-branches` in the separate checkout, then merged into `main` in ~/Documents/HackAndSlash/hack-and-slash and deployed from there after check.sh, under the brief's deploy grant (CS-19). Also past stop 1: the run is open to Arena 21 (`data/talk.json` `playable_to`), as T42 asks for the whole story | `data/talk.json`; this row | done |
| R41.2 | finding | The story's lines pass the tone file | 14 lines in `data/story/story.json` use "!", which TONE.md rules out: scenes 2, 3, 5, 15, 16, 22, 23, 25, 26, 27, 39, 40, 51 (by index) and ending 3 (`leave_together`). Most are the convoy's many voices shouting. Kit rule 5: a finding, not an edit; `copy.rs` fails on them | Asked Sam (CS-Q37). Sam: allow "!" in the story (2026-12-01). One row in copy.rs's ALLOWED list for `data/story/story.json`; every other text keeps the rule. Story-lab may still rewrite them | `crates/core/tests/copy.rs` `ALLOWED` | done |
| R41.3 | finding | Every scene's place matches its arena | Three do not | Three mismatches, for story-lab: arena1's scenes put the pup "in the gutter outside your building", but Arena 1 is the park above the lake; arena17's scene speaks of the pups as dead, but the elder beast's pups may be spared now; arena11's scene has the caster limping off even when it was killed. The talk screen shows them as written | none (kit rule 5) | person |
| R41.4 | divergence | Brutal counts a hit on a body already beaten | No such hit lands here | In this game no hit lands on a dead body or on a kneeling Light Keeper (the hit loop skips both), so the kit's second brutal act can only be the finishing blow on a body kneeling to be spared, which counts once as "finished". Brutal counts that and the overkill (damage more than twice the health left); a blow that finishes a kneeling body is not also overkill | `world.rs` `land`; test `brutal_counts_only_optional_acts`, `striking_a_kneeling_enemy_finishes_it_and_counts_brutal` | done |
| R41.5 | divergence | Which tests and scenarios the spare changes | One test, and the harness is gone | The spare changes how every arena fight ends: its last enemy kneels. Tests changed: `bot_clears_each_arena` (the bot strikes a kneeling body rather than walking up to grab it). The harness was not restored (kit step 1): the on/off proof is the core test `world_is_identical_with_story_on_and_off` (every mission's arena, 600 ticks of scripted presses, the hero, enemies and bolts compared each tick). The harness diff and the frame-time run are stop 2's proofs and are not done | `crates/core/tests/story_run.rs` | open |
| R41.6 | divergence | The kit's step 7 browser check plays a fight | It cannot win or lose a fight on its own | The browser check has no fighting bot, so it reaches each scene the way a reload between a fight and its answer does: a save holding the fight's measures. It plays Arena 1 won by key (Enter, then 2), reloads, and Arena 2 lost by pad (Cross, d-pad down, Cross) | `tests/browser/interactions.py` | done |
| R41.7 | divergence | Builder's saves kit, whole | Part of it fits | Taken: `save.rs` (the game's Save: grades and the story run, version 1), `old_saves.rs`, `storage_fence.rs` (replacing `no_storage.rs`), `web/save/store.js`, `tests/saves/`. Not taken: `playtest.rs` and the file buttons (save to file, open a file); a refused save is kept in the browser beside the new one. Version 1 is the first deployed save: an old save "with grades only" loads with no story | `BUILDER-SPEC.md` D17 row | done |
| R42.1 | divergence | "add one more combo as well" | Which string | Undertow: heavy, light, light, heavy. Its third press is the Riptide (a low reverse sweep, 12, arc 200) and its last the Undertow (26, a full turn, reach 2.8 m, push -1200 mm: it pulls bodies in, and stuns). No string starts with heavy, so it clashes with none; it stays under the caps (two heavies, two lights). The test bot keeps out of it against the Light Keeper's chain, where its long turn lost the fight | `data/combat.json`, `tools/clips.py`; test `heavy_light_light_heavy_is_the_undertow_and_pulls_bodies_in` | done |
| R42.2 | divergence | "for any new missions that need to be added" | Where new missions are needed | The story kit's 21 missions are the game's 21 arenas, so the story itself needs none. New missions and enemy variants come with act three, which follows the deploy | none | open |
| R43.1 | divergence | "each character that talks in the story needs to have a portrait" | Who talks | Six speakers say lines: Dell, Halvard, Tamsin, Pim, the convoy and the Holdouts (`remnant`). Each has a TikZ bust in the default style pack's roles, drawn from canon.json's descriptions; the convoy and the Holdouts are groups. Narration has none. ST-Q76 B (portraits) was not chosen in story-lab; Sam's T43 asks for them | `tools/art/art_portraits.py`, `data/talk.json` | done |
| R43.2 | divergence | "redo the map screen ... open up as you defeat enemies, overlaid where the mission would be logically occuring in the city" | What opens a stop | One drawn city for both worlds (the world tabs still pick the list). A fight shows once reached: Arena 1, any fight won, the fight after a won one, or one the story run has come to. Every stop moved to its place in the city (the pier on the lake, the hive inside the inner wall, the lighthouse on the north-east point). The chapter labels left the city map, which names its own places | `tools/art/art_map.py`, `data/arenas.json` `map`, `game.rs` `revealed`; test `the_map_opens_as_fights_are_reached` | done |
| R43.3 | divergence | "the tutoral should be accessible from a seperate menu" | Where the drills go | The title has Story, Fights and Training. Training opens the menu with the drills only (no city); the fights menu has none. Three tests that read the old mixed menu now read the split | `game.rs` `menu_drills`; tests `the_training_branch_leaves_arena_3`, `the_story_menu_picks_briefs_and_keeps_the_best_grade`, `the_menus_answer_a_pad` | done |
| R42.3 | divergence | "then i want to start on an act three that is differnt based on the ending you get" | What act three is | A route of three new fights for each of the six endings, played from the story menu after the ending, then an epilogue: Keeping the light (alone at the light), The hollow city, Street by street (stay and clear), The last ferry (leave together), A shared shore, Beyond the wall (survivor). No scenes or answers yet: each fight's intro carries the story. An act-three fight lost is tried again. Its words are the agent's (not story-lab's, kit rule 5) and are listed below; a later kit may replace them | `data/act3.json`, `data/arenas.json` (worlds 3 to 8), `game/run.rs` `route`, `act3_on`; tests `act_three_differs_by_ending`, `act_three_follows_the_ending`, `the_epilogue_follows_the_last_fight`, `a_route_opens_only_after_its_ending` | done |
| R42.4 | divergence | "create new variations of enemies and combinatiosn of them" | Which variants | Eight, on the existing bodies (primitives and keyframes): ember dog, ash pup, tide caster, hollow stalker, bulwark brute, brood mother, reef whelp, lamp warden; each thinks as its base kind. The test bot had to clear every new fight, which set the numbers: the brood mother's fight lost a young beast, the inner gate a dog and open water a caster; the ember dog bites 8, the hollow stalker has 260 health and slashes for 12, the bulwark brute has 600 and hits for 13 | `data/combat.json`, `data/pilots.json`; test `bot_clears_each_arena` | done |
| R42.5 | divergence | The save holds act three | It needs one more field | Save version 2 adds `act3_next` to the story run; an old run takes 0 (`DROPPED` says why the run's field changes) | `save.rs`; `tests/saves/v2-act3.json` | done |
| R44.1 | divergence | "add a longer explanation after the ending of how the act three story begins" | Where it shows | Five lines for each route (`data/act3.json` `opening`, text `act3.<ending>.o1` to `o5`), played after the ending's own lines on the ending screen under the heading "Act three begins", and kept in the story menu to reread | `game/run.rs` `ending_lines`; test `the_ending_goes_on_into_act_three` | done |
| R44.2 | divergence | "some indication of the state your story is in" | What shows | The story menu's "Your story so far": a slider between Halvard and Tamsin (lean), bars for the convoy, the Holdouts, mercy and cruelty, the cast as with you, gone or not met yet (each one's canon condition; Pim also needs pim 1), where you went at Arena 12, and the ending the variables would give if the story ended now. Each scene seen lists the answer chosen | `game/run.rs` `state_ui`; test `the_story_menu_shows_where_the_story_stands` | done |
| R44.3 | divergence | "a fish that burrows under the ground and pops out, and cannot be hit underground, but if hit in mid air it gets immediately guard broken and takes extra damage during an air combo" | How it behaves | The burrower: a new body (`fish`, tools/models.py) and clips. Under the ground (`under` ticks) it swims at the hero as a sand mound with a fin, takes no hit and no lock; within 3.5 m (after at least 90 ticks under) it leaps 2.6 m, biting once if it reaches. A hit in the air breaks its guard (event guard_break) and air hits deal 200% (others 150%). A leap not hit dives back under; after a hit it lands stunned and goes under once it recovers. Burrowers that spawn together surface in turn. Its bite is 10, light: the bot lost the dunes with 12 heavy | `world.rs` `BurrowSpec`, `enemy_step`, `land`, `bites`; `scene.rs`; tests `a_burrower_*` | done |
| R44.4 | divergence | "the new enemy should only appear in a new fight in act three, and three new combats in act three as well that also involve them, and maybe one combat in act 1 can have one variation, and two combat in act 2 can have one variation" | Where it appears | The burrower in four new act-three fights, one in each route by water or sand (the sand under the beacon, the landing sands, the dunes, the dry riverbed); the hollow city and street by street keep three fights. The mudfish variant (75%, weaker) joins the reed bank (Arena 5), the brood pit (13) and the slipway (17); the pier and the ferry ramp were tried first and the bot lost them. Their intro lines (story-lab's later kit) do not mention it yet | `data/arenas.json`, `data/act3.json`, `data/combat.json` | done |
| R44.5 | divergence | "one involves l1 b and the other combo involves updraft and a grab at the end" | The presses | Meteor: in the air, air light, air heavy, then L1 + B (the ability with the launcher, the air kick's press): the Meteor Kick (30) sends the body flying as a thrown body. Air light, air light, air heavy did not work (the heavy pushes the body out of the kick's reach); three air lights capped the string. Air Suplex: the Updraft, air light, air light, then grab: the grab becomes a throw driven into the ground (55), the hero going down with it. Both name themselves on the banner and show in the menu's moves | `data/combat.json` `air_combos`, `meteor_kick`, `grab.suplex_*`; `world.rs` `air_finisher`; tests `the_meteor_string_sends_the_body_flying`, `the_updraft_string_ends_in_an_air_suplex` | done |
| R45.1 | divergence | "any new combos should be reflected in the tutorial" | Which drills | T33 Undertow, T34 Meteor, T35 Air Suplex, in the training menu; the bot clears each | `data/arenas.json`; test `bot_clears_each_arena` | done |
| R47.1 | divergence | "full cutscenes potentially built out with manim and the character sprites" | How | Manim is not installed here, and installing it with its Cairo and Pango libraries overnight was a risk to the deploy. The cutscenes are the game's own: twelve TikZ shots in the house style (tools/art/art_cutscenes.py), two for each story path (its ending, and how act three begins), panned and zoomed by a camera the core moves under the lines, with the speakers' portraits in the box below | `data/cutscenes.json`, `game/run.rs` `shot_now`; test `an_ending_plays_over_its_cutscene` | done |
| R47.2 | finding | Break rows stay current | They rot when code moves | Seven rows had rotted when the code they break moved (air damage, the keeper's kneel, the menu's world filter, arena 4's map place, the scene check, the cutscene shot). Each now breaks the current code; the menu's world row breaks act three's separate maps, since T43 made one city for the story | `tests/breaks.json` | done |
| R47.3 | finding | The browser check is steady | It failed once, then passed twice | Once in three runs (2026-12-02, before the T44 deploy) it failed on "InvalidStateError: Navigated away from page": a load still in flight when the check reloaded the page between sections. The next two runs passed unchanged. Left as is, not loosened; if it comes back, the check should wait for the page to settle before each reload | `tests/browser/interactions.py` | open |
| R51.1 | divergence | "you should be able to select between the 6 heroes including the original hero. you should unlock the other skins for each ending you get" (CS-Q42 note) | Six endings, five new skins: which ending earns which | The last ferry: the trawlerman; Street by street: the doorman; Beyond the wall: the strongman; The hollow city: the scrap knight; Keeping the light: the diver. A shared shore earns Tamsin's staff (CS-Q43 A, CS-Q44 A), so every ending earns something. The hero is always open. A drill keeps its own weapon (the tool, or the staff's drill) | `data/combat.json` `skins`, `weapons`; tests `look.rs` | done |
| R51.2 | divergence | CS-Q44 A: "staggers and breaks guards, made for sparing" | The staff's numbers | The plan's 70% damage lost fights for the scripted player; so did 115% reach, and any damage cut at double stagger. 90% damage with three times the stagger wins every arena (`bot_clears_each_arena_with_the_staff`); the last enemy kneels at a third of its health. Still Water keeps Pick and Axe's Hook and Cleave: with the Riptide or the Undertow in it, the bot lost to the scouts' chains and to Arena 10. No new clips: the staff swings the tool's | `data/combat.json` `weapons.staff` | done |
| R51.3 | finding | The scripted player's margin | Thin in the late fights | Arena 20 (a warden and two whelps) is lost by any damage cut below 90% with triple stagger, and Arena 18 at 85%. A weapon that deals less needs either a bot that plays it differently or easier fights; worth knowing before the pike and the knives | test `bot_clears_each_arena_with_the_staff` | open |
| R52.1 | divergence | "a secret button to unlock everything" | Where, and what "everything" is | Hidden unless the address ends in `?playtest`; then a button under Your hero. It reaches all six endings, which opens every skin and the staff and is saved, and opens every fight on the map, act three's included, until the page reloads. Anyone who knows the address can use it; it unlocks only, and changes no fight | `web/app.js`, `game.rs` `unlock_all`; test `the_playtest_button_opens_everything_only_when_asked_for` | done |
| R53.1 | divergence | "every single menu needs to be controllable with controller" | Which button does what | Circle / B goes back to the main menu from the fights, training and story menus (it resumes on the pause card, as before). The story menu is one list for the pad: its buttons, the scenes seen, then the open looks and weapons; the stick moves, Cross presses. The fights menu's face buttons were all taken, so Start (Options / Menu) opens the hero picker there and B or Start leaves it. Every other screen already answered a pad (T29): the title, pause, won and lost cards, scenes, cutscenes and the ending | `game.rs` `menu_step`, `run.rs` `pad_items`, `mark_focus`; test `every_menu_goes_back_and_answers_a_pad` | done |
| R54.1 | divergence | "if you are far enough above the ground, you should be able to dodge enemy attacks ... the big brutes do it better" | How high, for whom | Each body has a height its blow reaches above its feet, grown with the kind's size: dog 1.4 m (pup 1.1, large dog 2.4, big dog 3.1), stalker 2 m (scout 1.7, warden 2.4), beast 2.2 m (whelp 1.9, elder 3), brute 2.4 m (brute 3, heavy brute 3.6, bulwark 3.8), keeper 2.6 m (3). A jump peaks at 3.2 m, so in an air string the dogs, scouts and whelps miss and the brutes, the elder and the keeper still connect. The burrower's leap and the casters' bolts are unchanged | `data/combat.json` `reach_up_mm`; `world.rs` `bites`; test `high_in_the_air_the_hero_is_over_a_small_bodys_blow` | done |
| R55.1 | divergence | "after each decision and battle ... a little popup window in a corner that shows things changing in real time in a loop" | What a battle changes, and the loop | A fight changes the story through its scene's own effects (a spare adds mercy, a brutal act cruelty, a lost fight costs evacuees), so "After the fight" shows those as the scene opens and "Your choice" shows the answer's on top. Only numbers that moved are listed; nothing moved, no window. The loop: the old number held 0.5 s, moving 1 s, the new held 1 s, four times (10 s), top right, over any screen, never taking clicks. Act three has no scenes, so no window there | `run.rs` `stat_pop_ui`, `story/play.rs` `after_fight`; tests `a_corner_window_shows_the_storys_numbers_moving`, `the_window_shows_what_the_fight_did_as_its_scene_opens` | done |
| R55.2 | finding | T53's pad focus showed on the page | The page redrew the story menu only on a change of screen, and the fights menu only on a new pick | The core moved the focus and its test passed, but the page did not redraw, so the highlight stayed put. The page now redraws either menu when its picker or buttons change. A core test cannot see this; the browser check does not press a pad | `web/app.js` `drawUi` | done |
| R56.1 | divergence | "fly into the air at the height of two jumps ... flip over at the top, and then corkscrew down and smash the enemy headfirst" | How the flight is driven, and what head first means on a dog | The flight is its own motion in the core (`world/suplex.rs`), not the clip's root channel, which carries only forward and up. Whole-body tilt about the hips is new on the hero and enemies, drawn by `scene.rs`. The somersault is backward (a suplex). Head first means the body's hips-to-head line pointed down: 180° for a person, 123° nose-down for the drill's dog. The hero takes no stagger in flight, or a hit would strand both bodies. The drill is won a second after the smash, not after the last press | `world/suplex.rs`, `grab.suplex` in `data/combat.json`; tests `the_air_suplex_*`, `a_body_is_tipped_head_down_by_its_shape`, `a_tilted_body_turns_whole_about_its_hips` | done |
| R56.2 | finding | The suplex clip played | Frames from the page showed `fall` through the whole flight | The locomotion code overwrote the suplex clip every tick; the core tests checked the motion, not the clip. Fixed with a test row. The same code overwrote the grab clip and all three ground throw clips with `idle` from the next tick (checked 2026-12-02; fixed with a test and a break row: the locomotion clip waits while a body is held or a throw plays). At the apex the body swings about a metre off the hero, the hold distance turned with the flip; may want shortening in a feel round | `world.rs` locomotion | open |
| R57.1 | divergence | "a menu in the start menu during gameplay that shows you how to do each move ... with videos" | Where the videos are filmed, and what is listed | Each video is filmed in the move's own training drill, played by the core pressing its steps, with the HUD hidden and a closer side camera; ground strings reuse the first drill with their own presses. Jump, sprint, lock and cycle are left out (the fights menu shows them). Videos are not hash-stamped, so after a re-record a returning player may see the old one for up to ten minutes | `game/moves.rs`, `data/movelist.json`, `tools/move_videos.py`; tests in `tests/moves.rs` | done |
| R57.2 | finding | Firefox reload in the browser check (R47.3) | A video still downloading as the check reloaded | Leaving Moves drops the video's source so the download stops; Firefox then passed three runs in a row | `web/app.js` | done |
| R58.1 | divergence | "a menu that allows you to forcibly pair your controller" | When pairing starts, and where it is kept | Pairing waits only after "Pair a controller" is pressed, so a pad can move through the screen without pairing itself; it is kept in the save (version 4), since no settings store exists | `crates/core/src/game/pads.rs`, `crates/core/src/save.rs` | done |
| R58.2 | finding | Three planted breaks had rotted (their text appeared twice or not at all): a scout breaks to two lights, a drill is never won, a leap strikes only once | Proofs that proved nothing; and one more, the story runs into the drills, was missed, since T33 ends World 2 at the lamp room so the menu opens either way | Each find made unique again; `the_training_branch_leaves_arena_3` now also checks the pick stays off T1; all four caught | `tests/breaks.json`, `crates/core/src/game.rs` | done |
| R58.3 | finding | A saved pairing after a reload | Browsers list no controller until a button is pressed, so the screen says the paired controller is not connected until you press one of its buttons | Left as is: true, if odd | `data/text.json` pads.lost | open |
| R60.1 | divergence | The kit's rules win over the game's for act four (kit "Rules for this work") | They add a branch that is never pushed or deployed, no scene between waves, and the story's words untouched | Built on branch `act4` in its own worktree; nothing pushed, deployed or published; `data/story/*.json` untouched | | done |
| R60.2 | divergence | `an_arena_without_waves_plays_as_before` compares "the harness bytes" (kit step 1) | The text harness was not restored after T41 (R41.5), so there are no harness bytes to compare | The test plays each of the 79 fights before act four for 1500 ticks of scripted presses and folds every tick (hero, bodies, bolts, by the fields that existed before act four) into an FNV-1a fingerprint; the fingerprints were printed at 6d18941, before any act-four code, into `crates/core/tests/fixtures/before_waves.json`. It compares this build with the one before, not with itself. When main's R56.2 grab clip fix (fe7c059) was merged into the branch, 19 fights that grab or throw changed, as they did on main alone; the fingerprints were printed again on main at fe7c059, with no act-four code, so the test still compares with a build without act four | `crates/core/tests/waves.rs` | done |
| R60.3 | divergence | "An arena's spawn list becomes a list of waves" | Every arena names `spawn`; tests and the fights menu read it | `spawn` stays the first wave and a new `waves` lists the waves after it; arenas without `waves` take the old path (the world's wave list is empty and `wave_step` returns at once). The fight is won only when no wave waits | `game::ArenaSpec::waves`, `world/waves.rs` | done |
| R60.4 | finding | A later wave arrives at its arena's positions | With the hero at the floor's edge, bodies 7 m from the middle could land more than 16 m away: out of lock range and past their trees' idle distance (18 m), so neither side moved. The scripted player stood in Arena 24 until 9000 ticks ran out | Each wave after the first arrives at its offsets round the hero, wherever the hero stands, inside the floor and facing the hero | `world/waves.rs` `wave_step` | done |
| R60.5 | finding | The kneel per wave (kit step 2) needs new code | The rule "the last enemy still fighting kneels" already gives it: while a wave fights, its bodies are the only ones up | No change to the kneel; the tests show it per wave, and that a spare (merciful) or a finish (brutal) calls the next wave | `the_last_enemy_of_each_wave_kneels`, `sparing_a_waves_last_enemy_calls_the_next_wave` | done |
| R60.6 | divergence | The drifter's swoop as clip root motion | The page lifts a body by its clip's root height, so a swoop keyed in the clip and kept in the core would be drawn twice as deep | The core keeps the drifter's height: its hover (`flies.hover_mm` 3000), and through the lunge a dip curve in combat.json (`flies.swoop`, to 2300 mm below the hover at the bite, so 700 mm up). Its clip carries it forward as the dog's lunge does. It bites only within 1.5 m of the hero's height (`bite_mm`), and T54's rule reaches 1 m over it (`reach_up_mm.drifter`) | `world.rs` `FlySpec` | done |
| R60.7 | divergence | "Any hit in the air drops it to the ground, stunned" | Which hits, and how long | Any hit while it is off the ground (hovering, swooping or rising again, not already falling) drops it; it lies stunned 150 ticks from the landing (`grounded_ticks`), then rises at 2.5 m/s. A parry stuns it in the air and it sinks | `an_air_hit_drops_a_drifter_stunned` | done |
| R60.8 | divergence | The hush's field "halves the fauna's stagger" | Strings are mostly lights of stagger 1 | In the field a move's stagger is cut to 50% (`stagger_pct`), rounding down, so a light adds nothing to a guard and a heavy 1: a brute's guard all but holds, as the kit says. The sprint and the Dash Strike go at 50% (`slow_pct`). The hush's health (80) and flee speed (3 m/s) are mine: the kit names none | `the_hush_field_slows_the_dash_and_halves_stagger` | done |
| R60.9 | divergence | "A thrown body or a dive breaks the field" | Which throw, which dive | A thrown body landing inside the field, a body thrown into the hush itself, or the dive kick striking a body inside the field breaks it for 360 ticks; while broken the hush cannot flee (its flee becomes standing still). The dive's break has no test of its own | `a_thrown_body_breaks_the_hush_field` | open |
| R60.10 | divergence | The swarm's mother as one body in three phases | Each phase reuses another body's code (the keeper's chain, the burrower's dig), and waves already come between fights' bodies | The mother is three kinds on one model (`swarm_mother`, `swarm_mother_dig`, `swarm_mother_rear`), each the only body of its wave. Beaten in phases 1 and 2 she goes under (`retreats`: no kneel, no spare, no finish, neither measure counts), and the next wave comes. So her health is three bars (500, 400, 450), not one | `the_mother_moves_through_three_phases_in_order` | done |
| R60.11 | divergence | Phase 3: "its guard breaks only to hits in the air" | Ground blows and parries would still add strain | Her guard (5) takes strain only from the hero's air moves; ground blows land their damage but only shake her, and a parry turns her strike aside without straining her guard. The parry's part has no test of its own | `the_reared_mother_breaks_only_to_air_hits` | open |
| R60.12 | divergence | CS-Q48 A: she kneels, can't be spared, dies by the finisher | The finisher is the Light Keeper's, keyed for the beast's skeleton | The mother is built on the beast's skeleton (as the keeper is), so the keeper's finisher and its clip play on her as they are; reared, she leans back 18 degrees (`rear_deg`) | `the_mother_kneels_and_cannot_be_spared` | done |
| R60.13 | divergence | Arenas 22 to 30 come after the drills (kit step 5) | The menus number a fight by its place in the list, so Arena 22 would show as 80 | Each act-four arena carries its `number` (22 to 30) for the map and the list. World 9's fights open in turn from Arena 21 (`from: arena21`), as World 1's and 2's do; act three's routes keep their own rule | `the_fights_menu_lists_act_four_once_reached` | done |
| R60.14 | divergence | The kit's counts are drafts to tune with the bot | With the counts as drafted, the scripted player lost Arenas 24, 26, 27, 28, 29 and 30 with the tool or the staff | Tuned to: one attacker at a time in every act-four arena; Arena 24's second wave without its reef whelps (2 tide casters) and its third with 1 drifter; Arena 27's first wave 1 burrower, its second 1 mudfish; Arena 28's first wave 3 ember dogs, its second 1 hush and 1 hollow stalker, its third 1 drifter, its fourth 1 hush and 3 ash pups (no burrower); Arena 29's first wave the old beast and the hush (no drifters), and its lamp warden and brood mother in waves of their own. The reared mother: health 450, bite 10. Margins stay thin (Arena 28 ends at 12 health with the tool) as R51.3 found before | `bot_clears_each_arena`, `bot_clears_each_arena_with_the_staff`; `bot_report` (ignored) prints each act-four fight's health left and what hurt it | open |
| R60.15 | divergence | The scripted player wins every arena as it was | It had no answer to a body overhead or a guard only the air breaks | It now walks under a hovering drifter, jumps and presses light (a parry of the swoop was tried and taken out, R60.20); takes a hush first in act four, as a caster; and against the reared mother jumps and strikes from the air while she is not mid-chain | `game.rs` tests, `bot_play` | done |
| R60.16 | divergence | The test `the_story_is_split_into_worlds` asserted there is no World 9 | Act four is World 9 | It now asserts World 9 opens at Arena 22 and there is no World 10; `the_story_menu_picks_briefs_and_keeps_the_best_grade` counts 88 fights in the save, not 79, and `data_files_load` counts act three as worlds 3 to 8 | | done |
| R60.17 | divergence | GLOSSARY's Spare: "the last enemy of a fight" | Every wave's last kneels now | It reads "the last enemy of a fight, or of a wave"; new entries Drifter, Hush, Swarm's mother, Wave. The Swarm's mother's entry names "the last fight of act four", not Arena 30, as a number in the glossary must come from the core | `GLOSSARY.md` | done |
| R60.18 | finding | Planted breaks after act four's edits | Six older rows' text no longer matched (a light adds two strain, a parry puts no strain, a leap strikes only once, a beaten keeper dies at once, the Meteor Kick, the suplex's head-down body) | Their find text follows the new code; each still breaks its behaviour | `tests/breaks.json` | done |
| R60.19 | worklist | Arena names, chapter names and intro lines for Arenas 22 to 30 | Strings I wrote as placeholders (kit rule 5, ST-Q74 A) | Listed below under act four for Sam to read; Astra rewrites them later. Named in the journal's stop-A entry (2026-12-02-act4-ready) | | person |
| R60.20 | finding | The scripted player needs to parry a drifter's swoop | Its planted break (the bot leaves the swoop unparried) was missed: the bot wins every arena without it | The parry for drifters came out of the bot; the break now plants "the bot never jumps to a drifter overhead", which is caught | `tests/breaks.json` | done |
| R60.21 | divergence | The browser check must see a wave arrive after the first is cleared | The check has no fighting bot, and clearing 7 bodies by scripted keys is not reliable | With `?playtest`, the pause card of a fight with a wave still to come offers "Playtest: clear this wave", which fells this wave at once; the check uses it, and so can Sam to reach Arena 30's later phases quickly. The fight shows "Wave n of m" top right; the probe carries `wave`. The sandbox spawns a drifter and a hush | `the_hud_counts_the_waves`; `tests/browser/interactions.py` | done |
| R64.1 | divergence | B1: port `Interlude`, `has_interlude`, `choose_interlude`, `apply_interlude` with story-lab's tests | Story-lab's test counts the walk's states (9) and the variables each interlude plays from; the game had no walk (T41 left it in story-lab) | The walk was ported too, from story-lab's `check.rs` at 686b55c line for line (`Problem`, `Walk`, `fight_values`, `combos`, `fires`, `apply`, `walk`, `speakers_alive`); its checks 3 to 5 (variables, canon, actions) and `presence` stay in story-lab, so the game's test checks the walk's own problems (checks 1, 2 and the path part of 4) and leaves out story-lab's presence test and the check-3-to-5 halves of its report test. Credited in the module headers, as T41's port is | `crates/core/src/story/check.rs`; `interludes_play_as_story_lab_worked_them`, `the_walk_reports_a_missing_or_unreached_interlude` | done |
| R64.2 | divergence | B2: the kit's data replaces `data/story/` whole | The manifest also hashes `../act3_text.json` | Kept at `data/act3_text.json`, which is `../act3_text.json` from `data/story/`, so the manifest's path works unchanged; the playthroughs stay at `crates/core/tests/fixtures/story_playthroughs.json` as before. No story file was hand-edited | `story_files_match_the_kit_manifest` (5 files, commit 686b55c) | done |
| R64.3 | finding | B3: the playthroughs' endings | They match the kit: the_one_who_knows 696, someone_awake 130, after_the_waking 127, not_alone 26, nothing_kneels 21. Their interludes are lopsided: alone_at_the_light 929, survivor 61, hollow_city 4, stay_and_clear 3, leave_together 2, shared_shore 1, so four act-three routes are walked by 10 of the 1,000 random runs (story-lab's random player answers at random; a player who aims for a route reaches it) | Nothing changed; for story-lab | `story_replays_every_story_lab_playthrough` | done |
| R64.4 | divergence | B5: save version 5 holds "the ten variables by name, act-four progress, and the interlude played" | Act-four progress is the run's `next` (21 to 29 for Arenas 22 to 30), so no new field is needed for it; act two's ending was the run's `ending` | `interlude` is new; `ending` is act four's now. Version 4 to 5 moves an old `ending` to `interlude` and applies that interlude's effects to the saved variables (the route, and lean, evacuees and remnant folded), reading the shipped story from `save.rs`, and names all ten variables. Listed in `DROPPED` (story, 5). A version 3 or 4 save at act two's ending loads into act three where it was; act three's routes need `interlude` | `crates/core/src/save.rs` `migrate`; `a_save_from_before_act_four_loads_into_act_three`; `tests/saves/v5-act4.json` | done |
| R64.5 | divergence | B4: the interlude plays "the way act two's ending plays today" | That screen's heading said "The end", and the story menu after it "The story has ended", though the story now goes on | The interlude's heading is "The end of act two" and the story menu's label "Act two has ended · <its name>"; "The end" and "The story has ended" are kept for act four's ending. Act two's six ending names (`ending.<id>`) name the interludes unchanged | `run.rs` `ending_ui`, `journal_ui`; `act_three_follows_the_interlude` | done |
| R64.6 | divergence | The story menu's "If the story ended now" and the corner window's heading (T44, T55) named the ending the variables give | Act four's endings read allies and truth, which only act four moves, so before Arena 21 they would name an act-four ending from nothing | Before Arena 21's interlude has played they name the interlude (act two's ending) the variables would give, as before; after it, act four's ending (`heading_id`) | `run.rs` `heading_id`; `the_story_menu_shows_where_the_story_stands` | done |
| R64.7 | divergence | The corner window after an answer shows what the answer did (T55) | After Arena 21 the variables also carry the interlude's fold (the route, lean, evacuees, remnant), which no answer chose | The window shows the change up to the answer only: `play::after_answer`, the game's own addition beside T55's `after_fight`, plays the mission over the story without its interludes | `crates/core/src/story/play.rs`; `act_three_follows_the_interlude` | done |
| R64.8 | divergence | After act three's epilogue the story menu said "Act three is done" and offered no fight | Act four follows the epilogue | It offers Arena 22 with "Act four: Back to the outer wall · Fight 1 of 9" under its name; `act3.done` is no longer shown | `act_four_follows_the_epilogue` | done |
| R64.9 | finding | Act four's five endings have no drawn shots | `data/cutscenes.json` keys the six act-two endings' shots (T47); the kit brings no pictures | An act-four ending plays its lines over the arena with no shot, as a scene does. New TikZ shots for the five would be a later piece of work | `run.rs` `shot_now` | open |
| R64.10 | divergence | CS-Q47 A: the skins and the staff stay earned at the interlude of the same name | The playtest button reached the story's endings, which are act four's now | An interlude played is reached (kept in the save's `endings`), as is act four's ending; the playtest button reaches all eleven, so every skin and the staff still open | `act_three_follows_the_interlude`, `the_playtest_button_opens_everything_only_when_asked_for` | done |
| R64.11 | divergence | Tests the kit's story changed | Seven older tests named act two's endings as the run's `ending`, counted the old story, or played a story fight by clearing its bodies | They follow the kit: the counts (10, 30, 113, 6 interludes, 5 endings; 5 manifest files), act three keyed by `interlude`, the cutscene by `INTERLUDE`, act three's titles and lines as Astra wrote them, the playtest's 11 endings; the story-fight helper also clears the waves still to come (act four fights in waves). `the_epilogue_follows_the_last_fight` no longer asserts "Act three is done" (R64.8) | `crates/core/tests/story.rs`, `story_run.rs`, `look.rs` | done |
| R64.12 | worklist | B7 and B4: strings I wrote for act four's story | Where you stand in act four, the five ending names, the interlude's heading and label (kit: "in words you draft") | Listed below under act four's story; named in the journal's entry 2026-12-03-act4-story-ready | | person |
| R64.13 | finding | Story lines that fail a game test | The new story's lines with "!" are the same 14 as before (allowed by CS-Q37, R41.2): arena2.won.wait, arena2.lost.dell, arena3.spared, arena6.won.pim, arena6.won.route, arena7.won.dell, arena7.lost.dell, arena8.won.stragglers, arena8.won.convoy, arena8.lost.stragglers, arena12.convoy_pim, arena12.convoy, arena15.lost.tamsin_lost, and leave_together (now an interlude). No act-three or act-four line fails a test | Nothing edited (kit rule 5) | `no_text_uses_a_phrase_the_tone_file_rules_out` | done |
| R66.1 | divergence | How a fight's uniqueness is scored (T66) | Sam asked for a way to score a fight's uniqueness against its peers | `tools/fight_score.py`: each enemy gets one role read from `combat.json` (boss, flier, field, ranged, digger, guarded, bruiser, pack); a fight (every wave) becomes its role shares, body shares and size (count, total health, waves); distance 0.5 L1(roles) + 0.25 L1(bodies) + 0.5 mean size difference; uniqueness is the distance to the nearest other fight of the same act, an act's variety their mean; cohesion is the role entropy in bits, muddled above 1.6 bits or at four roles. The weights are mine, chosen so the role mix counts most | `tools/fight_score.py` | done |
| R66.2 | finding | Arenas 9 and 11 were near twins | The score put them 0.037 apart, the closest pair in acts one and two: a guarded big body, two scouts and a caster | Arena 11's two scouts became two drifters; Arena 9 keeps its scouts, which its story scene names | `data/arenas.json` | done |
| R66.3 | divergence | The swaps keep the enemies the story names | Sam's scene words name some enemies in the plural and are not edited: the dogs (Arena 4), the scouts (Arenas 9 and 18), the pups (Arenas 5 and 17), scouts and casters (Arena 18) | The plan keeps at least two of each (`KEEP` in `tools/fight_score.py`), which ruled out Arena 9's and Arena 17's best swaps | `tools/fight_score.py` | done |
| R66.4 | finding | Arena 13 with a drifter for its two dogs was lost by the scripted player | That swap raised act two's variety most (0.739 to 0.963), but the bot lost by 3 health with the beast on 78 | The drifter takes the mudfish's place instead (the beast, two dogs and a drifter): act two's variety 0.866, the same total health, and the bot wins | `data/arenas.json`, `drifters_fly_in_four_fights_of_acts_one_and_two` | done |
| R66.5 | divergence | Arena 4 was Sam's: four dogs and a large dog (2026-11-18) | T66 asks for drifters in act one | One dog is now a drifter, the first in the game; its intro teaches it (any hit in the air brings it down). The fingerprints of Arenas 4, 11, 13 and 18 were printed again, and no other fight's moved | `crates/core/tests/fixtures/before_waves.json` | done |
| R66.6 | finding | Arena 22's intro meets the drifter as new | "Something with skin between its arms hangs over them" was written when act four had the first drifter; now Arena 4 does | Rewritten as a draft (T72) to meet the drifter as known from Arena 4; still Astra's to rewrite with the rest of the arena words (R60.19, ST-Q74 A) | `data/text.json` arena22.c2 | done |
| R66.7 | finding | Act three scores low and act four muddled | Act three's variety is 0.295, with near twins (act3_light_1 and act3_out_1 0.028 apart); six of act four's nine fights are muddled (four roles or more) | Not changed: T66 asked for acts one and two. Reported in the journal for Sam. T72: both were the score's own, not the fights' (R72.1): within its route act three's variety is 1.109, and no wave of act four is muddled | `tools/fight_score.py` | done |
| R68.1 | finding | A beast in the air can end the Updraft string with the air suplex, as a launched body can (T44, T56) | Two things stopped it. Only a throw lifts a beast (T31), so it is in the air from the toss up and still marked thrown (`thrown = Up`) until it lands, and the air grab took no thrown body. And the toss up sends it higher than a launch (3.5 m against 3 m), so through the string it hangs about 2.1 m over the hero: the string's air strikes reach 2 m × its size (2.3 m for the beast) and land, but the air grab reaches only 1.6 m (`grab.air_reach_up_mm`). A dummy tossed up instead of launched could not be suplexed either | The air grab also takes a body flying from a toss up, and takes it out of the throw; the grab that ends the Updraft string reaches as high as the string's strikes did. A plain air grab keeps its 1.6 m. The launcher still never lifts a standing beast | `grab.rs` `grabbable`; `a_beast_tossed_up_is_air_suplexed`, `a_plain_air_grab_keeps_its_reach` | done |
| R68.2 | divergence | Each throw gets its own lockout on the body it threw (T68) | Whether the lockout blocks the grab or the throw, how it shows, and its numbers were mine to choose | The grab still takes the body; the locked throw's press is refused (event `refused`) and the hold goes on, so another throw can be used. The light throw is locked 300 ticks (5 s), the slam 420 (7 s), the toss up 540 (9 s), each counting down in the air too (`grab.lockout`). Grab, throw, Dash Strike, grab took about 120 ticks in Arena 8's scripted presses, so one throw cannot loop a body; three throws in turn come round to the first after about 360 ticks, after the light throw's 300, so a loop is still possible but takes all three throws in order and the toss up's relaunch timer (240, on the ground). A fight is not hindered: the scripted player clears every arena unchanged. While a held body has a throw locked, the HUD says which, by its button (`hud.locked`). No sound: audio.json has no refusal sound, and CS-2 keeps the miss sound for a swing | `grab.rs`; `each_throw_locks_itself_out_for_its_own_while`, `a_locked_throw_is_refused_and_another_works`, `the_hud_names_the_throws_locked_out_on_the_body_held` | done |
| R68.3 | divergence | The new air string: heavy, heavy, L1 + Square, L1 + Circle, L1 + Cross | In the air L1 + Square is the Whirlwind Strike, L1 + Circle the air kick, L1 + Cross the dive kick (glyphs.json). The string is the Waterspout (`air_combos`), its end the dive kick: the dive strikes the airborne body and hurls it down as a thrown body (`Throw::Sling`) at the nearest other body below it within 10 m across (`grab.sling.range_mm`), aimed 0.7 m over it; the two strike as thrown bodies do (both take the impact, 18; the struck one takes guard strain), then both spring up two of the hero's jumps (6.4 m, `rise_jumps`, the same height as the air suplex's rise) with their relaunch timers set (T21), to be struck again | Edge cases: with no other body it goes straight down, takes 20 where it lands (`grab.sling.damage`) and springs up alone; a body the Waterspout hurled is locked out of it for 900 ticks (`grab.lockout.waterspout`), so the same pair cannot be thrown up again and again (the dive then drives it down as the dive kick does); the dive's own hit is 20 (30 in the air, CS-4). Stamina: 1200 + 1200 + 3000 + 800 + 1200 = 7400 of 10000. Every hit is told four ways in its tick (CS-2): the dive through `land`, each impact and the lone landing through `throw_hurt`. A beast: the struck body is already in the air, so it can only be one a throw lifted; a standing beast it strikes is thrown up too, as a body struck by a thrown body (a throw lifts a beast; the launcher still does not) | `world/sling.rs`, `the_waterspout_hurls_the_body_onto_the_nearest`, `the_waterspout_alone_springs_up_one_body`, `the_waterspout_does_not_hurl_a_locked_body` | done |
| R68.4 | divergence | The Whirlwind Strike in the air would carry the Waterspout on | It is a ground ability: a hit in the air did not hold the hero up, so the hero fell to the ground before the air kick | A Whirlwind Strike in the air that carries on an air string's presses (here after air heavy, air heavy) plays `air_whirl`: the whirl's numbers as an air move, which holds the hero up. Any other Whirlwind Strike in the air plays the whirl as before (the fingerprints press one in the air every second). The dive's flight now follows any move with `dive_mm_s`, not the name "dive" | `world.rs` `air_string_carries`; break rows | done |
| R68.5 | finding | The fingerprint test would show only what T68 meant to change | Only Arena 8 moved. Its scripted presses grab the stalker and throw it (tick 540), then grab it again at tick 655, inside the light throw's lockout: the light press is refused and the heavy press at 670 slams it instead. Every other fight's fingerprint is as recorded | Arena 8's fingerprint printed again, alone; the test's comment says why | `crates/core/tests/fixtures/before_waves.json`, `an_arena_without_waves_plays_as_before` | done |
| R68.6 | finding | The air kick's hop is the air kick's | In `hits`, any move with `hop_mm` (the air kick, but also the dive kick and the Meteor Kick) bumps every airborne body it strikes up a little and lets it hang for 90 ticks; so a body the dive kick strikes is driven down and at once bumped up and floats, and the Meteor Kick's body floats as it flies | Not changed (it would move fingerprints and feel); the Waterspout's hurled body is left out of the bump | `world.rs` `hits` | open |
| R69.1 | divergence | The Dash Strike, heavy, light, launcher as a string | Ability moves cleared the string's presses, so no string could start with one | A string whose first press is an ability (the Dash Strike or the Whirlwind Strike, by its move's name) counts its presses from that ability (`combo.opened`), alongside the string's own presses, which stay as they were; it is dropped by a press that does not carry it on, at the string's end, or after the usual pause. The Comet's light is the Spin Slash; its launcher sends a stunned or downed body flying as the Meteor Kick does (the same code: a thrown body, the toss's damage where it lands) | `world.rs` `opens_with_ability`; `the_comet_sends_the_body_flying_once` | done |
| R69.2 | divergence | Whether the Comet lifts a beast, and whether it reopens the loop | Its last press is the launcher's | A standing beast catches it as it catches the launcher, so only a throw lifts a beast still. The send-off sets and obeys the light throw's lockout (300 ticks): grab, throw, Dash Strike string cannot send the same body off again sooner, and on a locked or unstunned body the Comet only strikes | `a_beast_catches_the_comet_and_the_geyser`, `the_comet_sends_the_body_flying_once` | done |
| R70.1 | divergence | The Geyser's height, beasts, the relaunch timer, stamina and loops | The launcher lifts 3 m (`stun.launch_mm`), the toss up 3.5 m, the hero jumps 3.2 m | The Geyser lifts two of the hero's jumps (6.4 m, `launch_jumps: 2`), the air suplex's rise: well over the launcher, and the body falls back through the hero's jump height, where an air string meets it. It is a launcher: it lifts only a stunned body, not while its relaunch timer runs (it sets it, 240 on the ground), and a standing beast catches it. Each of its two Whirlwind Strikes spends 3000 stamina, as any ability does (CS-3), so it can be done about once from full. It opens no loop: the relaunch timer stops a second Geyser or launcher on the same body until it has been on the ground 240 ticks, and the toss up waits on the same timer | `the_geyser_lifts_two_jumps_straight_up`, `a_beast_catches_the_comet_and_the_geyser` | done |
| R68.7 | finding | Planted breaks after T68 to T70's edits | Eight older rows' text no longer matched my changed lines (a finisher ignored, the second-to-last finisher, three air-grab rows, the beast's catch, two Meteor rows); five rows were already rotted at 4ee8451, before this work: "round 1: locomotion cuts the hurt clip", "T41: a save loads as nothing", "T44: the state heads for the first ending", "T47: one shot for the whole ending", "T55: no window after an answer" | The eight follow the new code and each still breaks its behaviour; the five older ones are left as they were for the session that owns them | `tests/breaks.json` | open |
| R71.1 | divergence | Five drills for T68 to T70 (T71), placed with the training drills | The fingerprint test plays every fight up to `drill_staff` by its index | The drills (Comet, Geyser, Waterspout, Air Suplex on a beast, Change your throw) go after Arena 30, so no earlier fight's index moves; they are T37 to T41 on the training map's top row. The Waterspout drill opens with an air light 18 ticks after the jump (asked at once, the hero rose past the dummy and the Whirlwind Strike's prompt never came), and asks for the air kick as `kick`: the `air_kick` prompt waits until the two are level within 1.2 m, and after the air whirl they are 1.3 m apart. The Comet and the Geyser's videos are filmed in the strings' scene as the other ground strings are; the Moves screen gains Change your throw and Air Suplex on a beast | `data/arenas.json`; `the_new_drills_are_won_by_their_prompts` | done |
| R71.2 | finding | The new strings with every weapon | A weapon's strings replace the tool's (T51), so with the staff there is no Comet or Geyser | Left as T51 has it; open in case Sam wants them on the staff too | `combat.json` `weapons` | open |
| R71.3 | worklist | Names and lines for T68 to T71 | I named the strings Comet (after the Meteor), Geyser and Waterspout (after the Undertow and Riptide), and wrote their lines, the drills' lines, the HUD line and two Moves entries | Listed below under T68 to T71; named in the journal's T68 to T73 entry | | person |
| R72.1 | divergence | The fight score's peers and cohesion, corrected (T72) | R66.7 flagged act three (variety 0.295) and act four (6 of 9 muddled). A run plays one act-three route of three or four fights, so the other 18 are never its peers; act four's waves come one after another, so judging all its waves as one crowd counts roles you never face at once | `tools/fight_score.py`: an act-three fight's peers are its route's fights (`data/act3.json`); a fight is muddled when one of its waves is (over 1.6 bits or four roles), and the report also gives the whole fight's bits. Act three 0.295 -> 1.109; act four muddled 6 -> 0 of 9; acts one and two unchanged (0.721, 0.866) | `tools/fight_score.py` `score`, `routes`, `wave_cohesion` | done |
| R72.2 | worklist | The shared-shore route is the weakest of act three | Shore 1 (two young beasts and a caster) and shore 2 (a stalker and two young beasts) are 0.597 apart; the route's variety is 0.858, the others 0.98 to 1.46. Act three has no flier at all | Proposed, not applied: shore 2's two young beasts become two drifters (variety 0.858 -> 1.079, health 660 -> 540, nothing muddled), with its lines c2 and c3 rewritten. Sam chose it (CS-Q51 A, T73): shore 2 is the stalker and two drifters, its lines c2 and c3 rewritten (listed below); route 0.858 -> 1.079. Its fingerprint is printed again after T68 to T71 merge | `data/arenas.json` act3_shore_2 | done |
| R74.1 | divergence | The cutscene kit needs the Arena 22 patch (T74) | The kit's beats and arrivals are written against story-lab 8d993f5, whose Arena 22 scenes were rewritten after the act-four kit the game had (686b55c) | `data/story/story.json` and its MANIFEST copied from story-lab's act-four handoff at 8d993f5, not edited; Arena 22's first line is now "The dogs on the wall road are following the same direction ..."; two browser checks and one story_run test now expect it | `crates/core/tests/story.rs` `story_files_match_the_kit_manifest` | done |
| R74.2 | divergence | With cutscenes on, the story menu is skipped after act two's ending and after act three's epilogue (T74) | Before, the interlude and route opening ended on the story menu, and so did the epilogue. The kit puts a route edge right after each: from `arena21_interlude` to the route's first fight, and from the route's last fight to Arena 22 | Read to the end or skipped, those cutscenes go straight into the next arena's introduction, as every other cutscene does. The story menu still opens from the menu, and its Play resumes a pending cutscene | `crates/core/src/game/run.rs` `ending_tick`; `bridge.rs` `end_bridge` | done |
| R74.3 | worklist | Which arena introductions lose their first line after a cutscene (T74) | The kit says to drop the introduction's place line where the arrival already says it, and keep the gameplay instruction. Which line repeats is a reading, not a rule the core can work out | 36 arenas drop line 0 when reached through a cutscene (arena4 to 17, 19, 20, 23 to 29, and in act three light_fish, light_2, hollow_1 to 3, ferry_2, ferry_fish, ferry_3, shore_fish, out_1, out_fish, out_2, out_3). Kept whole: arena2, 3, 18, 21, 30, light_1, light_3, clear_1 to 3, ferry_1, shore_1 to 3, where the first line brings in someone or something the next line needs. From the fights menu every introduction stays whole. Sam reads the list | `data/transitions/intro.json`; `game.rs` `begin_arena`, `bridge.rs` `intro_lines` | person |
| R74.4 | finding | The kit names enemies the game no longer has in two arrivals (T74) | Arena 11's arrival says "a heavy brute and two scouts", but Arena 11 has had drifters there since T66 (R66.3). act3_shore_2's arrival says "a stalker and two young beasts", but it has been a stalker and two drifters since T73 (CS-Q51 A) | Reported, not fixed: the kit's rule is its lines word for word, and only story-lab may change them | `data/transitions/cutscenes.json` (story-lab's) | open |
| R74.5 | divergence | Six older story tests run with cutscenes off (T74) | They walk the story menu from screen to screen, and a cutscene now sits where they expected the next screen | `g.bridges_on = false` in a_story_scene_plays_its_lines_then_its_answers, a_lost_story_mission_goes_on, act_three_follows_the_ending, the_epilogue_follows_the_last_fight, act_four_follows_the_epilogue, act_three_follows_the_interlude. The kit's own tests cover the same paths with cutscenes on, and a_cutscene_changes_no_story_variable shows on and off reach the same story | `crates/core/tests/story_run.rs`, `crates/core/tests/cutscenes.rs` | done |
| R74.6 | divergence | The cutscene kit's rules win over this project's for T74 | The kit's README says: its own branch, never pushed or deployed; its lines and pictures word for word; no cutscene in a fight; story state applies once; the core decides | Branch `cutscenes`, not pushed or deployed. A kit line that fails a game test is reported, not fixed (none did: the glossary and tone tests scan `data/transitions/`, and its 428 lines pass) | the kit's README; `crates/core/tests/cutscenes.rs` | done |
| R74.7 | finding | A planted break that writes a variable the story does not declare goes unseen (T74) | The first break for a_cutscene_changes_no_story_variable added an undeclared variable on ending a cutscene. The test still passed: the story rebuilds the variables from the ones it declares at the next answer, so a stray one disappears | The break now raises `mercy`, a declared variable, and is caught. A cutscene writing a declared variable is the case that matters | `tests/breaks.json` | done |
| R74.8 | finding | Enter did not read a cutscene on (T74) | The browser check's keyboard flow stopped on the first still: the core took Enter as "go on" only on the talk and ending screens | `key` takes Enter on the cutscene screen too; test enter_reads_a_cutscene_on, break proven | `crates/core/src/game.rs` `key` | done |
| R74.9 | finding | The iPhone profile stops at the act-four fights tab (T74) | Run with `webkit-iphone`, the browser check fails before the cutscene checks, at T60's click on "Act four: Into the centre": the tab is off screen at 393 px. It is not in the default engines, and the cutscene part passes on the iPhone profile when run alone (tap through, every line inside the window) | Not changed in this branch. The world tabs at phone width are Sam's call | `tests/browser/interactions.py` T60 flow | open |
| R74.10 | finding | On a phone the cutscene says "Left click: Go on" (T74) | The cutscene's prompt names the keyboard and mouse buttons, as the endings' does; a tap on the line goes on, but nothing says so on a touch screen | Not changed: the same prompt as the endings, which already say it | `bridge.rs` `bridge_ui` "next" | open |
| R77.1 | finding | `the_new_drills_are_won_by_their_prompts` showed the drills work | It fed the core each prompt's action bits, never the keys a prompt names, so it could not see a prompt that names no key or a key that does nothing | `crates/core/tests/drills.rs` plays the eight drills by reading each prompt's button text and pressing those keys or pad buttons through `Game::key`, `Game::pad` and `Game::frame`, in three styles (quick taps with chords pressed together; steady; slow, holding each press 0.4 s) | `the_drills_from_the_meteor_on_are_won_by_the_keys_their_prompts_name` | done |
| R77.2 | finding | Every action a drill asks for has a button name | The Meteor Kick and the Waterspout had none on any device, so their prompts showed the raw words "meteor_kick" and "waterspout" and a person could not tell what to press | `data/glyphs.json`: the Meteor Kick is Q + E, L1 + Circle, LB + B; the Waterspout Q + Space, L1 + Cross, LB + A (the same buttons as the kick and the dive kick, which they are) | test above | done |
| R77.3 | finding | A grab prompt is done by its press | A grab by the modifier (Q, L1, LB) happens when it is let go within 12 ticks (0.2 s). The press answered the prompt and the step counted as done, but a Q held longer grabbed nothing, so the Air Suplex on a beast and Change your throw started their chains again for ever, with no word why | `crates/core/src/tutorial.rs`: the press that answers a grab prompt grabs at once, as every other prompted move is performed by its press, and its release is not a second tap. Grab Tap's drill, which teaches the tap, is unchanged | test above | done |
| R77.4 | finding | Lock-on off is a way to play the drills | Lock-on is on by default; pressing Middle click, I, R1 or R3 turns it off. Off, the Comet's Dash Strike goes straight ahead past its dummy (0.7 m to one side) and the Waterspout's air strikes miss, so both start again until you steer. Every other new drill works with it off | Not changed: steering is the game's rule with lock-on off. Asked as CS-Q61 | | open |
| R77.5 | finding | The drill texts list the presses each drill asks for | The Air Suplex's and the beast Air Suplex's lines say "Updraft, air light, air light, then grab", but both drills ask for an air light before the Updraft | Reported, not repaired (rule 12) | `drill.suplex.c1`, `drill.beast_suplex.c1` | open |
| R77.6 | finding | The browser check plays a drill | It only opened the Waterspout's drill and counted its dummies | `play_drill_by_its_prompts` in `tests/browser/interactions.py` plays it to the end in the browser by the button text each prompt shows, and checks the Waterspout's prompt says Q + Space | | done |
| R77.7 | finding | Each branch's check passes on its own | One journal serves branches `cutscenes` and `drills`; it cites T74 to T76, T78 and R74.x, which exist only on `cutscenes`, so `check.sh` step 8 (design journal) fails on `drills`. Steps 1 to 7 and the browser check (step 9, run alone: chromium, firefox, webkit) pass. Rows are not copied into a branch that lacks their work, and the check is not loosened | Step 8 passes once both branches are merged, or `drills` is merged into `cutscenes`. Sam decides the order (with T74's merge) | Sam asked for the deploy ("go then deploy to live asap"), so `cutscenes` then `drills` were merged into main (f7033af) | done |
| R78.1 | finding | A skin can be held by a link instead of an ending (T78, CS-Q59 A) | Sam: "a hidden character you can only get where you are a large sentient racoon". The raccoon has no ending; it is open from the start on the game loaded with `?for=raycoon` and missing from the picker on every other | `SkinSpec.link` in `data/combat.json` "skins"; the page hands `?for=` to the core (`act("for")`), which keeps only a word a skin is held by | `world.rs` `SkinSpec`, `run.rs` `skin_open`, `look_ui`; `crates/core/tests/raccoon.rs` | done |
| R78.2 | finding | The raccoon is drawn a third bigger and fights the same (CS-Q60 A) | Only the drawing grows: the moves, reach, damage and strings are the tool's, and the enemies aim as before. The camera is not moved for it | `SkinSpec.scale_pct` 133, `World.hero_scale`, used where `scene::bodies` draws the hero | `world.rs` `dress`, `scene.rs` `bodies` | done |
| R78.3 | finding | What the raccoon looks like is my reading | Built on the bulky body like the trawlerman's: grey fur, a pale belly, a black mask with pale eyes, round ears, a pale snout and black nose, dark paws, and a seven-ring tail out behind. Seen in the sandbox from the front, back and side before shipping | Sam looks at it on `?for=raycoon` | `tools/skins.py` `raccoon` | person |
| R78.4 | finding | Both links share one save in a browser | The save is kept per page address without the query, so `?for=raycoon` and the usual link read the same save. A raccoon picked on Raycoon's link is shown as the hero on the usual one (`worn_skin` falls back), and comes back on his link | none needed for his own browser | `save.rs`; the page's store in `web/app.js` | done |
| R78.5 | finding | The browser check's page break was proven by hand | `tests/breaks.json` runs cargo tests only. With `?for=` not handed to the core (`app.js`), the browser check's `raccoon_by_link` failed; restored, it passed | `tests/browser/interactions.py` `raccoon_by_link` | | done |

## Strings written by the agent

Each reader-visible string the agent wrote, with its key, for the person to read.

| Key | String |
| --- | --- |
| `text.title` | Chum and Slash |
| `text.tagline` | The wall has fallen. Get out of the city. |
| `text.start` | Click to start |
| `text.start_note` | A controller works from its first press. Sound starts after a click or a key: browsers do not let a controller start it. |
| `text.menu.prologue` | Play the prologue |
| `text.menu.sandbox` | Sandbox |
| `text.menu.controls` | Keyboard and mouse, or plug in a PlayStation or Xbox controller. |
| `text.arena1.title` | The park above the lake |
| `text.arena1.c1` | The wall fell at dawn. The Defence Force is gone, and the colony is leaving the city. |
| `text.arena1.c2` | Your utility tool is in your hand: axe, pick and blade. Fast things slow near the fauna, so everyone fights up close. |
| `text.arena1.c3` | Something bright moves between the trees. |
| `text.arena2.title` | The overlook |
| `text.arena2.c1` | A colonist lies by the path, badly hurt. |
| `text.arena2.c2` | "They hunt in threes. Hold the ability button and strike, and spin: it stops all of them at once." |
| `text.arena2.c3` | You have learned the Whirlwind Strike. |
| `text.arena3.title` | The lakeside steps |
| `text.arena3.c1` | A guard waves you down toward the water. |
| `text.arena3.c2` | "That big one is badly hurt and will not fight back. Light, heavy, light, light, heavy, then launch it." |
| `text.arena3.c3` | Finish it with that string. |
| `text.arena4.title` | The north gate |
| `text.arena4.c1` | The last carts of the colony roll toward the north gate. |
| `text.arena4.c2` | A pack has found the road: four dogs and a large one, all at once. |
| `text.arena4.c3` | Hold the gate until the carts are through. |
| `text.hud.style` | Style |
| `text.style.grade` | Style grade |
| `text.style.air` | Air time |
| `text.style.most` | Most hit at once |
| `text.style.slams` | Slams |
| `text.style.repeats` | Strings repeated |
| `text.style.bites` | Bites taken |
| `text.sandbox.title` | Sandbox |
| `text.sandbox.spawn_dog` | Spawn a dog |
| `text.sandbox.spawn_pup` | Spawn a young dog |
| `text.sandbox.spawn_big` | Spawn a large dog |
| `text.sandbox.clear` | Clear the arena |
| `text.sandbox.arena` | Go to an arena |
| `text.skip` | Hold to skip |
| `text.next` | Go on |
| `text.won` | The way is clear. |
| `text.won.last` | The prologue's four fights are done. More of the city waits. |
| `text.lost` | You fell. The fight starts again from the checkpoint. |
| `text.retry` | Try again |
| `text.continue` | Go on |
| `text.menu` | Back to the menu |
| `text.resume` | Resume |
| `text.paused` | Paused |
| `text.hint` | Press the button shown to do the move. |
| `text.strip.again` | The string broke. Start again with a light attack. |
| `text.hud.health` | Health |
| `text.hud.stamina` | Stamina |
| `text.hud.lock` | Lock-on |
| `text.action.light` | Light attack |
| `text.action.heavy` | Heavy attack |
| `text.action.launcher` | Launcher |
| `text.action.jump` | Jump |
| `text.action.whirl` | Whirlwind Strike |
| `text.no_webgl` | This page needs WebGL 2. Try another browser. |
| `text.arena5.title` | The reed bank |
| `text.arena5.c1` | Past the gate the road follows the lake through the reeds. |
| `text.arena5.c2` | Something violet watches from the far bank, and two young dogs run ahead of it. |
| `text.arena5.c3` | It spits bolts of light and runs when you come close. Catch it, and one blow will stagger it. |
| `text.arena6.title` | The causeway |
| `text.arena6.c1` | The carts reach the causeway as night falls. |
| `text.arena6.c2` | The violet caster is back, and two large dogs walk with it. |
| `text.arena6.c3` | These two will not wait their turn. Keep moving. |
| `text.sandbox.spawn_caster` | Spawn a caster |
| `text.style.top` | Best rank on the meter |
| `text.style.rank.*` | Stellar, Ace, Bold, Crisp, Dull (S to D) |
| `text.style.bites` | Hits taken (was Bites taken; bolts count too) |
| `text.arena7.title` | The quarry road |
| `text.arena7.c1` | Past the causeway the road climbs through an old quarry. |
| `text.arena7.c2` | Two blocks of slate stand in the cut. They are not stones: they slide to meet you, fists first. |
| `text.arena7.c3` | Single blows will not move them. Keep a string going until their guard breaks, then launch them. |
| `text.arena8.title` | The ridge |
| `text.arena8.c1` | Night falls on the ridge above the quarry. |
| `text.arena8.c2` | Something tall walks the skyline on bent legs, a blade where its right hand should be. |
| `text.arena8.c3` | Two of them, and a brute behind. Break each guard with a full string, and use the Dash Strike to close the gap. |
| `text.story.tag` | The wall has fallen. Fight your way out of the city, one stop at a time. Any fight can be played again. |
| `text.story.map` | The colony's road out of the city |
| `text.story.play_all` | Play the story from the start |
| `text.story.play` | Play with the story |
| `text.story.fight` | Skip to the fight |
| `text.story.foes` | You face |
| `text.story.best` | Best style grade |
| `text.story.moves` | Moves |
| `text.story.kind.lesson` | Lesson |
| `text.story.kind.fight` | Fight |
| `text.chapter.prologue` | Prologue: leaving the park |
| `text.chapter.road` | Chapter 1: the road north |
| `text.chapter.quarry` | Chapter 2: the quarry |
| `text.action.dash` | Dash Strike |
| `text.action.air_lift` | Updraft (once per jump) |
| `text.move.combo` | Combo |
| `text.combo.first` | First string |
| `text.combo.first_launch` | First string, launched |
| `text.combo.pick_and_axe` | Pick and Axe (ends in the Cleave) |
| `text.hud.guard` | Guard |
| `text.sandbox.spawn_brute` | Spawn a brute |
| `text.sandbox.spawn_stalker` | Spawn a stalker |
| `text.hud.broken` | Guard broken |
| `text.hud.lift` | Relaunch |
| `text.enemy.*` | Dog, Young dog, Large dog, Caster, Brute, Stalker |
| `text.won.last` | The last fight so far is done. More of the city waits. |
| `text.enemy.heavy_brute` | Heavy brute |
| `text.enemy.scout` | Scout |
| `text.chapter.shore` | Chapter 3: the lakeshore |
| `text.arena9.title` | The pumphouse |
| `text.arena9.c1` | Over the ridge the road drops to the lake and an old pumphouse. |
| `text.arena9.c2` | A brute guards the door. Two smaller stalkers circle it, quick and light, and a caster waits further back. |
| `text.arena9.c3` | A scout's guard breaks to a short string. Clear them fast, then turn on the brute. |
| `text.arena10.title` | The pier |
| `text.arena10.c1` | The pier runs out over the water toward the gasworks. |
| `text.arena10.c2` | Something heavy blocks it: a brute in rust plate, bigger than the others, with two large dogs at its side. |
| `text.arena10.c3` | Its guard holds through a plain string. Put a Dash Strike or a Cleave in the string to break it. Both dogs can attack at once. |
| `text.arena11.title` | The gasworks |
| `text.arena11.c1` | The gasworks stand at the end of the shore, the city lit up across the water. |
| `text.arena11.c2` | Everything left on the road is waiting here. |
| `text.arena11.c3` | A heavy brute, two scouts and a caster. Take the caster first if you can reach it, then the scouts, and save the brute for last. |
| `text.music.label` | Music |
| `text.music.on` | On |
| `text.music.off` | Off |
| `text.music.volume` | Music volume |
| `text.music.missing` | No music track in this build. |
| `text.action.grab` | Grab a stunned enemy |
| `text.action.cycle` | Switch target |
| `glyphs.*.grab` | Q (tap), L2, LT |
| `glyphs.*.cycle` | Tab, D-pad, D-pad |
| `text.chapter.training` | Training |
| `text.story.kind.drill` | Drill |
| `text.drill.footwork.title` | Footwork |
| `text.drill.footwork.c1` | Walk, run and jump: the three ways to move. |
| `text.drill.lock.title` | Lock-on |
| `text.drill.lock.c1` | Lock-on keeps the camera and your attacks on one enemy. Turn it off and on, then switch between enemies. |
| `text.drill.lights.title` | Light string |
| `text.drill.lights.c1` | Four light attacks in a row is the most you get before a short rest. |
| `text.drill.heavies.title` | Heavy string |
| `text.drill.heavies.c1` | Three heavy attacks in a row. Heavies are slow, and have super armor: a hit will not stop them. |
| `text.drill.first.title` | The first string |
| `text.drill.first.c1` | Light, heavy, light, light, heavy: the last two are the Spin Slash and the Crescent. |
| `text.drill.launch.title` | Launcher |
| `text.drill.launch.c1` | A hit stuns; the launcher lifts a stunned enemy into the air. |
| `text.drill.first_launch.title` | The first string, launched |
| `text.drill.first_launch.c1` | End the first string with the launcher for the Skybreaker. |
| `text.drill.pick.title` | Pick and Axe |
| `text.drill.pick.c1` | Light, light, heavy, heavy: the Hook, then the Cleave. |
| `text.drill.whirl.title` | Whirlwind Strike |
| `text.drill.whirl.c1` | When a dog leaps, the Whirlwind Strike knocks it down. It costs stamina. |
| `text.drill.dash.title` | Dash Strike |
| `text.drill.dash.c1` | The Dash Strike crosses 8 m in a blink and has super armor. |
| `text.drill.air_string.title` | Air string |
| `text.drill.air_string.c1` | Launch, jump after it, and keep hitting: each air hit holds you both up. |
| `text.drill.air_heavy.title` | Air heavies |
| `text.drill.air_heavy.c1` | Two heavy attacks in the air. |
| `text.drill.air_slam.title` | Air slam |
| `text.drill.air_slam.c1` | The launcher in the air slams the enemy into the ground. |
| `text.drill.updraft.title` | Updraft |
| `text.drill.updraft.c1` | In the air, the Updraft lifts you both again, once a jump, and the air string starts over. |
| `text.drill.air_chain.title` | Holding an air combo |
| `text.drill.air_chain.c1` | Keep an enemy up as long as you can: lights, the Updraft, more lights, a heavy and the slam. |
| `text.drill.grab_toss.title` | Grab and throw |
| `text.drill.grab_toss.c1` | Grab a stunned enemy; light throws it where you point. |
| `text.drill.grab_slam.title` | Grab and slam |
| `text.drill.grab_slam.c1` | Holding an enemy, heavy slams it into the ground. |
| `text.drill.grab_up.title` | Grab and toss up |
| `text.drill.grab_up.c1` | Holding an enemy, the launcher tosses it up: jump after it. |
| `text.drill.grab_tap.title` | Grab with a tap |
| `text.drill.grab_tap.c1` | A tap of the ability button on its own grabs too. |
| `text.drill.air_grab.title` | Air grab |
| `text.drill.air_grab.c1` | In the air you can grab an enemy you are juggling, then slam it down. |
| `text.drill.armor.title` | Super armor |
| `text.drill.armor.c1` | Meet a leaping dog with a heavy: super armor takes the bite and the heavy lands. |
| `text.drill.guard.title` | Guard break |
| `text.drill.guard.c1` | A brute's guard breaks only to a string: Pick and Axe breaks it, then launch. |
| `text.drill.full_chain.title` | Ground, air, ground |
| `text.drill.full_chain.c1` | The whole chain: two lights and the launcher, an air string with the Updraft, the slam, then grab and slam. |
| `text.action.move` | Move (hold) |
| `text.action.sprint` | Sprint (hold, while moving) |
| `text.action.lock` | Toggle lock-on |
| `text.action.grab_tap` | Grab with a tap, nothing else held |
| `text.action.air_light` | Light attack in the air |
| `text.action.air_heavy` | Heavy attack in the air |
| `text.action.slam` | Air slam |
| `text.action.toss` | Light while holding: throw it |
| `text.action.slam_throw` | Heavy while holding: slam it down |
| `text.action.toss_up` | Launcher while holding: toss it up |
| `text.drill.again` | The moment passed: from the start of the chain. |
| `text.enemy.dummy` | Training dog |
| `text.enemy.sparring_dog` | Sparring dog |
| `text.enemy.dummy_brute` | Training brute |
| `text.menu.pad.choose` | choose |
| `text.menu.pad.play` | play |
| `text.menu.pad.skip` | skip to the fight |
| `text.menu.pad.sandbox` | sandbox |
| `text.menu.pad.story` | story from the start |
| `text.menu.pad.music` | music on or off |
| `text.menu.pad.louder` | louder |
| `text.menu.pad.quieter` | quieter |
| `text.arena12.title` | The hive |
| `text.arena12.c1` | Past the gasworks the shore ends at a hive of glass and wire. |
| `text.arena12.c2` | Its warden comes out alone. It is faster than the others, and it watches your blade. |
| `text.arena12.c3` | Kick off it when it leaps. Strike when it rests. |
| `text.chapter.finale` | Chapter 4: The hive |
| `text.enemy.warden` | Warden |
| `text.action.kick` | Kick off |
| `text.action.air_kick` | Air kick off the enemy |
| `text.action.air_jump` | Jump again, in the air |
| `text.drill.kick.title` | Kick off |
| `text.drill.kick.c1` | L1 or Q with the launcher kicks off an enemy and carries you back: room to breathe. |
| `text.drill.kick_leap.title` | Kick through a leap |
| `text.drill.kick_leap.c1` | Kick a leaping dog: the kick breaks its leap, and its first moments dodge the bite. |
| `text.drill.air_kick.title` | Air kick |
| `text.drill.air_kick.c1` | In the air, kick off the enemy you are juggling: it hops you up and gives you a jump back. |
| `text.drill.kick_chain.title` | Kick and jump again |
| `text.drill.kick_chain.c1` | Every air kick gives your jump back: kick, jump, kick, jump, and you are still up there to strike. |
| `text.action.parry` | Parry a blow as it lands |
| `text.arena13.title` | The brood pit |
| `text.arena13.c1` | Under the hive the floor gives way to a pit, and something with four arms climbs out of it. |
| `text.arena13.c2` | It catches a launcher in its claws and throws you back. Parry its claws to wear its guard down. |
| `text.arena13.c3` | When it reels, grab it and toss it up. Only a throw puts it in the air. |
| `text.enemy.beast` | Beast |
| `text.enemy.sparring_beast` | Sparring beast |
| `text.sandbox.spawn_beast` | Spawn a beast |
| `text.drill.parry.title` | Parry |
| `text.drill.parry.c1` | Parry as the dog's leap comes down: the bite is turned aside and the dog is stunned, open to your next strike. |
| `text.drill.beast.title` | Throw the beast |
| `text.drill.beast.c1` | The beast catches a launcher. Parry it twice to break its guard, then grab it and toss it up. |
| `text.chapter.docks` | Chapter 6: The docks |
| `text.enemy.alpha_dog` | Pack leader |
| `text.enemy.storm_caster` | Storm caster |
| `text.enemy.iron_brute` | Iron brute |
| `text.enemy.beast_whelp` | Young beast |
| `text.enemy.elder_beast` | Old beast |
| `text.arena14.title` | The cranes |
| `text.arena14.c1` | Out of the hive the road drops to the docks, where the cranes stand over the water. |
| `text.arena14.c2` | Six young dogs close in a ring around you, and their leader waits behind them. |
| `text.arena14.c3` | Break the ring before the leader joins it. |
| `text.arena15.title` | The cold store |
| `text.arena15.c1` | Between the cold stores two young beasts guard the yard. |
| `text.arena15.c2` | A storm caster sits at the far end, and its bolts come fast. |
| `text.arena15.c3` | The young beasts still catch a launcher: parry, grab and throw. |
| `text.arena16.title` | The dry dock |
| `text.arena16.c1` | In the dry dock an iron brute blocks the way ahead. |
| `text.arena16.c2` | Two stalkers come at you from either side. |
| `text.arena16.c3` | The iron brute's guard is the hardest yet: parry it, or throw a body into it. |
| `text.arena17.title` | The slipway |
| `text.arena17.c1` | An old beast climbs out of the water onto the slipway. |
| `text.arena17.c2` | Two young dogs come up behind you. |
| `text.arena17.c3` | Its claws are heavy, and it catches any launcher. Wear its guard down. |
| `text.arena18.title` | The sea wall |
| `text.arena18.c1` | Three scouts hold the sea wall in a line. |
| `text.arena18.c2` | Two storm casters stand far back on either side. |
| `text.arena18.c3` | Two may strike at once. Take the casters when you can. |
| `text.arena19.title` | The ferry ramp |
| `text.arena19.c1` | On the ferry ramp two pack leaders flank a heavy brute. |
| `text.arena19.c2` | A young beast comes up from behind. |
| `text.arena19.c3` | The leaders are quick, and a light hit will not stop them. |
| `text.arena20.title` | The lighthouse |
| `text.arena20.c1` | At the end of the docks a second warden waits at the lighthouse. |
| `text.arena20.c2` | Two young beasts come with it. |
| `text.arena20.c3` | This is the last fight. |
| `text.world.1` | World 1: Out of the park |
| `text.world.2` | World 2: Under the hive |
| `text.chapter.pit` | Chapter 5: Under the hive |
| `text.chapter.beacon` | Chapter 7: The lamp room |
| `text.enemy.keeper` | Keeper |
| `text.arena21.title` | The lamp room |
| `text.arena21.c1` | At the top of the lighthouse the keeper of the lamp turns to face you. |
| `text.arena21.c2` | It strikes five times in a row. Parry every strike, in order, and it breaks open. |
| `text.arena21.c3` | Watch its stance. Glowing dots turn back the launcher, purple smoke turns back light attacks, red embers turn back heavy attacks. |
| `text.stance.dots` | Reflects the launcher |
| `text.stance.smoke` | Reflects light attacks |
| `text.stance.embers` | Reflects heavy attacks |
| `hud.finish` | Finish it |
| `sandbox.spawn_spent_keeper` | Spawn a beaten keeper |
| `combo.first_launch` | Alien Slayer |
| `drill.first_launch.c1` | End the first string with the launcher: Alien Slayer, ending in the Skybreaker. |
| `action.dive` | Dive kick at your target, in the air |
| `drill.dive.title` | Dive kick |
| `drill.dive.c1` | Jump, and at the top dive kick at the enemy you are locked on to. |
| `drill.dive_down.title` | Dive kick down |
| `drill.dive_down.c1` | Launch the enemy, follow it up, and dive kick it back down into the ground. |
| `drill.dive_chain.title` | Dive kick and Updraft |
| `drill.dive_chain.c1` | Spend your Updraft, dive kick the enemy, then air kick off it: the Updraft comes back. Jump and use it again. |
| `title.story` | Story |
| `title.fights` | Fights |
| `title.training` | Training |
| `journal.menu` | Story menu |
| `journal.heading` | The story so far |
| `journal.next` | Next |
| `journal.begin` | Begin the story |
| `journal.play` | Play on |
| `journal.resume` | Back to the scene |
| `journal.new` | Start the story again |
| `journal.back` | Back to the title |
| `journal.ended` | The story has ended |
| `journal.later` | The rest of the story comes later. |
| `journal.stand` | Where you stand |
| `journal.seen` | Scenes you have seen |
| `journal.none_seen` | None yet. Win or lose a story fight to see one. |
| `journal.answered` | You answered |
| `talk.choose` | Choose an answer: its number, or move and press light. |
| `talk.skip` | Hold to jump to the answers |
| `ending.heading` | The end |
| `ending.alone_at_the_light` | Alone at the light |
| `ending.hollow_city` | The hollow city |
| `ending.stay_and_clear` | Stay and clear |
| `ending.leave_together` | Leave together |
| `ending.shared_shore` | A shared shore |
| `ending.survivor` | Survivor |
| `stand.mercy.0` | You have not yet spared a beaten enemy. |
| `stand.mercy.1` | You have spared a beaten enemy once or twice. |
| `stand.mercy.2` | You spare the beaten, time after time. |
| `stand.brutality.0` | You have not been cruel. |
| `stand.brutality.1` | You have been cruel once or twice. |
| `stand.brutality.2` | Cruelty has become a habit. |
| `stand.evacuees.0` | The convoy is lost. |
| `stand.evacuees.1` | The convoy is broken into stragglers. |
| `stand.evacuees.2` | The convoy is strained, but moving. |
| `stand.evacuees.3` | The convoy is whole and quick. |
| `stand.lean.0` | You stand with Halvard. |
| `stand.lean.1` | You lean toward Halvard. |
| `stand.lean.2` | You keep between Halvard and Tamsin. |
| `stand.lean.3` | You lean toward Tamsin. |
| `stand.lean.4` | You stand with Tamsin. |
| `stand.remnant.0` | The Holdouts are broken. |
| `stand.remnant.1` | The Holdouts barely hold. |
| `stand.remnant.2` | The Holdouts hold, strained. |
| `stand.remnant.3` | The Holdouts hold firm. |
| `stand.pim` | Pim walks with you. |
| `stand.went.0` | You went back into the city. |
| `stand.went.1` | You went with the convoy toward the docks. |
| `save.unreadable` | Your saved game could not be read. It is kept: save it to a file. |
| `save.newer` | Your saved game is from a newer build. It is kept: save it to a file. |
| `save.no_step` | Your saved game is from a build this one cannot read. It is kept: save it to a file. |
| `save.to_file` | Save the old file |
| `hud.spare` | Walk away to spare it, or strike to finish it |
| `enemy.keeper` | Light Keeper |
| `sandbox.spawn_spent_keeper` | Spawn a beaten Light Keeper |
| `combo.undertow` | Undertow |
| `story.play` | Play with its intro |
| `story.play_all` | Play the fights in order |
| `chapter.act3_light` | Act three: Keeping the light |
| `world.3` | Act three: Keeping the light |
| `act3_light_1.title` | The beacon stair |
| `act3_light_1.c1` | The convoy is gone and the city is dark, except for the lamp at your back. |
| `act3_light_1.c2` | Things climb the beacon stair toward the light, burning as they come. |
| `act3_light_1.c3` | Ember dogs are quick and rest little. Keep moving. |
| `act3_light_2.title` | The lamp gallery |
| `act3_light_2.c1` | Out on the gallery the wind off the lake never stops. |
| `act3_light_2.c2` | Two casters in sea green spit slow, wide bolts from the rail. |
| `act3_light_2.c3` | A pale stalker comes up the steps behind them. |
| `act3_light_3.title` | The last watch |
| `act3_light_3.c1` | Something that kept this lamp long before you climbs the last flight. |
| `act3_light_3.c2` | It is gold and black, and faster than anything you have fought. |
| `act3_light_3.c3` | Hold the light until morning. |
| `act3.alone_at_the_light.title` | Keeping the light |
| `act3.alone_at_the_light.e1` | Morning comes grey over the water. The lamp is still lit. |
| `act3.alone_at_the_light.e2` | Whatever comes next, it will find the light first, and you beside it. |
| `chapter.act3_hollow` | Act three: The hollow city |
| `world.4` | Act three: The hollow city |
| `act3_hollow_1.title` | The empty market |
| `act3_hollow_1.c1` | The market stalls are still standing. The people are gone. |
| `act3_hollow_1.c2` | Grey pups pour out from under the awnings, a pack leader behind them. |
| `act3_hollow_1.c3` | Alone, each one is weak. Together they are not. |
| `act3_hollow_2.title` | The tram yard |
| `act3_hollow_2.c1` | The trams sit where they stopped, their doors open. |
| `act3_hollow_2.c2` | Pale stalkers move between them without a sound. |
| `act3_hollow_2.c3` | Their guard breaks quickly, but they are quick too. |
| `act3_hollow_3.title` | The heart of the hive |
| `act3_hollow_3.c1` | Under the hive the walls are warm and the air is thick. |
| `act3_hollow_3.c2` | The mother of the brood rises from the dark, one of her young at her side. |
| `act3_hollow_3.c3` | She catches a launcher. Throw her to lift her. |
| `act3.hollow_city.title` | The hollow city |
| `act3.hollow_city.e1` | The hive is quiet. The city is still empty. |
| `act3.hollow_city.e2` | No one is left to say whether that was right. You walk out into the streets alone. |
| `chapter.act3_clear` | Act three: Street by street |
| `world.5` | Act three: Street by street |
| `act3_clear_1.title` | Barricade row |
| `act3_clear_1.c1` | The Holdouts built a barricade across the row, and something is pushing it down. |
| `act3_clear_1.c2` | The brute behind it is the biggest you have seen, its guard as thick as a wall. |
| `act3_clear_1.c3` | Throw a body into it, or break its guard with the Cleave. |
| `act3_clear_2.title` | The inner gate |
| `act3_clear_2.c1` | The inner gate stands open. Take it back and the middle of the city is yours. |
| `act3_clear_2.c2` | Ember dogs run ahead of another brute in sandstone plate. |
| `act3_clear_2.c3` | Deal with the dogs first. |
| `act3_clear_3.title` | Clearing the hive |
| `act3_clear_3.c1` | Halvard's people hold the streets around the hive. The last of it is yours. |
| `act3_clear_3.c2` | The brood's mother guards the way in, a pale stalker at her back. |
| `act3_clear_3.c3` | When she falls, the city is clear. |
| `act3.stay_and_clear.title` | Street by street |
| `act3.stay_and_clear.e1` | Street by street, the city comes back. |
| `act3.stay_and_clear.e2` | The Holdouts light the lamps along the inner wall. For the first time in weeks, nothing answers from the dark. |
| `chapter.act3_ferry` | Act three: The last ferry |
| `world.6` | Act three: The last ferry |
| `act3_ferry_1.title` | The boarding queue |
| `act3_ferry_1.c1` | The ferry is in, and the queue stretches back along the quay. |
| `act3_ferry_1.c2` | Dogs come for the stragglers at the end of it, and a caster spits from the cranes. |
| `act3_ferry_1.c3` | Keep them off the queue until the last family is aboard. |
| `act3_ferry_2.title` | The ferry deck |
| `act3_ferry_2.c1` | Halfway across, young beasts climb out of the water onto the deck. |
| `act3_ferry_2.c2` | They are coral pink, small and quick, and they catch a launcher like their elders. |
| `act3_ferry_2.c3` | Grab them and throw them. |
| `act3_ferry_3.title` | Open water |
| `act3_ferry_3.c1` | The far shore is in sight. |
| `act3_ferry_3.c2` | An old beast has followed the ferry all the way, and a caster rides the swell beside it. |
| `act3_ferry_3.c3` | One more fight, and everyone is across. |
| `act3.leave_together.title` | The last ferry |
| `act3.leave_together.e1` | The ferry grinds onto the far shore. |
| `act3.leave_together.e2` | Everyone who came is here. Behind you, across the water, the lamp is still burning. |
| `chapter.act3_shore` | Act three: A shared shore |
| `world.7` | Act three: A shared shore |
| `act3_shore_1.title` | The tide pools |
| `act3_shore_1.c1` | On the shore the fauna you spared keep to the rocks and leave the camp alone. |
| `act3_shore_1.c2` | Not all of them. Young beasts and a caster come at the tents from the tide pools. |
| `act3_shore_1.c3` | Drive them back, and spare them if you can. |
| `act3_shore_2.title` | The broken pier |
| `act3_shore_2.c1` | At the end of the broken pier a pale stalker has made a nest. |
| `act3_shore_2.c2` | Two young beasts keep it company. |
| `act3_shore_2.c3` | Its guard breaks quickly. Theirs barely needs breaking. |
| `act3_shore_3.title` | The brood that would not share |
| `act3_shore_3.c1` | One brood will not share the shore. |
| `act3_shore_3.c2` | Its mother comes up the beach toward the camp, her young beside her. |
| `act3_shore_3.c3` | Beat her and walk away, and perhaps she learns what the others have. |
| `act3.shared_shore.title` | A shared shore |
| `act3.shared_shore.e1` | The camp and the rocks keep to their own sides of the shore. |
| `act3.shared_shore.e2` | It is not peace. But in the morning young beasts play in the shallows, and nobody reaches for a blade. |
| `chapter.act3_out` | Act three: Beyond the wall |
| `world.8` | Act three: Beyond the wall |
| `act3_out_1.title` | The outer road |
| `act3_out_1.c1` | Past the outer wall the road runs north into country no one has mapped. |
| `act3_out_1.c2` | The fauna out here are hungrier than the ones in the city. |
| `act3_out_1.c3` | Keep moving. |
| `act3_out_2.title` | The quarry fall |
| `act3_out_2.c1` | The road drops into an old quarry where something has been waiting. |
| `act3_out_2.c2` | A great brute blocks the far side, and a pale stalker hunts the rim. |
| `act3_out_2.c3` | Throw what you can. |
| `act3_out_3.title` | The far ridge |
| `act3_out_3.c1` | From the far ridge the whole city is small and dark behind you. |
| `act3_out_3.c2` | The last thing between you and the north is gold and black, and very fast. |
| `act3_out_3.c3` | Live through it. |
| `act3.survivor.title` | Beyond the wall |
| `act3.survivor.e1` | You come down off the ridge into new country. |
| `act3.survivor.e2` | You are alone, and you are alive. Far ahead, there is another light. |
| `act3.heading` | Act three |
| `act3.next` | Act three |
| `act3.done` | Act three is done |
| `act3.epilogue` | Act three |
| `enemy.ember_dog` | Ember dog |
| `enemy.ash_pup` | Ash pup |
| `enemy.tide_caster` | Tide caster |
| `enemy.hollow_stalker` | Hollow stalker |
| `enemy.bulwark_brute` | Bulwark brute |
| `enemy.brood_mother` | Brood mother |
| `enemy.reef_whelp` | Reef whelp |
| `enemy.lamp_warden` | Lamp warden |
| `act3_light_fish.title` | The sand under the beacon |
| `act3_light_fish.c1` | Below the beacon the sand moves, though there is no wind. |
| `act3_light_fish.c2` | Something swims under it, fins cutting the surface, and leaps. |
| `act3_light_fish.c3` | You cannot hit it in the sand. Strike it in the air: a hit there breaks its guard. |
| `act3_ferry_fish.title` | The landing sands |
| `act3_ferry_fish.c1` | The ferry stops at a sandbar to take on water, and the sand comes alive. |
| `act3_ferry_fish.c2` | A burrower circles under the landing while pups and a young beast come for the boat. |
| `act3_ferry_fish.c3` | Catch the fish in the air and keep it there. |
| `act3_shore_fish.title` | The dunes |
| `act3_shore_fish.c1` | The dunes behind the camp are where the burrowers hunt. |
| `act3_shore_fish.c2` | Two burrowers and a mudfish, swimming under the sand toward the tents. |
| `act3_shore_fish.c3` | Hit them as they leap, and juggle them: in the air they break. |
| `act3_out_fish.title` | The dry riverbed |
| `act3_out_fish.c1` | The road crosses a dry riverbed where nothing should live. |
| `act3_out_fish.c2` | Burrowers have made it theirs, and grey pups follow them for scraps. |
| `act3_out_fish.c3` | Watch the sand. When it rises, be ready to strike upward. |
| `drill.undertow.title` | Undertow |
| `drill.undertow.c1` | Heavy, light, light, heavy: the Riptide sweeps low, then the Undertow turns full circle and pulls everything in reach toward you. |
| `drill.meteor.title` | Meteor |
| `drill.meteor.c1` | Launch it and follow it up. Air light, air heavy, then the ability with the launcher: the Meteor Kick sends it flying. |
| `drill.suplex.title` | Air Suplex |
| `drill.suplex.c1` | Launch it and follow it up. Updraft, air light, air light, then grab: you suplex it into the ground. |
| `state.heading` | Your story so far |
| `state.side` | Whose side you are on |
| `state.side.halvard` | Halvard |
| `state.side.tamsin` | Tamsin |
| `state.convoy` | The convoy |
| `state.holdouts` | The Holdouts |
| `state.mercy` | Mercy |
| `state.cruelty` | Cruelty |
| `state.cast` | Who is with you |
| `state.cast.with` | with you |
| `state.cast.gone` | gone |
| `state.cast.unmet` | not met yet |
| `state.heading_for` | If the story ended now |
| `state.ended` | Your ending |
| `act3.alone_at_the_light.o1` | The convoy did not make it to the shore, and the Holdouts are gone. Nobody is left in the city to argue with. |
| `act3.alone_at_the_light.o2` | You climb the beacon because it is the only light still burning. From the lamp room you can see the whole city, dark, street after street. |
| `act3.alone_at_the_light.o3` | Whatever drew the fauna to the lamp has not stopped. They come up the shore at dusk, and they come for the light. |
| `act3.alone_at_the_light.o4` | So you stay. Someone has to keep it lit, in case anyone else is still out there looking for it. |
| `act3.alone_at_the_light.o5` | Act three: you hold the beacon through the long night, alone. |
| `act3.hollow_city.o1` | You won every fight the hard way. The Holdouts cheer you in the streets, but the convoy's people will not meet your eye. |
| `act3.hollow_city.o2` | The city is empty now: the living have left or hidden, and the fauna have pulled back into the hive at its middle. |
| `act3.hollow_city.o3` | Halvard says the hive must burn. With nobody left to protect, there is nothing to slow you down. |
| `act3.hollow_city.o4` | You walk into the hollow city to finish what the fighting started. |
| `act3.hollow_city.o5` | Act three: you go through the empty market and the tram yard to the heart of the hive. |
| `act3.stay_and_clear.o1` | You stood with Halvard, and the Holdouts are strong. When the ships come, you do not get on one. |
| `act3.stay_and_clear.o2` | The plan is simple and hard: take the city back, one street at a time, starting from the barricades on the inner wall. |
| `act3.stay_and_clear.o3` | Every street you clear, the Holdouts move their line forward and light another lamp. |
| `act3.stay_and_clear.o4` | The fauna are not done. Something bigger is pushing back from the middle of the city. |
| `act3.stay_and_clear.o5` | Act three: you fight street by street, from barricade row to the hive itself. |
| `act3.leave_together.o1` | You kept the convoy whole and you spared what you could. At the docks, the last ferry waits for everyone. |
| `act3.leave_together.o2` | Dell counts heads at the gangway. Tamsin walks the queue, checking on the children. Pim will not let go of your sleeve. |
| `act3.leave_together.o3` | The crossing should take an hour. Nobody believes it will be that easy. |
| `act3.leave_together.o4` | The fauna follow the boat out of the harbour, some under the water and some on it. |
| `act3.leave_together.o5` | Act three: you get everyone across, from the boarding queue to the far shore. |
| `act3.shared_shore.o1` | You spared more than you killed, and Tamsin was right: the fauna you let go stopped coming back. |
| `act3.shared_shore.o2` | The camp on the shore sits beside the rocks where they rest. Neither side crosses the line of the tide. |
| `act3.shared_shore.o3` | Not every brood agrees. Some still hunt the dunes, and one mother beast will not share the beach at all. |
| `act3.shared_shore.o4` | Tamsin asks you to drive them off without breaking the peace you have made. Beat them, then walk away. |
| `act3.shared_shore.o5` | Act three: you keep the shared shore, from the tide pools to the brood that would not share. |
| `act3.survivor.o1` | Nobody waits for you at the end. The convoy, the Holdouts, the people you met on the way: each went their own road. |
| `act3.survivor.o2` | You are still alive, and that is all the story promised. |
| `act3.survivor.o3` | The city behind you is lost. North of the outer wall there is country no one has mapped, and you walk toward it. |
| `act3.survivor.o4` | The fauna out there are hungrier, and you are on your own. |
| `act3.survivor.o5` | Act three: you cross beyond the wall, from the outer road to the far ridge. |
| `act3.opening` | Act three begins |
| `enemy.burrower` | Burrower |
| `enemy.mudfish` | Mudfish |
| `combo.meteor` | Meteor |
| `combo.suplex` | Air Suplex |
| `action.meteor_kick` | Meteor Kick: the ability with the launcher, to end the Meteor string |
| `moves.air_string` | in the air |
| `combo.still_water` | Still Water |
| `combo.turning_tide` | Turning Tide |
| `look.heading` | Your hero |
| `look.skins` | Look |
| `look.weapons` | Weapon |
| `look.earned_at` | Earned at the ending |
| `look.skin.hero` | The hero |
| `look.skin.trawlerman` | The trawlerman |
| `look.skin.doorman` | The doorman |
| `look.skin.strongman` | The strongman |
| `look.skin.knight` | The scrap knight |
| `look.skin.diver` | The diver |
| `look.weapon.tool` | The tool |
| `look.weapon.staff` | Tamsin's staff |
| `look.about.tool` | The utility tool: blade and pick, the all-rounder. |
| `look.about.staff` | Tamsin's staff: blunt. A little less damage, but every hit staggers three times as hard, guards break in a third of the hits, and the last one standing kneels at a third of its health. |
| `drill.staff.title` | Still Water (staff) |
| `drill.staff.c1` | With Tamsin's staff, light, light, heavy, heavy: the Hook pulls, then the Cleave comes down, and the staff's weight breaks a guard in a third of the hits. |
| `look.playtest` | Playtest: unlock everything |
| `menu.main` | Main menu |
| `menu.pad.main` | main menu |
| `menu.pad.hero` | your hero |
| `menu.pad.wear` | wear it |
| `menu.pad.done` | done |
| `menu.pad.press` | press |
| `pop.fight` | After the fight |
| `pop.choice` | Your choice |
| `pop.toward` | toward |
| `pause.moves` | Moves |
| `moves.heading` | Moves |
| `moves.back` | Back |
| `moves.pad.back` | back |
| `moves.keys` | Buttons |
| `moves.video` | The hero doing it |
| `moves.hint.keyboard` | Arrow keys or a click: choose. Escape: back. |
| `moves.group.ground` | On the ground |
| `moves.group.air` | In the air |
| `moves.group.grab` | Grabs and throws |
| `moves.group.strings` | Strings |
| `moves.group.air_strings` | Air strings |
| `moves.name.light` | Light attacks |
| `moves.name.heavy` | Heavy attacks |
| `moves.name.launcher` | Launcher |
| `moves.name.whirl` | Whirlwind Strike |
| `moves.name.dash` | Dash Strike |
| `moves.name.kick` | Kick off |
| `moves.name.parry` | Parry |
| `moves.name.air_light` | Air light attacks |
| `moves.name.air_heavy` | Air heavy attacks |
| `moves.name.air_lift` | Updraft |
| `moves.name.air_slam` | Air slam |
| `moves.name.air_kick` | Air kick |
| `moves.name.dive` | Dive kick |
| `moves.name.grab` | Grab |
| `moves.name.toss` | Throw |
| `moves.name.slam_throw` | Slam it down |
| `moves.name.toss_up` | Toss it up |
| `moves.about.light` | Quick cuts, one a press. They are fast, and most strings start with one. |
| `moves.about.heavy` | Slower, harder blows that push the enemy back. A bite does not stop them. |
| `moves.about.launcher` | An upward cut that throws a stunned enemy into the air, ready for an air string. |
| `moves.about.whirl` | A spinning cut that hits all around you. Use it as an enemy leaps at you. It costs stamina. |
| `moves.about.dash` | A rush forward into a thrust. It closes the gap to an enemy far away. |
| `moves.about.kick` | A push kick off the enemy that carries you back out of its reach. |
| `moves.about.parry` | Catch a blow as it lands and knock it aside. An enemy with no guard is stunned. |
| `moves.about.air_light` | Cuts in the air. Each one that lands holds you and the enemy up. |
| `moves.about.air_heavy` | Harder blows in the air. Each one that lands keeps you both up. |
| `moves.about.air_lift` | Lifts you and an enemy in the air higher, and the air string starts over. Once a jump. |
| `moves.about.air_slam` | A dive that drives the enemy into the ground, where it stays down for a moment. |
| `moves.about.air_kick` | Kick off an enemy in the air. You hop up and back, with a jump to use again. |
| `moves.about.dive` | From the air, a kick diving down at your target. |
| `moves.about.grab` | Take hold of a stunned enemy. Then throw it with light, heavy or the launcher. |
| `moves.about.toss` | Throw the enemy you hold away from you. |
| `moves.about.slam_throw` | Drive the enemy you hold into the ground. |
| `moves.about.toss_up` | Throw the enemy you hold straight up, then jump after it. |
| `moves.about.first` | The first string you learn. It ends in a spinning backhand and a rising crescent. |
| `moves.about.first_launch` | The first string with the launcher at its end: a two-handed uppercut that sends the enemy up. |
| `moves.about.pick_and_axe` | A low hooking pull, then the Cleave, a two-handed chop that breaks most of a guard. |
| `moves.about.undertow` | A low reverse sweep, then a full turn that pulls nearby enemies in and stuns them. |
| `moves.about.still_water` | A hooking pull of the staff, then a two-handed chop that breaks most of a guard. |
| `moves.about.turning_tide` | Two heavies, then a rising crescent and a spinning backhand with the staff. |
| `moves.about.meteor` | From a jump, an air light and an air heavy, then both feet into the body to send it flying. |
| `moves.about.suplex` | From a jump, the Updraft and two air lights, then grab the enemy, fly up, flip over and corkscrew down to drive it head first into the ground. |
| `title.controllers` | Controllers |
| `pause.controllers` | Controllers |
| `pads.heading` | Controllers |
| `pads.note` | The browser lists a controller once one of its buttons is pressed. Press a button on each controller you want to see here. |
| `pads.col.slot` | Slot |
| `pads.col.name` | Name |
| `pads.col.layout` | Layout |
| `pads.col.state` | Read |
| `pads.standard` | Standard |
| `pads.other` | Other: not read |
| `pads.state.paired` | Paired, read |
| `pads.state.read` | Read |
| `pads.none` | No controller listed yet. Press a button on one. |
| `pads.unnamed` | Unnamed controller |
| `pads.waiting` | Press any button on the controller you want to use. |
| `pads.paired` | Paired |
| `pads.paired_note` | The game reads this controller and no other while it is connected. |
| `pads.lost` | The paired controller is not connected. Until it comes back, the game reads the first standard controller. When it does, it is paired again. |
| `pads.auto_status` | Automatic: the game reads the first controller with the standard layout. If that is the wrong one, pair yours. |
| `pads.pair` | Pair a controller |
| `pads.stop` | Stop waiting |
| `pads.auto` | Unpair: back to automatic |
| `pads.back` | Back |
| `pads.steam` | No controller here while Steam runs? Steam may be turning it into a keyboard and mouse, and the page cannot undo that. In Steam, turn off Steam Input for your browser, or close Big Picture. |
| `pads.hint.keyboard` | A click: choose. Escape: back. |
| `enemy.drifter` | Drifter |
| `enemy.hush` | Hush |
| `enemy.swarm_mother` | The swarm's mother |
| `enemy.swarm_mother_dig` | The swarm's mother |
| `enemy.swarm_mother_rear` | The swarm's mother |
| `world.9` | Act four: Into the centre |
| `chapter.act4_wall` | Act four: Back to the outer wall |
| `chapter.act4_streets` | Act four: The old streets |
| `chapter.act4_centre` | Act four: The edge of the centre |
| `arena22.title` | The wall road |
| `arena22.c1` | The road back runs under the outer wall, and the dogs have come back with you. |
| `arena22.c2` | Something with skin between its arms hangs over them, out of reach of your strings. |
| `arena22.c3` | The fight comes in waves. When the last of one falls, the next arrives. |
| `arena23.title` | The gatehouse |
| `arena23.c1` | The gatehouse roof is gone, and drifters roost in the beams. |
| `arena23.c2` | Jump to one, or meet it as it swoops. Any hit in the air brings it down. |
| `arena23.c3` | Casters hold the gate. Take them first. |
| `arena24.title` | The breach |
| `arena24.c1` | The wall is open here, and the fauna pour through it. |
| `arena24.c2` | A lamp warden comes last, with a drifter over it. |
| `arena24.c3` | Hold the breach until the last of them falls. |
| `arena25.title` | The inner gate |
| `arena25.c1` | Inside the inner wall the air goes quiet around a bright, slow thing. |
| `arena25.c2` | It has no attack, but near it your sprint and Dash Strike slow, and the others take less stagger. |
| `arena25.c3` | Throw a body into its light, or dive on it, and the quiet breaks for a while. |
| `arena26.title` | The old market |
| `arena26.c1` | The old streets are narrow, and a hush drifts between the stalls. |
| `arena26.c2` | Stalkers wait in its field, where your strings barely shake them. |
| `arena26.c3` | Pick your target. Break the field first. |
| `arena27.title` | The sunken square |
| `arena27.c1` | The square has dropped into the ground, and things swim under it. |
| `arena27.c2` | A burrower and a mudfish rise out of the sand. Hit them as they leap. |
| `arena27.c3` | A brood mother waits at the bottom, behind a hush. |
| `arena28.title` | The last street |
| `arena28.c1` | This is the last street before the centre. Everything left comes down it. |
| `arena28.c2` | Wave after wave: dogs and drifters, a stalker, a brute. |
| `arena28.c3` | Keep moving. |
| `arena29.title` | The edge of the centre |
| `arena29.c1` | At the edge of the centre the ground is warm, and an old beast guards the way. |
| `arena29.c2` | A hush keeps it company, and in its field your blows barely shake the beast. |
| `arena29.c3` | Then a lamp warden, and last of all a brood mother. |
| `arena30.title` | Under the centre |
| `arena30.c1` | Under the centre of the city, the swarm's mother surfaces in the street. |
| `arena30.c2` | Parry every strike of her chain and she breaks open. Beaten, she goes under, and her brood comes up. |
| `arena30.c3` | When she rears up, only blows struck in the air break her guard. |
| `hud.wave` | Wave {n} of {of} |
| `pause.clear_wave` | Playtest: clear this wave |
| `sandbox.spawn_drifter` | Spawn a drifter |
| `sandbox.spawn_hush` | Spawn a hush |
| `ending.someone_awake` | Someone awake |
| `ending.not_alone` | Not alone |
| `ending.the_one_who_knows` | The one who knows |
| `ending.nothing_kneels` | Nothing kneels |
| `ending.after_the_waking` | After the waking |
| `interlude.heading` | The end of act two |
| `interlude.ended` | Act two has ended |
| `act4.fight` | Fight {n} of {of} |
| `act4.over` | Act four is over, and the story with it. Start it again to find another ending. |
| `stand.allies.0` | If you call for help at the end, no one will come. |
| `stand.allies.1` | If you call for help at the end, one will come. |
| `stand.allies.2` | If you call for help at the end, two will come. |
| `stand.allies.3` | If you call for help at the end, three will come. |
| `stand.truth.0` | You have not yet learned what the light was holding back. |
| `stand.truth.1` | You have learned a little of what the light was holding back. |
| `stand.truth.2` | You know what the light was holding back. |
| `arena4.c2` | A pack has found the road: three dogs and a large one, with a drifter hanging over them. |
| `arena4.c3` | Any hit in the air brings a drifter down. Hold the gate until the carts are through. |
| `arena11.c3` | A heavy brute, two drifters and a caster. Take the caster first if you can reach it, then bring the drifters down, and save the brute for last. |
| `arena18.c1` | Two scouts hold the sea wall, and a drifter hangs over them. |

T72 and T73 (Arena 22's intro, R66.6; the broken pier's drifters, R72.2):

| Key | String |
| --- | --- |
| `arena22.c2` | Two drifters hang over them, as one did at the north gate, out of reach of your strings on the ground. |
| `act3_shore_2.c2` | Two drifters keep it company, hanging over the pier. |
| `act3_shore_2.c3` | Its guard breaks quickly. Then jump to the drifters: any hit in the air brings one down. |

T68 to T71 (the Comet, the Geyser, the Waterspout, the air suplex on a beast, throw lockouts; R71.3), and three glossary entries: Comet, Geyser, Waterspout.

| Key | String |
| --- | --- |
| `combo.comet` | Comet |
| `combo.geyser` | Geyser |
| `combo.waterspout` | Waterspout |
| `moves.about.comet` | From the Dash Strike, a heavy and a light, then a launcher that sends a stunned enemy flying away. Used again on the same enemy too soon, it only strikes. |
| `moves.about.geyser` | From the Whirlwind Strike, a heavy, a second Whirlwind Strike and a light, then a launcher that sends a stunned enemy straight up, far higher than you can jump. |
| `moves.about.waterspout` | From a jump, two air heavies, the Whirlwind Strike and the air kick, then a dive kick that hurls the enemy down onto the one nearest it. Both spring up high, ready for another air string. |
| `moves.name.beast_suplex` | Air Suplex on a beast |
| `moves.about.beast_suplex` | A beast catches the launcher, so toss it up instead. Then follow it up and end the Updraft string with a grab, as on any enemy. |
| `moves.name.throw_lockout` | Change your throw |
| `moves.about.throw_lockout` | After a throw you cannot use the same throw on the same enemy for a while. Grab it again and use another throw. |
| `hud.locked` | Thrown that way too recently: {keys} |
| `action.waterspout` | Waterspout: the ability with jump, to end the Waterspout string |
| `drill.comet.title` | Comet |
| `drill.comet.c1` | Dash Strike, heavy, light, then the launcher: the Comet sends a stunned enemy flying away. |
| `drill.geyser.title` | Geyser |
| `drill.geyser.c1` | Whirlwind Strike, heavy, Whirlwind Strike, light, then the launcher: the Geyser sends it straight up. Jump after it. |
| `drill.waterspout.title` | Waterspout |
| `drill.waterspout.c1` | Launch it and follow it up. Air light, then air heavy, air heavy, Whirlwind Strike, air kick and the dive kick: it is hurled onto the other dummy, and both spring up. |
| `drill.beast_suplex.title` | Air Suplex on a beast |
| `drill.beast_suplex.c1` | A beast catches the launcher. Parry it twice, grab it and toss it up, then follow it: Updraft, air light, air light, then grab. |
| `drill.lockout.title` | Change your throw |
| `drill.lockout.c1` | Throw it, dash after it and grab it again. The same throw will not work twice so soon, so slam it down instead. |
| `look.skin.raccoon` | The raccoon |
