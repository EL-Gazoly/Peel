# Stage 2 results: champion select (2026-12-28)

## Checked here
| What | How | Result |
|---|---|---|
| Rules, support, runes, engine, client actions, AI request and reply | `cargo test --workspace`, against local fakes | Pass |
| Data Dragon and OP.GG parsing on today's replies (patch 16.24.1) | `cargo run -p peel-core --example probe` (free) | All lookups parsed except runes for Renata Glasc as ADC: OP.GG returns no spells for that off-role (handled as "no data") |
| Downloaded pictures | same | About 1.3 MB of WebP for champions, items, runes, spells and shards |
| The real app, start to applied runes | Linux, virtual display, a fake League client over HTTPS, real OP.GG and Data Dragon, no AI key | Draft read, rune page and spells written to the fake client, screen correct |
| Grid, type scale, clipping, one/two/three columns | `npm run test:layout` (Chromium) | Pass |
| Screenshots judged by eye | select at 400, 960 and 1440; problem states; settings; first run | Fixed: Apply all below the fold, uneven right edge, unreadable WebKit dropdowns, wrong support in the header |

## Not checked
- A real League client, a Mac, Windows by hand, the system keychain, any Anthropic request.
- Whether the client accepts these rune and spell writes: the endpoints are Riot's local ones, used from
  memory of their shape, and only a fake has answered them.
- Memory and processor use.

## Decisions taken without the owner
- Personal and support records come from OP.GG profiles (current season ranked); no Riot API key.
- "Enough games" is 200; "really bad" is a 47% lane win rate or lower.
- Claude may pick any grouped, available champion; anything else is rejected.
- Claude is asked through Anthropic's official Rust SDK. For Sonnet, the server-side fallback is on, so a
  refused request is answered by another model.
- Ability texts are left to stage 3 (the watch-out card needs them).
- No separate reviewer agent (the owner asked for no subagents); self-review only.
