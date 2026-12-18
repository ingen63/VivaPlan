// VivaPlan user interface: section «Steuern»: property gains tax, place of residence and tax bill (#318; order of loading in index.html).
"use strict";

// ----- Property gains tax (rules per canton, editable) -----
/** #138: Templates of the property gains tax from the engine (crates/engine/assets/gain-templates.json): Zurich
 *  (tariff § 225 StG, StA eForm. 225.1, as of 09/2025) and Aargau (§ 109 StG). Loaded at startup. */
let gainTemplates = null;
const GAIN_ZH = () => structuredClone(gainTemplates.zurich);
const GAIN_AG = () => structuredClone(gainTemplates.aargau);
function gainCard() {
  const g = state.taxes.propertyGain, P = "taxes.propertyGain";
  const head = `<h3>${tr("gain.title")}</h3>`;
  const btns = (del) => `<button class="btn small" data-action="gain-zh">${tr("gain.templateZh")}</button> <button class="btn small" data-action="gain-ag">${tr("gain.templateAg")}</button>${del ? ` <button class="btn small" data-action="gain-del">${tr("gain.remove")}</button>` : ""}`;
  const needed = state.realestate.properties.some(p => p.status !== "rent");
  if (!g) return `<div class="card${needed ? " errcard" : ""}">${head}<p class="hint" style="margin:0 0 8px">${needed
    ? tr("gain.required")
    : tr("gain.notRequired")}</p>
    ${btns(false)} <button class="btn small" data-action="gain-own">${tr("gain.custom")}</button></div>`;
  const rows = (key, cols) => (g[key] ?? []).map((r, i) => `<tr><td>${F(`${P}.${key}.${i}.0`, "", cols[0], { bare: true, unit: cols[2] })}</td><td>${F(`${P}.${key}.${i}.1`, "", "pct", { bare: true })}</td>
    <td><button class="btn ghost small" data-action="list-del" data-path="${P}.${key}" data-i="${i}">✕</button></td></tr>`).join("");
  const aargau = g.model === "aargau";
  const model = `<div class="seg" style="margin-bottom:10px"><button class="${aargau ? "" : "on"}" data-action="gain-model" data-v="zurich">${tr("gain.modelZh")}</button><button class="${aargau ? "on" : ""}" data-action="gain-model" data-v="aargau">${tr("gain.modelAg")}</button></div>`;
  const tables = aargau
    ? `<div><table class="tbl"><tr><th>${tr("gain.holdingYears")}</th><th>${tr("gain.rate")}</th><th></th></tr>${rows("durationRates", ["num", "", tr("unit.yearsShort")])}</table>
      <div style="margin-top:8px"><button class="btn small" data-action="gain-add" data-key="durationRates">${tr("series.addRow")}</button></div>
      <p class="hint">${tr("gain.zhHint")}</p></div>`
    : `<div class="grid2"><div><table class="tbl"><tr><th>${tr("gain.step")}</th><th>${tr("taxTable.rate")}</th><th></th></tr>${rows("brackets", ["chf", "", cur()])}</table>
      <div style="margin-top:8px"><button class="btn small" data-action="gain-add" data-key="brackets">${tr("taxTable.addStep")}</button></div>
      <p class="hint">${tr("gain.agHint")}</p></div>
    <div><table class="tbl"><tr><th>${tr("gain.holdingYears")}</th><th>${tr("gain.surcharge")}</th><th></th></tr>${rows("duration", ["num", "", tr("unit.yearsShort")])}</table>
      <div style="margin-top:8px"><button class="btn small" data-action="gain-add" data-key="duration">${tr("series.addRow")}</button></div>
      <p class="hint">${tr("gain.surchargeHint")}</p></div></div>`;
  return `<div class="card">${head}${model}${tables}
    <div class="grid3" style="margin-top:10px">${F(P + ".exemptBelow", tr("gain.exempt"), "chf")}${F(P + ".reduction", tr("gain.reduction"), "pct")}</div>
    <div style="margin-top:10px">${Chk(P + ".useMultiplier", tr("gain.multiplier"))}</div>
    <p class="hint gaincheck">${tr("gain.title")}: ${tr("taxes.checkBeforeDecision")}</p>
    <div style="margin-top:10px">${btns(true)}</div></div>`;
}
Object.assign(ACTIONS, {
  "gain-zh": () => { state.taxes.propertyGain = { ...GAIN_ZH(), useMultiplier: !!state.taxes.propertyGain?.useMultiplier }; markDirty(); renderSection(); },
  "gain-ag": () => { state.taxes.propertyGain = { ...GAIN_AG(), useMultiplier: !!state.taxes.propertyGain?.useMultiplier }; markDirty(); renderSection(); },
  "gain-own": () => { state.taxes.propertyGain = { ...GAIN_AG(), durationRates: [[0, 0.2]] }; markDirty(); renderSection(); },
  "gain-model": d => {
    const g = state.taxes.propertyGain; g.model = d.v;
    if (d.v === "aargau" && !g.durationRates?.length) g.durationRates = GAIN_AG().durationRates;
    if (d.v === "zurich" && !g.brackets?.length) g.brackets = GAIN_ZH().brackets;
    markDirty(); renderSection();
  },
  "gain-own-toggle": () => {
    if (state.taxes.propertyGainOwn) delete state.taxes.propertyGainOwn; else state.taxes.propertyGainOwn = true;
    markDirty(); renderSection();
  },
  "gain-del": () => { delete state.taxes.propertyGain; markDirty(); renderSection(); },
  "gain-add": d => {
    const t = (state.taxes.propertyGain[d.key] ??= []), last = t[t.length - 1];
    t.push(d.key === "brackets" ? [last ? last[0] : 10000, last ? last[1] : 0.1] : [last ? last[0] + 1 : 0, last ? last[1] : 0]);
    markDirty(); renderSection();
  }
});
/** #63: Cantons and municipalities of the tax data file (command `tax_locations`), loaded at startup so that the
 *  overview and the tab «Parameter» name the municipality without opening the section «Steuern». */
