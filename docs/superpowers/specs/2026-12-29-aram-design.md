# ARAM and ARAM: Mayhem

Approved by the owner 2026-12-29.

## Why
Peel assumed ranked Summoner's Rift and stayed quiet on the Howling Abyss. It should help there too.

## Detection
Map 12 and `gameData.queue.gameMode`: `ARAM` is ARAM, `KIWI` is Mayhem. In game, the live feed's
`mapNumber` and `gameMode`. Never a list of queue ids. Other Howling Abyss modes stay quiet.

## What each mode shows
| | ARAM | Mayhem |
|---|---|---|
| Champion select | Own champion and bench, ranked by ARAM win rate with game counts | Same |
| Runes | Page with Apply and auto-apply | Hidden (Mayhem has none) |
| Spells, skill order | From ARAM data | Same, never Exhaust |
| Items | Boots and most-built single items | Same, labelled "from ARAM games" |
| Augments | None | Popular augments for the champion: name and text, no numbers |
| In game | Next item, fed players, watch-out, strip | Same |

No lanes, support picks, matchups, dragon, baron, jungle, wave or recall advice. No post-game review and
no effect on ADC groups. No Claude requests in these modes.

## Limits
- Riot forbids showing augment win rates, so none are stored or shown.
- The live feed names neither offered nor chosen augments: the list is for reference.
- OP.GG has no Mayhem builds; ARAM's are used.

## Approaches
- Mode flag on the existing engine (chosen): reuses runes, apply, items and data; touches ranked code.
- Separate ARAM engine: ranked untouched, much duplication.
- Build page only: smallest, no bench ranking.

## Build order (tests first)
1. `Mode` from map and game mode; client, engine, session and runner carry it. Draft reads the bench.
2. OP.GG: position "aram" selects `game_mode: aram`; queries for a champion's ARAM record and augments.
3. Data Dragon: keep map 12 items and ARAM spells; refetch caches made before this.
4. Engine's ARAM view; live switches for lane-only help forced off; items without ADC counters.
5. Screens: hide Summoner's Rift panels, add augments; screenshot each.
