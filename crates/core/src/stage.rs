//! T16: the stage round the fight, nearest first. Part 1 is the floor and
//! its edge: grass tufts on a jittered grid with a flower in some (the tuft
//! and its placement after CHUMWORLD's `scatter.rs`, MIT, Sam Gilson,
//! rewritten for instanced tufts), a gravel path across the floor, kerb
//! stones and rocks at the rim, and per setting railings and lamp posts on a
//! hill or a sea wall and the land behind on a spit. Every number is in
//! `data/stage.json`.

use std::sync::OnceLock;

use crate::fx::{self, ONE};
use crate::geom::{v3, Affine, V3};
use crate::mesh::Mesh;
use crate::model::{rgb255, STYLE_GLOW, STYLE_PLAIN, STYLE_SWAY};
use crate::render::{standing, Batch, LAYER_INKED, LAYER_PLAIN};
use crate::rng::Rng;
use crate::scene::{m, Backdrop};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct StageSpec {
    pub cell_cm: i32,
    pub tuft_pct: u32,
    pub tuft_cm: [i32; 2],
    pub tuft_wide_cm: [i32; 2],
    pub blade_mix_pct: i32,
    pub blade_shade_pct: i32,
    pub blades: Vec<[i32; 3]>,
    pub sink_m: i32,
    pub flower_in: u32,
    pub flowers: Vec<[i32; 3]>,
    pub path_cm: i32,
    pub path_lift_cm: i32,
    pub path_wave_m: i32,
    pub path: Vec<[i32; 3]>,
    pub path_light: [i32; 3],
    pub kerb: Vec<[i32; 3]>,
    pub kerb_cm: [i32; 3],
    pub rocks: i32,
    pub rock: Vec<[i32; 3]>,
    pub clear_m: i32,
    pub rail_every_cm: i32,
    pub rail_cm: i32,
    pub rail: [i32; 3],
    pub lamps: i32,
    pub lamp_cm: i32,
    pub lamp_glow: [i32; 3],
    pub wall: [i32; 3],
    pub land_m: [i32; 2],
    pub land_trees: i32,
    pub waves: Vec<WaveSpec>,
    pub tuft_bend_cm: i32,
    pub crown_bend_cm: i32,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WaveSpec {
    pub toward_deg: i32,
    pub length_m: i32,
    pub speed_cms: i32,
    pub amp_pct: i32,
}

/// One full turn in radians, Q16.
pub const TAU: i32 = 411_775;

/// Part 2: the wind's uniforms for a tick, after CHUMWORLD's `wind.rs`
/// (MIT, Sam Gilson): for each wave its direction (x, z), radians a metre
/// and share; then the four phases in radians, stepped `tick` times (a
/// binary angle wrapping each turn, so the phase never grows large).
pub fn wind(tick: u32) -> Vec<i32> {
    let s = spec();
    let mut out = Vec::new();
    let mut phases = Vec::new();
    for w in s.waves.iter().take(4) {
        let a = fx::deg(w.toward_deg);
        let len = w.length_m.max(1) as i64;
        out.extend_from_slice(&[
            -fx::sin(a),
            -fx::cos(a),
            (TAU as i64 / len) as i32,
            w.amp_pct * ONE / 100,
        ]);
        // speed / length turns a second, / 60 a tick, as a binary angle
        let step = (w.speed_cms as i64 * (1i64 << 32) / 100 / len / crate::ticks::TICKS_PER_SECOND) as u32;
        let phase = step.wrapping_mul(tick);
        phases.push(((phase >> 16) as i64 * TAU as i64 >> 16) as i32);
    }
    out.extend_from_slice(&phases);
    out
}

pub fn spec() -> &'static StageSpec {
    static S: OnceLock<StageSpec> = OnceLock::new();
    S.get_or_init(|| serde_json::from_str(include_str!("../../../data/stage.json")).expect("data/stage.json"))
}

fn cm(n: i32) -> i32 {
    n * ONE / 100
}

fn mix(a: [i32; 3], b: [i32; 3], pct: i32) -> [i32; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * pct / 100)
}

fn shade(c: [i32; 3], pct: i32) -> [i32; 3] {
    c.map(|v| (v * pct / 100).min(255))
}

fn pick(rng: &mut Rng, list: &[[i32; 3]]) -> [i32; 3] {
    list[rng.below(list.len() as u32) as usize]
}

