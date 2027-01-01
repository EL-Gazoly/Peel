import assert from "node:assert/strict";
import { test } from "node:test";
import { correction, others, rates } from "./matchup.js";

const rec = (name, win_rate, games) => ({ name, win_rate, games });
const card = (vs, withAlly, reasons = []) => ({ vs, with: withAlly, reasons });

test("a card says both numbers and does not say them twice", () => {
  const jinx = card(rec("Caitlyn", 52.4, 19241), rec("Lulu", 54, 900), [
    "Wins 52% of 19,241 games against Caitlyn.",
    "Wins 54% with Lulu.",
    "Range to trade back with Lux.",
  ]);
  assert.deepEqual(rates(jinx), [
    { text: "52% into Caitlyn", low: false },
    { text: "54% with Lulu", low: false },
  ]);
  assert.deepEqual(others(jinx), ["Range to trade back with Lux."]);
});

test("few games are marked, and none are said", () => {
  assert.deepEqual(rates(card(rec("Caitlyn", 48, 40), rec("Lulu", null, 0))), [
    { text: "48% into Caitlyn (low data)", low: true },
    { text: "No data with Lulu", low: true },
  ]);
});

test("a side nobody has shown yet is said", () => {
  assert.deepEqual(rates(card(null, null)), [
    { text: "No lane opponent shown yet", low: true },
    { text: "No partner shown yet", low: true },
  ]);
});

test("correcting one lane role to the champion in the other swaps them", () => {
  const lane = { enemy_adc: { id: 51 }, enemy_support: { id: 99 } };
  assert.deepEqual(correction("adc", 99, lane), { adc: 99, support: 51 });
  assert.deepEqual(correction("support", 51, lane), { adc: 99, support: 51 });
  assert.deepEqual(correction("adc", 25, lane), { adc: 25, support: 99 });
  assert.deepEqual(correction("support", 25, { enemy_adc: null, enemy_support: null }), { adc: null, support: 25 });
});

test("a lane of one takes just the opponent named", () => {
  assert.deepEqual(correction("solo", 238, { enemy_adc: null, enemy_support: null }), { solo: 238 });
});
