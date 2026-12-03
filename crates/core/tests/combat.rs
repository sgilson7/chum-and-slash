//! Sam's combat rules, each held by a test (CS-2 to CS-9, M3, M4).
//! Expected values are worked from data/combat.json by hand in the
//! comments; no test compares a value with the function that made it.

use tool_core::fx::{self, ONE};
use tool_core::geom::{facing, v3, V3};
use tool_core::world::*;

fn ahead(m: i32) -> V3 {
    // the hero faces -z at yaw 0
    v3(0, 0, -m)
}

/// A world with the hero at the origin and one enemy `mm` ahead.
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

fn run(w: &mut World, n: u32, bits: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..n {
        out.extend(w.tick(Input::bits(bits)));
    }
    out
}

/// Ticks until the hero may start the next move (its cancel tick, or the
/// move's end), at most `limit`.
fn until_ready(w: &mut World, limit: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..limit {
        let ready = match &w.hero.act {
            None => true,
            Some(a) => {
                let c = &w.clips[&a.name];
                c.events.cancel.is_some_and(|k| w.hero.anim.tick >= k) || c.done(w.hero.anim.tick)
            }
        };
        if ready && w.hero.hitstop == 0 {
            break;
        }
        out.extend(w.tick(Input::bits(0)));
    }
    out
}

/// Presses each button in turn, each as soon as the last move allows.
fn string(w: &mut World, presses: &[u32]) -> Vec<Event> {
    let mut out = Vec::new();
    for &p in presses {
        out.extend(tap(w, p));
        out.extend(until_ready(w, 80));
    }
    out
}

fn names(ev: &[Event], kind: &str) -> Vec<String> {
    ev.iter()
        .filter(|e| e.kind == kind)
        .map(|e| e.name.clone())
        .collect()
}

/// CS-2: in the tick a hit lands, the enemy reacts (stagger or shake),
/// both bodies stop (hit-stop), a hit sound plays and the pad rumbles.
#[test]
fn every_landed_hit_is_told_four_ways() {
    for (kind, button, sound, rumble) in [
        ("dog", B_LIGHT, "hit_light", "light_hit"),
        ("dog", B_HEAVY, "hit_heavy", "heavy_hit"),
        ("big_dog", B_LIGHT, "hit_light", "light_hit"),
    ] {
        let (mut w, id) = with(kind, 1600);
        w.tick(Input::bits(button));
        let mut found = false;
        for _ in 0..40 {
            let ev = w.tick(Input::bits(0));
            if ev.iter().any(|e| e.kind == "hit") {
                let e = w.enemy(id).unwrap();
                assert!(
                    matches!(e.reaction, "staggers" | "shakes"),
                    "{kind}: reaction {}",
                    e.reaction
                );
                assert!(e.hitstop > 0 && w.hero.hitstop > 0, "{kind}: hit-stop on both");
                assert!(
                    names(&ev, "sound").contains(&sound.to_string()),
                    "{kind}: {sound} in {ev:?}"
                );
                assert!(
                    names(&ev, "rumble").contains(&rumble.to_string()),
                    "{kind}: {rumble} in {ev:?}"
                );
                found = true;
                break;
            }
        }
        assert!(found, "{kind}: the hit landed");
    }
}

/// CS-2: a swing at nothing gives the miss sound and no hit sound, no
/// rumble, no hit-stop.
#[test]
fn a_miss_sounds_unlike_a_hit() {
    let mut w = World::new();
    let mut ev = tap(&mut w, B_LIGHT);
    ev.extend(run(&mut w, 30, 0));
    let sounds = names(&ev, "sound");
    assert_eq!(sounds, ["swing"]);
    assert!(names(&ev, "rumble").is_empty());
    assert_eq!(w.hero.hitstop, 0);
}

/// CS-3: ground strings and jumps leave stamina alone; sprinting, a move
/// in the air (600) and an ability (3000) spend it.
#[test]
fn only_sprint_air_moves_and_abilities_spend_stamina() {
    let mut w = World::new();
    let full = w.rules.stamina.max;
    string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_LAUNCH]);
    run(&mut w, 60, 0);
    assert_eq!(w.hero.stamina, full, "ground moves are free");
    tap(&mut w, B_JUMP);
    assert_eq!(w.hero.stamina, full, "a jump is free (CS-Q9)");
    tap(&mut w, B_LIGHT);
    assert_eq!(w.hero.stamina, full - 600, "an air light costs 600");
    run(&mut w, 120, 0);
    let before = w.hero.stamina;
    run(&mut w, 2, B_FWD | B_SPRINT);
    assert!(w.hero.stamina < before, "sprinting costs");
    let mut w = World::new();
    tap(&mut w, B_MOD | B_LIGHT);
    assert_eq!(w.hero.stamina, full - 3000, "the Whirlwind Strike costs 3000");
}

/// CS-5: a launcher lifts a stunned enemy and not an unstunned one.
#[test]
fn launcher_lifts_only_a_stunned_enemy() {
    // a launcher as the first hit finds the dog unstunned: no lift
    let (mut w, id) = with("dog", 1600);
    string(&mut w, &[B_LAUNCH]);
    assert_ne!(
        w.enemy(id).unwrap().state,
        State::Airborne,
        "unstunned: not lifted"
    );
    let (mut w, id) = with("dog", 1600);
    string(&mut w, &[B_LIGHT]);
    assert_eq!(w.enemy(id).unwrap().state, State::Stunned, "one hit stuns a dog");
    run(&mut w, 20, 0);
    string(&mut w, &[B_LAUNCH]);
    assert_eq!(w.enemy(id).unwrap().state, State::Airborne, "stunned: lifted");
}

/// CS-4: an air hit does half again. air_light does 9 on the ground, so
/// 9 × 3 / 2 = 13 in the air (integer).
#[test]
fn air_hits_deal_half_again() {
    let (mut w, id) = with("dog", 1600);
    string(&mut w, &[B_LIGHT]);
    run(&mut w, 20, 0);
    string(&mut w, &[B_LAUNCH]);
    assert_eq!(w.enemy(id).unwrap().state, State::Airborne);
    tap(&mut w, B_JUMP);
    run(&mut w, 8, 0);
    let mut ev = tap(&mut w, B_LIGHT);
    ev.extend(run(&mut w, 20, 0));
    let hit = ev
        .iter()
        .find(|e| e.kind == "hit" && e.name == "air_light")
        .expect("the air light landed");
    assert_eq!(hit.b, 13);
}

fn recovering(w: &World) -> bool {
    w.hero.combo.recovery > 0
}

/// CS-7: four lights in a row, then a recovery.
#[test]
fn light_string_caps_at_four() {
    let mut w = World::new();
    let ev = string(&mut w, &[B_LIGHT, B_LIGHT, B_LIGHT]);
    assert!(names(&ev, "recovery").is_empty());
    let mut ev = tap(&mut w, B_LIGHT);
    ev.extend(run(&mut w, 40, 0));
    assert_eq!(names(&ev, "recovery"), ["cap"]);
}

/// CS-7: three heavies in a row, then a recovery.
#[test]
fn heavy_caps_at_three() {
    let mut w = World::new();
    let mut ev = string(&mut w, &[B_HEAVY, B_HEAVY, B_HEAVY]);
    ev.extend(run(&mut w, 60, 0));
    assert_eq!(names(&ev, "recovery"), ["cap"]);
}

/// CS-7: alternating never reaches a run cap, so the string runs to six.
#[test]
fn interleaved_caps_at_six() {
    let mut w = World::new();
    let ev = string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_HEAVY, B_LIGHT]);
    assert!(
        names(&ev, "recovery").is_empty(),
        "five alternating presses: no cap yet"
    );
    let mut ev = tap(&mut w, B_HEAVY);
    ev.extend(run(&mut w, 60, 0));
    assert_eq!(names(&ev, "recovery"), ["cap"]);
}

/// CS-7: during the recovery no attack starts, then one may.
#[test]
fn no_attack_starts_in_recovery() {
    let mut w = World::new();
    string(&mut w, &[B_HEAVY, B_HEAVY, B_HEAVY]);
    // wait for the third heavy to end and the recovery to begin
    let mut guard = 0;
    while !recovering(&w) && guard < 100 {
        w.tick(Input::bits(0));
        guard += 1;
    }
    assert!(recovering(&w));
    tap(&mut w, B_LIGHT);
    assert!(w.hero.act.is_none(), "no move starts in the recovery");
    run(&mut w, 30, 0);
    tap(&mut w, B_LIGHT);
    assert!(w.hero.act.is_some(), "after it, a move starts");
}

/// CS-8: light, heavy, light, light, heavy is the first combo; ending it
/// with the launcher is the second.
#[test]
fn first_combos_perform_from_their_inputs() {
    let mut w = World::new();
    let ev = string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_LIGHT, B_HEAVY]);
    assert_eq!(names(&ev, "combo"), ["first"]);
    let ev = string(&mut w, &[B_LAUNCH]);
    assert_eq!(names(&ev, "combo"), ["first_launch"]);
}

/// CS-9: every attack carries its attacker forward, except the kicks,
/// which Sam asked for to get space (T30, R30.2): those carry the hero
/// back instead, and no other move may.
/// The parry and its riposte (T31) have no hit window: not attacks.
#[test]
fn every_attack_moves_its_attacker_forward() {
    let w = World::new();
    for (name, spec) in &w.rules.moves {
        let c = &w.clips[name];
        let (f, _) = c.root_at(c.len);
        // T44: the Meteor Kick is a kick too (L1 + B in the air)
        if name == "kick" || name == "air_kick" || name == "meteor_kick" {
            assert!(spec.back_mm > 0, "{name} carries the hero back");
            continue;
        }
        // T31: a move with no hit window is no attack: the parry and its
        // riposte, which deal nothing and hold their ground
        if c.events.hit.is_none() {
            assert_eq!(
                (spec.damage, f),
                (0, 0),
                "{name} has no hit window, so no damage and no step"
            );
            assert!(
                name == "parry" || name == "riposte",
                "{name}: only the parry has no hit window"
            );
            continue;
        }
        assert_eq!(spec.back_mm, 0, "{name}: only the kicks carry back");
        assert!(f > 0, "{name} carries the hero {f} forward");
    }
    let mut w = World::new();
    tap(&mut w, B_LIGHT);
    run(&mut w, 24, 0);
    // light_1's root ends 500 mm on: 32768 in Q16
    assert_eq!(w.hero.pos.z, -32768);
}

/// CS-9: a landed hit pushes its target back, away from the hero.
#[test]
fn every_landed_hit_pushes_its_target_back() {
    for button in [B_LIGHT, B_HEAVY, B_LAUNCH] {
        let (mut w, id) = with("dog", 1600);
        w.tick(Input::bits(button));
        let mut guard = 0;
        while !w.tick(Input::bits(0)).iter().any(|e| e.kind == "hit") {
            guard += 1;
            assert!(guard < 40, "the hit landed");
        }
        // from the hit, through its hit-stop and the push (6 ticks)
        let before = w.enemy(id).unwrap().pos.z;
        let wait = w.enemy(id).unwrap().hitstop + w.rules.push_ticks;
        run(&mut w, wait, 0);
        let after = w.enemy(id).unwrap().pos.z;
        assert!(after < before, "pushed further along -z: {before} -> {after}");
    }
}

/// CS-Q8: the stun lasts while the string lasts, and when the string
/// ends it runs out within its tail (20 ticks).
#[test]
fn stun_lasts_while_the_combo_lasts() {
    let (mut w, id) = with("dog", 1600);
    string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT]);
    assert_eq!(w.enemy(id).unwrap().state, State::Stunned);
    // 35 ticks without a press ends the string
    run(&mut w, 60, 0);
    let e = w.enemy(id).unwrap();
    assert!(
        e.state != State::Stunned || e.stun <= w.rules.stun.tail,
        "stun {} after the string",
        e.stun
    );
    run(&mut w, 30, 0);
    assert_ne!(w.enemy(id).unwrap().state, State::Stunned);
}

/// The Whirlwind Strike stuns every dog in reach, all round.
#[test]
fn whirl_stuns_every_dog_in_reach() {
    let mut w = World::new();
    let m = tool_core::model::mm(2000);
    for at in [v3(0, 0, -m), v3(m, 0, m / 2), v3(-m, 0, m / 2)] {
        w.spawn("dog", at, 0).unwrap();
    }
    tap(&mut w, B_MOD | B_LIGHT);
    run(&mut w, 40, 0);
    for e in &w.enemies {
        assert!(e.stunned_like(), "dog {} is {}", e.id, e.state.name());
    }
}

/// The large injured dog never attacks (cue 79).
#[test]
fn injured_dog_never_attacks() {
    let (mut w, id) = with("big_dog", 1500);
    let ev = run(&mut w, 900, 0);
    assert!(names(&ev, "bitten").is_empty());
    assert_ne!(w.enemy(id).unwrap().anim.clip, "dog_lunge");
}

/// Arena 3: the injured dog dies when the first launcher combo lands on it,
/// and not before.
#[test]
fn the_launcher_combo_kills_the_injured_dog() {
    let (mut w, id) = with("big_dog", 2200);
    string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_LIGHT, B_HEAVY]);
    assert_ne!(w.enemy(id).unwrap().state, State::Dead, "not yet");
    let ev = string(&mut w, &[B_LAUNCH]);
    assert_eq!(names(&ev, "die"), [id.to_string()]);
}

/// A dog strafes, then closes and lunges, and its bite can land.
#[test]
fn dog_lunges_after_strafing() {
    let (mut w, _) = with("dog", 6000);
    let ev = run(&mut w, 900, 0);
    assert!(!names(&ev, "bitten").is_empty(), "a bite landed within 15 s");
}

/// M4.4: with three dogs, at most one lunges at a time.
#[test]
fn pack_gives_one_token_normally() {
    let mut w = World::new();
    let m = tool_core::model::mm(5000);
    for at in [v3(0, 0, -m), v3(m, 0, 0), v3(-m, 0, 0)] {
        w.spawn("dog", at, 0).unwrap();
    }
    for _ in 0..1200 {
        w.tick(Input::bits(0));
        let lunging = w.enemies.iter().filter(|e| e.anim.clip == "dog_lunge").count();
        assert!(lunging <= 1, "{lunging} dogs lunging at tick {}", w.tick);
    }
}

/// M4.4: the tutorial's volley sends all three dogs at once.
#[test]
fn tutorial_volley_attacks_together() {
    let mut w = World::new();
    let m = tool_core::model::mm(5000);
    for (k, at) in [v3(0, 0, -m), v3(m, 0, 0), v3(-m, 0, 0)].into_iter().enumerate() {
        let id = w.spawn("dog", at, 0).unwrap();
        let i = w.enemies.iter().position(|e| e.id == id).unwrap();
        w.enemies[i].brain.with_tree("tutorial_dog", k as u64);
    }
    run(&mut w, 30, 0);
    w.pack.volley = true;
    // the tutorial dog reacts in 20 ticks
    run(&mut w, 23, 0);
    let lunging = w.enemies.iter().filter(|e| e.anim.clip == "dog_lunge").count();
    assert_eq!(lunging, 3);
}

