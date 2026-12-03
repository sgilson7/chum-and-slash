//! Ported from story-lab, `crates/core/src/story/play.rs (without the random playthroughs, which story-lab writes)`, at commit 7b4cb75
//! (the kit's MANIFEST.json). Both projects are Sam's (T41). The interlude
//! in `Step` and `mission` ported from story-lab at commit 686b55c (T64).
//!
//! One playthrough of the story, mission by mission, by the same rules the
//! walk uses (T11, the game kit). The game's story code is a port of these
//! rules; `playthroughs` writes a fixture of them, and the game replays each
//! one and must arrive at the same scenes, variables and ending.
//!
//! The order within a mission: every condition (which scene plays, which
//! answers are offered, which effects fire) is read against the variables
//! as they stood before the mission and this fight's measures; then the
//! scene's effects apply, then the chosen answer's, each clamped to its
//! variable's range. `game` effects change no variable. Where an interlude
//! follows the mission (story-lab T15), it is chosen from the variables
//! after the answer, and its effects apply last.

use super::check::{apply_interlude, choose_ending, choose_interlude, choose_scene, has_interlude, offered};
use super::cond::{Env, Expr, FIGHT};
use super::{Effect, Loaded};
use serde::Serialize;

/// What the player brings to one mission: the outcome, the fight's measures
/// in `FIGHT` order, and the id of the answer chosen (none for a scene
/// without answers).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Input {
    pub fight: Vec<i32>,
    pub answer: Option<String>,
}

/// One mission played: the inputs and what the story did with them.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Step {
    pub mission: String,
    pub fight: Vec<i32>,
    pub scene: String,
    pub offered: Vec<String>,
    pub answer: Option<String>,
    /// the interlude that played after the scene, if one follows this mission
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interlude: Option<String>,
    /// the variables after this mission, in the order the story declares them
    pub vars: Vec<i32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Trace {
    pub steps: Vec<Step>,
    pub ending: String,
}

pub fn start(l: &Loaded) -> Vec<i32> {
    l.story
        .variables
        .iter()
        .map(|v| v.start.clamp(v.min, v.max))
        .collect()
}

fn apply(l: &Loaded, vars: &mut [i32], effects: &[Effect], whens: &[Expr], ctx: &Env) {
    let fired: Vec<bool> = whens.iter().map(|w| w.eval(ctx)).collect();
    for (e, _) in effects.iter().zip(fired).filter(|(_, f)| *f) {
        let Some(i) = l.story.variables.iter().position(|v| v.name == e.var) else {
            continue;
        };
        let v = &l.story.variables[i];
        let n = match e.op.as_str() {
            "set" => e.n,
            "add" => vars[i] + e.n,
            _ => continue,
        };
        vars[i] = n.clamp(v.min, v.max);
    }
}

/// Plays mission `m` from `vars`. Fails when no scene plays, or when the
/// answer given is not one on offer (or is missing where answers are).
/// T55: the variables after the fight's scene's own effects, before any
/// answer: what the fight did to the story, shown as the scene opens.
pub fn after_fight(l: &Loaded, m: usize, vars: &[i32], fight: &[i32]) -> Option<Vec<i32>> {
    if fight.len() != FIGHT.len() {
        return None;
    }
    let ctx = Env { vars, fight };
    let s = choose_scene(l, m, fight[0] == 1, &ctx)?;
    let mut next = vars.to_vec();
    apply(
        l,
        &mut next,
        &l.story.scenes[s].effects,
        &l.effect_when[s].0,
        &ctx,
    );
    Some(next)
}

/// T64 (the game's own, as `after_fight`): the variables after the scene's
/// effects and the answer's, before any interlude that follows: what the
/// answer did, shown in the corner window. The same `mission`, over the
/// story without its interludes.
pub fn after_answer(
    l: &Loaded,
    m: usize,
    vars: &[i32],
    fight: &[i32],
    answer: Option<String>,
) -> Option<Vec<i32>> {
    if !has_interlude(l, m) {
        return mission(
            l,
            m,
            vars,
            &Input {
                fight: fight.to_vec(),
                answer,
            },
        )
        .ok()
        .map(|s| s.vars);
    }
    let mut bare = l.clone();
    bare.story.interludes.clear();
    bare.interlude_when.clear();
    mission(
        &bare,
        m,
        vars,
        &Input {
            fight: fight.to_vec(),
            answer,
        },
    )
    .ok()
    .map(|s| s.vars)
}

pub fn mission(l: &Loaded, m: usize, vars: &[i32], input: &Input) -> Result<Step, String> {
    let mid = &l.story.missions[m].id;
    if input.fight.len() != FIGHT.len() {
        return Err(format!(
            "{mid}: {} fight measures, expected {}",
            input.fight.len(),
            FIGHT.len()
        ));
    }
    let won = input.fight[0] == 1;
    let ctx = Env {
        vars,
        fight: &input.fight,
    };
    let s = choose_scene(l, m, won, &ctx).ok_or_else(|| format!("{mid}: no scene plays"))?;
    let scene = &l.story.scenes[s];
    let offer = offered(l, s, &ctx);
    let ids: Vec<String> = offer.iter().map(|&a| scene.answers[a].id.clone()).collect();
    let chosen = match (&input.answer, offer.is_empty()) {
        (None, true) => None,
        (Some(id), false) => Some(
            offer
                .iter()
                .copied()
                .find(|&a| &scene.answers[a].id == id)
                .ok_or_else(|| format!("{}: answer {id} is not on offer ({})", scene.id, ids.join(", ")))?,
        ),
        (None, false) => return Err(format!("{}: an answer is needed ({})", scene.id, ids.join(", "))),
        (Some(id), true) => return Err(format!("{}: answer {id} given, none on offer", scene.id)),
    };
    let mut next = vars.to_vec();
    apply(l, &mut next, &scene.effects, &l.effect_when[s].0, &ctx);
    if let Some(a) = chosen {
        apply(
            l,
            &mut next,
            &scene.answers[a].effects,
            &l.effect_when[s].1[a],
            &ctx,
        );
    }
    let mut interlude = None;
    if has_interlude(l, m) {
        let i = choose_interlude(l, m, &next).ok_or_else(|| format!("{mid}: no interlude holds"))?;
        apply_interlude(l, i, &mut next);
        interlude = Some(l.story.interludes[i].id.clone());
    }
    Ok(Step {
        mission: mid.clone(),
        fight: input.fight.clone(),
        scene: scene.id.clone(),
        offered: ids,
        answer: chosen.map(|a| scene.answers[a].id.clone()),
        interlude,
        vars: next,
    })
}

/// Plays the whole story, one input per mission, and chooses the ending.
pub fn play(l: &Loaded, inputs: &[Input]) -> Result<Trace, String> {
    if inputs.len() != l.story.missions.len() {
        return Err(format!(
            "{} inputs for {} missions",
            inputs.len(),
            l.story.missions.len()
        ));
    }
    let mut vars = start(l);
    let mut steps = Vec::new();
    for (m, input) in inputs.iter().enumerate() {
        let step = mission(l, m, &vars, input)?;
        vars = step.vars.clone();
        steps.push(step);
    }
    let e = choose_ending(l, &vars).ok_or("no ending holds")?;
    Ok(Trace {
        steps,
        ending: l.story.endings[e].id.clone(),
    })
}
