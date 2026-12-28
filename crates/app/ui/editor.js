// VivaPlan user interface: sections of the editor from «Allgemein» to «Entnahme» (#318; order of loading in index.html).
"use strict";

// ---------- Sections ----------
const R = {};
R.general = () => `
  <h2>${tr("section.general")}</h2><p class="lead">${tr("general.intro")}</p>
  <div class="card"><h3>${tr("general.project")}</h3><div class="grid2">${F("project.name", tr("general.projectName"), "text")}
    <label class="field"><span>${tr("general.currency")}</span>${Sel("project.currency", [["CHF", tr("general.chf")], ["EUR", tr("general.eur")], ["USD", tr("general.usd")]], { rerender: 1 })}</label></div>
    <p class="hint">${tr("general.currencyHint")}</p></div>
  <div class="card"><h3>${tr("general.persons")}</h3><div class="persons">
    <div class="person">${state.partner ? `<b>${tr("general.person1")}</b>` : ""}${F("household.persons.0.name", tr("general.name"), "text")}${F("household.persons.0.birth", tr("general.birth"), "month")}${C("age0")}<div class="retireline">${C("retire", 0)}</div></div>
    ${state.partner
      ? `<div class="person"><div class="phead"><b>${tr("general.person2")}</b><button class="btn ghost small" data-action="partner-del" title="${tr("general.removePerson2")}">✕</button></div>${F("household.persons.1.name", tr("general.name"), "text")}${F("household.persons.1.birth", tr("general.birth"), "month")}${C("age1")}<div class="retireline">${C("retire", 1)}</div></div>`
      : `<div class="person ghost"><button class="btn" data-action="partner-add">${tr("general.addPerson2")}</button><span class="computed">${tr("general.doubleIncome")}</span></div>`}
  </div>
  <div style="margin-top:14px">${Chk("household.married", tr("general.married"))}</div>
  ${state.partner ? `<div class="grid2" style="margin-top:10px">${state.household.married ? F("household.ahvCoupleCap", tr("general.ahvCap"), "chf") : ""}</div>
    <p class="hint">${state.household.married ? tr("general.ahvCapMarried") : tr("general.ahvCapSingle")} ${tr("general.householdHint")}</p>`
    : `<p class="hint">${tr("general.marriedSingleHint")}</p>`}</div>
  <div class="card"><h3>${tr("general.period")}</h3>
    <div class="grid2"><div>${tr("general.start", { c: C("ms", "start") })}</div><div>${tr("general.end", { c: C("ms", "end") })}</div></div>
    <p class="hint">${tr("general.periodHint")}</p></div>`;

R.milestones = () => { const l = limits(); return `
  <h2>${tr("section.milestones")}</h2><p class="lead">${tr("milestones.intro")}</p>
  <div class="card"><table class="tbl"><tr><th>${tr("milestones.name")}</th><th>${tr("milestones.kind")}</th><th>${tr("milestones.value")}</th><th>${tr("milestones.result")}</th><th></th></tr>
  ${state.milestones.map((ms, i) => { const sys = sysMs(ms); return `<tr class="${ms.id === flashId ? "flash" : ""}">
    <td>${FIXED_MS_IDS.includes(ms.id) && !sys ? `<span title="${tr("milestones.fixedTitle")}">${esc(msLabel(ms))}</span>` : sys ? `<span title="${tr("milestones.fixedTitle")}">${esc(msLabel(ms))}</span><br><span class="computed">${sys.kind === "ahv" ? tr("milestones.ahvRange", { ahvMin: l.ahvMin, ahvMax: l.ahvMax }) : tr("milestones.pkRange", { pkMin: l.pkMin, pkMax: l.pkMax })} ${tr("unit.years")}</span>` : F(`milestones.${i}.name`, "", "text", { bare: true })}</td>
    <td>${Sel(`milestones.${i}.kind`, [["date", tr("milestones.date")], ["age", tr("milestones.ageOf")]], { rerender: 1 })}</td>
    <td style="width:190px">${ms.kind === "date" ? F(`milestones.${i}.date`, "", "month", { bare: true }) : `<div class="refwrap">${sys ? `<span class="computed" style="padding:8px 4px">${esc(person(ms.person).name || tr("milestones.person") + (sys.index + 1))}</span>` : Sel(`milestones.${i}.person`, state.household.persons.map(p => [p.id, p.name]))}${F(`milestones.${i}.years`, "", "years", { bare: true, unit: tr("unit.yearsShort") })}</div>`}</td>
    <td>${C("ms", ms.id)}</td>
    <td>${msLocked(ms) ? `<button class="btn ghost small" disabled title="${esc(sys ? tr("milestones.fixedPerPerson", { name: msLabel(ms) }) : tr("milestones.startEndFixed"))}">✕</button>`
      : `<button class="btn ghost small" data-action="ms-del" data-i="${i}" title="${tr("milestones.delete")}">✕</button>`}</td></tr>`; }).join("")}
  </table><div style="margin-top:10px"><button class="btn small" data-action="ms-add">${tr("milestones.add")}</button></div>
  <p class="hint">${tr("milestones.ageHint")}</p>
  <p class="hint">${tr("milestones.limitsHint", { pkMin: l.pkMin, pkMax: l.pkMax, ahvMin: l.ahvMin, ahvMax: l.ahvMax })}</p></div>`; };

