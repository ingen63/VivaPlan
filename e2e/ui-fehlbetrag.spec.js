// User interface tests of the uncovered shortfall instead of negative wealth (#406). Every test starts with the example
// plan; high spending makes the liquid wealth run out (invented values).
const { test, expect } = require("@playwright/test");
const fs = require("fs");
const { open, noErrors, previewIdle, parseNum } = require("./helpers");

/** Example plan with fixed returns, no variations and spending of `spending` per month. */
const setPlan = (page, spending, source = "fixed") => page.evaluate(([spending, source]) => {
  realView = false; state.returns.source = source; state.returns.bootstrap.paths = 200; state.scenarios.sweeps = [];
  state.flows.spending = spending;
}, [spending, source]);
/** Computes the plan and shows the tab `tab` of the results. */
const run = async (page, tab) => {
  await page.evaluate(tab => runSimulation(tab, { noConfirm: true }), tab);
  await expect(page.locator("html")).toHaveAttribute("data-rendered", tab);
};
/** Header and cell texts of the yearly values. */
const table = page => page.evaluate(() => {
  const t = document.querySelector("#resultsBody table.yt");
  const rows = [...t.querySelectorAll("tr")].filter(r => r.querySelector("td") && !r.classList.contains("bk"));
  return { head: [...t.querySelectorAll("tr:first-child th")].map(th => th.textContent.trim()), rows: rows.map(r => [...r.querySelectorAll("td")].map(td => td.textContent.trim())) };
});
const negative = s => /^[-−]\s*\d/.test(s);

test.describe("Uncovered shortfall instead of negative wealth (#406)", () => {
  test("AK2: key figure, yearly values, CSV and chart name the uncovered shortfall, no negative wealth", async ({ page }) => {
    const errors = await open(page);
    await setPlan(page, 40000);
    await run(page, "overview");
    // key figure: the end wealth shows the shortfall with its name, as a positive amount
    const end = page.locator('#resultsBody .kpi:has(.k:text-is("Vermögen am Ende: ungedeckter Fehlbetrag")) .v');
    await expect(end).toBeVisible();
    expect(negative(await end.textContent())).toBe(false);
    const endTotal = await page.evaluate(() => lastRun.single.summary.endTotal);
    expect(endTotal).toBeLessThan(0);
    // chart: the tooltip at the end names the shortfall
    const box = await page.locator("#ov-wealth").boundingBox();
    await page.mouse.move(box.x + box.width - 15, box.y + box.height / 2);
    await expect(page.locator("#ov-wealth-tip")).toContainText("Ungedeckter Fehlbetrag");
    // yearly values: own column, liquid and total at least 0, explanation below the table
    await page.getByRole("button", { name: "Jahreswerte" }).click();
    const t = await table(page);
    const [liquid, total, gap] = ["Liquid", "Total", "Ungedeckter Fehlbetrag"].map(h => t.head.indexOf(h));
    expect(gap).toBe(total + 1);
    for (const r of t.rows) expect([r[liquid], r[total], r[gap]].some(negative), r.join(" | ")).toBe(false);
    const last = t.rows[t.rows.length - 1];
    expect(parseNum(last[gap])).toBeGreaterThan(0);
    expect(parseNum(last[liquid])).toBe(0);
    await expect(page.locator("#resultsBody")).toContainText("Ist das liquide Vermögen aufgebraucht, rechnet VivaPlan unter null weiter.");
    // CSV of the yearly values: the same column, no negative wealth
    const [dl] = await Promise.all([page.waitForEvent("download"), page.locator('button[data-action="year-csv"]').click()]);
    const lines = fs.readFileSync(await dl.path(), "utf8").replace("﻿", "").split("\r\n").filter(l => l && !l.startsWith("# "));
    const head = lines[0].split(";"), rows = lines.slice(1).map(l => l.split(";"));
    const [cl, ct, cg] = ["Liquid", "Total", "Ungedeckter Fehlbetrag"].map(h => head.indexOf(h));
    expect(cg).toBeGreaterThan(0);
    for (const r of rows) expect([r[cl], r[ct], r[cg]].some(v => Number(v) < 0), r.join(";")).toBe(false);
    expect(Number(rows[rows.length - 1][cg])).toBe(parseNum(last[gap]));
    await noErrors(page, errors);
  });

  test("AK2: without a shortfall no column and the key figure as before", async ({ page }) => {
    const errors = await open(page);
    await setPlan(page, 3000);
    await run(page, "overview");
    await expect(page.locator('#resultsBody .kpi:has(.k:text-is("Vermögen am Ende")) .v')).toBeVisible();
    await page.getByRole("button", { name: "Jahreswerte" }).click();
    expect((await table(page)).head).not.toContain("Ungedeckter Fehlbetrag");
    await noErrors(page, errors);
  });

  test("AK2: preview and several runs name the shortfall; the percentiles stay ordered by the end wealth", async ({ page }) => {
    const errors = await open(page);
    await setPlan(page, 40000);
    await page.evaluate(() => requestPreview());
    await previewIdle(page);
    await expect(page.locator('#kpis .kpi:has(.k:text-is("Vermögen am Ende: ungedeckter Fehlbetrag"))')).toBeVisible();
    await expect(page.locator('#kpis .kpi:has(.k:text-is("Grösster ungedeckter Fehlbetrag"))')).toBeVisible();
    const box = await page.locator("#chart").boundingBox();
    await page.mouse.move(box.x + box.width - 15, box.y + box.height / 2);
    await expect(page.locator("#tip")).toContainText("Ungedeckter Fehlbetrag");
    await setPlan(page, 40000, "bootstrap");
    await run(page, "overview");
    await expect(page.locator('#resultsBody .kpi:has(.k:text-is("Endvermögen Median: ungedeckter Fehlbetrag"))')).toBeVisible();
    const cells = await page.locator("#resultsBody table.tbl.num tr td:nth-child(2)").allTextContents();
    expect(cells.length).toBeGreaterThan(5);
    for (const c of cells) expect(c, c).toMatch(/^ungedeckter Fehlbetrag \d/);
    // order: worst run first, so the shortfall falls with the percentile
    const amounts = cells.map(c => parseNum(c.replace("ungedeckter Fehlbetrag", "")));
    for (let i = 1; i < amounts.length; i++) expect(amounts[i]).toBeLessThanOrEqual(amounts[i - 1]);
    await noErrors(page, errors);
  });
});

