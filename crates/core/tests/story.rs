//! T41: the story kit in the game (kit steps 2 and 3). The story is data,
//! read with include_str!; the port must replay every one of story-lab's
//! playthroughs exactly.

use std::fs;
use std::path::Path;
use tool_core::story::{self, play};

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

#[test]
fn story_loads_from_data_and_names_no_model() {
    let l = story::shipped();
    // T64: the act-four kit's story (its README: 10 variables, 30
    // missions, 113 scenes, 6 interludes, 5 endings)
    assert_eq!(l.story.variables.len(), 10);
    assert_eq!(l.story.missions.len(), 30);
    assert_eq!(l.story.scenes.len(), 113);
    assert_eq!(l.story.interludes.len(), 6);
    assert_eq!(l.story.endings.len(), 5);
    // no model during play (ST-1): the story module reads no network, no
    // key, no model; its source names none of them
    let dir = root().join("crates/core/src/story");
    for e in fs::read_dir(&dir).unwrap() {
        let src = fs::read_to_string(e.unwrap().path()).unwrap().to_lowercase();
        for word in ["fetch(", "http", "api_key", "anthropic", "openai", "claude-"] {
            assert!(!src.contains(word), "the story's code names {word}");
        }
    }
}

// SHA-256 (FIPS 180-4), written out so the core keeps its two dependencies.
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut m = data.to_vec();
    let bits = (data.len() as u64) * 8;
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&bits.to_be_bytes());
    for chunk in m.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[test]
fn sha256_matches_the_standard_examples() {
    // FIPS 180-4's own examples, by hand from the standard
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn story_files_match_the_kit_manifest() {
    let man: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root().join("data/story/MANIFEST.json")).unwrap()).unwrap();
    // T64: the act-four kit's manifest (686b55c; 8d993f5 with the Arena 22
    // patch, T74) also hashes act three's
    // rewritten words, "../act3_text.json", kept beside data/story/
    assert_eq!(man["commit"], "8d993f5");
    let sums = man["sha256"].as_object().unwrap();
    assert_eq!(sums.len(), 5);
    for (name, want) in sums {
        let path = if name == "playthroughs.json" {
            root().join("crates/core/tests/fixtures/story_playthroughs.json")
        } else {
            root().join("data/story").join(name)
        };
        let got = sha256(&fs::read(&path).unwrap());
        assert_eq!(&got, want.as_str().unwrap(), "{name} differs from the kit");
    }
}

/// T74: the cutscene kit as story-lab hashed it (3c05f5c): its binding,
/// data/transitions/cutscenes.json, and its 306 stills, copied into
/// web/art/cutscenes/ under their own names. No other .webp is there: a
/// still the kit lacks would be one nobody checked. (The kit's README,
/// sources and tests stay in story-lab.)
#[test]
fn cutscene_files_match_the_kit_manifest() {
    let man: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root().join("data/transitions/MANIFEST.json")).unwrap())
            .unwrap();
    assert_eq!(man["story_lab_commit"], "3c05f5c");
    let mut stills = 0;
    for (name, want) in man["files"].as_object().unwrap() {
        let path = if name == "cutscenes.json" {
            root().join("data/transitions/cutscenes.json")
        } else if let Some(img) = name.strip_prefix("art/cutscenes/") {
            stills += 1;
            root().join("web/art/cutscenes").join(img)
        } else {
            continue;
        };
        let got = sha256(&fs::read(&path).unwrap());
        assert_eq!(&got, want.as_str().unwrap(), "{name} differs from the kit");
    }
    assert_eq!(stills, 306);
    let webps = fs::read_dir(root().join("web/art/cutscenes"))
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|x| x == "webp")
        })
        .count();
    assert_eq!(webps, 306, "a .webp in web/art/cutscenes/ the kit does not list");
}

