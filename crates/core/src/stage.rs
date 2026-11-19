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
    pub foam: [i32; 3],
    pub foam_pct: i32,
    pub collar_flecks: i32,
    pub collar_cm: [i32; 2],
    pub shore_rocks: i32,
    pub drift_flecks: i32,
    pub fleck_life: u32,
    pub pier: [i32; 3],
    pub pier_m: [i32; 2],
    pub boats: i32,
    pub hull: Vec<[i32; 3]>,
    pub cabin: [i32; 3],
    pub tier_pct: [i32; 2],
    pub window_bands: i32,
    pub lamp: [i32; 3],
    pub dusk_light: [i32; 2],
    pub lit_pct: i32,
    pub crane: [i32; 3],
    pub city_wall: [i32; 3],
    pub piers: i32,
    pub hill_trees: i32,
    pub haze_m: i32,
    pub haze_pct: i32,
    pub haze_tall_m: i32,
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
        phases.push((((phase >> 16) as i64 * TAU as i64) >> 16) as i32);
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

/// Part 3: where ground meets the water, on the ground's own plan: the
/// spit's sea wall, or the hill's foot (the hill cone at the lake's top).
/// Returns the shore's radius and the water's top.
pub fn shore(b: &Backdrop) -> (i32, i32) {
    let drop = m(b.drop_m);
    // the lake's top (scene.rs: a slab 1 m thick centred 1 m under the drop)
    let top = -drop - m(1) / 2;
    if is_spit(b) {
        (m(b.floor_m) + m(3) + cm(60), top)
    } else {
        // the cone is 320 m across at its foot, 1 m under the drop, and
        // narrows over `drop`: at the water's top it is a hair narrower
        let r = m(160) - fx::mul(m(160), fx::div(m(1) / 2, drop.max(m(1))));
        (r, top)
    }
}

/// A flat fleck of foam on the water, a little above its top: a card laid
/// flat. (See-through shapes draw grouped by mesh, so a fleck must be a
/// mesh drawn after the lake's sheet, a cylinder: as the ground quad it was
/// drawn first and the sheet washed over it.)
fn fleck(out: &mut Batch, at: V3, yaw: i32, long: i32, wide: i32, alpha: i32) {
    let s = spec();
    let a = Affine::translate(at)
        .then(&Affine::rot_y(yaw))
        .then(&Affine::rot_x(fx::TURN / 4))
        .then(&Affine::scale(v3(long, wide, ONE)));
    out.tint(Mesh::Card, &a, rgb255(s.foam), alpha);
}

