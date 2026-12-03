//! Saves that survive a deploy. Part of the saves kit (`kits/saves/README.md`).
//!
//! The core owns the save: what is in it, its version, and how a save from
//! an older build becomes one this build can use. The page stores the text
//! the core gives it (`web/save/store.js`) and hands it back; it never looks
//! inside. A save this build cannot read is refused and kept, never
//! overwritten, so a bad deploy costs a reload and not a player's progress.
//!
//! Every change to what a save holds bumps `VERSION` and adds one step to
//! `migrate`. `tests/old_saves.rs` loads a save written by every deployed
//! build (`tests/saves/`), and the project writes one more before each
//! deploy. A field an old save holds either reaches `Save` or is listed in
//! `DROPPED` with the reason, because the loader refuses fields it does not
//! know.
//!
//! From Builder's saves kit (T41, kit step 8; CS-Q26 B). The game's save:
//! the best grade in each fight, and the story run (its next mission, the
//! variables by name, the scenes seen with the answer chosen, and the
//! ending once played). A save with grades only loads with no story. T51
//! (version 3): every ending ever reached, and the skin and weapon chosen.
//! T58 (version 4): the controller paired on the Controllers screen.
//! T64 (version 5, the act-four kit): the run's ten variables by name, the
//! interlude played after Arena 21 (act two's ending, which opens act
//! three's route), act four's progress (`next`, 21 to 29 for Arenas 22 to
//! 30) and act four's ending.
//! T74 (version 6, the cutscene kit): the cutscene pending after an
//! answer or between act three's fights, by key, and the still reached,
//! kept apart from the story's variables; a save without one plays none.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// The shape this build writes. Bump it, and add a step to `migrate`,
/// whenever a field is added, renamed, moved or removed.
pub const VERSION: u32 = 6;

/// Fields an old save holds that a migration removed or changed on purpose,
/// each with the version that did it and why. Every other field comes back
/// from loading with the value the old save held.
pub const DROPPED: &[(&str, u32, &str)] = &[
    (
        "story",
        2,
        "the run gains act3_next (T42), 0 for a run saved before act three",
    ),
    (
        "story",
        5,
        "the run's act-two ending moves to `interlude` and `ending` is left for act four's (T64); its variables gain allies, truth and route, with the interlude's effects applied",
    ),
    (
        "story",
        6,
        "the run gains cutscene (T74), none for a run saved before the cutscenes",
    ),
];

/// Status keys. Each has a string in `data/` under the same key.
pub const UNREADABLE: &str = "save.unreadable";
pub const NEWER: &str = "save.newer";
pub const NO_STEP: &str = "save.no_step";

/// One scene seen in the story run, and the answer chosen (none for a
/// scene without answers).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Seen {
    pub scene: String,
    pub answer: Option<String>,
}

/// The story run: the next mission (0 is Arena 1; 21 to 29 are act four's
/// Arenas 22 to 30), the variables by name, the scenes seen in order, the
/// interlude played after Arena 21 (act two's ending, whose id names act
/// three's route), and act four's ending once played.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StorySave {
    pub next: u32,
    pub vars: BTreeMap<String, i32>,
    pub seen: Vec<Seen>,
    /// T64: act four's ending, once played (before version 5: act two's)
    pub ending: Option<String>,
    /// T64: the interlude played after Arena 21, act two's ending
    pub interlude: Option<String>,
    /// the fight just fought, its scene not yet answered: a reload plays
    /// that scene again from its first line, nothing applied
    pub pending: Option<Vec<i32>>,
    /// T42: act three's fights won after the ending
    pub act3_next: u32,
    /// T74: the cutscene playing, if one is, and its still: a reload
    /// resumes it there; nothing in it changes the story
    pub cutscene: Option<CutsceneSave>,
}

/// T74: a cutscene pending, by its key in `data/transitions/`, and the
/// still it has reached (from 0).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CutsceneSave {
    pub key: String,
    pub still: u32,
}

/// T58: the controller paired on the Controllers screen: the id the
/// browser gives it, and its slot, which tells apart two of the same id.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PadPair {
    pub id: String,
    pub slot: u32,
}

