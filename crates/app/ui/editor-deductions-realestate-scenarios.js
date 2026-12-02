// VivaPlan user interface: deductions and assumptions of the section «Steuern», sections «Immobilien» and «Szenarien» (#318, #395; order of loading in index.html).
"use strict";

/** #131: rows of the deductions from income; without `taxes.deductions` as before: in the mode «Wohnort» the proposal
 *  of the canton throughout, otherwise none (shown, but only stored after «Abzüge anpassen»). */
const dedImplicit = () => isLocation(state) ? [{ from: "start", kind: "canton" }] : [];
const dedRows = () => state.taxes.deductions ?? dedImplicit();
const DED_PARTS = ["social", "insurance", "savingsInterest", "professional", "secondEarner"];
/** #131/AK5, #241/AK3, AK4: proposal of the canton for the first year of row `i` (from the preview): year and the
 *  amounts per part of the deduction (with «zusätzlich» of the row), each for canton and federal tax; null without
 *  preview. */
function dedFirstYear(i) {
  const r = dedRows()[+i];
  if (!r || !lastSim?.taxBasis) return null;
  const from = Math.max(refMonth(r.from), startM());
  if (!Number.isFinite(from)) return null;
  const y = String(Math.floor(from / 12)), b = lastSim.taxBasis.get(y);
  if (!b || !b.partsCanton.length && !b.partsFederal.length) return null;
  const sum = (list, k) => list.filter(p => p[0] === k).reduce((a, p) => a + p[1], 0);
  const extra = (r.extra ?? 0) * (indexedOf(state, state.taxes.indexed) ? b.priceIndex ?? 1 : 1);
  const parts = [...DED_PARTS.map(k => [tr(`deductions.part.${k}`), sum(b.partsCanton, k), sum(b.partsFederal, k)]), [tr("deductions.originExtra"), extra, extra]]
    .filter(p => p[1] !== 0 || p[2] !== 0);
  return { year: y, parts, canton: parts.reduce((a, p) => a + p[1], 0), federal: parts.reduce((a, p) => a + p[2], 0) };
}
/** #241/AK3: sum of the proposal for canton and federal tax in the head line of row `i`. */
function dedSum(i) {
  const d = dedFirstYear(i);
  return d ? tr("deductions.sum", { canton: fmtInt(d.canton), federal: fmtInt(d.federal) }) : tr("deductions.proposalNone");
}
/** #241/AK4: table of the parts of the deduction (rows) for canton and federal tax (columns) with the total. */
function dedParts(i) {
  const d = dedFirstYear(i);
  if (!d) return `<p class="computed">${tr("deductions.proposalNone")}</p>`;
  const row = (label, c, f, cls = "") => `<tr${cls}><td>${label}</td><td class="r">${fmtInt(c)}</td><td class="r">${fmtInt(f)}</td></tr>`;
  return `<table class="tbl dedparts"><tr><th>${tr("deductions.detailsYear", { year: d.year })}</th><th class="r">${tr("deductions.colCanton")}</th><th class="r">${tr("deductions.colFederal")}</th></tr>
    ${d.parts.map(p => row(...p)).join("")}${row(tr("deductions.total"), d.canton, d.federal, ' class="total"')}</table>`;
}
/** #230/AK2: list «Einmalige Abzüge» (tax year, description, nominal amount), like «Einmalige Beträge» in the flows.
 *  #231/AK1: the same list for the deductions from wealth (`key` oneOffWealthDeductions). */
function oneOffDeductions(key = "oneOffDeductions", hint = tr("deductions.oneOffHint")) {
  const P = `taxes.${key}`, list = state.taxes[key] ?? [], wealth = key !== "oneOffDeductions";
  const rows = list.map((x, i) => `<tr data-oneoff-row="${i}"><td style="width:110px">${F(`${P}.${i}.year`, "", "num", { bare: true, int: true })}</td><td>${F(`${P}.${i}.label`, "", "text", { bare: true })}</td><td style="width:200px">${F(`${P}.${i}.amount`, "", "chf", { bare: true })}</td>
      <td><button class="btn ghost small" title="${tr("series.removeRow")}" data-action="list-del" data-path="${P}" data-i="${i}">✕</button></td></tr>`).join("");
  // #241/AK7: in the card «Abzüge vom Einkommen» under a subtitle of their own
  // #275/AK2: the one-off deductions from income in their own card «Einmalige Abzüge» (title there)
  const head = wealth ? `<b>${tr("deductions.oneOff")}</b> <span class="sub">${hint}</span>` : `<p class="hint">${hint}</p>`;
  return `<div id="${wealth ? "wded-oneoff" : "ded-oneoff"}"${wealth ? ' style="margin-top:12px"' : ""}>${head}
    ${list.length ? `<table class="tbl"><tr><th>${tr("deductions.taxYear")}</th><th>${tr("flows.description")}</th><th>${tr("flows.amount")}</th><th></th></tr>${rows}</table>` : ""}
    <div style="margin-top:8px"><button class="btn small" data-action="ded-oneoff-add" data-key="${key}">${tr("deductions.addOneOff")}</button></div></div>`;
}
/** #231/AK1–AK3: card «Abzüge vom Vermögen»: time-dependent rows «zusätzlich … pro Jahr» (layout .dedrow as the
 *  deductions from income, #228) and the list of one-off deductions; in the mode «Wohnort» in addition to the social
 *  deductions of the canton (hint), with own tables the whole deduction. */
