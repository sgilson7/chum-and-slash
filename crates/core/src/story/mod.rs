//! Ported from story-lab, `crates/core/src/story/mod.rs`, at commit 7b4cb75
//! (the kit's MANIFEST.json). Both projects are Sam's (T41). Interludes
//! (`Interlude`, `Story::interludes`, `Loaded::interlude_when`) ported from
//! story-lab at commit 686b55c, the act-four kit's MANIFEST.json (T64).
//!
//! The story model (plan A1): a spine of missions, storylet scenes after
//! each mission chosen by conditions, answers that change variables, and
//! endings after the last mission; interludes between two missions, which
//! play like an ending but let the story go on (story-lab T15: act two's
//! endings after Arena 21, which set the act-three route); a canon of entities and facts, each
//! accepted in the journal; and the list of actions the game's core supports.
//!
//! The literal tree is never built. `check` walks the reachable states, a
//! state being the mission reached and the variables' values, so two paths
//! that arrive at the same state merge. The checks and the collapse
//! measures all come from that one walk.

pub mod check;
pub mod cond;
pub mod play;

use cond::Expr;
use serde::{Deserialize, Serialize};

/// A story variable: a whole number kept in `[min, max]`. A flag is 0 to 1.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Variable {
    pub name: String,
    pub min: i32,
    pub max: i32,
    pub start: i32,
    #[serde(default)]
    pub doc: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Mission {
    pub id: String,
    pub arena: String,
    /// false for a mission that cannot end lost (the Light Keeper's fight,
    /// which can be retried, ST-Q4 B)
    #[serde(default = "yes")]
    pub can_lose: bool,
}

fn yes() -> bool {
    true
}

fn always() -> String {
    "true".into()
}

/// A change an answer or scene makes: `set` or `add` to a variable (kept in
/// its range), or `game`, an action the game's core performs. `when` may
/// read the fight's measures, so a scene can count conduct ("add 1 to
/// brutality when fight.brutal >= 1") without a scene per combination.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    pub op: String,
    #[serde(default)]
    pub var: String,
    #[serde(default)]
    pub n: i32,
    #[serde(default)]
    pub action: String,
    #[serde(default = "always")]
    pub when: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub speaker: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    pub id: String,
    pub text: String,
    #[serde(default = "always")]
    pub when: String,
    #[serde(default)]
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub id: String,
    pub mission: String,
    /// "won", "lost" or "any"
    #[serde(default = "any")]
    pub outcome: String,
    #[serde(default = "always")]
    pub when: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub lines: Vec<Line>,
    #[serde(default)]
    pub answers: Vec<Answer>,
    #[serde(default)]
    pub effects: Vec<Effect>,
}

fn any() -> String {
    "any".into()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ending {
    pub id: String,
    #[serde(default = "always")]
    pub when: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub lines: Vec<Line>,
}

/// A passage between two missions (story-lab T15): it plays after mission
/// `after`'s scene and before the next mission. As with the endings, the
/// highest priority whose condition holds plays, the first in the file on a
/// tie, and one must hold. Its effects apply after it; their conditions read
/// the variables, and every fight measure reads 0 there.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Interlude {
    pub id: String,
    pub after: String,
    #[serde(default = "always")]
    pub when: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub lines: Vec<Line>,
    #[serde(default)]
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Story {
    pub variables: Vec<Variable>,
    pub missions: Vec<Mission>,
    pub scenes: Vec<Scene>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interludes: Vec<Interlude>,
    pub endings: Vec<Ending>,
}

/// A person, faction or named thing in the story. A line may name it, or it
/// may speak, only from mission `from` on, and only in a state where
/// `alive_if` holds.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entity {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub from: String,
    #[serde(default = "always")]
    pub alive_if: String,
    /// the journal entry that accepted it (ST-4)
    pub accepted: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub entity: String,
    pub attr: String,
    pub value: String,
    #[serde(default)]
    pub from: String,
    pub accepted: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Canon {
    pub entities: Vec<Entity>,
    #[serde(default)]
    pub facts: Vec<Fact>,
    /// capitalised words that are not names (Light, Keeper's title words are
    /// entities; this is for words like "North" in "the North gate")
    #[serde(default)]
    pub words: Vec<String>,
}

/// One action the game's core supports, and when it may run: "after_fight"
/// or "between_missions". An action whose phase is "fight" exists in the
/// game but a story may never ask for it (ST-3).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub name: String,
    pub phase: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Actions {
    pub actions: Vec<Action>,
}

/// A story with every condition parsed and every name resolved.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub story: Story,
    pub canon: Canon,
    pub actions: Actions,
    pub scene_when: Vec<Expr>,
    pub answer_when: Vec<Vec<Expr>>,
    pub ending_when: Vec<Expr>,
    /// per interlude: its condition, and its effects' conditions
    pub interlude_when: Vec<(Expr, Vec<Expr>)>,
    pub alive_if: Vec<Expr>,
    /// per scene: its own effects' conditions, then each answer's
    pub effect_when: Vec<(Vec<Expr>, Vec<Vec<Expr>>)>,
}

