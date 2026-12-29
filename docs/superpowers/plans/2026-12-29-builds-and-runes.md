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

**No scraping of U.GG or Skill Capped.** Both `robots.txt` files disallow `ClaudeBot` and
`anthropic-ai` and set `ai-train=no, use=reference`, and Skill Capped's advice is paid,
hand-written work. Skill Capped's idea (name the condition for each option) is the thing to
take: write Peel's own conditions.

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
5. **Claude decides between candidates.** Give Claude only the candidates and their numbers,
   the two teams and, in game, who is ahead. It picks and gives one short reason. Fixed rules
   answer when there is no key. No paid request without the owner's yes.

## Done means

Both reported games give sensible advice in tests, each changed screen is screenshotted at
400 px and desktop width, everything is pushed to `main`, and what was not tried in a real
game is listed.
