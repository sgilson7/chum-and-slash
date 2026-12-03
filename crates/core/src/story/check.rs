//! Ported from story-lab, `crates/core/src/story/check.rs`: at commit 7b4cb75
//! `choose_scene`, `offered` and `choose_ending` (T41); at commit 686b55c, the
//! act-four kit's MANIFEST.json (T64), `has_interlude`, `choose_interlude`,
//! `apply_interlude` and the walk over reachable states with what it needs
//! (`fight_values`, `combos`, `fires`, `apply`, `speakers_alive`), so the
//! game's own test can see the walk story-lab worked by hand. The checks
//! that read no walk (variables, canon, actions) stay in story-lab. Both
//! projects are Sam's.
//!
//! Which scene plays, which answers are on offer, which interlude and which
//! ending plays.
//!
//! The walk: a state is the mission about to be played (0 for the first;
//! the number of missions once the last is over) and the value of every
//! variable. From a state the walk tries both outcomes (only "won" where
//! the mission cannot be lost), and for each fight measure the values its
//! conditions can tell apart: every number a condition at that mission
//! compares it with, one either side of it, and 0. Values that offer the
//! same scene and the same answers are one branch. Each answer on offer
//! leads to the next state, and equal states merge.

use super::cond::{Env, Expr, Ref, FIGHT};
use super::Loaded;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// A story wider than this many states is refused rather than walked.
pub const MAX_STATES: usize = 2_000_000;

/// The five checks, by number, as the plan names them.
pub const CHECKS: &[(u8, &str)] = &[
    (1, "every path reaches an ending"),
    (2, "no node is unreachable"),
    (3, "every condition reads a variable that exists"),
    (4, "no line contradicts the canon"),
    (5, "every action is one the game supports"),
];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Problem {
    pub check: u8,
    pub at: String,
    pub what: String,
}

/// One way out of a state: the scene that plays, how many fight-measure
/// combinations lead to it, and each answer on offer with the state it
/// leads to (an answer index of `None` for a scene with no answers).
#[derive(Debug, Clone)]
pub struct Branch {
    pub won: bool,
    pub combos: u32,
    pub scene: usize,
    pub next: Vec<(Option<usize>, usize)>,
}

#[derive(Debug, Clone)]
pub struct State {
    pub mission: usize,
    pub vars: Vec<i32>,
    pub branches: Vec<Branch>,
    /// the ending that plays, for a state after the last mission
    pub ending: Option<usize>,
}

pub struct Walk {
    pub states: Vec<State>,
    pub scenes_fired: BTreeSet<usize>,
    pub answers_offered: BTreeSet<(usize, usize)>,
    pub endings_fired: BTreeSet<usize>,
    /// per interlude, the variables it plays from (before its effects)
    pub interlude_vars: Vec<BTreeSet<Vec<i32>>>,
    pub problems: BTreeSet<Problem>,
}

fn problem(check: u8, at: &str, what: String) -> Problem {
    Problem {
        check,
        at: at.to_string(),
        what,
    }
}

fn describe(l: &Loaded, vars: &[i32]) -> String {
    let parts: Vec<String> = l
        .story
        .variables
        .iter()
        .zip(vars)
        .map(|(v, n)| format!("{}={n}", v.name))
        .collect();
    if parts.is_empty() {
        "no variables".into()
    } else {
        parts.join(", ")
    }
}

/// The values of each fight measure the conditions at mission `m` can tell
/// apart (the outcome's `won` is set by the walk, not enumerated).
fn fight_values(l: &Loaded, m: usize) -> Vec<Vec<i32>> {
    let mid = &l.story.missions[m].id;
    let mut consts: Vec<BTreeSet<i32>> = FIGHT.iter().map(|_| BTreeSet::from([0])).collect();
    for (i, s) in l.story.scenes.iter().enumerate() {
        if &s.mission != mid {
            continue;
        }
        let mut exprs: Vec<&Expr> = vec![&l.scene_when[i]];
        exprs.extend(l.answer_when[i].iter());
        exprs.extend(l.effect_when[i].0.iter());
        exprs.extend(l.effect_when[i].1.iter().flatten());
        for e in exprs {
            for (_, at, n) in e.comparisons() {
                if let Ref::Fight(k) = at {
                    for v in [n - 1, n, n + 1] {
                        consts[k].insert(v.clamp(0, FIGHT[k].1));
                    }
                }
            }
        }
    }
    consts.into_iter().map(|s| s.into_iter().collect()).collect()
}

