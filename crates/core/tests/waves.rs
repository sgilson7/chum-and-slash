//! Act four, Part A (T60): waves, the kneel per wave, the drifter, the hush,
//! Arenas 22 to 30 and the swarm's mother. Expected values are worked by
//! hand from data/combat.json and data/arenas.json in the comments; no test
//! compares a value with the function that made it. The one recorded value,
//! `before_waves.json`, was printed at 6d18941, before act four's code, so
//! it compares this build with the one before it, not with itself.

use tool_core::game::{Game, Screen};
use tool_core::world::*;

// ------------------------------------------------------- the fingerprint

/// FNV-1a over a string, 64 bits: a fingerprint of a whole fight.
fn fnv(h: u64, s: &str) -> u64 {
    s.bytes()
        .fold(h, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

/// What a tick of a fight shows: the hero, each body and each bolt, by the
/// fields that existed before act four (so a field added since does not
/// change the print).
fn frame(g: &Game) -> String {
    let w = &g.world;
    let h = &w.hero;
    let mut s = format!(
        "{} {:?} {:?} {} {} {} {} {}|",
        g.screen.name(),
        h.pos,
        h.vel,
        h.yaw,
        h.health,
        h.stamina,
        h.anim.clip,
        h.anim.tick
    );
    for e in &w.enemies {
        s += &format!(
            "{} {} {:?} {:?} {} {} {} {} {} {} {} {}|",
            e.id,
            e.kind,
            e.pos,
            e.vel,
            e.yaw,
            e.state.name(),
            e.health,
            e.stun,
            e.anim.clip,
            e.anim.tick,
            e.mercy,
            e.spared
        );
    }
    for b in &w.bolts {
        s += &format!("{:?}|", b.pos);
    }
    s
}

/// Plays arena `i` from the fights menu for 1500 ticks of scripted presses
/// (lights, heavies, a launcher, a jump with an air light, the whirl, the
/// grab, walking in) and folds every tick into one fingerprint.
fn fingerprint(i: usize) -> u64 {
    let mut g = Game::new();
    g.act("fight", &i.to_string()).unwrap();
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for t in 0..1500u32 {
        let bits = match t % 60 {
            0 | 20 => B_LIGHT,
            10 => B_HEAVY,
            30 => B_LAUNCH,
            40 => B_JUMP,
            44 => B_LIGHT,
            50 => B_MOD | B_LIGHT,
            55 => B_GRAB,
            _ => B_FWD,
        };
        g.step(Input::bits(bits));
        h = fnv(h, &frame(&g));
        if g.screen != Screen::Fight {
            break;
        }
    }
    h
}

/// The fights that were in the game before act four: every arena and drill
/// up to `drill_staff`, the last before Arenas 22 to 30.
fn before_act_four() -> Vec<(usize, String)> {
    let g = Game::new();
    let last = g.arenas.iter().position(|a| a.id == "drill_staff").unwrap();
    (0..=last).map(|i| (i, g.arenas[i].id.clone())).collect()
}

/// Kit step 1: Arenas 1 to 21, the drills and act three play exactly as
/// they did before waves came in: each fight's fingerprint over 1500 ticks
/// matches the one printed at 6d18941 (`record_the_fingerprints`, run there
/// with `--ignored --nocapture`).
#[test]
fn an_arena_without_waves_plays_as_before() {
    let want: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("fixtures/before_waves.json")).unwrap();
    let fights = before_act_four();
    assert_eq!(
        fights.len(),
        79,
        "79 fights before act four, Arena 1 to drill_staff"
    );
    assert_eq!(want.len(), 79);
    for (i, id) in fights {
        let got = format!("{:016x}", fingerprint(i));
        assert_eq!(Some(&got), want.get(&id), "{id} (arena {i}) plays differently");
    }
}

#[test]
#[ignore]
fn record_the_fingerprints() {
    let mut out = std::collections::BTreeMap::new();
    for (i, id) in before_act_four() {
        out.insert(id, format!("{:016x}", fingerprint(i)));
    }
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