let taxLoc = null;
let CHURCH;
onLanguage(() => CHURCH = [["none", tr("church.none")], ["reformed", tr("church.reformed")], ["catholic", tr("church.catholic")], ["christCatholic", tr("church.christCatholic")]]);
const isLocation = plan => plan?.taxes?.mode === "location";
/** #65/AK5: the own rules of the property gains tax apply in the mode «Eigene Tabellen» or with the check box. */
const gainOwn = (plan = state) => !isLocation(plan) || !!plan.taxes.propertyGainOwn;
/** #143/AK3, AK4: source of the tax data as the file names it (`source`), without the references to issues. */
// #470: the bundled data file names its source in German; the interface shows the text of the table instead
const taxDataSource = () => taxLoc?.source ? tr("taxes.dataSourceText") : "";
/** #143/AK4: origin of the deductions from income of a plan in the mode «Wohnort»: «canton» (also without rows: the
 *  proposal of the canton throughout), «own» (only own values, also taken over from a tax bill) or «mixed». */
function deductionOrigin(plan) {
  const rows = plan?.taxes?.deductions;
  if (!rows?.length) return "canton";
  const canton = rows.some(r => r.kind === "canton"), own = rows.some(r => r.kind !== "canton");
  return canton && own ? "mixed" : canton ? "canton" : "own";
}
/** #143/AK4: line below the tax breakdown and the yearly values and in the comparison: tax year and source of the
 *  data, origin of the deductions and «Keine Steuerberatung»; with own tables without tax year. */
function taxLine(plan) {
  return isLocation(plan) ? tr("taxes.estimateLineLocation", { year: taxLoc?.year ?? "–", source: esc(taxDataSource()), deductions: tr(`taxes.deductionOrigin.${deductionOrigin(plan)}`) })
    : tr("taxes.estimateLine");
}
/** #143/AK3: approximations of the property gains tax in the cantons of the properties (own canton or, without one,
 *  the cantons of residence), fixed in the card «Wohnort»; only with the rules of the canton. */
