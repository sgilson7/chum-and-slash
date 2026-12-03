//! T41: the story kit's steps 4 to 8 in the game: the fight log, the spare,
//! going on after a loss, the talk screen and saves. Expected values are
//! worked by hand from data/combat.json and data/story/story.json in the
//! comments; no test compares a value with the function that made it.

use tool_core::fx;
use tool_core::game::{Game, Screen};
use tool_core::geom::{v3, V3};
use tool_core::world::*;

fn ahead(m: i32) -> V3 {
    v3(0, 0, -m)
}

fn with(kind: &str, mm: i32) -> (World, u32) {
    let mut w = World::new();
    let id = w.spawn(kind, ahead(tool_core::model::mm(mm)), fx::HALF).unwrap();
    (w, id)
}

fn tap(w: &mut World, bits: u32) -> Vec<Event> {
    let mut e = w.tick(Input::bits(bits));
    e.extend(w.tick(Input::bits(0)));
    e
}

fn run(w: &mut World, n: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..n {
        out.extend(w.tick(Input::bits(0)));
    }
    out
}

/// Ticks until the hero may move again and every hit-stop is over.
fn settle(w: &mut World) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..80 {
        let ready = match &w.hero.act {
            None => true,
            Some(a) => {
                let c = &w.clips[&a.name];
                c.events.cancel.is_some_and(|k| w.hero.anim.tick >= k) || c.done(w.hero.anim.tick)
            }
        };
        if ready && w.hero.hitstop == 0 && w.enemies.iter().all(|e| e.hitstop == 0) {
            break;
        }
        out.extend(w.tick(Input::bits(0)));
    }
    out
}

/// One press, then the ticks until its hit has landed and settled.
fn hit(w: &mut World, bits: u32) -> Vec<Event> {
    let mut ev = tap(w, bits);
    ev.extend(settle(w));
    ev
}

fn count(ev: &[Event], kind: &str) -> usize {
    ev.iter().filter(|e| e.kind == kind).count()
}

fn named(ev: &[Event], kind: &str) -> Vec<String> {
    ev.iter()
        .filter(|e| e.kind == kind)
        .map(|e| e.name.clone())
        .collect()
}

/// Kit step 4. A light (10) stuns a dog (health 60, poise 0); a launcher
/// (12) on the stunned dog lifts it: 60 - 10 - 12 = 38 left, nothing
/// optional, brutal 0. A light on a dog with 4 left deals 10, more than
/// twice 4 = 8: overkill, brutal 1. On a dog with 5 left, 10 is not more
/// than 10: brutal 0.
#[test]
fn brutal_counts_only_optional_acts() {
    let (mut w, id) = with("dog", 1600);
    let mut ev = tap(&mut w, B_LIGHT);
    ev.extend(settle(&mut w));
    assert_eq!(w.enemy(id).unwrap().state, State::Stunned);
    ev.extend(tap(&mut w, B_LAUNCH));
    ev.extend(settle(&mut w));
    assert_eq!(w.enemy(id).unwrap().state, State::Airborne);
    assert_eq!(w.enemy(id).unwrap().health, 38);
    assert_eq!(count(&ev, "brutal"), 0, "a launcher string on a stunned dog");

    let (mut w, id) = with("dog", 1600);
    w.enemies[0].health = 4;
    let ev = hit(&mut w, B_LIGHT);
    assert_eq!(w.enemy(id).unwrap().state, State::Dead);
    assert_eq!(named(&ev, "brutal"), vec!["overkill"]);

    let (mut w, id) = with("dog", 1600);
    w.enemies[0].health = 5;
    let ev = hit(&mut w, B_LIGHT);
    assert_eq!(w.enemy(id).unwrap().state, State::Dead);
    assert_eq!(count(&ev, "brutal"), 0, "10 is not more than twice 5");
}

