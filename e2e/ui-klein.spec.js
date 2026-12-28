// #499: the user interface on tablet and smartphone (narrow windows, operation with the finger). The whole way with the
// finger in the web version (AK8) is in ui-web.spec.js. Emulated devices; real ones are tested by hand.
const { test, expect } = require("@playwright/test");
const { open, noErrors, field, previewIdle } = require("./helpers");
const { overflow, smallTargets } = require("./small");

const PHONE = { width: 375, height: 667 }, TABLET = { width: 768, height: 1024 }, LANDSCAPE = { width: 1024, height: 768 };
const touch = viewport => ({ viewport, hasTouch: true, isMobile: true });
const LANGUAGES = ["de", "en", "fr", "it"];
const DIALOGS = [["settings", "command('settings')"], ["about", "command('about')"], ["shortcuts", "command('help')"], ["welcome", "showWelcome()"],
  ["json", "ACTIONS.json({})"], ["taxbill", "taxBillOpen()"], ["videos", "showVideos()"], ["ask", "ask('Titel', 'Text', 'Wert', 'Löschen und ersetzen', 'Ohne Speichern')"],
  ["connectai", "showConnectAi()"], ["updateAsk", "$('#updateAsk').showModal()"], ["mcpbUpdate", "$('#mcpbUpdate').showModal()"]];
const settle = page => page.waitForTimeout(120); // drawing of preview and charts

/** Opens the page in a language and runs `check(name)` in every section, dialog, help and results view. */
async function everyView(browser, viewport, language, check, { amounts = false } = {}) {
  const context = await browser.newContext({ ...touch(viewport), locale: `${language}-CH` }), page = await context.newPage(), errors = [];
  page.on("pageerror", e => errors.push(e.message));
  const go = async hash => {
    await page.goto("about:blank"); await page.goto(`/#${hash}/nobench`);
    await page.waitForSelector("html[data-ready='1']");
    await expect(page.locator("html")).toHaveAttribute("data-language", language);
  };
  const see = async name => { await settle(page); await check(page, name); };
  await go("partner");
  const large = () => amounts && page.evaluate(() => { // the largest amount in every field of an amount
    for (const el of document.querySelectorAll("#main input[data-type^=chf]")) setP(el.dataset.path, 99999999);
    renderSection();
  });
  for (const id of await page.evaluate(() => SECTIONS.map(s => s.id))) {
    await page.evaluate(id => goto(id), id); await large(); await see(id);
  }
  for (const [section, path, values] of [["withdrawal", "withdrawal.strategy", ["three_buckets", "fixed_rate", "vpw", "endowment", "guardrails"]], ["returns", "returns.source", ["historical", "rolling", "bootstrap", "parametric"]]])
    for (const v of values) { await page.evaluate(([s, p, v]) => { setP(p, v); goto(s); }, [section, path, v]); await see(`${section} ${v}`); }
  await page.evaluate(() => openPreview()); await see("preview");
  for (const [name, call] of DIALOGS) {
    await page.evaluate(`(async () => { ${call}; })()`);
    await expect(page.locator("dialog[open]")).toHaveCount(1);
    await see(`dialog ${name}`);
    await page.evaluate(() => document.querySelectorAll("dialog[open]").forEach(d => d.close()));
    await expect(page.locator("dialog[open]")).toHaveCount(0);
  }
  await page.evaluate(() => Help.show("s-taxes")); await expect(page.locator("#helpBody h1").first()).toBeVisible(); await see("help");
  for (const hash of ["results/overview", "results/bootstrap/overview/sweep2"]) {
    await go(hash);
    await page.waitForFunction(() => document.documentElement.dataset.rendered, null, { timeout: 60_000 });
    if (amounts) await page.evaluate(async () => { // the same run with the largest amounts
      Object.assign(state.wealth, { stocks: 99999999, bonds: 99999999, cash: 99999999 }); await runSimulation("overview", { noConfirm: true });
    });
    const tabs = page.locator('#resultsTabs [data-action="rtab"]');
    for (let i = 0; i < await tabs.count(); i++) { await tabs.nth(i).tap(); await see(`${hash} tab ${i + 1}`); }
  }
  await go("runsflow/mem");
  await expect(page.locator("html")).toHaveAttribute("data-rendered", "compare", { timeout: 60_000 });
  await page.evaluate(() => showResults(true));
  const tabs = page.locator('[data-action="cmp-tab"]:visible');
  for (let i = 0; i < await tabs.count(); i++) { await tabs.nth(i).tap(); await see(`comparison tab ${i + 1}`); }
  await page.evaluate(() => openRuns()); await see("list of results");
  expect(errors).toEqual([]);
  await context.close();
}

