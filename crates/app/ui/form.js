// VivaPlan user interface: form building blocks, required inputs, messages at the fields and at the counters of the navigation (#318, #486; order of loading in index.html).
"use strict";

// ---------- Form building blocks ----------
const UNIT = { chf: () => cur(), chfopt: () => cur(), chfyear: () => cur(), pct: () => "%", pctopt: () => "%", months: () => tr("unit.months"), years: () => tr("unit.years"), num: () => "" };
// #232: `chfyear` is an amount per year in the field, stored per month (field value / months, #342: `yearMonths`).
/** #342: start month of a row of an income; the row «ab Start» stands for the whole start year (amount per year at the start). */
const yearRowStart = r => r?.from === "start" ? Math.floor(startM() / 12) * 12 : refMonth(r?.from);
/**
 * #342: months the amount per year of a field covers: a row of a time series from its start up to the next row,
 * at most up to the end of its year (the amount per month then stays until the next row); any other field 12.
 */
function yearMonths(path) {
  const m = /^(.+\.rows)\.(\d+)\.value$/.exec(path || ""), rows = m ? getP(m[1]) : null;
  const a = Array.isArray(rows) ? yearRowStart(rows[+m[2]]) : NaN;
  if (!Number.isFinite(a)) return 12;
  return Math.min(...rows.map(yearRowStart).filter(x => x > a), Math.floor(a / 12) * 12 + 12) - a;
}
/** #342: rows of a course per year (`chfyear`): the incomes of both persons. */
const isYearRows = path => /^(flows|partner)\.income\.rows$/.test(path || "");
/**
 * #343: lists whose rows have a date or a year, each as [path, month of a row]; the further places of residence
 * only (the first row, `taxes.location`, stays on top). Not here: milestones, periods of a mortgage.
 */
function datedLists(p = state) {
  const out = [];
  for (const path of SERIES_PATHS) {
    const s = path.split(".").reduce((a, k) => a?.[k], p);
    if (Array.isArray(s?.rows)) out.push([path + ".rows", r => refMonth(r.from)]);
    if (Array.isArray(s?.points)) out.push([path + ".points", pointMonth]);
  }
  out.push(["flows.extras", x => refMonth(x.date)], ["taxes.relocations", r => refMonth(r.from)],
    ["taxes.deductions", r => refMonth(r.from ?? "start")], ["taxes.wealthDeductions", r => refMonth(r.from ?? "start")],
    ["taxes.oneOffDeductions", x => +x.year * 12], ["taxes.oneOffWealthDeductions", x => +x.year * 12]);
  return out;
}
/**
 * #343/AK1–AK4: sorts every list with a date by it, the earliest row on top; stable (same month: the order stays,
 * rows without a point in time at the end). A list with an invalid input waits. Returns whether a row moved.
 */
