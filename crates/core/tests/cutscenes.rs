//! T74: the cutscene kit's tests (story-lab's
//! `handoff/chum-may-cry-cutscenes/README.md`, "Tests to add"). Expected
//! values are worked by hand from data/transitions/cutscenes.json,
//! data/act3.json and data/story/story.json, in the comments; no test
//! compares a value with the function that made it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use tool_core::game::{Game, Screen};
use tool_core::world::*;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn kit() -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(root().join("data/transitions/cutscenes.json")).unwrap())
        .unwrap()
}

fn step(g: &mut Game, bits: u32) {
    g.step(Input::bits(bits));
    g.step(Input::bits(0));
}

/// Holds skip until the screen changes (or a few seconds pass).
fn hold_skip(g: &mut Game) {
    let from = g.screen;
    for _ in 0..600 {
        g.step(Input::bits(B_SKIP));
        if g.screen != from {
            break;
        }
    }
    g.step(Input::bits(0));
}

/// From the arena's introduction, a story fight won (or lost) to its card.
fn fight(g: &mut Game, win: bool) {
    g.act("skip", "").unwrap();
    assert_eq!(g.screen, Screen::Fight);
    if win {
        g.world.enemies.clear();
        g.world.waves.clear();
    } else {
        g.world.hero.health = 0;
    }
    for _ in 0..400 {
        if g.screen != Screen::Fight {
            break;
        }
        g.step(Input::bits(0));
    }
}

/// The card's continue, the scene read to its answers, the `k`th chosen
/// (or the scene ends, with none).
fn answer(g: &mut Game, k: usize) {
    g.act("talk", "").unwrap();
    for _ in 0..40 {
        if g.screen != Screen::Talk || g.ui()["talk"]["choosing"] == true {
            break;
        }
        step(g, B_LIGHT);
    }
    if g.screen == Screen::Talk {
        let n = g.ui()["talk"]["answers"].as_array().unwrap().len();
        g.act("answer", &(k % n).to_string()).unwrap();
    }
}

/// The stills a cutscene shows, read by pressing light through it: each
/// still's picture, once, in order.
fn read_through(g: &mut Game) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..60 {
        if g.screen != Screen::Bridge {
            break;
        }
        let p = g.ui()["bridge"]["shot"]["picture"].as_str().unwrap().to_string();
        if seen.last() != Some(&p) {
            seen.push(p);
        }
        step(g, B_LIGHT);
    }
    seen
}

fn pic(name: &str) -> String {
    format!("art/cutscenes/{name}")
}

/// The kit's first test. By hand, from data/story/story.json: every answer
/// of every scene of Arenas 1 to 20 and 22 to 29 (Arena 21's interlude
/// picks the route, Arena 30's answers lead to the endings) is 222 answers,
/// the count the kit's check_kit.py gives; each has exactly one beat, and
/// the beat's `choice` is the answer's own words. No beat names an answer
/// the story does not have. Every mission but 21 and 30 has an arrival at
/// the next.
#[test]
fn every_answer_has_one_cutscene() {
    let story: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root().join("data/story/story.json")).unwrap()).unwrap();
    let k = kit();
    let mut beats: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for b in k["answers"].as_array().unwrap() {
        beats
            .entry((
                b["scene"].as_str().unwrap().into(),
                b["answer"].as_str().unwrap().into(),
            ))
            .or_default()
            .push(b["choice"].as_str().unwrap().into());
    }
    let mut want = 0;
    for s in story["scenes"].as_array().unwrap() {
        let id = s["id"].as_str().unwrap();
        let mission = s["mission"]
            .as_str()
            .unwrap_or_else(|| id.split('.').next().unwrap());
        if mission == "arena21" || mission == "arena30" {
            continue;
        }
        for a in s["answers"].as_array().unwrap() {
            want += 1;
            let key = (id.to_string(), a["id"].as_str().unwrap().to_string());
            let got = beats.remove(&key).unwrap_or_default();
            assert_eq!(got.len(), 1, "{key:?}: {} beats", got.len());
            assert_eq!(got[0], a["text"].as_str().unwrap(), "{key:?}: the beat's words");
        }
    }
    assert_eq!(want, 222);
    assert!(beats.is_empty(), "beats for answers the story lacks: {beats:?}");
    let arrivals: Vec<(String, String)> = k["arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["source"].as_str().unwrap().into(),
                a["destination"].as_str().unwrap().into(),
            )
        })
        .collect();
    for n in (1..=29).filter(|&n| n != 21) {
        let key = (format!("arena{n}"), format!("arena{}", n + 1));
        assert_eq!(arrivals.iter().filter(|a| **a == key).count(), 1, "{key:?}");
    }
    assert_eq!(arrivals.len(), 28);
}

