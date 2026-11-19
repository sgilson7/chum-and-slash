# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: edc3b06

## Where the build is

Deployed: https://sgilson7.github.io/chum-and-slash/ (public repo sgilson7/chum-and-slash, gh-pages); live browser check passes in three engines after each deploy. Eight arenas in three chapters, chosen from a story menu (T14, after Choomstar's missions screen). Enemies: dog, pup, large dog, caster (dog skeleton), brute (T10) and stalker (T11) on their own skeletons; clips `<model>_<role>`; brute and stalker have a guard a string breaks (R10.2). Lock-target bar (T12). Moves: Dash Strike, Updraft, Pick and Axe finisher Cleave (T13). 76 breaks, all caught. Journal artifact https://claude.ai/artifact/HFNKrsPgkiULwcmrmEADUx (republish after each entry; publish with files for img/build/*.png).

## Decisions in force

Rules CS-1..CS-20 (CLAUDE.md). Deploy grant: chum-and-slash after check.sh. Notebook rows through R14.2; person rows R1.16 (story text, strings list at the foot of SECOND-ORDER.md), R5.1 (sandbox large-dog button), R14.2 / CS-Q26 (browser storage for best grades; D17 bars it now). T1-T14 done.

## What is next

Wait for Sam's play of the new enemies, moves and menu, and his answer to CS-Q26. Open ideas, none asked for: a humanoid caster (R7.1); a dodge (the only answer to a guarded swing is to run).

## Cards the next session needs

`card:docs.context.how-to-read-builder`
`card:docs.checks.things-the-browser-check-cannot-see`
