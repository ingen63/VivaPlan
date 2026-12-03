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