/// Reads the three files. A file that does not parse, or a condition that
/// does not parse, is an error; everything else is left for the checks to
/// report.
pub fn load(story: &str, canon: &str, actions: &str) -> Result<Loaded, String> {
    let story: Story = serde_json::from_str(story).map_err(|e| format!("story.json: {e}"))?;
    let canon: Canon = serde_json::from_str(canon).map_err(|e| format!("canon.json: {e}"))?;
    let actions: Actions = serde_json::from_str(actions).map_err(|e| format!("actions.json: {e}"))?;
    let names: Vec<String> = story.variables.iter().map(|v| v.name.clone()).collect();
    let p = |s: &str, at: &str| cond::parse(s, &names).map_err(|e| format!("{at}: {e}"));
    let mut scene_when = Vec::new();
    let mut answer_when = Vec::new();
    let mut effect_when = Vec::new();
    for s in &story.scenes {
        let fx = |es: &[Effect], at: &str| -> Result<Vec<Expr>, String> {
            es.iter().map(|e| p(&e.when, at)).collect()
        };
        let mut per_answer = Vec::new();
        for ans in &s.answers {
            per_answer.push(fx(&ans.effects, &format!("{}.{} effect", s.id, ans.id))?);
        }
        effect_when.push((fx(&s.effects, &format!("{} effect", s.id))?, per_answer));
        scene_when.push(p(&s.when, &s.id)?);
        let mut a = Vec::new();
        for ans in &s.answers {
            a.push(p(&ans.when, &format!("{}.{}", s.id, ans.id))?);
        }
        answer_when.push(a);
    }
    let mut ending_when = Vec::new();
    for e in &story.endings {
        ending_when.push(p(&e.when, &e.id)?);
    }
    let mut interlude_when = Vec::new();
    for i in &story.interludes {
        let fx: Result<Vec<Expr>, String> = i
            .effects
            .iter()
            .map(|e| p(&e.when, &format!("{} effect", i.id)))
            .collect();
        interlude_when.push((p(&i.when, &i.id)?, fx?));
    }
    let mut alive_if = Vec::new();
    for e in &canon.entities {
        alive_if.push(p(&e.alive_if, &e.id)?);
    }
    Ok(Loaded {
        story,
        canon,
        actions,
        scene_when,
        answer_when,
        ending_when,
        interlude_when,
        alive_if,
        effect_when,
    })
}

pub const STORY_JSON: &str = include_str!("../../../../data/story/story.json");
pub const CANON_JSON: &str = include_str!("../../../../data/story/canon.json");
pub const ACTIONS_JSON: &str = include_str!("../../../../data/story/actions.json");

/// The game's own addition (T41): the actions the game's core performs
/// between missions, which a story's `game` effect may ask for. None yet;
/// `data/story_actions.json` lists the same, and a test keeps them equal.
pub const GAME_ACTIONS: &[&str] = &[];

/// The story the game ships, from `data/story/` (copied from the kit, never
/// edited here).
pub fn shipped() -> Loaded {
    load(STORY_JSON, CANON_JSON, ACTIONS_JSON).expect("data/story/ is checked by its test")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_loads_and_rejects_unknown_fields() {
        let ok = r#"{"variables":[],"missions":[],"scenes":[],"endings":[]}"#;
        let canon = r#"{"entities":[]}"#;
        let acts = r#"{"actions":[]}"#;
        assert!(load(ok, canon, acts).is_ok());
        let typo = r#"{"variables":[],"missions":[],"scenes":[],"endings":[],"endngs":[]}"#;
        assert!(load(typo, canon, acts)
            .err()
            .unwrap_or_default()
            .contains("endngs"));
    }
}
