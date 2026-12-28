/** What counts as a successful answer in the latency test. */
export type Task = "pick" | "runes";
export type Reply = { stop_reason: string | null; content: { type: string; text?: string }[] };
type Verdict = { ok: boolean; reason: string };

const fail = (reason: string): Verdict => ({ ok: false, reason });

export function judge(task: Task, reply: Reply, allowed: { champions: string[] }): Verdict {
  if (reply.stop_reason !== "end_turn") return fail(`stop: ${reply.stop_reason}`);
  let answer: any;
  try {
    answer = JSON.parse(reply.content.find((b) => b.type === "text")?.text ?? "");
  } catch {
    return fail("unparsable");
  }
  if (task === "pick") {
    if (typeof answer.champion !== "string" || !answer.reason) return fail("unparsable");
    if (!allowed.champions.includes(answer.champion)) return fail(`outside groups: ${answer.champion}`);
  } else {
    const sizes = { primary: 3, secondary: 2, shards: 3, spells: 2 };
    const complete =
      answer.keystone && answer.secondaryTree &&
      Object.entries(sizes).every(([key, size]) => answer[key]?.length === size);
    if (!complete) return fail("incomplete page");
  }
  return { ok: true, reason: "" };
}

export function summary(ok: number, total: number): string {
  return `${total > 0 && ok * 20 >= total * 19 ? "PASS" : "FAIL"} ${ok}/${total}`;
}
