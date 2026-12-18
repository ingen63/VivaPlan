// #477: tab «Parameter»: every milestone has a name; limits read the same for every strategy (0 → «0 %», missing → «keine»).
const { test, expect } = require("@playwright/test");
const { open, noErrors } = require("./helpers");

test.describe("Parameters of a result: names and limits (#477)", () => {
  test("AK1: a milestone without a name gets a replacement name", async ({ page }) => {
    const errors = await open(page);
    const rows = await page.evaluate(() => {
      const plan = JSON.parse(JSON.stringify(state));
      plan.milestones.push({ id: "msx1", name: "", kind: "date", date: "2040-01" }, { id: "msx2", kind: "date", date: "2041-01" }, { id: "msx3", name: "Reise", kind: "date", date: "2042-01" });
      return paramSections(plan).find(([t]) => t === tr("section.milestones"))[1];
    });
    for (const [k] of rows) expect(k.trim()).not.toBe("");
    const n = rows.length;
    expect(rows.slice(-3).map(r => r[0])).toEqual([`Meilenstein ${n - 2}`, `Meilenstein ${n - 1}`, "Reise"]);
    await noErrors(page, errors);
  });

  const strategies = [
    ["guardrails", p => { p.withdrawal.strategy = "guardrails"; }],
    ["three_buckets (with guardrails)", p => { p.withdrawal.strategy = "three_buckets"; p.withdrawal.buckets.spending = "guardrails"; }],
    ["fixed_rate", p => { p.withdrawal.strategy = "fixed_rate"; }],
    ["vpw", p => { p.withdrawal.strategy = "vpw"; }],
    ["endowment", p => { p.withdrawal.strategy = "endowment"; }],
    ["custom", p => { p.withdrawal.strategy = "custom"; }],
  ];
  for (const [name, set] of strategies) {
    test(`AK2: ${name}: 0 is «0 %», missing is «keine», a value is shown`, async ({ page }) => { // check-english: allow (UI text)
      const errors = await open(page);
      const rows = await page.evaluate(([setSrc]) => {
        const plan = JSON.parse(JSON.stringify(state)); eval(`(${setSrc})`)(plan);
        const get = () => Object.fromEntries(stratParams(plan).filter(([k]) => [tr("limits.lower"), tr("limits.upper")].includes(k)));
        plan.withdrawal.floor = 0; plan.withdrawal.ceiling = undefined; const a = get();
        plan.withdrawal.floor = 0.8; plan.withdrawal.ceiling = 0; const b = get();
        plan.withdrawal.floor = undefined; plan.withdrawal.ceiling = 1.25; const c = get();
        return { a, b, c };
      }, [set.toString()]);
      expect(rows.a).toEqual({ Untergrenze: "0 %", Obergrenze: "keine" });
      expect(rows.b).toEqual({ Untergrenze: "80 %", Obergrenze: "0 %" });
      expect(rows.c).toEqual({ Untergrenze: "keine", Obergrenze: "125 %" });
      await noErrors(page, errors);
    });
  }
});
