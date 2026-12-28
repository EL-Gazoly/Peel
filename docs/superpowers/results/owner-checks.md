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

## Installers
GitHub → Actions → latest `build` run → Artifacts (`peel-macOS`, `peel-Windows`). They are not signed:
on a Mac, open it with right-click → Open (or System Settings → Privacy & Security → Open Anyway);
Windows SmartScreen shows "More info → Run anyway".