function sortDated() {
  let moved = false;
  for (const [path, month] of datedLists()) {
    const rows = getP(path);
    if (!Array.isArray(rows) || rows.length < 2 || [...invalidFields.keys()].some(k => k.startsWith(path + "."))) continue;
    const key = r => { const m = month(r); return Number.isFinite(m) ? m : Infinity; };
    const order = rows.map((r, i) => [key(r), i]).sort((a, b) => a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : a[1] - b[1]).map(x => x[1]);
    if (order.every((j, i) => j === i)) continue;
    const old = rows.slice();
    order.forEach((j, i) => { rows[i] = old[j]; });
    if (path === "taxes.deductions") { // #241: shown details follow their row
      const at = j => order.indexOf(j), ex = [...dedExtraShown], op = [...dedDetailsOpen];
      dedExtraShown.clear(); ex.forEach(j => dedExtraShown.add(at(+j)));
      dedDetailsOpen.clear(); op.forEach(j => dedDetailsOpen.add(String(at(+j))));
    }
    moved = true;
  }
  return moved;
}
/** #342/AK5: rows inserted, removed or moved keep their amounts per year, the amounts per month are calculated anew. */
function keepYearly(rowsPath, change) {
  if (!isYearRows(rowsPath)) return change();
  const before = (getP(rowsPath) || []).map((r, i) => [r, r.value * yearMonths(`${rowsPath}.${i}.value`)]);
  change();
  const now = getP(rowsPath) || [];
  for (const [r, y] of before) { const i = now.indexOf(r); if (i >= 0 && Number.isFinite(y)) r.value = y / yearMonths(`${rowsPath}.${i}.value`); }
  document.querySelectorAll("[data-permonth]").forEach(x => { if (x.dataset.permonth.startsWith(rowsPath + ".")) x.textContent = perMonthText(getP(x.dataset.permonth)); });
}
function showVal(type, v, path) {
  if (type === "chf") return fmtInt(v ?? 0);
  if (type === "chfyear") return fmtInt((v ?? 0) * yearMonths(path));
  if (type === "chfopt") return v == null ? "" : fmtInt(v);
  if (type === "pct") return fmtPct(v ?? 0);
  if (type === "pctopt") return v == null ? "" : fmtPct(v); // #307: empty = suggested value
  if (type === "month") return v == null || v === "" ? "" : ymShow(v); // #471: no date = empty field with placeholder, not «—»
  return v ?? "";
}
// ---------- Required inputs (#14; list in docs/Pflichteingaben.md) ----------
const REQUIRED_PATHS = [/^household\.persons\.\d\.(name|birth)$/, /^household\.ahvCoupleCap$/, /^(partner|pension)\.pk\.(capital|conversion|lumpsum)$/,
  /^(partner|pension)\.ahv\.monthly$/, /^wealth\.(stocks|bonds|cash)$/, /^taxes\.multiplier$/];
const isRequired = path => REQUIRED_PATHS.some(r => r.test(path));
const reqMark = path => isRequired(path) ? ` <span class="req" title="${tr("field.required")}">*</span>` : "";
/** Values entered by the user that cannot be read (field path → section and message); the plan keeps the last valid value. */
const invalidFields = new Map();
/** Shows error messages of the engine and invalid inputs directly at the field. */
// #57: While typing in a field, everything waits (preview, computed values, messages, checklist); only when
// leaving it (Tab, click elsewhere, Enter) is the plan recalculated and the message at the field shown or removed.
let heldField = null, heldShown = false, pendingRefresh = false;
function holdField(el) {
  if (heldField === el.dataset.path) return;
  heldField = el.dataset.path;
  heldShown = !!(el.closest(".inp") || el).nextElementSibling?.classList.contains("ferr") || el.classList.contains("invalid");
}
function releaseField(el) {
  if (heldField !== el.dataset.path) return;
  heldField = null;
  el.classList.toggle("invalid", invalidFields.has(el.dataset.path));
  if (pendingRefresh) { pendingRefresh = false; scheduleRefresh(); }
  applyFieldIssues();
}
function applyFieldIssues() {
  document.querySelectorAll("#main .ferr").forEach(e => e.remove());
  const msgs = new Map();
  for (const i of lastIssues) if (i.field && i.severity === "error" && !msgs.has(i.field)) msgs.set(i.field, msgText(i));
  for (const [path, i] of invalidFields) msgs.set(path, i.message);
  if (heldField) { if (!msgs.has(heldField)) heldShown = false; else if (!heldShown) msgs.delete(heldField); }
  for (const [path, text] of msgs) {
    const el = [...document.querySelectorAll("#main [data-path]")].find(x => x.dataset.path === path);
    if (el) (el.closest(".inp") || el).insertAdjacentHTML("afterend", `<span class="ferr" role="alert">${esc(text)}</span>`);
  }
}
/** All errors of the plan: invalid inputs and errors of the engine (freshly validated). */
async function planErrors() {
  const list = [...invalidFields].map(([field, i]) => ({ section: i.section, message: i.message, field }));
  try { for (const i of await Engine.call("validate", { plan: state, path: currentPath })) if (i.severity === "error") list.push(i); }
  catch (e) { list.push({ section: "general", message: errText(e) }); }
  return list;
}
/** `true` (with a message and a jump to the first error) if the plan has errors: «Simulation starten» and «Optimieren» are then blocked. */
async function blockedByErrors() {
  const errs = await planErrors();
  if (!errs.length) return false;
  const first = errs[0], sec = SECTIONS.find(s => s.id === first.section) || SECTIONS[0];
  if (!$("#results").hidden) showResults(false);
  goto(sec.id);
  toast(tr("errors.blocked", { length: errs.length, title: sec.title, message: msgText(first) }));
  document.documentElement.dataset.blocked = String(errs.length);
  return true;
}
/** #337: kind of field per type: the kind sets the width (CSS `.inp.k-<kind>`), the same everywhere. */
const FIELD_KIND = { chf: "amount", chfopt: "amount", chfyear: "amount", pct: "pct", pctopt: "pct", month: "month", years: "years", months: "num", num: "num", text: "text" };
/**
 * #499/AK7: number fields for which the engine accepts no negative value: they open the keypad of small devices. It has no
 * minus on iOS, so every other number field (and a date, for its point) opens the full keyboard. The e2e test asks the engine.
 */
