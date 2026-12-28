// #503: Web version: the user's own time series (CSV). Invented values only. The native engine reads the same file from a
// folder of the test, for comparing numbers and messages.
const { test, expect } = require("@playwright/test");
const fs = require("fs"), os = require("os"), path = require("path");
const { open, noErrors, nav, previewIdle, helpTitle } = require("./helpers");
const { NATIVE, LANGUAGES, prepare, requests, simulate, jobOff, done, differences, withoutPickers } = require("./web");

/** Invented monthly returns from 1950 to 2020; `shift` makes another series. */
function csv(shift = 0) {
  const wave = (m, period) => Math.sin(m * 2 * Math.PI / period);
  const rows = Array.from({ length: 71 * 12 }, (_, m) =>
    `${1950 + Math.floor(m / 12)}-${String(m % 12 + 1).padStart(2, "0")},${(0.006 + shift + 0.03 * wave(m, 41)).toFixed(6)},${(0.002 + 0.008 * wave(m, 67)).toFixed(6)},0.012`);
  return `# Titel: Erfundene Reihe\nDate,Stocks,Bonds,Inflation\n${rows.join("\n")}\n`;
}
const EXAMPLE = JSON.parse(fs.readFileSync(path.join(__dirname, "../crates/engine/assets/example.vplan"), "utf8"));
/** Example plan that refers to the series `ref`, as an older desktop app wrote it. */
function planWith(ref, source = "bootstrap") {
  const plan = structuredClone(EXAMPLE);
  delete plan.returns.strategy;
  Object.assign(plan.returns, { series: ref, source });
  Object.assign(plan.returns.bootstrap, { paths: 600, seed: 42 });
  plan.scenarios.sweeps = [];
  return plan;
}
const FILE = "Müller Reihe.csv", NAME = "Müller Reihe";
const PATHS = { "a path on Windows": `C:\\Users\\Erika\\Reihen\\${FILE}`, "a path on macOS": `/Users/erika/Reihen/${FILE}`, "the library": `library:${FILE}` };
const ask = page => page.locator("#ask");
const answer = (page, value) => page.locator(`#ask button[value="${value}"]`).click();
const from = page => page.locator("#seriesFrom");
const options = page => from(page).locator("option").allTextContents();
/** Chooses the file in the dialog of the browser that `click` opens. */
async function choose(page, click, name, content) {
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), click()]);
  await chooser.setFiles({ name, mimeType: "text/csv", buffer: Buffer.from(content) });
}
const importCsv = (page, name, content) => choose(page, () => page.locator('#main [data-action="series-import"]').click(), name, content);
/** Opens the plan with the file field of the page. */
async function openPlan(page, plan) {
  await choose(page, () => page.locator('header [data-action="open"]').click(), "plan.vplan", JSON.stringify(plan));
  await expect(page.locator("#fileName")).toHaveText("plan.vplan");
}
async function savedPlan(page) {
  const [file] = await Promise.all([page.waitForEvent("download"), page.locator('header [data-action="save"]').click()]);
  return JSON.parse(fs.readFileSync(await file.path(), "utf8"));
}
/** The page under «Vermögen & Anlage». */
async function start(page, options) {
  await prepare(page, options);
  await withoutPickers(page);
  const errors = await open(page);
  await nav(page, "Vermögen & Anlage");
  return errors;
}
const compute = (page, cmd, args) => page.evaluate(async ([cmd, args]) => { const r = await VivaPlanWeb.call(cmd, args); delete r.elapsedMs; return r; }, [cmd, args]);
let folder;
/** Reference of the same file for the native engine. */
const nativeFile = (name, content) => { const file = path.join(folder, name); fs.writeFileSync(file, content); return file; };
async function native(request, cmd, data) {
  const r = await request.post(`${NATIVE}/api/${cmd}`, { data }), out = await r.json();
  delete out.elapsedMs;
  return out;
}
test.beforeAll(() => { folder = fs.mkdtempSync(path.join(os.tmpdir(), "vivaplan-series-")); });
test.afterAll(() => fs.rmSync(folder, { recursive: true }));

