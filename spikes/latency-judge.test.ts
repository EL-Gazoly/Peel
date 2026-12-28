import assert from "node:assert/strict";
import test from "node:test";
import { judge, summary } from "./latency-judge.ts";

const allowed = { champions: ["Jinx", "Ashe"] };
const reply = (text: string, stop_reason = "end_turn") => ({ stop_reason, content: [{ type: "thinking" }, { type: "text", text }] });
const page = {
  keystone: "a", primary: ["b", "c", "d"], secondaryTree: "e", secondary: ["f", "g"],
  shards: ["h", "i", "j"], spells: ["Flash", "Heal"],
};

test("a grouped champion with a reason passes", () => {
  assert.deepEqual(judge("pick", reply('{"champion":"Ashe","reason":"range"}'), allowed), { ok: true, reason: "" });
});

test("a champion outside the groups fails", () => {
  assert.equal(judge("pick", reply('{"champion":"Zed","reason":"x"}'), allowed).reason, "outside groups: Zed");
});

test("a refusal or cut-off reply fails", () => {
  assert.equal(judge("pick", reply('{"champion":"Ashe","reason":"r"}', "max_tokens"), allowed).reason, "stop: max_tokens");
});

test("unparsable output fails", () => {
  assert.equal(judge("pick", reply("Ashe, I think"), allowed).reason, "unparsable");
});

test("a rune page must be complete", () => {
  assert.equal(judge("runes", reply(JSON.stringify(page)), allowed).ok, true);
  assert.equal(judge("runes", reply(JSON.stringify({ ...page, shards: ["h"] })), allowed).reason, "incomplete page");
});

test("passing needs 19 of every 20", () => {
  assert.equal(summary(19, 20), "PASS 19/20");
  assert.equal(summary(18, 20), "FAIL 18/20");
  assert.equal(summary(0, 0), "FAIL 0/0");
});