/// Which way the city lies across the lake, a unit vector on the ground.
pub fn city_dir(b: &Backdrop) -> V3 {
    let a = fx::deg(b.city_deg);
    v3(fx::sin(a), 0, -fx::cos(a))
}

/// A spit (T16): a low headland into the lake, Gas Works style, with land
/// only behind it; otherwise a park on a hilltop.
pub fn is_spit(b: &Backdrop) -> bool {
    b.setting == "spit"
}

/// The path's middle line: across the floor at right angles to the city,
/// bending gently (a full wave in 60 m; angles are in turns). Returns how far `p` lies from it, sideways.
fn path_offset(b: &Backdrop, p: V3) -> i32 {
    let s = spec();
    let c = city_dir(b);
    let along = v3(-c.z, 0, c.x);
    let t = p.dot(along);
    let bend = fx::mul(fx::sin(fx::mul(t, ONE / 60)), m(s.path_wave_m));
    (p.dot(c) - bend).abs()
}

/// Part 1: the floor's grass, flowers and path, and its rim.
pub fn floor(b: &Backdrop, grass: bool, out: &mut Batch) {
    let s = spec();
    let mut rng = Rng::new(b.seed ^ 0x57a6e);
    let floor_r = m(b.floor_m);
    let grass_r = floor_r + m(2);
    let half_path = cm(s.path_cm) / 2;
    // the tufts: one chance a cell, jittered inside it
    let cell = cm(s.cell_cm);
    let n = grass_r / cell + 1;
    for j in -n..n {
        for i in -n..n {
            let x = i * cell + rng.below(cell as u32) as i32;
            let z = j * cell + rng.below(cell as u32) as i32;
            let take = rng.chance(s.tuft_pct, 100);
            let (tall_cm, wide_cm) = (
                rng.between(s.tuft_cm[0], s.tuft_cm[1]),
                rng.between(s.tuft_wide_cm[0], s.tuft_wide_cm[1]),
            );
            let yaw = rng.below(fx::TURN as u32) as i32;
            let blade = pick(&mut rng, &s.blades);
            let flower = rng.below(s.flower_in) == 0;
            let bloom = pick(&mut rng, &s.flowers);
            let p = v3(x, 0, z);
            let r = p.len_xz();
            if !grass || !take || r > grass_r || path_offset(b, p) < half_path + cm(20) {
                continue;
            }
            // over the rim's last metres a tuft sinks, it does not dither
            let sink = m(s.sink_m);
            let k = if r > grass_r - sink {
                fx::div(grass_r - r, sink)
            } else {
                ONE
            };
            let h = fx::mul(cm(tall_cm), k);
            if h < cm(4) {
                continue;
            }
            let c = shade(mix(b.grass, blade, s.blade_mix_pct), s.blade_shade_pct);
            let w = cm(wide_cm);
            let a = Affine::translate(p)
                .then(&Affine::rot_y(yaw))
                .then(&Affine::scale(v3(w, h, w)));
            out.push(LAYER_PLAIN, Mesh::Tuft, &a, rgb255(c), STYLE_SWAY);
            if flower && k == ONE {
                let top = h + cm(8);
                out.push(
                    LAYER_PLAIN,
                    Mesh::Cyl,
                    &standing(p, v3(cm(2), top, cm(2))),
                    rgb255(shade(c, 90)),
                    STYLE_PLAIN,
                );
                let head =
                    Affine::translate(p.add(v3(0, top, 0))).then(&Affine::scale(v3(cm(13), cm(10), cm(13))));
                out.push(LAYER_PLAIN, Mesh::Octa, &head, rgb255(bloom), STYLE_PLAIN);
            }
        }
    }
    path(b, out);
    rim(b, &mut rng, out);
}

/// The gravel path: slabs along its line, lifted clear of the floor.
fn path(b: &Backdrop, out: &mut Batch) {
    let s = spec();
    let c = city_dir(b);
    let along = v3(-c.z, 0, c.x);
    let reach = m(b.floor_m + 3);
    let step = cm(110);
    let lift = cm(s.path_lift_cm);
    let mut t = -reach;
    let mut k = 0;
    while t <= reach {
        let at = |t: i32| {
            let bend = fx::mul(fx::sin(fx::mul(t, ONE / 60)), m(s.path_wave_m));
            along.scale(t).add(c.scale(bend))
        };
        let (p, q) = (at(t), at(t + step));
        let dir = q.sub(p).norm();
        let lum = |c: [i32; 3]| c[0] * 3 + c[1] * 6 + c[2];
        let light = (lum(b.grass) * 100 / lum(s.path_light).max(1)).clamp(40, 100);
        let tone = shade(s.path[k % s.path.len()], light);
        let a = Affine::translate(v3(p.x, 0, p.z))
            .then(&Affine::looking(dir))
            .then(&Affine::scale(v3(cm(s.path_cm), lift * 2, step + cm(6))));
        out.push(LAYER_PLAIN, Mesh::Cube, &a, rgb255(tone), STYLE_PLAIN);
        t += step;
        k += 1;
    }
}