function gainApproxHints() {
  if (gainOwn() || !taxLoc) return "";
  const homes = locRows().map(r => r.loc.canton).filter(Boolean);
  const ids = [...new Set(state.realestate.properties.filter(p => p.status !== "rent").flatMap(p => p.canton ? [p.canton] : homes))];
  return taxLoc.cantons.filter(c => ids.includes(c.id) && c.propertyGainApprox)
    .map(c => `<p class="hint warn" data-tax-gain-approx="${c.id}">⚠ ${tr("taxes.gainApprox", { canton: esc(c.name), note: tr(`propertyGainApprox.${c.id}`) })}</p>`).join("");
}
/** #65/AK1, AK3: canton of the property and the rule that applies there (mode «Wohnort», canton rules). */
function propertyGainRow(p, P) {
  if (gainOwn() || p.status === "rent" || !taxLoc) return "";
  const home = state.taxes.location?.canton, c = taxLoc.cantons.find(x => x.id === (p.canton || home));
  // #151/AK4: with a change of the place of residence the canton of residence in the month of the sale
  const homeName = taxLoc.cantons.find(x => x.id === home)?.name, moving = !!state.taxes.relocations?.length;
  return `<div class="grid2" style="margin-top:10px"><label class="field"><span>${tr("realestate.gainCanton")}</span>${Sel(P + ".canton", [["", moving ? tr("realestate.gainCantonHomeAtSale") : homeName ? tr("realestate.gainCantonHomeName", { name: homeName }) : tr("realestate.gainCantonHome")], ...taxLoc.cantons.map(x => [x.id, x.name])], { rerender: 1 })}</label></div>
    ${c ? `<p class="hint" data-gain-rule>${tr("realestate.gainRule", { canton: esc(c.name), rule: tr(`propertyGainRule.${c.id}`) })}</p>` : `<p class="hint">${tr("realestate.gainCantonMissing")}</p>`}
    ${c?.propertyGainApprox ? `<p class="hint warn" data-gain-approx>⚠ ${tr("realestate.gainApprox", { note: tr(`propertyGainApprox.${c.id}`) })}</p>` : ""}`;
}
/** #273: default share of the market value for the tax value, from the engine (`tax_locations`), as text. */
const taxValueDefaultPc = () => taxLoc?.taxValueDefault != null ? `${fmtPct(taxLoc.taxValueDefault)} %` : "…";
/** #229/AK1: tax value for the wealth tax (owned and planned): none (market value), amount or share of the market value.
 *  #273/AK2, AK3: in plans with the default (new plans) «none» is the default share; otherwise a hint offers it. */
