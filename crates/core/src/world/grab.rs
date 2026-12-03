//! T19: grabs and throws. LT / L2, or Q tapped on its own (released within
//! `tap_ticks` with no attack pressed while it was down), takes hold of a
//! stunned or downed enemy in reach. While it is held the hero stands and
//! turns with the stick; then light throws it the way the stick points,
//! heavy slams it into the ground at the hero's feet, and the launcher
//! tosses it straight up. A thrown body takes damage when it lands, and a
//! body it flies into takes damage and guard strain, as does the thrown one.
//! After Melee's grab and throws and Street Fighter's command throws; no
//! code from either.

use super::*;

#[derive(Debug, Clone, Deserialize)]
pub struct GrabSpec {
    pub tap_ticks: u32,
    pub reach_mm: i32,
    pub hold_mm: i32,
    pub hold_up_mm: i32,
    /// the most ticks a hold lasts before the body breaks free
    pub hold_ticks: u32,
    /// T21: a hold in the air, where the hero hangs, is shorter; and an
    /// air grab reaches this far up or down
    pub air_hold_ticks: u32,
    pub air_reach_up_mm: i32,
    /// ticks the hero is busy after a throw, before the next move
    pub throw_ticks: u32,
    pub toss_mm_s: i32,
    pub toss_rise_mm: i32,
    pub slam_drop_mm_s: i32,
    pub up_rise_mm: i32,
    /// damage on landing, by throw
    pub toss_damage: i32,
    /// T44: the air suplex's damage; T56: its flight (suplex.rs)
    pub suplex_damage: i32,
    pub suplex: SuplexSpec,
    pub slam_damage: i32,
    pub up_damage: i32,
    /// a thrown body flying into another: damage to both, strain to the
    /// one struck, and their hit-stop and push
    pub impact_damage: i32,
    pub impact_strain: i32,
    pub impact_hitstop: u32,
    pub impact_push_mm: i32,
    /// how close in height two bodies must be to strike
    pub impact_height_mm: i32,
    pub impact_shake_mm: i32,
    pub impact_flinch_deg: i32,
    /// T68: after a throw, ticks before the same throw may be used on the
    /// same body again, by the throw's name (each its own length)
    pub lockout: BTreeMap<String, u32>,
    /// T68: the Waterspout's hurl (sling.rs)
    pub sling: SlingSpec,
}

/// The three throws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Throw {
    Toss,
    Slam,
    Up,
    /// T44: the air suplex, the Updraft string's end
    Suplex,
    /// T68: the Waterspout's hurl, down at another body (sling.rs)
    Sling,
}

impl Throw {
    pub fn name(self) -> &'static str {
        match self {
            Throw::Toss => "throw",
            Throw::Slam => "slam_throw",
            Throw::Up => "toss_up",
            Throw::Suplex => "air_suplex",
            Throw::Sling => "waterspout",
        }
    }
}

impl World {
    /// The way the stick or keys point, turned by the camera (Q16, at most
    /// one long).
    pub(super) fn way(&self, input: Input) -> V3 {
        let (mut mx, mut mz) = (input.stick_x, input.stick_z);
        if mx == 0 && mz == 0 {
            mx = (if input.bits & B_RIGHT != 0 { ONE } else { 0 })
                - (if input.bits & B_LEFT != 0 { ONE } else { 0 });
            mz = (if input.bits & B_FWD != 0 { ONE } else { 0 })
                - (if input.bits & B_BACK != 0 { ONE } else { 0 });
        }
        let fwd = facing(self.cam_yaw, 0);
        let right = v3(-fwd.z, 0, fwd.x);
        let want = fwd.scale(mz).add(right.scale(mx));
        if want.len() > ONE {
            want.norm()
        } else {
            want
        }
    }