/** #249/AK1, AK3: open details and chosen tax year of the composition (only for the display, not saved). */
const wtax = { open: false, year: null };
document.addEventListener("toggle", e => { if (e.target?.dataset?.wtaxDetails != null) wtax.open = e.target.open; }, true);
document.addEventListener("change", e => {
  if (e.target?.id !== "wtax-year") return;
  wtax.year = +e.target.value;
  const out = $('[data-computed="wtaxTable"]'); if (out) out.innerHTML = wtaxTable();
});
/** #249: composition of the taxable wealth of tax year `y` from the preview (first tax year without `y`). */
const wtaxYearOf = y => (lastSim?.wealthTax || []).find(w => y == null || w.year === y) ?? null;
/** #249/AK7: estimated taxable wealth of the first tax year with the share of the properties, warnings for
 *  properties without a tax value (link to the field) and, in the mode «Wohnort», the note on cantonal allowances. */
function wtaxHint() {
  const w = wtaxYearOf(null);
  if (!w) return tr("wealthTax.none");
  const k = v => fmtInt(Math.round(v / 1000) * 1000);
  const props = w.properties.reduce((a, p) => a + p.taxValue - p.mortgage, 0);
  let html = tr("wealthTax.estimate", { year: w.year, amount: k(w.taxable) }) + (w.properties.length ? tr("wealthTax.ofWhichProperties", { amount: k(props) }) : "");
  if (isLocation(state)) html += ` ${tr("wealthTax.locationNote")}`;
  for (const p of w.properties.filter(p => !p.hasTaxValue))
    html += `<br><span class="warn" data-wtax-missing="${p.index}">⚠ ${tr("wealthTax.noTaxValue", { name: esc(p.name), amount: fmtInt(p.worth) })} <a href="#" data-action="wtax-edit" data-i="${p.index}">${tr("wealthTax.noTaxValueLink")}</a></span>`;
  return html;
}
/** #249/AK1, AK2: rows of the composition (wealth without properties, tax value and mortgage per property, deductions,
 *  taxable wealth) for the chosen tax year; the rows add up to the taxable wealth of the year table. */
function wtaxTable() {
  const w = wtaxYearOf(wtax.year) ?? wtaxYearOf(null);
  if (!w) return `<p class="computed">${tr("wealthTax.none")}</p>`;
  const row = (label, v, cls = "") => `<tr${cls}><td>${label}</td><td class="r">${fmtInt(v)}</td></tr>`;
  const rows = [row(tr("wealthTax.liquid"), w.liquid)];
  for (const p of w.properties) {
    // #273/AK5: the origin «Vorgabe» of the default tax value
    rows.push(p.defaultTaxValue ? row(tr("wealthTax.taxValueDefault", { name: esc(p.name), pc: taxValueDefaultPc() }), p.taxValue, ` data-wtax-default="${p.index}"`)
      : p.hasTaxValue ? row(tr("wealthTax.taxValue", { name: esc(p.name) }), p.taxValue)
      : row(`${tr("wealthTax.marketValue", { name: esc(p.name) })} <span class="warn">⚠</span>`, p.taxValue, ` data-wtax-market="${p.index}"`));
    rows.push(row(tr("wealthTax.mortgage", { name: esc(p.name) }), p.mortgage));
  }
  if (w.ongoing) rows.push(row(tr("wealthTax.ongoing"), w.ongoing));
  if (w.oneOff) rows.push(row(tr("wealthTax.oneOff"), w.oneOff));
  rows.push(row(tr("wealthTax.taxable"), w.taxable, ' class="total" data-wtax-taxable'));
  return `<table class="tbl dedparts" data-wtax-year="${w.year}"><tr><th>${tr("wealthTax.year", { year: w.year })}</th><th class="r" data-no-tr>${UNIT.chf()}</th></tr>${rows.join("")}</table>
    ${isLocation(state) ? `<p class="hint">${tr("wealthTax.socialNote")}</p>` : ""}`;
}
/** #231, #249: card «Abzüge vom Vermögen»: estimated taxable wealth (AK7), composition per tax year with the tax value
 *  of the properties (AK1, AK3), the rows of the deductions and the one-off deductions. */
