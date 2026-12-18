// #475: in the section «Steuern» the label «ab Simulationsstart» of a place of residence does not touch the label «Gemeinde».
const { test, expect } = require("@playwright/test");
const { open, noErrors } = require("./helpers");

test.describe("Place of residence: no overlap of «ab …» and «Gemeinde» (#475)", () => { // check-english: allow (UI text)
  for (const width of [1100, 1440]) for (const lang of ["de", "en", "fr", "it"]) {
    test(`AK1, AK2: ${lang}, window width ${width}`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      const errors = await open(page, "taxes");
      await page.evaluate(async l => { await I18n.use(l); state.taxes.mode = "location"; goto("taxes"); }, lang);
      await expect(page.locator(".locrow .row")).toBeVisible();
      const m = await page.evaluate(() => {
        const rect = e => { const b = e.getBoundingClientRect(); return { l: b.left, t: b.top, r: b.right, b: b.bottom }; };
        /** Rectangles of the text lines of an element (also text that runs over the box). */
        const lines = e => { const g = document.createRange(); g.selectNodeContents(e); return [...g.getClientRects()].map(b => ({ l: b.left, t: b.top, r: b.right, b: b.bottom })); };
        const row = document.querySelector(".locrow .row"), label = document.querySelector(".locrow .grid3 label");
        const upper = [...row.querySelectorAll("*")].flatMap(lines).concat(lines(row));
        const lower = [rect(label), ...lines(label.querySelector("span"))];
        const hit = (a, b) => a.l < b.r && b.l < a.r && a.t < b.b && b.t < a.b;
        const ab = row.querySelector(".ab");
        return { overlap: upper.some(a => lower.some(b => hit(a, b))), abOverflow: ab.scrollWidth > ab.clientWidth, gap: rect(label).t - rect(row).b };
      });
      expect(m.overlap).toBe(false);
      expect(m.abOverflow).toBe(false);
      expect(m.gap).toBeGreaterThan(0);
      await noErrors(page, errors);
    });
  }
});
