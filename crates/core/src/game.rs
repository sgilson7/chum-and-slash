//! The game around the fight: screens, the prologue's four arenas with
//! their cutscenes, checkpoints and tutorials, the sandbox, input from keys,
//! mouse and pads, the camera, and what the page draws (M1, M5, M7).
//!
//! The page reports raw input and draws what this module returns; every
//! choice (which button is which action, when a cutscene ends, where the
//! camera sits) is made here.

use crate::fx::{self, ONE};
use crate::geom::{facing, v3};
use crate::model::{mm, rgb255};
use crate::render::{self, Batch, Camera, Finished};
use crate::scene::{self, Backdrop};
use crate::ticks::Clock;
use crate::tutorial::{Beat, Tutorial};
use crate::world::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

pub mod bridge;
pub mod moves;
pub mod pads;
pub mod run;
pub use run::{FightLog, Talk, TalkSpec};

pub const ARENAS_JSON: &str = include_str!("../../../data/arenas.json");
pub const PADS_JSON: &str = include_str!("../../../data/pads.json");
pub const LOOK_JSON: &str = include_str!("../../../data/look.json");
pub const TEXT_JSON: &str = include_str!("../../../data/text.json");
pub const MUSIC_JSON: &str = include_str!("../../../data/music.json");

/// T17: the background track's volume scale and where it starts.
#[derive(Debug, Clone, Deserialize)]
pub struct MusicSpec {
    pub max: i32,
    pub volume: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SpawnSpec {
    pub kind: String,
    pub x_mm: i32,
    pub z_mm: i32,
    #[serde(default)]
    pub tree: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArenaSpec {
    pub id: String,
    pub title: String,
    pub lines: Vec<String>,
    pub spawn: Vec<SpawnSpec>,
    pub beats: Vec<Beat>,
    pub strip: Vec<String>,
    /// how many dogs may attack at once (T8); one when unsaid
    #[serde(default = "one_attacker")]
    pub attackers: usize,
    /// T14: the chapter it belongs to, and its stop on the story map
    /// (thousandths of the map's side)
    #[serde(default)]
    pub chapter: String,
    #[serde(default)]
    pub map: [i32; 2],
    pub sky: [i32; 3],
    pub fog: [i32; 3],
    pub backdrop: Backdrop,
    /// T28: a training drill: won when every step is done, its steps in
    /// order and only by their prompts; and the stop its road leaves from
    /// on the map (the training branch leaves from Arena 3)
    #[serde(default)]
    pub drill: bool,
    /// T51: a drill for a weapon's strings is fought with that weapon
    #[serde(default)]
    pub weapon: String,
    #[serde(default)]
    pub from: Option<String>,
    /// T60 (act four, ST-Q86 A): the waves after the first (`spawn`), each
    /// arriving once the one before has fallen
    #[serde(default)]
    pub waves: Vec<Vec<SpawnSpec>>,
    /// T60: the number it shows on the map and in the list (act four's
    /// arenas are 22 to 30, though they come after the drills); 0 for its
    /// place in the list
    #[serde(default)]
    pub number: usize,
}

fn one_attacker() -> usize {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct SandboxSpec {
    pub title: String,
    pub sky: [i32; 3],
    pub fog: [i32; 3],
    pub backdrop: Backdrop,
}

#[derive(Debug, Clone, Deserialize)]
struct ArenasFile {
    arenas: Vec<ArenaSpec>,
    sandbox: SandboxSpec,
    #[serde(default)]
    chapters: Vec<ChapterSpec>,
    #[serde(default)]
    map: MapSpec,
    /// T33: the worlds the story is split into, each with its own map
    #[serde(default)]
    worlds: Vec<WorldSpec>,
}

/// T33: a world of the story: its number and its title; each chapter names
/// the world it is in.
#[derive(Debug, Clone, Deserialize)]
pub struct WorldSpec {
    pub id: u32,
    pub title: String,
}

fn world_one() -> u32 {
    1
}

/// T14: a chapter of the story menu: its title and where its name sits on
/// the map.
#[derive(Debug, Clone, Deserialize)]
pub struct ChapterSpec {
    pub id: String,
    pub title: String,
    pub label_at: [i32; 2],
    /// T33: the world it is in (1 when unsaid)
    #[serde(default = "world_one")]
    pub world: u32,
}

/// T14: the story map's numbers: its side, a stop's radius, and where a
/// stop's name and grade sit from it.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MapSpec {
    pub side: i32,
    pub r: i32,
    /// T28: a training drill's stop, smaller: 23 of them share a corner
    #[serde(default)]
    pub drill_r: i32,
    pub name_below: i32,
    pub mark_right: i32,
    /// T43: the drawn city under the fights' map
    #[serde(default)]
    pub picture: String,
}

/// T60: act four's world (World 9): its arenas open in turn from Arena 21's,
/// as World 1's and 2's do; worlds 3 to 8 are act three's routes.
pub const ACT_FOUR: u32 = 9;

/// T14: the style grades best first; a save keeps one letter a fight, or
/// `-` for a fight not yet won.
pub const GRADES: &str = "SABCD";
pub const UNPLAYED: char = '-';

#[derive(Debug, Clone, Deserialize)]
pub struct Pads {
    pub keys: BTreeMap<String, String>,
    pub pad: BTreeMap<String, String>,
    pub dead_zone_pct: i32,
    pub look_px_per_turn: i32,
    pub stick_look_deg: i32,
    pub skip_hold: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Look {
    pub light_dir: [i32; 3],
    pub light: [i32; 3],
    pub ink: [i32; 3],
    pub ink_size: [i32; 3],
    pub bands: [i32; 4],
    pub ambient: [i32; 3],
    pub ground: [i32; 3],
    pub fog_m: [i32; 2],
    pub stripe_count: i32,
    pub stripe_brown: [i32; 3],
    pub camera: CameraSpec,
}

/// The fight camera (T1): up and to the hero's side, far enough back for a
/// landscape view of the hero, the swing and the target.
#[derive(Debug, Clone, Deserialize)]
pub struct CameraSpec {
    pub distance_mm: i32,
    pub side_mm: i32,
    pub height_mm: i32,
    pub fov_deg: i32,
    pub lock_lean_pct: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Menu,
    Cutscene,
    Fight,
    Won,
    Lost,
    Sandbox,
    Paused,
    /// T41: a story scene after a story fight, the ending, the story menu
    Talk,
    Ending,
    /// T74: a cutscene between a story choice and the next fight
    Bridge,
    Journal,
    /// T57: the pause card's list of moves and strings, with videos
    Moves,
    /// T58: the controllers the browser reports, and pairing one
    Controllers,
}

impl Screen {
    pub fn name(self) -> &'static str {
        match self {
            Screen::Title => "title",
            Screen::Menu => "menu",
            Screen::Cutscene => "cutscene",
            Screen::Fight => "fight",
            Screen::Won => "won",
            Screen::Lost => "lost",
            Screen::Sandbox => "sandbox",
            Screen::Paused => "paused",
            Screen::Talk => "talk",
            Screen::Ending => "ending",
            Screen::Bridge => "bridge",
            Screen::Journal => "journal",
            Screen::Moves => "moves",
            Screen::Controllers => "controllers",
        }
    }
}

/// The action a mapped name sets.
pub fn action_bit(name: &str) -> u32 {
    match name {
        "light" => B_LIGHT,
        "heavy" => B_HEAVY,
        "launcher" => B_LAUNCH,
        "jump" => B_JUMP,
        "mod" => B_MOD,
        "lock" => B_LOCK,
        "cycle" => B_CYCLE,
        "cycle_back" => B_CYCLE_BACK,
        "grab" => B_GRAB,
        "parry" => B_PARRY,
        "sprint" => B_SPRINT,
        "skip" => B_SKIP,
        "fwd" => B_FWD,
        "back" => B_BACK,
        "left" => B_LEFT,
        "right" => B_RIGHT,
        _ => 0,
    }
}

/// Which kind of pad an id names: Sony's vendor id or name means the
/// PlayStation buttons; anything else gets Xbox's.
pub fn pad_kind(id: &str) -> &'static str {
    let l = id.to_ascii_lowercase();
    if l.contains("054c") || l.contains("dualsense") || l.contains("playstation") {
        "playstation"
    } else {
        "xbox"
    }
}

/// Cutscene lines go on by themselves after this many ticks (6 s).
pub const LINE_TICKS: u32 = 360;

#[derive(Debug, Clone)]
pub struct Game {
    pub world: World,
    pub screen: Screen,
    paused_from: Screen,
    clock: Clock,
    pub arenas: Vec<ArenaSpec>,
    pub sandbox: SandboxSpec,
    pub pads: Pads,
    pub look: Look,
    pub text: BTreeMap<String, String>,
    pub arena: usize,
    pub in_sandbox: bool,
    /// T28: ticks since a drill's last step was done
    pub drill_done: u32,
    /// T29: the menu button a pad has focused, the screen it belongs to,
    /// and the stick's last direction (a move is a new push)
    pub focus: usize,
    pub(crate) focus_on: &'static str,
    menu_stick: i32,
    /// T16: the page found a software renderer, so the stage leaves out
    /// its grass (each tuft costs vertices such a renderer cannot afford)
    pub low_detail: bool,
    backdrop_now: Option<Backdrop>,
    pub line: usize,
    pub line_t: u32,
    pub skip_t: u32,
    pub checkpoint: Option<World>,
    pub tutorial: Tutorial,
    pub passed: BTreeSet<String>,
    keys: BTreeSet<String>,
    tapped: BTreeSet<String>,
    look_dx: i32,
    look_dy: i32,
    pad_buttons: Vec<bool>,
    pad_tapped: Vec<bool>,
    pad_axes: Vec<i32>,
    pub device: &'static str,
    prev_bits: u32,
    pending: Vec<Event>,
    pub alpha: i32,
    pub aspect: i32,
    pub scenery: Finished,
    pub scenery_version: u32,
    pub dynamic: Finished,
    sky: [i32; 3],
    fog: [i32; 3],
    pub fights_done: u32,
    /// T14: the story menu's chapters and map, the fight picked in it, and
    /// the best grade won in each fight (kept by the page between visits)
    pub chapters: Vec<ChapterSpec>,
    pub worlds: Vec<WorldSpec>,
    pub map: MapSpec,
    pub picked: usize,
    pub best: Vec<Option<char>>,
    /// T17: the background track: playing or not, and its volume of
    /// `music.max`
    pub music: MusicSpec,
    pub music_on: bool,
    pub music_volume: i32,
    /// T41: the story (data/story/), the run (its part of the save), whether
    /// the fight under way is the run's, this fight's log, the scene or
    /// ending playing, the scene being reread, the save's change count, a
    /// save this build refused, and an Enter press for the talk screen
    pub tale: crate::story::Loaded,
    pub run: Option<crate::save::StorySave>,
    pub in_story: bool,
    pub log: FightLog,
    pub talk_now: Option<Talk>,
    pub ending_now: Option<(usize, usize)>,
    pub reading: Option<usize>,
    pub save_serial: u32,
    pub refused: Option<(String, String)>,
    pub talk: TalkSpec,
    enter: bool,
    /// T43: the fights menu shows the drills only (the training menu)
    pub menu_drills: bool,
    /// T51 (CS-Q42, CS-Q43): every ending reached, and the skin and weapon
    /// chosen ("" for the hero's own look and the tool)
    pub endings: Vec<String>,
    pub skin: String,
    pub weapon: String,
    /// T52: the playtest switch (the page's `?playtest`): shows a button
    /// that opens every fight, skin and weapon; `open_all` once pressed
    /// (this visit only; the endings it reaches are saved)
    pub playtest: bool,
    pub open_all: bool,
    /// T78: the `?for=` word of the link the game was loaded by ("" for
    /// the game everyone gets); a skin held by a link opens only here
    pub link: String,
    /// T53: on the fights menu, Start moves the pad into the hero picker
    pub hero_pad: bool,
    /// T55: the corner window showing how the story's numbers just changed
    pub stat_pop: Option<run::StatPop>,
    /// T42: act three's routes, and whether the fight under way is one
    pub act3: run::Act3Spec,
    pub in_act3: bool,
    /// T47: the cutscenes, and ticks into the shot showing
    pub cutscenes: run::CutsceneSpec,
    pub cut_t: u32,
    /// T74: the cutscene kit, the cutscene playing, whether cutscenes play
    /// at all (on; off only to prove they change no fight), whether the
    /// arena now beginning was reached through one, and so the lines of
    /// its introduction left out
    pub kit: bridge::Kit,
    pub bridge: Option<bridge::Bridge>,
    pub bridges_on: bool,
    bridged: bool,
    pub intro_skip: Vec<usize>,
    /// T57: the Moves screen's list, its picked entry, and a demo under way
    pub movelist: moves::MoveList,
    pub moves_at: usize,
    pub demo: Option<moves::Demo>,
    /// every entry's video id, any weapon's (for tools/move_videos.py)
    pub demo_ids: Vec<String>,
    /// T58: the controllers the browser reported this frame, the one
    /// paired (saved; none reads the first standard one), whether the
    /// Controllers screen waits for a press to pair, whether the pad just
    /// paired is still holding that press, the slot read, each slot's
    /// buttons last frame, and the card the screen goes back to
    pub pads_seen: Vec<pads::PadSeen>,
    pub paired: Option<crate::save::PadPair>,
    pub pad_wait: bool,
    pad_quiet: bool,
    pub pad_read: Option<u32>,
    pad_prev: BTreeMap<u32, Vec<bool>>,
    pads_from: Screen,
    /// the scripted player's hurts by what struck it (tests only)
    #[cfg(test)]
    pub hurt_by: BTreeMap<String, i32>,
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}

impl Game {
    pub fn new() -> Game {
        let file: ArenasFile = serde_json::from_str(ARENAS_JSON).expect("arenas.json is checked by its test");
        let music: MusicSpec = serde_json::from_str(MUSIC_JSON).expect("music.json is checked by its test");
        let pads: Pads = serde_json::from_str(PADS_JSON).expect("pads.json is checked by its test");
        let look: Look = serde_json::from_str(LOOK_JSON).expect("look.json is checked by its test");
        let text: BTreeMap<String, String> =
            serde_json::from_str::<BTreeMap<String, serde_json::Value>>(TEXT_JSON)
                .expect("text.json is checked by its test")
                .into_iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                .collect();
        let n_arenas = file.arenas.len();
        let sky = file.sandbox.sky;
        let fog = file.sandbox.fog;
        let mut g = Game {
            world: World::new(),
            screen: Screen::Title,
            paused_from: Screen::Fight,
            clock: Clock::default(),
            arenas: file.arenas,
            sandbox: file.sandbox,
            pads,
            look,
            text,
            arena: 0,
            in_sandbox: false,
            drill_done: 0,
            focus: 0,
            focus_on: "",
            menu_stick: 0,
            line: 0,
            line_t: 0,
            skip_t: 0,
            checkpoint: None,
            tutorial: Tutorial::none(),
            passed: BTreeSet::new(),
            keys: BTreeSet::new(),
            tapped: BTreeSet::new(),
            look_dx: 0,
            look_dy: 0,
            pad_buttons: Vec::new(),
            pad_tapped: Vec::new(),
            pad_axes: Vec::new(),
            device: "keyboard",
            prev_bits: 0,
            pending: Vec::new(),
            alpha: 0,
            aspect: ONE * 16 / 9,
            scenery: (Vec::new(), Vec::new()),
            scenery_version: 0,
            dynamic: (Vec::new(), Vec::new()),
            sky,
            fog,
            fights_done: 0,
            best: vec![None; n_arenas],
            chapters: file.chapters,
            worlds: file.worlds,
            map: file.map,
            picked: 0,
            music: music.clone(),
            music_on: true,
            music_volume: music.volume,
            low_detail: false,
            backdrop_now: None,
            tale: crate::story::shipped(),
            run: None,
            in_story: false,
            log: FightLog::default(),
            talk_now: None,
            ending_now: None,
            reading: None,
            save_serial: 0,
            refused: None,
            talk: Game::talk_spec(),
            enter: false,
            menu_drills: false,
            endings: Vec::new(),
            skin: String::new(),
            weapon: String::new(),
            playtest: false,
            open_all: false,
            link: String::new(),
            hero_pad: false,
            stat_pop: None,
            act3: Game::act3_spec(),
            in_act3: false,
            cutscenes: Game::cutscene_spec(),
            cut_t: 0,
            kit: bridge::Kit::shipped(),
            bridge: None,
            bridges_on: true,
            bridged: false,
            intro_skip: Vec::new(),
            movelist: moves::MoveList::shipped(),
            moves_at: 0,
            demo: None,
            demo_ids: moves::every_entry().into_iter().map(|e| e.id).collect(),
            pads_seen: Vec::new(),
            paired: None,
            pad_wait: false,
            pad_quiet: false,
            pad_read: None,
            pad_prev: BTreeMap::new(),
            pads_from: Screen::Title,
            #[cfg(test)]
            hurt_by: BTreeMap::new(),
        };
        let b = g.sandbox.backdrop.clone();
        g.build_scenery(&b);
        g
    }

    pub fn t(&self, key: &str) -> String {
        self.text.get(key).cloned().unwrap_or_else(|| key.to_string())
    }

    fn build_scenery(&mut self, b: &Backdrop) {
        let mut batch = Batch::new();
        let mut b = b.clone();
        b.sky = self.sky;
        b.fog = self.fog;
        scene::backdrop(&b, !self.low_detail, &mut batch);
        self.backdrop_now = Some(b.clone());
        self.scenery = batch.finish();
        self.scenery_version += 1;
        self.world.floor_radius = fx::int(b.floor_m);
    }

