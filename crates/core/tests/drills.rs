//! T77: the drills from the Meteor on, played as a person plays them. The
//! player reads the prompt's button text, waits a reaction time once the
//! game stops, presses the keys it names one after another (the modifier
//! first) through `Game::key` or `Game::pad` and `Game::frame`, holds them
//! a moment and lets go. Nothing is fed to the core by action name.

use tool_core::game::{Game, Screen};

const FRAME_US: i64 = 16_667;

/// How one person plays: frames from the game stopping to the first
/// press, frames between one key of a chord and the next (0: together),
/// and frames each press is held.
#[derive(Clone, Copy, Debug)]
struct Style {
    react: u32,
    chord_gap: u32,
    hold: u32,
}

/// quick taps, both keys of a chord at once; a steady player; a slow one
/// who holds each press (over the grab's 12-tick tap)
const STYLES: [Style; 3] = [
    Style {
        react: 3,
        chord_gap: 0,
        hold: 2,
    },
    Style {
        react: 15,
        chord_gap: 4,
        hold: 6,
    },
    Style {
        react: 60,
        chord_gap: 12,
        hold: 24,
    },
];

#[derive(Clone, Copy, PartialEq)]
enum Device {
    Keyboard,
    Pad,
}

/// A keyboard code or a standard pad button for one word of a prompt's
/// button text, as a person would read it.
fn control(device: Device, word: &str) -> Option<String> {
    let word = word.trim().trim_end_matches(" (tap)");
    let k = match (device, word) {
        (Device::Keyboard, "Left click") => "Mouse0",
        (Device::Keyboard, "Right click") => "Mouse2",
        (Device::Keyboard, "E") => "KeyE",
        (Device::Keyboard, "Space") => "Space",
        (Device::Keyboard, "Q") => "KeyQ",
        (Device::Keyboard, "F") => "KeyF",
        (Device::Pad, "Cross") => "0",
        (Device::Pad, "Circle") => "1",
        (Device::Pad, "Square") => "2",
        (Device::Pad, "Triangle") => "3",
        (Device::Pad, "L1") => "4",
        (Device::Pad, "R1") => "5",
        (Device::Pad, "L2") => "6",
        _ => return None,
    };
    Some(k.to_string())
}

struct Player {
    device: Device,
    held: Vec<String>,
    t_us: i64,
}

impl Player {
    fn set(&mut self, g: &mut Game, code: &str, down: bool) {
        match self.device {
            Device::Keyboard => g.key(code, down),
            Device::Pad => {
                if down {
                    self.held.push(code.to_string());
                } else {
                    self.held.retain(|c| c != code);
                }
                let mut b = vec![false; 17];
                for c in &self.held {
                    b[c.parse::<usize>().unwrap()] = true;
                }
                g.pad(
                    b,
                    vec![0; 4],
                    "DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c)",
                );
            }
        }
    }

    fn frame(&mut self, g: &mut Game) {
        self.t_us += FRAME_US;
        g.frame(self.t_us);
    }
}

/// What playing a drill came to.
struct Played {
    won: bool,
    /// the beats prompted, in order, with the button text each showed
    asked: Vec<(String, String)>,
    /// button text the player could not read as keys
    unreadable: Vec<String>,
    retries: u32,
}

fn play(id: &str, device: Device, st: Style) -> Played {
    let mut g = Game::new();
    let i = g.arenas.iter().position(|a| a.id == id).unwrap();
    g.act("arena", &i.to_string()).unwrap();
    g.act("skip", "").unwrap();
    let mut p = Player {
        device,
        held: Vec::new(),
        t_us: 0,
    };
    // the page's first frame sets the clock
    p.frame(&mut g);
    if device == Device::Pad {
        // a pad is known by its first press: tap Share, which does nothing in a fight
        p.set(&mut g, "8", true);
        p.frame(&mut g);
        p.set(&mut g, "8", false);
        p.frame(&mut g);
    }
    let mut out = Played {
        won: false,
        asked: Vec::new(),
        unreadable: Vec::new(),
        retries: 0,
    };
    let mut last_beat: Option<usize> = None;
    for _ in 0..60 * 120 {
        if g.screen == Screen::Won {
            out.won = true;
            break;
        }
        if g.screen != Screen::Fight {
            break;
        }
        let ui = g.ui();
        let prompt = &ui["prompt"];
        let paused = prompt["paused"].as_bool().unwrap_or(false);
        if paused && g.tutorial.current != last_beat {
            last_beat = g.tutorial.current;
            let action = prompt["action"].as_str().unwrap_or("").to_string();
            let button = prompt["button"].as_str().unwrap_or("").to_string();
            out.asked.push((action, button.clone()));
            let keys: Option<Vec<String>> = button.split(" + ").map(|w| control(device, w)).collect();
            let Some(keys) = keys else {
                out.unreadable.push(button);
                break;
            };
            for _ in 0..st.react {
                p.frame(&mut g);
            }
            for k in &keys {
                p.set(&mut g, k, true);
                for _ in 0..st.chord_gap {
                    p.frame(&mut g);
                }
            }
            for _ in 0..st.hold {
                p.frame(&mut g);
            }
            for k in keys.iter().rev() {
                p.set(&mut g, k, false);
            }
            p.frame(&mut g);
            continue;
        }
        if !paused {
            last_beat = None;
        }
        p.frame(&mut g);
    }
    out.retries = g.tutorial.retries;
    out
}

const DRILLS: [&str; 8] = [
    "drill_meteor",
    "drill_suplex",
    "drill_staff",
    "drill_comet",
    "drill_geyser",
    "drill_waterspout",
    "drill_beast_suplex",
    "drill_lockout",
];

/// T77: each drill from the Meteor on is won by a person pressing the keys
/// its prompts name, on the keyboard and on a pad, quick or slow, without
/// the chain starting again.
#[test]
fn the_drills_from_the_meteor_on_are_won_by_the_keys_their_prompts_name() {
    let mut report = Vec::new();
    for (device, st) in [Device::Keyboard, Device::Pad]
        .into_iter()
        .flat_map(|d| STYLES.map(|s| (d, s)))
    {
        for id in DRILLS {
            let r = play(id, device, st);
            let name = if device == Device::Keyboard {
                "keyboard"
            } else {
                "pad"
            };
            if !r.won || !r.unreadable.is_empty() || r.retries > 0 {
                report.push(format!(
                    "{name} {id} {st:?}: won {} retries {} unreadable {:?} asked {:?}",
                    r.won,
                    r.retries,
                    r.unreadable,
                    &r.asked[..r.asked.len().min(12)]
                ));
            }
        }
    }
    assert!(report.is_empty(), "\n{}", report.join("\n"));
}
