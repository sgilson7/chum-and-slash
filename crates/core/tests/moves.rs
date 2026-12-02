//! T57: the pause card's Moves screen. Every move and string combat.json
//! defines is on it, each with a video on disk that its demo can record;
//! the pad and the keys move through it and go back to the pause card.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use tool_core::game::moves::{every_entry, MoveList};
use tool_core::game::{Game, Screen};
use tool_core::world::*;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn combat() -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(root().join("data/combat.json")).unwrap()).unwrap()
}

fn paused() -> Game {
    let mut g = Game::new();
    g.act("sandbox", "").unwrap();
    g.act("pause", "").unwrap();
    g
}

fn names(ui: &serde_json::Value) -> Vec<String> {
    ui["moves"]["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["items"].as_array().unwrap().iter())
        .map(|i| i["name"].as_str().unwrap().to_string())
        .collect()
}

fn text(key: &str) -> String {
    let t: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root().join("data/text.json")).unwrap()).unwrap();
    t[key]
        .as_str()
        .unwrap_or_else(|| panic!("no text {key}"))
        .to_string()
}

/// The pause card offers Moves, in the fights and the sandbox alike, and
/// its button opens the Moves screen.
#[test]
fn the_pause_card_opens_moves() {
    for sandbox in [true, false] {
        let mut g = Game::new();
        if sandbox {
            g.act("sandbox", "").unwrap();
        } else {
            g.act("fight", "0").unwrap();
        }
        g.act("pause", "").unwrap();
        let ui = g.ui();
        let moves = ui["buttons"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["act"] == "moves")
            .expect("a Moves button on the pause card");
        assert_eq!(moves["label"], "Moves");
        g.act("moves", "").unwrap();
        assert_eq!(g.screen, Screen::Moves);
        assert_eq!(g.ui()["screen"], "moves");
    }
}

