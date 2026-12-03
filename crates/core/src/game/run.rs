//! T41: the story run around the fights (the story kit, steps 4 and 6 to
//! 8). The story watches each story fight through the world's events and
//! changes no combat number; its screens come only between fights: the talk
//! screen after the won or lost card, the interlude after Arena 21 (act
//! two's ending) and act four's ending after Arena 30 (T64), and the story
//! menu. The rules of which scene plays and what an answer changes are
//! `crate::story`, ported from story-lab.

use super::*;
use crate::save::{self, Seen, StorySave};
use crate::story::{check, cond::Env, play};

pub const TALK_JSON: &str = include_str!("../../../../data/talk.json");
pub const ACT3_JSON: &str = include_str!("../../../../data/act3.json");
pub const CUTSCENES_JSON: &str = include_str!("../../../../data/cutscenes.json");

/// T47: one drawn shot of a cutscene and its camera move, [x %, y %,
/// scale %] from the start of the shot to its end.
#[derive(Debug, Clone, Deserialize)]
pub struct Shot {
    pub picture: String,
    pub from: [i32; 3],
    pub to: [i32; 3],
}

#[derive(Debug, Clone, Deserialize)]
pub struct CutsceneSpec {
    pub ticks: u32,
    pub paths: BTreeMap<String, Vec<Shot>>,
}

/// T42: the ending's epilogue in `ending_now`, after act three's last fight.
pub const EPILOGUE: usize = usize::MAX;

/// T64: the interlude after Arena 21 in `ending_now` (act two's ending, the
/// run's `interlude`), then act three's opening for its route.
pub const INTERLUDE: usize = usize::MAX - 1;

#[derive(Debug, Clone, Deserialize)]
pub struct Said {
    pub speaker: String,
    pub text: String,
}

/// T42: act three's route after one ending: its title, its fights (arena
/// ids, in order) and the epilogue after the last, keys into data/text.json.
#[derive(Debug, Clone, Deserialize)]
pub struct Route {
    pub title: String,
    pub arenas: Vec<String>,
    pub epilogue: Vec<Said>,
    /// T44: how act three begins, played after the ending's own lines
    #[serde(default)]
    pub opening: Vec<Said>,
}

/// T55: the corner window of the story's numbers changing. It loops: the
/// old numbers held for POP_HOLD ticks, moving for POP_MOVE, the new held
/// for the rest of POP_LOOP; it goes after POP_LIFE ticks (four loops), or
/// when the next change replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatPop {
    pub title: &'static str,
    pub from: Vec<i32>,
    pub to: Vec<i32>,
    pub t: u32,
}

pub const POP_HOLD: u32 = 30;
pub const POP_MOVE: u32 = 60;
pub const POP_LOOP: u32 = 150;
pub const POP_LIFE: u32 = 600;

#[derive(Debug, Clone, Deserialize)]
pub struct Act3Spec {
    pub routes: BTreeMap<String, Route>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Speaker {
    pub rgb: [i32; 3],
    pub portrait: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TalkSpec {
    pub speakers: BTreeMap<String, Speaker>,
    pub playable_to: usize,
}

/// One fight's conduct, counted from the world's events after they land
/// (kit step 4). It writes nothing to the world.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FightLog {
    pub brutal: i32,
    pub merciful: i32,
    pub hits_taken: i32,
}

impl FightLog {
    pub fn count(&mut self, e: &Event) {
        match e.kind {
            "brutal" => self.brutal += 1,
            "spared" => self.merciful += 1,
            "bitten" => self.hits_taken += 1,
            _ => {}
        }
    }
}

/// The scene being read: which, the line, the fight it follows, the answers
/// on offer, and whether they show yet.
#[derive(Debug, Clone)]
pub struct Talk {
    pub scene: usize,
    pub line: usize,
    pub fight: Vec<i32>,
    pub offered: Vec<usize>,
    pub choosing: bool,
    pub focus: usize,
}

/// The grade as the story reads it: S 4, A 3, B 2, C 1, D or none 0.
pub fn grade_number(g: Option<&str>) -> i32 {
    match g.and_then(|g| g.chars().next()) {
        Some('S') => 4,
        Some('A') => 3,
        Some('B') => 2,
        Some('C') => 1,
        _ => 0,
    }
}

impl Game {
    pub(super) fn cutscene_spec() -> CutsceneSpec {
        serde_json::from_str(CUTSCENES_JSON).expect("data/cutscenes.json is checked by its test")
    }

    /// T47: the shot showing under ending `e` at `line` (the ending's own
    /// lines over the first, act three's opening and epilogue over the
    /// second), and where its camera is now.
    pub fn shot_now(&self, e: usize, line: usize) -> Option<(usize, &Shot, [i32; 3])> {
        // T64: act two's shots are its interlude's now; act four's endings
        // have none (cutscenes.json keys the six routes only)
        let id = if e == EPILOGUE || e == INTERLUDE {
            self.run.as_ref()?.interlude.clone()?
        } else {
            self.tale.story.endings.get(e)?.id.clone()
        };
        let shots = self.cutscenes.paths.get(&id)?;
        let k = if e == EPILOGUE || (e == INTERLUDE && line >= self.interlude_now()?.lines.len()) {
            1
        } else {
            0
        };
        let shot = shots.get(k)?;
        let p = (self.cut_t.min(self.cutscenes.ticks) * 100 / self.cutscenes.ticks.max(1)) as i32;
        let at = |i: usize| shot.from[i] + (shot.to[i] - shot.from[i]) * p / 100;
        Some((k, shot, [at(0), at(1), at(2)]))
    }

    pub(super) fn act3_spec() -> Act3Spec {
        serde_json::from_str(ACT3_JSON).expect("data/act3.json is checked by its test")
    }

