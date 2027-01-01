# What to check on your Mac, in order

Nobody has run Peel on a Mac or against real League. Do these from the top: each one relies on the ones
before. Tick what passes. For anything that fails, tell a session the number, what you saw, and your server
(EUW, EUNE and so on). Checks marked **money** cost you a little at Anthropic; skip them if you like.

(This list was renumbered in stage 5. Older results files use the earlier numbers.)

## A. Install and set up (free)

**1. Install.** Download and install as the [README](../../../README.md#install) says.
- [ ] It opens, after "Open Anyway". Say if you needed the `xattr` command.

**2. First start.**
- [ ] After a few seconds, Settings offers champion names (it downloads their data first).
- [ ] Settings: add three champion groups for each role you play, your support's Riot ID (`name#tag`) and champions, your screen size
      in inches, and which key Flash is on.
- [ ] Close the app and open it again: your settings are still there.

**3. Waiting for League.**
- [ ] Closing the window leaves a Peel icon in the menu bar, and it opens the window again.
- [ ] After logging out and in, Peel runs with no window.
- [ ] Opening Peel while it is waiting shows the window, not a second copy.
- [ ] Cmd+Q quits. With **Open with League** off, closing the window quits, and it no longer starts at login.

## B. Champion select (free)

Start with a custom game (it has champion select), then a normal draft.

**4. The screen.**
- [ ] When champion select starts, Peel's window appears where you left it, without taking the keyboard from League.
- [ ] It changes within a second as people ban and pick.
- [ ] Only champions from your groups are suggested; a banned or picked one drops out.
- [ ] Your teammates, enemies, "Ask for …", splash art and pictures match the game.
- [ ] Your enemy lane is right, or you can correct it. In the bot lane, setting one to the other swaps them.
- [ ] "Comfort: …" numbers appear for your support. If never, your server's name may be wrong for OP.GG.
- [ ] Peel shows the position you were assigned, and follows a position swap.
- [ ] Leave a lobby: the screen goes back to waiting, with nothing left over.

**5. Runes and spells.**
- [ ] **Apply** makes or updates a page called "Peel: <champion>", selects it and sets both spells.
- [ ] Flash is on your key.
- [ ] With every rune page slot full, Peel asks which to use and changes nothing until you answer.
- [ ] With **Auto-apply** on, it applies once after the last lock. A change you make afterwards stays.
- [ ] After a champion trade it applies once for the new champion.

## C. In a game (free; read the risk first)

Everything in this part is off until you switch it on, and **using it could get your account banned**
([why](riot-policy.md)). If you will not use live help, skip to D.

**6. The strip over full screen.** In Settings, press **Test strip**, then start a Practice Tool game.
- [ ] You see the strip just above your abilities, and clicks and keys go to the game.
- [ ] If it is hidden, try League's **Borderless** mode and say which worked. If neither does, say so: the
      next step is a different kind of window, or spoken alerts.
- [ ] **Move strip**, drag it, **Lock strip**: it stays there next game.
- [ ] It is about 88 points tall.

**7. Live help.** Switch on what you want, then play in Practice Tool.
- [ ] With every switch off, Peel says live help is off.
- [ ] On the loading screen the game plan and watch-out card are already there.
- [ ] After 14:00, or once your lane takes a turret, the plan becomes a "Mid game plan", later a "Late game plan".
      Say if the turret does not move it: only turrets a laner kills or helps with are seen.
- [ ] On a champion select card, both numbers ("into" and "with") match OP.GG.
- [ ] The next item and its price match the shop, and bought items are ticked off.
- [ ] The strip shows only when there is something to say, and closes after the game.
- [ ] Recall advice never shows while you are dead or in base, and does not nag.
- [ ] While dead, one line says when you are back, what to buy and where to go; after shopping, one says where next.
- [ ] Timers: dragon 5:00 then every 5:00, grubs 8:00, herald 15:00, baron 20:00 then 6:00, elder 6:00.
      Say which are wrong; they were checked against guides only.
- [ ] After killing grubs, the timer stops mentioning them.
- [ ] In a real game: fed players and item changes look sensible.
- [ ] Closing the League client during a game does not stop Peel.

## D. The rest (free)

**8. Look up, review, group helper.**
- [ ] **Look up** a matchup: numbers and pictures appear.
- [ ] With **Review after the game** on, after a real game: Won or Lost is right (say if it says "Result not
      seen"), and the items line matches what you bought.
- [ ] If the group helper suggests a move, its games and win rates match your profile.

**9. Weight.** Play the same Practice Tool scene three times without Peel and three times with its window
and strip open. In Activity Monitor add up "Peel" and its web content processes.
- [ ] Note memory and CPU while waiting, in champion select and in game, and the frame rate both ways.
      The aim was 250 MB and under 3% frame loss. On Linux Peel used 470 to 568 MB with its window open, so
      expect to miss the memory aim; your numbers decide whether to change the look to save memory.

**10. Look and logo.**
- [ ] On your 27-inch half screen, how much scrolling is there, and is it acceptable?
- [ ] The champion colours look right (say which to change).
- [ ] Pick one of the three logos in [`docs/design/`](../../design/README.md), or say what to change.

## E. With Claude (money)

**11. The key.** Settings → Claude: paste your Anthropic key and **Save key**.
- [ ] Keychain Access shows `com.elgazoly.peel`. (Do not paste the key into a chat.)

**12. What it does.**
- [ ] In champion select the pick says "Claude's choice" and the reason makes sense.
- [ ] Within 8 s of the last lock the runes say "Claude's page", or stay on the most played page.
      Changed slots glow white.
- [ ] With the game plan switch on, "Claude's plan" appears a few seconds after the game starts.
- [ ] It changes about every 5 minutes of game time, and again when laning ends.
- [ ] **Ask Claude to explain** in Look up answers sensibly.
- [ ] Check what these cost in your Anthropic console; it has not been measured.
- [ ] **Remove key**: the keychain entry is gone and Peel says advice comes from data and rules.

## F. Windows, if you use it

**13.** Repeat 1 to 7. Try the strip in both Borderless and full screen.

## G. ARAM and ARAM: Mayhem

**14.** Play one ARAM and one Mayhem.
- [ ] Champion select shows your champion and the bench with win rates, and no lanes or support panel.
- [ ] While you are still choosing from the offered champions, note what Peel shows (only the bench is read).
- [ ] After a bench swap the build follows; in ARAM the runes apply about 3 s after you stop swapping.
- [ ] Mayhem shows spells and augments and no runes; no rune page of yours is touched.
- [ ] In game, with item or fed switches on: the next item is right, augments are listed, no dragon or recall lines.
- [ ] Neither game appears in your reviews.

## H. The other roles

**15.** Play one champion select, and if you use live help one game, in each role you play.
- [ ] Support: enemy support named, "Tell your ADC" fits your ADC, the item order starts with World Atlas and
      never names a quest upgrade.
- [ ] Mid and top: "Their mid" or "Their top" is right, and the team need line makes sense.
- [ ] Jungle: the rune page sets Smite; the Early, Ganks and Objectives lines make sense.
- [ ] In game: the reminders fit the role. Say which are useless or wrong.
- [ ] Coach: turn on "Review after the game", play three games, and check the costs and the goal match what happened.
- [ ] "Where they might be": count how often the jungler estimate turns out right. Do enemy items in the game data update while they are unseen?

## I. Builds and runes that fit the game

**16.** Play a few games as you normally would, with item help on.
- [ ] An engage support who buys no damage brings no magic resistance item. A fed marksman brings armour or
      Guardian Angel.
- [ ] Champion select lists options for the fourth to sixth item, and first items and rune pages for your matchup.
- [ ] After you lock, "What the best players take" appears within about ten seconds.
- [ ] Some options name U.GG or Skill Capped. If a site never appears, say which.
- [ ] With a key (money): when an enemy first gets ahead, the item panel says "Claude's order" within a few
      seconds, with one short reason for what changed. It asks once a game.
- [ ] Buy a part of a later item first: that item becomes "next" and a line says why. Buy one shared part, such as
      a Long Sword: nothing moves.
- [ ] Recall advice names the part worth going home for, or says how much gold to stay for.

**17.** Decide whether to keep reading U.GG and Skill Capped: read their terms of use, which nobody has done yet.

## For a developer setup (optional)

These need Rust, Node 22 and the repository on your Mac.

- **Record a real champion select** (free), useful if check 4 fails:
  `cargo run --bin watch_draft -- --record spikes/out/session.json`. The file holds player names and ids:
  never commit it. A session can turn it into the test fixture with those removed.
- **Claude response times** (money, expected well under US$1, not measured): sign in with
  `ant auth login` or put `ANTHROPIC_API_KEY` in `spikes/.env`, then
  `cd spikes && npm ci && npm run latency -- --yes`. Pass: 19 of 20 `ok` in each line.