    // ------------------------------------------------------------ input

    pub fn key(&mut self, code: &str, down: bool) {
        // T41: on the talk screen keys 1 to 4 choose an answer and Enter
        // goes on, as light does (T74: in a cutscene too)
        if down && matches!(self.screen, Screen::Talk | Screen::Ending | Screen::Bridge) {
            if code == "Enter" || code == "NumpadEnter" {
                self.enter = true;
            } else if let Some(n) = code.strip_prefix("Digit").and_then(|d| d.parse::<usize>().ok()) {
                if (1..=4).contains(&n) && self.screen == Screen::Talk {
                    let _ = self.choose(n - 1);
                }
            }
        }
        // T57: Escape goes back from the Moves screen to the pause card
        if down && code == "Escape" && self.screen == Screen::Moves {
            self.moves_back();
        }
        // T58: Escape stops the Controllers screen waiting, or goes back
        if down && code == "Escape" && self.screen == Screen::Controllers {
            self.pads_escape();
        }
        if down {
            self.keys.insert(code.to_string());
            self.tapped.insert(code.to_string());
            self.device = "keyboard";
        } else {
            self.keys.remove(code);
        }
    }

    pub fn mouse(&mut self, dx: i32, dy: i32) {
        self.look_dx += dx;
        self.look_dy += dy;
    }

    /// A standard-mapped pad's buttons (pressed or not) and axes (Q16).
    pub fn pad(&mut self, buttons: Vec<bool>, axes: Vec<i32>, id: &str) {
        if buttons.iter().any(|b| *b) || axes.iter().any(|a| a.abs() > ONE / 2) {
            self.device = pad_kind(id);
        }
        let n = buttons.len().max(self.pad_tapped.len());
        let mut tapped = vec![false; n];
        for (i, b) in buttons.iter().enumerate() {
            let was = self.pad_buttons.get(i).copied().unwrap_or(false);
            tapped[i] = (*b && !was) || self.pad_tapped.get(i).copied().unwrap_or(false);
        }
        self.pad_tapped = tapped;
        self.pad_buttons = buttons;
        self.pad_axes = axes;
    }

    fn dead(&self, v: i32) -> i32 {
        let dz = ONE * self.pads.dead_zone_pct / 100;
        if v.abs() < dz {
            0
        } else {
            v
        }
    }

    /// The action bits held or tapped since the last frame.
    pub fn bits(&self) -> u32 {
        let mut b = 0;
        for k in self.keys.iter().chain(self.tapped.iter()) {
            if let Some(a) = self.pads.keys.get(k) {
                b |= action_bit(a);
            }
        }
        for (i, on) in self.pad_buttons.iter().enumerate() {
            if *on || self.pad_tapped.get(i).copied().unwrap_or(false) {
                if let Some(a) = self.pads.pad.get(&i.to_string()) {
                    b |= action_bit(a);
                }
            }
        }
        b
    }

    fn input(&mut self, bits: u32, first: bool) -> Input {
        let ax = |g: &Game, i: usize| g.dead(g.pad_axes.get(i).copied().unwrap_or(0));
        let turn_px = fx::TURN / self.pads.look_px_per_turn.max(1);
        let stick_look = fx::deg(self.pads.stick_look_deg);
        let (mut ly, mut lp) = (0, 0);
        if first {
            ly = -self.look_dx * turn_px;
            lp = -self.look_dy * turn_px;
            self.look_dx = 0;
            self.look_dy = 0;
        }
        ly -= fx::mul(ax(self, 2), stick_look);
        lp -= fx::mul(ax(self, 3), stick_look);
        Input {
            bits,
            stick_x: ax(self, 0),
            stick_z: -ax(self, 1),
            look_yaw: ly,
            look_pitch: lp,
        }
    }

    // ------------------------------------------------------------ time

    /// One display frame: runs the fixed ticks the time allows.
    pub fn frame(&mut self, now_us: i64) {
        let bits = self.bits();
        let ticks = self.clock.frame(now_us, bits);
        for (k, b) in ticks.iter().enumerate() {
            let input = self.input(*b, k == 0);
            self.step(input);
        }
        if !ticks.is_empty() {
            self.tapped.clear();
            self.pad_tapped.clear();
        }
        self.alpha = self.clock.alpha();
    }

    pub fn step(&mut self, input: Input) {
        // T57: a demo presses its own buttons
        let input = if self.demo.is_some() && self.screen == Screen::Fight {
            self.demo_input()
        } else {
            input
        };
        let pressed = input.bits & !self.prev_bits;
        self.prev_bits = input.bits;
        self.stat_pop_tick();
        match self.screen {
            Screen::Cutscene => self.cutscene_tick(input, pressed),
            Screen::Talk => self.talk_tick(input, pressed),
            Screen::Ending => self.ending_tick(input, pressed),
            Screen::Bridge => self.bridge_tick(input, pressed),
            Screen::Fight => {
                // CS-13, T36: skip ends a finisher instead of pausing
                if pressed & B_SKIP != 0 && self.world.finish.is_some() {
                    self.world.skip_finish();
                    let ev = std::mem::take(&mut self.world.events);
                    self.keep(ev);
                    return;
                }
                if pressed & B_SKIP != 0 {
                    self.paused_from = Screen::Fight;
                    self.screen = Screen::Paused;
                    return;
                }
                let ev = self.tutorial.tick(&mut self.world, input, pressed);
                self.keep(ev);
                if self.world.hero.health <= 0 {
                    self.screen = Screen::Lost;
                    self.pending.push(Event {
                        kind: "screen",
                        name: "lost".into(),
                        a: ONE,
                        b: ONE,
                    });
                } else if self.arenas[self.arena].drill {
                    // T28: a drill is won a second after its last step
                    // (T56: counted from the end of the air suplex's
                    // flight, so its smash is seen)
                    if self.tutorial.finished() && self.world.suplex.is_none() {
                        self.drill_done += 1;
                        if self.demo.is_some() {
                            self.demo_tick();
                        } else if self.drill_done > 60 {
                            self.fights_done += 1;
                            self.record_grade();
                            self.screen = Screen::Won;
                        }
                    }
                } else if self.world.enemies.iter().all(|e| e.state == State::Dead)
                    && self.world.waves.is_empty()
                    && self.tutorial.fight_t > 60
                {
                    let dead_long = self.world.enemies.iter().all(|e| e.dead_for > 90);
                    if dead_long {
                        self.passed = self.tutorial.passed.clone();
                        self.fights_done += 1;
                        self.record_grade();
                        self.screen = Screen::Won;
                    }
                }
            }
            Screen::Sandbox => {
                if pressed & B_SKIP != 0 && self.world.finish.is_some() {
                    self.world.skip_finish();
                    let ev = std::mem::take(&mut self.world.events);
                    self.keep(ev);
                    return;
                }
                if pressed & B_SKIP != 0 {
                    self.paused_from = Screen::Sandbox;
                    self.screen = Screen::Paused;
                    return;
                }
                let ev = self.world.tick(input);
                self.keep(ev);
                if self.world.hero.health <= 0 {
                    self.world.hero.health = self.world.rules.hero.health;
                }
                self.world.enemies.retain(|e| e.dead_for < 240);
            }
            _ => {
                // menus: the scene behind still turns slowly
                self.world.cam_yaw = fx::wrap(self.world.cam_yaw + fx::deg(1) / 8);
                self.menu_step(input, pressed);
            }
        }
    }

    /// T29: the buttons a card shows (title, won, lost, pause), in order,
    /// as (label, act, value).
    fn card_buttons(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        match self.screen {
            Screen::Title => vec![
                ("title.story", "journal", ""),
                ("title.fights", "start", ""),
                ("title.training", "training", ""),
                // T58: the controllers, and pairing one
                ("title.controllers", "controllers", ""),
            ],
            Screen::Controllers => self.pads_buttons(),
            // T41: a story fight goes on to its scene; lost, it goes on too,
            // except the Light Keeper's, which is tried again
            // T42: an act-three fight goes on to the next, and is tried
            // again when lost
            Screen::Won if self.in_act3 => vec![("continue", "act3_on", ""), ("journal.menu", "journal", "")],
            Screen::Lost if self.in_act3 => vec![("retry", "retry", ""), ("journal.menu", "journal", "")],
            Screen::Won if self.in_story => vec![("continue", "talk", ""), ("journal.menu", "journal", "")],
            Screen::Lost if self.in_story => {
                let m = self.mission_now().unwrap_or(0);
                if self.tale.story.missions.get(m).is_some_and(|x| x.can_lose) {
                    vec![("continue", "talk", ""), ("journal.menu", "journal", "")]
                } else {
                    vec![("retry", "retry", ""), ("journal.menu", "journal", "")]
                }
            }
            Screen::Won => vec![("continue", "continue", ""), ("menu", "menu", "")],
            Screen::Lost => vec![("retry", "retry", ""), ("menu", "menu", "")],
            Screen::Paused => {
                // T57: the moves and strings, with videos
                let mut b = vec![("resume", "resume", ""), ("pause.moves", "moves", "")];
                // T58: the controllers, and pairing one
                b.push(("pause.controllers", "controllers", ""));
                if self.paused_from == Screen::Sandbox {
                    b.extend([
                        ("sandbox.spawn_dog", "spawn", "dog"),
                        ("sandbox.spawn_pup", "spawn", "pup"),
                        ("sandbox.spawn_big", "spawn", "big_dog"),
                        ("sandbox.spawn_caster", "spawn", "caster"),
                        ("sandbox.spawn_brute", "spawn", "brute"),
                        ("sandbox.spawn_stalker", "spawn", "stalker"),
                        ("sandbox.spawn_beast", "spawn", "beast"),
                        // T60: act four's two new bodies
                        ("sandbox.spawn_drifter", "spawn", "drifter"),
                        ("sandbox.spawn_hush", "spawn", "hush"),
                        ("sandbox.clear", "clear", ""),
                    ]);
                }
                // T60: in a playtest (?playtest), a fight in waves can be
                // moved on a wave, so Sam reaches the later ones quickly
                if self.paused_from == Screen::Fight && self.playtest && !self.world.waves.is_empty() {
                    b.push(("pause.clear_wave", "clear_wave", ""));
                }
                b.push(("menu", "menu", ""));
                b
            }
            _ => Vec::new(),
        }
    }

    /// T29: the menus by pad (or keys) alone. The d-pad or left stick (or
    /// the arrow keys) moves: through a card's buttons, or through the
    /// story menu's fights; Cross / A (the jump) presses the focused button
    /// or plays the picked fight with its story; on the story menu Square /
    /// X skips to the fight, Triangle / Y opens the sandbox and L1 / LB
    /// plays the story from the start; Circle / B or Options on the pause
    /// card resumes; R1 / RB turns the music on or off and R2 / L2 turn it
    /// up and down wherever its controls show.
    /// T29: a move through a menu: the d-pad, the arrows, or a push of the
    /// left stick past half way (-1 up or left, 1 down or right, 0 none).
    fn nav_step(&mut self, input: Input, pressed: u32) -> i32 {
        // a stick push is a move when it crosses half way from the middle
        let half = ONE / 2;
        let dir = if input.stick_z > half || input.stick_x < -half {
            -1
        } else if input.stick_z < -half || input.stick_x > half {
            1
        } else {
            0
        };
        let pushed = if dir != 0 && dir != self.menu_stick {
            dir
        } else {
            0
        };
        self.menu_stick = dir;
        if pressed & (B_FWD | B_LEFT | B_CYCLE_BACK) != 0 || pushed < 0 {
            -1
        } else if pressed & (B_BACK | B_RIGHT | B_CYCLE) != 0 || pushed > 0 {
            1
        } else {
            0
        }
    }

    fn menu_step(&mut self, input: Input, pressed: u32) {
        let name = self.screen.name();
        if self.focus_on != name {
            self.focus_on = name;
            self.focus = 0;
        }
        let step = self.nav_step(input, pressed);
        if self.screen == Screen::Moves {
            self.moves_step(step, pressed);
            return;
        }
        if self.screen == Screen::Controllers {
            self.pads_step(step, pressed);
            return;
        }
        if self.screen == Screen::Journal {
            // T53: the story menu by pad: the stick moves through every
            // button (its own, then the hero picker's), A presses the
            // focused one, B goes back to the main menu
            let items = self.pad_items();
            if !items.is_empty() {
                let n = items.len() as i32;
                self.focus = (self.focus as i32 + step).rem_euclid(n) as usize;
                if pressed & B_JUMP != 0 {
                    let (act, value) = items[self.focus.min(items.len() - 1)].clone();
                    let _ = self.act(&act, &value);
                    return;
                }
            }
            if pressed & B_LAUNCH != 0 {
                let _ = self.act("title", "");
            }
            return;
        }
        if matches!(self.screen, Screen::Title | Screen::Menu | Screen::Paused) {
            if pressed & B_LOCK != 0 {
                let _ = self.act("music", "");
            }
            let v = self.music_volume;
            if pressed & B_SPRINT != 0 {
                let _ = self.act("volume", &(v + 10).to_string());
            }
            if pressed & B_PARRY != 0 {
                let _ = self.act("volume", &(v - 10).max(0).to_string());
            }
        }
        if self.screen == Screen::Menu && self.hero_pad {
            // T53: the hero picker by pad: the stick moves, A wears the
            // focused look or weapon, B or Start leaves the picker
            let items = self.pad_items();
            if !items.is_empty() {
                let n = items.len() as i32;
                self.focus = (self.focus as i32 + step).rem_euclid(n) as usize;
                if pressed & B_JUMP != 0 {
                    let (act, value) = items[self.focus.min(items.len() - 1)].clone();
                    let _ = self.act(&act, &value);
                }
            }
            if pressed & (B_LAUNCH | B_SKIP) != 0 {
                self.hero_pad = false;
            }
            return;
        }
        if self.screen == Screen::Menu {
            // T53: B goes back to the main menu; Start opens the hero
            // picker (the fights menu, not training)
            if pressed & B_LAUNCH != 0 {
                let _ = self.act("title", "");
                return;
            }
            if pressed & B_SKIP != 0 && !self.menu_drills {
                self.hero_pad = true;
                self.focus = 0;
                return;
            }
            // T43: the pick moves through this menu's own stops
            let stops: Vec<usize> = (0..self.arenas.len())
                .filter(|&i| self.arenas[i].drill == self.menu_drills && self.revealed(i))
                .collect();
            if step != 0 && !stops.is_empty() {
                let at = stops.iter().position(|&i| i == self.picked).unwrap_or(0) as i32;
                self.picked = stops[(at + step).clamp(0, stops.len() as i32 - 1) as usize];
            }
            let i = self.picked.to_string();
            if pressed & B_JUMP != 0 {
                let _ = self.act("arena", &i);
            } else if pressed & B_LIGHT != 0 {
                let _ = self.act("fight", &i);
            } else if pressed & B_HEAVY != 0 {
                let _ = self.act("sandbox", "");
            } else if pressed & B_MOD != 0 {
                let _ = self.act("prologue", "");
            }
            return;
        }
        let buttons = self.card_buttons();
        if buttons.is_empty() {
            return;
        }
        let n = buttons.len() as i32;
        self.focus = (self.focus as i32 + step).rem_euclid(n) as usize;
        if self.screen == Screen::Paused && pressed & (B_SKIP | B_LAUNCH) != 0 {
            let _ = self.act("resume", "");
        } else if pressed & B_JUMP != 0 || (self.screen == Screen::Title && pressed & B_SKIP != 0) {
            let (_, act, value) = buttons[self.focus.min(buttons.len() - 1)];
            let _ = self.act(act, value);
        }
    }

    fn keep(&mut self, ev: Vec<Event>) {
        // T41: the fight log watches every fight's events, story or not
        if self.screen == Screen::Fight {
            for e in &ev {
                self.log.count(e);
            }
        }
        self.pending.extend(ev);
    }

    fn cutscene_tick(&mut self, _input: Input, pressed: u32) {
        self.world.cam_yaw = fx::wrap(self.world.cam_yaw + fx::deg(1) / 6);
        self.line_t += 1;
        if self.prev_bits & B_SKIP != 0 {
            self.skip_t += 1;
        } else {
            self.skip_t = 0;
        }
        let lines = self.intro_lines().len();
        if self.skip_t >= self.pads.skip_hold {
            self.begin_fight();
            return;
        }
        if pressed & B_LIGHT != 0 || self.line_t >= LINE_TICKS {
            self.line += 1;
            self.line_t = 0;
            if self.line >= lines {
                self.begin_fight();
            }
        }
    }

    // ------------------------------------------------------------ arenas

    fn fresh_world(&mut self, sky: [i32; 3], fog: [i32; 3], b: &Backdrop) {
        self.world = World::new();
        self.dress();
        self.sky = sky;
        self.fog = fog;
        self.build_scenery(b);
        self.world.cam_yaw = fx::deg(b.city_deg);
    }