    /// T64: the interlude the run played after Arena 21, if it has.
    pub fn interlude_now(&self) -> Option<&crate::story::Interlude> {
        let id = self.run.as_ref()?.interlude.as_ref()?;
        self.tale.story.interludes.iter().find(|x| &x.id == id)
    }

    /// T64: whether act three's route is done (or there is none yet).
    pub fn act3_done(&self) -> bool {
        let k = self.run.as_ref().map_or(0, |r| r.act3_next as usize);
        self.route().is_none_or(|rt| k >= rt.arenas.len())
    }

    /// T64: where the story heads from these variables, by id: before Arena
    /// 21's interlude has played, the interlude (act two's ending) they
    /// would give; after it, act four's ending.
    pub fn heading_id(&self, vars: &[i32]) -> Option<String> {
        let played = self.run.as_ref().is_some_and(|r| r.interlude.is_some());
        let after = self
            .tale
            .story
            .missions
            .iter()
            .position(|m| self.tale.story.interludes.iter().any(|x| x.after == m.id));
        match after {
            Some(m) if !played => {
                check::choose_interlude(&self.tale, m, vars).map(|i| self.tale.story.interludes[i].id.clone())
            }
            _ => check::choose_ending(&self.tale, vars).map(|e| self.tale.story.endings[e].id.clone()),
        }
    }

    /// T44: the story's state for the story menu: which side the hero is
    /// on, the convoy and the Holdouts, mercy and cruelty, who of the cast
    /// is still with the hero (each one's canon condition), and the ending
    /// the variables would give if the story ended now.
    pub fn state_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let vars = self.run_vars();
        let at = |name: &str| {
            self.tale
                .story
                .variables
                .iter()
                .position(|v| v.name == name)
                .map_or((0, 0), |i| (vars[i], self.tale.story.variables[i].max))
        };
        let next = self.mission_now().unwrap_or(0);
        let meter = |key: &str, var: &str| {
            let (v, max) = at(var);
            json!({"label": self.t(&format!("state.{key}")), "value": v, "max": max,
                "pct": v * 100 / max.max(1)})
        };
        let none = [0; 5];
        let ctx = Env {
            vars: &vars,
            fight: &none,
        };
        let cast: Vec<_> = ["dell", "halvard", "tamsin", "pim"]
            .iter()
            .filter_map(|id| {
                let k = self.tale.canon.entities.iter().position(|e| &e.id == id)?;
                let e = &self.tale.canon.entities[k];
                let from = self.tale.story.missions.iter().position(|m| m.arena == e.from).unwrap_or(0);
                let status = if next <= from {
                    "unmet"
                } else if self.tale.alive_if[k].eval(&ctx)
                    // a variable named for the person (pim) must hold too
                    && self.tale.story.variables.iter().position(|v| &v.name == id).is_none_or(|i| vars[i] >= 1)
                {
                    "with"
                } else {
                    "gone"
                };
                Some(json!({"id": id, "name": e.name, "status": status,
                    "word": self.t(&format!("state.cast.{status}")),
                    "portrait": self.talk.speakers.get(*id).map(|s| s.portrait.clone()).unwrap_or_default(),
                    "rgb": self.talk.speakers.get(*id).map_or([0, 0, 0], |s| s.rgb)}))
            })
            .collect();
        let heading = self
            .heading_id(&vars)
            .map(|id| self.t(&format!("ending.{id}")))
            .unwrap_or_default();
        let (lean, lean_max) = at("lean");
        let went = at("went").0;
        let ended = self.run.as_ref().is_some_and(|r| r.ending.is_some());
        json!({
            "label": self.t("state.heading"),
            "shown": next > 0 || ended,
            "side": {"left": self.t("state.side.halvard"), "right": self.t("state.side.tamsin"),
                "pct": lean * 100 / lean_max.max(1), "label": self.t("state.side")},
            "meters": [meter("convoy", "evacuees"), meter("holdouts", "remnant"), meter("mercy", "mercy"), meter("cruelty", "brutality")],
            "cast_label": self.t("state.cast"),
            "cast": cast,
            "went": if next > 12 { self.t(&format!("stand.went.{went}")) } else { String::new() },
            "heading_label": self.t(if ended { "state.ended" } else { "state.heading_for" }),
            "heading_for": heading,
        })
    }

    /// T42: the route act two's ending opens; T64: the interlude played
    /// after Arena 21, whose id is the route's key.
    pub fn route(&self) -> Option<&Route> {
        let e = self.run.as_ref()?.interlude.as_ref()?;
        self.act3.routes.get(e)
    }

    /// T42: an act-three fight won: on to the route's next fight, or after
    /// the last, the epilogue.
    pub fn act3_on(&mut self) -> Result<(), String> {
        if !self.in_act3 || self.screen != Screen::Won {
            return Err("no act-three fight is won".into());
        }
        let n = self.route().map_or(0, |r| r.arenas.len());
        if let Some(r) = self.run.as_mut() {
            r.act3_next += 1;
        }
        self.saved();
        let k = self.run.as_ref().map_or(0, |r| r.act3_next as usize);
        if k < n {
            // T74: the route's edge to its next fight
            let from = self.arenas[self.arena].id.clone();
            if self.bridge_on_route(&from) {
                return Ok(());
            }
            self.story_play()
        } else {
            self.in_story = false;
            self.in_act3 = false;
            self.ending_now = Some((EPILOGUE, 0));
            self.skip_t = 0;
            self.cut_t = 0;
            self.screen = Screen::Ending;
            Ok(())
        }
    }