/// The kit's second. Arena 1 won from the start, its scene arena1.won.dell
/// answered b ("Ask Dell what happened at the wall."): its beat
/// (beat-arena1-02.webp, Dell's account, two lines), then the arrival at
/// the overlook, Arena 2 (arrive-arena2-1 and -2, one and two lines), five
/// presses in all; then Arena 2's introduction, whole (its first line
/// brings in the colonist). And for every beat, the arena the game plays
/// next after its mission is the kit's destination.
#[test]
fn a_cutscene_plays_the_beat_then_the_real_destinations_arrival() {
    let mut g = Game::new();
    g.act("story_play", "").unwrap();
    fight(&mut g, true);
    answer(&mut g, 1);
    assert_eq!(g.screen, Screen::Bridge);
    let b = g.ui()["bridge"].clone();
    assert_eq!(b["title"], "The overlook");
    assert_eq!(
        b["line"]["text"],
        "Dell tells you the defence line gave way before anyone on the block knew what was happening."
    );
    assert_eq!(b["stills"], 3);
    let mut pics = Vec::new();
    let mut presses = 0;
    while g.screen == Screen::Bridge {
        pics.push(g.ui()["bridge"]["shot"]["picture"].as_str().unwrap().to_string());
        step(&mut g, B_LIGHT);
        presses += 1;
    }
    pics.dedup();
    assert_eq!(
        pics,
        vec![
            pic("beat-arena1-02.webp"),
            pic("arrive-arena2-1.webp"),
            pic("arrive-arena2-2.webp")
        ]
    );
    assert_eq!(presses, 5);
    assert_eq!(g.screen, Screen::Cutscene);
    assert_eq!(g.arenas[g.arena].id, "arena2");
    assert_eq!(g.ui()["lines"][0], "A colonist lies by the path, badly hurt.");
    // every beat's destination is where the game goes after its mission
    let k = kit();
    let probe = Game::new();
    for b in k["answers"].as_array().unwrap() {
        let mission = b["scene"].as_str().unwrap().split('.').next().unwrap();
        let m = probe
            .tale
            .story
            .missions
            .iter()
            .position(|x| x.id == mission)
            .unwrap();
        let mut h = Game::new();
        let mut r = h.new_run();
        r.next = (m + 1) as u32;
        if m >= 21 {
            // act four: act three's route behind it
            r.interlude = Some("leave_together".into());
            r.act3_next = 4;
        }
        h.run = Some(r);
        let i = h.next_arena().unwrap();
        assert_eq!(
            h.arenas[i].id,
            b["destination"].as_str().unwrap(),
            "{}",
            b["scene"]
        );
    }
}

/// The kit's third. Each of the six routes, from the interlude's last line
/// to Arena 22: the entry edge after the interlude and the route's opening,
/// an edge between each two fights, the exit after the epilogue, which ends
/// on the wall road (route-wallroad.webp) and goes straight to Arena 22's
/// introduction, with no arrival of its own. By hand from data/act3.json:
/// the routes' fights are 4, 3, 3, 4, 4 and 4, so 5 + 4 + 4 + 5 + 5 + 5 =
/// 28 edges, each played once.
#[test]
fn each_route_edge_plays_once_in_order() {
    let routes = [
        (
            "alone_at_the_light",
            vec!["act3_light_1", "act3_light_fish", "act3_light_2", "act3_light_3"],
        ),
        (
            "hollow_city",
            vec!["act3_hollow_1", "act3_hollow_2", "act3_hollow_3"],
        ),
        (
            "stay_and_clear",
            vec!["act3_clear_1", "act3_clear_2", "act3_clear_3"],
        ),
        (
            "leave_together",
            vec!["act3_ferry_1", "act3_ferry_2", "act3_ferry_fish", "act3_ferry_3"],
        ),
        (
            "shared_shore",
            vec!["act3_shore_1", "act3_shore_fish", "act3_shore_2", "act3_shore_3"],
        ),
        (
            "survivor",
            vec!["act3_out_1", "act3_out_fish", "act3_out_2", "act3_out_3"],
        ),
    ];
    let mut played: Vec<String> = Vec::new();
    for (route, fights) in routes {
        let mut g = Game::new();
        let mut r = g.new_run();
        r.next = 21;
        r.interlude = Some(route.into());
        g.run = Some(r);
        g.ending_now = Some((tool_core::game::run::INTERLUDE, 0));
        g.screen = Screen::Ending;
        hold_skip(&mut g);
        let mut from = "arena21_interlude".to_string();
        for f in &fights {
            assert_eq!(g.screen, Screen::Bridge, "{route}: an edge into {f}");
            played.push(g.bridge.as_ref().unwrap().key.clone());
            assert_eq!(g.bridge.as_ref().unwrap().key, format!("edge:{route}:{from}:{f}"));
            assert_eq!(read_through(&mut g).len(), 2, "{route} into {f}: two stills");
            assert_eq!(g.screen, Screen::Cutscene);
            assert_eq!(g.arenas[g.arena].id, *f);
            fight(&mut g, true);
            g.act("act3_on", "").unwrap();
            from = f.to_string();
        }
        // the epilogue, then the exit to the wall road
        assert_eq!(g.screen, Screen::Ending);
        hold_skip(&mut g);
        assert_eq!(
            g.bridge.as_ref().unwrap().key,
            format!("edge:{route}:{from}:arena22")
        );
        played.push(g.bridge.as_ref().unwrap().key.clone());
        let pics = read_through(&mut g);
        assert_eq!(pics.len(), 3, "{route}: the exit has three stills");
        assert_eq!(pics.last().unwrap(), &pic("route-wallroad.webp"));
        assert_eq!(g.screen, Screen::Cutscene);
        assert_eq!(g.arenas[g.arena].id, "arena22");
        assert!(g.bridge.is_none() && g.run.as_ref().unwrap().cutscene.is_none());
    }
    assert_eq!(played.len(), 28);
    let mut once = played.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), 28, "no edge plays twice");
}

