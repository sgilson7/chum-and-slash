//! Saves kit: every save a deployed build wrote still loads.
//!
//! `tests/saves/` holds one save written by each build that was deployed,
//! named for its version (`v1.json`, `v2-shop.json`). Before each deploy the
//! project adds one from the build being deployed. This fails when a save
//! from any of them is refused, when no save from this version is there yet,
//! and when a field an old save holds does not come back with the same value
//! and is not listed in `save::DROPPED`.

use std::fs;
use std::path::Path;
use tool_core::save::{load, store, Loaded, DROPPED, VERSION};

fn fixtures() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/saves");
    let mut out: Vec<(String, String)> = fs::read_dir(&dir)
        .expect("tests/saves/ holds a save from each deployed build")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read_to_string(&p).expect("read save"))
        })
        .collect();
    out.sort();
    out
}

#[test]
fn every_deployed_builds_save_still_loads() {
    let all = fixtures();
    assert!(!all.is_empty(), "tests/saves/ is empty");
    for (name, text) in &all {
        match load(text) {
            Loaded::Ready(_) => {}
            other => panic!("{name}: a save from a deployed build no longer loads: {other:?}"),
        }
    }
}

#[test]
fn a_save_from_this_version_is_kept_before_deploying() {
    let prefix = format!("v{VERSION}");
    assert!(
        fixtures().iter().any(|(n, _)| n == &format!("{prefix}.json") || n.starts_with(&format!("{prefix}-"))),
        "no save from version {VERSION} in tests/saves/: write one from this build (save.rs's store) before deploying"
    );
}

#[test]
fn no_field_of_an_old_save_is_lost_or_changed_without_saying_so() {
    for (name, text) in fixtures() {
        let old: serde_json::Value = serde_json::from_str(&text).expect("fixture is JSON");
        let from = old["version"].as_u64().unwrap_or(0) as u32;
        let Loaded::Ready(save) = load(&text) else {
            continue; // the test above reports it
        };
        let now: serde_json::Value = serde_json::from_str(&store(&save)).unwrap();
        for (key, value) in old.as_object().unwrap() {
            if key == "version" {
                continue;
            }
            let dropped = DROPPED.iter().any(|(k, v, _)| k == key && *v > from);
            assert!(
                now.get(key) == Some(value) || dropped,
                "{name}: the field {key:?} is gone or changed after loading ({value} became {}); carry it over in migrate, or list it in DROPPED with the reason",
                now.get(key).map_or("nothing".to_string(), |v| v.to_string())
            );
        }
    }
}

/// T64 (act-four kit, B5): a version 3 or 4 save at act two's ending
/// (leave_together, one fight into act three) loads into act three as
/// before. Worked by hand from data/story/story.json: act two's ending is
/// now the interlude leave_together, so it moves to `interlude`, `ending`
/// is left empty for act four's, and the interlude's effects apply to the
/// saved variables (brutality 0, evacuees 3, lean 4, mercy 6, pim 1,
/// remnant 2, went 1): route set to 4; lean 4 kept (it folds only 1 to 3);
/// evacuees 3 and remnant 2 folded to 1; allies and truth at their start,
/// 0. The skins, the staff and the endings reached are kept. In the game,
/// the story menu offers act three's second fight on that route, the ferry
/// deck.
#[test]
fn a_save_from_before_act_four_loads_into_act_three() {
    for name in ["v3-look.json", "v4-pad.json"] {
        let text = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/saves")
                .join(name),
        )
        .unwrap();
        let Loaded::Ready(s) = load(&text) else {
            panic!("{name} loads")
        };
        let r = s.story.clone().unwrap();
        assert_eq!(r.interlude.as_deref(), Some("leave_together"), "{name}");
        assert_eq!(r.ending, None, "{name}");
        assert_eq!((r.next, r.act3_next), (21, 1), "{name}");
        let vars: Vec<(&str, i32)> = r.vars.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        assert_eq!(
            vars,
            [
                ("allies", 0),
                ("brutality", 0),
                ("evacuees", 1),
                ("lean", 4),
                ("mercy", 6),
                ("pim", 1),
                ("remnant", 1),
                ("route", 4),
                ("truth", 0),
                ("went", 1)
            ],
            "{name}"
        );
        assert_eq!(s.endings, ["leave_together", "shared_shore"], "{name}");
        assert_eq!(
            (s.skin.as_str(), s.weapon.as_str()),
            ("trawlerman", "staff"),
            "{name}"
        );
        let mut g = tool_core::game::Game::new();
        g.act("load_save", &text).unwrap();
        g.act("journal", "").unwrap();
        assert!(g.skin_open("trawlerman") && g.weapon_open("staff"), "{name}");
        g.act("story_play", "").unwrap();
        assert_eq!(g.arenas[g.arena].id, "act3_ferry_2", "{name}");
        assert!(g.in_act3, "{name}");
    }
    // a run saved before Arena 21 has no interlude and goes on as it was
    let text =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/saves/v1-story.json"))
            .unwrap();
    let Loaded::Ready(s) = load(&text) else {
        panic!("v1-story loads")
    };
    let r = s.story.unwrap();
    assert_eq!((r.next, r.interlude, r.ending), (1, None, None));
    assert_eq!((r.vars["evacuees"], r.vars["route"], r.vars["allies"]), (2, 0, 0));
}
