// #481: Header and window title name the example plan «Beispielplanung» while it is loaded without a file; «Neu» keeps
// «Neue Planung» (#29), an opened or saved file shows its name. The desktop app is replaced by a stand-in that answers
// `startup_plan`, `open_plan` and `save_plan` and records `set_window_title`.
const { test, expect } = require("@playwright/test");
const { field, noErrors, previewIdle } = require("./helpers");
const { textProblems } = require("./textfit");

/** Desktop app stand-in; `startup` is the answer of `startup_plan` (the plan is filled in with the example plan). */
async function openApp(page, startup = {}) {
  await page.addInitScript(startup => {
    window.__calls = []; window.__listeners = {};
    const example = async () => (await fetch("/api/example_plan", { method: "POST", body: "{}" })).json();
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          window.__calls.push([cmd, JSON.parse(JSON.stringify(args))]);
          if (cmd === "settings_get") return { disclaimerAccepted: 2, updateCheck: false, welcomeSeen: true };
          if (cmd === "first_start_language") return null;
          if (cmd === "startup_plan") return { path: null, notice: null, first: false, ...startup, plan: await example() };
          if (cmd === "open_plan") return { path: "/x/Familie.vplan", plan: await example() };
          if (cmd === "save_plan") return args.path ?? "/x/Meine.vplan";
          if (["settings_set", "set_dirty", "quit_app", "set_window_title", "set_menu_language"].includes(cmd)) return null;
          const r = await fetch(`/api/${cmd}`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(args) });
          const j = await r.json(); if (!r.ok) throw new Error(j.error); return j;
        }
      },
      event: { listen: (name, cb) => { (window.__listeners[name] ??= []).push(cb); return Promise.resolve(() => {}); } }
    };
    window.__menu = id => { for (const cb of window.__listeners.menu || []) cb({ payload: id }); };
  }, startup);
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  await page.goto("/#nobench");
  await page.waitForSelector("html[data-ready='1']");
  return errors;
}
/** Header, page title and the last window title sent to the app. */
async function expectName(page, name) {
  await expect(page.locator("#fileName")).toHaveText(name);
  await expect(page).toHaveTitle(`VivaPlan - ${name}`);
  const sent = await page.evaluate(() => window.__calls.filter(c => c[0] === "set_window_title").map(c => c[1]).pop());
  expect(sent.name).toBe(name);
}
const menu = (page, id) => page.evaluate(id => window.__menu(id), id);

test.describe("Name of the example plan in header and window title (#481)", () => {
  test("AK1: example plan at the start without a remembered file and after a missing file; translated after a change of language", async ({ page }) => {
    let errors = await openApp(page);
    await expectName(page, "Beispielplanung");
    await menu(page, "language-en");
    await expectName(page, "Example plan");
    await menu(page, "language-fr");
    await expectName(page, "Planification d’exemple");
    await menu(page, "language-it");
    await expectName(page, "Pianificazione d’esempio");
    await noErrors(page, errors);

    errors = await openApp(page, { notice: { key: "startup.notFound", file: "Alt.vplan" } });
    await menu(page, "language-de");
    await expectName(page, "Beispielplanung");
    await noErrors(page, errors);
  });

  test("AK1: very first start (welcome dialog) shows the example plan", async ({ page }) => {
    await openApp(page, { first: true });
    await expect(page.locator("#fileName")).toHaveText("Beispielplanung");
    await expect(page).toHaveTitle("VivaPlan - Beispielplanung");
  });

  test("AK1: in the browser without the app the example plan is named as well", async ({ page }) => {
    await page.goto("/#nobench");
    await page.waitForSelector("html[data-ready='1']");
    await expect(page.locator("#fileName")).toHaveText("Beispielplanung");
    await expect(page).toHaveTitle("VivaPlan - Beispielplanung");
  });

  test("AK2: after New header and window title name the new plan", async ({ page }) => {
    const errors = await openApp(page);
    await page.locator('button[data-action="new"]').click();
    await expectName(page, "Neue Planung");
    await menu(page, "language-en");
    await expectName(page, "New plan");
    await noErrors(page, errors);
  });

  test("AK3: a changed example plan keeps its name and is unsaved; Save asks for a path and then shows the file name", async ({ page }) => {
    const errors = await openApp(page);
    await previewIdle(page);
    await field(page, "project.name").fill("Geändert");
    await field(page, "project.name").press("Tab");
    await expect(page.locator("#dirty")).toContainText("ungespeichert");
    await expectName(page, "Beispielplanung");
    await menu(page, "save");
    await expect(page.locator("#fileName")).toHaveText("Meine.vplan");
    const saves = await page.evaluate(() => window.__calls.filter(c => c[0] === "save_plan").map(c => c[1].path));
    expect(saves).toEqual([null]); // no path yet: the app asks for one
    await expect(page.locator("#dirty")).toHaveText("");
    await expect(page).toHaveTitle("VivaPlan - Meine.vplan");
    await noErrors(page, errors);
  });

  test("AK4: Open shows the file name, New again the name of the new plan", async ({ page }) => {
    const errors = await openApp(page);
    await menu(page, "open");
    await expect(page.locator("#fileName")).toHaveText("Familie.vplan");
    await expect(page).toHaveTitle("VivaPlan - Familie.vplan");
    await menu(page, "new");
    await expectName(page, "Neue Planung");
    await noErrors(page, errors);
  });

  for (const language of ["fr", "it"]) {
    test(`AK4 ${language}: the name of the example plan fits in the header at 1000 × 680`, async ({ browser }) => {
      const context = await browser.newContext({ locale: `${language}-CH`, viewport: { width: 1000, height: 680 } });
      const page = await context.newPage();
      await page.goto("/#nobench");
      await page.waitForSelector("html[data-ready='1']");
      await expect(page.locator("html")).toHaveAttribute("data-language", language);
      await expect(page.locator("#fileName")).toHaveText(language === "fr" ? "Planification d’exemple" : "Pianificazione d’esempio");
      expect(await textProblems(page, "header")).toEqual([]);
      const box = await page.locator("#fileName").boundingBox();
      expect(box.x + box.width).toBeLessThanOrEqual(1000);
      await context.close();
    });
  }
});