/// Plays the story from the start to an ending, the fights won or lost by
/// `lose` (by mission), the answers chosen by `pick`, cutscenes on or off,
/// and returns the run after each answer, its pending cutscene left out.
/// How a whole run loses its fights and picks its answers, by mission.
type Plan<'a> = (&'a dyn Fn(usize) -> bool, &'a dyn Fn(usize) -> usize);

fn whole_run(on: bool, lose: &dyn Fn(usize) -> bool, pick: &dyn Fn(usize) -> usize) -> Vec<String> {
    let mut g = Game::new();
    g.bridges_on = on;
    let mut out = Vec::new();
    g.act("story_play", "").unwrap();
    for _ in 0..200 {
        match g.screen {
            Screen::Cutscene => {
                let m = g.run.as_ref().unwrap().next as usize;
                let lost = !g.in_act3 && lose(m) && g.tale.story.missions[m].can_lose;
                fight(&mut g, !lost);
                if g.in_act3 {
                    g.act("act3_on", "").unwrap();
                } else {
                    answer(&mut g, pick(m));
                    let mut r = g.run.clone().unwrap();
                    r.cutscene = None;
                    out.push(format!("{r:?}"));
                }
            }
            Screen::Bridge => {
                assert!(on, "a cutscene with cutscenes off");
                hold_skip(&mut g);
            }
            Screen::Ending => hold_skip(&mut g),
            Screen::Journal => {
                if g.act("story_play", "").is_err() {
                    break;
                }
            }
            s => panic!("unexpected screen {s:?}"),
        }
    }
    assert!(
        g.run.as_ref().unwrap().ending.is_some(),
        "the run reached an ending"
    );
    out
}

/// The kit's fourth. The story is the same with cutscenes on and off: three
/// whole runs from Arena 1 to an ending (all won, first answers; every
/// third fight lost, answers in turn; every other fight lost, last
/// answers), compared after every answer, variables, scenes seen, act
/// three's route and the ending. With them on, each run passes through
/// cutscenes; with them off, through none.
#[test]
fn a_cutscene_changes_no_story_variable() {
    let plans: [Plan; 3] = [
        (&|_| false, &|_| 0),
        (&|m| m % 3 == 2, &|m| m),
        (&|m| m % 2 == 1, &|_| 3),
    ];
    for (k, (lose, pick)) in plans.iter().enumerate() {
        let on = whole_run(true, lose, pick);
        let off = whole_run(false, lose, pick);
        assert_eq!(on.len(), 30, "plan {k}: thirty answers");
        assert_eq!(on, off, "plan {k}");
    }
}

