//! tool_shim: moves values between the page and `tool_core::game`.
//!
//! Builder requirement: the shim decides nothing. Each function is one call
//! into the core, with its arguments and result converted (milliseconds to
//! microseconds, floats to Q16 and back). `crates/core/tests/boundary.rs`
//! fails if a branch, a loop or the `?` operator appears here. (After
//! Protection of the Spheres' shim.)

use tool_core::fx::ONE;
use tool_core::game;
use wasm_bindgen::prelude::*;

fn floats(v: Vec<i32>) -> Vec<f32> {
    v.into_iter().map(|x| x as f32 / ONE as f32).collect()
}

fn q16(v: Vec<f32>) -> Vec<i32> {
    v.into_iter().map(|x| (x * ONE as f32) as i32).collect()
}

#[wasm_bindgen]
pub struct Game {
    inner: game::Game,
}

#[wasm_bindgen]
impl Game {
    #[allow(clippy::new_without_default)]
    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        Game {
            inner: game::Game::new(),
        }
    }

    pub fn frame(&mut self, now_ms: f64) {
        self.inner.frame((now_ms * 1000.0) as i64)
    }

    pub fn key(&mut self, code: &str, down: bool) {
        self.inner.key(code, down)
    }

    pub fn mouse(&mut self, dx: f64, dy: f64) {
        self.inner.mouse(dx as i32, dy as i32)
    }

    /// T58: every controller the browser reports, as flat lists: each one's
    /// slot, id and layout (1 standard), then all their buttons and axes in
    /// turn, with each one's count. The core picks the one it reads.
    #[allow(clippy::too_many_arguments)]
    pub fn pads(
        &mut self,
        slots: Vec<u32>,
        ids: Vec<String>,
        standard: Vec<u8>,
        buttons: Vec<u8>,
        button_counts: Vec<u32>,
        axes: Vec<f32>,
        axis_counts: Vec<u32>,
    ) {
        self.inner.pads_flat(
            slots,
            ids,
            standard.into_iter().map(|b| b != 0).collect(),
            buttons.into_iter().map(|b| b != 0).collect(),
            button_counts,
            q16(axes),
            axis_counts,
        )
    }

    /// T58: the slot the core reads (-1 for none), for the page's rumble.
    pub fn pad_slot(&self) -> i32 {
        self.inner.pad_slot()
    }

    pub fn act(&mut self, name: &str, value: &str) -> String {
        game::answer(self.inner.act(name, value))
    }

    pub fn ui(&self) -> String {
        self.inner.ui().to_string()
    }

    pub fn probe(&self) -> String {
        self.inner.probe().to_string()
    }

    pub fn events(&mut self) -> String {
        game::events_json(&self.inner.take_events())
    }

    pub fn render(&mut self) {
        self.inner.render()
    }

    pub fn scene(&self) -> Vec<i32> {
        self.inner.dynamic.0.clone()
    }

    pub fn scenery(&self) -> Vec<i32> {
        self.inner.scenery.0.clone()
    }

    pub fn scenery_version(&self) -> u32 {
        self.inner.scenery_version
    }

    pub fn draws(&self) -> Vec<u32> {
        self.inner.draws()
    }

    pub fn mats(&self) -> Vec<f32> {
        floats(self.inner.mats())
    }

    pub fn uniforms(&self) -> Vec<f32> {
        floats(self.inner.uniforms())
    }

    pub fn clear_color(&self) -> Vec<f32> {
        floats(self.inner.clear_color())
    }

    /// T36: the finisher's white flash (0 to 1) and black bars (0 to 1).
    pub fn cinema(&self) -> Vec<f32> {
        floats(self.inner.cinema())
    }
}

#[wasm_bindgen]
pub fn numbers() -> String {
    game::numbers()
}

#[wasm_bindgen]
pub fn mesh(id: u32) -> Vec<i32> {
    game::mesh(id)
}

#[wasm_bindgen]
pub fn noise(n: u32) -> Vec<f32> {
    floats(game::noise(n as usize))
}

/// One Q16 step as a float, so the page can scale the core's integers
/// without a number of its own.
#[wasm_bindgen]
pub fn unit() -> f32 {
    1.0 / ONE as f32
}