function taxValueRow(p, i, P, o = {}) {
  const kind = p.taxValue?.kind ?? "", dflt = !!state.realestate.defaultTaxValue;
  const opts = [["", dflt ? tr("realestate.taxValueDefault", { pc: taxValueDefaultPc() }) : tr("realestate.taxValueNone")], ["amount", tr("realestate.taxValueAmount")], ["rate", tr("realestate.taxValueRate")]];
  const sel = `<select class="plain" data-action-change="tax-value-kind" data-i="${i}">${opts.map(([k, l]) => `<option value="${k}" ${k === kind ? "selected" : ""}>${esc(l)}</option>`).join("")}</select>`;
  const value = kind ? F(`${P}.taxValue.value`, "", kind === "rate" ? "pct" : "chf", { bare: true }) : "";
  // #249: in the card «Abzüge vom Vermögen» with the name of the property as label and the hint only once;
  // #259/AK1: a label from the plan's data is marked as such
  return `<div class="grid2" style="margin-top:10px" data-tax-value="${i}"><label class="field"><span${o.userText ? " data-no-tr" : ""}>${o.label ?? tr("realestate.taxValue")}</span><div class="refwrap tv">${sel}${value}</div></label></div>
    ${o.hint === false ? "" : `<p class="hint">${tr("realestate.taxValueHint")}</p>`}
    ${o.hint === false || dflt || kind ? "" : `<p class="hint" data-tax-value-offer="${i}">${tr("realestate.taxValueOffer", { pc: taxValueDefaultPc() })} <a href="#" data-action="tax-value-default">${tr("realestate.taxValueOfferLink")}</a></p>`}`;
}
/** #229: changing the kind keeps the tax value: an amount becomes its share of the market value (planned: purchase price) and back. */
document.addEventListener("change", e => {
  const el = e.target; if (!el.matches?.('select[data-action-change="tax-value-kind"]')) return;
  const p = state.realestate.properties[+el.dataset.i], old = p.taxValue, kind = el.value;
  const base = (p.status === "owned" ? p.worth ?? p.price : p.price) || 0;
  const share = !old ? 1 : old.kind === "rate" ? old.value : base > 0 ? old.value / base : 1;
  if (!kind) delete p.taxValue;
  else p.taxValue = { kind, value: kind === "rate" ? Math.round(share * 10000) / 10000 : Math.round(share * base) };
  invalidFields.delete(`realestate.properties.${el.dataset.i}.taxValue.value`);
  markDirty(); renderSection();
});
/** #65/AK5: card «Grundstückgewinnsteuer» in the mode «Wohnort»: check box for own rules, then the own rules. */
function locGainCard() {
  const own = gainOwn();
  return `<div class="card" id="gain-location"><h3>${tr("gain.title")}</h3>
    <label class="check"><input type="checkbox" id="gain-own" data-action="gain-own-toggle" ${own ? "checked" : ""}> ${tr("gain.ownRules")}</label>
    <p class="hint">${own ? tr("gain.ownRulesHint") : tr("gain.cantonRulesHint")}</p></div>${own ? gainCard() : ""}`;
}
/** #63/AK10: Place of residence as text: «Zürich (ZH), Kirchensteuer keine»; an unknown number with the canton. */
function locationText(loc = {}) {
  const c = taxLoc?.cantons.find(x => x.id === loc.canton), m = c?.municipalities.find(x => x[0] === loc.municipality);
  const church = CHURCH.find(x => x[0] === (loc.church ?? "none"))?.[1] ?? loc.church;
  return tr("params.locationText", { name: m ? m[1] : loc.municipality ?? "–", canton: loc.canton || "–", church });
}
/** #63/AK9: multipliers of a municipality (income or wealth) with the church of the chosen denomination. */
function multiplierText(what, m, church) {
  const k = CHURCH.findIndex(c => c[0] === (church ?? "none"));
  return tr("taxes.multipliers", { what, canton: fmtPct(m[0]), municipality: fmtPct(m[1]) }) + (k > 0 ? tr("taxes.multiplierChurch", { church: fmtPct(m[k + 1]) }) : "");
}
/** #151: places of residence as rows: the first is `taxes.location` (from the start), the others
 *  `taxes.relocations` (from a year or an event); `path` is the object of the row in the plan. */
function locRows(plan = state) {
  const t = plan?.taxes ?? {};
  return [{ path: "taxes.location", loc: t.location ?? {}, from: null }, ...(t.relocations ?? []).map((r, i) => ({ path: `taxes.relocations.${i}`, loc: r, from: r.from }))];
}
/** #272/AK1: all municipalities of the tax year as «Name (KT)» for the search; the canton follows from the municipality. */
let muniAllOf = null, muniAllCache = [];
function muniAll() {
  if (muniAllOf !== taxLoc) { muniAllOf = taxLoc; muniAllCache = (taxLoc?.cantons ?? []).flatMap(c => c.municipalities.map(m => ({ label: `${m[1]} (${c.id})`, name: m[1], canton: c.id, bfs: m[0] }))).sort((a, b) => a.label.localeCompare(b.label, "de-CH")); }
  return muniAllCache;
}
/** #272/AK1: municipality of an input: «Name (KT)» or a name that is unique (upper and lower case ignored); with a
 *  name in several cantons the canton of the row (`canton`) decides. */
