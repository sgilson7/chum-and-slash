//! T51 (CS-Q42, CS-Q43, CS-Q44): the hero's skins and Tamsin's staff, each
//! earned at an ending.

use tool_core::fx;
use tool_core::game::Game;
use tool_core::geom::{v3, V3};
use tool_core::model;
use tool_core::world::*;

fn ahead(m: i32) -> V3 {
    v3(0, 0, -m)
}

fn with(weapon: &str, kind: &str, mm: i32) -> (World, u32) {
    let mut w = World::new();
    w.dress("", weapon);
    let id = w.spawn(kind, ahead(model::mm(mm)), fx::HALF).unwrap();
    (w, id)
}

fn tap(w: &mut World, bits: u32) -> Vec<Event> {
    let mut e = w.tick(Input::bits(bits));
    e.extend(w.tick(Input::bits(0)));
    e
}

fn settle(w: &mut World) {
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
        w.tick(Input::bits(0));
    }
}

fn hit(w: &mut World, bits: u32) {
    tap(w, bits);
    settle(w);
}

fn still(w: &mut World, id: u32) {
    let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
    e.brain.with_tree("big_dog", 1);
}

/// Every skin is on the hero's joints, so every clip plays on it, and keeps
/// the tool; dressing in the staff swaps the tool's parts for the staff's on
/// the same joint and nothing else.
#[test]
fn every_skin_wears_the_heros_joints_and_the_staff_takes_the_tools_place() {
    let models = model::shipped();
    let hero = &models["hero"];
    let rules = Rules::shipped();
    // the five endings' skins and the raccoon Raycoon's link holds (T78)
    assert_eq!(rules.skins.len(), 6);
    let tool = hero.joints.iter().position(|j| j.name == "tool").unwrap();
    let tool_parts = |m: &model::Model| {
        m.parts
            .iter()
            .filter(|p| p.joint == tool)
            .cloned()
            .collect::<Vec<_>>()
    };
    for k in &rules.skins {
        let m = model::dressed(&models, &k.id, "");
        assert_eq!(m.joints, hero.joints, "{} has the hero's joints", k.id);
        assert_ne!(m.parts, hero.parts, "{} looks different", k.id);
        assert_eq!(tool_parts(&m), tool_parts(hero), "{} holds the tool", k.id);
        let staffed = model::dressed(&models, &k.id, "staff");
        assert!(tool_parts(&staffed).iter().any(|p| p.colour == "staff_wood"));
        assert!(
            !tool_parts(&staffed).iter().any(|p| p.role == "blade"),
            "the staff has no blade"
        );
        let others = |m: &model::Model| {
            m.parts
                .iter()
                .filter(|p| p.joint != tool)
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(others(&staffed), others(&m), "only the tool's parts change");
    }
    assert_eq!(
        model::dressed(&models, "", "").parts,
        hero.parts,
        "no skin is the hero"
    );
}

/// CS-Q42, CS-Q43: a skin or the staff is locked until its ending has been
/// reached; then it can be chosen, and the save keeps the endings and the
/// choice. A new run keeps them too.
#[test]
fn skins_and_the_staff_open_at_their_endings_and_are_saved() {
    let mut g = Game::new();
    assert!(
        g.act("skin", "trawlerman").is_err(),
        "locked before The last ferry"
    );
    assert!(g.act("weapon", "staff").is_err(), "locked before A shared shore");
    let look = g.look_ui();
    assert_eq!(
        look["skins"].as_array().unwrap().len(),
        6,
        "the hero and five skins"
    );
    assert!(look["skins"][1]["locked"].as_bool().unwrap());
    g.reached("leave_together");
    g.reached("shared_shore");
    g.reached("shared_shore");
    assert_eq!(g.endings, ["leave_together", "shared_shore"]);
    g.act("skin", "trawlerman").unwrap();
    g.act("weapon", "staff").unwrap();
    assert!(g.act("skin", "knight").is_err(), "The hollow city not reached");
    assert_eq!(g.world.weapon, "staff");
    let strings: Vec<&str> = g.world.rules.combos.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        strings,
        ["still_water", "turning_tide", "first_launch"],
        "the staff's own strings"
    );
    let text = g.save_text();
    let mut h = Game::new();
    h.act("load_save", &text).unwrap();
    assert_eq!((h.skin.as_str(), h.weapon.as_str()), ("trawlerman", "staff"));
    assert_eq!(h.endings, g.endings);
    assert_eq!(h.world.weapon, "staff", "dressed on load");
    h.act("story_new", "").unwrap();
    assert_eq!(h.endings, g.endings, "a new run keeps the endings");
    // a fight is fought in them; a drill in its own weapon
    h.act("arena", "1").unwrap();
    assert_eq!(h.world.weapon, "staff");
    assert!(h.world.models["hero"].parts.iter().any(|p| p.colour == "slicker"));
    let drill = h.arenas.iter().position(|a| a.id == "drill_undertow").unwrap();
    h.act("arena", &drill.to_string()).unwrap();
    assert_eq!(h.world.weapon, "", "the tool's drill is the tool's");
    let drill = h.arenas.iter().position(|a| a.id == "drill_staff").unwrap();
    let mut k = Game::new();
    k.act("arena", &drill.to_string()).unwrap();
    assert_eq!(k.world.weapon, "staff", "the staff's drill, staff or not");
}