    pub fn begin_arena(&mut self, i: usize) {
        let i = i.min(self.arenas.len() - 1);
        self.demo = None;
        self.arena = i;
        self.picked = i;
        self.in_sandbox = false;
        let a = self.arenas[i].clone();
        self.fresh_world(a.sky, a.fog, &a.backdrop);
        // T51: a drill is fought with its own weapon (the tool, or the
        // weapon whose strings it teaches), in the skin chosen
        if a.drill {
            let skin = self.worn_skin().to_string();
            self.world.dress(&skin, &a.weapon);
        }
        // T41: the spare holds in the arenas, story or fights menu alike
        self.world.spare_on = !a.drill;
        self.in_story = false;
        self.in_act3 = false;
        self.world.pack.size = a.attackers;
        for (k, s) in a.spawn.iter().enumerate() {
            if let Ok(id) = self.world.spawn(&s.kind, v3(mm(s.x_mm), 0, mm(s.z_mm)), fx::HALF) {
                if !s.tree.is_empty() {
                    if let Some(e) = self.world.enemies.iter_mut().find(|e| e.id == id) {
                        e.brain.with_tree(&s.tree, k as u64);
                    }
                }
            }
        }
        // T60: the waves after the first wait in the world
        self.world.waves = a
            .waves
            .iter()
            .map(|w| w.iter().map(|s| (s.kind.clone(), s.x_mm, s.z_mm)).collect())
            .collect();
        self.world.waves_total = 1 + a.waves.len() as u32;
        // T74: reached through a cutscene, the introduction leaves out the
        // lines that repeat its arrival
        self.intro_skip = if std::mem::take(&mut self.bridged) {
            self.kit.intro_drop.get(&a.id).cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        self.line = 0;
        self.line_t = 0;
        self.skip_t = 0;
        self.screen = Screen::Cutscene;
    }

    /// The checkpoint is taken here, just before the fight starts (cue 99).
    pub fn begin_fight(&mut self) {
        let a = &self.arenas[self.arena];
        self.world.cam_yaw = 0;
        self.checkpoint = Some(self.world.clone());
        self.tutorial = if a.drill {
            Tutorial::drill(a.beats.clone(), a.strip.clone())
        } else {
            Tutorial::new(a.beats.clone(), a.strip.clone(), self.passed.clone())
        };
        self.drill_done = 0;
        self.log = FightLog::default();
        self.screen = Screen::Fight;
    }

    pub fn retry(&mut self) {
        if let Some(c) = self.checkpoint.clone() {
            self.world = c;
            let a = &self.arenas[self.arena];
            if a.drill {
                self.tutorial = Tutorial::drill(a.beats.clone(), a.strip.clone());
            } else {
                self.passed = self.passed.union(&self.tutorial.passed).cloned().collect();
                self.tutorial = Tutorial::new(a.beats.clone(), a.strip.clone(), self.passed.clone());
            }
            self.drill_done = 0;
            self.log = FightLog::default();
            self.screen = Screen::Fight;
        }
    }

    pub fn begin_sandbox(&mut self) {
        let s = self.sandbox.clone();
        self.fresh_world(s.sky, s.fog, &s.backdrop);
        self.in_sandbox = true;
        self.demo = None;
        self.tutorial = Tutorial::none();
        self.screen = Screen::Sandbox;
    }

    /// Spawns an enemy 6 m ahead of where the camera looks, a little left,
    /// ahead or right in turn, so it comes into view.
    pub fn spawn_near(&mut self, kind: &str) -> Result<u32, String> {
        let n = self.world.next_id as i32 % 3 - 1;
        let a = fx::wrap(self.world.cam_yaw + fx::deg(30) * n);
        let p = self.world.hero.pos.add(facing(a, 0).scale(fx::int(6)));
        self.world.spawn(kind, v3(p.x, 0, p.z), 0)
    }

    pub fn act(&mut self, name: &str, value: &str) -> Result<(), String> {
        match name {
            "start" => {
                self.menu_drills = false;
                if self.arenas[self.picked].drill {
                    self.picked = 0;
                }
                self.screen = Screen::Menu;
            }
            // T43: the drills in their own menu
            "training" => {
                self.menu_drills = true;
                if !self.arenas[self.picked].drill {
                    self.picked = self.arenas.iter().position(|a| a.drill).unwrap_or(0);
                }
                self.screen = Screen::Menu;
            }
            "title" => {
                self.open_journal();
                self.hero_pad = false;
                self.screen = Screen::Title;
            }
            // T41: the story run
            "journal" => self.open_journal(),
            "story_new" => {
                self.run = Some(self.new_run());
                self.saved();
                self.open_journal();
            }
            "story_play" => self.story_play()?,
            // T52: the playtest switch, and its button: every ending reached
            // (so every skin and weapon), every fight open
            "playtest" => self.playtest = value == "1",
            // T60: playtests only: every body of this wave falls at once
            "clear_wave" => {
                if !self.playtest {
                    return Err("clear_wave is for playtests (?playtest)".into());
                }
                let w = &mut self.world;
                for e in w.enemies.iter_mut().filter(|e| e.state != State::Dead) {
                    e.state = State::Dead;
                    e.mercy = false;
                    e.spent = false;
                    e.under = 0;
                    e.dead_for = 0;
                    e.vel = crate::geom::V3::ZERO;
                    // the mother goes under, as when she is beaten
                    e.reaction = if w.rules.enemies[&e.kind].retreats {
                        "retreats"
                    } else {
                        "dies"
                    };
                    let dead = e.clip("dead");
                    e.anim.play(&w.clips, &w.models[&e.model], &dead, 12);
                }
                self.world.hero.held = None;
            }
            "unlock_all" => {
                if !self.playtest {
                    return Err("unlock_all is for playtests (?playtest)".into());
                }
                // T64: act two's endings are interludes now (the skins and
                // the staff are earned there, CS-Q47 A), then act four's
                let ids: Vec<String> = self
                    .tale
                    .story
                    .interludes
                    .iter()
                    .map(|x| x.id.clone())
                    .chain(self.tale.story.endings.iter().map(|e| e.id.clone()))
                    .collect();
                for id in ids {
                    self.reached(&id);
                }
                self.open_all = true;
                self.saved();
            }
            // T78: the link the page was loaded by (`?for=`), once, before
            // the save is read; a word no skin is held by is the usual game
            "for" => {
                let known = self
                    .world
                    .rules
                    .skins
                    .iter()
                    .any(|k| !k.link.is_empty() && k.link == value);
                self.link = if known { value.to_string() } else { String::new() };
                self.dress();
            }
            // T51: the hero's skin and weapon, from those the endings earned
            "skin" => {
                if !self.skin_open(value) {
                    return Err(format!("no skin {value}"));
                }
                self.skin = value.to_string();
                self.dress();
                self.saved();
            }
            "weapon" => {
                if !self.weapon_open(value) {
                    return Err(format!("no weapon {value}"));
                }
                self.weapon = value.to_string();
                self.dress();
                self.saved();
            }
            "talk" => self.open_talk()?,
            "act3_on" => self.act3_on()?,
            // a click on the talk screen's line goes on, as light does
            "next" => self.enter = true,
            "answer" => self.choose(value.parse::<usize>().map_err(|_| format!("no answer {value}"))?)?,
            "read" => self.reading = value.parse::<usize>().ok(),
            "load_save" => self.load_save(value),
            "prologue" => self.begin_arena(0),
            "sandbox" => self.begin_sandbox(),
            "arena" => self.begin_arena(value.parse::<usize>().map_err(|_| format!("no arena {value}"))?),
            // T14: the story menu picks a fight, plays it without its
            // story, and reads back the best grades the page kept
            "world" => {
                // T33: the story menu shows another world, at its first fight
                let w: u32 = value.parse().map_err(|_| format!("no world {value}"))?;
                let i = (0..self.arenas.len())
                    .find(|&i| self.world_of(i) == w)
                    .ok_or(format!("no world {value}"))?;
                self.picked = i;
            }
            "pick" => {
                let i = value.parse::<usize>().map_err(|_| format!("no arena {value}"))?;
                self.picked = i.min(self.arenas.len() - 1);
            }
            "fight" => {
                self.begin_arena(value.parse::<usize>().map_err(|_| format!("no arena {value}"))?);
                self.begin_fight();
            }
            "load" => self.load(value),
            "spawn" => {
                // T36: a keeper already beaten, to play its finisher
                if value == "spent_keeper" {
                    let id = self.spawn_near("keeper")?;
                    self.world.make_spent(id);
                } else {
                    self.spawn_near(value)?;
                }
            }
            "clear" => self.world.enemies.clear(),
            "retry" => self.retry(),
            "continue" => {
                // T28: on to the next fight of the same line: the story
                // does not run into the drills, nor the drills into the story
                let same = |i: usize| {
                    self.arenas
                        .get(i)
                        .is_some_and(|a| a.drill == self.arenas[self.arena].drill)
                };
                // T33: a world ends with its last fight: the menu opens on
                // the next world's first fight
                let next = self.arena + 1;
                if same(next) && self.world_of(next) == self.world_of(self.arena) {
                    self.begin_arena(next);
                } else {
                    if same(next) {
                        self.picked = next;
                    }
                    self.screen = Screen::Menu;
                }
            }
            "menu" => {
                self.in_story = false;
                let s = self.sandbox.clone();
                self.fresh_world(s.sky, s.fog, &s.backdrop);
                self.screen = Screen::Menu;
            }
            "pause" => {
                if matches!(self.screen, Screen::Fight | Screen::Sandbox) {
                    self.paused_from = self.screen;
                    self.screen = Screen::Paused;
                }
            }
            // T57: the Moves screen, from the pause card; an entry picked;
            // back to the card; and a move's demo, for its video
            "moves" => {
                if self.screen == Screen::Paused {
                    self.screen = Screen::Moves;
                }
            }
            "move" => {
                let i = value.parse::<usize>().map_err(|_| format!("no move {value}"))?;
                self.moves_at = i.min(self.move_entries().len().saturating_sub(1));
            }
            "moves_back" => self.moves_back(),
            // T58: the Controllers screen, from the title or the pause
            // card; wait for a press to pair; stop waiting; unpair; back
            "controllers" => self.pads_open(),
            "pads_pair" => self.pad_wait = self.screen == Screen::Controllers,
            "pads_stop" => self.pad_wait = false,
            "pads_auto" => {
                if self.paired.take().is_some() {
                    self.saved();
                }
            }
            "pads_back" => self.pads_back(),
            "demo" => self.demo(value)?,
            "resume" => {
                if self.screen == Screen::Paused {
                    self.screen = self.paused_from;
                }
            }
            "skip" => {
                if self.screen == Screen::Cutscene {
                    self.begin_fight();
                }
            }
            // T17: the music's toggle and volume
            "music" => self.music_on = !self.music_on,
            // T16: the page reports a software renderer once at start
            "software" => {
                self.low_detail = value == "1";
                if let Some(b) = self.backdrop_now.clone() {
                    self.build_scenery(&b);
                }
            }
            "volume" => {
                let v = value.parse::<i32>().map_err(|_| format!("no volume {value}"))?;
                self.music_volume = v.clamp(0, self.music.max);
            }
            "resize" => {
                let (w, h) = value.split_once('x').ok_or("resize takes WxH")?;
                let (w, h) = (
                    w.parse::<i32>().map_err(|e| e.to_string())?,
                    h.parse::<i32>().map_err(|e| e.to_string())?,
                );
                self.aspect = fx::div(fx::int(w.max(1)), fx::int(h.max(1)));
            }
            other => return Err(format!("no action called {other}")),
        }
        Ok(())
    }

    /// Sounds, rumbles and the rest since the page last asked.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.pending)
    }

    // ------------------------------------------------------------ the view

    pub fn camera(&self) -> Camera {
        let w = &self.world;
        let hp = w.hero.prev_pos.lerp(w.hero.pos, self.alpha);
        let chest = hp.add(v3(0, mm(1500), 0));
        if matches!(self.screen, Screen::Title | Screen::Menu | Screen::Cutscene) {
            // look out over the vista from the arena's edge
            let fwd = facing(w.cam_yaw, -fx::deg(4));
            let eye = v3(0, mm(2600), 0).sub(fwd.scale(fx::int(7)));
            return Camera {
                eye,
                fwd,
                fov: fx::deg(55),
                far: fx::int(16000),
                up: v3(0, ONE, 0),
            };
        }
        // T36: a finisher frames its own shots
        if let Some((eye, look, fov, roll)) = w.finish_camera(self.alpha) {
            let fwd = look.sub(eye).norm();
            let right = fwd.cross(v3(0, ONE, 0)).norm();
            let up = right.cross(fwd).norm();
            let up = up.scale(fx::cos(roll)).add(right.scale(fx::sin(roll))).norm();
            return Camera {
                eye,
                fwd,
                fov,
                far: fx::int(16000),
                up,
            };
        }
        // T57: a demo films from closer in, so the move fills its video
        // and from the side, turned yaw_deg round from behind the hero
        let (c, yaw) = if self.demo.is_some() {
            (
                &self.movelist.camera,
                fx::wrap(w.cam_yaw + fx::deg(self.movelist.camera_yaw_deg)),
            )
        } else {
            (&self.look.camera, w.cam_yaw)
        };
        // the pivot sits to the hero's right, so the hero stands left of
        // centre with the swing and the target in view (T1)
        let flat = facing(yaw, 0);
        let right = v3(-flat.z, 0, flat.x);
        let pivot = chest.add(right.scale(mm(c.side_mm)));
        let mut look_at = pivot;
        if let Some(t) = w.hero.lock.and_then(|id| w.enemy(id)) {
            let tp = t.prev_pos.lerp(t.pos, self.alpha).add(v3(0, mm(800), 0));
            look_at = pivot.lerp(tp, ONE * c.lock_lean_pct / 100);
        }
        let back = facing(yaw, w.cam_pitch);
        let knock = w.prev_knock.lerp(w.knock, self.alpha);
        let eye = pivot
            .sub(back.scale(mm(c.distance_mm)))
            .add(v3(0, mm(c.height_mm), 0))
            .add(knock);
        let fwd = look_at.sub(eye).norm();
        Camera {
            eye,
            fwd,
            fov: fx::deg(c.fov_deg),
            far: fx::int(16000),
            up: v3(0, ONE, 0),
        }
    }

    pub fn render(&mut self) {
        let mut b = Batch::new();
        scene::bodies(&self.world, self.alpha, &mut b);
        // T16 part 3: the drifting foam, moved on by the world's clock
        // (left out on a software renderer, as the grass is)
        if let Some(bd) = self.backdrop_now.as_ref().filter(|_| !self.low_detail) {
            crate::stage::drift(bd, self.world.tick, &mut b);
        }
        self.dynamic = b.finish();
    }

    pub fn draws(&self) -> Vec<u32> {
        render::draws(&self.scenery.1, &self.dynamic.1)
    }

    pub fn mats(&self) -> Vec<i32> {
        self.camera().mat_values(self.aspect).to_vec()
    }

    /// T36: the finisher's white flash and black bars, each 0 to 1 (Q16),
    /// for every frame: the flash holds for its first fifth, then fades.
    pub fn cinema(&self) -> Vec<i32> {
        let w = &self.world;
        let flash = if w.flash_len == 0 || w.flash == 0 {
            0
        } else {
            let left = (w.flash as i32 - 1) * ONE + (ONE - self.alpha);
            fx::div(left, (w.flash_len as i32 * ONE) * 4 / 5).clamp(0, ONE)
        };
        vec![flash, w.finish_bars() * ONE / 100]
    }

    pub fn clear_color(&self) -> Vec<i32> {
        rgb255(self.sky).to_vec()
    }

    pub fn uniforms(&self) -> Vec<i32> {
        let l = &self.look;
        let pc = |v: i32| v * ONE / 100;
        let dir = v3(pc(l.light_dir[0]), pc(l.light_dir[1]), pc(l.light_dir[2])).norm();
        let mut out = vec![dir.x, dir.y, dir.z];
        out.extend_from_slice(&rgb255(self.sky));
        out.extend_from_slice(&rgb255(self.fog));
        out.extend_from_slice(&[fx::int(l.fog_m[0]), fx::int(l.fog_m[1])]);
        out.extend_from_slice(&rgb255(l.light));
        out.extend_from_slice(&rgb255(l.ink));
        out.extend_from_slice(&[pc(l.ink_size[0]), pc(l.ink_size[1]), pc(l.ink_size[2])]);
        out.extend_from_slice(&[pc(l.bands[0]), pc(l.bands[1]), pc(l.bands[2]), pc(l.bands[3])]);
        out.extend_from_slice(&[pc(l.ambient[0]), pc(l.ambient[1]), pc(l.ambient[2])]);
        out.extend_from_slice(&[pc(l.ground[0]), pc(l.ground[1]), pc(l.ground[2])]);
        // uQ: one Q16 step; uEps: a length too small to divide by
        out.push(1);
        out.push(ONE / 10_000);
        out.extend_from_slice(&[
            fx::int(render::PASS_SOLID as i32),
            fx::int(render::PASS_INK as i32),
            fx::int(render::PASS_TINT as i32),
            ONE / 2,
        ]);
        out.extend_from_slice(&[fx::int(crate::model::STYLE_GLOW), ONE / 2]);
        // uStripe: the corduroy's brown and how many wales round a leg (CS-20)
        let br = rgb255(l.stripe_brown);
        out.extend_from_slice(&[br[0], br[1], br[2], fx::int(l.stripe_count)]);
        out.extend_from_slice(&[fx::int(crate::model::STYLE_STRIPES), ONE / 2]);
        // uTau: a full turn in radians, for the stripes' angle
        out.push(crate::stage::TAU);
        // T16: the wind, four waves and their phases (uWave0-3, uPhase);
        // the two sway styles, a half, and where a crown starts to bend
        // (its middle); the bends at a full gust, m
        out.extend(crate::stage::wind(self.world.tick));
        out.extend_from_slice(&[
            fx::int(crate::model::STYLE_SWAY),
            fx::int(crate::model::STYLE_SWAY_CROWN),
            ONE / 2,
            ONE / 2,
        ]);
        let s = crate::stage::spec();
        out.extend_from_slice(&[s.tuft_bend_cm * ONE / 100, s.crown_bend_cm * ONE / 100]);
        out
    }

