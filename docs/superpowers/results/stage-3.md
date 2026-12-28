# Stage 3 results: live game (2026-12-28)

## Checked here
| What | How | Result |
|---|---|---|
| Feed, items, order, alerts, session, runner | `cargo test --workspace` against local fakes | Pass |
| Item builds and ability texts on today's data (patch 16.24.1) | `cargo run -p peel-core --example probe_live` (free) | Parsed for 6 ADCs and 8 threats. It led to a fix in which ability sentence is shown |
| The real app in a game | Linux, virtual display, fake League client and game feed over HTTPS, real OP.GG and Data Dragon, no AI key | Game screen and strip filled; strip opened by itself |
| Grid, type scale, clipping, columns, narrowest strip | `npm run test:layout` | Pass |
| Screenshots judged by eye | game at 640 and 1440, live help off, settings, strip | Fed players moved under the watch-out card |

## Not checked
- Any real game, a Mac, Windows by hand, the keychain, any Anthropic request.
- The fake feed follows Riot's published sample; a real game may differ (for example event names for grubs).
- Objective spawn times, walk-back time (30 s) and the "fed" thresholds are this project's estimates.
- The strip's height and dragging on macOS and Windows; memory and CPU.

## Riot policy
See `riot-policy.md`. In short: live in-game advice is not approved, recall advice most plainly, and Peel is not
registered. The policy pages on support.riotgames.com and www.riotgames.com could not be read.

## Spoken alerts (fallback, not built)
Design: only if the strip cannot show over full-screen League. If check 10 fails: speak the same `alerts` lines
with the system voice (`AVSpeechSynthesizer` on macOS, `Windows.Media.SpeechSynthesis` on Windows), only for new
lines, at most one per 10 seconds, with its own switch and a mute button, off by default.

## Decisions taken without the owner
- Live advice comes from data and rules. Claude is asked once per game, only for the game plan, only if that
  switch is on and a key is saved.
- "Fed": 3 or more kills and 2 more than deaths, or 2 kills and 1500 gold of items above the median.
- "In base" is inferred from a recent respawn or purchase; the feed has no positions.
- Item changes are limited to anti-heal, armour penetration, Guardian Angel, Mercurial and Maw, each showing the
  usual choice. Items that clash are decided by a short list in `live/items.rs`, from memory.
- One switch each: items, game plan (with level warnings), watch-out, fed, recall, timers, jungle, strip.
- Champion select no longer looks up allies the client hides.
