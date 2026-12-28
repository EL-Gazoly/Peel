# Stage 4 results: the rest of the app (2026-12-28)

## Checked here
| What | How | Result |
|---|---|---|
| Lookup, review, group helper, window rules, timers, roles | `cargo test --workspace` against local fakes | Pass |
| Freshness label, contrast | `npm test` | Pass |
| Grid, type scale, clipping, columns, including the new screens | `npm run test:layout` | Pass |
| The real app: champion select, game, strip, review saved after it | Linux release build, virtual display, fake League client and game, real OP.GG and Data Dragon, no AI key | Worked |
| Started with `--background`: no window until champion select | same | Worked |
| Close button: Peel stays and reopens at champion select | same | Worked |
| Screenshots judged by eye | lookup at 400 and 1440, reviews at 960, select, game | Fixed: low-data label was grey instead of the warning colour |

## Memory and processor (Linux, release builds, `spikes/measure-linux.py`)
Proportional memory of the app and its web processes; processor as a share of one core over 30 s.

| State | Before (stage 3) | Now, started at login | Now, opened by hand |
|---|---|---|---|
| League closed | 349 MB, 0.1% | **104 MB, 0.0%** | 344 MB, 0.1% |
| League open, idle | 350 MB, 0.2% | **104 MB, 0.2%** | 344 MB, 0.2% |
| Champion select | 378 MB, 0.5% | 362 MB, 0.5% | 368 MB, 0.6% |
| In a game, with strip | 473 MB, 0.3% | 460 MB, 0.4% | 461 MB, 0.4% |
| After the game | 383 MB, 0.3% | 369 MB, 0.2% | 374 MB, 0.3% |
| After closing the window | (quit) | 176 MB, 0.2% | |

- The saving is from having no window while waiting. One web process stays after the window is closed.
- Also: the League client's connection is now set up once, not on every look (every second or so).
- With a window open, Linux is **over the proposed 250 MB**. Nearly all of it is the system's web view; the strip
  adds about 90 MB more. Linux's web view is not macOS's or Windows', so these say nothing about your computers.
  Game frame rate has not been measured.

## Stage 3 weaknesses
- **Strip height.** Cause: Linux draws a window that cannot be resized at least 200 high (it was 520×200). It is
  now 520×88 on the virtual display. macOS and Windows have not been looked at.
- **Objective times.** Checked against third-party guides, which agree with what was there: dragon 5:00 then
  every 5:00, grubs 8:00 until 14:45, herald 15:00 until 19:45, baron 20:00 then 6:00, elder 6:00. **Not checked
  against Riot**: the League wiki could not be opened from here. Baron buff length and recall times were not
  checked. Sources: [unplayed.gg](https://unplayed.gg/blog/lol-objective-timers),
  [neuralboost.gg](https://neuralboost.gg/blog/league-of-legends-objective-timers-2026-dragon-baron-herald-voidgrubs),
  [guides-factory.com](https://guides-factory.com/guides/lol-objectives-guide). Swiftplay uses other times, so
  timers are now off in any mode but the normal rules and Practice Tool.

## Not checked
- A real League client or game, a Mac, Windows by hand, the keychain, any Anthropic request.
- Login item, tray icon, a second launch, window position being remembered: built, not tried.
- The `GameEnd` event and its `Result` come from Riot's published sample; a real game may end before Peel sees it.
- Group helper on a real profile.

## Decisions taken without the owner
- The review is a live switch ("Review after the game"), off by default: it reads the game feed. It shows nothing
  during a game. It comes from fixed rules, not Claude, and keeps the last 50 games without names.
- "Followed": whether you played Peel's first suggestion, whether Peel applied runes, and how many of the first
  four listed items you bought.
- "Open with League" is on by default, as the design has it. Release builds add a login item on first run.
- Group helper compares neighbouring groups only and shows the widest gap; "Keep both" is remembered.
- The lookup box treats a champion that is only a support as support; all others as ADC.
- Window position is remembered (`tauri-plugin-window-state`), so it reopens on your second screen.
- No restyle and no Impeccable here: you recorded the approved look while this stage ran, and it has its own
  stage (4b).

## Not done from the design
- The text-size and animation settings were already there; the runes column is still long (stage 4b).