/** #149/AK1: taxable yield of the wealth per asset class (stocks, bonds; cash has none). */
function investmentYieldCard() {
  const info = infoPop(`<p>${tr("investmentYield.hint")}</p><p>${tr("investmentYield.defaults")}</p>`);
  return `<div class="card" id="tax-investment-yield"><h3>${tr("investmentYield.title")}${info}</h3>
    <div class="grid3">${F("taxes.investmentYield.stocks", tr("investmentYield.stocks"), "pct", { unit: tr("investmentYield.unit") })}${F("taxes.investmentYield.bonds", tr("investmentYield.bonds"), "pct", { unit: tr("investmentYield.unit") })}</div>
    <p class="hint">${tr("investmentYield.note")}</p></div>`;
}
function wealthDeductionsCard() {
  const P = "taxes.wealthDeductions", rows = state.taxes.wealthDeductions ?? [];
  const body = rows.map((r, i) => `<div class="dedrow" data-wded-row="${i}"><span class="ab">${tr("common.from")}</span><div class="dedwhen">${Ref(`${P}.${i}.from`)}</div>
    <div class="dedval"><span class="dedextra">${tr("deductions.extra")}</span>${F(`${P}.${i}.amount`, "", "chf", { bare: true, unit: tr("deductions.perYear") })}</div>
    <button class="btn ghost small" title="${tr("series.removeRow")}" data-action="row-del" data-path="${P}" data-i="${i}">✕</button></div>`).join("");
  const y0 = Math.floor(startM() / 12), y1 = Math.floor(endM() / 12);
  const years = Number.isFinite(y0) && Number.isFinite(y1) ? Array.from({ length: Math.max(0, y1 - y0 + 1) }, (_, k) => y0 + k) : [];
  const yearSel = years.length > 1 ? `<label class="field" style="max-width:200px"><span>${tr("wealthTax.chooseYear")}</span><select class="plain" id="wtax-year">${years.map(y => `<option value="${y}"${y === wtax.year ? " selected" : ""}>${y}</option>`).join("")}</select></label>` : "";
  // #249/AK3: the same field «Steuerwert» as in the section «Immobilien» for every owned or planned property
  const props = state.realestate.properties.map((p, i) => [p, i]).filter(([p]) => p.status !== "rent");
  const taxValues = props.length ? `<div data-wtax-fields style="margin-top:12px"><b>${tr("wealthTax.taxValuesTitle")}</b>${props.map(([p, i]) => `<div data-wtax-field="${i}">${taxValueRow(p, i, `realestate.properties.${i}`, { label: esc(p.name || tr("realestate.taxValue")), userText: !!p.name, hint: false })}</div>`).join("")}
    <p class="hint">${tr("realestate.taxValueHint")}</p></div>` : "";
  const details = `<details class="deddetails" data-wtax-details style="margin-bottom:12px"${wtax.open ? " open" : ""}><summary>${tr("deductions.details")}</summary><div style="margin-top:8px">${yearSel}</div>${C("wtaxTable")}${taxValues}</details>`;
  return `<div class="card" id="tax-wealth-deductions"><h3>${tr("wealthDeductions.title")}</h3>
    <p class="hint" id="wtax-hint">${C("wtaxHint")}</p>
    ${details}
    <div class="rows">${body || `<p class="computed">${tr("wealthDeductions.none")}</p>`}
    <div><button class="btn small" data-action="wded-add">${tr("series.addRow")}</button></div></div>
    ${oneOffDeductions("oneOffWealthDeductions", tr("wealthDeductions.oneOffHint"))}
    <p class="hint" id="wded-hint">${isLocation(state) ? tr("wealthDeductions.hintLocation") : tr("wealthDeductions.hintOwn")}</p></div>`;
}
/** #241/AK5: rows whose field «zusätzlich» is shown without a stored amount (after «+ Zusätzlicher Abzug»), and
 *  #241/AK4: rows with open details; both only for the display, not saved. */
const dedExtraShown = new Set(), dedDetailsOpen = new Set();
document.addEventListener("toggle", e => {
  const i = e.target?.dataset?.dedDetails;
  if (i == null) return;
  if (e.target.open) dedDetailsOpen.add(i); else dedDetailsOpen.delete(i);
}, true);
/** #131/AK3–AK10, #241: card «Abzüge vom Einkommen» with the pillar 3a deduction: per row a head line (from, kind,
 *  sum or own value), the additional amount and the details; explanations in ⓘ, one-off deductions below. */