function PensionCards(root, who) {
  const pk = `${root === "partner" ? "partner" : "pension"}.pk`, ahv = `${root === "partner" ? "partner" : "pension"}.ahv`, t = who ? ` · ${esc(who)}` : "";
  // #253: «Ohne Pensionskasse» at the top of the card; when on, the pension fund fields are grey and read-only
  // (the values stay in the plan, the engine counts the pension fund as 0).
  const n = root === "partner" ? 1 : 0, off = !!state.household.persons[n]?.noPensionFund;
  return `<div class="card" id="pkCard${n}"><h3>${tr("pension.pkTitle", { v: t })}</h3>
    ${Chk(`household.persons.${n}.noPensionFund`, tr("pension.noPensionFund"), { rerender: 1 })}
    <p class="hint">${tr("pension.noPensionFundHint", { max: fmtInt(limits().pillar3aMaxLarge) })}</p>
    <fieldset class="locked-area" id="pkBody${n}" ${off ? "disabled" : ""}><div class="grid2">
    ${F(`${pk}.capital`, tr("pension.pkCapital", { startTxt: startTxt() }), "chf")}
    ${fixedAt(n, "pk")}
    ${F(`${pk}.lumpsum`, tr("pension.lumpsum"), "pct")}
    ${F(`${pk}.conversion`, tr("pension.conversion"), "pct")}</div>
    <div style="margin-top:14px">${Series(`${pk}.contribution`, tr("pension.contribution"), "chf")}${Series(`${pk}.interest`, tr("pension.interest"), "pct")}</div>
    <div style="margin-top:10px"><button class="btn ghost small" id="pk-buyin${n}" data-action="pk-buyin" data-n="${n}">${tr("pension.buyInDeduction")}</button></div></fieldset></div>
  <div class="card"><h3>${tr("common.ahv")}${t}</h3><div class="grid2"><div>${F(`${ahv}.monthly`, tr("pension.rentAtStart"), "chf", { hint: tr("pension.rentAtStartHint") })}${C("ahvEff", root === "partner" ? 1 : 0)}</div>
    ${fixedAt(root === "partner" ? 1 : 0, "ahv")}</div></div>
  ${CareCard(n, t)}`;
}
/** #271: care home of person `n`: entry (age, milestone or date), costs per month and «Wohneigentum verkaufen». */
function CareCard(n, t) {
  const P = `household.persons.${n}.careHome`, c = getP(P);
  const body = c ? `<div class="grid2">
      <label class="field"><span>${tr("care.entry")}</span>${CareWhen(P, n)}</label>
      ${F(P + ".monthly", tr("care.monthly"), "chf", { hint: tr("care.monthlyHint") })}</div>
    <div style="margin-top:10px">${Chk(P + ".sell", tr("care.sell"))}</div>
    <p class="hint">${tr(state.partner ? "care.hintCouple" : "care.hintSingle")}</p>` : `<p class="hint">${tr("care.none")}</p>`;
  return `<div class="card" id="careCard${n}"><h3>${tr("care.title", { v: t })}</h3>
    <label class="check"><input type="checkbox" data-action="care-toggle" data-n="${n}" ${c ? "checked" : ""}> ${tr("care.on")}</label>
    ${body}</div>`;
}
/** #271: entry into the care home: age of the person, a milestone or a fixed date (with the age or the date beside it). */
function CareWhen(path, n) {
  const c = getP(path), cur = c.at == null ? "age" : isYM(c.at) ? "__date" : c.at;
  const opt = (v, l) => `<option value="${esc(v)}" ${v === cur ? "selected" : ""}>${esc(l)}</option>`;
  return `<div class="refwrap"><select class="plain" data-path="${path}" data-type="carewhen" data-n="${n}">
    ${opt("age", tr("care.age"))}
    <optgroup label="${tr("ref.milestone")}">${state.milestones.map(ms => opt(ms.id, msLabel(ms))).join("")}</optgroup>
    ${opt("__date", tr("ref.fixedDate"))}</select>
    ${c.at == null ? F(path + ".age", "", "years", { bare: true, unit: tr("unit.yearsShort") }) : isYM(c.at) ? F(path + ".at", "", "month", { bare: true }) : ""}</div>`;
}
/** #271: «age», a milestone or «__date»; the point in time stays the same where it can. */
function setCareWhen(c, v, n) {
  const pid = state.household.persons[n].id, m = c.at == null ? ym2i(person(pid).birth) + Math.round((+c.age || 0) * 12) : refMonth(c.at);
  const known = Number.isFinite(m) && m !== Infinity ? m : startM();
  delete c.at; delete c.age;
  if (v === "age") c.age = Math.max(0, Math.round(ageAt(known, pid) * 100) / 100);
  else c.at = v === "__date" ? i2ym(known) : v;
}
/** #51: Pension fund and AHV start at the fixed milestones of the person. */
function fixedAt(index, kind) {
  const id = index ? (kind === "pk" ? "retire2" : "ahv2") : (kind === "pk" ? "retire" : "ahv");
  return `<label class="field"><span>${tr("pension.payoutFrom")}</span><span class="computed" style="padding:8px 0">${tr("pension.fixedAtText", { esc: esc(msLabel(state.milestones.find(m => m.id === id)) ?? id), c: C("ms", id) })}</span></label>`;
}
R.pension = () => `
  <h2>${tr("section.pension")}</h2><p class="lead">${tr("pension.subtitle")}${state.partner ? tr("pension.bothPersons") : ""}${tr("pension.pillar3aSeparate")}</p>
  ${PensionCards("pension", state.partner ? state.household.persons[0].name : "")}
  ${state.partner ? PensionCards("partner", state.household.persons[1].name) : ""}
  <p class="hint">${C("pkresult")}</p>`;

// ---------- Pillar 3a (#52) ----------
const newAccount = person => ({ person, balance: 0, rate: 0.01, contribution: 0, payouts: [], use: "wealth" });
/** «Hypothek zurückzahlen» requires a tranche with indirect amortization into this account. */
const hasIndirectFor = pid => state.realestate.properties.some(p => p.status !== "rent" && (p.mortgage?.tranches || []).some(t =>
  (t.pillar3a ?? state.household.persons[0].id) === pid && t.periods.some(d => d.amortMode === "indirect" && +d.amort > 0)));
// #55: Month of a 3a payout (date or age of the account holder).
function payoutMonth(x, pid) {
  if (x.kind === "age") { const b = ym2i(person(pid).birth), y = +x.years; return Number.isFinite(b) && x.years !== "" && x.years != null && Number.isFinite(y) ? b + Math.round(y * 12) : NaN; }
  return ym2i(x.date);
}
const p3aViewOf = pid => lastSim?.p3aView?.find(v => v.person === pid) ?? null;
// #341, #467: Reference age and the window of 5 years around it, as in the engine (`ahv::REFERENCE_AGE_MONTHS`,
// `PILLAR3A_WINDOW_MONTHS`).
const P3A_REFERENCE_MONTHS = 65 * 12, P3A_WINDOW_MONTHS = 60;
/** #467: Earliest ordinary 3a payout of a person: 5 years before the reference age (engine: `pillar3a_earliest`). */
function p3aEarliest(pid) { const b = ym2i(person(pid).birth); return Number.isFinite(b) ? b + P3A_REFERENCE_MONTHS - P3A_WINDOW_MONTHS : NaN; }
/** #467: End of the pillar 3a of a person as the engine computes it (preview: reference age, with earned income up to
 * 5 years later); before the first preview the reference age. Kept within the window of the current birth date, as a
 * preview may still be computed with an earlier one. */
