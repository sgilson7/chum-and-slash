//! Act four, Part A (T60): waves, the kneel per wave, the drifter, the hush,
//! Arenas 22 to 30 and the swarm's mother. Expected values are worked by
//! hand from data/combat.json and data/arenas.json in the comments; no test
//! compares a value with the function that made it. The one recorded value,
//! `before_waves.json`, was printed at 6d18941, before act four's code, and
//! printed again on main at fe7c059 (R56.2's grab clip fix, merged in), so
//! it compares this build with main's, not with itself.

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
/// matches the one printed on main at fe7c059 (`record_the_fingerprints`,
/// run there with `--ignored --nocapture`; first printed at 6d18941).
/// T66: Arenas 4, 11, 13 and 18 printed again with their drifters; no
/// other fight's fingerprint moved. T68: Arena 8 printed again: its
/// scripted presses grab the stalker and throw it (tick 540), then grab it
/// again 120 ticks later, inside the light throw's lockout (300), so that
/// throw is refused and the heavy press slams it instead; no other fight's
/// fingerprint moved.
/// T73: act3_shore_2 printed again: its two young beasts are now two
/// drifters (R72.2, CS-Q51 A); no other fight's fingerprint moved.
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

// ------------------------------------------------------------- the waves

/// An arena's index by its id.
fn index_of(g: &Game, id: &str) -> usize {
    g.arenas.iter().position(|a| a.id == id).unwrap()
}

/// Arena 22 from the fights menu, fighting.
fn arena22() -> Game {
    let mut g = Game::new();
    let i = index_of(&g, "arena22");
    g.act("fight", &i.to_string()).unwrap();
    g
}

fn steps(g: &mut Game, n: u32) {
    for _ in 0..n {
        g.step(Input::bits(0));
    }
}

/// Every body still up falls, but the one at `keep` (the test's stand-in
/// for a fight: it is the waves that are under test).
fn fell_all_but(g: &mut Game, keep: Option<usize>) {
    for (k, e) in g.world.enemies.iter_mut().enumerate() {
        if Some(k) != keep && e.state != State::Dead {
            e.state = State::Dead;
        }
    }
}

fn kinds(g: &Game, from: usize) -> Vec<String> {
    g.world.enemies[from..].iter().map(|e| e.kind.clone()).collect()
}

/// Kit step 1: by hand from data/arenas.json, Arena 22's first wave is 3
/// ember dogs and 4 ash pups; its second, 2 drifters and 3 ash pups. With
/// one of the first still up, nothing comes however long; once it falls,
/// the second wave arrives `waves.gap` (60) ticks later: not after 59, after
/// 60. It comes round the hero at its arena's offsets: the first drifter
/// 2700 mm right of the hero and 6400 mm ahead, 3000 mm up (its hover).
#[test]
fn wave_two_arrives_only_after_wave_one_is_gone() {
    let mut g = arena22();
    assert_eq!(
        kinds(&g, 0),
        [
            "ember_dog",
            "ember_dog",
            "ember_dog",
            "ash_pup",
            "ash_pup",
            "ash_pup",
            "ash_pup"
        ]
    );
    assert_eq!((g.world.wave, g.world.waves_total), (1, 2));
    fell_all_but(&mut g, Some(6));
    steps(&mut g, 300);
    assert_eq!(
        g.world.enemies.len(),
        7,
        "one of the first wave is up: no second wave"
    );
    assert_eq!(g.world.wave, 1);
    fell_all_but(&mut g, None);
    // the hero has walked off to one side: the wave comes round them there
    g.world.hero.pos = at(3000, 2000);
    steps(&mut g, 59);
    assert_eq!(g.world.enemies.len(), 7);
    assert_eq!(g.screen, Screen::Fight, "not won while a wave waits");
    let hero = g.world.hero.pos;
    steps(&mut g, 1);
    assert_eq!(g.world.wave, 2);
    assert_eq!(
        kinds(&g, 7),
        ["drifter", "drifter", "ash_pup", "ash_pup", "ash_pup"]
    );
    let d = &g.world.enemies[7];
    let mm = tool_core::model::mm;
    assert_eq!(
        (d.pos.x, d.pos.y, d.pos.z),
        (hero.x + mm(2700), mm(3000), hero.z - mm(6400))
    );
}

