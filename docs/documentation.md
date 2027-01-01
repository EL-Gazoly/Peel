# Peel: developer documentation

What Peel does and how to install it: [README](../README.md). A picture of how it works:
[`how-it-works.html`](how-it-works.html). Design and behaviour:
[design](superpowers/specs/2026-12-28-lol-adc-companion-design.md) and
[logic gaps](superpowers/specs/logic-gaps.md), whose numbered rows are cited in tests.

## Architecture

A Tauri 2 app. Rust does everything that decides or talks to something; Svelte only draws what it is sent.

```
app/src            Svelte screens and strip        draws a Snapshot, sends commands
app/src-tauri      Tauri shell                     windows, tray, login item, keychain, pictures
crates/peel-core   the engine                      no Tauri; tested against local fakes
```

Three state machines do **no I/O**. They take what arrives and return *effects* (what to fetch or ask), so
every rule can be tested without League or the internet:

| State machine | When | File |
|---|---|---|
| `engine::Engine` | Champion select | `engine.rs` |
| `live::Session` | Loading screen and game | `live/mod.rs` |
| `lookup::Lookup` | The lookup box | `lookup.rs` |

`runner::run` owns them. It is one `tokio` loop over three things: a timer that looks at League, finished
background tasks, and commands from the screens. It performs the effects in spawned tasks and publishes a
`Snapshot` on a `watch` channel, only when something changed.

### Data flow

```
League client (127.0.0.1) ──► runner ──► Engine / Session ──effects──► OP.GG, Data Dragon, Anthropic
Game feed     (127.0.0.1) ──►   ▲                │                          │
                                └────────────────┼──── results come back ◄──┘
                                                 ▼
                                             View ──► Snapshot ──► main window and strip
Screens ──commands──► runner                  runner ──► League client: rune page, spells
```

- **Looking at League:** every 0.5 s in champion select, 1 s when idle or in a game, 3 s when League is
  closed. The game feed is read only if a live switch is on.
- **Stale answers are dropped:** lookups carry a *round* (champion select or game number), AI questions a
  *version* that changes with their subject, lookup-box requests a version of their own.
- **Commands** (screens to Rust): `get_snapshot`, `save_settings`, `set_key`, `delete_key`, `apply_now`,
  `choose_page`, `set_lane`, `look_up`, `explain`, `answer_helper`, `show_strip`, `lock_strip`,
  `hide_strip`. Rust to screens: the `snapshot` event.
- `view.rs` and `app/src/types.ts` describe the same data and must change together.

## Modules

### `crates/peel-core/src`

| Module | Responsibility |
|---|---|
| `runner` | The loop above: I/O, performing effects, building the `Snapshot`, saving reviews |
| `engine` | Champion select: what to fetch, when to ask Claude, the rune deadline and auto-apply, the view |
| `lockfile`, `lcu`, `client` | Find the League client; read game phase, draft and names; write rune page and spells |
| `draft` | Parse champion select; hidden allies lose their id here |
| `lane` | Guess which enemies are in the bot lane, with the player's correction |
| `picks` | Rank the role's grouped champions; the group, personal-record and bad-matchup rules |
| `support` | Suggest the support's champions |
| `runes` | Rune page type, validation, what changed, Flash key order |
| `ai` | Claude requests with a fixed JSON answer shape |
| `catalog`, `traits` | Champions, runes and spells from Data Dragon; what champions do (`data/traits.csv`) |
| `stats`, `opgg` | Statistics as the app sees them; the OP.GG client and its cache |
| `sites` | Build pages of other sites: `robots.txt`, one reader per site |
| `ddragon` | Patch download, WebP pictures, splash art and ability texts on demand |
| `live/feed` | Parse the game's Live Client Data reply |
| `live/items`, `live/order` | Prices, recipes, items that clash and what each is for; the item order, how it follows what was bought, the next buy and its best part (`data/components.csv`) |
| `live/alerts` | Objectives, recall, fed players, jungle, level 6 |
| `live/abilities`, `live/plan`, `live/phase` | Watch-out abilities; lane plan and verdict from champion styles; the plan after laning |
| `lookup` | Any matchup on request |
| `review`, `helper` | After-game review and its file; the group helper |
| `presence` | When the window appears and whether closing it quits |
| `settings`, `role` | The settings file; what differs between the five roles |

### `app/src-tauri/src`
`lib.rs` (commands, the task that opens the strip and window), `window.rs` (window, tray, login item),
`strip.rs` (the click-through strip; on macOS it is raised over full-screen spaces), `images.rs`
(`peelimg://` serves cached pictures, plain names only), `keys.rs` (keychain). The content security policy
allows the screens no network at all.

### `app/src`
`App.svelte` picks the screen from the snapshot; `screens/`, `lib/` and `lib/live/` draw it; `Strip.svelte`
is the strip window. `bridge.ts` is the only call into Rust, and plays sample scenes (`scenes.ts`) in a
plain browser. `tokens.css` holds colours, sizes and type; `pairs.js` the two colours of each champion;
`motion.ts` the entrances.

## The rules

**Picks** (`picks.rs`): only grouped champions that are not banned, picked by an enemy or locked by an ally.
Within a group, best score first (lane win rate, win rate with your support, and judgement from champion
traits: range against poke, escapes against all-ins and divers, what the team lacks). Main beats secondary
beats third unless a lower choice is at least 10 points better on your own record with 20 games on each, or
every higher choice has a lane win rate of 47% or less. Matchup numbers need 200 games.

