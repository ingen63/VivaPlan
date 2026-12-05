// User interface tests of VivaPlan: CSV export of the yearly values (#108). In the browser the file comes as a download;
// in the desktop app (stand-in for Tauri) through the command `save_csv`.
const { test, expect } = require("@playwright/test");
const fs = require("fs");
const { open, noErrors } = require("./helpers");

const BOM = "﻿";
/** Downloads the CSV of the yearly values shown; returns file name and text (with BOM). */
async function download(page) {
  const [dl] = await Promise.all([page.waitForEvent("download"), page.locator('button[data-action="year-csv"]').click()]);
  return { name: dl.suggestedFilename(), text: fs.readFileSync(await dl.path(), "utf8") };
}
/** CSV text → comment lines, header and rows (fields split at «;», no quoted fields in these plans). */
function parse(text) {
  const lines = text.replace(BOM, "").split("\r\n").filter(Boolean);
  const comments = lines.filter(l => l.startsWith("# "));
  const [head, ...rows] = lines.filter(l => !l.startsWith("# ")).map(l => l.split(";"));
  return { comments, head, rows };
}
/** Header and cells of the table as shown, cell texts normalized to the CSV form (no thousands separator, no « %», no
 *  marker of the partial year). */
const tableOf = page => page.evaluate(() => {
  const t = document.querySelector("#resultsBody table.yt");
  // #418/AK2: header text from the DOM (<br> as a space) instead of innerHTML and a regular expression
  const text = th => { const c = th.cloneNode(true); c.querySelectorAll("br").forEach(br => br.replaceWith(" ")); return c.textContent.trim(); };
  const norm = s => s.replace(/[▸▾*]/g, "").replace(/[’']/g, "").replace(/\s*%$/, "").trim();
  const rows = [...t.querySelectorAll("tr")].filter(r => r.querySelector("td") && !r.classList.contains("bk"));
  return { head: [...t.querySelectorAll("tr:first-child th")].map(text), rows: rows.map(r => [...r.querySelectorAll("td")].map(td => norm(td.textContent))) };
});
/** AK3: every column of the table has the same values in the CSV (rates and inflation with the suffix « (%)»). */
function sameAsTable(csv, table) {
  expect(csv.rows.length).toBe(table.rows.length);
  table.head.forEach((h, i) => {
    const j = csv.head.findIndex(c => c === h || c === `${h} (%)`);
    expect(j, `Spalte ${h}`).toBeGreaterThanOrEqual(0);
    table.rows.forEach((r, k) => expect(csv.rows[k][j], `${h}, Zeile ${k + 1}`).toBe(r[i]));
  });
}

test.describe("CSV export of the yearly values (#108)", () => {
  test("AK1 AK2 AK3 AK4 AK5: button, file name, all columns including the hidden taxes, values as in the table, format for Excel", async ({ page }) => {
    const errors = await open(page, "results/table/nosweep/nominal");
    await page.getByRole("button", { name: "Jahreswerte" }).click();
    await expect(page.locator("#resultsBody table.yt th.tx")).toHaveCount(0); // tax columns hidden
    await expect(page.locator('button[data-action="year-csv"]')).toHaveText("Als CSV speichern…");
    const { name, text } = await download(page);
    expect(name).toMatch(/ – Jahreswerte Einzellauf\.csv$/);
    // AK4: UTF-8 with BOM, semicolon, no thousands separator, decimal point
    expect(text.startsWith(BOM)).toBe(true);
    expect(text).not.toMatch(/\d['’]\d/);
    const csv = parse(text);
    // AK5: plan, run, view and currency as comment lines before the column line
    expect(csv.comments.map(c => c.split(":")[0])).toEqual(["# Planung", "# Lauf", "# Sicht", "# Währung"]);
    expect(csv.comments[1]).toContain("Einzellauf");
    expect(csv.comments[2]).toBe("# Sicht: nominal");
    expect(csv.comments[3]).toBe("# Währung: CHF");
    // AK2: all columns of the table and the tax columns, even though they are hidden
    for (const c of ["Jahr", "Alter", "Liquid", "Immobilien", "Vorsorge", "Total", "Ausgaben total", "Entnahme", "Einkommen total", "Entnahmerate (%)", "Abweichung vom Plan", "Inflation pro Jahr (%)"])
      expect(csv.head, c).toContain(c);
    const taxHeads = await page.evaluate(() => ["taxIncome", "taxWealth", "taxLumpsum", "taxProperty", "taxTotal"].map(k => tr(`yearTable.${k}`).replace(/<br\s*\/?>/gi, " ")));
    for (const c of taxHeads) expect(csv.head, c).toContain(c);
    // AK4: partial years in their own column instead of a star; a year per row, as the table
    const part = csv.head.indexOf("Teiljahr (Monate)");
    expect(part).toBe(1);
    expect(csv.rows.some(r => r[part] !== "")).toBe(true);
    expect(csv.rows.every(r => r[0].match(/^\d{4}$/))).toBe(true);
    expect(csv.rows.some(r => r[csv.head.indexOf("Entnahmerate (%)")].match(/^\d+\.\d$/))).toBe(true);
    // AK3: the same values as the table, also with the tax columns shown (taxes rounded to 100 francs)
    sameAsTable(csv, await tableOf(page));
    await page.locator('button[data-action="tax-cols"]').click();
    await expect(page.locator("#resultsBody table.yt th.tx").first()).toBeVisible();
    const shown = await download(page);
    expect(parse(shown.text).head).toEqual(csv.head);
    sameAsTable(parse(shown.text), await tableOf(page));
    await noErrors(page, errors);
  });

  test("AK6: in the view «today's purchasing power» the file has the real values, in «nominal» the nominal ones", async ({ page }) => {
    const errors = await open(page, "results/table/nosweep/nominal");
    await page.getByRole("button", { name: "Jahreswerte" }).click();
    const nominal = parse((await download(page)).text);
    sameAsTable(nominal, await tableOf(page));
    await page.locator('button[data-action="real"][data-v="1"]').click();
    const real = parse((await download(page)).text);
    sameAsTable(real, await tableOf(page));
    expect(real.comments[2]).toMatch(/^# Sicht: in heutiger Kaufkraft \(Preise \d{2}\.\d{4}\)$/);
    const total = nominal.head.indexOf("Total");
    const last = nominal.rows.length - 1;
    expect(Number(real.rows[last][total])).toBeLessThan(Number(nominal.rows[last][total])); // inflation over the years
    expect(real.rows[0][0]).toBe(nominal.rows[0][0]);
    await noErrors(page, errors);
  });

  test("AK1: with many runs the file name and the header name the percentile shown", async ({ page }) => {
    const errors = await open(page, "results/bootstrap/table/nosweep");
    await page.getByRole("button", { name: "Jahreswerte" }).click();
    const { name, text } = await download(page);
    expect(name).toMatch(/ – Jahreswerte 50\. Perzentil\.csv$/);
    const csv = parse(text);
    expect(csv.comments[1]).toContain("50. Perzentil");
    expect(csv.head).not.toContain("3-Topf"); // AK: the 3-pot derivation is not part of the export
    sameAsTable(csv, await tableOf(page));
    await noErrors(page, errors);
  });

  test("AK7: in the desktop app the dialog suggests the name; cancelling shows nothing, a write error shows its reason", async ({ page }) => {
    await page.addInitScript(() => {
      window.__calls = []; window.__csv = null;
      window.__TAURI__ = {
        core: {
          invoke: async (cmd, args = {}) => {
            if (cmd === "save_csv") { window.__calls.push(args); if (window.__csv instanceof Error) throw window.__csv; return window.__csv; }
            if (cmd === "settings_get") return { disclaimerAccepted: 2, updateCheck: false };
            if (cmd === "beta_status") return { required: false, active: true };
            if (cmd === "startup_plan") return null;
            if (["settings_set", "set_dirty", "set_window_title", "set_menu_language"].includes(cmd)) return null;
            const r = await fetch(`/api/${cmd}`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(args) });
            const j = await r.json(); if (!r.ok) throw new Error(j.error); return j;
          }
        },
        event: { listen: () => Promise.resolve(() => {}) }
      };
    });
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    await page.goto("/#results/table/nosweep/nobench");
    await page.waitForSelector("html[data-ready='1']");
    await page.getByRole("button", { name: "Jahreswerte" }).click();
    const btn = page.locator('button[data-action="year-csv"]'), toast = page.locator("#toast");
    // cancelled: nothing shown
    await btn.click();
    await expect.poll(() => page.evaluate(() => window.__calls.length)).toBe(1);
    const call = await page.evaluate(() => window.__calls[0]);
    expect(call.name).toMatch(/ – Jahreswerte Einzellauf$/);
    expect(call.text).toContain("# Sicht:");
    expect(call.text.startsWith(BOM)).toBe(false); // the app writes the BOM (test in crates/app)
    await page.waitForTimeout(300);
    await expect(toast).not.toHaveClass(/show/);
    // write error: message with the reason
    await page.evaluate(() => { window.__csv = new Error("Datei /x/j.csv: keine Berechtigung"); });
    await btn.click();
    await expect(toast).toHaveClass(/show/);
    await expect(toast).toContainText("keine Berechtigung");
    // saved: confirmation with the file name
    await page.evaluate(() => { window.__csv = "/x/Jahreswerte.csv"; });
    await btn.click();
    await expect(toast).toContainText("Gespeichert: Jahreswerte.csv");
    expect(errors).toEqual([]);
  });
});
