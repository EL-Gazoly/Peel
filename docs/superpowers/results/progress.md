# Progress

## Stage 1: feasibility tests (2026-12-28)

**Done**
- `crates/peel-core`: lockfile, champion select parsing, League client calls, `watch_draft` recorder.
- `app/`: Tauri 2 + Svelte test app with the click-through strip; on macOS it also joins full-screen spaces.
- `spikes/`: OP.GG probe (run), Claude latency probe (not run).
- CI for macOS and Windows with installer uploads. Run 52228669345 (commit e1a0ea0) passed on both and
  uploaded `peel-macOS` and `peel-Windows`. The installers are unsigned and have not been installed by anyone.
  The first Windows runs failed: a stale lockfile was not reported as "not running"; fixed.
- Graphify run on the code (no document extraction): no import cycles.
- Placeholder icon (`app/src-tauri/icon.svg`); logo proposals are still stage 4.

**Not verified:** everything in `owner-checks.md`. Nothing has touched a real League client or a Mac by hand.

**For the next stage**
- Read `stage-1.md`: no enemy-support numbers from OP.GG.
- The owner added UI rules during stage 1. In place: `app/src/tokens.css` (colours, spacing, type scale, motion
  timings, reduce-motion), a contrast test (`npm test`), and browser checks of grid, alignment and type scale
  (`npm run test:layout`, also in CI). The `motion` package is installed but nothing animates yet.
  Still to do with real screens: the animations, a motion off switch, the text-size setting; add each new screen
  to `app/e2e/layout.test.js`.
- Stage 2 (data layer): "Game assets: download once, cache" in the design. No Riot assets are committed or bundled.
- Before stage 3: read Riot's policy pages (the owner has allowed them on this environment); not read yet.
- `PEEL_LOCKFILE` overrides the lockfile path; League installed elsewhere on Windows needs it for now.
- Pull before pushing: the owner commits to `main` while sessions run.

**Decisions taken without the owner**
- Worked on `main` (CLAUDE.md).
- `tauri-nspanel` not added: it is only needed if the plain window fails the full-screen check. Instead a
  small macOS tweak sets the window level and collection behaviour.
- Placeholder ADC groups and supports in `spikes/groups.json`.
- README, documentation and how-it-works (plan task 7) are left to stage 5, as the roadmap says.
- Self-review only, no separate reviewer, to save tokens (owner asked for no subagents).

## Stage 2: champion select (2026-12-28)

**Done**
- `peel-core`: settings and role, champion catalog and traits, bot lane guess, OP.GG client with disk cache,
  Data Dragon WebP cache, pick rules, support suggestion, rune checks, Claude requests, champion select engine,
  League rune page and spell writes, and a runner that ties them together.
- App: keychain for the API key, cached-image protocol, champion select, waiting and settings screens.
- Plan: `docs/superpowers/plans/2026-12-28-peel-stage-2-champion-select.md`. Results: `stage-2.md`.

**Not verified:** `owner-checks.md`, checks 6 to 9. No real League client, keychain or Claude request.

**For the next stage**
- `engine.rs` is a synchronous state machine returning `Effect`s; `runner.rs` does the I/O. Add live-game
  behaviour the same way, so it stays testable without League.
- `view.rs` and `app/src/types.ts` must change together. Add new screens or states to `app/src/scenes.ts`
  and `app/e2e/layout.test.js`.
- The strip still shows sample lines. It already takes its width from the screen size setting.
- To run the whole app without League: point `PEEL_LOCKFILE` at a fake HTTPS server (stage 2 used a short
  Python one; `crates/peel-core/tests/runner.rs` does the same in-process).
- On Linux the app needs `libwebkit2gtk-4.1-dev` and friends to build.
- WebKit draws native form controls light; style any new one.
- CI's Rust is newer than the container's may be: check `rustup` before relying on a local Clippy pass.
- Before the live features: read Riot's policy pages (still not read).

