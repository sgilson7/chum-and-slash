//! T56: the Air Suplex's flight. The grab that ends the Updraft string does
//! not throw the body: the hero keeps hold of it and the core carries the
//! pair along one arc. From the height where the grab connects they rise
//! `rise_jumps` of the hero's jumps (two: 6.4 m) and travel forward; near
//! the top the hero somersaults backward one full turn, swinging the body
//! round from in front to under them, head down; on the way down both
//! corkscrew about the line they fall along; and the body's head meets the
//! ground, where its damage lands with a big shake. The body then lies down
//! as a slammed body does, and the hero hops off it and lands on their feet.
//!
//! The pair turns as one: the hero's tilt (a pitch of the whole body about
//! the hips) and the body's are drawn by the scene (`scene::root`). The
//! numbers are `grab.suplex` in `data/combat.json`; the hero's clip is
//! `air_suplex` (`tools/clips.py`), the same length as the flight.

use super::*;
use crate::geom::Affine;

#[derive(Debug, Clone, Deserialize)]
pub struct SuplexSpec {
    /// the top of the arc, in the hero's jumps (`hero.jump_mm`) above the
    /// height where the grab connected
    pub rise_jumps: i32,
    /// ticks from the grab to the top, and from the top to the smash
    pub rise_ticks: u32,
    pub fall_ticks: u32,
    /// how far forward the pair travels over the whole arc
    pub travel_mm: i32,
    /// the somersault: its first and last tick, and its size in degrees
    /// (positive pitches the face up: a back flip)
    pub flip: [u32; 2],
    pub flip_deg: i32,
    /// whole turns of the corkscrew, from the end of the flip to the smash
    pub spins: i32,
    /// on the way down the body's hips hang this far under the hero's
    /// (grown with the body's size)
    pub below_mm: i32,
    /// the head's own size past its joint: the smash comes when the head's
    /// joint is this far above the ground (grown with the body's size)
    pub head_mm: i32,
    /// the hero's hop off the body after the smash
    pub bounce_mm: i32,
    /// the shake at the smash (mm, down and to the side)
    pub shake_mm: i32,
    /// after the smash the body's tilt comes back to nothing by this many
    /// degrees a tick, as it lies down
    pub settle_deg: i32,
}

/// The flight playing: the body, its tick, where and how the hero stood at
/// the grab, the tilt that puts the body's head straight down, and the
/// height of the hero's feet at the smash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suplex {
    pub id: u32,
    pub t: u32,
    pub from: V3,
    pub yaw: i32,
    pub head_down: i32,
    pub end_y: i32,
}

/// `s` (Q16, 0 to ONE) shaped 3s² - 2s³.
fn smooth(s: i32) -> i32 {
    clip::ease(clip::Ease::Inout, s)
}

/// How far through a span of ticks `t` is (Q16, 0 before, ONE after).
fn through(t: u32, from: u32, to: u32) -> i32 {
    if t <= from {
        return 0;
    }
    if t >= to {
        return ONE;
    }
    ((t - from) as i64 * ONE as i64 / (to - from).max(1) as i64) as i32
}

/// The tilt (about the body's own side-to-side axis) that turns the line
/// from a body's hips to its head straight down: a person upside down, a
/// dog nose down. From the model at rest, so it holds through any clip.
pub fn head_down(m: &Model) -> i32 {
    let (Some(h), Some(k)) = (m.joint("hips"), m.joint("head")) else {
        return fx::HALF;
    };
    let rest = m.placed(&m.rest());
    let d = rest[k].apply(V3::ZERO).sub(rest[h].apply(V3::ZERO));
    // a turn of `a` about x carries a line at angle b from up (toward +z)
    // to b + a; down is half a turn
    fx::wrap(fx::HALF - fx::atan2(d.z, d.y))
}

