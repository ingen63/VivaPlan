// #473: «Vergleichen» stays inactive with marked optimizations or strategy comparisons: a visible text says why.
const { test, expect } = require("@playwright/test");
const { open, noErrors } = require("./helpers");

const TEXT = {
  de: "lassen sich nicht vergleichen", en: "cannot be compared", fr: "ne peuvent pas être comparés", it: "non possono essere confrontati",
};

test.describe("Reason why «Vergleichen» is inactive (#473)", () => {
  /** Marks `opt` optimizations (incl. strategy comparisons) and `sim` simulations in the bar of the list. */
  const mark = (page, opt, sim) => page.evaluate(([opt, sim]) => {
    runsIds = [...Array(opt + sim + 1).keys()].map(i => "r" + i);
    runsOpt.clear(); runsSel.clear();
    for (let i = 0; i < opt; i++) { runsOpt.add("r" + i); runsSel.add("r" + i); }
    for (let i = 0; i < sim; i++) runsSel.add("s" + i);
    runsBar();
  }, [opt, sim]);

  for (const lang of ["de", "en", "fr", "it"]) {
    test(`AK1, AK2, AK3: optimization or strategy comparison marked: visible reason in ${lang}`, async ({ page }) => {
      const errors = await open(page);
      await page.evaluate(l => I18n.use(l), lang);
      await page.evaluate(() => openRuns());
      await expect(page.locator("#results")).toBeVisible();
      await mark(page, 2, 1); // two optimization results (also strategy comparisons) and one simulation
      await expect(page.locator('button[data-action="runs-compare"]')).toBeDisabled();
      const why = page.locator("#resultsTabs .cmpwhy");
      await expect(why).toBeVisible();
      await expect(why).toContainText(TEXT[lang]);
      await expect(why).toContainText("2");
      // no mark that blocks: no text
      await mark(page, 0, 2);
      await expect(page.locator("#resultsTabs .cmpwhy")).toHaveCount(0);
      await expect(page.locator('button[data-action="runs-compare"]')).toBeEnabled();
      await noErrors(page, errors);
    });
  }
});