function deductionsCard() {
  const loc = isLocation(state), stored = !!state.taxes.deductions, rows = dedRows(), P = "taxes.deductions";
  // #151: ⚠ if the flat deduction is approximated at one of the places of residence
  const earned = loc ? locRows().map(r => taxLoc?.cantons.find(c => c.id === r.loc.canton)?.deductions.earned).find(e => e?.approx) : null;
  const kinds = [["canton", tr("deductions.canton")], ["own", tr("deductions.own")]];
  const body = rows.map((r, i) => {
    const R = `${P}.${i}`, canton = loc && r.kind === "canton"; // AK11: with own tables no proposal
    // #228: own grid (.dedrow) so that the value gets the remaining width; #241/AK3: from, kind and value in one line
    const kind = !loc ? "" : stored ? Sel(`${R}.kind`, kinds, { rerender: 1 }) : `<span class="computed">${tr("deductions.canton")}</span>`;
    const value = canton
      ? `<span class="computed" data-ded-proposal="${i}">${C("dedSum", i)}</span>`
      : `${F(`${R}.amount`, "", "chf", { bare: true, unit: tr("deductions.perYear") })}${F(`${R}.rate`, "", "pct", { bare: true, unit: tr("deductions.ofIncome") })}`;
    // #230/AK1, #241/AK5: additional amount per year to the proposal of the canton (only stored rows can be edited),
    // the field only with an amount ≠ 0 or after «+ Zusätzlicher Abzug»
    const extra = !canton || !stored ? ""
      : (r.extra ?? 0) !== 0 || dedExtraShown.has(i)
        ? `<div class="dedextrarow"><span class="dedextra">${tr("deductions.extraLabel")}</span>${F(`${R}.extra`, "", "chf", { bare: true, unit: tr("deductions.perYear") })}</div>`
        : `<button class="btn ghost small" data-action="ded-extra-show" data-i="${i}">${tr("deductions.addExtra")}</button>`;
    // #241/AK4: parts of the proposal per row, closed by default
    const details = canton ? `<details class="deddetails" data-ded-details="${i}"${dedDetailsOpen.has(String(i)) ? " open" : ""}><summary>${tr("deductions.details")}</summary>${C("dedParts", i)}</details>` : "";
    // #274/AK7: origin of a row taken over from the tax bill
    const origin = r.taxBill ? `<span class="sub" data-ded-taxbill="${i}" title="${esc(tr("taxBill.origin", { year: r.taxBill }))}">${tr("taxBill.origin", { year: r.taxBill })}</span>` : "";
    return `<div class="dedblock" data-ded-row="${i}"><div class="dedrow inc${loc ? canton ? "" : " ownval" : " nokind"}"><span class="ab">${tr("common.from")}</span><div class="dedwhen">${stored ? Ref(`${R}.from`) : `<span class="computed">${tr("deductions.fromStart")}</span>`}</div>
      <div class="dedkind">${kind}${origin}</div><div class="dedval">${value}</div>
      ${stored && rows.length > 1 ? `<button class="btn ghost small" title="${tr("series.removeRow")}" data-action="row-del" data-path="${P}" data-i="${i}">✕</button>` : "<span></span>"}</div>
      ${extra || details ? `<div class="dedsub">${extra}${details}</div>` : ""}
      ${canton && earned?.approx ? `<p class="hint warn" data-ded-approx>⚠ ${tr("taxes.earnedApprox", { max: fmtInt(earned.max) })}</p>` : ""}</div>`;
  }).join("");
  const own = rows.map((r, i) => [r, i]).filter(([r]) => !loc || r.kind !== "canton");
  // #251: with «Säule 3a abziehen» the 3a contributions of the assessment are taken off (else they count twice)
  const calc = stored && own.length ? `<div class="dedcalc" id="ded-calc"><b>${tr("deductions.calcTitle")}</b><div class="grid2">
      <label class="field"><span>${tr("deductions.calcIncome")}</span><div class="inp"><input class="num" id="ded-calc-income" value="${esc(dedCalc.income)}"><span class="unit">${UNIT.chf()}</span></div></label>
      <label class="field"><span>${tr("deductions.calcTaxable")}</span><div class="inp"><input class="num" id="ded-calc-taxable" value="${esc(dedCalc.taxable)}"><span class="unit">${UNIT.chf()}</span></div></label>
      <label class="field"><span>${tr("deductions.calcPillar3a")}</span><div class="inp"><input class="num" id="ded-calc-p3a" value="${esc(dedCalc.p3a)}"><span class="unit">${UNIT.chf()}</span></div></label>
      <label class="field"><span>${tr("deductions.calcResult")}</span><span class="computed" id="ded-calc-result">${dedCalcText()}</span></label></div>
      <p class="hint warn" id="ded-calc-p3a-hint"${dedCalcP3aMissing() ? "" : " hidden"}>⚠ ${tr("deductions.calcPillar3aHint")}</p>
      <div class="row">${own.length > 1 ? `<select class="plain" id="ded-calc-row">${own.map(([r, i]) => `<option value="${i}">${tr("deductions.rowN", { n: i + 1 })}</option>`).join("")}</select>` : ""}
      <button class="btn small" data-action="ded-calc-apply" data-i="${own[0][1]}">${tr("deductions.calcApply")}</button></div></div>` : "";
  // #241/AK6: the explanations in ⓘ instead of paragraphs
  const info = infoPop(`<p id="ded-hint">${loc ? tr("deductions.hintLocation") : tr("deductions.hintOwn")}</p>
    ${own.length || !loc ? `<p id="ded-own-hint">${tr("deductions.ownHint")}</p>` : ""}`);
  return `<div class="card" id="tax-deductions"><h3>${tr("deductions.title")}${info}</h3>
    <div class="rows">${body || `<p class="computed">${tr("deductions.none")}</p>`}
    <div>${stored ? `<button class="btn small" data-action="ded-add">${tr("series.addRow")}</button>` : `<button class="btn small" data-action="ded-edit">${tr("deductions.edit")}</button>`}</div></div>
    ${calc}</div>`;
}
/** #275/AK1: the pillar 3a deduction stays among the assumptions (the rows of the deductions are under «Experte»). */
function pillar3aDeductionCard() {
  const p3aInfo = infoPop(`<p id="ded-p3a-hint">${tr("deductions.pillar3aMax", { max: fmtInt(limits().pillar3aMax), maxLarge: fmtInt(limits().pillar3aMaxLarge) })}</p><p>${tr("deductions.pillar3aHint")}</p>`);
  return `<div class="card" id="tax-p3a"><div class="dedp3a">${Chk("taxes.deductPillar3a", tr("deductions.pillar3a"), { rerender: true })}${p3aInfo}</div></div>`;
}
/** #275/AK2: one-off deductions from income (#230) outside «Experte», directly reachable (also from the pension fund). */
const oneOffCard = () => `<div class="card" id="tax-oneoff"><h3>${tr("deductions.oneOff")}</h3>${oneOffDeductions()}</div>`;
/** #275/AK1: own values under «Experte»: own tables, rows of the deductions from income with an own value or an
 *  additional amount, deductions from wealth (#231) or tariffs without inflation; such plans open «Experte». */
