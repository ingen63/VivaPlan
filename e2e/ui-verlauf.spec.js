// User interface tests of VivaPlan in the browser: switching the form of a course keeps its values.
const { test, expect } = require("@playwright/test");
const { open, noErrors, previewIdle } = require("./helpers");

test.describe("Switching the form of a course keeps its steps (#410)", () => {
  const p = "flows.spending";
  const form = (page, mode) => page.locator(`.series:has(svg[data-mini="${p}"]) button[data-action="series-mode"][data-path="${p}"][data-mode="${mode}"]`);
  const steps = { mode: "timed", rows: [{ from: "start", value: 1000 }, { from: "retire", value: 0 }] };
  const setSteps = (page, s) => page.evaluate(([p, s]) => { setP(p, s); renderSection(); }, [p, s]);
  const course = page => page.evaluate(p => getP(p), p);

  test("AK1: steps → factor → steps keeps every step with its point in time and value", async ({ page }) => {
    const errors = await open(page, "flows");
    await setSteps(page, steps);
    await form(page, "factor").click();
    expect(await course(page)).toEqual({ mode: "factor", base: 1000, factor: { mode: "timed", rows: [{ from: "start", value: 1 }, { from: "retire", value: 0 }] } });
    await form(page, "timed").click();
    expect(await course(page)).toEqual(steps);
    // The form shows both steps, the second one still at the milestone «Bezug PK»
    const rows = page.locator(`.series:has(svg[data-mini="${p}"]) .rows .row`);
    await expect(rows).toHaveCount(2);
    await expect(page.locator(`select[data-path="${p}.rows.1.from"]`)).toHaveValue("retire");
    await previewIdle(page);
    await noErrors(page, errors);
  });
  test("AK2: from a factor, straight line and table take over the support points of the course of factors times the base", async ({ page }) => {
    const errors = await open(page, "flows");
    const factor = { mode: "factor", base: 6000, factor: { mode: "table", interpolation: "step", points: [{ at: "start", value: 1 }, { age: 80, value: 0.8 }] } };
    await setSteps(page, factor);
    await form(page, "table").click();
    expect(await course(page)).toEqual({ mode: "table", interpolation: "step", points: [{ at: "start", value: 6000 }, { age: 80, value: 4800 }] });
    await setSteps(page, factor);
    await form(page, "linear").click();
    expect(await course(page)).toEqual({ mode: "linear", start: { at: "start", value: 6000 }, end: { age: 80, value: 4800 } });
    await setSteps(page, factor);
    await form(page, "timed").click();
    const r = await course(page);
    expect(r.rows.map(x => x.value)).toEqual([6000, 4800]);
    await previewIdle(page);
    await noErrors(page, errors);
  });

  test("AK3: with 0 at the simulation start the factor takes the first value other than 0 as base", async ({ page }) => {
    const errors = await open(page, "flows");
    const zero = { mode: "timed", rows: [{ from: "start", value: 0 }, { from: "retire", value: 1000 }] };
    await setSteps(page, zero);
    await form(page, "factor").click();
    expect(await course(page)).toEqual({ mode: "factor", base: 1000, factor: { mode: "timed", rows: [{ from: "start", value: 0 }, { from: "retire", value: 1 }] } });
    await form(page, "timed").click();
    expect(await course(page)).toEqual(zero);
    await previewIdle(page);
    await noErrors(page, errors);
  });
  test("AK4: negative values and only zeros come back, without an invalid number", async ({ page }) => {
    const errors = await open(page, "flows");
    const mixed = { mode: "timed", rows: [{ from: "start", value: -500 }, { from: "retire", value: 500 }] };
    await setSteps(page, mixed);
    await form(page, "factor").click();
    await form(page, "timed").click();
    expect(await course(page)).toEqual(mixed);
    const zeros = { mode: "timed", rows: [{ from: "start", value: 0 }, { from: "retire", value: 0 }] };
    await setSteps(page, zeros);
    await form(page, "factor").click();
    expect(await course(page)).toEqual({ mode: "factor", base: 0, factor: { mode: "const", value: 1 } });
    await form(page, "timed").click();
    expect(await course(page)).toEqual({ mode: "timed", rows: [{ from: "start", value: 0 }] });
    await previewIdle(page);
    await noErrors(page, errors);
  });

  test("AK5: the way back is exact, also for a factor that is not a round number", async ({ page }) => {
    const errors = await open(page, "flows");
    const third = { mode: "timed", rows: [{ from: "start", value: 3000 }, { from: "retire", value: 1000 }] };
    await setSteps(page, third);
    await form(page, "factor").click();
    await form(page, "timed").click();
    expect(await course(page)).toEqual(third);
    await noErrors(page, errors);
  });

  test("AK6: straight line, table and constant come back unchanged from a factor", async ({ page }) => {
    const errors = await open(page, "flows");
    for (const s of [
      { mode: "linear", start: { at: "start", value: 6000 }, end: { age: 80, value: 4800 } },
      { mode: "table", interpolation: "step", points: [{ at: "start", value: 6000 }, { age: 80, value: 4800 }] },
      { mode: "table", interpolation: "linear", points: [{ at: "start", value: 7000 }, { at: "retire", value: 6000 }, { age: 85, value: 5000 }] },
      { mode: "const", value: 6500 },
    ]) {
      await setSteps(page, s);
      await form(page, "factor").click();
      await form(page, s.mode).click();
      expect(await course(page)).toEqual(s);
    }
    await previewIdle(page);
    await noErrors(page, errors);
  });
});
