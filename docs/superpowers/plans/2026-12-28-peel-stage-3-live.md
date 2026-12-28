# Peel Stage 3: live game Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkboxes.

**Goal:** In-game help from the Live Client Data feed: item order, game plan, watch-out card, fed players, recall, timers, jungle reminders, the strip, and a switch for each, all off by default.

**Architecture:** `peel-core/src/live/` holds a synchronous `Session` (same shape as `engine.rs`: inputs in, `Effect`s out, `view()`), so it is tested without League. `runner.rs` polls the feed and does the I/O. Screens only draw `View.live`.

**Tech Stack:** Rust (reqwest, serde), Svelte 5, Tauri 2.

**Spec:** `docs/superpowers/specs/2026-12-28-lol-adc-companion-design.md`, `logic-gaps.md`, `../results/riot-policy.md`.

## Global Constraints
- Every live switch is off by default; off means not calculated, not shown, no AI request; all off means the feed is not read.
- Loopback only for the feed; no memory reading, screen capture, game input or cooldown tracking.
- No paid API in tests. No Riot art committed.
- Strip: one to three lines, changes only when something matters (no counting-down text).
- Contrast, 8-point grid, type scale and layout tests keep passing. Minimal styling, easy to restyle.

## Review Focus
- Feed unreadable or half-filled (loading screen, spectator, practice tool without positions): quiet view, no crash.
- Non-English client: champions and items matched by id, not by display name.
- Restart mid-game: everything rebuilt from the feed.
- A value hovering at a threshold (health) must not make the strip flicker.
- Long champion/item names at the narrowest strip: nothing clipped.

## Files
| File | Holds |
|---|---|
| `live/feed.rs` | `Game` parsed from `/liveclientdata/allgamedata` |
| `live/items.rs` | `ItemBook` from `item.json`; remaining cost, exclusive groups, sell choice |
| `live/order.rs` | full item order and in-game adjustments |
| `live/abilities.rs` | champion ability texts; watch-out choice |
| `live/plan.rs` | rule game plan |
| `live/alerts.rs` | fed, recall, objective and jungle alerts; strip lines |
| `live/mod.rs` | `Session`, `LiveView`, switches |

## Interfaces
```rust
pub struct Switches { strip, items, plan, watch_out, fed, recall, timers, jungle: bool } // settings.live
impl Switches { pub fn any(&self) -> bool }                     // ignores `strip`
feed::Game { time: f64, map: u32, me: Me, players: Vec<Player>, events: Vec<Event> }
feed::parse(json) -> Option<Game>                                // None: not ready / spectating
ItemBook::parse(item_json) -> Result<ItemBook,_>; get(id); cost_left(id, owned:&[u32]) -> u32
  conflicts(id, owned) -> bool; owns(id, owned) -> bool
stats::Query::Items{champion,position}; Data::Items(ItemBuild{starter,core,boots,fourth,fifth,sixth})
live::Effect { Fetch(Query), Abilities{champion:u32,key:String}, AskPlan{version:u64,request:PlanRequest} }
Session::new(switches, catalog, items, traits, has_ai)
  on_draft(&Draft, &Correction) / on_feed(Option<Game>) / on_data / on_abilities / on_plan_advice
  set_switches(..) / advance() -> Vec<Effect> / view() -> Option<LiveView>
```

## Tasks (each: failing test, implement, pass, commit)
- [ ] **1. Settings switches** (`settings.rs`): `live_switches_are_off_by_default`, old settings file without `live` loads.
- [ ] **2. Feed** (`live/feed.rs`, fixture built by test helper): parses me/players/events; non-English `championName` still yields the Data Dragon key from `rawChampionName`; missing `activePlayer` gives `None`.
- [ ] **3. Items** (`live/items.rs`): cost subtracts owned components once each; second boots, second Lifeline/Spellblade/Last Whisper conflict; upgraded form counts as owned; unknown id is harmless.
- [ ] **4. Statistics** (`opgg.rs`, `stats.rs`): parse starter/core/boots/fourth/fifth(last)/sixth.
- [ ] **5. Order** (`live/order.rs`): skips owned; never suggests a conflicting item; full inventory names what to sell; anti-heal, armor penetration, magic resist and survival adjustments each with a reason and the data alternative.
- [ ] **6. Watch-out and game plan** (`live/abilities.rs`, `live/plan.rs`, `ai.rs`): at most three abilities, hard crowd control first; unknown champion skipped; plan lines name wave goal, trade timing, spikes, jungler.
- [ ] **7. Alerts** (`live/alerts.rs`): gaps 17-21 and new ones; priority objective > recall > fed threat > jungle > level; at most two; texts ≤ 56 characters.
- [ ] **8. Session** (`live/mod.rs`): gap 22; restart mid-game; game end clears; AI plan asked once.
- [ ] **9. Runner and app** (`runner.rs`, `ddragon.rs`, `lcu.rs`, `lib.rs`, `strip.rs`): feed polled only with a switch on; strip opens and closes with the game; move-strip command; hidden ally not looked up.
- [ ] **10. Screens** (`Game.svelte`, `Strip.svelte`, `Settings.svelte`, `scenes.ts`, layout test).
- [ ] **11. Docs**: logic gaps, owner checks, results, progress; Graphify; CI green.

## Decisions
- No AI calls during the game except one optional game plan at its start. Spoken alerts are documented, not built (strip not yet proven to fail).