const KEYPAD_PATHS = [/^household\.ahvCoupleCap$/, /^(pension|partner)\.(pk\.(capital|lumpsum|conversion)|ahv\.monthly)$/, /^pillar3a\.\d+\.(balance|contribution|payouts\.\d+\.amount)$/,
  /^(flows|partner)\.income\.(value|rows\.\d+\.value)$/, /^flows\.spending\.(value|rows\.\d+\.value)$/, /^wealth\.(stocks|bonds|cash|(stockShare|reserveMonths)\.(value|rows\.\d+\.value))$/,
  /^taxes\.(multiplier|investmentYield\.\w+|(income|wealth|capital)\.\d+\.\d+)$/, /^realestate\.properties\.\d+\.mortgage\.tranches\.\d+\.(amount|periods\.\d+\.term)$/,
  /^withdrawal\.(floor|ceiling|fixedRate\.rate|buckets\.(cash|bond)Years|endowment\.\w+|guardrails\.\w+)$/, /^returns\.(bootstrap\.\w+|parametric\.(paths|seed|df|sigma|jumpLambda|jumpSigma))$/, /^milestones\.\d+\.years$/];
const keypad = path => KEYPAD_PATHS.some(r => r.test(path)) ? ' inputmode="decimal"' : "";
function F(path, label, type = "chf", o = {}) {
  const v = getP(path), unit = o.unit ?? (UNIT[type] ? UNIT[type]() : "");
  const cls = ["chf", "chfopt", "chfyear", "pct", "pctopt", "num", "months", "years"].includes(type) ? "num" : "";
  const input = `<div class="inp${FIELD_KIND[type] ? ` k-${FIELD_KIND[type]}` : ""}"><input class="${cls}" data-path="${path}" data-type="${type}"${cls ? keypad(path) : ""}${o.int ? ' data-int="1"' : ""}${o.size ? ` size="${o.size}"` : ""} value="${esc(showVal(type, v, path))}" ${type === "month" ? `placeholder="${tr("input.datePlaceholder")}"` : ""}>${unit ? `<span class="unit">${unit}</span>` : ""}</div>${type === "chfyear" ? perMonth(path) : ""}`;
  if (o.bare) return input;
  return `<label class="field"><span>${label}${reqMark(path)}</span>${input}${o.hint ? `<span class="computed">${o.hint}</span>` : ""}</label>`;
}
function Sel(path, opts, o = {}) {
  const v = getP(path);
  return `<select class="plain" data-path="${path}" data-type="select" ${o.rerender ? "data-rerender=1" : ""}>${opts.map(([k, l]) => `<option value="${esc(k)}" ${k === v ? "selected" : ""}>${esc(l)}</option>`).join("")}</select>`;
}
function Chk(path, label, o = {}) { return `<label class="check"><input type="checkbox" data-path="${path}" data-type="bool" ${getP(path) ? "checked" : ""} ${o.rerender ? "data-rerender=1" : ""}> ${label}</label>`; }
function Ref(path, o = {}) {
  const v = getP(path), date = isYM(v);
  const opts = state.milestones.map(ms => `<option value="${esc(ms.id)}" ${ms.id === v ? "selected" : ""}>${esc(msLabel(ms))}</option>`).join("");
  return `<div class="refwrap"><select class="plain" data-path="${path}" data-type="ref">
    ${o.never ? `<option value="never" ${v === "never" ? "selected" : ""}>${tr("ref.never")}</option>` : ""}
    ${o.afterSale ? `<option value="afterSale" ${v === "afterSale" ? "selected" : ""}>${tr("ref.afterLastSale")}</option>` : ""}
    ${o.afterSale ? state.realestate.properties.filter(q => q.status !== "rent" && q.id !== o.self).map(q => `<option value="afterSale:${esc(q.id)}" ${v === "afterSale:" + q.id ? "selected" : ""}>${tr("ref.afterSaleOfName", { name: esc(q.name) })}</option>`).join("") : ""}
    <optgroup label="${tr("ref.milestone")}">${opts}</optgroup>
    <option value="__date" ${date ? "selected" : ""}>${tr("ref.fixedDate")}</option></select>
    ${date ? F(path, "", "month", { bare: true }) : ""}</div>`;
}
/** #243: a course as an object (a plain number becomes a constant, also the course of factors). */
function seriesDef(path) {
  let s = getP(path);
  if (s == null || typeof s !== "object") { s = { mode: "const", value: +s || 0 }; setP(path, s); }
  return s;
}
/** #243: selector of the form of a course. */
function seriesForms(path, mode, forms = SERIES_FORMS) {
  return `<div class="seg">${forms.map(f => `<button class="${f === mode ? "on" : ""}" data-action="series-mode" data-path="${path}" data-mode="${f}">${formName(f)}</button>`).join("")}</div>`;
}
const personLabel = (p, i) => p.name || tr("milestones.person") + (i + 1);
/** #243: point in time of a support point: age of a person, milestone or fixed date (with the age or the date beside it). */
function PointWhen(path) {
  const p = getP(path), persons = state.household.persons;
  const cur = p.age != null ? `age:${p.person ?? persons[0].id}` : isYM(p.at) ? "__date" : p.at;
  const opt = (v, l) => `<option value="${esc(v)}" ${v === cur ? "selected" : ""}>${esc(l)}</option>`;
  return `<div class="refwrap"><select class="plain" data-path="${path}" data-type="point">
    <optgroup label="${tr("series.age")}">${persons.map((x, i) => opt(`age:${x.id}`, tr("series.ageOf", { name: personLabel(x, i) }))).join("")}</optgroup>
    <optgroup label="${tr("ref.milestone")}">${state.milestones.map(ms => opt(ms.id, msLabel(ms))).join("")}</optgroup>
    ${opt("__date", tr("ref.fixedDate"))}</select>
    ${p.age != null ? F(path + ".age", "", "years", { bare: true }) : isYM(p.at) ? F(path + ".at", "", "month", { bare: true }) : ""}</div>`;
}
/** #243: «age:<person>», a milestone or «__date»; the point in time stays the same where it can. */
function setPointWhen(p, v) {
  const m = pointMonth(p), known = Number.isFinite(m) ? m : startM();
  delete p.at; delete p.age; delete p.person;
  if (v.startsWith("age:")) {
    const pid = v.slice(4);
    p.age = Math.max(0, Math.round(ageAt(known, pid) * 100) / 100);
    if (pid !== state.household.persons[0].id) p.person = pid;
  } else p.at = v === "__date" ? i2ym(known) : v;
}
/** #243: one support point: label, point in time, value and optionally a delete button. */
function PointRow(path, type, ab, del = "") {
  return `<div class="row${type === "chfyear" ? " peryear" : ""}" data-point="${path}"><span class="ab">${ab}</span>${PointWhen(path)}${F(path + ".value", "", type, { bare: true })}${del || "<span></span>"}</div>`;
}
/** Input fields of a course in its form (#243: also straight line, table and factor). */
function seriesBody(path, type) {
  const s = seriesDef(path);
  if (s.mode === "timed") return `<div class="rows">${s.rows.map((r, i) => `<div class="row${type === "chfyear" ? " peryear" : ""}${path === "flows.spending" ? " withtax" : ""}"><span class="ab">${tr("common.from")}</span>${Ref(`${path}.rows.${i}.from`)}${F(`${path}.rows.${i}.value`, "", type, { bare: true })}${spendTaxSpan(path, i)}<button class="btn ghost small" title="${tr("series.removeRow")}" data-action="row-del" data-path="${path}.rows" data-i="${i}">✕</button></div>`).join("")}
    <div><button class="btn small" data-action="row-add" data-path="${path}.rows">${tr("series.addRow")}</button></div></div>`;
  if (s.mode === "linear") return `<div class="rows" data-form="linear">${PointRow(path + ".start", type, tr("series.linearFrom"))}${PointRow(path + ".end", type, tr("series.linearTo"))}</div>`;
  if (s.mode === "table") {
    const pts = s.points || [], step = s.interpolation === "step";
    return `<div class="rows" data-form="table">${pts.map((_, i) => PointRow(`${path}.points.${i}`, type, tr("series.at"),
      pts.length > 1 ? `<button class="btn ghost small" title="${tr("series.removePoint")}" data-action="row-del" data-path="${path}.points" data-i="${i}">✕</button>` : "")).join("")}
      <div class="sfoot"><button class="btn small" data-action="point-add" data-path="${path}.points">${tr("series.addPoint")}</button>
      <span class="computed">${tr("series.between")}</span><div class="seg"><button class="${step ? "" : "on"}" data-action="set" data-path="${path}.interpolation" data-value="linear">${tr("series.interpLinear")}</button><button class="${step ? "on" : ""}" data-action="set" data-path="${path}.interpolation" data-value="step">${tr("series.interpStep")}</button></div></div></div>`;
  }
  if (s.mode === "factor") {
    const f = seriesDef(path + ".factor");
    return `<div class="rows" data-form="factor">${F(path + ".base", tr("series.base"), type)}
      <div class="shead sub"><span class="t">${tr("series.factor")}</span>${seriesForms(path + ".factor", f.mode, ["const", "timed", "linear", "table"])}</div>${seriesBody(path + ".factor", "pct")}</div>`;
  }
  if (s.mode === "curve") {
    const when = tr(s.eval === "monthly" ? "series.evalMonthly" : "series.evalYearly");
    return `<div class="rows" data-form="curve"><p class="computed shint">${tr("series.curveReadOnly", { input: esc(stateName(s.input)), eval: when })}</p>
      ${(s.points || []).map(p => `<div class="row" data-point="${path}"><span class="ab">${tr("series.at")}</span><span>${esc(stateValue(s.input, p?.[0]))}</span><span>${esc(miniValue(type, +p?.[1] || 0))}</span><span></span></div>`).join("")}</div>`;
  }
  return `<div class="rows">${F(path + ".value", tr("series.value"), type)}${spendTaxSpan(path, 0, true)}</div>`;
}
/** #335: placeholder of the hint «mit Steuern» next to a row of the spending (filled by the engine's estimate). */
function spendTaxSpan(path, i, single = false) {
  return path === "flows.spending" ? `<span class="computed spendtax${single ? " single" : ""}" data-computed="spendTax" data-arg="${i}">${spendTaxText(i)}</span>` : "";
}
function Series(path, label, type, note = "", hint = "") {
  const s = seriesDef(path);
  // #218: a characteristic curve has no course over time, hence no mini chart.
  const mini = isCurve(s) ? "" : `<div class="miniwrap"><svg class="mini zoomable" data-mini="${path}" data-type="${type}"></svg><div class="tip"></div>
      <div class="minizoom">${zoomButtons("mini-zoom", miniZoom[path]?.years, `data-path="${path}"`)}<span>${tr(touchDevice() ? "series.zoomHintTouch" : "series.zoomHint")}</span></div></div>`;
  return `<div class="series"><div class="shead"><span class="t">${label}</span><span class="computed">${note}</span>
    ${seriesForms(path, s.mode)}</div>${hint ? `<p class="computed shint">${hint}</p>` : ""}
    <div class="sbody">${seriesBody(path, type)}${mini}</div></div>`;
}
/**
 * #243: support points of a course sorted by time (a step's rows, the ends of a line or the table);
 * #410: of a factor the support points of its course of factors times the base.
 */
