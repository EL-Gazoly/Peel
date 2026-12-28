// Renders each screen and the strip, and checks the grid, alignment and type scale.
// Needs a build (`npm run build`) and Chromium.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { after, before, test } from "node:test";
import { chromium } from "playwright";
import { preview } from "vite";

// size/line weight, from the design's "Type scale".
const SCALE = ["32/40 700", "24/32 600", "20/28 600", "16/24 500", "14/20 400", "12/16 500"];

let server, browser, base;
before(async () => {
  server = await preview({ preview: { port: 4179 }, logLevel: "error" });
  base = server.resolvedUrls.local[0];
  const local = "/opt/pw-browsers/chromium";
  browser = await chromium.launch(existsSync(local) ? { executablePath: local } : {});
});
after(async () => {
  await browser?.close();
  await server?.close();
});

async function measure(hash, width, height) {
  const page = await browser.newPage({ viewport: { width, height } });
  await page.goto(base + hash);
  await page.waitForSelector("p");
  const result = await page.evaluate(() => ({
    scrolls: document.documentElement.scrollWidth > innerWidth || document.documentElement.scrollHeight > innerHeight,
    items: [...document.querySelectorAll("h1, p, button")].map((el) => {
      const r = el.getBoundingClientRect();
      const s = getComputedStyle(el);
      return {
        tag: el.tagName,
        name: el.textContent.trim(),
        x: r.x, y: r.y, w: r.width, h: r.height,
        clipped: el.scrollWidth > el.clientWidth || el.scrollHeight > el.clientHeight,
        type: `${parseFloat(s.fontSize)}/${parseFloat(s.lineHeight)} ${s.fontWeight}`,
      };
    }),
  }));
  await page.close();
  return result;
}

const overlap = (a, b) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

function checkCommon({ scrolls, items }) {
  assert.equal(scrolls, false, "scrolls");
  for (const item of items) {
    assert.ok(!item.clipped, `clipped: ${item.name}`);
    assert.ok(SCALE.includes(item.type), `${item.name}: ${item.type} is not on the type scale`);
    for (const key of ["x", "y", "w", "h"]) {
      // Text blocks may use the 4-point half step; controls may not.
      const step = item.tag === "BUTTON" ? 8 : 4;
      assert.equal(item[key] % step, 0, `${item.name}: ${key}=${item[key]} is off the ${step}-point grid`);
    }
  }
  items.forEach((a, i) => items.slice(i + 1).forEach((b) => assert.ok(!overlap(a, b), `${a.name} overlaps ${b.name}`)));
}

for (const width of [320, 480, 800]) {
  test(`main window at ${width}`, async () => {
    const page = await measure("", width, 320);
    checkCommon(page);
    const [title, text, show, hide] = page.items;
    assert.equal(text.x, title.x, "left edges");
    assert.equal(show.x, title.x, "left edges");
    assert.equal(hide.y, show.y, "buttons share a top edge");
    assert.equal(hide.x - (show.x + show.w), 8, "button gap");
  });
}

test("strip", async () => {
  const page = await measure("#strip", 520, 88);
  checkCommon(page);
  assert.equal(page.items.length, 3);
  for (const line of page.items) assert.equal(line.type, "16/24 500");
});
