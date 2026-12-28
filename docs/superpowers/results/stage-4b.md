# Stage 4b results: the approved look (2026-12-28)

## Done
- Champion select as in `docs/design/champ-select-reference.html`: splash art full bleed, both teams, pick and
  verdict, other picks, support picks, the whole rune page with spells and Apply, build order, max order,
  watch-out, lane plan and their team. Two colours per champion; Alegreya and Alegreya Sans shipped with their
  licences (`app/public/licences/`).
- The same style on the game screen, strip, settings, lookup, reviews, group helper, waiting screen and
  freshness label.
- Splash art and ability icons are fetched from Data Dragon when first shown, stored as WebP with the patch's
  cache, and never committed. One splash is on screen at a time; the app sends it with `no-store`.
- Colour pairs for every ADC in `app/src/pairs.js` (seven from the design, twenty hand-picked), each covered
  by contrast tests, including over splash art at its brightest.
- Impeccable: text only, pinned (see the roadmap).

## Checked here
| What | How | Result |
|---|---|---|
| New data (teams, verdict, plan, build, watch-out, damage, rune rows, splash) | `cargo test --workspace` against local fakes | 177 pass |
| Contrast for every champion's pair, fonts, grid, type scale, columns, nothing bare on the art | `npm test`, `npm run test:layout` | 66 and 46 pass |
| The real app on every screen, with real icons and splash art | `spikes/screens.py` on Linux, fake League client and game, real OP.GG and Data Dragon, no AI key | Judged by eye |

Screenshots contain Riot artwork, so they are not committed. To make them again (Linux, with Xvfb, xdotool,
ImageMagick and openssl):

```sh
cd app && npm ci && npx tauri build --no-bundle && cd ..
python3 spikes/screens.py target/release/peel-app docs/design/screens/local
```

The group helper and the error states were judged only in the browser preview (no profile data in the fake).

## In the reference, but the app cannot show it
| Reference | Why not | What is shown |
|---|---|---|
| "Biggest threat to you" | Nothing fetched says it | The watch-out card |
| "They are strongest early, you outscale them after 2 items" | No data by game length | Left out |
| "Updated 2 min ago" | Not tracked | The patch |
| Short watch-out advice ("Stand behind two minions") | Would be invented | The game's own sentence about the ability |
| Lane plan by level, and "buy at 1,300 gold" | The rules give no levels or gold | The rules' lines: early, trading, the wave, power spikes, jungler |
| Enemy roles (Top, Jungle, Mid) | The client hides them | Names only, and "Your lane" for the two judged to be in it |
| "Mostly physical damage" from fewer than three | Would be a guess | The counts only |
| A reason on every card ("Can escape Lux") | Only where the rules or Claude give one | The win rate; every reason on hover |

Aphelios shows an "Upgrade order" of letters, with no ability icons. Skill and max order, and each champion's
damage type, come from OP.GG (two new, free calls).

## Memory and processor (Linux, release builds, `spikes/measure-linux.py`, same fake game for both)
| State | Stage 4 | Stage 4b | Change | Stage 4b, started at login |
|---|---|---|---|---|
| League closed, waiting | 334 MB, 0.1% | 355 MB, 0.1% | +21 | 112 MB, 0.0% |
| League open, idle | 334 MB, 0.3% | 356 MB, 0.3% | +22 | 112 MB, 0.3% |
| Champion select | 377 MB, 0.7% | **470 MB**, 0.7% | **+93** | 465 MB, 0.7% |
| In a game, with strip | 464 MB, 0.5% | **568 MB**, 0.4% | **+104** | 554 MB, 0.5% |
| After the game | 377 MB, 0.3% | 474 MB, 0.3% | +97 | 469 MB, 0.3% |
| Window closed | 172 MB, 0.2% | 178 MB, 0.3% | +6 | 181 MB, 0.3% |

**This is well over the proposed 250 MB with a window open, and worse than before.** Processor use is unchanged.
Almost all of the rise is in the system's web view (main process about +6 MB). Trials in champion select, one
change at a time, each against about 510 MB (runs differ by some 15 MB):

| Without | Saves about | Kept? |
|---|---|---|
| Art layer pinned to the window | 30 MB | **Removed**: it now scrolls with the page |
| Art altogether | 35 MB | No more than the line above, so the art itself is cheap (one 1215-wide picture) |
| Soft glows | 20 MB | Kept: they are the look |
| All shadows | 35 MB | Kept |
| All pictures | 50 MB | Kept |
| Greyed unchosen runes, gradient name | nothing | Kept |

The rest is the larger page: two teams, both whole rune trees, about 60 pictures. Window size (400 to 1280
wide) makes no difference. Linux's web view is not macOS's or Windows'; measure there (check 15) before deciding.
If it matters, the next steps are: draw only the chosen runes, drop the glows, or close the window during games.

## Differences from the reference
- At 1280 × 880 the last panel (watch-out) runs a little past the bottom; the page scrolls.
- Text sizes and spacing follow the design's scale and grid, so they differ by a few points.
- Body text is slightly dimmer than the reference's (the design caps contrast at 15:1).
- The window now opens at 1280 × 880 (was 960 × 720), unless you have moved or sized it.
- Look up and Settings sit over the art in champion select.

## Not checked
A real League client or game, a Mac, Windows by hand, any Anthropic request (so no AI reason or white-glowing
rune was seen in the real app; the glow was seen in the preview).

## Decisions taken without the owner
- Art scrolls with the page instead of staying pinned, to save the 30 MB above.
- Impeccable installed as text only; its binary and hooks were not run.
- The lane note is shown only when there is no lane plan, which says the same at more length.
- The win-rate sentence is not repeated under a pick that already shows the number.
- The text weights are now 500, 700 and 800, those of the shipped fonts (design doc updated).
