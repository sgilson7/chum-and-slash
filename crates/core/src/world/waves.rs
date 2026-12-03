//! T60 (act four, Part A): waves, and the hush's field.
//!
//! An arena's bodies may come in waves (ST-Q86 A): the next arrives
//! `waves.gap` ticks after the last body of the one before falls or is
//! spared, placed round the hero by its arena's offsets. A fight with one wave has none waiting, and this file does
//! nothing in it. The kneel needs nothing here: the last body still
//! fighting kneels, and while a wave fights it is the only one there.
//!
//! The hush has no attack. Its field slows the hero's sprint and Dash
//! Strike and halves the stagger other bodies in it take, until a thrown
//! body or a dive kick breaks it for a while.

use super::*;

impl World {
    /// The next wave arrives once every body of this one has fallen.
    pub(super) fn wave_step(&mut self) {
        if self.waves.is_empty() {
            return;
        }
        if self.enemies.iter().any(|e| e.state != State::Dead) {
            self.wave_wait = 0;
            return;
        }
        self.wave_wait += 1;
        if self.wave_wait < self.rules.waves.gap {
            return;
        }
        self.wave_wait = 0;
        let next = self.waves.remove(0);
        // round the hero, wherever the last wave left it, and inside the
        // floor; each body faces the hero
        let h = v3(self.hero.pos.x, 0, self.hero.pos.z);
        for (kind, x, z) in next {
            let mut at = h.add(v3(model::mm(x), 0, model::mm(z)));
            if at.len() > self.floor_radius {
                at = at.norm().scale(self.floor_radius);
            }
            let face = yaw_of(h.sub(at));
            let _ = self.spawn(&kind, at, face);
        }
        self.wave += 1;
        let n = self.wave.to_string();
        self.events.push(ev("wave", &n));
    }

    /// The field over `p`, if a hush's unbroken field covers it, other than
    /// the one `but` (a hush is not slowed by its own field).
    pub fn hush_field_at(&self, p: V3, but: Option<u32>) -> Option<&HushSpec> {
        self.enemies
            .iter()
            .filter(|e| e.state != State::Dead && !e.spent && e.field_broken == 0 && Some(e.id) != but)
            .filter_map(|e| e.spec(&self.rules).hush.as_ref().map(|h| (e, h)))
            .find(|(e, h)| e.pos.sub(p).len_xz() <= model::mm(h.field_mm))
            .map(|(_, h)| h)
    }

    /// A thrown body landing at `p`, or a dive kick striking there, breaks
    /// every field that covers it.
    pub(super) fn break_fields_at(&mut self, p: V3) {
        let rules = &self.rules;
        let mut broke = Vec::new();
        for e in self.enemies.iter_mut() {
            let Some(h) = rules.enemies[&e.kind].hush.as_ref() else {
                continue;
            };
            if e.state == State::Dead || e.pos.sub(p).len_xz() > model::mm(h.field_mm) {
                continue;
            }
            e.field_broken = h.broken_ticks;
            broke.push(e.id);
        }
        for id in broke {
            self.events.push(ev("field_broken", &id.to_string()));
        }
    }
}