    /// Before the hero's moves: a grab, a throw, or the hold running out.
    pub(super) fn grab_step(&mut self, input: Input, pressed: u32, released: u32) {
        let gs = self.rules.grab.clone();
        // a tap of the modifier on its own is a grab; with an attack it was
        // an ability
        let mut tapped = false;
        if input.bits & B_MOD != 0 {
            self.hero.mod_for = self.hero.mod_for.saturating_add(1);
            if pressed & (B_LIGHT | B_HEAVY | B_LAUNCH | B_JUMP) != 0 {
                self.hero.mod_used = true;
            }
        } else if released & B_MOD != 0 {
            tapped = self.hero.mod_for <= gs.tap_ticks && !self.hero.mod_used;
            self.hero.mod_for = 0;
            self.hero.mod_used = false;
        }
        // T56: the air suplex's flight holds the body to its end
        if self.suplex.is_some() {
            return;
        }
        if self.hero.hitstop > 0 || self.hero.stagger > 0 {
            return;
        }
        if self.hero.busy > 0 {
            self.hero.busy -= 1;
            if self.hero.busy == 0 {
                self.hero.anim.play(&self.clips, &self.models["hero"], "idle", 12);
            }
            return;
        }
        if let Some(id) = self.hero.held {
            self.hero.held_for += 1;
            let throw = if pressed & B_LIGHT != 0 {
                Some(Throw::Toss)
            } else if pressed & B_HEAVY != 0 {
                Some(Throw::Slam)
            } else if pressed & B_LAUNCH != 0 && self.enemy(id).is_some_and(|e| e.lift_wait == 0) {
                // T21: no toss up while the body's relaunch timer runs
                Some(Throw::Up)
            } else {
                None
            };
            // T68: a throw still locked out on this body is refused; the
            // hold goes on, and another throw may still be used
            let throw = match throw {
                Some(t) if self.enemy(id).is_some_and(|e| e.locked.contains_key(t.name())) => {
                    self.events.push(ev("refused", t.name()));
                    None
                }
                t => t,
            };
            let limit = if self.hero.grounded {
                gs.hold_ticks
            } else {
                gs.air_hold_ticks
            };
            if let Some(t) = throw {
                self.throw(id, t, input);
            } else if self.hero.held_for >= limit {
                self.let_go("free");
            }
            return;
        }
        if !(tapped || pressed & B_GRAB != 0) {
            return;
        }
        // T21: in the air a grab may also cut an air move short once the
        // move may be cancelled
        // T28: on the ground too, from the move's cancel tick, as any move
        // may follow another
        let act_ok = match &self.hero.act {
            None => true,
            Some(a) if a.capped => false,
            Some(a) => {
                (self.hero.grounded || self.rules.moves[&a.name].air)
                    && !self.rules.moves[&a.name].slams
                    && self.clips[&a.name]
                        .events
                        .cancel
                        .is_some_and(|k| self.hero.anim.tick >= k)
            }
        };
        let free = act_ok && self.hero.combo.recovery == 0;
        if !free {
            return;
        }
        // T36: a grab beside a spent body starts its finisher
        if let Some(id) = self.finish_ready() {
            self.start_finish(id);
        } else if let Some(id) = self.grabbable() {
            self.take_hold(id);
        }
    }

    /// The body a grab takes: the locked target if it may be grabbed, else
    /// the nearest stunned or downed body in reach.
    fn grabbable(&self) -> Option<u32> {
        let reach = model::mm(self.rules.grab.reach_mm);
        let up = model::mm(self.rules.grab.air_reach_up_mm);
        let p = self.hero.pos;
        let air = !self.hero.grounded;
        // T68: the grab that ends the Updraft string reaches as high as the
        // string's air strikes did (2 m, grown with the body's size), so a
        // body tossed up higher than a launch, as a beast must be, is taken
        let string_end = air && self.air_string_ready("grab");
        // T21: from the air the hero takes a stunned body or one in the air
        // (not one already thrown), near its own height
        let ok = |e: &Enemy| {
            // T68: a body tossed up may be taken too, so a beast (which only
            // a throw lifts) can end the Updraft string
            let flying = matches!(e.thrown, None | Some(Throw::Up));
            let kind_ok = e.stunned_like() || (air && e.state == State::Airborne && flying);
            let strikes = if string_end {
                up.max(fx::mul(fx::int(2), e.scale(&self.rules)))
            } else {
                up
            };
            let high_ok = !air || (e.pos.y - p.y).abs() <= strikes;
            kind_ok && high_ok && !e.spent && e.pos.sub(p).len_xz() - e.radius(&self.rules) <= reach
        };
        if let Some(t) = self.hero.lock.and_then(|id| self.enemy(id)).filter(|e| ok(e)) {
            return Some(t.id);
        }
        self.enemies
            .iter()
            .filter(|e| ok(e))
            .map(|e| (e.pos.sub(p).len_xz(), e.id))
            .min()
            .map(|(_, id)| id)
    }

