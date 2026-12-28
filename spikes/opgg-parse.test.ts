import assert from "node:assert/strict";
import test from "node:test";
import { championKey, csvRow, matchupRow, parseRows } from "./opgg-parse.ts";

const guide = JSON.stringify({ data: { counters: [{ champion_name: "Kai'Sa", play: 400, win: 220 }] } });

test("champion names become OP.GG keys", () => {
  assert.equal(championKey("Kai'Sa"), "KAISA");
  assert.equal(championKey("Miss Fortune"), "MISS_FORTUNE");
});

test("a listed opponent gives games and win rate", () => {
  assert.deepEqual(matchupRow(guide, "kaisa"), { games: 400, winRate: 0.55 });
});

test("an unlisted opponent, an error text or zero games is no data, not 0%", () => {
  assert.deepEqual(matchupRow(guide, "Leona"), {});
  assert.deepEqual(matchupRow("Internal error", "Leona"), {});
  const zero = JSON.stringify({ data: { counters: [{ champion_name: "Leona", play: 0, win: 0 }] } });
  assert.deepEqual(matchupRow(zero, "Leona"), {});
});

test("reads OP.GG's compact class format", () => {
  const text = `class Data: synergies\nclass Synergie: synergy_champion_name,play,win\n\nX(Data([Synergie("Kai'Sa",9262,4987),Synergie("Nunu & Willump",10,5)]))`;
  assert.deepEqual(parseRows(text, "Synergie"), [
    { synergy_champion_name: "Kai'Sa", play: 9262, win: 4987 },
    { synergy_champion_name: "Nunu & Willump", play: 10, win: 5 },
  ]);
  assert.deepEqual(parseRows("Internal error", "Synergie"), []);
});

test("missing numbers are empty cells", () => {
  assert.equal(csvRow(["Jinx", "Leona", "support", undefined, undefined]), "Jinx,Leona,support,,");
});
