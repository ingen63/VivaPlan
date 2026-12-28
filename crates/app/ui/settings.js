// VivaPlan user interface: settings dialog (#318; order of loading in index.html).
"use strict";

// ---------- Settings (#25) ----------
/** #396: Default values of the settings from the engine (command `defaults`, loaded at the start by setDefaults). */
let LIMIT_DEFAULTS = null;
let LIMIT_FIELDS;
onLanguage(() => LIMIT_FIELDS = [["ahvMin", tr("limits.ahvMin"), tr("unit.years")], ["ahvMax", tr("limits.ahvMax"), tr("unit.years")],
  ["pkMin", tr("limits.pkMin"), tr("unit.years")], ["pkMax", tr("limits.pkMax"), tr("unit.years")],
  ["pillar3aMax", tr("limits.pillar3aMax"), null], ["pillar3aMaxLarge", tr("limits.pillar3aMaxLarge"), null],
  ["inflationFrom", tr("limits.inflationFrom"), ""]]);
/** Settings that are amounts (thousands separator, #140). */
const LIMIT_AMOUNTS = new Set(["pillar3aMax", "pillar3aMaxLarge"]);
/** Applicable limits: saved values, otherwise the defaults. They apply to all plans on this device. */
function limits() {
  if (!LIMIT_DEFAULTS) return null;
  const saved = Pref.get("limits", null), l = { ...LIMIT_DEFAULTS };
  if (saved && typeof saved === "object") for (const k of Object.keys(LIMIT_DEFAULTS)) if (Number.isFinite(saved[k])) l[k] = saved[k];
  return l;
}
Engine.limits = limits;
/** Validation as in the engine (`Limits::problems`). */
function limitProblems(l) {
  const out = [], whole = x => Number.isInteger(x) && x >= 0 && x <= 130;
  for (const [what, lo, hi] of [[tr("limits.ahv"), l.ahvMin, l.ahvMax], [tr("limits.pk"), l.pkMin, l.pkMax]]) {
    if (!whole(lo) || !whole(hi)) out.push(tr("limits.wholeYears", { what }));
    else if (lo > hi) out.push(tr("limits.lowAboveHigh", { what, lo, hi }));
  }
  if (!(Number.isFinite(l.pillar3aMax) && l.pillar3aMax >= 0)) out.push(tr("limits.pillar3aNegative"));
  if (!(Number.isFinite(l.pillar3aMaxLarge) && l.pillar3aMaxLarge >= 0)) out.push(tr("limits.pillar3aLargeNegative"));
  // #279: first year of the inflation in the parametric model
  if (!(Number.isInteger(l.inflationFrom) && l.inflationFrom >= 1000 && l.inflationFrom <= 3000)) out.push(tr("limits.inflationFromInvalid"));
  return out;
}
/** #233: Affordability of the banks (setting, before in the plan); #396: the defaults of the engine (`Affordability`).
 * #266: wealth drawdown in the affordability (switch). The wealth contribution is no longer used by the engine
 * (affordability only uses income); the plan needs it. */
let AFFORD_DEFAULTS = null, AFFORD_DRAWDOWN_DEFAULT = false, AFFORD_WEALTH_CONTRIBUTION = 0;
/** #396: takes over the defaults of the engine (command `defaults`) before the first plan is loaded. */
function setDefaults(d) {
  LIMIT_DEFAULTS = { ...d.limits };
  const { wealthDrawdown, wealthContribution, ...afford } = d.affordability;
  AFFORD_DEFAULTS = afford; AFFORD_DRAWDOWN_DEFAULT = wealthDrawdown; AFFORD_WEALTH_CONTRIBUTION = wealthContribution;
  OPT_END_P = d.endPercents; OPT_FLOOR_HINT = d.floorHintShare;
}
let AFFORD_FIELDS;
onLanguage(() => AFFORD_FIELDS = [["sustainability", tr("realestate.maxIncomeShare")], ["imputedRate", tr("realestate.imputedRate")],
  ["fixCosts", tr("realestate.costs")], ["maxLoanToValue", tr("realestate.maxLtv")], ["maxLoanToValueRetired", tr("realestate.maxLtvRetired")],
  ["wealthDrawdownRate", tr("realestate.drawdownRate")]]);
