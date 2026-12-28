// The win rate has its own place on a card, so the sentence that says it again is dropped.

// The first words of the sentence `picks.rs` and `support.rs` write about a matchup.
const SAID = /^Wins \d+% of [\d,]+ games against /;

/** The reasons still worth a line beside the win rate. */
export const others = (card) => card.reasons.filter((r) => card.win_rate === null || !SAID.test(r));

/** "52% into Caitlyn", or the first reason where there are no numbers. */
export const shortReason = (card) =>
  card.win_rate !== null && card.against ? `${Math.round(card.win_rate)}% into ${card.against}` : (card.reasons[0] ?? "");