function findMuni(text, canton) {
  const t = text.trim().toLowerCase(), all = muniAll();
  const exact = all.find(m => m.label.toLowerCase() === t);
  if (exact) return exact;
  const named = all.filter(m => m.name.toLowerCase() === t);
  return named.length === 1 ? named[0] : named.find(m => m.canton === canton) ?? null;
}
/** #63/AK1, AK9: one row of the card «Wohnort»: municipality (#272/AK1: search over all municipalities, the canton
 *  follows from it), canton as text and church tax; multipliers and the rule of the canton for lump sums (#64/AK1,
 *  AK3, with ⚠ if only approximated). #151/AK1: the first row from the start, the others with «ab» (year or event)
 *  and ✕; the first row keeps the ids of #63. */
function locRow({ path, loc, from }, i) {
  const canton = taxLoc?.cantons.find(c => c.id === loc.canton), muni = canton?.municipalities.find(m => m[0] === loc.municipality);
  const earned = canton?.deductions.earned, id = k => i ? `${k}-${i}` : k;
  const when = from == null ? `<span class="computed">${tr("deductions.fromStart")}</span>` : Ref(`${path}.from`);
  return `<div class="locrow" data-loc-row="${i}"><div class="row"><span class="ab">${tr("common.from")}</span>${when}
      ${i ? `<button class="btn ghost small" title="${tr("series.removeRow")}" data-action="loc-del" data-i="${i - 1}">✕</button>` : ""}</div>
    <div class="grid3">
    <label class="field"><span>${tr("taxes.municipality")}</span><div class="inp" data-path="${path}.municipality"><input class="loc-muni" id="${id("tax-muni")}" data-loc="${path}" list="tax-munis" autocomplete="off" placeholder="${tr("taxes.municipalitySearch")}" value="${esc(muni ? `${muni[1]} (${canton.id})` : "")}"></div></label>
    <label class="field"><span>${tr("taxes.canton")}</span><span class="computed" style="padding:8px 0" id="${id("tax-canton")}" data-path="${path}.canton">${canton ? esc(canton.name) : "–"}</span></label>
    <label class="field"><span>${tr("taxes.church")}</span>${Sel(`${path}.church`, CHURCH, { rerender: 1 })}</label></div>
    ${muni ? `<p class="hint" id="${id("tax-multipliers")}">${multiplierText(tr("taxes.income"), muni[2], loc.church)}; ${multiplierText(tr("taxes.wealth"), muni[3], loc.church)}.</p>` : ""}
    <label class="check"><input type="checkbox" id="${id("tax-hand")}" data-action="loc-hand" data-loc="${path}" ${loc.multipliers ? "checked" : ""}> ${tr("taxes.byHand")}</label>
    ${loc.multipliers ? `<div class="grid3" id="${id("tax-hand-fields")}">${F(`${path}.multipliers.canton`, tr("taxes.byHandCanton"), "pctopt")}${F(`${path}.multipliers.municipal`, tr("taxes.byHandMunicipal"), "pctopt")}${F(`${path}.multipliers.church`, tr("taxes.byHandChurch"), "pctopt")}</div>
    <p class="hint" id="${id("tax-hand-hint")}">${tr("taxes.byHandHint")}</p>` : ""}
    ${earned?.approx ? `<p class="hint warn" id="${id("tax-earned-approx")}">⚠ ${tr("taxes.earnedApprox", { max: fmtInt(earned.max) })}</p>` : ""}
    ${canton ? `<p class="hint" id="${id("tax-capital-rule")}">${tr("taxes.capitalRule", { rule: tr(`capitalRule.${canton.id}`) })}</p>` : ""}
    ${canton?.capitalApprox ? `<p class="hint warn" id="${id("tax-capital-approx")}">⚠ ${tr("taxes.capitalApprox", { note: tr(`capitalApprox.${canton.id}`) })}</p>` : ""}</div>`;
}
/** #272/AK3: the two estimated taxes (first full calendar year, first full calendar year after the retirement) in
 *  prices of the start, rounded to 100 by the engine; without a preview a dash. */
