// The patch and game count behind a suggestion (design, "Freshness label").

// The same line as `stats::ENOUGH_GAMES` in Rust.
const ENOUGH_GAMES = 200;

/**
 * @param {string} patch
 * @param {number} [games] left out for advice that rests on no statistics
 */
export function freshness(patch, games) {
  const head = patch ? `Patch ${patch}.` : "Patch unknown.";
  if (games === undefined) return { text: head, low: false };
  const count = games ? `${games.toLocaleString("en-US")} games.` : "No game count.";
  return { text: `${head} ${count}`, low: games < ENOUGH_GAMES };
}