function p3aEnd(pid) {
  const b = ym2i(person(pid).birth);
  if (!Number.isFinite(b)) return NaN;
  const ref = b + P3A_REFERENCE_MONTHS, e = ym2i(p3aViewOf(pid)?.end);
  return Number.isFinite(e) ? Math.min(ref + P3A_WINDOW_MONTHS, Math.max(ref, e)) : ref;
}
/** #300, #467: Tranches when switched on first: first tranche at the earliest payout (age 60), the last one at the latest
 * at the end of the pillar 3a (at most 6). */
function tranchesDefault(pid) {
  const b = ym2i(person(pid).birth), end = p3aEnd(pid);
  if (!Number.isFinite(end) || !Number.isFinite(b)) return { enabled: true, fromAge: 60, count: 5 };
  const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x));
  const fromAge = clamp(Math.ceil((p3aEarliest(pid) - b) / 12), 60, 65), last = Math.floor((end - b) / 12);
  return { enabled: true, fromAge, count: clamp(last - fromAge + 1, 1, 6) };
}
/** #300: Months of the tranches (birth month from the age of the first one), or [] when off or incomplete. */
function trancheMonths(acc) {
  const t = acc?.tranches, b = ym2i(person(acc?.person).birth);
  if (!t?.enabled || !Number.isFinite(b) || !Number.isInteger(+t.fromAge) || !Number.isInteger(+t.count) || +t.count < 1 || +t.count > 6) return [];
  return Array.from({ length: +t.count }, (_, n) => b + (+t.fromAge + n) * 12);
}
R.pillar3a = () => {
  const l = limits();
  const cards = state.household.persons.slice(0, 2).map((pp, pi) => {
    const k = state.pillar3a.findIndex(a => a.person === pp.id), who = state.household.persons.length > 1 ? ` · ${esc(pp.name || tr("pillar3a.person") + (pi + 1))}` : "";
    const end = p3aEnd(pp.id), endTxt = Number.isFinite(end) ? ymShow(i2ym(end)) : "?";
    if (k < 0) return `<div class="card"><h3>${tr("pillar3a.title", { who })}</h3><p class="hint">${tr("pillar3a.none")}</p><button class="btn small" data-action="p3a-add" data-person="${esc(pp.id)}">${tr("pillar3a.add")}</button></div>`;
    const A = `pillar3a.${k}`, acc = state.pillar3a[k];
    const uses = hasIndirectFor(pp.id) ? [["wealth", tr("pillar3a.toWealth")], ["repay", tr("pillar3a.repayMortgage")]] : [["wealth", tr("pillar3a.toWealth")]];
    const earliest = Number.isFinite(p3aEarliest(pp.id)) ? ymShow(i2ym(p3aEarliest(pp.id))) : "?";
    const tOn = !!acc.tranches?.enabled, tm = trancheMonths(acc);
    // #300: switch «In Tranchen beziehen»; while on the payout plan is locked (its rows stay; #301: early withdrawals
    // before the limit still apply).
    const tranches = `<div class="p3a-tranches" style="margin-top:12px">${Chk(A + ".tranches.enabled", tr("pillar3a.tranches"), { rerender: 1 })}${infoPop(`<p data-p3a="tranches-info">${tr("pillar3a.tranchesInfo")}</p>`)}
      ${tOn ? `<div class="grid2">${F(A + ".tranches.fromAge", tr("pillar3a.tranchesFromAge"), "years", { int: 1 })}${F(A + ".tranches.count", tr("pillar3a.tranchesCount"), "num", { int: 1 })}</div>
      <p class="hint" data-p3a="tranches">${tm.length ? tr("pillar3a.tranchesHint", { first: ymShow(i2ym(tm[0])), last: ymShow(i2ym(tm[tm.length - 1])), end: endTxt }) : ""}</p>` : ""}</div>`;
    return `<div class="card"><h3>${tr("pillar3a.title", { who })}<button class="btn ghost small" style="float:right" data-action="list-del" data-path="pillar3a" data-i="${k}" title="${tr("pillar3a.remove")}">✕</button></h3>
      <div class="grid3">${F(A + ".balance", tr("pillar3a.balance", { startTxt: startTxt() }), "chf")}${F(A + ".rate", tr("pillar3a.interest"), "pct")}
        ${F(A + ".contribution", tr("pillar3a.contribution"), "chf", { hint: tr(pp.noPensionFund ? "pillar3a.contributionHintLarge" : "pillar3a.contributionHint", { pillar3aMax: fmtInt(pp.noPensionFund ? l.pillar3aMaxLarge : l.pillar3aMax), end: endTxt }) })}</div>
      ${tranches}
      <h4>${tr("pillar3a.payoutPlan")}</h4>${tOn ? `<p class="hint" data-p3a="locked">${tr("pillar3a.payoutPlanLocked", { earliest })}</p>` : ""}
      <fieldset class="locked-area" data-p3a="plan" ${tOn ? "disabled" : ""}><table class="tbl"><tr><th>${tr("pillar3a.when")}</th><th>${tr("pillar3a.result")}</th><th>${tr("pillar3a.amount")}</th><th>${tr("pillar3a.use")}</th><th title="${tr("pillar3a.fromPreview")}">${tr("pillar3a.balanceAfter")}</th><th></th></tr>
      ${(acc.payouts || []).map((x, j) => {
        const P = `${A}.payouts.${j}`;
        return `<tr data-p3a-row="${j}"><td style="width:220px"><div class="refwrap">${Sel(P + ".kind", [["date", tr("pillar3a.date")], ["age", tr("pillar3a.age")]], { rerender: 1 })}${x.kind === "age" ? F(P + ".years", "", "years", { bare: true, unit: tr("unit.yearsShort") }) : F(P + ".date", "", "month", { bare: true })}</div></td>
        <td>${C("p3aat", `${k}.${j}`)}</td>
        <td style="width:170px">${F(P + ".amount", "", "chfopt", { bare: true })}</td>
        <td>${Sel(P + ".use", [...uses, ["home", tr("pillar3a.homeEarly")]])}</td>
        <td style="white-space:nowrap">${C("p3apay", `${k}.${j}`)}</td>
        <td><button class="btn ghost small" data-action="list-del" data-path="${A}.payouts" data-i="${j}" title="${tr("series.removeRow")}">✕</button></td></tr>`;
      }).join("")}</table>
      <div style="margin-top:10px"><button class="btn small" data-action="p3a-payout-add" data-k="${k}">${tr("pillar3a.addPayout")}</button></div></fieldset>
      <p class="hint">${C("p3arest", k)}</p>
      <div class="grid2" style="margin-top:10px"><label class="field"><span>${tOn ? tr("pillar3a.useTranches") : tr("pillar3a.restAtEnd", { end: endTxt })}</span>${Sel(A + ".use", uses)}</label></div>
      <p class="hint">${tr("pillar3a.payoutHint", { earliest, end: endTxt })}</p>
      <p class="hint">${C("p3aprev", k)}</p></div>`;
  }).join("");
  return `<h2>${tr("section.pillar3a")}</h2><p class="lead">${tr("pillar3a.intro")}</p>${cards}
    <p class="hint">${tr("pillar3a.maxHint", { pillar3aMax: fmtInt(l.pillar3aMax), pillar3aMaxLarge: fmtInt(l.pillar3aMaxLarge) })}</p>`;
};

