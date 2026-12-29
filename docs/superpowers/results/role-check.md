# Role foundation check (stage 4)

The design asks that other roles can be added later without much rewriting. Checked by reading every place the
code names a position.

## In place
- `role.rs` holds the positions: the player's, the partner's, and the statistics source's names for both.
- Champion select, picks, support suggestion, lane guess, live alerts and the runner now use it; no other Rust
  file names "bottom", "utility", "adc" or "support" as a position.
- Settings store champion groups per role (`role_groups`), and saved reviews record the role.
- Rune, item, review and lookup code take the champion and position from outside.

## Still shaped for ADC: a second role must change these
| Where | What | Needed for another role |
|---|---|---|
| `role.rs` | One constant, `ADC`, used directly | Pick the role from `settings.role` and pass it in |
| `picks.rs` `shape` | What is judged: range, escapes, their divers | A judgement per role (team damage, frontline) |
| `lane.rs` | Guesses a two-player enemy bot lane | One opponent for top and mid; a jungler has none |
| `support.rs` | Suggests the lane partner's champion | Becomes "suggest my ADC" for support; nothing for solo lanes |
| `engine.rs`, `live/` wording | "ADC", "your support", bot lane sentences | Words from the role |
| `live/alerts.rs` | Recall window looks at the enemy bot lane; walk time to bot | Per role |
| Screens | Headings name the ADC and support | Words from the snapshot |

Nothing was built for other roles. (Since built: see `../specs/2026-12-29-roles-design.md`.)
