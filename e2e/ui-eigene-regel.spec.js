// #328: The own rule of the withdrawal (#323) in the app: the editor shows it read-only, its events appear with the month.
const { test, expect } = require("@playwright/test");
const { open, noErrors, nav } = require("./helpers");

/** An own rule (invented values): at least 80 % of the planned spending, otherwise 4 % of the liquid wealth. */
const RULE = {
  params: { rate: 0.04, least: 0.8 },
  budget: { max: [{ mul: ["$least", "planned"] }, { mul: ["$rate", "liquid"] }] },
  memory: { add: ["memory", 1] }
};

test.describe("Own rule in the app (#328)", () => {
  test("AK1: the editor shows the trees as formulas and the parameters as a read-only table; selectable only with a rule", async ({ page }) => {
    const errors = await open(page);
    await nav(page, "Entnahmestrategie");
    const choice = page.locator(".choices .choice").nth(6);
    await expect(choice.locator("b")).toContainText("Eigene Regel");
    await expect(choice).toHaveClass(/\boff\b/);
    await expect(choice).not.toHaveAttribute("data-action", "set");
    await page.evaluate(rule => { state.withdrawal.custom = rule; state.withdrawal.strategy = "custom"; renderSection(); }, RULE);
    await expect(choice).toHaveClass(/\bon\b/);
    await expect(choice).toHaveAttribute("data-action", "set");
    const card = page.locator("#custom-rule");
    await expect(card.locator('code[data-path="withdrawal.custom.budget"]')).toHaveText("max($least × planned, $rate × liquid)");
    await expect(card.locator('code[data-path="withdrawal.custom.memory"]')).toHaveText("memory + 1");
    const rows = await card.locator("table tr").allInnerTexts();
    expect(rows.map(r => r.split("\t").map(c => c.trim()))).toEqual([["Parameter", "Wert"], ["$rate", "0.04"], ["$least", "0.8"]]);
    // read-only: no input in the card
    await expect(card.locator("input, select, textarea, button")).toHaveCount(0);
    await expect(card).toContainText("über die angebundene KI oder in der Projektdatei");
    // the limits of the living costs apply as with the other strategies with a withdrawal rate
    await expect(page.locator('input[data-path="withdrawal.floor"]')).toBeVisible();
    const formulas = await page.evaluate(() => [
      exprText({ mul: [{ add: [1, 2] }, 3] }),
      exprText({ sub: ["a", { sub: ["b", "c"] }] }),
      exprText({ if: [{ and: [{ gt: ["drawdown", 0.2] }, { not: [{ lt: ["age", 70] }] }] }, { neg: [{ pow: ["x", 2] }] }, { abs: ["y"] }] }),
      exprText({ div: [1500, -2] }),
      exprText({ or: [{ clamp: ["$a", 0, 1] }, { min: ["b", "c", "d"] }] })
    ]);
    expect(formulas).toEqual([
      "(1 + 2) × 3",
      "a − (b − c)",
      "wenn(drawdown > 0.2 und nicht (age < 70), −x ^ 2, |y|)",
      `${(1500).toLocaleString("de-CH")} ÷ (-2)`,
      "clamp($a, 0, 1) oder min(b, c, d)"
    ]);
    await noErrors(page, errors);
  });

  test("AK3: a result of the own rule that is not a finite number appears with its month in the events", async ({ page }) => {
    const errors = await open(page);
    const out = await page.evaluate(async () => {
      state.returns.source = "fixed"; state.scenarios.sweeps = [];
      state.withdrawal.strategy = "custom";
      // liquid / 0: infinite at every computation
      state.withdrawal.custom = { budget: { div: ["liquid", { sub: ["age", "age"] }] } };
      lastRun = await Engine.call("run_simulation", { plan: state, path: null });
      resultTab = "overview"; showResults(true); renderResults(lastRun);
      const card = [...document.querySelectorAll("#resultsBody .card")].find(c => c.querySelector("h3")?.textContent.startsWith("Ereignisse"));
      const events = lastRun.single.events.filter(e => e.code === "event_custom_not_finite");
      const items = [...(card?.querySelectorAll("li") ?? [])].filter(li => li.textContent.includes("Eigene Regel: Das Ergebnis ist keine endliche Zahl"));
      return { count: events.length, items: items.map(li => [...li.children].map(s => s.textContent)), expected: events.map(e => atAge(e.month)) };
    });
    expect(out.count).toBeGreaterThan(0);
    // one line per event, each with the month of the event (the time column as with the other events)
    expect(out.items.length).toBe(out.count);
    expect(out.items.map(i => i[0])).toEqual(out.expected);
    expect(out.expected[0]).toMatch(/\d{2}\.\d{4}|\d{4}/);
    await noErrors(page, errors);
  });
});