test.describe("Uncovered shortfall in scenarios, comparison, runs and optimization (#408)", () => {
  const SF = /ungedeckter Fehlbetrag \d/i;
  /** Amount of a shortfall text such as «ungedeckter Fehlbetrag 1.2 Mio.» or «… 350k». */
  const amt = t => parseNum(t.replace(/ungedeckter Fehlbetrag/i, "").replace(/Mio\.?/, "")) * (/Mio/.test(t) ? 1e6 : /k\s*$/.test(t) ? 1e3 : 1);
  /** Texts of the cells `sel` that show a negative amount (must be none). */
  const negatives = (page, sel) => page.locator(sel).evaluateAll(l => l.map(x => x.textContent.trim()).filter(t => /^[-−]\s*\d/.test(t)));
  /** Several runs with spending `spending` and the variations `sweeps`. */
  const setBatch = (page, spending, sweeps = []) => page.evaluate(([spending, sweeps]) => {
    realView = false; state.returns.source = "bootstrap"; Object.assign(state.returns.bootstrap, { paths: 200, seed: 42 });
    state.flows.spending = spending; state.scenarios.sweeps = sweeps;
  }, [spending, sweeps]);
  const hoverRight = async (page, sel, dx = 15) => {
    const box = await page.locator(sel).boundingBox();
    await page.mouse.move(box.x + box.width - dx, box.y + box.height / 2);
  };

  test("AK1 AK5: scenario table, chart and heat map show the shortfall as a positive amount; colors keep the sign", async ({ page }) => {
    const errors = await open(page);
    await setBatch(page, 40000, [{ param: "flows.spendingFactor", from: 0.9, to: 1.0, step: 0.1 }]);
    await run(page, "scenarios");
    const cells = page.locator("#resultsBody table.sctbl td [data-shortfall]");
    expect(await cells.count()).toBeGreaterThanOrEqual(6); // 5th, 50th and 95th percentile of both variants
    for (const t of await cells.allTextContents()) expect(t).toMatch(SF);
    expect(await negatives(page, "#resultsBody table.sctbl td")).toEqual([]);
    await hoverRight(page, "#sc-end", 25);
    await expect(page.locator("#sc-end-tip")).toContainText("ungedeckter Fehlbetrag");
    // heat map with two variations: text without minus sign, the color still follows the signed value
    await setBatch(page, 40000, [{ param: "flows.spendingFactor", from: 0.8, to: 1.0, step: 0.2 }, { param: "wealth.stockShare", from: 0.3, to: 0.5, step: 0.2 }]);
    await run(page, "scenarios");
    const heat = page.locator("#resultsBody table.heat").last();
    const hm = await heat.locator("td.hm").evaluateAll(l => l.map(td => ({ t: td.textContent, hue: +td.getAttribute("style").match(/hsl\((\d+)/)?.[1] })));
    expect(hm.length).toBe(4);
    expect(hm.some(c => SF.test(c.t))).toBe(true);
    expect(hm.filter(c => /^[-−]/.test(c.t))).toEqual([]);
    const vals = await page.evaluate(() => lastRun.scenarios.results.map(r => r.p50));
    const worst = vals.indexOf(Math.min(...vals));
    const red = hm.find(c => c.hue === 0); // red at the lowest (most negative) median: the largest shortfall
    expect(red && SF.test(red.t)).toBe(true);
    for (const c of hm.filter(c => SF.test(c.t))) expect(amt(red.t)).toBeGreaterThanOrEqual(amt(c.t));
    expect(vals[worst]).toBeLessThan(0);
    await noErrors(page, errors);
  });

  test("AK2 AK5 AK6: list of runs, run picker and comparison name the shortfall; sorting keeps the sign", async ({ page }) => {
    const errors = await open(page);
    await setPlan(page, 40000);
    await page.evaluate(async () => { await rememberRun(await Engine.call("run_simulation", { plan: state, path: null })); });
    for (const spending of [40000, 30000]) {
      await setBatch(page, spending);
      await page.evaluate(async () => { await rememberRun(await Engine.call("run_simulation", { plan: state, path: null })); });
    }
    await page.evaluate(() => openRuns());
    await expect(page.locator("html")).toHaveAttribute("data-rendered", "runs");
    const rows = await page.locator("#runsTbl tr td:nth-child(7)").allTextContents();
    expect(rows.length).toBe(3);
    for (const r of rows) { expect(r).toMatch(SF); expect(r).not.toMatch(/[-−]\s*\d/); }
    expect(rows.filter(r => r.startsWith("Ungedeckter Fehlbetrag")).length).toBe(1); // the single run
    // comparison of the two runs with several paths
    await page.evaluate(async () => { runsSel.clear(); (await Runs.list()).filter(m => m.kind === "batch").forEach(m => runsSel.add(m.id)); compareRuns(); });
    await expect(page.locator("html")).toHaveAttribute("data-rendered", "compare");
    await page.evaluate(() => showResults(true));
    const kpi = page.locator("table.cmpkpi");
    expect(await negatives(page, "table.cmpkpi td")).toEqual([]);
    expect(await kpi.locator("td [data-shortfall]").count()).toBeGreaterThanOrEqual(2);
    expect(await negatives(page, "#resultsBody table.tbl.num td")).toEqual([]);
    // ascending by the median: the larger shortfall (lower wealth) first
    await kpi.locator("th", { hasText: "Median" }).locator("button").click();
    await expect(kpi.locator("th", { hasText: "Median" })).toHaveAttribute("aria-sort", "ascending");
    const med = await kpi.locator("tr td:nth-child(5)").allTextContents();
    expect(med.every(t => SF.test(t))).toBe(true);
    expect(amt(med[0])).toBeGreaterThanOrEqual(amt(med[1]));
    // run picker of a saved result: real view names the shortfall as well
    await setBatch(page, 40000);
    await run(page, "runs");
    await expect(page.locator("#resultsPick .computed")).toContainText("ungedeckter Fehlbetrag");
    await page.locator('#resultsTabs button[data-action="real"][data-v="1"]').click();
    await expect(page.locator("#resultsPick .computed")).toContainText("ungedeckter Fehlbetrag");
    await noErrors(page, errors);
  });

  test("AK3: end wealth columns of the optimization show a negative value as shortfall, 0 as 0", async ({ page }) => {
    const errors = await open(page);
    const cells = await page.evaluate(() => { const n = OPT_END_P.length, v = [-120000, -50000, 0, 10000, 20000].slice(0, n);
      const d = document.createElement("table"); d.innerHTML = `<tr>${optEndCells({ endTotal: v })}</tr>`; return [...d.querySelectorAll("td")].map(td => td.textContent); });
    expect(cells.length).toBeGreaterThanOrEqual(3);
    expect(cells[0]).toBe("ungedeckter Fehlbetrag 120'000");
    expect(cells[1]).toBe("ungedeckter Fehlbetrag 50'000");
    expect(cells[2]).toBe("0");
    await noErrors(page, errors);
  });

  test("AK4: tooltips of range and distribution of the end wealth name negative values as «Ungedeckter Fehlbetrag»", async ({ page }) => { // check-english: allow (UI text)
    const errors = await open(page);
    await setBatch(page, 40000);
    await run(page, "charts");
    await hoverRight(page, "#mc-fan");
    await expect(page.locator("#mc-fan-tip")).toContainText("Ungedeckter Fehlbetrag");
    await expect(page.locator("#mc-fan-tip")).not.toContainText("-");
    await page.locator("#mc-end").scrollIntoViewIfNeeded();
    const box = await page.locator("#mc-end").boundingBox();
    await page.mouse.move(box.x + box.width * 0.3, box.y + box.height * 0.6);
    await expect(page.locator("#mc-end-tip")).toContainText("Ungedeckter Fehlbetrag");
    await noErrors(page, errors);
  });
});
