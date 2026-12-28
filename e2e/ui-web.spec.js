// #498: Web version: the user interface on static files, the engine in Web Workers. Runs alone (project «web» in
// playwright.config.js), since it computes with several workers and measures times.
const { test, expect } = require("@playwright/test");
const fs = require("fs");
const { MOD, open, noErrors, nav, setOpt, helpTitle } = require("./helpers");

/** Development server with the native engine (same code as the desktop app), for comparing the numbers. */
const NATIVE = `http://127.0.0.1:${process.env.PORT || 8812}`;
const LANGUAGES = ["de", "en", "fr", "it"];

/** Settings of somebody who already accepted the disclaimer; `cores`: what the browser reports as number of cores. */
async function prepare(page, { cores = null, language = null } = {}) {
  await page.addInitScript(({ cores, language }) => {
    if (!location.protocol.startsWith("http")) return; // the empty page before; it has no storage in Firefox
    if (cores) Object.defineProperty(navigator, "hardwareConcurrency", { value: cores });
    if (!localStorage.getItem("rp.settings"))
      localStorage.setItem("rp.settings", JSON.stringify({ disclaimerAccepted: 2, welcomeShown: true, ...(language && { language }) }));
  }, { cores, language });
}
/** Collects the requests of the page and of its workers. */
function requests(page) {
  const list = [];
  page.context().on("request", r => list.push({ method: r.method(), url: r.url(), body: r.postData() }));
  return list;
}
const setPlan = (page, change) => page.evaluate(change => {
  for (const [path, value] of Object.entries(change)) {
    const keys = path.split("."), last = keys.pop();
    keys.reduce((o, k) => o[k], state)[last] = value;
  }
  renderSection();
}, change);
/** A simulation that takes many seconds on every computer. */
const LONG = { "returns.source": "parametric", "returns.parametric.paths": 50000 };
const planText = page => page.evaluate(() => JSON.stringify(state));
const simulate = page => page.locator('header button[data-action="run"]').click();
const jobOff = (page, timeout = 60_000) => expect(page.locator("html")).toHaveAttribute("data-job", "off", { timeout });
const done = async page => { await jobOff(page); await expect(page.locator("#resultsBody .kpi").first()).toBeVisible(); };

/** Paths of all numbers that differ by more than the tolerance of the golden files, and of all other differences. */
function differences(a, b, at = "") {
  if (typeof a === "number" && typeof b === "number")
    return Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(a), Math.abs(b)) ? [] : [`${at}: ${a} ≠ ${b}`];
  if (!a || !b || typeof a !== "object" || typeof b !== "object") return a === b ? [] : [`${at}: ${a} ≠ ${b}`];
  const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
  return [...keys].flatMap(k => differences(a[k], b[k], `${at}.${k}`));
}