**Look (noted after stage 2)**
- The owner does not like the current look; a new visual direction follows once they pick one. Stage 2 did no
  further styling. Replace `app/src/app.css`, `tokens.css` and the `<style>` blocks; keep the components'
  data wiring (`bridge.ts`, `types.ts`), the contrast test and `app/e2e/layout.test.js`.
- For stage 4: the runes column is still much taller than the others; lay it out like League's rune screen
  (both trees side by side, shards and spells below) for faster reading.
- Preview scenes draw letter placeholders (no Riot images are committed). Check layouts with real icons too,
  e.g. by serving the local Data Dragon cache for `/img/`.


## Stage 3: live game (2026-12-28)

**Done**
- `peel-core/src/live/`: feed, items, item order, watch-out abilities, game plan, alerts, and a `Session`
  state machine like the champion select engine. Eight switches, all off by default.
- App: strip that opens and closes with the game and can be dragged; game screen; live settings with the risk
  warning and Riot's notice.
- Riot policy read and recorded: `riot-policy.md`. Plan: `plans/2026-12-28-peel-stage-3-live.md`.
  Results: `stage-3.md`.

**Not verified:** `owner-checks.md`, checks 10 to 12. No real game.

**For the next stage**
- Post-game review can read `live::Session`; it is cleared at game end, so take what is needed before that.
- Data Dragon champion ability files are cached under `assets/<patch>/champion/`.
- Linux app builds need `libwebkit2gtk-4.1-dev` and friends (installed by hand in each container).
- Styling is still the stage 2 look (the owner will pick a new one); live components are in
  `app/src/lib/live/` with little CSS of their own.

## Stage 4: the rest of the app (2026-12-28)

**Done**
- Lookup box, post-game review, group helper, freshness label on every suggestion, "open with League" with tray,
  login item and window memory, role foundation check (`role-check.md`), three logo proposals (`docs/design/`).
- Waiting at login takes 104 MB instead of 349 (Linux). Strip is 88 high there. Objective times checked against
  third-party guides; no timers in Swiftplay.
- Plan: `plans/2026-12-28-peel-stage-4.md`. Results: `stage-4.md`.

**Not verified:** `owner-checks.md`, checks 13 to 16, and everything before them.

**For stage 5**
- The owner added the approved look and stage 4b during this stage. Not restyled and Impeccable not run here.
  Lookup, reviews (`lib/Reviews.svelte`), group helper and the freshness label need the look too. The logo is
  still to be chosen.
- The approved champion select shows a skill order: nothing fetches one yet.
- The window is created in code (`app/src-tauri/src/window.rs`); `tauri.conf.json` has `create: false`.
- `spikes/measure-linux.py` runs the built app against a fake League client and game, and takes screenshots.
- README, documentation and how-it-works are still to do.

## Stage 4b: the approved look (2026-12-28)

**Done**
- Every screen and the strip in the approved look, with splash art, champion colours and the shipped fonts.
- New data for champion select: teams, verdict, lane plan, build and max order, watch-out, damage split, the
  whole rune page. Results and what the reference shows that the app cannot: `stage-4b.md`.
- Impeccable's audit and polish playbooks, text only (roadmap).

**Not verified:** `owner-checks.md`, check 17, and everything before it.

**Weight got worse:** on Linux, champion select 377 to 470 MB and a game 464 to 568 MB (`stage-4b.md`).

**For stage 5**
- `python3 spikes/screens.py <built app> docs/design/screens/local` screenshots every screen; the pictures hold
  Riot art and stay uncommitted, so documentation must not include them.
- README, documentation and how-it-works are still to do. The logo is still to be chosen.

## Stage 5: documentation and final review (2026-12-28)

**Done**
- `README.md`, `docs/documentation.md`, `docs/how-it-works.html`; `owner-checks.md` rewritten in order.
- Final review: six bugs fixed, each test-first (logic gaps 80 to 85); the rest listed in `stage-5.md`.

**Not verified:** everything in `owner-checks.md`. No real League, Mac, keychain or Claude request.