    /// The lines of the ending playing, of the interlude after Arena 21 and
    /// act three's opening, or of act three's epilogue.
    fn ending_lines(&self, e: usize) -> (String, Vec<(String, String)>) {
        if e == INTERLUDE {
            let Some(x) = self.interlude_now() else {
                return (String::new(), Vec::new());
            };
            let mut lines: Vec<(String, String)> = x
                .lines
                .iter()
                .map(|l| (l.speaker.clone(), l.text.clone()))
                .collect();
            // T44: then how act three begins on this interlude's route
            if let Some(r) = self.route() {
                lines.extend(r.opening.iter().map(|l| (l.speaker.clone(), self.t(&l.text))));
            }
            return (self.t(&format!("ending.{}", x.id)), lines);
        }
        if e == EPILOGUE {
            let Some(r) = self.route() else {
                return (String::new(), Vec::new());
            };
            let lines = r
                .epilogue
                .iter()
                .map(|l| (l.speaker.clone(), self.t(&l.text)))
                .collect();
            return (self.t(&r.title), lines);
        }
        let end = &self.tale.story.endings[e];
        let lines: Vec<(String, String)> = end
            .lines
            .iter()
            .map(|l| (l.speaker.clone(), l.text.clone()))
            .collect();
        (self.t(&format!("ending.{}", end.id)), lines)
    }

    pub(super) fn talk_spec() -> TalkSpec {
        serde_json::from_str(TALK_JSON).expect("data/talk.json is checked by its test")
    }

    /// A new story run, at Arena 1 with every variable at its start.
    pub fn new_run(&self) -> StorySave {
        StorySave {
            next: 0,
            vars: self
                .tale
                .story
                .variables
                .iter()
                .map(|v| (v.name.clone(), v.start.clamp(v.min, v.max)))
                .collect(),
            seen: Vec::new(),
            ending: None,
            interlude: None,
            pending: None,
            act3_next: 0,
            cutscene: None,
        }
    }

    /// The run's variables in the story's order.
    pub fn run_vars(&self) -> Vec<i32> {
        let start = play::start(&self.tale);
        self.tale
            .story
            .variables
            .iter()
            .zip(start)
            .map(|(v, s)| {
                self.run
                    .as_ref()
                    .and_then(|r| r.vars.get(&v.name).copied())
                    .unwrap_or(s)
            })
            .collect()
    }

    pub(super) fn mission_arena(&self, m: usize) -> usize {
        let id = &self.tale.story.missions[m].arena;
        self.arenas.iter().position(|a| &a.id == id).unwrap_or(0)
    }

    /// The mission the run is on, while a story fight or its scene plays.
    pub fn mission_now(&self) -> Option<usize> {
        self.run.as_ref().map(|r| r.next as usize)
    }

    pub(super) fn saved(&mut self) {
        self.save_serial += 1;
    }

    /// The whole save, as the page keeps it.
    pub fn save_text(&self) -> String {
        save::store(&save::Save {
            version: save::VERSION,
            grades: self.save(),
            story: self.run.clone(),
            endings: self.endings.clone(),
            skin: self.skin.clone(),
            weapon: self.weapon.clone(),
            pad: self.paired.clone(),
        })
    }

    /// T55: the corner window: the story's numbers before and after a
    /// fight's scene or an answer, shown moving from one to the other.
    fn pop(&mut self, title: &'static str, from: Vec<i32>, to: Vec<i32>) {
        if from != to {
            self.stat_pop = Some(StatPop {
                title,
                from,
                to,
                t: 0,
            });
        }
    }

    pub(super) fn stat_pop_tick(&mut self) {
        if let Some(p) = self.stat_pop.as_mut() {
            p.t += 1;
            if p.t >= POP_LIFE {
                self.stat_pop = None;
            }
        }
    }