/// After Vagrancy's rise.rs:71: a stunned dog does nothing until its stun
/// ends: no move, no bite.
#[test]
fn a_stunned_dog_sends_nothing_until_the_stun_ends() {
    let (mut w, id) = with("dog", 1600);
    // a tree that only lunges, so the core's own gate is what holds (M4.2)
    let rules = serde_json::from_str(r#"[{"do":"lunge"}]"#).unwrap();
    w.enemies[0].brain.tree = tool_core::pilot::Tree::new(rules, 0, 0);
    string(&mut w, &[B_LIGHT]);
    let start = w.enemy(id).unwrap().pos;
    let mut ev = Vec::new();
    while w.enemy(id).unwrap().state == State::Stunned {
        ev.extend(w.tick(Input::bits(0)));
        let e = w.enemy(id).unwrap();
        if e.knock_ticks == 0 && e.state == State::Stunned {
            assert_ne!(e.anim.clip, "dog_lunge");
        }
    }
    assert!(names(&ev, "bitten").is_empty());
    let _ = start;
}

/// CS-Q21: lock-on is on when a fight starts, and the button lets go and
/// takes it back.
#[test]
fn lock_on_starts_with_the_fight_and_toggles() {
    let (mut w, id) = with("dog", 3000);
    w.tick(Input::bits(0));
    assert_eq!(w.hero.lock, Some(id));
    tap(&mut w, B_LOCK);
    assert_eq!(w.hero.lock, None, "released for freestyle");
    tap(&mut w, B_LOCK);
    assert_eq!(w.hero.lock, Some(id));
}

/// T5, worked by hand: the hero at the origin faces -z (yaw 0; yaw grows
/// to the left). A is 2.5 m ahead (yaw 0, the nearest), B ahead-right at
/// (3, -3) m (yaw -45 deg), C ahead-left at (-3, -3) m (yaw +45 deg), D far
/// right at 20 m, outside the 16 m lock range. Clockwise from A: B (drop
/// 45 deg), then C (drop 270 from B), then A again (drop 45 from C); D never.
#[test]
fn tab_cycles_the_lock_clockwise() {
    let mm = tool_core::model::mm;
    let mut w = World::new();
    let a = w.spawn("dog", v3(0, 0, -mm(2500)), fx::HALF).unwrap();
    let b = w.spawn("dog", v3(mm(3000), 0, -mm(3000)), fx::HALF).unwrap();
    let c = w.spawn("dog", v3(-mm(3000), 0, -mm(3000)), fx::HALF).unwrap();
    let _d = w.spawn("dog", v3(mm(20000), 0, 0), fx::HALF).unwrap();
    w.tick(Input::bits(0));
    assert_eq!(w.hero.lock, Some(a), "lock-on starts on the nearest");
    tap(&mut w, B_CYCLE);
    assert_eq!(w.hero.lock, Some(b));
    tap(&mut w, B_CYCLE);
    assert_eq!(w.hero.lock, Some(c));
    tap(&mut w, B_CYCLE);
    assert_eq!(w.hero.lock, Some(a), "round again, never the dog out of range");
    // with lock-on off, Tab turns it on at the nearest
    tap(&mut w, B_LOCK);
    assert_eq!(w.hero.lock, None);
    tap(&mut w, B_CYCLE);
    assert_eq!(w.hero.lock, Some(a));
}

/// T20: the d-pad cycles too: right or down clockwise, as Tab; left or up
/// the other way. Same ring as above: from A anticlockwise is C (rise 45
/// deg), then B (rise 270), then A.
#[test]
fn the_d_pad_cycles_the_lock_both_ways() {
    let mm = tool_core::model::mm;
    let mut w = World::new();
    let a = w.spawn("dog", v3(0, 0, -mm(2500)), fx::HALF).unwrap();
    let b = w.spawn("dog", v3(mm(3000), 0, -mm(3000)), fx::HALF).unwrap();
    let c = w.spawn("dog", v3(-mm(3000), 0, -mm(3000)), fx::HALF).unwrap();
    w.tick(Input::bits(0));
    assert_eq!(w.hero.lock, Some(a));
    tap(&mut w, B_CYCLE_BACK);
    assert_eq!(w.hero.lock, Some(c));
    tap(&mut w, B_CYCLE_BACK);
    assert_eq!(w.hero.lock, Some(b));
    tap(&mut w, B_CYCLE_BACK);
    assert_eq!(w.hero.lock, Some(a));
}

/// The camera's knock rings back through the middle to exactly nothing
/// (Chumworld Arena's test, the same numbers: 5 cm held, 55% kept).
#[test]
fn the_camera_knock_rings_to_exactly_nothing() {
    let mut k = v3(KNOCK_MAX, 0, 0);
    assert_eq!(k.x, 3276);
    let mut seen = vec![k.x];
    while k != V3::ZERO {
        k = ring(k);
        seen.push(k.x);
    }
    assert_eq!(seen, [3276, -1801, 990, -544, 299, -164, 90, -49, 0]);
    let _ = ONE;
}

/// Round 1 repair (R2.1): a dog strafes between lunges, at least the
/// cooldown (60 ticks) after its last lunge ends (cue 39).
#[test]
fn a_dog_rests_between_lunges() {
    let (mut w, id) = with("dog", 6000);
    let mut starts = Vec::new();
    let mut was = false;
    for _ in 0..900 {
        w.tick(Input::bits(0));
        let now = w.enemy(id).unwrap().anim.clip == "dog_lunge";
        if now && !was {
            starts.push(w.tick);
        }
        was = now;
    }
    assert!(starts.len() >= 2, "it lunged {starts:?}");
    for p in starts.windows(2) {
        assert!(p[1] - p[0] >= 66 + 60, "lunges at {} and {}", p[0], p[1]);
    }
}

/// Round 1 repair (R2.2): a bitten hero plays the whole hurt clip.
#[test]
fn a_bite_plays_the_hurt_clip_through() {
    let (mut w, _) = with("dog", 6000);
    for _ in 0..900 {
        let ev = w.tick(Input::bits(0));
        if ev.iter().any(|e| e.kind == "bitten") {
            run(&mut w, 8, 0);
            assert_eq!(w.hero.anim.clip, "hurt");
            return;
        }
    }
    panic!("no bite landed");
}

/// Round 1 repair (R2.3): a jump pressed before the launcher's cancel tick
/// waits in the buffer and comes out at the cancel tick.
#[test]
fn an_early_jump_waits_for_the_cancel() {
    let mut w = World::new();
    tap(&mut w, B_LAUNCH);
    let cancel = w.clips["launcher"].events.cancel.unwrap();
    while w.hero.anim.tick + 3 < cancel {
        w.tick(Input::bits(0));
    }
    tap(&mut w, B_JUMP);
    run(&mut w, 6, 0);
    assert!(!w.hero.grounded, "the jump came out");
}

/// Round 1 repair (R2.4): the Whirlwind Strike through three dogs stops
/// the hero once, not three times.
#[test]
fn the_whirl_stops_the_hero_once() {
    let mut w = World::new();
    let m = tool_core::model::mm(2000);
    w.spawn("dog", v3(0, 0, -m), 0).unwrap();
    // a second dog arrives in reach part way through the spin, as the
    // veteran saw (two hit-stops back to back)
    w.spawn("dog", v3(0, 0, m * 5), 0).unwrap();
    tap(&mut w, B_MOD | B_LIGHT);
    let mut stopped = 0;
    for k in 0..60 {
        if k == 14 {
            w.enemies[1].pos = v3(m, 0, 0);
        }
        w.tick(Input::bits(0));
        if w.hero.hitstop > 0 {
            stopped += 1;
        }
    }
    assert!(
        stopped <= w.rules.moves["whirl"].hitstop,
        "stopped {stopped} ticks"
    );
}

/// Round 1 repair (R2.5): the injured dog stays down, stunned, and the
/// launcher at the end of the first combo can lift it.
#[test]
fn the_injured_dog_stays_down_and_stunned() {
    let (mut w, id) = with("big_dog", 2600);
    run(&mut w, 300, 0);
    string(&mut w, &[B_LIGHT, B_HEAVY]);
    run(&mut w, 300, 0);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.state, State::Stunned, "still down after a string ends");
    assert_eq!(e.anim.clip, "dog_injured");
}

/// Round 3 repair (R3.2): a press made exactly `buffer` ticks before the
/// move's cancel tick comes out on the cancel tick.
#[test]
fn a_press_the_buffer_length_early_still_comes_out() {
    let mut w = World::new();
    tap(&mut w, B_HEAVY);
    let cancel = w.clips["heavy_1"].events.cancel.unwrap();
    let buffer = w.rules.combo.buffer;
    while w.hero.anim.tick + buffer < cancel {
        w.tick(Input::bits(0));
    }
    w.tick(Input::bits(B_LIGHT));
    run(&mut w, buffer + 2, 0);
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("light_1"));
}

/// Round 3: every hit shakes its target, and a heavier move shakes it
/// longer and further (data: light 4 ticks, 15 mm; heavy 8 ticks, 35 mm).
#[test]
fn every_hit_shakes_its_target_by_the_move() {
    let mut shakes = Vec::new();
    for button in [B_LIGHT, B_HEAVY] {
        let (mut w, id) = with("dog", 1600);
        w.tick(Input::bits(button));
        while !w.tick(Input::bits(0)).iter().any(|e| e.kind == "hit") {}
        let e = w.enemy(id).unwrap();
        shakes.push((e.shake, e.shake_mm));
    }
    assert_eq!(shakes[0], (4, tool_core::model::mm(15)));
    assert_eq!(shakes[1], (8, tool_core::model::mm(35)));
}

/// Round 4: every hit bends the target over its clip, even the injured
/// dog lying down, by the move's size (light 15, heavy 30 degrees), and the
/// bend is gone `flinch_fade` ticks after the hit-stop.
#[test]
fn every_hit_flinches_its_target_and_the_flinch_fades() {
    for (kind, button, deg) in [
        ("big_dog", B_LIGHT, 15),
        ("big_dog", B_HEAVY, 30),
        ("dog", B_LIGHT, 15),
    ] {
        let (mut w, id) = with(kind, 2200);
        let m = w.models["dog"].clone();
        let neck = m.joint("neck").unwrap();
        w.tick(Input::bits(button));
        while !w.tick(Input::bits(0)).iter().any(|e| e.kind == "hit") {}
        let e = w.enemy(id).unwrap();
        let bent =
            e.pose_now(&w.clips, &m, w.rules.flinch_fade)[neck][0] - e.anim.pose(&w.clips, &m)[neck][0];
        assert_eq!(bent, -fx::deg(deg), "{kind}: neck bent back by the move's size");
        let wait = e.hitstop + w.rules.flinch_fade;
        run(&mut w, wait, 0);
        let e = w.enemy(id).unwrap();
        assert_eq!(e.flinch_left, 0, "{kind}: the flinch has faded");
    }
}

/// Round 5: the killing blow shakes and flinches its target like any hit
/// (T18: the Skybreaker that ends the launched first string: 11 ticks, 45
/// degrees).
#[test]
fn a_killing_blow_reacts_too() {
    let (mut w, id) = with("big_dog", 2200);
    string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_LIGHT, B_HEAVY]);
    w.tick(Input::bits(B_LAUNCH));
    let mut died = false;
    for _ in 0..60 {
        if w.tick(Input::bits(0)).iter().any(|e| e.kind == "die") {
            died = true;
            break;
        }
    }
    assert!(died);
    let e = w.enemy(id).unwrap();
    assert_eq!((e.shake, e.flinch_deg), (11, 45));
}

/// T2: mashing light as fast as possible still reaches the cap: at most
/// four lights, then the 24-tick recovery, in which nothing starts. Worked
/// by hand: light_1 to light_4 cancel at tick 12 (light_4 at 14), so the
/// fourth starts by tick 36 and ends 28 ticks later; recovery follows.
#[test]
fn mashing_light_still_reaches_the_cap() {
    let mut w = World::new();
    let mut lights = 0;
    let mut recoveries = 0;
    let mut prev = String::new();
    for t in 0..120u32 {
        let b = if t % 3 == 0 { B_LIGHT } else { 0 };
        let ev = w.tick(Input::bits(b));
        recoveries += ev.iter().filter(|e| e.kind == "recovery").count();
        let now = w.hero.act.as_ref().map(|a| a.name.clone()).unwrap_or_default();
        if now != prev && now.starts_with("light") {
            lights += 1;
        }
        prev = now;
        if recoveries > 0 {
            break;
        }
    }
    assert_eq!(recoveries, 1, "the cap's recovery came");
    assert_eq!(lights, 4, "four lights, no more, before it");
}

// ------------------------------------------------------------ T6: the air

/// The hero and one dog 2.5 m up, the dog 1.5 m ahead and held up for a
/// while, as if just launched and followed with a jump.
fn in_the_air(dog_at_mm: i32) -> World {
    let mm = tool_core::model::mm;
    let mut w = World::new();
    let id = w.spawn("dog", v3(0, mm(2500), -mm(dog_at_mm)), fx::HALF).unwrap();
    let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
    e.state = State::Airborne;
    e.float = 1000;
    w.hero.grounded = false;
    w.hero.pos = v3(0, mm(2500), 0);
    w
}

fn act_name(w: &World) -> String {
    w.hero.act.as_ref().map(|a| a.name.clone()).unwrap_or_default()
}

/// T6: a light in the air that lands on an airborne dog opens the next
/// air move (the rising cut, then the chop); one that misses does not.
#[test]
fn an_air_hit_opens_the_next_air_move() {
    let mut w = in_the_air(1500);
    tap(&mut w, B_LIGHT);
    assert_eq!(act_name(&w), "air_light");
    let ev = until_ready(&mut w, 40);
    assert_eq!(names(&ev, "hit").len(), 1, "the opener lands");
    assert_eq!(w.hero.air_chain, 1);
    tap(&mut w, B_LIGHT);
    assert_eq!(act_name(&w), "air_light_2");
    until_ready(&mut w, 40);
    tap(&mut w, B_LIGHT);
    assert_eq!(act_name(&w), "air_light_3");
    // the dog out of reach: every press is the opener again
    let mut w = in_the_air(9000);
    tap(&mut w, B_LIGHT);
    until_ready(&mut w, 40);
    assert_eq!(w.hero.air_chain, 0);
    tap(&mut w, B_LIGHT);
    assert_eq!(act_name(&w), "air_light", "a miss drops the air combo");
}

/// T6: landing an air move on an airborne dog stops the hero's fall on
/// that tick (its upward speed is at least 0), so an air combo keeps the
/// hero up; the same presses against nothing let the hero drop.
#[test]
fn an_air_combo_keeps_the_hero_up() {
    // on the tick the opener lands, the hero's fall stops (by hand: the
    // hero has been falling since the jump's top, so without the hold its
    // speed would be below 0)
    let mut w = in_the_air(1500);
    tap(&mut w, B_LIGHT);
    for _ in 0..40 {
        if !names(&w.tick(Input::bits(0)), "hit").is_empty() {
            break;
        }
    }
    assert!(
        w.hero.vel.y >= 0,
        "fall stopped on the hit tick: {}",
        w.hero.vel.y
    );
    let mut held = in_the_air(1500);
    let mut fell = in_the_air(9000);
    for w in [&mut held, &mut fell] {
        for _ in 0..3 {
            tap(w, B_LIGHT);
            until_ready(w, 40);
        }
    }
    assert!(held.hero.air_chain >= 2);
    assert!(!fell.hero.grounded || fell.hero.pos.y == 0);
    assert!(
        held.hero.pos.y > fell.hero.pos.y,
        "held {} vs fell {}",
        held.hero.pos.y,
        fell.hero.pos.y
    );
}