**For whoever comes next**
- Start with the owner's results from `owner-checks.md`. The logo is still to be chosen.
- Memory with a window open is about twice the proposed 250 MB (`stage-4b.md`); the owner has to weigh it
  against the approved look.
- CI does not run `test:layout` or the `spikes/` tests (an earlier note here said layout tests ran there).
- Docs-only pushes do not build, so the newest code commit is the one whose CI run counts.

## ARAM and ARAM: Mayhem (2026-12-29)

**Done:** both modes are detected and have their own screens (`docs/superpowers/specs/2026-12-29-aram-design.md`).

**Not verified:** no ARAM champion select was seen, so the bench field and the offered-champion step are
untested against the real client; `runner.rs` passes the mode on untested. Owner check 14.

**Note:** the layout tests were run with the cached Chromium 1260, not Playwright's own build 1243.

## The other four roles (2026-12-29)

**Done:** support, mid, jungle and top are advised as well as ADC
(`docs/superpowers/specs/2026-12-29-roles-design.md`).

**Not verified:** no real champion select or game in any role. Position strings, the team need wording and
the in-game reminders are untested against League. Owner check 15. No paid request was made.

**Note:** personal win rates count every role; outside the ADC they say so. The layout tests ran on the
cached Chromium 1260 (`CHROMIUM=<path> npm run test:layout`).

## Builds and runes, stage 1: threats judged from the game (2026-12-29)

**Done:** in the game, damage threats are enemies who are ahead, by what they bought (Data Dragon tags), then by
what the champion usually deals. Rakan without damage items calls for nothing; a fed Tristana brings the armour
item. Champion select suggests Exhaust in words when someone dives and the statistics list it.

**Not verified:** no real game. Nobody is ahead in champion select, so Exhaust goes by who can reach you, not by
a fed carry.

## Builds and runes, stage 2: item options per slot (2026-12-29)

**Done:** the fourth, fifth and sixth items list up to four options with win rate, pick rate and games, this
game's marked with its reason, the others with when to take them. In champion select and in the game; not ARAM.

**Know:** OP.GG lists three options a slot, so the fourth is only ever this game's answer. Win rates only
compare within a slot: a game that reaches a fifth item is a longer one. Conditions come from Data Dragon.

**Not verified:** no real game. A cache from before this stage shows no options until it is 12 hours old.

## Builds and runes, stage 3: numbers for this matchup (2026-12-29)

**Done:** runes and the first item show up to three candidates with the games behind each: most played overall,
most played against this opponent, and what wins against them most.

**Differs from the plan:** OP.GG lists one rune page and one core set across all opponents, so there is no
"highest win rate overall" to show; the win rate candidate is the matchup's. Its matchup core sets have a handful
of games, but its first item list has thousands, so the first item is what is compared.

**Not verified:** no real game. The guide is asked for twice per matchup (runes, first items); both are cached.

## Builds and runes, stage 4: what the best players build (2026-12-29)

**Done:** once the pick is locked, Peel reads the recent ranked games of Korea's ten best players of the champion
(OP.GG, free, 11 requests, kept 72 hours) and shows the finished items and keystones with how often each is held.
Only counts are kept, no names. Checked live for Jinx (88 games), Leona (167) and Lee Sin (55): 1 to 9 seconds.

**Differs from the plan:** not per matchup. Finding the opponent in each game needs about 290 more requests for
12 to 45 games, so it is champion-wide and says so.

**Not verified:** no real game.

## Builds and runes, stage 5: other sites (2026-12-29)

**Done:** Peel reads U.GG's and Skill Capped's build page for the locked champion: two pages, kept 72 hours, under
the name `Peel/<version>`, after asking `robots.txt`. Only item ids, rune ids and counts are taken. Item options say
whose numbers they are, show a source that disagrees, and say what Skill Capped picked by hand. U.GG's rune page
joins the comparison. Each site is one line in `sites::READERS`. Read live for Jinx, Leona, Wukong, Nunu and Renata.