test.describe("Tablet and smartphone: every view (#499)", () => {
  for (const viewport of [PHONE, TABLET, LANDSCAPE]) for (const language of LANGUAGES)
    test(`AK1 ${viewport.width} px ${language}: nothing wider than the window, only tables and charts scroll in themselves`, async ({ browser }) => {
      test.setTimeout(180_000);
      const found = {};
      await everyView(browser, viewport, language, async (page, name) => { const o = await overflow(page); if (o.length) found[name] = o; }, { amounts: true });
      expect(found).toEqual({});
    });
  for (const viewport of [PHONE, TABLET, LANDSCAPE])
    test(`AK5 ${viewport.width} px: tap areas are at least 44 px high`, async ({ browser }) => {
      test.setTimeout(180_000);
      const found = {};
      await everyView(browser, viewport, "de", async (page, name) => {
        if (name === "preview") await page.evaluate(() => { if (!phoneWindow()) ACTIONS["aside-toggle"](); }); // it covers the inputs
        const o = await smallTargets(page); if (o.length) found[name] = o;
      });
      expect(found).toEqual({});
    });
});

test.describe("Smartphone: one column with a bar at the bottom (#499)", () => {
  test.use(touch(PHONE));
  const bar = (page, view) => page.locator(`#viewBar [data-view="${view}"]`);
  test("AK2: inputs, preview and results over the bar, start always reachable, other buttons in the menu", async ({ page }) => {
    const errors = await open(page), run = page.locator('header [data-action="run"]');
    const only = async shown => { for (const sel of ["#main", "aside:not(#help)", "#results"]) await expect(page.locator(sel).first())[sel === shown ? "toBeVisible" : "toBeHidden"](); await expect(run).toBeInViewport({ ratio: 1 }); };
    await only("#main");
    await expect(bar(page, "inputs")).toHaveAttribute("aria-current", "page");
    expect((await page.locator("#main .card").first().boundingBox()).width).toBeGreaterThan(340);
    await bar(page, "preview").tap(); await only("aside:not(#help)");
    await expect(page.locator("#chart path").first()).toBeVisible();
    await expect(page.locator("#tl .ms").first()).toBeVisible();
    await bar(page, "results").tap(); await only("#results");
    await bar(page, "inputs").tap(); await only("#main");
    // sections above the inputs: a tap shows the section, «Eingaben» once more leads back to the list
    await page.locator('#nav a[data-sec="taxes"]').tap();
    await expect(page.locator("#main h2").first()).toBeInViewport();
    await bar(page, "inputs").tap();
    await expect(page.locator('#nav a[data-sec="general"]')).toBeInViewport();
    // menu
    const save = page.locator('header [data-action="save"]');
    await expect(save).toBeHidden();
    await page.locator("#menuBtn").tap();
    for (const a of ["new", "open", "save", "saveas", "json", "settings", "runs-open"]) await expect(page.locator(`#headMenu [data-action="${a}"]`)).toBeVisible();
    await page.locator('#headMenu [data-action="settings"]').tap();
    await expect(page.locator("#settings")).toBeVisible();
    await page.locator('#settings [value="cancel"]').tap();
    await expect(save).toBeHidden();
    // help leaves header and bar free
    await page.evaluate(() => Help.show("start"));
    await expect(page.locator("#help")).toBeVisible();
    await run.tap();
    await expect(page.locator("#results")).toBeVisible();
    await noErrors(page, errors);
  });
});

test.describe("Tablet: navigation folds, preview over the content (#499)", () => {
  for (const viewport of [{ width: 700, height: 1000 }, TABLET, { width: 1099, height: 800 }]) test.describe(`${viewport.width} px`, () => {
    test.use(touch(viewport));
    test("AK3: fold the navigation (kept after a restart), open and close the preview without moving the inputs", async ({ page }) => {
      const errors = await open(page, "wealth"), box = async sel => page.locator(sel).first().boundingBox();
      const before = await box("#main"), toggle = page.locator("#navToggle");
      await toggle.tap();
      await expect(page.locator(".layout")).toHaveClass(/navfolded/);
      const wide = await box("#main");
      expect(wide.width).toBeGreaterThan(before.width + 150);
      await page.locator('#nav a[data-sec="flows"]').tap();
      await expect(page.locator("#main h2").first()).toContainText("Einnahmen & Ausgaben");
      await page.reload(); await page.waitForSelector("html[data-ready='1']");
      await expect(page.locator(".layout")).toHaveClass(/navfolded/);
      // preview
      await page.locator("#asideToggle").tap();
      await expect(page.locator("#chart")).toBeVisible();
      const aside = await box("aside"), main = await box("#main");
      expect(main.width).toBeCloseTo(wide.width, 0);
      expect(aside.x).toBeLessThan(main.x + main.width - 100);
      await page.locator("#asideToggle").tap();
      await expect(page.locator("#chart")).toBeHidden();
      expect((await box("#main")).width).toBeCloseTo(wide.width, 0);
      await toggle.tap();
      expect((await box("#main")).width).toBeCloseTo(before.width, 0);
      await noErrors(page, errors);
    });
  });
});

