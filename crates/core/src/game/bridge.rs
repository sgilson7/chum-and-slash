//! T74: the cutscenes between a story choice and the next fight, from
//! story-lab's cutscene kit (`data/transitions/`, story-lab 3c05f5c). Each
//! is a run of stills, a picture and its lines, drawn in the talk panel
//! over the picture, as the endings' shots are. They play after a scene's
//! answer is committed (that answer's beat, then the arrival at the fight
//! the story goes to next), and in act three between a route's fights
//! (the route's edges). None plays in a fight: a cutscene starts after
//! the story has applied the answer, and ends at the usual start of the
//! next arena.
//!
//! The cutscene is presentation. It changes no story variable; the run
//! keeps only which cutscene is pending and its still (`StorySave::
//! cutscene`), apart from the variables, so a reload resumes there and
//! replays no effect.
//!
//! Called a bridge in the code, since `Screen::Cutscene` already names an
//! arena's introduction (T47's drawn shots are the endings').

use super::*;
use crate::save::CutsceneSave;

pub const KIT_JSON: &str = include_str!("../../../../data/transitions/cutscenes.json");
/// T74: the arena introduction's lines that repeat a cutscene's arrival,
/// dropped when the arena is reached through one (the kit's rule)
pub const INTRO_JSON: &str = include_str!("../../../../data/transitions/intro.json");

/// One still: its picture (in `web/art/cutscenes/`) and its lines.
#[derive(Debug, Clone, Deserialize)]
pub struct Still {
    pub image: String,
    pub lines: Vec<run::Said>,
}

/// An answer's beat: what the hero does because of it.
#[derive(Debug, Clone, Deserialize)]
pub struct Beat {
    pub scene: String,
    pub answer: String,
    /// the answer's words, as the kit read them (checked by a test)
    pub choice: String,
    /// the fight the kit expects next (checked against the progression)
    pub destination: String,
    pub beat: Still,
}

/// The way to a fight from the one before it.
#[derive(Debug, Clone, Deserialize)]
pub struct Arrival {
    pub source: String,
    pub destination: String,
    pub title: String,
    pub stills: Vec<Still>,
}

/// Act three: one step of a route, from the interlude to its first fight,
/// between its fights, and from its last fight to Arena 22.
#[derive(Debug, Clone, Deserialize)]
pub struct Edge {
    pub route: String,
    pub source: String,
    pub destination: String,
    pub stills: Vec<Still>,
}

/// A card saying what a fight just took away. Off (CS-Q52 asks Sam).
#[derive(Debug, Clone, Deserialize)]
pub struct Card {
    pub id: String,
    pub when: String,
    pub enabled_by_default: bool,
    pub still: Still,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Kit {
    pub schema_version: u32,
    pub image_dir: String,
    pub answers: Vec<Beat>,
    pub arrivals: Vec<Arrival>,
    pub route_edges: Vec<Edge>,
    pub optional_cards: Vec<Card>,
    /// arena id -> the indexes of its introduction's lines to drop
    #[serde(skip)]
    pub intro_drop: BTreeMap<String, Vec<usize>>,
}

impl Kit {
    pub fn shipped() -> Kit {
        let mut k: Kit =
            serde_json::from_str(KIT_JSON).expect("data/transitions/cutscenes.json is checked by its test");
        let intro: serde_json::Value =
            serde_json::from_str(INTRO_JSON).expect("data/transitions/intro.json is checked by its test");
        k.intro_drop = intro["drop"]
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(id, v)| {
                        let ks = v
                            .as_array()
                            .map(|a| a.iter().filter_map(|n| n.as_u64()).map(|n| n as usize).collect())
                            .unwrap_or_default();
                        (id.clone(), ks)
                    })
                    .collect()
            })
            .unwrap_or_default();
        k
    }

    pub fn beat(&self, scene: &str, answer: &str) -> Option<&Beat> {
        self.answers
            .iter()
            .find(|b| b.scene == scene && b.answer == answer)
    }

    pub fn arrival(&self, source: &str, destination: &str) -> Option<&Arrival> {
        self.arrivals
            .iter()
            .find(|a| a.source == source && a.destination == destination)
    }

    pub fn edge(&self, route: &str, source: &str, destination: &str) -> Option<&Edge> {
        self.route_edges
            .iter()
            .find(|e| e.route == route && e.source == source && e.destination == destination)
    }

    /// A cutscene's stills in play order and its title, from its key:
    /// `answer:<scene>:<answer>:<from>:<to>` (the beat, then the arrival),
    /// `arrive:<from>:<to>` (a scene without answers) or
    /// `edge:<route>:<from>:<to>`. None when the key names nothing.
    pub fn stills(&self, key: &str) -> Option<(String, Vec<&Still>)> {
        let p: Vec<&str> = key.split(':').collect();
        let (title, stills) = match p.as_slice() {
            ["answer", scene, answer, from, to] => {
                let mut s: Vec<&Still> = self.beat(scene, answer).map(|b| &b.beat).into_iter().collect();
                let a = self.arrival(from, to);
                s.extend(a.iter().flat_map(|a| a.stills.iter()));
                (a.map(|a| a.title.clone()).unwrap_or_default(), s)
            }
            ["arrive", from, to] => {
                let a = self.arrival(from, to)?;
                (a.title.clone(), a.stills.iter().collect())
            }
            ["edge", route, from, to] => (String::new(), self.edge(route, from, to)?.stills.iter().collect()),
            _ => return None,
        };
        (!stills.is_empty()).then_some((title, stills))
    }
}

