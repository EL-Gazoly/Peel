# Logical gaps: expected behaviour

Each row needs a test in the stage that owns it. Behaviour was chosen by the builder; the owner may change it.
Every stage adds the gaps it finds here, before fixing them.

| # | Situation | Peel should |
|---|---|---|
| 1 | Every grouped ADC is banned or taken | Say so. Never suggest outside the groups |
| 2 | A compared champion has under 20 recent games | Not use personal win rate to override the group order |
| 3 | Matchup data is thin or missing | Never treat it as "really bad" and promote a lower group on numbers alone |
| 4 | Enemy positions are not labelled in champion select | Guess the bot lane, mark it as a guess, let the player correct it |
| 5 | Support has already locked | Stop suggesting supports; judge ADCs with that support |
| 6 | Support profile hidden, not found or no champions | Say so; still suggest the ADC |
| 7 | The mode is neither Summoner's Rift nor the Howling Abyss | Stay quiet and say why |
| 8 | An AI answer arrives for an older draft | Discard it (every request carries a draft version) |
| 9 | AI names a banned, taken or ungrouped champion, or an invalid rune page | Reject it and keep the data answer |
| 10 | Champion trade after runes were applied | Recompute and apply once for the new champion |
| 11 | Player edits the rune page after auto-apply | Do not overwrite the edit |
| 12 | Lobby is dodged | Clear all draft state |
| 13 | App is opened or restarted mid-game | Rebuild from the live feed; do not assume champion select happened |
| 14 | Next item is already owned, or inventory is full | Skip it, or say what to sell |
| 15 | Item conflicts with an owned one (second boots, same unique group) | Never suggest it |
| 16 | Gold check for an item | Subtract the value of owned components |
| 17 | Player is dead or in base | No recall advice |
| 18 | Baron buff active | Use the shorter recall time |
| 19 | Good recall window but an objective spawns before the player can return | Show the objective, not "recall good" |
| 20 | Several alerts at once | Strip shows the most urgent one or two, in a fixed priority order |
| 21 | Very early 1/0 kill | Not "fed": require minimum kills or gold value lead |
| 22 | A live switch is off | No calculation shown and no related AI request made |
| 23 | New champion or item not yet in the traits table or cache | Show it as unknown; no crash |
| 24 | No internet or no AI key | Data or cached answers, clearly labelled |
| 25 | League is closed but left a stale lockfile | Report "not running" (stage 1, tested in `tests/lcu.rs`) |
| 26 | Champion select ban lists are empty | Read completed ban actions too (stage 1, tested in `tests/draft.rs`) |
| 27 | Statistics list an enemy support's champion as a played ADC | Do not use that row for the support matchup (stage 2 needs the test) |
| 28 | OP.GG's matchup guide gives builds from a handful of games for one matchup | Take builds and runes from the champion-wide analysis, not the matchup guide (stage 2) |
| 29 | OP.GG's reply cannot be read, or says the champion is unknown | Treat it as no data (never 0%) and keep going (stage 2, `tests/opgg.rs`) |
| 30 | The settings file is damaged | Keep a copy as `settings.json.broken`, use defaults and say so (`tests/settings.rs`) |
| 31 | A grouped champion is not in this patch's data | Ignore it when picking; show it as unknown in Settings (`tests/picks.rs`) |
| 32 | The same champion is put in two groups | Keep it in the highest only (`tests/settings.rs`) |
| 33 | The player's own pick is already locked | Stop suggesting and stop asking the AI; show it as locked (`tests/engine.rs`) |
| 34 | Blind pick: the enemy is never visible | Still finish and apply runes at finalization (`tests/engine.rs`) |
| 35 | Personal statistics cannot be read | Follow group order; never guess a personal win rate (`tests/picks.rs`) |
| 36 | No free rune page, or the remembered page is gone | Ask which page to use; touch nothing until then (`tests/client.rs`) |
| 37 | The client refuses the rune page | Say so, mark nothing as applied, let Apply all retry (`tests/engine.rs`) |
| 38 | One image of a new patch fails to download | Keep the old cache; a missing (404) image is skipped (`tests/ddragon.rs`) |
| 39 | An ally is only hovering a grouped champion | Still suggest it: it is not taken until locked (`tests/picks.rs`) |
| 40 | The AI answers more than 8 s after the last lock | Page stays as shown (`tests/engine.rs`) |
| 41 | Custom game with no assigned position | Treat the player as ADC (`tests/engine.rs`) |
| 42 | The support's name is hidden in champion select | Use the saved Riot ID and say so; it may not be that person in solo queue (`tests/engine.rs`) |
| 43 | League closes during champion select | Clear the screen and wait (`tests/runner.rs`) |
| 44 | A champion played off-role has too little OP.GG data for runes | Say runes could not be loaded; apply nothing |
| 45 | The system draws dropdowns light (WebKit) | Draw them in the theme (`e2e/layout.test.js`) |
| 46 | The client marks an ally as hidden (ranked solo) | Never look their name up; use the saved Riot ID (`tests/draft.rs`) |
| 47 | The feed is not ready (loading screen), or the player is spectating | Keep what champion select gave; show nothing made up (`tests/live_feed.rs`) |
| 48 | The game client is in another language | Match champions and items by id, never by display name (`tests/live_feed.rs`) |
| 49 | The League client is closed during the game | Keep reading the game itself (`tests/runner.rs`) |
| 50 | One look at the feed goes unanswered | Keep what is known (`runner.rs`) |
| 51 | The map is neither Summoner's Rift nor the Howling Abyss, in game | Stay quiet and say why (`tests/live_session.rs`) |
| 52 | The player buys a different item than suggested | Never suggest one that clashes with it, and do not list more than six (`tests/live_order.rs`) |
| 53 | A suggested item is owned in a grown or upgraded form (Muramana, upgraded boots) | Count it as owned (`tests/live_items.rs`) |
| 54 | Health or mana hovers at the recall line | Two thresholds, so the advice does not flicker (`tests/live_alerts.rs`) |
| 55 | The player has just bought something or respawned | Treat them as in base: no recall advice (`tests/live_alerts.rs`) |
| 56 | An objective is already taken, or one has been up a long time | Announce the next one only (`tests/live_alerts.rs`) |
| 57 | A team has four dragons | The next one is Elder, on its longer timer (`tests/live_alerts.rs`) |
| 58 | Peel is opened after someone is already level 6 | Do not announce old news (`tests/live_alerts.rs`) |
| 59 | A player has been fed for a while | Say it on the strip once, not forever; the window keeps listing it (`tests/live_alerts.rs`) |
| 60 | Recall advice is on but the item list is off | Still know the item being saved for (`tests/live_session.rs`) |
| 61 | Peel is opened late in a game with an AI key | No plan request at once: the first one waits an interval (`tests/live_session.rs`) |
| 62 | A long champion or item name | Shorten the strip line rather than clip it (`tests/live_alerts.rs`) |
| 63 | The saved strip position is on a screen that is gone | Use the default place (`strip.rs`, not tested) |
| 64 | An ability's first sentence is about damage and the second takes control | Show the sentence that matters; skip ones about allies or recoil (`tests/live_plan.rs`) |
| 65 | The game runs other rules on the same map (Swiftplay) | Show no objective timers (`tests/live_alerts.rs`) |
| 66 | The window is closed with "open with League" on | Stay, without a window, and show again at champion select; off: quit (`tests/presence.rs`) |
| 67 | Peel is started while it is already waiting in the background | Bring the window forward, not a second Peel (single-instance plugin, not tested) |
| 68 | The same game is seen twice (reconnect, restart) | Keep one review (`tests/review.rs`) |
| 69 | A remake or a game under five minutes | No review (`tests/review.rs`) |
| 70 | The end of the game is never seen | Review it with "Result not seen" (`tests/review.rs`) |
| 71 | Peel is opened after champion select | The review says nothing about the pick or runes (`tests/review.rs`) |
| 72 | A review in a game Peel does not help with | None (`tests/live_session.rs`) |
| 73 | Only the review is switched on | Show nothing during the game, open no strip, ask Claude nothing (`tests/live_session.rs`) |
| 74 | The player says no to a group move | Do not offer that pair again (`tests/helper.rs`) |
| 75 | The answer to an earlier lookup arrives late | Drop it (`tests/lookup.rs`) |
| 76 | A lookup against a support, or with too few games | Say there is no number; label the advice as reasoning (`tests/lookup.rs`) |
| 77 | Champion select starts while the lookup box is open | Go to champion select (`App.svelte`, not tested) |
| 78 | The saved reviews file is damaged | Keep it as `reviews.json.broken`, start afresh and say so (`tests/review.rs`) |
| 79 | Linux draws a fixed-size window at least 200 high | Give the strip both size limits so it is 88 high (`strip.rs`, measured) |
| 80 | Claude is set up and champion select is still going, or Peel is quiet for this game | No game plan request: the first is when the game starts, then every 5 minutes and when laning ends (`tests/live_session.rs`) |
| 81 | A setting that changes no question is saved in champion select (auto-apply, text size) | Do not ask Claude again; a final rune page stays as shown (`tests/engine.rs`) |
| 82 | The page on screen changes after an apply (Claude answered after "Apply") | Stop saying "Applied to League" (`tests/engine.rs`) |
| 83 | The player sets their ADC to the champion shown as their support, or the reverse | Swap the two (`src/matchup.test.js`) |
| 84 | Lookup or in-game numbers come from an earlier visit because OP.GG is down | Say so (`tests/lookup.rs`, `tests/live_session.rs`) |
| 85 | Two of one champion (One for All), or Claude repeats a line | List it once, or both players; never break the screen (`tests/live_plan.rs`, `tests/ai.rs`, `e2e/layout.test.js`) |
| 86 | ARAM: the player swaps with the bench again and again | Write runes only once the champion has stayed 3 s (`tests/aram.rs`) |
| 87 | The image cache was made before Peel kept Howling Abyss items | Fetch it again on the same patch (`tests/ddragon.rs`) |
| 88 | An ARAM or Mayhem game ends | No review, and nothing for the group helper (`tests/aram.rs`; the runner is not tested) |
| 89 | League assigns no position, or one Peel does not know | Use the usual role from Settings (`tests/roles.rs`) |
| 90 | Positions are swapped in champion select | Change role at once (`tests/roles.rs`) |
| 91 | A role has no champion groups | Say which to choose; still show runes and items (`tests/roles.rs`) |
| 92 | A jungler's rune advice leaves out Smite | Refuse it (`tests/roles.rs`) |
| 93 | A settings file from before the other roles | Load it as before (`tests/roles.rs`) |
| 94 | A support item's quest upgrade appears in the statistics | Never suggest it; start with World Atlas (`tests/opgg.rs`) |
| 95 | A personal win rate outside the ADC | Say it counts all roles (`tests/roles.rs`) |
| 96 | An engage support (Rakan) reaches you but has bought no damage, ahead or not | Change nothing for them (`tests/live_order.rs`, `tests/live_session.rs`) |
| 97 | A physical carry who does not dive (Tristana) is ahead | Answer with the armour item, over Claude's order too (`tests/live_session.rs`) |
| 98 | A champion deals mixed damage | Go by what they bought; until that says, change nothing (`tests/live_session.rs`) |
| 99 | The draft warned of someone who is not ahead in the game | In the game only those ahead count as damage threats (`tests/live_session.rs`) |
| 100 | Someone can reach you and Exhaust is listed for your champion | Suggest it in words; Apply never sets it (`tests/engine.rs`) |
| 101 | An item option has under 200 games in its slot (support fifth items) | Hide it; a slot with no numbers at all is not shown (`tests/live_order.rs`) |
| 102 | The item for this game is not in the slot's statistics | List it first with its reason and say there are too few games (`tests/live_order.rs`) |
| 103 | An option clashes with the rest of the order or the bag, or its slot is bought | Leave it out (`tests/live_order.rs`) |
| 104 | A page or item won often against this opponent, over few games | Under 200 games it is no candidate, and luck counts against a small sample (`tests/live_order.rs`) |
| 105 | One page or item is both the most played and the best | List it once and say both; one page alone is no comparison (`tests/live_order.rs`, `tests/engine.rs`) |
| 106 | The best players' games are few, or all on other opponents | Show the count and "Any opponent"; under 30 games show nothing (`tests/engine.rs`) |
| 107 | One of the best players' match lists fails | Count the others; no game at all is no data (`tests/opgg.rs`) |
| 108 | A match list carries player names and match ids | Only counts leave the reader; nothing else is kept or cached (`tests/opgg.rs`) |
| 109 | A site forbids a page, or its rules cannot be read | The page is never asked for; no rules at all is a yes (`tests/sites.rs`) |
| 110 | A site refuses, asks for a login or shows a bot check | It is left alone for the rest of the session; the other sources answer (`tests/sites.rs`) |
| 111 | A page is about another champion, role or patch, or its layout changed | It is not used (`tests/sites.rs`) |
| 112 | A site counts boots or the support quest item in the core | Its lists are shifted so that places match (`tests/live_order.rs`) |
| 113 | Two sources disagree on an item | The largest sample gives the number; one two points or more away is shown with its games (`tests/live_order.rs`) |
| 114 | Claude names a page, item or spell that is not a candidate | The answer shape allows only the candidates; anything else is dropped and the rules stand (`tests/ai.rs`, `tests/live_session.rs`) |
| 115 | One rune page and one pair of spells | Claude is not asked, and nothing waits (`tests/engine.rs`) |
| 116 | A slow site while Claude waits for every candidate | Runes wait only for sites that have rune pages, and at most 2 of the 8 seconds after the last lock (`tests/engine.rs`) |
| 117 | An enemy gets ahead after Claude answered in the game | The fixed rules answer that one; Claude is asked once a game (`tests/live_session.rs`) |
| 118 | The player builds a later item first | A part worth 600 or more that points to one item brings it to next; a planned item wins a tie only over items it cannot be held with, else nothing moves (`tests/live_order.rs`) |
| 119 | The player buys an item that is not in the order | A planned later item is left out only when the bought one does all its jobs (healing cut, burst, magic, crowd control), and the panel says so; core items stay (`tests/live_order.rs`) |
| 120 | A rule wants an item for a job that is already done | It is not added (`tests/live_order.rs`) |
| 121 | The best part of the next item is almost affordable | Within 300 gold: "Stay for 1,000 gold: Serrated Dirk before Pickaxe". Further away, the next best part is worth the trip (`tests/live_alerts.rs`) |
| 122 | A preferred part nobody has confirmed | It is left out of `data/components.csv`; the general rule applies |
| 123 | The list is full and an item is added for a threat | The last item with no reason attached is cut first, never the next to buy or boots while another can go (`tests/live_order.rs`) |
| 124 | The first trip home | The best row of the owner's table the gold covers is named, unless a part answers this game; a row under 800 gold starts no trip but is named on a low health or mana recall (`tests/live_order.rs`, `tests/live_alerts.rs`) |
| 125 | The player has bought a part, Cull or a finished item, or the boots are unseen in the quest slot | The table no longer applies; the parts of the next item decide |