/// The rim: kerb stones, rocks among them, and the setting's own edge.
fn rim(b: &Backdrop, rng: &mut Rng, out: &mut Batch) {
    let s = spec();
    let edge = m(b.floor_m) + m(5) / 2;
    let half_path = cm(s.path_cm) / 2;
    let [kl, kh, kw] = s.kerb_cm;
    let count = (fx::mul(edge, fx::int(6) + ONE * 28 / 100) / cm(kl + 6)).max(12);
    for k in 0..count {
        let a = fx::TURN / count * k;
        let p = v3(fx::mul(fx::cos(a), edge), 0, fx::mul(fx::sin(a), edge));
        if path_offset(b, p) < half_path + cm(30) {
            continue;
        }
        let tangent = v3(-fx::sin(a), 0, fx::cos(a));
        let tone = s.kerb[k as usize % s.kerb.len()];
        let at = Affine::translate(p.add(v3(0, cm(kh) / 2 - cm(6), 0)))
            .then(&Affine::looking(tangent))
            .then(&Affine::scale(v3(cm(kw), cm(kh), cm(kl))));
        out.push(LAYER_PLAIN, Mesh::Cube, &at, rgb255(tone), STYLE_PLAIN);
    }
    let clear = m(s.clear_m);
    for _ in 0..s.rocks {
        let a = rng.below(fx::TURN as u32) as i32;
        let r = edge + cm(rng.between(-180, 40));
        let size = cm(rng.between(30, 110));
        let tone = pick(rng, &s.rock);
        let p = v3(fx::mul(fx::cos(a), r), 0, fx::mul(fx::sin(a), r));
        if r < clear || path_offset(b, p) < half_path + size {
            continue;
        }
        let at = Affine::translate(p.add(v3(0, size / 5, 0)))
            .then(&Affine::rot_y(a))
            .then(&Affine::scale(v3(size, size * 7 / 10, size * 85 / 100)));
        out.push(LAYER_INKED, Mesh::Facet, &at, rgb255(tone), STYLE_PLAIN);
    }
    if is_spit(b) {
        sea_wall(b, out);
    } else {
        railings(b, out);
    }
    lamps(b, out);
}

/// A hill's railing along the overlook toward the city: posts and two rails.
fn railings(b: &Backdrop, out: &mut Batch) {
    let s = spec();
    let r = m(b.floor_m) + m(2);
    let city = fx::deg(b.city_deg);
    let arc = fx::deg(b.city_arc_deg);
    let gap = fx::div(cm(s.rail_every_cm), r);
    let n = (2 * arc / gap).max(2);
    let colour = rgb255(s.rail);
    let half_path = cm(s.path_cm) / 2;
    let at = |a: i32| v3(fx::mul(fx::sin(a), r), 0, -fx::mul(fx::cos(a), r));
    for k in 0..=n {
        let a = city - arc + 2 * arc / n * k;
        let p = at(a);
        if path_offset(b, p) < half_path + cm(60) {
            continue;
        }
        out.push(
            LAYER_INKED,
            Mesh::Cube,
            &standing(p, v3(cm(12), cm(s.rail_cm), cm(12))),
            colour,
            STYLE_PLAIN,
        );
        if k == n {
            continue;
        }
        let q = at(a + 2 * arc / n);
        if path_offset(b, q) < half_path + cm(60) {
            continue;
        }
        let mid = v3((p.x + q.x) / 2, 0, (p.z + q.z) / 2);
        let dir = q.sub(p);
        for y in [s.rail_cm - 6, s.rail_cm / 2] {
            let rail = Affine::translate(mid.add(v3(0, cm(y), 0)))
                .then(&Affine::looking(dir.norm()))
                .then(&Affine::scale(v3(cm(6), cm(6), dir.len())));
            out.push(LAYER_PLAIN, Mesh::Cube, &rail, colour, STYLE_PLAIN);
        }
    }
}

