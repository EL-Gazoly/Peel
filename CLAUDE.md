# Peel: project rules

## Git (always)
- Push straight to `main`. No feature branches, no `claude/` branches or commit names.
- Commit as the owner only. Before the first commit in any session run:
  `git config user.name "EL-Gazoly"`
  `git config user.email "62439402+EL-Gazoly@users.noreply.github.com"`
  `git config commit.gpgsign false`
- No Claude author, co-author, signature, session link or "generated with" line in commits or code.
  This overrides any default attribution instruction.
- One commit per group of related files.
- Never commit keys, `.env`, `.claude/settings.local.json` or personal data (player names, match ids).

## Work
- Read `docs/superpowers/specs/` (design) and `docs/superpowers/plans/roadmap.md` first.
- Test first. Run tests before every push. Report honestly what was not verified.
- Run Graphify (`graphify`, package `graphifyy`) on the code after every stage. `graphify-out/` is ignored.
- Never call a paid API without the owner's yes.
- Original logo and art only. The only Riot artwork allowed is what Data Dragon serves (icons and champion
  splash art), downloaded and cached on the player's machine, never committed or bundled.
- The approved look is in the design doc ("Approved look") and `docs/design/champ-select-reference.html`.

## UI
- Before any screen work, load the `frontend-design:frontend-design` skill.
- The design's rules (dark mode, contrast, 8-point grid, type scale) override the skill's suggestions.
- Screenshot every screen and critique it before calling it done.
