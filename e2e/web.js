// Shared helper functions of the tests of the web version (e2e/ui-web*.spec.js).
const { expect } = require("@playwright/test");

/** Development server with the native engine (same code as the desktop app), for comparing the numbers. */
const NATIVE = `http://127.0.0.1:${process.env.PORT || 8812}`;
const LANGUAGES = ["de", "en", "fr", "it"];

/** Settings of somebody who already accepted the disclaimer; `cores`: what the browser reports as number of cores. */
async function prepare(page, { cores = null, language = null } = {}) {
  await page.addInitScript(({ cores, language }) => {
    if (!location.protocol.startsWith("http")) return; // the empty page before; it has no storage in Firefox
    if (cores) Object.defineProperty(navigator, "hardwareConcurrency", { value: cores });
    if (!localStorage.getItem("rp.settings"))
      localStorage.setItem("rp.settings", JSON.stringify({ disclaimerAccepted: 2, welcomeShown: true, ...(language && { language }) }));
  }, { cores, language });
}
/** Collects the requests of the page and of its workers. */
function requests(page) {
  const list = [];
  page.context().on("request", r => list.push({ method: r.method(), url: r.url(), body: r.postData() }));
  return list;
}
const setPlan = (page, change) => page.evaluate(change => {
  for (const [path, value] of Object.entries(change)) {
    const keys = path.split("."), last = keys.pop();
    keys.reduce((o, k) => o[k], state)[last] = value;
  }
  renderSection();
}, change);
/** A simulation that takes many seconds on every computer. */
const LONG = { "returns.source": "parametric", "returns.parametric.paths": 50000 };
const planText = page => page.evaluate(() => JSON.stringify(state));
const simulate = page => page.locator('header button[data-action="run"]').click();
const jobOff = (page, timeout = 60_000) => expect(page.locator("html")).toHaveAttribute("data-job", "off", { timeout });
const done = async page => { await jobOff(page); await expect(page.locator("#resultsBody .kpi").first()).toBeVisible(); };

/** Paths of all numbers that differ by more than the tolerance of the golden files, and of all other differences. */
function differences(a, b, at = "") {
  if (typeof a === "number" && typeof b === "number")
    return Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(a), Math.abs(b)) ? [] : [`${at}: ${a} ≠ ${b}`];
  if (!a || !b || typeof a !== "object" || typeof b !== "object") return a === b ? [] : [`${at}: ${a} ≠ ${b}`];
  const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
  return [...keys].flatMap(k => differences(a[k], b[k], `${at}.${k}`));
}
/** #500: The browser cannot give access to files (Safari, Firefox): «Öffnen» is a file field, «Speichern» a download. */
const withoutPickers = page => page.addInitScript(() => { delete window.showOpenFilePicker; delete window.showSaveFilePicker; });

module.exports = { NATIVE, LANGUAGES, LONG, prepare, requests, setPlan, planText, simulate, jobOff, done, differences, withoutPickers };
