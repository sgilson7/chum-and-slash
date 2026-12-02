//! Ported from story-lab, `crates/core/src/story/check.rs (choose_scene, offered, choose_ending only; the walk and its checks stay in story-lab)`, at commit 7b4cb75
//! (the kit's MANIFEST.json). Both projects are Sam's (T41).
//!
//! Which scene plays, which answers are on offer, and which ending plays.

use super::cond::Env;
use super::Loaded;

/// The scene that plays: the highest priority among those for this mission
/// and outcome whose condition holds, the first in the file on a tie.
pub fn choose_scene(l: &Loaded, m: usize, won: bool, ctx: &Env) -> Option<usize> {
    let mid = &l.story.missions[m].id;
    let mut best: Option<usize> = None;
    for (i, s) in l.story.scenes.iter().enumerate() {
        let fits = match s.outcome.as_str() {
            "any" => true,
            "won" => won,
            "lost" => !won,
            _ => false,
        };
        if &s.mission != mid || !fits || !l.scene_when[i].eval(ctx) {
            continue;
        }
        if best.is_none_or(|b| s.priority > l.story.scenes[b].priority) {
            best = Some(i);
        }
    }
    best
}

/// The answers on offer: those whose condition holds, in file order.
pub fn offered(l: &Loaded, scene: usize, ctx: &Env) -> Vec<usize> {
    (0..l.story.scenes[scene].answers.len())
        .filter(|&a| l.answer_when[scene][a].eval(ctx))
        .collect()
}

/// The ending that plays: the highest priority whose condition holds.
pub fn choose_ending(l: &Loaded, vars: &[i32]) -> Option<usize> {
    let none = [0; 5];
    let ctx = Env { vars, fight: &none };
    let mut best: Option<usize> = None;
    for (i, e) in l.story.endings.iter().enumerate() {
        if l.ending_when[i].eval(&ctx) && best.is_none_or(|b| e.priority > l.story.endings[b].priority) {
            best = Some(i);
        }
    }
    best
}
