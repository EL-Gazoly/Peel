import assert from "node:assert/strict";
import { test } from "node:test";
import { freshness } from "./freshness.js";

test("names the patch and the games behind a suggestion", () => {
  assert.deepEqual(freshness("16.24.1", 12480), { text: "Patch 16.24.1. 12,480 games.", low: false });
});

test("warns under 200 games and when there are none", () => {
  assert.equal(freshness("16.24.1", 199).low, true);
  assert.equal(freshness("16.24.1", 200).low, false);
  assert.deepEqual(freshness("16.24.1", 0), { text: "Patch 16.24.1. No game count.", low: true });
});

test("advice that has no statistics shows the patch alone, without a warning", () => {
  assert.deepEqual(freshness("16.24.1"), { text: "Patch 16.24.1.", low: false });
});
