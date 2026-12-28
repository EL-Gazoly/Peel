# Peel Stage 1: Feasibility Tests Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Prove on the player's Mac that champion select can be read, OP.GG data is deep enough, Claude answers within 8 seconds, the strip shows over full-screen League, and the app stays light.

**Architecture:** A Cargo workspace with a `peel-core` library (kept for the real app) and a minimal Tauri 2 app for the strip. The two service probes are throwaway TypeScript scripts in `spikes/`.

**Tech Stack:** Rust, Tauri 2, TypeScript, Svelte, Node 20+, `reqwest`, `serde`, `@modelcontextprotocol/sdk`, `@anthropic-ai/sdk`.

**Spec:** `docs/superpowers/specs/2026-12-28-lol-adc-companion-design.md`

**Needs:** Tasks 2 to 6 have manual checks that must run on the Mac with League (M4 MacBook Pro), with Rust, Node and the Xcode command line tools installed.

## Global Constraints

- Graphify: install the official package `graphifyy` (two y's, from Graphify-Labs/graphify) with `uv tool install graphifyy`,
  then `graphify install`, before Task 1. Run it after every stage. `graphify-out/` goes in `.gitignore`.

- Repo: `https://github.com/EL-Gazoly/Peel.git` (public). Push straight to `main`; no `claude/` branches or commit names.
- Commits are authored and committed as the player only: no Claude author, co-author, signature or session trailer.
  Record this rule in the repo's `CLAUDE.md` in the first commit.
- One commit per related set of files.

- "results within 10-12 s"; AI answer is used only if it arrives within 8 seconds.
- Models: `claude-sonnet-5-6` at effort `low`; `claude-haiku-5-5` if too slow.
- Keys are never in chat, code or git. `.env` and `spikes/out/` are in `.gitignore`.
- The app never controls the game, reads game memory or captures the screen.
- Do not hide from anti-cheat.
- Memory, processor use and frame rate are measured with and without the app.

## Review Focus

- League closed, or a stale lockfile left behind: report "not running", no crash (Task 1).
- Enemy champions not yet visible, or enemy roles empty: draft still parses (Task 2).
- OP.GG returns an error or no games for a pair: recorded as "no data", not as 0% (Task 3).
- Claude is late, refuses, or returns a champion outside the groups: counted as a failure (Task 4).
- Strip takes a click or keyboard focus during a fight: it must not (Task 5).

---

### Task 1: Find the League client

**Files:** Create `.gitignore`, `Cargo.toml` (workspace), `crates/peel-core/{Cargo.toml,src/lib.rs,src/lockfile.rs}`

**Interfaces:**
- Produces: `pub struct ClientAuth { pub port: u16, pub password: String }`; `pub fn parse_lockfile(text: &str) -> Option<ClientAuth>`; `pub fn default_lockfile_path() -> PathBuf` (macOS: `/Applications/League of Legends.app/Contents/LoL/lockfile`; override with env `PEEL_LOCKFILE`).

- [ ] **Step 1: `git init`, create the workspace and write the failing tests**

```rust
#[test] fn parses_lockfile() {
    let a = parse_lockfile("LeagueClient:1234:50123:s3cret:https").unwrap();
    assert_eq!((a.port, a.password.as_str()), (50123, "s3cret"));
}
#[test] fn rejects_partial_lockfile() {
    assert!(parse_lockfile("").is_none());
    assert!(parse_lockfile("LeagueClient:1234").is_none());
}
```

- [ ] **Step 2:** Run `cargo test -p peel-core`. Expected: FAIL (function missing).
- [ ] **Step 3:** Implement both functions in `lockfile.rs`. The format is `name:pid:port:password:protocol`.
- [ ] **Step 4:** Run `cargo test -p peel-core`. Expected: PASS.
- [ ] **Step 5:** Commit `feat: locate the League client`.

### Task 2: Read champion select

**Files:** Create `crates/peel-core/src/{draft.rs,lcu.rs}`, `crates/peel-core/src/bin/watch_draft.rs`, `crates/peel-core/tests/fixtures/session.json`

**Interfaces:**
- Consumes: `ClientAuth`, `default_lockfile_path`.
- Produces: `pub struct Player { pub cell_id: i64, pub champion_id: Option<u32>, pub position: Option<String> }`; `pub struct Draft { pub my_cell: i64, pub mine: Vec<Player>, pub theirs: Vec<Player>, pub banned: Vec<u32> }`; `pub fn parse_session(json: &str) -> Result<Draft, serde_json::Error>`; `pub async fn fetch_draft(auth: &ClientAuth) -> Result<Option<Draft>, LcuError>` (`None` when not in champion select; `LcuError::NotRunning` on refused connection).

- [ ] **Step 1: Write the failing tests** with a hand-made fixture using fields `localPlayerCellId`, `myTeam[]`, `theirTeam[]` (`cellId`, `championId`, `assignedPosition`), `bans.myTeamBans`, `bans.theirTeamBans`.

```rust
#[test] fn unpicked_and_unlabelled_are_none() {
    let d = parse_session(include_str!("fixtures/session.json")).unwrap();
    assert_eq!(d.theirs[0].champion_id, None);   // championId 0 in fixture
    assert_eq!(d.theirs[0].position, None);      // "" in fixture
    assert_eq!(d.mine[0].position.as_deref(), Some("bottom"));
    assert_eq!(d.banned, vec![157, 238]);
}
#[tokio::test] async fn closed_port_is_not_running() {
    let auth = ClientAuth { port: 1, password: "x".into() };
    assert!(matches!(fetch_draft(&auth).await, Err(LcuError::NotRunning)));
}
```

- [ ] **Step 2:** Run `cargo test -p peel-core`. Expected: FAIL.
- [ ] **Step 3:** Implement. `GET https://127.0.0.1:{port}/lol-champ-select/v1/session`, basic auth user `riot`; 404 means `None`. The certificate is self-signed: relax verification only in this loopback client.
- [ ] **Step 4:** Make `watch_draft` poll every 500 ms, print changes with milliseconds, and with `--record <file>` save the raw JSON.
- [ ] **Step 5:** Run `cargo test -p peel-core`. Expected: PASS.
- [ ] **Step 6 (on the Mac):** Run `cargo run --bin watch_draft -- --record spikes/out/session.json` through one draft game. Pass: every ban and pick appears within 1 s, and swaps show. Replace the hand-made fixture with the real one (remove player names and ids), rerun tests.
- [ ] **Step 7:** Commit `feat: read champion select`.

### Task 3: OP.GG data depth (throwaway)

**Files:** Create `spikes/package.json`, `spikes/opgg.ts`, `spikes/groups.json`

**Interfaces:** Produces `spikes/out/opgg-tools.json` (tool names and input schemas) and `spikes/out/opgg-matchups.csv` with columns `adc,enemy,enemy_role,games,win_rate`.

- [ ] **Step 1:** Ask the player for their three ADC groups; store as `{"main":[],"secondary":[],"third":[]}`.
- [ ] **Step 2:** In `opgg.ts`, connect to `https://mcp-api.op.gg/mcp` (Streamable HTTP), call `listTools` and save the result.
- [ ] **Step 3:** Using the saved schemas, call `lol_get_champion_analysis` and `lol_get_lane_matchup_guide` for each grouped ADC against Draven, Caitlyn, Leona, Nautilus, Lux and Morgana, and synergies with five supports the player's duo plays. An error or missing number writes an empty cell, never 0.
- [ ] **Step 4:** Run `npx tsx opgg.ts`. Pass: at least 70% of pairs have a win rate from 200 games or more. If game counts are not offered at all, record that: the freshness label then needs another source.
- [ ] **Step 5:** Commit `spike: OP.GG depth`.

### Task 4: Claude response time (throwaway)

**Files:** Create `spikes/latency.ts`, `spikes/cases.json`

**Interfaces:** Consumes `spikes/groups.json` and Task 3's numbers. Produces `spikes/out/latency.csv`: `model,task,ms,ok,reason`.

- [ ] **Step 1:** Write 5 draft cases in `cases.json`, including Lux + Morgana with thin data and one with three divers.
- [ ] **Step 2:** For two tasks (pick: `{champion, reason}`; runes: full page and two spells), call the Messages API with structured output (`output_config.format`), `output_config.effort: "low"`, `{timeout: 8000, maxRetries: 0}`. Credentials come from `ant auth login` or `ANTHROPIC_API_KEY` in `.env`.
- [ ] **Step 3:** `ok` is false on timeout, `stop_reason` other than `end_turn`, unparsable output, or a champion outside the groups.
- [ ] **Step 4:** Tell the player this spends a small amount of money and get their yes. Run 20 calls per model per task from the Mac. Pass: at least 19 of 20 are `ok`. Also have the player read 5 answers and say whether the advice makes sense.
- [ ] **Step 5:** Commit `spike: Claude latency`.

### Task 5: Strip over full-screen League

**Files:** Create a Tauri 2 + Svelte app in `app/` (`src-tauri/src/strip.rs`, `src/Strip.svelte`, `tauri.conf.json`)

**Interfaces:** Produces `pub fn open_strip(app: &tauri::AppHandle) -> tauri::Result<()>` and `close_strip(app)`.

- [ ] **Step 1:** Scaffold the app and add it to the workspace.
- [ ] **Step 2:** `open_strip` builds a window with no decorations, transparent (`macOSPrivateApi: true`), always on top, not focused, visible on all workspaces, and `set_ignore_cursor_events(true)`. It shows three fixed lines of sample text, centred above the ability bar.
- [ ] **Step 3 (on the Mac):** Run `npm run tauri dev`, start a Practice Tool game in full screen. Pass: the strip is visible, clicks and keys go to the game.
- [ ] **Step 4:** If it is hidden, make it a non-activating panel that joins full-screen spaces (`tauri-nspanel`) and repeat Step 3. If still hidden, repeat in Borderless. Record which worked; if none, the spec's spoken alerts replace the strip.
- [ ] **Step 5:** Commit `feat: game strip test`.

### Task 6: Weight and results

**Files:** Create `docs/superpowers/results/stage-1.md`

- [ ] **Step 1:** Build with `npm run tauri build`.
- [ ] **Step 2 (on the Mac):** In the same Practice Tool scene, record average frame rate, and memory and CPU in Activity Monitor, three times each without Peel and with its window plus strip. Count the web view processes too.
- [ ] **Step 3:** Write each test's result, pass or fail, and what changes in the design. Proposed memory limit: 250 MB in total; frame rate loss under 3%.
- [ ] **Step 4:** Commit `docs: stage 1 results`, then stop and discuss before planning stage 2.

### Task 7: Documentation (after the other tasks, updated after each later stage)

**Files:** Create `README.md`, `docs/documentation.md`, `docs/how-it-works.html`

- [ ] **Step 1:** `README.md`: what Peel is, features (marked built or planned), setup on Mac, how to run each test, privacy and Riot account risk.
- [ ] **Step 2:** `docs/documentation.md`: architecture, each module and its interfaces, data sources, decisions and test results.
- [ ] **Step 3:** `docs/how-it-works.html`: a self-contained page with diagrams and explanations of the system parts, champion select flow, the 8-second AI fallback and live advice (marked planned until built).
- [ ] **Step 4:** Open the HTML in a browser, check every diagram renders, then commit each document separately and push.