/// Part 3, built with the backdrop: the foam collar, shore rocks with pale
/// skirts, a pier and boats.
pub fn water(b: &Backdrop, detail: bool, out: &mut Batch) {
    let s = spec();
    let mut rng = Rng::new(b.seed ^ 0xf0a3);
    let (r, top) = shore(b);
    // well above the lake's see-through sheet (its top is 12.5 cm over the
    // water's): the depth buffer, spread over kilometres, cannot keep 20 cm
    // apart at 30 m, and the foam lost to the water
    let lift = cm(50);
    let alpha = s.foam_pct * ONE / 100;
    // the collar: broken flecks along the waterline, with gaps between
    // (left out on a software renderer: it shows only from the edge)
    let n = if detail { s.collar_flecks.max(1) } else { 0 };
    let scale = if is_spit(b) { 2 } else { 4 };
    for k in 0..n {
        let a = fx::TURN / n * k + rng.below((fx::TURN / n / 2) as u32) as i32;
        let long = cm(rng.between(s.collar_cm[0], s.collar_cm[1])) * scale;
        let off = cm(rng.between(10, 260)) * scale;
        let p = v3(
            fx::mul(fx::sin(a), r + off),
            top + lift,
            -fx::mul(fx::cos(a), r + off),
        );
        fleck(out, p, -a, long, long * 3 / 5, alpha);
    }
    // rocks at the waterline, each with a pale skirt a little wider
    for _ in 0..s.shore_rocks {
        let a = rng.below(fx::TURN as u32) as i32;
        let size = cm(rng.between(60, 180)) * scale;
        let p = v3(fx::mul(fx::sin(a), r + size), top, -fx::mul(fx::cos(a), r + size));
        let tone = pick(&mut rng, &s.rock);
        let at = Affine::translate(p)
            .then(&Affine::rot_y(a))
            .then(&Affine::scale(v3(size, size * 6 / 10, size * 8 / 10)));
        out.push(LAYER_INKED, Mesh::Facet, &at, rgb255(tone), STYLE_PLAIN);
        let skirt = Affine::translate(p.add(v3(0, lift, 0))).then(&Affine::scale(v3(
            size * 15 / 10,
            cm(1),
            size * 13 / 10,
        )));
        out.tint(Mesh::Cyl, &skirt, rgb255(s.foam), alpha * 3 / 4);
    }
    // a pier from the shore, square to it, beside the city's line
    let c = fx::deg(b.city_deg) + fx::deg(b.city_arc_deg) + fx::deg(10);
    let out_dir = v3(fx::sin(c), 0, -fx::cos(c));
    let [wide_m, long_m] = s.pier_m;
    let foot = out_dir.scale(r - m(2));
    let deck = top + m(1);
    let mid = foot.add(out_dir.scale(m(long_m) / 2));
    let plank = Affine::translate(v3(mid.x, deck, mid.z))
        .then(&Affine::looking(out_dir))
        .then(&Affine::scale(v3(m(wide_m), cm(20), m(long_m))));
    out.push(LAYER_INKED, Mesh::Cube, &plank, rgb255(s.pier), STYLE_PLAIN);
    let side = v3(-out_dir.z, 0, out_dir.x);
    let mut t = m(2);
    while t < m(long_m) {
        for sgn in [-1, 1] {
            let p = foot.add(out_dir.scale(t)).add(side.scale(m(wide_m) / 2 * sgn));
            out.push(
                LAYER_PLAIN,
                Mesh::Cyl,
                &standing(v3(p.x, top - m(1), p.z), v3(cm(30), m(2), cm(30))),
                rgb255(shade(s.pier, 80)),
                STYLE_PLAIN,
            );
            fleck(out, v3(p.x, top + lift, p.z), c, cm(90), cm(50), alpha * 2 / 3);
        }
        t += m(5);
    }
    // boats out on the lake toward the city, each with a short wake
    let city = fx::deg(b.city_deg);
    let arc = fx::deg(b.city_arc_deg);
    for _ in 0..s.boats {
        let a = city - arc + rng.below((2 * arc).max(1) as u32) as i32;
        let d = m(rng.between(60, 320));
        let p = v3(fx::mul(fx::sin(a), d), top, -fx::mul(fx::cos(a), d));
        let yaw = rng.below(fx::TURN as u32) as i32;
        let len = m(rng.between(12, 30));
        let hull = pick(&mut rng, &s.hull);
        let body = Affine::translate(p.add(v3(0, cm(40), 0)))
            .then(&Affine::rot_y(yaw))
            .then(&Affine::scale(v3(len * 2 / 5, len / 6, len)));
        out.push(LAYER_INKED, Mesh::Wedge, &body, rgb255(hull), STYLE_PLAIN);
        let cabin = Affine::translate(p.add(v3(0, len / 6 + cm(40), 0)))
            .then(&Affine::rot_y(yaw))
            .then(&Affine::scale(v3(len / 4, len / 7, len / 3)));
        out.push(LAYER_INKED, Mesh::Cube, &cabin, rgb255(s.cabin), STYLE_PLAIN);
        // the wake trails from the stern (the wedge's full end, +z)
        let back = Affine::rot_y(yaw).apply_dir(v3(0, 0, ONE));
        for w in 1..5 {
            let q = p.add(back.scale(len / 2 + len * w / 3));
            fleck(
                out,
                v3(q.x, top + lift, q.z),
                yaw,
                len * 2 / 5 + len * w / 8,
                len / 3,
                alpha * (5 - w) / 5,
            );
        }
    }
}

