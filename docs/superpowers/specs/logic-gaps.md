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
| 7 | Player is not assigned ADC, or the mode is not Summoner's Rift | Stay quiet and say why |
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
