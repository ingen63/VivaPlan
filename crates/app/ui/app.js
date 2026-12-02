// VivaPlan user interface: basic structure (constants, state, actions, settings and theme, dialogs, helpers, time, engine); the other scripts follow in index.html (#318, #395).
"use strict";
/** Technical upper limit of the combinations of the variations (as in the engine, memory protection). */
const MAX_COMBINATIONS = 1_000_000;
/** From this estimated computing time (seconds) on, the app asks before starting. */
const LONG_RUN_SECONDS = 60;
let SWEEP_PARAMS;
onLanguage(() => SWEEP_PARAMS = [
  { id: "wealth.stockShare", label: tr("sweep.stockShare"), type: "pct", def: [0.3, 1.0, 0.1] },
  { id: "pension.pk.lumpsum", label: tr("sweep.pkLumpsum"), type: "pct", def: [0, 1, 0.25] },
  { id: "returns.startDate", label: tr("sweep.histStart"), type: "month", def: ["1970-01", "2010-01", 12] },
  { id: "milestone.retire", label: tr("sweep.retireDate"), type: "month", def: ["2026-09", "2028-03", 3] },
  { id: "flows.spendingFactor", label: tr("sweep.spendingFactor"), type: "pct", def: [0.9, 1.1, 0.05] },
  { id: "withdrawal.rate", label: tr("sweep.withdrawalRate"), type: "pct", def: [0.03, 0.05, 0.005] }
]);
let SECTIONS;
onLanguage(() => SECTIONS = [
  { id: "general", title: tr("section.general") },
  { id: "milestones", title: tr("section.milestones") },
  { id: "pension", title: tr("section.pension") },
  { id: "pillar3a", title: tr("section.pillar3a") },
  { id: "flows", title: tr("section.flows") },
  { id: "wealth", title: tr("section.wealth") },
  { id: "returns", title: tr("section.returns") },
  { id: "withdrawal", title: tr("section.withdrawal") },
  { id: "optimize", title: tr("section.optimize") },
  { id: "taxes", title: tr("section.taxes") },
  { id: "realestate", title: tr("section.realestate") },
  { id: "scenarios", title: tr("section.scenarios") }
]);

let previewBasis = null;
let state = null, currentPath = null, dirty = false, seriesInfo = null, lastRun = null, library = null;
/** Plan with which `lastRun` was calculated (state of the run, not of the editor); `null`: not known. */
let lastRunPlan = null;
/**
 * Actions of the elements with `data-action` (#395/AK1): created here, every script adds its own with
 * `Object.assign(ACTIONS, …)`; the click handler in actions.js calls them.
 */
const ACTIONS = {};
/**
 * Persistent settings of the user interface. In the desktop app they are a file in the data directory (commands
 * `settings_get`/`settings_set`), in the browser development mode in browser storage. Not readable: the defaults apply.
 */
const Pref = {
  cache: {},
  async load() {
    try { this.cache = (Engine.inApp ? await Engine.call("settings_get") : JSON.parse(localStorage.getItem("rp.settings") || "{}")) || {}; }
    catch { this.cache = {}; }
  },
  get(key, fallback) { return key in this.cache ? this.cache[key] : fallback; },
  set(key, value) {
    this.cache[key] = value;
    if (Engine.inApp) Engine.call("settings_set", { key, value }).catch(() => { /* then applies only to this session */ });
    else try { localStorage.setItem("rp.settings", JSON.stringify(this.cache)); } catch { /* as above */ }
  },
};
/**
 * #220: Theme of the user interface (setting «Darstellung»): "system" follows `prefers-color-scheme`, also when the
 * system theme changes while the app runs; "light" and "dark" apply always. Sets `data-theme` on the root element,
 * the CSS variables (and with them the charts) follow it.
 */
const Theme = {
  CHOICES: ["system", "light", "dark"],
  media: matchMedia("(prefers-color-scheme: dark)"),
  choice() { const c = Pref.get("theme", "system"); return this.CHOICES.includes(c) ? c : "system"; },
  effective(choice = this.choice()) { return choice === "system" ? (this.media.matches ? "dark" : "light") : choice; },
  apply() {
    const t = this.effective();
    if (document.documentElement.dataset.theme === t) return;
    document.documentElement.dataset.theme = t;
    if (state) { renderDerived(); if (lastRun) renderResults(lastRun); } // before the start nothing is drawn yet
  },
};
Theme.media.addEventListener("change", () => Theme.apply());
Theme.apply(); // system theme until the settings are loaded
let current = "general";
let flashId = null;
let lastSim = null;
/** #191: AHV pension per person from the preview (entered, rate, effective, capped share); also with errors in the plan. */
let lastAhv = [];

