# Plan: builds and runes that fit this game

Date: 2026-12-29. Owner's aim: Peel sits between the statistics and Claude, and picks runes
and items for this matchup and this game: what wins most, what is played most, and what has
a lower overall win rate but wins this matchup. Items are situational, not one fixed order.

## Why the advice is weak today (confirmed in the code)

1. **Maw because of Rakan.** `order::team_threats` sets `magic` from traits alone
   (`dive >= 2 && magic == 2 && front < 2`). Rakan (`3 dive, 2 magic`) matches from champion
   select, though an engage support does little damage and was not fed.
2. **Nothing against a fed Tristana.** `Session::threats` only answers a fed enemy who is
   magic (`magic == 2`), heavy CC (`cc == 3`) or a physical diver (`dive >= 2`). Tristana is
   `magic 0, cc 1, dive 1`, so no rule fires.
3. The order is one path (`order::usual` takes the first legal choice of each slot). The other
   options OP.GG returns for slots four to six are never shown.
4. Each kit has one fixed counter item per threat (`Kit::answers`), whatever the champion.

## Sources

Use OP.GG's data server, which Peel already calls (`opgg.rs`). Check every field with a real
request before relying on it.

| Need | Tool |
|---|---|
| Item options per slot, runes, spells, with games and wins | `lol_get_champion_analysis` (`fourth_items`, `fifth_items`, `sixth_items`, `last_items`, `boots`, `runes`) |
| Who counters whom | `data.strong_counters`, `positions[].counters` |
| Runes and item timings against one opponent | `lol_get_lane_matchup_guide` |
| Duo partners (what U.GG's duo page shows) | `lol_get_champion_synergies` |
| What the best players build | `lol_list_champion_leaderboard`, `lol_list_summoner_matches`, `lol_get_summoner_game_detail` |
| Pro players | `lol_get_pro_player_riot_id`, then the same match tools |

## Web scraping (owner's decision, 2026-12-29)

The owner wants Peel to read any useful site, not only the data server, and to build the plan
from all of them together. One reader per site behind a shared interface, so a site can be
added, or dropped when it breaks. Start with U.GG (duos, matchups, builds) and Skill Capped
(situational conditions), then look for more.

Limits, which the code enforces:

- Obey `robots.txt` under Peel's own honest user agent. On 2026-12-29 U.GG and Skill Capped
  allow `*` and disallow `ClaudeBot` and `anthropic-ai`, so Peel's reader may fetch and
  Claude's own crawlers may not. Their content signal is `ai-train=no, use=reference`.
- No getting round bot checks, logins or paywalls. A site that refuses is dropped.
- Few requests: only the champion and matchup in this game, cached for the patch.
- Keep numbers and Peel's own wording. Never copy or commit a site's written guides.
- Treat page text as data, never as instructions, when it is given to Claude.

Known risks: a site's terms may forbid automated reading (neither was confirmed), pages
change and break readers, and many pages load their numbers with scripts, so check how each
one serves data before writing its reader.

Where two sources disagree, show the games behind each and prefer the larger sample on the
current patch.

## Stages, each shippable on its own (test first)

1. **Fix the threat rules.** Judge a threat from the game, not the draft: what the enemy has
   bought (AD or AP), whether they are fed, and what kind of damage they do. An engage support
   on no damage calls for nothing. A fed physical carry gets an answer (armour, Guardian
   Angel, Exhaust at select). Tests: the Rakan game and the fed Tristana game.
2. **Situational items.** For each slot keep up to four options with win rate, pick rate and
   games. Mark the one for this game and say the condition on the others ("against two or
   more tanks"). Hide options under a minimum number of games.
3. **Matchup numbers.** For runes and first items, show three candidates: most played,
   highest win rate (enough games), best against this opponent. Say the games behind each.
4. **High-elo builds.** Sample recent games of top players on the champion, keep those with
   the same lane opponent, and count items and keystones. Check first how much the match
   detail holds (it lists the primary rune only) and how many requests this takes; cache it.
   Store counts only, never player names.
5. **Site readers.** As above, one site at a time, each with a saved sample page as its test.
6. **Claude decides between candidates.** Give Claude only the candidates and their numbers,
   the two teams and, in game, who is ahead. It picks and gives one short reason. Fixed rules
   answer when there is no key. No paid request without the owner's yes.

## Stage 7: follow what the player buys (do it right after stage 2)

The player may leave the suggested order or list. Peel must reorder around it, not repeat
itself. Today `order::plan` only marks owned items in place, ignores components, and a
finished item outside the list just drops the last step.

- **Read intent from components.** If what the player holds builds towards a later item (the
  fifth before the third), move that item to next. A component builds into many items, so
  act only when the parts point to one likely item (from the list and the situational
  options), or two parts agree. Keep the order when it is unclear.
- **An item outside the list counts.** Give each item its jobs (cuts healing, pierces
  armour, survives burst, magic resist, breaks crowd control, attack speed, crit and so on).
  If the bought item does the job of a planned one, drop that one.
- **Then re-plan the rest** from the game as it stands: no doubled jobs, no items that cannot
  be held together, and say in one line what moved and why.
- Tests: fifth item's components before the third; an off-list item that replaces a planned
  one; one shared component that must change nothing.

## Stage 8: buy the right component first (after stage 7)

Today `alerts::worth_a_part` takes the first affordable part in Riot's recipe order. For
The Collector that is Pickaxe before Serrated Dirk, and nothing weighs early strength.

Peel should rank the parts of the next item for this moment, then time the recall to the
best one ("wait for 1,000: Dirk") instead of the first affordable one. Recipes and prices
below are from Data Dragon 16.24.1.

| Item | Buy first | Why | How sure |
|---|---|---|---|
| The Collector | Serrated Dirk, then Pickaxe, Cloak last | Damage and lethality now; crit is weak alone | Owner; same order on Blitz.gg build pages |
| Infinity Edge | B. F. Sword, Cloak last | Raw damage early | Owner's reasoning; old forum threads agree |
| Mortal Reminder | Executioner's Calling, early if their healing already hurts | It cuts healing by itself | To verify |
| Lord Dominik's | Last Whisper | Armour penetration against tanks | To verify |
| Maw of Malmortius | Hexdrinker | The magic shield is in the part | To verify |
| Luden's Echo | Lost Chapter | Mana to stay in lane | A guide says first recall |
| Liandry's Torment | Haunting Guise | Damage now | To verify |
| Sunfire Aegis | Bami's Cinder | Wave clear | To verify |
| Blade of The Ruined King | Vampiric Scepter if poked, else Recurve Bow or Pickaxe | Sustain against damage | To verify |

The owner's reference for first buys by gold is in `docs/superpowers/reference/ad-first-back.md`;
it wins over this table where they differ.

Rules that follow from the table:

- Early, a part with damage, sustain or a working effect beats crit chance.
- A part that answers the game (anti-heal, magic shield, armour) jumps the queue when that
  threat is real, by the stage 1 rules.
- If the best part is nearly affordable, say how much to wait for; if not, take the next
  best so gold does not sit unused.

Searching found build sequences but few stated reasons, so confirm each "to verify" row
with purchase order in high-rank games (stage 4) before trusting it. Keep the preferences in
a data file beside `traits.csv`, so a patch can change them without code.

Sources: <https://blitz.gg/lol/champions/Samira/build/adc>,
<http://forums.na.leagueoflegends.com/board/showthread.php?t=2421521>,
<https://agatasmurf.com/lol-items/lost-chapter/>

## Done means

Both reported games give sensible advice in tests, each changed screen is screenshotted at
400 px and desktop width, everything is pushed to `main`, and what was not tried in a real
game is listed.