**Differs from the plan:** U.GG's `robots.txt` forbids every address with a `?`, which is where its pages against one
opponent are, so Peel does not read them. Its duo and matchup pages are allowed but weigh 14 and 16 MB for what
OP.GG already gives, so they are left out. Skill Capped's conditions are written prose, so they are not taken:
the "when" lines stay Peel's own.

**Not verified:** neither site's terms of use were read. No real game.

## Builds and runes, stage 6: Claude decides between candidates (2026-12-29)

**Done:** Claude chooses one whole rune page by its number and two listed spells, and orders items from the
candidates with their numbers, what the best players hold and the rules' answers. In a game it is asked once, when
an enemy first gets ahead, with both teams' scores and items by champion. It is not asked when there is one page and
one pair of spells. Without a key, or when an answer does not hold up, the fixed rules answer.

**Know:** the question in the game is a new paid request, at most one a game, with the items switch on and a key.
Claude no longer mixes runes from several pages.

**Not verified:** no paid request was made, so neither the answers nor their cost. No real game.

## Builds and runes, review of stages 1 to 6 (2026-12-29)

**Fixed**, each with a test that failed first: an item bought while Claude was answering threw the paid answer away;
the later slots were counted from the core instead of the real place; the sites' lists were shifted for the support
quest item although OP.GG counts it too; Skill Capped, which has no runes, held up the rune question; Claude's reasons
on the last items kept out the answer to a fed enemy; restarting Peel in a game could pay for the same question twice;
a site that refuses to show its `robots.txt` was read.

**Know:** a game Peel first sees after 3:00 gets no paid item question, because it may have had one.

**Left (minor):** Claude's order in the game may leave boots to the end; "First item against" stays when another first
item is bought; one failed read of `robots.txt` switches a site off until Peel restarts; pages have a time limit but
no size limit. For supports, "fourth item" is approximate, as OP.GG counts the finished quest item as a place.


## Builds and runes, stage 7: follow what the player buys (2026-12-29)

**Done:** parts the player holds bring the item they point to forward, including a listed option outside the order.
A finished item from outside the order replaces a later planned one when it does all that one's jobs, and the fixed rules
no longer add a job that is done. The item panel says in one line what moved and why.

**Differs from the plan:** jobs are healing cut, armour piercing, surviving burst, magic resistance and breaking crowd
control. Attack speed and crit are not jobs: most marksman items share them, so they would drop half the build.
Core items are never dropped.

**Not verified:** no real game.

## Builds and runes, stage 8: the right part first (2026-12-29)

**Done:** the parts of the next item are ranked: one that answers a threat in this game, then the order in
`data/components.csv`, then the dearest. Recall advice and the plan on death name the best part the gold buys, and
say how much to wait for when the best is within 300 gold.

**Know:** 300 gold is a judgement, about a wave and a half, not measured.

**Not verified:** the six "to verify" rows. OP.GG's match data has final items but no order of purchase, so stage 4
cannot confirm them. They are left out of the file; the general rule already puts the same part first
for all of them except Mortal Reminder, where Executioner's Calling comes first only when a healer is a threat.
No real game.

## Builds and runes, stage 8: the first trip home (2026-12-29)

**Done:** recall advice and the plan on death use the owner's table of first buys by gold, for AD champions that are
not tanks.

**Know:** above 850 gold, a part of the first item worth 800 or more wins over the table, except the Pickaxe and
B. F. Sword rows for Hexoptics C44 and Yun Tal Wildarrows. "First trip" means no part, Cull or finished item is
held. A recall for low health or mana names the row too.

**Not verified:** no real game.

## Live plan and card numbers (2027-01-02)
- Done: both win rates on champion select cards; the game plan has early, mid and late phases; Claude is
  asked again every 5 minutes of game time and when laning ends (spec `2027-01-02-live-plan-...`).
- Not verified: no real game, no real Claude call, no real OP.GG synergy data; cost of the extra requests.
- Next: the turret check in `live/phase.rs` only sees turrets a laner kills or helps with.
