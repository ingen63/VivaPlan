// #486: the counters of errors and warnings in the navigation name their messages (tooltip) and lead to the field.
const { test, expect } = require("@playwright/test");
const { open, noErrors, previewIdle } = require("./helpers");

const SMALL = { width: 1000, height: 680 };
const badge = (page, sec) => page.locator(`#nav .badge[data-sec="${sec}"]`);
const tip = page => page.locator("#navTip");

/** Sets amounts of the plan (negative values are errors of the engine with a field) and draws the section again. */
const setWealth = (page, values) => page.evaluate(values => { Object.assign(state.wealth, values); markDirty(); renderSection(); }, values);

/**
 * Adds `n` warnings without a field to section `sec` of every preview: copies of the first real message with the text
 * of the engine (the plan has to have one, here a negative amount of cash).
 */
const extraWarnings = (page, sec, n) => page.evaluate(([sec, n]) => {
  const call = Engine.call;
  Engine.call = async (cmd, args) => {
    const r = await call.call(Engine, cmd, args);
    if (cmd === "preview" && r.issues?.length) {
      const base = r.issues[0];
      r.issues = [...r.issues, ...Array.from({ length: n }, () => ({ ...base, severity: "warning", section: sec, field: null }))];
    }
    return r;
  };
}, [sec, n]);

/** Tooltip lies completely inside the window. */
async function insideWindow(page) {
  const [box, vw, vh] = await Promise.all([tip(page).boundingBox(), page.evaluate(() => innerWidth), page.evaluate(() => innerHeight)]);
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.y).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(vw);
  expect(box.y + box.height).toBeLessThanOrEqual(vh);
}

test.describe("Messages at the counters of the navigation (#486)", () => {
  test("AK1: tooltip with at most five messages in the words of the preview, then the rest, keyboard and Esc", async ({ page }) => {
    const errors = await open(page);
    await extraWarnings(page, "returns", 7);
    await setWealth(page, { cash: -1000 });
    await previewIdle(page);
    await expect(badge(page, "returns")).toHaveText("7");
    // mouse: five lines and the rest
    await badge(page, "returns").hover();
    await expect(tip(page)).toBeVisible();
    await expect(tip(page).locator("li")).toHaveCount(5);
    await expect(tip(page).locator(".more")).toHaveText("… und 2 weitere");
    // in the words of the preview
    const preview = await page.locator('#val li[data-sec="returns"] > span:nth-child(2)').allTextContents();
    expect(preview).toHaveLength(7);
    expect(await tip(page).locator("li > span:nth-child(2)").allTextContents()).toEqual(preview.slice(0, 5));
    await expect(badge(page, "returns")).toHaveAttribute("aria-describedby", "navTip");
    await page.mouse.move(600, 400);
    await expect(tip(page)).toBeHidden();
    // keyboard: the counter is reached with Tab, Esc closes the tooltip and stays in the editor
    await page.locator("body").click({ position: { x: 5, y: 5 } });
    for (let i = 0; i < 40 && !(await badge(page, "wealth").evaluate(b => b === document.activeElement)); i++) await page.keyboard.press("Tab");
    await expect(badge(page, "wealth")).toBeFocused();
    await expect(tip(page)).toBeVisible();
    await expect(tip(page).locator("li")).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(tip(page)).toBeHidden();
    await expect(page.locator("#results")).toBeHidden();
    await expect(badge(page, "wealth")).toBeFocused();
    await noErrors(page, errors);
  });

  test("AK2: a click opens the section at the first affected field; without a field the preview with the messages opens", async ({ page }) => {
    await page.setViewportSize(SMALL);
    const errors = await open(page);
    await setWealth(page, { bonds: -500 });
    await page.evaluate(() => goto("general"));
    await previewIdle(page);
    await badge(page, "wealth").click();
    await expect(page.locator("#main h2").first()).toContainText("Vermögen & Anlage");
    await expect(page.locator('#main input[data-path="wealth.bonds"]')).toBeFocused();
    // message without a field: the folded preview (narrow window, help open) opens with the validation
    await setWealth(page, { bonds: 0 });
    await extraWarnings(page, "returns", 1);
    await setWealth(page, { cash: -1000 });
    await page.evaluate(() => goto("general"));
    await previewIdle(page);
    await page.evaluate(() => Help.show("start"));
    await expect(page.locator("#help")).toBeVisible();
    await expect(page.locator(".layout")).toHaveClass(/folded/);
    await badge(page, "returns").click();
    await expect(page.locator("#main h2").first()).toContainText("Simulation");
    await expect(page.locator(".layout")).not.toHaveClass(/folded/);
    await expect(page.locator("#help")).toBeHidden();
    await expect(page.locator('#val li[data-sec="returns"]').first()).toBeInViewport();
    await noErrors(page, errors);
  });

  test("AK3: counter and tooltip follow every input; the tooltip stays inside the window at 1000 × 680", async ({ page }) => {
    await page.setViewportSize(SMALL);
    const errors = await open(page);
    await page.evaluate(() => goto("wealth"));
    const input = path => page.locator(`#main input[data-path="${path}"]`);
    await input("wealth.cash").fill("-1000");
    await input("wealth.cash").press("Tab");
    await previewIdle(page);
    await expect(badge(page, "wealth")).toHaveText("1");
    await badge(page, "wealth").hover();
    await expect(tip(page).locator("li")).toHaveCount(1);
    await insideWindow(page);
    // a second error while the tooltip is open: counter and tooltip follow
    await setWealth(page, { bonds: -500 });
    await previewIdle(page);
    await expect(badge(page, "wealth")).toHaveText("2");
    await expect(tip(page).locator("li")).toHaveCount(2);
    await insideWindow(page);
    // all errors removed: counter and tooltip disappear
    await setWealth(page, { bonds: 0, cash: 0 });
    await previewIdle(page);
    await expect(badge(page, "wealth")).toHaveCount(0);
    await expect(tip(page)).toBeHidden();
    // the last section at the bottom of the window: the tooltip is moved up, not cut off
    const last = await page.evaluate(() => SECTIONS[SECTIONS.length - 1].id);
    await extraWarnings(page, last, 7);
    await setWealth(page, { cash: -1000 });
    await previewIdle(page);
    await badge(page, last).hover();
    await expect(tip(page).locator("li")).toHaveCount(5);
    await insideWindow(page);
    await noErrors(page, errors);
  });
});
