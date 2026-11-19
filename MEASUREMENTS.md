# Measurements

Stage 4, recorded by the agent before building and again at handoff. `B2 Require step-by-step justification`.

The state measured rather than recalled, so later changes can be compared with it. A probe prints numbers and asserts loose bounds at most; record its output here with the command that produced it.

| What | Command | Result | When |
| --- | --- | --- | --- |
| Toolchain | `rustc --version; wasm-bindgen --version` | | |
| Core tests | `./scripts/count-tests.sh` | | |
| Full check | `./scripts/check.sh` | | |
| WebAssembly size | printed by `./scripts/build.sh` | | |
| Breaks caught | `python3 scripts/break_tests.py` | | |

## Not measured

Devices, browsers and conditions no measurement here covers.

## T16: the stage's cost (2026-11-19)

`.venv/bin/python tools/frame_time.py N`: Arena N's fight in headless Chromium with SwiftShader (software WebGL, drawn at half size as `data/display.json` says), 1280 x 720, mean and 90th percentile over 120 frames.

| Build | Shapes in the backdrop | Arena 1 | Arena 9 |
| --- | --- | --- | --- |
| before T16 | about 300 | 17.6 ms (p90 16.8) | 20.4 ms (p90 33.4) |
| part 1, grass 0.8 m cells | 2,601 | 50.0 ms (p90 66.6) | 57.5 ms (p90 66.7) |
| part 1, grass 1.1 m cells | 1,827 | 40.6 ms (p90 50.1) | not run |
| part 1, no grass on a software renderer | about 550 | 22.7 ms (p90 33.4) | 30.6 ms (p90 33.4) |

The budget tests (`scene.rs`) hold the backdrop under 650 shapes without grass and under 2000 with it. A GPU was not measured here; the grass is drawn on any renderer the page does not name as software.

After part 3 (water and froth), same measure:

| Build | Shapes without grass | Arena 1 | Arena 9 |
| --- | --- | --- | --- |
| part 3, everything on the software path | 812 | 28.7 ms (p90 33.4) | 36.7 ms (p90 50.0) |
| part 3, no drifting foam or collar on the software path | 672 | 25.5 ms (p90 33.4) | 33.6 ms (p90 50.0) |

Budget tests now: under 750 shapes without grass, under 2300 with it.

After part 4 (the outer ring): the full stage is 2,644 shapes on a hill (budget now under 3000); the software path keeps the old skyline, 26.5 ms in Arena 1 (p90 33.4) and 33.9 ms in Arena 9 (p90 50.0).