    // ------------------------------------------------------------ words

    /// T14: keeps the fight's grade if it beats the best one won there.
    fn record_grade(&mut self) {
        let Some(g) = self.world.style.grade(&self.world.style_rules) else {
            return;
        };
        let g = g.chars().next().unwrap_or('D');
        self.keep_grade(g);
        self.saved();
    }

    /// T14: keeps a grade won in the current fight if it beats the best.
    pub fn keep_grade(&mut self, g: char) {
        let rank = |c: char| GRADES.find(c).unwrap_or(GRADES.len());
        if let Some(slot) = self.best.get_mut(self.arena) {
            if slot.is_none_or(|b| rank(g) < rank(b)) {
                *slot = Some(g);
            }
        }
    }

    /// T14: the save the page keeps: a letter a fight, `-` where unwon.
    pub fn save(&self) -> String {
        self.best.iter().map(|b| b.unwrap_or(UNPLAYED)).collect()
    }

    /// T14: reads a save back; any letter that is not a grade reads as
    /// unwon, and a save shorter or longer than the fights fits itself.
    pub fn load(&mut self, save: &str) {
        for (slot, c) in self.best.iter_mut().zip(save.chars()) {
            *slot = GRADES.contains(c).then_some(c);
        }
    }

    /// T14: the story menu: the map, the fights by chapter, and the
    /// picked fight's briefing.
    /// T43: a fight shows on the map and in the list once it is reached:
    /// the first, one won, the one after a won fight, or one the story run
    /// has come to. Every drill shows.
    pub fn revealed(&self, i: usize) -> bool {
        let a = &self.arenas[i];
        if a.drill || self.open_all {
            return true;
        }
        let before = match &a.from {
            Some(id) => self.arenas.iter().position(|b| &b.id == id),
            None => i.checked_sub(1),
        };
        let reached = self.run.as_ref().is_some_and(|r| {
            self.tale
                .story
                .missions
                .iter()
                .take(r.next as usize + 1)
                .any(|m| m.arena == a.id)
        });
        // T42: an act-three route's fights open only after its ending
        let route = self.route().is_some_and(|rt| {
            let k = self.run.as_ref().map_or(0, |r| r.act3_next as usize);
            rt.arenas.iter().take(k + 1).any(|id| id == &a.id)
        });
        if (3..ACT_FOUR).contains(&self.world_of(i)) {
            return self.best[i].is_some() || route;
        }
        i == 0 || self.best[i].is_some() || before.is_some_and(|j| self.best[j].is_some()) || reached
    }

    /// T33: the world an arena is in: its chapter's.
    pub fn world_of(&self, i: usize) -> u32 {
        let id = &self.arenas[i].chapter;
        self.chapters.iter().find(|c| &c.id == id).map_or(1, |c| c.world)
    }

    fn story(&self) -> serde_json::Value {
        use serde_json::json;
        // T33: the map and the list show the picked fight's world only
        let world = self.world_of(self.picked);
        // T43: the fights menu shows the fights of the picked world; the
        // training menu shows the drills
        // T43: the map is the whole city, its stops opening as the fights
        // are reached; the list, the picked world's reached fights
        // T42: act three's routes have maps of their own
        let act3 = |i: usize| self.world_of(i) >= 3;
        let on_map = |i: usize| {
            self.arenas[i].drill == self.menu_drills
                && self.revealed(i)
                && (self.menu_drills || act3(i) == (world >= 3) && (world < 3 || self.world_of(i) == world))
        };
        let shown = |i: usize| on_map(i) && (self.menu_drills || self.world_of(i) == world);
        let btn = |label: &str, act: &str, value: &str, main: bool| json!({"label": self.t(label), "act": act, "value": value, "main": main});
        let m = &self.map;
        let at = |a: &ArenaSpec| (a.map[0] * m.side / 1000, a.map[1] * m.side / 1000);
        // T28: each stop's road comes from the stop before it, or from the
        // stop it names (the training branch leaves Arena 3); a road is lit
        // when the stop it leaves is won
        let before = |i: usize| -> Option<usize> {
            match &self.arenas[i].from {
                Some(id) => self.arenas.iter().position(|a| &a.id == id),
                None => i.checked_sub(1),
            }
        };
        let road = |lit_only: bool| {
            (1..self.arenas.len())
                .filter_map(|i| before(i).map(|j| (j, i)))
                .filter(|&(j, i)| on_map(j) && on_map(i))
                .filter(|&(j, _)| !lit_only || self.best[j].is_some())
                .map(|(j, i)| {
                    let ((x0, y0), (x1, y1)) = (at(&self.arenas[j]), at(&self.arenas[i]));
                    format!("M{x0} {y0} L{x1} {y1} ")
                })
                .collect::<String>()
                .trim_end()
                .to_string()
        };
        // a drill's stop shows T and its number in the drills; its name
        // is in the list beside the map
        let number = |i: usize| {
            if self.arenas[i].drill {
                let k = self.arenas[..=i].iter().filter(|a| a.drill).count();
                format!("T{k}")
            } else if self.arenas[i].number > 0 {
                self.arenas[i].number.to_string()
            } else {
                (i + 1).to_string()
            }
        };
        let kind = |a: &ArenaSpec| {
            self.t(if a.drill {
                "story.kind.drill"
            } else if a.beats.is_empty() && a.strip.is_empty() {
                "story.kind.fight"
            } else {
                "story.kind.lesson"
            })
        };
        let mark = |i: usize| {
            self.best
                .get(i)
                .copied()
                .flatten()
                .map(String::from)
                .unwrap_or_default()
        };
        let nodes: Vec<_> = self
            .arenas
            .iter()
            .enumerate()
            .filter(|&(i, _)| on_map(i))
            .map(|(i, a)| {
                let (x, y) = at(a);
                json!({"value": i.to_string(), "x": x, "y": y, "name_y": y + m.name_below, "mark_x": x + m.mark_right,
                    "number": number(i), "name": if a.drill { String::new() } else { self.t(&a.title) }, "picked": i == self.picked,
                    "r": if a.drill { m.drill_r } else { m.r }, "small": a.drill,
                    "done": self.best[i].is_some(), "mark": mark(i)})
            })
            .collect();
        let chapters: Vec<_> = self
            .chapters
            .iter()
            .filter(|c| {
                self.arenas
                    .iter()
                    .enumerate()
                    .any(|(i, a)| a.chapter == c.id && shown(i))
            })
            .map(|c| {
                let entries: Vec<_> = self
                    .arenas
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.chapter == c.id)
                    .map(|(i, a)| {
                        let n = if a.drill {
                            number(i)
                        } else {
                            format!("{:02}", if a.number > 0 { a.number } else { i + 1 })
                        };
                        json!({"value": i.to_string(), "number": n, "name": self.t(&a.title),
                            "kind": kind(a), "mark": mark(i), "picked": i == self.picked})
                    })
                    .collect();
                json!({"label": self.t(&c.title), "entries": entries})
            })
            .collect();
        let bands: Vec<_> = self
            .chapters
            .iter()
            .filter(|c| self.arenas.iter().enumerate().any(|(i, a)| a.chapter == c.id && on_map(i)))
            .map(|c| json!({"x": c.label_at[0] * m.side / 1000, "y": c.label_at[1] * m.side / 1000, "label": self.t(&c.title)}))
            .collect();
        let a = &self.arenas[self.picked];
        let chapter = self
            .chapters
            .iter()
            .find(|c| c.id == a.chapter)
            .map(|c| self.t(&c.title))
            .unwrap_or_default();
        // T60: every wave's bodies, counted by the name they show; a body
        // that goes under to come back in a later phase counts once there
        let mut foes: Vec<(String, usize)> = Vec::new();
        let returns = |k: &str| self.world.rules.enemies.get(k).is_some_and(|e| e.retreats);
        for s in a
            .spawn
            .iter()
            .chain(a.waves.iter().flatten())
            .filter(|s| !returns(&s.kind))
        {
            let name = self.t(&format!("enemy.{}", s.kind));
            match foes.iter_mut().find(|(k, _)| *k == name) {
                Some(f) => f.1 += 1,
                None => foes.push((name, 1)),
            }
        }
        let foes: Vec<_> = foes
            .iter()
            .map(|(name, n)| json!({"count": format!("{n}×"), "name": name}))
            .collect();
        let mut moves: Vec<_> = [
            "light", "heavy", "launcher", "jump", "whirl", "dash", "air_lift", "dive", "parry", "grab",
            "cycle",
        ]
        .iter()
        .map(|a| json!([self.button(a), self.t(&format!("action.{a}"))]))
        .collect();
        for c in &self.world.rules.combos {
            let keys: Vec<String> = c.presses.iter().map(|p| self.button(p)).collect();
            moves.push(json!([keys.join(", "), self.t(&format!("combo.{}", c.name))]));
        }
        // T44: the air strings, from a jump
        for c in &self.world.rules.air_combos {
            let mut keys = vec![self.button("jump")];
            for p in c.presses.iter().chain(std::iter::once(&c.end)) {
                keys.push(match p.as_str() {
                    "lift" => format!("{} + {}", self.button("mod"), self.button("heavy")),
                    "kick" => format!("{} + {}", self.button("mod"), self.button("launcher")),
                    other => self.button(other),
                });
            }
            moves.push(json!([
                keys.join(", "),
                format!(
                    "{} ({})",
                    self.t(&format!("combo.{}", c.name)),
                    self.t("moves.air_string")
                )
            ]));
        }
        let i = self.picked.to_string();
        json!({
            "tag": self.t("story.tag"),
            "actions": [btn("story.play_all", "prologue", "", false), btn("menu.sandbox", "sandbox", "", false),
                // T53: back to the main menu
                btn("menu.main", "title", "", false)],
            // T51: the hero picker (not on the training menu)
            "look": if self.menu_drills { serde_json::Value::Null } else { self.look_ui() },
            // T29: on a pad, which button does what on this menu
            "pad": if self.device == "keyboard" { String::new() } else {
                if self.hero_pad {
                    vec![("cycle", "menu.pad.choose"), ("jump", "menu.pad.wear"), ("launcher", "menu.pad.done")]
                } else {
                    let mut v = vec![("cycle", "menu.pad.choose"), ("jump", "menu.pad.play"), ("light", "menu.pad.skip"),
                     ("heavy", "menu.pad.sandbox"), ("mod", "menu.pad.story"), ("lock", "menu.pad.music"),
                     ("louder", "menu.pad.louder"), ("quieter", "menu.pad.quieter"), ("launcher", "menu.pad.main")];
                    if !self.menu_drills {
                        v.push(("skip", "menu.pad.hero"));
                    }
                    v
                }
                    .iter()
                    .map(|(b, l)| format!("{}: {}", self.button(b), self.t(l)))
                    .collect::<Vec<_>>()
                    .join(" · ")
            },
            "map": {"view": format!("0 0 {} {}", m.side, m.side), "label": self.t("story.map"), "r": m.r,
                "picture": if self.menu_drills { String::new() } else { m.picture.clone() }, "side": m.side,
                "road": road(false), "lit": road(true),
                // T43: the drawn city names its places; the chapters are in the list
                "bands": if self.menu_drills { bands } else { Vec::new() }, "nodes": nodes},
            "chapters": chapters,
            "worlds": self.worlds.iter().filter(|w| !self.menu_drills
                && (0..self.arenas.len()).any(|i| self.world_of(i) == w.id && !self.arenas[i].drill && self.revealed(i))).map(|w| json!({"label": self.t(&w.title), "act": "world",
                "value": w.id.to_string(), "picked": w.id == world})).collect::<Vec<_>>(),
            "brief": {
                "chapter": chapter,
                "title": self.t(&a.title),
                "lines": a.lines.iter().map(|l| self.t(l)).collect::<Vec<_>>(),
                "foes_label": self.t("story.foes"),
                "foes": foes,
                "best": mark(self.picked).chars().next().map(|g| format!("{}: {g}", self.t("story.best"))).unwrap_or_default(),
                "buttons": [btn("story.play", "arena", &i, true), btn("story.fight", "fight", &i, false)],
                "moves_label": self.t("story.moves"),
                "moves": moves,
            },
            "controls": self.t("menu.controls"),
        })
    }

    fn button(&self, action: &str) -> String {
        let g: serde_json::Value =
            serde_json::from_str(include_str!("../../../data/glyphs.json")).unwrap_or_default();
        g[self.device][action].as_str().unwrap_or(action).to_string()
    }

    /// T29: a card's buttons for the page, the pad's focus marked and, on a
    /// pad, the button that presses it named.
    fn card_json(&self) -> serde_json::Value {
        let pad = self.device != "keyboard";
        let b = self.card_buttons();
        let f = self.focus.min(b.len().saturating_sub(1));
        serde_json::Value::Array(
            b.iter()
                .enumerate()
                .map(|(i, (label, act, value))| {
                    serde_json::json!({"label": self.t(label), "act": act, "value": value,
                        "focus": pad && i == f, "pad": if pad && i == f { self.button("jump") } else { String::new() }})
                })
                .collect(),
        )
    }