test.describe("Web version: own time series (#503)", () => {
  test("AK1: import, choose, simulate; the series is there again at the next visit; nothing leaves the device", async ({ page, context, baseURL }) => {
    const sent = requests(page), errors = await start(page);
    expect(await options(page)).toEqual(["Indizes der Anlagestrategie"]);
    await importCsv(page, FILE, csv());
    await expect(page.locator("#toast")).toContainText(`«${NAME}» importiert`);
    await expect.poll(() => options(page)).toEqual(["Indizes der Anlagestrategie", NAME]);
    // the import alone changes nothing in the plan
    expect(await page.evaluate(() => [state.returns.series, state.returns.strategy.stocks, dirty])).toEqual([undefined, "worldJst", false]);
    await from(page).selectOption({ label: NAME });
    await expect(page.locator("#main")).toContainText("1950");
    await expect(page.locator('[data-path="returns.strategy.stocks"]')).toHaveCount(0);
    expect(await page.evaluate(() => [state.returns.series, state.returns.strategy, dirty])).toEqual([`library:${FILE}`, undefined, true]);
    await page.evaluate(() => { state.returns.source = "bootstrap"; state.returns.bootstrap.paths = 300; });
    await simulate(page); await done(page);
    await page.locator('.rbar [data-action="back"]').first().click();
    const saved = await savedPlan(page);
    expect([saved.returns.series, "strategy" in saved.returns]).toEqual([`library:${FILE}`, false]);
    // back to the indices as they were, and undone again
    await from(page).selectOption({ label: "Indizes der Anlagestrategie" });
    await expect(page.locator('[data-path="returns.strategy.stocks"]')).toBeVisible();
    expect(await page.evaluate(() => [state.returns.series, state.returns.strategy.stocks])).toEqual([undefined, "worldJst"]);
    await noErrors(page, errors);
    await page.close();

    const next = await context.newPage(); // it first offers the plan of the closed page (#500/AK4)
    await Promise.all([start(next), answer(next, "discard")]);
    await expect.poll(() => options(next)).toEqual(["Indizes der Anlagestrategie", NAME]);
    await openPlan(next, saved);
    await previewIdle(next);
    await expect(ask(next)).toBeHidden();
    await simulate(next); await done(next);
    expect(sent.filter(r => r.method !== "GET" || r.body !== null || r.url.includes("?"))).toEqual([]);
    expect(sent.filter(r => !r.url.startsWith(`${baseURL}/`) && !/^(data|blob):/.test(r.url))).toEqual([]);
  });

  for (const cores of [1, 4])
    test(`AK1: same numbers as the native engine with ${cores} worker(s)`, async ({ page, request }) => {
      test.setTimeout(120_000);
      const file = nativeFile("Eigene.csv", csv());
      await start(page, { cores });
      await importCsv(page, "Eigene.csv", csv());
      await expect.poll(() => options(page)).toContain("Eigene");
      for (const source of ["historical", "rolling", "bootstrap", "parametric"]) {
        const plan = ref => { const p = planWith(ref, source); p.returns.startDate = "1955-01"; p.returns.parametric.paths = 600; return p; };
        const web = await compute(page, "run_simulation", { plan: plan("library:Eigene.csv"), path: null });
        const expected = await native(request, "run_simulation", { plan: plan(file), path: null });
        expect([source, web.error, expected.error]).toEqual([source, null, null]);
        expect(differences(web, expected).slice(0, 5)).toEqual([]);
      }
      const args = ref => ({ plan: planWith(ref), path: null, picks: [[10, 3], [50, 77], [90, 599]] });
      const runs = await compute(page, "rerun_paths", args("library:Eigene.csv"));
      expect(runs.details).toHaveLength(3);
      expect(differences(runs, await native(request, "rerun_paths", args(file))).slice(0, 5)).toEqual([]);
      const optimize = ref => ({ plan: planWith(ref), path: null, request: { goal: "consumption", strategies: ["fixed_rate"], maxRuin: 0.1, weightMedian: 0.5, paths: 100, checkPaths: 100, samples: 4, seed: 1, ranges: {}, property: "planned" } });
      const best = await compute(page, "optimize", optimize("library:Eigene.csv"));
      const other = await native(request, "optimize", optimize(file));
      expect(Object.keys(best).length).toBeGreaterThan(3);
      expect(differences(best, other).slice(0, 5)).toEqual([]);
    });

  for (const [name, ref] of Object.entries(PATHS))
    test(`AK2: a plan with ${name} opens, names the missing file, computes nothing and keeps the reference`, async ({ page }) => {
      const errors = await start(page);
      await openPlan(page, planWith(ref));
      await expect(ask(page)).toContainText("Zeitreihe fehlt");
      await expect(ask(page)).toContainText(`«${FILE}»`);
      await answer(page, "cancel");
      await previewIdle(page);
      expect(await page.evaluate(() => [lastSim, previewError?.code ?? previewError])).toEqual([null, `Die Zeitreihe «${FILE}» fehlt in diesem Browser. Importieren Sie die Datei unter «Vermögen & Anlage».`]);
      await page.locator('header button[data-action="run"]').click();
      await jobOff(page);
      await expect(page.locator("#resultsBody .kpi")).toHaveCount(0);
      expect(await page.evaluate(async () => (await Runs.list()).length)).toBe(0);
      const direct = await page.evaluate(async () => (await Engine.call("run_simulation", { plan: state, path: null })));
      expect([direct.error?.code, direct.batch, direct.single]).toEqual(["library_unknown", null, null]);
      const kept = await savedPlan(page);
      expect([kept.returns.series, "strategy" in kept.returns]).toEqual([ref, false]);

      // the import in the card; the file name from macOS has decomposed umlauts and other case
      await page.evaluate(() => { document.querySelectorAll("dialog[open]").forEach(d => d.close("cancel")); if (!document.querySelector("#results").hidden) document.querySelector('.rbar [data-action="back"]').click(); });
      await nav(page, "Vermögen & Anlage");
      expect(await options(page)).toEqual(["Indizes der Anlagestrategie", `${NAME} (fehlt)`]);
      await importCsv(page, FILE.toUpperCase().normalize("NFD"), csv());
      await expect(page.locator("#toast")).toContainText("Die Planung rechnet damit");
      await expect(page.locator("#main")).toContainText("1950");
      expect(await from(page).inputValue()).toBe(ref);
      expect(await page.evaluate(() => dirty)).toBe(false);
      await simulate(page); await done(page);
      expect((await savedPlan(page)).returns.series).toBe(ref);
      await noErrors(page, errors);
    });

  test("AK2: the import offered after opening; a file with another name does not take the place", async ({ page }) => {
    await start(page);
    await openPlan(page, planWith(PATHS["a path on Windows"]));
    await expect(ask(page)).toContainText("Zeitreihe fehlt");
    await choose(page, () => answer(page, "ok"), "Andere.csv", csv(0.001));
    await expect(ask(page)).toContainText("«Andere» ist importiert. Die Planung verweist aber auf");
    await answer(page, "ok");
    const run = () => page.evaluate(async () => (await Engine.call("run_simulation", { plan: state, path: null })).error?.code ?? null);
    expect(await run()).toBe("library_unknown");
    await nav(page, "Vermögen & Anlage");
    await importCsv(page, FILE, csv());
    await expect(page.locator("#toast")).toContainText("Die Planung rechnet damit");
    expect(await run()).toBe(null);
    expect(await page.evaluate(() => state.returns.series)).toBe(PATHS["a path on Windows"]);
  });

  test("AK2: with fixed returns a plan needs no series and computes", async ({ page }) => {
    await start(page);
    await openPlan(page, planWith("library:Fehlt.csv", "fixed"));
    await answer(page, "cancel");
    await previewIdle(page);
    expect(await page.evaluate(() => !!lastSim)).toBe(true);
    await simulate(page); await done(page);
  });

  test("AK3: a faulty file gives the message of the native engine; the series stay as they are", async ({ page, request }) => {
    await start(page);
    await importCsv(page, FILE, csv());
    await expect.poll(() => options(page)).toContain(NAME);
    const stored = () => page.evaluate(ref => VivaPlanWeb.series.forRequest("series_info", { path: ref }), `library:${FILE}`);
    const before = await stored(), head = "Date,Stocks,Bonds,Inflation\n";
    expect(before[`library:${FILE}`]).toBe(csv());
    for (const content of ["", "Date,Stocks,Inflation\n2000-01,0,0\n", head, `${head}2000-01,0,0,0\n2000-03,0,0,0\n`, `${head}2000-01,0,x,0\n`,
      `${head}2000-13,0,0,0\n`, Buffer.from([0x50, 0x4b, 3, 4, 0xff, 0xfe])]) {
      const file = nativeFile(FILE, content);
      const expected = await native(request, "series_info", { path: file, planPath: null });
      expect(expected.code).toMatch(/^series_/);
      if (expected.params.path) expected.params.path = FILE; // the browser knows no folder
      const text = await page.evaluate(m => msgText(m), { code: expected.code, params: expected.params });
      await importCsv(page, FILE, content);
      await expect(ask(page)).toContainText("Nicht importiert");
      await expect(ask(page)).toContainText(text);
      await expect(ask(page)).toContainText("Die vorhandenen Zeitreihen sind unverändert.");
      await answer(page, "ok");
      expect(await stored()).toEqual(before);
    }
    // the name of a bundled series, and another content under the same name
    await importCsv(page, "shiller chf.csv", csv());
    await expect(ask(page)).toContainText("heisst wie eine mitgelieferte Zeitreihe");
    await answer(page, "ok");
    await importCsv(page, FILE, csv(0.001));
    await expect(ask(page)).toContainText("Zeitreihe ersetzen?");
    await answer(page, "cancel");
    await expect(ask(page)).toBeHidden();
    expect(await stored()).toEqual(before);
    await importCsv(page, FILE, csv(0.001));
    await answer(page, "ok");
    await expect.poll(async () => (await stored())[`library:${FILE}`]).toBe(csv(0.001));
    expect(await options(page)).toEqual(["Indizes der Anlagestrategie", NAME]);
  });

  test("#500/AK6: deleting all data removes the own series, also with another tab open", async ({ page, context }) => {
    await start(page);
    const other = await context.newPage();
    await start(other);
    await importCsv(page, FILE, csv());
    await expect.poll(() => options(page)).toContain(NAME);
    await expect.poll(() => options(other)).toContain(NAME); // the other tab shows it too
    await other.evaluate(ref => VivaPlanWeb.call("series_info", { path: ref, planPath: null, inflationFrom: 1983 }), `library:${FILE}`);
    await page.locator('header [data-action="settings"]').click();
    await page.locator('#settings [data-action="web-clear"]').click();
    const loaded = page.waitForEvent("load");
    await answer(page, "ok");
    await loaded;
    await page.waitForSelector("html[data-ready='1']");
    expect(await page.evaluate(async () => (await indexedDB.databases()).map(d => d.name))).not.toContain("vivaplan-series");
    expect(await page.evaluate(ref => VivaPlanWeb.series.forRequest("series_info", { path: ref }), `library:${FILE}`)).toEqual({ [`library:${FILE}`]: null });
  });

  for (const [name, stub] of Object.entries({
    blocked: () => { indexedDB.open = () => { throw new DOMException("denied", "SecurityError"); }; },
    full: () => { IDBObjectStore.prototype.put = () => { throw new DOMException("full", "QuotaExceededError"); }; },
  }))
    test(`#500/AK7: with ${name} storage the series works until closing, and the page says that it is not kept`, async ({ page }) => {
      await page.addInitScript(stub);
      const errors = await start(page);
      await importCsv(page, FILE, csv());
      await expect(page.locator("#storeNote")).toContainText("Der Browser speichert nicht");
      await expect(page.locator("#storeNote")).toContainText("eigene Zeitreihen");
      await from(page).selectOption({ label: NAME });
      await page.evaluate(() => { state.returns.source = "bootstrap"; state.returns.bootstrap.paths = 200; });
      await simulate(page); await done(page);
      expect(errors).toEqual([]);
    });

  for (const language of LANGUAGES)
    test(`AK4: card, notice and help in the language (${language})`, async ({ page }) => {
      await prepare(page);
      await withoutPickers(page);
      await open(page);
      await page.evaluate(l => I18n.use(l), language);
      const texts = await page.evaluate(() => Object.fromEntries(["from", "import", "missingTitle", "indices"].map(k => [k, tr(`webSeries.${k}`)])));
      await page.evaluate(() => goto("wealth"));
      await expect(page.locator("#main")).toContainText(texts.from);
      await expect(page.locator('#main [data-action="series-import"]')).toHaveText(texts.import);
      await openPlan(page, planWith(`library:${FILE}`));
      await expect(ask(page)).toContainText(texts.missingTitle);
      const help = await page.evaluate(async l => (await (await fetch(`hilfe/${l}/20-renditen.md`)).text()), language);
      const part = help.split("<!-- web -->")[1].split("<!-- all -->")[0];
      for (const word of ["CSV", "Stocks", "Bonds", "Inflation", texts.from]) expect(part).toContain(word);
    });
});