/** #307/AK9: margins of the mortgages (stored with the affordability, shown in their own group). */
let MARGIN_FIELDS;
onLanguage(() => MARGIN_FIELDS = [["saronMargin", tr("settings.saronMargin")], ["fixedMargin", tr("settings.fixedMargin")]]);
/** Applicable affordability: saved values, otherwise the defaults (shares as decimals). */
function affordability() {
  if (!AFFORD_DEFAULTS) return null;
  const saved = Pref.get("affordability", null), a = { ...AFFORD_DEFAULTS };
  if (saved && typeof saved === "object") for (const k of Object.keys(AFFORD_DEFAULTS)) if (Number.isFinite(saved[k])) a[k] = saved[k];
  const wealthDrawdown = typeof saved?.wealthDrawdown === "boolean" ? saved.wealthDrawdown : AFFORD_DRAWDOWN_DEFAULT;
  return { ...a, wealthDrawdown, wealthContribution: AFFORD_WEALTH_CONTRIBUTION };
}
Engine.affordability = affordability;
/** Validation as before in the editor: every value is a number. */
function affordProblems(a) {
  return [...AFFORD_FIELDS, ...MARGIN_FIELDS].filter(([k]) => !Number.isFinite(a[k])).map(([, what]) => tr("settings.affordInvalid", { what }));
}
/** Short text of the values («33.3 % des Einkommens, Zins 5 %, …»), one decimal at most. */
const affordPct = v => fmtNum(Math.round(v * 1000) / 10, 1);
const affordText = a => tr("realestate.affordabilityValues", { income: affordPct(a.sustainability), rate: affordPct(a.imputedRate), costs: affordPct(a.fixCosts), ltv: affordPct(a.maxLoanToValue), ltvRetired: affordPct(a.maxLoanToValueRetired ?? AFFORD_DEFAULTS.maxLoanToValueRetired) })
  + (a.wealthDrawdown ? tr("realestate.affordabilityDrawdown", { drawdown: affordPct(a.wealthDrawdownRate ?? AFFORD_DEFAULTS.wealthDrawdownRate) }) : "");
/** Copy of the plan with the affordability it is calculated with (saved results, #233/AK5). */
function withAffordability(plan) {
  const p = JSON.parse(JSON.stringify(plan));
  p.realestate ??= {};
  p.realestate.affordability ??= affordability();
  return p;
}
/** #233/AK4: The plan file does not hold the affordability. */
function planForFile(plan) {
  const p = JSON.parse(JSON.stringify(plan));
  if (p.realestate) delete p.realestate.affordability;
  return p;
}
/**
 * #233/AK4: An older file with its own affordability: values that differ from the settings are taken over into the
 * settings. Returns the note for the dialog of the changes (adopted and previous values), otherwise null.
 */