// ---------- Helpers ----------
const $ = s => document.querySelector(s);
/** Closes open info popups (also on mouse or keyboard focus); `true` if one was open. */
function closeInfoPops() {
  const shown = p => p.classList.contains("open") || p.matches(":hover, :focus-within");
  const pops = [...document.querySelectorAll(".infopop")].filter(shown), was = pops.length > 0;
  pops.forEach(p => { p.classList.remove("open"); p.classList.add("closed"); if (p.contains(document.activeElement)) document.activeElement.blur(); });
  return was;
}
document.addEventListener("focusout", e => e.target.closest?.(".infopop")?.classList.remove("closed"));
document.addEventListener("mouseout", e => { const p = e.target.closest?.(".infopop"); if (p && !p.contains(e.relatedTarget)) p.classList.remove("closed"); });
/** Info icon (ⓘ) with popup: opens on mouse, keyboard focus and click, stays open as long as mouse or focus are on it, Esc closes. */
const infoPop = (html, cls = "") => `<span class="infopop" tabindex="0" role="button" aria-label="${tr("common.showInfo")}" aria-haspopup="true" data-action="info-toggle">ⓘ<span class="infobody ${cls}" role="tooltip">${html}</span></span>`;
/** Short explanation of a series (at most 2 lines): `# Info:` of the file, otherwise source and notes, shortened; without details no icon. */
function seriesTip(i) {
  const text = msgText(i?.info) || [i?.source, ...(i?.notes || [])].map(msgText).filter(Boolean).join(" ");
  return text ? infoPop(`<span class="two">${esc(text)}</span>`, "short") : "";
}
/** Simulation start as MM.YYYY for labels («… per Simulationsstart (11.2026)»). */
const startTxt = () => ymShow(i2ym(startM()));
/** Currency of the plan, escaped for HTML: it comes from the plan file as free text and goes into markup in many places
 *  (amounts, units of fields; code scanning js/xss-through-dom). */
const cur = () => esc(state.project.currency);
const fmtMoney = v => `${fmtInt(v)} ${cur()}`;

// Path access to the plan (getPath, setPath in util.js)
function getP(path) { return getPath(state, path); }
function setP(path, v) { setPath(state, path, v); }

// ---------- Milestones & time ----------
function person(id) { return state.household.persons.find(p => p.id === id) || state.household.persons[0]; }
function msMonth(id) {
  const ms = state.milestones.find(m => m.id === id);
  if (!ms) return NaN;
  if (ms.kind === "date") return ym2i(ms.date);
  const b = ym2i(person(ms.person).birth);
  return b + Math.round((+ms.years || 0) * 12);
}
const saleOf = ref => typeof ref === "string" && ref.startsWith("afterSale:") ? ref.slice(10) : null;
const propById = id => state.realestate.properties.find(p => p.id === id);
function refMonth(ref) { if (ref === "never" || ref === "afterSale" || saleOf(ref) || ref == null) return Infinity; return isYM(ref) ? ym2i(ref) : msMonth(ref); }
const startM = () => msMonth("start");
const endM = () => msMonth("end");
function ageAt(m, pid) { return (m - ym2i(person(pid ?? state.household.persons[0].id).birth)) / 12; }
const ageStr = m => fmtNum(ageAt(m), 1, 1);
/** #170/AK8: the fixed milestones store no name; it comes from the text table by the id. */
const FIXED_MS_IDS = ["start", "end", "retire", "ahv", "retire2", "ahv2"];
const msLabel = ms => (ms && FIXED_MS_IDS.includes(ms.id) ? tr(`milestone.${ms.id}`) : ms?.name);
function msName(ref) { if (ref === "never") return tr("ref.never"); if (ref === "afterSale") return tr("ref.afterSale"); if (saleOf(ref)) return tr("ref.afterSaleOf", { propById: propById(saleOf(ref))?.name ?? "?" }); if (isYM(ref)) return ymShow(ref); return msLabel(state.milestones.find(m => m.id === ref)) ?? "?"; }