test.describe("Wide windows as in version 1.0.0 (#499)", () => {
  for (const [width, fold, columns] of [[1100, "auto", [230, 826, 44]], [1600, "", [230, 970, 400]]])
    test(`AK4 ${width} px: columns, preview, cards and fields`, async ({ page }) => {
      await page.setViewportSize({ width, height: 1000 });
      const errors = await open(page, "flows");
      const got = await page.evaluate(() => ({ columns: getComputedStyle(document.querySelector(".layout")).gridTemplateColumns.split(" ").map(parseFloat), fold: document.querySelector(".layout").dataset.fold,
        card: getComputedStyle(document.querySelector("#main .card")).minWidth, font: getComputedStyle(document.querySelector("#main input")).fontSize, button: document.querySelector("#main .btn.small").getBoundingClientRect().height }));
      expect(got).toMatchObject({ columns, fold, card: "900px", font: "14px" });
      expect(got.button).toBeLessThan(30);
      for (const sel of ["#menuBtn", "#viewBar", "#navToggle"]) await expect(page.locator(sel)).toBeHidden();
      await expect(page.locator('header [data-action="save"]')).toBeVisible();
      // the preview opens and folds in its own column, the choice is kept
      const toggle = page.locator("#asideToggle"), state = () => page.locator(".layout").getAttribute("data-fold");
      await toggle.click();
      expect(await state()).toBe(fold ? "" : "user");
      expect(await page.locator("aside:not(#help)").evaluate(a => getComputedStyle(a).position)).toBe("static");
      await toggle.click();
      expect(await state()).toBe(fold ? "user" : "");
      await noErrors(page, errors);
    });
});