/// T6: the launcher in the air is the slam. The hero hangs through its
/// wind-up (vel 0), then dives at slam_mm_s (18,000 mm/s is 300 mm a
/// tick); an airborne dog it hits is driven down and lies down for
/// slam_landed (70) ticks, not the usual landed (40).
#[test]
fn the_air_launcher_slams() {
    let mm = tool_core::model::mm;
    let mut w = in_the_air(1500);
    w.tick(Input::bits(B_LAUNCH));
    assert_eq!(act_name(&w), "air_slam");
    assert_eq!(w.hero.vel.y, 0, "hangs through the wind-up");
    let mut dove = false;
    for _ in 0..20 {
        w.tick(Input::bits(0));
        if w.hero.vel.y == -(mm(18000) / 60) {
            dove = true;
            break;
        }
    }
    assert!(dove, "then dives at 300 mm a tick");
    let mut slammed = false;
    for _ in 0..60 {
        w.tick(Input::bits(0));
        let e = &w.enemies[0];
        if e.reaction == "slammed" {
            slammed = true;
        }
        if e.state == State::Down {
            assert_eq!(e.stun, 70, "down for slam_landed on the tick it lands");
            break;
        }
    }
    assert!(slammed, "the slam drove the dog down");
    assert!(w.hero.grounded);
    assert_eq!(w.style.slams, 1);
}

/// T6: the style grade is fed by the fight: a light hit on a grounded dog
/// scores its 10 damage at 100%, and a bite of 8 takes 16 points.
#[test]
fn the_fight_feeds_the_style_grade() {
    let (mut w, _) = with("dog", 2000);
    w.tick(Input::bits(0));
    tap(&mut w, B_LIGHT);
    until_ready(&mut w, 40);
    assert_eq!(w.style.dealt, 10);
    assert_eq!(w.style.points, 10);
    assert_eq!(w.style.grade(&w.style_rules), Some("C"), "100% is a C");
}

// ------------------------------------------------------------ T7, T8

/// The bolt in flight, if one is.
fn bolts(w: &World) -> usize {
    w.bolts.len()
}

/// T7: a caster 10 m off rears (its cast clip) and spits a bolt on the
/// clip's hit tick (32); the bolt flies to the standing hero and does the
/// caster's 9 (data/combat.json cast.damage), told as a "bitten" event.
#[test]
fn a_caster_spits_a_bolt_that_hurts() {
    let (mut w, id) = with("caster", 10000);
    let mut cast_seen = false;
    let mut released = None;
    for _ in 0..300 {
        w.tick(Input::bits(0));
        let e = w.enemy(id).unwrap();
        if e.anim.clip == "dog_cast" {
            cast_seen = true;
            if released.is_none() && bolts(&w) == 1 {
                released = Some(e.anim.tick);
            }
        }
        if released.is_some() {
            break;
        }
    }
    assert!(cast_seen, "the caster cast within 5 s");
    // the bolt leaves on the tick the clip reaches 32, after which the
    // clip has stepped once: 33
    assert_eq!(released, Some(33));
    let ev = run(&mut w, 120, 0);
    let hurt: Vec<i32> = ev.iter().filter(|e| e.kind == "bitten").map(|e| e.a).collect();
    assert_eq!(hurt.first(), Some(&9), "the bolt does 9");
    assert_eq!(w.hero.health, 100 - hurt.iter().sum::<i32>());
}

/// T7: a bolt at chest height hits a hero standing in its path, and
/// passes under a hero 2 m up.
#[test]
fn a_bolt_passes_under_a_jump() {
    let shot = |hero_up_mm: i32| {
        let mut w = World::new();
        let up = tool_core::model::mm(hero_up_mm);
        w.hero.pos = v3(0, up, 0);
        w.hero.grounded = up == 0;
        let at = ahead(tool_core::model::mm(3000)).add(v3(0, tool_core::model::mm(850), 0));
        w.bolts.push(Bolt {
            pos: at,
            prev_pos: at,
            vel: v3(0, 0, tool_core::model::mm(200)),
            life: 60,
            damage: 9,
            radius: tool_core::model::mm(400),
            body: tool_core::model::mm(1700),
            rgb: [0, 0, 0],
        });
        // 3 m at 200 mm a tick: 15 ticks to reach the hero; 30 to be past
        let ev = run(&mut w, 30, 0);
        ev.iter().filter(|e| e.kind == "bitten").count()
    };
    assert_eq!(shot(0), 1, "a standing hero is hit");
    // the hero falls about 30 ticks x a little: still well over 1.25 m
    // (850 + 400) at tick 15, when the bolt is under them
    assert_eq!(shot(3000), 0, "a hero in the air lets it pass");
}

/// T7: one light hit stuns a caster mid-cast (poise 0), and the bolt it
/// was rearing for never leaves.
#[test]
fn one_hit_breaks_a_cast() {
    let (mut w, id) = with("caster", 10000);
    for _ in 0..300 {
        w.tick(Input::bits(0));
        let e = w.enemy(id).unwrap();
        if e.anim.clip == "dog_cast" && e.anim.tick >= 4 {
            break;
        }
    }
    let e = w.enemy(id).unwrap();
    assert_eq!(e.anim.clip, "dog_cast");
    // stand the hero 1.6 m in front of it, facing it
    let p = e.pos;
    let face = yaw_of(w.hero.pos.sub(p));
    w.hero.pos = p.add(facing(face, 0).scale(tool_core::model::mm(1600)));
    w.hero.yaw = yaw_of(p.sub(w.hero.pos));
    w.hero.prev_pos = w.hero.pos;
    tap(&mut w, B_LIGHT);
    run(&mut w, 12, 0);
    assert_eq!(w.enemy(id).unwrap().state, State::Stunned, "one hit staggers it");
    run(&mut w, 30, 0);
    assert_eq!(bolts(&w), 0, "the bolt never left");
}

/// T7: a caster the hero comes within 7 m of runs. It sees with a 14-tick
/// delay and flees at 4 m/s (66 mm a tick), veering half a step aside
/// (so 66 / sqrt(1.25) = 59 mm a tick straight away): over 60 ticks it
/// gains at least 46 x 59 = 2.7 m. Assert more than 2 m.
#[test]
fn a_caster_runs_from_a_close_hero() {
    let (mut w, id) = with("caster", 3000);
    let before = w.enemy(id).unwrap().pos.sub(w.hero.pos).len_xz();
    run(&mut w, 60, 0);
    let after = w.enemy(id).unwrap().pos.sub(w.hero.pos).len_xz();
    assert!(
        after - before > tool_core::model::mm(2000),
        "gained {} mm",
        (after - before) * 1000 / ONE
    );
}

/// T8: with a pack of two, two large dogs lunge on the same tick; with
/// the usual pack of one they never do.
#[test]
fn a_pack_of_two_lets_both_large_dogs_attack_at_once() {
    let together = |size: usize| {
        let mut w = World::new();
        w.pack.size = size;
        let m = tool_core::model::mm(6000);
        for at in [v3(m, 0, -m), v3(-m, 0, -m)] {
            w.spawn("large_dog", at, 0).unwrap();
        }
        let mut most = 0;
        for _ in 0..900 {
            w.tick(Input::bits(0));
            assert!(w.pack.holders.len() <= size.max(1));
            let n = w.enemies.iter().filter(|e| e.anim.clip == "dog_lunge").count();
            most = most.max(n);
        }
        most
    };
    assert_eq!(together(1), 1);
    assert_eq!(together(2), 2);
}

/// T7: a caster rests between bolts: each cast's rest is its clip (58
/// ticks) and the gap (100), so in 600 ticks it casts at most
/// 600 / 158 + 1 = 4 times (it cast every 50 ticks before the rest was
/// counted from the start of the cast).
#[test]
fn a_caster_rests_between_bolts() {
    let (mut w, _) = with("caster", 10000);
    let ev = run(&mut w, 600, 0);
    let casts = ev
        .iter()
        .filter(|e| e.kind == "sound" && e.name == "cast")
        .count();
    assert!((1..=4).contains(&casts), "{casts} casts");
}

/// Holds an enemy still (the large injured dog's tree: it only idles), so
/// a test can land a string on it without its own moves in the way.
fn still(w: &mut World, id: u32) {
    let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
    e.brain.with_tree("big_dog", 1);
}

/// T10: the brute's guard is 6 (data/combat.json); light adds 1, heavy 2.
/// Light, heavy, light, light: strain 1, 3, 4, 5, so it is never stunned
/// and plays no stagger. The next heavy takes it to 7: the guard breaks,
/// it is stunned, and the break is an event.
#[test]
fn a_guard_breaks_only_to_a_string() {
    let (mut w, id) = with("brute", 2600);
    still(&mut w, id);
    let ev = string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_LIGHT]);
    let e = w.enemy(id).unwrap();
    assert_eq!(names(&ev, "hit").len(), 4, "four hits landed");
    assert_eq!(e.state, State::Idle, "four hits do not stun it");
    assert_eq!(e.strain, 5);
    assert!(!e.anim.clip.ends_with("_hurt"), "no stagger yet");
    let ev = string(&mut w, &[B_HEAVY]);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.state, State::Stunned, "the fifth hit breaks the guard");
    assert_eq!(e.reaction, "breaks");
    assert_eq!(names(&ev, "guard_break").len(), 1);
}

/// T10: strain clears 70 ticks after the last hit (guard_reset), so the
/// guard asks for one string, not hits spread over a fight.
#[test]
fn a_guard_recovers_when_the_string_stops() {
    let (mut w, id) = with("brute", 2600);
    still(&mut w, id);
    string(&mut w, &[B_LIGHT]);
    assert_eq!(w.enemy(id).unwrap().strain, 1);
    run(&mut w, 80, 0);
    assert_eq!(w.enemy(id).unwrap().strain, 0);
}

/// T11: the stalker's guard is 5: light, heavy, light (strain 4) leaves it
/// standing; the next light makes 5 and stuns it.
#[test]
fn a_stalker_breaks_on_the_fourth_hit() {
    let (mut w, id) = with("stalker", 2400);
    still(&mut w, id);
    string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT]);
    assert_eq!(w.enemy(id).unwrap().state, State::Idle);
    string(&mut w, &[B_LIGHT]);
    assert_eq!(w.enemy(id).unwrap().state, State::Stunned);
}

/// T15: the heavy brute's guard is 8. Light, heavy, light, light, heavy
/// adds 1+2+1+1+2 = 7 and leaves it standing; Pick and Axe adds
/// 1+1+2 and the Cleave's 4, which makes 8 and breaks it.
#[test]
fn a_heavy_brute_holds_through_a_plain_string() {
    let (mut w, id) = with("heavy_brute", 3000);
    still(&mut w, id);
    string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_LIGHT, B_HEAVY]);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.strain, 7);
    assert_eq!(e.state, State::Idle, "seven does not break a guard of eight");
    let (mut w, id) = with("heavy_brute", 3000);
    still(&mut w, id);
    string(&mut w, &[B_LIGHT, B_LIGHT, B_HEAVY, B_HEAVY]);
    assert_eq!(w.enemy(id).unwrap().state, State::Stunned, "the Cleave breaks it");
}

/// T15: a scout's guard is 3: light, light leaves it standing; a heavy
/// after them makes 4 and breaks it.
#[test]
fn a_scout_breaks_to_a_short_string() {
    let (mut w, id) = with("scout", 2400);
    still(&mut w, id);
    string(&mut w, &[B_LIGHT, B_LIGHT]);
    assert_eq!(w.enemy(id).unwrap().state, State::Idle);
    string(&mut w, &[B_HEAVY]);
    assert_eq!(w.enemy(id).unwrap().state, State::Stunned);
}

/// T13: ability with heavy on the ground is the Dash Strike: its clip
/// carries the hero forward (-z), 8 m since T25 (it was 3), and it costs
/// 2500 of 10000 stamina.
#[test]
fn the_dash_strike_carries_the_hero_eight_metres() {
    let mut w = World::new();
    w.tick(Input::bits(B_MOD | B_HEAVY));
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("dash"));
    assert_eq!(w.hero.stamina, 7500);
    run(&mut w, 40, 0);
    let z = -w.hero.pos.z * 1000 / ONE;
    assert!((7700..=8300).contains(&z), "moved {z} mm");
}

/// T13: the Updraft. An enemy and the hero 1.5 m up; ability with heavy
/// hits it: it rises again (1.8 m by data), the air string starts over
/// (air_count 0), and a second Updraft in the same airtime does not start.
#[test]
fn the_updraft_lifts_both_and_restarts_the_air_string() {
    let (mut w, id) = with("dog", 1500);
    still(&mut w, id);
    let up = tool_core::model::mm(1500);
    {
        let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
        e.state = State::Airborne;
        e.pos.y = up;
        e.float = 200;
    }
    w.hero.pos.y = up;
    w.hero.grounded = false;
    w.hero.air_count = 2;
    w.tick(Input::bits(B_MOD | B_HEAVY));
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("air_lift"));
    let mut top = 0;
    let mut lifted = false;
    for _ in 0..60 {
        w.tick(Input::bits(0));
        let e = w.enemy(id).unwrap();
        lifted |= e.reaction == "lifted";
        top = top.max(e.pos.y);
    }
    assert!(lifted, "it was lifted");
    assert!(
        top - up > tool_core::model::mm(1500),
        "rose {} mm",
        (top - up) * 1000 / ONE
    );
    assert!(w.hero.lifted);
    w.tick(Input::bits(B_MOD | B_HEAVY));
    assert_ne!(
        w.hero.act.as_ref().map(|a| a.name.as_str()),
        Some("air_lift"),
        "once an airtime"
    );
}

/// The move each press of a string starts, pressing each as soon as the
/// last move allows.
fn moves(w: &mut World, presses: &[u32]) -> Vec<String> {
    let mut out = Vec::new();
    for &p in presses {
        tap(w, p);
        out.push(w.hero.act.as_ref().map_or(String::new(), |a| a.name.clone()));
        until_ready(w, 80);
    }
    out
}

/// T18: the last two presses of each named string play their own moves:
/// the first string ends Spin Slash, Crescent; launched, Crescent then the
/// Skybreaker; Pick and Axe ends Hook, Cleave. A string that is not named
/// keeps the usual moves (light_3 is the third light of a plain string).
#[test]
fn named_strings_end_in_their_finishers() {
    let (l, h, up) = (B_LIGHT, B_HEAVY, B_LAUNCH);
    let mut w = World::new();
    assert_eq!(
        moves(&mut w, &[l, h, l, l, h, up]),
        [
            "light_1",
            "heavy_1",
            "light_2",
            "spin_slash",
            "crescent",
            "skybreaker"
        ]
    );
    let mut w = World::new();
    assert_eq!(
        moves(&mut w, &[l, l, h, h]),
        ["light_1", "light_2", "hook", "cleave"]
    );
    let mut w = World::new();
    assert_eq!(moves(&mut w, &[l, l, l]), ["light_1", "light_2", "light_3"]);
}

/// T18: the press that finishes a named string lights the hero for the
/// combo's glow ticks (36) and names the string for its banner ticks (100);
/// both run down a tick at a time.
#[test]
fn a_finished_string_glows_and_names_itself() {
    let mut w = World::new();
    string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_LIGHT]);
    assert_eq!(w.hero.glow, 0, "no glow before the string is done");
    w.tick(Input::bits(B_HEAVY));
    assert_eq!(w.hero.glow, 36);
    assert_eq!(w.hero.banner, 100);
    assert_eq!(w.hero.finished.as_deref(), Some("first"));
    assert_eq!(w.hero.finished_count, 1);
    run(&mut w, 35, 0);
    assert_eq!(w.hero.glow, 1);
    assert_eq!(w.hero.banner, 65);
    run(&mut w, 1, 0);
    assert_eq!(w.hero.glow, 0);
}

