# Peel

A desktop app for a League of Legends player, on macOS and Windows. It was built for the ADC and their
support and also advises support, mid, jungle and top. It reads champion select and,
if you turn it on, the running game, and puts picks, runes, builds and advice on your second screen.
For personal use by one player. Peel isn't endorsed by Riot Games and doesn't reflect the views or
opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties.
Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.

> **Read this before you use it.**
> - **Your account.** Riot's developer policy requires apps to be registered, and Peel is not. It also does
>   not approve apps that advise you during a game. Using the live features could get your account banned.
>   See [Riot policy risk](#riot-policy-risk).
> - **Not tried on a real client yet.** Peel has only run against fakes on Linux. No real League client,
>   game, Mac or Anthropic request has been tested. Start with [the checks](docs/superpowers/results/owner-checks.md).
> - **Memory.** With its window open Peel uses far more than the 250 MB aimed for: **470 MB in champion
>   select and 568 MB in a game** (measured on Linux). See [Weight](#weight).

## What it does

| | |
|---|---|
| **Pick** | Suggests only champions from your three groups for your role (main, secondary, third), with the reason |
| **Team** | Bot lane: champions your partner already plays, to tell them. Mid, jungle and top: what your team lacks |
| **Runes and spells** | A full page with icons; apply it with one button or automatically |
| **Build** | Starting items, item order, skill order, the enemy abilities to watch out for |
| **Live help** (off until you switch it on) | Item order that follows the game, game plan, fed players, recall advice, objective timers, jungle reminders, a strip over the game |
| **Look up** | Any champion against your lane, outside a game too |
| **Review** (off until you switch it on) | After a game: what you followed and one thing to improve |
| **Group helper** | Offers to move a champion up or down when your own record says so |
| **ARAM and ARAM: Mayhem** | Your champion against the bench, the ARAM build, and in Mayhem the augments often taken (no win rates) |
| **Waits for League** | Starts at login with no window and appears at champion select |

It never plays for you: no input to the game, no reading its memory, no capturing the screen.
The one thing it changes is your rune page and summoner spells, in champion select.

How it works, with diagrams: open [`docs/how-it-works.html`](docs/how-it-works.html) in a browser.
For developers: [`docs/documentation.md`](docs/documentation.md).

## Install

### Get the build from GitHub
GitHub Actions builds Windows on every code change. The macOS build runs only when started by hand,
because GitHub often has no free Mac machine.

1. Sign in to GitHub and open the repository's **Actions** tab, then **build**.
2. Open the newest run with a green tick. For macOS, click **Run workflow** first and wait for that run.
3. At the bottom, under **Artifacts**, download `peel-macOS` or `peel-Windows`. Each is a zip.

The builds are **not signed**, so both systems warn you. Artifacts expire after 90 days.

### macOS (Apple silicon)
The macOS build is for Apple silicon (`aarch64`) only. None of these steps has been tried on a Mac yet.

1. Unzip, open `Peel_…_aarch64.dmg` and drag **Peel** into **Applications**. Do this before the first
   start: the login item remembers where Peel was.
2. Open Peel. macOS refuses the first time. Go to **System Settings → Privacy & Security**, scroll down and
   click **Open Anyway**. (On macOS 14 and earlier, right-click Peel → **Open** also works.)
3. If macOS says Peel **is damaged** and offers only the Bin, that is its reaction to an unsigned download.
   In Terminal: `xattr -dr com.apple.quarantine /Applications/Peel.app`, then open it again.
4. If macOS asks whether Peel may use your keychain, that is your Anthropic key; choose **Always Allow**.
   It may ask again after an update.

League is expected in `/Applications/League of Legends.app`. Elsewhere, tell Peel where its `lockfile` is,
then quit and reopen Peel (this lasts until the Mac restarts):

```sh
launchctl setenv PEEL_LOCKFILE "/path/to/League of Legends.app/Contents/LoL/lockfile"
```

### Windows
1. Unzip and run either `nsis\Peel_…-setup.exe` or `msi\Peel_….msi` (one is enough).
2. SmartScreen shows "Windows protected your PC": **More info → Run anyway**.
3. Peel needs the Microsoft Edge WebView2 runtime, which Windows 10 and 11 normally have.

Peel reads where League is installed from Riot's own files, on any drive. If it still never notices champion
select, open **Settings → League location → Find LeagueClient.exe** and pick that file in the League of Legends
folder. It takes effect at once. (`PEEL_LOCKFILE`, if set, is used only while no folder is chosen.)

Windows has had no hands-on testing at all.

### Or build it yourself
You need [Rust](https://rustup.rs), Node 22, and on a Mac the Xcode command line tools
(`xcode-select --install`).

```sh
git clone https://github.com/EL-Gazoly/Peel && cd Peel/app
npm ci
npm run tauri build     # installers in ../target/release/bundle/
npm run tauri dev       # or run it without installing (adds no login item)
```

On Linux (development only; the key is forgotten when Peel closes) also install
`libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev libxdo-dev libssl-dev`.

## First run

1. Peel downloads champion, item and rune data and about 1.3 MB of pictures. It needs the internet once
   per patch. It checks for a new patch **when it starts**, so quit and reopen it after League patches.
2. Open **Settings** and add your ADCs to Main, Secondary and Third. Nothing outside them is ever suggested.
3. Add your support's Riot ID (`name#tag`) and the champions they play.
4. Set your game screen's size in inches and which key Flash is on.
5. Optional: add an Anthropic key.

Without a key everything works from statistics and fixed rules.

### Keys
There is one key, for Anthropic, and you **type it into the app**: Settings → Claude → Save key. Peel keeps
it in the macOS Keychain or Windows Credential Manager. It is never written to a file, the repository or a
build. **Remove key** deletes it.

With a key, Claude is asked for the pick (again when the draft changes in a way that matters), for the rune
page and the item order after you lock, for the game plan if that switch is on (at the start, then every 5 minutes of game time and when laning ends), up to
twice a game for the items still to buy (if the items switch is on: when an enemy gets ahead, and when laning
ends), and when you press
**Ask Claude to explain** in Look up. For runes and items Claude only chooses between candidates Peel lists, with
numbers where there are any; for a marksman these include answers to health and burst that the statistics
may not list. These are paid requests; their cost has not been measured. You can
choose Sonnet (better judgement) or Haiku (much cheaper per token).

Some champions can also be built as ability power (Kog'Maw). For them Claude is shown both rune pages and who
on your team deals what damage, and your items and skill order follow the page it chooses. The ability power
numbers come from mid lane games, and the screen says so. You can switch pages yourself. Without a key you get
your lane's build.

No statistics service needs a key: OP.GG, U.GG, Skill Capped and Data Dragon are free to read.

## Settings

| Setting | What it does | Default |
|---|---|---|
| Your ADCs | Main, secondary and third groups | empty |
| Your support | Riot ID, and the champions to use when their profile cannot be read | empty |
| Apply them to League automatically | Writes runes and spells once per champion | off |
| Flash is on | D or F | F |
| Live help | Nine switches, below | all off |
| Test / Move / Lock / Hide strip | Check the strip shows over the game, and place it | |
| Claude: key and model | See [Keys](#keys) | no key, Sonnet |
| Open with League | Start at login, wait without a window, show at champion select | on |
| Game screen size | Sets the strip's width | 34 inches |
| Game strip width | 75% to 200% | 100% |
| Text size | Normal, Large, Larger | Normal |
| Animations | Also off when the system asks to reduce motion | on |

With **Open with League** on, closing the window leaves Peel waiting. Open or quit it from its icon in the
menu bar (macOS) or tray (Windows). With it off, closing the window quits.

### Live help switches

| Switch | What you get |
|---|---|
| Item order that follows the game | Next item, with changes against healing, armour or a fed enemy |
| Game plan and level warnings | How to play the lane, then the mid and late game from who is ahead; a warning when an enemy bot laner reaches 6 |
| Enemy abilities to watch out for | Two or three, from the game's own descriptions |
| Who is fed | On both teams, from the scoreboard |
| Recall advice | When going home would help |
| Dragon, grubs, herald and baron timers | From the clock and the game's own events (normal Summoner's Rift and Practice Tool only) |
| Jungle reminders | From the clock and public events; never a position |
| Strip over the game | One to three lines from the switches above; click-through. Alone it shows nothing |
| Review after the game | Reads the game, shows nothing during it |

With every switch off, Peel does not read the game at all.

### Riot policy risk
This is the project's reading of Riot's developer policy, not a ruling by Riot
([full text and quotes](docs/superpowers/results/riot-policy.md)):

- **Peel is not registered**, and the policy says all products must be. That covers champion select too.
- **Recall advice** and other "do this now" lines are the clearest breach: apps that dictate player decisions
  "will not be approved".
- **Item changes, fed alerts, timers and the strip** work out things during the game, which the policy also
  does not approve.
- **The watch-out card and game plan** are closest to what is allowed.
- Riot's Terms of Service and anti-cheat pages could not be read, so what happens to an account is unknown.
- Peel does nothing to hide from anti-cheat.

Keep the switches off if you cannot afford to lose the account.

## Weight

Aimed for: under 250 MB in total, and under 3% of game frame rate. Measured on Linux only, against a fake
League client and game:

| State | Memory | Processor (one core) |
|---|---|---|
| Waiting, started at login | 112 MB | 0.0% |
| Waiting, opened by hand | 355 MB | 0.1% |
| Champion select | **470 MB** | 0.7% |
| In a game, with strip | **568 MB** | 0.4% |
| After closing the window | 178 MB | 0.3% |

**With a window open this is about twice the target or more.** Nearly all of it is the system's web view
drawing the screen with its art. macOS and Windows use different web views, so measure on yours. Frame rate
has not been measured at all. Closing Peel's window during a game is the simplest saving (the strip still
needs about 90 MB). Ideas that would change the look are in [`stage-4b.md`](docs/superpowers/results/stage-4b.md).

## Tests and screenshots

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                       # rules, data, engines, against local fakes

cd app && npm ci
npm test                                     # contrast, tokens, labels
npm run check                                # types
npx playwright install chromium webkit       # once
npm run test:layout                          # layout in a browser, and the settings screen in WebKit

cd ../spikes && npm ci && npm test           # the early probe scripts
```

None of these calls a paid service or needs League. CI runs the format, Clippy,
Rust tests, `npm test`, `npm run check` and layout tests, on Windows (and macOS on manual runs). It does
not run the probe-script tests.

**Live data checks** (free, need the internet, no League):

```sh
cargo run -p peel-core --example probe       # champion select against today's OP.GG and Data Dragon
cargo run -p peel-core --example probe_live  # item builds and ability texts
```

**Screenshots of the real app** (Linux, with Xvfb, xdotool, ImageMagick and openssl):

```sh
cd app && npm ci && npx tauri build --no-bundle && cd ..
python3 spikes/screens.py target/release/peel-app docs/design/screens/local
python3 spikes/measure-linux.py target/release/peel-app     # memory and processor
```

The pictures contain Riot artwork: never commit them. In a plain browser, `npm run dev` in `app/` and open
`http://localhost:1420/?scene=select` (also `game`, `settings`, `lookup`, `reviews`, `problems`, `first`,
`waiting`, `quiet`, `off`) for the screens with sample data.

## Privacy

What leaves your computer:

| To | What |
|---|---|
| OP.GG | Champion names, your and your support's Riot IDs and region (to read ranked records) |
| U.GG, Skill Capped | Your locked champion and role, under the name `Peel` and its version |
| Riot Data Dragon | Which files are wanted |
| Anthropic (only with a key) | Champions, bans, positions, the numbers above, items; in a game also scores, levels and items by champion; no player names or ids |

Your settings, statistics cache and reviews stay in Peel's own folder
([which files](docs/documentation.md#stored-files)). The statistics cache holds Riot IDs. Peel never looks up
a player the client marks as hidden. There is no telemetry.

## Not verified

- A real League client or game, so: reading champion select, writing runes and spells, the live feed, event
  names, the review's result.
- Anything on a Mac; Windows by hand. That includes the install steps, the strip over full screen, the
  keychain, the login item, the tray icon and window memory.
- Any Anthropic request: answers, timing against the 8-second limit, cost.
- Objective spawn times were checked against third-party guides only. Walk-back time and the "fed" thresholds
  are estimates.
- OP.GG region names for every server.
- The terms of use of U.GG and Skill Capped. Peel obeys their `robots.txt`; whether their terms allow it was not
  checked. To drop a site, delete its entry in `crates/peel-core/src/sites.rs`.
- Frame rate, and memory outside Linux.

The ordered list of what to check, in plain words:
[`docs/superpowers/results/owner-checks.md`](docs/superpowers/results/owner-checks.md).

## Not built

Spoken alerts (only needed if the strip cannot show over your game), ban suggestions, and the final logo: three proposals wait for your choice in [`docs/design/`](docs/design/README.md), and the
app still has a placeholder icon.
