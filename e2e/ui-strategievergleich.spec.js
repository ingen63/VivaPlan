// #487: strategy comparison, optimization and list of saved results clearer (acceptance findings A11–A13).
const { test, expect } = require("@playwright/test");
const { open, noErrors, setOpt } = require("./helpers");

const LANGUAGES = ["de", "en", "fr", "it"];
const ALL = ["standard", "three_buckets", "guardrails", "fixed_rate", "vpw", "endowment"];

/** Compares the strategies with a small computation and waits for the result. */
async function compare(page, cfg = {}) {
  await page.evaluate(() => { state.returns.bootstrap.paths = 300; });
  await setOpt(page, { strategies: ALL, paths: 200, checkPaths: 300, samples: 2, ...cfg });
  await page.evaluate(() => { lastOpt = null; });
  await page.locator('button[data-action="opt-compare"]').click();
  await page.waitForFunction(() => lastOpt && !optBusy, null, { timeout: 120_000 });
  await expect(page.locator("html")).toHaveAttribute("data-job", "off");
}

/**
 * Header cells of the result table whose text is cut off: a cell fully inside the visible part of the scrolling table
 * must show its whole text. The group heading over the percentiles counts as visible as soon as its first column is.
 */
const clippedHeads = (page, scroller) => page.evaluate(sel => {
  const s = document.querySelector(sel), bad = [], max = s.scrollWidth - s.clientWidth;
  for (const pos of [0, max / 2, max]) {
    s.scrollLeft = pos;
    const box = s.getBoundingClientRect(), ths = [...s.querySelectorAll("thead th")];
    const group = ths.find(t => t.colSpan > 1), first = ths[ths.indexOf(group) + 1];
    for (const th of ths) {
      const r = document.createRange(); r.selectNodeContents(th);
      const t = r.getBoundingClientRect(), c = (th === group ? first : th).getBoundingClientRect();
      const shown = c.left >= box.left - 0.5 && c.right <= box.right + 0.5;
      if (shown && (t.left < box.left - 0.5 || t.right > box.right + 0.5 || th.scrollWidth > th.clientWidth)) bad.push(`${pos}: ${th.textContent.trim()}`);
    }
  }
  s.scrollLeft = 0;
  return bad;
}, scroller);

