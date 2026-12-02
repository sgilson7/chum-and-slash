//! T58: which controller the game reads, and the Controllers screen.
//!
//! The page passes every controller the browser reports, each frame: its
//! slot, its id, whether it has the standard layout, its buttons and its
//! axes. This module says which one counts. With none paired, it is the
//! first with the standard layout (the rule before T58). Steam Input can
//! put a virtual pad of its own ahead of the real one, so the Controllers
//! screen pairs one: the first standard controller with a button going
//! down while the screen waits. From then on only that controller is read,
//! found by its id (and by its slot when two share an id). While it is
//! gone the first standard one is read again, and it is read once more
//! when it comes back. The pairing is kept in the save.

use super::{Game, Screen};
use crate::save::PadPair;
use crate::world::{B_JUMP, B_LAUNCH, B_SKIP};

/// One controller as the browser reports it this frame (axes in Q16).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PadSeen {
    pub slot: u32,
    pub id: String,
    pub standard: bool,
    pub buttons: Vec<bool>,
    pub axes: Vec<i32>,
}

/// The browser's id cut down to a name: Chrome's "(STANDARD GAMEPAD Vendor:
/// 054c Product: 0ce6)" and Firefox's "054c-0ce6-" go; "" when nothing is
/// left.
pub fn pad_name(id: &str) -> String {
    let mut s = id.trim();
    if let Some(i) = s.rfind(" (") {
        let tail = &s[i..];
        if ["Vendor", "STANDARD GAMEPAD", "XInput"]
            .iter()
            .any(|w| tail.contains(w))
        {
            s = &s[..i];
        }
    }
    let parts: Vec<&str> = s.splitn(3, '-').collect();
    let hex = |p: &str| !p.is_empty() && p.len() <= 4 && p.chars().all(|c| c.is_ascii_hexdigit());
    if parts.len() == 3 && hex(parts[0]) && hex(parts[1]) {
        s = parts[2];
    }
    s.trim().to_string()
}

impl Game {
    /// The page's flat lists made into controllers: each slot's id and
    /// layout, its buttons and axes taken in turn by the counts given.
    #[allow(clippy::too_many_arguments)]
    pub fn pads_flat(
        &mut self,
        slots: Vec<u32>,
        ids: Vec<String>,
        standard: Vec<bool>,
        buttons: Vec<bool>,
        button_counts: Vec<u32>,
        axes: Vec<i32>,
        axis_counts: Vec<u32>,
    ) {
        let (mut b, mut a) = (0usize, 0usize);
        let mut list = Vec::new();
        for (k, slot) in slots.iter().enumerate() {
            let nb = button_counts.get(k).copied().unwrap_or(0) as usize;
            let na = axis_counts.get(k).copied().unwrap_or(0) as usize;
            list.push(PadSeen {
                slot: *slot,
                id: ids.get(k).cloned().unwrap_or_default(),
                standard: standard.get(k).copied().unwrap_or(false),
                buttons: buttons.iter().skip(b).take(nb).copied().collect(),
                axes: axes.iter().skip(a).take(na).copied().collect(),
            });
            b += nb;
            a += na;
        }
        self.pads(list);
    }

    /// Where the paired controller is in `list`: a standard one with its
    /// id, the one in its slot when two share the id.
    pub fn paired_in(&self, list: &[PadSeen]) -> Option<usize> {
        let p = self.paired.as_ref()?;
        let same: Vec<usize> = (0..list.len())
            .filter(|&i| list[i].standard && list[i].id == p.id)
            .collect();
        same.iter()
            .copied()
            .find(|&i| list[i].slot == p.slot)
            .or(same.first().copied())
    }

    /// Which of `list` the game reads: the paired controller while it is
    /// there, else the first with the standard layout.
    pub fn pad_choice(&self, list: &[PadSeen]) -> Option<usize> {
        self.paired_in(list)
            .or_else(|| list.iter().position(|s| s.standard))
    }

    /// One frame's controllers: pairs the first standard one with a button
    /// going down while the screen waits, then reads the one that counts.
    /// While the screen waits nothing is read, and the press that paired
    /// is not read until it is let go, so it presses nothing.
    pub fn pads(&mut self, list: Vec<PadSeen>) {
        if self.pad_wait {
            let prev = &self.pad_prev;
            let pressed = list.iter().find(|s| {
                let was = prev.get(&s.slot);
                s.standard
                    && s.buttons
                        .iter()
                        .enumerate()
                        .any(|(i, b)| *b && !was.and_then(|w| w.get(i)).copied().unwrap_or(false))
            });
            if let Some(s) = pressed {
                self.paired = Some(PadPair {
                    id: s.id.clone(),
                    slot: s.slot,
                });
                self.pad_wait = false;
                self.pad_quiet = true;
                self.saved();
            }
        }
        self.pad_prev = list.iter().map(|s| (s.slot, s.buttons.clone())).collect();
        let at = self.pad_choice(&list);
        self.pad_read = at.map(|i| list[i].slot);
        match at {
            Some(i) => {
                let s = &list[i];
                if self.pad_quiet && !s.buttons.iter().any(|b| *b) {
                    self.pad_quiet = false;
                }
                if self.pad_wait || self.pad_quiet {
                    self.pad(vec![false; s.buttons.len()], vec![0; s.axes.len()], &s.id);
                } else {
                    self.pad(s.buttons.clone(), s.axes.clone(), &s.id);
                }
            }
            None => self.pad(Vec::new(), Vec::new(), ""),
        }
        self.pads_seen = list;
    }

