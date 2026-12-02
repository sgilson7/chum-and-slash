//! T57: the pause card's Moves screen, and the demos its videos are
//! recorded from.
//!
//! The screen lists every move in `data/movelist.json` and every named
//! string the hero holds (combat.json's `combos`, swapped for a weapon's
//! own, and its `air_combos`), each with its presses for the device in use,
//! a line about it and a looping video, `moves/<id>.webm`. The pad, the
//! arrow keys or a click picks one; Circle / B, Options / Menu or Escape go
//! back to the pause card.
//!
//! A demo plays one entry's drill with the core pressing each step's
//! buttons the tick its prompt shows, so `tools/move_videos.py` films the
//! hero doing the move without timing a key by hand.

use super::*;
use crate::tutorial::{bits_for, Trigger};
use crate::world::{AirCombo, NamedCombo, Rules};

pub const MOVELIST_JSON: &str = include_str!("../../../../data/movelist.json");

/// One move of movelist.json.
#[derive(Debug, Clone, Deserialize)]
pub struct MoveSpec {
    pub id: String,
    pub group: String,
    pub keys: Vec<String>,
    pub covers: Vec<String>,
    pub drill: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MoveList {
    pub groups: Vec<String>,
    pub moves: Vec<MoveSpec>,
    pub string_scene: String,
    pub air_string_drills: BTreeMap<String, String>,
    pub tail_ticks: u32,
    /// the demo's camera: the fight camera's, closer in
    pub camera: CameraSpec,
    pub camera_yaw_deg: i32,
}

impl MoveList {
    pub fn shipped() -> MoveList {
        serde_json::from_str(MOVELIST_JSON).expect("movelist.json is checked by its test")
    }
}

/// One line of the Moves screen: its video's id, the text keys of its name
/// and its line, its group, the actions whose buttons it shows, and how
/// its demo plays (a drill, its own steps in that drill's place, and the
/// weapon in hand).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveEntry {
    pub id: String,
    pub name: String,
    pub about: String,
    pub group: String,
    pub keys: Vec<String>,
    pub drill: String,
    pub beats: Option<Vec<Beat>>,
    pub weapon: String,
}

impl MoveEntry {
    pub fn video(&self) -> String {
        format!("moves/{}.webm", self.id)
    }
}

/// A demo under way: the entry shown, and whether its steps are all done
/// and its tail has played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Demo {
    pub id: String,
    pub done: bool,
}

/// The entries for the hero holding `weapon` ("" the tool) with `combos`
/// (that weapon's ground strings): the moves, then the ground strings, then
/// the air strings. A weapon's own strings are filmed with it, so their
/// videos carry its name.
pub fn entries(list: &MoveList, weapon: &str, combos: &[NamedCombo], air: &[AirCombo]) -> Vec<MoveEntry> {
    let mut out: Vec<MoveEntry> = list
        .moves
        .iter()
        .map(|m| MoveEntry {
            id: m.id.clone(),
            name: format!("moves.name.{}", m.id),
            about: format!("moves.about.{}", m.id),
            group: m.group.clone(),
            keys: m.keys.clone(),
            drill: m.drill.clone(),
            beats: None,
            weapon: String::new(),
        })
        .collect();
    for c in combos {
        let beats = c
            .presses
            .iter()
            .enumerate()
            .map(|(i, p)| Beat {
                id: format!("demo.{i}"),
                action: p.clone(),
                trigger: if i == 0 { Trigger::Start } else { Trigger::Ready },
                volley_at: None,
                gap: 0,
                retry_from: None,
            })
            .collect();
        out.push(MoveEntry {
            id: if weapon.is_empty() {
                c.name.clone()
            } else {
                format!("{weapon}-{}", c.name)
            },
            name: format!("combo.{}", c.name),
            about: format!("moves.about.{}", c.name),
            group: "strings".into(),
            keys: c.presses.clone(),
            drill: list.string_scene.clone(),
            beats: Some(beats),
            weapon: weapon.to_string(),
        });
    }
    // T44: an air string starts from a jump; its presses are air moves
    for c in air {
        let mut keys = vec!["jump".to_string()];
        for p in c.presses.iter().chain(std::iter::once(&c.end)) {
            keys.push(
                match p.as_str() {
                    "light" => "air_light",
                    "heavy" => "air_heavy",
                    "lift" => "air_lift",
                    "kick" => "air_kick",
                    other => other,
                }
                .to_string(),
            );
        }
        out.push(MoveEntry {
            id: c.name.clone(),
            name: format!("combo.{}", c.name),
            about: format!("moves.about.{}", c.name),
            group: "air_strings".into(),
            keys,
            drill: list.air_string_drills.get(&c.name).cloned().unwrap_or_default(),
            beats: None,
            weapon: String::new(),
        });
    }
    out
}

