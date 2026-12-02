# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 32348b1 (branch story-branches, in ~/Documents/ChumMayCryStory/chum-may-cry; its remote "local" is ~/Documents/HackAndSlash/hack-and-slash)

## Where the build is

T41 (story kit steps 1-9) and T42 (Sam: take all defaults, open the run to Arena 21, one more combo, deploy, then an act three by ending) and T43 (portraits, a TikZ city map that opens as fights are won, drills in their own menu) under way.
Done: data/story/ + the port (crates/core/src/story/, tests/story.rs: 1,000 playthroughs replay); the spare (world.rs: spare_on, Enemy.mercy/spare_t/spared, events brutal/kneels/spared; combat.json "spare" 6 m 2 s); kneel and limp clips (tools/clips.py STORY_POSES); the run (crates/core/src/game/run.rs: talk, ending, journal = story menu, fight log, save); saves kit v1 (save.rs, old_saves.rs, storage_fence.rs, web/save/store.js, tests/saves/); title Story / Fights / Training; page talk box + journal (web/app.js, style.css); 6 portraits (tools/art/art_portraits.py -> web/art/portraits/). 26 T41 break rows caught.
Failing: copy.rs tone test on 14 story lines with "!" (kit rule 5: a finding, not an edit). The classifier refused an exemption list; ask Sam whether to add "!" for data/story to copy.rs ALLOWED (its own mechanism) before deploying.

## Decisions in force

CS-Q31..36 all A (Sam, T42). Deploy from hack-and-slash main after check.sh (CS-19); Sam's T42 "dont stop working until the new version is deployed" overrides the kit's rule 1 (never merge or deploy story-branches): record in SECOND-ORDER.md. playable_to 21 (data/talk.json).

## What is next

1. One more named combo (heavy, light, light, heavy: Riptide then Undertow, a 360 pull) with clips, strings, test, break row.
2. T43 map: TikZ city picture behind the menu map, stops shown only once reached (won or the next).
3. SECOND-ORDER rows (kit override, tone findings, story findings: arena1 gutter vs park, arena17 pups, arena11 caster), strings list, HANDOFF "Story kit" section, browser check update (one scene by key and pad, a reload), journal entries.
4. Merge into hack-and-slash main, check.sh, deploy. Then act three by ending (T42).

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