    /// The slot read, or -1 when none is (for the page's rumble).
    pub fn pad_slot(&self) -> i32 {
        self.pad_read.map_or(-1, |s| s as i32)
    }

    pub(super) fn pads_open(&mut self) {
        if matches!(self.screen, Screen::Title | Screen::Paused) {
            self.pads_from = self.screen;
            self.pad_wait = false;
            self.screen = Screen::Controllers;
        }
    }

    pub(super) fn pads_back(&mut self) {
        if self.screen == Screen::Controllers {
            self.pad_wait = false;
            self.screen = self.pads_from;
            // the pad's focus back on the Controllers button
            self.focus_on = self.screen.name();
            self.focus = self
                .card_buttons()
                .iter()
                .position(|b| b.1 == "controllers")
                .unwrap_or(0);
        }
    }

    /// Escape, B or Start: stop waiting, or go back.
    pub(super) fn pads_escape(&mut self) {
        if self.pad_wait {
            self.pad_wait = false;
        } else {
            self.pads_back();
        }
    }

    pub(super) fn pads_buttons(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        let mut b = vec![if self.pad_wait {
            ("pads.stop", "pads_stop", "")
        } else {
            ("pads.pair", "pads_pair", "")
        }];
        if self.paired.is_some() {
            b.push(("pads.auto", "pads_auto", ""));
        }
        b.push(("pads.back", "pads_back", ""));
        b
    }

    /// The pad, the arrows or the stick move the focus; A presses it; B,
    /// Start or Escape stop waiting or go back.
    pub(super) fn pads_step(&mut self, step: i32, pressed: u32) {
        let buttons = self.pads_buttons();
        let n = buttons.len() as i32;
        self.focus = (self.focus as i32 + step).rem_euclid(n) as usize;
        if pressed & (B_LAUNCH | B_SKIP) != 0 {
            self.pads_escape();
        } else if pressed & B_JUMP != 0 {
            let (_, act, value) = buttons[self.focus.min(buttons.len() - 1)];
            let _ = self.act(act, value);
        }
    }

    pub(super) fn pads_ui(&self) -> serde_json::Value {
        use serde_json::json;
        let named = |s: &PadSeen| {
            let n = pad_name(&s.id);
            if n.is_empty() {
                self.t("pads.unnamed")
            } else {
                n
            }
        };
        let paired_at = self.paired_in(&self.pads_seen);
        let rows: Vec<_> = self
            .pads_seen
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let read = self.pad_read == Some(s.slot);
                json!({
                    "slot": (s.slot + 1).to_string(),
                    "name": named(s),
                    "id": s.id,
                    "layout": self.t(if s.standard { "pads.standard" } else { "pads.other" }),
                    "standard": s.standard,
                    "read": read,
                    "paired": paired_at == Some(i),
                    "state": if paired_at == Some(i) {
                        self.t("pads.state.paired")
                    } else if read {
                        self.t("pads.state.read")
                    } else {
                        String::new()
                    },
                })
            })
            .collect();
        let status = if self.pad_wait {
            self.t("pads.waiting")
        } else if let Some(i) = paired_at {
            format!(
                "{}: {}. {}",
                self.t("pads.paired"),
                named(&self.pads_seen[i]),
                self.t("pads.paired_note")
            )
        } else if self.paired.is_some() {
            self.t("pads.lost")
        } else {
            self.t("pads.auto_status")
        };
        json!({
            "heading": self.t("pads.heading"),
            "note": self.t("pads.note"),
            "columns": [self.t("pads.col.slot"), self.t("pads.col.name"), self.t("pads.col.layout"), self.t("pads.col.state")],
            "rows": rows,
            "empty": if self.pads_seen.is_empty() { self.t("pads.none") } else { String::new() },
            "status": status,
            "waiting": self.pad_wait,
            "lost": !self.pad_wait && self.paired.is_some() && paired_at.is_none(),
            "steam": self.t("pads.steam"),
            "buttons": self.card_json(),
            "hint": if self.device == "keyboard" {
                self.t("pads.hint.keyboard")
            } else {
                format!("{}: {} · {}: {} · {}: {}", self.button("cycle"), self.t("menu.pad.choose"),
                    self.button("jump"), self.t("menu.pad.press"),
                    self.button("launcher"), self.t("moves.pad.back"))
            },
        })
    }
}