/// T13: light, light, heavy, heavy is Pick and Axe; its last press plays the
/// Cleave instead of the second heavy.
#[test]
fn pick_and_axe_ends_in_the_cleave() {
    let mut w = World::new();
    string(&mut w, &[B_LIGHT, B_LIGHT, B_HEAVY]);
    let ev = tap(&mut w, B_HEAVY);
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("cleave"));
    assert!(names(&ev, "combo").contains(&"pick_and_axe".to_string()));
}

/// T19: a body set stunned in front of the hero, 1.5 m ahead.
fn stunned(kind: &str) -> (World, u32) {
    let (mut w, id) = with(kind, 1500);
    w.tick(Input::bits(0));
    let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
    e.state = State::Stunned;
    e.stun = 90;
    (w, id)
}

fn health(w: &World, id: u32) -> i32 {
    w.enemy(id).unwrap().health
}

/// Ticks until a "land" event, at most `limit`.
fn until_landed(w: &mut World, limit: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..limit {
        let ev = w.tick(Input::bits(0));
        let landed = ev.iter().any(|e| e.kind == "land");
        out.extend(ev);
        if landed {
            break;
        }
    }
    out
}

/// T19: LT grabs a stunned body in reach and holds it 1 m before the hero
/// while it stays stunned; a body that is not stunned cannot be grabbed.
#[test]
fn lt_grabs_a_stunned_body_and_holds_it() {
    let mm = tool_core::model::mm;
    let (mut w, id) = with("large_dog", 1500);
    w.tick(Input::bits(0));
    let ev = tap(&mut w, B_GRAB);
    assert_eq!(w.hero.held, None, "an idle body is not grabbed");
    assert!(names(&ev, "grab").is_empty());
    let (mut w, id2) = stunned("large_dog");
    let ev = tap(&mut w, B_GRAB);
    assert_eq!(w.hero.held, Some(id2));
    assert_eq!(names(&ev, "grab"), ["large_dog"]);
    run(&mut w, 60, 0);
    let e = w.enemy(id2).unwrap();
    assert_eq!(e.state, State::Stunned, "held past its own stun");
    let d = e.pos.sub(w.hero.pos).len_xz();
    assert!((d - mm(1000)).abs() <= mm(5), "held {} mm away", d * 1000 / ONE);
    let _ = id;
}

/// T19: Q tapped on its own grabs; Q held with light is the Whirlwind and
/// no grab; Q held longer than 12 ticks and let go is no grab.
#[test]
fn a_q_tap_grabs_but_q_with_an_attack_does_not() {
    let (mut w, id) = stunned("large_dog");
    run(&mut w, 3, B_MOD);
    w.tick(Input::bits(0));
    assert_eq!(w.hero.held, Some(id), "a tap grabs");
    let (mut w, _) = stunned("large_dog");
    w.tick(Input::bits(B_MOD));
    w.tick(Input::bits(B_MOD | B_LIGHT));
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("whirl"));
    w.tick(Input::bits(0));
    assert_eq!(w.hero.held, None, "Q with light is the Whirlwind");
    // too tired for the Whirlwind, Q with light is still no grab
    let (mut w, _) = stunned("large_dog");
    w.hero.stamina = 0;
    w.tick(Input::bits(B_MOD));
    let ev = w.tick(Input::bits(B_MOD | B_LIGHT));
    assert_eq!(names(&ev, "tired"), ["whirl"]);
    w.tick(Input::bits(0));
    assert_eq!(w.hero.held, None, "an attack with Q is no tap");
    let (mut w, _) = stunned("large_dog");
    run(&mut w, 13, B_MOD);
    w.tick(Input::bits(0));
    assert_eq!(w.hero.held, None, "a held Q is no tap");
}

/// T19: each throw deals its damage when the body lands: light 14, heavy
/// (the slam) 30, the launcher 12, after rising more than 3 m.
#[test]
fn each_throw_hurts_on_landing() {
    let mm = tool_core::model::mm;
    for (button, dmg, name) in [
        (B_LIGHT, 14, "throw"),
        (B_HEAVY, 30, "slam_throw"),
        (B_LAUNCH, 12, "toss_up"),
    ] {
        let (mut w, id) = stunned("large_dog");
        tap(&mut w, B_GRAB);
        let before = health(&w, id);
        let ev = tap(&mut w, button);
        assert_eq!(names(&ev, "throw"), [name]);
        assert_eq!(w.hero.held, None);
        let mut top = 0;
        let mut ev = Vec::new();
        for _ in 0..200 {
            let e = w.tick(Input::bits(0));
            top = top.max(w.enemy(id).unwrap().pos.y);
            let landed = e.iter().any(|e| e.kind == "land");
            ev.extend(e);
            if landed {
                break;
            }
        }
        assert!(!names(&ev, "land").is_empty(), "{name} lands");
        assert_eq!(before - health(&w, id), dmg, "{name}");
        assert!(
            names(&ev, "hit").contains(&name.to_string()),
            "{name}: told as a hit"
        );
        if button == B_LAUNCH {
            assert!(top > mm(3000), "tossed {} mm up", top * 1000 / ONE);
        }
    }
}

/// T19: a body thrown into another strikes it: both take 18, the struck
/// brute takes 3 strain toward its guard of 6 (so it holds), and the
/// thrown body drops. A dog struck (poise 0) is stunned.
#[test]
fn a_thrown_body_strikes_the_bodies_it_reaches() {
    let mm = tool_core::model::mm;
    for (kind, stuns) in [("brute", false), ("dog", true)] {
        let (mut w, id) = stunned("large_dog");
        tap(&mut w, B_GRAB);
        let other = w.spawn(kind, ahead(mm(4000)), fx::HALF).unwrap();
        let (a0, b0) = (health(&w, id), health(&w, other));
        tap(&mut w, B_LIGHT);
        let mut struck = false;
        for _ in 0..60 {
            let ev = w.tick(Input::bits(0));
            if ev
                .iter()
                .any(|e| e.kind == "hit" && e.name == "impact" && e.a == other as i32)
            {
                struck = true;
                break;
            }
        }
        assert!(struck, "{kind} is struck");
        assert_eq!(b0 - health(&w, other), 18, "{kind}");
        assert_eq!(a0 - health(&w, id), 18, "the thrown body takes the impact too");
        let o = w.enemy(other).unwrap();
        if stuns {
            assert_eq!(o.state, State::Stunned);
        } else {
            assert_eq!((o.strain, o.state), (3, State::Idle));
        }
        let t = w.enemy(id).unwrap();
        assert_eq!((t.vel.x, t.vel.z), (0, 0), "the thrown body drops");
        let ev = until_landed(&mut w, 120);
        assert!(!names(&ev, "land").is_empty());
        assert_eq!(a0 - health(&w, id), 18 + 14, "and lands for the toss");
    }
}

/// T19: a hold lasts 150 ticks, then the body breaks free; a bite makes the
/// hero let go at once.
#[test]
fn a_hold_ends_in_time_or_on_a_bite() {
    let (mut w, _) = stunned("large_dog");
    tap(&mut w, B_GRAB);
    let ev = run(&mut w, 150, 0);
    assert_eq!(names(&ev, "let_go"), ["free"]);
    assert_eq!(w.hero.held, None);
    // a dog beside the hero bites while the hold lasts
    let mm = tool_core::model::mm;
    let (mut w, _) = stunned("large_dog");
    w.spawn("dog", v3(mm(1500), 0, 0), fx::HALF).unwrap();
    tap(&mut w, B_GRAB);
    let mut bitten = None;
    for _ in 0..140 {
        let ev = w.tick(Input::bits(0));
        if ev.iter().any(|e| e.kind == "bitten") {
            bitten = Some(ev);
            break;
        }
    }
    let ev = bitten.expect("the dog bites within the hold");
    assert_eq!(names(&ev, "let_go"), ["hurt"]);
    assert_eq!(w.hero.held, None);
}

/// T21: a launch starts the body's relaunch timer, 240 ticks. It holds
/// while the body is in the air and runs down one a tick on the ground;
/// while it runs, the launcher on a stunned body does not lift it; once it
/// reaches 0 the launcher lifts again.
#[test]
fn a_launched_body_waits_out_its_relaunch_timer() {
    let (mut w, id) = with("dog", 1600);
    string(&mut w, &[B_LIGHT]);
    run(&mut w, 20, 0);
    string(&mut w, &[B_LAUNCH]);
    assert_eq!(w.enemy(id).unwrap().state, State::Airborne, "lifted");
    assert_eq!(w.enemy(id).unwrap().lift_wait, 240);
    let mut n = 0;
    while w.enemy(id).unwrap().state == State::Airborne && n < 300 {
        w.tick(Input::bits(0));
        n += 1;
    }
    assert_eq!(w.enemy(id).unwrap().state, State::Down, "landed");
    assert_eq!(w.enemy(id).unwrap().lift_wait, 240, "held in the air");
    run(&mut w, 10, 0);
    assert_eq!(w.enemy(id).unwrap().lift_wait, 230, "one a tick on the ground");
    // stunned again within the timer: the launcher hits but does not lift
    let restun = |w: &mut World| {
        let at = w
            .hero
            .pos
            .add(facing(w.hero.yaw, 0).scale(tool_core::model::mm(1600)));
        let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
        e.state = State::Stunned;
        e.stun = 90;
        e.pos = at;
    };
    restun(&mut w);
    let ev = string(&mut w, &[B_LAUNCH]);
    assert!(
        names(&ev, "hit").contains(&"launcher".to_string()),
        "the launcher lands"
    );
    assert_ne!(w.enemy(id).unwrap().state, State::Airborne, "not lifted again");
    let left = w.enemy(id).unwrap().lift_wait;
    assert!(left > 0 && left < 230);
    w.enemies.iter_mut().find(|e| e.id == id).unwrap().lift_wait = 0;
    restun(&mut w);
    string(&mut w, &[B_LAUNCH]);
    assert_eq!(
        w.enemy(id).unwrap().state,
        State::Airborne,
        "lifted once the timer is out"
    );
}

/// Puts the hero and a dog in the air, 1.5 m apart and `dy` apart in
/// height, hanging still.
fn both_in_air(dy: i32) -> (World, u32) {
    let mm = tool_core::model::mm;
    let (mut w, id) = with("dog", 1500);
    w.tick(Input::bits(0));
    w.hero.grounded = false;
    w.hero.pos = v3(0, mm(2000), 0);
    w.hero.vel = V3::ZERO;
    let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
    e.state = State::Airborne;
    e.pos = v3(0, mm(2000 + dy), -mm(1500));
    e.vel = V3::ZERO;
    e.float = 200;
    (w, id)
}

/// T21: from the air the hero grabs a body in the air within 1.6 m of its
/// height, and hangs while it holds; a body 2.5 m above is out of reach,
/// and from the ground an airborne body is not taken. The hold lasts 45
/// ticks in the air, then the body drops.
#[test]
fn the_hero_grabs_a_body_in_the_air() {
    let (mut w, id) = both_in_air(0);
    let ev = w.tick(Input::bits(B_GRAB));
    assert_eq!(w.hero.held, Some(id), "grabbed in the air");
    assert_eq!(names(&ev, "grab"), ["dog"]);
    let y = w.hero.pos.y;
    run(&mut w, 30, 0);
    assert_eq!(w.hero.pos.y, y, "the hero hangs while it holds");
    assert_eq!(w.hero.held, Some(id));
    let ev = run(&mut w, 20, 0);
    assert_eq!(names(&ev, "let_go"), ["free"], "an air hold lasts 45 ticks");
    assert_eq!(w.enemy(id).unwrap().state, State::Airborne, "the body falls");
    let (mut w, _) = both_in_air(2500);
    w.tick(Input::bits(B_GRAB));
    assert_eq!(w.hero.held, None, "2.5 m above: out of reach");
    let (mut w, id) = both_in_air(0);
    w.hero.grounded = true;
    w.hero.pos = V3::ZERO;
    w.enemies.iter_mut().find(|e| e.id == id).unwrap().pos.y = tool_core::model::mm(300);
    w.tick(Input::bits(B_GRAB));
    assert_eq!(
        w.hero.held, None,
        "from the ground, a body in the air is not taken"
    );
    // an air move may be cut short by a grab from its cancel tick
    let (mut w, id) = both_in_air(0);
    w.tick(Input::bits(B_LIGHT));
    until_ready(&mut w, 80);
    assert!(
        w.hero.act.is_some(),
        "still in the air light, past its cancel tick"
    );
    w.tick(Input::bits(B_GRAB));
    assert_eq!(w.hero.held, Some(id), "the grab cuts the air move short");
    assert!(w.hero.act.is_none());
}

/// T21: thrown from the air, heavy slams the body down for its 30 on
/// landing; the toss up is refused while the relaunch timer runs, and
/// allowed (and restarts it at 240) once it is out.
#[test]
fn air_throws_slam_and_respect_the_relaunch_timer() {
    let (mut w, id) = both_in_air(0);
    w.tick(Input::bits(B_GRAB));
    let before = health(&w, id);
    let ev = tap(&mut w, B_HEAVY);
    assert_eq!(names(&ev, "throw"), ["slam_throw"]);
    run(&mut w, 60, 0);
    assert_eq!(before - health(&w, id), 30);
    let (mut w, id) = both_in_air(0);
    w.enemies.iter_mut().find(|e| e.id == id).unwrap().lift_wait = 100;
    w.tick(Input::bits(B_GRAB));
    let ev = tap(&mut w, B_LAUNCH);
    assert!(names(&ev, "throw").is_empty(), "no toss up while the timer runs");
    assert_eq!(w.hero.held, Some(id));
    w.enemies.iter_mut().find(|e| e.id == id).unwrap().lift_wait = 0;
    let ev = tap(&mut w, B_LAUNCH);
    assert_eq!(names(&ev, "throw"), ["toss_up"]);
    assert_eq!(w.enemy(id).unwrap().lift_wait, 240);
}

/// T25: a light hit (a dog's bite) on the idle hero: 4 ticks of hit-stop,
/// then 12 of stun in which a press does nothing; the hero turns to the
/// blow and is pushed 400 mm away from it over 10 ticks (40 mm a tick).
#[test]
fn a_light_hit_staggers_and_pushes_the_hero() {
    let mm = tool_core::model::mm;
    let mut w = World::new();
    w.tick(Input::bits(0));
    let from = v3(0, 0, -mm(1500));
    let hp = w.hero.health;
    w.hurt("bite", 8, "light", from);
    assert_eq!(w.hero.health, hp - 8);
    assert_eq!(w.hero.stagger, 12);
    assert_eq!(w.hero.anim.clip, "hurt");
    let z0 = w.hero.pos.z;
    run(&mut w, 6, 0);
    tap(&mut w, B_LIGHT);
    assert!(w.hero.act.is_none(), "no move while reeling");
    run(&mut w, 20, 0);
    assert_eq!(w.hero.stagger, 0);
    let moved = w.hero.pos.z - z0;
    assert!(
        (moved - mm(400)).abs() <= mm(2),
        "pushed {} mm",
        moved * 1000 / ONE
    );
    tap(&mut w, B_LIGHT);
    assert!(w.hero.act.is_some(), "free again");
}

/// T25: a light attack is cut off by a hit; a heavy has super armor: it
/// plays on, the hero still takes the damage, and flashes for 16 ticks.
#[test]
fn super_armor_plays_through_a_hit() {
    let mut w = World::new();
    w.tick(Input::bits(0));
    let from = v3(0, 0, -tool_core::model::mm(1500));
    w.tick(Input::bits(B_LIGHT));
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("light_1"));
    w.hurt("bite", 8, "light", from);
    assert!(w.hero.act.is_none(), "a light attack is cut off");
    let mut w = World::new();
    w.tick(Input::bits(0));
    w.tick(Input::bits(B_HEAVY));
    let hp = w.hero.health;
    w.hurt("bite", 12, "heavy", from);
    assert_eq!(
        w.hero.act.as_ref().map(|a| a.name.as_str()),
        Some("heavy_1"),
        "armor holds"
    );
    assert_eq!(w.hero.health, hp - 12, "the damage still lands");
    assert_eq!(w.hero.stagger, 0);
    assert_eq!(w.hero.armor_flash, 16);
}