test.describe("Hints and charts with the finger (#499)", () => {
  const tip = page => page.locator("#touchTip");
  /** Finger on the middle of an element: down, wait, up (a long press if `hold`); `dx` drags sideways. */
  async function finger(page, target, { hold = 0, dx = 0 } = {}) {
    await target.scrollIntoViewIfNeeded();
    const b = await target.boundingBox(), x = b.x + b.width / 2, y = b.y + b.height / 2, cdp = await page.context().newCDPSession(page);
    const send = (type, px) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x: px, y }] });
    await send("touchStart", x);
    for (let i = 1; dx && i <= 8; i++) await send("touchMove", x + dx * i / 8);
    if (hold) await page.waitForTimeout(hold);
    await send("touchEnd");
  }
  for (const viewport of [PHONE, TABLET]) test.describe(`${viewport.width} px`, () => {
    test.use(touch(viewport));
    test("AK6: hint texts: a tap on text, a long press on a button that then does nothing", async ({ page }) => {
      const errors = await open(page, "milestones");
      const text = page.locator("#main span[title]:not(:has(*))").first();
      await text.tap();
      await expect(tip(page)).toHaveText(await text.getAttribute("title"));
      await page.locator("#main h2").first().tap();
      await expect(tip(page)).toBeHidden();
      const rows = page.locator('#main [data-action="ms-del"]'), del = rows.first(), n = await rows.count();
      await finger(page, del, { hold: 700 });
      await expect(tip(page)).toHaveText(await del.getAttribute("title"));
      await expect(rows).toHaveCount(n);
      await expect(page.locator("dialog[open]")).toHaveCount(0);
      // a disabled button says why
      const off = page.locator("#main button:disabled[title]").first();
      await off.scrollIntoViewIfNeeded();
      const b = await off.boundingBox();
      await page.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2);
      await expect(tip(page)).toHaveText(await off.getAttribute("title"));
      await noErrors(page, errors);
    });
    test("AK6: hint of a table cell (td.ptip) and of a column in the results", async ({ page }) => {
      const errors = await open(page, "runsflow/mem");
      await expect(page.locator("html")).toHaveAttribute("data-rendered", "compare", { timeout: 60_000 });
      await page.evaluate(() => { showResults(true); openRuns(); });
      const cell = page.locator("td.ptip").first();
      await cell.tap();
      await expect(tip(page)).toHaveText(await cell.getAttribute("data-tip"));
      await expect(tip(page)).toBeInViewport({ ratio: 1 });
      await page.locator('[data-action="run-view"]').first().tap();
      await page.locator('[data-action="rtab"][data-tab="table"]').tap();
      const head = page.locator("#resultsBody th[title]").first();
      await head.tap();
      await expect(tip(page)).toHaveText(await head.getAttribute("title"));
      await noErrors(page, errors);
    });
    test("AK6: counter of the navigation: first tap the messages, second tap the field", async ({ page }) => {
      const errors = await open(page);
      await page.evaluate(() => { state.wealth.bonds = -500; markDirty(); renderSection(); });
      await previewIdle(page);
      const badge = page.locator('#nav .badge[data-sec="wealth"]');
      await badge.tap();
      await expect(page.locator("#navTip li")).toHaveCount(1);
      await expect(page.locator("#navTip")).toBeInViewport({ ratio: 1 });
      await expect(page.locator("#main h2").first()).not.toContainText("Vermögen");
      await badge.tap();
      await expect(field(page, "wealth.bonds")).toBeFocused();
      await expect(field(page, "wealth.bonds")).toBeInViewport({ ratio: 1 });
      await noErrors(page, errors);
    });
    test("AK6: charts: value by tap, zoom and reset by tap, range by dragging", async ({ page }) => {
      const errors = await open(page, "flows");
      const mini = page.locator("svg.mini.zoomable").first(), series = page.locator(".series").first();
      await mini.tap();
      await expect(series.locator(".tip")).toBeVisible();
      const path = () => mini.locator("path").first().getAttribute("d"), all = await path();
      await series.locator('[data-action="mini-zoom"][data-years="10"]').tap();
      await expect.poll(path).not.toBe(all);
      const zoomed = await page.evaluate(() => miniZoom["flows.income"] ?? Object.values(miniZoom)[0]);
      // The finger rests before it lifts: after a flick Chrome on Linux swallows a tap that follows within 50 ms.
      await finger(page, mini, { dx: -80, hold: 300 });
      const moved = await page.evaluate(() => miniZoom["flows.income"] ?? Object.values(miniZoom)[0]);
      expect(moved.from).toBeGreaterThan(zoomed.from);
      await series.locator('[data-action="mini-zoom"][data-years="0"]').tap();
      await expect.poll(path).toBe(all);
      // preview
      await page.evaluate(() => openPreview());
      await page.locator("#chart").tap();
      await expect(page.locator("#tip")).toBeVisible();
      // results
      await page.goto("about:blank"); await page.goto("/#results/charts/nobench");
      await expect(page.locator("html")).toHaveAttribute("data-rendered", /.+/, { timeout: 60_000 });
      const chart = page.locator("#resultsBody svg.bigchart").first();
      await chart.tap();
      await expect(page.locator("#resultsBody .chartwrap .tip").first()).toBeVisible();
      expect(await page.evaluate(() => resultZoom)).toBeNull();
      await page.locator('[data-action="res-zoom"][data-years="5"]').first().tap();
      expect(await page.evaluate(() => resultZoom.years)).toBe(5);
      await page.locator('[data-action="res-zoom"][data-years="0"]').first().tap();
      expect(await page.evaluate(() => resultZoom)).toBeNull();
      await finger(page, page.locator("#resultsBody svg.bigchart").first(), { dx: 100 });
      expect(await page.evaluate(() => resultZoom && resultZoom.to - resultZoom.from)).toBeGreaterThanOrEqual(12);
      await noErrors(page, errors);
    });
  });
});