/// Every move in combat.json is shown by a Moves entry or is the finisher
/// of a string shown there; every string (the tool's, each weapon's and
/// the air strings) has its own entry, named as the fights menu names it.
#[test]
fn moves_lists_every_move_and_string_combat_json_defines() {
    let c = combat();
    let list = MoveList::shipped();
    let mut shown: BTreeSet<String> = list.moves.iter().flat_map(|m| m.covers.iter().cloned()).collect();
    let mut strings: Vec<(String, String)> = Vec::new();
    for s in c["combos"].as_array().unwrap() {
        strings.push((String::new(), s["name"].as_str().unwrap().into()));
        for f in s["finishers"].as_array().unwrap() {
            shown.insert(f.as_str().unwrap().into());
        }
    }
    for s in c["air_combos"].as_array().unwrap() {
        strings.push((String::new(), s["name"].as_str().unwrap().into()));
        shown.insert(s["finisher"].as_str().unwrap().into());
    }
    for (w, spec) in c["weapons"].as_object().unwrap() {
        for s in spec["combos"].as_array().unwrap() {
            strings.push((w.clone(), s["name"].as_str().unwrap().into()));
            for f in s["finishers"].as_array().unwrap() {
                shown.insert(f.as_str().unwrap().into());
            }
        }
    }
    for m in c["moves"].as_object().unwrap().keys() {
        assert!(shown.contains(m), "combat.json's move {m} is on no Moves entry");
    }
    // the screen itself, with the tool and with each weapon in hand
    let mut weapons: Vec<String> = vec![String::new()];
    weapons.extend(c["weapons"].as_object().unwrap().keys().cloned());
    for w in &weapons {
        let mut g = Game::new();
        if !w.is_empty() {
            let ending = g.world.rules.weapons[w].ending.clone();
            g.endings.push(ending);
            g.act("weapon", w).unwrap();
        }
        g.act("sandbox", "").unwrap();
        g.act("pause", "").unwrap();
        g.act("moves", "").unwrap();
        let on = names(&g.ui());
        for m in &list.moves {
            assert!(
                on.contains(&text(&format!("moves.name.{}", m.id))),
                "{w}: {} missing",
                m.id
            );
        }
        let in_hand: Vec<&String> = strings
            .iter()
            .filter(|(sw, _)| sw == w || (w.is_empty() && sw.is_empty()))
            .map(|(_, n)| n)
            .collect();
        let air: Vec<String> = c["air_combos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["name"].as_str().unwrap().to_string())
            .collect();
        for n in in_hand.into_iter().chain(air.iter()) {
            assert!(
                on.contains(&text(&format!("combo.{n}"))),
                "{w}: string {n} missing"
            );
        }
    }
}

/// Every entry, for any weapon, names a video in web/moves/ that exists,
/// a line about it, and a demo whose drill plays to its end with no step
/// started again, so the video shows the move done cleanly.
#[test]
fn every_entry_has_a_video_on_disk_and_a_demo_that_finishes() {
    let es = every_entry();
    assert!(es.len() > 20, "{} entries", es.len());
    for e in &es {
        assert!(
            root().join("web").join(e.video()).is_file(),
            "no video {}",
            e.video()
        );
        text(&e.about);
        text(&e.name);
        let mut g = Game::new();
        g.act("demo", &e.id).unwrap();
        assert_eq!(g.screen, Screen::Fight, "{}", e.id);
        let mut t = 0;
        while g.demo.as_ref().is_some_and(|d| !d.done) {
            g.step(Input::bits(B_SKIP | B_LIGHT));
            t += 1;
            assert!(t < 2400, "{}: the demo did not finish", e.id);
        }
        assert_eq!(g.tutorial.retries, 0, "{}: a step was started again", e.id);
        assert_eq!(g.screen, Screen::Fight, "{}: a demo is never won", e.id);
        assert!(
            g.world.weapon == e.weapon,
            "{}: filmed with the wrong weapon",
            e.id
        );
    }
}

/// The pad moves the pick down and up (wrapping at the ends), A does
/// nothing, and B goes back to the pause card with Moves focused; Start
/// and Escape go back too.
#[test]
fn the_pad_moves_the_pick_and_b_goes_back() {
    let mut g = paused();
    g.act("moves", "").unwrap();
    let picked = |g: &Game| -> String { g.ui()["moves"]["shown"]["name"].as_str().unwrap().to_string() };
    let first = picked(&g);
    assert_eq!(first, "Light attacks");
    let tap = |g: &mut Game, b: u32| {
        g.step(Input::bits(b));
        g.step(Input::bits(0));
    };
    tap(&mut g, B_BACK);
    assert_eq!(picked(&g), "Heavy attacks");
    assert_eq!(g.ui()["moves"]["shown"]["video"], "moves/heavy.webm");
    tap(&mut g, B_JUMP);
    assert_eq!(g.screen, Screen::Moves, "A leaves the screen open");
    assert_eq!(picked(&g), "Heavy attacks", "A changes nothing");
    tap(&mut g, B_FWD);
    tap(&mut g, B_FWD);
    let n = names(&g.ui()).len();
    assert_eq!(g.moves_at, n - 1, "up from the first wraps to the last");
    tap(&mut g, B_LAUNCH);
    assert_eq!(g.screen, Screen::Paused);
    let ui = g.ui();
    assert_eq!(ui["buttons"][1]["act"], "moves");
    // on a pad the focus is shown; it rests on Moves
    // (a press the menu has not stepped on yet only names the device)
    g.pad(vec![true], vec![0, 0, 0, 0], "Xbox Wireless Controller");
    assert_eq!(g.ui()["buttons"][1]["focus"], true, "B leaves the focus on Moves");
    // Start / Options goes back too, and Escape on the keyboard
    g.act("moves", "").unwrap();
    tap(&mut g, B_SKIP);
    assert_eq!(g.screen, Screen::Paused);
    g.act("moves", "").unwrap();
    g.key("Escape", true);
    assert_eq!(g.screen, Screen::Paused);
}

/// A click picks an entry; the keys shown follow the device in use.
#[test]
fn a_click_picks_and_the_keys_follow_the_device() {
    let mut g = paused();
    g.act("moves", "").unwrap();
    g.act("move", "4").unwrap();
    let ui = g.ui();
    assert_eq!(ui["moves"]["shown"]["name"], "Dash Strike");
    assert_eq!(ui["moves"]["shown"]["keys"], "Q + Right click");
    assert_eq!(ui["moves"]["groups"][0]["items"][4]["picked"], true);
    g.pad(
        vec![true],
        vec![0, 0, 0, 0],
        "DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c)",
    );
    let ui = g.ui();
    assert_eq!(ui["moves"]["shown"]["keys"], "L1 + Triangle");
    assert_eq!(ui["moves"]["hint"], "D-pad: choose · Circle: back");
}