#[test]
fn story_asks_only_for_actions_the_game_has() {
    let l = story::shipped();
    let listed: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root().join("data/story_actions.json")).unwrap()).unwrap();
    let listed: Vec<&str> = listed["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(
        listed,
        story::GAME_ACTIONS,
        "data/story_actions.json differs from the core's list"
    );
    for s in &l.story.scenes {
        let all = s
            .effects
            .iter()
            .chain(s.answers.iter().flat_map(|a| a.effects.iter()));
        for e in all.filter(|e| e.op == "game") {
            assert!(
                story::GAME_ACTIONS.contains(&e.action.as_str()),
                "{} asks for {}, which the game does not have",
                s.id,
                e.action
            );
        }
    }
    // T64: and the interludes' effects
    for x in &l.story.interludes {
        for e in x.effects.iter().filter(|e| e.op == "game") {
            assert!(
                story::GAME_ACTIONS.contains(&e.action.as_str()),
                "{} asks for {}, which the game does not have",
                x.id,
                e.action
            );
        }
    }
}

#[test]
fn story_replays_every_story_lab_playthrough() {
    let l = story::shipped();
    let fx: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root().join("crates/core/tests/fixtures/story_playthroughs.json")).unwrap(),
    )
    .unwrap();
    let names: Vec<&str> = fx["vars"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let ours: Vec<&str> = l.story.variables.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, ours);
    let runs = fx["playthroughs"].as_array().unwrap();
    assert!(runs.len() >= 1000);
    let mut endings = std::collections::BTreeMap::new();
    for (n, run) in runs.iter().enumerate() {
        let mut vars = play::start(&l);
        // T64: one step a mission, all 30, in order
        assert_eq!(run["steps"].as_array().unwrap().len(), 30, "run {n}");
        for (m, step) in run["steps"].as_array().unwrap().iter().enumerate() {
            let fight: Vec<i32> = step["fight"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap() as i32)
                .collect();
            let answer = step["answer"].as_str().map(String::from);
            let got = play::mission(&l, m, &vars, &play::Input { fight, answer })
                .unwrap_or_else(|e| panic!("run {n}: {e}"));
            assert_eq!(got.mission, step["mission"].as_str().unwrap(), "run {n} step {m}");
            assert_eq!(got.scene, step["scene"].as_str().unwrap(), "run {n} step {m}");
            let offered: Vec<&str> = step["offered"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            assert_eq!(got.offered, offered, "run {n} step {m}");
            // T64: the interlude that played, named only on Arena 21's step
            assert_eq!(
                got.interlude.as_deref(),
                step["interlude"].as_str(),
                "run {n} step {m}"
            );
            assert_eq!(
                got.interlude.is_some(),
                got.mission == "arena21",
                "run {n} step {m}"
            );
            let after: Vec<i32> = step["vars"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap() as i32)
                .collect();
            assert_eq!(got.vars, after, "run {n} step {m}");
            vars = got.vars;
        }
        let e = story::check::choose_ending(&l, &vars).expect("an ending holds");
        assert_eq!(l.story.endings[e].id, run["ending"].as_str().unwrap(), "run {n}");
        *endings.entry(l.story.endings[e].id.clone()).or_insert(0) += 1;
    }
    // every ending is reached by some playthrough, as many times as the
    // act-four kit's README counts them (1,000 playthroughs, seed 1)
    assert_eq!(runs.len(), 1000);
    let want = [
        ("after_the_waking", 127),
        ("not_alone", 26),
        ("nothing_kneels", 21),
        ("someone_awake", 130),
        ("the_one_who_knows", 696),
    ];
    let got: Vec<(&str, i32)> = endings.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    assert_eq!(got, want);
}

/// T64 (B6, ST-Q81 A): act three's 48 titles, openings and epilogues, as
/// Astra rewrote them and Sam accepted them, are the words the game shows,
/// under the keys it already used (act3_text.json is hashed by the kit's
/// manifest above). Stay and clear's line about ships is gone (R4.4).
#[test]
fn act_three_shows_the_kits_rewritten_words() {
    let kit: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root().join("data/act3_text.json")).unwrap()).unwrap();
    let kit = kit.as_object().unwrap();
    assert_eq!(kit.len(), 48);
    let g = tool_core::game::Game::new();
    for (key, words) in kit {
        assert_eq!(g.t(key), words.as_str().unwrap(), "{key}");
    }
    let o1 = g.t("act3.stay_and_clear.o1");
    assert!(!o1.contains("ship"), "{o1}");
}
