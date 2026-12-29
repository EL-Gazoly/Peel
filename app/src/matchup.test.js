import assert from "node:assert/strict";
import { test } from "node:test";
import { correction, others, shortReason } from "./matchup.js";

const card = (win_rate, reasons) => ({ win_rate, against: win_rate === null ? null : "Caitlyn", reasons });

test("a card with a win rate says it short and does not say it twice", () => {
  const jinx = card(52.4, ["Wins 52% of 19,241 games against Caitlyn.", "Wins 54% with your Jinx."]);
  assert.equal(shortReason(jinx), "52% into Caitlyn");
  assert.deepEqual(others(jinx), ["Wins 54% with your Jinx."]);
});

test("without numbers the first reason stands", () => {
  const lulu = card(null, ["Can jump on Lux."]);
  assert.equal(shortReason(lulu), "Can jump on Lux.");
  assert.deepEqual(others(lulu), ["Can jump on Lux."]);
  assert.equal(shortReason(card(null, [])), "");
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