R.flows = () => `
  <h2>${tr("section.flows")}</h2><p class="lead">${tr("flows.intro")}</p>
  <div class="card">${Series("flows.income", state.partner ? tr("flows.incomeOf", { esc: esc(state.household.persons[0].name) }) : tr("flows.income"), "chfyear", "", tr("flows.incomeHint"))}
    ${incomeEnds("flows.incomeEndsAtRetirement")}
    ${state.partner ? `${Series("partner.income", tr("flows.incomeOf", { esc: esc(state.household.persons[1].name) }), "chfyear", "", tr("flows.incomeHint"))}
    ${incomeEnds("partner.incomeEndsAtRetirement")}` : ""}
    ${Series("flows.spending", tr("flows.spending"), "chf", state.partner ? tr("flows.spendingNote") : tr("flows.todayPrices"))}
    <p class="hint">${C("housingshare")}</p></div>
  <div class="card"><h3>${tr("flows.oneOff")} <span class="sub">${tr("flows.oneOffHint")}</span></h3>
    <table class="tbl"><tr><th>${tr("flows.date")}</th><th>${tr("flows.amount")}</th><th>${tr("flows.description")}</th><th></th></tr>
    ${state.flows.extras.map((x, i) => `<tr><td style="width:130px">${F(`flows.extras.${i}.date`, "", "month", { bare: true })}</td><td style="width:200px">${F(`flows.extras.${i}.amount`, "", "chf", { bare: true })}</td><td>${F(`flows.extras.${i}.label`, "", "text", { bare: true })}</td>
      <td><button class="btn ghost small" data-action="list-del" data-path="flows.extras" data-i="${i}">✕</button></td></tr>`).join("")}</table>
    <div style="margin-top:10px"><button class="btn small" data-action="extra-add">${tr("flows.addOneOff")}</button></div></div>`;

R.wealth = () => `
  <h2>${tr("section.wealth")}</h2><p class="lead">${tr("wealth.intro")}</p>
  <div class="card"><h3>${tr("wealth.balances", { startTxt: startTxt() })}</h3><div class="grid3">${F("wealth.stocks", tr("wealth.stocks"), "chf", { hint: C("wquote", "stocks") })}${F("wealth.bonds", tr("wealth.bonds"), "chf", { hint: C("wquote", "bonds") })}${F("wealth.cash", tr("wealth.cash"), "chf")}</div>
    <p class="hint">${C("wealthsum")}</p></div>
  <div class="card">${Series("wealth.stockShare", tr("wealth.stockShare"), "pct")}
    <p class="hint">${tr("wealth.cashHint", { fixedReserveMonths: FIXED_RESERVE_MONTHS })}</p></div>
  ${strategyCard()}`;

/** #69: Indices of the investment strategy: [key, name, explanation]. */
let STOCK_INDICES;
onLanguage(() => STOCK_INDICES = [
  ["worldJst", tr("index.world"), tr("index.worldDesc")],
  ["worldCustom", tr("index.worldCustom"), tr("index.worldCustomDesc")],
  ["chJst", tr("index.swiss"), tr("index.swissDesc")],
  ["chPictet", tr("index.swissPictet"), tr("index.swissPictetDesc")],
  ["sp500", tr("index.sp500"), tr("index.sp500Desc")]
]);
let BOND_INDICES;
onLanguage(() => BOND_INDICES = [
  ["ch", tr("index.confed10"), tr("index.confed10Desc")],
  ["usa", tr("index.us10"), tr("index.us10Desc")],
  ["chShort", tr("index.confedShort"), tr("index.confedShortDesc")],
  ["chPictet", tr("index.swissPictet"), tr("index.swissPictetBondsDesc")]
]);
const REGION_KEYS = ["ch", "usa", "eu", "apac"];
function strategyCard() {
  const own = Engine.web?.series; // #503: the web version computes with series of the user's own
  if (own && state.returns.series) return `<div class="card"><h3>${tr("strategy.title", { info: "" })}</h3>
    ${own.field()}<p class="hint">${C("strategyinfo")}</p>${own.hint()}${own.button()}</div>`;
  const s = state.returns.strategy, desc = (list, k) => esc(list.find(x => x[0] === k)?.[2] || "");
  const weights = s.stocks !== "worldCustom" ? "" : `<div class="grid2">${F("returns.strategy.weights.ch", tr("strategy.swiss"), "pct")}${F("returns.strategy.weights.usa", "USA", "pct")}
      ${F("returns.strategy.weights.eu", "EU", "pct", { hint: tr("strategy.eu") })}${F("returns.strategy.weights.apac", tr("strategy.apac"), "pct", { hint: tr("strategy.apacCountries") })}</div>
    <span data-path="returns.strategy.weights"></span>
    <p class="hint">${tr("strategy.weightsHint", { c: C("wsum") })}</p>`;
  const info = infoPop(`<p>${tr("strategy.info")}</p>
    <p>${tr("strategy.annualHint")}</p>
    <p>${tr("strategy.jstLicense")}</p>
    ${s.stocks === "chPictet" || s.bonds === "chPictet" ? `<p>${tr("strategy.pictetSource")}</p>` : ""}`);
  return `<div class="card"><h3>${tr("strategy.title", { info })}</h3>${own?.field() ?? ""}
    <div class="grid2"><label class="field"><span>${tr("strategy.stocks")}</span>${Sel("returns.strategy.stocks", STOCK_INDICES.map(([k, l]) => [k, l]), { rerender: 1 })}<span class="computed">${desc(STOCK_INDICES, s.stocks)}</span></label>
      <label class="field"><span>${tr("strategy.bonds")}</span>${Sel("returns.strategy.bonds", BOND_INDICES.map(([k, l]) => [k, l]), { rerender: 1 })}<span class="computed">${desc(BOND_INDICES, s.bonds)}</span></label></div>
    ${weights}
    <p class="hint">${C("strategyinfo")}</p>
    ${own ? own.button() : `<div class="libbtns"><button class="btn small" data-action="import-shiller">${tr("strategy.updateShiller")}</button>
      <button class="btn small" data-action="import-snb">${tr("strategy.updateSnb")}</button></div>`}</div>`; // #498: the web version does not update the bundled series
}

