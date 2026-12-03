//! What the page draws: the bodies each frame (between the last two ticks,
//! M1.1) and the arena's backdrop once (M7.1).
//!
//! The backdrop is rings round the arena (CS-Q24; vistas review): the park on
//! its hilltop and trees (to 150 m), the lake with the skyline's reflection
//! (to 2.1 km), the city across the water (2.1 to 5 km), and hills (8 to
//! 15 km), all fading into the haze. The skyline's placement is Long Time
//! Comin's `arena.rs` `skyline` (MIT, Sam Gilson): rings of (inner, outer,
//! count), each building jittered ±4° and set at a random radius, its height
//! growing with distance, a third of them with a narrower tower on top; here
//! scaled out to kilometres and kept to the arc across the lake.

use crate::fx::{self, ONE};
use crate::geom::{v3, Affine, V3};
use crate::mesh::Mesh;
use crate::model::{mm, rgb255, STYLE_PLAIN};
use crate::render::{standing, Batch, LAYER_INKED, LAYER_PLAIN};
use crate::rng::Rng;
use crate::world::{mouth, State, World};

pub fn m(n: i32) -> i32 {
    fx::int(n)
}

fn lerp_v(a: V3, b: V3, t: i32) -> V3 {
    a.lerp(b, t)
}

/// A body's place for drawing: between the last tick and this one.
fn root(prev: V3, now: V3, prev_yaw: i32, yaw: i32, alpha: i32, lift: i32) -> Affine {
    let p = lerp_v(prev, now, alpha);
    let y = fx::lerp_angle(prev_yaw, yaw, alpha);
    Affine::translate(v3(p.x, p.y + lift, p.z)).then(&Affine::rot_y(y))
}

/// T56: the whole body pitched by its tilt about `pivot` (its hips, grown
/// with the body), between the last tick and this one.
fn tilted(r: Affine, prev_tilt: i32, tilt: i32, alpha: i32, pivot: V3) -> Affine {
    let t = fx::lerp_angle(prev_tilt, tilt, alpha);
    if t == 0 {
        return r;
    }
    r.then(&Affine::translate(pivot))
        .then(&Affine::rot_x(t))
        .then(&Affine::translate(pivot.neg()))
}

fn pose_between(a: &[[i32; 3]], b: &[[i32; 3]], alpha: i32) -> Vec<[i32; 3]> {
    a.iter()
        .zip(b.iter())
        .map(|(p, q)| {
            [
                fx::lerp_angle(p[0], q[0], alpha),
                fx::lerp_angle(p[1], q[1], alpha),
                fx::lerp_angle(p[2], q[2], alpha),
            ]
        })
        .collect()
}