function taxFigures() {
  if (!taxEstimates.length) return `<span data-tax-figures-none>${tr("taxes.figuresNone")}</span>`;
  return taxEstimates.map(e => `<span class="taxfig" data-tax-figure="${e.kind}"><span class="lbl">${tr(`taxes.figure.${e.kind}`, { year: e.year })}</span><b>${fmtInt(e.amount)} ${UNIT.chf()}</b></span>`).join("");
}
/** #272/AK6: before and after of the switch to the place of residence (not saved): estimate of the first year with the
 *  own tables; the hint after the choice of the municipality. */
let taxSwitch = null;
function taxSwitchHint() {
  const after = taxEstimates.find(e => e.kind === "first");
  if (!taxSwitch || !isLocation(state) || state.taxes.location?.municipality == null || !after) return "";
  return `<p class="hint" id="tax-switch-hint">${tr("taxes.switchResult", { year: after.year, before: fmtInt(taxSwitch.amount), after: fmtInt(after.amount) })}</p>`;
}
const taxFiguresBlock = () => `<div class="taxfigs" id="tax-figures">${C("taxFigures")}</div>
    <p class="hint">${tr("taxes.figuresNote")}</p>${C("taxSwitchHint")}`;
/** #63/AK1, AK9: Card «Wohnort» with the tax year, the source and the note that the tax is an estimate with the
 *  standard deductions. #151/AK1: one row per place of residence, «Wohnort hinzufügen» adds a row. #272/AK3: the two
 *  estimated taxes at the top. */
function taxLocationCard() {
  return `<div class="card" id="tax-location"><h3>${tr("taxes.location")}</h3>
    ${taxFiguresBlock()}
    <div style="margin:8px 0 12px"><button class="btn small" data-action="taxbill-open" id="taxbill-open">${tr("taxBill.button")}</button></div>
    <div class="rows">${locRows().map(locRow).join("")}
    <datalist id="tax-munis">${muniAll().map(m => `<option value="${esc(m.label)}"></option>`).join("")}</datalist>
    <div><button class="btn small" data-action="loc-add">${tr("taxes.locationAdd")}</button></div></div>
    <p class="hint" id="tax-location-rule">${tr("taxes.locationRule")}</p>
    ${gainApproxHints()}
    <p class="hint lumpcheck">${tr("taxes.lumpsumTax")}: ${tr("taxes.checkBeforeDecision")}</p>
    <p class="hint" id="tax-source">${tr("taxes.locationSource", { year: taxLoc?.year ?? "–", source: esc(taxDataSource()) })}</p></div>`;
}
/** #274: dialog «Aus der Steuerrechnung übernehmen»: the numbers of the last tax bill (not saved, kept while the app
 *  is open), the result of the engine (`tax_bill`) and whether the proposal for the taxable wealth is taken over. */
const taxBill = { year: "", totalIncome: "", taxableIncome: "", taxableWealth: "", totalTax: "", out: null, wealth: false, seq: 0 };
const TAXBILL_FIELDS = [["year", "taxBill.year", true], ["totalIncome", "taxBill.totalIncome"], ["taxableIncome", "taxBill.taxableIncome"],
  ["taxableWealth", "taxBill.taxableWealth"], ["totalTax", "taxBill.totalTax"]];
/** #274: the inputs as numbers (empty: missing, the engine reports it at the field) and the fields with an unreadable
 *  number. */
function taxBillInput() {
  const bill = {}, bad = new Map();
  for (const [k, , int] of TAXBILL_FIELDS) {
    const t = String(taxBill[k]).trim();
    if (t === "") continue;
    const v = parseAmount(t);
    if (v === null || int && !Number.isInteger(v)) bad.set(k, ambiguousThousands(t) ? ambiguousText() : tr("input.invalidNumber"));
    else bill[k] = v;
  }
  return { bill, bad };
}
/** #274: result part of the dialog: deductions until and from the retirement, taxable wealth with the proposal,
 *  check with the total of the taxes. */
