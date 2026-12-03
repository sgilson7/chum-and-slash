//! The fight: one tick of the hero, the enemies, their hits and what the
//! player sees, hears and feels of them (CS-1 to CS-9, M3).
//!
//! `World::tick` is the one function the page and the text harness both
//! call (M0.2). It returns the tick's events: sounds, rumbles, combos, and
//! the rest; `World::describe` says in words what each body did, for the
//! harness and its playtesters.
//!
//! Order within a tick: input and lock-on; the hero's moves and motion; the
//! enemies' intents (pilot) and motion; hits; stun, air and landing;
//! hit-stop, shake and the camera's knock wind down.

use crate::clip::{self, Clips, Player};
use crate::fx::{self, ONE};
use crate::geom::{facing, v3, V3};
use crate::model::{self, Model, Pose};
use crate::pilot::{self, Intent};
use crate::style::{HitKind, Style, StyleSpec};
use serde::Deserialize;
use std::collections::BTreeMap;

mod finish;
mod grab;
mod sling;
mod suplex;
mod waves;
pub use finish::{Finish, FinisherSpec};
pub use grab::{GrabSpec, Throw};
pub use sling::SlingSpec;
pub use suplex::{head_down, Suplex, SuplexSpec};

pub const COMBAT_JSON: &str = include_str!("../../../data/combat.json");

// ---------------------------------------------------------------- rules

