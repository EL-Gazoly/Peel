# Checks only you can run

None of these has been run. They need your Mac, League, or your money.

## Set up (once)
Rust (rustup.rs), Node 22, Xcode command line tools (`xcode-select --install`), then in the repo:

    git pull
    (cd app && npm ci)
    (cd spikes && npm ci)

## 1. Champion select (stage 1, task 2)
    cargo run --bin watch_draft -- --record spikes/out/session.json
Play one draft game. Pass: every ban and pick is printed within 1 s, and swaps show. It checks every 0.5 s.
If League is not in `/Applications`, set `PEEL_LOCKFILE` to the full path of its `lockfile`.
The recorded file holds player names and ids. Do not commit it; hand it to a Claude session to turn into the
test fixture `crates/peel-core/tests/fixtures/session.json` with those removed (the current one is hand-made).

## 2. Your champions (tasks 3 and 4)
Put your three ADC groups and your duo's five supports in `spikes/groups.json` (now placeholders), then
    (cd spikes && npm run opgg)      # free

## 3. Claude response time (task 4): spends money
80 calls: 20 each for pick and runes, on Sonnet 5.6 and Haiku 5.5. I have not measured the cost;
with prompts of a few thousand tokens I expect well under US$1. Sign in with `ant auth login`,
or put `ANTHROPIC_API_KEY=...` in `spikes/.env` (ignored by git). Then:
    (cd spikes && npm run latency -- --yes)
Pass: at least 19 of 20 `ok` in each line. Results are in `spikes/out/latency.csv`. The script does not keep
the answers' text, so ask a session to add that if you want to read five of them for sense.

## 4. Strip over full-screen League (task 5)
    (cd app && npm run tauri dev)
Start a Practice Tool game in full screen, click **Show strip**.
Pass: the strip is visible just above the ability bar, and clicks and keys go to the game.
If it is hidden: try again with League in Borderless, and tell a session which of the two worked.
Still hidden: the next step is a non-activating panel (`tauri-nspanel`); after that, spoken alerts.
Note: the strip opens on the Mac's primary display, so make League's screen primary for this test.
On Windows, repeat once in Borderless and once in full screen.

## 5. Weight (task 6)
    (cd app && npm run tauri build)     # or download the installer from GitHub Actions
In the same Practice Tool scene, three times without Peel and three times with its window and strip open,
note: average frame rate, and memory and CPU in Activity Monitor (include the "Peel" web content processes).
Proposed limits: 250 MB in total, frame rate loss under 3%. Add the numbers to `stage-1.md`.

## Stage 2: champion select
None of this has touched a real League client, a Mac, the keychain or the Anthropic API.
Set up: open Peel, then **Settings**: your three ADC groups, your support's Riot ID (`name#tag`) and the
champions they play, your screen size, and which key Flash is on.

### 6. Champion select without a key (free)
Play a draft game (a custom lobby works for a first look; a normal draft for the rest).
- [ ] The window moves from "Waiting" to the champion select screen within 1 s.
- [ ] Only champions from your groups are suggested; a banned or picked one drops out.
- [ ] The enemy bot lane guess is right or can be corrected with the two dropdowns.
- [ ] Your support is named in the header once they show a champion.
- [ ] Champion, rune, spell pictures appear (the first start downloads about 1.3 MB of pictures).
- [ ] When you are not assigned ADC, Peel says so and suggests nothing.
- [ ] Leave a lobby (dodge): the screen returns to waiting with nothing left over.
- [ ] Your region: the support's and your own profile numbers appear ("Comfort: ..."). OP.GG region names for
      some servers may differ from the client's; tell a session your server if they never appear.

### 7. Runes and spells (free)
- [ ] **Apply all** creates or updates a page named "Peel: <champion>", selects it, and sets both spells.
- [ ] Flash is on the key you chose.
- [ ] With every rune page slot full, Peel asks which page to use and changes nothing before you answer.
- [ ] With **Auto-apply** on: applied once after the last lock; your own later edit to the page stays.
- [ ] After a champion trade it applies once for the new champion.