test.describe("Keyboard of the device (#499)", () => {
  test("AK7: the keypad without a minus only for fields in which the engine accepts no negative value", async ({ page }) => {
    test.setTimeout(120_000);
    const found = { wrong: [], keypad: 0, full: 0 };
    for (const hash of ["", "buckets", "guardrails", "endowment", "fixedrate", "bootstrap", "parametric"]) {
      await page.goto("about:blank");
      await open(page, ["partner", hash].filter(Boolean).join("/"));
      const r = await page.evaluate(async () => {
        const out = { wrong: [], keypad: 0, full: 0 };
        for (const s of SECTIONS) {
          goto(s.id);
          for (const el of document.querySelectorAll("#main input.num[data-path], #main input[data-type=month]")) {
            if (el.inputMode !== "decimal") { out.full++; if (el.inputMode && el.inputMode !== "text") out.wrong.push(el.dataset.path); continue; }
            out.keypad++;
            const plan = structuredClone(state), keys = el.dataset.path.split("."), last = keys.pop();
            keys.reduce((o, k) => o[k], plan)[last] = el.dataset.type.startsWith("pct") ? -0.015 : -1;
            const issues = await Engine.call("validate", { plan, path: null }).catch(() => [{ severity: "error" }]);
            if (el.dataset.type === "month" || !issues.some(i => i.severity === "error")) out.wrong.push(el.dataset.path);
          }
        }
        return out;
      });
      found.wrong.push(...r.wrong); found.keypad += r.keypad; found.full += r.full;
    }
    expect(found.wrong).toEqual([]);
    expect(found.keypad).toBeGreaterThan(20);
    expect(found.full).toBeGreaterThan(20);
  });
  test("AK7: -1.5 % can be typed and is taken over", async ({ page }) => {
    const errors = await open(page, "returns");
    const input = field(page, "returns.fixed.inflation");
    expect(await input.getAttribute("inputmode")).toBeNull();
    await input.fill(""); await input.pressSequentially("-1.5"); await input.press("Tab");
    expect(await page.evaluate(() => state.returns.fixed.inflation)).toBeCloseTo(-0.015, 9);
    await noErrors(page, errors);
  });
  // The browser either makes the window lower (Android) or only the visible part of it (iOS: visualViewport)
  for (const viewport of [PHONE, TABLET, LANDSCAPE]) for (const kind of ["window", "visible part"]) test.describe(`${viewport.width} px`, () => {
    test.use(touch(viewport));
    test(`AK7: focus, typed value and visibility stay when the keyboard makes the ${kind} lower`, async ({ page }) => {
      await page.addInitScript(() => { Object.defineProperty(VisualViewport.prototype, "height", { get: () => window.__visible ?? window.innerHeight }); });
      const errors = await open(page, "wealth"), keyboard = 320;
      const height = async h => kind === "window" ? page.setViewportSize({ width: viewport.width, height: h })
        : page.evaluate(h => { window.__visible = h; visualViewport.dispatchEvent(new Event("resize")); }, h);
      for (const path of ["wealth.stocks", "wealth.cash"]) {
        const input = field(page, path);
        await input.tap();
        await page.keyboard.press("ControlOrMeta+a");
        await page.keyboard.type("1234");
        const check = async h => {
          await expect(input).toBeFocused(); await expect(input).toHaveValue(/1234/);
          await expect.poll(() => input.evaluate(e => { const r = e.getBoundingClientRect(), x = r.left + r.width / 2; return [r.top, r.bottom].every(y => y > 0 && y <= (window.__visible ?? innerHeight)) && document.elementFromPoint(x, r.top + r.height / 2) === e; }), `visible at ${h}`).toBe(true);
        };
        await height(viewport.height - keyboard); await check("open");
        await page.keyboard.type("5");
        await height(viewport.height); await check("closed");
        await expect(input).toHaveValue("12345");
        await page.keyboard.press("Tab");
        expect(await page.evaluate(p => getP(p), path)).toBe(12345);
      }
      await noErrors(page, errors);
    });
  });
});

test.describe("Help on small devices (#499)", () => {
  const TITLES = { de: "Smartphone, Tablet und schmale Fenster", en: "Smartphone, tablet and narrow windows",
    fr: "Smartphone, tablette et fenêtres étroites", it: "Smartphone, tablet e finestre strette" };
  for (const language of LANGUAGES)
    test(`AK9 ${language}: the help describes the operation with the button names of the user interface`, async ({ browser }) => {
      const context = await browser.newContext({ ...touch(PHONE), locale: `${language}-CH` }), page = await context.newPage();
      await page.goto("/#general/nobench"); await page.waitForSelector("html[data-ready='1']");
      const names = await page.evaluate(() => { Help.show("small");
        return [tr("small.inputs"), tr("small.preview"), tr("page.runs"), tr("page.new"), tr("quit.save"), tr("zoom.all"), tr("page.run").replace(" ▸", "")]; });
      const help = page.locator("#help");
      await expect(help).toContainText(TITLES[language]);
      for (const name of names) await expect(help, name).toContainText(name);
      await context.close();
    });
});