function expertValues(s = state) {
  const t = s.taxes;
  return !isLocation(s) || (t.deductions ?? []).some(r => r.kind !== "canton" || (r.extra ?? 0) !== 0 || r.taxBill)
    || (t.wealthDeductions ?? []).some(r => (r.amount ?? 0) !== 0) || !!t.oneOffWealthDeductions?.length;
}
/** #131/AK7: input help «eigener Wert» from income and taxable income of the last assessment (not saved). */
const dedCalc = { income: "", taxable: "", p3a: "" };
const numIn = t => { const x = parseNum(String(t ?? "")); return Number.isFinite(x) ? x : NaN; };
/** #251: the 3a contributions of the assessment, taken off only with «Säule 3a abziehen» (empty = 0). */
const dedCalcP3a = () => state.taxes.deductPillar3a ? (numIn(dedCalc.p3a) || 0) : 0;
const dedCalcP3aMissing = () => !!state.taxes.deductPillar3a && !Number.isFinite(numIn(dedCalc.p3a));
const dedCalcValue = () => { const a = numIn(dedCalc.income), b = numIn(dedCalc.taxable); return Number.isFinite(a) && Number.isFinite(b) ? Math.max(0, a - b - dedCalcP3a()) : NaN; };
const dedCalcText = () => { const v = dedCalcValue(); return Number.isFinite(v) ? fmtInt(v) : "–"; };
const DED_CALC = { "ded-calc-income": "income", "ded-calc-taxable": "taxable", "ded-calc-p3a": "p3a" };
document.addEventListener("input", e => {
  const key = DED_CALC[e.target?.id];
  if (!key) return;
  dedCalc[key] = e.target.value;
  const out = $("#ded-calc-result"); if (out) out.textContent = dedCalcText();
  const hint = $("#ded-calc-p3a-hint"); if (hint) hint.hidden = !dedCalcP3aMissing();
});
/** #272/AK2: the assumptions in words: deductions, tariffs with inflation, pillar 3a deduction, tax value of the
 *  properties and taxable yield of the wealth. */
function taxAssumptions() {
  const t = state.taxes, rows = dedRows(), loc = isLocation(state);
  const canton = loc && rows.length && rows.every(r => r.kind === "canton");
  const extra = rows.some(r => (r.extra ?? 0) !== 0) || !!t.oneOffDeductions?.length;
  const ded = canton ? tr(rows.some(r => r.from === "retire") ? "taxes.assume.dedCantonRetire" : "taxes.assume.dedCanton") + (extra ? tr("taxes.assume.dedExtra") : "")
    : rows.some(r => r.kind === "canton" || r.amount || r.rate) || extra ? tr("taxes.assume.dedOwn") : tr("taxes.assume.dedNone");
  const y = t.investmentYield ?? {}, bill = rows.find(r => r.taxBill)?.taxBill;
  return [bill ? tr("taxBill.assume", { year: bill }) : ded, tr(indexedOf(state, t.indexed) ? "taxes.assume.indexed" : "taxes.assume.notIndexed"), tr(t.deductPillar3a ? "taxes.assume.p3aYes" : "taxes.assume.p3aNo"),
    state.realestate.defaultTaxValue ? tr("taxes.assume.taxValueDefault", { pc: taxValueDefaultPc() }) : tr("taxes.assume.taxValueMarket"),
    tr("taxes.assume.yield", { stocks: fmtPct(y.stocks ?? 0), bonds: fmtPct(y.bonds ?? 0) })].join(" · ");
}
/** #272/AK2: open state of the settings below «Annahmen» and of «Experte» (only for the display, not saved); `null`:
 *  closed in the mode «Wohnort», open with own tables. */
const taxOpen = { settings: null, expert: null };
document.addEventListener("toggle", e => { const k = e.target?.dataset?.taxOpen; if (k) taxOpen[k] = e.target.open; }, true);
/** Errors at a field inside the settings (or #275 inside «Experte») open them, so that the message is visible. */
const TAX_ERROR_RE = {
  settings: /^taxes\.(?!location|relocations|deductions|wealthDeductions|oneOffDeductions|oneOffWealthDeductions|indexed|income|wealth|capital|couple)/,
  expert: /^taxes\.(deductions|wealthDeductions|oneOffWealthDeductions|indexed|income|wealth|capital|couple|multiplier|gain)|^realestate\.properties\.\d+\.taxValue/,
};
const taxSettingsError = (k = "settings") => [...lastIssues.filter(i => i.severity === "error").map(i => i.field), ...invalidFields.keys()]
  .some(f => TAX_ERROR_RE[k].test(f ?? ""));