test.describe("Web version (#498)", () => {
  test("AK1, AK2: load, change, simulate, optimize and compare; only GET requests without parameters for own files", async ({ page, baseURL }) => {
    test.setTimeout(240_000);
    const sent = requests(page);
    await prepare(page);
    const errors = await open(page);
    // change
    await nav(page, "Vermögen & Anlage");
    const input = page.locator('#main input[data-path^="wealth."]').first(), before = await planText(page);
    await input.fill("123456"); await input.press("Tab");
    expect(await planText(page)).not.toBe(before);
    // simulate, twice for the comparison
    for (const paths of [1000, 1200]) {
      await setPlan(page, { "returns.source": "bootstrap", "returns.bootstrap.paths": paths });
      await simulate(page); await done(page);
      await page.locator('#results [data-action="back"], .rbar [data-action="back"]').first().click();
    }
    // compare
    await page.locator('header [data-action="runs-open"]').click();
    await page.locator('input[data-action="run-sel"]').nth(0).check();
    await page.locator('input[data-action="run-sel"]').nth(1).check();
    await page.locator('[data-action="runs-compare"]').click();
    await expect(page.locator("#resultsBody table").first()).toBeVisible();
    await expect(page.locator("#resultsBody")).toContainText("Erfolgsquote");
    await page.locator('.rbar [data-action="back"]').first().click();
    // optimize
    await nav(page, "Optimierung");
    await setOpt(page, { strategies: ["fixed_rate"], paths: 200, checkPaths: 200, samples: 4 });
    await page.locator('[data-action="opt-run"]').click();
    await expect(page.locator("#main .optendh").first()).toBeVisible({ timeout: 120_000 });
    expect(await page.evaluate(() => !!lastOpt && !optError)).toBe(true);
    await noErrors(page, errors);
    // AK2
    expect(sent.length).toBeGreaterThan(20);
    expect(sent.filter(r => r.method !== "GET" || r.body !== null)).toEqual([]);
    expect(sent.filter(r => r.url.includes("?"))).toEqual([]);
    expect(sent.filter(r => !r.url.startsWith(`${baseURL}/`) && !/^(data|blob):/.test(r.url))).toEqual([]);
  });

  test("AK2: the page forbids requests to other addresses", async ({ page }) => {
    await prepare(page);
    await open(page);
    const refused = await page.evaluate(async () => {
      let blocked = null;
      document.addEventListener("securitypolicyviolation", e => { blocked = e.effectiveDirective; });
      await fetch("http://127.0.0.1:9/x").catch(() => {});
      await new Promise(r => setTimeout(r, 100));
      return blocked;
    });
    expect(refused).toBe("connect-src");
  });

  for (const cores of [1, 4])
    test(`AK3: same numbers as the native engine with ${cores} worker(s)`, async ({ page, request }) => {
      await prepare(page, { cores });
      await page.addInitScript(() => {
        const Original = Worker; window.started = 0;
        window.Worker = class extends Original { constructor(...a) { super(...a); window.started++; } };
      });
      await open(page);
      const plan = await page.evaluate(async () => {
        const plan = await Engine.call("example_plan");
        plan.returns.source = "bootstrap"; plan.returns.bootstrap.paths = 5000; plan.returns.bootstrap.seed = 42;
        return plan;
      });
      const before = await page.evaluate(() => window.started);
      // `limits: null` on both sides: only the plan counts, not the settings
      const web = await page.evaluate(plan => VivaPlanWeb.call("run_simulation", { plan, path: null }), plan);
      expect(await page.evaluate(() => window.started) - before).toBe(cores);
      const response = await request.post(`${NATIVE}/api/run_simulation`, { data: { plan, path: null } });
      expect(response.ok()).toBe(true);
      const native = await response.json();
      expect(web.batch).toBeTruthy();
      delete web.elapsedMs; delete native.elapsedMs;
      expect(differences(native, web).slice(0, 10)).toEqual([]);
    });

  test("AK4: the page stays usable, the progress moves and cancelling works at once", async ({ page }) => {
    test.setTimeout(180_000);
    await prepare(page);
    const errors = await open(page);
    await setPlan(page, LONG);
    // longest time between two ticks of the page, longest time without a change of the progress
    await page.evaluate(() => {
      window.watchJob = () => {
        const w = window.seen = { block: 0, still: 0, changes: 0 };
        let tick = performance.now(), changed = tick, last = "";
        w.timer = setInterval(() => {
          const now = performance.now(); w.block = Math.max(w.block, now - tick); tick = now;
          const text = `${document.getElementById("jobBar")?.value}`;
          if (text !== last) { last = text; changed = now; w.changes++; }
          w.still = Math.max(w.still, now - changed);
        }, 20);
      };
    });
    await page.evaluate(() => watchJob());
    await simulate(page);
    await expect.poll(() => page.evaluate(() => window.seen.changes), { timeout: 30_000 }).toBeGreaterThan(4);
    // Usable: the help opens while it computes
    await page.keyboard.press("F1");
    await expect(helpTitle(page)).toBeVisible({ timeout: 1000 });
    await page.waitForTimeout(3000);
    expect(await page.evaluate(() => document.documentElement.dataset.job)).toBe("on");
    const seen = await page.evaluate(() => { clearInterval(seen.timer); return { block: seen.block, still: seen.still }; });
    expect(seen.block).toBeLessThan(500);
    expect(seen.still).toBeLessThan(2000);
    // Cancel
    const ms = await page.evaluate(async () => {
      const t0 = performance.now(); document.getElementById("jobCancel").click();
      while (document.documentElement.dataset.job !== "off") await new Promise(r => setTimeout(r, 5));
      return performance.now() - t0;
    });
    expect(ms).toBeLessThan(1000);
    await expect(page.locator("#toast")).toContainText("abgebrochen");
    // and compute again immediately; the progress moves until the end
    await setPlan(page, { "returns.source": "bootstrap", "returns.bootstrap.paths": 20000 });
    await page.evaluate(() => watchJob());
    await simulate(page);
    await page.waitForSelector("html[data-job='off']", { timeout: 120_000 });
    expect(await page.evaluate(() => { clearInterval(seen.timer); return seen.still; })).toBeLessThan(2000);
    await done(page);
    await noErrors(page, errors);
  });

  test("AK4: progress and cancelling with one strategy, which one worker computes alone", async ({ page }) => {
    test.setTimeout(120_000);
    await prepare(page);
    const errors = await open(page, "optimize/bootstrap/optset");
    await setOpt(page, { strategies: ["guardrails"], paths: 5000, checkPaths: 5000, samples: 30 });
    await page.locator('[data-action="opt-run"]').click();
    const bar = () => page.evaluate(() => document.getElementById("jobBar")?.value ?? -1);
    await expect.poll(bar, { timeout: 30_000 }).toBeGreaterThan(0);
    const values = [];
    for (let i = 0; i < 4; i++) { values.push(await bar()); await page.waitForTimeout(2000); }
    expect(new Set(values).size).toBe(4);
    expect(values).toEqual([...values].sort((a, b) => a - b));
    await page.locator("#jobCancel").click();
    await jobOff(page, 1000);
    await expect(page.locator("#toast")).toContainText("abgebrochen");
    await noErrors(page, errors);
  });

  test("AK5: a failing worker gives a message with a way out, no result and leaves the plan as it is", async ({ page }) => {
    await prepare(page, { cores: 4 });
    await open(page);
    await setPlan(page, { "returns.source": "bootstrap", "returns.bootstrap.paths": 5000 });
    const plan = await planText(page), runs = () => page.evaluate(async () => (await Runs.list()).length);
    const before = await runs();
    // The third part of the computation fails like a worker without memory; the others have already delivered results.
    let started = 0;
    await page.route("**/worker.js", async route => {
      const text = fs.readFileSync(require.resolve("../crates/web/www/worker.js"), "utf8");
      const broken = started++ === 2;
      await route.fulfill({ contentType: "text/javascript", body: broken ? text.replace("function compute(", "function compute() { throw new RangeError('out of memory'); }\nfunction unused(") : text });
    });
    const t0 = Date.now();
    await simulate(page);
    await expect(page.locator("body")).toContainText("Rechnen Sie mit weniger Pfaden oder Variationen", { timeout: 5000 });
    expect(Date.now() - t0).toBeLessThan(5000);
    await jobOff(page, 1000);
    expect(started).toBe(4);
    await expect(page.locator("#resultsBody .kpi")).toHaveCount(0);
    expect(await planText(page)).toBe(plan);
    expect(await runs()).toBe(before);
    // The next computation works again
    await page.unroute("**/worker.js");
    await page.evaluate(() => document.querySelectorAll("dialog[open]").forEach(d => d.close()));
    const out = await page.evaluate(() => Engine.call("run_simulation", { plan: state, path: null }));
    expect(out.batch).toBeTruthy();
  });

  for (const [name, handle, language] of [
    ["is missing", route => route.fulfill({ status: 404 }), "de"],
    ["cannot be reached", route => route.abort(), "de"],
    ["is broken", route => route.fulfill({ contentType: "application/wasm", body: "no module" }), "de"],
  ])
    test(`AK5: the engine ${name}: message with a way out`, async ({ page }) => {
      await prepare(page, { language });
      await page.route("**/vivaplan.wasm", handle);
      await page.goto("/");
      await expect(page.locator("body")).toContainText("VivaPlan konnte nicht starten", { timeout: 5000 });
      await expect(page.locator('body a[href="./"]')).toHaveText("Laden Sie die Seite neu.");
      await page.unroute("**/vivaplan.wasm");
      await page.locator('body a[href="./"]').click();
      await page.waitForSelector("html[data-ready='1']");
    });

  test("AK5: the engine loads and loads: after a while a notice, which disappears when it is there", async ({ page }) => {
    await prepare(page);
    let go; const wait = new Promise(r => { go = r; });
    await page.route("**/vivaplan.wasm", async route => { await wait; await route.continue(); });
    await page.goto("/");
    await expect(page.locator("#engineLoading")).toContainText("Der Rechenkern lädt noch", { timeout: 5000 });
    await expect(page.locator("#engineLoading a")).toHaveAttribute("href", "./");
    go();
    await page.waitForSelector("html[data-ready='1']");
    await expect(page.locator("#engineLoading")).toHaveCount(0);
  });

  test("AK7: no function that the web version does not have, no shortcut that the browser takes", async ({ page }) => {
    await prepare(page);
    const errors = await open(page);
    const text = () => page.evaluate(() => document.body.innerText + [...document.querySelectorAll("[title]")].map(e => e.title).join("\n"));
    const missing = /Mit KI verbinden|Nach Updates|Zuletzt geöffnet|Beenden|config\.json|Shiller-Daten aktualisieren|SNB-Daten aktualisieren|⌘N|⌘I|⌘[0-9]|Ctrl\+(N|I|[0-9])/;
    for (const section of ["Haushalt & Projekt", "Vermögen & Anlage", "Simulation"]) { await nav(page, section); expect(await text()).not.toMatch(missing); }
    await expect(page.locator("#importBtn")).toHaveCount(0);
    await page.locator('header [data-action="settings"]').click();
    await expect(page.locator("#settings")).toBeVisible();
    expect(await text()).not.toMatch(missing);
    await expect(page.locator("#set-askSave, #set-updateCheck, #set-mcpbAutoOffer")).toHaveCount(0);
    await page.locator('#settings button[value="cancel"]').click();
    await page.keyboard.press(`${MOD}+/`);
    await expect(page.locator("dialog[open]")).toContainText("Speichern");
    expect(await text()).not.toMatch(missing);
    await page.keyboard.press("Escape");
    // The browser keeps its keys: the page does not take them
    const taken = await page.evaluate(() => ["n", "i", "1", "9", "0"].filter(key => {
      const e = new KeyboardEvent("keydown", { key, metaKey: /Mac/.test(navigator.platform), ctrlKey: !/Mac/.test(navigator.platform), cancelable: true, bubbles: true });
      document.dispatchEvent(e); return e.defaultPrevented;
    }));
    expect(taken).toEqual([]);
    await noErrors(page, errors);
  });

  test("AK7: the first start shows the disclaimer and the welcome, no questions about updates or AI", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator("dialog[open]")).toBeVisible({ timeout: 30_000 });
    const seen = [];
    for (let i = 0; i < 5 && await page.locator("dialog[open]").count(); i++) {
      seen.push(await page.locator("dialog[open]").last().innerText());
      const box = page.locator('dialog[open] input[type="checkbox"]');
      if (await box.count()) await box.first().check();
      if (await page.locator("#welcome[open]").count()) break;
      await page.locator("dialog[open] .primary").last().click();
      await page.waitForTimeout(500);
    }
    expect(seen.length).toBe(2);
    expect(seen[1]).toContain("Beispiel erkunden");
    expect(seen.join("\n")).not.toMatch(/Update|neuen Versionen|\bKI\b|auf diesem Rechner|auf Ihrem Rechner/);
  });

  // Words that are only true in the desktop app. `web.*` keys replace a text in the web version.
  const APP_ONLY = {
    de: /auf (diesem|Ihrem) (Rechner|Computer)|Desktop-App|Datenordner|Zuletzt geöffnet|Kommandozeile|vivaplan mcp|Menü [«*]|Datei →|Hilfe →|⌘N|⌘1/,
    en: /on (this|your) computer|desktop app|data folder|Open Recent|command line|vivaplan mcp|menu [“*]|File →|Help →|⌘N|⌘1/i,
    fr: /sur (cet|votre) ordinateur|application de bureau|dossier de données|Ouverts récemment|ligne de commande|vivaplan mcp|menu [«*]|Fichier →|Aide →|⌘N|⌘1/i,
    it: /(su questo|sul Suo) computer|app desktop|cartella dei dati|Aperti di recente|riga di comando|vivaplan mcp|menu [«*]|File →|Aiuto →|⌘N|⌘1/i,
  };
  for (const language of LANGUAGES)
    test(`AK8: help, texts and information dialog are true for the web version (${language})`, async ({ page }) => {
      await prepare(page, { language });
      await page.goto("/#helpcheck/nobench");
      await expect(page.locator("html")).toHaveAttribute("data-rendered", "help", { timeout: 30_000 });
      expect(await page.evaluate(() => [document.documentElement.dataset.helpProblems, document.documentElement.dataset.helpFirst])).toEqual(["0", undefined]);
      // every topic as it is shown
      const help = await page.evaluate(async () => {
        const out = {};
        Help.show("toc"); await new Promise(r => setTimeout(r, 300));
        for (const id of [...document.querySelectorAll("#helpBody [data-topic]")].map(a => a.dataset.topic)) {
          Help.show(id); await new Promise(r => setTimeout(r, 0)); out[id] = document.getElementById("helpBody").innerText;
        }
        return out;
      });
      expect(Object.keys(help).length).toBeGreaterThan(80);
      const wrong = Object.entries(help).filter(([, t]) => APP_ONLY[language].test(t)).map(([id, t]) => `${id}: ${t.match(APP_ONLY[language])[0]}`);
      expect(wrong).toEqual([]);
      expect(Object.values(help).join("\n")).not.toContain("<!--");
      expect(help.privacy.length).toBeGreaterThan(500);
      // Texts of the user interface, except those of functions that the web version does not have (AK7)
      const table = await page.evaluate(async language => (await fetch(`i18n/${language}.json`)).json(), language);
      const other = /^(web|menu|mcpb|ai|startup|import)\.|^update|^(actions\.importAppOnly|page\.importTitle|file\.recentMissing|engine\.(command_desktop_only|experiment_confirm))$/;
      const texts = Object.entries(table).filter(([key]) => !other.test(key)).map(([key, t]) => [key, JSON.stringify(table[`web.${key}`] ?? t)]);
      expect(texts.filter(([, t]) => APP_ONLY[language].test(t))).toEqual([]);
      // Navigation and information dialog
      expect(await page.locator("#nav").innerText()).not.toMatch(APP_ONLY[language]);
      await page.evaluate(() => Help.close?.());
      await page.locator('#nav [data-command="about"]').click();
      const about = page.locator("dialog[open]");
      await expect(about).toContainText(/\d+\.\d+\.\d+/);
      expect(await about.innerText()).not.toMatch(APP_ONLY[language]);
    });
});