/// Kit step 5. With the spare on, the blow that would kill the last dog
/// (health 1, a light of 10) makes it kneel instead. The hero then stands
/// 7 m off (more than 6): after 119 ticks it still kneels; on the 120th
/// (2 s) it is spared: counted dead (cleared), limping, one "spared".
#[test]
fn walking_away_from_a_kneeling_enemy_spares_it() {
    let (mut w, id) = with("dog", 1600);
    w.spare_on = true;
    w.enemies[0].health = 1;
    tap(&mut w, B_LIGHT);
    settle(&mut w);
    let e = w.enemy(id).unwrap();
    assert!(e.mercy && e.state == State::Down, "it kneels, not dead");
    assert_eq!(e.anim.clip, "dog_spent");
    w.hero.pos = v3(0, 0, tool_core::model::mm(5400));
    let ev = run(&mut w, 119);
    assert!(w.enemy(id).unwrap().mercy, "119 ticks away: still kneeling");
    assert_eq!(count(&ev, "spared"), 0);
    let ev = run(&mut w, 1);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.state, State::Dead);
    assert!(e.spared && !e.mercy);
    assert_eq!(named(&ev, "spared"), vec!["dog"]);
    assert_eq!(e.anim.clip, "dog_limp");
    // coming back near starts the count again
    let (mut w, id) = with("dog", 1600);
    w.spare_on = true;
    w.enemies[0].health = 1;
    tap(&mut w, B_LIGHT);
    settle(&mut w);
    w.hero.pos = v3(0, 0, tool_core::model::mm(5400));
    run(&mut w, 100);
    w.hero.pos = V3::ZERO;
    run(&mut w, 1);
    w.hero.pos = v3(0, 0, tool_core::model::mm(5400));
    run(&mut w, 119);
    assert!(w.enemy(id).unwrap().mercy, "the count started again at 0");
}

/// Kit step 5: only the last enemy still fighting kneels. Of two dogs, the
/// first beaten dies as before.
#[test]
fn only_the_last_enemy_kneels() {
    let (mut w, id) = with("dog", 1600);
    w.spawn("dog", v3(tool_core::model::mm(9000), 0, 0), 0).unwrap();
    w.spare_on = true;
    w.enemies[0].health = 1;
    hit(&mut w, B_LIGHT);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.state, State::Dead);
    assert!(!e.mercy);
}

/// Kit step 5: a hit on a kneeling dog finishes it: dead, and brutal 1
/// ("finished"), not also overkill.
#[test]
fn striking_a_kneeling_enemy_finishes_it_and_counts_brutal() {
    let (mut w, id) = with("dog", 1600);
    w.spare_on = true;
    w.enemies[0].health = 1;
    let mut ev = tap(&mut w, B_LIGHT);
    ev.extend(settle(&mut w));
    assert!(w.enemy(id).unwrap().mercy);
    assert_eq!(count(&ev, "brutal"), 0, "the kneel itself is not brutal");
    let ev = hit(&mut w, B_LIGHT);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.state, State::Dead);
    assert!(!e.spared);
    assert_eq!(named(&ev, "brutal"), vec!["finished"]);
}

/// The Light Keeper keeps its kneel and finisher: it never kneels to be
/// spared, so walking away does nothing.
#[test]
fn the_light_keeper_cannot_be_spared() {
    let (mut w, id) = with("keeper", 1600);
    w.spare_on = true;
    w.make_spent(id);
    w.hero.pos = v3(0, 0, tool_core::model::mm(9000));
    run(&mut w, 400);
    let e = w.enemy(id).unwrap();
    assert!(e.spent && !e.mercy && e.state == State::Down);
}

// ---------------------------------------------------------------- the game

fn step(g: &mut Game, bits: u32) {
    g.step(Input::bits(bits));
    g.step(Input::bits(0));
}

/// Plays the run's next mission to its card: won (every enemy cleared) or
/// lost (the hero at no health).
fn story_fight(g: &mut Game, win: bool) {
    g.act("story_play", "").unwrap();
    g.act("skip", "").unwrap();
    assert_eq!(g.screen, Screen::Fight);
    if win {
        g.world.enemies.clear();
        // T64: act four fights in waves; none is left to come
        g.world.waves.clear();
    } else {
        g.world.hero.health = 0;
    }
    for _ in 0..400 {
        if g.screen != Screen::Fight {
            break;
        }
        g.step(Input::bits(0));
    }
}