R.taxes = () => {
  const own = !isLocation(state);
  const note = own ? tr("taxes.estimateNote") : tr("taxes.estimateNoteLocation");
  // #63, #64: in the mode «Wohnort» the tables for income, wealth and lump sums are hidden (they stay in the file).
  // #65: the property gains tax follows the canton of each property; own rules and their multiplier only with the
  // check box.
  const tables = TaxTable("income", tr("taxes.incomeTax"), tr("taxes.income")) + TaxTable("wealth", tr("taxes.wealthTax"), tr("taxes.wealth"));
  const coupleTables = state.taxes.couple ? TaxTable("couple.income", tr("taxes.incomeTaxMarried"), tr("taxes.income")) + TaxTable("couple.wealth", tr("taxes.wealthTaxMarried"), tr("taxes.wealth")) + TaxTable("couple.capital", tr("taxes.lumpsumTaxMarried"), tr("taxes.lumpsum")) : "";
  // #272/AK5, AK6: own tables only in plans that use them, under «Experte»; the card offers the switch
  const ownCard = `<div class="card" id="tax-own"><h3>${tr("taxes.modeOwn")} <span class="sub">${tr("taxes.expert")}</span></h3>
    ${taxFiguresBlock()}
    <p class="hint">${tr("taxes.ownHint")}</p>
    <div><button class="btn" data-action="tax-to-location" id="tax-to-location">${tr("taxes.switchToLocation")}</button></div></div>`;
  // #275/AK1: «Experte» opens by itself in plans with own values there (own tables included)
  const open = k => (taxOpen[k] ?? (k === "expert" ? expertValues() : own)) || taxSettingsError(k);
  // #275/AK1: in the mode «Wohnort» the multiplier only belongs to the own rules of the property gains tax
  const gainMultiplier = !own && gainOwn() ? `<div class="card" id="tax-gain-multiplier"><div class="grid3" style="margin-bottom:10px">${F("taxes.multiplier", tr("taxes.multiplierLocation"), "num", { unit: "×" })}</div>
    <p class="hint">${tr("taxes.locationOwnTablesHint")}</p></div>` : own ? "" : `<div class="card" id="tax-gain-multiplier"><p class="hint">${tr("taxes.locationCantonGainHint")}</p></div>`;
  const settings = `<details class="taxsettings" id="tax-settings" data-tax-open="settings"${open("settings") ? " open" : ""}>
    <summary class="card taxassume" id="tax-assumptions"><b>${tr("taxes.assumptions")}</b> <span data-tax-assumptions>${C("taxAssumptions")}</span></summary>
    ${pillar3aDeductionCard()}
    ${investmentYieldCard()}
    ${own ? "" : locGainCard() + gainMultiplier}</details>`;
  // #275/AK1: deductions in detail, deductions from wealth and the own tables, closed. #306: the tariffs grow with
  // inflation; the exception «nominal» is under «Experte» in the section «Renditen».
  const tariffs = `<div class="card" id="tax-indexed">${own ? `<div class="grid3" style="margin-bottom:10px">${F("taxes.multiplier", tr("taxes.multiplier"), "num", { unit: "×" })}</div>` : ""}
    <p class="hint">${own ? tr("taxes.indexedHint") : tr("taxes.indexedHintLocation")}</p></div>`;
  const ownTables = own ? `<div class="card">${tables}${TaxTable("capital", tr("taxes.lumpsumTax"), tr("taxes.lumpsum"))}
    <p class="hint lumpcheck">${tr("taxes.lumpsumTax")}: ${tr("taxes.checkBeforeDecision")}</p></div>` : "";
  const ownRest = own ? `${gainCard()}
    ${state.household.married ? `<div class="card"><h3>${tr("taxes.married")}</h3>
    <label class="check"><input type="checkbox" data-action="couple-tax" ${state.taxes.couple ? "checked" : ""}> ${tr("taxes.marriedTables")}</label>
    <p class="hint">${tr("taxes.marriedHint")}</p>
    ${coupleTables}</div>` : ""}` : "";
  const expert = `<details class="taxsettings" id="tax-expert" data-tax-open="expert"${open("expert") ? " open" : ""}><summary class="card taxassume" id="tax-expert-summary"><b>${tr("taxes.expert")}:</b> ${tr("taxes.expertSummary")}${own ? ` · ${tr("taxes.modeOwn")}` : ""}</summary>
    ${ownTables}
    ${deductionsCard()}
    ${wealthDeductionsCard()}
    ${tariffs}
    ${ownRest}</details>`;
  return `<h2>${tr("section.taxes")}</h2><p class="lead">${own ? tr("taxes.intro") : tr("taxes.introLocation")}</p>
  ${own ? ownCard : taxLocationCard()}
  ${settings}
  ${oneOffCard()}
  ${expert}
  <div class="card taxnote" id="taxEstimateNote"><p class="hint">${note} ${helpLink("tax-accuracy", tr("taxes.accuracyLink"))}</p></div>`;
};

let PSTAT;
onLanguage(() => PSTAT = [["owned", tr("property.owned")], ["planned", tr("property.planned")], ["rent", tr("property.rent")]]);
/** #50: Period of tranche `ti` of property `i` that only starts from the end of the pillar 3a (then only direct
 * amortization); #396: from the engine preview. */
