// #470: texts composed at run time (preview of the pillar 3a, source of the tax data) have no German words in en, fr, it.
const { test, expect } = require("@playwright/test");
const { open, noErrors } = require("./helpers");

const GERMAN = /Säule|Steuer|Auszahlung|Hypothek|Gemeinde|Verordnung/;

test.describe("No German remainders in en, fr, it (#470)", () => {
  for (const lang of ["en", "fr", "it"]) {
    test(`AK1, AK2: pillar 3a preview and tax source in ${lang}, language switched while the section is open`, async ({ page }) => {
      const errors = await open(page, "pillar3a");
      // plan with a payout and a rest paid into the mortgage, so that the preview shows every part of the line
      await page.evaluate(() => {
        const p = state.household.persons[0];
        state.pillar3a = [{ person: p.id, balance: 100000, rate: 0, contribution: 0, use: "wealth", payouts: [{ kind: "age", years: 62, amount: 20000, use: "wealth" }] }];
        markDirty(); goto("pillar3a"); requestPreview();
      });
      await expect(page.locator("html")).toHaveAttribute("data-preview", "idle");
      await page.evaluate(l => I18n.use(l), lang);
      const previewHints = async () => (await page.locator("#main .card .hint").allTextContents()).filter(t => /^\S+ \d{2}\.\d{4}: /.test(t.trim()));
      // the preview is computed again in the new language (the old texts are replaced, not shown until the next edit)
      await expect.poll(async () => (await previewHints()).join("|")).not.toMatch(GERMAN);
      const preview = await previewHints();
      expect(preview.length).toBeGreaterThan(0);
      for (const t of preview) expect(t).not.toMatch(GERMAN);
      await page.evaluate(() => { state.taxes.mode = "location"; goto("taxes"); });
      const src = page.locator("#tax-source");
      await expect(src).toBeVisible();
      expect(await src.textContent()).not.toMatch(GERMAN);
      await noErrors(page, errors);
    });
  }
});
