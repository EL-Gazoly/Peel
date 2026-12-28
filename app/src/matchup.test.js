import assert from "node:assert/strict";
import { test } from "node:test";
import { others, shortReason } from "./matchup.js";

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