test.describe("Web version on a small device (#498)", () => {
  test.use({ hasTouch: true, isMobile: true, viewport: { width: 1024, height: 768 } });
  test("AK6: a new plan starts with fewer paths, the paths of a saved plan stay", async ({ page }) => {
    await prepare(page);
    await open(page);
    const paths = () => page.evaluate(() => [state.returns.bootstrap.paths, state.returns.parametric.paths]);
    expect(await paths()).toEqual([5000, 5000]);
    expect(await page.evaluate(async () => (await Engine.call("blank_plan")).returns.bootstrap.paths)).toBe(5000);
    const opened = await page.evaluate(async () => {
      const saved = structuredClone(state); saved.returns.bootstrap.paths = 20000; saved.returns.parametric.paths = 30000;
      await adopt(saved, true);
      return [state.returns.bootstrap.paths, state.returns.parametric.paths];
    });
    expect(opened).toEqual([20000, 30000]);
  });
});

test.describe("Web version on a smartphone (#499)", () => {
  test.use({ hasTouch: true, isMobile: true, viewport: { width: 375, height: 667 } });
  test("AK8: with taps only: open the example plan, change an amount, simulate, read, compare, save", async ({ page }) => {
    test.setTimeout(180_000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    await page.goto("/#nobench");
    const view = v => page.locator(`#viewBar [data-view="${v}"]`), run = page.locator('header [data-action="run"]');
    // first start: disclaimer, then the example plan
    await page.locator("#disclaimerCheck").tap();
    await page.locator("#disclaimerOk").tap();
    await page.locator('#welcome [value="explore"]').tap();
    await page.locator('#help [data-h="close"]').tap();
    await expect(page.locator("#fileName")).toHaveText("Beispielplanung");
    // change an amount and simulate, twice for the comparison
    const cash = page.locator('input[data-path="wealth.cash"]');
    for (const [i, amount] of ["150000", "250000"].entries()) {
      await view("inputs").tap();
      if (i) await view("inputs").tap(); // back to the list of sections
      await page.locator('#nav a[data-sec="wealth"]').tap();
      await cash.tap();
      await page.keyboard.press("ControlOrMeta+a");
      await page.keyboard.type(amount);
      await run.tap();
      await done(page);
      expect(await page.evaluate(() => state.wealth.cash)).toBe(+amount);
    }
    // read the result
    await expect(page.locator("#resultsBody .verdict")).toBeVisible();
    await page.locator('[data-action="rtab"][data-tab="table"]').tap();
    await expect(page.locator("#resultsBody table.yt").first()).toBeVisible();
    // compare
    await view("inputs").tap();
    await view("results").tap();
    const boxes = page.locator('input[data-action="run-sel"]');
    await expect(boxes).toHaveCount(2);
    await boxes.nth(0).tap(); await boxes.nth(1).tap();
    await page.locator('[data-action="runs-compare"]').tap();
    await expect(page.locator('[data-action="cmp-tab"]').first()).toBeVisible();
    await expect(page.locator("#resultsBody table").first()).toBeVisible();
    // save: a download until #500
    await page.locator("#menuBtn").tap();
    const [file] = await Promise.all([page.waitForEvent("download"), page.locator('#headMenu [data-action="save"]').tap()]);
    expect(file.suggestedFilename()).toMatch(/\.vplan$/);
    expect(JSON.parse(fs.readFileSync(await file.path(), "utf8")).wealth.cash).toBe(250000);
    expect(errors).toEqual([]);
  });
});

test.describe("Web version on a computer (#498)", () => {
  test("AK6: with mouse and keyboard a new plan has the paths of the desktop app", async ({ page, request }) => {
    await prepare(page);
    await open(page);
    const native = await (await request.post(`${NATIVE}/api/example_plan`, { data: {} })).json();
    expect(await page.evaluate(() => state.returns.bootstrap.paths)).toBe(native.returns.bootstrap.paths);
  });
});
