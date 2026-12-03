//! T64 (act-four kit, step B1): interludes, ported from story-lab's
//! `crates/core/tests/interlude.rs` at commit 686b55c, over the kit's
//! `fixtures/interlude_story.json` (copied unchanged to
//! `tests/fixtures/interlude_story.json`).
//!
//! Story-lab's header, worked by hand: the fixture has trust (0 to 2) and
//! route (0 to 2, starts 0), three missions, and two interludes after m2:
//! "plain", first in the file, sets route 1, and "trusted" (trust >= 2,
//! priority 1) sets route 2, so only priority puts it first. The endings
//! read route: "stay" when route == 2, else "leave". After m2, trust is 0
//! or 1 from the trust-0 state and 0, 1 or 2 from the trust-1 state, so
//! "plain" plays from trust 0 and 1 (route 0 before it), "trusted" from
//! trust 2 only. The m3 states are (0, 1), (1, 1) and (2, 2): three, so the
//! walk has 1 + 2 + 3 + 3 = 9 states, and "stay" plays from one.

use tool_core::story::{check, load, play};

const STORY: &str = include_str!("fixtures/interlude_story.json");
// story-lab's tests/fixtures/canon.json and actions.json at 686b55c
const CANON: &str = r#"{"entities": [
  {"id": "guard", "name": "the guard", "kind": "person", "from": "m1", "accepted": "2026-11-23-fixture"},
  {"id": "defence", "name": "Defence Force", "kind": "faction", "accepted": "2026-11-23-fixture"}],
  "facts": [{"entity": "defence", "attr": "status", "value": "fallen", "accepted": "2026-11-23-fixture"}]}"#;
const ACTIONS: &str = r#"{"actions": [{"name": "show_title", "phase": "between_missions"}, {"name": "slow_time", "phase": "fight"}]}"#;

fn input(fight: [i32; 5], answer: Option<&str>) -> play::Input {
    play::Input {
        fight: fight.to_vec(),
        answer: answer.map(String::from),
    }
}

#[test]
fn interludes_play_as_story_lab_worked_them() {
    let l = load(STORY, CANON, ACTIONS).unwrap();
    // the walk: 9 states, no problem; the m3 states as worked above
    let w = check::walk(&l);
    assert!(w.problems.is_empty(), "{:?}", w.problems);
    assert_eq!(w.states.len(), 9);
    let mut ends: Vec<Vec<i32>> = w
        .states
        .iter()
        .filter(|x| x.mission == 2)
        .map(|x| x.vars.clone())
        .collect();
    ends.sort();
    assert_eq!(ends, [vec![0, 1], vec![1, 1], vec![2, 2]]);
    // "plain" plays from trust 0 and 1, "trusted" from trust 2 only
    let from: Vec<Vec<Vec<i32>>> = w
        .interlude_vars
        .iter()
        .map(|v| v.iter().cloned().collect())
        .collect();
    assert_eq!(from, [vec![vec![0, 0], vec![1, 0]], vec![vec![2, 0]]]);
    assert_eq!(w.states.iter().filter(|x| x.ending == Some(0)).count(), 1);

    // m1 won, a: trust 1. m2 default, a: trust 2, so "trusted" plays and
    // sets route 2: m2's step ends at [2, 2]. m3 has no interlude; "stay".
    let t = play::play(
        &l,
        &[
            input([1, 0, 0, 0, 0], Some("a")),
            input([1, 1, 0, 0, 0], Some("a")),
            input([1, 0, 0, 0, 0], None),
        ],
    )
    .unwrap();
    let names: Vec<Option<&str>> = t.steps.iter().map(|x| x.interlude.as_deref()).collect();
    assert_eq!(names, [None, Some("trusted"), None]);
    assert_eq!(t.steps[1].vars, [2, 2]);
    assert_eq!(t.ending, "stay");
    // again with m2's b: trust 1, "plain", route 1, "leave"
    let t = play::play(
        &l,
        &[
            input([1, 0, 0, 0, 0], Some("a")),
            input([1, 1, 0, 0, 0], Some("b")),
            input([1, 0, 0, 0, 0], None),
        ],
    )
    .unwrap();
    assert_eq!(t.steps[1].interlude.as_deref(), Some("plain"));
    assert_eq!(t.steps[1].vars, [1, 1]);
    assert_eq!(t.ending, "leave");
    // a step with no interlude writes no "interlude" key, so playthroughs
    // from before interludes keep their bytes
    let step = serde_json::to_value(&t.steps[0]).unwrap();
    assert!(step.get("interlude").is_none());
}

/// Story-lab's check 1 and 2 for interludes, as the walk reports them.
#[test]
fn the_walk_reports_a_missing_or_unreached_interlude() {
    let base: serde_json::Value = serde_json::from_str(STORY).unwrap();
    // with "plain" gone, trust 0 and 1 have no interlude
    let mut s = base.clone();
    s["interludes"].as_array_mut().unwrap().remove(0);
    let w = check::walk(&load(&s.to_string(), CANON, ACTIONS).unwrap());
    assert!(
        w.problems.iter().any(|p| p.check == 1
            && p.at == "m2"
            && p.what
                .contains("no interlude holds after m2 when trust=0, route=0")),
        "{:?}",
        w.problems
    );
    // an interlude no state reaches
    let mut s = base;
    s["interludes"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"id": "never", "after": "m2", "when": "trust >= 3", "priority": 2}));
    let w = check::walk(&load(&s.to_string(), CANON, ACTIONS).unwrap());
    assert!(w
        .problems
        .iter()
        .any(|p| p.check == 2 && p.at == "never" && p.what.contains("never plays")));
}