/// How far the head's joint lies from the hips' at rest (Q16 m).
fn head_reach(m: &Model) -> i32 {
    let (Some(h), Some(k)) = (m.joint("hips"), m.joint("head")) else {
        return 0;
    };
    let rest = m.placed(&m.rest());
    rest[k].apply(V3::ZERO).sub(rest[h].apply(V3::ZERO)).len()
}

impl World {
    /// The grab that ends the Updraft string: the flight starts.
    pub(super) fn start_suplex(&mut self, id: u32) {
        let Some(i) = self.enemies.iter().position(|e| e.id == id) else {
            return;
        };
        let sp = self.rules.grab.suplex.clone();
        let dm = self.models[&self.enemies[i].model].clone();
        let hm = &self.models["hero"];
        let sc = self.enemies[i].scale(&self.rules);
        // at the smash the hero's hips are `below` over the body's hips, and
        // those are the head's reach and its size over the ground
        let hips_up = fx::mul(model::mm(sp.below_mm), sc)
            + fx::mul(head_reach(&dm), sc)
            + fx::mul(model::mm(sp.head_mm), sc);
        let end_y = (hips_up - hm.pivot().y).max(0);
        self.suplex = Some(Suplex {
            id,
            t: 0,
            from: self.hero.pos,
            yaw: self.hero.yaw,
            head_down: head_down(&dm),
            end_y,
        });
        self.hero.held = Some(id);
        self.hero.vel = V3::ZERO;
        self.hero.tilt = 0;
        self.hero
            .anim
            .play(&self.clips, &self.models["hero"], Throw::Suplex.name(), 4);
        let clips = &self.clips;
        let e = &mut self.enemies[i];
        e.thrown = Some(Throw::Suplex);
        e.thrown_hit.clear();
        e.anim.play(clips, &dm, &e.clip("tumble"), 6);
        self.events.push(ev("throw", Throw::Suplex.name()));
        self.sound("swing", 0, id);
    }

    /// The hero's hips (Q16, from where they stood at the grab) at tick `t`
    /// of the flight: up a parabola to the top, down another to the smash,
    /// carried forward all the way.
    fn suplex_path(&self, s: &Suplex, t: u32) -> V3 {
        let sp = &self.rules.grab.suplex;
        let top = model::mm(sp.rise_jumps * self.rules.hero.jump_mm);
        let len = sp.rise_ticks + sp.fall_ticks;
        let up = if t <= sp.rise_ticks {
            // rising, slowing evenly: top·(1 - (1 - s)²)
            let r = ONE - through(t, 0, sp.rise_ticks);
            top - fx::mul(top, fx::mul(r, r))
        } else {
            // falling, faster evenly: from the top to the smash by s²
            let k = through(t, sp.rise_ticks, len);
            let drop = top - (s.end_y - s.from.y);
            top - fx::mul(drop, fx::mul(k, k))
        };
        let fwd = facing(s.yaw, 0).scale(fx::mul(model::mm(sp.travel_mm), through(t, 0, len)));
        s.from.add(fwd).add(v3(0, up, 0))
    }

    /// One tick of the flight, after the hero's own motion: both bodies
    /// where the arc puts them, and the smash on its last tick.
    pub(super) fn suplex_step(&mut self) {
        let Some(mut s) = self.suplex.clone() else {
            return;
        };
        if self.hero.held != Some(s.id) {
            // the body was taken away (it cannot be while the flight holds
            // the hero; kept so a lost body never strands them in the air)
            self.suplex = None;
            self.hero.tilt = 0;
            return;
        }
        s.t += 1;
        self.suplex = Some(s.clone());
        let sp = self.rules.grab.suplex.clone();
        let len = sp.rise_ticks + sp.fall_ticks;
        let flip = smooth(through(s.t, sp.flip[0], sp.flip[1]));
        let spin = through(s.t, sp.flip[1], len);
        let hips = self.suplex_path(&s, s.t);
        self.hero.pos = hips;
        self.hero.pos.y = hips.y.max(0);
        self.hero.vel = V3::ZERO;
        self.hero.grounded = false;
        self.hero.yaw = fx::wrap(s.yaw + fx::mul(sp.spins * fx::TURN, spin));
        self.hero.tilt = fx::wrap(fx::mul(fx::deg(sp.flip_deg), flip));
        // nothing knocks the hero out of the flight
        self.hero.grace = self.hero.grace.max(2);
        if s.t >= len {
            self.suplex_place();
            self.smash(&s);
        }
    }