    /// What the page shows, as a view model: the screen, its text, its
    /// buttons, the fight's gauges and any prompt.
    pub fn ui(&self) -> serde_json::Value {
        use serde_json::json;
        let w = &self.world;
        let btn =
            |label: &str, act: &str, value: &str| json!({"label": self.t(label), "act": act, "value": value});
        let mut out = json!({"screen": self.screen.name(), "device": self.device, "title": self.t("title")});
        match self.screen {
            Screen::Title => {
                out["lines"] = json!([self.t("tagline"), self.t("start_note")]);
                out["buttons"] = self.card_json();
            }
            Screen::Menu => {
                let mut s = self.story();
                if self.hero_pad {
                    self.mark_focus(&mut s, false);
                }
                out["story"] = s;
            }
            Screen::Cutscene => {
                let a = &self.arenas[self.arena];
                out["heading"] = json!(self.t(&a.title));
                let lines = self.intro_lines();
                out["lines"] = json!([self.t(lines[self.line.min(lines.len() - 1)])]);
                out["skip"] = json!({
                    "label": format!("{}: {}", self.button("skip"), self.t("skip")),
                    "next": format!("{}: {}", self.button("light"), self.t("next")),
                    "pct": self.skip_t * 100 / self.pads.skip_hold.max(1),
                });
            }
            Screen::Fight | Screen::Sandbox => {
                let h = &w.hero;
                // the live style meter: its rank, and the fill toward the next
                let (rank, fill) = w.style.meter(&w.style_rules);
                out["hud"] = json!({
                    "health": h.health.max(0) * 100 / w.rules.hero.health,
                    "stamina": h.stamina * 100 / w.rules.stamina.max,
                    "health_label": self.t("hud.health"),
                    "stamina_label": self.t("hud.stamina"),
                    "lock": h.lock.is_some(),
                    "lock_label": self.t("hud.lock"),
                    "recovery": h.combo.recovery > 0,
                    "style": {
                        "rank": rank,
                        "word": self.t(&format!("style.rank.{rank}")),
                        "fill": fill,
                        "rose": w.style.rose > 0,
                        "fell": w.style.fell > 0,
                        "label": self.t("hud.style"),
                    },
                });
                // T68: holding a body, the throws locked out on it
                if let Some(e) = h.held.and_then(|id| w.enemy(id)) {
                    let locked: Vec<String> = [
                        ("throw", "toss"),
                        ("slam_throw", "slam_throw"),
                        ("toss_up", "toss_up"),
                    ]
                    .iter()
                    .filter(|(t, _)| e.locked.contains_key(*t))
                    .map(|(_, b)| self.button(b))
                    .collect();
                    if !locked.is_empty() {
                        out["hud"]["locked"] =
                            json!(self.t("hud.locked").replace("{keys}", &locked.join(", ")));
                    }
                }
                // T60: which wave of how many, in a fight that has waves
                if w.waves_total > 1 {
                    out["hud"]["wave"] = json!(self
                        .t("hud.wave")
                        .replace("{n}", &w.wave.to_string())
                        .replace("{of}", &w.waves_total.to_string()));
                }
                // T36: the finisher's bars and flash; the prompt by a spent body
                if w.finish.is_some() {
                    out["cinema"] = json!(true);
                } else if w.finish_ready().is_some() {
                    out["hud"]["finish"] =
                        json!(format!("{}: {}", self.button("grab"), self.t("hud.finish")));
                }
                // T41: the last enemy kneels; walking away spares it
                if let Some(e) = w.enemies.iter().find(|e| e.mercy) {
                    out["hud"]["spare"] = json!({
                        "label": self.t("hud.spare"),
                        "pct": e.spare_t * 100 / w.rules.spare.ticks.max(1),
                    });
                }
                // T18: a finished named string's name, for its banner
                if let Some(n) = h.finished.as_ref().filter(|_| h.banner > 0) {
                    out["hud"]["combo"] = json!({
                        "name": self.t(&format!("combo.{n}")),
                        "serial": h.finished_count,
                    });
                }
                // T12: the locked target's name, health and guard
                if let Some(t) = h.lock.and_then(|id| w.enemy(id)) {
                    let spec = t.spec(&w.rules);
                    out["hud"]["target"] = json!({
                        "name": self.t(&format!("enemy.{}", t.kind)),
                        "health": t.health.max(0) * 100 / spec.health.max(1),
                        "guard": if spec.guard > 0 && !t.stunned_like() {
                            (spec.guard - t.strain) * 100 / spec.guard
                        } else {
                            0
                        },
                        "guarded": spec.guard > 0,
                        "broken": spec.guard > 0 && t.stunned_like(),
                        "guard_label": self.t(if spec.guard > 0 && t.stunned_like() { "hud.broken" } else { "hud.guard" }),
                        // T21: after a launch, the time before the body can
                        // be launched again, full while it is in the air
                        "lift": t.lift_wait * 100 / w.rules.stun.relaunch.max(1),
                        "lift_label": self.t("hud.lift"),
                        // T33: what the target's stance reflects, if it has one
                        "stance": spec.stances.get(t.stance)
                            .map(|st| self.t(&format!("stance.{}", st.mark))).unwrap_or_default(),
                    });
                }
                if self.in_sandbox {
                    out["buttons"] = json!([
                        btn("sandbox.spawn_dog", "spawn", "dog"),
                        btn("sandbox.spawn_pup", "spawn", "pup"),
                        btn("sandbox.spawn_big", "spawn", "big_dog"),
                        btn("sandbox.spawn_caster", "spawn", "caster"),
                        btn("sandbox.spawn_brute", "spawn", "brute"),
                        btn("sandbox.spawn_stalker", "spawn", "stalker"),
                        btn("sandbox.spawn_beast", "spawn", "beast"),
                        btn("sandbox.spawn_spent_keeper", "spawn", "spent_keeper"),
                        btn("sandbox.clear", "clear", ""),
                        btn("menu", "menu", ""),
                    ]);
                }
                if let Some(a) = self.tutorial.asking() {
                    out["prompt"] = json!({
                        "action": a,
                        "label": self.t(&format!("action.{a}")),
                        "button": self.button(a),
                        "paused": matches!(self.tutorial.phase, crate::tutorial::Phase::Paused { .. }),
                        "hint": if self.tutorial.again {
                            self.t("drill.again")
                        } else if self.tutorial.hint() {
                            self.t("hint")
                        } else {
                            String::new()
                        },
                    });
                }
                if !self.tutorial.strip.is_empty() && self.screen == Screen::Fight {
                    let at = self.tutorial.strip_at(w);
                    let broken = at == 0 && !w.hero.combo.presses.is_empty();
                    out["strip"] = json!({
                        "items": self.tutorial.strip.iter().enumerate().map(|(i, p)| json!({
                            "label": self.t(&format!("action.{p}")), "button": self.button(p),
                            "done": i < at, "next": i == at,
                        })).collect::<Vec<_>>(),
                        "note": if broken { self.t("strip.again") } else { String::new() },
                    });
                }
            }
            Screen::Won => {
                let last = self
                    .arenas
                    .get(self.arena + 1)
                    .is_none_or(|a| a.drill != self.arenas[self.arena].drill);
                // T6: the fight's style grade and what made it
                let st = &w.style;
                let grade = st.grade(&w.style_rules).unwrap_or("D");
                out["lines"] = json!([
                    self.t(if last { "won.last" } else { "won" }),
                    format!("{}: {}", self.t("style.grade"), grade),
                    format!(
                        "{}: {}",
                        self.t("style.top"),
                        st.top
                            .map(|i| w.style_rules.meter.ranks[i].0.as_str())
                            .unwrap_or("D")
                    ),
                    format!(
                        "{}: {}.{} s · {}: {} · {}: {} · {}: {} · {}: {}",
                        self.t("style.air"),
                        st.air_ticks / 60,
                        st.air_ticks % 60 / 6,
                        self.t("style.most"),
                        st.most_at_once,
                        self.t("style.slams"),
                        st.slams,
                        self.t("style.repeats"),
                        st.repeats,
                        self.t("style.bites"),
                        st.bites
                    ),
                ]);
                out["buttons"] = self.card_json();
            }
            Screen::Lost => {
                out["lines"] = json!([self.t("lost")]);
                out["buttons"] = self.card_json();
            }
            Screen::Talk => out["talk"] = self.talk_ui(),
            Screen::Ending => out["ending"] = self.ending_ui(),
            Screen::Bridge => out["bridge"] = self.bridge_ui(),
            Screen::Journal => {
                let mut j = self.journal_ui();
                self.mark_focus(&mut j, true);
                out["journal"] = j;
            }
            Screen::Moves => out["moves"] = self.moves_ui(),
            Screen::Controllers => out["controllers"] = self.pads_ui(),
            Screen::Paused => {
                out["heading"] = json!(self.t("paused"));
                // T3: Escape frees the mouse and pauses, so the sandbox's
                // spawn tools sit in the pause card where a free mouse can reach them.
                out["buttons"] = self.card_json();
            }
        }
        // T41: the save the page keeps, and a refused one to keep beside it
        // T55: the story's numbers changing, in a corner, on any screen
        out["stat_pop"] = self.stat_pop_ui();
        out["save"] = json!({
            "serial": self.save_serial,
            "text": if self.save_serial > 0 { self.save_text() } else { String::new() },
            "refused": self.refused.as_ref().map(|r| r.1.clone()).unwrap_or_default(),
            "refused_note": self.refused.as_ref().map(|r| self.t(&r.0)).unwrap_or_default(),
        });
        // T17: the music's controls show on the title, the menu and the
        // pause card, out of the fight's way
        out["music"] = json!({
            "shown": matches!(self.screen, Screen::Title | Screen::Menu | Screen::Paused),
            "label": self.t("music.label"),
            "on": self.music_on,
            "on_label": self.t("music.on"),
            "off_label": self.t("music.off"),
            "volume": self.music_volume,
            "max": self.music.max,
            "volume_label": self.t("music.volume"),
            "missing": self.t("music.missing"),
        });
        out
    }

    /// The state the browser check and the playtest runners read.
    pub fn probe(&self) -> serde_json::Value {
        serde_json::json!({
            "screen": self.screen.name(),
            "tick": self.world.tick,
            // T36: the finisher's tick while one plays
            "finish": self.world.finish.as_ref().map_or(-1, |f| f.t as i32),
            "enemies": self.world.enemies.len(),
            "alive": self.world.enemies.iter().filter(|e| e.state != State::Dead).count(),
            "hero_clip": self.world.hero.anim.clip,
            // T57: a demo playing, or done ("" when none)
            "demo": self.demo.as_ref().map_or("", |d| if d.done { "done" } else { "playing" }),
            "device": self.device,
            // T58: the controller slot read (-1 for none)
            "pad": self.pad_slot(),
            "arena": self.arena,
            // T60: the wave the fight is on (1 in a fight without waves)
            "wave": self.world.wave,
            "instances": self.dynamic.0.len() / render::INSTANCE_VALUES + self.scenery.0.len() / render::INSTANCE_VALUES,
        })
    }
}

/// Every stride and offset the page needs to upload and draw, so `gl.js`
/// holds no layout of its own (after Protection of the Spheres).
pub fn numbers() -> String {
    use crate::mesh::VERTEX_VALUES;
    use crate::render::*;
    let b = BYTES_PER_VALUE;
    serde_json::json!({
        "vertex_values": VERTEX_VALUES,
        "vertex": {"stride": VERTEX_VALUES * b, "attributes": [["aPos", 3, 0], ["aNormal", 3, 3 * b]]},
        "instance": {"stride": INSTANCE_VALUES * b, "attributes": [["iA", 4, 0], ["iB", 4, 4 * b], ["iC", 4, 8 * b], ["iD", 4, 12 * b]]},
        "buffers": {"scenery": BUF_SCENERY, "dynamic": BUF_DYNAMIC},
        "passes": {"solid": PASS_SOLID, "ink": PASS_INK, "tint": PASS_TINT},
        "draw_values": DRAW_VALUES,
        "mat_values": MAT_VALUES,
        "view_values": 16,
        "mesh_count": MESH_COUNT,
        "uniforms": [["uLightDir", 3], ["uSky", 3], ["uFog", 3], ["uFogRange", 2], ["uLight", 3], ["uInk", 3], ["uInkSize", 3], ["uBands", 4], ["uAmbient", 3], ["uGround", 3], ["uQ", 1], ["uEps", 1], ["uPasses", 4], ["uGlow", 2], ["uStripe", 4], ["uStripeStyle", 2], ["uTau", 1], ["uWave0", 4], ["uWave1", 4], ["uWave2", 4], ["uWave3", 4], ["uPhase", 4], ["uSway", 4], ["uBend", 2]],
        "ui_every_ms": 100,
        "noise_samples": 48000,
    })
    .to_string()
}

/// White noise for the page's sounds, from a fixed seed, as Q16 in
/// [-1, 1]: the core makes the randomness so the page needs none (D3).
pub fn noise(n: usize) -> Vec<i32> {
    let mut r = crate::rng::Rng::new(0x5EED);
    (0..n).map(|_| r.between(-ONE, ONE)).collect()
}

/// A vertex list for one mesh, for the page to upload once.
pub fn mesh(id: u32) -> Vec<i32> {
    crate::mesh::Mesh::ALL
        .get(id as usize)
        .map(|m| crate::mesh::vertices(*m))
        .unwrap_or_default()
}

/// `{"ok": true}` or `{"error": "..."}`, the template's convention.
pub fn answer(r: Result<(), String>) -> String {
    match r {
        Ok(()) => "{\"ok\":true}".to_string(),
        Err(e) => serde_json::json!({ "error": e }).to_string(),
    }
}

