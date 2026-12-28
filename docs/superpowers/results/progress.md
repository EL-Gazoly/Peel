# Progress

## Stage 1: feasibility tests (2026-12-28)

**Done**
- `crates/peel-core`: lockfile, champion select parsing, League client calls, `watch_draft` recorder.
- `app/`: Tauri 2 + Svelte test app with the click-through strip; on macOS it also joins full-screen spaces.
- `spikes/`: OP.GG probe (run), Claude latency probe (not run).
- CI for macOS and Windows with installer uploads. Run 52228669345 (commit e1a0ea0) passed on both and
  uploaded `peel-macOS` and `peel-Windows`. The installers are unsigned and have not been installed by anyone.
  The first Windows runs failed: a stale lockfile was not reported as "not running"; fixed.
- Graphify run on the code (no document extraction): no import cycles.
- Placeholder icon (`app/src-tauri/icon.svg`); logo proposals are still stage 4.

**Not verified:** everything in `owner-checks.md`. Nothing has touched a real League client or a Mac by hand.

**For the next stage**
- Read `stage-1.md`: no enemy-support numbers from OP.GG.
- The owner added UI rules during stage 1 (contrast, grid, type scale, motion). `app/src/tokens.css` and its
  contrast test exist. Still to do when real screens arrive: browser alignment tests, motion tokens with the
  `motion` package, text-size setting.
- `PEEL_LOCKFILE` overrides the lockfile path; League installed elsewhere on Windows needs it for now.
- Pull before pushing: the owner commits to `main` while sessions run.

**Decisions taken without the owner**
- Worked on `main` (CLAUDE.md).
- `tauri-nspanel` not added: it is only needed if the plain window fails the full-screen check. Instead a
  small macOS tweak sets the window level and collection behaviour.
- Placeholder ADC groups and supports in `spikes/groups.json`.
- README, documentation and how-it-works (plan task 7) are left to stage 5, as the roadmap says.
- Self-review only, no separate reviewer, to save tokens (owner asked for no subagents).
