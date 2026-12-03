//! Tutorials that teach through play (CS-12, M7.2; tutorials review).
//!
//! When a beat's moment comes, the game slows to a fifth of its speed over
//! 10 ticks, holds there for 30, then stops and names one button. Only that
//! input starts it again, and the same press performs the move, so the
//! player learns the move by doing it (cues 131-135). Wrong presses are
//! ignored; after three of them, or ten seconds, one line of text helps. A
//! beat once passed, by the prompt or by doing the move unprompted, never
//! comes back, even after a retry from the checkpoint. All the numbers here
//! are the tutorials review's estimates.

use crate::fx::ONE;
use crate::world::{
    Input, State, World, B_CYCLE, B_FWD, B_GRAB, B_HEAVY, B_JUMP, B_LAUNCH, B_LIGHT, B_LOCK, B_MOD, B_PARRY,
    B_SPRINT,
};
use serde::Deserialize;
use std::collections::BTreeSet;

pub const SLOW: i32 = ONE / 5;
pub const RAMP: u32 = 10;
pub const HOLD: u32 = 30;
pub const HINT_WRONG: u32 = 3;
pub const HINT_TICKS: u32 = 600;
/// T28: a drill's slow-down is short, so the pause lands on the moment
/// (the move's cancel tick, the top of a jump) and not after it
pub const DRILL_RAMP: u32 = 4;
pub const DRILL_HOLD: u32 = 6;
/// T28: a drill step whose moment has not come this many ticks after the
/// step before it was done starts its chain again (a launch that missed,
/// a body that fell before the hero reached it)
pub const DRILL_RETRY: u32 = 150;