/// The kit's fifth. Arena 1's beat for b, then a press to the second still
/// (arrive-arena2-1): the save holds that cutscene at still 1 and the run
/// at Arena 2 with one scene seen. Loaded into a new game, the story menu's
/// Play resumes at that still, the scene is not seen again, no variable
/// moves, and the arrival plays on to Arena 2.
#[test]
fn a_reload_mid_cutscene_resumes_without_replaying_effects() {
    let mut g = Game::new();
    g.act("story_play", "").unwrap();
    fight(&mut g, true);
    answer(&mut g, 1);
    step(&mut g, B_LIGHT);
    step(&mut g, B_LIGHT);
    assert_eq!(g.ui()["bridge"]["shot"]["picture"], pic("arrive-arena2-1.webp"));
    let before = g.run.clone().unwrap();
    assert_eq!(before.seen.len(), 1);
    assert_eq!(before.next, 1);
    let c = before.cutscene.clone().unwrap();
    assert_eq!(
        (c.key.as_str(), c.still),
        ("answer:arena1.won.dell:b:arena1:arena2", 1)
    );
    let text = g.save_text();
    let mut h = Game::new();
    h.act("load_save", &text).unwrap();
    assert_eq!(h.run, Some(before.clone()));
    h.act("journal", "").unwrap();
    h.act("story_play", "").unwrap();
    assert_eq!(h.screen, Screen::Bridge);
    assert_eq!(h.ui()["bridge"]["shot"]["picture"], pic("arrive-arena2-1.webp"));
    let pics = read_through(&mut h);
    assert_eq!(
        pics,
        vec![pic("arrive-arena2-1.webp"), pic("arrive-arena2-2.webp")]
    );
    assert_eq!(h.arenas[h.arena].id, "arena2");
    let after = h.run.clone().unwrap();
    assert_eq!(
        (after.seen.clone(), after.vars.clone(), after.next),
        (before.seen, before.vars, before.next)
    );
    assert!(after.cutscene.is_none());
}

/// The kit's sixth. tests/saves/v5-act4.json, written before the cutscenes
/// (the run at Arena 23, arena22.route4_pim answered): it loads with no
/// cutscene, and Play starts Arena 23's introduction, not a cutscene.
#[test]
fn an_old_save_without_a_pending_cutscene_loads() {
    let text = fs::read_to_string(root().join("tests/saves/v5-act4.json")).unwrap();
    let mut g = Game::new();
    g.act("load_save", &text).unwrap();
    let r = g.run.clone().unwrap();
    assert_eq!(r.next, 22);
    assert!(r.cutscene.is_none());
    g.act("story_play", "").unwrap();
    assert_eq!(g.screen, Screen::Cutscene);
    assert_eq!(g.arenas[g.arena].id, "arena23");
}

/// The kit's seventh. After Arena 4 (lost, arena4.lost.halvard, answer a),
/// three ways out of the cutscene leave the run as it was when the answer
/// was given (one scene seen, the run at Arena 5): holding skip; pressing
/// light fast through it (the beat's two lines and the arrival's two
/// stills of one line each: 2 + 1 + 1 = 4 presses, then five more); and the story menu in the middle, then Play, which resumes
/// it. Each ends at Arena 5's introduction, which, reached through the
/// cutscene, leaves out its place line ("Past the gate the road follows
/// the lake through the reeds.") and opens on the caster. Presses past the
/// cutscene's end go on into the introduction, as they always have, and
/// apply nothing.
#[test]
fn skip_ends_the_cutscene_at_combat_start() {
    let start = |g: &mut Game| {
        let mut r = g.new_run();
        r.next = 3;
        g.run = Some(r);
        g.act("story_play", "").unwrap();
        fight(g, false);
        answer(g, 0);
        assert_eq!(g.screen, Screen::Bridge);
        assert_eq!(
            g.bridge.as_ref().unwrap().key,
            "answer:arena4.lost.halvard:a:arena4:arena5"
        );
        g.run.clone().unwrap()
    };
    let ends = |g: &Game, r: &tool_core::save::StorySave| {
        assert_eq!(g.screen, Screen::Cutscene);
        assert_eq!(g.arenas[g.arena].id, "arena5");
        let now = g.run.clone().unwrap();
        assert_eq!((now.seen.len(), now.next, &now.vars), (r.seen.len(), 4, &r.vars));
        assert!(now.cutscene.is_none());
        assert_eq!(
            g.ui()["lines"][0],
            "Something violet watches from the far bank, and two young dogs run ahead of it."
        );
    };
    let mut g = Game::new();
    let r = start(&mut g);
    assert_eq!(r.seen.len(), 1);
    hold_skip(&mut g);
    ends(&g, &r);

    let mut g = Game::new();
    let r = start(&mut g);
    let mut presses = 0;
    while g.screen == Screen::Bridge && presses < 10 {
        step(&mut g, B_LIGHT);
        presses += 1;
    }
    assert_eq!(presses, 4);
    ends(&g, &r);
    for _ in 0..5 {
        step(&mut g, B_LIGHT);
    }
    let now = g.run.clone().unwrap();
    assert_eq!((now.seen.len(), now.next, &now.vars), (r.seen.len(), 4, &r.vars));

    let mut g = Game::new();
    let r = start(&mut g);
    step(&mut g, B_LIGHT);
    g.act("journal", "").unwrap();
    assert_eq!(g.screen, Screen::Journal);
    assert!(g.run.as_ref().unwrap().cutscene.is_some());
    g.act("story_play", "").unwrap();
    assert_eq!(g.screen, Screen::Bridge);
    hold_skip(&mut g);
    ends(&g, &r);

    // the fights menu's Arena 5 keeps its whole introduction
    let mut g = Game::new();
    g.act("arena", "4").unwrap();
    assert_eq!(g.arenas[g.arena].id, "arena5");
    assert_eq!(
        g.ui()["lines"][0],
        "Past the gate the road follows the lake through the reeds."
    );
}

