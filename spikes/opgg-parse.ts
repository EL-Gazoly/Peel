/** Parsing of OP.GG MCP replies. A missing number stays undefined: it is never 0. */
export type Numbers = { games?: number; winRate?: number };

/** "Kai'Sa" -> "KAISA", "Miss Fortune" -> "MISS_FORTUNE". */
export function championKey(name: string): string {
  return name.toUpperCase().replace(/['.]/g, "").replace(/[^A-Z]+/g, "_");
}

export function numbers(games: unknown, wins: unknown): Numbers {
  if (typeof games !== "number" || typeof wins !== "number" || games <= 0) return {};
  return { games, winRate: Math.round((wins / games) * 10000) / 10000 };
}

/** `lol_get_lane_matchup_guide` replies with JSON; `data.counters` lists same-lane opponents. */
export function matchupRow(text: string, enemy: string): Numbers {
  let counters: { champion_name: string; play: number; win: number }[];
  try {
    counters = JSON.parse(text).data.counters ?? [];
  } catch {
    return {};
  }
  const row = counters.find((c) => championKey(c.champion_name) === championKey(enemy));
  return row ? numbers(row.play, row.win) : {};
}

/**
 * Other tools reply in a compact form: `class Name: field,field` headers, then
 * `Name(value,value)` rows whose values are JSON literals.
 */
export function parseRows(text: string, cls: string): Record<string, unknown>[] {
  const header = text.match(new RegExp(`^class ${cls}: (.+)$`, "m"));
  if (!header) return [];
  const fields = header[1].split(",");
  return [...text.matchAll(new RegExp(`\\b${cls}\\(([^()\\[\\]]*)\\)`, "g"))].map((m) => {
    const values: unknown[] = JSON.parse(`[${m[1]}]`);
    return Object.fromEntries(fields.map((f, i) => [f, values[i]]));
  });
}

export function csvRow(cells: (string | number | undefined)[]): string {
  return cells.map((c) => c ?? "").join(",");
}
