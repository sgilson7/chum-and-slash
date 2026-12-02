//! T36: finishers. A kind with a finisher is not killed by a blow: it
//! kneels spent, and the hero walks up and grabs it to play a scene in which
//! the core moves both bodies along keyed tracks, plays their clips, frames
//! them with a keyed camera and cues sounds, rumbles, shakes, a white flash
//! and the cut. The tracks, shots and cues are `data/finisher.json`, made by
//! `tools/finisher.py`; the clips are in `data/clips.json`.

use super::*;

pub const FINISHER_JSON: &str = include_str!("../../../../data/finisher.json");

/// One camera key in the scene's frame: `[side, up, forward]` mm from the
/// spot the spent body knelt on, forward being from the hero toward it. A
/// key with `cut` starts a new shot; within a shot the camera moves from key
/// to key (eased when `ease`).
#[derive(Debug, Clone, Deserialize)]
pub struct CamKey {
    pub t: u32,
    pub eye: [i32; 3],
    pub look: [i32; 3],
    pub fov: i32,
    #[serde(default)]
    pub roll: i32,
    #[serde(default)]
    pub cut: bool,
    #[serde(default)]
    pub ease: bool,
}

/// A cue on one tick: "sound" (`name`, `n` semitones), "rumble" (`name`),
/// "shake" (`n` mm), "flash" (`n` ticks of white), "glow" (the hero's
/// string glow), "slice" (the body is cut in two).
#[derive(Debug, Clone, Deserialize)]
pub struct Beat {
    pub t: u32,
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub n: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FinisherSpec {
    pub len: u32,
    /// how near the hero must stand to start it, mm beyond the body's radius
    pub reach_mm: i32,
    pub hero_clip: String,
    pub foe_clip: String,
    /// `[tick, forward mm, up mm, yaw degrees]`, in the scene's frame; the
    /// hero faces forward at yaw 0, the body faces the hero at yaw 0
    pub hero: Vec<[i32; 4]>,
    pub foe: Vec<[i32; 4]>,
    pub camera: Vec<CamKey>,
    pub beats: Vec<Beat>,
    /// the black bars: ticks to slide in at the start and out at the end
    pub bars_in: u32,
    pub bars_out: u32,
    /// sparks where the blades meet: from, to, and `[forward, up]` mm
    pub sparks: [i32; 4],
    /// the cut halves part this many mm a tick, up to the most
    pub split_mm: i32,
    pub split_max_mm: i32,
    /// the slash's streak: ticks it shows after the cut
    pub streak: u32,
}

#[derive(Debug, Clone, Deserialize)]
struct FinishersFile {
    finishers: BTreeMap<String, FinisherSpec>,
}

pub fn shipped() -> BTreeMap<String, FinisherSpec> {
    serde_json::from_str::<FinishersFile>(FINISHER_JSON)
        .expect("data/finisher.json")
        .finishers
}

/// The finisher playing: on which body, its tick, and the scene's frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finish {
    pub id: u32,
    pub kind: String,
    pub t: u32,
    pub at: V3,
    pub yaw: i32,
}

/// A track's value at tick `t`: straight between keys, held past the ends.
pub fn track(keys: &[[i32; 4]], t: u32) -> [i32; 3] {
    let t = t as i32;
    let first = keys[0];
    if t <= first[0] {
        return [first[1], first[2], first[3]];
    }
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if t <= b[0] {
            let span = (b[0] - a[0]).max(1);
            let k = t - a[0];
            let mix = |i: usize| a[i] + (b[i] - a[i]) * k / span;
            return [mix(1), mix(2), mix(3)];
        }
    }
    let last = keys[keys.len() - 1];
    [last[1], last[2], last[3]]
}

/// The body kneels spent: no longer fighting, and not hit again.
pub(super) fn kneel(e: &mut Enemy, clips: &Clips, dm: &Model) {
    e.spent = true;
    e.health = 0;
    e.state = State::Down;
    e.stun = u32::MAX / 2;
    e.in_string = false;
    e.knock_ticks = 0;
    e.vel = V3::ZERO;
    e.anim.play(clips, dm, &e.clip("spent"), 12);
    e.reaction = "spent";
}