    /// The held body in the hero's hands through the flight: in front at
    /// the start, swung round with the somersault to hang head down under
    /// the hero, turning as the hero turns.
    pub(super) fn suplex_place(&mut self) {
        let Some(s) = self.suplex.clone() else {
            return;
        };
        let sp = self.rules.grab.suplex.clone();
        let gs = self.rules.grab.clone();
        let hp = self.models["hero"].pivot();
        let flip = smooth(through(s.t, sp.flip[0], sp.flip[1]));
        let Some(i) = self.enemies.iter().position(|e| e.id == s.id) else {
            return;
        };
        let dm = self.models[&self.enemies[i].model].clone();
        let sc = self.enemies[i].scale(&self.rules);
        let bp = dm.pivot().scale(sc);
        // the body's hips from the hero's, in the hero's frame (x side, y
        // up, -z forward) before the somersault: where the hold carries
        // them, then under the hero
        let held = v3(0, model::mm(gs.hold_up_mm) + bp.y - hp.y, -model::mm(gs.hold_mm));
        let under = v3(0, -fx::mul(model::mm(sp.below_mm), sc), 0);
        let off = held.lerp(under, flip);
        let pitch = fx::mul(fx::deg(sp.flip_deg), flip);
        let turn = Affine::rot_y(self.hero.yaw).then(&Affine::rot_x(pitch));
        let at = self.hero.pos.add(hp).add(turn.apply(off));
        // the pair turns as one, and the body faces the hero: its own
        // pitch runs the other way, and it turns on to head down
        let e = &mut self.enemies[i];
        e.yaw = fx::wrap(self.hero.yaw + fx::HALF);
        e.tilt = fx::wrap(fx::mul(s.head_down, flip) - pitch);
        e.pos = at.sub(Affine::rot_y(e.yaw).apply(bp));
        e.state = State::Stunned;
        e.stun = e.stun.max(2);
        e.knock_ticks = 0;
        e.vel = V3::ZERO;
    }

    /// The body's head meets the ground: it lies down as a slammed body
    /// does and takes its damage; the ground shakes; the hero lets go and
    /// hops off, to land on their feet.
    fn smash(&mut self, s: &Suplex) {
        let sp = self.rules.grab.suplex.clone();
        let g = self.gravity();
        self.suplex = None;
        self.hero.held = None;
        self.hero.tilt = 0;
        self.hero.yaw = s.yaw;
        self.hero.busy = 0;
        self.hero.vel = v3(0, rise_speed(g, model::mm(sp.bounce_mm)), 0);
        self.hero.hitstop = self.rules.grab.impact_hitstop;
        self.hero.anim.play(&self.clips, &self.models["hero"], "fall", 12);
        self.knock = self
            .knock
            .add(v3(model::mm(sp.shake_mm) / 2, -model::mm(sp.shake_mm), 0));
        let slam_landed = self.rules.air.slam_landed;
        let Some(i) = self.enemies.iter().position(|e| e.id == s.id) else {
            return;
        };
        let dm = self.models[&self.enemies[i].model].clone();
        let clips = &self.clips;
        let e = &mut self.enemies[i];
        e.state = State::Down;
        e.stun = slam_landed;
        e.slammed = false;
        e.thrown = None;
        e.vel = V3::ZERO;
        e.anim.play(clips, &dm, &e.clip("down"), 12);
        self.events.push(ev("land", "enemy"));
        self.events.push(ev("smash", Throw::Suplex.name()));
        self.thrown_lands(i, Throw::Suplex);
    }
}
