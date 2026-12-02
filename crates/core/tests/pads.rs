//! T58: the Controllers screen and pairing a controller. Steam Input can
//! put an idle virtual pad ahead of the real one in the browser's list; a
//! pad paired on the Controllers screen is read alone from then on, found
//! by its id, and the pairing is kept in the save.
//!
//! Every expected value is worked out by hand from the brief: which slot
//! was pressed, which ids were given, and the strings in data/text.json.

use std::path::{Path, PathBuf};

use tool_core::game::pads::{pad_name, PadSeen};
use tool_core::game::{Game, Screen};
use tool_core::save::PadPair;
use tool_core::ticks::TICK_US;
use tool_core::world::*;

/// Steam's virtual pad as Chrome names it, and a DualSense.
const STEAM: &str = "Xbox 360 Controller (XInput STANDARD GAMEPAD)";
const SONY: &str = "DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn text(key: &str) -> String {
    let t: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root().join("data/text.json")).unwrap()).unwrap();
    t[key]
        .as_str()
        .unwrap_or_else(|| panic!("no text {key}"))
        .to_string()
}

/// A standard pad in `slot` with 17 buttons, those in `down` pressed.
fn pad(slot: u32, id: &str, down: &[usize]) -> PadSeen {
    let mut buttons = vec![false; 17];
    for &i in down {
        buttons[i] = true;
    }
    PadSeen {
        slot,
        id: id.to_string(),
        standard: true,
        buttons,
        axes: vec![0; 4],
    }
}

/// A game and its clock: each frame passes the controllers, then runs
/// one tick, as the page's loop does.
struct Rig {
    g: Game,
    now: i64,
}

impl Rig {
    fn new() -> Rig {
        Rig {
            g: Game::new(),
            now: 0,
        }
    }
    fn frame(&mut self, list: Vec<PadSeen>) {
        self.g.pads(list);
        self.now += TICK_US;
        self.g.frame(self.now);
    }
    /// Opens the Controllers screen from the title and starts waiting.
    fn waiting(&mut self) {
        self.g.act("controllers", "").unwrap();
        assert_eq!(self.g.screen, Screen::Controllers);
        self.g.act("pads_pair", "").unwrap();
        assert!(self.g.pad_wait);
    }
}

fn paired(id: &str, slot: u32) -> Option<PadPair> {
    Some(PadPair {
        id: id.to_string(),
        slot,
    })
}

/// The first standard pad with a button going down while the screen waits
/// is paired. A button held since before the wait, and a pad without the
/// standard layout, pair nothing.
#[test]
fn pairing_picks_the_pad_pressed() {
    let mut r = Rig::new();
    // Steam's pad holds LB from before the wait
    r.frame(vec![pad(0, STEAM, &[4]), pad(1, SONY, &[])]);
    r.waiting();
    r.frame(vec![pad(0, STEAM, &[4]), pad(1, SONY, &[])]);
    assert_eq!(
        r.g.paired, None,
        "a button held from before the wait pairs nothing"
    );
    let mut odd = pad(2, "Steam Controller", &[3]);
    odd.standard = false;
    r.frame(vec![pad(0, STEAM, &[4]), pad(1, SONY, &[]), odd.clone()]);
    assert_eq!(
        r.g.paired, None,
        "a pad without the standard layout pairs nothing"
    );
    r.frame(vec![pad(0, STEAM, &[4]), pad(1, SONY, &[2]), odd]);
    assert_eq!(r.g.paired, paired(SONY, 1));
    assert!(!r.g.pad_wait, "pairing ends the wait");
    assert_eq!(r.g.pad_read, Some(1));
    assert_eq!(r.g.pad_slot(), 1);
}