let SOURCES;
onLanguage(() => SOURCES = [
  ["fixed", tr("source.fixed"), tr("source.fixedDesc"), true],
  ["historical", tr("source.historical"), tr("source.historicalDesc"), true],
  ["rolling", tr("source.rolling"), tr("source.rollingDesc"), true],
  ["bootstrap", tr("source.bootstrap"), tr("source.bootstrapDesc"), true],
  ["parametric", tr("source.parametric"), tr("source.parametricDesc"), true]
]);
/** #119: Abbreviation of each return source for the name of a saved result. */
let SOURCE_SHORT;
onLanguage(() => SOURCE_SHORT = { fixed: tr("source.fixedShort"), historical: tr("source.historicalShort"), rolling: tr("source.rollingShort"), bootstrap: "MC hist.", parametric: "MC param." });
const paramJoint = () => seriesInfo && !seriesInfo.error ? seriesInfo.parametric?.joint ?? null : null;
/** Which inputs are actually used with the chosen source. */
function returnsUse() {
  const r = state.returns, src = r.source, i = seriesInfo && !seriesInfo.error ? seriesInfo : null;
  const usesSaron = state.realestate.properties.some(p => p.status !== "rent" && (p.mortgage?.tranches || []).some(t => t.periods.some(d => d.type === "saron")));
  const withSeries = ["historical", "rolling", "bootstrap"].includes(src);
  // SARON from the series: only outside its SARON period the fixed value applies.
  const saronGap = !i || !i.saronRange || i.saronRange[0] > i.first || i.saronRange[1] < i.last;
  let extrapolate = false;
  if (src === "historical") {
    const need = i && isYM(r.startDate) ? ym2i(r.startDate) + (endM() - startM()) : Infinity;
    extrapolate = !i || need > ym2i(i.last);
  }
  return {
    series: withSeries,
    extrapolate,
    fixedStocks: src === "fixed" || (extrapolate && r.extrapolation.method === "fixed"),
    // #101: The parametric model takes bonds and inflation from the series; fixed only without a series.
    fixedBonds: src === "fixed" || (src === "parametric" && !paramJoint()) || (extrapolate && r.extrapolation.method === "fixed"),
    fixedInflation: src === "fixed" || (src === "parametric" && !paramJoint()) || (extrapolate && r.extrapolation.method === "fixed"),
    // #307/AK2: the parametric model with a series derives SARON from the drawn inflation
    fixedSaron: usesSaron && (src === "fixed" || (src === "parametric" && !paramJoint()) || (withSeries && (saronGap || extrapolate))),
    usesSaron
  };
}
R.returns = () => {
  const r = state.returns, src = r.source, u = returnsUse();
  const fields = [u.fixedStocks && F("returns.fixed.stocks", tr("wealth.stocks"), "pct"), u.fixedBonds && F("returns.fixed.bonds", tr("wealth.bonds"), "pct"),
    u.fixedInflation && F("returns.fixed.inflation", tr("returns.inflation"), "pct"), u.fixedSaron && F("returns.fixed.saron", tr("returns.saron"), "pct")].filter(Boolean);
  const fixedTitle = { fixed: tr("returns.fixedTitle"), parametric: u.fixedBonds ? tr("returns.bondsInflSaron") : tr("returns.saronYear") }[src]
    || (u.fixedStocks ? tr("returns.extrapolation") : tr("returns.saronYear"));
  const fixedHint = src === "fixed" ? "" : src === "parametric" ? (u.fixedBonds ? tr("returns.stocksOnly") : tr("returns.saronConst"))
    : [u.fixedStocks && tr("returns.afterSeries"), u.fixedSaron && tr("returns.saronOutside")].filter(Boolean).join(" ");
  const fixed = fields.length ? `<div class="card"><h3>${fixedTitle}</h3><div class="grid2">${fields.join("")}</div>${fixedHint ? `<p class="hint">${fixedHint}</p>` : ""}</div>` : "";
  const series = u.series ? `<div class="card"><h3>${tr("returns.fromStrategy")}</h3><p style="margin:0">${tr("returns.changeStrategy", { c: C("strategyinfo") })}</p></div>` : "";
  let params = "";
  if (src === "historical") params = `<div class="card"><h3>${tr("returns.start")}</h3><div class="grid2">${F("returns.startDate", tr("sweep.histStart"), "month")}</div>
    <p class="hint">${tr("returns.startHint", { c: C("ms", "start") })}</p></div>`;
  if (src === "rolling") params = `<div class="card"><h3>${tr("returns.run")}</h3><p style="margin:0">${C("rolling")}</p></div>`;
  if (src === "bootstrap") params = `<div class="card"><h3>${tr("returns.bootstrap")}</h3><div class="grid3">${F("returns.bootstrap.paths", tr("returns.paths"), "num", { int: true })}${F("returns.bootstrap.block", tr("returns.blockLength"), "months")}${F("returns.bootstrap.seed", tr("returns.seed"), "num", { int: true })}</div>
    <p class="hint">${tr("returns.bootstrapHint")}</p>
    <p class="hint">${tr("returns.seedHint")}</p></div>`;
  if (src === "parametric") {
    const P = (k, label) => F("returns.parametric." + k, label, PARAM_KEYS[k], { hint: C("psug", k) });
    params = `<div class="card"><h3>${tr("returns.stockModel")}</h3><p class="hint" style="margin-top:0">${C("pauto")}</p><div class="grid3">${F("returns.parametric.paths", tr("returns.paths"), "num", { int: true })}${P("mu", tr("returns.drift"))}${P("sigma", tr("returns.volatility"))}
    ${P("df", tr("returns.dof"))}${P("jumpLambda", tr("returns.jumps"))}${P("jumpMu", tr("returns.jumpMu"))}
    ${P("jumpSigma", tr("returns.jumpSigma"))}${F("returns.parametric.seed", tr("returns.seed"), "num", { int: true })}</div>
    <p class="hint">${tr("returns.modelHint")}</p></div>
    <div class="card"><h3>${tr("returns.bondsInfl")} <span class="sub">${tr("returns.displayOnly")}</span></h3><div id="paramJoint">${C("pjoint")}</div></div>
    ${paramJoint() ? `<div class="card" id="paramRates"><h3>${tr("returns.ratesTitle")}</h3><div class="grid3">${F("returns.parametric.realShortRate", tr("returns.realShortRate"), "pctopt", { hint: C("rsug") })}</div>
    <p class="hint">${C("rhint")}</p></div>` : ""}`;
  }
  const extra = !u.extrapolate ? "" : `<div class="card"><h3>${tr("returns.extrapolationTitle")} <span class="sub">${tr("returns.seriesEnds")}</span></h3>
    <div class="grid2"><label class="field"><span>${tr("returns.method")}</span>${Sel("returns.extrapolation.method", [["fixed", tr("returns.fixedValues")], ["average", tr("returns.movingAvg")], ["geometric", tr("returns.movingGeoAvg")]], { rerender: 1 })}</label>
    ${r.extrapolation.method === "fixed" ? "" : F("returns.extrapolation.range", tr("returns.avgOver"), "num", { unit: tr("unit.years"), int: true })}</div></div>`;
  return `<h2>${tr("section.returns")}</h2><p class="lead">${tr("returns.intro")}</p>
    <div class="card"><div class="choices">${SOURCES.map(([k, t, d, ok]) => `<div class="choice ${k === src ? "on" : ""} ${ok ? "" : "off"}" ${ok ? `data-action="set" data-path="returns.source" data-value="${k}"` : ""}><b>${t}</b><small>${d}</small></div>`).join("")}</div></div>
    ${series}${params}${extra}${fixed}
    <p class="hint">${tr("returns.inflationHint")} ${src !== "fixed" ? tr("returns.previewBasis", { c: C("basis") }) : ""}</p>
    ${inflationExpert()}`;
};