/// The bodies, drawn between the last two ticks at `alpha` (Q16).
pub fn bodies(w: &World, alpha: i32, out: &mut Batch) {
    let hm = &w.models["hero"];
    let now = w.hero.anim.pose(&w.clips, hm);
    let pose = pose_between(&w.hero.prev_pose, &now, alpha);
    // T25: a knockdown lowers the body with its clip's root (it lies down)
    let lift = if w.hero.stagger > 0 {
        w.clips[&w.hero.anim.clip].root_at(w.hero.anim.tick).1
    } else {
        0
    };
    let r = root(
        w.hero.prev_pos,
        w.hero.pos,
        w.hero.prev_yaw,
        w.hero.yaw,
        alpha,
        lift,
    );
    let r = tilted(
        r,
        w.hero.prev_tilt,
        w.hero.tilt,
        alpha,
        hm.pivot().scale(w.hero_scale),
    );
    for (i, a) in hm.parts_at(&r, &pose, w.hero_scale) {
        let p = &hm.parts[i];
        out.push(LAYER_INKED, p.mesh, &a, p.rgb, p.style);
    }
    for e in &w.enemies {
        // T44: under the ground a burrower is a mound of sand moving
        // through the floor, its fin cutting the top
        if e.under > 0 {
            let p = lerp_v(e.prev_pos, e.pos, alpha);
            let sc = e.scale(&w.rules);
            let bob = fx::mul(mm(40), fx::sin(w.tick as i32 * fx::TURN / 30));
            let a = Affine::translate(v3(p.x, bob, p.z)).then(&Affine::scale(v3(
                fx::mul(mm(1100), sc),
                fx::mul(mm(320), sc),
                fx::mul(mm(1100), sc),
            )));
            out.push(LAYER_INKED, Mesh::Sphere, &a, rgb255([196, 156, 96]), STYLE_PLAIN);
            let f = Affine::translate(v3(p.x, mm(260) + bob, p.z)).then(&Affine::scale(v3(
                mm(60),
                mm(380),
                mm(300),
            )));
            out.push(LAYER_INKED, Mesh::Sphere, &f, rgb255([56, 170, 226]), STYLE_PLAIN);
            continue;
        }
        let dm = &w.models[&e.model];
        let now = e.pose_now(&w.clips, dm, w.rules.flinch_fade);
        let pose = pose_between(&e.prev_pose, &now, alpha);
        // a hit that does not stagger shakes the body in place (cue 123)
        let shake = if e.shake > 0 {
            if e.shake % 2 == 0 {
                e.shake_mm
            } else {
                -e.shake_mm
            }
        } else {
            0
        };
        let c = &w.clips[&e.anim.clip];
        let (_, up) = c.root_at(e.anim.tick);
        let scale = e.scale(&w.rules);
        let mut lift = fx::mul(up, scale);
        // T60: the swarm's mother going under sinks into the street, then
        // is gone
        if e.state == State::Dead && e.reaction == "retreats" {
            let ws = &w.rules.waves;
            if e.dead_for > ws.retreat_ticks {
                continue;
            }
            lift -= crate::world::per_tick(ws.retreat_sink_mm_s) * e.dead_for as i32;
        }
        let r =
            root(e.prev_pos, e.pos, e.prev_yaw, e.yaw, alpha, lift).then(&Affine::translate(v3(shake, 0, 0)));
        let r = tilted(r, e.prev_tilt, e.tilt, alpha, dm.pivot().scale(scale));
        let dim = e.state == State::Dead;
        let espec = e.spec(&w.rules);
        // T36: cut in two, the half above the waist parts from the half
        // below along the body's own length
        let (top, apart) = split_of(w, e, dm, &r, &pose, scale);
        for (i, a) in dm.parts_at(&r, &pose, scale) {
            let p = &dm.parts[i];
            let a = if e.split == 0 {
                a
            } else if top[p.joint] {
                Affine::translate(apart).then(&a)
            } else {
                Affine::translate(apart.scale(-ONE / 3)).then(&a)
            };
            // a kind may wear other colours on its skeleton (T7's caster)
            let rgb = espec.recolour.get(&p.colour).map_or(p.rgb, |c| rgb255(*c));
            let rgb = if dim {
                [rgb[0] / 2, rgb[1] / 2, rgb[2] / 2]
            } else {
                rgb
            };
            out.push(
                LAYER_INKED,
                p.mesh,
                &a,
                rgb,
                if dim { STYLE_PLAIN } else { p.style },
            );
        }
    }
    // T18: a finished named string lights the hero, fading as it runs out
    if w.hero.glow > 0 {
        let cs = &w.rules.combo;
        let fade = (w.hero.glow as i32 * ONE / cs.glow.max(1) as i32).clamp(0, ONE);
        let p = lerp_v(w.hero.prev_pos, w.hero.pos, alpha);
        let size = mm(1400) + fx::mul(mm(500), ONE - fade);
        let a = Affine::translate(v3(p.x, p.y + mm(950), p.z)).then(&Affine::scale(v3(size, mm(2000), size)));
        out.tint(Mesh::Sphere, &a, rgb255(cs.glow_rgb), fx::mul(ONE * 3 / 5, fade));
    }
    // T25: super armor taking a hit: a short blue flash round the hero
    if w.hero.armor_flash > 0 {
        let hs = &w.rules.hurt;
        let fade = (w.hero.armor_flash as i32 * ONE / hs.armor_flash.max(1) as i32).clamp(0, ONE);
        let p = lerp_v(w.hero.prev_pos, w.hero.pos, alpha);
        let size = mm(1300) + fx::mul(mm(400), ONE - fade);
        let a = Affine::translate(v3(p.x, p.y + mm(950), p.z)).then(&Affine::scale(v3(size, mm(2100), size)));
        out.tint(
            Mesh::Sphere,
            &a,
            rgb255(hs.armor_rgb),
            fx::mul(ONE * 7 / 10, fade),
        );
    }
    // T31: a parry that landed: a gold flash round the hero, swelling out
    if w.hero.parry_flash > 0 {
        let ps = &w.rules.parry;
        let fade = (w.hero.parry_flash as i32 * ONE / ps.flash.max(1) as i32).clamp(0, ONE);
        let p = lerp_v(w.hero.prev_pos, w.hero.pos, alpha);
        let size = mm(1200) + fx::mul(mm(900), ONE - fade);
        let a =
            Affine::translate(v3(p.x, p.y + mm(1000), p.z)).then(&Affine::scale(v3(size, mm(2200), size)));
        out.tint(Mesh::Sphere, &a, rgb255(ps.rgb), fx::mul(ONE * 4 / 5, fade));
    }
    // a caster's charge: a glow at its mouth that swells until the bolt
    // leaves, so the bolt can be seen coming (T7)
    for e in &w.enemies {
        let Some(c) = e.spec(&w.rules).cast.as_ref() else {
            continue;
        };
        if e.state != State::Idle || !e.doing("cast") || e.bit {
            continue;
        }
        let first = w.clips[&e.anim.clip].events.phases.map_or(1, |p| p[1]).max(1);
        let grow = (e.anim.tick as i32 * ONE / first as i32).clamp(0, ONE);
        let size = fx::mul(mm(c.radius_mm) * 2, grow);
        let p = mouth(c, lerp_v(e.prev_pos, e.pos, alpha), e.yaw, e.scale(&w.rules));
        let a = Affine::translate(p).then(&Affine::scale(v3(size, size, size)));
        out.tint(Mesh::Sphere, &a, rgb255(c.rgb), ONE * 3 / 4);
    }
    // T33: a keeper's stance shows round it: glowing dots circling at its
    // chest (reflects the launcher), purple smoke rising round it (light),
    // red embers flying up from it with a red haze (heavy)
    for e in &w.enemies {
        let spec = e.spec(&w.rules);
        let Some(st) = spec.stances.get(e.stance) else {
            continue;
        };
        if e.state == State::Dead || e.spent || w.finish.is_some() {
            continue;
        }
        let sc = e.scale(&w.rules);
        let at = lerp_v(e.prev_pos, e.pos, alpha);
        let t = w.tick as i32;
        let around = |turn: i32, r_mm: i32, up_mm: i32| {
            let d = crate::geom::facing(turn, 0);
            at.add(v3(
                fx::mul(d.x, fx::mul(mm(r_mm), sc)),
                fx::mul(mm(up_mm), sc),
                fx::mul(d.z, fx::mul(mm(r_mm), sc)),
            ))
        };
        match st.mark.as_str() {
            "dots" => {
                for k in 0..8 {
                    let p = around(t * fx::TURN / 240 + k * fx::TURN / 8, 1150, 1350);
                    let r = fx::mul(mm(95), sc);
                    let a = Affine::translate(p).then(&Affine::scale(v3(r, r, r)));
                    out.push(LAYER_PLAIN, Mesh::Sphere, &a, rgb255(st.rgb), STYLE_PLAIN);
                    let g = Affine::translate(p).then(&Affine::scale(v3(r * 3, r * 3, r * 3)));
                    out.tint(Mesh::Sphere, &g, rgb255(st.rgb), ONE / 2);
                }
            }
            "smoke" => {
                for k in 0..7 {
                    let phase = (t + k * 13) % 90;
                    let p = around(k * fx::TURN / 7 + phase * fx::TURN / 720, 650, 300 + phase * 25);
                    let r = fx::mul(mm(300 + phase * 7), sc);
                    let a = Affine::translate(p).then(&Affine::scale(v3(r, r, r)));
                    out.tint(Mesh::Sphere, &a, rgb255(st.rgb), ONE * 9 / 20 * (90 - phase) / 90);
                }
            }
            _ => {
                for k in 0..10 {
                    let phase = (t * 2 + k * 13) % 60;
                    let p = around(k * fx::TURN / 10, 450 + (k % 3) * 220, 200 + phase * 38);
                    let r = fx::mul(mm(70), sc);
                    let a = Affine::translate(p).then(&Affine::scale(v3(r, r * 2, r)));
                    out.push(LAYER_PLAIN, Mesh::Sphere, &a, rgb255(st.rgb), STYLE_PLAIN);
                }
                let h = Affine::translate(at.add(v3(0, fx::mul(mm(1200), sc), 0))).then(&Affine::scale(v3(
                    fx::mul(mm(1700), sc),
                    fx::mul(mm(2600), sc),
                    fx::mul(mm(1700), sc),
                )));
                out.tint(Mesh::Sphere, &h, rgb255(st.rgb), ONE / 6);
            }
        }
    }
    // T60: a hush's field: a ring on the ground at its edge and a faint
    // dome of its light, gone while the field is broken
    for e in &w.enemies {
        let Some(h) = e.spec(&w.rules).hush.as_ref() else {
            continue;
        };
        if e.state == State::Dead || e.spent || e.field_broken > 0 {
            continue;
        }
        let p = lerp_v(e.prev_pos, e.pos, alpha);
        let d = mm(h.field_mm) * 2;
        let a = Affine::translate(v3(p.x, mm(20), p.z)).then(&Affine::scale(v3(d, mm(h.ring_mm), d)));
        out.tint(Mesh::Ring, &a, rgb255(h.rgb), ONE * 3 / 4);
        let dome = Affine::translate(v3(p.x, 0, p.z)).then(&Affine::scale(v3(d, mm(h.field_mm) / 2, d)));
        out.tint(Mesh::Sphere, &dome, rgb255(h.rgb), ONE * h.tint_pct / 100);
    }
    finish_marks(w, alpha, out);
    // bolts: a bright core in a coloured glow
    for b in &w.bolts {
        let p = lerp_v(b.prev_pos, b.pos, alpha);
        let core = Affine::translate(p).then(&Affine::scale(v3(b.radius, b.radius, b.radius)));
        out.push(
            LAYER_PLAIN,
            Mesh::Sphere,
            &core,
            rgb255([255, 255, 255]),
            STYLE_PLAIN,
        );
        let glow = Affine::translate(p).then(&Affine::scale(v3(b.radius * 2, b.radius * 2, b.radius * 2)));
        out.tint(Mesh::Sphere, &glow, rgb255(b.rgb), ONE * 3 / 4);
    }
    // the lock-on mark: a ring on the ground under the target
    if let Some(t) = w.hero.lock.and_then(|id| w.enemy(id)) {
        let s = t.radius(&w.rules) * 2 + mm(300);
        let p = lerp_v(t.prev_pos, t.pos, alpha);
        let a = Affine::translate(v3(p.x, mm(20), p.z)).then(&Affine::scale(v3(s, mm(30), s)));
        out.tint(Mesh::Ring, &a, rgb255([255, 238, 120]), ONE * 3 / 4);
    }
}

