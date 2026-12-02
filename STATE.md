# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 7e1adcc (main)

## Where the build is

Live: 8b67976 (the story, T41-T43). Built since: act three (T42, R42.3-R42.5): six routes of three new fights by ending, eight new variants, save v2. Deploying next.

## Decisions in force

CS-1..CS-20; CS-19 deploy after check.sh; CS-Q31..CS-Q37 A. Open for Sam: CS-Q29, CS-Q30, R1.16, R41.3.

## What is next

T44 (Sam, 2026-12-02; TRIAGE row has the words). Plan, defaults as chips CS-Q38+ on a new journal page "burrower":
1. Act-three opening: data/act3.json routes[e].opening (4-6 lines each, text keys act3.<ending>.o1..); the ending screen plays the ending's lines then the opening (heading "Act three begins"); the story menu shows it to reread.
2. Story state panel in journal_ui: lean slider Halvard<->Tamsin, convoy (evacuees), Holdouts (remnant), mercy/cruelty, went; the cast with you or gone from canon alive_if (l.alive_if); "heading for" = check::choose_ending on current vars; answers chosen listed under scenes seen.
3. Burrower (fish) on a new model "fish" (models.json + tools/models.py?, clips in tools/clips.py fish_*: idle, run, lunge, hurt, stunned, tumble, dead, down, spent, limp ...). Spec flag `burrows`, `air_damage_pct` 200. Under ground (Enemy.under>0): not hit, not locked, drawn as a mound (scene.rs); erupts near the hero into a leap (Airborne, bites on contact); hit in the air: guard broken (stunned, event guard_break), double air damage; lands unhit: burrows again. Variant "mudfish" (smaller): arena10, arena17, arena19.
4. Act three: 4 new fish fights, one each in routes light, ferry, shore, out (routes become 4 long): burrower with others.
5. Air combos: hero.air_presses record (reset on landing / chain drop). Meteor: air light, light, heavy, then mod+launcher (L1+B) -> move "meteor_kick" (body thrown away like Toss, big damage). Suplex: Updraft (mod+heavy in air), light, light, then grab -> Throw::Suplex with hero clip "air_suplex", big damage on landing. Banners combo.meteor / combo.suplex.
5b. T45: a drill for each new string (Undertow, Meteor, Suplex) in data/arenas.json training (see drill_first_launch for the shape).
6. Tests + break rows, strings, SECOND-ORDER, HANDOFF, check.sh, publish, journal live entry, republish artifact HFNKrsPgkiULwcmrmEADUx.

6b. T46: a journal tab: research (primitives-only stylised heroes), a mockup of the hero on the same joints (tools/models.py hero() parts only; clips untouched), rendered by drafts/story/poses.py's FK renderer.
6c. T47: cutscenes per story path (endings + act-three openings) from the TikZ portraits/city (manim if installed, else TikZ frames to webm/frames the page plays); then build, deploy. Sam: do not stop until all live.
7b. T48 after the deploy: journal tab, honest estimate of what selling on Steam at $5 takes.
7. T45 after the deploy: a journal page planning one weapon per story path (unlocked by the path), each with its own strings; questions as chips.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