#[derive(Debug, Clone, Deserialize)]
pub struct MoveSpec {
    pub press: String,
    /// T25: super armor: a hit while this move plays hurts but does not
    /// stop it
    #[serde(default)]
    pub armor: bool,
    /// T31: the parry: from the first to the last of these ticks a blow
    /// that reaches the hero is turned aside (`parried`)
    #[serde(default)]
    pub parry: Option<[u32; 2]>,
    /// T30, the kick: a hit breaks the enemy's lunge or cast; no hit lands
    /// on the hero for its first dodge_ticks; it carries the hero back_mm
    /// away (from its start on the ground, from the contact in the air);
    /// and in the air the contact lifts the hero hop_mm and gives back a
    /// jump
    #[serde(default)]
    pub disrupts: bool,
    #[serde(default)]
    pub dodge_ticks: u32,
    #[serde(default)]
    pub back_mm: i32,
    #[serde(default)]
    pub hop_mm: i32,
    /// T44: the Meteor Kick sends the body it strikes flying away, as a
    /// thrown body, at this speed
    #[serde(default)]
    pub send_mm_s: i32,
    /// T39: the dive kick: its speed along the dive and the least it
    /// points below level
    #[serde(default)]
    pub dive_mm_s: i32,
    #[serde(default)]
    pub dive_deg: i32,
    #[serde(default)]
    pub air: bool,
    #[serde(default)]
    pub ability: bool,
    pub damage: i32,
    pub hitstop: u32,
    pub push_mm: i32,
    pub reach_mm: i32,
    pub arc_deg: i32,
    pub stagger: i32,
    pub hit: String,
    #[serde(default)]
    pub launches: bool,
    #[serde(default)]
    pub stamina: i32,
    #[serde(default)]
    pub stuns: bool,
    /// the air launcher: a dive that drives the target down (T6)
    #[serde(default)]
    pub slams: bool,
    /// the target's shake: how many ticks and how far, mm (round 3)
    #[serde(default)]
    pub shake: u32,
    #[serde(default)]
    pub shake_mm: i32,
    /// the flinch layered over the target's clip, degrees (round 4)
    #[serde(default)]
    pub flinch_deg: i32,
    /// T13, the air extender: an air hit that lifts the target and the
    /// hero this far again, and starts the air string over
    #[serde(default)]
    pub lift_mm: i32,
    /// T70, the Geyser: a launcher that lifts its body this many of the
    /// hero's jumps (`hero.jump_mm`) instead of `stun.launch_mm`
    #[serde(default)]
    pub launch_jumps: i32,
    /// T68, the Waterspout: a dive kick that hurls the airborne body it
    /// strikes down at the nearest other body (`grab.sling`, sling.rs)
    #[serde(default)]
    pub sling: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ComboSpec {
    pub buffer: u32,
    pub reset: u32,
    pub recovery: u32,
    pub cap_light: u32,
    pub cap_heavy: u32,
    pub cap_total: u32,
    /// T18: ticks the hero glows after a finished named string
    pub glow: u32,
    pub glow_rgb: [i32; 3],
    /// T18: ticks the finished string's name stays at the top of the screen
    pub banner: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NamedCombo {
    pub name: String,
    pub presses: Vec<String>,
    /// T18: the moves the string's second-to-last and last presses play
    /// instead of their usual ones (T13 had only the last)
    #[serde(default)]
    pub finishers: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StaminaSpec {
    pub max: i32,
    pub sprint_per_tick: i32,
    pub regen_per_tick: i32,
    pub regen_delay: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StunSpec {
    pub window: u32,
    pub tail: u32,
    pub air_float: u32,
    pub air_gravity_pct: i32,
    pub launch_mm: i32,
    pub landed: u32,
    /// T21: ticks on the ground after a launch before the body can be
    /// launched again (the timer holds while it is in the air)
    pub relaunch: u32,
}

/// T25: the hero's reactions to a hit, by weight.
#[derive(Debug, Clone, Deserialize)]
pub struct HurtKind {
    /// ticks the hero cannot act
    pub stun: u32,
    /// how far the hit pushes the hero back
    pub push_mm: i32,
    pub clip: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HurtSpec {
    pub light: HurtKind,
    pub heavy: HurtKind,
    pub down: HurtKind,
    pub push_ticks: u32,
    pub hitstop: u32,
    /// ticks after a stagger ends in which hits do not stagger again
    pub grace: u32,
    /// super armor: the hit-stop it takes and the flash it shows
    pub armor_hitstop: u32,
    pub armor_flash: u32,
    pub armor_rgb: [i32; 3],
}

impl HurtSpec {
    pub fn kind(&self, weight: &str) -> &HurtKind {
        match weight {
            "heavy" => &self.heavy,
            "down" => &self.down,
            _ => &self.light,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct HeroSpec {
    pub run_mm_s: i32,
    pub sprint_mm_s: i32,
    pub jump_mm: i32,
    pub gravity_mm_s2: i32,
    pub radius_mm: i32,
    pub lock_range_mm: i32,
    pub snap_mm: i32,
    pub health: i32,
    pub turn_deg: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EnemySpec {
    pub model: String,
    /// T25: how hard its attack lands on the hero: "light", "heavy" or
    /// "down" (a knockdown); light when unnamed
    #[serde(default)]
    pub hit: String,
    /// T30: how fast it moves and leaps, and how long it rests after a
    /// leap, in percent of a dog's (100 when unsaid)
    #[serde(default)]
    pub speed_pct: i32,
    #[serde(default)]
    pub rest_pct: i32,
    pub scale_pct: i32,
    pub health: i32,
    pub poise: i32,
    pub radius_mm: i32,
    pub push_pct: i32,
    pub bite: i32,
    pub attacks: bool,
    #[serde(default)]
    pub dies_on_combo: Option<String>,
    #[serde(default)]
    pub injured: bool,
    /// a caster's bolts (T7); none for a dog that bites
    #[serde(default)]
    pub cast: Option<CastSpec>,
    /// colours of the shared dog model this kind wears instead, by name
    #[serde(default)]
    pub recolour: BTreeMap<String, [i32; 3]>,
    /// T10, T11: a guard that only a string breaks. Each hit adds its
    /// move's stagger to the body's strain; at `guard` the guard breaks and
    /// it is stunned. Strain clears after `guard_reset` ticks without a
    /// hit. Zero: no guard (the dogs' rule, `poise`, holds).
    #[serde(default)]
    pub guard: i32,
    #[serde(default)]
    pub guard_reset: u32,
    /// T31: it catches any launcher on the ground (the beast): only a throw
    /// puts it in the air
    #[serde(default)]
    pub parries_launcher: bool,
    /// T33: its lunge is a chain of strikes: a parry does not end it, and
    /// parrying every strike in a row breaks it open (stunned)
    #[serde(default)]
    pub chain: bool,
    /// T36: beaten, it is not killed but kneels spent, until the hero walks
    /// up and grabs it to play this finisher (`data/finisher.json`)
    #[serde(default)]
    pub finisher: String,
    /// T33: stances it holds in turn, each `stance_ticks` long; a move
    /// pressed with the button a stance reflects does not land, and the
    /// hero reels from it and takes `reflect_damage`
    #[serde(default)]
    pub stances: Vec<StanceSpec>,
    #[serde(default)]
    pub stance_ticks: u32,
    #[serde(default)]
    pub reflect_damage: i32,
    /// T44: it swims under the ground (no hit lands, no lock takes it) and
    /// leaps out at the hero
    #[serde(default)]
    pub burrows: Option<BurrowSpec>,
    /// T60 (act four): it flies, hovering out of a ground string's reach
    /// and swooping to bite (the drifter)
    #[serde(default)]
    pub flies: Option<FlySpec>,
    /// T60: it has no attack; its field slows the hero's sprint and Dash
    /// Strike and halves the stagger other bodies in it take (the hush)
    #[serde(default)]
    pub hush: Option<HushSpec>,
    /// T60: beaten, it does not die or kneel but goes under, and the next
    /// wave comes (the swarm's mother between her phases)
    #[serde(default)]
    pub retreats: bool,
    /// T60: its guard takes strain only from the hero's air moves (the
    /// swarm's mother reared up); ground hits only shake it
    #[serde(default)]
    pub air_guard: bool,
    /// T60: how far it leans back, reared up, while it fights (degrees)
    #[serde(default)]
    pub rear_deg: i32,
}

/// T60: a flier's habits. It hangs `hover_mm` up and rises or sinks there
/// at `rise_mm_s`. Its lunge is a swoop: `swoop` keys `[tick, mm]` how far
/// below the hover it is through the lunge clip, low enough to bite at the
/// clip's hit window, moving there at most `swoop_mm_s`. It bites only within `bite_mm` of the hero's height.
/// Any hit while it is off the ground drops it: it falls and lies stunned
/// `grounded_ticks`, then rises again. Dying or kneeling in the air, it
/// sinks at `fall_mm_s`.
#[derive(Debug, Clone, Deserialize)]
pub struct FlySpec {
    pub hover_mm: i32,
    pub rise_mm_s: i32,
    pub fall_mm_s: i32,
    pub swoop: Vec<[i32; 2]>,
    pub bite_mm: i32,
    pub grounded_ticks: u32,
    pub swoop_mm_s: i32,
}

impl FlySpec {
    /// How far below its hover the swoop has it at lunge tick `t` (mm),
    /// straight between keys.
    pub fn dip_at(&self, t: u32) -> i32 {
        let t = t as i32;
        let Some(first) = self.swoop.first() else {
            return 0;
        };
        if t <= first[0] {
            return first[1];
        }
        for w in self.swoop.windows(2) {
            let (a, b) = (w[0], w[1]);
            if t <= b[0] {
                return a[1] + (b[1] - a[1]) * (t - a[0]) / (b[0] - a[0]).max(1);
            }
        }
        self.swoop[self.swoop.len() - 1][1]
    }
}

/// T60: the hush's field: `field_mm` round it, the hero's sprint and Dash
/// Strike at `slow_pct` of their speed inside it, other bodies inside it
/// taking `stagger_pct` of a move's stagger. A thrown body landing in it
/// (or flying into the hush) or a dive kick striking in it breaks it for
/// `broken_ticks`, while the hush cannot flee. It runs at `flee_mm_s`.
/// The page draws it from `rgb`, `tint_pct` and `ring_mm` (presentation).
#[derive(Debug, Clone, Deserialize)]
pub struct HushSpec {
    pub field_mm: i32,
    pub broken_ticks: u32,
    pub slow_pct: i32,
    pub stagger_pct: i32,
    pub flee_mm_s: i32,
    pub rgb: [i32; 3],
    pub tint_pct: i32,
    pub ring_mm: i32,
}

/// T44: the burrower's habits. It stays under at least `min_under` ticks,
/// swims at `swim_mm_s` toward the hero, and leaps when within `erupt_mm`
/// or after `under_ticks`: up `leap_mm`, at the hero, biting if it reaches.
/// A hit in the air breaks its guard at once, and air hits deal
/// `air_damage_pct` of the move's damage (others take 150).
#[derive(Debug, Clone, Deserialize)]
pub struct BurrowSpec {
    pub under_ticks: u32,
    pub min_under: u32,
    pub swim_mm_s: i32,
    pub erupt_mm: i32,
    pub leap_mm: i32,
    pub leap_ticks: u32,
    pub air_damage_pct: i32,
}

/// T33: a stance: the press it reflects ("light", "heavy" or "launcher"),
/// the mark that shows it ("dots", "smoke" or "embers") and its colour.
#[derive(Debug, Clone, Deserialize)]
pub struct StanceSpec {
    pub reflects: String,
    pub mark: String,
    pub rgb: [i32; 3],
}

/// T31: what a parry does. The hero's turns the blow aside: the enemy's
/// guard takes `strain` (a body with no guard is stunned), its lunge ends,
/// it stops `enemy_hitstop` ticks and, if its guard holds, staggers back
/// for `hold` ticks and waits `rest` before its next leap; the hero stops
/// `hitstop` ticks, flashes `rgb` for `flash` ticks and ripostes. The
/// beast's catches a launcher: the hero reels as from a heavy hit, and the
/// beast holds its catch `catch_hold` ticks, then may strike at once.
#[derive(Debug, Clone, Deserialize)]
pub struct ParrySpec {
    pub strain: i32,
    pub hitstop: u32,
    pub enemy_hitstop: u32,
    pub hold: u32,
    pub rest: u32,
    pub flash: u32,
    pub rgb: [i32; 3],
    pub catch_hold: u32,
}

/// A caster's bolt and its pace (T7): it spits a bolt from its mouth at
/// the hero's chest, rests `gap` ticks between bolts, and runs at
/// `flee_mm_s` when the hero comes close.
#[derive(Debug, Clone, Deserialize)]
pub struct CastSpec {
    pub damage: i32,
    pub speed_mm_s: i32,
    pub radius_mm: i32,
    pub life: u32,
    pub gap: u32,
    pub flee_mm_s: i32,
    pub mouth_up_mm: i32,
    pub mouth_ahead_mm: i32,
    /// the hero's body, for a bolt's hit: this tall from the feet
    pub body_mm: i32,
    pub rgb: [i32; 3],
}

/// Where a caster's bolt leaves and its charge glows: ahead of and above
/// its feet, by its size (T7).
pub fn mouth(c: &CastSpec, at: V3, yaw: i32, scale: i32) -> V3 {
    let up = fx::mul(model::mm(c.mouth_up_mm), scale);
    let ahead = fx::mul(model::mm(c.mouth_ahead_mm), scale);
    at.add(v3(0, up, 0)).add(facing(yaw, 0).scale(ahead))
}

/// A bolt in flight (T7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bolt {
    pub pos: V3,
    pub prev_pos: V3,
    pub vel: V3,
    pub life: u32,
    pub damage: i32,
    pub radius: i32,
    pub body: i32,
    pub rgb: [i32; 3],
}

#[derive(Debug, Clone, Deserialize)]
pub struct AirSpec {
    pub slam_mm_s: i32,
    pub slam_landed: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    pub hurt: HurtSpec,
    pub moves: BTreeMap<String, MoveSpec>,
    pub air: AirSpec,
    pub combo: ComboSpec,
    pub combos: Vec<NamedCombo>,
    pub hitstop_cap: u32,
    pub stamina: StaminaSpec,
    pub stun: StunSpec,
    pub hero: HeroSpec,
    pub push_ticks: u32,
    /// ticks without camera input before lock-on steers the camera (T1)
    pub camera_follow_after: u32,
    pub flinch_fade: u32,
    pub enemies: BTreeMap<String, EnemySpec>,
    /// T19: grabs and throws
    pub grab: GrabSpec,
    /// T31: the parry
    pub parry: ParrySpec,
    /// T41: the spare (kit step 5, ST-Q72 A)
    pub spare: SpareSpec,
    /// T44: the air strings: presses this airtime ends with, then the kick
    /// (L1 + B) or the grab, which plays `finisher` instead
    #[serde(default)]
    pub air_combos: Vec<AirCombo>,
    /// T51 (CS-Q43, CS-Q44): weapons besides the tool, each earned at an
    /// ending
    #[serde(default)]
    pub weapons: BTreeMap<String, WeaponSpec>,
    /// T51 (CS-Q42): the hero's skins, each earned at an ending
    #[serde(default)]
    pub skins: Vec<SkinSpec>,
    /// T54: how high above its feet each body's blow reaches (mm, by model,
    /// grown with its scale). A hero higher than that in the air is over
    /// the blow: it misses. A model not listed reaches any height.
    #[serde(default)]
    pub reach_up_mm: BTreeMap<String, i32>,
    /// T60: how waves follow one another
    pub waves: WaveSpec,
}

/// T51: a weapon the hero can hold instead of the tool. Its model is
/// `weapon_<name>` in models.json. Every move it makes is the tool's move
/// with its damage, stagger and reach scaled; its named strings replace the
/// tool's; and the last enemy kneels to be spared once its health is at or
/// under `kneel_pct` of its full health, not only when it runs out.
#[derive(Debug, Clone, Deserialize)]
pub struct WeaponSpec {
    /// the ending that earns it (an act-three route's id)
    pub ending: String,
    pub damage_pct: i32,
    pub stagger_pct: i32,
    pub reach_pct: i32,
    pub kneel_pct: i32,
    pub combos: Vec<NamedCombo>,
}

/// T51: a skin, the model `hero_<id>`, earned at `ending`. T78: a skin
/// with a `link` is no ending's: it is open from the start on the game
/// loaded by that link (`?for=<link>`) and on no other, where the picker
/// doesn't show it; `scale_pct` draws the hero that much bigger (100 when
/// left out), and the fight is the same.
#[derive(Debug, Clone, Deserialize)]
pub struct SkinSpec {
    pub id: String,
    #[serde(default)]
    pub ending: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub scale_pct: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AirCombo {
    pub name: String,
    pub presses: Vec<String>,
    pub end: String,
    pub finisher: String,
}

/// T41: the last enemy still fighting kneels instead of dying (in the
/// arenas, not the drills or the sandbox). The hero spares it by staying
/// more than `distance_mm` away for `ticks` ticks; it then limps off at
/// `limp_mm_s`. The next hit that connects finishes it.
#[derive(Debug, Clone, Deserialize)]
pub struct SpareSpec {
    pub distance_mm: i32,
    pub ticks: u32,
    pub limp_mm_s: i32,
}

impl Rules {
    pub fn shipped() -> Rules {
        serde_json::from_str(COMBAT_JSON).expect("combat.json is checked by its test")
    }
}

/// T69, T70: a string whose first press is an ability (the Dash Strike or
/// the Whirlwind Strike, by its move's name), not a button.
pub fn opens_with_ability(k: &NamedCombo) -> bool {
    k.presses
        .first()
        .is_some_and(|p| !matches!(p.as_str(), "light" | "heavy" | "launcher"))
}

/// Gravity per tick², from mm/s² (60 ticks a second).
pub fn per_tick2(mm_s2: i32) -> i32 {
    model::mm(mm_s2) / 3600
}

/// Speed per tick, from mm/s.
pub fn per_tick(mm_s: i32) -> i32 {
    model::mm(mm_s) / 60
}

/// The upward speed that rises `h` under gravity `g` (both Q16, per tick).
pub fn rise_speed(g: i32, h: i32) -> i32 {
    fx::sqrt(2 * fx::mul(g, h))
}

// ---------------------------------------------------------------- input

pub const B_LIGHT: u32 = 1;
pub const B_HEAVY: u32 = 2;
pub const B_LAUNCH: u32 = 4;
pub const B_JUMP: u32 = 8;
/// held: the ability modifier (L1 / LB / Q)
pub const B_MOD: u32 = 16;
pub const B_LOCK: u32 = 32;
pub const B_SPRINT: u32 = 64;
pub const B_SKIP: u32 = 128;
pub const B_FWD: u32 = 256;
pub const B_BACK: u32 = 512;
pub const B_LEFT: u32 = 1024;
pub const B_RIGHT: u32 = 2048;
/// Tab: lock on, or move the lock to the next target (T5)
pub const B_CYCLE: u32 = 4096;
/// T20: the d-pad's left and up move the lock the other way round
pub const B_CYCLE_BACK: u32 = 8192;
/// T19: LT / L2 grabs a stunned enemy (Q tapped on its own does too)
pub const B_GRAB: u32 = 16384;
/// T31: LT / L2 (F on the keyboard) parries
pub const B_PARRY: u32 = 32768;

/// One tick's input: buttons held, a stick (Q16, overrides the keys when
/// it is pushed), and how far the camera was turned.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Input {
    pub bits: u32,
    pub stick_x: i32,
    pub stick_z: i32,
    pub look_yaw: i32,
    pub look_pitch: i32,
}

impl Input {
    pub fn bits(bits: u32) -> Input {
        Input {
            bits,
            ..Input::default()
        }
    }
}

// ---------------------------------------------------------------- events

/// Something the page plays or the harness reports. `a` and `b` carry a
/// sound's playback rate and gain (Q16), so the page does no maths (D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub kind: &'static str,
    pub name: String,
    pub a: i32,
    pub b: i32,
}

fn ev(kind: &'static str, name: &str) -> Event {
    Event {
        kind,
        name: name.to_string(),
        a: ONE,
        b: ONE,
    }
}

/// Playback rates one semitone apart, from -3 to +8, as Q16:
/// round(65536 × 2^(s/12)), worked out once by hand so the core needs no
/// power function.
pub const SEMITONES: [i32; 12] = [
    55109, 58386, 61858, 65536, 69433, 73562, 77936, 82570, 87480, 92682, 98193, 104032,
];

pub fn semitone(s: i32) -> i32 {
    SEMITONES[(s + 3).clamp(0, 11) as usize]
}

/// A small hash for variation, so the core needs no random device.
pub fn mix(a: u32, b: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^ (x >> 12)
}

/// How strong each rumble is, so a weaker one never cuts a stronger one
/// short (controllers review).
pub fn rumble_rank(name: &str) -> (u32, u32) {
    match name {
        "light_hit" => (1, 4),
        "whirl_hit" => (2, 9),
        "heavy_hit" => (2, 7),
        "launcher_hit" => (3, 14),
        "hurt" => (2, 10),
        "parry" => (3, 10),
        "fin_clash" => (4, 18),
        "fin_slice" => (4, 27),
        _ => (0, 0),
    }
}

// ---------------------------------------------------------------- bodies

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    Stunned,
    Airborne,
    Down,
    Dead,
}

impl State {
    pub fn name(self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Stunned => "stunned",
            State::Airborne => "airborne",
            State::Down => "down",
            State::Dead => "dead",
        }
    }
}

/// A move in progress.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Act {
    pub name: String,
    pub serial: u32,
    pub hit: Vec<u32>,
    pub capped: bool,
    pub ends_string: bool,
    /// extra forward per tick while closing on a locked target (Q16)
    pub snap: i32,
    pub snap_ticks: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Combo {
    pub presses: Vec<String>,
    pub light_run: u32,
    pub heavy_run: u32,
    pub recovery: u32,
    pub buffer: Option<(String, u32)>,
    pub since_end: u32,
    /// T69, T70: the presses so far of a string that starts with an
    /// ability (the Comet, the Geyser), abilities by their move's name;
    /// empty unless they begin such a string
    pub opened: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Hero {
    pub pos: V3,
    pub vel: V3,
    pub yaw: i32,
    pub grounded: bool,
    pub anim: Player,
    pub prev_pose: Pose,
    pub prev_pos: V3,
    pub prev_yaw: i32,
    pub hitstop: u32,
    pub stamina: i32,
    pub rested: u32,
    pub health: i32,
    pub combo: Combo,
    pub act: Option<Act>,
    pub lock: Option<u32>,
    pub lock_on: bool,
    pub sprinting: bool,
    pub prev_bits: u32,
    /// a jump pressed too early waits like any press (round 1, R2.3)
    pub jump_buffer: Option<u32>,
    /// T6: air hits in a row this airtime; while it is above 0 the next
    /// air press opens the next air move and the hero hangs in the air
    pub air_chain: u32,
    /// air moves started in this air string, to pick the next one
    pub air_count: u32,
    /// the latest air move has landed on an airborne enemy
    pub air_open: bool,
    /// T13: the air extender has been used this airtime
    pub lifted: bool,
    /// T30: jumps left in the air: an air kick gives one back
    pub air_jumps: u32,
    /// T39: the dive kick's line, and whether it struck this airtime (an
    /// air kick after it gives back the Updraft)
    pub dive_dir: V3,
    pub dive_hit: bool,
    /// T44: this airtime's presses, for the air strings: "light", "heavy",
    /// "lift" (the Updraft)
    pub air_presses: Vec<String>,
    /// T18: ticks left of the glow after a finished named string
    pub glow: u32,
    /// T25: ticks of hit stun left, the push it carries, whether it is a
    /// knockdown (no hit lands while down), and the super armor's flash
    pub stagger: u32,
    pub knock: V3,
    pub knock_ticks: u32,
    pub down: bool,
    pub armor_flash: u32,
    /// T31: a parry that landed: the gold flash's ticks left
    pub parry_flash: u32,
    /// T25: ticks after a stagger in which a hit hurts but does not stagger
    /// again, so no pack can keep the hero reeling
    pub grace: u32,
    /// T18: the latest finished named string, the ticks its banner has
    /// left, and a count that tells the page a new one from the last
    pub finished: Option<String>,
    pub banner: u32,
    pub finished_count: u32,
    /// T19: the body held, ticks it has been held, ticks of a throw left,
    /// and the modifier's ticks down and whether an attack came with it
    pub held: Option<u32>,
    pub held_for: u32,
    pub busy: u32,
    pub mod_for: u32,
    pub mod_used: bool,
    /// T56: the whole body's pitch about the hips (a turn is `fx::TURN`;
    /// the air suplex's somersault), now and at the last tick
    pub tilt: i32,
    pub prev_tilt: i32,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub id: u32,
    pub kind: String,
    /// the skeleton it wears; its clips are named `<model>_<role>`
    pub model: String,
    pub pos: V3,
    pub vel: V3,
    pub yaw: i32,
    pub state: State,
    pub stun: u32,
    pub health: i32,
    pub anim: Player,
    pub prev_pose: Pose,
    pub prev_pos: V3,
    pub prev_yaw: i32,
    pub hitstop: u32,
    pub shake: u32,
    pub shake_mm: i32,
    /// the flinch: its size in degrees and the ticks of fade left
    pub flinch_deg: i32,
    pub flinch_left: u32,
    pub float: u32,
    pub knock: V3,
    pub knock_ticks: u32,
    /// the tick-count left in the current lunge's bite, and whether it bit
    pub lunge: u32,
    pub bit: bool,
    pub brain: pilot::Brain,
    /// stunned by the hero's current string (its stun ends with the string)
    pub in_string: bool,
    /// driven down by a slam: it lies down longer when it lands (T6)
    pub slammed: bool,
    pub dead_for: u32,
    /// the last move that hit it, for the harness
    pub reaction: &'static str,
    /// stagger taken toward breaking its guard, and ticks since the last hit
    pub strain: i32,
    pub strain_age: u32,
    /// T19: in the air from a throw, and the bodies it has struck
    pub thrown: Option<Throw>,
    pub thrown_hit: Vec<u32>,
    /// T21: ticks left before a launch lifts this body again
    pub lift_wait: u32,
    /// T68: ticks left before each throw (by its name) may be used on this
    /// body again (`grab.lockout`)
    pub locked: BTreeMap<String, u32>,
    /// T31: ticks a parry's recoil (or the beast's catch) plays before its
    /// tree moves it again, and the hit windows of its lunge already struck
    pub hold: u32,
    pub struck: u32,
    /// T33: its stance (an index into its kind's), ticks in it, and the
    /// strikes of its chain parried in a row
    pub stance: usize,
    pub stance_t: u32,
    pub chained: u32,
    /// T36: beaten and kneeling, waiting for its finisher; and ticks since
    /// the finisher cut it in two (0: whole)
    pub spent: bool,
    pub split: u32,
    /// T41: kneeling to be spared (spent with no finisher), ticks the hero
    /// has stayed away, and spared (limping off, counted as cleared)
    pub mercy: bool,
    pub spare_t: u32,
    pub spared: bool,
    /// T44: ticks under the ground left (0: up), and in its leap, unhit
    pub under: u32,
    pub leapt: bool,
    /// T56: the whole body's pitch about its hips (head down in the air
    /// suplex), now and at the last tick
    pub tilt: i32,
    pub prev_tilt: i32,
    /// T60: a flier knocked out of the air, falling to lie stunned; and a
    /// hush's field, broken for this many ticks more
    pub dropped: bool,
    pub field_broken: u32,
}

impl Enemy {
    /// The pose to draw: the clip's, with the hit's flinch layered on top
    /// (round 4): the chest and neck bend back and the hips pitch up by the
    /// move's size, fading to nothing over `flinch_fade` ticks.
    pub fn pose_now(&self, clips: &Clips, model: &Model, fade: u32) -> Pose {
        let mut p = self.anim.pose(clips, model);
        if self.flinch_left == 0 || fade == 0 {
            return p;
        }
        let k = fx::deg(self.flinch_deg) * self.flinch_left as i32 / fade as i32;
        for (name, sign) in [("chest", -1), ("neck", -1), ("hips", 1)] {
            if let Some(j) = model.joint(name) {
                p[j][0] += sign * k;
            }
        }
        p
    }

    pub fn spec<'a>(&self, r: &'a Rules) -> &'a EnemySpec {
        &r.enemies[&self.kind]
    }

    pub fn scale(&self, r: &Rules) -> i32 {
        self.spec(r).scale_pct * ONE / 100
    }

    pub fn radius(&self, r: &Rules) -> i32 {
        model::mm(self.spec(r).radius_mm)
    }

    pub fn stunned_like(&self) -> bool {
        matches!(self.state, State::Stunned | State::Down)
    }

    /// The clip this body plays for a role ("idle", "lunge", "hurt"): each
    /// skeleton has its own set (T10, T11).
    pub fn clip(&self, role: &str) -> String {
        format!("{}_{}", self.model, role)
    }

    /// Whether the clip playing is this role's.
    pub fn doing(&self, role: &str) -> bool {
        crate::clip::enemy_role(&self.anim.clip) == Some(role)
    }
}

/// The camera's knock: Chumworld Arena's `feel::ring` (CS-Q22, MIT): each
/// tick it swings back through the middle and keeps 55% of itself, and
/// under 1/2000 of a metre it is nothing, so a still view draws the same
/// pixels.
pub const RING_PCT: i32 = 55;
pub const QUIET: i32 = ONE / 2000;
pub const KNOCK_MAX: i32 = ONE * 5 / 100;

pub fn ring(k: V3) -> V3 {
    let n = v3(
        -k.x * RING_PCT / 100,
        -k.y * RING_PCT / 100,
        -k.z * RING_PCT / 100,
    );
    if n.len() < QUIET {
        V3::ZERO
    } else {
        n
    }
}

#[derive(Debug, Clone)]
pub struct World {
    pub rules: Rules,
    pub clips: Clips,
    pub models: BTreeMap<String, Model>,
    pub tick: u32,
    pub hero: Hero,
    pub enemies: Vec<Enemy>,
    pub next_id: u32,
    pub serial: u32,
    pub cam_yaw: i32,
    pub cam_pitch: i32,
    pub knock: V3,
    pub prev_knock: V3,
    /// the arena's floor: a disc of this radius around the origin
    pub floor_radius: i32,
    /// game speed (Q16): the tutorial slows it; 0 is paused
    pub speed: i32,
    pub speed_acc: i32,
    /// ticks since the player last turned the camera (T1)
    pub look_idle: u32,
    pub rumble_until: u32,
    pub rumble_rank: u32,
    /// the pack's attack tokens (M4.4)
    pub pack: pilot::Pack,
    pub bolts: Vec<Bolt>,
    /// T6: this fight's style
    pub style_rules: StyleSpec,
    pub style: Style,
    pub events: Vec<Event>,
    /// T36: the finishers, the one playing, and the white flash's ticks left
    pub finishers: BTreeMap<String, FinisherSpec>,
    pub finish: Option<Finish>,
    pub flash: u32,
    pub flash_len: u32,
    /// T56: the air suplex's flight, while it plays
    pub suplex: Option<Suplex>,
    /// T41: the last enemy kneels to be spared (the arenas; not the drills
    /// or the sandbox)
    pub spare_on: bool,
    /// T51: the weapon in hand ("" is the tool), and the share of its full
    /// health at which the last enemy kneels (0: only when it runs out)
    pub weapon: String,
    pub kneel_pct: i32,
    /// T78: how big the hero is drawn (Q16; ONE is the hero's size), from
    /// the skin worn. Only the drawing grows: reach and hits are the tool's
    pub hero_scale: i32,
    /// T60 (act four, ST-Q86 A): the waves still to come, each a list of
    /// (kind, x mm, z mm); the waves this fight has in all and the ones
    /// that have come; and ticks since the last body of a wave fell
    pub waves: Vec<Vec<(String, i32, i32)>>,
    pub waves_total: u32,
    pub wave: u32,
    pub wave_wait: u32,
}

/// T60: the ticks between the last body of a wave falling (or being
/// spared) and the next wave arriving.
#[derive(Debug, Clone, Deserialize)]
pub struct WaveSpec {
    pub gap: u32,
    /// how the swarm's mother is drawn going under: she sinks this fast
    /// for this many ticks, then is not drawn (presentation)
    pub retreat_sink_mm_s: i32,
    pub retreat_ticks: u32,
}

impl World {
    /// T51: dress the hero in `skin` and arm him with `weapon` ("" for the
    /// hero's own look and the tool, or a name the rules don't know). The
    /// moves and strings start again from the tool's, then take the
    /// weapon's scaling and its strings.
    pub fn dress(&mut self, skin: &str, weapon: &str) {
        let shipped = Rules::shipped();
        let models = model::shipped();
        self.models
            .insert("hero".into(), model::dressed(&models, skin, weapon));
        self.rules.moves = shipped.moves;
        self.rules.combos = shipped.combos;
        self.weapon = String::new();
        self.kneel_pct = 0;
        self.hero_scale = shipped
            .skins
            .iter()
            .find(|k| k.id == skin && k.scale_pct > 0)
            .map_or(ONE, |k| ONE * k.scale_pct / 100);
        if let Some(w) = shipped.weapons.get(weapon) {
            for m in self.rules.moves.values_mut() {
                m.damage = (m.damage * w.damage_pct / 100).max(1);
                m.stagger = m.stagger * w.stagger_pct / 100;
                m.reach_mm = m.reach_mm * w.reach_pct / 100;
            }
            self.rules.combos = w.combos.clone();
            self.weapon = weapon.to_string();
            self.kneel_pct = w.kneel_pct;
        }
    }

    pub fn new() -> World {
        let rules = Rules::shipped();
        let clips = clip::shipped();
        let models = model::shipped();
        let hero_model = &models["hero"];
        let stamina = rules.stamina.max;
        let health = rules.hero.health;
        let rest = hero_model.rest();
        World {
            hero: Hero {
                pos: V3::ZERO,
                vel: V3::ZERO,
                yaw: 0,
                grounded: true,
                anim: Player::new("idle"),
                prev_pose: rest,
                prev_pos: V3::ZERO,
                prev_yaw: 0,
                hitstop: 0,
                stamina,
                rested: 0,
                health,
                combo: Combo::default(),
                act: None,
                lock: None,
                lock_on: true,
                sprinting: false,
                prev_bits: 0,
                jump_buffer: None,
                air_chain: 0,
                air_count: 0,
                air_open: false,
                lifted: false,
                air_jumps: 0,
                dive_dir: V3::ZERO,
                dive_hit: false,
                air_presses: Vec::new(),
                glow: 0,
                stagger: 0,
                knock: V3::ZERO,
                knock_ticks: 0,
                down: false,
                armor_flash: 0,
                parry_flash: 0,
                grace: 0,
                finished: None,
                banner: 0,
                finished_count: 0,
                held: None,
                held_for: 0,
                busy: 0,
                mod_for: 0,
                mod_used: false,
                tilt: 0,
                prev_tilt: 0,
            },
            rules,
            clips,
            models,
            tick: 0,
            enemies: Vec::new(),
            next_id: 1,
            serial: 0,
            cam_yaw: 0,
            cam_pitch: -fx::deg(6),
            knock: V3::ZERO,
            prev_knock: V3::ZERO,
            floor_radius: fx::int(24),
            speed: ONE,
            speed_acc: 0,
            look_idle: u32::MAX / 2,
            rumble_until: 0,
            rumble_rank: 0,
            pack: pilot::Pack::default(),
            bolts: Vec::new(),
            style_rules: StyleSpec::shipped(),
            style: Style::default(),
            events: Vec::new(),
            finishers: finish::shipped(),
            finish: None,
            flash: 0,
            flash_len: 0,
            suplex: None,
            spare_on: false,
            weapon: String::new(),
            kneel_pct: 0,
            hero_scale: ONE,
            waves: Vec::new(),
            waves_total: 1,
            wave: 1,
            wave_wait: 0,
        }
    }

    pub fn spawn(&mut self, kind: &str, at: V3, yaw: i32) -> Result<u32, String> {
        let spec = self
            .rules
            .enemies
            .get(kind)
            .ok_or(format!("no enemy called {kind}"))?;
        let model = &self.models[&spec.model];
        let id = self.next_id;
        self.next_id += 1;
        let injured = spec.injured;
        self.enemies.push(Enemy {
            id,
            kind: kind.to_string(),
            model: spec.model.clone(),
            pos: at,
            vel: V3::ZERO,
            yaw,
            // a badly injured dog lies stunned for good: it never gets up,
            // and the launcher can lift it (cue 79; round 1, R2.5)
            state: if injured { State::Stunned } else { State::Idle },
            stun: if injured { u32::MAX / 2 } else { 0 },
            health: spec.health,
            anim: Player::new(&format!(
                "{}_{}",
                spec.model,
                if injured { "injured" } else { "idle" }
            )),
            prev_pose: model.rest(),
            prev_pos: at,
            prev_yaw: yaw,
            hitstop: 0,
            shake: 0,
            shake_mm: 0,
            flinch_deg: 0,
            flinch_left: 0,
            float: 0,
            knock: V3::ZERO,
            knock_ticks: 0,
            lunge: 0,
            bit: false,
            brain: pilot::Brain::for_kind(kind),
            in_string: false,
            slammed: false,
            dead_for: 0,
            reaction: "",
            strain: 0,
            strain_age: 0,
            thrown: None,
            thrown_hit: Vec::new(),
            lift_wait: 0,
            locked: BTreeMap::new(),
            hold: 0,
            struck: 0,
            stance: 0,
            stance_t: 0,
            chained: 0,
            spent: false,
            split: 0,
            mercy: false,
            spare_t: 0,
            spared: false,
            tilt: 0,
            prev_tilt: 0,
            // T44: burrowers spawned together surface in turn, not at once
            under: spec.burrows.as_ref().map_or(0, |b| b.under_ticks + (id % 4) * 50),
            leapt: false,
            dropped: false,
            field_broken: 0,
        });
        // T60: a flier arrives at its hover
        if let Some(f) = &self.rules.enemies[kind].flies {
            let e = self.enemies.last_mut().expect("just pushed");
            e.pos.y = model::mm(f.hover_mm);
            e.prev_pos = e.pos;
        }
        Ok(id)
    }

    pub fn enemy(&self, id: u32) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.id == id)
    }

    fn gravity(&self) -> i32 {
        per_tick2(self.rules.hero.gravity_mm_s2)
    }

    fn rumble(&mut self, name: &str) {
        let (rank, ticks) = rumble_rank(name);
        if self.tick < self.rumble_until && rank < self.rumble_rank {
            return;
        }
        self.rumble_rank = rank;
        self.rumble_until = self.tick + ticks;
        self.events.push(ev("rumble", name));
    }

    fn sound(&mut self, name: &str, semis: i32, salt: u32) {
        // ±1 semitone and a little gain, from a hash of the tick (sound review)
        let h = mix(self.tick, salt);
        let var = (h % 3) as i32 - 1;
        let gain = ONE - (((h >> 4) % 13) as i32) * ONE / 100;
        self.events.push(Event {
            kind: "sound",
            name: name.to_string(),
            a: semitone(semis + var),
            b: gain,
        });
    }

    // ------------------------------------------------------------ the tick

    /// One tick. Game speed below one (the tutorial's slow-down) runs the
    /// world on some ticks only; at zero it is paused, and only the input
    /// the tutorial waits for gets through (tutorial.rs).
    pub fn tick(&mut self, input: Input) -> Vec<Event> {
        self.events.clear();
        self.speed_acc += self.speed;
        if self.speed_acc < ONE {
            self.hero.prev_bits &= input.bits;
            return std::mem::take(&mut self.events);
        }
        self.speed_acc -= ONE;
        self.step(input);
        std::mem::take(&mut self.events)
    }

    fn step(&mut self, input: Input) {
        self.tick += 1;
        self.keep_previous();
        let pressed = input.bits & !self.hero.prev_bits;
        let released = self.hero.prev_bits & !input.bits;
        self.hero.prev_bits = input.bits;
        // T36: a finisher plays out alone; no input reaches the fight
        if self.finish.is_some() {
            self.finish_step();
            self.prev_knock = self.knock;
            self.knock = ring(self.knock);
            return;
        }
        self.cam_yaw = fx::wrap(self.cam_yaw + input.look_yaw);
        if input.look_yaw != 0 || input.look_pitch != 0 {
            self.look_idle = 0;
        } else {
            self.look_idle = self.look_idle.saturating_add(1);
        }
        self.cam_pitch = (self.cam_pitch + input.look_pitch).clamp(-fx::deg(40), fx::deg(20));
        self.style.tick(&self.style_rules);
        self.hero.glow = self.hero.glow.saturating_sub(1);
        self.hero.armor_flash = self.hero.armor_flash.saturating_sub(1);
        self.hero.parry_flash = self.hero.parry_flash.saturating_sub(1);
        if self.hero.stagger == 0 {
            self.hero.grace = self.hero.grace.saturating_sub(1);
        }
        self.hero.banner = self.hero.banner.saturating_sub(1);
        self.lock_on(pressed);
        self.grab_step(input, pressed, released);
        // T36: a grab that started a finisher ends the tick
        if self.finish.is_some() {
            return;
        }
        self.hero_moves(input, pressed);
        self.hero_motion(input, pressed);
        self.suplex_step();
        self.pack.step(&self.enemies, &self.rules);
        for i in 0..self.enemies.len() {
            self.enemy_step(i);
        }
        self.pin_held();
        self.throw_impacts();
        self.hits();
        self.bites();
        self.bolts_fly();
        self.wave_step();
        self.prev_knock = self.knock;
        self.knock = ring(self.knock);
    }

    fn keep_previous(&mut self) {
        let hm = &self.models["hero"];
        self.hero.prev_pose = self.hero.anim.pose(&self.clips, hm);
        self.hero.prev_pos = self.hero.pos;
        self.hero.prev_yaw = self.hero.yaw;
        self.hero.prev_tilt = self.hero.tilt;
        for e in self.enemies.iter_mut() {
            let dm = &self.models[&e.model];
            e.prev_pose = e.pose_now(&self.clips, dm, self.rules.flinch_fade);
            e.prev_pos = e.pos;
            e.prev_yaw = e.yaw;
            e.prev_tilt = e.tilt;
        }
    }

    fn alive(&self) -> impl Iterator<Item = &Enemy> {
        // T44: a body under the ground cannot be locked
        self.enemies
            .iter()
            .filter(|e| e.state != State::Dead && e.under == 0)
    }

    fn lock_on(&mut self, pressed: u32) {
        if pressed & B_LOCK != 0 {
            self.hero.lock_on = !self.hero.lock_on;
        }
        // T5: Tab turns lock-on on (the nearest target, below) or moves it
        // to the next target clockwise round the hero
        if pressed & B_CYCLE != 0 {
            if !self.hero.lock_on {
                self.hero.lock_on = true;
            } else if let Some(next) = self.next_target(true) {
                self.hero.lock = Some(next);
            }
        }
        if pressed & B_CYCLE_BACK != 0 {
            if !self.hero.lock_on {
                self.hero.lock_on = true;
            } else if let Some(next) = self.next_target(false) {
                self.hero.lock = Some(next);
            }
        }
        let range = model::mm(self.rules.hero.lock_range_mm);
        let still = self
            .hero
            .lock
            .and_then(|id| self.enemy(id))
            .is_some_and(|e| e.state != State::Dead);
        if !self.hero.lock_on {
            self.hero.lock = None;
        } else if !still {
            let p = self.hero.pos;
            self.hero.lock = self
                .alive()
                .map(|e| (e.pos.sub(p).len_xz(), e.id))
                .filter(|(d, _)| *d <= range)
                .min()
                .map(|(_, id)| id);
        }
        let player_steers = self.look_idle < self.rules.camera_follow_after;
        if let Some(t) = self
            .hero
            .lock
            .and_then(|id| self.enemy(id))
            .filter(|_| !player_steers)
        {
            // the camera swings round behind the hero to face the target,
            // unless the player has turned it lately (T1)
            let to = t.pos.sub(self.hero.pos);
            let want = yaw_of(to);
            let d = fx::wrap(want - self.cam_yaw);
            self.cam_yaw = fx::wrap(self.cam_yaw + d / 8);
        }
    }

    /// The next live enemy in lock range clockwise round the hero from the
    /// current target, seen from above. Yaw grows to the left, so clockwise
    /// is the smallest positive drop in yaw, measured in `[0, TURN)`.
    fn next_target(&self, clockwise: bool) -> Option<u32> {
        let p = self.hero.pos;
        let cur = self.hero.lock.and_then(|id| self.enemy(id))?;
        let from = yaw_of(cur.pos.sub(p));
        let range = model::mm(self.rules.hero.lock_range_mm);
        self.alive()
            .filter(|e| e.id != cur.id && e.pos.sub(p).len_xz() <= range)
            .map(|e| {
                let to = yaw_of(e.pos.sub(p));
                let d = if clockwise { from - to } else { to - from } & (fx::TURN - 1);
                (if d == 0 { fx::TURN } else { d }, e.id)
            })
            .min()
            .map(|(_, id)| id)
    }

    fn hero_moves(&mut self, input: Input, pressed: u32) {
        let c = &self.rules.combo;
        let (buffer, reset, recovery) = (c.buffer, c.reset, c.recovery);
        if self.hero.hitstop > 0 {
            self.hero.hitstop -= 1;
            self.hero.anim.step(true);
            if let Some(p) = press_of(pressed) {
                self.hero.combo.buffer = Some((p.to_string(), 0));
            }
            return;
        }
        // T25: no move starts while the hero is reeling from a hit
        if self.hero.stagger > 0 {
            self.hero.stagger -= 1;
            self.hero.combo.buffer = None;
            self.hero.anim.step(false);
            if self.hero.stagger == 0 {
                self.hero.down = false;
                self.hero.anim.play(&self.clips, &self.models["hero"], "idle", 8);
            }
            return;
        }
        // T19: no move starts while a body is held or thrown
        if self.hero.held.is_some() || self.hero.busy > 0 {
            self.hero.combo.buffer = None;
            self.hero.anim.step(false);
            return;
        }
        // a press is buffered; it waits for the move's cancel tick
        // T39: the ability with jump in the air is the dive kick
        if pressed & B_JUMP != 0 && input.bits & B_MOD != 0 && !self.hero.grounded {
            self.hero.combo.buffer = Some(("dive".to_string(), 0));
        } else if let Some(p) = press_of(pressed) {
            self.hero.combo.buffer = Some((p.to_string(), 0));
        }
        if self.hero.combo.recovery > 0 {
            self.hero.combo.recovery -= 1;
            self.hero.combo.buffer = None;
            self.hero.anim.step(false);
            if self.hero.combo.recovery == 0 {
                self.hero.anim.play(&self.clips, &self.models["hero"], "idle", 12);
            }
            return;
        }
        let ready = match &self.hero.act {
            None => true,
            // a capped move cannot be cancelled: it plays out, then the
            // recovery runs (T2: mashing never reached the cap's recovery)
            Some(a) if a.capped => false,
            Some(a) => {
                let c = &self.clips[&a.name];
                c.events.cancel.is_some_and(|k| self.hero.anim.tick >= k) || c.done(self.hero.anim.tick)
            }
        };
        if ready {
            if let Some((p, _)) = self.hero.combo.buffer.clone() {
                if self.start(&p, input.bits & B_MOD != 0) {
                    self.hero.combo.buffer = None;
                    self.hero.anim.step(false);
                    return;
                }
                self.hero.combo.buffer = None;
            }
        }
        // a press waits `buffer` ticks; it is tried before it ages, so a
        // press made `buffer` ticks before the cancel tick still comes out
        // (round 3, R3.2)
        if let Some((_, age)) = self.hero.combo.buffer.as_mut() {
            *age += 1;
            if *age > buffer {
                self.hero.combo.buffer = None;
            }
        }
        // a move that has run out
        if let Some(a) = self.hero.act.clone() {
            if self.clips[&a.name].done(self.hero.anim.tick) {
                self.hero.act = None;
                self.hero.combo.since_end = 0;
                if a.capped {
                    self.end_string();
                    self.hero.combo.recovery = recovery;
                    self.hero
                        .anim
                        .play(&self.clips, &self.models["hero"], "recover", 12);
                    self.events.push(ev("recovery", "cap"));
                } else if a.ends_string {
                    self.end_string();
                }
            }
        } else if !self.hero.combo.presses.is_empty() {
            self.hero.combo.since_end += 1;
            if self.hero.combo.since_end > reset {
                self.end_string();
            }
        } else if !self.hero.combo.opened.is_empty() {
            // T69, T70: an ability's string waits as long as any string
            self.hero.combo.since_end += 1;
            if self.hero.combo.since_end > reset {
                self.hero.combo.opened.clear();
            }
        }
        self.hero.anim.step(false);
    }

    /// T68: whether this airtime's presses complete an air string with
    /// `end`, without ending it.
    pub(super) fn air_string_ready(&self, end: &str) -> bool {
        let p = &self.hero.air_presses;
        self.rules
            .air_combos
            .iter()
            .any(|c| c.end == end && p.ends_with(&c.presses))
    }

    /// T68: whether pressing `token` now carries on an air string: this
    /// airtime's presses, with it, end with the start of one (more than
    /// its first press).
    fn air_string_carries(&self, token: &str) -> bool {
        let mut p = self.hero.air_presses.clone();
        p.push(token.to_string());
        self.rules
            .air_combos
            .iter()
            .any(|c| (2..=c.presses.len()).any(|n| c.presses[n - 1] == token && p.ends_with(&c.presses[..n])))
    }

    /// T44: the air string this airtime's presses complete with `end`
    /// ("kick" or "grab"), if any: its finisher's name, and the banner.
    pub(super) fn air_finisher(&mut self, end: &str) -> Option<String> {
        let p = &self.hero.air_presses;
        let done = self
            .rules
            .air_combos
            .iter()
            .find(|c| c.end == end && p.ends_with(&c.presses))?
            .clone();
        let cs = self.rules.combo.clone();
        self.hero.air_presses.clear();
        self.events.push(ev("combo", &done.name));
        self.style.combo(&self.style_rules);
        self.hero.glow = cs.glow;
        self.hero.banner = cs.banner;
        self.hero.finished = Some(done.name.clone());
        self.hero.finished_count += 1;
        Some(done.finisher)
    }

    fn end_string(&mut self) {
        self.style.ended(&self.style_rules);
        self.hero.combo.presses.clear();
        self.hero.combo.opened.clear();
        self.hero.combo.light_run = 0;
        self.hero.combo.heavy_run = 0;
        let tail = self.rules.stun.tail;
        for e in self.enemies.iter_mut().filter(|e| e.in_string) {
            e.in_string = false;
            if e.state == State::Stunned {
                e.stun = e.stun.min(tail);
            }
        }
    }

    /// Starts the move a press asks for, if it may start; true if it did.
    /// T39: the dive kick's line: at the locked target's middle when it
    /// lies below enough, else ahead and down at the least angle.
    fn dive_line(&mut self, spec: &MoveSpec) -> V3 {
        let least = fx::deg(spec.dive_deg);
        let ahead = facing(self.hero.yaw, -least);
        let Some(t) = self.hero.lock.and_then(|id| self.enemy(id)) else {
            return ahead;
        };
        let mid = t.pos.add(v3(0, fx::mul(model::mm(800), t.scale(&self.rules)), 0));
        let to = mid.sub(self.hero.pos);
        self.hero.yaw = yaw_of(to);
        let line = to.norm();
        if line.y <= -fx::sin(least) {
            line
        } else {
            facing(self.hero.yaw, -least)
        }
    }

    fn start(&mut self, press: &str, modifier: bool) -> bool {
        let airborne = !self.hero.grounded;
        let name = if press == "parry" {
            // T31: the parry, on the ground only
            if airborne {
                return false;
            }
            "parry".to_string()
        } else if modifier && press == "launcher" {
            // T30: the ability with the launcher is the kick; in the air it
            // must have someone to kick off
            if airborne {
                let reach = model::mm(self.rules.moves["air_kick"].reach_mm);
                let near = self.enemies.iter().any(|e| {
                    e.state != State::Dead
                        && e.pos.sub(self.hero.pos).len_xz() - e.radius(&self.rules) <= reach
                        && (e.pos.y - self.hero.pos.y).abs() <= fx::int(2)
                });
                if !near {
                    return false;
                }
                // T44: after the Meteor string's presses, the Meteor Kick;
                // T68: else an air kick, which the Waterspout's presses count
                match self.air_finisher("kick") {
                    Some(f) => f,
                    None => {
                        self.hero.air_presses.push("kick".into());
                        "air_kick".to_string()
                    }
                }
            } else {
                "kick".to_string()
            }
        } else if press == "dive" {
            if !airborne {
                return false;
            }
            // T68: after the Waterspout's presses, its dive
            self.air_finisher("dive").unwrap_or_else(|| "dive".to_string())
        } else if modifier && press == "light" {
            // T68: a Whirlwind Strike in the air counts toward the
            // Waterspout; one that carries on an air string's presses is
            // the air whirl, which holds the hero up with the body as an air
            // move does (any other plays as before)
            if airborne {
                let carries = self.air_string_carries("whirl");
                self.hero.air_presses.push("whirl".into());
                if carries {
                    "air_whirl".to_string()
                } else {
                    "whirl".to_string()
                }
            } else {
                "whirl".to_string()
            }
        } else if modifier && press == "heavy" {
            // T13: the ability with heavy is the Dash Strike on the ground
            // and, once an airtime, the Updraft in the air
            if !airborne {
                "dash".to_string()
            } else if self.hero.lifted {
                return false;
            } else {
                self.hero.air_presses.push("lift".into());
                "air_lift".to_string()
            }
        } else if airborne {
            // T6: a miss drops the air combo; a hit on an airborne enemy
            // opens the next air move of the string
            if !self.hero.air_open {
                self.hero.air_chain = 0;
                self.hero.air_count = 0;
            }
            if matches!(press, "light" | "heavy") {
                self.hero.air_presses.push(press.to_string());
            }
            let chained = self.hero.air_chain > 0;
            let n = self.hero.air_count as usize;
            match press {
                "light" if chained => ["air_light", "air_light_2", "air_light_3"][n % 3].to_string(),
                "light" => "air_light".to_string(),
                "heavy" if chained => ["air_heavy", "air_heavy_2"][n % 2].to_string(),
                "heavy" => "air_heavy".to_string(),
                "launcher" => "air_slam".to_string(),
                _ => return false,
            }
        } else if let Some(f) = {
            // T18: a named string's last two presses play its finishers:
            // a string it completes plays its last; a string it brings to
            // one press short plays its second-to-last
            let mut next = self.hero.combo.presses.clone();
            next.push(press.to_string());
            let combos = &self.rules.combos;
            // T69, T70: a string that starts with an ability counts its
            // presses from the ability
            let began = !self.hero.combo.opened.is_empty();
            let mut opened = self.hero.combo.opened.clone();
            opened.push(press.to_string());
            let led = |k: &&NamedCombo| began && opens_with_ability(k) && k.finishers.len() == 2;
            combos
                .iter()
                .filter(led)
                .find(|k| k.presses == opened)
                .map(|k| k.finishers[1].clone())
                .or_else(|| {
                    combos
                        .iter()
                        .filter(led)
                        .find(|k| k.presses.len() == opened.len() + 1 && k.presses.starts_with(&opened))
                        .map(|k| k.finishers[0].clone())
                })
                .or_else(|| {
                    combos
                        .iter()
                        .find(|k| k.presses == next && k.finishers.len() == 2)
                        .map(|k| k.finishers[1].clone())
                        .or_else(|| {
                            combos
                                .iter()
                                .find(|k| {
                                    k.finishers.len() == 2
                                        && k.presses.len() == next.len() + 1
                                        && k.presses.starts_with(&next)
                                })
                                .map(|k| k.finishers[0].clone())
                        })
                })
        } {
            f
        } else {
            match press {
                "light" => format!(
                    "light_{}",
                    self.hero.combo.presses.iter().filter(|p| *p == "light").count() % 4 + 1
                ),
                "heavy" => format!(
                    "heavy_{}",
                    self.hero.combo.presses.iter().filter(|p| *p == "heavy").count() % 3 + 1
                ),
                "launcher" => "launcher".to_string(),
                _ => return false,
            }
        };
        let spec = self.rules.moves[&name].clone();
        if spec.stamina > self.hero.stamina {
            self.events.push(ev("tired", &name));
            return false;
        }
        if spec.stamina > 0 {
            self.hero.stamina -= spec.stamina;
            self.hero.rested = 0;
        }
        if spec.air {
            self.hero.air_count += 1;
            self.hero.air_open = false;
        }
        if spec.lift_mm > 0 {
            self.hero.lifted = true;
        }
        // T39: an air kick off the body the dive kick struck gives back the
        // Updraft
        if name == "air_kick" && self.hero.dive_hit {
            self.hero.lifted = false;
            self.hero.dive_hit = false;
        }
        // T68: the Waterspout's dive flies as the dive kick does
        if spec.dive_mm_s > 0 {
            self.hero.dive_dir = self.dive_line(&spec);
        }
        if !spec.ability {
            self.style.started(&name);
        }
        let c = &mut self.hero.combo;
        let first = c.presses.is_empty();
        if spec.air {
            // T6: the air string stands outside the ground string's caps;
            // stamina bounds it
        } else if spec.ability {
            // an ability stands outside the string
            c.presses.clear();
            c.light_run = 0;
            c.heavy_run = 0;
        } else {
            c.presses.push(press.to_string());
            match press {
                "light" => {
                    c.light_run += 1;
                    c.heavy_run = 0;
                }
                "heavy" => {
                    c.heavy_run += 1;
                    c.light_run = 0;
                }
                _ => {
                    c.light_run = 0;
                    c.heavy_run = 0;
                }
            }
        }
        // T69, T70: the presses of a string that starts with an ability,
        // kept while they still begin one; the string done names itself
        let mut opened_done = None;
        if !spec.air {
            let token = if spec.ability {
                name.clone()
            } else {
                press.to_string()
            };
            let mut next = self.hero.combo.opened.clone();
            next.push(token.clone());
            let begins = |p: &[String]| {
                self.rules
                    .combos
                    .iter()
                    .any(|k| opens_with_ability(k) && k.presses.starts_with(p))
            };
            let kept = if !self.hero.combo.opened.is_empty() && begins(&next) {
                next
            } else if spec.ability && begins(std::slice::from_ref(&token)) {
                vec![token]
            } else {
                Vec::new()
            };
            opened_done = self
                .rules
                .combos
                .iter()
                .find(|k| opens_with_ability(k) && k.presses == kept)
                .map(|k| k.name.clone());
            self.hero.combo.opened = if opened_done.is_some() { Vec::new() } else { kept };
        }
        let c = &mut self.hero.combo;
        let cs = &self.rules.combo;
        // T38: a launcher ends its string without the cap's recovery, so
        // the hero can follow the body up (Alien Slayer is six presses)
        let capped = !spec.ability
            && !spec.air
            && !spec.launches
            && (c.light_run >= cs.cap_light
                || c.heavy_run >= cs.cap_heavy
                || c.presses.len() as u32 >= cs.cap_total);
        let presses = c.presses.clone();
        let done = self
            .rules
            .combos
            .iter()
            .find(|k| k.presses == presses)
            .map(|k| k.name.clone())
            .or(opened_done);
        if let Some(n) = done {
            self.events.push(ev("combo", &n));
            self.style.combo(&self.style_rules);
            self.hero.glow = cs.glow;
            self.hero.banner = cs.banner;
            self.hero.finished = Some(n);
            self.hero.finished_count += 1;
        }
        // close on a locked target at the start of a string
        let mut snap = 0;
        let mut snap_ticks = 0;
        let clip = &self.clips[&name];
        if let Some(t) = self.hero.lock.and_then(|id| self.enemy(id)) {
            let to = t.pos.sub(self.hero.pos);
            self.hero.yaw = yaw_of(to);
            if first && !spec.ability && self.hero.grounded {
                let reach = model::mm(spec.reach_mm) * 3 / 4;
                let gap = (to.len_xz() - reach - clip.root_at(clip.len).0)
                    .clamp(0, model::mm(self.rules.hero.snap_mm));
                snap_ticks = clip.events.phases.map(|p| p[1]).unwrap_or(1).max(1);
                snap = gap / snap_ticks as i32;
            }
        }
        self.serial += 1;
        self.hero.act = Some(Act {
            name: name.clone(),
            serial: self.serial,
            hit: Vec::new(),
            capped,
            ends_string: press == "launcher" && !spec.air && !spec.ability,
            snap,
            snap_ticks,
        });
        let blend = clip::blend_for(&name);
        self.hero
            .anim
            .play(&self.clips, &self.models["hero"], &name, blend);

        true
    }

    fn hero_motion(&mut self, input: Input, pressed: u32) {
        let g = self.gravity();
        let h = &self.rules.hero;
        let (run, sprint, jump_mm, turn) = (
            per_tick(h.run_mm_s),
            per_tick(h.sprint_mm_s),
            h.jump_mm,
            fx::deg(h.turn_deg),
        );
        let st = &self.rules.stamina;
        let (max, sprint_cost, regen, delay) =
            (st.max, st.sprint_per_tick, st.regen_per_tick, st.regen_delay);
        let hero_frozen = self.hero.hitstop > 0;
        // stamina comes back after a rest (CS-3: only sprint, air moves and abilities spend it)
        if self.hero.rested >= delay {
            self.hero.stamina = (self.hero.stamina + regen).min(max);
        } else {
            self.hero.rested += 1;
        }
        if hero_frozen {
            return;
        }
        // the way the stick or keys point, turned by the camera
        let want = self.way(input);
        // T19: holding a body, the hero stands and turns to aim the throw
        // (T25: and while reeling from a hit)
        let holding = self.hero.held.is_some() || self.hero.busy > 0 || self.hero.stagger > 0;
        if self.hero.held.is_some() && want.len() > ONE / 5 {
            let d = fx::wrap(yaw_of(want) - self.hero.yaw).clamp(-turn, turn);
            self.hero.yaw = fx::wrap(self.hero.yaw + d);
        }
        let acting = self.hero.act.is_some() || self.hero.combo.recovery > 0 || holding;
        let moving = want.len() > ONE / 5 && !acting;
        self.hero.sprinting =
            moving && input.bits & B_SPRINT != 0 && self.hero.grounded && self.hero.stamina >= sprint_cost;
        if self.hero.sprinting {
            self.hero.stamina -= sprint_cost;
            self.hero.rested = 0;
        }
        // T60: a hush's field slows the sprint and the Dash Strike
        let slow = self
            .hush_field_at(self.hero.pos, None)
            .map_or(100, |h| h.slow_pct);
        let speed = if self.hero.sprinting {
            sprint * slow / 100
        } else {
            run
        };
        if self.hero.grounded {
            if moving {
                self.hero.vel.x = fx::mul(want.x, speed);
                self.hero.vel.z = fx::mul(want.z, speed);
                let target = match self.hero.lock.and_then(|id| self.enemy(id)) {
                    Some(t) if !self.hero.sprinting => yaw_of(t.pos.sub(self.hero.pos)),
                    _ => yaw_of(want),
                };
                let d = fx::wrap(target - self.hero.yaw).clamp(-turn, turn);
                self.hero.yaw = fx::wrap(self.hero.yaw + d);
            } else {
                self.hero.vel.x = 0;
                self.hero.vel.z = 0;
            }
        }
        // jumping is free (CS-Q9); a jump from the ground reaches jump_mm.
        // A press waits in the buffer like an attack's.
        // T39: with the ability held in the air, jump is the dive kick
        let diving_press = input.bits & B_MOD != 0 && !self.hero.grounded;
        if pressed & B_JUMP != 0 && !diving_press {
            self.hero.jump_buffer = Some(0);
        }
        if let Some(age) = self.hero.jump_buffer {
            self.hero.jump_buffer = if age >= self.rules.combo.buffer {
                None
            } else {
                Some(age + 1)
            };
        }
        // T30: in the air, a jump an air kick gave back
        let air_jump = !self.hero.grounded && self.hero.air_jumps > 0;
        if self.hero.jump_buffer.is_some()
            && (self.hero.grounded || air_jump)
            && self.hero.combo.recovery == 0
            && !holding
        {
            let cancel_ok = match &self.hero.act {
                None => true,
                Some(a) if a.capped => false,
                Some(a) => self.clips[&a.name]
                    .events
                    .cancel
                    .is_some_and(|k| self.hero.anim.tick >= k),
            };
            if cancel_ok {
                // T30: a jump an air kick gave back is lower, the kick's hop
                let rise = if air_jump {
                    self.hero.air_jumps -= 1;
                    self.rules.moves["air_kick"].hop_mm
                } else {
                    jump_mm
                };
                self.hero.vel.y = rise_speed(g, model::mm(rise));
                self.hero.grounded = false;
                self.hero.jump_buffer = None;
                if self.hero.act.take().is_some_and(|a| a.ends_string || a.capped) {
                    self.end_string();
                }
                self.hero.anim.play(&self.clips, &self.models["hero"], "jump", 8);
                self.events.push(ev("jump", "jump"));
            }
        }
        // T25: a hit's push back
        if self.hero.knock_ticks > 0 {
            self.hero.pos = self.hero.pos.add(self.hero.knock);
            self.hero.knock_ticks -= 1;
        }
        // the move's own carry forward (root motion as a request, M2.3)
        if let Some(a) = self.hero.act.clone() {
            let c = &self.clips[&a.name];
            let (f, _) = c.root_step(self.hero.anim.tick);
            let mut f = f;
            if self.hero.anim.tick <= a.snap_ticks {
                f += a.snap;
            }
            if a.name == "dash" {
                f = f * slow / 100;
            }
            // never run through the locked target
            if let Some(t) = self.hero.lock.and_then(|id| self.enemy(id)) {
                let gap = t.pos.sub(self.hero.pos).len_xz()
                    - t.radius(&self.rules)
                    - model::mm(self.rules.hero.radius_mm);
                f = f.min(gap.max(0));
            }
            let dir = facing(self.hero.yaw, 0);
            self.hero.pos = self.hero.pos.add(dir.scale(f));
            if self.hero.grounded {
                self.hero.vel.x = 0;
                self.hero.vel.z = 0;
            }
        }
        // the air: gravity, eased while an air string is landing hits, and
        // (T6) for every air move while the air combo holds; the slam dives
        let slamming = self
            .hero
            .act
            .as_ref()
            .is_some_and(|a| self.rules.moves[&a.name].slams);
        let dive = self
            .hero
            .act
            .as_ref()
            .filter(|a| self.rules.moves[&a.name].dive_mm_s > 0)
            .map(|a| a.name.clone());
        let diving = dive.is_some() && !self.hero.dive_hit;
        if let (false, true, Some(d)) = (self.hero.grounded, diving, dive) {
            // T39: it gathers through the wind-up, then flies down its line
            let strike = self.clips[&d].events.phases.map_or(0, |p| p[0]);
            let speed = per_tick(self.rules.moves[&d].dive_mm_s);
            self.hero.vel = if self.hero.anim.tick >= strike {
                self.hero.dive_dir.scale(speed)
            } else {
                V3::ZERO
            };
        } else if !self.hero.grounded && slamming {
            // it hangs through the wind-up, then dives from the strike
            let strike = self
                .hero
                .act
                .as_ref()
                .and_then(|a| self.clips[&a.name].events.phases)
                .map_or(0, |p| p[0]);
            self.hero.vel = if self.hero.anim.tick >= strike {
                v3(0, -per_tick(self.rules.air.slam_mm_s), 0)
            } else {
                V3::ZERO
            };
        } else if !self.hero.grounded && self.hero.held.is_some() {
            // T21: a hold in the air hangs the hero until the throw
            self.hero.vel = V3::ZERO;
        } else if !self.hero.grounded {
            let float = self.hero.act.as_ref().is_some_and(|a| {
                self.rules.moves[&a.name].air && (!a.hit.is_empty() || self.hero.air_chain > 0)
            });
            let gg = if float {
                g * self.rules.stun.air_gravity_pct / 100
            } else {
                g
            };
            self.hero.vel.y -= gg;
            if self.hero.air_chain > 0 {
                self.style.air_tick(&self.style_rules);
            }
        }
        self.hero.pos = self.hero.pos.add(self.hero.vel);
        if self.hero.pos.y <= 0 && !self.hero.grounded {
            self.hero.pos.y = 0;
            self.hero.vel = V3::ZERO;
            self.hero.grounded = true;
            self.hero.air_presses.clear();
            self.hero.air_chain = 0;
            self.hero.air_count = 0;
            self.hero.air_open = false;
            self.hero.lifted = false;
            self.hero.air_jumps = 0;
            self.hero.dive_hit = false;
            // the slam plays out its impact on the ground (T6)
            if self
                .hero
                .act
                .as_ref()
                .is_some_and(|a| self.rules.moves[&a.name].air && !self.rules.moves[&a.name].slams)
            {
                self.hero.act = None;
                self.end_string();
            }
            if self.hero.act.is_none() {
                self.hero.anim.play(&self.clips, &self.models["hero"], "idle", 12);
            }
            self.events.push(ev("land", "hero"));
        }
        self.keep_on_floor();
        // T56: the air suplex's flight plays its own clip
        if self.suplex.is_some() {
            return;
        }
        // the locomotion clip follows the motion (R56.2: but not over a
        // hold or a throw, which play their own clips)
        let hurting = self.hero.anim.clip == "hurt" && !self.clips["hurt"].done(self.hero.anim.tick);
        let gripping = self.hero.held.is_some() || self.hero.busy > 0;
        if self.hero.act.is_none()
            && self.hero.combo.recovery == 0
            && !hurting
            && self.hero.stagger == 0
            && !gripping
        {
            let want_clip = if !self.hero.grounded {
                if self.hero.anim.clip == "jump" && !self.clips["jump"].done(self.hero.anim.tick) {
                    "jump"
                } else {
                    "fall"
                }
            } else if moving && self.hero.sprinting {
                "sprint"
            } else if moving {
                "run"
            } else {
                "idle"
            };
            if self.hero.anim.clip != want_clip {
                self.hero
                    .anim
                    .play(&self.clips, &self.models["hero"], want_clip, 12);
            }
        }
    }

    fn keep_on_floor(&mut self) {
        let r = self.floor_radius;
        let p = v3(self.hero.pos.x, 0, self.hero.pos.z);
        if p.len() > r {
            let q = p.norm().scale(r);
            self.hero.pos.x = q.x;
            self.hero.pos.z = q.z;
        }
    }

    fn enemy_step(&mut self, i: usize) {
        let g = self.gravity();
        let stun = self.rules.stun.clone();
        let dm = self.models[&self.enemies[i].model].clone();
        // the tree runs every tick, as Vagrancy's do, so its lit node is
        // always current; the core acts on it only for an idle dog (M4.2)
        let thought = if self.enemies[i].state != State::Dead && self.enemies[i].hitstop == 0 {
            pilot::think(self, i)
        } else {
            Intent::Hold
        };
        let intent = if self.enemies[i].state == State::Idle {
            thought
        } else {
            Intent::Hold
        };
        let hero_pos = self.hero.pos;
        let spare = self.rules.spare.clone();
        let espec = self.rules.enemies[&self.enemies[i].kind].clone();
        let mut release = None;
        let mut thrown_landed = None;
        let mut spared_now: Option<String> = None;
        let clips = &self.clips;
        let e = &mut self.enemies[i];
        // T44: under the ground the burrower swims at the hero, then leaps
        if let Some(b) = espec
            .burrows
            .as_ref()
            .filter(|_| e.state != State::Dead && !e.spent)
        {
            if e.under > 0 {
                let to = v3(hero_pos.x - e.pos.x, 0, hero_pos.z - e.pos.z);
                let d = to.len_xz();
                if d > 0 {
                    e.yaw = yaw_of(to);
                    let step = per_tick(b.swim_mm_s).min(d);
                    e.pos = e.pos.add(to.norm().scale(step));
                }
                e.pos.y = 0;
                e.under -= 1;
                let near = d <= model::mm(b.erupt_mm);
                if e.under == 0 || (near && e.under + b.min_under <= b.under_ticks) {
                    e.under = 0;
                    e.state = State::Airborne;
                    e.leapt = true;
                    e.bit = false;
                    e.struck = 0;
                    let g = per_tick2(self.rules.hero.gravity_mm_s2);
                    let ahead = to.len_xz().min(model::mm(b.erupt_mm));
                    let flat = if to.len_xz() > 0 {
                        to.norm().scale(ahead / b.leap_ticks.max(1) as i32)
                    } else {
                        V3::ZERO
                    };
                    e.vel = v3(flat.x, rise_speed(g, model::mm(b.leap_mm)), flat.z);
                    e.anim.play(clips, &dm, &e.clip("lunge"), 4);
                    self.events.push(ev("erupt", &e.kind));
                } else if !e.doing("strafe") {
                    e.anim.play(clips, &dm, &e.clip("strafe"), 8);
                }
                e.anim.step(false);
                return;
            }
            if e.state == State::Idle && e.hold == 0 {
                // up and unharmed, or recovered: it goes back under
                e.under = b.under_ticks;
                e.leapt = false;
                self.events.push(ev("burrow", &e.kind));
                return;
            }
        }
        // T21: the relaunch timer holds in the air and while held, and
        // runs down on the ground
        if e.lift_wait > 0 && e.state != State::Airborne && e.hitstop == 0 {
            e.lift_wait -= 1;
        }
        // T68: each throw's lockout on this body runs down, in the air too
        if !e.locked.is_empty() {
            for v in e.locked.values_mut() {
                *v = v.saturating_sub(1);
            }
            e.locked.retain(|_, v| *v > 0);
        }
        if e.brain.cooldown > 0 {
            e.brain.cooldown -= 1;
        }
        // T60: a broken field comes back
        if e.field_broken > 0 {
            e.field_broken -= 1;
        }
        if e.shake > 0 {
            e.shake -= 1;
        }
        if e.hitstop > 0 {
            e.hitstop -= 1;
            e.anim.step(true);
            return;
        }
        // T33: its stances come in turn
        if !espec.stances.is_empty() && e.state != State::Dead {
            e.stance_t += 1;
            if e.stance_t >= espec.stance_ticks.max(1) {
                e.stance_t = 0;
                e.stance = (e.stance + 1) % espec.stances.len();
            }
        }
        // a guard's strain clears when the string stops (T10, T11)
        e.strain_age = e.strain_age.saturating_add(1);
        if e.strain_age > espec.guard_reset {
            e.strain = 0;
        }
        // the flinch holds through hit-stop, then fades (round 4)
        if e.flinch_left > 0 {
            e.flinch_left -= 1;
        }
        if e.knock_ticks > 0 {
            e.knock_ticks -= 1;
            e.pos = e.pos.add(e.knock);
        }
        match e.state {
            State::Dead => {
                e.dead_for += 1;
                // T41: a spared body limps away from the hero
                if e.spared {
                    let away = e.pos.sub(hero_pos);
                    let away = if away.len_xz() == 0 {
                        facing(e.yaw, 0)
                    } else {
                        v3(away.x, 0, away.z).norm()
                    };
                    e.yaw = yaw_of(away);
                    e.pos = e.pos.add(away.scale(per_tick(spare.limp_mm_s)));
                }
            }
            State::Stunned => {
                if e.stun > 0 {
                    e.stun -= 1;
                }
                if e.stun == 0 {
                    e.state = State::Idle;
                    e.in_string = false;
                    e.anim.play(clips, &dm, &e.clip("idle"), 12);
                } else if !e.doing("stunned") && clips[&e.anim.clip].done(e.anim.tick) {
                    e.anim.play(clips, &dm, &e.clip("stunned"), 12);
                }
            }
            State::Down => {
                // T41: kneeling to be spared: the hero keeps away long enough
                if e.mercy {
                    let far = e.pos.sub(hero_pos).len_xz() > model::mm(spare.distance_mm);
                    e.spare_t = if far { e.spare_t + 1 } else { 0 };
                    if e.spare_t >= spare.ticks {
                        e.mercy = false;
                        e.spent = false;
                        e.spared = true;
                        e.state = State::Dead;
                        e.dead_for = 0;
                        e.reaction = "spared";
                        e.anim.play(clips, &dm, &e.clip("limp"), 12);
                        let kind = e.kind.clone();
                        spared_now = Some(kind);
                    }
                }
                if e.stun > 0 {
                    e.stun -= 1;
                }
                if e.stun == 0 {
                    e.state = State::Stunned;
                    e.stun = stun.tail;
                    e.anim.play(clips, &dm, &e.clip("stunned"), 12);
                }
            }
            State::Airborne => {
                let gg = if e.float > 0 {
                    g * stun.air_gravity_pct / 100
                } else {
                    g
                };
                if e.float > 0 {
                    e.float -= 1;
                }
                e.vel.y -= gg;
                e.pos = e.pos.add(e.vel);
                if e.pos.y <= 0 && e.dropped {
                    // T60: a flier knocked down lies stunned before it rises
                    e.pos.y = 0;
                    e.vel = V3::ZERO;
                    e.dropped = false;
                    e.state = State::Stunned;
                    e.stun = espec.flies.as_ref().map_or(stun.landed, |f| f.grounded_ticks);
                    e.anim.play(clips, &dm, &e.clip("stunned"), 12);
                    self.events.push(ev("land", "enemy"));
                } else if e.pos.y <= 0 && e.leapt {
                    // T44: a leap that was not hit dives back under
                    e.pos.y = 0;
                    e.vel = V3::ZERO;
                    e.leapt = false;
                    e.state = State::Idle;
                    e.under = espec.burrows.as_ref().map_or(0, |b| b.under_ticks);
                } else if e.pos.y <= 0 {
                    e.pos.y = 0;
                    e.vel = V3::ZERO;
                    e.state = State::Down;
                    e.stun = if e.slammed {
                        self.rules.air.slam_landed
                    } else {
                        stun.landed
                    };
                    e.slammed = false;
                    e.anim.play(clips, &dm, &e.clip("down"), 12);
                    thrown_landed = e.thrown.take();
                    self.events.push(ev("land", "enemy"));
                }
            }
            State::Idle if e.hold > 0 => {
                // T31: a parry's recoil or the beast's catch plays out
                e.hold -= 1;
            }
            State::Idle => {
                // the tree decides what a dog does (CS-10); `attacks` only
                // keeps the pack's tokens from a dog that never attacks
                // T60: a hush whose field is broken cannot flee
                let intent = if intent == Intent::Flee && e.field_broken > 0 {
                    Intent::Hold
                } else {
                    intent
                };
                pilot::act(e, intent, hero_pos, clips, &dm, &espec);
                // a caster's bolt leaves its mouth on the clip's hit tick (T7)
                if e.doing("cast") && !e.bit && clips[&e.anim.clip].hits_at(e.anim.tick) {
                    e.bit = true;
                    release = espec
                        .cast
                        .clone()
                        .map(|c| (c, e.pos, e.yaw, espec.scale_pct * ONE / 100));
                }
            }
        }
        if e.state != State::Airborne {
            match &espec.flies {
                // T60: a flier keeps to its hover, dips through its swoop,
                // and sinks when it is not fighting
                Some(f) => {
                    let hover = model::mm(f.hover_mm);
                    let (want, rate) = if e.state != State::Idle || e.spent {
                        (0, f.fall_mm_s)
                    } else if e.doing("lunge") {
                        ((hover - model::mm(f.dip_at(e.anim.tick))).max(0), f.swoop_mm_s)
                    } else {
                        (hover, f.rise_mm_s)
                    };
                    e.pos.y = fx::approach(e.pos.y, want, per_tick(rate));
                }
                None => e.pos.y = 0,
            }
        }
        // T56: a body tipped head down by the air suplex comes back level
        // as it lies down (the flight sets it again while it holds the body)
        // T60: one that rears leans back while it fights
        let upright = if espec.rear_deg != 0 && e.state == State::Idle {
            -fx::deg(espec.rear_deg)
        } else {
            0
        };
        e.tilt = fx::approach(e.tilt, upright, fx::deg(self.rules.grab.suplex.settle_deg));
        e.anim.step(false);
        let r = self.floor_radius;
        let p = v3(e.pos.x, 0, e.pos.z);
        if p.len() > r {
            let q = p.norm().scale(r);
            e.pos.x = q.x;
            e.pos.z = q.z;
        }
        if let Some(kind) = spared_now {
            self.events.push(ev("spared", &kind));
        }
        if let Some((c, at, yaw, scale)) = release {
            self.release_bolt(&c, at, yaw, scale);
        }
        if let Some(t) = thrown_landed {
            self.thrown_lands(i, t);
        }
    }

    /// A bolt leaves the caster's mouth aimed at the middle of the hero's
    /// body where the hero stands now (T7).
    fn release_bolt(&mut self, c: &CastSpec, at: V3, yaw: i32, scale: i32) {
        let from = mouth(c, at, yaw, scale);
        let body = model::mm(c.body_mm);
        let target = self.hero.pos.add(v3(0, body / 2, 0));
        let vel = target.sub(from).norm().scale(per_tick(c.speed_mm_s));
        self.bolts.push(Bolt {
            pos: from,
            prev_pos: from,
            vel,
            life: c.life,
            damage: c.damage,
            radius: model::mm(c.radius_mm),
            body,
            rgb: c.rgb,
        });
        self.sound("cast", 0, self.bolts.len() as u32);
    }

    /// Bolts fly straight; one that reaches the hero's body hurts the
    /// hero and is spent. A bolt passes under a jump or beside a step
    /// aside (T7).
    fn bolts_fly(&mut self) {
        let hp = self.hero.pos;
        let mut struck = Vec::new();
        for b in self.bolts.iter_mut() {
            b.prev_pos = b.pos;
            b.pos = b.pos.add(b.vel);
            b.life = b.life.saturating_sub(1);
            let beside = b.pos.sub(hp).len_xz() <= b.radius;
            let level = b.pos.y >= hp.y - b.radius && b.pos.y <= hp.y + b.body + b.radius;
            if beside && level {
                struck.push((b.damage, b.pos.sub(b.vel)));
                b.life = 0;
            }
        }
        self.bolts.retain(|b| b.life > 0 && b.pos.y > 0);
        for (d, from) in struck {
            // T31: a parried bolt is turned aside
            if self.parrying() {
                self.parry_lands("bolt", from);
            } else {
                self.hurt("zap", d, "light", from);
            }
        }
    }

    /// The hero's move lands on every enemy in reach and in its arc during
    /// its hit window, once per enemy per move.
    fn hits(&mut self) {
        let Some(act) = self.hero.act.clone() else {
            return;
        };
        if self.hero.hitstop > 0 {
            return;
        }
        let t = self.hero.anim.tick;
        let (swing_tick, hits_now) = {
            let clip = &self.clips[&act.name];
            (clip.events.phases.map(|p| p[0]), clip.hits_at(t))
        };
        let spec = self.rules.moves[&act.name].clone();
        // the swing is heard whether it lands or not: the miss sound
        if swing_tick == Some(t) {
            let s = if act.name == "whirl" { "whirl" } else { "swing" };
            self.sound(s, 0, act.serial);
        }
        // T30: the ground kick pushes off at its first hit tick, landing or
        // not: its first ticks dodge, then it carries the hero back
        let first_hit = self.clips[&act.name].events.hit.map(|h| h[0]);
        if !spec.air && spec.back_mm > 0 && first_hit == Some(t) {
            self.kick_back(&spec);
        }
        if !hits_now {
            return;
        }
        let reach = model::mm(spec.reach_mm);
        let half_arc = fx::deg(spec.arc_deg) / 2;
        let fwd = facing(self.hero.yaw, 0);
        let hero = self.hero.pos;
        let mut landed = Vec::new();
        for (i, e) in self.enemies.iter().enumerate() {
            if e.state == State::Dead || (e.spent && !e.mercy) || e.under > 0 || act.hit.contains(&e.id) {
                continue;
            }
            let to = e.pos.sub(hero);
            let d = to.len_xz() - e.radius(&self.rules);
            if d > reach || to.y.abs() > fx::mul(fx::int(2), e.scale(&self.rules)) {
                continue;
            }
            let ang = fx::wrap(yaw_of(to) - yaw_of(fwd)).abs();
            if spec.arc_deg < 360 && ang > half_arc && to.len_xz() > e.radius(&self.rules) {
                continue;
            }
            landed.push(i);
        }
        let contact = !landed.is_empty() && act.hit.is_empty();
        for &i in &landed {
            // T31: the beast catches a launcher on the ground: nothing lands,
            // and the hero reels
            let e = &self.enemies[i];
            // T69: the Comet's send-off is the launcher's press, and is
            // caught as the launcher is
            let lifts = spec.launches || (spec.send_mm_s > 0 && !spec.air);
            if lifts && e.spec(&self.rules).parries_launcher && e.state != State::Airborne {
                self.catch_launcher(i);
                return;
            }
            // T33: a move pressed with the button its stance reflects
            let es = e.spec(&self.rules);
            if e.state != State::Dead
                && es
                    .stances
                    .get(e.stance)
                    .is_some_and(|st| st.reflects == spec.press)
            {
                self.reflect(i);
                return;
            }
            // T30: the kick breaks a lunge or a cast, guard or no guard (seen
            // before the hit lands, which may stun it)
            let leaping = e.state == State::Idle && (e.doing("lunge") || e.doing("cast"));
            self.land(i, &act, &spec);
            if spec.disrupts && leaping {
                let clips = &self.clips;
                let e = &mut self.enemies[i];
                if e.state != State::Dead {
                    let dm = &self.models[&e.model];
                    e.bit = true;
                    e.brain.tree.end();
                    e.brain.cooldown = e.brain.cooldown.max(40);
                    e.anim.play(clips, dm, &e.clip("hurt"), 4);
                    let kind = e.kind.clone();
                    self.events.push(ev("disrupted", &kind));
                }
            }
        }
        // T30: an air kick that lands hops the hero up and back off the
        // body, and gives back a jump
        if contact && spec.hop_mm > 0 {
            let g = self.gravity();
            self.hero.vel.y = rise_speed(g, model::mm(spec.hop_mm));
            self.hero.air_jumps = 1;
            self.kick_back(&spec);
            // the body kicked off is bumped up a little and hangs, light,
            // for 90 ticks: the hero comes back down past it to kick again
            let light = g * self.rules.stun.air_gravity_pct / 100;
            let bump = rise_speed(light, model::mm(800));
            for &i in &landed {
                let e = &mut self.enemies[i];
                // T68: not a body the Waterspout hurls
                if e.state == State::Airborne && e.thrown != Some(Throw::Sling) {
                    e.float = e.float.max(90);
                    e.vel.y = e.vel.y.max(bump);
                }
            }
        }
    }

    /// T30: the kick carries the hero back, away from where they face.
    fn kick_back(&mut self, spec: &MoveSpec) {
        let ticks = self.rules.hurt.push_ticks.max(1);
        let back = facing(self.hero.yaw, 0).neg();
        self.hero.knock = back.scale(model::mm(spec.back_mm) / ticks as i32);
        self.hero.knock_ticks = ticks;
    }

    fn land(&mut self, i: usize, act: &Act, spec: &MoveSpec) {
        let stun = self.rules.stun.clone();
        let cap = self.rules.hitstop_cap;
        let push_ticks = self.rules.push_ticks;
        let dm = self.models[&self.enemies[i].model].clone();
        let combo_index = self.hero.combo.presses.len() as i32;
        let finishing = self
            .rules
            .combos
            .iter()
            .find(|k| k.presses == self.hero.combo.presses)
            .map(|k| k.name.clone());
        // T41: the last enemy still fighting kneels to be spared
        let others_fight = self
            .enemies
            .iter()
            .enumerate()
            .any(|(j, o)| j != i && o.state != State::Dead && !o.spent);
        let spare_on = self.spare_on;
        let kneel_pct = self.kneel_pct;
        // T60: in a hush's field a body takes part of the move's stagger
        let (here, me) = (self.enemies[i].pos, self.enemies[i].id);
        let hushed = self.hush_field_at(here, Some(me)).map(|h| h.stagger_pct);
        let stagger = hushed.map_or(spec.stagger, |pct| spec.stagger * pct / 100);
        let e = &mut self.enemies[i];
        let espec = self.rules.enemies[&e.kind].clone();
        let was_mercy = e.mercy;
        // T60: a flier struck while it is off the ground drops
        let flier_up = espec.flies.is_some() && e.state != State::Airborne && e.pos.y > 0;
        let health_before = e.health.max(0);
        let first_contact = self.hero.act.as_ref().is_none_or(|a| a.hit.is_empty());
        let nth_target = self.hero.act.as_ref().map_or(0, |a| a.hit.len() as u32);
        if let Some(a) = self.hero.act.as_mut() {
            a.hit.push(e.id);
        }
        let was_air = e.state == State::Airborne;
        // CS-4: an airborne enemy takes half again; T44: the burrower takes
        // its own share, and a hit in the air breaks its guard at once
        let dmg = match (&espec.burrows, was_air) {
            (Some(b), true) => spec.damage * b.air_damage_pct / 100,
            (_, true) => spec.damage * 3 / 2,
            _ => spec.damage,
        };
        let burrow_broken = was_air && e.leapt;
        if espec.burrows.is_some() && was_air {
            e.leapt = false;
            e.strain = espec.guard;
            e.float = e.float.max(40);
            e.vel.x = 0;
            e.vel.z = 0;
        }
        let dealt = dmg.min(e.health.max(0));
        e.health -= dmg;
        let hs = spec.hitstop.min(cap);
        e.hitstop = hs;
        // the attacker stops once per move, so a spin through three dogs
        // does not stall three times (round 1, R2.4)
        if first_contact {
            self.hero.hitstop = hs;
        }
        // T39: the dive kick stops on the body it strikes and the hero
        // springs off it, an air kick ready to follow
        if first_contact && spec.dive_mm_s > 0 {
            self.hero.dive_hit = true;
            self.hero.vel = v3(
                0,
                rise_speed(per_tick2(self.rules.hero.gravity_mm_s2), model::mm(spec.hop_mm)),
                0,
            );
            self.events.push(ev("dive_hit", &format!("{}", e.id)));
        }
        // CS-9: the hit pushes the target back along the line from the hero
        let away = e.pos.sub(self.hero.pos);
        let away = if away.len_xz() == 0 {
            facing(self.hero.yaw, 0)
        } else {
            v3(away.x, 0, away.z).norm()
        };
        let push = model::mm(spec.push_mm) * espec.push_pct / 100;
        e.knock = away.scale(push / push_ticks as i32);
        e.knock_ticks = push_ticks;
        let mut died = false;
        let killable = match &espec.dies_on_combo {
            Some(c) => finishing.as_deref() == Some(c.as_str()) && spec.launches,
            None => true,
        };
        // T36: a kind with a finisher is not killed by a blow: it kneels
        let mut spent = false;
        let mut kneels = false;
        let mut retreat = false;
        if was_mercy {
            // T41: a blow on a body kneeling to be spared finishes it
            died = true;
            e.mercy = false;
            e.spent = false;
        } else if killable && (e.health <= 0 || espec.dies_on_combo.is_some()) {
            if espec.retreats {
                // T60: the swarm's mother goes under between her phases
                retreat = true;
            } else if !espec.finisher.is_empty() {
                spent = true;
            } else if spare_on && !others_fight {
                kneels = true;
            } else {
                died = true;
            }
        } else if killable
            && spare_on
            && !others_fight
            && espec.finisher.is_empty()
            && e.health * 100 <= espec.health * kneel_pct
        {
            // T51: the staff brings the last one to its knees sooner
            kneels = true;
        } else if e.health <= 0 {
            e.health = 1;
        }
        // T41: the fight log's brutal acts (kit step 4): a finisher taken
        // where a spare was offered; a killing blow of more than twice the
        // health left
        let brutal = if was_mercy {
            Some("finished")
        } else if died && dmg > 2 * health_before {
            Some("overkill")
        } else {
            None
        };
        // T44: the Meteor Kick sends the body flying away as a thrown body;
        // T69: the Comet sends a stunned or downed body from the ground the
        // light throw's way, and not while that throw's lockout holds it
        let toss = Throw::Toss.name();
        let sent = spec.send_mm_s > 0
            && !died
            && !spent
            && !kneels
            && !retreat
            && (spec.air || (e.stunned_like() && !e.locked.contains_key(toss)));
        if sent && !spec.air {
            let lock = self.rules.grab.lockout.get(toss).copied().unwrap_or(0);
            e.locked.insert(toss.to_string(), lock);
        }
        // T68: the Waterspout hurls an airborne body unless its lockout holds
        let slung = spec.sling
            && was_air
            && !died
            && !spent
            && !kneels
            && !retreat
            && !e.locked.contains_key(Throw::Sling.name());
        if sent {
            let g = per_tick2(self.rules.hero.gravity_mm_s2);
            e.state = State::Airborne;
            e.leapt = false;
            e.thrown = Some(Throw::Toss);
            e.thrown_hit.clear();
            e.float = 0;
            e.knock_ticks = 0;
            e.vel = away
                .scale(per_tick(spec.send_mm_s))
                .add(v3(0, rise_speed(g, model::mm(900)), 0));
        }
        let stunned_before = e.stunned_like();
        // every hit shakes the target, sized by the move (round 3): light
        // small and short, launcher the largest
        // a killing blow reacts like any hit, and more visibly than most
        // (round 5: all three playtesters)
        e.shake = spec.shake;
        e.shake_mm = model::mm(spec.shake_mm);
        e.flinch_deg = spec.flinch_deg;
        e.flinch_left = self.rules.flinch_fade;
        let slam_speed = per_tick(self.rules.air.slam_mm_s);
        if died {
            e.state = State::Dead;
            e.anim.play(&self.clips, &dm, &e.clip("dead"), 12);
            e.reaction = "dies";
        } else if retreat {
            e.state = State::Dead;
            e.health = 0;
            e.dead_for = 0;
            e.knock_ticks = 0;
            e.anim.play(&self.clips, &dm, &e.clip("dead"), 12);
            e.reaction = "retreats";
        } else if spent {
            finish::kneel(e, &self.clips, &dm);
        } else if kneels {
            finish::kneel(e, &self.clips, &dm);
            e.mercy = true;
            e.spare_t = 0;
        } else if flier_up {
            // T60: it falls, and lies stunned where it lands
            e.state = State::Airborne;
            e.dropped = true;
            e.vel = V3::ZERO;
            e.float = 0;
            e.knock_ticks = 0;
            e.brain.tree.end();
            e.anim.play(&self.clips, &dm, &e.clip("tumble"), 6);
            e.reaction = "dropped";
        } else if sent && !was_air {
            // T69: the Comet's body flies as a thrown body
            e.anim.play(&self.clips, &dm, &e.clip("tumble"), 6);
            e.reaction = "sent";
        } else if slung {
            // T68: sling.rs aims it, after this hit is told
            e.reaction = "slung";
        } else if (spec.slams || spec.dive_mm_s > 0) && was_air {
            // T6: the slam drives an airborne enemy into the ground; T39:
            // so does the dive kick
            e.vel = v3(0, -slam_speed, 0);
            e.float = 0;
            e.slammed = true;
            e.knock = V3::ZERO;
            e.knock_ticks = 0;
            e.reaction = "slammed";
        } else if spec.launches && stunned_before && e.lift_wait == 0 {
            // CS-5: only a stunned enemy is lifted, and (T21) not again
            // until its relaunch timer has run down on the ground
            e.state = State::Airborne;
            e.lift_wait = stun.relaunch;
            // T70: the Geyser lifts it its own height
            let high = if spec.launch_jumps > 0 {
                spec.launch_jumps * self.rules.hero.jump_mm
            } else {
                stun.launch_mm
            };
            e.vel = v3(
                0,
                rise_speed(per_tick2(self.rules.hero.gravity_mm_s2), model::mm(high)),
                0,
            );
            e.float = 0;
            e.anim.play(&self.clips, &dm, &e.clip("tumble"), 6);
            e.reaction = "launched";
        } else if was_air && spec.lift_mm > 0 {
            // T13, the Updraft: the target and the hero rise again together,
            // and the air string starts over
            let g = per_tick2(self.rules.hero.gravity_mm_s2);
            e.vel = v3(0, rise_speed(g, model::mm(spec.lift_mm)), 0);
            e.float = 0;
            e.reaction = "lifted";
            let hg = g * stun.air_gravity_pct / 100;
            self.hero.vel.y = rise_speed(hg, model::mm(spec.lift_mm));
            self.hero.air_open = true;
            self.hero.air_count = 0;
            if first_contact {
                self.hero.air_chain += 1;
                self.style.longest_air_chain = self.style.longest_air_chain.max(self.hero.air_chain);
            }
        } else if was_air {
            e.float = stun.air_float;
            e.vel.y = e.vel.y.max(ONE / 100);
            e.reaction = "juggled";
            // T6: an air move that lands on an airborne enemy holds the
            // hero up with it and opens the next air move
            if spec.air && !self.hero.grounded {
                self.hero.vel.y = self.hero.vel.y.max(0);
                self.hero.air_open = true;
                if first_contact {
                    self.hero.air_chain += 1;
                    self.style.longest_air_chain = self.style.longest_air_chain.max(self.hero.air_chain);
                }
            }
        } else {
            // one hit stuns a dog (cue 39); a whirl stuns all it reaches;
            // a guard breaks only to a string's worth of stagger (T10, T11)
            let guarded = espec.guard > 0;
            let mut broke = false;
            if guarded && !stunned_before {
                // T60: in a hush's field the stagger is cut, lights to
                // nothing; a guard that breaks only in the air takes none
                // from the ground
                e.strain += match hushed {
                    _ if espec.air_guard && !spec.air => 0,
                    Some(_) => stagger,
                    None => spec.stagger.max(1),
                };
                e.strain_age = 0;
                if e.strain >= espec.guard {
                    e.strain = 0;
                    broke = true;
                }
            }
            let one_hit = if guarded {
                broke
            } else {
                espec.poise == 0 || spec.stuns
            };
            if one_hit || stunned_before {
                e.state = State::Stunned;
                // the injured dog's stun never runs down (R2.5)
                e.stun = if espec.injured { u32::MAX / 2 } else { stun.window };
                e.in_string = !spec.ability && !espec.injured;
            }
            let staggers = if guarded {
                broke || stunned_before
            } else {
                stagger > espec.poise
            };
            if broke {
                // the break is its own beat: the strike that breaks a
                // guard stops longer and sounds apart
                e.hitstop = e.hitstop.max(spec.hitstop + 4).min(cap + 4);
                self.events.push(ev("guard_break", &e.kind));
            }
            if staggers {
                let hurt = e.clip("hurt");
                e.anim.play(&self.clips, &dm, &hurt, clip::blend_for(&hurt));
                e.reaction = if broke { "breaks" } else { "staggers" };
            } else {
                e.reaction = "shakes";
            }
        }
        let e_id = e.id;
        self.style.hit(
            &self.style_rules,
            &HitKind {
                damage: dealt,
                air_move: spec.air,
                airborne_target: was_air,
                nth_target,
                slam: spec.slams,
            },
        );
        let hit_name = format!("hit_{}", spec.hit);
        let rumble = format!(
            "{}_hit",
            if spec.hit == "launch" {
                "launcher"
            } else {
                spec.hit.as_str()
            }
        );
        // the combo rises a semitone a hit, at most five (sound review)
        self.sound(&hit_name, combo_index.clamp(0, 5), e_id);
        self.rumble(&rumble);
        let k = away.scale(KNOCK_MAX * spec.stagger / 2);
        self.knock = self.knock.add(k);
        self.events.push(Event {
            kind: "hit",
            name: act.name.clone(),
            a: e_id as i32,
            b: dmg,
        });
        if died {
            self.events.push(ev("die", &format!("{e_id}")));
        }
        if spent {
            self.events.push(ev("spent", &format!("{e_id}")));
        }
        if kneels {
            self.events.push(ev("kneels", &format!("{e_id}")));
        }
        if burrow_broken {
            let kind = self.enemies[i].kind.clone();
            self.events.push(ev("guard_break", &kind));
        }
        if let Some(why) = brutal {
            self.events.push(ev("brutal", why));
        }
        if retreat {
            self.events.push(ev("retreat", &format!("{e_id}")));
        }
        if flier_up {
            self.events.push(ev("dropped", &format!("{e_id}")));
        }
        // T60: a dive kick that strikes in a hush's field breaks it
        if spec.dive_mm_s > 0 {
            let at = self.enemies[i].pos;
            self.break_fields_at(at);
        }
        if slung {
            self.sling(i);
        }
    }

    /// A lunging dog's bite lands on the hero within reach of its jaw.
    fn bites(&mut self) {
        let hp = self.hero.pos;
        let mut bitten = Vec::new();
        let mut overhead = Vec::new();
        for e in self.enemies.iter_mut() {
            // T44: a leaping burrower bites once if it reaches the hero
            if e.leapt && e.state == State::Airborne && !e.bit && e.hitstop == 0 {
                let reach = fx::mul(model::mm(1300), e.spec(&self.rules).scale_pct * ONE / 100);
                if e.pos.sub(hp).len_xz() <= reach && (e.pos.y - hp.y).abs() <= fx::int(2) {
                    e.bit = true;
                    let spec = e.spec(&self.rules);
                    bitten.push((e.id, spec.bite, spec.hit.clone(), e.pos));
                }
                continue;
            }
            if e.state != State::Idle || !e.doing("lunge") || e.bit || e.hitstop > 0 {
                continue;
            }
            let c = &self.clips[&e.anim.clip];
            // T31: a lunge may strike once in each of its hit windows
            if let Some(k) = c.window_at(e.anim.tick).filter(|&k| k as u32 >= e.struck) {
                let spec = e.spec(&self.rules);
                let reach = fx::mul(model::mm(1300), spec.scale_pct * ONE / 100);
                // T54: high enough in the air, the hero is over the blow;
                // a big body reaches higher
                let over = self
                    .rules
                    .reach_up_mm
                    .get(&spec.model)
                    .is_some_and(|&up| hp.y - e.pos.y > model::mm(up * spec.scale_pct / 100));
                // T60: a flier bites only near the hero's height
                let level = spec
                    .flies
                    .as_ref()
                    .is_none_or(|f| (e.pos.y - hp.y).abs() <= model::mm(f.bite_mm));
                if over && e.pos.sub(hp).len_xz() <= reach {
                    e.struck = k as u32 + 1;
                    e.bit = e.struck as usize >= c.windows();
                    overhead.push(e.id);
                } else if level && e.pos.sub(hp).len_xz() <= reach {
                    e.struck = k as u32 + 1;
                    e.bit = e.struck as usize >= c.windows();
                    let spec = e.spec(&self.rules);
                    bitten.push((e.id, spec.bite, spec.hit.clone(), e.pos));
                }
            }
        }
        for id in overhead {
            self.events.push(ev("over", &format!("{id}")));
        }
        for (id, b, weight, from) in bitten {
            // T31: a blow that meets an open parry is turned aside
            if self.parrying() {
                self.parried(id);
            } else {
                self.hurt("bite", b, &weight, from);
            }
        }
    }

    /// The hero takes a bite or a bolt from `from`: health, the sound, the
    /// rumble and the style meter. T25: a move with super armor plays on
    /// through it, the hero flashing; otherwise the hit stops what the hero
    /// was doing, pushes them back and stuns them for its weight's ticks
    /// ("light", "heavy" or "down"; any hit in the air knocks down), each
    /// weight with its own clip. While knocked down no hit lands.
    pub fn hurt(&mut self, sound: &str, b: i32, weight: &str, from: V3) {
        if self.hero.down && self.hero.stagger > 0 {
            return;
        }
        // T30: the kick's first ticks dodge
        let dodging = self
            .hero
            .act
            .as_ref()
            .is_some_and(|a| self.hero.anim.tick < self.rules.moves[&a.name].dodge_ticks);
        if dodging {
            self.events.push(ev("dodged", "hero"));
            return;
        }
        let hs = self.rules.hurt.clone();
        self.style.bitten(&self.style_rules, b);
        self.hero.health -= b;
        self.sound(sound, 0, 7);
        self.rumble("hurt");
        self.events.push(Event {
            kind: "bitten",
            name: "hero".into(),
            a: b,
            b: self.hero.health,
        });
        let armored = self
            .hero
            .act
            .as_ref()
            .is_some_and(|a| self.rules.moves[&a.name].armor);
        if armored && self.hero.held.is_none() {
            self.hero.hitstop = hs.armor_hitstop;
            self.hero.armor_flash = hs.armor_flash;
            let name = self.hero.act.as_ref().map(|a| a.name.clone()).unwrap_or_default();
            self.events.push(ev("armor", &name));
            return;
        }
        // a hit while reeling, or just after, hurts but does not stagger
        // again (no stun-lock)
        if self.hero.stagger > 0 || self.hero.grace > 0 {
            return;
        }
        self.reel(weight, from);
    }

    /// The hero reels from a blow from `from` by its weight (T25): what
    /// they were doing stops, they are pushed back and stunned, the weight's
    /// clip plays. T31: the beast's catch of a launcher reels them too.
    fn reel(&mut self, weight: &str, from: V3) {
        let hs = self.rules.hurt.clone();
        // T19: a hit makes the hero let go
        self.let_go("hurt");
        let weight = if self.hero.grounded { weight } else { "down" };
        let kind = hs.kind(weight).clone();
        if self.hero.act.take().is_some() || !self.hero.combo.presses.is_empty() {
            self.end_string();
        }
        self.hero.combo.buffer = None;
        self.hero.combo.recovery = 0;
        self.hero.jump_buffer = None;
        self.hero.hitstop = hs.hitstop;
        self.hero.stagger = kind.stun;
        self.hero.down = weight == "down";
        self.hero.grace = hs.grace;
        let away = self.hero.pos.sub(from);
        let away = if away.len_xz() == 0 {
            facing(self.hero.yaw, 0).neg()
        } else {
            v3(away.x, 0, away.z).norm()
        };
        // the hero turns to face the blow, and is pushed back from it
        self.hero.yaw = yaw_of(away.neg());
        self.hero.knock = away.scale(model::mm(kind.push_mm) / hs.push_ticks.max(1) as i32);
        self.hero.knock_ticks = hs.push_ticks;
        self.hero
            .anim
            .play(&self.clips, &self.models["hero"], &kind.clip, 3);
        self.events.push(ev("staggered", weight));
    }

    /// T31: the hero's parry is open: a parry move inside its window, the
    /// hero not reeling.
    pub fn parrying(&self) -> bool {
        self.hero.stagger == 0
            && self.hero.act.as_ref().is_some_and(|a| {
                let t = self.hero.anim.tick;
                self.rules.moves[&a.name]
                    .parry
                    .is_some_and(|[from, to]| t >= from && t <= to)
            })
    }

    /// T31: a parry turns aside enemy `id`'s blow. Nothing reaches the hero;
    /// the rest of its lunge is spent; its guard takes the parry's strain
    /// and breaks at its guard, stunning it (a body with no guard is
    /// stunned at once, as one hit stuns it); a guard that holds staggers
    /// back and rests before it leaps again.
    fn parried(&mut self, id: u32) {
        let Some(i) = self.enemies.iter().position(|e| e.id == id) else {
            return;
        };
        let ps = self.rules.parry.clone();
        let window = self.rules.stun.window;
        let espec = self.rules.enemies[&self.enemies[i].kind].clone();
        let dm = self.models[&self.enemies[i].model].clone();
        if espec.chain {
            // T33: the chain goes on; every strike parried in a row breaks
            // it open
            let windows = self.clips[&self.enemies[i].anim.clip].windows() as u32;
            let e = &mut self.enemies[i];
            e.hitstop = ps.enemy_hitstop;
            e.chained += 1;
            let kind = e.kind.clone();
            let at = e.pos;
            let all = e.chained >= windows;
            if all {
                e.bit = true;
                e.chained = 0;
                e.brain.tree.end();
                e.brain.cooldown = e.brain.cooldown.max(ps.rest);
                e.state = State::Stunned;
                e.stun = window;
                e.in_string = false;
                e.reaction = "breaks";
                e.anim.play(&self.clips, &dm, &e.clip("hurt"), 0);
                self.events.push(ev("chain_broken", &kind));
            } else {
                e.reaction = "parried";
            }
            self.events.push(ev("parried", &kind));
            self.parry_lands(&kind, at);
            return;
        }
        let e = &mut self.enemies[i];
        e.bit = true;
        e.brain.tree.end();
        e.brain.cooldown = e.brain.cooldown.max(ps.rest);
        e.hitstop = ps.enemy_hitstop;
        e.knock_ticks = 0;
        let broke = if espec.guard > 0 {
            // T60: a guard only air hits break takes nothing from a parry
            e.strain += if espec.air_guard { 0 } else { ps.strain };
            e.strain_age = 0;
            e.strain >= espec.guard
        } else {
            true
        };
        let kind = e.kind.clone();
        if broke {
            e.strain = 0;
            e.state = State::Stunned;
            e.stun = window;
            e.in_string = false;
            e.reaction = "breaks";
        } else {
            e.hold = ps.hold;
            e.reaction = "parried";
        }
        e.anim.play(&self.clips, &dm, &e.clip("hurt"), 0);
        let at = e.pos;
        if broke && espec.guard > 0 {
            self.events.push(ev("guard_break", &kind));
        }
        self.events.push(ev("parried", &kind));
        self.parry_lands(&kind, at);
    }

    /// T31: the hero's side of a parry that lands, on a blow or a bolt: a
    /// stop, the gold flash, the sound, the rumble, style, and the riposte,
    /// which the next move may cut short almost at once.
    fn parry_lands(&mut self, what: &str, from: V3) {
        let ps = self.rules.parry.clone();
        self.hero.hitstop = ps.hitstop;
        self.hero.parry_flash = ps.flash;
        let to = from.sub(self.hero.pos);
        if to.len_xz() > 0 {
            self.hero.yaw = yaw_of(to);
        }
        self.style.parried(&self.style_rules);
        self.sound("parry", 0, 11);
        self.rumble("parry");
        self.events.push(ev("parry", what));
        self.serial += 1;
        self.hero.act = Some(Act {
            name: "riposte".to_string(),
            serial: self.serial,
            hit: Vec::new(),
            capped: false,
            ends_string: false,
            snap: 0,
            snap_ticks: 0,
        });
        self.hero
            .anim
            .play(&self.clips, &self.models["hero"], "riposte", 2);
    }

    /// T31: the beast catches a launcher: no damage, no lift; it stands out
    /// of any stun with its claws crossed, its strain cleared, and may strike
    /// as soon as the catch ends; the hero reels as from a heavy blow.
    fn catch_launcher(&mut self, i: usize) {
        let ps = self.rules.parry.clone();
        let dm = self.models[&self.enemies[i].model].clone();
        let hero = self.hero.pos;
        let e = &mut self.enemies[i];
        if let Some(a) = self.hero.act.as_mut() {
            a.hit.push(e.id);
        }
        e.state = State::Idle;
        e.stun = 0;
        e.in_string = false;
        e.strain = 0;
        e.knock_ticks = 0;
        e.vel = V3::ZERO;
        e.yaw = yaw_of(hero.sub(e.pos));
        e.hold = ps.catch_hold;
        e.hitstop = ps.enemy_hitstop;
        e.brain.tree.end();
        e.brain.cooldown = 0;
        e.reaction = "catches";
        e.anim.play(&self.clips, &dm, &e.clip("parry"), 0);
        let (kind, at) = (e.kind.clone(), e.pos);
        self.events.push(ev("caught", &kind));
        self.sound("parry", -5, 13);
        self.rumble("hurt");
        self.reel("heavy", at);
    }

    /// T33: the keeper's stance turns a move back on the hero: nothing
    /// lands, and the hero takes `reflect_damage` and reels as from a heavy
    /// blow (super armor takes the damage and plays on).
    fn reflect(&mut self, i: usize) {
        let e = &self.enemies[i];
        let (id, at) = (e.id, e.pos);
        let dmg = e.spec(&self.rules).reflect_damage;
        let mark = e.spec(&self.rules).stances[e.stance].mark.clone();
        if let Some(a) = self.hero.act.as_mut() {
            a.hit.push(id);
        }
        self.events.push(ev("reflected", &mark));
        self.sound("parry", -7, 17);
        self.hurt("zap", dmg, "heavy", at);
    }

    // ------------------------------------------------------------ words

    /// What the tick did, in words, for the harness (M0.3): each body's
    /// clip, frame and phase, hit-stop, state, reaction and tree node.
    /// A body's pose in words: its three most-turned joints, in degrees,
    /// so a playtester reading text can see a recoil or a raised arm
    /// (round 3, R3.1).
    pub fn pose_words(model: &Model, pose: &Pose) -> String {
        let mut j: Vec<(i32, String)> = model
            .joints
            .iter()
            .zip(pose.iter())
            .flat_map(|(jt, a)| {
                ["x", "y", "z"].iter().enumerate().map(move |(k, ax)| {
                    let d = fx::wrap(a[k]) * 360 / fx::TURN;
                    (d, format!("{}.{}{:+}", jt.name, ax, d))
                })
            })
            .filter(|(d, _)| d.abs() >= 15)
            .collect();
        j.sort_by_key(|(d, n)| (-d.abs(), n.clone()));
        j.into_iter()
            .take(3)
            .map(|(_, n)| n)
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn describe(&self) -> String {
        let h = &self.hero;
        let clip = &self.clips[&h.anim.clip];
        let mut s = format!(
            "t{:05} hero {}@{} {} hs{} stam{} hp{}{}{}",
            self.tick,
            h.anim.clip,
            h.anim.tick,
            if clip.events.phases.is_some() {
                clip.phase(h.anim.tick)
            } else {
                "-"
            },
            h.hitstop,
            h.stamina / 100,
            h.health,
            if h.combo.presses.is_empty() {
                String::new()
            } else {
                format!(" string[{}]", h.combo.presses.join(","))
            },
            if h.combo.recovery > 0 {
                format!(" recovery{}", h.combo.recovery)
            } else {
                String::new()
            },
        );
        let hp = h.anim.pose(&self.clips, &self.models["hero"]);
        s.push_str(&format!(
            " pose[{}]",
            World::pose_words(&self.models["hero"], &hp)
        ));
        for e in &self.enemies {
            let dm = &self.models[&e.model];
            let ep = e.pose_now(&self.clips, dm, self.rules.flinch_fade);
            let ec = &self.clips[&e.anim.clip];
            s.push_str(&format!(
                " | {}{} {} {}@{} pose[{}] hs{}{} hp{} node:{}{}",
                e.kind,
                e.id,
                e.state.name(),
                e.anim.clip,
                ec.local(e.anim.tick),
                World::pose_words(dm, &ep),
                e.hitstop,
                if e.shake > 0 || e.flinch_left > 0 {
                    format!(
                        "{}{}",
                        if e.shake > 0 {
                            format!(" shake{}", e.shake)
                        } else {
                            String::new()
                        },
                        if e.flinch_left > 0 {
                            format!(
                                " flinch{}deg",
                                e.flinch_deg * e.flinch_left as i32 / self.rules.flinch_fade.max(1) as i32
                            )
                        } else {
                            String::new()
                        }
                    )
                } else {
                    String::new()
                },
                e.health,
                e.brain.node,
                if e.stun > 100_000 {
                    " stun-lasting".to_string()
                } else if e.stun > 0 {
                    format!(" stun{}", e.stun)
                } else {
                    String::new()
                },
            ));
        }
        s
    }
}

impl World {
    /// One tick as data, for the journal's animations (CS-15): the same
    /// fields `describe` puts in words, plus each tree's lit nodes.
    pub fn snapshot(&self, events: &[Event]) -> serde_json::Value {
        let h = &self.hero;
        let clip = &self.clips[&h.anim.clip];
        serde_json::json!({
            "t": self.tick,
            "hero": {
                "clip": h.anim.clip, "frame": h.anim.tick, "len": clip.len,
                "phase": clip.phase(h.anim.tick), "hitstop": h.hitstop,
                "stamina": h.stamina, "health": h.health,
                "string": h.combo.presses, "recovery": h.combo.recovery,
                "y_mm": h.pos.y * 1000 / ONE, "grounded": h.grounded,
            },
            "enemies": self.enemies.iter().map(|e| {
                let tr = e.brain.tree.trace();
                serde_json::json!({
                    "id": e.id, "kind": e.kind, "state": e.state.name(),
                    "clip": e.anim.clip, "frame": e.anim.tick, "hitstop": e.hitstop,
                    "shake": e.shake, "stun": e.stun, "health": e.health,
                    "node": e.brain.node, "reaction": e.reaction,
                    "y_mm": e.pos.y * 1000 / ONE,
                    "active": tr.active, "held": tr.held, "failed": tr.failed,
                })
            }).collect::<Vec<_>>(),
            "events": events.iter().map(|e| serde_json::json!({"kind": e.kind, "name": e.name})).collect::<Vec<_>>(),
        })
    }
}

impl Default for World {
    fn default() -> Self {
        World::new()
    }
}

/// The press a tick's new buttons ask for, light first.
pub fn press_of(pressed: u32) -> Option<&'static str> {
    if pressed & B_PARRY != 0 {
        Some("parry")
    } else if pressed & B_LIGHT != 0 {
        Some("light")
    } else if pressed & B_HEAVY != 0 {
        Some("heavy")
    } else if pressed & B_LAUNCH != 0 {
        Some("launcher")
    } else {
        None
    }
}

/// The yaw that faces along a direction on the ground (0 faces -z).
pub fn yaw_of(d: V3) -> i32 {
    crate::geom::yaw_pitch_of(v3(d.x, 0, d.z)).0
}
