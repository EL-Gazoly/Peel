// Throwaway probe (stage 1, task 4): does Claude answer within 8 seconds?
// COSTS MONEY. Run only with the owner's yes: `npm run latency -- --yes`.
import Anthropic from "@anthropic-ai/sdk";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { csvRow } from "./opgg-parse.ts";
import { judge, summary, type Task } from "./latency-judge.ts";

const MODELS = ["claude-sonnet-5-6", "claude-haiku-5-5"];
const CALLS = 20;

if (!process.argv.includes("--yes")) {
  console.log(`This makes ${MODELS.length * 2 * CALLS} paid API calls. Run again with --yes to agree.`);
  process.exit(1);
}
if (existsSync(".env")) process.loadEnvFile(".env");

const groups = JSON.parse(readFileSync("groups.json", "utf8"));
const champions: string[] = [...groups.main, ...groups.secondary, ...groups.third];
const cases: { name: string; banned: string[]; mine: string[]; theirs: string[] }[] =
  JSON.parse(readFileSync("cases.json", "utf8"));
const numbers = existsSync("out/opgg-matchups.csv") ? readFileSync("out/opgg-matchups.csv", "utf8") : "none";

const text = { type: "string" };
const list = { type: "array", items: text };
const object = (properties: Record<string, unknown>) => ({
  type: "object", properties, required: Object.keys(properties), additionalProperties: false,
});
const SCHEMAS: Record<Task, Record<string, unknown>> = {
  pick: object({ champion: { type: "string", enum: champions }, reason: text }),
  runes: object({ keystone: text, primary: list, secondaryTree: text, secondary: list, shards: list, spells: list }),
};
const ASKS: Record<Task, string> = {
  pick: "Which of my grouped ADCs should I pick? One or two sentences of reason. Never a banned or taken champion.",
  runes: "For the best of my available ADCs, give the rune page (keystone, 3 primary, secondary tree, 2 secondary, 3 stat shards) and 2 summoner spells.",
};

const client = new Anthropic();
const rows = ["model,task,ms,ok,reason"];
for (const model of MODELS) {
  for (const task of ["pick", "runes"] as Task[]) {
    let passed = 0;
    for (let i = 0; i < CALLS; i++) {
      const draft = cases[i % cases.length];
      const allowed = { champions: champions.filter((c) => !draft.banned.includes(c)) };
      const prompt = `${ASKS[task]}\nMy groups: ${JSON.stringify(groups)}\nDraft: ${JSON.stringify(draft)}\nOP.GG ADC matchups (csv):\n${numbers}`;
      const start = performance.now();
      let verdict: { ok: boolean; reason: string };
      try {
        const reply = await client.messages.create(
          {
            model,
            max_tokens: 4096,
            output_config: { effort: "low", format: { type: "json_schema", schema: SCHEMAS[task] } },
            messages: [{ role: "user", content: prompt }],
          },
          { timeout: 8000, maxRetries: 0 },
        );
        verdict = judge(task, reply, allowed);
      } catch (e) {
        // A bad key or request would fail every call: stop rather than report it as latency.
        if (e instanceof Anthropic.APIError && e.status && e.status < 500 && e.status !== 429) throw e;
        verdict = { ok: false, reason: e instanceof Error ? e.constructor.name : String(e) };
      }
      const ms = Math.round(performance.now() - start);
      if (verdict.ok) passed++;
      rows.push(csvRow([model, task, ms, String(verdict.ok), verdict.reason.replaceAll(",", ";")]));
    }
    console.log(`${model} ${task}: ${summary(passed, CALLS)}`);
    mkdirSync("out", { recursive: true });
    writeFileSync("out/latency.csv", rows.join("\n") + "\n");
  }
}