/// T25: a heavy hit staggers 24 ticks with its own clip; a second hit
/// while reeling hurts but does not restart the stagger (no stun-lock);
/// a hit in the air knocks down for 72 ticks, and no hit lands while down.
#[test]
fn heavy_hits_and_knockdowns() {
    let from = v3(0, 0, -tool_core::model::mm(1500));
    let mut w = World::new();
    w.tick(Input::bits(0));
    w.hurt("bite", 12, "heavy", from);
    assert_eq!((w.hero.stagger, w.hero.anim.clip.as_str()), (24, "hurt_heavy"));
    run(&mut w, 10, 0);
    let (left, hp) = (w.hero.stagger, w.hero.health);
    w.hurt("bite", 8, "light", from);
    assert_eq!(w.hero.health, hp - 8, "it hurts");
    assert_eq!(w.hero.stagger, left, "but the stagger runs on");
    let mut w = World::new();
    w.tick(Input::bits(0));
    w.hero.grounded = false;
    w.hero.pos.y = tool_core::model::mm(1500);
    w.hurt("bite", 8, "light", from);
    assert_eq!((w.hero.stagger, w.hero.anim.clip.as_str()), (72, "knockdown"));
    assert!(w.hero.down);
    let hp = w.hero.health;
    w.hurt("bite", 8, "light", from);
    assert_eq!(w.hero.health, hp, "no hit lands while down");
}

/// T30: the kick (Q or L1 with the launcher). On the ground it carries the
/// hero 3.5 m back over 10 ticks whether it lands or not, and no hit lands
/// on the hero in its first 14 ticks. In the air it needs someone in reach
/// (alone, the press does nothing); landing, it lifts the hero and gives
/// back one jump, which is used by the next jump in the air.
#[test]
fn the_kick_gets_space_and_a_jump_back() {
    let mm = tool_core::model::mm;
    let mut w = World::new();
    w.tick(Input::bits(0));
    let z0 = w.hero.pos.z;
    w.tick(Input::bits(B_MOD));
    w.tick(Input::bits(B_MOD | B_LAUNCH));
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("kick"));
    let hp = w.hero.health;
    w.hurt("bite", 8, "light", v3(0, 0, -mm(1500)));
    assert_eq!(w.hero.health, hp, "dodged in its first ticks");
    run(&mut w, 30, 0);
    let back = w.hero.pos.z - z0;
    assert!(
        (back - mm(3500)).abs() <= mm(20),
        "went back {} mm",
        back * 1000 / ONE
    );
    // alone in the air: no air kick
    let mut w = World::new();
    w.tick(Input::bits(0));
    tap(&mut w, B_JUMP);
    run(&mut w, 6, 0);
    w.tick(Input::bits(B_MOD));
    w.tick(Input::bits(B_MOD | B_LAUNCH));
    assert!(w.hero.act.is_none(), "nobody to kick off");
    // with a juggled dog in reach: it lands, lifts, and gives a jump back
    let (mut w, id) = with("dog", 1600);
    string(&mut w, &[B_LIGHT]);
    run(&mut w, 20, 0);
    string(&mut w, &[B_LAUNCH]);
    tap(&mut w, B_JUMP);
    run(&mut w, 8, 0);
    w.tick(Input::bits(B_MOD));
    let mut ev = w.tick(Input::bits(B_MOD | B_LAUNCH));
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("air_kick"));
    ev.extend(run(&mut w, 14, 0));
    assert!(names(&ev, "hit").contains(&"air_kick".to_string()), "it lands");
    assert_eq!(w.hero.air_jumps, 1, "a jump back");
    let _ = id;
    run(&mut w, 10, 0);
    let y = w.hero.pos.y;
    tap(&mut w, B_JUMP);
    run(&mut w, 4, 0);
    assert_eq!(w.hero.air_jumps, 0, "the jump is used");
    assert!(w.hero.pos.y > y, "and it rises");
}

/// T30: a kick that lands on a dog mid-leap breaks the leap: the dog stops
/// leaping ("disrupted"), and its bite does not land.
#[test]
fn the_kick_breaks_a_leap() {
    let (mut w, id) = with("dog", 1500);
    w.tick(Input::bits(0));
    {
        let clips = w.clips.clone();
        let model = w.models["dog"].clone();
        let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
        let lunge = e.clip("lunge");
        e.anim.play(&clips, &model, &lunge, 0);
        e.bit = false;
    }
    w.tick(Input::bits(B_MOD));
    let mut ev = w.tick(Input::bits(B_MOD | B_LAUNCH));
    ev.extend(run(&mut w, 14, 0));
    assert_eq!(names(&ev, "disrupted"), ["dog"]);
    assert!(!w.enemy(id).unwrap().doing("lunge"));
    let hp = w.hero.health;
    run(&mut w, 40, 0);
    assert_eq!(w.hero.health, hp, "no bite");
}

/// T30: the warden reads the hero's swing: resting from a leap (so it
/// holds no attack token), 3.1 m from the hero, it steps back (its tree's
/// back_off) while the hero winds up a heavy, and does not while the
/// hero stands still (it backs off unprovoked only inside 3 m).
#[test]
fn the_warden_steps_out_of_a_swing() {
    for swing in [true, false] {
        let (mut w, id) = with("warden", 3100);
        w.enemies.iter_mut().find(|e| e.id == id).unwrap().brain.cooldown = 600;
        w.tick(Input::bits(0));
        let mut nodes = Vec::new();
        w.tick(Input::bits(if swing { B_HEAVY } else { 0 }));
        for _ in 0..14 {
            w.tick(Input::bits(0));
            nodes.push(w.enemy(id).unwrap().brain.node.clone());
        }
        assert_eq!(
            nodes.iter().any(|n| n == "back_off"),
            swing,
            "swing {swing}: {nodes:?}"
        );
    }
}

/// Starts enemy `id`'s lunge on this tick, as its tree would.
fn leap(w: &mut World, id: u32) {
    let clips = w.clips.clone();
    let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
    let model = w.models[&e.model].clone();
    let lunge = e.clip("lunge");
    e.anim.play(&clips, &model, &lunge, 0);
    e.bit = false;
    e.struck = 0;
}

/// T31: LT parries. A dog's lunge bites on its ticks 30-35; a parry
/// pressed on its tick 14 is open from the next tick to 16 ticks on, so
/// it meets the bite: no damage, the dog (no guard) stunned, the hero
/// stopped 10 ticks with the gold flash and into the riposte, and 40
/// style points. Pressed on the lunge's first tick, the parry has closed
/// by tick 30, and the bite lands (8).
#[test]
fn a_parry_turns_a_bite_aside() {
    for early in [false, true] {
        let (mut w, id) = with("dog", 1500);
        w.tick(Input::bits(0));
        leap(&mut w, id);
        let hp = w.hero.health;
        let mut ev = run(&mut w, if early { 0 } else { 14 }, 0);
        ev.extend(tap(&mut w, B_PARRY));
        let mut flash = 0;
        for _ in 0..40 {
            ev.extend(w.tick(Input::bits(0)));
            flash = flash.max(w.hero.parry_flash);
            if names(&ev, "parried").len() == 1 && w.hero.hitstop > 0 {
                assert_eq!(w.hero.act.as_ref().unwrap().name, "riposte");
            }
        }
        if early {
            assert!(names(&ev, "parried").is_empty());
            assert_eq!(w.hero.health, hp - 8, "the bite lands after the parry closes");
        } else {
            assert_eq!(names(&ev, "parried"), ["dog"]);
            assert_eq!(names(&ev, "parry"), ["dog"]);
            assert_eq!(w.hero.health, hp, "nothing reaches the hero");
            assert_eq!(
                w.enemy(id).unwrap().state,
                State::Stunned,
                "a dog has no guard: stunned"
            );
            assert_eq!(flash, 18);
            assert_eq!(w.style.points, 40);
            assert!(names(&ev, "sound").contains(&"parry".to_string()));
            assert!(names(&ev, "rumble").contains(&"parry".to_string()));
        }
    }
}

/// T31: a parry puts 3 strain on a guard: the sparring beast's guard of 6
/// holds the first (it staggers back 30 ticks, its strain 3) and breaks on
/// the second, stunned for the stun window (90).
#[test]
fn two_parries_break_a_beasts_guard() {
    let (mut w, id) = with("sparring_beast", 1500);
    w.tick(Input::bits(0));
    for n in 1..=2 {
        leap(&mut w, id);
        let mut ev = run(&mut w, 14, 0);
        ev.extend(tap(&mut w, B_PARRY));
        for _ in 0..30 {
            ev.extend(w.tick(Input::bits(0)));
            if !names(&ev, "parried").is_empty() {
                break;
            }
        }
        assert_eq!(names(&ev, "parried"), ["sparring_beast"], "parry {n}");
        let e = w.enemy(id).unwrap();
        if n == 1 {
            assert_eq!((e.state, e.strain, e.hold), (State::Idle, 3, 30));
            assert!(names(&ev, "guard_break").is_empty());
            run(&mut w, 60, 0);
        } else {
            assert_eq!((e.state, e.stun), (State::Stunned, 90));
            assert_eq!(names(&ev, "guard_break"), ["sparring_beast"]);
        }
    }
}

/// T31: a parry turns a caster's bolt aside: no damage, the parry's flash.
#[test]
fn a_parry_turns_a_bolt_aside() {
    for parry in [true, false] {
        let mut w = World::new();
        w.tick(Input::bits(0));
        if parry {
            tap(&mut w, B_PARRY);
        }
        let at = v3(0, fx::int(1), -fx::int(2));
        w.bolts.push(Bolt {
            pos: at,
            prev_pos: at,
            vel: v3(0, 0, ONE / 5),
            life: 60,
            damage: 9,
            radius: ONE / 2,
            body: fx::int(2),
            rgb: [0, 0, 0],
        });
        let hp = w.hero.health;
        let ev = run(&mut w, 12, 0);
        if parry {
            assert_eq!(names(&ev, "parry"), ["bolt"]);
            assert_eq!(w.hero.health, hp);
        } else {
            assert_eq!(w.hero.health, hp - 9);
        }
        assert!(w.bolts.is_empty());
    }
}

/// T31: a missed parry holds the hero until its cancel tick (28): a light
/// pressed on its fifth tick comes out only then.
#[test]
fn a_missed_parry_plays_out() {
    let mut w = World::new();
    w.tick(Input::bits(B_PARRY));
    run(&mut w, 4, 0);
    w.tick(Input::bits(B_LIGHT));
    let mut started = None;
    for t in 6..40 {
        w.tick(Input::bits(if t % 6 == 0 { B_LIGHT } else { 0 }));
        if started.is_none() && w.hero.act.as_ref().is_some_and(|a| a.name.starts_with("light")) {
            started = Some(w.hero.anim.tick);
            assert!(t >= 28, "light started on tick {t}");
        }
    }
    assert!(started.is_some());
}

/// T31: the beast catches the launcher, stunned or not: no damage, no
/// lift, its stun and strain gone, and the hero reels as from a heavy
/// blow (24 ticks); a stunned stalker is launched as ever.
#[test]
fn the_beast_catches_a_launcher() {
    let (mut w, id) = stunned("beast");
    w.enemies[0].strain = 3;
    let hp = (w.hero.health, health(&w, id));
    let ev = run(&mut w, 16, 0)
        .into_iter()
        .chain(tap(&mut w, B_LAUNCH))
        .chain(run(&mut w, 14, 0))
        .collect::<Vec<_>>();
    let e = w.enemy(id).unwrap();
    assert_eq!(names(&ev, "caught"), ["beast"]);
    assert_eq!((e.state, e.strain, e.lift_wait), (State::Idle, 0, 0));
    assert!(e.doing("parry"));
    assert_eq!((w.hero.health, health(&w, id)), hp, "no damage either way");
    assert_eq!(names(&ev, "staggered"), ["heavy"]);
    let (mut w, id) = stunned("stalker");
    let ev = tap(&mut w, B_LAUNCH)
        .into_iter()
        .chain(run(&mut w, 14, 0))
        .collect::<Vec<_>>();
    assert!(names(&ev, "caught").is_empty());
    assert_eq!(w.enemy(id).unwrap().state, State::Airborne);
}

/// T31: only a throw lifts the beast: grabbed while stunned, the
/// launcher tosses it up (its relaunch timer set, 240), and it rises.
#[test]
fn only_a_throw_lifts_the_beast() {
    let (mut w, id) = stunned("beast");
    tap(&mut w, B_GRAB);
    assert_eq!(w.hero.held, Some(id));
    let ev = tap(&mut w, B_LAUNCH);
    assert_eq!(names(&ev, "throw"), ["toss_up"]);
    let e = w.enemy(id).unwrap();
    assert_eq!((e.state, e.lift_wait), (State::Airborne, 240));
    // tossed 3.5 m up: 20 ticks on it is still rising, above 2 m
    run(&mut w, 20, 0);
    let e = w.enemy(id).unwrap();
    assert!(e.pos.y > fx::int(2), "{} mm up", e.pos.y * 1000 / ONE);
}

/// T31: the beast's leap, from 3.6 m (its tree leaps inside 4.2 m),
/// strikes twice, the upper claws then the lower: two blows of 11 (the
/// second lands in the first's grace: it hurts and does not stagger again).
#[test]
fn the_beast_strikes_twice_in_a_leap() {
    let (mut w, id) = with("beast", 3600);
    w.tick(Input::bits(0));
    leap(&mut w, id);
    let hp = w.hero.health;
    let ev = run(&mut w, 70, 0);
    let blows: Vec<i32> = ev.iter().filter(|e| e.kind == "bitten").map(|e| e.a).collect();
    assert_eq!(blows, [11, 11]);
    assert_eq!(w.hero.health, hp - 22);
    assert_eq!(names(&ev, "staggered"), ["heavy"]);
}

/// T32: the variants keep their kinds' rules with new numbers: a light hit
/// stuns a dog (poise 0) but not a pack leader (poise 2); the young and
/// the old beast catch a launcher as the beast does.
#[test]
fn the_variants_keep_their_kinds_rules() {
    for (kind, stunned) in [("dog", true), ("alpha_dog", false)] {
        let (mut w, id) = with(kind, 1500);
        w.tick(Input::bits(0));
        tap(&mut w, B_LIGHT);
        run(&mut w, 12, 0);
        assert_eq!(w.enemy(id).unwrap().state == State::Stunned, stunned, "{kind}");
    }
    for kind in ["beast_whelp", "elder_beast"] {
        let (mut w, _) = stunned(kind);
        let ev = tap(&mut w, B_LAUNCH)
            .into_iter()
            .chain(run(&mut w, 14, 0))
            .collect::<Vec<_>>();
        assert_eq!(names(&ev, "caught"), [kind]);
    }
}

