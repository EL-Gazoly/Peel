# Peel: League of Legends ADC companion design

Date: 2026-12-28. Status: draft for review. Nothing has been built.

## What it is and why

A private desktop app for Mac (MacBook Pro M4) and Windows, for one player who plays ADC, often on Discord with their support.
It replaces the browser lookups they do for builds and matchups, and helps them choose well within
champion select's time limits. Personal use only; not shared or sold.

## Screens

- Game screen: 34-inch. League runs in full screen.
- Second screen: 27-inch, usually split between Discord and this app (the app takes the browser's place).

## Features

### 1. ADC pick suggestion
- The player sets three groups (main, secondary, third), each with any number of ADCs.
- Only champions in these groups are ever suggested. Banned or taken champions are skipped.
- Within a group, the best for this game comes first. Between groups, if close, main beats secondary beats third.
- A lower group moves up if clearly better (at least 20 recent games on each champion compared and a
  10-point higher personal win rate), or if the higher-group options have a really bad matchup.
- Judged on: lane (against their ADC and support, with ours), survival (their dive, assassins, crowd control
  against the ADC's mobility and self-protection), and team needs (tanks, damage, engage).
- Shows the reason. Updates as picks appear; works with whatever is known so far.
- A recommendation is always ready before the player's turn (turn order can be swapped in the last 8 seconds).
  Instant data-and-rules answer first, AI answer replaces it when it arrives.
- No ban suggestions.

### 2. Support suggestion ("tell your support")
- The support's Riot ID is read automatically if visible, and can be saved once in settings.
- Suggests only champions the support already plays: comfort, strength against the enemy bot lane,
  pairing with the player's main-group ADCs.

### When matchup data is thin
- Do not rely on the numbers alone. The AI reasons from what each champion does: lane style (e.g. poke, all-in),
  range, crowd control and how to escape it, strengths, power spikes of both bot lanes, and who pairs well with whom.
- Say how the lane would likely be played.
- If the support has not picked, suggest an ADC and support pair. The group and support-pool limits still apply.
- Example: against Lux and Morgana (poke, crowd control), favour an ADC with enough range not to be poked down
  and a way to avoid or escape their crowd control.
- Label such advice as reasoning rather than statistics, with the low-data warning.
- Never collect our own match statistics for this.

### 3. Runes and summoner spells
- Full page: keystone, three primary runes, secondary tree with two runes, three stat shards, two spells. With icons.
- Data version shows at once when the last champion locks. AI version may replace it up to 8 seconds; after that
  the page is frozen. The player needs the rest of the 20 seconds (requirement: results within 10-12 s).
- Start computing before the last lock. Redo after a champion trade.
- AI may only choose runes and spells that appear in the data for that champion. Changed slots are marked with a reason.
- "Apply all" button, plus an Auto-apply switch: applies once per champion (AI page, or data page at 8 s).
  Uses the app's own rune page; if there is no free slot, ask once which to overwrite. Flash stays on the usual key.

### 4. Items and play-style
- Before the game: full item order, and a matchup game plan (play safe or aggressive, when to trade, wave goals
  such as push, slow push or freeze, level spikes, how their jungler usually threatens bot lane).
- "Watch out" card: two or three enemy abilities that matter most, shown during loading and kept afterwards.
- The app cannot see the wave, enemy health or cooldowns, or positions.

### 5. Live advice (each group of features has its own switch)
- Item order adjusts to the game, with short reasons and an alternative where it is a real choice.
- Who is fed, on both teams, from KDA, creep score, levels and item value; changes items and who to avoid or focus.
- Play-style updates and jungle reminders from the clock and feed (not real positions).
- Recall advice: enemy dead timers against recall plus walk back, own gold, health and mana.
- Objective timers (dragon and others) with what to do with the wave.
- Player buys and acts; the app never controls the game.

### 6. Lookup box
Any champion and bot-lane matchup, outside a game too. Data first; a button asks the AI to explain.

### 7. Post-game review
Result, what the player followed, and one thing to improve. Saved.

### 8. Group helper
Suggests moving an ADC up or down (same 20-game, 10-point rule). Changes groups only if the player agrees.

### 9. Freshness label
Patch and game count behind each suggestion, with a warning when low.

### 10. Opens with League
Waits in the background from Mac login, shows itself at champion select. Can be switched off.

## Views

- Strip on the game screen: one to three short lines, click-through, draggable, size slider, own switch,
  changes only when something matters. Starting position: centre, just above the ability bar, below the fight.
- Spoken alerts: built only if the strip cannot show over full-screen League (try Borderless first).
  Short, rare, mutable.
- Main window: lays itself out from its own size (three columns, two, or one). Every panel has a minimum
  width and height; below that it scrolls, urgent panels first. Content changes by stage (champion select, game,
  after game). Remembers its position. Pictures for champions, runes, spells and items.
- Settings: player types the game screen's size in inches; resolution is read from macOS.
  density = sqrt(width^2 + height^2) / diagonal inches; strip width = 4.5 in x density, plus the size slider.

## Name, logo and look

- Name: Peel (protecting your carry).
- Claude designs an original logo and app icon for it.
- The logo and interface are inspired by gaming and League's fantasy style. They do not copy Riot's logo,
  emblems or artwork, and the app does not present itself as a Riot product. Champion, rune, spell and item
  icons and champion splash art come from Data Dragon.
- The player approves mockups of the logo and main screens before they are built in.

## Approved look (owner, 2026-12-28)

Reference: `docs/design/champ-select-reference.html` (sample data, 1280 x 880; art is linked, not stored).
It sets the style for champion select, the game screen, settings, lookup and review.

- Champion select: your pick's splash art full bleed behind everything, darkened where text sits. Your team
  in a left column, theirs in a right column, the answer in the middle: pick, verdict, other picks, support
  picks, runes and spells with Apply, build order and skill order, watch-out. Lane plan sits under your team,
  their team summary under theirs.
- Fonts: Alegreya 800 for headings, Alegreya Sans 500 and 700 for the rest (SIL Open Font License; ship the
  font files and licence with the app, no network request for fonts).
- Base: background `#0a1020`, panel `#121b31`, line `#243252`, button text `#03121f`. Flat rounded panels,
  16 px radius.
- Fixed meanings: enemy red `#fb7185`, your support teal `#5eead4` with a dashed border while not picked,
  runes and spells changed for this game glow white.
- Two colours, OKLCH hues. Main (name, verdict, your slot, headings, Apply) at
  `oklch(.82 .16 h)`; second (runes, skill keys, end of the Apply gradient) at `oklch(.82 .14 h)`.
- They come from the splash art of the skin worn (changed 2026-12-29), in the window and on the strip.
  The panels, the strip and the backing behind bare text take the first hue at their navy lightness and
  strength. Only hues are read, so contrast holds: the tests check all 360.
- The table below stands while the art loads, when it has hardly any colour, and for the default skin.
  A champion with no row has its default art read. A chroma takes its parent skin's art.
- Approaches: read the hues in Rust from the cached art (picked); read them in the webview on a canvas
  (needs cross-origin setup and a second decode); a hand-written table per skin (too many skins).

| Champion | Main hue | Second hue |
|---|---|---|
| Aphelios | 262 | 215 |
| Varus | 305 | 355 |
| Jhin | 305 | 80 |
| Kai'Sa | 325 | 285 |
| Ezreal | 90 | 240 |
| Jinx | 355 | 230 |
| Caitlyn | 295 | 85 |

  Every other ADC gets a pair picked by hand in the same token file, from the champion's own look, and the
  owner may change any pair. Contrast tests cover every pair. Default for an unlisted champion: 305, 230.
- Splash art is fetched for champions when needed, cached as WebP like other assets; only the one on screen
  stays in memory. Without it the screen uses the plain background.
- The rules below still apply over the reference where they differ: 8-point grid (snap its 12 px gaps and
  uneven rows), minimum sizes with scrolling, contrast minimums, including text over splash art. The large
  pick name adds one size to the type scale: `hero`, 64 / 72, 800, for the champion-select pick only.
- Show only what the app really knows. A part with no data is hidden, never filled with invented text or
  numbers. Champions that do not level Q, W and E in an order (Aphelios) show their upgrade order instead.

## Mac and Windows

- One codebase for both. Mac comes first, since that is where the player plays.
- Keep what differs in one place: finding the League client, storing keys, opening at login, the strip over
  full screen, spoken alerts, and screen sizes and scaling. "Read from macOS" above means from the system.
- Run the first tests again on Windows before calling it supported; this needs a Windows PC.
- Windows uses Riot's kernel-level anti-cheat; check the strip and live features against it too.

## Light on the computer

Requirement: use as little memory, processor and graphics power as possible without changing results.

- While waiting for League: no windows open, only a small background process.
- Strip window exists only during a game.
- Load data only for the champions in this game and the player's groups; keep the rest on disk.
- Store icons on disk at the size shown; drop game data from memory after the game.
- React to changes rather than redraw constantly; read the live feed every second or two.
- No video, heavy animation or embedded web pages. The AI runs on Anthropic's servers, not this computer.
- Measure memory, processor use and game frame rate with and without the app. Set the limit from the first test.

## Ready for other roles

The first version is ADC only. Lay the foundation so other roles can be added after the tests without much
rewriting. Do not build them now.

- Shared by all roles: reading the game, statistics, AI, views, runes, items, live advice and review.
- Per role, kept in one place: champion groups, lane opponents and partners, what is judged when picking,
  and which partner gets a suggestion. ADC is the first such role definition.
- Settings and saved data record the role, not assume ADC.

Intended later:
- Jungle: balance the team, e.g. an AP pick if the team is nearly all AD.
- Top and mid: the same balance, plus a tank if the team lacks frontline.
- Support: the ADC plan reversed. The player picks from support groups and gets suggestions for their ADC.

## Dark mode and contrast

- The app is dark mode, and comfortable to look at for hours.
- Define all colours in one token file. A test computes the WCAG contrast ratio for every text, icon and control
  pair used, in all states, and fails below the minimum.
- Minimums: normal text 7:1 where it is read at a glance (strip, picks, runes, items), 4.5:1 elsewhere;
  large text, icons, borders of controls and focus marks 3:1.
- No pure black or pure white: dark grey backgrounds, off-white text, body text no higher than about 15:1.
- Colour is never the only signal; pair it with an icon or word.
- The strip has a solid enough background that its ratios hold over any game scene.

## Game assets: download once, cache

- Champion, item, rune and spell names, images and descriptions come from Riot Data Dragon. None are committed
  to the repo or bundled in the installer.
- On first run, download them, convert images to WebP and cache on disk. Check the latest version at startup;
  download again only when the patch changes, then delete the old cache.
- Ability details for a champion are fetched when first needed and cached.
- If offline or a download fails, keep using the previous cache. Never leave a half-written cache in use.
- Load only the images on screen into memory.
- Measured on patch 16.24.1: champion, Summoner's Rift item, rune and spell icons are about 8.5 MB as PNG and
  1.7 MB as WebP (quality 85).

## Layout grid and alignment

- 8-point grid for spacing, sizes and positions; 4-point half step only for icon and text spacing.
  Spacing values live in one token file. Screen-density scaling moves in whole grid steps.
- Automated browser tests render each screen and the strip at several widths and check: positions and sizes on
  the grid, shared edges aligned, no overlap, no clipped text, scrolling only below the minimum size.
- Also inspect screenshots by eye before calling a screen done.

## Type scale

Only these sizes, defined as tokens. Line heights sit on the 4-point step. Sizes in points.

| Token | Size / line | Weight | Use |
|---|---|---|---|
| hero | 64 / 72 | Alegreya 800 | The pick's name in champion select, your champion's in a game |
| display | 32 / 40 | Alegreya 800 | The verdict, the last game's result, a looked-up champion |
| title | 24 / 32 | Alegreya 800 | Screen titles, next item on the strip |
| heading | 20 / 28 | Alegreya 800 | Panel headings |
| name | 16 / 24 | Alegreya 800 | Champion, skill and rune tree names |
| body-large | 16 / 24 | Alegreya Sans 500 or 700 | Strip lines, reasons |
| body | 14 / 20 | Alegreya Sans 500 or 700 | Explanations, buttons |
| caption | 12 / 16 | Alegreya Sans 500 | Labels and freshness only; never on the strip |

Stage 4b set the weights to the three the approved fonts are shipped in.

- Nothing below 12. Numbers use tabular figures so timers and gold do not jump.
- A text-size setting and screen density scale the whole set together, keeping the grid.
- The alignment tests fail on any size outside this scale.

## Motion

- Smooth transitions throughout, using Motion (`motion` package, from the makers of Framer Motion) with Svelte.
  Framer Motion itself needs React.
- Animate screen and stage changes, panel reflow, picks and items changing, buttons, switches and alerts.
- 150 to 250 ms; animate only transform and opacity; timing values are tokens.
- Never delay information or a click. The pick and rune answers are usable the instant they appear.
- Strip: short fade or slide only when its content changes. No looping animation anywhere.
- Follow the system's reduce-motion setting and offer an off switch. Nothing animates while hidden.
- Include animation in the memory, processor and frame-rate measurements.

## Logical gaps

Expected behaviour is in `logic-gaps.md`. Each row needs a test. Every stage looks for more: run the flows
with awkward inputs, add each gap found to the list, then fix it.

## Data and services

- Champion select: League client's local interface (not officially supported by Riot for outside apps).
- In game: League's local Live Client Data feed.
- Statistics: OP.GG's MCP server (personal, non-commercial use). Riot Data Dragon for icons and item data.
- Own match history: Riot personal API key (or OP.GG if enough).
- AI: Anthropic API, player's own key. Sonnet 5.6 at low effort for champion select, Haiku 5.5 if too slow;
  a stronger model may be used where seconds matter less. The app sends current numbers with each request.
  Ask again only when something that matters changes. Without the AI, data-and-rules answers still work.
- Keys are stored privately on the Mac, never in chat or in code.
- Champion traits (range, poke, dashes, mobility, crowd control, escapes, dive, power spikes) come from a small editable table in the app.

## Approaches considered

Statistics source:
- OP.GG server (chosen): ready matchups, builds, synergies; depth not yet verified.
- Own collection from Riot's API: any question we like, but far less data under a personal key.
- Scraping other sites: fragile, may break their terms.

Deciding:
- Data plus fixed rules plus AI (chosen): AI weighs team compositions and explains; rules enforce the hard limits.
- Data and rules only: free and instant, weak at unusual compositions. Kept as the fallback.
- AI only: can be behind the current patch.

Display:
- Normal window on the second screen plus a small strip (chosen).
- Window only: forces looking away. Phone screen: needs the same network. Rejected.

Language and framework (decided):
- Tauri 2. Rust for reading the game, data, AI requests and rules; TypeScript with Svelte for the screens.
- Chosen over Electron (heavier: ships a whole browser) and an all-Rust interface (rich layouts take much more work).
- The web view differs between Mac and Windows; test both. Test the strip over full screen early.

## Protecting the code

- Release builds: Rust compiled with symbols stripped; screen code minified; no source maps; developer tools off.
- This makes the code hard to read, not impossible to recover.
- No API key is ever built into the app; each user's keys stay on their computer.
- The repo stays public for now (player's decision), so the source is readable on GitHub.

## Order of work

1. Tests first: read champion select on this Mac; OP.GG matchup depth for the player's ADCs; time AI requests
   against the 8-second limit; strip over full-screen League.
2. Picks, support suggestion, runes and spells.
3. Strip and live advice.
4. Lookup, review, group helper and the rest.

## Risks

- Riot rules: third-party search summaries say Riot objects to apps that draw conclusions for the player during
  a game. Live advice (recall, timers, live items, fed alerts, strip tips) may break this and could get the
  account banned. Private use does not exempt it. Riot's policy has not been read directly; read it before building
  the live features. Player's decision: build the live features whatever it says, each with an on/off switch,
  accepting that the account could be banned. Switches start off (proposed). The app is not designed to hide
  from anti-cheat.
- A patch can break the champion select interface.
- Exact two-against-two matchup data will often be too thin; score the parts separately and combine.

## Not doing

Ban suggestions; watching the minimap or screen to find the jungler; anything that reads game memory or plays for
the player.

## Later

Manual champion entry (only if reading champion select fails), own history against a matchup, weekly summary.

## Left to the builder

Scoring weights; what counts as "close" or a "really bad" matchup; "recent" period for personal games;
walk-back time estimate; panel design.
