# Roles Implementation Plan

> **For agentic workers:** executed natively (superpowers:executing-plans), test first.

**Goal:** Peel advises support, mid, jungle and top as well as ADC.
**Architecture:** `role::Role` holds what differs; engine and live session derive it each game.
**Spec:** `../specs/2026-12-29-roles-design.md`

## Global Constraints
ADC and ARAM behaviour and test expectations unchanged (except tests that asserted other roles stay quiet).
No paid API calls. Commit as the owner, straight to `main`.

## Review Focus
No position (custom/practice): usual role. Swap mid-select: new role's groups and runes. Enemy opponent
unknown: no matchup claim. Role with no groups: runes and items still shown. Old settings file: loads.

### 1. Foundation (`role.rs`, `lane.rs`, `settings.rs`, `picks.rs`, `support.rs`, `engine.rs`, `opgg.rs`)
`Role::of(position, usual)`, `Lane::opponent(role)`, `Settings::groups_for(role)`, `Query::LaneShare`,
team need. Tests: `tests/roles.rs`.
### 2. Items (`live/order.rs`, `opgg.rs`)
`order::Kit`; support starter and single items.
### 3. Live (`live/mod.rs`, `live/alerts.rs`, `live/plan.rs`, `runner.rs`, `lookup.rs`, `ai.rs`)
Role reminders, plan and review.
### 4. Screens (`app/src`)
Settings per role, usual role, ADC partner, titles, lane correction, lookup, scenes and screenshots.