impl World {
    /// A spent body the hero stands near enough to finish.
    pub fn finish_ready(&self) -> Option<u32> {
        if self.finish.is_some() || !self.hero.grounded {
            return None;
        }
        let p = self.hero.pos;
        self.enemies
            .iter()
            .filter(|e| e.spent && !e.mercy)
            .filter(|e| {
                let spec = &self.finishers[&e.spec(&self.rules).finisher];
                e.pos.sub(p).len_xz() - e.radius(&self.rules) <= model::mm(spec.reach_mm)
            })
            .map(|e| e.id)
            .next()
    }

    /// T36: beats a body at once, for the sandbox (it kneels spent).
    pub fn make_spent(&mut self, id: u32) {
        let Some(i) = self.enemies.iter().position(|e| e.id == id) else {
            return;
        };
        if self.enemies[i].spec(&self.rules).finisher.is_empty() {
            return;
        }
        let dm = self.models[&self.enemies[i].model].clone();
        kneel(&mut self.enemies[i], &self.clips, &dm);
    }

    pub(super) fn start_finish(&mut self, id: u32) {
        let Some(i) = self.enemies.iter().position(|e| e.id == id) else {
            return;
        };
        let kind = self.enemies[i].spec(&self.rules).finisher.clone();
        let spec = self.finishers[&kind].clone();
        let at = v3(self.enemies[i].pos.x, 0, self.enemies[i].pos.z);
        let yaw = yaw_of(at.sub(self.hero.pos));
        if !self.hero.combo.presses.is_empty() {
            self.end_string();
        }
        let h = &mut self.hero;
        h.combo.buffer = None;
        h.act = None;
        h.held = None;
        h.vel = V3::ZERO;
        h.stagger = 0;
        h.busy = 0;
        h.lock = Some(id);
        self.hero
            .anim
            .play(&self.clips, &self.models["hero"], &spec.hero_clip, 10);
        let dm = self.models[&self.enemies[i].model].clone();
        let e = &mut self.enemies[i];
        e.anim.play(&self.clips, &dm, &spec.foe_clip, 10);
        self.bolts.clear();
        self.finish = Some(Finish {
            id,
            kind: kind.clone(),
            t: 0,
            at,
            yaw,
        });
        self.events.push(ev("finisher", &kind));
        self.place(&spec, 0);
    }