function taxBillResult() {
  const out = taxBill.out, r = out?.result;
  if (out?.error) return `<p class="hint warn" id="taxbill-error">⚠ ${esc(msgText(out.error))}</p>`;
  if (!r) return "";
  const k = v => fmtInt(v);
  const rows = [`<p id="taxbill-deduction"><b>${tr("taxBill.deduction", { amount: k(r.deduction) })}</b>${r.pillar3a ? `<br><span class="sub">${tr("taxBill.pillar3a", { amount: k(r.pillar3a) })}</span>` : ""}</p>`];
  if (r.retiredBeforeStart) rows.push(`<p id="taxbill-until">${tr("taxBill.fromStart", { amount: k(r.own) })}</p><p class="hint" id="taxbill-retired">${tr("taxBill.retiredBeforeStart")}</p>`);
  else {
    rows.push(`<p id="taxbill-until">${tr("taxBill.untilRetirement", { amount: k(r.own) })}</p>`);
    rows.push(`<p id="taxbill-from">${r.retired != null ? tr("taxBill.fromRetirement", { retired: k(r.retired), year: r.retiredYear, rest: k(r.rest), total: k(r.retired + r.rest) }) : tr("taxBill.fromRetirementShort", { rest: k(r.rest) })}</p>`);
    if (r.working != null) rows.push(`<p class="hint" id="taxbill-rest">${tr("taxBill.rest", { working: k(r.working), year: r.workingYear })}</p>`);
  }
  const w = r.wealth, prop = w.proposal;
  const wealthText = tr("taxBill.wealthCompare", { year: w.year, plan: k(w.plan), allowance: k(w.allowance), bill: k(w.bill), difference: (w.difference > 0 ? "+" : "") + k(w.difference) });
  const proposal = prop ? `<label class="check" id="taxbill-wealth-proposal"><input type="checkbox" id="taxbill-wealth"${taxBill.wealth ? " checked" : ""}> ${prop.kind === "taxValueRate" ? tr("taxBill.wealthRate", { pc: fmtPct(prop.rate) }) : tr("taxBill.wealthDeduction", { amount: k(prop.amount) })}</label>`
    : `<p class="hint" id="taxbill-wealth-none">${tr(w.difference >= 1000 ? "taxBill.wealthHigher" : "taxBill.wealthSmall")}</p>`;
  rows.push(`<div id="taxbill-wealth-block" style="margin-top:12px"><b>${tr("taxBill.wealthTitle")}</b><p>${wealthText}</p>${proposal}</div>`);
  const c = r.check;
  if (c) rows.push(`<div id="taxbill-check" style="margin-top:12px"><b>${tr("taxBill.checkTitle")}</b><p>${tr("taxBill.check", { estimate: k(c.estimate), total: k(c.total), deviation: (c.deviation > 0 ? "+" : "") + fmtNum(c.deviation * 100, 1) })}</p>
    ${c.hint ? `<p class="hint warn" id="taxbill-check-hint">⚠ ${tr("taxBill.checkHint")}</p>` : ""}</div>`);
  return rows.join("");
}
/** #274: errors at the fields (unreadable number in the app, the others from the engine). */
function taxBillErrors() {
  const { bad } = taxBillInput(), errs = new Map(bad);
  for (const i of taxBill.out?.issues ?? []) if (i.field && !errs.has(i.field)) errs.set(i.field, msgText(i));
  for (const [k] of TAXBILL_FIELDS) {
    const el = $(`#taxbill-${k}`), e = $(`#taxbill-err-${k}`), text = errs.get(k);
    el?.classList.toggle("invalid", !!text);
    if (e) { e.textContent = text ?? ""; e.hidden = !text; }
  }
  return errs;
}
function taxBillRender() {
  const out = $("#taxbill-result"); if (out) out.innerHTML = taxBillResult();
  const errs = taxBillErrors(), ok = $("#taxbill-apply");
  if (ok) ok.disabled = !taxBill.out?.result || errs.size > 0;
}
/** #274: asks the engine for the result of the inputs; an older answer than the last request is dropped. */
async function taxBillCompute() {
  const { bill, bad } = taxBillInput(), seq = ++taxBill.seq;
  if (bad.size) { taxBill.out = null; taxBillRender(); return; }
  try {
    const out = await Engine.call("tax_bill", { plan: state, bill });
    if (seq === taxBill.seq) { taxBill.out = out; taxBillRender(); }
  } catch (e) { if (seq === taxBill.seq) { taxBill.out = { issues: [], error: { code: "raw_error", params: { detail: errText(e) }, text: errText(e) }, result: null }; taxBillRender(); } }
}
function taxBillOpen() {
  const d = $("#taxbill"), field = ([k, label]) => `<label class="field"><span>${tr(label)}</span><div class="inp"><input class="num" id="taxbill-${k}" data-taxbill="${k}" value="${esc(taxBill[k])}">${k === "year" ? "" : `<span class="unit">${UNIT.chf()}</span>`}</div><span class="ferr" id="taxbill-err-${k}" role="alert" hidden></span></label>`;
  $("#taxbillForm").innerHTML = `<b id="taxbillTitle">${tr("taxBill.title")}</b><p class="hint">${tr("taxBill.intro")}</p>
    <div class="grid2">${TAXBILL_FIELDS.map(field).join("")}</div>
    <div id="taxbill-result" aria-live="polite"></div>
    <p class="hint">${tr("taxBill.replaceNote")}</p>
    <div class="askbtns"><button class="btn primary" id="taxbill-apply" value="ok" disabled>${tr("taxBill.apply")}</button><button class="btn" value="cancel">${tr("job.cancel")}</button></div>`;
  taxBill.wealth = false;
  dialogClosed(d).then(v => { if (v === "ok") taxBillApply(); });
  taxBill.out = null; taxBillRender(); taxBillCompute();
}
/** #274: takes over the rows of the deductions from income and, if ticked, the proposal for the taxable wealth. */
function taxBillApply() {
  const r = taxBill.out?.result;
  if (!r) return;
  state.taxes.deductions = structuredClone(r.deductions);
  taxOpen.expert = null; // #275/AK1: the taken over rows are own values, «Experte» opens
  const p = r.wealth.proposal;
  if (p && taxBill.wealth) {
    if (p.kind === "taxValueRate") for (const i of p.properties) state.realestate.properties[i].taxValue = { kind: "rate", value: p.rate };
    else {
      const rows = state.taxes.wealthDeductions ??= [];
      if (rows[0]?.from === "start") rows[0].amount = p.amount; else rows.unshift({ from: "start", amount: p.amount });
    }
  }
  markDirty(); renderSection(); toast(tr("taxBill.applied", { year: r.year }));
}
document.addEventListener("input", e => {
  const k = e.target?.dataset?.taxbill;
  if (!k) return;
  taxBill[k] = e.target.value;
  clearTimeout(taxBillCompute.t); taxBillCompute.t = setTimeout(taxBillCompute, 250);
});
document.addEventListener("change", e => { if (e.target?.id === "taxbill-wealth") taxBill.wealth = e.target.checked; });
document.addEventListener("change", e => {
  const el = e.target, path = el?.dataset?.loc;
  if (!path || !el.classList.contains("loc-muni")) return;
  if (path === "taxes.location") state.taxes.location ??= { canton: "", church: "none" };
  const loc = getP(path), m = findMuni(el.value, loc?.canton);
  // #272/AK1: the canton follows from the municipality; without a match the municipality is missing
  if (m) { loc.canton = m.canton; loc.municipality = m.bfs; } else delete loc.municipality;
  markDirty(); renderSection();
});