/// Kit step 1: a retry starts from the first wave: after the second wave
/// has come, Try again puts back the first wave's 7 bodies and the second
/// waits again.
#[test]
fn a_retry_starts_from_the_first_wave() {
    let mut g = arena22();
    fell_all_but(&mut g, None);
    steps(&mut g, 60);
    assert_eq!((g.world.wave, g.world.enemies.len()), (2, 12));
    g.retry();
    assert_eq!(
        (g.world.wave, g.world.enemies.len(), g.world.waves.len()),
        (1, 7, 1)
    );
    assert_eq!(kinds(&g, 0)[0], "ember_dog");
    assert!(g.world.enemies.iter().all(|e| e.state != State::Dead));
}

/// Puts the hero at the middle facing ahead (-z), and body `k` 1.6 m in
/// front of it at 1 health, locked; then one light press and its settling.
fn strike_last(g: &mut Game, k: usize) {
    let mm = tool_core::model::mm;
    g.world.hero.pos = tool_core::geom::V3::ZERO;
    g.world.hero.yaw = 0;
    let e = &mut g.world.enemies[k];
    e.pos = tool_core::geom::v3(0, 0, -mm(1600));
    e.prev_pos = e.pos;
    e.health = 1;
    let id = e.id;
    g.world.hero.lock = Some(id);
    g.step(Input::bits(B_LIGHT));
    steps(g, 40);
}

/// Kit step 2: in a fight with waves the last body of every wave kneels,
/// not only the fight's last. Arena 22: the last ash pup of the first wave,
/// struck at 1 health, kneels (light_1 deals 10); struck again it is
/// finished (brutal 1) and the second wave comes 60 ticks after; the last
/// ash pup of the second wave kneels too.
#[test]
fn the_last_enemy_of_each_wave_kneels() {
    let mut g = arena22();
    fell_all_but(&mut g, Some(6));
    strike_last(&mut g, 6);
    let e = &g.world.enemies[6];
    assert!(e.mercy && e.state == State::Down, "the first wave's last kneels");
    strike_last(&mut g, 6);
    assert_eq!(g.world.enemies[6].state, State::Dead);
    assert_eq!(g.log.brutal, 1, "a finish counts brutal");
    steps(&mut g, 60);
    assert_eq!(g.world.wave, 2);
    fell_all_but(&mut g, Some(11));
    strike_last(&mut g, 11);
    let e = &g.world.enemies[11];
    assert_eq!(e.kind, "ash_pup");
    assert!(e.mercy && e.state == State::Down, "the second wave's last kneels");
}

/// Kit step 2: walking away from a wave's kneeling last body spares it
/// (more than 6 m away for 120 ticks), which counts merciful and calls the
/// next wave: spared on the 120th tick away, the wave 59 ticks after
/// (`waves.gap` 60, counted from the tick it fell), so 179 ticks in all.
#[test]
fn sparing_a_waves_last_enemy_calls_the_next_wave() {
    let mut g = arena22();
    fell_all_but(&mut g, Some(6));
    strike_last(&mut g, 6);
    assert!(g.world.enemies[6].mercy);
    g.world.hero.pos = tool_core::geom::v3(0, 0, tool_core::model::mm(9000));
    steps(&mut g, 178);
    assert!(g.world.enemies[6].spared);
    assert_eq!(g.world.enemies.len(), 7, "not yet");
    steps(&mut g, 1);
    assert_eq!((g.world.wave, g.world.enemies.len()), (2, 12));
    assert_eq!(g.log.merciful, 1);
    assert_eq!(g.log.brutal, 0);
}

// ------------------------------------------------------------ the bodies

fn mm(n: i32) -> i32 {
    tool_core::model::mm(n)
}

fn at(x: i32, z: i32) -> tool_core::geom::V3 {
    tool_core::geom::v3(mm(x), 0, mm(z))
}