// ---------- #306: exceptions from inflation ----------
/** #306: A flag of inflation is «with inflation» unless it is `false`; plans without the marker `indexedByDefault`
 *  (older results) keep the earlier default `legacy`. */
const indexedOf = (plan, flag, legacy = false) => flag ?? (plan.indexedByDefault ? true : legacy);
/** #306: Rent and inflation: "until" (until moving in, then nominal), "always" or "nominal". */
const rentInflation = (plan, p) => p.inflationRent === false ? "nominal" : p.inflationRent === true || !plan.indexedByDefault ? "always" : "until";
/** #306: The amounts of the plan that grow with inflation and can be set to «nominal» (AK1, AK4): [path, label]
 *  (labels as text, not escaped). */
function inflationItems(plan = state) {
  const ps = plan.household?.persons || [], two = !!plan.partner && ps.length > 1;
  const of = (key, i) => two ? tr("infl.ofPerson", { what: tr(key), name: personLabel(ps[i], i) }) : tr(key);
  const nameOf = id => { const i = ps.findIndex(q => q.id === id); return i < 0 ? id : personLabel(ps[i], i); };
  const props = plan.realestate?.properties || [];
  return [
    ["flows.spendingIndexed", tr("infl.spending")],
    ...ps.map((p, i) => p.careHome && [`household.persons.${i}.careHome.indexed`, two ? tr("infl.ofPerson", { what: tr("infl.care"), name: personLabel(p, i) }) : tr("infl.care")]),
    ["flows.incomeIndexed", of("infl.income", 0)], two && ["partner.incomeIndexed", of("infl.income", 1)],
    ["pension.pk.contributionIndexed", of("infl.pkContribution", 0)], two && ["partner.pk.contributionIndexed", of("infl.pkContribution", 1)],
    ...(plan.pillar3a || []).map((a, j) => [`pillar3a.${j}.contributionIndexed`, two ? tr("infl.ofPerson", { what: tr("infl.pillar3a"), name: nameOf(a.person) }) : tr("infl.pillar3a")]),
    ["taxes.pillar3aMaxIndexed", tr("infl.pillar3aMax")],
    ["pension.ahv.indexed", of("infl.ahv", 0)], two && ["partner.ahv.indexed", of("infl.ahv", 1)],
    ["taxes.indexed", tr("infl.taxes")],
    ["flows.extrasIndexed", tr("infl.extras")],
    ["taxes.oneOffIndexed", tr("infl.oneOff")], ["taxes.oneOffWealthIndexed", tr("infl.oneOffWealth")],
    ...props.flatMap((p, i) => p.status === "rent" ? [] : [
      [`realestate.properties.${i}.inflationValue`, tr("infl.value", { nm: p.name || tr("params.property") })],
      [`realestate.properties.${i}.inflationFixCosts`, tr("infl.fixCosts", { nm: p.name || tr("params.property") })]]),
  ].filter(Boolean);
}
const getIn = (plan, path) => path.split(".").reduce((a, k) => a?.[k], plan);
/** #306/AK4: the exceptions set in `plan` as text («keine» without one). */
function inflationExceptions(plan = state) {
  const list = inflationItems(plan).filter(([path]) => getIn(plan, path) === false).map(([, what]) => tr("infl.nominal", { what }));
  (plan.realestate?.properties || []).forEach(p => {
    if (p.status !== "rent") return;
    const r = rentInflation(plan, p), nm = p.name || tr("params.property");
    if (r === "nominal") list.push(tr("infl.nominal", { what: tr("infl.rent", { nm }) }));
    if (r === "always") list.push(tr("infl.rentAlwaysOf", { nm }));
  });
  return list;
}
function inflAssumptions() {
  const list = inflationExceptions();
  // #284: the real wage growth of the AHV mixed index is an assumption too
  const wage = tr("infl.realWageAssume", { pct: fmtPct(state.returns.realWageGrowth ?? 0.005) });
  return `${list.length ? tr("infl.assumeExceptions", { list: esc(list.join(", ")) }) : tr("infl.assumeNone")}; ${wage}`;
}
/** #306/AK4: «Experte» with the exceptions «nominal, ohne Teuerung» per amount; opens by itself with an exception. */
function inflationExpert() {
  const open = taxOpen.infl ?? inflationExceptions().length > 0;
  const nominal = ([path, label]) => `<label class="check"><input type="checkbox" data-path="${path}" data-type="nominal" ${getP(path) === false ? "checked" : ""}> ${esc(label)}</label>`;
  const rents = state.realestate.properties.map((p, i) => p.status !== "rent" ? "" : `<label class="field"><span>${tr("infl.rent", { nm: esc(p.name || tr("params.property")) })}</span>
    <select class="plain" data-path="realestate.properties.${i}.inflationRent" data-type="rentinfl">${[["", tr("infl.rentUntil")], ["always", tr("infl.rentAlways")], ["nominal", tr("infl.rentNominal")]]
      .map(([k, l]) => `<option value="${k}" ${(rentInflation(state, p) === (k || "until")) ? "selected" : ""}>${l}</option>`).join("")}</select></label>`).join("");
  return `<details class="taxsettings" id="infl-expert" data-tax-open="infl"${open ? " open" : ""}>
    <summary class="card taxassume" id="infl-assumptions"><b>${tr("infl.expert")}:</b> ${tr("infl.expertSummary")} · <span data-infl-assumptions>${C("inflAssumptions")}</span></summary>
    <div class="card" id="infl-ahv"><h3>${tr("infl.ahvTitle")}</h3><div class="grid2">${F("returns.realWageGrowth", tr("infl.realWage"), "pct")}</div>
    <p class="hint">${tr("infl.ahvHint")}</p></div>
    <div class="card" id="infl-exceptions"><h3>${tr("infl.title")}</h3><p class="hint" style="margin-top:0">${tr("infl.hint")}</p>
    <div class="grid2">${inflationItems().map(nominal).join("")}</div>
    ${rents ? `<div class="grid2" style="margin-top:10px">${rents}</div>` : ""}
    <p class="hint">${tr("infl.zeroHint")} ${helpLink("inflation", tr("infl.helpLink"))}</p></div></details>`;
}