test.describe("Strategy comparison, optimization and result list clearer (#487)", () => {
  test("AK1: a greyed strategy names its reason at the entry, with value and limit; disabled buttons name theirs", async ({ page }) => {
    const errors = await open(page, "optimize/bootstrap/mem");
    await compare(page, { maxRuin: 0.5 });
    const off = page.locator("#main table.opttbl tbody.optgrp.off");
    expect(await off.count()).toBeGreaterThan(0);
    for (let i = 0; i < await off.count(); i++) {
      const name = off.nth(i).locator("tr.optmain td").first();
      const why = name.locator(".optwhy");
      await expect(why).toBeVisible();
      await expect(why).toHaveText(/^Ruin [\d.]+ % über der Grenze 0\.5 %$/);
      await expect(name).toHaveAttribute("title", await why.textContent());
    }
    await expect(page.locator("#main table.opttbl tbody.optgrp:not(.off) .optwhy")).toHaveCount(0);
    // goal 2: the consumption below the minimum is the reason
    await compare(page, { goal: "keepProperty", maxRuin: 100, minConsumption: 200 });
    await expect(page.locator("#main tbody.optgrp.off .optwhy").first()).toHaveText(/^Median des Konsums [\d.]+ % unter 200 % der geplanten Ausgaben$/);
    // A11-H3: with a single path the reason stands next to the disabled buttons
    await page.evaluate(() => { state.returns.source = "fixed"; renderSection(); });
    const bar = page.locator('#main div:has(> button[data-action="opt-compare"])');
    await expect(bar.locator('button[data-action="opt-run"]')).toBeDisabled();
    await expect(bar.locator(".optrunwhy")).toContainText("ergibt nur einen Pfad");
    await noErrors(page, errors);
  });

  test("AK2: column headings not cut off at 1000 × 680 in all four languages, in the section and the saved result", async ({ browser }) => {
    test.setTimeout(180_000);
    const context = await browser.newContext({ locale: "de-CH", viewport: { width: 1000, height: 680 } });
    const page = await context.newPage();
    const errors = await open(page, "optimize/bootstrap/mem");
    await compare(page);
    for (const l of LANGUAGES) {
      await page.evaluate(l => I18n.use(l).then(() => renderSection()), l);
      await expect(page.locator("html")).toHaveAttribute("data-language", l);
      expect(await clippedHeads(page, "#main .optres .tscroll"), l).toEqual([]);
    }
    // saved result: the head sticks as a whole; the percentile row does not cover the group heading
    for (const l of LANGUAGES) {
      await page.evaluate(l => I18n.use(l).then(() => openRuns()), l);
      await page.locator('#runsTbl button[data-action="run-view"]').first().click();
      await expect(page.locator("#resultsBody th.optendh")).toBeVisible();
      expect(await clippedHeads(page, "#resultsBody .tscroll"), l).toEqual([]);
      const covered = await page.evaluate(() => {
        const s = document.querySelector("#resultsBody .tscroll"); s.scrollTop = 150;
        return [...s.querySelectorAll("thead th")].filter(th => {
          const r = th.getBoundingClientRect(), hit = document.elementFromPoint(r.left + 4, r.top + r.height / 2);
          return r.left + 4 < s.getBoundingClientRect().right && !(hit && th.contains(hit));
        }).map(th => th.textContent.trim());
      });
      expect(covered, l).toEqual([]);
    }
    await noErrors(page, errors);
    await context.close();
  });

  test("AK3: the weight of current wealth named alike in optimization, parameter tab, comparison and help in four languages", async ({ page }) => {
    const NAMES = { de: "Gewicht des aktuellen Vermögens", en: "Weight of current wealth", fr: "Poids de la fortune actuelle", it: "Peso della sostanza attuale" };
    const OLD = { de: "Glättung", en: "Smoothing", fr: "Lissage", it: "Livellamento" };
    const errors = await open(page, "optimize");
    for (const l of LANGUAGES) {
      await page.evaluate(l => I18n.use(l).then(() => goto("optimize")), l);
      await expect(page.locator("html")).toHaveAttribute("data-language", l);
      // optimization: name in the ranges
      await page.waitForSelector("#optR-endowment-smoothing-var", { state: "attached" });
      const row = page.locator("tr", { has: page.locator("#optR-endowment-smoothing-var") });
      await expect(row.locator("td").first()).toHaveText(NAMES[l]);
      // parameter tab
      await page.evaluate(() => { state.withdrawal.strategy = "endowment"; goto("withdrawal"); });
      await expect(page.locator('label:has(input[data-path="withdrawal.endowment.smoothing"])')).toContainText(NAMES[l]);
      // comparison (parameters of a result in the list and in the comparison)
      expect(await page.evaluate(() => stratParams(state).map(p => p[0]))).toContain(NAMES[l]);
      // help: the input is explained under this name, the old one is only a search keyword
      const help = await page.evaluate(l => fetch(`hilfe/${l}/30-entnahme.md`).then(r => r.text()), l);
      expect(help).toContain(`**${NAMES[l]}**`);
      expect(help).not.toContain(`**${OLD[l]}**`);
      const opt = await page.evaluate(l => fetch(`hilfe/${l}/40-optimierung.md`).then(r => r.text()), l);
      expect(opt.toLowerCase()).toContain(NAMES[l].toLowerCase());
      expect(opt.toLowerCase()).not.toContain(OLD[l].toLowerCase());
    }
    await noErrors(page, errors);
  });

  test("AK4: the first mark in the result list shifts the elements below by at most 1 px", async ({ page }) => {
    const errors = await open(page, "optimize/bootstrap/mem");
    await compare(page, { strategies: ["standard", "guardrails"] });
    await page.evaluate(() => { runsSel.clear(); openRuns(); });
    await expect(page.locator("html")).toHaveAttribute("data-rendered", "runs");
    const top = () => page.locator("#runsTbl").evaluate(t => t.getBoundingClientRect().top);
    const before = await top();
    await page.locator('#runsTbl input[data-action="run-sel"]').first().check();
    await expect(page.locator("#resultsTabs .cmpwhy")).toBeVisible();
    expect(Math.abs(await top() - before)).toBeLessThanOrEqual(1);
    // the reason does not cover the list
    const [why, card] = await page.evaluate(() => [document.querySelector("#resultsTabs .cmpwhy").getBoundingClientRect().bottom,
      document.querySelector("#runsTbl").closest(".card").getBoundingClientRect().top]);
    expect(why).toBeLessThanOrEqual(card);
    await noErrors(page, errors);
  });

  test("AK5: a saved strategy comparison names all compared strategies; older entries stay readable", async ({ page }) => {
    const errors = await open(page, "optimize/bootstrap/mem");
    await compare(page, { strategies: ["standard", "guardrails", "endowment"] });
    await page.evaluate(() => openRuns());
    await expect(page.locator("html")).toHaveAttribute("data-rendered", "runs");
    const [m] = await page.evaluate(() => Runs.list());
    expect([...m.strategies].sort()).toEqual(["endowment", "guardrails", "standard"]);
    expect(m.name).toContain("Strategievergleich · 3 Strategien");
    const cell = page.locator("#runsTbl td.ptip").first();
    await expect(cell).toHaveText("3 Strategien");
    const tip = (await cell.getAttribute("data-tip")).split("\n");
    expect(tip).toHaveLength(3);
    expect([...tip].sort()).toEqual(["Endowment-Regel", "Guardrails", "Standard"]);
    expect(tip[0]).toBe(await page.evaluate(s => stratName(s), m.strategy)); // the best first
    // in another language the number and names follow
    await page.evaluate(() => I18n.use("en").then(() => openRuns()));
    await expect(page.locator("#runsTbl td.ptip").first()).toHaveText("3 strategies");
    await page.evaluate(() => I18n.use("de"));
    // an entry saved before #487 (without the list) shows the best strategy as before
    const old = await page.evaluate(m => { const o = { ...m }; delete o.strategies; return stratCell(o); }, m);
    expect(old).toContain(`>${await page.evaluate(s => stratName(s), m.strategy)}</td>`);
    await noErrors(page, errors);
  });
});
