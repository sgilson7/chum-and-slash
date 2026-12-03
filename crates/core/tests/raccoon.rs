//! T78 (CS-Q59 A, CS-Q60 A): the raccoon, a hidden hero. It is open from
//! the start on the game Raycoon's link loads (`?for=raycoon`) and hidden on
//! every other; it is drawn a third bigger, and it fights as the hero does.

use tool_core::fx::ONE;
use tool_core::game::Game;
use tool_core::render::{Batch, INSTANCE_VALUES};
use tool_core::scene;
use tool_core::world::Rules;

fn skin_values(g: &Game) -> Vec<String> {
    g.look_ui()["skins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["value"].as_str().unwrap().to_string())
        .collect()
}

/// On the usual game the picker shows the hero and the five endings' skins,
/// not the raccoon, and choosing it is refused; a word that is not
/// Raycoon's link opens nothing either.
#[test]
fn the_raccoon_is_hidden_from_the_usual_game() {
    for link in [None, Some("rahul"), Some("")] {
        let mut g = Game::new();
        if let Some(l) = link {
            g.act("for", l).unwrap();
        }
        let v = skin_values(&g);
        assert_eq!(
            v,
            ["", "trawlerman", "doorman", "strongman", "knight", "diver"],
            "{link:?}"
        );
        assert!(g.act("skin", "raccoon").is_err(), "{link:?}");
    }
}

/// On Raycoon's link the raccoon is a seventh choice, open before any
/// ending, and wearing it puts its tail on the hero.
#[test]
fn raycoons_link_opens_the_raccoon_from_the_start() {
    let mut g = Game::new();
    g.act("for", "raycoon").unwrap();
    let look = g.look_ui();
    let skins = look["skins"].as_array().unwrap();
    assert_eq!(skins.len(), 7);
    assert_eq!(skins[6]["value"], "raccoon");
    assert_eq!(skins[6]["locked"], false);
    assert_eq!(skins[6]["label"], "The raccoon");
    // the endings' skins stay locked until earned
    assert_eq!(skins[1]["locked"], true);
    g.act("skin", "raccoon").unwrap();
    assert_eq!(g.worn_skin(), "raccoon");
    let hm = &g.world.models["hero"];
    assert!(
        hm.parts.iter().any(|p| p.role == "tail"),
        "the raccoon's tail is on the hero"
    );
    assert_eq!(g.world.hero_scale, ONE * 133 / 100);
}

/// The raccoon fights as the hero does: the same moves, damage, reach and
/// strings as the tool's.
#[test]
fn the_raccoon_fights_as_the_hero_does() {
    let mut g = Game::new();
    g.act("for", "raycoon").unwrap();
    g.act("skin", "raccoon").unwrap();
    let shipped = Rules::shipped();
    for (name, m) in &shipped.moves {
        let r = &g.world.rules.moves[name];
        assert_eq!(
            (r.damage, r.reach_mm, r.stagger),
            (m.damage, m.reach_mm, m.stagger),
            "{name}"
        );
    }
    assert_eq!(g.world.rules.combos.len(), shipped.combos.len());
    assert_eq!(g.world.weapon, "");
}

/// The highest part the scene draws for the hero, in Q16 metres, with no
/// enemies about.
fn top(g: &Game) -> i64 {
    let mut b = Batch::new();
    scene::bodies(&g.world, ONE, &mut b);
    let (values, _) = b.finish();
    values.chunks(INSTANCE_VALUES).map(|c| c[7] as i64).max().unwrap()
}

/// The scene draws the raccoon a third bigger than its model, standing on
/// the same ground: its top is 133/100 as high as at the model's own size.
#[test]
fn the_raccoon_is_drawn_a_third_bigger() {
    let mut g = Game::new();
    g.act("for", "raycoon").unwrap();
    g.act("skin", "raccoon").unwrap();
    assert!(g.world.enemies.is_empty());
    let big = top(&g);
    g.world.hero_scale = ONE;
    let own = top(&g);
    let want = own * 133 / 100;
    assert!(
        (big - want).abs() * 100 <= want,
        "top {big}, want about {want} (own size {own})"
    );
}
