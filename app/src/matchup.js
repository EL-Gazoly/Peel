// The two numbers have their own place on a card, so the sentences that say them again are dropped.

// How `picks.rs` and `support.rs` write about a matchup and a pair.
const SAID_INTO = /^Wins \d+% of [\d,]+ games against /;
const SAID_WITH = /^Wins \d+% with /;

const has = (record) => record !== null && record.win_rate !== null;

/** The reasons still worth a line beside the numbers. */
export const others = (card) =>
  card.reasons.filter((r) => !(has(card.vs) && SAID_INTO.test(r)) && !(has(card.with) && SAID_WITH.test(r)));

// The same line as `stats::ENOUGH_GAMES` in Rust.
const line = (record, word, missing) => {
  if (!record) return { text: missing, low: true };
  if (record.win_rate === null) return { text: `No data ${word} ${record.name}`, low: true };
  const low = record.games < 200;
  return { text: `${Math.round(record.win_rate)}% ${word} ${record.name}${low ? " (low data)" : ""}`, low };
};

/** "52% into Caitlyn" and "54% with Lulu", or why there is no number. */
export const rates = (card) => [
  line(card.vs, "into", "No lane opponent shown yet"),
  line(card.with, "with", "No partner shown yet"),
];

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