    /// T55: the window for the page: each number the change moved (whose
    /// side, the convoy, the Holdouts, mercy, cruelty), where it is now in
    /// the loop (held at the old value, moving, held at the new), and the
    /// ending the new numbers head for.
    pub fn stat_pop_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let Some(p) = &self.stat_pop else {
            return json!(null);
        };
        let phase = p.t % POP_LOOP;
        let frac = if phase < POP_HOLD {
            0
        } else if phase >= POP_HOLD + POP_MOVE {
            100
        } else {
            ((phase - POP_HOLD) * 100 / POP_MOVE) as i32
        };
        let vars = &self.tale.story.variables;
        let rows: Vec<_> = [("lean", "state.side"), ("evacuees", "state.convoy"), ("remnant", "state.holdouts"),
            ("mercy", "state.mercy"), ("brutality", "state.cruelty")]
            .iter()
            .filter_map(|(name, label)| {
                let i = vars.iter().position(|v| &v.name == name)?;
                let (a, b) = (*p.from.get(i)?, *p.to.get(i)?);
                if a == b {
                    return None;
                }
                let max = vars[i].max.max(1);
                let d = b - a;
                let delta = if *name == "lean" {
                    let who = if d > 0 { "state.side.tamsin" } else { "state.side.halvard" };
                    format!("{} {}", self.t("pop.toward"), self.t(who))
                } else {
                    format!("{}{d}", if d > 0 { "+" } else { "" })
                };
                Some(json!({"label": self.t(label), "from": a, "to": b, "max": max,
                    "now": a + d * frac / 100, "pct": (a * 100 + d * frac) / max, "delta": delta, "up": d > 0}))
            })
            .collect();
        let heading = self
            .heading_id(&p.to)
            .map(|id| {
                format!(
                    "{}: {}",
                    self.t("state.heading_for"),
                    self.t(&format!("ending.{id}"))
                )
            })
            .unwrap_or_default();
        json!({"title": self.t(p.title), "rows": rows, "heading": heading, "moving": frac > 0 && frac < 100,
            "fade": p.t + POP_LOOP >= POP_LIFE})
    }

    /// T53: what the pad moves through on the story menu (its buttons,
    /// then the hero picker's open choices) or in the fights menu's hero
    /// picker: each (action, value), in the order the page shows them.
    pub fn pad_items(&self) -> Vec<(String, String)> {
        let v = |j: &serde_json::Value| {
            self.pad_order(j)
                .into_iter()
                .map(|(_, a, b)| (a, b))
                .collect::<Vec<_>>()
        };
        match self.screen {
            Screen::Journal => v(&self.journal_ui()),
            Screen::Menu => v(&serde_json::json!({"look": self.look_ui()})),
            _ => Vec::new(),
        }
    }

    /// The pad's stops in a menu's JSON: (path, action, value). The
    /// buttons first (the story menu's), then the open looks, the open
    /// weapons, and the playtest button.
    fn pad_order(&self, j: &serde_json::Value) -> Vec<(Vec<String>, String, String)> {
        let mut out = Vec::new();
        let mut take = |path: Vec<String>, b: &serde_json::Value| {
            out.push((
                path,
                b["act"].as_str().unwrap_or("").to_string(),
                b["value"].as_str().unwrap_or("").to_string(),
            ));
        };
        if let Some(bs) = j["buttons"].as_array() {
            for (i, b) in bs.iter().enumerate() {
                take(vec!["buttons".into(), i.to_string()], b);
            }
        }
        // the story menu's scenes seen, to read again
        if let Some(bs) = j["seen"].as_array() {
            for (i, b) in bs.iter().enumerate() {
                take(
                    vec!["seen".into(), i.to_string()],
                    &serde_json::json!({"act": "read", "value": b["value"]}),
                );
            }
        }
        for key in ["skins", "weapons"] {
            if let Some(bs) = j["look"][key].as_array() {
                for (i, b) in bs.iter().enumerate() {
                    if !b["locked"].as_bool().unwrap_or(false) {
                        take(vec!["look".into(), key.into(), i.to_string()], b);
                    }
                }
            }
        }
        if j["look"]["playtest"].is_object() {
            take(vec!["look".into(), "playtest".into()], &j["look"]["playtest"]);
        }
        out
    }

    /// T53: mark the pad's focused stop in a menu's JSON (`focus`, and the
    /// pad button that presses it), on a pad only. `own`: the menu's own
    /// buttons are stops too (the story menu), else only the picker's.
    pub(super) fn mark_focus(&self, j: &mut serde_json::Value, own: bool) {
        if self.device == "keyboard" {
            return;
        }
        let probe = if own {
            j.clone()
        } else {
            serde_json::json!({"look": j["look"].clone()})
        };
        let order = self.pad_order(&probe);
        if order.is_empty() {
            return;
        }
        // a focus left from another screen counts as the first stop
        let f = if self.focus_on == self.screen.name() {
            self.focus.min(order.len() - 1)
        } else {
            0
        };
        let path = &order[f].0;
        let mut at = &mut *j;
        for k in path {
            at = match k.parse::<usize>() {
                Ok(i) => &mut at[i],
                Err(_) => &mut at[k.as_str()],
            };
        }
        at["focus"] = serde_json::json!(true);
        at["pad"] = serde_json::json!(self.button("jump"));
    }

    /// T51: an ending reached is kept for good, whatever run comes next.
    pub fn reached(&mut self, ending: &str) {
        if !self.endings.iter().any(|e| e == ending) {
            self.endings.push(ending.to_string());
        }
    }

    /// T51: is this skin the player's to wear? The hero's own look always
    /// is; any other once its ending has been reached. T78: a skin held by
    /// a link is open from the start on that link's game, and on no other.
    pub fn skin_open(&self, id: &str) -> bool {
        id.is_empty()
            || self.world.rules.skins.iter().any(|k| {
                k.id == id
                    && if k.link.is_empty() {
                        self.endings.contains(&k.ending)
                    } else {
                        k.link == self.link
                    }
            })
    }

    /// T51: is this weapon the player's? The tool always is; any other once
    /// its ending has been reached (CS-Q43 A).
    pub fn weapon_open(&self, id: &str) -> bool {
        id.is_empty()
            || self
                .world
                .rules
                .weapons
                .get(id)
                .is_some_and(|w| self.endings.contains(&w.ending))
    }

    /// The skin and weapon to wear: the chosen ones, if still earned.
    pub fn worn_skin(&self) -> &str {
        if self.skin_open(&self.skin) {
            &self.skin
        } else {
            ""
        }
    }

    pub fn worn_weapon(&self) -> &str {
        if self.weapon_open(&self.weapon) {
            &self.weapon
        } else {
            ""
        }
    }

    /// Dress the world's hero in the chosen skin and weapon.
    pub fn dress(&mut self) {
        let (skin, weapon) = (self.worn_skin().to_string(), self.worn_weapon().to_string());
        self.world.dress(&skin, &weapon);
    }

    /// T51: the menu's hero picker: each skin and weapon, the locked ones
    /// with the ending that earns them.
    pub fn look_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let ending = |e: &str| self.t(&format!("ending.{e}"));
        let mut skins = vec![
            json!({"label": self.t("look.skin.hero"), "act": "skin", "value": "",
            "picked": self.worn_skin().is_empty(), "locked": false, "hint": ""}),
        ];
        // T78: a link's skin is hidden from every other game
        for k in self
            .world
            .rules
            .skins
            .iter()
            .filter(|k| k.link.is_empty() || k.link == self.link)
        {
            let open = self.skin_open(&k.id);
            skins.push(json!({"label": self.t(&format!("look.skin.{}", k.id)), "act": "skin", "value": k.id,
                "picked": self.worn_skin() == k.id, "locked": !open,
                "hint": if open { String::new() } else { format!("{}: {}", self.t("look.earned_at"), ending(&k.ending)) }}));
        }
        let mut weapons = vec![
            json!({"label": self.t("look.weapon.tool"), "act": "weapon", "value": "",
            "picked": self.worn_weapon().is_empty(), "locked": false, "hint": ""}),
        ];
        for (id, w) in &self.world.rules.weapons {
            let open = self.weapon_open(id);
            weapons.push(json!({"label": self.t(&format!("look.weapon.{id}")), "act": "weapon", "value": id,
                "picked": self.worn_weapon() == id, "locked": !open,
                "hint": if open { String::new() } else { format!("{}: {}", self.t("look.earned_at"), ending(&w.ending)) }}));
        }
        json!({"heading": self.t("look.heading"), "skins_label": self.t("look.skins"), "skins": skins,
            "weapons_label": self.t("look.weapons"), "weapons": weapons,
            "about": self.t(&format!("look.about.{}", if self.worn_weapon().is_empty() { "tool" } else { self.worn_weapon() })),
            "playtest": if self.playtest && !self.open_all { json!({"label": self.t("look.playtest"), "act": "unlock_all", "value": ""}) } else { json!(null) }})
    }

    /// The page hands back what it kept: a save to continue, nothing, or a
    /// save this build refuses (kept for the player, never overwritten).
    pub fn load_save(&mut self, text: &str) {
        match save::load(text) {
            save::Loaded::Fresh => {}
            save::Loaded::Ready(s) => {
                let s = *s;
                self.load(&s.grades);
                self.run = s.story;
                self.endings = s.endings;
                self.skin = s.skin;
                self.weapon = s.weapon;
                self.paired = s.pad;
                self.dress();
            }
            save::Loaded::Refused { why, kept } => self.refused = Some((why.to_string(), kept)),
        }
    }

    /// Plays the run's next mission, or its scene again when a reload came
    /// between the fight and the answer.
    pub fn story_play(&mut self) -> Result<(), String> {
        if self.run.is_none() {
            self.run = Some(self.new_run());
        }
        let r = self.run.clone().unwrap_or_default();
        if r.ending.is_some() {
            return Err("the story has ended".into());
        }
        // T74: a cutscene pending plays on from its still
        if self.resume_bridge() {
            return Ok(());
        }
        // T42: after act two's ending (T64: the interlude after Arena 21),
        // act three's route for it; then act four's missions
        if r.interlude.is_some() && !self.act3_done() {
            let k = r.act3_next as usize;
            let id = self
                .route()
                .and_then(|rt| rt.arenas.get(k).cloned())
                .ok_or("act three is done")?;
            let i = self
                .arenas
                .iter()
                .position(|a| a.id == id)
                .ok_or("no such arena")?;
            self.begin_arena(i);
            self.in_story = true;
            self.in_act3 = true;
            return Ok(());
        }
        let m = r.next as usize;
        if m >= self.tale.story.missions.len().min(self.talk.playable_to) {
            return Err("the story has no next mission".into());
        }
        let i = self.mission_arena(m);
        self.begin_arena(i);
        self.in_story = true;
        if let Some(fight) = r.pending {
            self.begin_talk(fight);
        }
        Ok(())
    }

    /// The fight's measures, in the story's order (won, brutal, merciful,
    /// grade, hits taken), each kept in its range.
    pub fn fight_measures(&self) -> Vec<i32> {
        let won = i32::from(self.screen == Screen::Won);
        let grade = grade_number(self.world.style.grade(&self.world.style_rules));
        vec![
            won,
            self.log.brutal.min(20),
            self.log.merciful.min(20),
            grade,
            self.log.hits_taken.min(50),
        ]
    }

    /// After the won or lost card of a story fight: the scene the story
    /// picks, drawn over the arena just fought, bodies cleared, the hero idle.
    pub fn open_talk(&mut self) -> Result<(), String> {
        if !self.in_story || self.in_act3 || !matches!(self.screen, Screen::Won | Screen::Lost) {
            return Err("no story scene waits".into());
        }
        let m = self.mission_now().ok_or("no story run")?;
        if self.screen == Screen::Lost && !self.tale.story.missions[m].can_lose {
            return Err("this fight is tried again, not lost".into());
        }
        let fight = self.fight_measures();
        if let Some(r) = self.run.as_mut() {
            r.pending = Some(fight.clone());
        }
        self.saved();
        self.begin_talk(fight);
        Ok(())
    }

    fn begin_talk(&mut self, fight: Vec<i32>) {
        let m = self.mission_now().unwrap_or(0);
        let vars = self.run_vars();
        let ctx = Env {
            vars: &vars,
            fight: &fight,
        };
        let Some(s) = check::choose_scene(&self.tale, m, fight[0] == 1, &ctx) else {
            return;
        };
        let offered = check::offered(&self.tale, s, &ctx);
        // T55: what the fight did to the story, as its scene opens
        if let Some(after) = play::after_fight(&self.tale, m, &vars, &fight) {
            self.pop("pop.fight", vars.clone(), after);
        }
        self.world.enemies.clear();
        self.world.bolts.clear();
        self.world.finish = None;
        self.world.hero.act = None;
        self.world
            .hero
            .anim
            .play(&self.world.clips, &self.world.models["hero"], "idle", 12);
        let none = self.tale.story.scenes[s].lines.is_empty();
        self.talk_now = Some(Talk {
            scene: s,
            line: 0,
            fight,
            choosing: none && !offered.is_empty(),
            offered,
            focus: 0,
        });
        self.skip_t = 0;
        self.screen = Screen::Talk;
        if none && self.talk_now.as_ref().is_some_and(|t| t.offered.is_empty()) {
            self.answer_scene(None);
        }
    }

    /// Light, Enter, the pad's jump or a click on the line: the next line,
    /// then the answers. Holding skip jumps to the answers but never chooses.
    pub(super) fn talk_tick(&mut self, input: Input, pressed: u32) {
        self.world.cam_yaw = fx::wrap(self.world.cam_yaw + fx::deg(1) / 8);
        if self.prev_bits & B_SKIP != 0 {
            self.skip_t += 1;
        } else {
            self.skip_t = 0;
        }
        let go = pressed & (B_LIGHT | B_JUMP) != 0 || std::mem::take(&mut self.enter);
        let step = self.nav_step(input, pressed);
        let Some(t) = self.talk_now.clone() else {
            return;
        };
        let lines = self.tale.story.scenes[t.scene].lines.len();
        if t.choosing {
            let n = t.offered.len().max(1) as i32;
            if let Some(tk) = self.talk_now.as_mut() {
                tk.focus = (tk.focus as i32 + step).rem_euclid(n) as usize;
            }
            if go {
                let f = self.talk_now.as_ref().map_or(0, |t| t.focus);
                let _ = self.choose(f);
            }
            return;
        }
        let to_end = self.skip_t >= self.pads.skip_hold;
        if go || to_end {
            let next = if to_end { lines } else { t.line + 1 };
            if next >= lines {
                if t.offered.is_empty() {
                    self.answer_scene(None);
                } else if let Some(tk) = self.talk_now.as_mut() {
                    tk.line = lines.saturating_sub(1);
                    tk.choosing = true;
                    tk.focus = 0;
                }
            } else if let Some(tk) = self.talk_now.as_mut() {
                tk.line = next;
            }
        }
    }

    /// Chooses the `i`th answer on offer (keys 1 to 4, a click, or the
    /// focused one), once the answers show.
    pub fn choose(&mut self, i: usize) -> Result<(), String> {
        let t = self.talk_now.clone().ok_or("no scene is playing")?;
        if !t.choosing {
            return Err("the answers are not showing yet".into());
        }
        let a = *t.offered.get(i).ok_or(format!("no answer {}", i + 1))?;
        let id = self.tale.story.scenes[t.scene].answers[a].id.clone();
        self.answer_scene(Some(id));
        Ok(())
    }

    /// The scene is answered (or ends, without answers): its effects and
    /// the answer's apply, together with the save; then the next mission,
    /// or after the last the ending.
    fn answer_scene(&mut self, answer: Option<String>) {
        let Some(t) = self.talk_now.take() else {
            return;
        };
        let m = self.mission_now().unwrap_or(0);
        let vars = self.run_vars();
        let step = match play::mission(
            &self.tale,
            m,
            &vars,
            &play::Input {
                fight: t.fight.clone(),
                answer,
            },
        ) {
            Ok(s) => s,
            Err(_) => return,
        };
        // T55: what the answer did, on top of the fight (T64: before any
        // interlude, whose effects are the story's, not the answer's)
        let before = play::after_fight(&self.tale, m, &vars, &t.fight).unwrap_or_else(|| vars.clone());
        let answered = play::after_answer(&self.tale, m, &vars, &t.fight, step.answer.clone())
            .unwrap_or_else(|| step.vars.clone());
        self.pop("pop.choice", before, answered);
        let names: Vec<String> = self.tale.story.variables.iter().map(|v| v.name.clone()).collect();
        let total = self.tale.story.missions.len();
        let playable = total.min(self.talk.playable_to);
        let ending = if m + 1 >= total {
            check::choose_ending(&self.tale, &step.vars)
        } else {
            None
        };
        if let Some(r) = self.run.as_mut() {
            r.vars = names.into_iter().zip(step.vars.iter().copied()).collect();
            r.seen.push(Seen {
                scene: step.scene.clone(),
                answer: step.answer.clone(),
            });
            r.next = (m + 1) as u32;
            r.pending = None;
            r.ending = ending.map(|e| self.tale.story.endings[e].id.clone());
            if step.interlude.is_some() {
                r.interlude = step.interlude.clone();
                r.act3_next = 0;
            }
        }
        // T51: an ending reached is kept, whatever run comes next. T64
        // (CS-Q47 A): the skins and the staff stay earned at act two's
        // endings, now the interludes of the same names
        if let Some(e) = ending {
            let id = self.tale.story.endings[e].id.clone();
            self.reached(&id);
        }
        if let Some(id) = &step.interlude {
            self.reached(id);
        }
        self.saved();
        self.in_story = false;
        if step.interlude.is_some() {
            // T64: the interlude plays where act two's ending played
            self.ending_now = Some((INTERLUDE, 0));
            self.skip_t = 0;
            self.cut_t = 0;
            self.screen = Screen::Ending;
        } else if let Some(e) = ending {
            self.ending_now = Some((e, 0));
            self.skip_t = 0;
            self.cut_t = 0;
            self.screen = Screen::Ending;
        } else if m + 1 >= playable {
            self.open_journal();
        } else if !self.bridge_after_answer(m, &step.scene, step.answer.as_deref()) {
            // T74: else the answer's cutscene first
            let _ = self.story_play();
        }
    }

    /// The ending plays like a cutscene, a line at a time, and can be
    /// skipped; then the story menu shows it.
    pub(super) fn ending_tick(&mut self, _input: Input, pressed: u32) {
        self.world.cam_yaw = fx::wrap(self.world.cam_yaw + fx::deg(1) / 8);
        if self.prev_bits & B_SKIP != 0 {
            self.skip_t += 1;
        } else {
            self.skip_t = 0;
        }
        let go = pressed & (B_LIGHT | B_JUMP) != 0 || std::mem::take(&mut self.enter);
        let Some((e, line)) = self.ending_now else {
            return;
        };
        // T47: the camera runs on through the shot, and starts again with
        // the next one
        let shot = self.shot_now(e, line).map(|s| s.0);
        self.cut_t += 1;
        let lines = self.ending_lines(e).1.len();
        if self.skip_t >= self.pads.skip_hold || (go && line + 1 >= lines) {
            self.ending_now = None;
            // T74: after the interlude and the route's opening, the edge to
            // the route's first fight; after its epilogue, the edge to
            // Arena 22
            let from = if e == INTERLUDE {
                Some("arena21_interlude".to_string())
            } else if e == EPILOGUE {
                self.route().and_then(|r| r.arenas.last().cloned())
            } else {
                None
            };
            if from.is_some_and(|f| self.bridge_on_route(&f)) {
                return;
            }
            self.open_journal();
        } else if go {
            self.ending_now = Some((e, line + 1));
            if self.shot_now(e, line + 1).map(|s| s.0) != shot {
                self.cut_t = 0;
            }
        }
    }

    pub(super) fn open_journal(&mut self) {
        if self.run.is_none() {
            self.run = Some(self.new_run());
        }
        self.in_story = false;
        self.talk_now = None;
        self.reading = None;
        // T74: a cutscene left for the menu stays pending in the run
        self.bridge = None;
        // T53: the story menu's map shows the city at the next stop
        self.menu_drills = false;
        if let Some(i) = self.next_arena() {
            self.picked = i;
        }
        let s = self.sandbox.clone();
        self.fresh_world(s.sky, s.fog, &s.backdrop);
        self.screen = Screen::Journal;
    }

    /// A line for the page: the speaker's name (none for narration), the
    /// colour key, the portrait, and the text.
    pub(super) fn said(&self, speaker: &str, text: &str) -> serde_json::Value {
        let name = self
            .tale
            .canon
            .entities
            .iter()
            .find(|e| e.id == speaker)
            .map(|e| e.name.clone())
            .unwrap_or_default();
        let sp = self.talk.speakers.get(speaker);
        serde_json::json!({
            "speaker": speaker,
            "name": if speaker == "narration" { String::new() } else { name },
            "rgb": sp.map_or([0, 0, 0], |s| s.rgb),
            "portrait": sp.map(|s| s.portrait.clone()).unwrap_or_default(),
            "text": text,
        })
    }

    pub(super) fn talk_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let Some(t) = &self.talk_now else {
            return json!(null);
        };
        let s = &self.tale.story.scenes[t.scene];
        let line = s.lines.get(t.line.min(s.lines.len().saturating_sub(1)));
        let answers: Vec<_> = t
            .offered
            .iter()
            .enumerate()
            .map(|(k, &a)| {
                json!({"n": (k + 1).to_string(), "text": s.answers[a].text, "value": k.to_string(),
                "focus": t.choosing && k == t.focus})
            })
            .collect();
        let m = self.mission_now().unwrap_or(0);
        json!({
            "heading": self.t(&self.arenas[self.mission_arena(m)].title),
            "line": line.map_or(json!(null), |l| self.said(&l.speaker, &l.text)),
            "answers": if t.choosing { answers } else { Vec::new() },
            "choosing": t.choosing,
            "next": format!("{}: {}", self.button("light"), self.t("next")),
            "choose": self.t("talk.choose"),
            "skip": {
                "label": format!("{}: {}", self.button("skip"), self.t("talk.skip")),
                "pct": self.skip_t * 100 / self.pads.skip_hold.max(1),
            },
        })
    }

    pub(super) fn ending_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let Some((e, line)) = self.ending_now else {
            return json!(null);
        };
        let (title, lines) = self.ending_lines(e);
        let (speaker, text) = lines
            .get(line.min(lines.len().saturating_sub(1)))
            .cloned()
            .unwrap_or_default();
        // T44: past the interlude's own lines, the opening of act three
        let opening = e == INTERLUDE && line >= self.interlude_now().map_or(0, |x| x.lines.len());
        let route_title = self.route().map(|r| self.t(&r.title)).unwrap_or_default();
        json!({
            "heading": self.t(if e == EPILOGUE { "act3.epilogue" } else if opening { "act3.opening" } else if e == INTERLUDE { "interlude.heading" } else { "ending.heading" }),
            "title": if opening { route_title } else { title },
            // T47: the drawn shot under the lines and its camera
            "shot": self.shot_now(e, line).map_or(json!(null), |(_, s, v)| json!({"picture": s.picture, "x": v[0], "y": v[1], "scale": v[2]})),
            "line": self.said(&speaker, &text),
            "next": format!("{}: {}", self.button("light"), self.t("next")),
            "skip": {
                "label": format!("{}: {}", self.button("skip"), self.t("skip")),
                "pct": self.skip_t * 100 / self.pads.skip_hold.max(1),
            },
        })
    }

    /// T64 (B7): where the run stands in act four, for the story menu: the
    /// chapter of mission `m`'s arena and which of act four's fights it is
    /// ("Act four: The old streets · Fight 4 of 9"); empty before act four.
    /// Act four is the missions after the one the interludes follow.
    pub fn act4_where(&self, m: usize) -> String {
        let missions = &self.tale.story.missions;
        let Some(after) = missions
            .iter()
            .position(|x| self.tale.story.interludes.iter().any(|i| i.after == x.id))
        else {
            return String::new();
        };
        if m <= after || m >= missions.len() {
            return String::new();
        }
        let a = &self.arenas[self.mission_arena(m)];
        let fight = self
            .t("act4.fight")
            .replace("{n}", &(m - after).to_string())
            .replace("{of}", &(missions.len() - after - 1).to_string());
        format!("{} · {}", self.t(&format!("chapter.{}", a.chapter)), fight)
    }

    /// Where the hero stands, named in words (kit step 7), one line per
    /// variable once the story has met it.
    pub fn standing(&self) -> Vec<String> {
        let v = self.run_vars();
        let at = |name: &str| {
            self.tale
                .story
                .variables
                .iter()
                .position(|x| x.name == name)
                .map_or(0, |i| v[i])
        };
        let next = self.mission_now().unwrap_or(0);
        let mut out = Vec::new();
        let band = |n: i32| {
            if n == 0 {
                0
            } else if n <= 2 {
                1
            } else {
                2
            }
        };
        if next >= 1 {
            out.push(self.t(&format!("stand.mercy.{}", band(at("mercy")))));
            out.push(self.t(&format!("stand.brutality.{}", band(at("brutality")))));
            out.push(self.t(&format!("stand.evacuees.{}", at("evacuees"))));
        }
        if next >= 4 {
            out.push(self.t(&format!("stand.lean.{}", at("lean"))));
            out.push(self.t(&format!("stand.remnant.{}", at("remnant"))));
        }
        if next >= 5 && at("pim") == 1 {
            out.push(self.t("stand.pim"));
        }
        if next >= 12 {
            out.push(self.t(&format!("stand.went.{}", at("went"))));
        }
        // T64 (B7): act four's two, once act four has begun
        if !self
            .act4_where(next.min(self.tale.story.missions.len() - 1))
            .is_empty()
            || self.run.as_ref().is_some_and(|r| r.ending.is_some())
        {
            out.push(self.t(&format!("stand.allies.{}", at("allies"))));
            out.push(self.t(&format!("stand.truth.{}", at("truth"))));
        }
        out.retain(|s| !s.is_empty());
        out
    }

    pub(super) fn journal_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let btn = |label: &str, act: &str, value: &str, main: bool| json!({"label": self.t(label), "act": act, "value": value, "main": main});
        let r = self.run.clone().unwrap_or_else(|| self.new_run());
        let total = self.tale.story.missions.len();
        let playable = total.min(self.talk.playable_to);
        let m = r.next as usize;
        let mut buttons = Vec::new();
        let next = if let Some(e) = &r.ending {
            // T64: act four's ending: the story is over
            json!({"label": self.t("journal.ended"), "title": self.t(&format!("ending.{e}")),
                "where": self.t("act4.over")})
        } else if let (Some(e), false) = (&r.interlude, self.act3_done()) {
            // T42: act two's ending (T64: the interlude after Arena 21),
            // then act three's route for it
            let k = r.act3_next as usize;
            let rt = self.route();
            let id = rt.and_then(|rt| rt.arenas.get(k));
            let a = id.and_then(|id| self.arenas.iter().find(|a| &a.id == id));
            buttons.push(btn("journal.play", "story_play", "", true));
            json!({"label": format!("{} · {}", self.t("interlude.ended"), self.t(&format!("ending.{e}"))),
                "title": format!("{}: {}", self.t("act3.next"), a.map(|a| self.t(&a.title)).unwrap_or_default()),
                "route": rt.map(|r| self.t(&r.title)).unwrap_or_default()})
        } else if m >= playable {
            json!({"label": self.t("journal.later"), "title": ""})
        } else {
            let a = &self.arenas[self.mission_arena(m)];
            buttons.push(btn(
                if r.pending.is_some() {
                    "journal.resume"
                } else if m == 0 {
                    "journal.begin"
                } else {
                    "journal.play"
                },
                "story_play",
                "",
                true,
            ));
            json!({"label": self.t("journal.next"), "title": format!("{:02} · {}", m + 1, self.t(&a.title)),
                "where": self.act4_where(m)})
        };
        if m > 0 || r.ending.is_some() {
            buttons.push(btn("journal.new", "story_new", "", false));
        }
        buttons.push(btn("journal.back", "title", "", false));
        let seen: Vec<_> = r
            .seen
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let mission = self
                    .tale
                    .story
                    .scenes
                    .iter()
                    .find(|x| x.id == s.scene)
                    .and_then(|x| self.tale.story.missions.iter().position(|mm| mm.id == x.mission))
                    .unwrap_or(0);
                // T44: the answer chosen, under its scene
                let answer = self
                    .tale
                    .story
                    .scenes
                    .iter()
                    .find(|x| x.id == s.scene)
                    .and_then(|x| {
                        s.answer
                            .as_ref()
                            .and_then(|a| x.answers.iter().find(|y| &y.id == a))
                    })
                    .map(|a| a.text.clone())
                    .unwrap_or_default();
                json!({"value": k.to_string(), "number": format!("{:02}", mission + 1), "answer": answer,
                    "title": self.t(&self.arenas[self.mission_arena(mission)].title),
                    "picked": self.reading == Some(k)})
            })
            .collect();
        let reading = self.reading.and_then(|k| r.seen.get(k)).and_then(|s| {
            let sc = self.tale.story.scenes.iter().find(|x| x.id == s.scene)?;
            let lines: Vec<_> = sc.lines.iter().map(|l| self.said(&l.speaker, &l.text)).collect();
            let answer = s
                .answer
                .as_ref()
                .and_then(|a| sc.answers.iter().find(|x| &x.id == a))
                .map(|a| format!("{}: {}", self.t("journal.answered"), a.text))
                .unwrap_or_default();
            Some(json!({"lines": lines, "answer": answer}))
        });
        // T53: the city map at the next stop, the hero picker, and the pad
        let story = self.story();
        json!({
            "map": story["map"].clone(),
            "look": self.look_ui(),
            "pad": if self.device == "keyboard" { String::new() } else {
                [("cycle", "menu.pad.choose"), ("jump", "menu.pad.press"), ("launcher", "menu.pad.main")]
                    .iter()
                    .map(|(b, l)| format!("{}: {}", self.button(b), self.t(l)))
                    .collect::<Vec<_>>()
                    .join(" · ")
            },
            "heading": self.t("journal.heading"),
            "next": next,
            "buttons": buttons,
            // T44: the story's state, and act three's opening to reread
            "state": self.state_ui(),
            "opening": self.route().map(|r| r.opening.iter().map(|l| self.t(&l.text)).collect::<Vec<_>>()).unwrap_or_default(),
            "opening_label": self.t("act3.opening"),
            "stand_label": self.t("journal.stand"),
            "stand": self.standing(),
            "seen_label": self.t("journal.seen"),
            "seen": seen,
            "reading": reading.unwrap_or(json!(null)),
            "none_seen": self.t("journal.none_seen"),
        })
    }
}
