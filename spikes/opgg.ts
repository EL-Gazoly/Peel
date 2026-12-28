// Throwaway probe (stage 1, task 3): how deep is OP.GG's matchup data?
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StreamableHTTPClientTransport } from "@modelcontextprotocol/sdk/client/streamableHttp.js";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { championKey, csvRow, matchupRow, numbers, parseRows, type Numbers } from "./opgg-parse.ts";

const ENEMIES = [
  ["Draven", "adc"], ["Caitlyn", "adc"], ["Leona", "support"],
  ["Nautilus", "support"], ["Lux", "support"], ["Morgana", "support"],
] as const;
const ENOUGH_GAMES = 200;

const groups = JSON.parse(readFileSync("groups.json", "utf8"));
const adcs: string[] = [...groups.main, ...groups.secondary, ...groups.third];

const client = new Client({ name: "peel-spike", version: "0.1.0" });
await client.connect(new StreamableHTTPClientTransport(new URL("https://mcp-api.op.gg/mcp")));
mkdirSync("out", { recursive: true });
writeFileSync("out/opgg-tools.json", JSON.stringify((await client.listTools()).tools, null, 2));

/** The reply text, or "" if the call failed. */
async function call(name: string, args: Record<string, unknown>): Promise<string> {
  try {
    const reply = await client.callTool({ name, arguments: args });
    const content = reply.content as { text?: string }[];
    return reply.isError ? "" : (content[0]?.text ?? "");
  } catch (e) {
    console.error(`${name} ${JSON.stringify(args)}: ${e}`);
    return "";
  }
}

const matchups = ["adc,enemy,enemy_role,games,win_rate"];
const synergies = ["adc,support,games,win_rate"];
const results: { role: string; data: Numbers }[] = [];

for (const adc of adcs) {
  for (const [enemy, role] of ENEMIES) {
    if (enemy === adc) continue;
    const text = await call("lol_get_lane_matchup_guide", {
      position: "adc", my_champion: championKey(adc), opponent_champion: championKey(enemy),
    });
    // The counters list is ADC against ADC. For an enemy support, a same-named
    // row would be that champion played as an ADC, so it must not be used.
    const data = role === "adc" ? matchupRow(text, enemy) : {};
    results.push({ role, data });
    matchups.push(csvRow([adc, enemy, role, data.games, data.winRate]));
  }
  const text = await call("lol_get_champion_synergies", {
    champion: championKey(adc), my_position: "adc", synergy_position: "support",
    desired_output_fields: ["data.synergies[].{synergy_champion_name,play,win}"],
  });
  const rows = parseRows(text, "Synergie");
  for (const support of groups.duoSupports as string[]) {
    const row = rows.find((r) => championKey(String(r.synergy_champion_name)) === championKey(support));
    const data = row ? numbers(row.play, row.win) : {};
    synergies.push(csvRow([adc, support, data.games, data.winRate]));
  }
}
await client.close();

writeFileSync("out/opgg-matchups.csv", matchups.join("\n") + "\n");
writeFileSync("out/opgg-synergies.csv", synergies.join("\n") + "\n");

const share = (rows: typeof results) =>
  `${rows.filter((r) => (r.data.games ?? 0) >= ENOUGH_GAMES).length}/${rows.length}`;
console.log(`pairs with ${ENOUGH_GAMES}+ games, all: ${share(results)}`);
console.log(`pairs with ${ENOUGH_GAMES}+ games, ADC against ADC: ${share(results.filter((r) => r.role === "adc"))}`);