/// Before pairing, the first standard pad (Steam's, idle) is read and the
/// DualSense behind it goes unheard. Once the DualSense is paired, Steam's
/// pad is ignored and the DualSense is read; the press that paired it
/// presses nothing.
#[test]
fn an_idle_virtual_pad_ahead_is_ignored_once_paired() {
    let mut r = Rig::new();
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[2])]);
    assert_eq!(r.g.pad_read, Some(0), "automatic: the first standard pad");
    assert_eq!(r.g.bits(), 0, "automatic: the DualSense's Square goes nowhere");
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    r.waiting();
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[0])]);
    assert_eq!(r.g.paired, paired(SONY, 1));
    assert_eq!(r.g.bits(), 0, "the press that paired is not read");
    r.frame(vec![pad(0, STEAM, &[0]), pad(1, SONY, &[0])]);
    assert_eq!(r.g.bits(), 0, "held on, it is still not read");
    r.frame(vec![pad(0, STEAM, &[2]), pad(1, SONY, &[])]);
    assert_eq!(r.g.bits(), 0, "Steam's Square is ignored");
    assert_eq!(r.g.pad_read, Some(1));
    r.frame(vec![pad(0, STEAM, &[2]), pad(1, SONY, &[2])]);
    assert_eq!(r.g.bits(), B_LIGHT, "the DualSense's Square is the light attack");
    assert_eq!(r.g.device, "playstation");
}

/// Two pads with the same id: the one in the paired slot is read.
#[test]
fn two_pads_with_one_id_are_told_apart_by_slot() {
    let mut r = Rig::new();
    r.waiting();
    r.frame(vec![pad(0, STEAM, &[]), pad(1, STEAM, &[])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, STEAM, &[1])]);
    assert_eq!(r.g.paired, paired(STEAM, 1));
    r.frame(vec![pad(0, STEAM, &[]), pad(1, STEAM, &[])]);
    r.frame(vec![pad(0, STEAM, &[3]), pad(1, STEAM, &[])]);
    assert_eq!(r.g.pad_read, Some(1));
    assert_eq!(r.g.bits(), 0, "slot 0's Y is ignored");
    r.frame(vec![pad(0, STEAM, &[]), pad(1, STEAM, &[3])]);
    assert_eq!(r.g.bits(), B_HEAVY, "slot 1's Y is the heavy attack");
}

/// Unpairing goes back to the first standard pad, and says Automatic.
#[test]
fn unpairing_restores_the_first_standard_pad() {
    let mut r = Rig::new();
    r.waiting();
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[2])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    assert_eq!(r.g.pad_read, Some(1));
    r.g.act("pads_auto", "").unwrap();
    assert_eq!(r.g.paired, None);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    assert_eq!(r.g.pad_read, Some(0));
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[3])]);
    assert_eq!(r.g.bits(), 0, "the DualSense is unheard again");
    r.frame(vec![pad(0, STEAM, &[3]), pad(1, SONY, &[])]);
    assert_eq!(r.g.bits(), B_HEAVY, "Steam's pad is read again");
    assert_eq!(r.g.ui()["controllers"]["status"], text("pads.auto_status"));
}

/// The paired pad gone: the first standard pad is read and the screen
/// says so. Back, in another slot: it is read again, found by its id.
#[test]
fn a_lost_pad_falls_back_and_is_paired_again_when_it_returns() {
    let mut r = Rig::new();
    r.waiting();
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[2])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    // unplugged
    r.frame(vec![pad(0, STEAM, &[])]);
    assert_eq!(r.g.pad_read, Some(0), "the first standard pad stands in");
    assert_eq!(r.g.paired, paired(SONY, 1), "the pairing is kept");
    let ui = r.g.ui();
    assert_eq!(ui["controllers"]["lost"], true);
    assert_eq!(ui["controllers"]["status"], text("pads.lost"));
    r.frame(vec![pad(0, STEAM, &[3])]);
    assert_eq!(r.g.bits(), B_HEAVY, "the stand-in is read");
    // plugged in again, now in slot 2
    r.frame(vec![pad(0, STEAM, &[]), pad(2, SONY, &[])]);
    assert_eq!(r.g.pad_read, Some(2));
    assert_eq!(r.g.ui()["controllers"]["lost"], false);
    r.frame(vec![pad(0, STEAM, &[3]), pad(2, SONY, &[])]);
    assert_eq!(r.g.bits(), 0, "Steam's pad is ignored again");
    r.frame(vec![pad(0, STEAM, &[]), pad(2, SONY, &[2])]);
    assert_eq!(r.g.bits(), B_LIGHT);
}