let STRATS;
onLanguage(() => STRATS = [
  ["standard", tr("strat.standard"), tr("strat.standardDesc"), true],
  ["three_buckets", tr("strat.buckets"), tr("strat.bucketsDesc"), true],
  ["guardrails", tr("strat.guardrails"), tr("strat.guardrailsDesc"), true],
  ["fixed_rate", tr("strat.fixedRate"), tr("strat.fixedRateDesc"), true],
  ["vpw", tr("strat.vpw"), tr("strat.vpwDesc"), true],
  ["endowment", tr("strat.endowment"), tr("strat.endowmentDesc"), true],
  // #328/AK1: selectable once the plan has a rule (from the AI or the file, #323)
  ["custom", tr("strat.custom"), tr("strat.customDesc"), w => !!w.custom]
]);
/** #119: Abbreviation of each strategy (3 buckets with guardrails separately) for the name of a saved result. */
let STRAT_SHORT;
onLanguage(() => STRAT_SHORT = { standard: tr("strat.standard"), three_buckets: tr("strat.bucketsShort"), three_buckets_guardrails: tr("strat.bucketsGuardShort"), guardrails: tr("strat.guardrails"), fixed_rate: tr("strat.fixedRateShort"), vpw: "VPW", endowment: tr("strat.endowmentShort"), custom: tr("strat.custom") });
R.withdrawal = () => {
  const w = state.withdrawal;
  const strats = STRATS.map(([k, t, d, can]) => [k, t, d, typeof can === "function" ? can(w) : can]);
  return `<h2>${tr("section.withdrawal")}</h2><p class="lead">${tr("withdrawal.intro")}</p>
  <div class="card"><div class="choices">${strats.map(([k, t, d, ok]) => `<div class="choice ${k === w.strategy ? "on" : ""} ${ok ? "" : "off"}" ${ok ? `data-action="set" data-path="withdrawal.strategy" data-value="${k}"` : ""}><b>${t}</b><small>${d}</small></div>`).join("")}</div></div>
  ${w.strategy === "three_buckets" ? `<div class="card"><h3>${tr("withdrawal.buckets")}</h3><div class="grid3">${F("withdrawal.buckets.cashYears", tr("withdrawal.bucket1"), "years")}${F("withdrawal.buckets.bondYears", tr("withdrawal.bucket2"), "years")}${F("withdrawal.buckets.refillThreshold", tr("withdrawal.sellRule"), "pct")}${F("withdrawal.buckets.reserveMonths", tr("withdrawal.reserveIntra"), "months")}</div>
    <div class="buckets">
      <div class="bucket"><div class="bn">${tr("withdrawal.bucket1")}</div><div class="bv">${C("bucket", "cash")}</div><div class="bar" style="background:var(--c3)"></div></div>
      <div class="bucket"><div class="bn">${tr("withdrawal.bucket2")}</div><div class="bv">${C("bucket", "bond")}</div><div class="bar" style="background:var(--c2)"></div></div>
      <div class="bucket"><div class="bn">${tr("withdrawal.bucket3")}</div><div class="bv">${C("bucket", "stock")}</div><div class="bar" style="background:var(--c1)"></div></div></div>
    <p class="hint">${tr("withdrawal.splitHint")}</p>
    <p class="hint">${tr("withdrawal.rulesHint")}</p>
    <div class="grid2"><label class="field"><span>${tr("withdrawal.spending")}</span>${Sel("withdrawal.buckets.spending", [["planned", tr("withdrawal.asPlanned")], ["guardrails", tr("withdrawal.withGuardrails")]], { rerender: 1 })}</label></div>
    <p class="hint">${bucketsGuardrails() ? tr("withdrawal.guardrailsHint") : tr("withdrawal.plannedHint")}</p></div>
    ${bucketsGuardrails() ? GuardrailsCard() + WithdrawalLimits() : ""}`
    : w.strategy === "fixed_rate" ? `<div class="card"><h3>${tr("strat.fixedRate")}</h3><div class="grid3">${F("withdrawal.fixedRate.rate", tr("withdrawal.rate"), "pct")}</div>
      <p class="hint">${C("wdinit")}</p>
      <p class="hint">${tr("withdrawal.fixedRateHint")}</p></div>${WithdrawalLimits()}`
    : w.strategy === "guardrails" ? GuardrailsCard() + WithdrawalLimits()
    : w.strategy === "vpw" ? `<div class="card"><h3>${tr("withdrawal.vpw")} <span class="sub">VPW</span></h3><div class="grid2">${F("withdrawal.vpw.horizonAge", tr("withdrawal.untilAge"), "num", { unit: tr("unit.yearsShort") })}${F("withdrawal.vpw.realReturn", tr("withdrawal.realReturn"), "pct")}</div>
      <p class="hint">${C("wdinit")}</p>
      <p class="hint">${tr("withdrawal.vpwHint")}</p></div>${WithdrawalLimits()}`
    : w.strategy === "endowment" ? `<div class="card"><h3>${tr("strat.endowment")} <span class="sub">${tr("withdrawal.yale")}</span></h3><div class="grid2">${F("withdrawal.endowment.rate", tr("withdrawal.targetRate"), "pct")}${F("withdrawal.endowment.smoothing", tr("withdrawal.weight"), "pct")}</div>
      <p class="hint">${C("wdinit")}</p>
      <p class="hint">${tr("withdrawal.endowmentHint")}</p></div>${WithdrawalLimits()}`
    : w.strategy === "custom" ? CustomRuleCard(w.custom) + WithdrawalLimits()
    : `<div class="card"><h3>${tr("strat.standard")}</h3>${Series("wealth.reserveMonths", tr("withdrawal.reserve"), "months", tr("withdrawal.reserveHint"))}
      <p class="hint">${tr("withdrawal.stockShareHint", { fixedReserveMonths: FIXED_RESERVE_MONTHS })}</p></div>`}`;
};