/// The cutscene playing: its key, the still and the line in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bridge {
    pub key: String,
    pub still: usize,
    pub line: usize,
}

impl Game {
    /// The arena the story plays next, by index: act three's next fight on
    /// the route once the interlude has played, else the run's next
    /// mission's. The one rule `story_play`, the story menu and the
    /// cutscenes read.
    pub fn next_arena(&self) -> Option<usize> {
        let r = self.run.as_ref()?;
        if r.interlude.is_some() && !self.act3_done() {
            self.route()
                .and_then(|rt| rt.arenas.get(r.act3_next as usize).cloned())
                .and_then(|id| self.arenas.iter().position(|a| a.id == id))
        } else {
            Some(r.next as usize)
                .filter(|&m| m < self.tale.story.missions.len())
                .map(|m| self.mission_arena(m))
        }
    }

    /// Starts the cutscene `key` if cutscenes are on and it names stills;
    /// false (nothing changed) otherwise.
    pub(super) fn begin_bridge(&mut self, key: String) -> bool {
        if !self.bridges_on || self.kit.stills(&key).is_none() {
            return false;
        }
        if let Some(r) = self.run.as_mut() {
            r.cutscene = Some(CutsceneSave {
                key: key.clone(),
                still: 0,
            });
        }
        self.saved();
        self.bridge = Some(Bridge {
            key,
            still: 0,
            line: 0,
        });
        self.skip_t = 0;
        self.screen = Screen::Bridge;
        true
    }

    /// After an answer (none for a scene without answers) at mission `m`:
    /// its beat and the arrival at the fight the progression plays next.
    pub(super) fn bridge_after_answer(&mut self, m: usize, scene: &str, answer: Option<&str>) -> bool {
        let from = self.tale.story.missions[m].arena.clone();
        let Some(to) = self.next_arena().map(|i| self.arenas[i].id.clone()) else {
            return false;
        };
        let key = match answer {
            Some(a) => format!("answer:{scene}:{a}:{from}:{to}"),
            None => format!("arrive:{from}:{to}"),
        };
        self.begin_bridge(key)
    }

    /// Act three: the route's edge from `from` (an arena id, or
    /// `arena21_interlude`) to the fight the progression plays next.
    pub(super) fn bridge_on_route(&mut self, from: &str) -> bool {
        let Some(route) = self.run.as_ref().and_then(|r| r.interlude.clone()) else {
            return false;
        };
        let Some(to) = self.next_arena().map(|i| self.arenas[i].id.clone()) else {
            return false;
        };
        self.begin_bridge(format!("edge:{route}:{from}:{to}"))
    }

