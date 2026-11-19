# Licences

Every file in this repository that is not code written for it: its source, its author, its terms. The code is under the repository's licence.

## Assets

| Path | Source | Terms |
| --- | --- | --- |
| `web/art/` | drawn by `tools/art/art.py` from TikZ in this repository | this repository's licence |
| `web/music/theme.mp3` | "Ba-Da-Ba" by 2 Mello, a label release; recorded from YouTube (kP-_CGyM9Yk) with Sam's YouTube-to-MP3 converter on 2026-11-19, the 38 s of adverts before it cut (T27) | Sam's answer to CS-Q27: "I have permission to use for non monetized usage". Not this repository's licence: only for the game while it is not monetized |
| `web/art/splash.webp`, `web/art/splash-still.webp` | Sam Gilson's website (`static/img/tiles/chum-may-cry-hero.webp`, `-hero-still.webp`, made by its `tools/splash/chum-may-cry/`: Chumbles from Long Time Comin's model and frames of this game) | Sam Gilson's own; used at his request (T24) |

## Vendored code

| Path | Project and version | Author | Licence | Checksum |
| --- | --- | --- | --- | --- |

## Code taken from other repositories

| From | What | Licence |
| --- | --- | --- |
| Protection of the Spheres (github.com/sgilson7/pots), Sam Gilson | `crates/core/src/fx.rs`, `geom.rs`, `mesh.rs`, `render.rs`; `web/gl.js`; `data/shaders/scene.vert`, `scene.frag` (stripes added); the shim's pattern; `numbers()` and `uniforms()` | MIT |
| Vagrancy (github.com/sgilson7/vagrancy), Sam Gilson | `crates/core/src/pilot.rs`: `Cond`/`Rule`, the decision loop, node numbering, trace, xorshift64*; the tree data format (`data/pilots.json`) | MIT (on GitHub; the local folder has no LICENSE file) |
| Chumworld Arena (github.com/sgilson7/chumworld-arena), Sam Gilson | the camera knock's ring to zero (`world.rs` `ring`, `RING_PCT`, `QUIET`, `KNOCK_MAX`) and its test sequence | granted under MIT by its author, CS-Q22 (DECISIONS.md), as the repository carries no licence |
| CHUMWORLD (Sam Gilson) | the grass blade (`mesh.rs` `push_blade`, after `scatter.rs` `blade_lit`: three faces, a top four fifths as wide and cut on a slant, normals turned to the sky) and the tufts' jittered grid, colour mix and sinking at the edge (`stage.rs` `floor`), rewritten for instanced tufts; the wind's four travelling waves, their data and the phase step as a wrapping binary angle (`stage.rs` `wind`, after `wind.rs`), bent in `scene.vert` | MIT |
| Long Time Comin' (github.com/sgilson7/long-time-comin), Sam Gilson | the skyline rings' placement rule (`scene.rs` `backdrop`, after `arena.rs` `skyline`) | MIT |
| Choomstar (github.com/sgilson7/choomstar), Sam Gilson | the missions screen's layout, rewritten: three columns (a map of stops, the list with number, name, kind and mark, a briefing), the picked entry's left rule, the medal letter beside each entry (`web/style.css` T14 block, `web/app.js` `drawStory`, `game.rs` `story`, after its `web/style.css` and `chart.rs`) | the person's own project; credited per CS-17 |
| Builder's realtime kit | `crates/core/src/rng.rs`, `ticks.rs`, `sqrt` and `length` in `fx.rs`; the pointer-lock fallback in `web/app.js` | Builder's licence |
| Ape Race (Peter), read only | the idea of a WebGL file that takes every size from the core, already carried by Protection of the Spheres' `gl.js`; T16's foam ideas (foam as flat shapes not a shader, broken flecks with gaps at a waterline, pale skirts round rocks, drifting flecks that swell in and out), written fresh in `stage.rs`; nothing copied | no licence: idea credited, not copied |

A file with no licence, a likeness, a recording or any third-party picture is a worklist row in `SECOND-ORDER.md` for the person to decide, and stays out of git until they do.