/// Part 3, each frame: flecks drifting near the shore. Each lives
/// `fleck_life` ticks from a start spread over its life, swelling in and
/// out along a sine so it never pops, then comes back elsewhere: its place
/// is seeded by its number and how many lives it has lived.
pub fn drift(b: &Backdrop, tick: u32, out: &mut Batch) {
    let s = spec();
    let (r, top) = shore(b);
    let life = s.fleck_life.max(2);
    let scale = if is_spit(b) { 2 } else { 4 };
    for k in 0..s.drift_flecks.max(0) as u32 {
        let start = k * life / s.drift_flecks.max(1) as u32;
        let age = tick.wrapping_add(start);
        let lives = age / life;
        let at = age % life;
        let mut rng = Rng::new(b.seed ^ ((k as u64) << 32) ^ lives as u64 ^ 0xd21f7);
        let a = rng.below(fx::TURN as u32) as i32;
        // out where the fight's camera sees water: from inside the floor its
        // edge hides the first 14 m or so past the wall (R16.4)
        let off = cm(rng.between(600, 4000)) * scale / 2;
        let p = v3(
            fx::mul(fx::sin(a), r + off),
            top + cm(50),
            -fx::mul(fx::cos(a), r + off),
        );
        // swell: sin over half a turn across the life, 0 to 1 to 0
        let swell = fx::sin(fx::div(at as i32, life as i32) / 2);
        if swell <= 0 {
            continue;
        }
        let size = fx::mul(cm(rng.between(40, 120)) * scale, swell);
        fleck(out, p, a, size, size / 2, fx::mul(s.foam_pct * ONE / 100, swell));
    }
}

/// `shade` for a colour already in Q16 (the scene's `Rgb`).
pub fn shade_rgb(c: crate::render::Rgb, pct: i32) -> crate::render::Rgb {
    c.map(|v| v * pct / 100)
}

/// Part 4: how dark the arena's sky is, 0 (day) to 100 (night).
pub fn dusk(b: &Backdrop) -> i32 {
    let s = spec();
    let light = (b.sky[0] * 3 + b.sky[1] * 6 + b.sky[2]) / 10;
    let [day, night] = s.dusk_light;
    ((day - light) * 100 / (day - night).max(1)).clamp(0, 100)
}

/// Part 4: one building of the skyline at `foot` (on the lake's level):
/// `centre` (0 to ONE) is how near the middle of the city's arc it stands,
/// `deep` how far into its ring. On the full stage it steps back in tiers,
/// takes a roof and window bands; a software renderer gets the old block
/// with a narrower tower on a third (Long Time Comin's rule).
pub fn building(
    b: &Backdrop,
    detail: bool,
    rng: &mut Rng,
    foot: V3,
    centre: i32,
    deep: i32,
    out: &mut Batch,
) {
    let s = spec();
    let w = m(rng.between(25, 60));
    let d = m(rng.between(25, 60));
    let h = m(rng.between(30, 90)) + fx::mul(centre, m(rng.between(60, 200))) + deep / 12;
    let tone = b.towers[rng.below(b.towers.len().max(1) as u32) as usize];
    let c = rgb255(tone);
    out.push(
        LAYER_PLAIN,
        Mesh::Cube,
        &standing(foot, v3(w, h, d)),
        c,
        STYLE_PLAIN,
    );
    // its reflection in the lake, darker, upside down
    out.push(
        LAYER_PLAIN,
        Mesh::Cube,
        &standing(foot.sub(v3(0, h, 0)), v3(w, h, d)),
        shade_rgb(c, 55),
        STYLE_PLAIN,
    );
    if !detail {
        if rng.chance(30, 100) {
            let extra = m(rng.between(20, 80));
            out.push(
                LAYER_PLAIN,
                Mesh::Cube,
                &standing(foot.add(v3(0, h, 0)), v3(w * 6 / 10, extra, d * 6 / 10)),
                shade_rgb(c, 90),
                STYLE_PLAIN,
            );
        }
        return;
    }
    // tiers stepping back, more on the taller buildings
    let tiers = if h > m(200) {
        2
    } else if h > m(110) {
        1
    } else {
        0
    };
    let (mut top, mut tw, mut td) = (h, w, d);
    for t in 0..tiers {
        let pct = s.tier_pct[t];
        let th = h * rng.between(22, 38) / 100;
        tw = w * pct / 100;
        td = d * pct / 100;
        out.push(
            LAYER_PLAIN,
            Mesh::Cube,
            &standing(foot.add(v3(0, top, 0)), v3(tw, th, td)),
            shade_rgb(c, 96 - 4 * t as i32),
            STYLE_PLAIN,
        );
        top += th;
    }
    // a roof: flat, a wedge, a spire or a dome
    let roof_at = foot.add(v3(0, top, 0));
    match rng.below(4) {
        1 => out.push(
            LAYER_PLAIN,
            Mesh::Wedge,
            &standing(roof_at, v3(tw, m(rng.between(8, 18)), td)),
            shade_rgb(c, 80),
            STYLE_PLAIN,
        ),
        2 => out.push(
            LAYER_PLAIN,
            Mesh::FacetCone,
            &standing(roof_at, v3(tw / 3, m(rng.between(20, 60)), td / 3)),
            shade_rgb(c, 85),
            STYLE_PLAIN,
        ),
        3 => {
            let r = tw.min(td) * 8 / 10;
            out.push(
                LAYER_PLAIN,
                Mesh::Facet,
                &Affine::translate(roof_at).then(&Affine::scale(v3(r, r * 7 / 10, r))),
                shade_rgb(c, 88),
                STYLE_PLAIN,
            )
        }
        _ => {}
    }
    // window bands round the base: the wall's own colour by day, lamp
    // light as the sky darkens, glowing past lit_pct
    let k = dusk(b);
    let band = rgb255(mix(shade(tone, 82), s.lamp, k));
    let style = if k >= s.lit_pct { STYLE_GLOW } else { STYLE_PLAIN };
    let bands = s.window_bands.max(0);
    for n in 0..bands {
        let y = h * (n + 1) / (bands + 1);
        let at = Affine::translate(foot.add(v3(0, y, 0))).then(&Affine::scale(v3(w + m(1), m(2), d + m(1))));
        out.push(LAYER_PLAIN, Mesh::Cube, &at, band, style);
    }
}