fn card_acts(g: &Game) -> Vec<String> {
    g.ui()["buttons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["act"].as_str().unwrap().to_string())
        .collect()
}

/// Kit step 7. Arena 1 won, from the start (evacuees 2): the scene
/// arena1.won.dell plays. Its first line is narration (no name), its second
/// Dell's, named "Dell Okafor" from the canon; light goes on a line at a
/// time; after the third the two answers show, numbered 1 and 2; key 2
/// chooses "b". The run then holds the scene and the answer, and the next
/// mission is Arena 2, its intro playing.
#[test]
fn a_story_scene_plays_its_lines_then_its_answers() {
    let mut g = Game::new();
    // T74: cutscenes off, the flow as before them; tests/cutscenes.rs
    // plays it with them
    g.bridges_on = false;
    story_fight(&mut g, true);
    assert_eq!(g.screen, Screen::Won);
    assert_eq!(card_acts(&g)[0], "talk");
    g.act("talk", "").unwrap();
    assert_eq!(g.screen, Screen::Talk);
    let t = g.ui()["talk"].clone();
    assert_eq!(t["line"]["name"], "");
    assert!(t["line"]["text"]
        .as_str()
        .unwrap()
        .starts_with("The pup lies in the gutter"));
    assert_eq!(
        t["answers"].as_array().unwrap().len(),
        0,
        "no answer before the lines"
    );
    step(&mut g, B_LIGHT);
    assert_eq!(g.ui()["talk"]["line"]["name"], "Dell Okafor");
    step(&mut g, B_LIGHT);
    step(&mut g, B_LIGHT);
    let t = g.ui()["talk"].clone();
    assert_eq!(t["choosing"], true);
    let a = t["answers"].as_array().unwrap();
    assert_eq!(a.len(), 2);
    assert_eq!(a[0]["n"], "1");
    assert_eq!(a[1]["text"], "Ask Dell what happened at the wall.");
    // nothing goes on by itself while the answers wait
    for _ in 0..2000 {
        g.step(Input::bits(0));
    }
    assert_eq!(g.screen, Screen::Talk);
    g.key("Digit2", true);
    let r = g.run.clone().unwrap();
    assert_eq!(r.seen[0].scene, "arena1.won.dell");
    assert_eq!(r.seen[0].answer.as_deref(), Some("b"));
    assert_eq!(r.next, 1);
    assert_eq!((g.screen, g.arena), (Screen::Cutscene, 1));
}

/// Kit step 7: answers by the pad: down moves the focus to the second
/// answer and Cross (jump) chooses it. Holding skip jumps to the answers
/// but never chooses.
#[test]
fn the_pad_and_skip_reach_the_answers() {
    let mut g = Game::new();
    story_fight(&mut g, true);
    g.act("talk", "").unwrap();
    for _ in 0..(g.pads.skip_hold + 2) {
        g.step(Input::bits(B_SKIP));
    }
    g.step(Input::bits(0));
    assert_eq!(g.ui()["talk"]["choosing"], true, "skip reached the answers");
    assert!(g.run.clone().unwrap().seen.is_empty(), "and chose nothing");
    step(&mut g, B_BACK);
    assert_eq!(g.ui()["talk"]["answers"][1]["focus"], true);
    step(&mut g, B_JUMP);
    assert_eq!(g.run.clone().unwrap().seen[0].answer.as_deref(), Some("b"));
}

/// Kit step 6. Arena 1 lost in the story: the card goes on (Go on), the
/// lost scene arena1.lost.dell plays (three lines, no answers), and Arena 2
/// opens. Its effects fire on nothing here: brutal 0, merciful 0.
#[test]
fn a_lost_story_mission_goes_on() {
    let mut g = Game::new();
    // T74: cutscenes off, the flow as before them; tests/cutscenes.rs
    // plays it with them
    g.bridges_on = false;
    story_fight(&mut g, false);
    assert_eq!(g.screen, Screen::Lost);
    assert_eq!(card_acts(&g)[0], "talk");
    assert_eq!(g.ui()["buttons"][0]["label"], "Go on");
    g.act("talk", "").unwrap();
    for _ in 0..3 {
        step(&mut g, B_LIGHT);
    }
    let r = g.run.clone().unwrap();
    assert_eq!(r.seen[0].scene, "arena1.lost.dell");
    assert_eq!(r.seen[0].answer, None);
    assert_eq!((g.screen, g.arena, r.next), (Screen::Cutscene, 1, 1));
}

/// Kit step 6: only the Light Keeper (Arena 21, can_lose false) is tried
/// again in the story.
#[test]
fn only_the_light_keeper_retries_in_the_story() {
    let mut g = Game::new();
    let mut r = g.new_run();
    r.next = 20;
    g.run = Some(r);
    story_fight(&mut g, false);
    assert_eq!(g.screen, Screen::Lost);
    assert_eq!(card_acts(&g)[0], "retry");
    assert!(g.act("talk", "").is_err());
    g.act("retry", "").unwrap();
    assert_eq!(g.screen, Screen::Fight);
}

/// Kit step 6 (ST-Q13): a fight from the fights menu never touches the
/// story: Continue goes on as before, and no scene can be asked for.
#[test]
fn replays_never_change_the_story() {
    let mut g = Game::new();
    let mut r = g.new_run();
    r.next = 3;
    g.run = Some(r.clone());
    g.act("fight", "0").unwrap();
    g.world.enemies.clear();
    for _ in 0..400 {
        g.step(Input::bits(0));
    }
    assert_eq!(g.screen, Screen::Won);
    assert_eq!(card_acts(&g)[0], "continue");
    assert!(g.act("talk", "").is_err());
    assert_eq!(g.run, Some(r));
}

/// Kit step 8. A reload between the fight and the answer plays the scene
/// again from its first line, nothing applied: the save holds the fight's
/// measures and the run still at Arena 1.
#[test]
fn a_reload_mid_scene_plays_the_scene_again() {
    let mut g = Game::new();
    story_fight(&mut g, true);
    g.act("talk", "").unwrap();
    step(&mut g, B_LIGHT);
    let text = g.save_text();
    let mut h = Game::new();
    h.act("load_save", &text).unwrap();
    let r = h.run.clone().unwrap();
    assert_eq!(r.next, 0);
    assert!(r.seen.is_empty());
    assert_eq!(r.vars["evacuees"], 2, "nothing applied");
    assert!(r.pending.is_some());
    h.act("story_play", "").unwrap();
    assert_eq!(h.screen, Screen::Talk);
    assert!(h.ui()["talk"]["line"]["text"]
        .as_str()
        .unwrap()
        .starts_with("The pup lies"));
    // an unreadable save is refused and kept for the page, word for word
    let mut k = Game::new();
    k.act("load_save", "{nope").unwrap();
    assert_eq!(k.ui()["save"]["refused"], "{nope");
    assert!(k.run.is_none());
}

/// Kit step 4 and the proof's first part: the world is the same tick for
/// tick whether the story is on (a story mission) or off (the same arena
/// from the fights menu), in every arena, under the same scripted presses.
#[test]
fn world_is_identical_with_story_on_and_off() {
    let story = Game::new();
    let missions = story.tale.story.missions.len();
    for m in 0..missions {
        let mut on = Game::new();
        let mut r = on.new_run();
        r.next = m as u32;
        on.run = Some(r);
        on.act("story_play", "").unwrap();
        on.act("skip", "").unwrap();
        let mut off = Game::new();
        off.act("fight", &on.arena.to_string()).unwrap();
        assert!(on.in_story && !off.in_story);
        for t in 0..600u32 {
            let bits = match t % 40 {
                0 => B_LIGHT,
                10 => B_HEAVY,
                20 => B_LIGHT,
                30 => B_LAUNCH,
                _ => B_FWD,
            };
            on.step(Input::bits(bits));
            off.step(Input::bits(bits));
            let a = format!("{:?}{:?}{:?}", on.world.hero, on.world.enemies, on.world.bolts);
            let b = format!("{:?}{:?}{:?}", off.world.hero, off.world.enemies, off.world.bolts);
            assert!(a == b, "mission {m}, tick {t}: the worlds differ");
        }
    }
}

// ---------------------------------------------------------------- act three

/// T64: act two's ending is the interlude after Arena 21 now; the run
/// holds it as `interlude`, and `ending` is left for act four's.
fn ended(ending: &str, act3_next: u32) -> Game {
    let mut g = Game::new();
    let mut r = g.new_run();
    r.next = 21;
    r.interlude = Some(ending.into());
    r.act3_next = act3_next;
    g.run = Some(r);
    g
}

/// T42: each of the six endings opens its own route of three fights, no two
/// alike: by hand from data/act3.json, the first fights are the beacon
/// stair, the empty market, barricade row, the boarding queue, the tide
/// pools and the outer road.
#[test]
fn act_three_differs_by_ending() {
    let g = Game::new();
    // T64: act two's six endings are the interludes after Arena 21
    let endings: Vec<String> = g.tale.story.interludes.iter().map(|e| e.id.clone()).collect();
    assert_eq!(endings.len(), 6);
    assert_eq!(g.act3.routes.len(), endings.len());
    let mut firsts = Vec::new();
    for e in &endings {
        let h = ended(e, 0);
        let rt = h.route().expect("a route for every ending").clone();
        // T44: four routes gain a burrower fight
        assert!((3..=4).contains(&rt.arenas.len()), "{e}");
        for id in &rt.arenas {
            assert!(g.arenas.iter().any(|a| &a.id == id), "{e}: no arena {id}");
        }
        firsts.push(g.t(&format!("{}.title", rt.arenas[0])));
    }
    assert_eq!(
        firsts,
        [
            "The beacon stair",
            "The empty market",
            "Barricade row",
            "The boarding queue",
            "The tide pools",
            "The outer road"
        ]
    );
}

/// T42: after leave_together, the story plays the boarding queue; won, the
/// card goes on to the ferry deck; lost, it is tried again; no scene plays.
#[test]
fn act_three_follows_the_ending() {
    let mut g = ended("leave_together", 0);
    // T74: cutscenes off, the flow as before them; tests/cutscenes.rs
    // plays it with them
    g.bridges_on = false;
    story_fight(&mut g, true);
    assert_eq!(g.arenas[g.arena].id, "act3_ferry_1");
    assert_eq!(g.screen, Screen::Won);
    assert_eq!(card_acts(&g)[0], "act3_on");
    assert!(g.act("talk", "").is_err(), "act three has no scenes");
    g.act("act3_on", "").unwrap();
    assert_eq!(
        (g.screen, g.arenas[g.arena].id.as_str()),
        (Screen::Cutscene, "act3_ferry_2")
    );
    assert_eq!(g.run.clone().unwrap().act3_next, 1);
    let mut g = ended("leave_together", 1);
    story_fight(&mut g, false);
    assert_eq!(card_acts(&g)[0], "retry");
}

/// T42: after the route's last fight, its epilogue plays like the ending
/// (two lines for the last ferry), then the story menu. T64: the route's
/// title and epilogue are Astra's words from act3_text.json ("Across the
/// water"; "The ferry scrapes against the far shore as you arrive.").
#[test]
fn the_epilogue_follows_the_last_fight() {
    // T44: the last ferry is four fights: the landing sands came third
    let mut g = ended("leave_together", 3);
    // T74: cutscenes off, the flow as before them; tests/cutscenes.rs
    // plays it with them
    g.bridges_on = false;
    story_fight(&mut g, true);
    g.act("act3_on", "").unwrap();
    assert_eq!(g.screen, Screen::Ending);
    let e = g.ui()["ending"].clone();
    assert_eq!(e["title"], "Across the water");
    assert_eq!(
        e["line"]["text"],
        "The ferry scrapes against the far shore as you arrive."
    );
    step(&mut g, B_LIGHT);
    step(&mut g, B_LIGHT);
    assert_eq!(g.screen, Screen::Journal);
}

/// T64 (B4): after act three's epilogue, act four: the story menu offers
/// Arena 22, the wall road, as fight 1 of 9 in the chapter "Act four: Back
/// to the outer wall"; played, it is a story fight (not act three's), and
/// won, its card goes on to its scene on the talk screen. With route 4
/// (leave_together), evacuees 1, went 1, lean 4 and Pim gone, the scene is
/// arena22.route4 (arena22.route4_pim needs Pim), whose first line is
/// "The dogs on the wall road are following the same direction ..." (T74:
/// the Arena 22 patch, ST-Q90 A; before it "The fauna that followed the
/// ferry reach the shallows, ...") and whose
/// three answers show after its four lines.
#[test]
fn act_four_follows_the_epilogue() {
    let mut g = ended("leave_together", 3);
    // T74: cutscenes off, the flow as before them; tests/cutscenes.rs
    // plays it with them
    g.bridges_on = false;
    if let Some(r) = g.run.as_mut() {
        for (k, v) in [
            ("route", 4),
            ("evacuees", 1),
            ("went", 1),
            ("lean", 4),
            ("pim", 0),
        ] {
            r.vars.insert(k.into(), v);
        }
    }
    story_fight(&mut g, true);
    g.act("act3_on", "").unwrap();
    step(&mut g, B_LIGHT);
    step(&mut g, B_LIGHT);
    assert_eq!(g.screen, Screen::Journal);
    let j = g.ui()["journal"].clone();
    assert_eq!(j["next"]["label"], "Next");
    assert_eq!(j["next"]["title"], "22 · The wall road");
    assert_eq!(
        j["next"]["where"],
        "Act four: Back to the outer wall · Fight 1 of 9"
    );
    assert_eq!(j["buttons"][0]["act"], "story_play");
    // B7: where you stand names act four's two numbers (allies and truth
    // at their start, 0)
    let stand: Vec<&str> = j["stand"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    assert!(
        stand.contains(&"If you call for help at the end, no one will come."),
        "{stand:?}"
    );
    assert!(
        stand.contains(&"You have not yet learned what the light was holding back."),
        "{stand:?}"
    );
    story_fight(&mut g, true);
    assert_eq!(g.arenas[g.arena].id, "arena22");
    assert!(g.in_story && !g.in_act3);
    assert_eq!(card_acts(&g)[0], "talk");
    g.act("talk", "").unwrap();
    assert_eq!(g.screen, Screen::Talk);
    assert!(g.ui()["talk"]["line"]["text"]
        .as_str()
        .unwrap()
        .starts_with("The dogs on the wall road are following the same direction"));
    for _ in 0..4 {
        step(&mut g, B_LIGHT);
    }
    assert_eq!(g.ui()["talk"]["answers"].as_array().unwrap().len(), 3);
    g.act("answer", "0").unwrap();
    let r = g.run.clone().unwrap();
    assert_eq!(r.next, 22);
    assert_eq!(r.seen.last().unwrap().scene, "arena22.route4");
    // on to Arena 23, fight 2 of 9
    assert_eq!(g.arenas[g.arena].id, "arena23");
}

/// T64 (B4): Arena 21's scene, then its interlude where act two's ending
/// played: with evacuees 3, lean 4, mercy 6, no cruelty, Pim with you, the
/// Holdouts at 2 and the convoy gone with (went 1), Arena 21 won plays
/// arena21.won.pim (three lines, no answers), then leave_together
/// (priority 3: the three above it need the convoy lost, cruelty 5 or lean
/// 1 or less). It sets route 4, keeps lean 4 (it folds only 1 to 3), and
/// folds evacuees and the Holdouts to 1. The cutscene's heading is "The end
/// of act two", its title "Leave together"; after its five lines comes act
/// three's opening. Then the story menu, and act three's first fight for
/// that route, the boarding queue. The trawlerman skin, earned at
/// leave_together, opens (CS-Q47 A).
#[test]
fn act_three_follows_the_interlude() {
    let mut g = Game::new();
    // T74: cutscenes off, the flow as before them; tests/cutscenes.rs
    // plays it with them
    g.bridges_on = false;
    let mut r = g.new_run();
    r.next = 20;
    for (k, v) in [
        ("evacuees", 3),
        ("lean", 4),
        ("mercy", 6),
        ("brutality", 0),
        ("pim", 1),
        ("remnant", 2),
        ("went", 1),
    ] {
        r.vars.insert(k.into(), v);
    }
    g.run = Some(r);
    assert!(!g.skin_open("trawlerman"));
    story_fight(&mut g, true);
    g.act("talk", "").unwrap();
    for _ in 0..3 {
        step(&mut g, B_LIGHT);
    }
    assert_eq!(g.screen, Screen::Ending);
    let r = g.run.clone().unwrap();
    assert_eq!(r.interlude.as_deref(), Some("leave_together"));
    assert_eq!(r.ending, None);
    assert_eq!(r.next, 21);
    assert_eq!(
        [
            r.vars["route"],
            r.vars["lean"],
            r.vars["evacuees"],
            r.vars["remnant"]
        ],
        [4, 4, 1, 1]
    );
    assert_eq!(r.seen.last().unwrap().scene, "arena21.won.pim");
    // the corner window shows no "Your choice": the scene changed nothing,
    // and the interlude's fold is the story's, not the answer's
    assert!(g.stat_pop.is_none(), "{:?}", g.stat_pop);
    let e = g.ui()["ending"].clone();
    assert_eq!(e["heading"], "The end of act two");
    assert_eq!(e["title"], "Leave together");
    assert_eq!(e["line"]["text"], "You leave the city alongside the convoy.");
    assert!(g.skin_open("trawlerman"));
    for _ in 0..5 {
        step(&mut g, B_LIGHT);
    }
    let e = g.ui()["ending"].clone();
    assert_eq!(e["heading"], "Act three begins");
    assert_eq!(e["title"], "Across the water");
    // skip held: the story menu
    for _ in 0..200 {
        if g.screen != Screen::Ending {
            break;
        }
        g.step(Input::bits(B_SKIP));
    }
    assert_eq!(g.screen, Screen::Journal);
    let j = g.ui()["journal"].clone();
    assert_eq!(j["next"]["label"], "Act two has ended · Leave together");
    story_fight(&mut g, true);
    assert_eq!(g.arenas[g.arena].id, "act3_ferry_1");
    assert!(g.in_act3);
}

/// T64 (B4): act four's ending after Arena 30. Arena 30 lost is tried
/// again (can_lose false). Won with two allies and the truth at 2, its
/// scene is arena30.with_people (allies >= 1, two lines, no answers), and
/// the ending is someone_awake (priority 5: allies >= 2 and truth >= 2).
/// The ending's heading is "The end", its title "Someone awake", with no
/// drawn shot; then the story menu says the story has ended and offers no
/// fight.
#[test]
fn the_ending_follows_arena_30() {
    let mut g = ended("leave_together", 4);
    if let Some(r) = g.run.as_mut() {
        r.next = 29;
        r.vars.insert("allies".into(), 2);
        r.vars.insert("truth".into(), 2);
    }
    story_fight(&mut g, false);
    assert_eq!(g.arenas[g.arena].id, "arena30");
    assert_eq!(card_acts(&g)[0], "retry");
    assert!(g.act("talk", "").is_err());
    let mut g = ended("leave_together", 4);
    if let Some(r) = g.run.as_mut() {
        r.next = 29;
        r.vars.insert("allies".into(), 2);
        r.vars.insert("truth".into(), 2);
    }
    story_fight(&mut g, true);
    g.act("talk", "").unwrap();
    assert_eq!(g.ui()["talk"]["heading"], "Under the centre");
    step(&mut g, B_LIGHT);
    step(&mut g, B_LIGHT);
    assert_eq!(g.screen, Screen::Ending);
    let r = g.run.clone().unwrap();
    assert_eq!(r.seen.last().unwrap().scene, "arena30.with_people");
    assert_eq!(r.ending.as_deref(), Some("someone_awake"));
    assert_eq!(r.interlude.as_deref(), Some("leave_together"));
    let e = g.ui()["ending"].clone();
    assert_eq!(e["heading"], "The end");
    assert_eq!(e["title"], "Someone awake");
    assert!(e["shot"].is_null());
    for _ in 0..4 {
        step(&mut g, B_LIGHT);
    }
    assert_eq!(g.screen, Screen::Journal);
    let j = g.ui()["journal"].clone();
    assert_eq!(j["next"]["label"], "The story has ended");
    assert_eq!(j["next"]["title"], "Someone awake");
    assert!(j["buttons"]
        .as_array()
        .unwrap()
        .iter()
        .all(|b| b["act"] != "story_play"));
    assert!(g.act("story_play", "").is_err());
    assert!(g.endings.contains(&"someone_awake".to_string()));
}

/// T42: a route's fights open on the map only after its ending: the last
/// ferry's first fight shows after leave_together, the beacon stair does
/// not.
#[test]
fn a_route_opens_only_after_its_ending() {
    let g = Game::new();
    let at = |g: &Game, id: &str| g.arenas.iter().position(|a| a.id == id).unwrap();
    assert!(!g.revealed(at(&g, "act3_ferry_1")));
    let g = ended("leave_together", 0);
    assert!(g.revealed(at(&g, "act3_ferry_1")));
    assert!(!g.revealed(at(&g, "act3_ferry_2")));
    assert!(!g.revealed(at(&g, "act3_light_1")));
}

/// T44: the story menu shows the story's state. Five missions in, with
/// lean 0, the convoy lost (evacuees 0), the Holdouts at 2, Pim with the
/// hero and no cruelty: Dell is gone (evacuees >= 1 fails), Halvard is with
/// you (lean <= 3), Tamsin is gone (lean >= 1 fails), Pim is with you
/// (met at Arena 5, brutality <= 4, pim 1); the side mark is at Halvard's
/// end; and the ending it heads for is Stay and clear (lean <= 1 and the
/// Holdouts at 2 or more; the two endings above it need the Holdouts gone
/// or brutality 5).
#[test]
fn the_story_menu_shows_where_the_story_stands() {
    let mut g = Game::new();
    let mut r = g.new_run();
    r.next = 5;
    for (k, v) in [
        ("lean", 0),
        ("evacuees", 0),
        ("remnant", 2),
        ("pim", 1),
        ("brutality", 0),
    ] {
        r.vars.insert(k.into(), v);
    }
    g.run = Some(r);
    let st = g.state_ui();
    let status = |id: &str| {
        st["cast"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .unwrap()["status"]
            .clone()
    };
    assert_eq!(
        [status("dell"), status("halvard"), status("tamsin"), status("pim")],
        ["gone", "with", "gone", "with"]
    );
    assert_eq!(st["side"]["pct"], 0);
    assert_eq!(st["heading_for"], "Stay and clear");
    // sent away (pim 0), Pim is gone though his canon condition holds
    if let Some(r) = g.run.as_mut() {
        r.vars.insert("pim".into(), 0);
    }
    let st = g.state_ui();
    let pim = st["cast"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "pim")
        .unwrap()["status"]
        .clone();
    assert_eq!(pim, "gone");
}

/// T44: after the ending's own lines (five for leave_together), the ending
/// screen goes on into act three's opening: its heading says so, its title
/// is the route's, and its first line is the opening's.
#[test]
fn the_ending_goes_on_into_act_three() {
    let mut g = ended("leave_together", 0);
    g.ending_now = Some((tool_core::game::run::INTERLUDE, 5));
    g.screen = Screen::Ending;
    let u = g.ui()["ending"].clone();
    assert_eq!(u["heading"], "Act three begins");
    // T64: Astra's opening (act3_text.json)
    assert_eq!(u["title"], "Across the water");
    assert!(u["line"]["text"]
        .as_str()
        .unwrap()
        .starts_with("You keep the convoy together"));
}

/// T47: an ending plays over its drawn shots: leave_together's own lines
/// over the quay, act three's opening over the ferry on the water. The
/// camera runs from the shot's start to its end over 480 ticks: the quay's
/// moves x from 5 to -5, so at 240 ticks it is at 0.
#[test]
fn an_ending_plays_over_its_cutscene() {
    let mut g = ended("leave_together", 0);
    g.ending_now = Some((tool_core::game::run::INTERLUDE, 0));
    g.screen = Screen::Ending;
    assert_eq!(g.ui()["ending"]["shot"]["picture"], "art/cutscenes/ferry_end.png");
    assert_eq!(g.ui()["ending"]["shot"]["x"], 5);
    for _ in 0..240 {
        g.step(Input::bits(0));
    }
    assert_eq!(g.ui()["ending"]["shot"]["x"], 0);
    for _ in 0..5 {
        step(&mut g, B_LIGHT);
    }
    assert_eq!(
        g.ui()["ending"]["shot"]["picture"],
        "art/cutscenes/ferry_open.png"
    );
}

/// T42, T43: an act-three route has a map of its own: after leave_together
/// the last ferry's world (6, the fourth route) shows its one reached fight
/// and none of the story's 21.
#[test]
fn a_route_has_its_own_map() {
    let mut g = ended("leave_together", 0);
    g.act("start", "").unwrap();
    g.act("world", "6").unwrap();
    let nodes = g.ui()["story"]["map"]["nodes"].as_array().unwrap().len();
    assert_eq!(nodes, 1);
}

/// T55: after a story fight's scene and after an answer, a corner window
/// shows the story's numbers that moved, looping from the old value to the
/// new: held at the old for 30 ticks, moving for 60, held at the new, every
/// 150 ticks, for 600. At Arena 2, answer a ("wait") brings one more
/// evacuee into the convoy.
#[test]
fn a_corner_window_shows_the_storys_numbers_moving() {
    let mut g = Game::new();
    let mut r = g.new_run();
    r.next = 1;
    g.run = Some(r);
    assert!(g.ui()["stat_pop"].is_null());
    story_fight(&mut g, true);
    g.act("talk", "").unwrap();
    for _ in 0..20 {
        if g.ui()["talk"]["choosing"] == true {
            break;
        }
        step(&mut g, B_LIGHT);
    }
    let before = g.run.clone().unwrap().vars["evacuees"];
    g.act("answer", "0").unwrap();
    assert_eq!(g.run.clone().unwrap().vars["evacuees"], before + 1);
    let p = g.ui()["stat_pop"].clone();
    assert_eq!(p["title"], "Your choice");
    let row = p["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["label"] == "The convoy")
        .unwrap()
        .clone();
    assert_eq!(
        (row["from"].as_i64(), row["to"].as_i64()),
        (Some(before as i64), Some(before as i64 + 1))
    );
    assert_eq!(row["now"], row["from"], "it starts at the old number");
    assert_eq!(row["delta"], "+1");
    for _ in 0..90 {
        g.step(Input::bits(0));
    }
    assert_eq!(
        g.ui()["stat_pop"]["rows"][0]["now"],
        row["to"],
        "and moves to the new"
    );
    for _ in 0..60 {
        g.step(Input::bits(0));
    }
    assert_eq!(g.ui()["stat_pop"]["rows"][0]["now"], row["from"], "then loops");
    for _ in 0..450 {
        g.step(Input::bits(0));
    }
    assert!(g.ui()["stat_pop"].is_null(), "gone after 600 ticks");
}

/// T55: the fight's own part shows as its scene opens: Arena 1 won with
/// one spared ("merciful") adds one to mercy, before any answer.
#[test]
fn the_window_shows_what_the_fight_did_as_its_scene_opens() {
    let mut g = Game::new();
    let mut r = g.new_run();
    let mut fight = vec![0; tool_core::story::cond::FIGHT.len()];
    fight[0] = 1;
    fight[2] = 1;
    r.pending = Some(fight);
    g.run = Some(r);
    g.act("story_play", "").unwrap();
    assert_eq!(g.screen, Screen::Talk);
    let p = g.ui()["stat_pop"].clone();
    assert_eq!(p["title"], "After the fight");
    let row = &p["rows"][0];
    assert_eq!(
        (row["label"].as_str(), row["delta"].as_str()),
        (Some("Mercy"), Some("+1"))
    );
}