/** #217: the forms «linear», «table» and «factor» (month by month in the mini chart, no dots). */
const NEW_FORMS = ["linear", "table", "factor"];
const isNewForm = ser => !!ser && typeof ser === "object" && NEW_FORMS.includes(ser.mode);
/** #243: the five forms of a course in the order of the selector. */
const SERIES_FORMS = ["const", "timed", ...NEW_FORMS];
const formName = mode => ({ const: tr("series.form.const"), timed: tr("series.form.timed"), linear: tr("series.form.linear"), table: tr("series.form.table"), factor: tr("series.form.factor"), curve: tr("series.form.curve") })[mode];
/** #218: characteristic curve over a state variable (only the stock share); the editor shows it read-only. */
const isCurve = ser => !!ser && typeof ser === "object" && ser.mode === "curve";
const STATE_INPUTS = ["age", "liquidReal", "withdrawalRate", "fundedRatio", "stockReturn12m", "drawdown"];
const stateName = input => STATE_INPUTS.includes(input) ? tr(`state.${input}`) : String(input ?? "?");
/** #218: input value of a support point in the unit of its state variable. */
function stateValue(input, x) {
  if (input === "age") return `${fmtNum(+x)} ${tr("unit.yearsShort")}`;
  if (input === "liquidReal") return fmtInt(+x);
  if (input === "fundedRatio") return fmtNum(+x);
  return `${fmtPct(+x)} %`;
}
/** #217: month of a support point (date, milestone or age of a person, the first person without one). */
function pointMonth(p) {
  if (p?.age == null) return refMonth(p?.at);
  const birth = state.household.persons.find(x => x.id === (p.person ?? state.household.persons[0]?.id))?.birth;
  return birth ? ym2i(birth) + Math.round(p.age * 12) : Infinity;
}
/** #217: value between support points sorted by month (the engine computes the same, here only for display). */
function pointsAt(pts, m, linear) {
  const s = pts.map(p => [pointMonth(p), +p.value || 0]).filter(p => Number.isFinite(p[0])).sort((x, y) => x[0] - y[0]);
  if (!s.length) return 0;
  let i = -1;
  s.forEach((p, k) => { if (p[0] <= m) i = k; });
  if (i < 0) return s[0][1];
  if (i === s.length - 1 || !linear) return s[i][1];
  const [[m1, a], [m2, b]] = [s[i], s[i + 1]];
  return a + (b - a) * (m - m1) / (m2 - m1);
}
function seriesAt(ser, m) {
  if (ser == null) return 0;
  if (typeof ser !== "object") return +ser || 0;
  if (ser.mode === "const") return +ser.value || 0;
  if (ser.mode === "linear") return pointsAt([ser.start, ser.end].filter(Boolean), m, true);
  if (ser.mode === "table") return pointsAt(ser.points || [], m, ser.interpolation !== "step");
  if (ser.mode === "factor") return (+ser.base || 0) * seriesAt(ser.factor, m);
  // #218: the course of a curve is only known in the computation; the value of its first support point.
  if (ser.mode === "curve") return +ser.points?.[0]?.[1] || 0;
  let best = null, bm = -Infinity;
  for (const r of ser.rows || []) { const rm = refMonth(r.from); if (rm <= m && rm >= bm) { bm = rm; best = r; } }
  return best ? +best.value || 0 : 0;
}
/** All values a course can take at its support points (for checks of the whole course). */
function seriesValues(ser) {
  if (ser == null) return [];
  if (typeof ser !== "object") return [ser];
  if (ser.mode === "const") return [ser.value];
  if (ser.mode === "linear") return [ser.start?.value, ser.end?.value];
  if (ser.mode === "table") return (ser.points || []).map(x => x.value);
  if (ser.mode === "factor") return seriesValues(ser.factor).map(x => (+ser.base || 0) * x);
  if (ser.mode === "curve") return (ser.points || []).map(p => p?.[1]);
  return (ser.rows || []).map(x => x.value);
}

// Mortgage: one or more tranches, each with a sequence of periods. The first period starts at the
// start date (or at the purchase), each further one at the end of the previous one. Amortization as a fixed amount per quarter,
// due at the end of March/June/September/December; direct (reduces the debt) or indirect (contribution to pillar 3a).
const saron = () => +state.returns.fixed.saron || 0;
const perRate = d => d.type === "saron" ? Math.max(0, saron() + (+d.margin || 0)) : +d.rate || 0;
// #307/AK9: the margin of a new SARON period is the one of the settings
const newPeriod = (o = {}) => ({ type: "fixed", term: 5, rate: 0.015, margin: affordability().saronMargin, amort: 0, amortMode: "direct", ...o });
const newMortgage = () => ({ tranches: [ { name: tr("mortgage.tranche1"), amount: 400000, after: "renew", periods: [newPeriod({ term: 10 })] } ] });

function trancheSchedule(p, t) {
  if (p.status === "rent" || !t?.periods?.length) return [];
  const s0 = startM(), e = endM(), planned = p.status === "planned";
  let m = planned ? refMonth(p.buy) : ym2i(t.start);
  if (!Number.isFinite(m) || !(e > s0)) return [];
  const lim = planned ? e + 1 : Math.min(e + 1, refMonth(p.sell));
  const out = []; let amount = +t.amount || 0;
  // #50, #341: Indirect amortization only until before the end of the pillar 3a of the person (from the preview of the
  // engine: reference age, with earned income up to 5 years later), direct afterwards.
  const ahv = p3aEndOf(t.pillar3a);
  for (let i = 0; i < 100 && m < lim; i++) {
    if (i >= t.periods.length && t.after !== "renew") break;
    const d = t.periods[Math.min(i, t.periods.length - 1)];
    const end = m + Math.max(1, Math.round((+d.term || 0) * 12));
    const from = planned ? m : Math.max(m, s0), past = end <= from;
    const q = +d.amort || 0, indirect = d.amortMode === "indirect", direct = !indirect || m >= ahv;
    const directFrom = direct ? from : Math.max(from, Number.isFinite(ahv) ? ahv : Infinity);
    const a0 = past ? null : amount, a1 = past ? null : Math.max(0, a0 - (directFrom < end ? q * quarterEnds(directFrom, end) : 0));
    out.push({ i, start: m, end, from, d, rate: perRate(d), q, direct, toAhv: indirect && !direct && ahv < end, a0, a1, past, renewal: i >= t.periods.length });
    if (!past) amount = a1;
    m = end;
  }
  return out;
}
const mortTotal = p => (p.mortgage?.tranches || []).reduce((a, t) => a + (+t.amount || 0), 0);