/// Runs the keeper's chain from 3 m, pressing parry 3 ticks before each
/// strike whose index is in `parry` (strikes are 0-4); returns the events.
/// (A strike that lands staggers the hero 16 ticks; strikes come 22 apart,
/// so the next can still be parried, pressed late.)
fn keeper_chain(w: &mut World, id: u32, parry: &[usize]) -> Vec<Event> {
    leap(w, id);
    let clip = w.clips["keeper_lunge"].clone();
    let starts: Vec<u32> = clip
        .events
        .hit
        .into_iter()
        .chain(clip.events.more.iter().copied())
        .map(|[a, _]| a)
        .collect();
    let mut ev = Vec::new();
    for _ in 0..400 {
        let e = w.enemy(id).unwrap();
        let k = e.struck as usize;
        let press = e.doing("lunge")
            && e.hitstop == 0
            && k < starts.len()
            && e.anim.tick + 3 == starts[k]
            && parry.contains(&k);
        ev.extend(w.tick(Input::bits(if press { B_PARRY } else { 0 })));
        if !w.enemy(id).unwrap().doing("lunge") {
            break;
        }
    }
    ev
}

/// T33: the keeper's chain is five strikes; parried all five in a row it
/// breaks open, stunned for the window (90), with five parries told; a
/// strike that lands in the middle (the third) starts the count again, so
/// parrying the rest does not break it, and the landed strike hurts (8).
#[test]
fn parrying_the_whole_chain_breaks_the_keeper() {
    let (mut w, id) = with("keeper", 3000);
    w.tick(Input::bits(0));
    let ev = keeper_chain(&mut w, id, &[0, 1, 2, 3, 4]);
    assert_eq!(names(&ev, "parried").len(), 5);
    assert_eq!(names(&ev, "chain_broken"), ["keeper"]);
    let e = w.enemy(id).unwrap();
    assert_eq!((e.state, e.stun), (State::Stunned, 90));
    let (mut w, id) = with("keeper", 3000);
    w.tick(Input::bits(0));
    let hp = w.hero.health;
    let ev = keeper_chain(&mut w, id, &[0, 1, 3, 4]);
    assert_eq!(names(&ev, "parried").len(), 4);
    assert!(names(&ev, "chain_broken").is_empty());
    assert_eq!(w.hero.health, hp - 8);
    assert_ne!(w.enemy(id).unwrap().state, State::Stunned);
}

/// T35 (Sam, 2026-11-20): the keeper steps in and stops at arm's length,
/// 1000 mm at scale 115 = 1150 mm (its reach 1495), never carrying through
/// the hero; once its first strike comes it keeps its ground through every
/// parry of the chain. From 3600 mm its clip alone would carry it 2950 mm,
/// to 650 mm.
#[test]
fn the_keeper_holds_its_ground() {
    let (mut w, id) = with("keeper", 3600);
    w.tick(Input::bits(0));
    let mut gaps = Vec::new();
    let mut at_strikes = Vec::new();
    let mut ev = Vec::new();
    leap(&mut w, id);
    for _ in 0..200 {
        let e = w.enemy(id).unwrap();
        let k = e.struck as usize;
        let press = e.doing("lunge") && e.hitstop == 0 && [23, 45, 67, 89, 111].get(k) == Some(&e.anim.tick);
        ev.extend(w.tick(Input::bits(if press { B_PARRY } else { 0 })));
        let e = w.enemy(id).unwrap();
        gaps.push(e.pos.sub(w.hero.pos).len_xz());
        if e.doing("lunge") && e.anim.tick >= 26 {
            at_strikes.push(e.pos);
        }
        if !e.doing("lunge") {
            break;
        }
    }
    assert_eq!(names(&ev, "parried").len(), 5);
    let min = *gaps.iter().min().unwrap();
    assert!(
        min >= tool_core::model::mm(1140),
        "came to {} mm",
        min * 1000 / ONE
    );
    let hx: Vec<_> = at_strikes
        .iter()
        .map(|p| (p.x * 1000 / ONE, p.z * 1000 / ONE))
        .collect();
    assert!(at_strikes.windows(2).all(|p| p[0] == p[1]), "{hx:?}");
}

/// T33: each stance reflects one button: in its smoke stance (the second)
/// a light does not land, the hero takes 8 and reels, the keeper keeps its
/// health; a heavy lands. In its dots stance (the first) the launcher is
/// reflected, in its embers stance (the third) the heavy, whose super armor
/// (T25) takes the 8 without reeling.
#[test]
fn each_stance_reflects_its_button() {
    for (stance, press, reflected) in [
        (1, B_LIGHT, true),
        (1, B_HEAVY, false),
        (0, B_LAUNCH, true),
        (0, B_LIGHT, false),
        (2, B_HEAVY, true),
    ] {
        let (mut w, id) = with("keeper", 1500);
        w.tick(Input::bits(0));
        w.enemies[0].stance = stance;
        w.enemies[0].brain.cooldown = 600;
        let (hp, ehp) = (w.hero.health, health(&w, id));
        let ev = tap(&mut w, press)
            .into_iter()
            .chain(run(&mut w, 20, 0))
            .collect::<Vec<_>>();
        let marks = ["dots", "smoke", "embers"];
        if reflected {
            assert_eq!(names(&ev, "reflected"), [marks[stance]], "stance {stance}");
            assert_eq!((w.hero.health, health(&w, id)), (hp - 8, ehp));
            if press == B_HEAVY {
                assert_eq!(names(&ev, "armor").len(), 1);
            } else {
                assert_eq!(names(&ev, "staggered"), ["heavy"]);
            }
        } else {
            assert!(names(&ev, "reflected").is_empty(), "stance {stance}");
            assert!(health(&w, id) < ehp);
        }
    }
}

/// T33: the stances turn every 420 ticks, dots, smoke, embers, dots.
#[test]
fn the_keepers_stances_turn() {
    let (mut w, id) = with("keeper", 20000);
    w.tick(Input::bits(0));
    let mut seen = vec![w.enemy(id).unwrap().stance];
    for _ in 0..3 {
        run(&mut w, 420, 0);
        seen.push(w.enemy(id).unwrap().stance);
    }
    assert_eq!(seen, [0, 1, 2, 0]);
}

/// T36: a beaten keeper (health 1, a light in its dots stance, which
/// reflects only the launcher). The blow does not kill it: it kneels spent
/// (Down, health 0), and a "spent" event is told, no "die". Another blow
/// does not land on it (no hit event).
fn beaten_keeper(mm: i32) -> (World, u32) {
    let (mut w, id) = with("keeper", mm);
    w.tick(Input::bits(0));
    w.enemies[0].stance = 0;
    w.enemies[0].brain.cooldown = 600;
    w.enemies[0].health = 1;
    (w, id)
}

#[test]
fn a_beaten_keeper_kneels_for_its_finisher() {
    let (mut w, id) = beaten_keeper(1500);
    let ev = tap(&mut w, B_LIGHT)
        .into_iter()
        .chain(run(&mut w, 40, 0))
        .collect::<Vec<_>>();
    assert_eq!(names(&ev, "spent"), [id.to_string()]);
    assert!(names(&ev, "die").is_empty());
    let e = w.enemy(id).unwrap();
    assert!(e.spent);
    assert_eq!((e.state, e.health), (State::Down, 0));
    let again = tap(&mut w, B_LIGHT)
        .into_iter()
        .chain(run(&mut w, 40, 0))
        .collect::<Vec<_>>();
    assert!(names(&again, "hit").is_empty());
    assert_eq!(w.enemy(id).unwrap().state, State::Down);
}

/// T36: the grab starts the finisher only within reach: 1300 mm past the
/// keeper's radius (650 x 1.15 = 747 mm; 2047 mm in all). From 3 m it does
/// nothing; from 1.5 m it starts, and the hero plays its finisher clip.
#[test]
fn the_finisher_starts_only_within_reach() {
    for (mm, starts) in [(3000, false), (1500, true)] {
        let (mut w, id) = beaten_keeper(mm);
        w.make_spent(id);
        let ev = tap(&mut w, B_GRAB);
        assert_eq!(w.finish.is_some(), starts, "from {mm} mm");
        assert_eq!(names(&ev, "finisher").len(), starts as usize);
        if starts {
            assert_eq!(w.hero.anim.clip, "hero_finish");
        }
    }
}

/// T36: the finisher plays its 540 ticks: no harm comes to the hero, the
/// keeper is cut in two on tick 324 (one "slice"), and at the end it lies
/// dead in two halves, the hero on the ground and free again.
#[test]
fn the_finisher_cuts_the_keeper_in_two() {
    let (mut w, id) = beaten_keeper(1500);
    w.make_spent(id);
    let hp = w.hero.health;
    let mut ev = tap(&mut w, B_GRAB);
    let mut sliced_at = None;
    for _ in 0..600 {
        let t = w.finish.as_ref().map(|f| f.t);
        let step = w.tick(Input::bits(B_LIGHT));
        if sliced_at.is_none() && !names(&step, "slice").is_empty() {
            sliced_at = w.finish.as_ref().map(|f| f.t);
        }
        ev.extend(step);
        if t.is_none() {
            break;
        }
        if w.finish.is_some() {
            assert_eq!(w.hero.anim.clip, "hero_finish");
        }
        // the halves part from the cut on
        if w.finish.as_ref().is_some_and(|f| f.t == 340) {
            assert_eq!(w.enemy(id).unwrap().split, 17);
        }
    }
    assert_eq!(sliced_at, Some(324));
    assert_eq!(names(&ev, "slice").len(), 1);
    assert_eq!(names(&ev, "finished"), ["keeper"]);
    assert!(w.finish.is_none());
    assert_eq!(w.hero.health, hp);
    assert_eq!(w.hero.pos.y, 0);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.state, State::Dead);
    assert!(e.split > 0 && !e.spent);
}

/// T36: "vie pulls in to have both faces of the protag and boss in view":
/// on the finisher's opening and on the clash (tick 106), both heads lie
/// within half the field of view of where the camera looks, and the camera
/// stands within 3.6 m of each.
#[test]
fn the_finisher_frames_both_faces() {
    let (mut w, id) = beaten_keeper(1500);
    w.make_spent(id);
    tap(&mut w, B_GRAB);
    for at in [2, 106] {
        while w.finish.as_ref().is_some_and(|f| f.t < at) {
            w.tick(Input::bits(0));
        }
        let (eye, look, fov, _) = w.finish_camera(ONE).unwrap();
        let fwd = look.sub(eye).norm();
        let head = |model: &str, root: tool_core::geom::Affine, pose: Vec<[i32; 3]>, scale: i32| {
            let m = &w.models[model];
            m.joint_at(&root, &pose, scale, m.joint("head").unwrap())
        };
        let hm = &w.models["hero"];
        let hero_root =
            tool_core::geom::Affine::translate(w.hero.pos).then(&tool_core::geom::Affine::rot_y(w.hero.yaw));
        let h = head("hero", hero_root, w.hero.anim.pose(&w.clips, hm), ONE);
        let e = w.enemy(id).unwrap();
        let km = &w.models[&e.model];
        let k_root = tool_core::geom::Affine::translate(e.pos).then(&tool_core::geom::Affine::rot_y(e.yaw));
        let k = head("keeper", k_root, e.anim.pose(&w.clips, km), e.scale(&w.rules));
        for (who, p) in [("hero", h), ("keeper", k)] {
            let to = p.sub(eye);
            let cos = fx::div(to.dot(fwd), to.len());
            assert!(
                cos >= fx::cos(fov / 2),
                "{who}'s head is out of view at tick {at}"
            );
            assert!(
                to.len() <= tool_core::model::mm(3600),
                "{who} is {} mm away at tick {at}",
                to.len() * 1000 / ONE
            );
        }
    }
}

/// T38 (Sam, 2026-11-20): Alien Slayer (light, heavy, light, light, heavy,
/// launcher) is six presses, the cap, but a launcher ends its string with
/// no recovery: the Skybreaker may be cut from its cancel tick (24), no
/// "recovery" is told, and a jump pressed then leaves the ground at once.
#[test]
fn alien_slayer_leaves_the_hero_free_to_follow() {
    let mut w = World::new();
    let mut ev = string(&mut w, &[B_LIGHT, B_HEAVY, B_LIGHT, B_LIGHT, B_HEAVY]);
    ev.extend(tap(&mut w, B_LAUNCH));
    assert_eq!(names(&ev, "combo"), ["first", "first_launch"]);
    let a = w.hero.act.clone().unwrap();
    assert_eq!(a.name, "skybreaker");
    assert!(!a.capped);
    while w.hero.anim.tick < 24 {
        ev.extend(w.tick(Input::bits(0)));
    }
    ev.extend(tap(&mut w, B_JUMP));
    ev.extend(run(&mut w, 4, 0));
    assert!(!w.hero.grounded, "the jump comes out");
    assert!(names(&ev, "recovery").is_empty());
}

/// T39 (Sam, 2026-11-20): in the air, the ability with jump dives down a
/// line at the locked target. Here the hero jumps, spends its Updraft, then
/// dives at a dog 2.5 m ahead: no jump comes out of the press, the kick
/// strikes the dog (one "dive_hit"), the hero springs up off it, and an air
/// kick off the dog gives the Updraft back.
#[test]
fn the_dive_kick_strikes_the_target_and_gives_the_updraft_back() {
    let (mut w, id) = with("dog", 2500);
    w.enemies[0].brain.cooldown = 600;
    w.tick(Input::bits(0));
    assert_eq!(w.hero.lock, Some(id), "locked on from the start");
    tap(&mut w, B_JUMP);
    run(&mut w, 6, 0);
    tap(&mut w, B_MOD | B_HEAVY);
    assert!(w.hero.lifted, "the Updraft is spent");
    until_ready(&mut w, 40);
    let hp = health(&w, id);
    // a jump an air kick gave back is waiting: the press must not take it
    w.hero.air_jumps = 1;
    let mut ev = w.tick(Input::bits(B_MOD | B_JUMP));
    ev.extend(w.tick(Input::bits(0)));
    let mut sprang = false;
    for _ in 0..60 {
        let step = w.tick(Input::bits(0));
        let hit = !names(&step, "dive_hit").is_empty();
        ev.extend(step);
        if hit {
            sprang = w.hero.vel.y > 0;
            break;
        }
    }
    assert!(names(&ev, "jump").is_empty(), "the press is the dive, not a jump");
    assert_eq!(names(&ev, "dive_hit"), [id.to_string()]);
    assert!(health(&w, id) < hp);
    assert!(sprang, "the hero springs off the body");
    assert!(!w.hero.grounded);
    until_ready(&mut w, 20);
    tap(&mut w, B_MOD | B_LAUNCH);
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("air_kick"));
    assert!(!w.hero.lifted, "the Updraft is back");
}

/// T42: heavy, light, light, heavy is the Undertow string: its third press
/// plays the Riptide and its last the Undertow, which names the string. On a
/// large dog 2.4 m ahead (inside the Undertow's 2.8 m reach), every hit
/// before the last pushes it away; the Undertow (push -1200 mm, the large
/// dog's push 45%: 540 mm toward the hero) leaves it nearer than before.
#[test]
fn heavy_light_light_heavy_is_the_undertow_and_pulls_bodies_in() {
    let (mut w, id) = with("large_dog", 2400);
    let ev = string(&mut w, &[B_HEAVY, B_LIGHT, B_LIGHT]);
    assert!(
        names(&ev, "hit").contains(&"riptide".to_string()),
        "{:?}",
        names(&ev, "hit")
    );
    let before = w.enemy(id).unwrap().pos.sub(w.hero.pos).len_xz();
    let ev = string(&mut w, &[B_HEAVY]);
    assert_eq!(names(&ev, "combo"), ["undertow"]);
    assert!(names(&ev, "hit").contains(&"undertow".to_string()));
    let after = w.enemy(id).unwrap().pos.sub(w.hero.pos).len_xz();
    assert!(after < before, "pulled in: {before} -> {after}");
}

