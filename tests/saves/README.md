# Saves from deployed builds

One save written by each build that was deployed, named for its version (kits/saves). `crates/core/tests/old_saves.rs` loads every one on every check. Never edit one by hand: each stands for a player's real file.

- `v1-grades.json`: grades only, the shape the game kept before the story (T41); it loads with no story.
- `v1-story.json`: a story run partway, written by the T41 build through `save.rs`'s `store`.
- `v2-act3.json`: version 2 (T42), a run past its ending (leave_together) and one fight into act three.
- `v3-look.json`: version 3 (T51), the v2 run loaded by the T51 build, with A shared shore also reached, the trawlerman skin (earned at leave_together) and the staff chosen.
- `v4-pad.json`: version 4 (T58), the v3 save loaded by the T58 build, with a DualSense paired at the browser's gamepad index 1 (`pad`), written through `save.rs`'s `store`.
- `v5-act4.json`: version 5 (T64, the act-four kit, branch `act4`, not deployed), the v4 save loaded by this build: act three's last three fights on the last ferry won, its epilogue, then Arena 22 won and its scene (arena22.route4_pim) answered b; the run at Arena 23 with the interlude leave_together and the ten variables by name, written through `save.rs`'s `store` by a one-off test played through `Game`.
- `v6-cutscene.json`: version 6 (T74, the cutscene kit, branch `cutscenes`, not deployed): Arena 1 won and arena1.won.dell answered b, its cutscene at its second still (arrive-arena2-1), the run at Arena 2; written through `save.rs`'s `store` by `write_the_v6_save` in `tests/cutscenes.rs`.