function adoptAffordability(file) {
  if (!file || typeof file !== "object") return null;
  const before = affordability(), next = {};
  for (const k of Object.keys(AFFORD_DEFAULTS)) next[k] = Number.isFinite(file[k]) ? file[k] : before[k];
  if (Object.keys(next).every(k => Math.abs(next[k] - before[k]) < 1e-9)) return null;
  // #266: an older file has no switch for the wealth drawdown; the setting stays.
  next.wealthDrawdown = before.wealthDrawdown;
  Pref.set("affordability", next);
  return tr("notes.affordabilityAdopted", { values: affordText(next), before: affordText(before) });
}
/** #110: Question about saving before the simulation (default: on). */
const askSaveOn = () => Pref.get("askSaveBeforeRun", true) !== false;
/** #308: tabs of the dialog «Einstellungen» in their order; `settingsTab` is the last chosen one (for this session). */
/** #412/AK5: setting «offer the package for Claude Desktop after updates» (as `mcpb::AUTO_KEY` of the app). */
const MCPB_AUTO_KEY = "mcpbAutoOffer";
const SETTINGS_TABS = ["general", "pension", "simulation", "realestate"];
let settingsTab = "general";
/** Fields of the limits per tab (#308); the others are in «Allgemein» and «Immobilien». */
const LIMIT_TAB = { ahvMin: "pension", ahvMax: "pension", pkMin: "pension", pkMax: "pension", pillar3aMax: "pension", pillar3aMaxLarge: "pension", inflationFrom: "simulation" };
function settingsFields(l, language = I18n.choice(), theme = Theme.choice(), af = affordability()) {
  const langs = [[I18n.SYSTEM, tr("language.system")], ...Object.entries(I18n.languages())];
  const limitField = ([k, label, unit]) => `<label class="field"><span>${label}</span><div class="inp"><input class="num" id="set-${k}" value="${esc(LIMIT_AMOUNTS.has(k) ? fmtInt(l[k]) : String(l[k]))}"><span class="unit">${unit ?? cur()}</span></div><span class="computed">${tr("settings.default", { v: LIMIT_AMOUNTS.has(k) ? fmtInt(LIMIT_DEFAULTS[k]) : LIMIT_DEFAULTS[k] })}</span></label>`;
  const limitsOf = tab => LIMIT_FIELDS.filter(([k]) => LIMIT_TAB[k] === tab).map(limitField).join("");
  const affordField = ([k, label]) => `<label class="field"><span>${label}</span><div class="inp"><input class="num" id="set-afford-${k}" value="${esc(fmtPct(af[k]))}"><span class="unit">%</span></div><span class="computed">${tr("settings.default", { v: `${affordPct(AFFORD_DEFAULTS[k])} %` })}</span></label>`;
  const panels = {
    general: `<label class="field" style="grid-column:1/-1"><span>${tr("settings.language")}</span><select id="set-language">${langs.map(([k, name]) => `<option value="${k}" ${k === language ? "selected" : ""}>${esc(name)}</option>`).join("")}</select></label>`
      + `<label class="field" style="grid-column:1/-1"><span>${tr("settings.theme")}</span><select id="set-theme" class="plain">${Theme.CHOICES.map(k => `<option value="${k}" ${k === theme ? "selected" : ""}>${tr("theme." + k)}</option>`).join("")}</select></label>`
      // #498: the web version has no updates, no AI and does not ask for saving before a simulation
      + (Engine.web ? `<div style="grid-column:1/-1"><button type="button" class="btn" data-action="web-clear">${tr("webFiles.clear")}</button><p class="hint">${tr("webFiles.clearHint")}</p></div>${Engine.web.offline.settings()}` // #500/AK6
        : `<label class="check" style="grid-column:1/-1"><input type="checkbox" id="set-askSave" ${askSaveOn() ? "checked" : ""}> ${tr("settings.askSave")}</label>`
      + `<label class="check" style="grid-column:1/-1"><input type="checkbox" id="set-updateCheck" ${Pref.get(UPDATE_KEY, false) === true ? "checked" : ""}> ${tr("settings.updateCheck")}</label>`
      + `<label class="check" style="grid-column:1/-1"><input type="checkbox" id="set-mcpbAutoOffer" ${Pref.get(MCPB_AUTO_KEY, true) !== false ? "checked" : ""}> ${tr("settings.mcpbAutoOffer")}</label>`),
    pension: limitsOf("pension"),
    simulation: limitsOf("simulation"),
    realestate: `<div id="set-afford" style="grid-column:1/-1"><b>${tr("realestate.affordability")}</b> <span class="computed">${tr("realestate.forAfterSale")}</span></div>`
      + `<label class="check" style="grid-column:1/-1"><input type="checkbox" id="set-afford-wealthDrawdown" ${af.wealthDrawdown ? "checked" : ""}> ${tr("realestate.drawdown")}</label>`
      + AFFORD_FIELDS.map(affordField).join("")
      + `<p class="hint" style="grid-column:1/-1">${tr("realestate.affordabilityHint")}</p>`
      + `<div id="set-margins" style="grid-column:1/-1"><b>${tr("settings.margins")}</b></div>`
      + MARGIN_FIELDS.map(affordField).join("")
      + `<p class="hint" style="grid-column:1/-1">${tr("settings.marginsHint")}</p>`,
  };
  // #308/AK5: tablist with roving tabindex; the arrow keys move between the tabs, Tab leads into the panel
  return `<div class="seg tabs" id="setTabs" role="tablist" aria-label="${esc(tr("shortcuts.settings"))}">${SETTINGS_TABS.map(k => `<button type="button" role="tab" id="settab-${k}" data-settab="${k}" aria-controls="setpanel-${k}" aria-selected="${k === settingsTab}" tabindex="${k === settingsTab ? 0 : -1}" class="${k === settingsTab ? "on" : ""}">${tr("settings.tab." + k)}</button>`).join("")}</div>`
    + SETTINGS_TABS.map(k => `<div class="grid2" role="tabpanel" id="setpanel-${k}" aria-labelledby="settab-${k}"${k === settingsTab ? "" : " hidden"}>${panels[k]}</div>`).join("");
}
/** #308: shows a tab of the dialog «Einstellungen» (and remembers it); `focus` moves the keyboard focus to it. */
function selectSettingsTab(tab, focus = false) {
  if (!SETTINGS_TABS.includes(tab)) return;
  settingsTab = tab;
  for (const k of SETTINGS_TABS) {
    const b = $("#settab-" + k), on = k === tab;
    if (!b) return;
    b.classList.toggle("on", on); b.setAttribute("aria-selected", String(on)); b.tabIndex = on ? 0 : -1;
    $("#setpanel-" + k).hidden = !on;
  }
  if (focus) $("#settab-" + tab).focus();
}
/** #308/AK3: tabs with an invalid value (the limits are checked one tab at a time with the defaults for the others). */
function settingsBadTabs(l, af) {
  const bad = new Set();
  const pension = Object.fromEntries(Object.keys(LIMIT_DEFAULTS).map(k => [k, LIMIT_TAB[k] === "pension" ? l[k] : LIMIT_DEFAULTS[k]]));
  if (limitProblems(pension).length) bad.add("pension");
  if (limitProblems({ ...LIMIT_DEFAULTS, inflationFrom: l.inflationFrom }).length) bad.add("simulation");
  if (affordProblems(af).length) bad.add("realestate");
  return SETTINGS_TABS.filter(k => bad.has(k));
}
/** Marks the tabs with an invalid value; returns them in the order of the tabs. */
function markSettingsTabs() {
  const bad = settingsBadTabs(readSettings(), readAffordability());
  for (const k of SETTINGS_TABS) {
    const b = $("#settab-" + k), on = bad.includes(k);
    b.classList.toggle("bad", on);
    if (on) b.title = tr("settings.tabError"); else b.removeAttribute("title");
  }
  return bad;
}
$("#settingsBody").addEventListener("click", e => {
  const b = e.target.closest("[data-settab]");
  if (b) { e.preventDefault(); selectSettingsTab(b.dataset.settab); }
});
$("#settingsBody").addEventListener("keydown", e => {
  const b = e.target.closest?.("[data-settab]"); if (!b) return;
  const i = SETTINGS_TABS.indexOf(b.dataset.settab), n = SETTINGS_TABS.length;
  const to = { ArrowRight: (i + 1) % n, ArrowLeft: (i + n - 1) % n, Home: 0, End: n - 1 }[e.key];
  if (to === undefined) return;
  e.preventDefault(); selectSettingsTab(SETTINGS_TABS[to], true);
});
// After a failed «Speichern» the marks follow the corrections.
$("#settingsBody").addEventListener("input", () => { if ($("#setTabs .bad")) markSettingsTabs(); });
function readSettings() {
  const l = {};
  // #140: The maximum amount of pillar 3a is an amount («7.258» is ambiguous)
  for (const [k] of LIMIT_FIELDS) { const t = $("#set-" + k).value, v = LIMIT_AMOUNTS.has(k) ? parseAmount(t) : parseNum(t); l[k] = v === null ? NaN : v; }
  return l;
}
/** #233: Affordability of the dialog «Einstellungen» (input in percent). */
function readAffordability() {
  const a = {};
  for (const [k] of [...AFFORD_FIELDS, ...MARGIN_FIELDS]) { const v = parseNum($("#set-afford-" + k).value); a[k] = v === null ? NaN : v / 100; }
  a.wealthDrawdown = $("#set-afford-wealthDrawdown").checked;
  return a;
}
/** Dialog «Einstellungen»: applies to all plans, is stored locally, never in the plan file. */
function showSettings(tab) {
  const d = $("#settings");
  // #308/AK2: the last chosen tab, or the one a link of the app asks for
  if (SETTINGS_TABS.includes(tab)) settingsTab = tab;
  $("#settingsBody").innerHTML = settingsFields(limits()); $("#settingsErr").textContent = "";
  d.showModal();
}
/** Settings of the tab «Allgemein» that only the desktop app has. */
function saveAppSettings() {
  Pref.set("askSaveBeforeRun", $("#set-askSave").checked);
  // #309/AK2: the consent to the update search changes only here; «Standardwerte» leaves it as it is
  if ($("#set-updateCheck").checked !== (Pref.get(UPDATE_KEY, false) === true)) Pref.set(UPDATE_KEY, $("#set-updateCheck").checked);
  // #412/AK5: offer the package for Claude Desktop after updates (missing: on); «Standardwerte» leaves it as it is
  if ($("#set-mcpbAutoOffer").checked !== (Pref.get(MCPB_AUTO_KEY, true) !== false)) Pref.set(MCPB_AUTO_KEY, $("#set-mcpbAutoOffer").checked);
}
$("#settingsSave").addEventListener("click", e => {
  const l = readSettings(), af = readAffordability(), problems = [...limitProblems(l), ...affordProblems(af)];
  if (problems.length) {
    e.preventDefault(); $("#settingsErr").innerHTML = problems.map(esc).join("<br>");
    // #308/AK3: mark the tabs with errors and go to the first one
    const bad = markSettingsTabs();
    if (bad.length) selectSettingsTab(bad[0]);
    return;
  }
  const inflationChanged = l.inflationFrom !== limits().inflationFrom;
  Pref.set("limits", l); Pref.set("affordability", af);
  if (!Engine.web) saveAppSettings();
  Pref.set("theme", $("#set-theme").value); Theme.apply();
  // #279: the suggested values of the tab «Simulation» depend on the first year of the inflation
  if (inflationChanged && state) { refreshSeriesInfo(); requestPreview(); }
  const language = $("#set-language").value;
  $("#settings").close();
  // #170: a new language draws everything again (also the section)
  if (language !== I18n.choice()) I18n.use(language).then(() => toast(tr("settings.saved")), e => noteError(errText(e)));
  else { toast(tr("settings.saved")); renderSection(); }
});
$("#settingsDefaults").addEventListener("click", async e => {
  e.preventDefault();
  if (!await ask(tr("settings.defaults"), tr("settings.resetAsk"), null, tr("settings.reset"))) return;
  const inflationChanged = limits().inflationFrom !== LIMIT_DEFAULTS.inflationFrom;
  Pref.set("limits", { ...LIMIT_DEFAULTS }); Pref.set("affordability", { ...AFFORD_DEFAULTS, wealthDrawdown: AFFORD_DRAWDOWN_DEFAULT }); Pref.set("askSaveBeforeRun", true); Pref.set("theme", "system"); Theme.apply();
  if (inflationChanged && state) { refreshSeriesInfo(); requestPreview(); }
  $("#settingsBody").innerHTML = settingsFields(limits(), I18n.SYSTEM, "system"); $("#settingsErr").textContent = "";
  renderSection();
});