/// The pairing is in the save: a new game loading it reads the paired pad.
#[test]
fn the_pairing_survives_a_save_round_trip() {
    let mut r = Rig::new();
    r.waiting();
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[0])]);
    let text = r.g.ui()["save"]["text"].as_str().unwrap().to_string();
    assert!(
        text.contains(r#""pad":{"id":"DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)","slot":1}"#),
        "{text}"
    );
    let mut again = Rig::new();
    again.g.load_save(&text);
    assert_eq!(again.g.paired, paired(SONY, 1));
    again.frame(vec![pad(0, STEAM, &[2]), pad(1, SONY, &[])]);
    assert_eq!(again.g.pad_read, Some(1));
    assert_eq!(again.g.bits(), 0);
    // unpaired, the save says so
    r.g.act("pads_auto", "").unwrap();
    assert!(r.g.save_text().contains(r#""pad":null"#));
}

/// Chrome's and Firefox's ids cut down to names.
#[test]
fn a_pads_id_is_tidied_to_its_name() {
    assert_eq!(pad_name(SONY), "DualSense Wireless Controller");
    assert_eq!(pad_name(STEAM), "Xbox 360 Controller");
    assert_eq!(
        pad_name("054c-0ce6-DualSense Wireless Controller"),
        "DualSense Wireless Controller"
    );
    assert_eq!(
        pad_name("45e-28e-Xbox 360 Wired Controller"),
        "Xbox 360 Wired Controller"
    );
    assert_eq!(pad_name("Steam Virtual Gamepad"), "Steam Virtual Gamepad");
    assert_eq!(pad_name("8BitDo Pro 2 (Mode-X)"), "8BitDo Pro 2 (Mode-X)");
    assert_eq!(pad_name("  "), "");
}

/// The screen lists each pad: its slot counted from 1, its name, its
/// layout, and which one is read or paired; the note and the Steam line
/// are on it.
#[test]
fn the_screen_lists_every_pad_and_which_is_read() {
    let mut r = Rig::new();
    let mut odd = pad(1, "054c-05c4-Wireless Controller", &[]);
    odd.standard = false;
    r.frame(vec![pad(0, STEAM, &[]), odd, pad(2, "", &[])]);
    r.g.act("controllers", "").unwrap();
    let c = r.g.ui()["controllers"].clone();
    assert_eq!(c["heading"], "Controllers");
    assert_eq!(c["note"], text("pads.note"));
    assert_eq!(c["steam"], text("pads.steam"));
    let rows = c["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        (
            &rows[0]["slot"],
            &rows[0]["name"],
            &rows[0]["layout"],
            &rows[0]["state"]
        ),
        (
            &"1".into(),
            &"Xbox 360 Controller".into(),
            &"Standard".into(),
            &"Read".into()
        )
    );
    assert_eq!(
        (
            &rows[1]["slot"],
            &rows[1]["name"],
            &rows[1]["layout"],
            &rows[1]["state"]
        ),
        (
            &"2".into(),
            &"Wireless Controller".into(),
            &"Other: not read".into(),
            &"".into()
        )
    );
    assert_eq!(rows[2]["name"], "Unnamed controller");
    assert_eq!(rows[2]["state"], "");
    assert_eq!(c["status"], text("pads.auto_status"));
    // nothing listed
    let mut r = Rig::new();
    r.g.act("controllers", "").unwrap();
    assert_eq!(r.g.ui()["controllers"]["empty"], text("pads.none"));
    // waiting, then paired
    r.g.act("pads_pair", "").unwrap();
    assert_eq!(r.g.ui()["controllers"]["status"], text("pads.waiting"));
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[5])]);
    let c = r.g.ui()["controllers"].clone();
    assert_eq!(
        c["status"],
        "Paired: DualSense Wireless Controller. The game reads this controller and no other while it is connected."
    );
    assert_eq!(c["rows"][1]["state"], "Paired, read");
    assert_eq!(c["rows"][0]["state"], "");
}

