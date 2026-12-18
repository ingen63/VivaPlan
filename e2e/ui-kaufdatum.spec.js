// #471: the date of purchase of a new owned property is an empty field with a placeholder, not «—».
const { test, expect } = require("@playwright/test");
const { open, field, noErrors } = require("./helpers");

test.describe("Date of purchase of a new property (#471)", () => {
  async function newOwned(page) {
    await page.evaluate(() => { goto("realestate"); document.querySelector('[data-action="prop-add"]').click(); });
    const i = await page.evaluate(() => state.realestate.properties.length - 1);
    await page.evaluate(i => { state.realestate.properties[i].status = "owned"; renderSection(); }, i);
    return i;
  }

  test("AK1: empty field with placeholder; typing 06.2010 gives 06.2010", async ({ page }) => {
    const errors = await open(page);
    const i = await newOwned(page);
    const f = field(page, `realestate.properties.${i}.bought`);
    await expect(f).toHaveValue("");
    await expect(f).toHaveAttribute("placeholder", "MM.JJJJ");
    await f.fill("06.2010"); await f.blur();
    await expect(f).toHaveValue("06.2010");
    expect(await page.evaluate(i => state.realestate.properties[i].bought, i)).toBe("2010-06");
    await noErrors(page, errors);
  });

  test("AK2: empty is «no date», not invalid, and stays empty after saving and opening", async ({ page }) => {
    const errors = await open(page);
    const i = await newOwned(page);
    const f = field(page, `realestate.properties.${i}.bought`);
    await f.fill("06.2010"); await f.blur();
    await f.fill(""); await f.blur();
    await expect(f).not.toHaveClass(/invalid/);
    expect(await page.evaluate(i => state.realestate.properties[i].bought ?? null, i)).toBeNull();
    // saved and opened again: the file has no date, the field stays empty
    const plan = await page.evaluate(() => JSON.parse(JSON.stringify(planForFile(state))));
    await page.evaluate(async plan => { await adopt(plan); renderSection(); }, plan);
    await page.evaluate(i => { goto("realestate"); }, i);
    await expect(field(page, `realestate.properties.${i}.bought`)).toHaveValue("");
    await noErrors(page, errors);
  });

  test("AK3: an existing plan with a date opens unchanged", async ({ page }) => {
    const errors = await open(page);
    const i = await newOwned(page);
    await page.evaluate(i => { state.realestate.properties[i].bought = "2015-06"; renderSection(); }, i);
    await expect(field(page, `realestate.properties.${i}.bought`)).toHaveValue("06.2015");
    await noErrors(page, errors);
  });
});
