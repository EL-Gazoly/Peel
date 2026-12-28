# Stage 1 results (2026-12-28)

| Test | Result |
|---|---|
| Find the League client, parse champion select | Unit tests pass on a hand-made fixture. Not run against League |
| OP.GG data depth | Run, with placeholder groups. See below |
| Claude answers within 8 s | **Not run** (paid). Script ready |
| Strip over full-screen League | **Not run**. Builds; shows as a second window on a Linux virtual display |
| Memory, processor, frame rate | **Not run** |

## OP.GG depth (run 2026-12-28, ranked, all tiers)
- ADC against enemy ADC: 11 of 11 pairs had 200 games or more (3,000 to 41,000).
- ADC against an enemy support: no numbers at all. So 11 of 35 planned pairs (31%): **fails** the plan's 70%.
- ADC with own support: game counts for most pairs (945 to 24,681); 7 of 30 pairs were not listed.
- Game counts are offered, so the freshness label can use them. No patch number was seen in the replies used.

## What this changes in the design
- Enemy support threat cannot come from ADC-versus-support numbers. Stage 2 should judge it from champion
  traits and the AI (the spec's thin-data path), labelled as reasoning. Support-versus-support numbers may
  still help the support suggestion (not checked).
- Head-to-head counts are in `lol_get_lane_matchup_guide` → `data.counters[]` (all same-lane opponents).
  `win` is our champion's wins. `lol_get_champion_analysis` lists only three counters each way.
- The matchup guide's builds are for that one matchup, sometimes from under 50 games. Use champion-wide builds.
- `lol_get_champion_analysis` and `lol_get_champion_synergies` reply in a compact `class X: fields` text
  format, not JSON (`spikes/opgg-parse.ts` reads the rows).
- Champion names go in as `UPPER_SNAKE_CASE` (`KAISA`, `MISS_FORTUNE`).
