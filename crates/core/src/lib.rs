//! chum_core: every rule of CHUM MAY CRY (built as Chum and Slash). No input or output.
//!
//! Builder requirement: this crate performs no input or output. It takes
//! values and returns values, so `cargo test` reaches every rule without a
//! browser. `tests/boundary.rs` enforces that, along with the dependency
//! allowlist and the reference ban on floats, hash maps and clocks.
//!
//! `fx`, `geom`, `mesh` and `render` are ported from Protection of the
//! Spheres (MIT, Sam Gilson; LICENSES.md); `rng` and `ticks` from Builder's
//! realtime kit.

pub mod api;
pub mod clip;
pub mod fx;
pub mod game;
pub mod geom;
pub mod glossary;
pub mod mesh;
pub mod model;
pub mod page;
pub mod pilot;
pub mod render;
pub mod rng;
pub mod save;
pub mod scene;
pub mod stage;
pub mod story;
pub mod style;
pub mod ticks;
pub mod tutorial;
pub mod world;