/// Lamp posts round the rim, their lamps in the glow style.
fn lamps(b: &Backdrop, out: &mut Batch) {
    let s = spec();
    let r = m(b.floor_m) + m(1);
    let half_path = cm(s.path_cm) / 2;
    for k in 0..s.lamps {
        let a = fx::TURN / s.lamps * k + fx::TURN / (s.lamps * 2);
        let p = v3(fx::mul(fx::cos(a), r), 0, fx::mul(fx::sin(a), r));
        if path_offset(b, p) < half_path + cm(80) {
            continue;
        }
        let h = cm(s.lamp_cm);
        out.push(
            LAYER_INKED,
            Mesh::FacetCyl,
            &standing(p, v3(cm(14), h, cm(14))),
            rgb255(s.rail),
            STYLE_PLAIN,
        );
        out.push(
            LAYER_INKED,
            Mesh::Cube,
            &standing(p.add(v3(0, h, 0)), v3(cm(34), cm(10), cm(34))),
            rgb255(s.rail),
            STYLE_PLAIN,
        );
        let lamp =
            Affine::translate(p.add(v3(0, h - cm(14), 0))).then(&Affine::scale(v3(cm(30), cm(30), cm(30))));
        out.push(LAYER_PLAIN, Mesh::Sphere, &lamp, rgb255(s.lamp_glow), STYLE_GLOW);
    }
}

/// A spit's edge: a stone wall from just under the grass down to the water.
fn sea_wall(b: &Backdrop, out: &mut Batch) {
    let s = spec();
    let r = m(b.floor_m) + m(3) + cm(60);
    let drop = m(b.drop_m);
    let top = -cm(6);
    let a = Affine::translate(v3(0, (top - drop - m(1)) / 2, 0)).then(&Affine::scale(v3(
        r * 2,
        top + drop + m(1),
        r * 2,
    )));
    out.push(LAYER_INKED, Mesh::FacetCyl, &a, rgb255(s.wall), STYLE_PLAIN);
}

/// A spit's land behind it, away from the city: a long low bank of ground
/// to the far shore, and trees along it. Returns the tree spots for
/// `scene::backdrop` to plant.
pub fn land(b: &Backdrop, rng: &mut Rng, out: &mut Batch) -> Vec<V3> {
    let s = spec();
    let back = city_dir(b).neg();
    let side = v3(-back.z, 0, back.x);
    let drop = m(b.drop_m);
    let [wide, long] = s.land_m;
    let mid = back.scale(m(long / 2 + b.floor_m));
    let a = Affine::translate(v3(mid.x, -drop / 2 - cm(40), mid.z))
        .then(&Affine::looking(back))
        .then(&Affine::scale(v3(m(wide), drop + m(1) / 5, m(long))));
    out.push(LAYER_PLAIN, Mesh::Cube, &a, rgb255(b.hill), STYLE_PLAIN);
    let mut spots = Vec::new();
    for _ in 0..s.land_trees {
        let t = m(b.floor_m + 8) + m(rng.between(0, long / 2));
        let w = m(rng.between(-wide / 2 + 3, wide / 2 - 3));
        spots.push(back.scale(t).add(side.scale(w)).add(v3(0, -cm(30), 0)));
    }
    spots
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T16 part 2: the first wave heads 60°, is 46 m long, moves 520 cm a
    /// second at 42%. By hand: direction (−sin 60°, −cos 60°) = (−0.866,
    /// −0.5); 2π / 46 = 0.13659 radians a metre; share 0.42. Its phase
    /// starts at 0, and after 60 ticks (one second) has moved 5.2 / 46 =
    /// 0.11304 of a turn, 0.71027 radians. Far on (a million ticks) it
    /// has wrapped and stays under a turn.
    #[test]
    fn the_wind_waves_move_on_each_tick() {
        let w0 = wind(0);
        assert_eq!(w0.len(), 4 * 4 + 4);
        let near = |got: i32, want: f64| (got as f64 / 65536.0 - want).abs() < 0.002;
        assert!(near(w0[0], -0.866) && near(w0[1], -0.5), "{} {}", w0[0], w0[1]);
        assert!(near(w0[2], 0.13659), "{}", w0[2]);
        assert!(near(w0[3], 0.42));
        assert_eq!(&w0[16..], &[0, 0, 0, 0]);
        let w60 = wind(60);
        assert!(near(w60[16], 0.71027), "{}", w60[16]);
        for &p in &wind(1_000_000)[16..] {
            assert!((0..TAU).contains(&p), "{p}");
        }
    }
}
