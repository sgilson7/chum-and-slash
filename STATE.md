# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: (set below) (branch `cutscenes`, worktree `hack-and-slash-cutscenes`, off b519195; main live at bb6d490)

## Where the build is

Live at bb6d490 (T73, 2026-12-03; live browser check passed): T68 to T73. T68 to T71 (2026-12-03): A beast tossed up is air-suplexed by the Updraft string: the air grab takes a body flying from a toss up, and the string's grab reaches as high as its strikes (R68.1). Throw lockouts on the body thrown: light 300, slam 420, toss up 540 ticks (`grab.lockout`); a locked throw is refused and named on the HUD while held (R68.2). New strings: the Waterspout (`world/sling.rs`, R68.3, R68.4), the Comet and the Geyser, strings that start with an ability (`opens_with_ability`, `combo.opened`; R69.1, R69.2, R70.1). Five drills after Arena 30 and two Moves entries with videos (R71.1). Arena 8's fingerprint printed again for the lockout (R68.5). Merged from branch `side` (T72, T73): the story menu's act-four line keeps "Fight 4 of 9" whole; Arena 22's c2 meets the drifter as known (R66.6); `fight_score.py` scores act three within its route and muddle wave by wave (R72.1: act three 1.149, act four 0 muddled); shore 2 is a stalker and two drifters (R72.2, CS-Q51 A, test `two_drifters_hang_over_the_broken_pier`, fingerprint printed again). Earlier: acts one to four live (T65), drifters in Arenas 4, 11, 13, 18 (T66).

## Decisions in force

CS-Q47 A to CS-Q51 A; CS-1..CS-20; CS-Q31..CS-Q46 as before. Swaps keep the enemies Sam's story words name (R66.3, `KEEP` in fight_score.py). Open for Sam: R71.3 (person), R64.12, R60.19, R60.14, CS-Q29, CS-Q30, R1.16, R41.3, R47.3, R51.3, R56.2, R58.3.

## What is next

T74, the cutscene kit (`~/Documents/ChumMayCryStory/story-lab/handoff/chum-may-cry-cutscenes/`, story-lab 3c01dd5; its README's rules win for this work: own branch, never deployed, lines and images word for word, no cutscene in a fight, saves resume mid-cutscene). Done: worktree made; `check_kit.py .` gives 0 problems (222 answers, 28 arrivals, 28 route edges, 3 optional cards). Found: the game's `data/story/story.json` predates the Arena 22 patch (ST-Q90 A): seven scenes differ (arena22.route1-6, route4_pim); copy the act-four kit's `data/story.json` and MANIFEST again before code. Stop 1 (the kit's "say what you found") reported to Sam; next, on Sam's word: the core phase, saves, the kit's eight tests, browser check, a ready-for-you journal entry, then stop. T68 to T73 are live (journal tab New strings, entry 2026-12-03-t73-live). Sam reads R71.3. Open from this work: R68.6, R68.7, R71.2. Later: drawn shots for act four's endings (R64.9); Astra's arena words (R60.19). 

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