    /// Both bodies where the tracks put them at tick `t`.
    fn place(&mut self, spec: &FinisherSpec, t: u32) {
        let Some(f) = self.finish.clone() else {
            return;
        };
        let fwd = facing(f.yaw, 0);
        let at = |k: [i32; 3]| {
            f.at.add(fwd.scale(model::mm(k[0])))
                .add(v3(0, model::mm(k[1]), 0))
        };
        let h = track(&spec.hero, t);
        self.hero.pos = at(h);
        self.hero.yaw = fx::wrap(f.yaw + fx::deg(h[2]));
        let k = track(&spec.foe, t);
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == f.id) {
            e.pos = at(k);
            e.yaw = fx::wrap(f.yaw + fx::TURN / 2 + fx::deg(k[2]));
        }
    }

    pub(super) fn finish_step(&mut self) {
        let Some(f) = self.finish.clone() else {
            return;
        };
        let spec = self.finishers[&f.kind].clone();
        let t = f.t + 1;
        if let Some(fin) = self.finish.as_mut() {
            fin.t = t;
        }
        self.flash = self.flash.saturating_sub(1);
        self.hero.glow = self.hero.glow.saturating_sub(1);
        self.hero.anim.step(false);
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == f.id) {
            e.anim.step(false);
            if e.split > 0 {
                e.split += 1;
            }
        }
        self.place(&spec, t);
        for b in spec.beats.iter().filter(|b| b.t == t) {
            match b.kind.as_str() {
                "sound" => self.sound(&b.name, b.n, t),
                "rumble" => self.rumble(&b.name),
                "shake" => {
                    let k = v3(model::mm(b.n) / 2, model::mm(b.n), 0);
                    self.knock = self.knock.add(k);
                }
                "flash" => {
                    // the page whitens the screen and lets it fade
                    self.flash = b.n.max(0) as u32;
                    self.flash_len = self.flash;
                    self.events.push(Event {
                        kind: "flash",
                        name: f.kind.clone(),
                        a: fx::int(b.n),
                        b: 0,
                    });
                }
                "glow" => self.hero.glow = self.rules.combo.glow,
                "slice" => {
                    if let Some(e) = self.enemies.iter_mut().find(|e| e.id == f.id) {
                        e.split = 1;
                    }
                    self.events.push(ev("slice", &f.kind));
                }
                _ => {}
            }
        }
        if t >= spec.len {
            self.end_finish(&spec, f.id);
        }
    }

    fn end_finish(&mut self, spec: &FinisherSpec, id: u32) {
        self.place(spec, spec.len);
        self.finish = None;
        self.hero.pos.y = 0;
        self.hero.grounded = true;
        self.hero.anim.play(&self.clips, &self.models["hero"], "idle", 12);
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) {
            e.spent = false;
            e.state = State::Dead;
            e.dead_for = 0;
            let kind = e.kind.clone();
            self.events.push(ev("die", &format!("{id}")));
            self.events.push(ev("finished", &kind));
        }
    }

    /// CS-13: the finisher skips, as every cutscene does: the body lies cut
    /// in two where the scene leaves it, and the fight goes on to its end.
    pub fn skip_finish(&mut self) {
        let Some(f) = self.finish.clone() else {
            return;
        };
        let spec = self.finishers[&f.kind].clone();
        let dm = self.models[&self
            .enemies
            .iter()
            .find(|e| e.id == f.id)
            .map_or("keeper".into(), |e| e.model.clone())]
            .clone();
        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == f.id) {
            e.anim.play(&self.clips, &dm, &spec.foe_clip, 0);
            e.anim.tick = self.clips[&spec.foe_clip].len;
            e.split = (spec.split_max_mm / spec.split_mm.max(1)) as u32 + 1;
        }
        self.flash = 0;
        self.end_finish(&spec, f.id);
        self.keep_previous();
    }

    /// The finisher's camera at `alpha` (Q16) between the last two ticks:
    /// eye, the point it looks at, field of view and roll (as angles).
    pub fn finish_camera(&self, alpha: i32) -> Option<(V3, V3, i32, i32)> {
        let f = self.finish.as_ref()?;
        let spec = &self.finishers[&f.kind];
        let now = (f.t as i32 - 1).max(0) * ONE + alpha;
        let keys = &spec.camera;
        let mut i = 0;
        while i + 1 < keys.len() && keys[i + 1].t as i32 * ONE <= now {
            i += 1;
        }
        let a = &keys[i];
        let (eye, look, fov, roll) = match keys.get(i + 1).filter(|b| !b.cut) {
            Some(b) => {
                let span = (b.t - a.t).max(1) as i32 * ONE;
                let mut k = fx::div(now - a.t as i32 * ONE, span).clamp(0, ONE);
                if b.ease {
                    // smoothstep
                    k = fx::mul(fx::mul(k, k), 3 * ONE - 2 * k);
                }
                let mix3 = |p: [i32; 3], q: [i32; 3]| {
                    [
                        fx::lerp(model::mm(p[0]), model::mm(q[0]), k),
                        fx::lerp(model::mm(p[1]), model::mm(q[1]), k),
                        fx::lerp(model::mm(p[2]), model::mm(q[2]), k),
                    ]
                };
                (
                    mix3(a.eye, b.eye),
                    mix3(a.look, b.look),
                    fx::lerp(fx::int(a.fov), fx::int(b.fov), k),
                    fx::lerp(fx::int(a.roll), fx::int(b.roll), k),
                )
            }
            None => {
                let m = |p: [i32; 3]| [model::mm(p[0]), model::mm(p[1]), model::mm(p[2])];
                (m(a.eye), m(a.look), fx::int(a.fov), fx::int(a.roll))
            }
        };
        let fwd = facing(f.yaw, 0);
        let side = v3(-fwd.z, 0, fwd.x);
        let place = |p: [i32; 3]| {
            f.at.add(side.scale(p[0]))
                .add(v3(0, p[1], 0))
                .add(fwd.scale(p[2]))
        };
        let knock = self.prev_knock.lerp(self.knock, alpha);
        // degrees in Q16 to turns (a turn is ONE)
        Some((place(eye).add(knock), place(look), fov / 360, roll / 360))
    }

    /// The black bars (0 to 100) while a finisher plays.
    pub fn finish_bars(&self) -> i32 {
        let Some(f) = self.finish.as_ref() else {
            return 0;
        };
        let spec = &self.finishers[&f.kind];
        let into = (f.t * 100 / spec.bars_in.max(1)).min(100);
        let left = spec.len.saturating_sub(f.t);
        let out = (left * 100 / spec.bars_out.max(1)).min(100);
        into.min(out) as i32
    }
}
