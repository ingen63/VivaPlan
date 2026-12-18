// #474: simulating and optimizing do not mark the file as «ungespeichert»; a real change does, undo back to the saved state clears it.
const { test, expect } = require("@playwright/test");
const { open, noErrors, setOpt } = require("./helpers");

test.describe("Mark «ungespeichert» (#474)", () => {
  /** The plan counts as saved (as after «Speichern»). */
  const saved = page => page.evaluate(() => { setFile(null); History.reset(); });

  test("AK1, AK3: a simulation does not change the mark", async ({ page }) => {
    const errors = await open(page);
    await page.evaluate(() => { state.returns.source = "fixed"; });
    await saved(page);
    await expect(page.locator("#dirty")).toHaveText("");
    await page.locator('button[data-action="run"]').click();
    await expect(page.locator("#results")).toBeVisible();
    await expect(page.locator("#dirty")).toHaveText("");
    expect(await page.evaluate(() => dirty)).toBe(false);
    await noErrors(page, errors);
  });

  test("AK1, AK3: an optimization (and a comparison) does not change the mark", async ({ page }) => {
    const errors = await open(page, "optimize/bootstrap/mem");
    await page.evaluate(() => { state.returns.bootstrap.paths = 300; });
    await setOpt(page, { goal: "consumption", strategies: ["fixed_rate", "standard"], paths: 200, checkPaths: 300, samples: 2 });
    await saved(page);
    for (const action of ["opt-run", "opt-compare"]) {
      const before = await page.evaluate(() => +document.documentElement.dataset.saved || 0);
      await page.locator(`button[data-action="${action}"]`).click();
      await page.waitForFunction(n => (+document.documentElement.dataset.saved || 0) > n && !optBusy, before, { timeout: 120_000 });
      await expect(page.locator("#dirty")).toHaveText("");
      expect(await page.evaluate(() => dirty)).toBe(false);
    }
    await noErrors(page, errors);
  });

  test("AK2: a real change sets the mark; undo back to the saved state clears it", async ({ page }) => {
    const errors = await open(page);
    await saved(page);
    await page.evaluate(() => { setP("household.persons.0.name", "Geändert"); markDirty(); History.commit(); });
    await expect(page.locator("#dirty")).toHaveText("● ungespeichert");
    await page.evaluate(() => History.undo());
    await expect(page.locator("#dirty")).toHaveText("");
    expect(await page.evaluate(() => dirty)).toBe(false);
    await page.evaluate(() => History.redo());
    await expect(page.locator("#dirty")).toHaveText("● ungespeichert");
    await noErrors(page, errors);
  });
});