// ---------- Engine ----------
let lastIssues = [], previewError = null, previewSeq = 0, previewTimer = 0;
/** #272/AK3: estimated tax of the first full calendar year and of the first after the retirement (engine preview). */
let taxEstimates = [];
const TICK_KINDS = ["mortgageRenewal", "mortgageRepayment", "amortizationSwitch", "pillar3aPayout", "rentStart"];

/** Brings the engine result into the form used by charts and displays. */
function adapt(r) {
  const out = { m: [], liquid: [], prop: [], pk: [], total: [], pots: [], events: [], p3a: [], label: r.label };
  // #53: housing share = entered spending in the start month − spending without housing of the simulation
  const r0 = r.records[0];
  out.housingShare = r0 && state.flows.spendingIncludesHousing ? seriesAt(state.flows.spending, ym2i(r0.month)) * (state.flows.spendingFactor ?? 1) - r0.plannedSpending : 0;
  for (const x of r.records) {
    out.pots.push([x.cash, x.bonds, x.stocks]);
    const liquid = Math.max(0, x.liquid), prop = Math.max(0, x.propertyEquity), pk = x.pensionFund + x.pillar3a;
    out.m.push(ym2i(x.month)); out.liquid.push(liquid); out.prop.push(prop); out.pk.push(pk); out.total.push(liquid + prop + pk);
  }
  // #131: basis of the income tax per tax year (only plans with deductions)
  // #241: with the price index of December for the additional amount (prices of the start) in the details of a row
  out.taxBasis = new Map(r.records.filter(x => x.taxBasis).map(x => [x.month.slice(0, 4), { ...x.taxBasis, priceIndex: x.priceIndex }]));
  for (const e of r.events) {
    out.events.push({ m: ym2i(e.month), label: msgText(e), kind: e.kind, tick: TICK_KINDS.includes(e.kind), bad: e.kind === "emergencySale" || e.kind === "depleted" || e.kind === "liquidNegative" });
    if (e.kind === "pillar3aPayout") out.p3a.push({ m: ym2i(e.month), text: msgText(e) });
  }
  // Purchase, sale and emergency sale of properties for the timeline
  out.propEvents = (r.propertyEvents || []).filter(e => e.kind !== "renewal").map(e => ({ m: ym2i(e.month), kind: e.kind, property: e.property }));
  const s = r.summary;
  out.depleted = s.depleted ? ym2i(s.depleted) : null;
  out.minLiquid = s.minLiquid; out.minLiquidM = s.minLiquidMonth ? ym2i(s.minLiquidMonth) : startM();
  out.totalAtRetire = s.totalAtRetirement; out.pkPension = s.pensionFundMonthly;
  out.lumpNet = s.lumpsumNet; out.lumpTax = s.lumpsumTax; out.retireM = refMonth(state.pension.pk.at);
  return out;
}

/** #335: per row of the spending the amount per month with the estimated taxes (engine, independent of the preview). */
let spendTaxes = [], spendTaxSeq = 0, spendTaxTimer = 0;
function requestSpendTaxes() {
  clearTimeout(spendTaxTimer);
  spendTaxTimer = setTimeout(async () => {
    const seq = ++spendTaxSeq;
    let r = [];
    try { r = await Engine.call("spending_taxes", { plan: state, path: currentPath }); } catch { r = []; }
    if (seq !== spendTaxSeq) return;
    spendTaxes = r;
    document.querySelectorAll("[data-computed=spendTax]").forEach(el => { el.innerHTML = COMPUTED.spendTax(el.dataset.arg); });
  }, 150);
}
/** #335/AK1, AK3: text of the hint of row `i`. */
function spendTaxText(i) {
  const h = spendTaxes.find(x => x.row === +i);
  if (!h) return "";
  return h.monthly != null ? esc(tr("flows.withTax", { v: fmtInt(h.monthly), year: h.year })) : esc(tr("flows.taxUnknown", { reason: msgText(h.reason) }));
}

