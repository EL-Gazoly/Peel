// The settings screen as a person uses it, in WebKit (the Mac app's engine) with a
// stand-in for Rust that saves and sends the snapshot back, a little late.
// Needs a build (`npm run build`) and Playwright's WebKit.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { webkit } from "playwright";
import { preview } from "vite";
import { scene } from "../src/scenes.ts";

let server, browser, base;
before(async () => {
  server = await preview({ preview: { port: 4180 }, logLevel: "error" });
  base = server.resolvedUrls.local[0];
  browser = await webkit.launch();
});
after(async () => {
  await browser?.close();
  await server?.close();
});

const start = scene("settings");
const champions = [
  [202, "Jhin"],
  [22, "Ashe"],
  [145, "Kai'Sa"],
  [21, "Miss Fortune"],
  [51, "Caitlyn"],
  [222, "Jinx"],
].map(([id, name]) => ({ id, name, image: `champion/${id}` }));

async function open(options = {}) {
  const page = await browser.newPage({ viewport: { width: 960, height: 700 }, ...options });
  await page.addInitScript((first) => {
    let snapshot = first;
    const callbacks = [];
    window.__TAURI_INTERNALS__ = {
      transformCallback: (f) => callbacks.push(f) - 1,
      convertFileSrc: (path) => `/img/${path}`,
      invoke: async (command, args) => {
        if (command === "plugin:event|listen") window.__emit = (s) => callbacks[args.handler]({ payload: s });
        if (command === "get_snapshot") return snapshot;
        if (command === "pick_league") {
          const next = window.__picks.shift();
          if (next instanceof Object) throw next.failure;
          return next;
        }
        if (command === "save_settings") {
          snapshot = { ...snapshot, settings: JSON.parse(JSON.stringify(args.settings)) };
          window.__saved = snapshot.settings;
          setTimeout(() => window.__emit(snapshot), 100);
        }
      },
    };
  }, { ...start, champions, settings: { ...start.settings, role_groups: { adc: [[], [], []] } } });
  await page.goto(base);
  await page.getByRole("button", { name: "Settings" }).click();
  return page;
}

const main = (page) => page.getByRole("combobox", { name: "Add to Main" });
const saved = (page) => page.evaluate(() => window.__saved?.role_groups.adc);

test("the window scrolls with the wheel", async () => {
  const page = await open();
  await page.mouse.move(480, 350);
  await page.mouse.wheel(0, 600);
  await page.waitForFunction(() => scrollY > 0, null, { timeout: 2000 });
  await page.close();
});

test("Enter adds, group after group", async () => {
  const page = await open();
  for (const [group, name] of [["Main", "Jhin"], ["Main", "Ashe"], ["Secondary", "Jinx"], ["Third", "Caitlyn"]]) {
    const box = page.getByRole("combobox", { name: `Add to ${group}` });
    await box.fill(name);
    await box.press("Enter");
    await page.getByRole("button", { name: `Remove ${name} from ${group}` }).waitFor({ timeout: 2000 });
  }
  assert.deepEqual(await saved(page), [[202, 22], [222], [51]]);
  await page.close();
});

test("part of a name, or one without its punctuation, is enough", async () => {
  const page = await open();
  for (const typed of ["kaisa", "miss f", "cait"]) {
    await main(page).fill(typed);
    await main(page).press("Enter");
    await page.waitForTimeout(200);
  }
  assert.deepEqual(await saved(page), [[145, 21, 51], [], []]);
  await page.close();
});

test("a suggestion can be clicked or picked with the arrows", async () => {
  const page = await open();
  await main(page).fill("j");
  await page.getByRole("option", { name: "Jinx" }).click();
  await page.waitForTimeout(200);
  await main(page).fill("j");
  await main(page).press("ArrowDown");
  await main(page).press("Enter");
  await page.waitForTimeout(200);
  // Jinx is taken, so only Jhin is offered the second time.
  assert.deepEqual(await saved(page), [[222, 202], [], []]);
  assert.equal(await page.getByRole("listbox").count(), 0, "the list closes after a pick");
  await page.close();
});

test("a name that matches nothing says so", async () => {
  const page = await open();
  await main(page).fill("zzz");
  await main(page).press("Enter");
  await page.getByText('No champion matches "zzz".').waitFor({ timeout: 2000 });
  await page.close();
});

test("the strip window stays clear and does not scroll", async () => {
  const page = await browser.newPage({ viewport: { width: 520, height: 88 } });
  await page.goto(base + "#strip");
  const style = await page.evaluate(() => [document.documentElement, document.body].map((el) => {
    const s = getComputedStyle(el);
    return [s.overflow, s.backgroundColor];
  }));
  assert.deepEqual(style, [["hidden", "rgba(0, 0, 0, 0)"], ["hidden", "rgba(0, 0, 0, 0)"]]);
  await page.close();
});

test("the look up boxes suggest too", async () => {
  const page = await open();
  await page.getByRole("button", { name: "Look up" }).click();
  const box = page.getByRole("combobox", { name: "Their ADC" });
  await box.fill("kai");
  await box.press("Enter");
  assert.equal(await box.inputValue(), "Kai'Sa");
  await page.close();
});

test("another role's champions are saved under that role", async () => {
  const page = await open();
  await page.getByRole("radio", { name: "Support" }).check();
  await main(page).fill("Jhin");
  await main(page).press("Enter");
  await page.getByRole("button", { name: "Remove Jhin from Main" }).waitFor({ timeout: 2000 });
  const groups = await page.evaluate(() => window.__saved.role_groups);
  assert.deepEqual(groups, { adc: [[], [], []], support: [[202], [], []] });
  await page.getByRole("heading", { name: "Your ADC" }).waitFor({ timeout: 2000 });
  await page.close();
});

test("two switches ticked before the first save comes back are both kept", async () => {
  const page = await open();
  // In one task, so no snapshot can arrive between the two.
  await page.evaluate(() => {
    for (const name of ["Item order and power spikes", "Who is fed"])
      [...document.querySelectorAll("label")].find((l) => l.textContent.trim() === name).click();
  });
  const live = await page.evaluate(() => window.__saved.live);
  assert.deepEqual([live.items, live.fed], [true, true]);
  await page.close();
});

test("the player can say where League is, on Windows", async () => {
  const page = await open({ userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64)" });
  const panel = page.getByRole("region", { name: "League location" });
  const find = panel.getByRole("button", { name: "Find LeagueClient.exe" });
  const folder = "D:\\Games\\League of Legends";
  await page.evaluate((f) => (window.__picks = [{ failure: "That is not League." }, f, null]), folder);
  await find.click();
  await panel.getByRole("alert").waitFor();
  assert.equal(await page.evaluate(() => window.__saved), undefined);
  await find.click();
  await panel.getByText(folder).waitFor();
  assert.equal(await panel.getByRole("alert").count(), 0);
  // Closing the box changes nothing.
  await find.click();
  assert.equal(await page.evaluate(() => window.__saved.league_folder), folder);
  await panel.getByRole("button", { name: "Find automatically" }).click();
  await panel.getByText("Peel looks for it automatically.").waitFor();
  assert.equal(await page.evaluate(() => window.__saved.league_folder), "");
  await page.close();
});
