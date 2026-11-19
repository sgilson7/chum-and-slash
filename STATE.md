# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 73965c0

## Where the build is

Live: https://sgilson7.github.io/chum-and-slash/ at 0249192 (T26, the name CHUM MAY CRY, on top of e771f71): T1-T21, T24, T25 (hit stun, super armor, Dash Strike 8 m) and the whole stage (T16). check.sh and the live check passed in three engines. Journal entry 2026-11-19-live-t25.

## In progress

T26: the game is named CHUM MAY CRY (title string, page title, README, browser check; repository and address stay chum-and-slash). Deployed at 0249192. T27: Sam said to ship the theme, but no MP3 is on this machine; when `web/music/theme.mp3` exists: remove `/web/music/` from .gitignore, set `ship` true in `data/music.json`, add a LICENSES.md row (Sam's permission, non-monetized use), commit, check.sh, deploy. Next after that: T22 with Builder's saves kit (card:kits.saves.files).

## Decisions in force

CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. CS-Q26 B (grades between visits, T22), CS-Q27 B with "I have permission to use for non monetized usage" (T23: commit `web/music/theme.mp3` once Sam saves it, record the permission in LICENSES.md), CS-Q28 A. Person rows: R1.16, R5.1, R17.1 (MP3 to save), R24.1 done (CHUM MAY CRY).

## What is next

Part 2 (wind), then 3, 4, T22, check.sh, deploy.

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`

Get anything else from cards, not by re-reading files: python3 tools/ask.py "question", or --card <id> for one. Open a file only where a card points, and only the lines it names.
