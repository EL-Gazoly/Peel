// Renders each screen and the strip, and checks the grid, alignment and type scale.
// Needs a build (`npm run build`) and Chromium.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { after, before, test } from "node:test";
import { chromium } from "playwright";
import { preview } from "vite";

// size/line weight, from the design's "Type scale".
const SCALE = ["64/72 800", "32/40 800", "24/32 800", "20/28 800", "16/24 800", "16/24 700", "16/24 500", "14/20 700", "14/20 500", "12/16 500"];
const SCENES = ["select", "problems", "settings", "first", "waiting", "quiet", "game", "off", "lookup", "reviews", "twins", "aram", "mayhem", "mayhemgame", "support", "mid", "jungle", "top", "midlookup"];
// Narrowest the window allows, one, two and three columns.
const WIDTHS = [400, 640, 960, 1440];

let server, browser, base;
before(async () => {
  server = await preview({ preview: { port: 4179 }, logLevel: "error" });
  base = server.resolvedUrls.local[0];
  // CHROMIUM points at another installed build, so none has to be downloaded.
  const local = process.env.CHROMIUM ?? "/opt/pw-browsers/chromium";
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
  await page.waitForSelector("h1, p", { state: "attached" });
  const result = await page.evaluate(() => {
    const boxes = "section, .picture, .card, .team li, button, input:not([type=checkbox], [type=radio]), select, .strip";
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
      named: Object.fromEntries(
        [".answer", ".ours", ".theirs", ".hero"].flatMap((q) => {
          const el = document.querySelector(q);
          return el ? [[q.slice(1), rect(el)]] : [];
        }),
      ),
      // Text that would lie straight on the splash art: nothing solid enough behind it.
      bare: all
        .filter((el) => el.matches(text) && [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim()))
        .filter((el) => {
          for (let at = el; at && !at.matches(".app, .strip"); at = at.parentElement) {
            const s = getComputedStyle(at);
            const alpha = s.backgroundColor.match(/[\d.]+/g)?.[3];
            if (s.backgroundColor !== "rgba(0, 0, 0, 0)" && (alpha === undefined || Number(alpha) >= 0.8)) return false;
            if (s.backgroundImage.startsWith("linear-gradient") && at.matches("button")) return false;
          }
          return !el.closest(".strip");
        })
        .map(describe),
      // Alegreya for headings (800), Alegreya Sans for the rest.
      faces: all
        .filter((el) => el.matches(text) && el.textContent.trim())
        .filter((el) => {
          const s = getComputedStyle(el);
          return (s.fontWeight === "800") === s.fontFamily.startsWith('"Alegreya Sans"') || !s.fontFamily.includes("Alegreya");
        })
        .map(describe),
      fonts: [...document.fonts].filter((f) => f.status === "loaded").map((f) => `${f.family} ${f.weight}`.replaceAll('"', "")),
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
  assert.deepEqual(page.faces, [], "wrong face");
  assert.deepEqual(page.bare, [], "text with nothing behind it but the art");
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
  const columns = async (width) => (await measure("?scene=select", width, 900)).named;
  const one = await columns(640);
  assert.deepEqual([one.ours.x, one.theirs.x], [one.answer.x, one.answer.x]);
  assert.ok(one.answer.y < one.ours.y && one.ours.y < one.theirs.y, "the answer comes first");
  const two = await columns(960);
  assert.ok(two.answer.y < two.ours.y, "the answer comes first");
  assert.equal(two.ours.y, two.theirs.y, "shared top");
  assert.equal(two.ours.x, two.answer.x, "shared left");
  assert.equal(two.theirs.x + two.theirs.w, two.answer.x + two.answer.w, "shared right");
  const three = await columns(1280);
  assert.deepEqual([three.answer.y, three.theirs.y], [three.ours.y, three.ours.y], "shared top");
  assert.deepEqual([three.ours.w, three.theirs.w], [232, 232]);
  assert.ok(three.ours.x < three.answer.x && three.answer.x < three.theirs.x);
  assert.equal(three.ours.y + three.ours.h, three.theirs.y + three.theirs.h, "shared foot");
});

test("the teams' seats line up across the screen", async () => {
  const { boxes } = await measure("?scene=select", 1280, 900);
  const seats = boxes.filter((b) => b.name.startsWith("li") && b.w === 232);
  assert.equal(seats.length, 10);
  assert.deepEqual(seats.slice(0, 5).map((s) => s.y), seats.slice(5).map((s) => s.y));
});

test("the headings and text are set in the shipped fonts", async () => {
  const { fonts } = await measure("?scene=select", 1280, 900);
  for (const face of ["Alegreya 800", "Alegreya Sans 500", "Alegreya Sans 700"]) assert.ok(fonts.includes(face), face);
});

test("strip", async () => {
  // The narrowest strip, with the longest lines.
  for (const hash of ["#strip-test", "#strip-move"]) {
    const page = await measure(hash, 520, 88);
    checkCommon(page);
    assert.equal(page.scrolls, false);
    assert.equal(page.lines.length, 3);
    assert.deepEqual(page.types.map((t) => t.type), ["24/32 800", "16/24 500", "16/24 500"]);
  }
});

test("a game with item order off says so instead of leaving the build out", async () => {
  const page = await browser.newPage();
  await page.goto(base + "?scene=noitems");
  await page.getByRole("region", { name: "Items" }).getByText("Item order is off").waitFor({ timeout: 2000 });
  await page.getByRole("button", { name: "Choose live help" }).click();
  await page.getByRole("region", { name: "Live help" }).waitFor({ timeout: 2000 });
  await page.close();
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

test("missing splash art is asked for once each, not for ever", async () => {
  const page = await browser.newPage();
  let asked = 0;
  await page.route("**/img/splash/**", (route) => {
    asked++;
    return route.fulfill({ status: 404 });
  });
  await page.goto(base + "?scene=select");
  await page.waitForTimeout(800);
  assert.ok(asked >= 1 && asked <= 2, `asked ${asked} times`);
  await page.close();
});

test("splash art is not blown up to fill a tall window", async () => {
  const page = await browser.newPage({ viewport: { width: 1280, height: 1440 } });
  const pixel = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
  await page.route("**/img/splash/**", (r) => r.fulfill({ body: Buffer.from(pixel, "base64"), contentType: "image/png" }));
  await page.goto(base + "?scene=select");
  const box = await page.locator(".backdrop img").boundingBox();
  // Data Dragon's art is 1215 x 717, the largest there is.
  assert.ok(Math.max(box.width / 1215, box.height / 717) <= 1.1, `${box.width} x ${box.height}`);
  await page.close();
});