const periodAfterP3a = (i, ti, k) => !!trancheSchedule(i, ti)?.find(x => x.index === k)?.afterPillar3aEnd;
function MortgageUI(p, i) {
  const M = `realestate.properties.${i}.mortgage`, mg = p.mortgage, multi = mg.tranches.length > 1, owned = p.status === "owned";
  const anyIndirect = mg.tranches.some(t => t.periods.some(d => d.amortMode === "indirect" && d.amort > 0));
  const maxLoan = !owned && mg.amountMode === "maxLoan";
  const mode = owned ? "" : `<div class="grid2" style="margin-bottom:10px"><label class="field"><span>${tr("mortgage.atPurchase")}</span>${Sel(M + ".amountMode", [["fixed", tr("mortgage.asEntered")], ["maxLoan", tr("mortgage.eightyPct")]], { rerender: 1 })}</label></div>
    ${maxLoan && multi ? `<p class="hint" style="margin-top:-4px">${tr("mortgage.splitHint")}</p>` : ""}`;
  const tranches = mg.tranches.map((t, ti) => {
    const T = `${M}.tranches.${ti}`;
    const rows = t.periods.map((d, k) => {
      const D = `${T}.periods.${k}`;
      return `<tr><td style="white-space:nowrap">${k ? tr("mortgage.followUp", { k }) : owned ? tr("mortgage.current") : tr("mortgage.first")}</td>
        <td>${Sel(D + ".type", [["fixed", tr("mortgage.fixed")], ["market", tr("mortgage.market")], ["saron", "SARON"]], { rerender: 1 })}</td>
        <td>${F(D + ".term", "", "years", { bare: true, unit: tr("unit.yearsShort") })}</td>
        <td>${d.type === "saron" ? F(D + ".margin", "", "pct", { bare: true, unit: tr("mortgage.margin") }) : F(D + ".rate", "", "pct", { bare: true })}</td>
        <td><div class="refwrap">${F(D + ".amort", "", "chf", { bare: true })}${periodAfterP3a(i, ti, k) ? `<span class="computed" style="padding:8px 4px" title="${tr("mortgage.directOnly")}">${tr("mortgage.directFromAhv")}</span>` : Sel(D + ".amortMode", [["direct", tr("mortgage.direct")], ["indirect", tr("mortgage.indirect")]], { rerender: 1 })}</div></td>
        <td>${C("mrow", `${i}:${ti}:${k}`)}</td>
        <td>${k ? `<button class="btn ghost small" data-action="list-del" data-path="${T}.periods" data-i="${k}" title="${tr("mortgage.removePeriod")}">✕</button>` : ""}</td></tr>`;
    }).join("");
    return `<div class="tranche">
      ${multi ? `<div class="thead">${F(T + ".name", "", "text", { bare: true })}<button class="btn ghost small" data-action="list-del" data-path="${M}.tranches" data-i="${ti}" title="${tr("mortgage.removeTranche")}">✕</button></div>` : ""}
      <div class="grid3">${maxLoan ? (multi ? F(T + ".amount", tr("mortgage.share"), "num") : `<label class="field"><span>${tr("mortgage.amountAtPurchase")}</span><span class="computed" style="padding:8px 0">${tr("mortgage.computedAtPurchase")}</span></label>`) : F(T + ".amount", owned ? tr("mortgage.amountToday") : tr("mortgage.amountAtPurchase"), "chf")}
        ${owned ? F(T + ".start", tr("mortgage.currentStart"), "month") : `<label class="field"><span>${tr("mortgage.start")}</span><span class="computed" style="padding:8px 0">${tr("mortgage.atPurchaseDate", { esc: esc(msName(p.buy)) })}</span></label>`}
        <label class="field" style="grid-column:span 2"><span>${tr("mortgage.afterLast")}</span>${Sel(T + ".after", [["renew", tr("mortgage.extend")], ["repay", tr("mortgage.repay")]])}</label>
        ${state.household.persons.length > 1 && t.periods.some(d => d.amortMode === "indirect") ? `<label class="field"><span>${tr("mortgage.pillar3a")}</span>${Sel(T + ".pillar3a", state.household.persons.map(q => [q.id, q.name || q.id]))}</label>` : ""}</div>
      <div style="overflow-x:auto"><table class="tbl mtbl"><colgroup><col style="width:68px"><col style="width:96px"><col style="width:82px"><col style="width:130px"><col style="width:212px"><col><col style="width:36px"></colgroup><tr><th>${tr("mortgage.period")}</th><th>${tr("mortgage.type")}</th><th>${tr("mortgage.term")}</th><th>${tr("mortgage.rate")}</th><th>${tr("mortgage.amortQuarter")}</th><th>${tr("mortgage.periodDebt")}</th><th></th></tr>${rows}</table></div>
      <div style="margin-top:8px"><button class="btn small" data-action="period-add" data-i="${i}" data-t="${ti}">${tr("mortgage.addFollowUp")}</button></div></div>`;
  }).join("");
  const p3a = anyIndirect ? `<p class="hint">${tr("mortgage.indirectHint")}</p>` : "";
  // #307/AK3: periods «Fest aus Zinsumfeld» take the rate of the path at renewal
  const market = mg.tranches.some(t => t.periods.some(d => d.type === "market")) ? `<p class="hint" id="marketHint-${i}">${tr("mortgage.marketHint", { margin: fmtPct(affordability().fixedMargin) })}</p>` : "";
  return `<h4>${tr("mortgage.title")}</h4>${mode}${tranches}
    <div style="margin:4px 0 0"><button class="btn small" data-action="tranche-add" data-i="${i}">${tr("mortgage.addTranche")}</button></div>
    <p class="hint">${C("mort", i)}</p>${market}${p3a}`;
}
// #196: «Immobilien nie verkaufen» at the top; when on, the rest of the tab is grey and read-only (values are kept).
R.realestate = () => `<h2>${tr("section.realestate")}</h2><p class="lead">${tr("realestate.intro")}</p>
  <div class="card" id="neverSellCard">${Chk("realestate.neverSell", tr("realestate.neverSell"), { rerender: 1 })}
    <p class="hint">${tr("realestate.neverSellHint")}</p></div>
  <fieldset class="locked-area" id="realestateBody" ${state.realestate.neverSell ? "disabled" : ""}>
  <div class="card"><h3>${tr("realestate.emergency")}</h3>${Series("realestate.emergencyMonths", tr("realestate.threshold"), "months", tr("realestate.emergencyHint"))}
    <p class="hint">${tr("realestate.afterSaleHint")}</p></div>
  <p class="hint" id="affordNote">${tr("realestate.affordabilityNote", { values: affordText(affordability()) })}</p>
  ${state.realestate.properties.map((p, i) => {
    const P = `realestate.properties.${i}`;
    let body = "";
    if (p.status === "rent") body = `<div class="grid2"><label class="field"><span>${tr("realestate.rentFrom")}</span>${Ref(P + ".from", { afterSale: true, self: p.id })}</label>${F(P + ".rent", tr("realestate.rentMonth"), "chf", { hint: tr("realestate.rentHint") })}</div>`;
    else body = `<div class="grid2 pgrid">
      ${p.status === "owned" ? F(P + ".bought", tr("realestate.buyDate"), "month") : `<label class="field"><span>${tr("realestate.buyFrom")}</span>${Ref(P + ".buy", { afterSale: true, self: p.id })}</label>`}
      ${F(P + ".price", p.status === "owned" ? tr("realestate.pricePaid") : tr("realestate.price"), "chf")}
      <label class="field"><span>${tr("realestate.sellFrom")}</span>${Ref(P + ".sell", { never: true })}</label>
      ${F(P + ".fixCosts", tr("realestate.costsMonth"), "chf")}</div>
      ${taxValueRow(p, i, P)}
      ${propertyGainRow(p, P)}
      ${MortgageUI(p, i)}`;
    return `<div class="prop"><div class="phead">${F(P + ".name", "", "text", { bare: true, size: Math.max(20, (p.name || "").length + 4) })}
      ${p.status === "owned" ? `<div class="pworth">${F(P + ".worth", tr("realestate.marketValue", { startTxt: startTxt() }), "chf")}</div>` : ""}
      <div class="seg">${PSTAT.map(([k, l]) => `<button class="${p.status === k ? "on" : ""}" data-action="pstat" data-i="${i}" data-v="${k}">${l}</button>`).join("")}</div>
      <button class="btn ghost small" data-action="list-del" data-path="realestate.properties" data-i="${i}" title="${tr("realestate.remove")}">✕</button></div>${body}</div>`;
  }).join("")}
  <button class="btn" data-action="prop-add">${tr("realestate.add")}</button></fieldset>`;

