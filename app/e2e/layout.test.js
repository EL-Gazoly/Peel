// Renders each screen and the strip, and checks the grid, alignment and type scale.
// Needs a build (`npm run build`) and Chromium.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { after, before, test } from "node:test";
import { chromium } from "playwright";
import { preview } from "vite";

// size/line weight, from the design's "Type scale".
const SCALE = ["32/40 700", "24/32 600", "20/28 600", "16/24 500", "14/20 400", "12/16 500"];
const SCENES = ["select", "problems", "settings", "first", "waiting", "quiet", "game", "off", "lookup", "reviews"];
// Narrowest the window allows, one, two and three columns.
const WIDTHS = [400, 640, 960, 1440];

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

async function measure(address, width, height) {
  const page = await browser.newPage({ viewport: { width, height } });
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto(base + address);
  await page.waitForSelector("h1, p");
  const result = await page.evaluate(() => {
    const boxes = "section, .picture, button, input:not([type=checkbox], [type=radio]), select, .strip";
    const text = "h1, h2, h3, p, li, label, span, button, input, select";
    const describe = (el) => `${el.tagName.toLowerCase()} "${(el.textContent || el.title || el.getAttribute("aria-label") || "").trim().slice(0, 40)}"`;
    const rect = (el) => {
      const r = el.getBoundingClientRect();
      return { name: describe(el), x: r.x, y: r.y + scrollY, w: r.width, h: r.height };
    };
    const all = [...document.querySelectorAll(`${boxes}, ${text}`)].filter((el) => el.getClientRects().length);
    return {
      // The system's own dropdown is light on some platforms and hides our text.
      native: [...document.querySelectorAll("select")].filter((el) => getComputedStyle(el).appearance !== "none").length,
      sideways: document.documentElement.scrollWidth > innerWidth,
      scrolls: document.documentElement.scrollHeight > innerHeight,
      boxes: all.filter((el) => el.matches(boxes)).map(rect),
      lines: all.filter((el) => el.matches("h1, h2, h3, p, li")).map(rect),
      sections: [...document.querySelectorAll("section")].map(rect),
      clipped: all
        .filter((el) => !el.matches("input, select, li, .picture") && el.clientWidth > 0)
        // Text is lost only if it spills sideways or a box hides it. Some system fonts
        // draw a little past their line box, which shows in full.
        .filter(
          (el) =>
            el.scrollWidth > el.clientWidth ||
            (getComputedStyle(el).overflowY !== "visible" && el.scrollHeight > el.clientHeight),
        )
        .map(describe),
      types: all
        .filter((el) => el.matches(text) && el.textContent.trim())
        .map((el) => {
          const s = getComputedStyle(el);
          // Browsers ignore line height on form controls; give them the scale's for their size.
          const line = el.matches("input, select") ? { 14: 20, 16: 24 }[parseFloat(s.fontSize)] : parseFloat(s.lineHeight);
          return { name: describe(el), type: `${parseFloat(s.fontSize)}/${line} ${s.fontWeight}` };
        }),
    };
  });
  await page.close();
  return { ...result, errors };
}

const overlap = (a, b) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
const onGrid = (item, keys) => {
  for (const key of keys) assert.equal(Math.round(item[key] * 100) % 400, 0, `${item.name}: ${key}=${item[key]} is off the 4-point grid`);
};

function checkCommon(page) {
  assert.deepEqual(page.errors, []);
  assert.equal(page.native, 0, "a dropdown uses the system's look");
  assert.equal(page.sideways, false, "scrolls sideways");
  assert.deepEqual(page.clipped, [], "clipped text");
  for (const { name, type } of page.types) assert.ok(SCALE.includes(type), `${name}: ${type} is not on the type scale`);
  for (const box of page.boxes) onGrid(box, ["x", "y", "w", "h"]);
  // Text is as wide as its words; its position and height still sit on the grid.
  for (const line of page.lines) onGrid(line, ["y", "h"]);
  page.sections.forEach((a, i) =>
    page.sections.slice(i + 1).forEach((b) => assert.ok(!overlap(a, b), `${a.name} overlaps ${b.name}`)),
  );
}

for (const scene of SCENES) {
  for (const width of WIDTHS) {
    test(`${scene} at ${width}`, async () => checkCommon(await measure(`?scene=${scene}`, width, 900)));
  }
}

test("champion select uses one, two, then three columns with shared edges", async () => {
  const columns = async (width) => {
    const { sections } = await measure("?scene=select", width, 900);
    const [lane, pick, runes, support] = sections;
    return { lane, pick, runes, support };
  };
  const one = await columns(640);
  assert.equal(one.runes.x, one.pick.x);
  assert.equal(one.support.x, one.pick.x);
  assert.ok(one.pick.y < one.runes.y && one.runes.y < one.support.y, "the pick comes first");
  const two = await columns(960);
  assert.equal(two.pick.y, two.runes.y, "shared top");
  assert.equal(two.support.x, two.pick.x, "shared left");
  assert.equal(two.runes.x + two.runes.w, two.lane.x + two.lane.w, "shared right");
  const three = await columns(1440);
  assert.deepEqual([three.runes.y, three.support.y], [three.pick.y, three.pick.y], "shared top");
  assert.equal(three.runes.w, three.pick.w);
  assert.ok(Math.abs(three.support.w - three.pick.w) <= 16);
  assert.equal(three.support.x + three.support.w, three.lane.x + three.lane.w, "shared right");
});

test("the four bot lane pictures and names line up", async () => {
  for (const width of WIDTHS.slice(2)) {
    const { boxes, lines } = await measure("?scene=select", width, 900);
    const pictures = boxes.filter((b) => b.name.startsWith("span") && b.w === 48 && b.y < 200);
    assert.equal(pictures.length, 4);
    assert.equal(new Set(pictures.map((p) => p.y)).size, 1, "pictures");
    assert.deepEqual([...new Set(lines.filter((l) => l.name.startsWith("li") && l.w === 96).map((l) => l.h))].length, 1, "labels wrap unevenly");
  }
});

test("strip", async () => {
  // The narrowest strip, with the longest lines.
  for (const hash of ["#strip-test", "#strip-move"]) {
    const page = await measure(hash, 520, 88);
    checkCommon(page);
    assert.equal(page.scrolls, false);
    assert.equal(page.lines.length, 3);
    assert.deepEqual(page.types.map((t) => t.type), ["24/32 600", "16/24 500", "16/24 500"]);
  }
});

test("a strip with nothing to say draws nothing", async () => {
  const page = await browser.newPage({ viewport: { width: 520, height: 88 } });
  await page.goto(base + "?scene=game#strip");
  await page.waitForTimeout(200);
  assert.equal(await page.locator(".strip").count(), 0);
  await page.close();
});

test("the game screen uses one, two, then three columns", async () => {
  const columns = async (width) => {
    const { sections } = await measure("?scene=game", width, 900);
    return sections.slice(1).map((s) => s.x);
  };
  assert.equal(new Set(await columns(640)).size, 1);
  assert.equal(new Set(await columns(960)).size, 2);
  assert.equal(new Set(await columns(1440)).size, 3);
});