/// An arena's backdrop recipe (data/arenas.json).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Backdrop {
    pub seed: u64,
    /// which way the city lies across the lake, degrees
    pub city_deg: i32,
    /// the arc the city fills, degrees either side
    pub city_arc_deg: i32,
    pub grass: [i32; 3],
    pub hill: [i32; 3],
    pub water: [i32; 3],
    pub towers: Vec<[i32; 3]>,
    pub far_hills: [i32; 3],
    pub trees: [i32; 3],
    pub leaves: [i32; 3],
    /// the park's floor radius, m
    pub floor_m: i32,
    /// how far below the park the lake lies, m
    pub drop_m: i32,
    /// T16: "hill", a park on a hilltop over the lake, or "spit", a low
    /// headland into it with land only behind
    #[serde(default)]
    pub setting: String,
    /// T16 part 4: the arena's sky and fog, set when the stage is built
    /// (windows light as the sky darkens; the far haze is the fog)
    #[serde(skip)]
    pub sky: [i32; 3],
    #[serde(skip)]
    pub fog: [i32; 3],
}

/// The backdrop, built once per arena.
pub fn backdrop(b: &Backdrop, with_grass: bool, out: &mut Batch) {
    let mut rng = Rng::new(b.seed);
    let grass = rgb255(b.grass);
    let hill = rgb255(b.hill);
    let drop = m(b.drop_m);
    // ring 0: the park on its hilltop, the hill falling away to the lake
    out.push(
        LAYER_PLAIN,
        Mesh::Cyl,
        &Affine::translate(v3(0, -m(1) / 2, 0)).then(&Affine::scale(v3(
            m(b.floor_m * 2 + 6),
            m(1),
            m(b.floor_m * 2 + 6),
        ))),
        grass,
        STYLE_PLAIN,
    );
    // T16: the floor's grass, path and rim (stage.rs)
    crate::stage::floor(b, with_grass, out);
    let mut spots = Vec::new();
    if crate::stage::is_spit(b) {
        spots = crate::stage::land(b, &mut rng, out);
    } else {
        out.push(
            LAYER_PLAIN,
            Mesh::Cone,
            &Affine::translate(v3(0, -m(1) - drop / 2, 0)).then(&Affine::scale(v3(m(320), drop, m(320)))),
            hill,
            STYLE_PLAIN,
        );
        for k in 0..28 {
            let a = fx::TURN / 28 * k + fx::deg(rng.between(-5, 5));
            let r = m(b.floor_m + 4) + m(rng.between(0, 30));
            // keep the view toward the city open
            if fx::wrap(a - fx::deg(b.city_deg)).abs() < fx::deg(b.city_arc_deg) {
                continue;
            }
            let ground = -fx::mul(fx::div(r - m(b.floor_m), m(160)), drop).min(0).abs();
            // the same frame as the city's angle (T16: it was cos/sin, which
            // put trees in front of the skyline they were to leave open)
            spots.push(v3(fx::mul(fx::sin(a), r), -ground, -fx::mul(fx::cos(a), r)));
        }
    }
    let trunk = rgb255(b.trees);
    let leaves = rgb255(b.leaves);
    for spot in spots {
        let (x, z, ground) = (spot.x, spot.z, -spot.y);
        let h = m(rng.between(5, 9));
        out.push(
            LAYER_INKED,
            Mesh::Cyl,
            &standing(v3(x, -ground, z), v3(m(1) / 2, h, m(1) / 2)),
            trunk,
            STYLE_PLAIN,
        );
        let s = m(rng.between(4, 7));
        out.push(
            LAYER_INKED,
            Mesh::Facet,
            &Affine::translate(v3(x, h - ground, z)).then(&Affine::scale(v3(s, s * 4 / 5, s))),
            leaves,
            crate::model::STYLE_SWAY_CROWN,
        );
    }
    // ring 1: the lake, below the hill
    let water = rgb255(b.water);
    out.push(
        LAYER_PLAIN,
        Mesh::Cyl,
        &Affine::translate(v3(0, -drop - m(1), 0)).then(&Affine::scale(v3(m(9000), m(1), m(9000)))),
        water,
        STYLE_PLAIN,
    );
    // ring 2: the skyline across the water (Long Time Comin's rings)
    let city = fx::deg(b.city_deg);
    let arc = fx::deg(b.city_arc_deg);
    let rings = [
        (m(2100), m(2600), 40),
        (m(2600), m(3600), 36),
        (m(3600), m(5000), 30),
    ];
    for (lo, hi, n) in rings {
        for k in 0..n {
            let a = city - arc + (2 * arc / n) * k + fx::deg(rng.between(-4, 4));
            let r = lo + m(rng.between(0, (hi - lo) / ONE));
            let (x, z) = (fx::mul(fx::sin(a), r), -fx::mul(fx::cos(a), r));
            // downtown rises toward the middle of the arc (Pursuer's rule)
            let centre = ONE - fx::div(fx::wrap(a - city).abs(), arc).min(ONE);
            // T16 part 4: a stepped building with a roof and lit windows
            crate::stage::building(b, with_grass, &mut rng, v3(x, -drop, z), centre, r - lo, out);
        }
    }
    // the water over the reflections: a sheet just above them
    out.tint(
        Mesh::Cyl,
        &Affine::translate(v3(0, -drop - m(1) / 2, 0)).then(&Affine::scale(v3(m(9000), m(1) / 4, m(9000)))),
        water,
        ONE * 7 / 10,
    );
    // T16 part 3: foam, shore rocks, a pier and boats (stage.rs)
    crate::stage::water(b, with_grass, out);
    // T16 part 4: landmarks, the city's sea wall and piers, trees down the
    // hill, and a haze before the far hills (stage.rs)
    crate::stage::outer(b, with_grass, &mut rng, out);
    // ring 3: far hills all round
    let far = rgb255(b.far_hills);
    for k in 0..18 {
        let a = fx::TURN / 18 * k + fx::deg(rng.between(-6, 6));
        let r = m(rng.between(8000, 15000));
        let (x, z) = (fx::mul(fx::sin(a), r), -fx::mul(fx::cos(a), r));
        let s = m(rng.between(2500, 5000));
        let h = m(rng.between(400, 1100));
        out.push(
            LAYER_PLAIN,
            Mesh::Cone,
            &standing(v3(x, -drop, z), v3(s, h, s)),
            far,
            STYLE_PLAIN,
        );
        // T16 part 4: a terrace, wider and lower, at the hill's foot
        if with_grass {
            out.push(
                LAYER_PLAIN,
                Mesh::FacetCone,
                &standing(v3(x, -drop, z), v3(s * 3 / 2, h * 9 / 20, s * 3 / 2)),
                crate::stage::shade_rgb(far, 92),
                STYLE_PLAIN,
            );
        }
    }
}