/** `data-preview` on <html>: «pending» while a preview is outstanding, otherwise «idle» (#111: signal for the user interface tests). */
function requestPreview() {
  requestPreview.n ??= 0;
  clearTimeout(previewTimer);
  document.documentElement.dataset.preview = "pending";
  const req = ++requestPreview.n;
  previewTimer = setTimeout(async () => {
    const seq = ++previewSeq;
    try {
      const r = await Engine.call("preview", { plan: state, path: currentPath });
      if (seq !== previewSeq) return;
      lastIssues = r.issues; previewError = r.error; lastSim = r.result ? adapt(r.result) : null; taxEstimates = r.taxEstimates || []; if (lastSim) { lastSim.p3aView = r.pillar3a || []; lastSim.wealthTax = r.wealthTax || []; } lastAhv = r.ahv || []; previewBasis = r.basis;
    } catch (e) {
      if (seq !== previewSeq) return;
      previewError = errText(e); lastSim = null; lastAhv = []; taxEstimates = [];
    }
    renderDerived();
    if (req === requestPreview.n) document.documentElement.dataset.preview = "idle"; // no newer request
  }, 120);
}

/** Validation messages of the engine plus notes from the preview. */
function collectIssues() {
  const v = lastIssues.map(i => ({ sev: i.severity === "error" ? "err" : "warn", sec: i.section, text: esc(msgText(i)) }));
  if (previewError && !v.some(x => x.sev === "err")) v.push({ sev: "err", sec: "general", text: esc(errText(previewError)) });
  const sc = seriesInfo && !seriesInfo.error && state.returns.source !== "fixed" && seriesInfo.currency;
  if (sc && sc !== state.project.currency) v.push({ sev: "warn", sec: "returns", text: tr("issues.seriesCurrency", { sc: esc(sc), esc: cur(), sc2: esc(sc) }) });
  if (lastSim) {
    if (lastSim.depleted !== null) v.push({ sev: "err", sec: "flows", text: tr("issues.previewDepleted", { ymShow: ymShow(i2ym(lastSim.depleted)), depleted: ageStr(lastSim.depleted) }) });
    for (const ev of lastSim.events) if (ev.kind === "emergencySale") v.push({ sev: "warn", sec: "realestate", text: tr("issues.previewEmergency", { ymShow: ymShow(i2ym(ev.m)), m: ageStr(ev.m) }) });
    // #340: liquid wealth below zero without an emergency sale
    for (const ev of lastSim.events) if (ev.kind === "liquidNegative") v.push({ sev: "warn", sec: "realestate", text: tr("issues.previewLiquidNegative", { ymShow: ymShow(i2ym(ev.m)), m: ageStr(ev.m) }) });
  }
  return v;
}

/** Adds missing parts so that the editor can show every valid project file. */
const SERIES_PATHS = ["flows.income", "flows.spending", "pension.pk.contribution", "pension.pk.interest", "wealth.stockShare", "wealth.reserveMonths", "realestate.emergencyMonths",
  "partner.income", "partner.pk.contribution", "partner.pk.interest"];
/** #236: Switch per person: the earned income ends with the milestone «Bezug Pensionskasse». */
const incomeEnds = path => `<div style="margin:-8px 0 12px">${Chk(path, tr("flows.incomeEndsAtRetirement"))}</div>`;
// #236/AK1: a new person's earned income ends with their pension fund payout
const newPartner = (pid = "B") => ({ income: { mode: "const", value: 0 }, incomeEndsAtRetirement: true,
  pk: { capital: 0, at: "retire2", lumpsum: 0, conversion: 0.05, contribution: { mode: "const", value: 0 }, interest: { mode: "const", value: 0.01 } },
  ahv: { monthly: 2000, at: "ahv2" } });
function newPropId(p = state) {
  const used = new Set(p.realestate.properties.map(q => q.id));
  let id; do { id = "obj" + Math.random().toString(36).slice(2, 7); } while (used.has(id));
  return id;
}
const FIXED_RESERVE_MONTHS = 3;
// #18: Plans with a strategy other than «Standard» and a reserve other than 3 months calculate with 3 months.
function reserveDiffers(p) {
  if ((p.withdrawal?.strategy ?? "standard") === "standard") return false;
  const r = p.wealth?.reserveMonths;
  return seriesValues(r).some(v => v !== FIXED_RESERVE_MONTHS);
}
/**
 * #61: Disclaimer. The short version must be confirmed at the first start; the confirmation is stored in the
 * settings (not in the plan) with the version of the text. If the text changes, increase the version: then the user is
 * asked again. The full text is in the help (`hilfe/de/00-einstieg.md`, section «@disclaimer»).
 */
/**
 * #395/AK4: Opens the dialog `d` modally and resolves with its `returnValue` once it is closed. As long as
 * `reopen(returnValue)` is true, the dialog opens again instead (disclaimer until it is confirmed). #111: the event
 * «close» arrives late; if the dialog is already open again (next question), the event belongs to the previous one.
 */
