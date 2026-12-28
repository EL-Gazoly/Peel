# Stage 5 results: documentation and final review (2026-12-28)

## Done
- [README](../../../README.md), [documentation](../../documentation.md) and
  [how-it-works](../../how-it-works.html); the [owner's checks](owner-checks.md) rewritten in order.
- A review of the Rust engine, the shell and the screens against the design and the logic gaps.

## Fixed in the review (each with a test that failed first; gaps 80 to 85)
| Bug | Effect before |
|---|---|
| The game plan was requested during champion select | A paid request made for a champion only hovered, with their lane half known, and even in a game Peel stays quiet in |
| Saving any setting dropped Claude's answers | Ticking Auto-apply asked again (paid), and could replace Claude's applied rune page on screen with the default |
| "Applied to League" outlived the page it was about | It could show beside a page that was never applied |
| Correcting one bot lane role to the other champion | Both roles became the same champion |
| Cached OP.GG numbers in a game and in Look up were unlabelled | Old numbers looked current |
| Two of one champion (One for All), or a repeated line from Claude | The list crashed the screen's update |

## Found, not fixed
| What | Note |
|---|---|
| **Memory is well over 250 MB with a window open**: 470 MB champion select, 568 MB in game (Linux) | The look was not changed to fix it. Options in `stage-4b.md` |
| A new League patch is only picked up when Peel starts | It normally runs for days. Quit and reopen after a patch |
| The Mac build is not signed at all | macOS may call it "damaged"; the README gives the command. Ad-hoc signing (`bundle.macOS.signingIdentity: "-"`) would likely avoid it; not changed, as it cannot be tried here |
| Killing one grub stops the grubs timer mentioning the others | The feed's grub events have not been seen |
| A new strip width applies the next time the strip opens | Press Hide, then Test strip |
| The statistics cache is never pruned | Small files; delete `stats/` if wanted |
| Two first requests for one picture at once can leave letters instead of it | Rare; the next start shows it |
| Motion covers entrances, not reflow or stage changes as the design asks | Cosmetic |
| Layout and probe-script tests do not run in CI | An earlier progress note said the layout tests did; they do not |
| Spoken alerts, a chosen logo and icon | Not built; waiting for the owner |

## Checked here
| What | How | Result |
|---|---|---|
| Rust | `cargo fmt --check`, Clippy, `cargo test --workspace` | 185 pass |
| Screens | `npm test`, `npm run check`, `npm run test:layout` | 67 and 50 pass |
| Probe scripts | `npm test`, `npm run check` in `spikes/` | 11 pass |
| How-it-works | Chromium from a local file at 320, 375, 800, 900 and 1440: off-screen, clipped, overlapping, network | None; judged by eye at 375 and 1440 |
| Graphify | `graphify update .` | 1825 nodes; one reported cycle, `images.rs` and `lib.rs`, with no `crate::` use behind it |
| Claude request shape | API reference (not a live call) | Effort, JSON schema and fallback are accepted for the models offered |

## Not checked
Everything in `owner-checks.md`: a real League client or game, a Mac, Windows by hand, the keychain, any
Anthropic request, the install steps in the README.

## CI
Run 52287486213 on commit `885be82` (all the code of this stage) passed on macOS and Windows and uploaded
`peel-macOS` and `peel-Windows`. Later commits change documents only, which do not build. The macOS job
that was cancelled on `17b62c6` had found no runner.

## Decisions taken without the owner
- Claude's game plan now arrives just after the game starts instead of possibly on the loading screen.
- A settings save asks Claude again only if it changes the question, or the last request failed.
- The clone's local `main` was an old copy with unrelated history; it was pointed at `origin/main`.