R.scenarios = () => `<h2>${tr("section.scenarios")}</h2><p class="lead">${tr("scenarios.intro")}</p>
  <div class="card"><p style="margin:0">${tr("scenarios.runHint")}</p></div>
  <div class="card"><h3>${tr("scenarios.variations")}</h3><table class="tbl swtbl"><colgroup><col><col style="width:110px"><col style="width:110px"><col style="width:110px"><col style="width:96px"><col style="width:36px"></colgroup><tr><th>${tr("scenarios.param")}</th><th>${tr("scenarios.from")}</th><th>${tr("scenarios.to")}</th><th>${tr("scenarios.step")}</th><th>${tr("scenarios.runs")}</th><th></th></tr>
  ${state.scenarios.sweeps.map((s, i) => {
    const t = SWEEP_PARAMS.find(p => p.id === s.param)?.type || "pct", P = `scenarios.sweeps.${i}`;
    return `<tr><td>${Sel(P + ".param", SWEEP_PARAMS.map(p => [p.id, p.label]), { rerender: 1 })}</td><td>${F(P + ".from", "", t, { bare: true })}</td><td>${F(P + ".to", "", t, { bare: true })}</td>
      <td>${F(P + ".step", "", t === "month" ? "months" : t, { bare: true, unit: t === "month" ? tr("unit.monthsShort") : undefined })}</td><td>${C("sweep", i)}</td>
      <td><button class="btn ghost small" data-action="list-del" data-path="scenarios.sweeps" data-i="${i}">✕</button></td></tr>`;
  }).join("")}</table>
  <div style="margin-top:10px"><button class="btn small" data-action="sweep-add">${tr("scenarios.add")}</button></div></div>
  <div class="card"><h3>${tr("scenarios.size")}</h3><p style="margin:0">${C("runs")} <span id="est-warn" class="timewarn"></span></p>
    <p class="hint est" id="est-scen" style="margin:6px 0 0"></p>
    <p class="hint">${tr("scenarios.coresHint")}</p></div>`;