/// Every entry any weapon shows, each once: the tool's, then each weapon's
/// own strings.
pub fn every_entry() -> Vec<MoveEntry> {
    let list = MoveList::shipped();
    let rules = Rules::shipped();
    let mut out = entries(&list, "", &rules.combos, &rules.air_combos);
    for (id, w) in &rules.weapons {
        for e in entries(&list, id, &w.combos, &[]) {
            if !out.iter().any(|x| x.id == e.id) {
                out.push(e);
            }
        }
    }
    out
}

impl Game {
    /// The entries the Moves screen shows now, for the weapon in hand.
    pub fn move_entries(&self) -> Vec<MoveEntry> {
        entries(
            &self.movelist,
            &self.world.weapon,
            &self.world.rules.combos,
            &self.world.rules.air_combos,
        )
    }

    /// An action's buttons on the device in use, a step after another
    /// joined by commas.
    fn keys_of(&self, keys: &[String]) -> String {
        keys.iter().map(|k| self.button(k)).collect::<Vec<_>>().join(", ")
    }

    pub(super) fn moves_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let es = self.move_entries();
        let at = self.moves_at.min(es.len().saturating_sub(1));
        let groups: Vec<_> = self
            .movelist
            .groups
            .iter()
            .map(|g| {
                json!({
                    "label": self.t(&format!("moves.group.{g}")),
                    "items": es.iter().enumerate().filter(|(_, e)| &e.group == g).map(|(i, e)| json!({
                        "name": self.t(&e.name),
                        "keys": self.keys_of(&e.keys),
                        "act": "move",
                        "value": i.to_string(),
                        "picked": i == at,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        let e = &es[at];
        json!({
            "heading": self.t("moves.heading"),
            "groups": groups,
            "shown": {
                "name": self.t(&e.name),
                "keys_label": self.t("moves.keys"),
                "keys": self.keys_of(&e.keys),
                "about": self.t(&e.about),
                "video": e.video(),
                "video_label": format!("{}: {}", self.t("moves.video"), self.t(&e.name)),
            },
            "back": {"label": self.t("moves.back"), "act": "moves_back", "value": ""},
            // every video's id, any weapon's, for the tool that records them
            "demos": self.demo_ids,
            "hint": if self.device == "keyboard" {
                self.t("moves.hint.keyboard")
            } else {
                format!("{}: {} · {}: {}", self.button("cycle"), self.t("menu.pad.choose"),
                    self.button("launcher"), self.t("moves.pad.back"))
            },
        })
    }

    /// The pad, the arrows or the stick move the pick; B, Start or Escape
    /// go back to the pause card; A does nothing here.
    pub(super) fn moves_step(&mut self, step: i32, pressed: u32) {
        let n = self.move_entries().len() as i32;
        if n > 0 {
            self.moves_at = (self.moves_at as i32 + step).rem_euclid(n) as usize;
        }
        if pressed & (B_LAUNCH | B_SKIP) != 0 {
            self.moves_back();
        }
    }

    pub(super) fn moves_back(&mut self) {
        if self.screen == Screen::Moves {
            self.screen = Screen::Paused;
            // the pad's focus back on the Moves button
            self.focus_on = Screen::Paused.name();
            self.focus = self
                .card_buttons()
                .iter()
                .position(|b| b.1 == "moves")
                .unwrap_or(0);
        }
    }

    /// Starts the demo of entry `id` (any weapon's): its drill with the
    /// entry's weapon and steps, the cutscene skipped.
    pub fn demo(&mut self, id: &str) -> Result<(), String> {
        let e = every_entry()
            .into_iter()
            .find(|e| e.id == id)
            .ok_or(format!("no move {id}"))?;
        let i = self
            .arenas
            .iter()
            .position(|a| a.id == e.drill)
            .ok_or(format!("no drill {}", e.drill))?;
        self.begin_arena(i);
        if !e.weapon.is_empty() {
            let skin = self.worn_skin().to_string();
            self.world.dress(&skin, &e.weapon);
        }
        self.begin_fight();
        if let Some(beats) = e.beats {
            self.tutorial = Tutorial::drill(beats, Vec::new());
        }
        self.demo = Some(Demo {
            id: e.id,
            done: false,
        });
        Ok(())
    }

    /// A demo's buttons this tick: the step asked for, pressed the tick
    /// after its prompt shows, then let go.
    pub(super) fn demo_input(&self) -> Input {
        let want = self.tutorial.asking().map(bits_for).unwrap_or(0);
        if want != 0 && self.prev_bits == 0 {
            Input::bits(want)
        } else {
            Input::bits(0)
        }
    }

    /// A demo's drill is done once its steps are and its tail has played;
    /// it is never won.
    pub(super) fn demo_tick(&mut self) {
        let tail = self.movelist.tail_ticks;
        if let Some(d) = self.demo.as_mut() {
            if self.tutorial.finished() && self.drill_done > tail {
                d.done = true;
            }
        }
    }
}
