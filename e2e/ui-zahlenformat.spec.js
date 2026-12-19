// #483: Swiss number format and translation remainders in the help and the user interface.
const { test, expect } = require("@playwright/test");
const { open, noErrors } = require("./helpers");

const NAMES = {
  de: "Aktien Welt (JST), Obligationen Eidgenossenschaft kurzfristig",
  en: "Stocks World (JST), bonds Swiss Confederation short-term",
  fr: "Actions Monde (JST), obligations Confédération court terme",
  it: "Azioni Mondo (JST), obbligazioni Confederazione a breve termine",
};

test.describe("Swiss number format and translation remainders (#483)", () => {
  test("AK3: the list of results shows the index names of the time series in the current language", async ({ page }) => {
    const errors = await open(page);
    // computed in German: the entry keeps the name as message of the engine
    await page.evaluate(async () => {
      state.returns.source = "bootstrap";
      Object.assign(state.returns.bootstrap, { paths: 200, seed: 42 });
      await refreshSeriesInfo();
      await runSimulation("overview", { noConfirm: true });
    });
    const meta = await page.evaluate(async () => (await Runs.list())[0]);
    expect(meta.seriesName).toBe(NAMES.de);
    expect(meta.seriesTitle.code).toBe("investment_label");
    const list = page.locator("#runsTbl");
    for (const lang of ["en", "fr", "it", "de"]) {
      await page.evaluate(async l => { await I18n.use(l); await openRuns(); }, lang);
      await expect(list).toContainText(NAMES[lang]);
      for (const other of Object.keys(NAMES).filter(x => x !== lang)) await expect(list).not.toContainText(NAMES[other]);
    }
    // older entries without the message keep their saved text
    expect(await page.evaluate(() => seriesText({ seriesName: "Welt (JST)" }))).toBe("Welt (JST)");
    await noErrors(page, errors);
  });

  test("AK4: the button for cancelling a job is called like the other cancel buttons in fr and it", async ({ page }) => {
    const errors = await open(page);
    const expected = { de: "Abbrechen", en: "Cancel", fr: "Annuler", it: "Annulla" };
    for (const [lang, text] of Object.entries(expected)) {
      await page.evaluate(l => I18n.use(l), lang);
      expect(await page.evaluate(() => tr("job.cancel"))).toBe(text);
      // the same key labels «Cancel» in the own dialogs
      await expect(page.locator('#ask button[value="cancel"]')).toHaveText(text);
    }
    await noErrors(page, errors);
  });

  test("AK6: the help search finds amounts in the Swiss format", async ({ page }) => {
    const errors = await open(page);
    const body = page.locator("#help:not([hidden]) #helpBody");
    for (const lang of ["de", "en", "fr", "it"]) {
      await page.evaluate(l => { I18n.use(l); Help.show("toc"); }, lang);
      await page.locator("#helpSearch").fill("7'258");
      await expect(body.locator(".hit").first()).toBeVisible();
      await expect(body).toContainText("7'258");
    }
    await noErrors(page, errors);
  });
});