/// The title and the pause card open the screen; Escape stops a wait
/// first, then goes back to the card it came from with Controllers
/// focused; the mouse's buttons pair and unpair.
#[test]
fn the_title_and_the_pause_card_open_it_and_escape_goes_back() {
    let mut g = Game::new();
    let acts = |g: &Game| -> Vec<String> {
        g.ui()["buttons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["act"].as_str().unwrap().to_string())
            .collect()
    };
    assert!(
        acts(&g).contains(&"controllers".to_string()),
        "the title offers it"
    );
    g.act("controllers", "").unwrap();
    assert_eq!(g.screen, Screen::Controllers);
    let buttons = |g: &Game| -> Vec<String> {
        g.ui()["controllers"]["buttons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["act"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(buttons(&g), ["pads_pair", "pads_back"]);
    g.act("pads_pair", "").unwrap();
    assert_eq!(buttons(&g), ["pads_stop", "pads_back"]);
    g.key("Escape", true);
    g.key("Escape", false);
    assert_eq!(g.screen, Screen::Controllers, "Escape first stops the wait");
    assert!(!g.pad_wait);
    g.paired = paired(SONY, 0);
    assert_eq!(buttons(&g), ["pads_pair", "pads_auto", "pads_back"]);
    g.key("Escape", true);
    assert_eq!(g.screen, Screen::Title, "then goes back to the title");
    assert_eq!(g.focus, 3, "with Controllers focused (the fourth button)");
    // from the pause card, back to it
    let mut g = Game::new();
    g.act("fight", "0").unwrap();
    g.act("pause", "").unwrap();
    assert_eq!(acts(&g), ["resume", "moves", "controllers", "menu"]);
    g.act("controllers", "").unwrap();
    assert_eq!(g.screen, Screen::Controllers);
    g.act("pads_back", "").unwrap();
    assert_eq!(g.screen, Screen::Paused);
    assert_eq!(g.focus, 2);
    // not from a fight
    g.act("resume", "").unwrap();
    g.act("controllers", "").unwrap();
    assert_eq!(g.screen, Screen::Fight);
}

/// The pads drive the screen: A on Pair
/// starts it, a press pairs, down moves to Unpair, A unpairs, B goes back.
#[test]
fn the_pad_being_paired_drives_the_screen() {
    let mut r = Rig::new();
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    r.g.act("controllers", "").unwrap();
    // Steam's pad is read before pairing: its A presses Pair
    r.frame(vec![pad(0, STEAM, &[0]), pad(1, SONY, &[])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    assert!(r.g.pad_wait, "A on Pair starts the wait");
    // the DualSense's Cross pairs it, and presses nothing
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[0])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    assert_eq!(r.g.paired, paired(SONY, 1));
    assert!(!r.g.pad_wait, "the press that paired did not start a new wait");
    // d-pad down to Unpair, Cross
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[13])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    assert_eq!(r.g.ui()["controllers"]["buttons"][1]["focus"], true);
    assert_eq!(r.g.ui()["controllers"]["buttons"][1]["act"], "pads_auto");
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[0])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    assert_eq!(r.g.paired, None, "Cross on Unpair unpairs");
    // automatic again: Steam's B goes back to the title
    r.frame(vec![pad(0, STEAM, &[1]), pad(1, SONY, &[])]);
    r.frame(vec![pad(0, STEAM, &[]), pad(1, SONY, &[])]);
    assert_eq!(r.g.screen, Screen::Title);
}