function seriesPoints(s) {
  const pts = s.mode === "timed" ? (s.rows || []).map(r => ({ at: r.from, value: r.value }))
    : s.mode === "linear" ? [s.start, s.end].filter(Boolean) : s.mode === "table" ? s.points || []
    : s.mode === "factor" ? seriesPoints(Object(s.factor)).map(p => ({ ...p, value: +((+s.base || 0) * (+p.value || 0)).toPrecision(10) })) : [];
  return pts.map(p => ({ ...p })).filter(p => Number.isFinite(pointMonth(p))).sort((x, y) => pointMonth(x) - pointMonth(y));
}
/** #410: 12 significant digits, so a course divided by the base comes back exactly when multiplied again (rounded to 10 digits). */
const scaleValues = (s, base) => JSON.parse(JSON.stringify(s), (key, v) => key === "value" && typeof v === "number" ? +(v / base).toPrecision(12) : v);
/**
 * #243: a course converted to another form, as close to the old values as the form allows: steps, line and table
 * take over the support points, a factor takes the value at the simulation start as base and the course divided by it
 * (#410: the first value other than 0 if it is 0 at the start).
 */
function convertSeries(s, mode) {
  const a = startM(), first = seriesAt(s, a), pts = seriesPoints(s), endM = msMonth("end");
  if (mode === "const") return { mode, value: s.mode === "timed" ? s.rows?.[0]?.value ?? 0 : first };
  if (mode === "timed") {
    const rows = pts.filter(p => pointMonth(p) > a).map(p => ({ from: p.age != null ? i2ym(pointMonth(p)) : p.at, value: p.value }));
    return { mode, rows: [{ from: "start", value: first }, ...rows] };
  }
  if (mode === "linear") return pts.length > 1 ? { mode, start: pts[0], end: pts[pts.length - 1] }
    : { mode, start: { at: "start", value: first }, end: { at: "end", value: Number.isFinite(endM) ? seriesAt(s, endM) : first } };
  const src = s.mode === "factor" ? Object(s.factor) : s; // #410: a factor keeps the steps of its course of factors
  if (mode === "table") return { mode, interpolation: src.mode === "timed" || src.interpolation === "step" ? "step" : "linear", points: pts.length ? pts : [{ at: "start", value: first }] };
  // #410: with 0 at the simulation start the first value other than 0 is the base, so the course is kept
  const base = first || pts.find(p => p.value)?.value || 0;
  return { mode, base, factor: base && s.mode !== "const" && s.mode !== "factor" ? scaleValues(s, base) : { mode: "const", value: 1 } };
}
/** #232: The amount per month next to a field per year («= 10 000 / Monat»). */
const perMonthText = v => tr("flows.perMonth", { v: fmtInt(v ?? 0) });
const perMonth = path => `<span class="computed permonth" data-permonth="${path}">${perMonthText(getP(path))}</span>`;
const C = (key, arg = "") => `<span class="computed" data-computed="${key}" data-arg="${arg}"></span>`;

