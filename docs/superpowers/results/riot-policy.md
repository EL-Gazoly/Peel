# Riot's policy and Peel's live features

Read on 2026-12-28. Quotes are copied from the pages' own text.

## Pages
| Page | Read |
|---|---|
| https://developer.riotgames.com/policies/general ("LAST UPDATED: MAY 29, 2025") | Yes |
| https://developer.riotgames.com/docs/lol (League documentation) | Yes |
| https://developer.riotgames.com/terms (API Terms) | Yes, searched for the relevant clauses only |
| support.riotgames.com, www.riotgames.com (Terms of Service, Third Party Applications, Vanguard) | **No.** This environment's network does not allow them |

So nothing here says what Riot's Terms of Service or anti-cheat will do to an account.

## What the policy says
General policies, "Game Integrity":
- "Products cannot create an unfair advantage for players, like a cheating program or giving some players an advantage that others would not otherwise have."
- "Products should increase, and not decrease the diversity of game decisions (builds, compositions, characters, decks)."
- "Products should not remove game decisions, but may highlight decisions that are important and give multiple choices to help players make good decisions."
- "Products cannot de-anonymize players who cannot reasonably be identified from visible information."

League documentation, "Game Integrity":
- "Products must not use or incorporate information not present in the game client that would give players a competitive edge (e.g., automatically or manually allowing tracking enemy ultimate cooldowns), especially when such data is not already accessible through regular gameplay."
- "Products cannot identify or analyze players who are deliberately hidden by the game."

League documentation, "Examples of Approved Use Cases for Production Keys" includes:
- "Game overlays that provide static data that is available prior to the game."

League documentation, "Examples of Unapproved Use Cases" ("The following use cases will not be approved:"):
- "Products may not provide any game-session-specific information that would be previously unknown to the player."
- "Apps that dictate player decisions."
- "Apps that violate the general game policies."

Registration, "Product Registration":
- "All products must be registered in, and audited by Riot Games through the Developer Portal"
- "Any new features or changes to a product must be audited through the product’s page in the Developer Portal"

League Client API: "This service is not officially supported for use with third party applications." and "Either create a new application or leave a note on your existing application in the Developer Portal."

API Terms forbid use that "disrupts, circumvents, or interferes with any part of the Game", that "forges or modifies any data processed or distributed by the Game", or that "enables or promotes cheating in the Game."

## Forbidden outright, plainly
1. **Peel is not registered**, and the policy says all products must be. This covers every part of the app, champion select included.
2. **Recall advice and other "do this now" lines** read as an app that dictates player decisions, which "will not be approved". Peel words them as highlights with the reason, which does not change what they are.
3. **In-game conclusions worked out from the running game** (live item order, fed alerts, recall windows, timers, strip lines) risk the "game-session-specific information that would be previously unknown to the player" line. Each input is visible in the game client, but the conclusion is Peel's.

The owner has decided to build them anyway, each behind its own switch, off by default, accepting that the account may be banned.

## Feature by feature
"Allowed", "Risk" and "Not approved" are this project's reading, not Riot's ruling.

| Live feature | Reading |
|---|---|
| Watch-out card | Closest to the approved "static data that is available prior to the game" |
| Game plan | Same, while it uses only the champions. "Play safe/aggressive" is advice, not a command |
| Item order that adjusts | Risk: built from the running game. An alternative is shown where there is a real choice |
| Fed players | Risk: analyses the players in this game from scoreboard numbers |
| Objective timers | Risk. Built only from the game's own objective events; no hidden information |
| Jungle reminders | Low to medium: clock and public events only |
| Where their jungler, mid and support probably are | Risk: a conclusion about positions the player was not shown. From public events only, under the jungle switch |
| Power spikes (finished items against your opponent) | Risk, as fed players: scoreboard items only |
| Recall advice | Not approved (dictates decisions) |
| Death and shopping tips | Not approved, as recall advice; under the same switch |
| Strip (overlay) | Carries the above onto the game screen; no overlay may show what is listed as unapproved |

Not built, whatever the switches: enemy ability, ultimate or summoner spell cooldown tracking (the policy's own example), reading game memory, capturing the screen, hiding from anti-cheat, sending input to the game. Peel reads only the League client's local interface and the Live Client Data API on 127.0.0.1.

## Changed because of this reading
- Champion select no longer looks up the name of an ally the client marks as hidden (logic gap 46).
- Settings shows Riot's required notice and a plain warning above the live switches.