/// T44: under the ground a burrower takes no hit and no lock: a light on
/// one swimming 1.6 m ahead leaves its health whole (220).
#[test]
fn a_burrower_under_the_ground_cannot_be_hit() {
    let (mut w, id) = with("burrower", 1600);
    assert!(w.enemy(id).unwrap().under > 0, "it starts under");
    w.hero.lock = None;
    string(&mut w, &[B_LIGHT]);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.health, 220);
    assert_eq!(w.hero.lock, None, "nothing to lock");
}

/// T44: it leaps out near the hero: swimming from 6 m at 3.6 m/s it comes
/// within the 3.5 m eruption distance well before its 240 ticks run out,
/// but not before 90 ticks under (min_under); it leaps into the air.
#[test]
fn a_burrower_leaps_out_near_the_hero() {
    let (mut w, id) = with("burrower", 6000);
    let mut at = None;
    for t in 0..400u32 {
        let ev = w.tick(Input::bits(0));
        if ev.iter().any(|e| e.kind == "erupt") {
            at = Some(t);
            break;
        }
    }
    let t = at.expect("it erupted");
    assert!((89..240).contains(&t), "erupted at {t}");
    assert_eq!(w.enemy(id).unwrap().state, State::Airborne);
}

/// T44: hit in the air, its guard breaks at once and air hits deal double:
/// a light (10) on a leaping burrower takes 20, not 15, and tells
/// guard_break.
#[test]
fn a_burrower_hit_in_the_air_breaks_and_takes_double() {
    let (mut w, id) = with("burrower", 1600);
    {
        let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
        e.under = 0;
        e.state = State::Airborne;
        e.leapt = true;
        e.pos.y = tool_core::model::mm(600);
        e.float = 200;
    }
    let ev = string(&mut w, &[B_LIGHT]);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.health, 200);
    assert!(!e.leapt);
    assert!(names(&ev, "guard_break").contains(&"burrower".to_string()));
}

/// Launch a dummy and jump after it: the opening of every air string.
fn launched_and_up(w: &mut World) {
    string(w, &[B_LIGHT]);
    run(w, 10, 0);
    string(w, &[B_LAUNCH]);
    tap(w, B_JUMP);
    run(w, 14, 0);
}

/// T44: air light, air heavy, then L1 + B is the Meteor string: its end is
/// the Meteor Kick, which names the string and sends the body flying as a
/// thrown body.
#[test]
fn the_meteor_string_sends_the_body_flying() {
    let (mut w, id) = with("dummy", 1600);
    launched_and_up(&mut w);
    let mut ev = string(&mut w, &[B_LIGHT, B_HEAVY]);
    ev.extend(string(&mut w, &[B_MOD | B_LAUNCH]));
    assert_eq!(names(&ev, "combo"), ["meteor"], "{:?}", w.hero.air_presses);
    assert!(names(&ev, "hit").contains(&"meteor_kick".to_string()));
    assert_eq!(w.enemy(id).unwrap().thrown, Some(Throw::Toss));
}

/// T44: the Updraft, air light, air light, then a grab is the Air Suplex
/// string: the grab becomes the suplex, a throw driven into the ground.
#[test]
fn the_updraft_string_ends_in_an_air_suplex() {
    let (mut w, id) = with("dummy", 1600);
    launched_and_up(&mut w);
    let mut ev = string(&mut w, &[B_LIGHT, B_MOD | B_HEAVY, B_LIGHT, B_LIGHT]);
    ev.extend(tap(&mut w, B_GRAB));
    assert_eq!(names(&ev, "combo"), ["suplex"], "{:?}", w.hero.air_presses);
    assert_eq!(w.enemy(id).unwrap().thrown, Some(Throw::Suplex));
}

/// One tick of the air suplex's flight, as the tests read it.
struct Frame {
    t: u32,
    hero: V3,
    tilt: i32,
    yaw: i32,
    body: V3,
    body_tilt: i32,
    held: bool,
    clip: String,
}

/// T56: the Air Suplex string ended on the dummy (a dog at 110%); the
/// flight recorded tick by tick to the smash, with the hero's feet where
/// the grab connected and the world on the tick before the smash.
fn air_suplex() -> (World, u32, V3, Vec<Frame>, Vec<Event>, World) {
    let (mut w, id) = with("dummy", 1600);
    launched_and_up(&mut w);
    string(&mut w, &[B_LIGHT, B_MOD | B_HEAVY, B_LIGHT, B_LIGHT]);
    let mut ev = w.tick(Input::bits(B_GRAB));
    let from = w.suplex.as_ref().expect("the grab starts the flight").from;
    let mut frames = Vec::new();
    let mut before = w.clone();
    for _ in 0..200 {
        let e = w.enemy(id).unwrap();
        frames.push(Frame {
            t: w.suplex.as_ref().map_or(0, |s| s.t),
            hero: w.hero.pos,
            tilt: w.hero.tilt,
            yaw: w.hero.yaw,
            body: e.pos,
            body_tilt: e.tilt,
            held: w.hero.held == Some(id),
            clip: w.hero.anim.clip.clone(),
        });
        if w.suplex.is_none() {
            break;
        }
        before = w.clone();
        ev.extend(w.tick(Input::bits(0)));
    }
    (w, id, from, frames, ev, before)
}

fn mm_of(q: i32) -> i32 {
    (q as i64 * 1000 / ONE as i64) as i32
}

fn deg_of(a: i32) -> i32 {
    (a as i64 * 360 / fx::TURN as i64) as i32
}

/// T56: the flight rises two of the hero's jumps (2 × jump_mm 3200 =
/// 6.4 m) over the height where the grab connected, at its top (tick 40,
/// rise_ticks), within 20 mm; it travels forward 2.4 m (travel_mm, within
/// 50 mm) over the arc; the body stays in the hero's hands to the smash;
/// and the rise and the fall are each one curve: the height climbs every
/// tick to the top and drops every tick after.
#[test]
fn the_air_suplex_rises_two_jumps_over_the_grab() {
    let (w, _, from, frames, _, _) = air_suplex();
    let top = frames.iter().max_by_key(|f| f.hero.y).unwrap();
    assert!(
        (mm_of(top.hero.y - from.y) - 6400).abs() <= 20,
        "top {} mm over the grab",
        mm_of(top.hero.y - from.y)
    );
    assert_eq!(top.t, 40, "the top comes at rise_ticks");
    for p in frames.windows(2).filter(|p| p[1].t > 0) {
        if p[1].t <= 40 {
            assert!(p[1].hero.y > p[0].hero.y, "rising at tick {}", p[1].t);
        } else {
            assert!(p[1].hero.y < p[0].hero.y, "falling at tick {}", p[1].t);
        }
    }
    assert!(
        frames.iter().filter(|f| f.t > 0).all(|f| f.held),
        "held all the way"
    );
    // and the hero plays the suplex's own clip all the way, not the fall
    let clips: Vec<&str> = frames
        .iter()
        .filter(|f| f.t > 0)
        .map(|f| f.clip.as_str())
        .collect();
    assert!(clips.iter().all(|c| *c == "air_suplex"), "{clips:?}");
    let gone = w.hero.pos.sub(from);
    assert!(
        (mm_of(v3(gone.x, 0, gone.z).len()) - 2400).abs() <= 50,
        "travelled {} mm",
        mm_of(v3(gone.x, 0, gone.z).len())
    );
}

/// T56: one full somersault near the top: the hero's tilt turns through a
/// whole turn (360°, within 2°), all of it between ticks 28 and 52 (the
/// top is 40); the hero is upright before it and after it.
#[test]
fn the_air_suplex_flips_over_at_the_top() {
    let (_, _, _, frames, _, _) = air_suplex();
    let mut turned = 0;
    for p in frames.windows(2) {
        let d = fx::wrap(p[1].tilt - p[0].tilt);
        if d != 0 {
            assert!((28..=52).contains(&p[1].t), "the tilt moves at tick {}", p[1].t);
        }
        turned += d;
    }
    assert!(
        (deg_of(turned).abs() - 360).abs() <= 2,
        "turned {}°",
        deg_of(turned)
    );
    assert!(frames
        .iter()
        .filter(|f| f.t <= 28 || f.t >= 52)
        .all(|f| f.tilt == 0));
}

/// T56: the corkscrew: on the way down, after the flip, the hero turns
/// two whole turns about the line of the fall (720°, within 2°); no turn
/// at all on the way up. The body hangs under the hero throughout it: its
/// hips straight below the hero's, so it turns with them.
#[test]
fn the_air_suplex_corkscrews_down() {
    let (w, id, _, frames, _, _) = air_suplex();
    let (mut up, mut down) = (0, 0);
    for p in frames.windows(2) {
        let d = fx::wrap(p[1].yaw - p[0].yaw);
        // (the frame after the smash, out of the flight, reads t 0)
        if p[1].t > 0 && p[1].t <= 40 {
            up += d;
        } else {
            down += d;
        }
    }
    assert_eq!(up, 0, "no spin on the way up");
    assert!((deg_of(down).abs() - 720).abs() <= 2, "spun {}°", deg_of(down));
    // under the hero: the body's hips (its pivot turned by its yaw and
    // tilt) lie within 10 mm across of the hero's hips
    let dm = &w.models[&w.enemy(id).unwrap().model];
    let sc = w.enemy(id).unwrap().scale(&w.rules);
    let bp = dm.pivot().scale(sc);
    for f in frames.iter().filter(|f| f.t >= 53 && f.held) {
        let yaw = fx::wrap(f.yaw + fx::HALF);
        let hips = f.body.add(tool_core::geom::Affine::rot_y(yaw).apply(bp));
        let d = hips.sub(f.hero);
        assert!(
            mm_of(v3(d.x, 0, d.z).len()) <= 10,
            "tick {}: {} mm across",
            f.t,
            mm_of(v3(d.x, 0, d.z).len())
        );
        assert!(hips.y < f.hero.y, "tick {}: the body is below", f.t);
        // and head down all the way (the dog's 123.3° nose down)
        assert!(
            (deg_of(f.body_tilt) + 123).abs() <= 1,
            "tick {}: tilt {}°",
            f.t,
            deg_of(f.body_tilt)
        );
    }
}

/// T56: the tilt that puts a body head down, from its model: a person's
/// head is straight over the hips, so half a turn (180°); a dog's head is
/// 420 mm up and 640 mm forward of its hips, 56.7° from straight up, so
/// 180 - 56.7 = 123.3° nose down (a forward pitch is negative), within 1°.
#[test]
fn a_body_is_tipped_head_down_by_its_shape() {
    let w = World::new();
    assert!((deg_of(fx::wrap(head_down(&w.models["hero"]) - fx::HALF))).abs() <= 1);
    let dog = deg_of(head_down(&w.models["dog"]) * 10);
    assert!((dog + 1233).abs() <= 10, "dog: {}°/10", dog);
}

/// T56: the body lands head first: on the tick before the smash its
/// head (or jaw) is the lowest of its joints, below its hips, less than
/// a metre off the ground. On the smash the hero's feet are 1 477 mm up
/// (hips below_mm 1300 × 1.1 = 1 430 over the dog's, whose head reaches
/// 765 × 1.1 = 842 under them and whose head is head_mm 150 × 1.1 = 165
/// over the ground: 2 437, less the hero's hips 960), within 10 mm; it
/// takes the suplex's 55 damage (suplex_damage) as a hit named
/// air_suplex, lies down, and the ground shakes.
#[test]
fn the_air_suplex_lands_the_body_head_first() {
    let (w, id, _, _, ev, before) = air_suplex();
    let e = before.enemy(id).unwrap();
    let dm = &before.models[&e.model];
    let sc = e.scale(&before.rules);
    let bp = dm.pivot().scale(sc);
    use tool_core::geom::Affine;
    let r = Affine::translate(e.pos)
        .then(&Affine::rot_y(e.yaw))
        .then(&Affine::translate(bp))
        .then(&Affine::rot_x(e.tilt))
        .then(&Affine::translate(bp.neg()));
    let pose = e.pose_now(&before.clips, dm, before.rules.flinch_fade);
    let ys: Vec<(i32, &str)> = (0..dm.joints.len())
        .map(|j| (dm.joint_at(&r, &pose, sc, j).y, dm.joints[j].name.as_str()))
        .collect();
    let low = ys.iter().min().unwrap();
    assert!(["head", "jaw"].contains(&low.1), "lowest is {}", low.1);
    let hips = ys.iter().find(|j| j.1 == "hips").unwrap().0;
    assert!(
        low.0 < hips && low.0 >= 0 && mm_of(low.0) < 1000,
        "head {} mm",
        mm_of(low.0)
    );
    // the smash
    let smash = ev.iter().position(|e| e.kind == "smash").expect("a smash");
    let hit = ev[smash..]
        .iter()
        .find(|e| e.kind == "hit")
        .expect("the smash is a hit");
    assert_eq!((hit.name.as_str(), hit.a, hit.b), ("air_suplex", id as i32, 55));
    assert_eq!(e.health - w.enemy(id).unwrap().health, 55);
    assert!(
        (mm_of(w.hero.pos.y) - 1477).abs() <= 10,
        "hero {} mm up",
        mm_of(w.hero.pos.y)
    );
    assert_eq!(w.enemy(id).unwrap().state, State::Down);
    assert!(mm_of(w.knock.len()) >= 60, "shake {} mm", mm_of(w.knock.len()));
}

/// T56: after the smash both bodies are on the ground: the hero hops off,
/// lands on their feet (upright, tilt 0) and has control back (a light
/// press starts the light attack); the body lies at height 0 and comes
/// level (tilt 0).
#[test]
fn after_the_air_suplex_both_bodies_are_on_the_ground() {
    let (mut w, id, _, _, _, _) = air_suplex();
    assert!(!w.hero.grounded, "the hero hops off the body");
    assert_eq!(w.hero.held, None, "and lets go of it");
    // from 1 477 mm up: the 8 ticks of the smash's hit-stop, a hop of
    // 600 mm (0.245 s, 15 ticks, at 20 m/s²) and a fall of 2 077 mm
    // (0.456 s, 28 ticks): down in about 51 ticks; 60 allows for it
    let mut landed = false;
    for _ in 0..60 {
        let ev = w.tick(Input::bits(0));
        assert!(w.hero.pos.y >= 0);
        landed |= ev.iter().any(|e| e.kind == "land" && e.name == "hero");
        if w.hero.grounded {
            break;
        }
    }
    assert!(landed && w.hero.grounded && w.hero.pos.y == 0);
    run(&mut w, 20, 0);
    assert_eq!(w.hero.tilt, 0);
    let e = w.enemy(id).unwrap();
    assert_eq!((e.pos.y, e.tilt), (0, 0));
    assert!(matches!(e.state, State::Down | State::Stunned));
    tap(&mut w, B_LIGHT);
    assert_eq!(w.hero.act.as_ref().map(|a| a.name.as_str()), Some("light_1"));
}