/// The keyboard's Enter reads a cutscene on, as it does a scene: Arena 1
/// answer b's beat has two lines, so one Enter (and the tick that reads
/// it) shows the second line of the same still, and a second Enter the
/// arrival's first still.
#[test]
fn enter_reads_a_cutscene_on() {
    let mut g = Game::new();
    g.act("story_play", "").unwrap();
    fight(&mut g, true);
    answer(&mut g, 1);
    assert_eq!(g.screen, Screen::Bridge);
    let line = |g: &Game| g.bridge.as_ref().map(|b| (b.still, b.line));
    assert_eq!(line(&g), Some((0, 0)));
    g.key("Enter", true);
    step(&mut g, 0);
    g.key("Enter", false);
    assert_eq!(line(&g), Some((0, 1)));
    g.key("Enter", true);
    step(&mut g, 0);
    g.key("Enter", false);
    assert_eq!(line(&g), Some((1, 0)));
    assert_eq!(g.ui()["bridge"]["shot"]["picture"], pic("arrive-arena2-1.webp"));
}

/// The kit's eighth (ST-2). For every story mission after the first, the
/// fight reached through its cutscene and the fight reached with cutscenes
/// off are the same world tick for tick under the same presses, and no
/// cutscene starts while the fight runs.
#[test]
fn no_cutscene_during_a_fight() {
    let probe = Game::new();
    let missions = probe.tale.story.missions.len();
    for m in 1..missions {
        let reach = |on: bool| {
            let mut g = Game::new();
            g.bridges_on = on;
            let mut r = g.new_run();
            r.next = (m - 1) as u32;
            if m > 21 {
                // act four after the survivor's road (route 6, whose
                // Arena 22 scene needs nothing else), its four fights won
                r.interlude = Some("survivor".into());
                r.act3_next = 4;
                r.vars.insert("route".into(), 6);
            }
            g.run = Some(r);
            g.act("story_play", "").unwrap();
            fight(&mut g, true);
            answer(&mut g, 0);
            if g.screen == Screen::Bridge {
                hold_skip(&mut g);
            }
            if g.screen == Screen::Ending || g.screen == Screen::Journal {
                return None; // Arena 21's interlude: act three's tests
            }
            assert_eq!(g.screen, Screen::Cutscene, "mission {m}");
            g.act("skip", "").unwrap();
            Some(g)
        };
        let (Some(mut on), Some(mut off)) = (reach(true), reach(false)) else {
            continue;
        };
        for t in 0..600u32 {
            let bits = match t % 40 {
                0 => B_LIGHT,
                10 => B_HEAVY,
                20 => B_LIGHT,
                30 => B_LAUNCH,
                _ => B_FWD,
            };
            on.step(Input::bits(bits));
            off.step(Input::bits(bits));
            assert_ne!(on.screen, Screen::Bridge, "mission {m}, tick {t}");
            let a = format!("{:?}{:?}{:?}", on.world.hero, on.world.enemies, on.world.bolts);
            let b = format!("{:?}{:?}{:?}", off.world.hero, off.world.enemies, off.world.bolts);
            assert!(a == b, "mission {m}, tick {t}: the worlds differ");
        }
    }
}

/// Writes tests/saves/v6-cutscene.json: Arena 1's cutscene for answer b at
/// its second still, the save the fifth test reloads. Run once by hand
/// (`--ignored`) when the save's version changes; never edited after.
#[test]
#[ignore]
fn write_the_v6_save() {
    let mut g = Game::new();
    g.act("story_play", "").unwrap();
    fight(&mut g, true);
    answer(&mut g, 1);
    step(&mut g, B_LIGHT);
    step(&mut g, B_LIGHT);
    fs::write(root().join("tests/saves/v6-cutscene.json"), g.save_text()).unwrap();
}
