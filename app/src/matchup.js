// The win rate has its own place on a card, so the sentence that says it again is dropped.

// The first words of the sentence `picks.rs` and `support.rs` write about a matchup.
const SAID = /^Wins \d+% of [\d,]+ games against /;

/** The reasons still worth a line beside the win rate. */
export const others = (card) => card.reasons.filter((r) => card.win_rate === null || !SAID.test(r));

/** "52% into Caitlyn", or the first reason where there are no numbers. */
export const shortReason = (card) =>
  card.win_rate !== null && card.against ? `${Math.round(card.win_rate)}% into ${card.against}` : (card.reasons[0] ?? "");

/**
 * The lane after the player names one opponent. In the bot lane, picking the champion
 * already in the other place swaps them.
 */
export function correction(role, id, lane) {
  if (role === "solo") return { solo: id };
  const next = { adc: lane.enemy_adc?.id ?? null, support: lane.enemy_support?.id ?? null };
  const other = role === "adc" ? "support" : "adc";
  if (next[other] === id) next[other] = next[role];
  next[role] = id;
  return next;
}