function dialogClosed(d, reopen = () => false) {
  d.returnValue = "";
  return new Promise(res => {
    d.onclose = () => {
      if (d.open) return;
      if (reopen(d.returnValue)) { d.returnValue = ""; d.showModal(); return; }
      res(d.returnValue);
    };
    d.showModal();
  });
}
const DISCLAIMER_VERSION = 2, DISCLAIMER_KEY = "disclaimerAccepted"; // #143/AK7: version 2 names tax and investment advice
let DISCLAIMER_SHORT;
onLanguage(() => DISCLAIMER_SHORT = tr("disclaimer.short"));
let DISCLAIMER_FOOT;
onLanguage(() => DISCLAIMER_FOOT = tr("disclaimer.foot"));
const disclaimerPending = () => Pref.get(DISCLAIMER_KEY, 0) !== DISCLAIMER_VERSION;
/** Shows the short version until the box is ticked and «Weiter» is pressed (Esc does not close the dialog). */
function disclaimerGate() {
  const d = $("#disclaimer"), check = $("#disclaimerCheck"), ok = $("#disclaimerOk");
  $("#disclaimerText").textContent = DISCLAIMER_SHORT;
  check.checked = false; ok.disabled = true;
  check.onchange = () => { ok.disabled = !check.checked; };
  d.oncancel = e => e.preventDefault();
  return dialogClosed(d, v => v !== "ok" || !check.checked).then(() => Pref.set(DISCLAIMER_KEY, DISCLAIMER_VERSION));
}
/** #270: Beta token. Without an activation only this dialog is reachable: no opening, creating or calculating of a plan.
 *  The engine checks the token and saves the activation. The development server needs no activation; its test access
 *  #beta (`asIfLocked`) behaves like an app without one and checks with the test key. */
let betaLocked = false, betaInfo = null;
async function betaGate(asIfLocked = false) {
  const status = asIfLocked ? { required: true, active: false } : await Engine.call("beta_status");
  if (!status.required || status.active) return;
  betaLocked = true; document.documentElement.dataset.beta = "open";
  const d = $("#beta"), input = $("#betaToken"), err = $("#betaErr"), ok = $("#betaOk");
  d.oncancel = e => e.preventDefault();
  await new Promise(res => {
    $("#betaForm").onsubmit = async e => {
      e.preventDefault();
      ok.disabled = true; err.textContent = "";
      try { betaInfo = await Engine.call("beta_activate", { token: input.value }); d.close(); res(); }
      catch (x) { err.textContent = errText(x); input.focus(); }
      finally { ok.disabled = false; }
    };
    d.showModal(); input.focus();
  });
  betaLocked = false; document.documentElement.dataset.beta = "ok";
}
/**
 * #309: Search for updates, only with consent. The setting `updateCheck` holds the answer (true/false); missing = not
 * asked yet. The question comes once after the beta activation, also for installations from before this function.
 * The app searches in the background (command `update_check`, which itself checks the consent) and shows a new version
 * with «Jetzt installieren» and «Später»; errors of the search stay in the log of the app.
 */
