# Peel Stage 2: champion select Implementation Plan

> **For agentic workers:** executed inline, task by task, tests first (no subagents: owner's token limit).

**Goal:** Real champion select screens: ADC pick and support suggestions, runes and spells with Apply all and
Auto-apply, backed by OP.GG, Data Dragon, fixed rules and Claude.

**Architecture:** `peel-core` holds all logic. A synchronous `engine` takes champion select snapshots, fetched
data and AI answers, and returns `Effect`s; it does no I/O, so every rule is tested without League, network or
money. The Tauri crate polls the client, performs effects and emits one serialisable `View`; Svelte only renders it.

**Tech Stack:** Rust (reqwest, serde, image + webp), Tauri 2, `keyring` 3, Svelte 5, `motion`, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-28-lol-adc-companion-design.md`, `logic-gaps.md`

## Global Constraints
- Never call a paid API. AI and League client are tested against local fakes.
- Keys only in the system keychain; never in files, logs, `View` or the repo.
- Never commit Riot assets, player names or match ids.
- UI: dark tokens only, contrast test, 8-point grid (4 for text), type scale only, Motion 150-250 ms on
  transform/opacity, never delaying input. No Riot artwork except Data Dragon icons.
- Commit as EL-Gazoly, one commit per group of files, push to `main`, `git pull --rebase` first.

## Decisions (not in the spec)
| Topic | Choice |
|---|---|
| "Recent" personal games | Current season ranked, from OP.GG summoner profile (no Riot key needed) |
| Enough games for a matchup number | 200 |
| "Really bad" matchup | Win rate 47% or less with 200+ games |
| "Close" | Group order wins unless an override rule applies; inside a group, highest score |
| Score | lane (WR-50) + 0.5 x synergy (WR-50) + survival from traits + team needs from traits, in points |
| AI pick | May name any grouped, available champion; rules reject everything else |
| Rune data for AI | Champion-wide page (default) plus the matchup guide's pages; AI picks only from those |
| AI model | `claude-sonnet-5-6` low effort, `claude-haiku-5-5` selectable; 8 s timeout |
| Ability texts | Left to stage 3 (watch-out card) |

## Review Focus
1. Champion unknown to traits or cache (new release): shown as unknown, never a crash. (Task 2)
2. Unreadable OP.GG or AI reply: treated as no data, data answer stays. (Tasks 4, 9)
3. Corrupt settings file: backed up, defaults, user told. (Task 3)
4. Rune apply fails or no page slot: nothing marked applied, user can retry. (Task 11)
5. Download dies half way: previous cache stays in use. (Task 5)

---

## Contracts

```rust
// draft.rs (additions)
pub struct Player { cell_id, champion_id: Option<u32>, position: Option<String>,
    locked: bool,            // completed pick action, or enemy champion visible
    hover: Option<u32>,      // championPickIntent
    puuid: Option<String> }
pub struct Draft { .., phase: String /* timer.phase */ }

// catalog.rs
pub struct Champion { id: u32, key: String /* ddragon id */, name: String, tags: Vec<String>, range: u32 }
pub struct Catalog { patch: String, champions, runes: Vec<RuneTree>, spells: Vec<Spell> }
impl Catalog { pub fn parse(patch, champion_json, runes_json, summoner_json) -> Result<Self, _> }

// traits.rs: data/traits.csv  name,roles,style,cc,mobility,dive,frontline,engage,magic,antitank
pub struct Traits { .. }  // Traits::builtin().get(name) -> Option<&Trait>

// stats.rs
pub struct Row { champion: String, games: u32, wins: u32 }     // win_rate() -> f32 percent
pub struct BuildPage { page: RunePage, spells: [u32;2], games, wins, damage: Option<String> }
pub enum Query { Matchups{champion, position}, Synergies{champion, position, partner}, Build{champion, position},
    MatchupBuild{champion, opponent, position}, Pool{riot_id, region} }
pub enum Data { Rows(Vec<Row>), Pages(Vec<BuildPage>), Missing(String) }

// runes.rs
pub struct RunePage { primary_tree: u32, primary: [u32;4], secondary_tree: u32, secondary: [u32;2], shards: [u32;3] }

// engine.rs
pub enum Effect { Fetch(Query), AskPick{version: u64, request: PickRequest},
    AskRunes{version: u64, request: RuneRequest}, Apply{champion: u32, page: RunePage, spells: [u32;2]} }
impl Engine {
  new(Settings, Catalog, Traits, has_ai: bool)
  on_draft(Option<Draft>, now: Duration) -> Vec<Effect>
  on_data(Query, Data, now) -> Vec<Effect>
  on_pick_advice(version, Result<PickAdvice,String>) -> Vec<Effect>
  on_rune_advice(version, Result<RuneAdvice,String>, now) -> Vec<Effect>
  on_applied(champion, Result<(),String>)
  tick(now) -> Vec<Effect>
  view() -> View
}
```
`View`: `{ status: "waiting"|"quiet"|"select"|"in_game", message, notices[], patch, pick: {best, others[], source:
"data"|"ai", reason, available}, support: {suggestions[], source_label, message}, lane: {enemy_adc, enemy_support,
guessed, note, thin}, runes: {champion, page, spells, source, frozen, changes[], applied, error},
freshness: {games, low} }`; champions as `{id,name,image}`.

## Tasks

### Task 1: Draft details
`crates/peel-core/src/draft.rs`, `tests/draft.rs`. Tests: locked only for completed pick actions (ally) or a
visible enemy champion; hover kept when champion is 0; phase read from `timer.phase`, "" if absent.

### Task 2: Catalog, traits, bot lane guess
`catalog.rs`, `traits.rs`, `data/traits.csv`, `lane.rs`, `tests/catalog.rs` with a small hand-written Data
Dragon fixture. `lane::guess(&Draft.theirs, &Catalog, &Traits, override) -> Lane{adc, support, guessed}`.
Tests: unlabelled enemies Caitlyn+Leona+Darius give adc=Caitlyn support=Leona guessed; override wins (gap 4);
labelled positions are not marked guessed; unknown champion id gives no panic (gap 23); every trait row parses.

### Task 3: Settings and role
`settings.rs`, `role.rs`, `tests/settings.rs`. `Settings{role, groups: {role: [Vec;3]}, support_riot_id,
support_pool, riot_id, region, screen_inches, strip_scale, text_scale (100|125|150), animations, auto_apply,
flash_on_f, ai_model, overwrite_page}`; `load(path) -> (Settings, Option<notice>)`, `save` atomic;
`strip_width(w,h,inches,scale) = 4.5 * diag/inches * scale` snapped to 8. Role ADC: position "bottom", partner
"utility". Tests: round trip; missing = defaults; corrupt = backup + notice; duplicate champion kept in the
highest group only; strip width for 2560x1440 at 34 in.

### Task 4: OP.GG
`opgg.rs` (compact-format parser, JSON-RPC over HTTPS accepting JSON or SSE, queries, disk cache 12 h, stale
used when offline), `tests/opgg.rs` with replies copied from real output and a local fake server.
Tests: nested lists parse; `Unknown champion`/garbage is `Missing` (not zero); name keys (`NUNU_WILLUMP`);
stale cache served when the server is down, and labelled; enemy-support rows never come from an ADC list (gap 27);
builds come from champion analysis (gap 28).

### Task 5: Data Dragon cache
`ddragon.rs`, `tests/ddragon.rs` against a fake server. `sync(base, dir) -> Result<Cache{patch, dir}>`.
Tests: first run downloads and writes WebP; same patch downloads nothing; new patch replaces and deletes old;
one failing image keeps the old cache; offline uses the old cache; no cache and offline is an error.

### Task 6: Pick rules
`picks.rs`, `tests/picks.rs`. `rank(&Context) -> Vec<Ranked{champion, group, score, reasons, thin, games}>`.
Tests: gaps 1, 2, 3; banned/taken/ally-locked skipped; main beats secondary when close; 20-game + 10-point
override; bad-matchup override; long range and escape beat short range into poke support with CC.

### Task 7: Support suggestion
`support.rs`, `tests/support.rs`. Pool = support's OP.GG champions (else saved list). Tests: only pool and
support-capable champions; banned/taken skipped; gap 5 (locked: none, message); gap 6 (empty pool message);
thin labelled; pairs with main-group ADCs.

### Task 8: Runes
`runes.rs`, `tests/runes.rs`. `validate(page, spells, &[RuneTree], allowed: &[BuildPage])`,
`data_page(&[BuildPage]) `, `changes(base, new) -> Vec<slot>`, `order_spells(spells, flash_on_f)`.
Tests: wrong slot, same tree twice, id not in data, wrong spell are rejected; Flash lands on the chosen key.

### Task 9: AI
`ai.rs`, `tests/ai.rs` against a fake server. `Advisor::new(key, model, base_url)`,
`pick(&PickRequest) -> Result<PickAdvice>`, `runes(&RuneRequest) -> Result<RuneAdvice>`; structured output,
8 s timeout, no retries. Tests: request headers/body (model, effort low, schema enum of allowed champions, no
key in body); good reply parses; refusal, max_tokens, bad JSON, 401, timeout are errors.

### Task 10: Engine
`engine.rs`, `view.rs`, `tests/engine.rs`. Tests: gaps 1, 7, 8, 9, 12, 24, and: data answer before any AI;
AI replaces it; AI request only when champions/bans/positions change; runes apply once at last lock when AI
answers, or at +8 s with the data page, then frozen; gap 10 (trade); gap 11 (no re-apply); auto-apply off
emits no Apply; own pick locked stops suggestions; no AI key makes no Ask effect.

### Task 11: League client actions
`client.rs`, `tests/client.rs` against a fake server: gameflow phase and map id, current summoner, region,
summoner by puuid (hidden name), `apply_runes` (reuse Peel page, else free slot, else overwrite chosen page,
else `NeedsPage(list)`), spells PATCH. Tests for each branch and a failing POST (error, nothing claimed).

### Task 12: App shell
`app/src-tauri/src/{lib,runtime,keys}.rs`. Poll loop, effect runner, commands (`get_view`, `get_settings`,
`save_settings`, `set_key`, `delete_key`, `key_status`, `champions`, `apply_now`, `choose_page`, `set_lane`),
`peelimg` protocol serving cached WebP (names validated), CSP, strip width from settings. `keys.rs` uses the
system keychain. Unit tests: image name validation (no path escape).

### Task 13: Screens
`app/src/{bridge.ts, scenes.ts, motion.ts, lib/*.svelte, screens/*.svelte}`, `app/e2e/layout.test.js`.
Load frontend-design first. Screens: champion select (3/2/1 columns), waiting, quiet, in game, settings.
`?scene=` fixtures drive tests and screenshots outside Tauri. Tests per scene at 480, 900, 1440 wide: grid,
type scale, shared column edges, no overlap, no clipped text, no sideways scroll. Screenshot and critique each.

### Task 14: Close
Live free smoke run of the data layer (`cargo run -p peel-core --example probe`); CI installs Chromium and runs
layout tests; green on both; Graphify; logic-gaps rows; owner-checks; stage-2.md; progress.md.

## Self-review
Spec sections 1-3, thin data, assets cache, settings sizes, keys, motion, layout: covered by tasks 1-13.
Not here (later stages): items, game plan, watch-out, live advice, strip content, lookup, review, group helper,
freshness beyond patch/game counts, open at login.
