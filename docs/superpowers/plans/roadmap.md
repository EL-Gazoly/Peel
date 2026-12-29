# Peel: build roadmap

Owner's instruction (2026-12-28): build the whole app unattended, one new session per stage.
This replaces the stage 1 plan's "stop and discuss" step. Checks that need the owner's Mac, League,
accounts or money are not run: write them up in `docs/superpowers/results/owner-checks.md`.

| Stage | Scope | Plan |
|---|---|---|
| 1 | Scaffold (Cargo workspace, Tauri 2 + Svelte), League client and draft reading, test probes, strip window, CI builds for macOS and Windows | `2026-12-28-peel-stage-1-tests.md` |
| 2 | ADC groups and settings, data layer (OP.GG, Data Dragon), rules and AI picks, support suggestion, thin-data reasoning, runes and spells with auto-apply | write it in the stage |
| 3 | Game feed, items, game plan, watch-out card, fed players, recall, timers, jungle reminders, strip, live switches (off by default) | write it in the stage |
| 4 | Lookup box, post-game review, group helper, freshness label, opens with League, logo and UI polish, memory use, role foundation check | write it in the stage |
| 4b | Apply the approved look to every screen and the strip (design doc, "Approved look") | write it in the stage |
| 5 | README, `docs/documentation.md`, `docs/how-it-works.html` with diagrams, final review | stage 1 plan, task 7 |

Logo: provide original proposals in `docs/design/` for the owner to approve.

## Handover
Each stage ends by adding a short entry to `docs/superpowers/results/progress.md`: done, not verified,
and anything the next stage must know. Commit and push small, so work survives if a session stops early.

## Stage 4 polish: Impeccable
The owner asked for `pbakaus/impeccable` in the polish stage.
1. Get it from https://github.com/pbakaus/impeccable only. Read its skill files and any scripts or hooks before
   installing; if something runs code or sends data unexpectedly, do not install it and tell the owner.
2. Install into the project (`.claude/`), pinned to the reviewed commit, and record that commit here.
3. Run its audit and polish steps on every screen and the strip. The design's rules override its suggestions.
4. Commit it separately from the UI changes it leads to.

**Done in stage 4b**, pinned to commit `4216d6b1d942f86182a098b63badabaff4019138`, text only: the playbooks are
in `.claude/skills/impeccable/`. Its launcher (downloads and runs a binary), hooks and browser scripts were not
installed; its binary checks for updates daily and can send telemetry. Say if you want the full tool anyway.

After stage 5: ARAM and ARAM: Mayhem (`../specs/2026-12-29-aram-design.md`), then support, mid, jungle and top
(`2026-12-29-peel-roles.md`).