    /// A reload, or the story menu's Play, with a cutscene pending: it
    /// plays again from the still it had reached. A key this build does
    /// not know is dropped and the story goes on.
    pub(super) fn resume_bridge(&mut self) -> bool {
        let Some(c) = self.run.as_ref().and_then(|r| r.cutscene.clone()) else {
            return false;
        };
        let Some((_, stills)) = self.kit.stills(&c.key) else {
            if let Some(r) = self.run.as_mut() {
                r.cutscene = None;
            }
            self.saved();
            return false;
        };
        let still = (c.still as usize).min(stills.len() - 1);
        self.bridge = Some(Bridge {
            key: c.key,
            still,
            line: 0,
        });
        self.skip_t = 0;
        self.screen = Screen::Bridge;
        true
    }

    /// The cutscene is over (read to the end, or skipped): the run forgets
    /// it, and the next fight begins as it always does.
    fn end_bridge(&mut self) {
        self.bridge = None;
        if let Some(r) = self.run.as_mut() {
            r.cutscene = None;
        }
        self.saved();
        self.bridged = true;
        if self.story_play().is_err() {
            self.bridged = false;
            self.open_journal();
        }
    }

    /// Light, Enter, the pad's jump or a click: the next line, the next
    /// still, then the fight. Holding skip ends it. Nothing times out.
    pub(super) fn bridge_tick(&mut self, _input: Input, pressed: u32) {
        if self.prev_bits & B_SKIP != 0 {
            self.skip_t += 1;
        } else {
            self.skip_t = 0;
        }
        let go = pressed & (B_LIGHT | B_JUMP) != 0 || std::mem::take(&mut self.enter);
        if self.skip_t >= self.pads.skip_hold {
            self.end_bridge();
            return;
        }
        if !go {
            return;
        }
        let Some(b) = self.bridge.clone() else {
            return;
        };
        let Some((_, stills)) = self.kit.stills(&b.key) else {
            self.end_bridge();
            return;
        };
        let lines = stills.get(b.still).map_or(0, |s| s.lines.len());
        let n = stills.len();
        if b.line + 1 < lines {
            if let Some(x) = self.bridge.as_mut() {
                x.line += 1;
            }
        } else if b.still + 1 < n {
            if let Some(x) = self.bridge.as_mut() {
                x.still += 1;
                x.line = 0;
            }
            if let Some(c) = self.run.as_mut().and_then(|r| r.cutscene.as_mut()) {
                c.still = (b.still + 1) as u32;
            }
            self.saved();
        } else {
            self.end_bridge();
        }
    }

    pub(super) fn bridge_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let Some(b) = &self.bridge else {
            return json!(null);
        };
        let Some((title, stills)) = self.kit.stills(&b.key) else {
            return json!(null);
        };
        let s = stills[b.still.min(stills.len() - 1)];
        let l = &s.lines[b.line.min(s.lines.len().saturating_sub(1))];
        // act three's edges have no title of their own: the route's
        let title = if title.is_empty() {
            self.route().map(|r| self.t(&r.title)).unwrap_or_default()
        } else {
            title
        };
        json!({
            "heading": "",
            "title": title,
            "shot": {"picture": format!("{}/{}", self.kit.image_dir, s.image), "x": 0, "y": 0, "scale": 100},
            "still": b.still + 1,
            "stills": stills.len(),
            "line": self.said(&l.speaker, &l.text),
            "next": format!("{}: {}", self.button("light"), self.t("next")),
            "skip": {
                "label": format!("{}: {}", self.button("skip"), self.t("skip")),
                "pct": self.skip_t * 100 / self.pads.skip_hold.max(1),
            },
        })
    }

    /// The arena introduction's lines, in order: after a cutscene, without
    /// the ones that repeat its arrival.
    pub fn intro_lines(&self) -> Vec<&String> {
        let a = &self.arenas[self.arena];
        a.lines
            .iter()
            .enumerate()
            .filter(|(k, _)| !self.intro_skip.contains(k))
            .map(|(_, l)| l)
            .collect()
    }
}
