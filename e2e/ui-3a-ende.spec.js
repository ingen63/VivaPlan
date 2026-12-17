// User interface tests of VivaPlan in the browser: the editor of the pillar 3a shows the months the engine computes.
const { test, expect } = require("@playwright/test");
const fs = require("fs");
const path = require("path");
const { open, noErrors, previewIdle } = require("./helpers");

test.describe("Pillar 3a: editor and computation with the reference age (#467)", () => {
  // Invented example: person 1 born 06.1980 (reference age 06.2045, earliest payout 06.2040), person 2 born 03.1982
  // (reference age 03.2047, earliest payout 03.2042); both retire at 64, balance 100'000 each, interest 0.
  const setup = (page, { ahv1, ahv2, incomeUntil }) => page.evaluate(({ ahv1, ahv2, incomeUntil }) => {
    if (state.household.persons.length < 2) ACTIONS["partner-add"]();
    const [p1, p2] = state.household.persons, ms = id => state.milestones.find(m => m.id === id);
    p1.birth = "1980-06"; p2.birth = "1982-03";
    Object.assign(ms("ahv"), { kind: "age", person: p1.id, years: ahv1 });
    Object.assign(ms("retire"), { kind: "age", person: p1.id, years: 64 });
    Object.assign(ms("ahv2"), { kind: "age", person: p2.id, years: ahv2 });
    Object.assign(ms("retire2"), { kind: "age", person: p2.id, years: 64 });
    // incomeUntil: person 1 keeps earned income after retiring, up to the month before this one
    state.flows.income = incomeUntil ? { mode: "timed", rows: [{ from: "start", value: 6000 }, { from: incomeUntil, value: 0 }] } : { mode: "const", value: 6000 };
    state.flows.incomeEndsAtRetirement = !incomeUntil;
    state.partner.income = { mode: "const", value: 4000 }; state.partner.incomeEndsAtRetirement = true;
    state.realestate.properties.forEach(x => x.mortgage?.tranches?.forEach(t => t.periods.forEach(d => { d.amortMode = "direct"; })));
    state.pillar3a = [p1, p2].map(p => ({ person: p.id, balance: 100000, rate: 0, contribution: 0, use: "wealth", payouts: [] }));
    markDirty(); goto("pillar3a"); requestPreview();
  }, { ahv1, ahv2, incomeUntil });
  const card = (page, i) => page.locator("#main .card").nth(i);
  /** End of the pillar 3a and month of the remainder per person, as the engine computes them. */
  const engine = page => page.evaluate(() => state.pillar3a.map(a => {
    const v = lastSim?.p3aView?.find(x => x.person === a.person);
    return v ? { end: ymShow(v.end), rest: v.rest ? ymShow(v.rest.month) : null } : null;
  }));
  /** Checks the editor of one person against the months of the computation. */
  const editorShows = async (page, i, earliest, end) => {
    const c = card(page, i);
    await expect(c).toContainText(`Auszahlungen frühestens 5 Jahre vor dem Referenzalter (ab ${earliest})`);
    await expect(c).toContainText(`Der Rest wird spätestens am Ende der Säule 3a ausbezahlt (${end})`);
    await expect(c).toContainText(`Rest am Ende der Säule 3a (${end})`);
    await expect(c).toContainText(`Guthaben, das am Ende der Säule 3a (${end}) ausbezahlt wird:`);
  };
  const cases = [
    { name: "AHV of person 1 deferred to 67, of person 2 brought forward to 63", ahv1: 67, ahv2: 63, ends: ["06.2045", "03.2047"] },
    { name: "AHV of person 1 brought forward to 63, of person 2 deferred to 67", ahv1: 63, ahv2: 67, ends: ["06.2045", "03.2047"] },
    { name: "person 1 with earned income until 12.2046", ahv1: 65, ahv2: 65, incomeUntil: "2047-01", ends: ["01.2047", "03.2047"] },
  ];
  for (const c of cases) {
    test(`AK3: editor shows the months of the computation: ${c.name}`, async ({ page }) => {
      const errors = await open(page);
      await setup(page, c);
      await expect.poll(() => engine(page)).toEqual(c.ends.map(e => ({ end: e, rest: e })));
      await previewIdle(page);
      await page.evaluate(() => renderSection());
      await editorShows(page, 0, "06.2040", c.ends[0]);
      await editorShows(page, 1, "03.2042", c.ends[1]);
      await expect(page.locator("#main")).not.toContainText("AHV-Bezug");
      // the event of the computation is in the month the editor names
      const events = await page.evaluate(() => (lastSim?.p3a || []).map(e => `${ymShow(i2ym(e.m))} ${e.text}`).join("\n"));
      for (const e of c.ends) expect(events).toMatch(new RegExp(`^${e.replace(".", "\\.")} Säule 3a \\([^)]+\\): Auszahlung des Rests am Ende der Säule 3a`, "m"));
      expect(events.match(/Auszahlung des Rests/g)).toHaveLength(2);
      await noErrors(page, errors);
    });
  }

  test("AK3: the add-payout button and tranches start 5 years before the reference age and end at the end of the pillar 3a", async ({ page }) => {
    const errors = await open(page);
    await setup(page, { ahv1: 67, ahv2: 63 });
    await previewIdle(page);
    await page.evaluate(() => renderSection());
    await card(page, 1).locator('[data-action="p3a-payout-add"]').click();
    expect(await page.evaluate(() => state.pillar3a[1].payouts[0].date)).toBe("2042-03");
    await card(page, 0).locator('input[data-path="pillar3a.0.tranches.enabled"]').check();
    expect(await page.evaluate(() => state.pillar3a[0].tranches)).toEqual({ enabled: true, fromAge: 60, count: 6 });
    await expect(card(page, 0).locator('[data-p3a="tranches"]')).toContainText("von 06.2040 bis 06.2045");
    await expect(card(page, 0).locator('[data-p3a="tranches"]')).toContainText("spätestens am Ende der Säule 3a (06.2045)");
    await noErrors(page, errors);
  });

  test("AK4: the texts of the pillar 3a name the reference age, not the AHV payout, in all four languages", () => {
    const keys = ["computed.pillar3aRest", "mortgage.indirectHint", "params.restAtEnd", "pillar3a.contributionHint", "pillar3a.contributionHintLarge",
      "pillar3a.intro", "pillar3a.payoutHint", "pillar3a.restAtEnd", "pillar3a.tranchesHint"];
    for (const lang of ["de", "en", "fr", "it"]) {
      const t = JSON.parse(fs.readFileSync(path.join(__dirname, "../crates/app/ui/i18n", `${lang}.json`), "utf8"));
      for (const k of keys) {
        expect(t[k], `${lang} ${k}`).toBeTruthy();
        expect(t[k], `${lang} ${k}`).not.toMatch(/AHV|AVS/);
      }
      expect(t["pillar3a.restAtAhv"], lang).toBeUndefined();
      // the field errors on the payouts of the pillar 3a (validate/pillar3a.rs) and every other text of the editor
      const more = Object.keys(t).filter(k => k.startsWith("pillar3a.") || k.startsWith("engine.pillar3a"));
      expect(more.length, lang).toBeGreaterThan(20);
      for (const k of more) expect(t[k], `${lang} ${k}`).not.toMatch(/AHV|AVS/);
    }
  });
});