fn combos(values: &[Vec<i32>], won: i32) -> Vec<Vec<i32>> {
    let mut out = vec![vec![won]];
    for vals in values.iter().skip(1) {
        let mut next = Vec::new();
        for c in &out {
            for v in vals {
                let mut c2 = c.clone();
                c2.push(*v);
                next.push(c2);
            }
        }
        out = next;
    }
    out
}

/// Which of these effects fire for this fight, by their `when`.
fn fires(whens: &[Expr], ctx: &Env) -> Vec<bool> {
    whens.iter().map(|w| w.eval(ctx)).collect()
}

fn apply(l: &Loaded, vars: &mut [i32], effects: &[super::Effect], fired: &[bool]) {
    for (e, _) in effects.iter().zip(fired).filter(|(_, f)| **f) {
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

/// Whether any interlude follows mission `m`.
pub fn has_interlude(l: &Loaded, m: usize) -> bool {
    let mid = &l.story.missions[m].id;
    l.story.interludes.iter().any(|i| &i.after == mid)
}

/// The interlude that plays after mission `m`: of those that follow it, the
/// highest priority whose condition holds, the first in the file on a tie.
pub fn choose_interlude(l: &Loaded, m: usize, vars: &[i32]) -> Option<usize> {
    let none = [0; 5];
    let ctx = Env { vars, fight: &none };
    let mid = &l.story.missions[m].id;
    let mut best: Option<usize> = None;
    for (i, x) in l.story.interludes.iter().enumerate() {
        if &x.after == mid
            && l.interlude_when[i].0.eval(&ctx)
            && best.is_none_or(|b| x.priority > l.story.interludes[b].priority)
        {
            best = Some(i);
        }
    }
    best
}

/// Applies interlude `i`'s effects to `vars`, each condition read against
/// the variables as they stood before it.
pub fn apply_interlude(l: &Loaded, i: usize, vars: &mut [i32]) {
    let none = [0; 5];
    let before = vars.to_vec();
    let fired = fires(
        &l.interlude_when[i].1,
        &Env {
            vars: &before,
            fight: &none,
        },
    );
    apply(l, vars, &l.story.interludes[i].effects, &fired);
}

/// Walks every reachable state and runs checks 1 and 2, and the parts of 4
/// that depend on the path (a speaker who is gone in that state).
pub fn walk(l: &Loaded) -> Walk {
    let mut w = Walk {
        states: Vec::new(),
        scenes_fired: BTreeSet::new(),
        answers_offered: BTreeSet::new(),
        endings_fired: BTreeSet::new(),
        interlude_vars: vec![BTreeSet::new(); l.story.interludes.len()],
        problems: BTreeSet::new(),
    };
    let start: Vec<i32> = l
        .story
        .variables
        .iter()
        .map(|v| v.start.clamp(v.min, v.max))
        .collect();
    let mut index: BTreeMap<(usize, Vec<i32>), usize> = BTreeMap::new();
    index.insert((0, start.clone()), 0);
    w.states.push(State {
        mission: 0,
        vars: start,
        branches: Vec::new(),
        ending: None,
    });
    let count = l.story.missions.len();
    let mut at = 0;
    while at < w.states.len() {
        if w.states.len() > MAX_STATES {
            w.problems.insert(problem(
                1,
                "story",
                format!("more than {MAX_STATES} states; the story is too wide to check"),
            ));
            break;
        }
        let m = w.states[at].mission;
        let vars = w.states[at].vars.clone();
        if m == count {
            match choose_ending(l, &vars) {
                Some(e) => {
                    w.endings_fired.insert(e);
                    w.states[at].ending = Some(e);
                    speakers_alive(
                        l,
                        &mut w,
                        &l.story.endings[e].lines,
                        &l.story.endings[e].id,
                        &vars,
                    );
                }
                None => {
                    w.problems.insert(problem(
                        1,
                        "endings",
                        format!("no ending holds when {}", describe(l, &vars)),
                    ));
                }
            }
            at += 1;
            continue;
        }
        let values = fight_values(l, m);
        let outcomes: &[bool] = if l.story.missions[m].can_lose {
            &[true, false]
        } else {
            &[true]
        };
        // branches keyed by what the player is offered
        // and by which conditional effects fire, since those change the next state
        type Key = (bool, usize, Vec<usize>, Vec<bool>);
        let mut seen: BTreeMap<Key, usize> = BTreeMap::new();
        let mut branches: Vec<Branch> = Vec::new();
        for &won in outcomes {
            for fight in combos(&values, i32::from(won)) {
                let ctx = Env {
                    vars: &vars,
                    fight: &fight,
                };
                let Some(s) = choose_scene(l, m, won, &ctx) else {
                    let mid = &l.story.missions[m].id;
                    let how = if won { "won" } else { "lost" };
                    w.problems.insert(problem(
                        1,
                        mid,
                        format!("no scene plays after {mid} {how} when {}", describe(l, &vars)),
                    ));
                    continue;
                };
                let offer = offered(l, s, &ctx);
                let scene_fx = fires(&l.effect_when[s].0, &ctx);
                let answer_fx: Vec<Vec<bool>> = l.effect_when[s].1.iter().map(|w| fires(w, &ctx)).collect();
                let key = (
                    won,
                    s,
                    offer.clone(),
                    [scene_fx.clone(), answer_fx.concat()].concat(),
                );
                if let Some(&b) = seen.get(&key) {
                    branches[b].combos += 1;
                    continue;
                }
                w.scenes_fired.insert(s);
                let scene = &l.story.scenes[s];
                speakers_alive(l, &mut w, &scene.lines, &scene.id, &vars);
                let mut next = Vec::new();
                if scene.answers.is_empty() {
                    let mut v = vars.clone();
                    apply(l, &mut v, &scene.effects, &scene_fx);
                    next.push((None, v));
                } else if offer.is_empty() {
                    w.problems.insert(problem(
                        1,
                        &scene.id,
                        format!("no answer is on offer when {}", describe(l, &vars)),
                    ));
                } else {
                    if !(2..=4).contains(&offer.len()) {
                        w.problems.insert(problem(
                            1,
                            &scene.id,
                            format!("{} answers on offer; a scene offers 2 to 4 (ST-Q5)", offer.len()),
                        ));
                    }
                    for &a in &offer {
                        w.answers_offered.insert((s, a));
                        let mut v = vars.clone();
                        apply(l, &mut v, &scene.effects, &scene_fx);
                        apply(l, &mut v, &scene.answers[a].effects, &answer_fx[a]);
                        next.push((Some(a), v));
                    }
                }
                let mut targets = Vec::new();
                for (a, mut v) in next {
                    if has_interlude(l, m) {
                        let Some(i) = choose_interlude(l, m, &v) else {
                            let mid = &l.story.missions[m].id;
                            w.problems.insert(problem(
                                1,
                                mid,
                                format!("no interlude holds after {mid} when {}", describe(l, &v)),
                            ));
                            continue;
                        };
                        if w.interlude_vars[i].insert(v.clone()) {
                            let x = &l.story.interludes[i];
                            speakers_alive(l, &mut w, &x.lines, &x.id, &v);
                        }
                        apply_interlude(l, i, &mut v);
                    }
                    let k = (m + 1, v);
                    let id = match index.get(&k) {
                        Some(&id) => id,
                        None => {
                            let id = w.states.len();
                            w.states.push(State {
                                mission: m + 1,
                                vars: k.1.clone(),
                                branches: Vec::new(),
                                ending: None,
                            });
                            index.insert(k, id);
                            id
                        }
                    };
                    targets.push((a, id));
                }
                seen.insert(key, branches.len());
                branches.push(Branch {
                    won,
                    combos: 1,
                    scene: s,
                    next: targets,
                });
            }
        }
        w.states[at].branches = branches;
        at += 1;
    }
    for (i, s) in l.story.scenes.iter().enumerate() {
        if !w.scenes_fired.contains(&i) {
            w.problems
                .insert(problem(2, &s.id, "this scene never plays".into()));
            continue;
        }
        for (a, ans) in s.answers.iter().enumerate() {
            if !w.answers_offered.contains(&(i, a)) {
                w.problems.insert(problem(
                    2,
                    &format!("{}.{}", s.id, ans.id),
                    "this answer is never offered".into(),
                ));
            }
        }
    }
    for (i, x) in l.story.interludes.iter().enumerate() {
        if w.interlude_vars[i].is_empty() {
            w.problems
                .insert(problem(2, &x.id, "this interlude never plays".into()));
        }
    }
    for (i, e) in l.story.endings.iter().enumerate() {
        if !w.endings_fired.contains(&i) {
            w.problems
                .insert(problem(2, &e.id, "this ending never plays".into()));
        }
    }
    w
}

/// Check 4's path part: every speaker is alive in the state its line plays.
fn speakers_alive(l: &Loaded, w: &mut Walk, lines: &[super::Line], at: &str, vars: &[i32]) {
    let none = [0; 5];
    for line in lines {
        if let Some(e) = l.canon.entities.iter().position(|e| e.id == line.speaker) {
            if !l.alive_if[e].eval(&Env { vars, fight: &none }) {
                w.problems.insert(problem(
                    4,
                    at,
                    format!(
                        "{} speaks, but is gone when {}",
                        l.canon.entities[e].id,
                        describe(l, vars)
                    ),
                ));
            }
        }
    }
}
