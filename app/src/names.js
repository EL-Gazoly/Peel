// Finding a champion from what was typed: "kaisa" is Kai'Sa.
export const plain = (name) => name.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");

/** Up to five champions holding the letters, those that start with them first. */
export function matching(champions, typed, taken = []) {
  const want = plain(typed);
  if (!want) return [];
  const later = (c) => Math.min(plain(c.name).indexOf(want), 1);
  return champions
    .filter((c) => !taken.includes(c.id) && plain(c.name).includes(want))
    .sort((a, b) => later(a) - later(b) || a.name.localeCompare(b.name))
    .slice(0, 5);
}

/** The five positions, as settings keys and as they are said. */
export const ROLES = [
  ["adc", "ADC"],
  ["support", "Support"],
  ["mid", "Mid"],
  ["jungle", "Jungle"],
  ["top", "Top"],
];