**Claude** (`ai.rs`): the model may only name an available grouped champion, or runes and spells listed in
that champion's data; anything else is rejected and the data answer stays. Effort is low, the timeout 8 s,
no retries. After the last lock it has 8 s before the most played page is final. For Sonnet the server-side
fallback is on. A settings save asks again only if it changes the question or the last request failed.
The game plan is asked after the game feed first reports (only before 5:00), then 5 minutes of game time after
the last question and when the phase changes. A game first seen later waits one interval.

**Phase** (`live/phase.rs`): early until 14:00 or a turret falls to the player's lane, late from 25:00. Mid and
late plans come from item value and kills, fed players, the role and the next objective.

**Live** (`live/alerts.rs`): "fed" is 3 kills and 2 more than deaths, or 2 kills and 1500 gold of items over
the median. Recall needs low health or mana, or gold for a component worth a trip; it gives way to an
objective you could not return for. Timers: dragon 5:00 then +5:00, grubs 8:00, herald 15:00, baron 20:00
then +6:00, elder +6:00. These and the 30 s walk back are **estimates**, not checked against Riot.

## Data sources

| Source | Used for | Access | Terms |
|---|---|---|---|
| League client (LCU) | Phase, draft, own and support names, region; rune page and spells | `https://127.0.0.1:<port from lockfile>` with its password | Not officially supported by Riot |
| Live Client Data | The running game | `https://127.0.0.1:2999` | Riot's documented local feed |
| OP.GG MCP (`mcp-api.op.gg/mcp`) | Matchups, synergies, runes, items, skill order, damage type, player records | No key | Personal, non-commercial |
| U.GG, Skill Capped build pages | Item options and runes with their games | No key | Within `robots.txt`; terms not checked |
| Data Dragon | Names, prices, ability texts, pictures, splash art | No key | Riot's static data |
| Anthropic | Picks, rune page, item order (select, and once in a game), game plan, lookup explanation | Player's key | Paid |

The two local clients accept the self-signed certificate; that relaxed client is used for 127.0.0.1 only.

What the sources cannot give: OP.GG has no ADC-against-support numbers (that part is reasoning from traits,
and labelled), and nothing by game length.

## Stored files

In the app's data folder: `~/Library/Application Support/com.elgazoly.peel` on macOS,
`%APPDATA%\com.elgazoly.peel` on Windows, `~/.local/share/com.elgazoly.peel` on Linux.

| File | Contents |
|---|---|
| `settings.json` | Settings, including the support's Riot ID. A damaged one is kept as `settings.json.broken` |
| `reviews.json` | The last 50 reviews; no player names. Damaged: `reviews.json.broken` |
| `stats/*.json` | OP.GG answers, fresh for 12 hours, then used only if OP.GG is unreachable. Counts of the best players' builds and of other sites are fresh for 72 hours. **Holds Riot IDs** |
| `assets/current`, `assets/<patch>/` | Data Dragon files and WebP pictures; the old patch is deleted |
| `traits.csv` (optional, yours) | Rows that add to or replace the built-in champion traits, same columns |

Elsewhere: the Anthropic key in the Keychain or Credential Manager (service `com.elgazoly.peel`); a login
item; and the window's size and place (`tauri-plugin-window-state`, in the app's config folder).

To remove Peel completely: switch **Open with League** off (removes the login item), **Remove key**, quit,
delete the app, then delete the folder above.

Environment: `PEEL_LOCKFILE` overrides where the lockfile is looked for. `--background` starts without a
window (the login item uses it).

## Testing

Commands are in the [README](../README.md#tests-and-screenshots).

| Layer | Where | How |
|---|---|---|
| Rules and state machines | `crates/peel-core/tests/` | Hand-written champion data in `tests/common`, fixtures in `tests/fixtures` |
| Network code | same | A small local server (`tests/common/server.rs`) stands in for League, OP.GG, Data Dragon, Claude |
| Whole engine | `tests/runner.rs` | The real loop against those fakes |
| Screens' logic and colours | `app/src/*.test.js` | Contrast of every colour pair, tokens, labels |
| Layout | `app/e2e/layout.test.js` | Chromium at 400, 640, 960 and 1440: grid, type scale, clipping, overlap, fonts, errors |
| Shell | `#[cfg(test)]` in `app/src-tauri` | Strip placement, picture names |

Add a new screen or state to `app/src/scenes.ts` and to `SCENES` in the layout test.

**CI** (`.github/workflows/build.yml`): on a push to `main` that changes more than `docs/**` and `*.md`, on
Windows (manual runs add macOS): screen tests, type check, layout tests, build, `cargo fmt --check`, Clippy, `cargo test`, installers
uploaded as artifacts.

No test has used a real League client, game, keychain or Anthropic request.

## Decisions and results by stage

| Stage | Results |
|---|---|
| 1: feasibility | [stage-1](superpowers/results/stage-1.md) |
| 2: champion select | [stage-2](superpowers/results/stage-2.md) |
| 3: live game | [stage-3](superpowers/results/stage-3.md), [Riot policy](superpowers/results/riot-policy.md) |
| 4: the rest | [stage-4](superpowers/results/stage-4.md), [roles](superpowers/results/role-check.md) |
| 4b: the look | [stage-4b](superpowers/results/stage-4b.md) |
| 5: documentation and review | [stage-5](superpowers/results/stage-5.md) |

The handover log is [progress.md](superpowers/results/progress.md); what only the owner can check is in
[owner-checks.md](superpowers/results/owner-checks.md).
