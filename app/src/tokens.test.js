// WCAG contrast of every colour pair the screens use, for every champion's colours.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { DEFAULT_PAIR, hues, PAIRS, pictureFor } from "./pairs.js";

const css = readFileSync(new URL("./tokens.css", import.meta.url), "utf8");
const traits = readFileSync(new URL("../../crates/peel-core/data/traits.csv", import.meta.url), "utf8");

const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
const linear = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const gamma = (c) => (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);

const solid = Object.fromEntries([...css.matchAll(/--([\w-]+):\s*(#[0-9a-f]{6})\b/gi)].map((m) => [m[1], rgb(m[2])]));
/** What shows where splash art is at its brightest behind a translucent surface. */
const overArt = ({ color, alpha }) => color.map((c) => c * alpha + (1 - alpha));

// The surfaces that take the skin's tint: lightness, strength and, for the see-through one, alpha.
const tinted = Object.fromEntries(
  [...css.matchAll(/--([\w-]+):\s*oklch\(([\d.]+) ([\d.]+) var\(--tint\)(?: \/ ([\d.]+))?\)/g)].map((m) => [
    m[1],
    { l: Number(m[2]), c: Number(m[3]), alpha: Number(m[4] ?? 1) },
  ]),
);
const usualTint = Number(css.match(/--tint:\s*([\d.]+)/)[1]);

/** OKLCH to sRGB, clipped as a screen would. */
function oklch(l, chroma, hue) {
  const a = chroma * Math.cos((hue * Math.PI) / 180);
  const b = chroma * Math.sin((hue * Math.PI) / 180);
  const [x, y, z] = [l + 0.3963377774 * a + 0.2158037573 * b, l - 0.1055613458 * a - 0.0638541728 * b, l - 0.0894841775 * a - 1.291485548 * b].map((v) => v ** 3);
  return [
    4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z,
    -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z,
    -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z,
  ].map((c) => gamma(Math.min(1, Math.max(0, c))));
}

const tone = (name) => Number(css.match(new RegExp(`--${name}: oklch\\(0\\.82 ([\\d.]+) var`))[1]);
const accents = (pair) => ({ accent: oklch(0.82, tone("accent"), pair[0]), accent2: oklch(0.82, tone("accent2"), pair[1]) });

const luminance = (colour) => {
  const [r, g, b] = colour.map(linear);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
function ratio(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

function surfaces(tint = usualTint) {
  const of = (name) => oklch(tinted[name].l, tinted[name].c, tint);
  return {
    bg: of("bg"),
    panel: of("panel"),
    "card-active": of("card-active"),
    "strip-bg": of("strip-bg"),
    physical: solid.physical,
    magic: solid.magic,
    mixed: solid.mixed,
    // Over the splash art.
    card: overArt({ color: of("card"), alpha: tinted.card.alpha }),
    scrim: overArt({ color: of("scrim"), alpha: tinted.scrim.alpha }),
  };
}
const every = Array.from({ length: 360 }, (_, hue) => hue);

const CHECKS = [
  // foreground, surfaces, minimum
  ["text", ["bg", "panel", "card", "scrim", "strip-bg"], 7], // picks, runes and items are read at a glance
  ["text", ["card-active"], 4.5],
  ["muted", ["bg", "panel", "card", "scrim", "card-active"], 4.5],
  ["support", ["bg", "panel", "card", "scrim"], 4.5],
  ["enemy", ["bg", "panel", "card"], 4.5],
  ["enemy", ["scrim"], 3], // a border only there
  ["warn", ["bg", "panel", "card", "scrim"], 4.5],
  ["danger", ["bg", "panel", "card"], 4.5],
  ["glow", ["panel", "card"], 3], // the mark on a changed rune
  ["text", ["physical", "magic", "mixed"], 4.5],
];

for (const [name, on, min] of CHECKS) {
  for (const surface of on) {
    test(`${name} on ${surface} is at least ${min}:1`, () => {
      for (const tint of every) {
        const got = ratio(solid[name], surfaces(tint)[surface]);
        assert.ok(got >= min, `${got.toFixed(2)} at tint ${tint}`);
      }
    });
  }
}

for (const [champion, pair] of [["default", DEFAULT_PAIR], ...Object.entries(PAIRS)]) {
  test(`${champion}'s two colours can be read wherever they are used`, () => {
    const on = surfaces();
    for (const [name, colour] of Object.entries(accents(pair))) {
      for (const [surface, min] of [["bg", 4.5], ["panel", 4.5], ["card", 4.5], ["scrim", 4.5], ["card-active", 4.5], ["strip-bg", 7]]) {
        const got = ratio(colour, on[surface]);
        assert.ok(got >= min, `${name} on ${surface}: ${got.toFixed(2)}`);
      }
      // Text on the Apply button and the skill keys.
      const got = ratio(solid["on-accent"], colour);
      assert.ok(got >= 7, `on-accent on ${name}: ${got.toFixed(2)}`);
    }
  });
}

// A skin can give any hue, on panels of any tint.
test("every hue a skin can give can be read on every tint", () => {
  const lightest = {};
  for (const tint of every) {
    for (const [surface, colour] of Object.entries(surfaces(tint))) {
      if (!lightest[surface] || luminance(colour) > luminance(lightest[surface])) lightest[surface] = colour;
    }
  }
  for (const hue of every) {
    for (const [name, colour] of Object.entries(accents([hue, hue]))) {
      for (const [surface, min] of [["bg", 4.5], ["panel", 4.5], ["card", 4.5], ["scrim", 4.5], ["card-active", 4.5], ["strip-bg", 7]]) {
        const got = ratio(colour, lightest[surface]);
        assert.ok(got >= min, `${name} ${hue} on ${surface}: ${got.toFixed(2)}`);
      }
      const got = ratio(solid["on-accent"], colour);
      assert.ok(got >= 7, `on-accent on ${name} ${hue}: ${got.toFixed(2)}`);
    }
  }
});

test("a skin's colours replace the champion's and tint the panels", () => {
  assert.equal(hues("Jinx"), "--hue: 355; --hue2: 230");
  assert.equal(hues("Jinx", [120, 40]), "--hue: 120; --hue2: 40; --tint: 120");
});

test("colours are read from the skin worn, or from the usual art of a champion with no pair", () => {
  const jinx = { name: "Jinx", image: "champion/Jinx" };
  assert.equal(pictureFor(jinx, "splash/Jinx_4"), "splash/Jinx_4");
  assert.equal(pictureFor(jinx, null), null);
  assert.equal(pictureFor({ name: "Ahri", image: "champion/Ahri" }, null), "splash/Ahri");
  assert.equal(pictureFor(null, null), null);
});

test("every champion that plays ADC has a pair picked for it", () => {
  const adcs = traits
    .split("\n")
    .filter((line) => !line.startsWith("#"))
    .map((line) => line.split(","))
    .filter((row) => row[1]?.includes("a"))
    .map((row) => row[0]);
  assert.ok(adcs.length > 20);
  assert.deepEqual(adcs.filter((name) => !PAIRS[name]), []);
});

test("body text is not glaring, and there is no pure black or white", () => {
  const got = Math.max(...every.map((tint) => ratio(solid.text, surfaces(tint).bg)));
  assert.ok(got <= 15, got.toFixed(2));
  assert.doesNotMatch(css, /#(000000|ffffff|000|fff)\b/i);
});