/// T54: high enough in the air, the hero is over an enemy's blow, and a big
/// body reaches higher. A dog reaches 1.4 m: its lunge misses a hero held
/// 2 m up ("over", no damage) and bites one 1 m up. A heavy brute (2.4 m at
/// 150%: 3.6 m) still strikes a hero 3 m up; a hero 4 m up is over it.
#[test]
fn high_in_the_air_the_hero_is_over_a_small_bodys_blow() {
    for (kind, mm, up, lands) in [
        ("dog", 1500, 2000, false),
        ("dog", 1500, 1000, true),
        ("heavy_brute", 2200, 3000, true),
        ("heavy_brute", 2200, 4000, false),
    ] {
        let (mut w, id) = with(kind, mm);
        w.tick(Input::bits(0));
        leap(&mut w, id);
        let hp = w.hero.health;
        let mut ev = Vec::new();
        for _ in 0..90 {
            w.hero.pos.y = tool_core::model::mm(up);
            w.hero.vel = V3::ZERO;
            ev.extend(w.tick(Input::bits(0)));
        }
        if lands {
            assert!(w.hero.health < hp, "{kind} reaches {up} mm");
            assert!(names(&ev, "over").is_empty());
        } else {
            assert_eq!(w.hero.health, hp, "{kind} cannot reach {up} mm");
            assert_eq!(
                names(&ev, "over"),
                [format!("{id}")],
                "{kind}: one miss for its one blow"
            );
        }
    }
}

/// R56.2: the hero plays the grab clip while holding a body and each
/// throw's own clip while it plays out; the locomotion clip waits for both
/// (it used to overwrite them with idle on the next tick).
#[test]
fn the_hold_and_the_throws_play_their_own_clips() {
    for (button, name) in [(B_LIGHT, "throw"), (B_HEAVY, "slam_throw"), (B_LAUNCH, "toss_up")] {
        let (mut w, _) = stunned("large_dog");
        tap(&mut w, B_GRAB);
        for t in 0..6 {
            w.tick(Input::bits(0));
            assert_eq!(w.hero.anim.clip, "grab", "{name}: held, tick {t}");
        }
        tap(&mut w, button);
        while w.hero.busy > 0 {
            assert_eq!(w.hero.anim.clip, name, "busy {}", w.hero.busy);
            w.tick(Input::bits(0));
        }
        assert_eq!(w.hero.anim.clip, "idle", "{name}: idle once the throw is done");
    }
}

// ------------------------------------------------ T68 to T70

/// A stunned `kind` grabbed and tossed up (3.5 m, its relaunch timer set),
/// the hero waiting out the throw (20 ticks), jumping and rising 10 ticks:
/// the opening of the Updraft string on a beast.
fn tossed_and_up(kind: &str) -> (World, u32) {
    let (mut w, id) = stunned(kind);
    tap(&mut w, B_GRAB);
    tap(&mut w, B_LAUNCH);
    run(&mut w, 20, 0);
    tap(&mut w, B_JUMP);
    run(&mut w, 10, 0);
    (w, id)
}

/// T68: a beast in the air can be air-suplexed. Only a throw lifts it
/// (T31), so it is in the air from the toss up: it was still marked as
/// thrown, and the air grab took no thrown body; and the toss up sends it
/// higher than a launch, so through the Updraft string it hangs 2.12 m over
/// the hero, past the air grab's 1.6 m (grab.air_reach_up_mm), though the
/// string's strikes reach 2 m × its size (115%: 2.3 m). Now the grab that
/// ends the string takes a tossed-up body and reaches as high as the
/// strikes: the Updraft, two air lights and the grab play the suplex.
#[test]
fn a_beast_tossed_up_is_air_suplexed() {
    let (mut w, id) = tossed_and_up("beast");
    let mut ev = string(&mut w, &[B_MOD | B_HEAVY, B_LIGHT, B_LIGHT]);
    let gap = w.enemy(id).unwrap().pos.y - w.hero.pos.y;
    assert!(
        gap > tool_core::model::mm(1600),
        "over the plain air grab: {} mm",
        gap * 1000 / ONE
    );
    ev.extend(tap(&mut w, B_GRAB));
    assert_eq!(names(&ev, "combo"), ["suplex"]);
    assert_eq!(
        names(&ev, "throw"),
        ["toss_up", "air_suplex"].map(String::from).to_vec()[1..]
    );
    assert_eq!(w.enemy(id).unwrap().thrown, Some(Throw::Suplex));
    assert!(w.suplex.is_some());
}

/// T68: and without the string's end the air grab stays as it was: a
/// tossed-up beast 2.12 m over the hero is out of its reach (1.6 m).
#[test]
fn a_plain_air_grab_keeps_its_reach() {
    let (mut w, id) = tossed_and_up("beast");
    string(&mut w, &[B_MOD | B_HEAVY, B_LIGHT]);
    let ev = tap(&mut w, B_GRAB);
    assert!(names(&ev, "grab").is_empty());
    assert_eq!(w.hero.held, None);
    assert_eq!(w.enemy(id).unwrap().thrown, Some(Throw::Up));
}

/// T68: each throw locks itself out on the body it threw, for its own
/// while (grab.lockout: throw 300, slam_throw 420, toss_up 540 ticks):
/// the tick after the throw, 299, 419 and 539 are left.
#[test]
fn each_throw_locks_itself_out_for_its_own_while() {
    for (button, name, left) in [
        (B_LIGHT, "throw", 299),
        (B_HEAVY, "slam_throw", 419),
        (B_LAUNCH, "toss_up", 539),
    ] {
        let (mut w, id) = stunned("dummy");
        tap(&mut w, B_GRAB);
        let ev = w.tick(Input::bits(button));
        assert_eq!(names(&ev, "throw"), [name]);
        let e = w.enemy(id).unwrap();
        assert_eq!(e.locked.get(name), Some(&left), "{name}");
        assert_eq!(e.locked.len(), 1, "{name}: only its own throw");
    }
}

/// T68: grabbed again while the light throw is locked out, light is
/// refused and the hold goes on; heavy then slams it. 300 ticks after the
/// throw the light throw works again.
#[test]
fn a_locked_throw_is_refused_and_another_works() {
    let (mut w, id) = stunned("dummy");
    tap(&mut w, B_GRAB);
    tap(&mut w, B_LIGHT);
    let regrab = |w: &mut World| {
        let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
        e.state = State::Stunned;
        e.stun = 90;
        e.thrown = None;
        e.vel = V3::ZERO;
        e.pos = ahead(tool_core::model::mm(1500));
        w.hero.pos = V3::ZERO;
        w.hero.yaw = 0;
        w.hero.busy = 0;
        tap(w, B_GRAB);
        assert_eq!(w.hero.held, Some(id));
    };
    run(&mut w, 40, 0);
    regrab(&mut w);
    let ev = tap(&mut w, B_LIGHT);
    assert_eq!(names(&ev, "refused"), ["throw"]);
    assert!(names(&ev, "throw").is_empty());
    assert_eq!(w.hero.held, Some(id), "still held");
    let ev = tap(&mut w, B_HEAVY);
    assert_eq!(names(&ev, "throw"), ["slam_throw"]);
    // 300 ticks from the first throw, its lockout has run out
    run(&mut w, 300, 0);
    regrab(&mut w);
    let ev = tap(&mut w, B_LIGHT);
    assert_eq!(names(&ev, "throw"), ["throw"]);
}

/// T69: the Dash Strike, heavy, light, launcher is the Comet: the light is
/// the Spin Slash, and the launcher sends the stunned dummy flying away as
/// a thrown body (the toss's), setting the light throw's lockout. Again on
/// the same body while that runs, it only strikes.
#[test]
fn the_comet_sends_the_body_flying_once() {
    let (mut w, id) = with("dummy", 6000);
    w.tick(Input::bits(0));
    let ev = string(&mut w, &[B_MOD | B_HEAVY, B_HEAVY, B_LIGHT, B_LAUNCH]);
    assert_eq!(names(&ev, "combo"), ["comet"]);
    let hits = names(&ev, "hit");
    assert!(
        hits.contains(&"spin_slash".to_string()) && hits.contains(&"comet".to_string()),
        "{hits:?}"
    );
    let e = w.enemy(id).unwrap();
    assert_eq!(e.thrown, Some(Throw::Toss));
    assert!(e.locked.contains_key("throw"));
    // flying away from the hero (who faces -z): 14 m/s is 233 mm a tick
    assert!(e.vel.z < -tool_core::model::mm(200), "{}", e.vel.z);
    // again at once, from beside it, stunned once more
    run(&mut w, 120, 0);
    let at = w.enemy(id).unwrap().pos;
    w.hero.pos = at.add(v3(0, 0, tool_core::model::mm(6000)));
    w.hero.yaw = 0;
    let ev = string(&mut w, &[B_MOD | B_HEAVY, B_HEAVY, B_LIGHT, B_LAUNCH]);
    assert_eq!(names(&ev, "combo"), ["comet"]);
    let e = w.enemy(id).unwrap();
    assert_eq!(e.thrown, None, "the lockout holds it: a blow only");
    assert_ne!(e.state, State::Airborne);
}

/// T70: the Whirlwind Strike, heavy, the Whirlwind Strike, light,
/// launcher is the Geyser: the light is the Riptide, and the launcher
/// lifts the stunned dummy two of the hero's jumps (2 × 3200 = 6400 mm)
/// straight up, against 3000 for the launcher; each Whirlwind Strike
/// spends its 3000 stamina (CS-3).
#[test]
fn the_geyser_lifts_two_jumps_straight_up() {
    let (mut w, id) = with("dummy", 1600);
    w.tick(Input::bits(0));
    let mut ev = string(&mut w, &[B_MOD | B_LIGHT, B_HEAVY]);
    let spent_one = 10000 - w.hero.stamina;
    ev.extend(string(&mut w, &[B_MOD | B_LIGHT]));
    assert!(
        10000 - w.hero.stamina >= spent_one + 3000 - 45 * 40,
        "the second whirl spends too"
    );
    ev.extend(string(&mut w, &[B_LIGHT, B_LAUNCH]));
    assert_eq!(names(&ev, "combo"), ["geyser"]);
    assert!(names(&ev, "hit").contains(&"riptide".to_string()));
    let from = w.enemy(id).unwrap().pos;
    let mut top = 0;
    for _ in 0..150 {
        w.tick(Input::bits(0));
        top = top.max(w.enemy(id).unwrap().pos.y);
    }
    let mm = top * 1000 / ONE;
    assert!((mm - 6400).abs() <= 150, "rose {mm} mm");
    let to = w.enemy(id).unwrap().pos;
    assert!(to.sub(from).len_xz() < tool_core::model::mm(300), "straight up");
}

/// T69, T70: a standing beast catches the Comet's and the Geyser's
/// launcher as it catches the launcher (T31): only a throw lifts it.
#[test]
fn a_beast_catches_the_comet_and_the_geyser() {
    for presses in [
        &[B_MOD | B_HEAVY, B_HEAVY, B_LIGHT, B_LAUNCH][..],
        &[B_MOD | B_LIGHT, B_HEAVY, B_MOD | B_LIGHT, B_LIGHT, B_LAUNCH][..],
    ] {
        let (mut w, id) = stunned("beast");
        let ev = string(&mut w, &presses[..presses.len() - 1]);
        {
            let e = w.enemies.iter_mut().find(|e| e.id == id).unwrap();
            e.state = State::Stunned;
            e.stun = 90;
            e.pos = ahead(tool_core::model::mm(1500));
        }
        w.hero.pos = V3::ZERO;
        w.hero.yaw = 0;
        let mut all = ev;
        all.extend(string(&mut w, &presses[presses.len() - 1..]));
        all.extend(run(&mut w, 14, 0));
        assert_eq!(names(&all, "caught"), ["beast"], "{:?}", names(&all, "hit"));
        assert_ne!(w.enemy(id).unwrap().state, State::Airborne);
    }
}

/// The Waterspout's opening: a dummy launched, the hero up after it, then
/// air heavy, air heavy, the Whirlwind Strike and the air kick.
fn waterspout_ready(w: &mut World) {
    launched_and_up(w);
    string(w, &[B_HEAVY, B_HEAVY, B_MOD | B_LIGHT, B_MOD | B_LAUNCH]);
}

/// T68: in the air, heavy, heavy, the Whirlwind Strike (the air whirl,
/// which holds the hero up), the air kick, then the dive kick is the
/// Waterspout: the struck dummy is hurled down at the nearer of two others
/// (3.6 m and 7.2 m off), the two strike, both take the impact (18) and
/// spring up two of the hero's jumps (6400 mm) over where they struck.
#[test]
fn the_waterspout_hurls_the_body_onto_the_nearest() {
    let (mut w, id) = with("dummy", 1600);
    let near = w
        .spawn(
            "dummy",
            v3(tool_core::model::mm(3600), 0, -tool_core::model::mm(1600)),
            fx::HALF,
        )
        .unwrap();
    let far = w
        .spawn(
            "dummy",
            v3(-tool_core::model::mm(7200), 0, -tool_core::model::mm(1600)),
            fx::HALF,
        )
        .unwrap();
    w.hero.lock = Some(id);
    waterspout_ready(&mut w);
    assert_eq!(w.hero.air_presses, ["heavy", "heavy", "whirl", "kick"]);
    let mut ev = string(&mut w, &[B_MOD | B_JUMP]);
    let mut top = 0;
    for _ in 0..150 {
        ev.extend(w.tick(Input::bits(0)));
        top = top.max(w.enemy(near).unwrap().pos.y);
    }
    assert_eq!(names(&ev, "combo"), ["waterspout"]);
    let sling = ev.iter().find(|e| e.kind == "sling").expect("hurled");
    assert_eq!((sling.a, sling.b), (id as i32, near as i32));
    let impacts: Vec<_> = ev
        .iter()
        .filter(|e| e.kind == "hit" && e.name == "impact")
        .map(|e| (e.a, e.b))
        .collect();
    assert_eq!(impacts, [(id as i32, 18), (near as i32, 18)]);
    let risen: Vec<i32> = ev.iter().filter(|e| e.kind == "spout").map(|e| e.a).collect();
    assert_eq!(risen, [id as i32, near as i32]);
    let mm = top * 1000 / ONE;
    assert!((mm - 6400).abs() <= 150, "the struck one rose {mm} mm");
    assert_eq!(w.enemy(far).unwrap().pos.y, 0, "the far one stays down");
}

/// T68: with no other body, the hurled dummy goes straight down, takes the
/// Waterspout's landing damage (grab.sling.damage, 20) and springs up alone.
#[test]
fn the_waterspout_alone_springs_up_one_body() {
    let (mut w, id) = with("dummy", 1600);
    w.hero.lock = Some(id);
    waterspout_ready(&mut w);
    let mut ev = string(&mut w, &[B_MOD | B_JUMP]);
    ev.extend(run(&mut w, 60, 0));
    let sling = ev.iter().find(|e| e.kind == "sling").expect("hurled");
    assert_eq!(sling.b, -1, "no body to hurl it at");
    let landed: Vec<_> = ev
        .iter()
        .filter(|e| e.kind == "hit" && e.name == "waterspout")
        .map(|e| e.b)
        .collect();
    assert_eq!(landed[1..], [20], "the dive's blow, then the landing");
    let risen: Vec<i32> = ev.iter().filter(|e| e.kind == "spout").map(|e| e.a).collect();
    assert_eq!(risen, [id as i32]);
}

/// T68: a body the Waterspout hurled is locked out of it (900 ticks): the
/// dive kick only drives it down, as the plain dive kick does.
#[test]
fn the_waterspout_does_not_hurl_a_locked_body() {
    let (mut w, id) = with("dummy", 1600);
    w.hero.lock = Some(id);
    waterspout_ready(&mut w);
    w.enemies
        .iter_mut()
        .find(|e| e.id == id)
        .unwrap()
        .locked
        .insert("waterspout".into(), 100);
    let mut ev = string(&mut w, &[B_MOD | B_JUMP]);
    ev.extend(run(&mut w, 60, 0));
    assert_eq!(names(&ev, "combo"), ["waterspout"]);
    assert!(names(&ev, "sling").is_empty());
    assert!(names(&ev, "spout").is_empty());
}