/** #6: 3 buckets whose spending is controlled by the guardrails. */
const bucketsGuardrails = (w = state.withdrawal) => w?.strategy === "three_buckets" && w.buckets?.spending === "guardrails";
/** Key of the withdrawal strategy of a plan; 3 buckets with guardrails has its own (as in the optimization). */
const stratKey = w => bucketsGuardrails(w) ? "three_buckets_guardrails" : w?.strategy;
function GuardrailsCard() {
  return `<div class="card"><h3>${tr("strat.guardrails")} <span class="sub">${tr("guardrails.subtitle")}</span></h3><div class="grid2">${F("withdrawal.guardrails.initialRate", tr("guardrails.startRate"), "pct")}${F("withdrawal.guardrails.adjust", tr("guardrails.adjust"), "pct")}
      ${F("withdrawal.guardrails.upper", tr("guardrails.upper"), "pct")}${F("withdrawal.guardrails.lower", tr("guardrails.lower"), "pct")}</div>
      <p class="hint">${C("wdinit")}</p>
      <p class="hint">${tr("guardrails.hint")}</p></div>`;
}
/** #328/AK1: the own rule (#323) read-only: the trees as formulas, the parameters as a table. */
function CustomRuleCard(c = {}) {
  const tree = (key, label) => `<div class="field formula"><span>${label}</span><code data-path="withdrawal.custom.${key}">${esc(exprText(c[key]))}</code></div>`;
  const params = Object.entries(c.params ?? {});
  const table = `<table class="tbl" data-path="withdrawal.custom.params"><tr><th>${tr("customRule.param")}</th><th>${tr("customRule.value")}</th></tr>
      ${params.map(([k, v]) => `<tr><td><code>$${esc(k)}</code></td><td>${esc(typeof v === "number" ? fmtNum(v, 6) : v)}</td></tr>`).join("")}</table>`;
  return `<div class="card" id="custom-rule"><h3>${tr("strat.custom")} <span class="sub">${tr("customRule.readOnly")}</span></h3>
    ${tree("budget", tr("customRule.budget"))}${c.memory != null ? tree("memory", tr("customRule.memory")) : ""}
    ${params.length ? table : `<p class="hint">${tr("customRule.noParams")}</p>`}
    <p class="hint">${tr("customRule.hint")}</p></div>`;
}
/** #328/AK1: binary operators of a tree: precedence and sign (`and`/`or` as a word of the language). */
const EXPR_INFIX = { or: [1, "customRule.or"], and: [2, "customRule.and"], gt: [3, ">"], ge: [3, "≥"], lt: [3, "<"], le: [3, "≤"],
  add: [4, "+"], sub: [4, "−"], mul: [5, "×"], div: [5, "÷"], pow: [7, "^"] };
/** #328/AK1: precedence an argument `i` of the binary operator `op` (precedence `p`) needs to go without parentheses. */
const exprLevel = (op, p, i) => p === 3 ? p + 1 : (op === "sub" || op === "div") && i > 0 ? p + 1 : op === "pow" && i === 0 ? p + 1 : p;
/** #328/AK1: a tree of #323 as a formula: numbers in Swiss format, variables and `$parameters` as written, binary
 *  operators infix with parentheses only where needed, the others as functions (`max(a, b)`, `wenn(c, a, b)`). */
function exprText(n, outer = 0) {
  const wrap = (p, s) => p < outer ? `(${s})` : s;
  if (typeof n === "number") return n < 0 && outer > 0 ? `(${fmtNum(n, 6)})` : fmtNum(n, 6);
  if (typeof n === "string") return n;
  const [op, raw] = n && typeof n === "object" ? Object.entries(n)[0] ?? [] : [];
  if (!op) return "?";
  const a = Array.isArray(raw) ? raw : [raw];
  if (EXPR_INFIX[op]) {
    const [p, sym] = EXPR_INFIX[op], s = sym.includes(".") ? tr(sym) : sym;
    return wrap(p, a.map((x, i) => exprText(x, exprLevel(op, p, i))).join(` ${s} `));
  }
  if (op === "neg") return wrap(6, `−${exprText(a[0], 6)}`);
  if (op === "not") return wrap(3, `${tr("customRule.not")} ${exprText(a[0], 4)}`);
  if (op === "abs") return `|${exprText(a[0])}|`;
  return `${op === "if" ? tr("customRule.if") : op}(${a.map(x => exprText(x)).join(", ")})`;
}
function WithdrawalLimits() {
  return `<div class="card"><h3>${tr("limits.title")} <span class="sub">${tr("limits.hint")}</span></h3><div class="grid2">${F("withdrawal.floor", tr("limits.lower"), "pct")}${F("withdrawal.ceiling", tr("limits.upper"), "pct")}</div>
    <p class="hint">${tr("limits.example")}</p></div>`;
}
function TaxTable(key, label, xlabel) {
  return `<div class="series"><div class="shead"><span class="t">${label}</span></div><div class="sbody"><div><table class="tbl"><tr><th>${tr("taxTable.from", { xlabel })}</th><th>${tr("taxTable.rate")}</th><th></th></tr>
  ${getP("taxes." + key).map((r, i) => `<tr><td>${F(`taxes.${key}.${i}.0`, "", "chf", { bare: true })}</td><td>${F(`taxes.${key}.${i}.1`, "", "pct", { bare: true })}</td><td><button class="btn ghost small" data-action="list-del" data-path="taxes.${key}" data-i="${i}">✕</button></td></tr>`).join("")}</table>
  <div style="margin-top:8px"><button class="btn small" data-action="tax-add" data-key="${key}">${tr("taxTable.addStep")}</button></div></div>
  <svg class="mini" data-taxmini="${key}" viewBox="0 0 300 64" preserveAspectRatio="none" style="height:110px"></svg></div></div>`;
}
