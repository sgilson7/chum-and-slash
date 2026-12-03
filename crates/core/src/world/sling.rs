//! T68: the Waterspout. In the air, heavy, heavy, the Whirlwind Strike,
//! the air kick, then the dive kick: the dive strikes the airborne body and
//! hurls it down as a thrown body at the nearest other body below it within
//! `range_mm`, aimed to reach it `strike_mm` over its feet. When it strikes
//! that body (grab.rs `throw_impacts`) both take the impact and spring up
//! `rise_jumps` of the hero's jumps, to be struck again; one that strikes
//! nothing takes `damage` where it lands and springs up alone. A body the
//! Waterspout has hurled is locked out of it for `grab.lockout.waterspout`
//! ticks: struck again sooner, the dive only drives it down. The numbers are
//! `grab.sling` in `data/combat.json`.

use super::*;

#[derive(Debug, Clone, Deserialize)]
pub struct SlingSpec {
    /// how far (across) the struck body looks for another to be hurled at
    pub range_mm: i32,
    /// its speed down as it leaves the hero's foot
    pub drop_mm_s: i32,
    /// it is aimed to be over the other body this high
    pub strike_mm: i32,
    /// both bodies spring up this many of the hero's jumps (`hero.jump_mm`)
    pub rise_jumps: i32,
    /// damage to a hurled body that lands without striking another
    pub damage: i32,
}

impl World {
    /// The body nearest (across) to body `i` that it can be hurled at: up,
    /// not held, not under the ground, below it, within `range_mm`.
    fn sling_target(&self, i: usize) -> Option<usize> {
        let sp = &self.rules.grab.sling;
        let from = self.enemies[i].pos;
        let over = model::mm(sp.strike_mm);
        self.enemies
            .iter()
            .enumerate()
            .filter(|(j, b)| {
                *j != i
                    && b.state != State::Dead
                    && !b.spent
                    && b.under == 0
                    && Some(b.id) != self.hero.held
                    && b.pos.y + over < from.y
                    && b.pos.sub(from).len_xz() <= model::mm(sp.range_mm)
            })
            .map(|(j, b)| (b.pos.sub(from).len_xz(), j))
            .min()
            .map(|(_, j)| j)
    }

    /// The dive has struck body `i`: it is hurled down at the nearest
    /// other body, or straight down when there is none.
    pub(super) fn sling(&mut self, i: usize) {
        let sp = self.rules.grab.sling.clone();
        let g = self.gravity();
        let drop = per_tick(sp.drop_mm_s);
        let target = self.sling_target(i);
        let lock = self
            .rules
            .grab
            .lockout
            .get(Throw::Sling.name())
            .copied()
            .unwrap_or(0);
        // the ticks it takes to fall, as the body's own step moves it (the
        // speed takes gravity first, then the body moves), to the height
        // it is aimed at
        let across = target.map(|j| {
            let to = self.enemies[j].pos;
            let goal = to.y + model::mm(sp.strike_mm);
            let (mut y, mut vy, mut t) = (self.enemies[i].pos.y, -drop, 0i32);
            while y > goal && t < 240 {
                vy -= g;
                y += vy;
                t += 1;
            }
            let d = to.sub(self.enemies[i].pos);
            v3(d.x / t.max(1), 0, d.z / t.max(1))
        });
        let at = target.map(|j| self.enemies[j].id);
        let e = &mut self.enemies[i];
        e.state = State::Airborne;
        e.thrown = Some(Throw::Sling);
        e.thrown_hit.clear();
        e.float = 0;
        e.slammed = false;
        e.knock = V3::ZERO;
        e.knock_ticks = 0;
        e.vel = across.unwrap_or(V3::ZERO).add(v3(0, -drop, 0));
        e.locked.insert(Throw::Sling.name().to_string(), lock);
        let id = e.id;
        self.events.push(Event {
            kind: "sling",
            name: Throw::Sling.name().to_string(),
            a: id as i32,
            b: at.map_or(-1, |x| x as i32),
        });
    }

    /// The hurled body `i`, and the body `j` it struck if any, spring up
    /// high: they rise `rise_jumps` of the hero's jumps, their relaunch
    /// timer set (T21), to be followed and struck again.
    pub(super) fn spout(&mut self, i: usize, j: Option<usize>) {
        let sp = self.rules.grab.sling.clone();
        let g = self.gravity();
        let up = rise_speed(g, model::mm(sp.rise_jumps * self.rules.hero.jump_mm));
        let relaunch = self.rules.stun.relaunch;
        let mut risen = Vec::new();
        for k in std::iter::once(i).chain(j) {
            let dm = self.models[&self.enemies[k].model].clone();
            let clips = &self.clips;
            let e = &mut self.enemies[k];
            if e.state == State::Dead || e.spent || e.mercy {
                continue;
            }
            e.state = State::Airborne;
            e.thrown = None;
            e.slammed = false;
            e.leapt = false;
            e.float = 0;
            e.knock = V3::ZERO;
            e.knock_ticks = 0;
            e.in_string = false;
            e.vel = v3(0, up, 0);
            e.pos.y = e.pos.y.max(1);
            e.lift_wait = relaunch;
            e.reaction = "spouted";
            e.anim.play(clips, &dm, &e.clip("tumble"), 6);
            risen.push(e.id);
        }
        for id in risen {
            self.events.push(Event {
                kind: "spout",
                name: Throw::Sling.name().to_string(),
                a: id as i32,
                b: 0,
            });
        }
    }
}