/// What a save holds. Unknown fields are refused, not dropped; a missing
/// field takes its default, which is why old_saves.rs checks that none is lost.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Save {
    pub version: u32,
    /// a letter a fight, `-` where unwon (T14)
    pub grades: String,
    pub story: Option<StorySave>,
    /// T51 (CS-Q42, CS-Q43): every ending reached, kept across new runs;
    /// each earns a skin or a weapon
    pub endings: Vec<String>,
    /// the skin and the weapon chosen ("" is the hero's own look, the tool)
    pub skin: String,
    pub weapon: String,
    /// T58: the paired controller; none reads the first standard one
    pub pad: Option<PadPair>,
}

/// What came back from the page's storage or a file the player chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loaded {
    /// Nothing was stored: start a new game.
    Fresh,
    /// A save this build can use, migrated to `VERSION` (boxed since
    /// version 5 made it large beside the other two, T64).
    Ready(Box<Save>),
    /// A save this build cannot use. `kept` is the text, unchanged, for the
    /// page to keep beside the new game and offer back as a file; `why` is a
    /// status key.
    Refused { why: &'static str, kept: String },
}

pub fn new_game() -> Save {
    Save {
        version: VERSION,
        ..Save::default()
    }
}

/// The text the page stores.
pub fn store(save: &Save) -> String {
    let mut s = save.clone();
    s.version = VERSION;
    serde_json::to_string(&s).expect("a Save always serialises")
}

/// One step from a save of version `from` to `from + 1`. Pure: it reads the
/// old fields and writes the new ones.
fn migrate(from: u32, mut v: Map<String, Value>) -> Option<Map<String, Value>> {
    match from {
        // version 2 (T42) adds act three's progress to the story run
        1 => {
            if let Some(Value::Object(story)) = v.get_mut("story") {
                story.insert("act3_next".into(), json!(0));
            }
            Some(v)
        }
        // version 3 (T51) keeps every ending reached, and the skin and
        // weapon chosen: a run already at its ending has reached it
        2 => {
            let ending = v
                .get("story")
                .and_then(|s| s.get("ending"))
                .and_then(Value::as_str)
                .map(str::to_string);
            v.insert("endings".into(), json!(ending.into_iter().collect::<Vec<_>>()));
            v.insert("skin".into(), json!(""));
            v.insert("weapon".into(), json!(""));
            Some(v)
        }
        // version 4 (T58) keeps the paired controller: none yet
        3 => {
            v.insert("pad".into(), Value::Null);
            Some(v)
        }
        // version 5 (T64): act two's ending was the run's ending; it is
        // now the interlude after Arena 21, so it moves there, with the
        // effects that interlude has in the story (the route, and lean,
        // evacuees and remnant folded), and every variable is named
        4 => {
            if let Some(Value::Object(story)) = v.get_mut("story") {
                let ending = story.remove("ending").unwrap_or(Value::Null);
                let mut vars: BTreeMap<String, i32> =
                    serde_json::from_value(story.get("vars").cloned().unwrap_or(json!({}))).ok()?;
                let tale = crate::story::shipped();
                let mut now: Vec<i32> = tale
                    .story
                    .variables
                    .iter()
                    .map(|x| vars.get(&x.name).copied().unwrap_or(x.start).clamp(x.min, x.max))
                    .collect();
                if let Some(id) = ending.as_str() {
                    let i = tale.story.interludes.iter().position(|x| x.id == id)?;
                    crate::story::check::apply_interlude(&tale, i, &mut now);
                }
                for (x, n) in tale.story.variables.iter().zip(now) {
                    vars.insert(x.name.clone(), n);
                }
                story.insert("vars".into(), json!(vars));
                story.insert("interlude".into(), ending);
                story.insert("ending".into(), Value::Null);
            }
            Some(v)
        }
        // version 6 (T74): a cutscene pending; none in a save made before
        5 => {
            if let Some(Value::Object(story)) = v.get_mut("story") {
                story.insert("cutscene".into(), Value::Null);
            }
            Some(v)
        }
        _ => None,
    }
}