const UPDATE_KEY = "updateCheck";
const updateAsked = () => typeof Pref.get(UPDATE_KEY, null) === "boolean";
/** Asks once; Esc counts as «Nein». The answer is written before the search starts, which reads it from the file. */
async function updateConsentGate() {
  const closed = dialogClosed($("#updateAsk")); $("#updateYes").focus();
  const yes = await closed === "yes";
  Pref.cache[UPDATE_KEY] = yes;
  if (Engine.inApp) await Engine.call("settings_set", { key: UPDATE_KEY, value: yes }).catch(e => noteError(errText(e)));
  else Pref.set(UPDATE_KEY, yes);
  return yes;
}
/** Changes of the version: the release writes a JSON object per language; otherwise the text as it is. */
function updateNotes(notes) {
  if (!notes) return "";
  try { const j = JSON.parse(notes); if (j && typeof j === "object") return String(j[I18n.language()] ?? j.en ?? j.de ?? ""); } catch { /* plain text */ }
  return String(notes);
}
/** Shows a version found; installs only after the click, the app then starts again (in the app). */
function showUpdateOffer(offer) {
  const d = $("#updateOffer"), install = $("#updateInstall"), status = $("#updateStatus");
  $("#updateOfferText").textContent = tr("update.offerText", { version: offer.version });
  const notes = updateNotes(offer.notes);
  $("#updateNotes").textContent = notes; $("#updateNotesBox").hidden = !notes;
  status.textContent = ""; install.disabled = false;
  install.onclick = async e => {
    e.preventDefault();
    install.disabled = true; status.textContent = tr("update.installing");
    try { if (Engine.inApp) await Engine.call("update_install"); }
    catch (x) {
      d.close();
      const key = x?.key === "update.badSignature" ? x.key : "update.failed";
      ask(tr("update.failedTitle"), `<p>${esc(tr(key, { reason: x?.reason ?? errText(x) }))}</p>`);
    }
  };
  d.showModal();
}
async function updateSearch() {
  if (Pref.get(UPDATE_KEY, false) !== true) return;
  let offer = null;
  try { offer = await Engine.call("update_check"); } catch { /* AK5: no message; the app logs the error */ }
  if (offer?.version) showUpdateOffer(offer);
}
/** #74: Setting «notice about the cash reserve shown»; the notice appears only when an affected plan is loaded for the first time. */
const RESERVE_NOTICE_KEY = "reserveNoticeShown";
async function reserveNotice(p) {
  if (!reserveDiffers(p) || Pref.get(RESERVE_NOTICE_KEY, false)) return;
  Pref.set(RESERVE_NOTICE_KEY, true);
  await ask(tr("reserve.title"), `<p>${tr("reserve.text", { fixedReserveMonths: FIXED_RESERVE_MONTHS, fixedReserveMonths2: FIXED_RESERVE_MONTHS })}</p><p>${tr("reserve.note")}</p>`);
}
function normalize(p) {
  delete p.conventions;
  p.withdrawal ??= { strategy: "standard" };
  p.withdrawal.buckets ??= { cashYears: 2, bondYears: 6, refillThreshold: 0, reserveMonths: 3 };
  p.withdrawal.buckets.reserveMonths ??= 3;
  p.withdrawal.fixedRate ??= { rate: 0.04 };
  p.withdrawal.guardrails ??= { initialRate: 0.05, upper: 0.2, lower: 0.2, adjust: 0.1 };
  p.withdrawal.vpw ??= { horizonAge: 100, realReturn: 0.02 };
  p.withdrawal.endowment ??= { rate: 0.04, smoothing: 0.3 };
  p.withdrawal.floor ??= 0; p.withdrawal.ceiling ??= 0;
  // Milestone «Alter von» without a person (created when switching from «Datum»): use the first person
  for (const m of p.milestones || []) if (m.kind === "age") { m.person ??= p.household?.persons?.[0]?.id; m.years ??= 65; }
  p.household.married ??= true; p.household.ahvCoupleCap ??= 3780;
  if (!p.household.persons[1]) delete p.partner;
  p.taxes.investmentYield ??= { stocks: 0, bonds: 0 }; // #149/AK5: existing plans open with 0 %
  if (p.taxes.couple) p.taxes.couple = { income: p.taxes.couple.income ?? [], wealth: p.taxes.couple.wealth ?? [], capital: p.taxes.couple.capital ?? [] };
  p.scenarios ??= { sweeps: [] }; p.scenarios.sweeps ??= [];
  p.flows.extras ??= [];
  p.pillar3a ??= [];
  for (const a of p.pillar3a) { a.payouts ??= []; a.use ??= "wealth"; a.contribution ??= 0; a.rate ??= 0; a.balance ??= 0; }
  p.realestate ??= {}; p.realestate.properties ??= [];
  for (const q of p.realestate.properties) if (q.status !== "rent") q.sell ??= "never";
  p.realestate.emergencyMonths ??= 0;
  p.returns.extrapolation ??= { method: "fixed", range: 30 };
  p.returns.bootstrap ??= { paths: 50000, block: 12, seed: 42 };
  // #100: new plans follow the suggested values of the stock index (`auto`); upgrade_plan sets older ones.
  // #132: `sampler` = method of random sampling (montecarlo::SAMPLER); upgrade_plan marks older plans
  p.returns.parametric ??= { paths: 50000, mu: 0.07, sigma: 0.15, df: 6, jumpLambda: 0.05, jumpMu: -0.3, jumpSigma: 0.15, auto: true, sampler: 1 };
  p.returns.parametric.seed ??= 42; p.returns.bootstrap.seed ??= 42;
  p.returns.parametric.auto ??= p.returns.source !== "parametric";
  p.returns.fixed.saron ??= 0;
  // #284: real wage growth for the AHV mixed index (engine default 0.5 %)
  p.returns.realWageGrowth ??= 0.005;
  // #69: investment strategy (older plans: taken over from the time series, see upgrade_plan)
  p.returns.strategy ??= { stocks: "worldJst", bonds: "ch" };
  p.returns.strategy.weights ??= { ch: 0.2, usa: 0.4, eu: 0.3, apac: 0.1 };
  for (const k of ["stocks", "bonds", "inflation", "saron"]) {
    const v = p.returns.fixed[k];
    if (v && typeof v === "object" && v.mode === "const") p.returns.fixed[k] = v.value;
  }
  for (const path of SERIES_PATHS) {
    const ks = path.split("."), last = ks.pop(), o = ks.reduce((a, k) => a?.[k], p);
    if (o == null) continue;
    const v = o[last];
    if (v == null || typeof v === "number") o[last] = { mode: "const", value: v ?? 0 };
  }
  for (const pr of p.realestate.properties) {
    // #306: no inflation flags filled in: missing means «with inflation» (rent: until moving in)
    pr.id ??= newPropId(p); pr.fixCosts ??= 0;
    if (pr.status === "rent") continue;
    pr.mortgage ??= { tranches: [] };
    for (const t of pr.mortgage.tranches) { t.name ??= tr("mortgage.tranche"); t.after ??= "renew"; t.periods = t.periods.map(d => newPeriod(d)); }
  }
  return p;
}