### 8. With Claude (spends money, only if you want it)
In **Settings**, save an Anthropic API key (check it appears in Keychain Access as `com.elgazoly.peel`, or in
Windows Credential Manager). A champion select makes a pick request each time the draft changes in a way that
matters and a rune request after you lock; I have not measured the cost.
- [ ] The pick's caption changes to "Claude's choice" and the reason makes sense.
- [ ] Runes show "Claude's page" within 8 s of the last lock, or stay on the most played page.
- [ ] Changed slots carry a ◆.
- [ ] Remove the key: the keychain entry is gone and Peel says advice comes from data and rules.
Also still worth running: check 3 above (response times).

### 9. Windows
Repeat 6 and 7 on Windows. If League is not in `C:\Riot Games`, set `PEEL_LOCKFILE`.

## Stage 3: live help
Read `riot-policy.md` first: turning live help on risks your account. None of this has seen a real game.
Everything is off until you turn it on in **Settings → Live help**. A Practice Tool game covers most of it.

### 10. Strip
- [ ] **Test strip** shows over full-screen League (check 4 above), and clicks go to the game.
- [ ] It is about 88 points tall (on the Linux test display it came out taller).
- [ ] **Move strip**, drag it, **Lock strip**: it stays there next game.
- [ ] With the strip switch on, it opens by itself in a game, is invisible while there is nothing to say, and closes after.

### 11. In a game (free without a key)
- [ ] With every switch off, the window says live help is off.
- [ ] Loading screen: game plan and watch-out card already there.
- [ ] The next item and its price match the shop; a bought item is ticked off; a different item of your own is respected.
- [ ] Recall advice never appears while dead or in the fountain, and is not nagging.
- [ ] **Timers.** The spawn times were checked against third-party guides only: check dragon 5:00 (then +5:00), grubs 8:00,
      herald 15:00, baron 20:00 (then +6:00), elder +6:00. Tell a session which are wrong (`live/alerts.rs`).
- [ ] Grubs: after killing them, check the timer stops mentioning them (the event name `HordeKill` is not in
      Riot's published sample).
- [ ] Fed players and item changes (anti-heal, Guardian Angel, Maw) look sensible.
- [ ] Close the League client during a game (if you use that option): Peel keeps going.
- [ ] Memory and CPU with live help on (check 5 above).

### 12. Claude game plan (spends money, only if you want it)
With a key saved and the game plan switch on, one request is made at the start of each game.
- [ ] The plan is replaced by "Claude's plan" within a few seconds and reads sensibly.

## Stage 4
Use an installed build (not `tauri dev`: a development build adds no login item).

### 13. Opens with League
- [ ] After the first start, Peel is in your login items; after logging in again it runs with no window.
- [ ] It appears at champion select, on the screen and place you left it, without taking the keyboard from League.
- [ ] Closing the window leaves it waiting; the menu bar or tray icon opens and quits it. On a Mac, check that
      Cmd+Q quits and clicking the Dock icon reopens.
- [ ] Starting Peel while it waits brings up the window, not a second copy.
- [ ] With **Open with League** off: the login item is gone and closing the window quits.

### 14. Lookup, review and group helper
- [ ] **Look up** a matchup; numbers and pictures appear.
- [ ] With a key (spends money): **Ask Claude to explain** answers sensibly.
- [ ] With **Review after the game** on, finish a real game: the review appears, says Won or Lost (tell a session
      if it says "Result not seen"), and the items line matches what you bought.
- [ ] Group helper: if it suggests a move, the game counts and win rates match your profile.

### 15. Weight
- [ ] Note memory and processor use in each state (waiting, champion select, game), and frame rate with and
      without Peel. Compare with `stage-4.md`; the proposed limits are 250 MB and 3%.

### 16. Logo
- [ ] Pick one of the three in `docs/design/`, or say what to change.

### 17. The new look
- [ ] In a real champion select: your teammates and enemies, "Ask for …", the splash art, the build order and
      the watch-out card match the game. On a 27-inch half screen, judge how much needs scrolling.
- [ ] The colours of your champions look right (`app/src/pairs.js` holds every pair; say which to change).
- [ ] Fonts and art look right on macOS and Windows.
- [ ] The strip reads well over bright scenes.

### Spoken alerts
Not built. They are only needed if check 10 fails in both full screen and Borderless. Tell a session if so.

## Installers
GitHub → Actions → latest `build` run → Artifacts (`peel-macOS`, `peel-Windows`). They are not signed:
on a Mac, open it with right-click → Open (or System Settings → Privacy & Security → Open Anyway);
Windows SmartScreen shows "More info → Run anyway".