/// When a beat begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    /// a dog's lunge reaches the end of its crouch, and (T31) its bite
    /// will meet the hero (it was: within 5 m)
    DogLeaps,
    /// the fight has just begun
    Start,
    /// T28, drills: the hero is free to act (no move, or past its cancel
    /// tick; no recovery, stagger or throw)
    Ready,
    /// T28: and an enemy within reach is stunned or down
    Stunned,
    /// T28: and the hero and an enemy are both in the air, near each other
    TargetAir,
    /// T28: and the hero holds a body
    Holding,
    /// T28: and the target is more than 6 m away
    Far,
    /// T30: and the hero is in the air with a jump an air kick gave back
    AirJump,
    /// T40: and the hero is in the air, at the top of a jump or falling
    Apex,
    /// T40: and the hero's dive kick has struck, the hero still in the air
    DiveHit,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Beat {
    pub id: String,
    /// the move to ask for: light, heavy, launcher, jump or whirl
    pub action: String,
    pub trigger: Trigger,
    /// the pack's volley this many ticks into the fight (Arena 2)
    #[serde(default)]
    pub volley_at: Option<u32>,
    /// T28, drills: ticks to wait after the step before before this one
    /// may begin, so the move just done can be seen
    #[serde(default)]
    pub gap: u32,
    /// T28, drills: the step its chain starts from, if it must start again
    #[serde(default)]
    pub retry_from: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Off,
    Slowing(u32),
    Holding(u32),
    Paused { age: u32, wrong: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tutorial {
    pub beats: Vec<Beat>,
    pub phase: Phase,
    pub current: Option<usize>,
    pub passed: BTreeSet<String>,
    /// the combo strip to show (Arena 3), as press names
    pub strip: Vec<String>,
    pub fight_t: u32,
    /// T28: a drill: its steps come in order, each only by its prompt, with
    /// a short slow-down; ticks since the last step was done; and how many
    /// times a chain has started again (the page says "again")
    pub ordered: bool,
    pub since: u32,
    pub retries: u32,
    /// the chain started again and its first step has not been done since
    pub again: bool,
}

/// The buttons an action needs: the Whirlwind Strike is the ability
/// modifier held with light (L1 + Square, CS-Q17).
pub fn bits_for(action: &str) -> u32 {
    match action {
        "light" => B_LIGHT,
        "heavy" => B_HEAVY,
        "launcher" => B_LAUNCH,
        "jump" => B_JUMP,
        "whirl" => B_MOD | B_LIGHT,
        // T28: every input a drill asks for
        "move" => B_FWD,
        "sprint" => B_SPRINT | B_FWD,
        "lock" => B_LOCK,
        "cycle" => B_CYCLE,
        "grab" => B_GRAB,
        "grab_tap" => B_MOD,
        "parry" => B_PARRY,
        "dash" | "air_lift" => B_MOD | B_HEAVY,
        "kick" | "air_kick" | "meteor_kick" => B_MOD | B_LAUNCH,
        "dive" | "waterspout" => B_MOD | B_JUMP,
        "air_jump" => B_JUMP,
        "air_light" | "toss" => B_LIGHT,
        "air_heavy" | "slam_throw" => B_HEAVY,
        "slam" | "toss_up" => B_LAUNCH,
        _ => 0,
    }
}

/// T28: the presses that answer an action: its buttons, or for the grab
/// the modifier tapped (the keyboard's Q, a pad's L1) as well as LT / L2.
pub fn answers(action: &str) -> Vec<u32> {
    match action {
        "grab" => vec![B_GRAB, B_MOD],
        a => vec![bits_for(a)],
    }
}

/// The move a hero's act shows the beat was done unprompted.
fn done_by(action: &str, act: &str) -> bool {
    match action {
        "light" => act.starts_with("light"),
        "heavy" => act.starts_with("heavy"),
        "whirl" => act == "whirl",
        "launcher" => act == "launcher",
        _ => false,
    }
}

impl Tutorial {
    pub fn new(beats: Vec<Beat>, strip: Vec<String>, passed: BTreeSet<String>) -> Tutorial {
        Tutorial {
            beats,
            phase: Phase::Off,
            current: None,
            passed,
            strip,
            fight_t: 0,
            ordered: false,
            since: 0,
            retries: 0,
            again: false,
        }
    }

    /// T28: a drill's tutorial: its steps in order, nothing carried over.
    pub fn drill(beats: Vec<Beat>, strip: Vec<String>) -> Tutorial {
        let mut t = Tutorial::new(beats, strip, BTreeSet::new());
        t.ordered = true;
        t
    }

    /// T28: every step of a drill has been done.
    pub fn finished(&self) -> bool {
        self.ordered && self.beats.iter().all(|b| self.passed.contains(&b.id)) && self.phase == Phase::Off
    }

    pub fn none() -> Tutorial {
        Tutorial::new(Vec::new(), Vec::new(), BTreeSet::new())
    }

    /// The action being asked for, while a prompt shows.
    pub fn asking(&self) -> Option<&str> {
        match (self.phase, self.current) {
            (Phase::Off, _) | (_, None) => None,
            (_, Some(i)) => Some(self.beats[i].action.as_str()),
        }
    }

    pub fn hint(&self) -> bool {
        matches!(self.phase, Phase::Paused { age, wrong } if wrong >= HINT_WRONG || age >= HINT_TICKS)
    }

    fn triggered(&self, b: &Beat, w: &World) -> bool {
        let h = &w.hero;
        let ready = || {
            let free = match &h.act {
                None => true,
                // a capped move cannot be cancelled: wait for it to end
                // (nor a slam, which plays out its landing)
                Some(a) => {
                    !a.capped
                        && !w.rules.moves[&a.name].slams
                        && w.clips[&a.name].events.cancel.is_some_and(|k| h.anim.tick >= k)
                }
            };
            free && h.combo.recovery == 0 && h.stagger == 0 && h.busy == 0 && h.hitstop == 0
        };
        let reach = crate::fx::int(3);
        let near = |e: &crate::world::Enemy| e.pos.sub(h.pos).len_xz() <= reach;
        let target = h
            .lock
            .and_then(|id| w.enemy(id))
            .or_else(|| w.enemies.iter().find(|e| e.state != State::Dead));
        match b.trigger {
            Trigger::Start => true,
            Trigger::Ready => ready(),
            Trigger::Stunned => ready() && w.enemies.iter().any(|e| e.stunned_like() && near(e)),
            Trigger::TargetAir => {
                ready()
                    && !h.grounded
                    && w.enemies.iter().any(|e| {
                        e.state == State::Airborne
                            && near(e)
                            // T30: an air kick, shorter in reach, waits until
                            // the two are level within 1.2 m; strikes, 2 m
                            && (e.pos.y - h.pos.y).abs()
                                <= if b.action == "air_kick" { crate::fx::int(6) / 5 } else { crate::fx::int(2) }
                    })
            }
            Trigger::Holding => h.held.is_some() && h.hitstop == 0,
            Trigger::Far => ready() && target.is_some_and(|e| e.pos.sub(h.pos).len_xz() > crate::fx::int(6)),
            Trigger::AirJump => ready() && !h.grounded && h.air_jumps > 0,
            Trigger::Apex => ready() && !h.grounded && h.vel.y <= 0,
            Trigger::DiveHit => ready() && !h.grounded && h.dive_hit,
            // T31: and only a leap whose bite will meet the hero: in its hit
            // window, after the travel still to come (by its size and
            // pace), it is within its bite's reach (1.3 m) of where the
            // hero stands, neither short nor carried past them, so a
            // parry or kick asked for has a blow to meet
            Trigger::DogLeaps => w.enemies.iter().any(|e| {
                let c = &w.clips[&e.anim.clip];
                let Some([h0, h1]) = c.events.hit else {
                    return false;
                };
                let spec = e.spec(&w.rules);
                let pace = if spec.speed_pct > 0 { spec.speed_pct } else { 100 };
                let scale = e.scale(&w.rules);
                let now = c.root_at(e.anim.tick).0;
                let ahead = |t: u32| crate::fx::mul(c.root_at(t).0 - now, scale) * pace / 100;
                let reach = crate::fx::mul(crate::model::mm(1300), scale);
                // the hero's distance ahead along its line (below zero once
                // it is past them)
                let way = crate::geom::facing(e.yaw, 0);
                let to = w.hero.pos.sub(e.pos);
                let gap = crate::fx::mul(way.x, to.x) + crate::fx::mul(way.z, to.z);
                e.state == State::Idle
                    && e.doing("lunge")
                    && e.anim.tick >= 16
                    && gap - ahead(h1) <= reach
                    && gap - ahead(h0) >= -reach
            }),
        }
    }

    /// One tick of the fight, with the tutorial in front: it may slow or
    /// pause the world, and while paused only the asked-for press reaches
    /// it. Returns the world's events.
    pub fn tick(&mut self, w: &mut World, input: Input, pressed: u32) -> Vec<crate::world::Event> {
        self.fight_t += 1;
        // a volley the beat has scheduled
        for b in &self.beats {
            if b.volley_at == Some(self.fight_t) && !self.passed.contains(&b.id) {
                w.pack.volley = true;
            }
        }
        // a beat done before its moment is passed for good (not in a drill,
        // where each step is learned by its prompt)
        if let Some(a) = w.hero.act.as_ref().filter(|_| !self.ordered) {
            for b in &self.beats {
                if done_by(&b.action, &a.name) && self.phase == Phase::Off {
                    self.passed.insert(b.id.clone());
                }
            }
        }
        if self.phase == Phase::Off && self.ordered {
            // T28: a drill's next step, in order, after its gap; one whose
            // moment does not come starts its chain again
            self.since += 1;
            if let Some(i) = self.beats.iter().position(|b| !self.passed.contains(&b.id)) {
                let b = &self.beats[i];
                if self.since >= b.gap && self.triggered(b, w) {
                    self.current = Some(i);
                    self.phase = Phase::Slowing(0);
                } else if self.since > DRILL_RETRY + b.gap {
                    // T31: a step that starts its own chain has nothing to
                    // start again: it waits (for a dog to leap) without
                    // saying the moment passed
                    if let Some(from) = b.retry_from.clone().filter(|f| *f != b.id) {
                        if let Some(k) = self.beats.iter().position(|x| x.id == from) {
                            for x in &self.beats[k..] {
                                self.passed.remove(&x.id);
                            }
                            self.retries += 1;
                            self.again = true;
                            // a chain started again may launch again at once
                            for e in w.enemies.iter_mut() {
                                e.lift_wait = 0;
                            }
                            self.since = 0;
                        }
                    }
                }
            }
        } else if self.phase == Phase::Off {
            let next = self
                .beats
                .iter()
                .position(|b| !self.passed.contains(&b.id) && self.triggered(b, w));
            if let Some(i) = next {
                self.current = Some(i);
                self.phase = Phase::Slowing(0);
            }
        }
        let (ramp, hold) = if self.ordered {
            (DRILL_RAMP, DRILL_HOLD)
        } else {
            (RAMP, HOLD)
        };
        let answered = self.current.is_some_and(|i| {
            answers(&self.beats[i].action)
                .into_iter()
                .any(|want| want != 0 && (pressed & want) != 0 && (input.bits & want) == want)
        });
        let mut events = Vec::new();
        match self.phase {
            Phase::Off => {
                w.speed = ONE;
                return w.tick(input);
            }
            Phase::Slowing(age) | Phase::Holding(age) if answered => {
                let _ = age;
            }
            Phase::Slowing(age) => {
                w.speed = ONE - (ONE - SLOW) * (age as i32 + 1) / ramp as i32;
                self.phase = if age + 1 >= ramp {
                    Phase::Holding(0)
                } else {
                    Phase::Slowing(age + 1)
                };
                return w.tick(input);
            }
            Phase::Holding(age) => {
                w.speed = SLOW;
                self.phase = if age + 1 >= hold {
                    Phase::Paused { age: 0, wrong: 0 }
                } else {
                    Phase::Holding(age + 1)
                };
                return w.tick(input);
            }
            Phase::Paused { age, wrong } if !answered => {
                w.speed = 0;
                let wrong = wrong + if pressed != 0 { 1 } else { 0 };
                self.phase = Phase::Paused { age: age + 1, wrong };
                // the world does not move, and remembers no press
                w.hero.prev_bits = input.bits;
                return events;
            }
            Phase::Paused { .. } => {}
        }
        // answered: time runs again and the same press performs the move
        let mut input = input;
        if let Some(i) = self.current.take() {
            // T77: a grab too. The modifier's tap grabs only once let go
            // within tap_ticks, so a press held longer answered the prompt
            // and grabbed nothing; the answering press grabs now, and its
            // release is not a second tap
            if self.beats[i].action == "grab" {
                input.bits |= B_GRAB;
                w.hero.mod_used = true;
            }
            self.passed.insert(self.beats[i].id.clone());
            self.since = 0;
            self.again = false;
            events.push(crate::world::Event {
                kind: "tutorial",
                name: self.beats[i].id.clone(),
                a: ONE,
                b: ONE,
            });
        }
        self.phase = Phase::Off;
        w.speed = ONE;
        w.speed_acc = 0;
        events.extend(w.tick(input));
        events
    }

    /// Where the hero is in the combo strip (Arena 3): how many of its
    /// presses the current string matches from the start.
    pub fn strip_at(&self, w: &World) -> usize {
        let p = &w.hero.combo.presses;
        if p.len() <= self.strip.len() && self.strip.iter().zip(p.iter()).all(|(a, b)| a == b) {
            p.len()
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use crate::model::mm;

    fn arena1() -> (World, Tutorial) {
        let mut w = World::new();
        w.spawn("dog", v3(0, 0, -mm(3500)), 0).unwrap();
        let beats = vec![Beat {
            id: "a1.light".into(),
            action: "light".into(),
            trigger: Trigger::DogLeaps,
            volley_at: None,
            gap: 0,
            retry_from: None,
        }];
        (w, Tutorial::new(beats, Vec::new(), BTreeSet::new()))
    }

    /// T31: a leap is asked about only if its bite will meet the hero. The
    /// dog's lunge travels about 2.7 m by its bite (tick 30) and 2.9 m by
    /// its end (35), and bites 1.3 m: on tick 16 it meets a hero about 1.4
    /// to 4.4 m ahead. At 3 m it is asked about; at 0.6 m it would carry the
    /// dog past them, at 5.5 m fall short, and neither is.
    #[test]
    fn a_leap_is_asked_about_only_if_its_bite_will_meet_the_hero() {
        for (gap, want) in [(3000, true), (600, false), (5500, false)] {
            let mut w = World::new();
            w.spawn("dog", v3(0, 0, -mm(gap)), crate::fx::HALF).unwrap();
            let clips = w.clips.clone();
            let model = w.models["dog"].clone();
            let e = &mut w.enemies[0];
            e.anim.play(&clips, &model, "dog_lunge", 0);
            e.anim.tick = 16;
            let (_, t) = arena1();
            assert_eq!(t.triggered(&t.beats[0], &w), want, "{gap} mm");
        }
    }

    fn until_paused(w: &mut World, t: &mut Tutorial) {
        for _ in 0..2000 {
            t.tick(w, Input::bits(0), 0);
            if matches!(t.phase, Phase::Paused { .. }) {
                return;
            }
        }
        panic!("the prompt never came");
    }

    /// CS-12: while paused, a wrong press changes nothing; the named press
    /// starts time again and performs its move on the same tick.
    #[test]
    fn prompt_resumes_only_on_its_input_and_performs_it() {
        let (mut w, mut t) = arena1();
        until_paused(&mut w, &mut t);
        assert_eq!(t.asking(), Some("light"));
        let tick = w.tick;
        t.tick(&mut w, Input::bits(B_HEAVY), B_HEAVY);
        t.tick(&mut w, Input::bits(0), 0);
        assert_eq!(w.tick, tick, "the world stays still");
        assert!(w.hero.act.is_none(), "the heavy did not start");
        t.tick(&mut w, Input::bits(B_LIGHT), B_LIGHT);
        assert_eq!(w.tick, tick + 1, "time runs again");
        assert_eq!(
            w.hero.act.as_ref().map(|a| a.name.as_str()),
            Some("light_1"),
            "the press performed the light attack"
        );
        assert_eq!(t.phase, Phase::Off);
    }

    /// The slow-down reaches a fifth of the speed in 10 ticks, holds 30,
    /// then stops.
    #[test]
    fn the_game_slows_then_holds_then_pauses() {
        let (mut w, mut t) = arena1();
        while !matches!(t.phase, Phase::Slowing(_)) {
            t.tick(&mut w, Input::bits(0), 0);
        }
        // the tick that began the slow-down took its first step
        for _ in 1..RAMP {
            t.tick(&mut w, Input::bits(0), 0);
        }
        assert_eq!(w.speed, SLOW);
        assert!(matches!(t.phase, Phase::Holding(0)));
        for _ in 0..HOLD {
            t.tick(&mut w, Input::bits(0), 0);
        }
        assert!(matches!(t.phase, Phase::Paused { .. }));
    }

    /// A passed beat never comes back, even after a retry.
    #[test]
    fn passed_prompt_never_returns() {
        let (mut w, mut t) = arena1();
        until_paused(&mut w, &mut t);
        t.tick(&mut w, Input::bits(B_LIGHT), B_LIGHT);
        let passed = t.passed.clone();
        let (mut w2, _) = arena1();
        let mut t2 = Tutorial::new(t.beats.clone(), Vec::new(), passed);
        for _ in 0..1500 {
            t2.tick(&mut w2, Input::bits(0), 0);
            assert_eq!(t2.phase, Phase::Off);
        }
    }

    /// Three wrong presses bring the line of help.
    #[test]
    fn three_wrong_presses_bring_help() {
        let (mut w, mut t) = arena1();
        until_paused(&mut w, &mut t);
        for _ in 0..HINT_WRONG {
            assert!(!t.hint());
            t.tick(&mut w, Input::bits(B_JUMP), B_JUMP);
            t.tick(&mut w, Input::bits(0), 0);
        }
        assert!(t.hint());
    }
}