// ---------- #486: messages of a section at the counter in the navigation ----------
/** Messages of the sections from the last update (`collectIssues`), the counter the tooltip belongs to (its section). */
let navVals = [], navTipSec = null;
const NAV_TIP_MAX = 5, NAV_TIP_MARGIN = 8;
/** Messages of section `sec` in the order of the preview (errors first). */
const sectionIssues = (sec, vals = navVals) => vals.filter(v => v.sec === sec).sort((a, b) => (a.sev === "err" ? 0 : 1) - (b.sev === "err" ? 0 : 1));
function navTipEl() {
  let t = $("#navTip");
  if (!t) { t = document.createElement("div"); t.id = "navTip"; t.setAttribute("role", "tooltip"); t.hidden = true; document.body.append(t); }
  return t;
}
/** #486/AK1: at most five messages in the words of the preview, then «… und N weitere». */
function navTipHtml(sec) {
  const list = sectionIssues(sec), more = list.length - NAV_TIP_MAX;
  return `<ul>${list.slice(0, NAV_TIP_MAX).map(v => `<li class="${v.sev}"><span class="ic">${v.sev === "err" ? "!" : "▲"}</span><span>${v.text}</span></li>`).join("")}</ul>`
    + (more > 0 ? `<div class="more">${tr("nav.issuesMore", { n: fmtInt(more) })}</div>` : "");
}
/** #486/AK3: next to the counter, kept inside the window. */
function placeNavTip(t, badge) {
  const r = badge.getBoundingClientRect(), w = t.offsetWidth, h = t.offsetHeight;
  const left = Math.max(NAV_TIP_MARGIN, Math.min(r.right + NAV_TIP_MARGIN, window.innerWidth - w - NAV_TIP_MARGIN));
  const top = Math.max(NAV_TIP_MARGIN, Math.min(r.top, window.innerHeight - h - NAV_TIP_MARGIN));
  t.style.left = `${left}px`; t.style.top = `${top}px`;
}
const navBadge = sec => $(`#nav .badge[data-sec="${sec}"]`);
function showNavTip(sec) {
  const badge = navBadge(sec), t = navTipEl();
  if (!badge || !sectionIssues(sec).length) return hideNavTip();
  navTipSec = sec; t.innerHTML = navTipHtml(sec); t.hidden = false; placeNavTip(t, badge);
}
/** Hides the tooltip; `true` if it was shown (Esc). */
function hideNavTip() {
  const t = $("#navTip"), was = !!t && !t.hidden;
  if (t) t.hidden = true;
  navTipSec = null;
  return was;
}
/** #486/AK3: the shown tooltip follows every change of the messages. */
function updateNavTip(vals) {
  navVals = vals;
  if (navTipSec) showNavTip(navTipSec);
}
document.addEventListener("mouseover", e => { const b = e.target.closest?.("#nav .badge"); if (b && b.dataset.sec !== navTipSec) showNavTip(b.dataset.sec); });
document.addEventListener("mouseout", e => { const b = e.target.closest?.("#nav .badge"); if (b && !b.contains(e.relatedTarget) && document.activeElement !== b) hideNavTip(); });
document.addEventListener("focusin", e => { if (e.target.matches?.("#nav .badge")) showNavTip(e.target.dataset.sec); });
document.addEventListener("focusout", e => { if (e.target.matches?.("#nav .badge")) hideNavTip(); });
document.addEventListener("keydown", e => {
  if ((e.key === "Enter" || e.key === " ") && e.target.matches?.("#nav .badge")) { e.preventDefault(); e.target.click(); }
});
/** Element of field `path` in the open section. */
const fieldEl = path => [...document.querySelectorAll("#main [data-path]")].find(x => x.dataset.path === path);
/**
 * #486/AK2: opens the section and focuses the first field with a message; without such a field the preview opens with
 * the messages (an open help that covers it closes).
 */
function openSectionIssues(sec) {
  const list = sectionIssues(sec);
  hideNavTip();
  goto(sec);
  const el = list.map(v => v.field && fieldEl(v.field)).find(Boolean);
  if (el) { el.scrollIntoView({ block: "center" }); el.focus(); return; }
  openPreview();
  const val = $("#val"), help = $("#help");
  if (help && !help.hidden && help.getBoundingClientRect().left < val.getBoundingClientRect().right) Help.close();
  val.scrollIntoView({ block: "nearest" });
}
Object.assign(ACTIONS, { "nav-issues": d => openSectionIssues(d.sec) });
