// #484: Pure information dialogs (about, shortcuts and the other ones listed in the issue) have a single button «OK»;
// questions keep their buttons.
const { test, expect } = require("@playwright/test");
const { open, noErrors } = require("./helpers");

const ok = page => page.locator('#ask button[value="ok"]');
const cancel = page => page.locator('#ask button[value="cancel"]');
const discard = page => page.locator('#ask button[value="discard"]');
const visibleButtons = page => page.locator("#ask .askbtns button:visible");
const snapshot = page => page.evaluate(() => JSON.stringify({ state, dirty }));

test.describe("Info dialogs with a single button «OK» (#484)", () => {
  test("AK1, AK3: about and shortcuts: only «OK» in four languages; Esc and Return close; the plan stays unchanged", async ({ page }) => {
    const errors = await open(page);
    const before = await snapshot(page);
    for (const lang of ["de", "en", "fr", "it"]) {
      await page.evaluate(l => I18n.use(l), lang);
      for (const [id, key] of [["about", "Escape"], ["help", "Enter"], ["about", "Enter"], ["help", "Escape"]]) {
        await page.evaluate(c => { command(c); }, id);
        await expect(page.locator("#ask")).toHaveAttribute("open", "");
        if (id === "about") await expect(page.locator("#aboutTbl")).toBeVisible();
        await expect(visibleButtons(page)).toHaveCount(1);
        await expect(ok(page)).toHaveText("OK");
        await expect(cancel(page)).toBeHidden();
        await expect(ok(page)).toBeFocused();
        await page.keyboard.press(key);
        await expect(page.locator("#ask")).not.toHaveAttribute("open", "");
      }
    }
    await page.evaluate(() => I18n.use("de"));
    expect(await snapshot(page)).toBe(before);
    await noErrors(page, errors);
  });

  test("AK2, AK3: the other info dialogs show only «OK»; the question when quitting keeps save, discard and cancel", async ({ page }) => {
    const errors = await open(page);
    for (const id of ["videos", "connectai"]) {
      await page.evaluate(c => { command(c); }, id);
      await expect(page.locator("#ask")).toHaveAttribute("open", "");
      await expect(visibleButtons(page)).toHaveCount(1);
      await expect(ok(page)).toHaveText("OK");
      await ok(page).click();
      await expect(page.locator("#ask")).not.toHaveAttribute("open", "");
    }
    // notices when opening a plan
    await page.evaluate(() => { window.__p = showNotes(["Hinweis zur Datei"]); });
    await expect(page.locator("#askTitle")).toHaveText(await page.evaluate(() => tr("notes.title")));
    await expect(visibleButtons(page)).toHaveCount(1);
    await page.keyboard.press("Enter");
    await expect(page.locator("#ask")).not.toHaveAttribute("open", "");
    await page.evaluate(() => window.__p);
    // question: quitting with unsaved changes after an info dialog still has its three buttons
    await page.evaluate(() => { markDirty(); window.__q = confirmQuit(); });
    await expect(page.locator("#askTitle")).toHaveText("Ungespeicherte Änderungen");
    await expect(ok(page)).toHaveText("Speichern");
    await expect(discard(page)).toHaveText("Verwerfen");
    await expect(cancel(page)).toHaveText("Abbrechen");
    await expect(visibleButtons(page)).toHaveCount(3);
    await cancel(page).click();
    await page.evaluate(() => window.__q);
    expect(await page.evaluate(() => dirty)).toBe(true);
    await noErrors(page, errors);
  });
});
