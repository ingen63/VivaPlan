// #485: retirement (end of employment) in «Haushalt & Projekt» and in the help.
const { test, expect } = require("@playwright/test");
const { open, noErrors, msRow } = require("./helpers");
const { textProblems } = require("./textfit");

const LANGUAGES = ["de", "en", "fr", "it"];
const SMALL = { width: 1000, height: 680 };
const line = page => page.locator("#main .retireline");

/** Sets the milestone of a person (index 0 or 1) as a date or an age and draws the section «Haushalt & Projekt» again. */
const setRetire = (page, i, ms) => page.evaluate(([i, ms]) => {
  const p = state.household.persons[i];
  const at = state.milestones.findIndex(m => m.id === (i ? "retire2" : "retire"));
  state.milestones[at] = { id: state.milestones[at].id, ...ms, person: p.id };
  markDirty(); goto("general");
}, [i, ms]);

test.describe("Retirement in the editor and in the help (#485)", () => {
  test("AK1: one line per person with month, age and a link to the milestone; a milestone after the end is named", async ({ page }) => {
    const errors = await open(page);
    await page.evaluate(() => { state.household.persons[0].birth = "1978-01"; goto("general"); });
    await setRetire(page, 0, { kind: "date", date: "2040-01" });
    await expect(line(page)).toHaveCount(1);
    await expect(line(page)).toContainText("Pensionierung (Erwerbsende): 01.2040, 62 Jahre");
    await expect(line(page)).not.toContainText("Simulationsende");
    // the link jumps to the milestone and highlights its row
    await line(page).locator("a", { hasText: "Meilenstein «Bezug Pensionskasse»" }).click();
    await expect(page.locator("#main h2")).toContainText("Meilensteine");
    await expect(await msRow(page, "retire")).toHaveClass(/flash/);
    // after the end of the simulation
    const end = await page.evaluate(() => ymShow(i2ym(endM())));
    await page.evaluate(() => { const e = state.milestones.find(m => m.id === "end"); Object.assign(e, { kind: "date", date: "2039-12" }); });
    await setRetire(page, 0, { kind: "date", date: "2040-01" });
    await expect(line(page)).toContainText("liegt nach dem Simulationsende (12.2039)");
    expect(end).not.toBe("12.2039");
    // switch «Erwerbseinkommen endet mit dem Bezug der Pensionskasse» off: the line says so
    await page.evaluate(() => { state.flows.incomeEndsAtRetirement = false; goto("general"); });
    await expect(line(page)).toContainText("das Erwerbseinkommen endet nicht damit");
    await noErrors(page, errors);
  });

  test("AK2: two persons show their own values; with one person exactly one line", async ({ page }) => {
    const errors = await open(page);
    await page.evaluate(() => { state.household.persons[0].birth = "1978-01"; goto("general"); });
    await expect(line(page)).toHaveCount(1);
    await page.locator('[data-action="partner-add"]').click();
    await page.evaluate(() => { state.household.persons[1].birth = "1970-07"; });
    await setRetire(page, 0, { kind: "date", date: "2040-01" });
    await setRetire(page, 1, { kind: "age", years: 64.5 });
    await expect(line(page)).toHaveCount(2);
    await expect(line(page).nth(0)).toContainText("01.2040, 62 Jahre");
    await expect(line(page).nth(1)).toContainText("01.2035, 64.5 Jahre");
    await expect(line(page).nth(1).locator("a")).toHaveText("Meilenstein «Bezug Pensionskasse Person 2» →");
    await line(page).nth(1).locator("a").click();
    await expect(await msRow(page, "retire2")).toHaveClass(/flash/);
    await noErrors(page, errors);
  });

  test("AK3: the help search finds the place about retirement in every language", async ({ page }) => {
    const errors = await open(page);
    const words = {
      de: ["aufhören", "Frühpensionierung", "Erwerbsende", "früher in Pension"],
      en: ["stop working", "early retirement", "end of employment", "retire earlier"],
      fr: ["arrêter de travailler", "retraite anticipée", "fin de l’activité lucrative", "partir plus tôt à la retraite"],
      it: ["smettere di lavorare", "pensionamento anticipato", "fine dell’attività lucrativa", "andare prima in pensione"],
    };
    const body = page.locator("#help:not([hidden]) #helpBody");
    for (const [lang, list] of Object.entries(words)) {
      await page.evaluate(l => { I18n.use(l); Help.show("toc"); }, lang);
      const title = await page.evaluate(() => tr("section.milestones"));
      for (const w of list) {
        await page.locator("#helpSearch").fill(w);
        await expect(body.locator(".hit b").first(), `${lang}: ${w}`).toHaveText(title);
      }
      await body.locator(".hit a").first().click();
      await expect(body).toContainText(await page.evaluate(() => tr("computed.retireLine", { ym: "", age: "" }).replace(/:.*$/s, "")));
    }
    await noErrors(page, errors);
  });

  for (const lang of LANGUAGES) {
    test(`AK4 ${lang}: the table of the milestones in the help fits into the narrow help column`, async ({ browser }) => {
      const context = await browser.newContext({ locale: `${lang}-CH`, viewport: SMALL });
      const page = await context.newPage();
      await page.goto("/#nobench");
      await page.waitForSelector("html[data-ready='1']");
      await page.evaluate(() => Help.show("s-milestones"));
      const hb = page.locator("#help:not([hidden]) .hb");
      await expect(hb.locator("table").first()).toBeVisible();
      const size = await hb.evaluate(el => ({ scroll: el.scrollWidth, client: el.clientWidth, table: el.querySelector("table").getBoundingClientRect().right, right: el.getBoundingClientRect().right }));
      expect(size.scroll, JSON.stringify(size)).toBeLessThanOrEqual(size.client);
      expect(size.table).toBeLessThanOrEqual(size.right);
      expect(await textProblems(page, "#help")).toEqual([]);
      await context.close();
    });

    test(`AK5 ${lang}: the line is not cut off at 1000 × 680, also with two persons`, async ({ browser }) => {
      const context = await browser.newContext({ locale: `${lang}-CH`, viewport: SMALL });
      const page = await context.newPage();
      const errors = [];
      page.on("pageerror", e => errors.push(e.message));
      await page.goto("/#partner/nobench");
      await page.waitForSelector("html[data-ready='1']");
      // the end one month before the retirement of person 1: both remarks in the line
      const end = await page.evaluate(() => {
        state.flows.incomeEndsAtRetirement = false;
        const date = i2ym(msMonth("retire") - 1);
        Object.assign(state.milestones.find(m => m.id === "end"), { kind: "date", date });
        goto("general");
        return ymShow(date);
      });
      await expect(page.locator("#main .retireline")).toHaveCount(2);
      for (const key of ["computed.retireAfterEnd", "computed.retireIncomeGoesOn"]) {
        const piece = await page.evaluate(([k, end]) => tr(k, { end }).replace(/^ · /, ""), [key, end]);
        await expect(page.locator("#main .retireline").first()).toContainText(piece);
      }
      expect(await textProblems(page, "#main")).toEqual([]);
      expect(errors).toEqual([]);
      await context.close();
    });
  }
});
