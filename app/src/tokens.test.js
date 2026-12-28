// WCAG contrast of every colour pair the screens use.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const css = readFileSync(new URL("./tokens.css", import.meta.url), "utf8");
const tokens = Object.fromEntries([...css.matchAll(/--([\w-]+):\s*(#[0-9a-f]{6})\b/gi)].map((m) => [m[1], m[2]]));

function luminance(hex) {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a, b) {
  const [hi, lo] = [luminance(tokens[a]), luminance(tokens[b])].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

const PAIRS = [
  // foreground, background, minimum
  ["text", "bg", 4.5],
  ["text", "surface", 7], // picks, runes and items are read at a glance
  ["text", "surface-active", 4.5],
  ["danger", "bg", 4.5],
  ["text", "strip-bg", 7], // read at a glance
  ["border", "bg", 3],
  ["border", "surface", 3],
  ["focus", "bg", 3],
  ["focus", "surface", 3],
  ["muted", "bg", 4.5],
  ["muted", "surface", 4.5],
  ["muted", "surface-active", 4.5],
  ["warn", "bg", 4.5],
  ["warn", "surface", 4.5],
  ["bg", "warn", 4.5], // the mark inside a warning
  ["bg", "border", 4.5], // primary button
  ["danger", "surface", 4.5],
  ["border", "strip-bg", 3],
];

for (const [fg, bg, min] of PAIRS) {
  test(`${fg} on ${bg} is at least ${min}:1`, () => {
    assert.ok(tokens[fg] && tokens[bg], "token missing");
    assert.ok(contrast(fg, bg) >= min, contrast(fg, bg).toFixed(2));
  });
}

test("body text is not glaring, and there is no pure black or white", () => {
  assert.ok(contrast("text", "bg") <= 15, contrast("text", "bg").toFixed(2));
  for (const hex of Object.values(tokens)) assert.ok(!/^#(000000|ffffff)$/i.test(hex), hex);
});