pub fn load(text: &str) -> Loaded {
    if text.trim().is_empty() {
        return Loaded::Fresh;
    }
    let refuse = |why| Loaded::Refused {
        why,
        kept: text.to_string(),
    };
    let Ok(Value::Object(mut v)) = serde_json::from_str::<Value>(text) else {
        return refuse(UNREADABLE);
    };
    let Some(mut version) = v.get("version").and_then(Value::as_u64) else {
        return refuse(UNREADABLE);
    };
    if version > VERSION as u64 {
        return refuse(NEWER);
    }
    while version < VERSION as u64 {
        match migrate(version as u32, v) {
            Some(next) => v = next,
            None => return refuse(NO_STEP),
        }
        version += 1;
        v.insert("version".into(), json!(version));
    }
    match serde_json::from_value::<Save>(Value::Object(v)) {
        Ok(save) => Loaded::Ready(Box::new(save)),
        Err(_) => refuse(UNREADABLE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Save {
        let mut vars = BTreeMap::new();
        vars.insert("lean".to_string(), 3);
        Save {
            version: VERSION,
            grades: "SA-".into(),
            story: Some(StorySave {
                next: 2,
                vars,
                seen: vec![Seen {
                    scene: "a1_won".into(),
                    answer: Some("help".into()),
                }],
                ending: Some("not_alone".into()),
                interlude: Some("survivor".into()),
                pending: None,
                act3_next: 0,
                cutscene: None,
            }),
            endings: vec!["survivor".into()],
            skin: "strongman".into(),
            weapon: String::new(),
            pad: Some(PadPair {
                id: "054c-0ce6-DualSense Wireless Controller".into(),
                slot: 1,
            }),
        }
    }

    #[test]
    fn a_save_reads_back_as_it_was_written() {
        assert_eq!(load(&store(&sample())), Loaded::Ready(Box::new(sample())));
    }

    #[test]
    fn a_version_2_run_at_its_ending_has_reached_it() {
        let old = r#"{"version":2,"grades":"S","story":{"next":9,"vars":{},"seen":[],"ending":"shared_shore","pending":null,"act3_next":1}}"#;
        let Loaded::Ready(s) = load(old) else {
            panic!("a version 2 save loads")
        };
        assert_eq!(s.endings, ["shared_shore"]);
        assert_eq!((s.skin.as_str(), s.weapon.as_str()), ("", ""));
        let none = r#"{"version":2,"grades":"S","story":{"next":2,"vars":{},"seen":[],"ending":null,"pending":null,"act3_next":0}}"#;
        let Loaded::Ready(s) = load(none) else {
            panic!("a version 2 save loads")
        };
        assert!(s.endings.is_empty());
    }

    #[test]
    fn nothing_stored_is_a_new_game() {
        assert_eq!(load(""), Loaded::Fresh);
        assert_eq!(load("  \n"), Loaded::Fresh);
    }

    #[test]
    fn a_save_with_grades_only_loads_with_no_story() {
        let old = r#"{"version":1,"grades":"S-B"}"#;
        assert_eq!(
            load(old),
            Loaded::Ready(Box::new(Save {
                version: VERSION,
                grades: "S-B".into(),
                story: None,
                ..Save::default()
            }))
        );
    }

    #[test]
    fn a_save_this_build_cannot_use_is_refused_and_kept_word_for_word() {
        for (text, why) in [
            ("{nope", UNREADABLE),
            ("[1,2]", UNREADABLE),
            (r#"{"grades":"S"}"#, UNREADABLE),
            (r#"{"version":99,"grades":"S"}"#, NEWER),
            (r#"{"version":0,"grades":"S"}"#, NO_STEP),
            (r#"{"version":4,"grades":"S","cheat":true}"#, UNREADABLE),
        ] {
            assert_eq!(
                load(text),
                Loaded::Refused {
                    why,
                    kept: text.to_string()
                },
                "{text}"
            );
        }
    }

    #[test]
    fn a_new_game_stores_at_this_version() {
        assert!(store(&new_game()).contains(&format!("\"version\":{VERSION}")));
    }
}
