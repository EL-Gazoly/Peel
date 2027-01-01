# A game plan that follows the game, and both win rates on the cards

Approved by the owner on 2027-01-02.

## Why
- While picking, the owner wants each champion's win rate against the enemy in lane and with the lane partner.
- The game plan was worked out from the champions alone and never changed during the game.

## Approaches
1. Rules only: free, but only says what the rules know.
2. Rules plus one Claude request when laning ends.
3. Rules plus a Claude request every 5 minutes of game time and when laning ends. **Picked** by the owner.
   It costs several paid requests a game (not measured).

## Win rates
- Every pick and partner card has two lines: against the opponent, and with the partner.
- The numbers are the champion's across all players on OP.GG, not the owner's own.
- Under 200 games is shown and marked "low data". No champion or no row is said, not left blank.
- Synergies and matchups are also fetched for a hovered or locked champion outside the groups.

## Game plan
- Phase, worked out from the feed on every read: early until 14:00 or until a turret falls to someone in the
  player's lane; late from 25:00; mid between. Turrets taken by minions alone are not seen.
- Early: the plan as before. Mid and late: rules from who is ahead (item value and kills), who is fed, the
  player's role and the next objective. Tower counts are not used.
- A short alert says when the phase changes.
- Claude: asked at the start as before, then again 5 minutes of game time after the last question, and when
  the phase changes. Its last answer stands until the next one, except across a phase change, where the
  rules stand in until the answer arrives. A game first seen late waits one interval before asking.
- ARAM and Mayhem: unchanged, they have no plan.