/// Part 4: the rest of the outer ring. Always: a needle tower, two cranes
/// and a dome by the city's shore, its sea wall, and a haze in the fog's
/// colour before the far hills. On the full stage too: piers off the wall
/// and a second band of trees down the hill.
pub fn outer(b: &Backdrop, detail: bool, rng: &mut Rng, out: &mut Batch) {
    let s = spec();
    let drop = m(b.drop_m);
    let water = -drop - m(1) / 2;
    let city = fx::deg(b.city_deg);
    let arc = fx::deg(b.city_arc_deg);
    let at = |a: i32, r: i32, y: i32| v3(fx::mul(fx::sin(a), r), y, -fx::mul(fx::cos(a), r));
    let k = dusk(b);
    let lit = |c: [i32; 3]| rgb255(mix(c, s.lamp, k));
    let lit_style = if k >= s.lit_pct { STYLE_GLOW } else { STYLE_PLAIN };
    let towers = b.towers.first().copied().unwrap_or([200, 200, 210]);
    // the needle: a shaft, a pod near the top, a spire
    let p = at(city - arc / 3, m(2250), water);
    out.push(
        LAYER_PLAIN,
        Mesh::FacetCyl,
        &standing(p, v3(m(9), m(300), m(9))),
        rgb255(shade(towers, 90)),
        STYLE_PLAIN,
    );
    let pod = Affine::translate(p.add(v3(0, m(250), 0))).then(&Affine::scale(v3(m(44), m(16), m(44))));
    out.push(LAYER_PLAIN, Mesh::Facet, &pod, lit(shade(towers, 96)), lit_style);
    out.push(
        LAYER_PLAIN,
        Mesh::FacetCone,
        &standing(p.add(v3(0, m(300), 0)), v3(m(4), m(70), m(4))),
        rgb255(shade(towers, 80)),
        STYLE_PLAIN,
    );
    // two cranes on the shore: a mast, a jib and its counterweight
    for (n, off) in [(0, arc / 2), (1, arc * 2 / 3)] {
        let a = city + off * if n == 0 { 1 } else { -1 };
        let p = at(a, m(2090), water);
        let mast = m(70 + 15 * n);
        out.push(
            LAYER_PLAIN,
            Mesh::Cube,
            &standing(p, v3(m(3), mast, m(3))),
            rgb255(s.crane),
            STYLE_PLAIN,
        );
        let jib = Affine::translate(p.add(v3(0, mast, 0)))
            .then(&Affine::rot_y(a + fx::deg(70 + 40 * n)))
            .then(&Affine::translate(v3(m(18), 0, 0)))
            .then(&Affine::scale(v3(m(56), m(3), m(3))));
        out.push(LAYER_PLAIN, Mesh::Cube, &jib, rgb255(s.crane), STYLE_PLAIN);
    }
    // a dome on a drum
    let p = at(city + arc / 4, m(2300), water);
    out.push(
        LAYER_PLAIN,
        Mesh::FacetCyl,
        &standing(p, v3(m(130), m(26), m(130))),
        rgb255(shade(towers, 92)),
        STYLE_PLAIN,
    );
    let dome = Affine::translate(p.add(v3(0, m(26), 0))).then(&Affine::scale(v3(m(124), m(90), m(124))));
    out.push(
        LAYER_PLAIN,
        Mesh::Facet,
        &dome,
        rgb255(shade(towers, 104)),
        STYLE_PLAIN,
    );
    // the city's sea wall along its waterline, in segments
    let n = 30;
    let span = 2 * (arc + fx::deg(8));
    let r = m(2050);
    let seg = fx::mul(fx::mul(span, TAU), r) / n + m(2);
    for q in 0..n {
        let a = city - arc - fx::deg(8) + span * (2 * q + 1) / (2 * n);
        let p = at(a, r, water - m(2));
        let tangent = v3(fx::cos(a), 0, fx::sin(a));
        let wall = Affine::translate(p.add(v3(0, m(4), 0)))
            .then(&Affine::looking(tangent))
            .then(&Affine::scale(v3(m(6), m(8), seg)));
        out.push(LAYER_PLAIN, Mesh::Cube, &wall, rgb255(s.city_wall), STYLE_PLAIN);
    }
    // a haze in the fog's colour before the far hills
    // as tall as the far hills, so its top edge sits at their crests and
    // not across the sky
    let haze = Affine::translate(v3(0, water + m(s.haze_tall_m / 2), 0)).then(&Affine::scale(v3(
        m(s.haze_m * 2),
        m(s.haze_tall_m),
        m(s.haze_m * 2),
    )));
    out.tint(Mesh::Ring, &haze, rgb255(b.fog), s.haze_pct * ONE / 100);
    if !detail {
        return;
    }
    // piers off the wall toward the park
    for q in 0..s.piers {
        let a = city - arc + 2 * arc * (2 * q + 1) / (2 * s.piers.max(1));
        let len = m(rng.between(40, 110));
        let p = at(a, r - len / 2, water + m(1));
        let inward = v3(fx::sin(a), 0, -fx::cos(a));
        let pier = Affine::translate(p)
            .then(&Affine::looking(inward))
            .then(&Affine::scale(v3(m(10), m(2), len)));
        out.push(LAYER_PLAIN, Mesh::Cube, &pier, rgb255(s.city_wall), STYLE_PLAIN);
    }
    // a second band of trees down the hill, off the city's line
    if !is_spit(b) {
        let trunk = rgb255(b.trees);
        let leaves = rgb255(shade(b.leaves, 90));
        for _ in 0..s.hill_trees {
            let a = rng.below(fx::TURN as u32) as i32;
            if fx::wrap(a - city).abs() < arc {
                continue;
            }
            let r = m(b.floor_m + rng.between(40, 140));
            // on the hill cone: its apex 1 m down, falling `drop` over 160 m
            let ground = m(1) + fx::mul(fx::div(r, m(160)), drop);
            let p = at(a, r, -ground);
            let h = m(rng.between(4, 8));
            out.push(
                LAYER_PLAIN,
                Mesh::Cyl,
                &standing(p, v3(m(1) / 2, h, m(1) / 2)),
                trunk,
                STYLE_PLAIN,
            );
            let c = m(rng.between(4, 7));
            let crown = Affine::translate(p.add(v3(0, h, 0))).then(&Affine::scale(v3(c, c * 4 / 5, c)));
            out.push(
                LAYER_PLAIN,
                Mesh::Facet,
                &crown,
                leaves,
                crate::model::STYLE_SWAY_CROWN,
            );
        }
    }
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
        // the hand values in Q16 (× 65 536), within 131 (0.002)
        let near = |got: i32, want: i32| (got - want).abs() <= 131;
        assert!(
            near(w0[0], -56_756) && near(w0[1], -32_768),
            "{} {}",
            w0[0],
            w0[1]
        );
        assert!(near(w0[2], 8_952), "{}", w0[2]);
        assert!(near(w0[3], 27_525));
        assert_eq!(&w0[16..], &[0, 0, 0, 0]);
        let w60 = wind(60);
        assert!(near(w60[16], 46_549), "{}", w60[16]);
        for &p in &wind(1_000_000)[16..] {
            assert!((0..TAU).contains(&p), "{p}");
        }
    }

    fn spit() -> Backdrop {
        let mut r = crate::scene::tests::recipe();
        r.setting = "spit".into();
        r.drop_m = 1;
        r
    }

    /// The foam's y values in a batch (its flat cards, Mesh::Card).
    fn foam(b: Batch) -> Vec<(i32, i32)> {
        let (v, runs) = b.finish();
        let mut out = Vec::new();
        for run in runs.iter().filter(|r| r.1 == Mesh::Card as u32) {
            let o = run.2 as usize / 4;
            for k in 0..run.3 as usize {
                let at = o + k * crate::render::INSTANCE_VALUES;
                out.push((v[at + 7], v[at + 15]));
            }
        }
        out
    }

    /// T16 part 3: on a spit 1 m above the lake, the water's top is 1.5 m
    /// down (the lake's slab is 1 m thick, centred 2 m down) and its
    /// see-through sheet's top 1.375 m down; every fleck of foam lies 0.5 m
    /// over the water, at -1.0 m, clear of the sheet. The collar has its
    /// 90 flecks, and the boats each trail four.
    #[test]
    fn the_foam_lies_on_the_water_clear_of_its_sheet() {
        let r = spit();
        assert_eq!(shore(&r).1, -(ONE * 3 / 2));
        let mut b = Batch::new();
        water(&r, true, &mut b);
        let f = foam(b);
        assert!(f.len() >= 90 + 4 * 10, "{}", f.len());
        for (y, _) in f {
            assert_eq!(y, -ONE, "a fleck at {y}");
        }
    }

    /// T16 part 4: the sky's lightness is (3 r + 6 g + b) / 10; dusk is 0
    /// at 150 or lighter and 100 at 70 or darker. Arena 1's sky (246, 176,
    /// 140): (738 + 1056 + 140) / 10 = 193, so 0. A night sky (60, 48,
    /// 96): (180 + 288 + 96) / 10 = 56, so 100. Halfway, lightness 110:
    /// (150 - 110) × 100 / 80 = 50.
    #[test]
    fn dusk_follows_the_sky() {
        let mut r = crate::scene::tests::recipe();
        r.sky = [246, 176, 140];
        assert_eq!(dusk(&r), 0);
        r.sky = [60, 48, 96];
        assert_eq!(dusk(&r), 100);
        r.sky = [110, 110, 110];
        assert_eq!(dusk(&r), 50);
    }

    /// The glowing boxes a backdrop draws (lamps, lit windows, the pod).
    fn glowing(b: Batch) -> usize {
        let (v, runs) = b.finish();
        let mut n = 0;
        for run in runs.iter().filter(|r| r.0 != crate::render::LAYER_TINT) {
            let o = run.2 as usize / 4;
            for k in 0..run.3 as usize {
                n += (v[o + k * crate::render::INSTANCE_VALUES + 15] == fx::int(STYLE_GLOW)) as usize;
            }
        }
        n
    }

    /// T16 part 4: by night the window bands and the needle's pod glow; by
    /// day only the park's lamps do; and a software renderer's skyline has
    /// no bands, roofs or tiers (its old blocks): fewer shapes.
    #[test]
    fn the_city_lights_up_at_night() {
        let mut r = crate::scene::tests::recipe();
        r.sky = [246, 176, 140];
        let mut day = Batch::new();
        crate::scene::backdrop(&r, true, &mut day);
        r.sky = [60, 48, 96];
        let mut night = Batch::new();
        crate::scene::backdrop(&r, true, &mut night);
        let lamps = spec().lamps as usize;
        let (d, n) = (glowing(day), glowing(night));
        assert!(d <= lamps, "by day only the lamps glow: {d}");
        // 106 buildings, three bands each, and the pod
        assert!(n >= lamps + 106 * 3 + 1, "by night: {n}");
        let mut low = Batch::new();
        crate::scene::backdrop(&r, false, &mut low);
        assert!(glowing(low) <= lamps + 1, "the software skyline has no bands");
    }

    /// T16 part 3: the drifting flecks live 240 ticks each, started evenly
    /// through it, and swell in and out: at tick 0 the first is just born
    /// (no size, not drawn) and the rest are, so 69 of 70 show, none more
    /// opaque than the foam's 70%; at tick 120 the first is at its full
    /// opacity, 70%.
    #[test]
    fn drifting_foam_swells_in_and_out() {
        let r = spit();
        let mut b = Batch::new();
        drift(&r, 0, &mut b);
        let f = foam(b);
        assert_eq!(f.len(), 69);
        let most = ONE * 70 / 100;
        assert!(f.iter().all(|&(_, a)| a > 0 && a <= most));
        let mut b = Batch::new();
        drift(&r, 120, &mut b);
        let f = foam(b);
        assert!(
            f.iter().any(|&(_, a)| (a - most).abs() <= 2),
            "one at its fullest"
        );
    }
}