/**
 * Takes over a loaded plan: first bring it up to date (#52, #51; show notes), then
 * normalize it. Returns the notes.
 */
async function adopt(plan, fromFile = true) {
  let notes = [];
  // #233/AK4: the affordability of an older file (before the upgrade, which leaves it as it is)
  const fileAfford = fromFile ? plan?.realestate?.affordability : null;
  try { const r = await Engine.call("upgrade_plan", { plan }); plan = r.plan; notes = r.notes || []; hiddenFound = r.hidden || []; }
  catch { /* without the engine: take over unchanged */ }
  state = normalize(plan);
  sortDated(); // #343/AK4: rows out of order stand sorted (the engine orders them by date as well)
  taxSwitch = null; taxOpen.settings = taxOpen.expert = taxOpen.infl = null; // #272: only for the plan of the switch
  delete state.realestate.affordability;
  const adopted = adoptAffordability(fileAfford);
  if (adopted) notes.push(adopted);
  restoreOpt();
  return notes;
}
async function showNotes(notes) {
  if (notes?.length) await ask(tr("notes.title"), `<p>${tr("notes.intro")}</p><ul>${notes.map(n => `<li>${esc(msgText(n))}</li>`).join("")}</ul>`);
  await offerHiddenReset();
}
/** #333/AK6: fields of the opened plan without an input in the app whose value is not neutral (from `upgrade_plan`). */
let hiddenFound = [];
/** #333/AK6: names such values with label and value and offers to reset them (they act, but the app shows no field). */
async function offerHiddenReset() {
  const found = hiddenFound; hiddenFound = [];
  if (!found.length || !state) return;
  const show = h => typeof h.value === "number" ? fmtNum(h.value, 4) : esc(JSON.stringify(h.value));
  const list = found.map(h => `<li data-hidden="${esc(h.path)}"><b>${esc(tr(`hidden.${h.path}`))}</b> = ${show(h)}</li>`).join("");
  const reset = await ask(tr("hidden.title"), `<p>${tr("hidden.intro")}</p><ul>${list}</ul>`, null, tr("hidden.reset"), tr("hidden.keep"));
  if (reset !== true) return;
  for (const h of found) setP(h.path, undefined);
  markDirty(); History.commit(); renderSection(); refresh();
}

async function refreshLibrary() {
  try { library = await Engine.call("library_list"); }
  catch (e) { library = { error: errText(e), entries: [] }; }
  if (current === "returns") renderSection();
}

/** #69: Reference to the time series of the plan: the investment strategy (`strategy:<JSON>`), for older plans the file. */
function seriesRef() {
  const r = state.returns;
  return r.series || (r.strategy ? "strategy:" + JSON.stringify(r.strategy) : null);
}
// #100: Parameters of the stock model with suggested values per stock index (field → display)
const PARAM_KEYS = { mu: "pct", sigma: "pct", df: "num", jumpLambda: "num", jumpMu: "pct", jumpSigma: "pct" };
const paramSuggestion = () => seriesInfo && !seriesInfo.error ? seriesInfo.parametric?.stocks ?? null : null;
const fmtParam = (k, v) => PARAM_KEYS[k] === "pct" ? `${fmtPct(v)} %` : fmtNum(+v, 2);
/** #100: If the parameters follow the index (`auto`), take over the suggested values of the chosen index. Without
 *  change mark and without a step of its own in the history (the current step gets the same values): the engine
 *  calculates with the suggested values anyway when `auto` is set. */
function followSuggestion() {
  const q = state?.returns.parametric, s = paramSuggestion();
  if (!q?.auto || !s) return;
  const vals = Object.fromEntries(Object.keys(PARAM_KEYS).map(k => [k, s[k]]));
  if (Object.keys(vals).every(k => q[k] === vals[k])) return;
  Object.assign(q, vals);
  History.patch(o => { if (o.returns?.parametric?.auto) Object.assign(o.returns.parametric, vals); });
}
let seriesInfoRef;
async function refreshSeriesInfo() {
  seriesInfo = null;
  const s = seriesRef();
  seriesInfoRef = s;
  if (s) {
    try { seriesInfo = await Engine.call("series_info", { path: s, planPath: currentPath, inflationFrom: limits().inflationFrom }); }
    catch (e) { seriesInfo = { error: errText(e), code: e?.code }; }
  }
  if (seriesInfoRef !== s) return; // a newer query is running
  followSuggestion();
  // Which fields «Simulation» shows depends on the time series.
  if (current === "returns") renderSection(); else renderDerived();
}
