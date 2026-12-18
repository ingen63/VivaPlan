// #472: «In Planung übernehmen» asks first and lists the changes; cancel changes nothing; undo takes it back.
const { test, expect } = require("@playwright/test");
const { open, noErrors } = require("./helpers");

test.describe("Adopting an optimized strategy asks first (#472)", () => {
  /** A synthetic optimization result with one outcome: fixed rate 3.5 %, stock share 40 %. */
  async function withResult(page) {
    await page.evaluate(() => {
      state.withdrawal.strategy = "standard";
      window.renderSection = () => {}; // the synthetic result has no request to draw
      const patch = { withdrawal: { strategy: "fixed_rate", fixedRate: { rate: 0.035 } }, wealth: { stockShare: { mode: "const", value: 0.4 }, reserveMonths: state.wealth.reserveMonths } };
      lastOpt = { planJson: optKey(), report: { compare: false, outcomes: [{ patch, strategy: { code: "fixed_rate", text: "Fixe Rate", params: {} } }] } };
    });
  }
  const apply = page => page.evaluate(() => ACTIONS["opt-apply"]({ i: "0" }));

  test("AK1: a confirmation lists the changes in the words of the app, before anything changes", async ({ page }) => {
    const errors = await open(page);
    await withResult(page);
    await page.evaluate(() => { window.__p = ACTIONS["opt-apply"]({ i: "0" }); });
    await expect(page.locator("#askTitle")).toHaveText("In Planung übernehmen");
    await expect(page.locator("#askText")).toContainText("Strategie: Standard → Fixe Rate");
    await expect(page.locator("#askText")).toContainText("→");
    expect(await page.evaluate(() => state.withdrawal.strategy)).toBe("standard");
    await page.locator('#ask button[value="ok"]').click();
    await page.evaluate(() => window.__p);
    expect(await page.evaluate(() => state.withdrawal.strategy)).toBe("fixed_rate");
    await noErrors(page, errors);
  });

  test("AK2: «Abbrechen» changes nothing and sets no mark «ungespeichert»", async ({ page }) => {
    const errors = await open(page);
    await withResult(page);
    const before = await page.evaluate(() => JSON.stringify(state));
    await page.evaluate(() => { window.__p = ACTIONS["opt-apply"]({ i: "0" }); });
    await expect(page.locator("#ask")).toBeVisible();
    await page.locator('#ask button[value="cancel"]').click();
    await page.evaluate(() => window.__p);
    expect(await page.evaluate(() => JSON.stringify(state))).toBe(before);
    await expect(page.locator("#dirty")).toHaveText("");
    await noErrors(page, errors);
  });

  test("AK3: «Übernehmen» can be undone", async ({ page }) => { // check-english: allow (UI text)
    const errors = await open(page);
    await withResult(page);
    await page.evaluate(() => { window.__p = ACTIONS["opt-apply"]({ i: "0" }); });
    await page.locator('#ask button[value="ok"]').click();
    await page.evaluate(() => window.__p);
    expect(await page.evaluate(() => state.withdrawal.strategy)).toBe("fixed_rate");
    await page.evaluate(() => History.undo());
    expect(await page.evaluate(() => state.withdrawal.strategy)).toBe("standard");
    await noErrors(page, errors);
  });
});
