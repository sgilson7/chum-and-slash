# Check times

One row per run of ./scripts/quick-check.sh, newest last. A quick check skips relative to the newest passing `check` row.

| When | Commit | Check | Steps (s) | Total (s) | Result |
| --- | --- | --- | --- | --- | --- |
| 2026-11-18 16:54 | 97c50a4+ | quick | fmt=0.1 clippy=1.1 core=5.9 build=2.5 wasm=0.3 notebook=0.0 | 10.0 | FAIL at notebook |
| 2026-11-18 16:54 | 97c50a4+ | quick | fmt=0.1 clippy=0.1 core=0.4 build=0.2 wasm=0.3 notebook=0.1 context=0.2 journal=0.1 | 1.5 | FAIL at journal |
| 2026-11-18 17:15 | 903b107+ | quick | fmt=0.1 clippy=1.5 core=6.5 build=2.7 wasm=0.3 notebook=0.1 context=0.2 journal=0.1 browser=44.3 | 55.9 | pass |
| 2026-11-18 17:27 | 7e1c206+ | quick | fmt=0.1 clippy=1.0 | 1.2 | FAIL at clippy |
| 2026-11-18 17:28 | 7e1c206+ | quick | fmt=0.1 clippy=1.7 core=10.3 build=2.6 wasm=0.3 browser=43.0 | 58.0 | pass |
| 2026-11-18 22:31 | debbc3f+ | quick | fmt=0.1 clippy=2.4 | 2.6 | FAIL at clippy |
| 2026-11-18 22:32 | debbc3f+ | quick | fmt=0.1 clippy=2.0 core=11.9 build=2.6 wasm=0.4 browser=44.1 | 61.1 | pass |
| 2026-11-18 22:41 | debbc3f+ | quick | fmt=0.1 clippy=2.3 core=12.4 build=2.6 wasm=0.4 browser=42.8 | 60.6 | pass |
| 2026-11-19 07:28 | bad06b1+ | quick | fmt=0.2 | 0.2 | FAIL at fmt |
| 2026-11-19 07:28 | bad06b1+ | quick | fmt=0.1 clippy=2.5 core=10.8 build=3.1 wasm=0.4 art=0.2 notebook=0.0 | 17.1 | FAIL at notebook |
| 2026-11-19 07:29 | bad06b1+ | quick | fmt=0.1 clippy=0.1 core=0.9 build=0.2 wasm=0.4 art=0.2 notebook=0.1 context=0.2 journal=0.1 browser=43.8 | 46.1 | pass |
| 2026-11-19 08:00 | 7b885bc+ | quick | fmt=0.3 clippy=3.5 core=14.5 build=3.4 wasm=0.4 browser=45.6 | 67.6 | pass |
| 2026-11-19 09:38 | 32615f2+ | quick | fmt=0.1 | 0.1 | FAIL at fmt |
| 2026-11-19 09:39 | 32615f2+ | quick | fmt=0.1 clippy=3.1 core=14.4 build=3.0 wasm=0.4 notebook=0.0 | 21.0 | FAIL at notebook |
| 2026-11-19 09:39 | 32615f2+ | quick | fmt=0.1 clippy=0.1 core=1.0 build=0.2 wasm=0.4 notebook=0.1 context=0.2 journal=0.1 | 2.2 | FAIL at journal |
| 2026-11-19 09:40 | 32615f2+ | quick | fmt=0.1 clippy=0.1 core=0.9 build=0.2 wasm=0.4 notebook=0.1 context=0.2 journal=0.1 browser=44.2 | 46.4 | pass |
| 2026-11-19 09:58 | 453efb6+ | quick | fmt=0.1 clippy=3.2 core=9.1 | 12.4 | FAIL at core |
| 2026-11-19 09:58 | 453efb6+ | quick | fmt=0.4 | 0.4 | FAIL at fmt |
| 2026-11-19 09:58 | 453efb6+ | quick | fmt=0.1 clippy=0.9 core=9.4 build=3.5 wasm=0.5 art=0.2 notebook=0.0 | 14.7 | FAIL at notebook |
| 2026-11-19 09:58 | 453efb6+ | quick | fmt=0.1 clippy=0.1 core=1.0 build=0.2 wasm=0.4 art=0.2 notebook=0.1 context=0.2 | 2.5 | FAIL at context |
| 2026-11-19 09:59 | 921ba53 | quick | fmt=0.1 | 0.1 | pass |
| 2026-11-19 10:28 | 8a4a599+ | quick | fmt=0.1 clippy=1.5 | 1.6 | FAIL at clippy |
| 2026-11-19 10:29 | 8a4a599+ | quick | fmt=0.1 clippy=2.9 core=12.6 build=3.2 wasm=0.4 notebook=0.1 context=0.2 | 19.6 | FAIL at context |
| 2026-11-19 10:29 | 7594a45 | quick | fmt=0.1 | 0.1 | pass |
| 2026-11-19 10:36 | 561bd92+ | quick | fmt=0.1 clippy=2.4 core=12.7 build=3.4 wasm=0.4 browser=46.9 | 66.0 | pass |
| 2026-11-19 12:17 | b71cac6+ | quick | fmt=0.3 clippy=4.0 core=14.3 build=3.9 wasm=0.4 notebook=0.1 context=0.2 journal=0.1 browser=46.2 | 69.5 | pass |
| 2026-11-19 12:39 | d6ac961+ | quick | fmt=0.1 clippy=5.1 core=16.1 build=3.6 wasm=0.4 notebook=0.0 | 25.5 | FAIL at notebook |
| 2026-11-19 12:39 | d6ac961+ | quick | fmt=0.1 clippy=0.1 core=1.0 build=0.2 wasm=0.4 notebook=0.0 | 2.0 | FAIL at notebook |
| 2026-11-19 12:40 | d6ac961+ | quick | fmt=0.1 clippy=0.1 core=1.0 build=0.2 wasm=0.4 notebook=0.1 context=0.2 journal=0.1 browser=46.8 | 49.3 | pass |
| 2026-11-19 13:19 | f5d339c+ | quick | fmt=0.3 core=17.4 build=3.6 wasm=0.5 notebook=0.1 context=0.2 journal=0.1 browser=47.6 | 69.7 | pass |
| 2026-11-19 18:17 | 6c78000+ | quick | fmt=0.3 clippy=4.5 core=11.0 | 15.8 | FAIL at core |
| 2026-11-19 18:19 | 6c78000+ | quick | fmt=0.1 clippy=2.8 core=12.3 build=3.6 wasm=0.4 notebook=0.1 context=0.2 journal=0.1 browser=46.7 | 66.5 | pass |
| 2026-11-19 18:33 | b1390d1+ | quick | fmt=0.1 clippy=2.8 core=15.1 build=3.6 wasm=0.4 browser=57.1 | 79.2 | pass |
| 2026-11-19 18:36 | b1390d1+ | quick | fmt=0.1 clippy=2.8 core=1.1 build=0.2 wasm=0.4 notebook=0.1 context=0.2 journal=0.1 browser=57.4 | 62.6 | pass |
| 2026-11-19 19:50 | 4351651+ | quick | fmt=0.1 clippy=3.9 core=15.9 build=0.3 wasm=0.4 browser=57.9 | 78.5 | pass |
| 2026-11-19 19:52 | 4351651+ | quick | fmt=0.3 clippy=3.1 core=12.9 build=3.6 wasm=0.5 notebook=0.1 context=0.2 journal=0.1 browser=57.6 | 78.4 | pass |
| 2026-12-02 23:10 | d1c45ae | quick | fmt=0.2 | 0.2 | pass |
| 2026-12-03 00:21 | 5e8cde5+ | quick | fmt=0.2 clippy=2.1 | 2.3 | FAIL at clippy |
| 2026-12-03 00:23 | 5e8cde5+ | quick | fmt=0.2 clippy=2.5 core=21.3 build=6.3 wasm=0.8 notebook=0.2 context=0.2 journal=0.2 browser=110.3 | 142.1 | pass |
| 2026-12-03 11:21 | 3a41eec+ | quick | fmt=0.2 clippy=9.8 core=54.3 build=6.8 wasm=0.8 art=0.2 notebook=0.2 context=0.2 journal=0.2 browser=122.6 | 195.4 | pass |
| 2026-12-03 12:43 | bc91352+ | quick | fmt=0.3 clippy=3.3 | 3.6 | FAIL at clippy |
| 2026-12-03 12:44 | bc91352+ | quick | fmt=0.2 clippy=9.9 core=36.8 | 46.9 | FAIL at core |
| 2026-12-03 12:16 | bc91352+ | quick | fmt=0.3 core=40.8 build=13.6 wasm=0.9 notebook=0.2 context=0.2 | 56.1 | FAIL at context |
| 2026-12-03 12:16 | bc91352+ | quick | fmt=0.2 core=6.2 build=0.3 wasm=0.8 notebook=0.1 context=0.2 | 7.9 | FAIL at context |
| 2026-12-03 12:16 | 7684ce5 | quick | fmt=0.2 | 0.2 | pass |
| 2026-12-03 17:15 | 36240f8 | quick | fmt=0.5 | 0.5 | pass |