/// CS-Q44: the brute's guard is 6. With the tool, light then heavy adds
/// 1+2 = 3 and holds; with the staff (stagger tripled) it adds 3+6 = 9 and
/// breaks it. Its light deals 9, not 10.
#[test]
fn the_staff_breaks_a_guard_in_fewer_hits_for_a_little_less_damage() {
    let (mut w, id) = with("staff", "brute", 2600);
    still(&mut w, id);
    let full = w.enemy(id).unwrap().health;
    hit(&mut w, B_LIGHT);
    assert_eq!(full - w.enemy(id).unwrap().health, 9);
    assert_eq!(w.enemy(id).unwrap().strain, 3);
    hit(&mut w, B_HEAVY);
    assert_eq!(w.enemy(id).unwrap().state, State::Stunned, "two hits break it");
    let (mut w, id) = with("", "brute", 2600);
    still(&mut w, id);
    for b in [B_LIGHT, B_HEAVY] {
        hit(&mut w, b);
    }
    assert_eq!(w.enemy(id).unwrap().state, State::Idle, "the tool needs more");
}

/// CS-Q44: with the staff the last enemy kneels to be spared at a third of
/// its health (a dog of 60 at 19 or less), not only when it runs out; with the tool
/// it fights on. Not the drills or the sandbox (spare off).
#[test]
fn with_the_staff_the_last_one_kneels_at_a_third() {
    let (mut w, id) = with("staff", "dog", 1600);
    w.spare_on = true;
    w.enemies[0].health = 26;
    hit(&mut w, B_LIGHT);
    let e = w.enemy(id).unwrap();
    assert!(e.mercy && e.state == State::Down, "26 - 9 = 17 of 60: it kneels");
    let (mut w, id) = with("staff", "dog", 1600);
    w.spare_on = true;
    w.enemies[0].health = 30;
    hit(&mut w, B_LIGHT);
    let e = w.enemy(id).unwrap();
    assert!(
        !e.mercy && e.health == 21,
        "21 of 60 is over a third: it fights on"
    );
    let (mut w, id) = with("", "dog", 1600);
    w.spare_on = true;
    w.enemies[0].health = 26;
    hit(&mut w, B_LIGHT);
    assert!(!w.enemy(id).unwrap().mercy, "the tool: it fights on at 16");
    let (mut w, id) = with("staff", "dog", 1600);
    w.enemies[0].health = 26;
    hit(&mut w, B_LIGHT);
    assert!(!w.enemy(id).unwrap().mercy, "no spare in a drill");
}

/// T52: the playtest button. Without `?playtest` there is no button and the
/// action is refused; with it, one press reaches every ending (so every
/// skin and the staff open, and the save keeps them) and opens every fight
/// on the map, act three's included.
#[test]
fn the_playtest_button_opens_everything_only_when_asked_for() {
    let mut g = Game::new();
    assert!(g.look_ui()["playtest"].is_null());
    assert!(g.act("unlock_all", "").is_err());
    assert!(g.endings.is_empty());
    assert!(!(0..g.arenas.len()).all(|i| g.revealed(i)));
    g.act("playtest", "1").unwrap();
    assert_eq!(g.look_ui()["playtest"]["act"], "unlock_all");
    g.act("unlock_all", "").unwrap();
    // T64: act two's six endings (the interludes) and act four's five
    assert_eq!(g.endings.len(), 11);
    assert!(g.look_ui()["playtest"].is_null(), "pressed once");
    for k in ["trawlerman", "doorman", "strongman", "knight", "diver"] {
        g.act("skin", k).unwrap();
    }
    g.act("weapon", "staff").unwrap();
    assert!((0..g.arenas.len()).all(|i| g.revealed(i)), "every fight open");
    let mut h = Game::new();
    h.act("load_save", &g.save_text()).unwrap();
    assert_eq!(h.endings.len(), 11, "the endings are saved");
}