/// The events as JSON for the page: kind, name, and a sound's rate and
/// gain as Q16 (the page multiplies by its one Q16 step).
pub fn events_json(ev: &[Event]) -> String {
    serde_json::to_string(
        &ev.iter()
            .map(|e| serde_json::json!({"kind": e.kind, "name": e.name, "rate": e.a, "gain": e.b}))
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_files_load() {
        let g = Game::new();
        assert_eq!(
            (0..g.arenas.len())
                .filter(|&i| !g.arenas[i].drill && g.world_of(i) <= 2)
                .count(),
            21,
            "the story's 21 arenas (T30: the hive; T31: the brood pit; T32: the docks; T33: the lamp room)"
        );
        // T42: act three, three fights for each of the six endings
        assert_eq!(
            (0..g.arenas.len())
                .filter(|&i| (3..=8).contains(&g.world_of(i)))
                .count(),
            22,
            "T44: four burrower fights"
        );
        assert_eq!(g.act3.routes.len(), 6);
        // T28: and the training drills, one for each input, combo and chain
        // (T31: and the parry and the beast's throw)
        // (T45: and the Undertow, Meteor and Air Suplex strings; T51: the
        // staff's Still Water; T68 to T71: the Comet, Geyser, Waterspout,
        // the Air Suplex on a beast and changing your throw)
        assert_eq!(g.arenas.iter().filter(|a| a.drill).count(), 41);
        assert!(g.text.contains_key("title"));
    }

    /// A PS5 DualSense and an Xbox pad name their buttons by their own
    /// glyphs (accessibility: prompts name the button for the device).
    #[test]
    fn a_pad_is_known_by_its_id() {
        assert_eq!(pad_kind("054c-0ce6-DualSense Wireless Controller"), "playstation");
        assert_eq!(
            pad_kind("Xbox Wireless Controller (STANDARD GAMEPAD Vendor: 045e)"),
            "xbox"
        );
    }

    /// CS-14: standard-mapping pad buttons map to actions with no set-up.
    #[test]
    fn pad_buttons_map_to_actions() {
        let mut g = Game::new();
        let mut b = vec![false; 17];
        b[2] = true; // Square / X
        b[4] = true; // L1 / LB
        g.pad(b, vec![0; 4], "054c DualSense");
        assert_eq!(g.bits() & (B_LIGHT | B_MOD), B_LIGHT | B_MOD);
        assert_eq!(g.device, "playstation");
        let mut b = vec![false; 17];
        b[3] = true; // Triangle / Y
        g.pad(b, vec![0; 4], "xbox");
        assert_ne!(g.bits() & B_HEAVY, 0);
        // T31: LT / L2 parries (T19 had it grab; the grab is L1 / LB tapped)
        let mut g = Game::new();
        let mut b = vec![false; 17];
        b[6] = true;
        g.pad(b, vec![0; 4], "xbox");
        assert_eq!(g.bits(), B_PARRY);
        // T20: the d-pad: up and left cycle back, down and right forward
        for (i, want) in [
            (12, B_CYCLE_BACK),
            (13, B_CYCLE),
            (14, B_CYCLE_BACK),
            (15, B_CYCLE),
        ] {
            let mut g = Game::new();
            let mut b = vec![false; 17];
            b[i] = true;
            g.pad(b, vec![0; 4], "xbox");
            assert_eq!(g.bits() & (B_CYCLE | B_CYCLE_BACK), want, "button {i}");
        }
    }

    /// T18: while a finished string's banner runs, the HUD names it, with
    /// the hero's count of finished strings so the page can tell a new one.
    #[test]
    fn the_hud_names_a_finished_string() {
        let mut g = Game::new();
        g.act("sandbox", "").unwrap();
        assert!(g.ui()["hud"]["combo"].is_null());
        g.world.hero.finished = Some("first".into());
        g.world.hero.finished_count = 3;
        g.world.hero.banner = 5;
        let c = g.ui()["hud"]["combo"].clone();
        assert_eq!(c["name"], "First string");
        assert_eq!(c["serial"], 3);
        g.world.hero.banner = 0;
        assert!(g.ui()["hud"]["combo"].is_null(), "gone when the banner runs out");
    }

    /// T17: the music starts on at 60 of 100; its toggle flips it, its
    /// volume keeps within 0 to 100, and its controls show on the title,
    /// the menu and the pause card but not in a fight.
    #[test]
    fn music_toggles_and_keeps_its_volume() {
        let mut g = Game::new();
        let m = g.ui()["music"].clone();
        assert_eq!(
            (
                m["shown"].clone(),
                m["on"].clone(),
                m["volume"].clone(),
                m["max"].clone()
            ),
            (
                serde_json::json!(true),
                serde_json::json!(true),
                serde_json::json!(60),
                serde_json::json!(100)
            )
        );
        assert_eq!(m["label"], "Music");
        g.act("music", "").unwrap();
        assert_eq!(g.ui()["music"]["on"], false);
        g.act("music", "").unwrap();
        assert_eq!(g.ui()["music"]["on"], true);
        g.act("volume", "35").unwrap();
        assert_eq!(g.ui()["music"]["volume"], 35);
        g.act("volume", "250").unwrap();
        assert_eq!(g.ui()["music"]["volume"], 100);
        g.act("volume", "-4").unwrap();
        assert_eq!(g.ui()["music"]["volume"], 0);
        assert!(g.act("volume", "loud").is_err());
        g.act("sandbox", "").unwrap();
        assert_eq!(g.ui()["music"]["shown"], false, "not in a fight");
        g.act("pause", "").unwrap();
        assert_eq!(g.ui()["music"]["shown"], true);
    }

    /// T3: Escape pauses and frees the mouse, so the sandbox's pause card
    /// carries the spawn tools; spawning there keeps the game paused, and
    /// the arena's pause card does not offer them.
    #[test]
    fn sandbox_pause_card_spawns() {
        let mut g = Game::new();
        g.act("sandbox", "").unwrap();
        g.act("pause", "").unwrap();
        let ui = g.ui();
        let acts: Vec<&str> = ui["buttons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["act"].as_str().unwrap())
            .collect();
        assert_eq!(
            acts,
            // T31: seven kinds to spawn, the beast the seventh; T57: Moves;
            // T58: Controllers; T60: the drifter and the hush, ninth
            [
                "resume",
                "moves",
                "controllers",
                "spawn",
                "spawn",
                "spawn",
                "spawn",
                "spawn",
                "spawn",
                "spawn",
                "spawn",
                "spawn",
                "clear",
                "menu"
            ]
        );
        let before = g.world.enemies.len();
        g.act("spawn", "dog").unwrap();
        assert_eq!(g.world.enemies.len(), before + 1);
        assert_eq!(g.screen, Screen::Paused);
        g.act("resume", "").unwrap();
        assert_eq!(g.screen, Screen::Sandbox);
        g.act("arena", "0").unwrap();
        g.act("skip", "").unwrap();
        g.act("pause", "").unwrap();
        // resume, Moves, Controllers (T58), menu
        assert_eq!(g.ui()["buttons"].as_array().unwrap().len(), 4);
    }

    /// T1, worked by hand: at the origin facing -z (camera yaw 0, pitch 0
    /// for the check), the pivot is 1.2 m to the right (+x) and the eye is
    /// 6 m behind it (+z) and 1.5 m above the 1.5 m chest.
    #[test]
    fn the_camera_sits_up_and_to_the_side() {
        let mut g = Game::new();
        g.act("sandbox", "").unwrap();
        g.world.cam_yaw = 0;
        g.world.cam_pitch = 0;
        let cam = g.camera();
        assert_eq!(cam.eye.x, mm(1200));
        assert_eq!(cam.eye.z, mm(6000));
        assert_eq!(cam.eye.y, mm(1500) + mm(1500));
    }

    /// T1: the mouse or right stick turns the camera even while locked on;
    /// lock-on steers it back only after `camera_follow_after` quiet ticks.
    #[test]
    fn look_input_holds_the_camera_against_lock_on() {
        let mut g = Game::new();
        g.act("sandbox", "").unwrap();
        g.world.spawn("dog", v3(fx::int(8), 0, 0), 0).unwrap();
        g.world.cam_yaw = 0;
        let turned = fx::deg(-40);
        g.step(Input {
            look_yaw: turned,
            ..Input::default()
        });
        let after = g.world.cam_yaw;
        let quiet = g.world.rules.camera_follow_after;
        for _ in 0..quiet - 2 {
            g.step(Input::default());
        }
        assert_eq!(g.world.cam_yaw, after, "the player's turn holds");
        for _ in 0..60 {
            g.step(Input::default());
        }
        assert_ne!(g.world.cam_yaw, after, "then lock-on brings the target back");
    }

    fn fight(g: &mut Game) {
        g.act("arena", "0").unwrap();
        g.act("skip", "").unwrap();
        assert_eq!(g.screen, Screen::Fight);
    }

    /// CS-13: a checkpoint just before each fight; a retry puts the world
    /// back to it.
    #[test]
    fn checkpoint_before_each_fight() {
        for i in 0..g_arenas() {
            let mut g = Game::new();
            g.act("arena", &i.to_string()).unwrap();
            assert!(g.checkpoint.is_none());
            g.act("skip", "").unwrap();
            let cp = g.checkpoint.as_ref().expect("taken at the start of the fight");
            assert_eq!(cp.tick, g.world.tick, "taken just before the fight");
            assert_eq!(cp.enemies.len(), g.arenas[i].spawn.len());
        }
        let mut g = Game::new();
        fight(&mut g);
        for _ in 0..200 {
            g.step(Input::bits(0));
        }
        g.world.hero.health = 0;
        g.step(Input::bits(0));
        assert_eq!(g.screen, Screen::Lost);
        g.act("retry", "").unwrap();
        assert_eq!(g.world.tick, g.checkpoint.as_ref().unwrap().tick);
        assert_eq!(g.world.hero.health, g.world.rules.hero.health);
    }

    fn g_arenas() -> usize {
        Game::new().arenas.len()
    }

    /// T7: Arena 5 is a caster and two young dogs; the caster staggers
    /// from any hit and takes no attack token.
    #[test]
    fn arena5_is_a_caster_and_two_young_dogs() {
        let mut g = Game::new();
        g.act("arena", "4").unwrap();
        g.act("skip", "").unwrap();
        let mut kinds: Vec<&str> = g.world.enemies.iter().map(|e| e.kind.as_str()).collect();
        kinds.sort();
        // T44: and a mudfish under the reed bank
        assert_eq!(kinds, ["caster", "mudfish", "pup", "pup"]);
        assert_eq!(g.world.pack.size, 1);
        let c = &g.world.rules.enemies["caster"];
        assert_eq!(c.poise, 0, "easily staggered");
        assert!(c.cast.is_some() && !c.attacks);
    }

    /// T8: Arena 6 is a caster and two large dogs, and its pack lets two
    /// attack at once; the pack size survives a retry.
    #[test]
    fn arena6_is_a_caster_and_two_large_dogs_both_attacking() {
        let mut g = Game::new();
        g.act("arena", "5").unwrap();
        g.act("skip", "").unwrap();
        let mut kinds: Vec<&str> = g.world.enemies.iter().map(|e| e.kind.as_str()).collect();
        kinds.sort();
        assert_eq!(kinds, ["caster", "large_dog", "large_dog"]);
        assert_eq!(g.world.pack.size, 2);
        g.world.pack.size = 1;
        g.retry();
        assert_eq!(g.world.pack.size, 2, "the checkpoint keeps the pack");
    }

    /// T15: Arenas 9-11 mix the kinds that exist, with the two variants:
    /// the pumphouse (a brute, two scouts, a caster), the pier (a heavy
    /// brute and two large dogs, two attackers), the gasworks (a heavy
    /// brute, two scouts, a caster; R15.1; T66: its two scouts are now two
    /// drifters).
    #[test]
    fn arenas_9_to_11_mix_the_kinds() {
        let want: [(&[&str], usize); 3] = [
            (&["brute", "caster", "scout", "scout"], 1),
            (&["heavy_brute", "large_dog", "large_dog"], 2),
            (&["caster", "drifter", "drifter", "heavy_brute"], 1),
        ];
        for (n, (kinds, size)) in want.iter().enumerate() {
            let mut g = Game::new();
            g.act("arena", &(8 + n).to_string()).unwrap();
            g.act("skip", "").unwrap();
            let mut got: Vec<&str> = g.world.enemies.iter().map(|e| e.kind.as_str()).collect();
            got.sort();
            assert_eq!(&got, kinds, "arena {}", 9 + n);
            assert_eq!(g.world.pack.size, *size, "arena {}", 9 + n);
            assert_eq!(g.arenas[8 + n].chapter, "shore");
        }
    }

    /// T66: drifters in acts one and two, where the fight score's plan put
    /// them (tools/fight_score.py --plan, journal 2026-12-03-t66-drifters):
    /// one in Arena 4, two in Arena 11, one in Arena 13 (in the mudfish's
    /// place), one in Arena 18, and none in any other fight of Arenas 1 to
    /// 21.
    #[test]
    fn drifters_fly_in_four_fights_of_acts_one_and_two() {
        let want = [(3, 1), (10, 2), (12, 1), (17, 1)];
        for n in 0..21 {
            let mut g = Game::new();
            g.act("arena", &n.to_string()).unwrap();
            g.act("skip", "").unwrap();
            let got = g.world.enemies.iter().filter(|e| e.kind == "drifter").count();
            let w = want.iter().find(|(i, _)| *i == n).map_or(0, |(_, c)| *c);
            assert_eq!(got, w, "arena {}", n + 1);
        }
        let mut g = Game::new();
        g.act("arena", "12").unwrap();
        g.act("skip", "").unwrap();
        let mut kinds: Vec<&str> = g.world.enemies.iter().map(|e| e.kind.as_str()).collect();
        kinds.sort();
        assert_eq!(kinds, ["beast", "dog", "dog", "drifter"], "the pit");
    }

    /// T73 (R72.2, CS-Q51 A): act three's one flier fight is shore 2, The
    /// broken pier: a stalker and two drifters. Act three is arenas 54 to 75
    /// (indices 53 to 74); index 66 is act3_shore_2.
    #[test]
    fn two_drifters_hang_over_the_broken_pier() {
        for n in 53..75 {
            let mut g = Game::new();
            g.act("arena", &n.to_string()).unwrap();
            g.act("skip", "").unwrap();
            let got = g.world.enemies.iter().filter(|e| e.kind == "drifter").count();
            assert_eq!(got, if n == 66 { 2 } else { 0 }, "arena index {n}");
        }
        let mut g = Game::new();
        g.act("arena", "66").unwrap();
        g.act("skip", "").unwrap();
        let mut kinds: Vec<&str> = g.world.enemies.iter().map(|e| e.kind.as_str()).collect();
        kinds.sort();
        assert_eq!(kinds, ["drifter", "drifter", "hollow_stalker"]);
    }

    fn g_models_14_to_20() -> Vec<String> {
        let mut out = Vec::new();
        for n in 13..20 {
            let mut g = Game::new();
            g.act("arena", &n.to_string()).unwrap();
            g.act("skip", "").unwrap();
            out.extend(g.world.enemies.iter().map(|e| e.model.clone()));
        }
        out
    }

    /// T32: Arenas 14-20, Chapter 5, the docks, reuse the kinds: no new
    /// skeleton, five new variants of old kinds, and the placements vary
    /// (a ring of six pups 7 m round the hero; stalkers on both flanks;
    /// pups behind the hero). Each fight's kinds and attackers by hand.
    /// T66: one of the sea wall's three scouts is now a drifter.
    #[test]
    fn arenas_14_to_20_reuse_the_kinds() {
        let want: [(&[&str], usize); 7] = [
            (&["alpha_dog", "pup", "pup", "pup", "pup", "pup", "pup"], 2),
            (&["beast_whelp", "beast_whelp", "storm_caster"], 1),
            (&["iron_brute", "stalker", "stalker"], 1),
            (&["elder_beast", "mudfish", "pup", "pup"], 1),
            (&["drifter", "scout", "scout", "storm_caster", "storm_caster"], 2),
            (&["alpha_dog", "alpha_dog", "beast_whelp", "heavy_brute"], 1),
            (&["beast_whelp", "beast_whelp", "warden"], 1),
        ];
        for (n, (kinds, size)) in want.iter().enumerate() {
            let mut g = Game::new();
            g.act("arena", &(13 + n).to_string()).unwrap();
            g.act("skip", "").unwrap();
            let mut got: Vec<&str> = g.world.enemies.iter().map(|e| e.kind.as_str()).collect();
            got.sort();
            assert_eq!(&got, kinds, "arena {}", 14 + n);
            assert_eq!(g.world.pack.size, *size, "arena {}", 14 + n);
            assert_eq!(g.arenas[13 + n].chapter, "docks");
            for e in &g.world.enemies {
                assert!(crate::clip::ENEMY_MODELS.contains(&e.model.as_str()));
            }
        }
        // no skeleton made for them: only the four of T1-T31 (T33's keeper
        // came after, for the boss; T44's mudfish, on the fish, joins two;
        // T66's drifter, made for act four, joins the sea wall)
        for e in &g_models_14_to_20() {
            assert!(
                ["dog", "brute", "stalker", "beast", "fish", "drifter"].contains(&e.as_str()),
                "{e}"
            );
        }
        // the cranes: six pups on a ring 7 m round the hero
        let mut g = Game::new();
        g.act("arena", "13").unwrap();
        g.act("skip", "").unwrap();
        for e in g.world.enemies.iter().filter(|e| e.kind == "pup") {
            let d = e.pos.sub(g.world.hero.pos).len_xz();
            assert!((d - fx::int(7)).abs() < fx::int(1) / 10, "{d}");
        }
        // the dry dock: a stalker on each flank; the slipway: pups behind
        g.act("arena", "15").unwrap();
        g.act("skip", "").unwrap();
        let xs: Vec<i32> = g
            .world
            .enemies
            .iter()
            .filter(|e| e.kind == "stalker")
            .map(|e| e.pos.x.signum())
            .collect();
        assert_eq!(xs, [-1, 1]);
        g.act("arena", "16").unwrap();
        g.act("skip", "").unwrap();
        assert!(g
            .world
            .enemies
            .iter()
            .filter(|e| e.kind == "pup")
            .all(|e| e.pos.z > 0));
    }

    /// Arena 4 (Sam, 2026-11-18): four dogs and one large dog, all in the
    /// fight at once; T66 (Sam, 2026-12-03): one dog is now a drifter, the
    /// game's first, and the large one fights back (unlike Arena 3's
    /// injured dog).
    #[test]
    fn arena4_is_a_pack_a_drifter_and_a_large_dog_at_once() {
        let mut g = Game::new();
        g.act("arena", "3").unwrap();
        g.act("skip", "").unwrap();
        let mut kinds: Vec<&str> = g.world.enemies.iter().map(|e| e.kind.as_str()).collect();
        kinds.sort();
        assert_eq!(kinds, ["dog", "dog", "dog", "drifter", "large_dog"]);
        let big = g.world.enemies.iter().find(|e| e.kind == "large_dog").unwrap();
        assert_ne!(
            big.state,
            crate::world::State::Stunned,
            "the large dog is not lying injured"
        );
        let spec = &g.world.rules.enemies["large_dog"];
        assert!(spec.attacks && !spec.injured && spec.bite > 0);
        assert!(spec.scale_pct > g.world.rules.enemies["dog"].scale_pct);
        // all five are in lock range from the start, so all join at once
        let range = mm(g.world.rules.hero.lock_range_mm);
        for e in &g.world.enemies {
            assert!(
                e.pos.sub(g.world.hero.pos).len_xz() < range,
                "{} starts out of range",
                e.kind
            );
        }
    }

    /// T12: with lock-on on a brute, the HUD names it and gives its health
    /// and guard in percent. Brute: health 360, guard 6. Untouched: 100 and
    /// 100. After one light (damage 10, stagger 1): health 350 * 100 / 360 =
    /// 97, guard (6 - 1) * 100 / 6 = 83.
    #[test]
    fn the_locked_target_shows_its_health_and_guard() {
        let mut g = Game::new();
        g.act("arena", "6").unwrap();
        g.act("skip", "").unwrap();
        g.world.enemies.retain(|e| e.kind == "brute");
        g.world.enemies.truncate(1);
        let id = g.world.enemies[0].id;
        g.world.enemies[0].brain.with_tree("big_dog", 1);
        g.world.enemies[0].pos = v3(0, 0, -mm(2600));
        g.world.hero.pos = v3(0, 0, 0);
        g.world.hero.yaw = 0;
        g.world.hero.lock = Some(id);
        let t = g.ui()["hud"]["target"].clone();
        assert_eq!(t["name"], "Brute");
        assert_eq!(t["health"], 100);
        assert_eq!(t["guard"], 100);
        assert_eq!(t["guarded"], true);
        g.step(Input::bits(B_LIGHT));
        for _ in 0..20 {
            g.step(Input::bits(0));
        }
        let t = g.ui()["hud"]["target"].clone();
        assert_eq!(t["health"], 97);
        assert_eq!(t["guard"], 83);
        g.world.hero.lock = None;
        assert!(g.ui()["hud"]["target"].is_null(), "no lock, no bar");
    }

    /// T16: told of a software renderer, the game rebuilds the stage with
    /// no grass tufts; a fresh game has them.
    #[test]
    fn a_software_renderer_gets_the_stage_without_grass() {
        let tufts = |g: &Game| {
            g.scenery
                .1
                .iter()
                .filter(|r| r.1 == crate::mesh::Mesh::Tuft as u32)
                .count()
        };
        let mut g = Game::new();
        assert_eq!(tufts(&g), 1, "one run of tufts");
        let v = g.scenery_version;
        g.act("software", "1").unwrap();
        assert_eq!(tufts(&g), 0);
        assert!(g.scenery_version > v, "the page uploads it again");
        g.act("sandbox", "").unwrap();
        assert_eq!(tufts(&g), 0, "and every stage after");
    }

    /// T53: every menu goes back to the main menu, by a button and by
    /// Circle / B: the fights menu, training and the story menu. Start on
    /// the fights menu moves the pad into the hero picker, where down and
    /// Cross wear a look and Circle leaves. The story menu shows the city
    /// map and the picker, and the pad moves through its buttons and then
    /// the picker's open choices.
    #[test]
    fn every_menu_goes_back_and_answers_a_pad() {
        let mut g = Game::new();
        g.device = "playstation";
        let tap = |g: &mut Game, bits: u32| {
            g.step(Input::bits(bits));
            g.step(Input::bits(0));
        };
        g.act("start", "").unwrap();
        assert!(g.ui()["story"]["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["act"] == "title"));
        tap(&mut g, B_LAUNCH);
        assert_eq!(g.screen, Screen::Title, "the fights menu goes back");
        g.act("training", "").unwrap();
        tap(&mut g, B_LAUNCH);
        assert_eq!(g.screen, Screen::Title, "training goes back");
        g.playtest = true;
        g.act("unlock_all", "").unwrap();
        g.act("start", "").unwrap();
        tap(&mut g, B_SKIP);
        assert!(g.hero_pad, "Start opens the hero picker");
        assert_eq!(g.ui()["story"]["look"]["skins"][0]["focus"], true);
        tap(&mut g, B_BACK);
        assert_eq!(g.ui()["story"]["look"]["skins"][1]["focus"], true);
        tap(&mut g, B_JUMP);
        assert_eq!(g.skin, "trawlerman");
        tap(&mut g, B_LAUNCH);
        assert!(!g.hero_pad);
        assert_eq!(g.screen, Screen::Menu, "Circle leaves the picker, not the menu");
        g.act("journal", "").unwrap();
        let j = g.ui()["journal"].clone();
        assert!(
            !j["map"]["nodes"].as_array().unwrap().is_empty(),
            "the story menu shows the map"
        );
        assert_eq!(j["look"]["skins"].as_array().unwrap().len(), 6, "and the picker");
        assert_eq!(j["buttons"][0]["focus"], true);
        let stops = j["buttons"].as_array().unwrap().len() + j["seen"].as_array().unwrap().len();
        for _ in 0..stops {
            tap(&mut g, B_BACK);
        }
        assert_eq!(
            g.ui()["journal"]["look"]["skins"][0]["focus"],
            true,
            "past its buttons, the picker"
        );
        tap(&mut g, B_BACK);
        tap(&mut g, B_BACK);
        tap(&mut g, B_JUMP);
        assert_eq!(g.skin, "doorman");
        assert_eq!(g.screen, Screen::Journal);
        tap(&mut g, B_LAUNCH);
        assert_eq!(g.screen, Screen::Title, "the story menu goes back");
    }

    /// T29: the menus by pad alone. Title (T41): down to Fights, Cross
    /// opens the fights menu. Fights menu: down
    /// three times picks the fourth fight (index 3); a stick held down is
    /// one move, not one a tick; up past the top stays on the first; Square
    /// skips to the fight. Fight: Options pauses; down focuses the second
    /// button and a pad names Cross on it; Circle resumes. Lost: Cross on
    /// the focused Retry retries.
    #[test]
    fn the_menus_answer_a_pad() {
        let mut g = Game::new();
        // T43: a story run at the Light Keeper has reached every fight
        let mut r = g.new_run();
        r.next = 20;
        g.run = Some(r);
        g.device = "playstation";
        let tap = |g: &mut Game, bits: u32| {
            g.step(Input::bits(bits));
            g.step(Input::bits(0));
        };
        tap(&mut g, B_BACK);
        tap(&mut g, B_JUMP);
        assert_eq!(g.screen, Screen::Menu);
        for _ in 0..3 {
            tap(&mut g, B_CYCLE);
        }
        assert_eq!(g.picked, 3);
        let mut held = Input::bits(0);
        held.stick_z = -ONE;
        for _ in 0..20 {
            g.step(held);
        }
        g.step(Input::bits(0));
        assert_eq!(g.picked, 4, "a held stick moves once");
        for _ in 0..9 {
            tap(&mut g, B_CYCLE_BACK);
        }
        assert_eq!(g.picked, 0, "it stops at the top");
        assert!(g.ui()["story"]["pad"]
            .as_str()
            .unwrap()
            .contains("Square: skip to the fight"));
        tap(&mut g, B_CYCLE);
        tap(&mut g, B_LIGHT);
        assert_eq!((g.screen, g.arena), (Screen::Fight, 1));
        tap(&mut g, B_SKIP);
        assert_eq!(g.screen, Screen::Paused);
        tap(&mut g, B_BACK);
        let b = g.ui()["buttons"].clone();
        assert_eq!(b[1]["focus"], true);
        assert_eq!(b[1]["pad"], "Cross");
        assert_eq!(b[0]["focus"], false);
        tap(&mut g, B_LAUNCH);
        assert_eq!(g.screen, Screen::Fight, "Circle resumes");
        g.world.hero.health = 0;
        g.step(Input::bits(0));
        assert_eq!(g.screen, Screen::Lost);
        tap(&mut g, B_JUMP);
        assert_eq!(g.screen, Screen::Fight, "Cross on Retry");
        // on the keyboard nothing is marked focused
        g.device = "keyboard";
        tap(&mut g, B_SKIP);
        assert_eq!(g.ui()["buttons"][0]["focus"], false);
    }

    /// T28: a drill's steps come in order and only by their prompts: a
    /// heavy pressed before the light step is asked does not pass it; the
    /// light step pauses the world until light is pressed; the drill is won
    /// 61 ticks after its last step; and a step whose moment never comes
    /// starts its chain again 150 ticks after the step before it.
    #[test]
    fn a_drill_runs_its_steps_in_order() {
        let mut g = Game::new();
        let i = g.arenas.iter().position(|a| a.id == "drill_launch").unwrap();
        g.act("arena", &i.to_string()).unwrap();
        g.act("skip", "").unwrap();
        assert!(g.tutorial.ordered);
        // the first step (light, at the start) slows then pauses
        for _ in 0..12 {
            g.step(Input::bits(0));
        }
        assert_eq!(g.tutorial.asking(), Some("light"));
        assert!(matches!(g.tutorial.phase, crate::tutorial::Phase::Paused { .. }));
        g.step(Input::bits(B_HEAVY));
        g.step(Input::bits(0));
        assert!(g.tutorial.passed.is_empty(), "a heavy does not answer a light");
        g.step(Input::bits(B_LIGHT));
        assert!(g.tutorial.passed.contains("d.launch.1"));
        // and a step done before it is asked is not passed: a Whirlwind
        // Strike before the sparring dog leaps does not pass the step that
        // asks for one when it leaps
        let mut f = Game::new();
        let k = f.arenas.iter().position(|a| a.id == "drill_whirl").unwrap();
        f.act("arena", &k.to_string()).unwrap();
        f.act("skip", "").unwrap();
        f.step(Input::bits(B_MOD));
        f.step(Input::bits(B_MOD | B_LIGHT));
        for _ in 0..3 {
            f.step(Input::bits(0));
        }
        assert_eq!(
            f.world.hero.act.as_ref().map(|a| a.name.as_str()),
            Some("whirl"),
            "it whirls"
        );
        assert!(f.tutorial.passed.is_empty(), "but the step waits for the leap");
        // then the launcher on the stunned dummy, and the drill is won
        for t in 0..400 {
            let b = match g.tutorial.asking() {
                Some(a) if t % 2 == 0 => crate::tutorial::bits_for(a),
                _ => 0,
            };
            g.step(Input::bits(b));
            if g.screen == Screen::Won {
                break;
            }
        }
        assert_eq!(g.screen, Screen::Won);
        assert_eq!(g.tutorial.passed.len(), 2);
        // a chain whose air step's moment never comes (the launched dummy is
        // carried out of reach): 150 ticks after the jump, the drill starts
        // from its first step
        let mut g = Game::new();
        let i = g.arenas.iter().position(|a| a.id == "drill_air_string").unwrap();
        g.act("arena", &i.to_string()).unwrap();
        g.act("skip", "").unwrap();
        let mut jumped_at = None;
        for t in 0..600u32 {
            let b = match g.tutorial.asking() {
                Some(a) if t % 2 == 0 => crate::tutorial::bits_for(a),
                _ => 0,
            };
            g.step(Input::bits(b));
            if g.tutorial.passed.contains("d.air_string.3") && jumped_at.is_none() {
                jumped_at = Some(t);
                g.world.enemies[0].pos.x += crate::fx::int(20);
            }
            if g.tutorial.retries > 0 {
                break;
            }
        }
        assert!(jumped_at.is_some(), "it got as far as the jump");
        assert_eq!(g.tutorial.retries, 1, "the chain started again");
        assert!(g.tutorial.again);
        assert!(g.tutorial.passed.is_empty());
    }

    /// T28, T43: the drills have their own menu, Training, from the
    /// title: its stops read T1 to T32 (T40), none of the fights; and
    /// winning a drill goes on to the next drill, the last drill and the
    /// last story fight to the menu.
    #[test]
    fn the_training_branch_leaves_arena_3() {
        let mut g = Game::new();
        g.act("training", "").unwrap();
        let s = g.ui()["story"].clone();
        let nodes = s["map"]["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 41);
        assert_eq!(nodes[0]["number"], "T1");
        assert_eq!(nodes[34]["number"], "T35", "T45: the new strings' drills");
        assert_eq!(nodes[35]["number"], "T36", "T51: the staff's drill");
        assert_eq!(nodes[40]["number"], "T41", "T71: five drills for T68 to T70");
        assert_eq!(s["worlds"].as_array().unwrap().len(), 0, "no world tabs");
        assert_eq!(g.picked, 21, "the first drill is picked");
        // T1 is arena 21 (the 22nd): it goes on to T2; T32 (52) to the menu
        g.arena = 21;
        g.act("continue", "").unwrap();
        assert_eq!(g.arena, 22, "on to T2");
        g.arena = 52;
        g.screen = Screen::Won;
        g.act("continue", "").unwrap();
        assert_eq!(g.screen, Screen::Menu);
        g.arena = 10;
        g.act("continue", "").unwrap();
        assert_eq!(g.arena, 11, "Arena 11 leads on to the hive");
        // T33: World 1 ends with the hive: the menu opens on World 2's
        // first fight, the brood pit, which leads on to the docks
        g.arena = 11;
        g.screen = Screen::Won;
        g.act("continue", "").unwrap();
        assert_eq!((g.screen, g.picked), (Screen::Menu, 12));
        g.arena = 12;
        g.act("continue", "").unwrap();
        assert_eq!(g.arena, 13, "the brood pit leads on to the docks");
        g.arena = 19;
        g.act("continue", "").unwrap();
        assert_eq!(g.arena, 20, "the lighthouse leads on to the lamp room");
        // T58 (R58.2): the lamp room is World 2's last fight, so the menu
        // opens either way; the story does not run into the drills when
        // the menu leaves the pick alone, not on T1 (arena 21)
        g.arena = 20;
        g.picked = 20;
        g.screen = Screen::Won;
        g.act("continue", "").unwrap();
        assert_eq!(
            (g.screen, g.picked),
            (Screen::Menu, 20),
            "the story does not run into the drills"
        );
    }

    /// T31: answering the beast drill's prompts only at its pauses, as a
    /// player does, parries the sparring beast twice, breaks its guard,
    /// grabs it, tosses it up and wins; and answering the parry drill's,
    /// the sparring dog's two leaps are both parried.
    #[test]
    fn the_parry_drills_parry_and_throw() {
        for (id, parries, toss) in [("drill_beast", 2, true), ("drill_parry", 2, false)] {
            let mut g = Game::new();
            let i = g.arenas.iter().position(|a| a.id == id).unwrap();
            g.act("arena", &i.to_string()).unwrap();
            g.act("skip", "").unwrap();
            let mut ev = Vec::new();
            for t in 0..4000u32 {
                if g.screen != Screen::Fight {
                    break;
                }
                let stopped = matches!(g.tutorial.phase, crate::tutorial::Phase::Paused { .. });
                let b = match g.tutorial.asking() {
                    Some(a) if stopped && t % 2 == 0 => crate::tutorial::bits_for(a),
                    _ => 0,
                };
                g.step(Input::bits(b));
                ev.append(&mut g.pending);
            }
            let count = |k: &str, n: &str| ev.iter().filter(|e| e.kind == k && e.name == n).count();
            assert_eq!(g.screen, Screen::Won, "{id}");
            let kind = if toss { "sparring_beast" } else { "sparring_dog" };
            assert!(
                count("parried", kind) >= parries,
                "{id}: {}",
                count("parried", kind)
            );
            if toss {
                assert_eq!(count("guard_break", kind), 1);
                assert_eq!(count("throw", "toss_up"), 1);
            }
        }
    }

    /// T31: a drill step that starts its own chain waits for its moment:
    /// the parry drill's sparring dog held from leaping 400 ticks, its
    /// first step neither starts again nor says the moment passed.
    #[test]
    fn a_first_step_waits_for_its_moment() {
        let mut g = Game::new();
        let i = g.arenas.iter().position(|a| a.id == "drill_parry").unwrap();
        g.act("arena", &i.to_string()).unwrap();
        g.act("skip", "").unwrap();
        for _ in 0..400 {
            g.world.enemies[0].brain.cooldown = 10;
            g.step(Input::bits(0));
        }
        assert_eq!(g.tutorial.retries, 0);
        assert!(!g.tutorial.again);
    }

    /// T33: the story is split into worlds. World 1 runs to the hive and
    /// holds the drills; World 2 starts at the brood pit. The world tab
    /// picks a world's first fight and the menu shows only its chapters,
    /// stops and roads; the d-pad still walks the whole list.
    #[test]
    fn the_story_is_split_into_worlds() {
        let mut g = Game::new();
        // T43: a story run at the Light Keeper has reached every fight
        let mut r = g.new_run();
        r.next = 20;
        g.run = Some(r);
        g.act("start", "").unwrap();
        assert_eq!(
            (g.world_of(11), g.world_of(12), g.world_of(20), g.world_of(21)),
            (1, 2, 2, 1),
            "the hive, the pit, the lamp room, a drill"
        );
        g.act("world", "2").unwrap();
        assert_eq!(g.picked, 12);
        let s = g.ui()["story"].clone();
        assert_eq!(s["worlds"][1]["picked"], true);
        // T43: the map is the whole city: both worlds' fights, no drill
        let nodes = s["map"]["nodes"].as_array().unwrap();
        let firsts: Vec<&str> = nodes.iter().map(|n| n["number"].as_str().unwrap()).collect();
        assert_eq!(firsts.len(), 21);
        assert!(firsts.iter().all(|n| !n.starts_with('T')), "no drill on the city");
        let chapters: Vec<&str> = s["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["label"].as_str().unwrap())
            .collect();
        assert!(chapters[0].starts_with("Chapter 5"), "{chapters:?}");
        assert!(
            s["map"]["road"].as_str().unwrap().contains("M610 420 L690 540"),
            "T43: one city: the road runs from the hive to the brood pit beside it"
        );
        // the d-pad up from World 2's first fight is World 1's last
        g.step(Input::bits(0));
        g.step(Input::bits(B_FWD));
        assert_eq!((g.picked, g.world_of(g.picked)), (11, 1));
        // T42: worlds 3 to 8 are act three's routes; T60: World 9 is act
        // four, Arenas 22 to 30, and there is no World 10
        g.act("world", "9").unwrap();
        assert_eq!(g.arenas[g.picked].id, "arena22");
        assert!(g.act("world", "10").is_err());
    }

    /// T21: the target bar carries the relaunch timer in percent of its
    /// 240 ticks: 0 with none running, 60 left is 25, a fresh launch 100.
    #[test]
    fn the_target_bar_shows_the_relaunch_timer() {
        let mut g = Game::new();
        g.act("sandbox", "").unwrap();
        g.act("spawn", "dog").unwrap();
        let id = g.world.enemies[0].id;
        g.world.hero.lock = Some(id);
        let t = g.ui()["hud"]["target"].clone();
        assert_eq!(t["lift"], 0);
        assert_eq!(t["lift_label"], "Relaunch");
        g.world.enemies[0].lift_wait = 60;
        assert_eq!(g.ui()["hud"]["target"]["lift"], 25);
        g.world.enemies[0].lift_wait = 240;
        assert_eq!(g.ui()["hud"]["target"]["lift"], 100);
    }

    /// T14: the story menu lists every fight under its chapter, briefs the
    /// picked one with its foes counted, and keeps the best grade: a C then
    /// a B in Arena 1 keeps B; a D after it still keeps B. The save is one
    /// letter a fight, `-` where unwon, and reads back.
    #[test]
    fn the_story_menu_picks_briefs_and_keeps_the_best_grade() {
        let mut g = Game::new();
        // T43: a story run at the Light Keeper has reached every fight
        let mut r = g.new_run();
        r.next = 20;
        g.run = Some(r);
        g.act("start", "").unwrap();
        let s = g.ui()["story"].clone();
        let listed: usize = s["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["entries"].as_array().unwrap().len())
            .sum();
        // T33: World 1's fights; World 2's under its tab; T43: the drills
        // in the training menu, not here
        assert_eq!(listed, 12, "every fight of World 1 under a chapter");
        assert_eq!(
            s["map"]["nodes"].as_array().unwrap().len(),
            21,
            "the city shows both worlds"
        );
        assert_eq!(s["worlds"][0]["picked"], true);
        g.act("pick", "6").unwrap();
        let b = g.ui()["story"]["brief"].clone();
        assert_eq!(b["title"], "The quarry road");
        assert_eq!(b["foes"][0], serde_json::json!({"count": "2×", "name": "Brute"}));
        assert_eq!(b["buttons"][0]["value"], "6");
        // a letter a fight and a drill (T40: 21 + 32; T42: and 18 in act
        // three; T51: the staff's drill; T60: and act four's 9; T71: and
        // five drills)
        assert_eq!(g.save(), "-".repeat(93));
        g.arena = 0;
        for grade in ['C', 'B', 'D'] {
            g.keep_grade(grade);
        }
        assert_eq!(g.save(), format!("B{}", "-".repeat(92)));
        let mut h = Game::new();
        h.act("start", "").unwrap();
        h.act("load", "B-xA").unwrap();
        assert_eq!(
            h.save(),
            format!("B--A{}", "-".repeat(89)),
            "a letter that is not a grade reads as unwon"
        );
        assert_eq!(h.ui()["story"]["chapters"][0]["entries"][0]["mark"], "B");
    }

    /// T43: the fights' map opens as fights are reached, over the drawn
    /// city. New: Arena 1 alone. Arena 1 won (a grade kept): Arena 2 too.
    /// A story run come to Arena 5 (next 4): Arenas 1 to 5. The training
    /// menu has no city under it.
    #[test]
    fn the_map_opens_as_fights_are_reached() {
        let mut g = Game::new();
        g.act("start", "").unwrap();
        let nodes = |g: &Game| g.ui()["story"]["map"]["nodes"].as_array().unwrap().len();
        assert_eq!(nodes(&g), 1);
        assert_eq!(g.ui()["story"]["map"]["picture"], "art/map/city.png");
        g.arena = 0;
        g.keep_grade('B');
        assert_eq!(nodes(&g), 2);
        let mut r = g.new_run();
        r.next = 4;
        g.run = Some(r);
        assert_eq!(nodes(&g), 5);
        g.act("training", "").unwrap();
        assert_eq!(g.ui()["story"]["map"]["picture"], "");
    }

    /// T14: Skip to the fight starts the picked fight with no story.
    #[test]
    fn skip_to_the_fight_skips_the_story() {
        let mut g = Game::new();
        g.act("fight", "7").unwrap();
        assert_eq!(g.screen, Screen::Fight);
        assert_eq!(g.arena, 7);
    }

    /// CS-13, T36: the keeper's finisher skips: skip in the lamp room
    /// (Arena 21) ends it at once, the keeper dead in two halves, and the
    /// fight goes on rather than pausing.
    #[test]
    fn the_finisher_skips() {
        let mut g = Game::new();
        let lamp = (0..g.arenas.len())
            .find(|&i| g.arenas[i].spawn.iter().any(|e| e.kind == "keeper"))
            .unwrap();
        g.act("arena", &lamp.to_string()).unwrap();
        g.act("skip", "").unwrap();
        let id = g.world.enemies[0].id;
        g.world.make_spent(id);
        let p = g.world.enemies[0].pos;
        g.world.hero.pos = p.add(v3(fx::int(3) / 2, 0, 0));
        g.world.speed = ONE;
        g.step(Input::bits(B_GRAB));
        g.step(Input::bits(0));
        assert!(g.world.finish.is_some());
        g.step(Input::bits(B_SKIP));
        assert!(g.world.finish.is_none());
        assert_eq!(g.screen, Screen::Fight);
        let e = g.world.enemy(id).unwrap();
        assert_eq!(e.state, State::Dead);
        assert!(e.split > 0);
    }

    /// CS-13: every cutscene can be skipped by holding skip.
    #[test]
    fn every_cutscene_skips() {
        for i in 0..g_arenas() {
            let mut g = Game::new();
            g.act("arena", &i.to_string()).unwrap();
            let hold = g.pads.skip_hold;
            for _ in 0..hold {
                g.step(Input::bits(B_SKIP));
            }
            assert_eq!(g.screen, Screen::Fight, "arena {i}");
        }
    }

    /// A scripted player clears each arena (M7.3): it locks on and strikes
    /// whenever it can, answering each tutorial prompt with its button.
    /// Since Arena 6 (T8), when a dog leaps at it from within 4.5 m and it
    /// has the stamina, it whirls, as a player who reads the lunge would.
    /// Since T15 it turns its lock to a live caster first (R15.1).
    /// Since T32 it parries a guarded enemy's leap instead of whirling;
    /// since T33 each strike of a chain, and it never presses the button the
    /// target's stance reflects.
    /// T56: the Air Suplex drill, played by its prompts alone, flies the
    /// whole flight (the hero 6 m and more over the floor) and lands the
    /// smash before the drill is won (the second after the last step counts
    /// from the smash).
    #[test]
    fn the_air_suplex_drill_is_won_by_its_prompts() {
        let mut g = Game::new();
        let i = g.arenas.iter().position(|a| a.id == "drill_suplex").unwrap();
        g.act("arena", &i.to_string()).unwrap();
        g.act("skip", "").unwrap();
        let (mut flew, mut high, mut landed) = (false, 0, false);
        for t in 0..3000 {
            let b = match g.tutorial.asking() {
                Some(a) if t % 2 == 0 => crate::tutorial::bits_for(a),
                _ => 0,
            };
            g.step(Input::bits(b));
            flew |= g.world.suplex.is_some();
            high = high.max(g.world.hero.pos.y);
            landed |= flew && g.world.suplex.is_none();
            if g.screen == Screen::Won {
                break;
            }
        }
        assert!(flew && landed, "the flight played to the smash");
        assert!(high > fx::int(6), "the hero flew {high} (Q16) high");
        assert_eq!(g.screen, Screen::Won);
    }

    /// Plays drill `id` by its prompts alone (each asked-for press on every
    /// other tick); returns the game when won or after 4000 ticks, and the
    /// events of the whole drill.
    fn drill_by_prompts(id: &str) -> (Game, Vec<Event>) {
        let mut g = Game::new();
        let i = g.arenas.iter().position(|a| a.id == id).unwrap();
        g.act("arena", &i.to_string()).unwrap();
        g.act("skip", "").unwrap();
        let mut ev = Vec::new();
        for t in 0..4000 {
            let b = match g.tutorial.asking() {
                Some(a) if t % 2 == 0 => crate::tutorial::bits_for(a),
                _ => 0,
            };
            g.step(Input::bits(b));
            ev.extend(g.take_events());
            if g.screen == Screen::Won {
                break;
            }
        }
        (g, ev)
    }

    fn told<'a>(ev: &'a [Event], kind: &str) -> Vec<&'a str> {
        ev.iter()
            .filter(|e| e.kind == kind)
            .map(|e| e.name.as_str())
            .collect()
    }

    /// T71: each drill for T68 to T70 is won by its prompts, and doing it
    /// does the move it teaches: the Comet and the Geyser name their
    /// strings, the Waterspout hurls the dummy and both spring up, a beast
    /// is air-suplexed, and the second light throw is refused before the
    /// slam throw lands.
    #[test]
    fn the_new_drills_are_won_by_their_prompts() {
        let (g, ev) = drill_by_prompts("drill_comet");
        assert_eq!(g.screen, Screen::Won, "comet");
        assert_eq!(told(&ev, "combo"), ["comet"]);
        let (g, ev) = drill_by_prompts("drill_geyser");
        assert_eq!(g.screen, Screen::Won, "geyser");
        assert_eq!(told(&ev, "combo"), ["geyser"]);
        let (g, ev) = drill_by_prompts("drill_waterspout");
        assert_eq!(g.screen, Screen::Won, "waterspout");
        assert!(told(&ev, "combo").contains(&"waterspout"));
        assert_eq!(told(&ev, "sling"), ["waterspout"]);
        assert_eq!(told(&ev, "spout").len(), 2, "both dummies spring up");
        let (g, ev) = drill_by_prompts("drill_beast_suplex");
        assert_eq!(g.screen, Screen::Won, "beast suplex");
        assert_eq!(told(&ev, "throw"), ["toss_up", "air_suplex"]);
        assert!(told(&ev, "smash").contains(&"air_suplex"));
        let (g, ev) = drill_by_prompts("drill_lockout");
        assert_eq!(g.screen, Screen::Won, "lockout");
        assert_eq!(told(&ev, "throw"), ["throw", "slam_throw"]);
        assert_eq!(told(&ev, "refused"), ["throw"]);
    }

    /// T68: holding a body, the HUD names the throws locked out on it by
    /// their buttons (the keyboard's: the throw is Left click, the slam
    /// Right click), and shows nothing when none is.
    #[test]
    fn the_hud_names_the_throws_locked_out_on_the_body_held() {
        let mut g = Game::new();
        let i = g.arenas.iter().position(|a| a.id == "drill_grab_toss").unwrap();
        g.act("fight", &i.to_string()).unwrap();
        g.tutorial = Tutorial::none();
        let id = g.world.enemies[0].id;
        let at = g.world.hero.pos.add(v3(0, 0, -fx::int(3) / 2));
        {
            let e = &mut g.world.enemies[0];
            e.pos = at;
            e.state = State::Stunned;
            e.stun = 90;
        }
        g.world.hero.yaw = 0;
        g.step(Input::bits(B_GRAB));
        g.step(Input::bits(0));
        assert_eq!(g.world.hero.held, Some(id));
        assert!(g.ui()["hud"].get("locked").is_none());
        let e = &mut g.world.enemies[0];
        e.locked.insert("throw".into(), 50);
        e.locked.insert("slam_throw".into(), 50);
        assert_eq!(
            g.ui()["hud"]["locked"],
            "Thrown that way too recently: Left click, Right click"
        );
    }

    #[test]
    fn bot_clears_each_arena() {
        bot_clears_with("");
    }

    /// T51 (CS-Q43 A): a weapon once earned is held in every fight after,
    /// so the scripted player wins every arena with Tamsin's staff too
    /// (the drills keep their own weapon)
    #[test]
    fn bot_clears_each_arena_with_the_staff() {
        bot_clears_with("staff");
    }

    fn bot_clears_with(weapon: &str) {
        for i in 0..g_arenas() {
            let g = bot_play(weapon, i);
            assert_eq!(
                g.screen,
                Screen::Won,
                "{weapon} arena {i}: step {:?} passed {:?} retries {} air {:?}: {}",
                g.tutorial.current,
                g.tutorial.passed,
                g.tutorial.retries,
                g.world.hero.air_presses,
                g.world.describe()
            );
        }
    }

    /// T60: how the scripted player does in each act-four arena: health
    /// left, waves reached and what hurt it. Run with `--ignored` while
    /// tuning; it fails on purpose to show its report (the core prints
    /// nothing).
    #[test]
    #[ignore]
    fn bot_report() {
        let mut report = String::new();
        for weapon in ["", "staff"] {
            for i in 79..g_arenas() {
                let g = bot_play(weapon, i);
                report += &format!(
                    "\n{weapon:5} {} {:?} t{} hp{} wave {}/{} {:?}",
                    g.arenas[i].id,
                    g.screen,
                    g.world.tick,
                    g.world.hero.health,
                    g.world.wave,
                    g.world.waves_total,
                    g.hurt_by
                );
            }
        }
        panic!("{report}");
    }

    /// The scripted player in arena `i`, with `weapon`, until the fight ends
    /// or 9000 ticks pass.
    fn bot_play(weapon: &str, i: usize) -> Game {
        {
            let mut g = Game::new();
            if !weapon.is_empty() {
                let ending = g.world.rules.weapons[weapon].ending.clone();
                g.reached(&ending);
                g.act("weapon", weapon).unwrap();
            }
            g.act("arena", &i.to_string()).unwrap();
            g.act("skip", "").unwrap();
            let strip: Vec<u32> = g.arenas[i]
                .strip
                .iter()
                .map(|p| crate::tutorial::bits_for(p))
                .collect();
            let mut k = 0usize;
            for t in 0..9000 {
                if g.screen != Screen::Fight {
                    break;
                }
                let ask = g.tutorial.asking().map(crate::tutorial::bits_for);
                let ready = match &g.world.hero.act {
                    None => true,
                    Some(a) => {
                        let c = &g.world.clips[&a.name];
                        c.events.cancel.is_some_and(|x| g.world.hero.anim.tick >= x)
                            || c.done(g.world.hero.anim.tick)
                    }
                };
                let near = g.world.hero.lock.and_then(|id| g.world.enemy(id)).map(|e| {
                    e.pos.sub(g.world.hero.pos).len_xz()
                        < fx::mul(fx::int(3), e.scale(&g.world.rules)) + fx::int(1)
                });
                let hp = g.world.hero.pos;
                let leaping = g.world.enemies.iter().any(|e| {
                    e.state == crate::world::State::Idle
                        && e.doing("lunge")
                        && (16..34).contains(&e.anim.tick)
                        && e.pos.sub(hp).len_xz() < fx::int(9) / 2
                        && !e.spec(&g.world.rules).chain
                });
                let can_whirl = g.world.hero.stamina >= g.world.rules.moves["whirl"].stamina;
                // T32: a guarded enemy's leap it parries, from the leap's
                // sixteenth tick until the blow (the parry is open 16 ticks)
                let parry_now = g.world.enemies.iter().any(|e| {
                    let c = &g.world.clips[&e.anim.clip];
                    e.state == crate::world::State::Idle
                        && e.doing("lunge")
                        && e.spec(&g.world.rules).guard > 0
                        // T33: the next strike not yet thrown, for a chain
                        && c.events.hit.into_iter().chain(c.events.more.iter().copied())
                            .nth(e.struck as usize)
                            .is_some_and(|[h, _]| e.anim.tick >= 16 && e.anim.tick + 15 >= h && e.anim.tick < h)
                        && e.pos.sub(hp).len_xz() < fx::mul(fx::int(5), e.scale(&g.world.rules))
                });

                // T15: as the briefings say, it takes a caster first: while
                // one lives and the lock is elsewhere, it presses Tab
                // T60: and a hush before the rest, in act four
                let first = |e: &crate::world::Enemy| {
                    e.kind == "caster" || (g.world.waves_total > 1 && e.spec(&g.world.rules).hush.is_some())
                };
                let on_caster = g
                    .world
                    .hero
                    .lock
                    .and_then(|id| g.world.enemy(id))
                    .is_some_and(first);
                let caster_up = g
                    .world
                    .enemies
                    .iter()
                    .any(|e| first(e) && e.state != crate::world::State::Dead);
                // T60: a drifter hanging overhead it walks under, jumps to
                // and strikes in the air, which drops it
                let overhead = g.world.hero.lock.and_then(|id| g.world.enemy(id)).and_then(|e| {
                    (e.spec(&g.world.rules).flies.is_some()
                        && e.state == crate::world::State::Idle
                        && e.pos.y - hp.y > fx::int(2))
                    .then(|| e.pos.sub(hp).len_xz())
                });
                // T60: a guard only air hits break it strikes from a jump
                let air_only = g
                    .world
                    .hero
                    .lock
                    .and_then(|id| g.world.enemy(id))
                    .is_some_and(|e| {
                        e.spec(&g.world.rules).air_guard
                            && e.state == crate::world::State::Idle
                            && !e.doing("lunge")
                    });
                let mut bits = 0;
                // T36: a beaten keeper it walks up to and grabs, to finish it
                // T41: a kneeling enemy with no finisher it strikes, below
                let spent = g.world.enemies.iter().any(|e| e.spent && !e.mercy);
                if spent && ask.is_none() {
                    bits = if g.world.finish_ready().is_none() {
                        B_FWD
                    } else if t % 2 == 0 {
                        B_GRAB
                    } else {
                        0
                    };
                } else if caster_up && !on_caster && ready && ask.is_none() && strip.is_empty() && t % 8 == 0
                {
                    bits = B_CYCLE;
                } else if parry_now && ready && g.world.hero.grounded && ask.is_none() && strip.is_empty() {
                    bits = B_PARRY;
                } else if leaping && ready && can_whirl && ask.is_none() && strip.is_empty() {
                    bits = B_MOD | B_LIGHT;
                } else if leaping && ready && ask.is_none() && strip.is_empty() && t % 2 == 0 {
                    // T25: too tired to whirl, it meets the lunge with a heavy,
                    // whose super armor takes the bite without stopping
                    bits = B_HEAVY;
                } else if let Some(b) = ask {
                    if t % 2 == 0 {
                        bits = b;
                    }
                } else if !strip.is_empty() {
                    if near == Some(true) && ready && t % 2 == 0 && g.world.hero.combo.recovery == 0 {
                        k = g.tutorial.strip_at(&g.world);
                        bits = strip[k % strip.len()];
                    }
                } else if let Some(d) = overhead {
                    bits = if d > fx::int(3) / 2 && g.world.hero.grounded {
                        B_FWD
                    } else if g.world.hero.grounded && ready && t % 2 == 0 {
                        B_JUMP
                    } else if !g.world.hero.grounded && ready && t % 2 == 0 {
                        B_LIGHT
                    } else {
                        0
                    };
                } else if air_only && near == Some(true) {
                    bits = if g.world.hero.grounded && ready && t % 2 == 0 {
                        B_JUMP
                    } else if !g.world.hero.grounded && ready && t % 2 == 0 {
                        B_LIGHT
                    } else {
                        0
                    };
                } else if near == Some(true) && ready && t % 2 == 0 {
                    // T15: against a guard it plays Pick and Axe (light,
                    // light, heavy, heavy into the Cleave)
                    let guarded = g
                        .world
                        .hero
                        .lock
                        .and_then(|id| g.world.enemy(id))
                        .is_some_and(|e| e.spec(&g.world.rules).guard > 0);
                    let n = g.world.hero.combo.presses.len();
                    // T33: never the button the target's stance reflects
                    let reflects = g
                        .world
                        .hero
                        .lock
                        .and_then(|id| g.world.enemy(id))
                        .and_then(|e| {
                            e.spec(&g.world.rules)
                                .stances
                                .get(e.stance)
                                .map(|st| st.reflects.clone())
                        })
                        .unwrap_or_default();
                    // T42: against a chain of strikes it keeps out of the
                    // Undertow string: the Riptide's wide sweep and the
                    // Undertow's full turn leave it open to the chain
                    let chain = g
                        .world
                        .hero
                        .lock
                        .and_then(|id| g.world.enemy(id))
                        .is_some_and(|e| e.spec(&g.world.rules).chain);
                    let p = &g.world.hero.combo.presses;
                    let (riptide, undertow) = (*p == ["heavy", "light"], *p == ["heavy", "light", "light"]);
                    bits = if chain && riptide {
                        // heavy instead, or, with heavy turned back, wait
                        // for the string to lapse
                        if reflects == "heavy" {
                            0
                        } else {
                            B_HEAVY
                        }
                    } else if chain && undertow {
                        if reflects == "light" {
                            0
                        } else {
                            B_LIGHT
                        }
                    } else if reflects == "light" {
                        B_HEAVY
                    } else if reflects == "heavy" {
                        B_LIGHT
                    } else if guarded {
                        if n % 4 >= 2 {
                            B_HEAVY
                        } else {
                            B_LIGHT
                        }
                    } else if n % 3 == 2 {
                        B_HEAVY
                    } else {
                        B_LIGHT
                    };
                } else if near != Some(true) {
                    // T25: from afar it closes with the Dash Strike (8 m, with
                    // super armor) when it can, else it walks in
                    let far = g
                        .world
                        .hero
                        .lock
                        .and_then(|id| g.world.enemy(id))
                        .is_some_and(|e| e.pos.sub(hp).len_xz() > fx::int(5));
                    let can_dash = g.world.hero.stamina
                        >= g.world.rules.moves["dash"].stamina + g.world.rules.moves["whirl"].stamina;
                    bits = if far && can_dash && ready && t % 2 == 0 && strip.is_empty() && ask.is_none() {
                        B_MOD | B_HEAVY
                    } else {
                        B_FWD
                    };
                }
                // T28: in a drill it presses only what the prompt asks for,
                // and (T30) only once the game has stopped for it, as a
                // player reading the prompt does
                if g.arenas[i].drill {
                    let stopped = matches!(g.tutorial.phase, crate::tutorial::Phase::Paused { .. });
                    bits = match ask {
                        Some(b) if stopped && t % 2 == 0 => b,
                        _ => 0,
                    };
                }
                let h0 = g.world.hero.health;
                g.step(Input::bits(bits));
                if g.world.hero.health < h0 {
                    let hp = g.world.hero.pos;
                    let by = g
                        .world
                        .enemies
                        .iter()
                        .filter(|e| e.state != crate::world::State::Dead)
                        .min_by_key(|e| e.pos.sub(hp).len())
                        .map(|e| e.kind.clone())
                        .unwrap_or_default();
                    let by = if g.world.bolts.is_empty() {
                        by
                    } else {
                        format!("{by}/bolt")
                    };
                    *g.hurt_by.entry(by).or_default() += h0 - g.world.hero.health;
                }
            }
            let _ = k;
            g
        }
    }
}