    fn take_hold(&mut self, id: u32) {
        if !self.hero.combo.presses.is_empty() {
            self.end_string();
        }
        self.hero.combo.buffer = None;
        self.hero.combo.opened.clear();
        self.hero.act = None;
        self.hero.held = Some(id);
        self.hero.held_for = 0;
        self.hero.vel = V3::ZERO;
        let at = self.enemies.iter().find(|e| e.id == id).map(|e| e.pos);
        if let Some(at) = at {
            self.hero.yaw = yaw_of(at.sub(self.hero.pos));
        }
        self.hero.anim.play(&self.clips, &self.models["hero"], "grab", 6);
        let clips = &self.clips;
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) {
            let dm = &self.models[&e.model];
            e.state = State::Stunned;
            e.in_string = false;
            e.knock_ticks = 0;
            e.slammed = false;
            // T68: a body taken from its toss up is no longer flying from it
            e.thrown = None;
            e.vel = V3::ZERO;
            e.float = 0;
            e.anim.play(clips, dm, &e.clip("stunned"), 6);
            let kind = e.kind.clone();
            self.events.push(ev("grab", &kind));
        }
        self.sound("hit_light", 0, id);
        self.rumble("light_hit");
        self.pin_held();
        // T44: a grab that ends the Updraft string is the air suplex; T56:
        // the hero keeps hold and the flight carries both (suplex.rs)
        if !self.hero.grounded && self.air_finisher("grab").is_some() {
            self.start_suplex(id);
        }
    }

    /// Lets the held body go, standing stunned for the stun's tail.
    pub(super) fn let_go(&mut self, why: &str) {
        let Some(id) = self.hero.held.take() else {
            return;
        };
        let tail = self.rules.stun.tail;
        let air = !self.hero.grounded;
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) {
            if air && e.state != State::Dead {
                // T21: a body let go in the air falls
                e.state = State::Airborne;
                e.vel = V3::ZERO;
                e.float = 0;
            } else if e.state == State::Stunned {
                // the injured dog's stun never runs down (R2.5)
                if e.stun < u32::MAX / 4 {
                    e.stun = tail;
                }
            }
        }
        self.events.push(ev("let_go", why));
        self.hero.anim.play(&self.clips, &self.models["hero"], "idle", 12);
    }

    fn throw(&mut self, id: u32, t: Throw, input: Input) {
        let gs = self.rules.grab.clone();
        let g = self.gravity();
        let way = self.way(input);
        if t == Throw::Toss && way.len() > ONE / 5 {
            self.hero.yaw = yaw_of(way);
        }
        let dir = facing(self.hero.yaw, 0);
        self.hero.held = None;
        self.hero.busy = gs.throw_ticks;
        self.hero
            .anim
            .play(&self.clips, &self.models["hero"], t.name(), 4);
        let clips = &self.clips;
        let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) else {
            return;
        };
        let dm = &self.models[&e.model];
        e.state = State::Airborne;
        e.float = 0;
        e.thrown = Some(t);
        e.thrown_hit.clear();
        e.knock_ticks = 0;
        e.vel = match t {
            Throw::Toss => {
                dir.scale(per_tick(gs.toss_mm_s))
                    .add(v3(0, rise_speed(g, model::mm(gs.toss_rise_mm)), 0))
            }
            Throw::Slam => v3(0, -per_tick(gs.slam_drop_mm_s), 0),
            Throw::Up => v3(0, rise_speed(g, model::mm(gs.up_rise_mm)), 0),
            // T56: never thrown: the flight carries it (suplex.rs); T68: nor
            // hurled from the hold (sling.rs aims it)
            Throw::Suplex | Throw::Sling => V3::ZERO,
        };
        e.slammed = t == Throw::Slam;
        if t == Throw::Up {
            e.lift_wait = self.rules.stun.relaunch;
        }
        // T68: this throw is locked out on this body for its own while
        if let Some(&n) = gs.lockout.get(t.name()) {
            e.locked.insert(t.name().to_string(), n);
        }
        e.anim.play(clips, dm, &e.clip("tumble"), 6);
        self.events.push(ev("throw", t.name()));
        self.sound("swing", 0, id);
    }

    /// After the bodies move: the held body stays in the hero's hands, and
    /// a hold whose body was taken away ends.
    pub(super) fn pin_held(&mut self) {
        let Some(id) = self.hero.held else {
            return;
        };
        if self.suplex.is_some() {
            self.suplex_place();
            return;
        }
        let gs = &self.rules.grab;
        let at = self
            .hero
            .pos
            .add(facing(self.hero.yaw, 0).scale(model::mm(gs.hold_mm)))
            .add(v3(0, model::mm(gs.hold_up_mm), 0));
        let face = fx::wrap(self.hero.yaw + fx::HALF);
        let gone = match self.enemies.iter_mut().find(|e| e.id == id) {
            Some(e) if e.state != State::Dead => {
                e.pos = at;
                e.yaw = face;
                e.state = State::Stunned;
                e.stun = e.stun.max(2);
                e.knock_ticks = 0;
                false
            }
            _ => true,
        };
        if gone {
            self.hero.held = None;
            self.hero.anim.play(&self.clips, &self.models["hero"], "idle", 12);
        }
    }

    /// A thrown body has landed: it takes its throw's damage.
    pub(super) fn thrown_lands(&mut self, i: usize, t: Throw) {
        let gs = self.rules.grab.clone();
        let (dmg, sound, rumble) = match t {
            Throw::Toss => (gs.toss_damage, "hit_heavy", "heavy_hit"),
            Throw::Slam => (gs.slam_damage, "hit_launch", "launcher_hit"),
            Throw::Up => (gs.up_damage, "hit_heavy", "heavy_hit"),
            Throw::Suplex => (gs.suplex_damage, "hit_launch", "launcher_hit"),
            Throw::Sling => (gs.sling.damage, "hit_launch", "launcher_hit"),
        };
        self.throw_hurt(i, dmg, t.name(), sound, rumble, V3::ZERO);
        // T68: a hurled body that struck no other springs up alone
        if t == Throw::Sling {
            self.spout(i, None);
        }
        // T60: a thrown body landing in a hush's field breaks it
        let at = self.enemies[i].pos;
        self.break_fields_at(at);
    }

    /// A thrown body in the air strikes each other body it reaches once:
    /// both take the impact's damage; the struck one takes strain toward
    /// its guard (a dog's poise, if it has no guard) and is pushed on, and
    /// the thrown one stops and drops.
    pub(super) fn throw_impacts(&mut self) {
        let gs = self.rules.grab.clone();
        let high = model::mm(gs.impact_height_mm);
        let mut strikes = Vec::new();
        for (i, a) in self.enemies.iter().enumerate() {
            if a.thrown.is_none() || a.state != State::Airborne {
                continue;
            }
            for (j, b) in self.enemies.iter().enumerate() {
                if i == j
                    || b.state == State::Dead
                    || b.spent
                    || a.thrown_hit.contains(&b.id)
                    || Some(b.id) == self.hero.held
                {
                    continue;
                }
                let to = b.pos.sub(a.pos);
                let near = a.radius(&self.rules) + b.radius(&self.rules);
                if to.len_xz() <= near && to.y.abs() <= high {
                    strikes.push((i, j));
                }
            }
        }
        for (i, j) in strikes {
            let struck = self.enemies[j].id;
            let a = &mut self.enemies[i];
            a.thrown_hit.push(struck);
            let flying = v3(a.vel.x, 0, a.vel.z);
            a.vel.x = 0;
            a.vel.z = 0;
            let push = if flying.len() > 0 {
                flying.norm().scale(model::mm(gs.impact_push_mm))
            } else {
                self.enemies[j].pos.sub(self.enemies[i].pos).scale(ONE / 2)
            };
            self.throw_hurt(i, gs.impact_damage, "impact", "hit_heavy", "heavy_hit", V3::ZERO);
            self.strain_from_impact(j, gs.impact_strain);
            self.throw_hurt(j, gs.impact_damage, "impact", "hit_heavy", "heavy_hit", push);
            // T60: a body thrown into a hush breaks its field
            if self.enemies[j].spec(&self.rules).hush.is_some() {
                let at = self.enemies[j].pos;
                self.break_fields_at(at);
            }
            // T68: the Waterspout's body and the one it struck spring up
            if self.enemies[i].thrown == Some(Throw::Sling) {
                self.spout(i, Some(j));
            }
        }
    }

    /// Strain from a body flying into this one: toward its guard, or past a
    /// dog's poise; a full guard breaks and stuns it.
    fn strain_from_impact(&mut self, j: usize, strain: i32) {
        let window = self.rules.stun.window;
        let dm = self.models[&self.enemies[j].model].clone();
        let clips = &self.clips;
        let e = &mut self.enemies[j];
        let espec = &self.rules.enemies[&e.kind];
        if e.state != State::Idle {
            return;
        }
        let stuns = if espec.guard > 0 {
            e.strain += strain;
            e.strain_age = 0;
            e.strain >= espec.guard
        } else {
            espec.poise < strain
        };
        if stuns {
            let guarded = espec.guard > 0;
            e.strain = 0;
            e.state = State::Stunned;
            e.stun = window;
            e.in_string = false;
            let hurt = e.clip("hurt");
            e.anim.play(clips, &dm, &hurt, clip::blend_for(&hurt));
            if guarded {
                let kind = e.kind.clone();
                self.events.push(ev("guard_break", &kind));
            }
        }
    }

    /// Damage from a throw: the body stops for the impact's hit-stop,
    /// shakes and flinches, may be pushed, and dies at no health (unless
    /// only a named string may kill it). Told four ways, as every hit (CS-2).
    fn throw_hurt(&mut self, i: usize, dmg: i32, name: &str, sound: &str, rumble: &str, push: V3) {
        let gs = self.rules.grab.clone();
        let push_ticks = self.rules.push_ticks;
        let dm = self.models[&self.enemies[i].model].clone();
        let e = &mut self.enemies[i];
        let espec = &self.rules.enemies[&e.kind];
        let was_air = e.state == State::Airborne;
        let dealt = dmg.min(e.health.max(0));
        e.health -= dmg;
        e.hitstop = gs.impact_hitstop;
        e.shake = gs.impact_hitstop;
        e.shake_mm = model::mm(gs.impact_shake_mm);
        e.flinch_deg = gs.impact_flinch_deg;
        e.flinch_left = self.rules.flinch_fade;
        if push.len() > 0 && !was_air {
            e.knock = push.scale(ONE / push_ticks as i32);
            e.knock_ticks = push_ticks;
        }
        let died = if e.health <= 0 {
            if espec.dies_on_combo.is_some() {
                e.health = 1;
                false
            } else {
                e.state = State::Dead;
                e.thrown = None;
                e.anim.play(&self.clips, &dm, &e.clip("dead"), 12);
                e.reaction = "dies";
                true
            }
        } else {
            e.reaction = "thrown";
            false
        };
        let id = e.id;
        self.style.hit(
            &self.style_rules,
            &HitKind {
                damage: dealt,
                air_move: false,
                airborne_target: was_air,
                nth_target: 0,
                slam: false,
            },
        );
        self.sound(sound, 0, id);
        self.rumble(rumble);
        self.events.push(Event {
            kind: "hit",
            name: name.to_string(),
            a: id as i32,
            b: dmg,
        });
        if died {
            self.events.push(ev("die", &format!("{id}")));
        }
    }
}