/// A world with the hero at the middle, facing ahead (-z), no lock.
fn bare() -> World {
    let mut w = World::new();
    w.hero.lock_on = false;
    w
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

fn has(ev: &[Event], kind: &str) -> bool {
    ev.iter().any(|e| e.kind == kind)
}

/// Kit step 3: a drifter hangs at its hover, 3000 mm up (combat.json
/// `flies.hover_mm`), out of a ground string's reach: a light from the
/// ground 1.6 m from it lands nothing (a blow reaches 2 m up or down at
/// scale 100), and its health stays 140. The lock-on still takes it.
#[test]
fn a_drifter_hovers_out_of_ground_reach() {
    let mut w = World::new();
    let id = w.spawn("drifter", at(0, -1600), tool_core::fx::HALF).unwrap();
    w.enemies[0].hitstop = 1000;
    run(&mut w, 2);
    assert_eq!(w.hero.lock, Some(id), "the lock-on takes a flier");
    assert_eq!(w.enemies[0].pos.y, mm(3000));
    let mut ev = tap(&mut w, B_LIGHT);
    ev.extend(run(&mut w, 30));
    assert!(
        !ev.iter().any(|e| e.kind == "hit"),
        "no hit lands from the ground"
    );
    assert_eq!(w.enemies[0].health, 140);
    assert_eq!(w.enemies[0].state, State::Idle);
}

/// Kit step 3: any hit in the air drops a drifter, stunned. The hero jumps
/// and, over 1.5 m up, presses light: the air light (damage 9, no air bonus:
/// the drifter was not airborne, it was flying) takes it to 131, and it
/// falls 3 m and lies stunned on the ground, its stun 150 ticks
/// (`flies.grounded_ticks`) from the landing.
#[test]
fn an_air_hit_drops_a_drifter_stunned() {
    let mut w = bare();
    w.spawn("drifter", at(0, -1200), tool_core::fx::HALF).unwrap();
    w.enemies[0].hitstop = 1000;
    tap(&mut w, B_JUMP);
    for _ in 0..60 {
        if w.hero.pos.y > mm(1500) {
            break;
        }
        w.tick(Input::bits(0));
    }
    let mut ev = tap(&mut w, B_LIGHT);
    let mut landed = None;
    for t in 0..120 {
        ev.extend(w.tick(Input::bits(0)));
        if landed.is_none() && w.enemies[0].state == State::Stunned {
            landed = Some(t);
            assert_eq!(w.enemies[0].stun, 150);
        }
    }
    assert!(has(&ev, "dropped"), "the drop is told");
    assert!(landed.is_some(), "it lands stunned");
    let e = &w.enemies[0];
    assert_eq!(e.pos.y, 0);
    assert_eq!(e.health, 131);
    assert_eq!(e.state, State::Stunned, "still stunned 120 ticks on");
}

/// A hush that stays where it is put (a long hit-stop holds its tree), its
/// field over the hero.
fn with_hush(w: &mut World, x: i32, z: i32) -> usize {
    w.spawn("hush", at(x, z), 0).unwrap();
    let k = w.enemies.len() - 1;
    w.enemies[k].hitstop = 100_000;
    k
}

/// Kit step 4: in a hush's field (5 m) the sprint and the Dash Strike go
/// at half speed (`slow_pct` 50): sprinting 60 ticks covers 3500 mm, not
/// 7000 (7 m/s for a second); the Dash Strike's 8 m carry is 4 m. A brute in
/// the field takes half stagger (`stagger_pct` 50) toward its guard: a
/// light (stagger 1) adds nothing, a heavy (2) adds 1; outside a field the
/// light adds 1.
#[test]
fn the_hush_field_slows_the_dash_and_halves_stagger() {
    let close = |a: i32, b: i32| (a - b).abs() <= mm(2);
    // the sprint, outside and inside the field
    let mut w = bare();
    for _ in 0..60 {
        w.tick(Input::bits(B_SPRINT | B_FWD));
    }
    assert!(close(-w.hero.pos.z, mm(7000)), "{}", w.hero.pos.z);
    let mut w = bare();
    with_hush(&mut w, 2000, -2000);
    for _ in 0..60 {
        w.tick(Input::bits(B_SPRINT | B_FWD));
    }
    assert!(close(-w.hero.pos.z, mm(3500)), "{}", w.hero.pos.z);
    // the Dash Strike
    let mut w = bare();
    with_hush(&mut w, 2000, -2000);
    w.tick(Input::bits(B_MOD | B_HEAVY));
    run(&mut w, 60);
    assert!(close(-w.hero.pos.z, mm(4000)), "{}", w.hero.pos.z);
    // the stagger, on a brute
    let strain_after = |hush: bool, bits: u32| {
        let mut w = bare();
        w.spawn("brute", at(0, -1600), tool_core::fx::HALF).unwrap();
        if hush {
            with_hush(&mut w, 0, 3000);
        }
        tap(&mut w, bits);
        run(&mut w, 30);
        w.enemies[0].strain
    };
    assert_eq!(strain_after(false, B_LIGHT), 1);
    assert_eq!(strain_after(true, B_LIGHT), 0);
    assert_eq!(strain_after(true, B_HEAVY), 1);
}

/// Kit step 4: a thrown body breaks the field. A stunned dog grabbed (a
/// tap of the modifier) and slammed (heavy) lands 1 m ahead, 4 m from the
/// hush: the field breaks for 360 ticks (`broken_ticks`), the sprint is
/// whole again, and while it is broken the hush cannot flee: whenever its
/// tree says flee, it stays where it is.
#[test]
fn a_thrown_body_breaks_the_hush_field() {
    let mut w = bare();
    w.spawn("dog", at(0, -1200), tool_core::fx::HALF).unwrap();
    w.enemies[0].state = State::Stunned;
    w.enemies[0].stun = 200;
    let h = with_hush(&mut w, 0, 3000);
    let mut ev = tap(&mut w, B_MOD);
    assert!(w.hero.held.is_some(), "the dog is held");
    ev.extend(tap(&mut w, B_HEAVY));
    ev.extend(run(&mut w, 40));
    assert!(has(&ev, "field_broken"));
    let left = w.enemies[h].field_broken;
    assert!(left > 300 && left < 360, "{left}");
    assert!(w.hush_field_at(w.hero.pos, None).is_none());
    // it cannot flee while its field is down
    w.enemies[h].hitstop = 0;
    w.hero.pos = w.enemies[h].pos.add(tool_core::geom::v3(0, 0, -mm(2000)));
    let mut fled_still = 0;
    for _ in 0..200 {
        let before = w.enemies[h].pos;
        w.tick(Input::bits(0));
        let e = &w.enemies[h];
        if e.brain.node == "flee" && e.state == State::Idle {
            assert_eq!((e.pos.x, e.pos.z), (before.x, before.z), "it flees nowhere");
            fled_still += 1;
        }
    }
    assert!(fled_still > 0, "its tree did ask to flee");
}

/// Kit step 4: the hush never strikes: beside the hero for 1200 ticks it
/// bites nothing, takes no attack token, and the hero keeps 100 health.
#[test]
fn the_hush_never_strikes() {
    let mut w = bare();
    w.spawn("hush", at(0, -1000), tool_core::fx::HALF).unwrap();
    for _ in 0..1200 {
        let ev = w.tick(Input::bits(0));
        assert!(!has(&ev, "bitten"));
        assert!(w.pack.holders.is_empty());
        // keep it by the hero, wherever it ran
        w.hero.pos = w.enemies[0].pos.add(tool_core::geom::v3(0, 0, mm(1000)));
    }
    assert_eq!(w.hero.health, 100);
}

// ------------------------------------------------------- the swarm's mother

/// Arena 30's waves by hand from the kit's waves.json: the mother surfaced
/// (phase 1), 3 drifters, the mother digging (phase 2), 2 hushes and 4 ash
/// pups, the mother reared (phase 3). Each phase ends when she is beaten:
/// she goes under (no kneel, no spare, no finish: neither measure counts),
/// and the wave after her comes. Beaten at the last, she kneels for the
/// Light Keeper's finisher, and the fight is won when it has played.
#[test]
fn the_mother_moves_through_three_phases_in_order() {
    let mut g = Game::new();
    let i = index_of(&g, "arena30");
    g.act("fight", &i.to_string()).unwrap();
    let mut seen = vec![kinds(&g, 0)];
    let mut from = g.world.enemies.len();
    for wave in 1..5 {
        let k = from - 1;
        if g.world.enemies[k].kind.starts_with("swarm_mother") {
            let e = &mut g.world.enemies[k];
            e.under = 0;
            e.hold = 1000;
            e.state = State::Idle;
            strike_last(&mut g, k);
            let e = &g.world.enemies[k];
            assert_eq!(
                (e.state, e.reaction, e.mercy, e.spent),
                (State::Dead, "retreats", false, false)
            );
        } else {
            fell_all_but(&mut g, None);
        }
        steps(&mut g, 60);
        assert_eq!(g.world.wave, wave + 1);
        seen.push(kinds(&g, from));
        from = g.world.enemies.len();
    }
    assert_eq!(
        seen,
        [
            vec!["swarm_mother"],
            vec!["drifter", "drifter", "drifter"],
            vec!["swarm_mother_dig"],
            vec!["hush", "hush", "ash_pup", "ash_pup", "ash_pup", "ash_pup"],
            vec!["swarm_mother_rear"],
        ]
    );
    assert_eq!((g.log.brutal, g.log.merciful), (0, 0), "going under is neither");
    // the last phase: she kneels spent for the finisher
    let k = from - 1;
    strike_last(&mut g, k);
    let e = &g.world.enemies[k];
    assert!(
        e.spent && !e.mercy,
        "spent for the finisher, not kneeling to be spared"
    );
    for t in 0..2000 {
        let bits = if g.world.finish_ready().is_none() {
            B_FWD
        } else if t % 2 == 0 {
            B_GRAB
        } else {
            0
        };
        g.step(Input::bits(bits));
        if g.screen != Screen::Fight {
            break;
        }
    }
    assert_eq!(g.screen, Screen::Won);
}

/// Kit step 6: a wave comes between the mother's phases, and the next
/// phase waits for it: with one drifter of the wave after phase 1 still
/// up, no mother comes back however long; and the same after phase 2.
#[test]
fn a_wave_comes_between_the_mothers_phases() {
    let mut g = Game::new();
    let i = index_of(&g, "arena30");
    g.act("fight", &i.to_string()).unwrap();
    for (phase_at, wave_len) in [(0usize, 3usize), (4, 6)] {
        let e = &mut g.world.enemies[phase_at];
        e.under = 0;
        e.hold = 1000;
        e.state = State::Idle;
        strike_last(&mut g, phase_at);
        steps(&mut g, 60);
        let first = phase_at + 1;
        assert_eq!(g.world.enemies.len(), first + wave_len);
        assert!(!g.world.enemies[first..]
            .iter()
            .any(|e| e.kind.starts_with("swarm_mother")));
        fell_all_but(&mut g, Some(first + wave_len - 1));
        steps(&mut g, 400);
        assert_eq!(
            g.world.enemies.len(),
            first + wave_len,
            "the next phase waits for the wave"
        );
        fell_all_but(&mut g, None);
        steps(&mut g, 60);
        assert!(g.world.enemies.last().unwrap().kind.starts_with("swarm_mother"));
    }
}

/// Kit step 6, phase 3: reared up, the mother's guard (5) takes strain
/// only from air moves: a light and a heavy from the ground add nothing,
/// an air light (stagger 1) adds 1; at 4 strain an air light breaks the
/// guard and stuns her.
#[test]
fn the_reared_mother_breaks_only_to_air_hits() {
    let mut w = bare();
    w.spawn("swarm_mother_rear", at(0, -2400), tool_core::fx::HALF)
        .unwrap();
    w.enemies[0].hitstop = 1000;
    for bits in [B_LIGHT, B_HEAVY] {
        tap(&mut w, bits);
        // held still: a blow sets her hit-stop short, and she would strike
        w.enemies[0].hitstop = 1000;
        run(&mut w, 40);
    }
    assert!(w.enemies[0].health < 450, "the ground blows landed");
    assert_eq!(w.enemies[0].strain, 0);
    let air_hit = |w: &mut World| {
        // squared up again: the hero at the middle, she 2.4 m ahead
        w.hero.pos = at(0, 0);
        w.hero.yaw = 0;
        w.enemies[0].pos = at(0, -2400);
        tap(w, B_JUMP);
        for _ in 0..60 {
            if w.hero.pos.y > mm(1500) {
                break;
            }
            w.tick(Input::bits(0));
        }
        let mut ev = tap(w, B_LIGHT);
        w.enemies[0].hitstop = 1000;
        ev.extend(run(w, 10));
        ev
    };
    air_hit(&mut w);
    assert_eq!(w.enemies[0].strain, 1);
    // down again, and the string's recovery over
    while !w.hero.grounded || w.hero.combo.recovery > 0 || w.hero.act.is_some() {
        w.tick(Input::bits(0));
    }
    run(&mut w, 10);
    w.enemies[0].strain = 4;
    w.enemies[0].hitstop = 1000;
    let ev = air_hit(&mut w);
    assert!(has(&ev, "guard_break"));
    assert_eq!(w.enemies[0].state, State::Stunned);
}

/// CS-Q48 A: the mother, beaten in her last phase, kneels spent and cannot
/// be spared: walking away 400 ticks leaves her kneeling, not spared.
#[test]
fn the_mother_kneels_and_cannot_be_spared() {
    let mut w = bare();
    w.spare_on = true;
    let id = w
        .spawn("swarm_mother_rear", at(0, -2400), tool_core::fx::HALF)
        .unwrap();
    w.enemies[0].health = 1;
    tap(&mut w, B_LIGHT);
    run(&mut w, 30);
    let e = w.enemy(id).unwrap();
    assert!(e.spent && !e.mercy && e.state == State::Down);
    w.hero.pos = at(0, 9000);
    run(&mut w, 400);
    let e = w.enemy(id).unwrap();
    assert!(e.spent && !e.spared && e.state == State::Down);
}

// ------------------------------------------------------- the fights menu

/// Kit step 7: the fights menu lists Arenas 22 to 30 once reached, in turn
/// from Arena 21 as World 1's and 2's fights open: none before Arena 21 is
/// won; then Arena 22 (numbered 22, not its place in the list) under World
/// 9, act four's first chapter; then Arena 23 once 22 is won.
#[test]
fn the_fights_menu_lists_act_four_once_reached() {
    let mut g = Game::new();
    let a21 = index_of(&g, "arena21");
    let a22 = index_of(&g, "arena22");
    let a23 = index_of(&g, "arena23");
    assert!(!g.revealed(a22));
    g.best[a21] = Some('B');
    assert!(g.revealed(a22) && !g.revealed(a23));
    g.act("start", "").unwrap();
    g.act("world", "9").unwrap();
    let s = g.ui()["story"].clone();
    let worlds: Vec<&str> = s["worlds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["value"].as_str().unwrap())
        .collect();
    assert!(worlds.contains(&"9"), "{worlds:?}");
    let nodes = s["map"]["nodes"].as_array().unwrap();
    assert_eq!(nodes.len(), 1, "only Arena 22 is on act four's map");
    assert_eq!(nodes[0]["number"], "22");
    assert_eq!(s["chapters"][0]["label"], "Act four: Back to the outer wall");
    assert_eq!(s["chapters"][0]["entries"][0]["number"], "22");
    g.best[a22] = Some('C');
    assert!(g.revealed(a23));
}

/// T60: the fight shows which wave of how many (Arena 22: "Wave 1 of 2",
/// then "Wave 2 of 2"); a fight without waves shows none. Clearing a wave
/// from the pause card is for playtests only (`?playtest`).
#[test]
fn the_hud_counts_the_waves() {
    let mut g = arena22();
    assert_eq!(g.ui()["hud"]["wave"], "Wave 1 of 2");
    assert!(g.act("clear_wave", "").is_err(), "not outside a playtest");
    g.act("playtest", "1").unwrap();
    g.act("clear_wave", "").unwrap();
    steps(&mut g, 60);
    assert_eq!(g.ui()["hud"]["wave"], "Wave 2 of 2");
    let mut h = Game::new();
    h.act("fight", "3").unwrap();
    assert!(h.ui()["hud"]["wave"].is_null());
}