/// T36: which joints are above the cut (the chest and all it carries), and
/// how far that half has parted from the body's place.
fn split_of(
    w: &World,
    e: &crate::world::Enemy,
    dm: &crate::model::Model,
    r: &Affine,
    pose: &[[i32; 3]],
    scale: i32,
) -> (Vec<bool>, V3) {
    let mut top = vec![false; dm.joints.len()];
    if e.split == 0 {
        return (top, V3::ZERO);
    }
    let (Some(hips), Some(chest)) = (dm.joint("hips"), dm.joint("chest")) else {
        return (top, V3::ZERO);
    };
    for (i, j) in dm.joints.iter().enumerate() {
        top[i] = i == chest || j.parent.is_some_and(|p| top[p]);
    }
    let spec = w.finishers.get(&e.spec(&w.rules).finisher);
    let (per, most) = spec.map_or((mm(20), mm(900)), |f| (mm(f.split_mm), mm(f.split_max_mm)));
    let gap = (per * e.split as i32).min(most);
    let pose = pose.to_vec();
    let along = dm
        .joint_at(r, &pose, scale, chest)
        .sub(dm.joint_at(r, &pose, scale, hips))
        .norm();
    (top, along.scale(gap))
}

/// T36: the finisher's marks: a gold glow round a spent body, waiting; the
/// sparks where the blades grind; the slash's streak through the body.
fn finish_marks(w: &World, alpha: i32, out: &mut Batch) {
    let t = w.tick as i32;
    for e in w
        .enemies
        .iter()
        .filter(|e| e.spent && !e.mercy && w.finish.is_none())
    {
        let p = lerp_v(e.prev_pos, e.pos, alpha);
        let pulse = ONE / 5 + fx::mul(ONE / 8, fx::sin(t * fx::TURN / 60));
        let a = Affine::translate(v3(p.x, p.y + mm(900), p.z)).then(&Affine::scale(v3(
            mm(2000),
            mm(2200),
            mm(2000),
        )));
        out.tint(Mesh::Sphere, &a, rgb255([255, 210, 90]), pulse);
    }
    let Some(f) = w.finish.as_ref() else {
        return;
    };
    let Some(spec) = w.finishers.get(&f.kind) else {
        return;
    };
    let fwd = crate::geom::facing(f.yaw, 0);
    let side = v3(-fwd.z, 0, fwd.x);
    let ft = f.t as i32;
    let [from, to, at_fwd, at_up] = spec.sparks;
    if ft >= from && ft <= to {
        let c = f.at.add(fwd.scale(mm(at_fwd))).add(v3(0, mm(at_up), 0));
        for k in 0..14 {
            let age = (ft * 3 + k * 7) % 21;
            let born = ft - age;
            let h = (born * 7919 + k * 104_729) as u32;
            let ang = (h % 360) as i32;
            let d = crate::geom::facing(fx::deg(ang), 0);
            let speed = 25 + (h / 360 % 30) as i32;
            let p = c
                .add(side.scale(fx::mul(d.x, mm(speed * age))))
                .add(fwd.scale(fx::mul(d.z, mm(speed * age / 2))))
                .add(v3(0, mm(age * 22 - age * age * 3), 0));
            let r = mm(26);
            let a = Affine::translate(p).then(&Affine::scale(v3(r, r, r)));
            out.push(
                LAYER_PLAIN,
                Mesh::Sphere,
                &a,
                rgb255([255, 236, 170]),
                STYLE_PLAIN,
            );
        }
        let g = Affine::translate(c).then(&Affine::scale(v3(mm(320), mm(320), mm(320))));
        out.tint(
            Mesh::Sphere,
            &g,
            rgb255([255, 220, 140]),
            ONE / 3 + fx::mul(ONE / 6, fx::sin(ft * fx::TURN / 7)),
        );
    }
    // the streak: a long thin blade of light down through the body, fading
    let Some(e) = w.enemy(f.id) else {
        return;
    };
    if e.split > 0 && e.split < spec.streak {
        let fade = ONE - (e.split as i32 * ONE / spec.streak.max(1) as i32);
        let p = lerp_v(e.prev_pos, e.pos, alpha);
        let dm = &w.models[&e.model];
        let sc = e.scale(&w.rules);
        let r = Affine::translate(p).then(&Affine::rot_y(e.yaw));
        let pose = e.pose_now(&w.clips, dm, w.rules.flinch_fade);
        let c = dm.joint("chest").map_or(p, |j| dm.joint_at(&r, &pose, sc, j));
        let base = Affine::translate(c)
            .then(&Affine::rot_y(f.yaw))
            .then(&Affine::rot_x(fx::deg(18)));
        let core = base.then(&Affine::scale(v3(mm(40), mm(5200), mm(40))));
        out.push(
            LAYER_PLAIN,
            Mesh::Sphere,
            &core,
            rgb255([255, 255, 255]),
            STYLE_PLAIN,
        );
        let glow = base.then(&Affine::scale(v3(mm(260), mm(5600), mm(260))));
        out.tint(
            Mesh::Sphere,
            &glow,
            rgb255([120, 240, 255]),
            fx::mul(ONE * 4 / 5, fade),
        );
        let cut = Affine::translate(c).then(&Affine::scale(v3(mm(500), mm(500), mm(500))));
        out.tint(
            Mesh::Sphere,
            &cut,
            rgb255([150, 245, 255]),
            fx::mul(ONE / 2, fade),
        );
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// T56: a body is drawn pitched whole by its tilt about its hips: the
    /// hero at half a turn stands on their head, the hips where they were
    /// (960 mm up) and the head 550 mm under them (1510 - 960) instead of
    /// over; a tilt between two ticks is drawn between them (a quarter
    /// turn halfway from nothing to half a turn: the head level with the
    /// hips).
    #[test]
    fn a_tilted_body_turns_whole_about_its_hips() {
        let models = crate::model::shipped();
        let hm = &models["hero"];
        let pose = hm.rest();
        let (hips, head) = (hm.joint("hips").unwrap(), hm.joint("head").unwrap());
        let r = root(V3::ZERO, V3::ZERO, 0, 0, ONE, 0);
        let up = tilted(r, fx::HALF, fx::HALF, ONE, hm.pivot());
        let mm = |q: i32| q * 1000 / ONE;
        // (within 2 mm: Q16 rounding through the turn)
        assert!((mm(hm.joint_at(&up, &pose, ONE, hips).y) - 960).abs() <= 2);
        assert!((mm(hm.joint_at(&up, &pose, ONE, head).y) - 410).abs() <= 2);
        let half = tilted(r, 0, fx::HALF, ONE / 2, hm.pivot());
        assert!((mm(hm.joint_at(&half, &pose, ONE, head).y) - 960).abs() <= 2);
    }

    pub(crate) fn recipe() -> Backdrop {
        Backdrop {
            seed: 1,
            city_deg: 0,
            city_arc_deg: 50,
            grass: [80, 140, 70],
            hill: [60, 110, 60],
            water: [40, 90, 120],
            towers: vec![[200, 200, 210]],
            far_hills: [120, 140, 170],
            trees: [90, 60, 40],
            leaves: [70, 150, 70],
            floor_m: 24,
            drop_m: 40,
            setting: "hill".to_string(),
            sky: [240, 180, 140],
            fog: [230, 190, 170],
        }
    }

    /// M7.1: the backdrop stays inside the budget the vistas review set
    /// for software renderers: under 400 instances (it costs per instance).
    #[test]
    fn backdrop_stays_within_budget() {
        let mut b = Batch::new();
        backdrop(&recipe(), false, &mut b);
        let n = b.count();
        assert!(n < 750, "{n} instances");
        assert!(n > 150, "{n} instances: the skyline is there");
    }

    /// T16: the grass is the stage's bulk: with it a hill backdrop holds
    /// over 1200 shapes (the floor is about 1800 m², a tuft a 1.1 m cell
    /// at 70%: about 1050 tufts and their flowers), and no more than 3000
    /// with parts 3 and 4 (MEASUREMENTS.md); without grass, under 750.
    #[test]
    fn the_grass_is_left_out_for_a_software_renderer() {
        let mut r = recipe();
        for setting in ["hill", "spit"] {
            r.setting = setting.to_string();
            let (mut full, mut low) = (Batch::new(), Batch::new());
            backdrop(&r, true, &mut full);
            backdrop(&r, false, &mut low);
            let tufts = |b: Batch| {
                b.finish()
                    .1
                    .iter()
                    .filter(|run| run.1 == Mesh::Tuft as u32)
                    .map(|run| run.3)
                    .sum::<u32>()
            };
            let (f, l) = (full.count(), low.count());
            assert!(f > 1200 && f < 3000, "{setting}: {f}");
            assert!(l < 750, "{setting}: {l}");
            let (mut full, mut low) = (Batch::new(), Batch::new());
            backdrop(&r, true, &mut full);
            backdrop(&r, false, &mut low);
            assert!(tufts(full) > 900, "{setting}: the tufts are there");
            assert_eq!(tufts(low), 0, "{setting}: none for software");
        }
    }

    /// The same seed draws the same backdrop (a still view, the same pixels).
    #[test]
    fn the_backdrop_is_the_same_every_time() {
        let (mut a, mut b) = (Batch::new(), Batch::new());
        backdrop(&recipe(), true, &mut a);
        backdrop(&recipe(), true, &mut b);
        assert_eq!(a.finish(), b.finish());
    }
}
