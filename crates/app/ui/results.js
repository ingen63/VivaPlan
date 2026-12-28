// VivaPlan user interface: results view: header, charts and Monte Carlo (#318; order of loading in index.html).
"use strict";

// ---------- Results view ----------
let showTaxCols = false;
/** Years whose 3-bucket derivation is expanded in the yearly values. */
const bucketOpen = new Set();
let resultTab = "overview", realView = true, compPercent = false, detailP = 50, mktPct = false, mktLog = false, resultZoom = null, compareOpen = false;
/** #395/AK4: Sets the tab of the results; the only place that assigns `resultTab`. */
function setResultTab(tab) { resultTab = tab; }
function showResults(on) {
  if (!on) unpark();
  savedOpt = null;
  $("#results").hidden = !on; $(".layout").hidden = on; $("#timeline").hidden = on;
  if (on) $("#resultsPick").innerHTML = "";
  applySmall(); // #499
  if (!on) { lastRun = null; renderDerived(); }
}
/** Asks before a calculation of more than ${LONG_RUN_SECONDS} s estimated duration; `false` if the user cancels. */
async function confirmLongRun() {
  if (bench.us == null) await ensureBench();
  if (bench.us == null) return true;
  const { runs, sec } = scenSeconds();
  if (!(sec > LONG_RUN_SECONDS)) return true;
  return !!await ask(tr("run.longTitle"), `${tr("run.longText", { esc: esc(fmtShort(sec)), runs: fmtInt(runs) })} ${runs === 1 ? tr("run.run") : tr("run.runs")}${tr("run.longTail")}`, null, tr("run.startAnyway"));
}
/**
 * #110: If the plan has unsaved changes, the app asks before the simulation whether to save.
 * Only in the desktop app (in the browser «Speichern» is a download); `askSaveDev` in the settings turns it on for tests.
 * `false` if the user cancels or saving does not succeed.
 */
async function confirmSaveBeforeRun() {
  if (!dirty || !askSaveOn() || !(Engine.inApp || Pref.get("askSaveDev", false))) return true;
  const r = await ask(tr("run.saveTitle"), `${tr("run.saveText")}${currentPath ? "" : tr("run.noFileName")}${tr("run.saveTail")}`, null, tr("quit.save"), tr("run.withoutSaving"));
  if (r === null) return false;
  if (r === true) { await save(false); if (dirty) return false; }
  return true;
}
// #125: Header of the results. For a result first its name (saved or just stored), then the kind
// of run; the name is shortened and is shown in full in the tooltip. Without a name only the kind.
let lastRunName = null, resultHead = "";
function plainTitle(t) { const el = $("#resultsTitle"); el.textContent = t; el.removeAttribute("title"); }
function setResultsTitle(head = resultHead) {
  resultHead = head;
  const name = savedView ? savedView.name : lastRunName;
  if (!name) return plainTitle(head);
  const el = $("#resultsTitle");
  el.innerHTML = `<span class="rtname">${esc(name)}</span><span class="rtsep"> · </span><span class="rtkind">${esc(head)}</span>`;
  el.title = name;
}
async function runSimulation(tab = "overview", { noConfirm = false } = {}) {
  if (await blockedByErrors()) return;
  if (!await confirmSaveBeforeRun()) return;
  if (!noConfirm && !await confirmLongRun()) return;
  unpark(); showResults(true); setResultTab(tab); detailP = 50; resetVariation(); lastRunName = null;
  plainTitle(tr("run.running")); $("#resultsInfo").textContent = ""; $("#resultsTabs").innerHTML = "";
  $("#resultsBody").innerHTML = jobCard(tr("run.running"), tr("run.local"));
  try {
    const planAtRun = withAffordability(state);
    lastRun = await withJob(() => Engine.call("run_simulation", { plan: state, path: currentPath, jobId: job.id }));
    lastRunPlan = planAtRun;
    if (isCancelled(lastRun.error)) { lastRun = null; showResults(false); return toast(tr("run.cancelled")); }
    await derive(lastRun);
    renderResults(lastRun); document.documentElement.dataset.rendered = resultTab; rememberRun(lastRun);
    if (!lastRun.error) Steps.mark("run"); }
  catch (e) { plainTitle(tr("run.error")); $("#resultsBody").innerHTML = `<div class="card errcard">${esc(errText(e))}</div>`; }
}
const kpi = (k, v, s = "", cls = "", tip = "") => `<div class="kpi ${cls}"${tip ? ` title="${esc(tip)}"` : ""}><div class="k">${k}</div><div class="v">${v}</div><div class="s">${s}</div></div>`;
/** Legend; entry [color, text, opacity, line style]: with line style «solid» or «dashed» a line symbol instead of the box. */
const legend = items => `<div class="legend">${items.map(([c, t, o, line]) => `<span>${line
  ? `<svg class="lsym" width="22" height="10" viewBox="0 0 22 10" aria-hidden="true"><line x1="0" x2="22" y1="5" y2="5" stroke="var(${c})" stroke-width="2" ${line === "dashed" ? 'stroke-dasharray="5 3"' : ""}/></svg>`
  : `<i style="background:var(${c})${o ? `;opacity:${o}` : ""}"></i>`}${t}</span>`).join("")}</div>`;
let WEALTH_LEGEND;
onLanguage(() => WEALTH_LEGEND = legend([["--c1", tr("legend.liquid")], ["--c2", tr("legend.propertyNet")], ["--c3", tr("legend.pension")]]));
const atAge = month => tr("results.atAge", { month: ymShow(month), ageStr: ageStr(ym2i(month)) });
/** Does the plan have mortgages whose renewal is checked for affordability? */
const hasProperties = () => state.realestate.properties.some(p => p.status !== "rent");
/** Property sales of a run, one row «Name: MM.YYYY» per sale; emergency sales with warning icon, without a sale «–». */
function propertySales(res) {
  const sales = (res?.propertyEvents || []).filter(e => e.kind === "sale" || e.kind === "emergencySale").sort((a, b) => ym2i(a.month) - ym2i(b.month));
  return sales.length ? sales.map(e => `<div>${esc(e.property)}: ${ymShow(e.month)}${e.kind === "emergencySale" ? ` ${houseWarn(tr("timeline.emergency"))}` : ""}</div>`).join("") : "–";
}
/** Property events of a run, chronological: purchase, sale, emergency sale (with reason) and mortgage renewal with their amounts. */
function propertyEvents(res) {
  const evs = [...(res.propertyEvents || [])].sort((a, b) => ym2i(a.month) - ym2i(b.month));
  const n = v => fmtInt(v), part = (label, v) => `<span class="pe"><span class="k">${label}</span> ${v}</span>`;
  const TYPE = { purchase: tr("timeline.buy"), sale: tr("timeline.sell"), emergencySale: tr("timeline.emergency"), renewal: tr("propEvents.renewal") };
  const detail = e => {
    if (e.kind === "purchase") return [part(tr("propEvents.price"), n(e.price)), part(tr("propEvents.equity"), n(e.equity)), part(tr("propEvents.mortgage"), n(e.mortgage))];
    if (e.kind === "sale" || e.kind === "emergencySale") {
      const p = [part(tr("propEvents.proceeds"), n(e.proceeds)), part(tr("propEvents.mortgageRepaid"), n(e.debtRepaid))];
      if (e.gainTax > 0) p.push(part(tr("propEvents.gainTax"), fmtTax(e.gainTax))); // #143/AK2
      p.push(part(tr("propEvents.netProceeds"), `<b>${n(e.net)}</b>`));
      if (e.reason) p.push(part(tr("propEvents.reason"), `<span class="bad">${esc(msgText(e.reason))}</span>`));
      if (e.note) p.push(part(tr("propEvents.note"), esc(msgText(e.note))));
      return p;
    }
    const p = [part(tr("propEvents.affordability"), e.affordable ? tr("propEvents.given") : `<span class="bad">${tr("propEvents.notGiven")}</span>`)];
    if (e.reason) p.push(part(tr("propEvents.mortgage"), `<span class="bad">${tr("propEvents.notRenewed")}</span> ${tr("propEvents.emergencyReason", { debtBefore: n(e.debtBefore), reason: esc(msgText(e.reason)) })}`));
    else p.push(part(tr("propEvents.debtBeforeAfter"), `${n(e.debtBefore)} / ${n(e.debtAfter)}`));
    if (e.lumpSum > 0) p.push(part(tr("propEvents.oneOffAffordability"), `<b>${n(e.lumpSum)}</b>`));
    if (e.rate != null) p.push(part(tr("propEvents.rate"), `${fmtNum(e.rate * 100, 2)} %`));
    return p;
  };
  const body = evs.length
    ? `<div class="tscroll"><table class="tbl"><tr><th class="l">${tr("propEvents.when")}</th><th class="l">${tr("propEvents.event")}</th><th class="l">${tr("propEvents.property")}</th><th class="l">${tr("propEvents.amountsIn", { cur: cur() })}</th></tr>
      ${evs.map(e => `<tr><td class="l">${atAge(e.month)}</td><td class="l ${e.kind === "emergencySale" ? "bad" : ""}">${TYPE[e.kind]}</td><td class="l">${esc(e.property)}</td><td class="l pes">${detail(e).join("")}</td></tr>`).join("")}</table></div>
      <p class="hint">${tr("propEvents.nominalHint")}${evs.some(e => e.gainTax > 0) ? ` ${tr("propEvents.gainTaxHint")} ${tr("taxes.checkBeforeDecision")}` : ""}</p>`
    : `<p class="hint" style="margin:0">${tr("propEvents.none")}</p>`;
  return card(tr("section.realestate"), tr("propEvents.subtitle"), body);
}
/**
 * 3-bucket strategy: derivation of the bucket sizes (spending, deducted income, net need, targets), return criterion,
 * triggered case (January, A, B, C), transfers and bucket balances before and after the refill (each before the spending of the month).
 * The refills of a year appear expandable in the yearly values (`yearTable`).
 */
function bucketDerivation(rs) {
  const n = v => fmtInt(v);
  const pct = v => `${fmtNum(v * 100, 1)} %`;
  const CASE = { Januar: tr("buckets.januaryRefill"), A: tr("buckets.triggerA"), B: tr("buckets.triggerB"), C1: tr("buckets.triggerC1"), C2: tr("buckets.triggerC2") };
  const side = x => (x === 0 ? tr("buckets.external") : x === 4 ? tr("buckets.reservation") : tr("buckets.bucketN", { x }));
  const rows = rs.map(r => {
    const b = r.basis, inflow = r.trigger === "B";
    const cond = inflow ? "–" : r.conditionIgnored ? `<small>${tr("buckets.ignored")}</small>` : `${r.conditionMet ? tr("buckets.met") : `<span class="bad">${tr("buckets.notMet")}</span>`}<br><small>${pct(r.stockReturn)} (${esc(msgText(r.returnBasis))}) ${r.conditionMet ? "≥" : "<"} ${pct(r.threshold)}</small>`;
    const moves = r.moves?.length ? r.moves.map(x => `${side(x.from)} → ${side(x.to)}: ${n(x.amount)}`).join("<br>") : "–";
    const basis = inflow ? `<td colspan="8" class="l"><small>${tr("buckets.noRefill")}</small></td>`
      : `<td>${n(b.living)}${b.livingSource === "Guardrails" ? tr("buckets.guardrailsSmall") : ""}</td><td>${n(b.housing + (b.care ?? 0))}</td><td>${n(b.pillar3a ?? 0)}</td><td>${fmtTax(b.incomeTax)}</td><td>${n(b.ahv)}</td><td>${n(b.pk)}</td><td>${n(b.earned)}</td><td><b>${n(r.need)}</b></td>`;
    const targets = inflow ? "<td>–</td><td>–</td>" : `<td>${n(r.target1)}</td><td>${n(r.target2)}</td>`;
    const passed = (r.trigger === "A" || r.trigger === "C1") && r.passedMonths > 0 ? `<br><small>${tr("buckets.targetsShortened", { passedMonths: r.passedMonths })}</small>` : "";
    const base = inflow || !b.source ? "" : `<br><small>${esc(msgText(b.source))}</small>`;
    return `<tr><td class="l">${atAge(r.month)}</td><td class="l"><b>${esc(CASE[r.trigger] || r.trigger)}</b><br><small>${esc(msgText(r.reason))}</small>${base}${passed}</td>
      ${basis}${targets}<td class="l">${cond}</td>
      <td class="l">${moves}${r.payment > 0 && r.trigger !== "B" ? `<br><small>${tr("buckets.beforeSpending", { payment: n(r.payment) })}</small>` : ""}</td>
      <td>${n(r.before[0])} / ${n(r.before[1])} / ${n(r.before[2])}</td><td>${n(r.after[0])} / ${n(r.after[1])} / ${n(r.after[2])}</td></tr>`;
  }).join("");
  return `<div class="tscroll"><table class="tbl num"><tr><th class="l">${tr("buckets.when")}</th><th class="l">${tr("buckets.trigger")}</th>
      <th title="${tr("buckets.livingTitle")}">${tr("buckets.living")}</th><th>${tr("buckets.housing")}</th><th title="${tr("buckets.pillar3aTitle")}">3a</th><th title="${tr("buckets.incomeTaxTitle")}">${tr("buckets.incomeTax")}</th><th title="${tr("buckets.ahvTitle")}">${tr("common.ahv")}</th><th title="${tr("buckets.pkTitle")}">${tr("buckets.pkPension")}</th><th title="${tr("buckets.earnedTitle")}">${tr("buckets.earned")}</th><th title="${tr("buckets.netNeedTitle")}">${tr("buckets.netNeed")}</th>
      <th>${tr("buckets.target1")}</th><th>${tr("buckets.target2")}</th><th class="l" title="${tr("buckets.criterionTitle")}">${tr("buckets.criterion")}</th><th class="l" title="${tr("buckets.transfersTitle")}">${tr("buckets.transfers")}</th><th title="${tr("buckets.beforeTitle")}">${tr("buckets.before")}</th><th title="${tr("buckets.afterTitle")}">${tr("buckets.after")}</th></tr>${rows}</table></div>`;
}
const bucketHint = () => `<p class="hint">${tr("buckets.hint", { cur: cur() })}</p>`;
/** 3-bucket bookkeeping (refills, inflows, reservations) is in the yearly values; the messages of the deficit phase stay. */
const isBucketBooking = e => (e.kind === "buckets" && e.code !== "event_buckets_empty")
  || (state.withdrawal.strategy === "three_buckets" && e.kind === "withdrawal" && e.code === "event_sale_reserved");
function eventList(evs) {
  evs = evs.filter(e => !isBucketBooking(e));
  return evs.length ? `<ul class="evlist">${evs.map(e => `<li><span>${atAge(e.month)}</span><span>${esc(msgText(e))}</span></li>`).join("")}</ul>` : `<p class="hint" style="margin:0">${tr("results.noEvents")}</p>`;
}
/** Amount nominal or in prices of the start month. */
const rv = (r, x) => realView ? x / r.priceIndex : x;
const realNote = () => realView ? tr("results.real", { ymShow: ymShow(i2ym(startM())) }) : tr("results.nominalLower");
const xLabel = m => `${m / 12} · ${Math.round(ageAt(m))} ${tr("unit.yearsShort")}`;
const card = (title, sub, body, cls = "") => `<div class="card ${cls}"><h3>${title}${sub ? ` <span class="sub">${sub}</span>` : ""}</h3>${body}</div>`;
/**
 * Zoom of the result charts, shared by all: { from, to, years } in months since plan start; `years` is the chosen
 * width of a button, null for a mouse selection (custom); null = whole period.
 */
const resultView = () => (resultZoom ? [startM() + resultZoom.from, startM() + resultZoom.to] : null);
const redrawResults = () => { if (compareOpen) compareRuns(); else if (lastRun) renderResults(lastRun); };
/** Button «N J.»: width N years, centered on the middle of the current range (without zoom: of the duration), kept within the period. */
function stepZoom(years) {
  const total = endM() - startM(), w = years * 12;
  if (!years || w >= total) { resultZoom = null; return; }
  const mid = resultZoom ? (resultZoom.from + resultZoom.to) / 2 : total / 2;
  const from = clamp(Math.round(mid - w / 2), 0, total - w);
  resultZoom = { from, to: from + w, years };
}
/** Mouse selection (months since plan start): selections under one year are ignored, the whole duration resets. */
function setCustomZoom(from, to) {
  const total = endM() - startM(), a = Math.max(0, Math.round(from)), b = Math.min(total, Math.round(to));
  if (b - a < 12) return;
  resultZoom = a <= 0 && b >= total ? null : { from: a, to: b, years: null };
  redrawResults();
}
const zoomAbs = (a, b) => setCustomZoom(a - startM(), b - startM());
/** Zoom buttons of the result charts; the same state in all charts. After a mouse selection no button is active. */
const resultZoomBar = () => {
  const custom = resultZoom && resultZoom.years == null, v = resultView();
  const note = custom ? tr("results.customZoom", { v: fmtNum((v[0] - startM()) / 12, 1), v2: fmtNum((v[1] - startM()) / 12, 1) }) : tr(touchDevice() ? "results.zoomHintTouch" : "results.zoomHint");
  return `<div class="minizoom">${zoomButtons("res-zoom", resultZoom ? (resultZoom.years ?? -1) : 0)}<span>${note}</span></div>`;
};
const chartBox = (id, h = 300, zoom = false) => `${zoom ? resultZoomBar() : ""}<div class="chartwrap"><svg id="${id}" class="bigchart" style="height:${h}px"></svg><div id="${id}-tip" class="tip"></div></div>`;
let FAN_LEGEND;
onLanguage(() => FAN_LEGEND = legend([["--c1", tr("fan.p5to95"), ".25"], ["--c1", tr("fan.p25to75"), ".5"], ["--c1", tr("fan.median"), null, "solid"], ["--warn", tr("fan.p1p99"), null, "dashed"], ["--err", tr("fan.worst"), null, "solid"]])
  + `<p class="hint">${tr("fan.worstHint")}</p>`);
const pName = p => p === 0 ? tr("fan.worstRun") : tr("fan.percentile", { p });

/**
 * #209: Yearly values and digest come from the engine (`yearly`, `digest`); the user interface keeps them per run and
 * result and only formats them. `derive` fetches what is missing before a result is drawn, so that the drawing stays
 * synchronous. Rows: balances at year end, flows as the monthly average of the year, taxes as yearly sum, `flows` the
 * sums of the year for the bar charts.
 */
const DERIVED = new WeakMap();
/** Rows of the engine with the year as text (key of the expandable rows) and the withdrawal rate «–» without wealth at the start. */
const yearRowsOf = list => list.map(v => ({ ...v, y: String(v.year), rate: v.rate ?? (v.yearDraw > 0 ? NaN : null) }));
/** Yearly values and digest of runs (`SimResult`) that do not have them yet. */
const deriveRuns = runs => Promise.all([...new Set(runs.filter(run => run && !DERIVED.has(run)))].map(async run => {
  const [yearly, digest] = await Promise.all([Engine.call("yearly", { run }), Engine.call("digest", { result: { single: { summary: run.summary } } })]);
  DERIVED.set(run, { nominal: yearRowsOf(yearly.nominal), real: yearRowsOf(yearly.real), digest });
}));
/** Everything a result (answer of `run_simulation`, or of `rerun_paths` with `details`) needs for drawing. */
async function derive(result) {
  if (!result || result.error) return result;
  const runs = [result.single, ...(result.batch?.details || result.details || []).map(([, run]) => run)];
  await Promise.all([deriveRuns(runs), result.batch && !DERIVED.has(result)
    ? Engine.call("digest", { result: { batch: slimBatch(result.batch) } }).then(digest => DERIVED.set(result, { digest })) : null]);
  return result;
}
/** A saved result as the engine reads it for the digest and the comparison (without monthly values). */
const slimResult = res => ({ single: res?.single ? { summary: res.single.summary } : null, batch: res?.batch ? slimBatch(res.batch) : null });
/** What the engine reads of several runs for the digest and the comparison (without bands and monthly values). */
const slimBatch = b => ({ summary: b.summary, stats: { depletionAges: b.stats?.depletionAges || [] }, details: (b.details || []).map(([p, run]) => [p, { summary: run.summary }]) });
/** Yearly values of a run (nominal or in today's purchasing power depending on the toggle); empty until `derive` has them. */
const yearValues = run => DERIVED.get(run)?.[realView ? "real" : "nominal"] || [];
/** Sums per calendar year for the bar charts. */
const yearFlows = run => yearValues(run).map(v => ({ y: v.y, months: v.months, ...v.flows }));
/** Digest of a result or run (key figures and verdict of the engine). */
const digestOf = x => DERIVED.get(x)?.digest;
const rateTxt = r => r == null ? "" : Number.isNaN(r) ? "–" : `${fmtNum(r * 100, 1, 1)} %`;
/** Deductions (canton) of the tax breakdown of a year, summed (column «Abzüge» of the yearly values). */
const basisDeductions = b => b.proposalCanton + (b.extra ?? 0) + b.own + (b.oneOff ?? 0) + b.pillar3a + (b.careCanton ?? 0);
function yearTable(run, refills = []) {
  const cell = (v, bold) => `<td>${Math.abs(v) < 0.5 ? "" : bold ? `<b>${fmtInt(v)}</b>` : fmtInt(v)}</td>`;
  // #143/AK2: taxes rounded to 100 francs (an amount below 50 shows as empty)
  const taxCell = (v, bold) => cell(roundTax(v), bold);
  // #143/AK1: the headers of the tax columns say «estimated»; the tooltip explains the estimate and the rounding (AK6: check
  // lump-sum and property gains tax before deciding)
  const est = tr("yearTable.taxEstimatedTitle"), check = tr("taxes.checkBeforeDecision");
  const taxHeads = () => [[tr("yearTable.taxIncome"), `${tr("yearTable.taxTitle")} ${est}`], [tr("yearTable.taxWealth"), est], [tr("yearTable.taxLumpsum"), `${est} ${check}`],
    [tr("yearTable.taxProperty"), `${est} ${check}`], [tr("yearTable.taxTotal"), est]].map(([head, title]) => `<th class="tx" title="${title}">${head}</th>`).join("");
  const tx = showTaxCols, vals = yearValues(run), bx = tx && vals.some(v => v.basis), lx = tx && vals.some(v => v.residence);
  const px = tx && vals.some(v => v.basis?.propertyTaxValue != null), wx = tx && vals.some(v => v.basis?.wealth);
  const cx = vals.some(v => v.care); // #271: column of the care home costs only with a care home
  const yx = tx && vals.some(v => v.taxYield); // #149/AK6: column of the taxable yield only with a yield
  const sx = vals.some(v => v.shortfall > 0); // #406/AK2: column of the uncovered shortfall only with a shortfall
  const cols = 12 + (sx ? 1 : 0) + (cx ? 1 : 0) + (yx ? 1 : 0) + (tx ? 6 : 0) + (bx ? 2 : 0) + (px ? 1 : 0) + (wx ? 2 : 0) + (lx ? 1 : 0);
  // #231/AK5: deductions from wealth with their origin as tooltip and the taxable wealth
  const wealthHeads = () => [[tr("yearTable.wealthDeductions"), tr("yearTable.wealthDeductionsTitle")], [tr("yearTable.taxableWealth"), tr("yearTable.taxableWealthTitle")]]
    .map(([head, title]) => `<th class="tx" title="${title}">${head}</th>`).join("");
  const wealthCells = w => {
    if (!w) return "<td></td><td></td>";
    const origin = [[w.ongoing, tr("deductions.originExtra")], [w.oneOff, tr("deductions.originOneOff")]]
      .filter(([v]) => Math.abs(v) >= 0.5).map(([v, t]) => `${t}: ${fmtInt(v)}`).join("; ");
    return `<td title="${esc(origin || tr("deductions.originNone"))}" data-wded-origin="${esc(origin)}">${fmtInt(w.ongoing + w.oneOff)}</td><td title="${esc(`${tr("yearTable.wealthBefore")}: ${fmtInt(w.wealth)}`)}" data-taxable-wealth>${fmtInt(w.taxable)}</td>`;
  };
  // #281: taxable income of the tax year (canton) directly before the taxes, 0 without an assessment; the class `txb`
  // marks it as a column of the tax group that is no tax. AK2: if the federal tax differs, the tooltip shows both.
  const taxableHead = () => `<th class="txb" title="${tr("yearTable.taxableIncomeTitle")}">${tr("yearTable.taxableIncome")}</th>`;
  const taxableCell = v => {
    const b = v.basis, fed = b && Math.abs(b.taxableFederal - b.taxableCanton) > 0.5;
    const title = fed ? `${tr("taxes.canton")}: ${fmtInt(b.taxableCanton)}; ${tr("deductions.federal")}: ${fmtInt(b.taxableFederal)}` : "";
    return `<td data-taxable${title ? ` title="${esc(title)}"` : ""}>${fmtInt(v.taxableIncome ?? 0)}</td>`;
  };
  // #131/AK14: tax breakdown: income, deductions (canton) with their origin as tooltip; the taxable income is the column
  // before the taxes (#281)
  const basisHeads = () => [[tr("yearTable.taxBasisIncome"), tr("yearTable.taxBasisIncomeTitle")], [tr("yearTable.taxBasisDeductions"), tr("yearTable.taxBasisDeductionsTitle")]]
    .map(([head, title]) => `<th class="tx" title="${title}">${head}</th>`).join("");
  const basisCells = b => {
    if (!b) return "<td></td><td></td>";
    const fed = Math.abs(b.proposalFederal - b.proposalCanton) > 0.5 || Math.abs(b.taxableFederal - b.taxableCanton) > 0.5;
    // #274/AK7: own value and additional amount of rows taken over from the tax bill name it
    const bill = b.taxBill ? ` (${tr("taxBill.origin", { year: b.taxBill })})` : "";
    const origin = [[b.proposalCanton, tr("deductions.originCanton") + (fed ? ` (${tr("deductions.federal")} ${fmtInt(b.proposalFederal)})` : "")], [b.extra ?? 0, tr("deductions.originExtra") + bill], [b.own, tr("deductions.originOwn") + bill], [b.oneOff ?? 0, tr("deductions.originOneOff")], [b.pillar3a, tr("deductions.originPillar3a")],
      [b.careCanton ?? 0, tr("deductions.originCare") + (fed && Math.abs((b.careFederal ?? 0) - (b.careCanton ?? 0)) > 0.5 ? ` (${tr("deductions.federal")} ${fmtInt(b.careFederal)})` : "")]]
      .filter(([v]) => Math.abs(v) >= 0.5).map(([v, t]) => `${t}: ${fmtInt(v)}`).join("; ");
    return `${cell(b.income)}<td title="${esc(origin || tr("deductions.originNone"))}" data-ded-origin="${esc(origin)}">${fmtInt(basisDeductions(b))}</td>`;
  };
  const refillsOf = y => refills.filter(r => r.month.slice(0, 4) === y);
  const rows = vals.map(v => {
    const y = v.y, part = v.months < 12 ? `<span title="${tr("yearTable.partialYear", { months: v.months })}" style="color:var(--muted)">*</span>` : "";
    const rf = refillsOf(y), open = bucketOpen.has(y);
    const toggle = rf.length ? `<button class="btn ghost small bkbtn" data-action="bk-toggle" data-y="${y}" aria-expanded="${open}" title="${tr("yearTable.bucketTitle", { v: open ? tr("yearTable.bucketHide") : tr("yearTable.bucketShow") })}">${open ? "▾" : "▸"}</button>` : "";
    return `<tr><td>${toggle}${y}${part}</td><td>${v.age.toFixed(1)}</td><td>${fmtInt(Math.max(0, v.liquid))}</td><td>${fmtInt(v.property)}</td><td>${fmtInt(v.pension)}</td><td><b>${fmtInt(Math.max(0, v.total))}</b></td>${sx ? `<td data-shortfall>${v.shortfall > 0 ? fmtInt(v.shortfall) : ""}</td>` : ""}
      ${cell(v.spending, true)}${cx ? `<td data-care>${Math.abs(v.care ?? 0) < 0.5 ? "" : fmtInt(v.care)}</td>` : ""}${cell(v.draw)}${cell(v.receipts, true)}<td>${rateTxt(v.rate)}</td>${cell(v.deviation)}<td>${fmtNum(v.inflation * 100, 1, 1)} %</td>
      ${yx ? `<td data-tax-yield>${Math.abs(v.taxYield ?? 0) < 0.5 ? "" : fmtInt(v.taxYield)}</td>` : ""}${tx ? `${taxableCell(v)}${taxCell(v.taxIncome)}${taxCell(v.taxWealth)}${taxCell(v.taxCapital)}${taxCell(v.taxGain)}${taxCell(v.taxTotal, true)}` : ""}${bx ? basisCells(v.basis) : ""}${px ? `<td data-property-tax-value>${v.basis?.propertyTaxValue != null ? fmtInt(v.basis.propertyTaxValue) : ""}</td>` : ""}${wx ? wealthCells(v.basis?.wealth) : ""}${lx ? `<td class="l" data-residence>${v.residence ? esc(locationText(v.residence)) : ""}</td>` : ""}</tr>`
      + (rf.length && open ? `<tr class="bk"><td colspan="${cols}" class="l">${bucketDerivation(rf)}</td></tr>` : "");
  }).join("");
  const taxHint = tx ? ` ${tr("yearTable.taxHint")}` : "";
  return `<div class="yearbar"><div class="seg"><button class="${tx ? "on" : ""}" data-action="tax-cols" aria-pressed="${tx}" title="${tr("yearTable.taxToggleTitle")}">${tx ? tr("yearTable.hideTaxes") : tr("yearTable.showTaxes")}</button></div>
    <button class="btn small" data-action="year-csv" title="${tr("yearTable.saveCsvTitle")}">${tr("yearTable.saveCsv")}</button></div>
    <div class="tscroll"><table class="tbl num yt"><tr><th>${tr("yearTable.year")}</th><th>${tr("yearTable.age")}</th><th title="${tr("yearTable.liquidTitle")}">${tr("yearTable.liquid")}</th><th title="${tr("yearTable.propertyTitle")}">${tr("yearTable.property")}</th><th title="${tr("yearTable.pensionTitle")}">${tr("yearTable.pension")}</th><th title="${tr("yearTable.totalTitle")}">${tr("yearTable.total")}</th>${sx ? `<th title="${tr("yearTable.shortfallTitle")}">${tr("yearTable.shortfall")}</th>` : ""}
      <th title="${tr("yearTable.spendingTitle")}">${tr("yearTable.spending")}</th>${cx ? `<th title="${tr("yearTable.careTitle")}">${tr("yearTable.care")}</th>` : ""}<th title="${tr("yearTable.withdrawalTitle")}">${tr("yearTable.withdrawal")}</th><th title="${tr("yearTable.incomeTitle")}">${tr("yearTable.income")}</th><th title="${tr("yearTable.rateTitle")}">${tr("yearTable.rate")}</th>
      <th title="${tr("yearTable.deviationTitle")}">${tr("yearTable.deviation")}</th><th title="${tr("yearTable.inflationTitle")}">${tr("yearTable.inflation")}</th>
      ${yx ? `<th class="tx" title="${tr("yearTable.taxYieldTitle")}">${tr("yearTable.taxYield")}</th>` : ""}${tx ? taxableHead() + taxHeads() : ""}${bx ? basisHeads() : ""}${px ? `<th class="tx" title="${tr("yearTable.propertyTaxValueTitle")}">${tr("yearTable.propertyTaxValue")}</th>` : ""}${wx ? wealthHeads() : ""}${lx ? `<th class="tx" title="${tr("yearTable.residenceTitle")}">${tr("yearTable.residence")}</th>` : ""}</tr>${rows}</table></div>
    <p class="hint">${tr("yearTable.wealthHint", { taxHint })}${sx ? ` ${tr("yearTable.shortfallHint")}` : ""}</p><p class="hint taxline">${taxLine(lastRunPlan)} ${helpLink("tax-accuracy", tr("taxes.accuracyLink"))}</p>${refills.length ? `<p class="hint">${tr("yearTable.bucketsHint")}</p>${bucketHint()}` : ""}`;
}
/** #108: The run the yearly values show, set when they are drawn: `{ run, runText, short }` (run description for the
 * header and the file name). */
let yearExport = null;
/** #418: Text of a translation with markup as the table shows it, without its tags: `<br>` becomes a space, the rest is the
 * text content of the DOM (no tag removal with a regular expression, code scanning js/incomplete-multi-character-sanitization). */
function htmlText(html) {
  const t = document.createElement("template");
  t.innerHTML = html;
  t.content.querySelectorAll("br").forEach(br => br.replaceWith(" "));
  return t.content.textContent;
}
/** #108: CSV of the yearly values as the table shows them (same run and view, same rounding), always with the tax
 * columns and without the 3-pot derivation. For Excel in Switzerland: semicolon, decimal point, no thousands separator;
 * the app writes it as UTF-8 with BOM. */
function yearCsv(run, runText) {
  const vals = yearValues(run), has = f => vals.some(f);
  const int = v => String(Math.round(v) || 0), blank = v => Math.abs(v ?? 0) < 0.5 ? "" : int(v), tax = v => blank(roundTax(v));
  const pct = v => v == null ? "" : Number.isNaN(v) ? "–" : (v * 100).toFixed(1);
  const field = s => /[;"\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  const h = k => htmlText(tr(`yearTable.${k}`)); // headers without line breaks
  const cols = [[h("year"), v => v.y], [tr("csv.partialYear"), v => v.months < 12 ? v.months : ""], [h("age"), v => v.age.toFixed(1)],
    [h("liquid"), v => int(Math.max(0, v.liquid))], [h("property"), v => int(v.property)], [h("pension"), v => int(v.pension)], [h("total"), v => int(Math.max(0, v.total))],
    [h("shortfall"), v => int(v.shortfall ?? 0)], // #406/AK2
    [h("spending"), v => blank(v.spending)], ...has(v => v.care) ? [[h("care"), v => blank(v.care)]] : [],
    [h("withdrawal"), v => blank(v.draw)], [h("income"), v => blank(v.receipts)], [`${h("rate")} (%)`, v => pct(v.rate)],
    [h("deviation"), v => blank(v.deviation)], [`${h("inflation")} (%)`, v => pct(v.inflation)],
    ...has(v => v.taxYield) ? [[h("taxYield"), v => blank(v.taxYield)]] : [],
    [h("taxableIncome"), v => int(v.taxableIncome ?? 0)], [h("taxIncome"), v => tax(v.taxIncome)], [h("taxWealth"), v => tax(v.taxWealth)],
    [h("taxLumpsum"), v => tax(v.taxCapital)], [h("taxProperty"), v => tax(v.taxGain)], [h("taxTotal"), v => tax(v.taxTotal)],
    ...has(v => v.basis) ? [[h("taxBasisIncome"), v => v.basis ? blank(v.basis.income) : ""], [h("taxBasisDeductions"), v => v.basis ? int(basisDeductions(v.basis)) : ""]] : [],
    ...has(v => v.basis?.propertyTaxValue != null) ? [[h("propertyTaxValue"), v => v.basis?.propertyTaxValue != null ? int(v.basis.propertyTaxValue) : ""]] : [],
    ...has(v => v.basis?.wealth) ? [[h("wealthDeductions"), v => v.basis?.wealth ? int(v.basis.wealth.ongoing + v.basis.wealth.oneOff) : ""], [h("taxableWealth"), v => v.basis?.wealth ? int(v.basis.wealth.taxable) : ""]] : [],
    ...has(v => v.residence) ? [[h("residence"), v => v.residence ? locationText(v.residence) : ""]] : []];
  const plan = lastRunPlan || state;
  const head = [[tr("csv.plan"), plan.project.name || tr("file.defaultName")], [tr("csv.run"), runText], [tr("csv.view"), realNote()], [tr("csv.currency"), plan.project.currency]]
    .map(([k, v]) => field(`# ${k}: ${v}`));
  const lines = [...head, cols.map(([c]) => field(c)).join(";"), ...vals.map(v => cols.map(([, f]) => field(String(f(v)))).join(";"))];
  return lines.join("\r\n") + "\r\n";
}
/** #108: Saves the yearly values shown as a CSV file (dialog of the system; in the browser as a download). Cancelling
 * saves nothing and shows nothing; a write error shows its reason. */
async function saveYearCsv() {
  if (!yearExport) return;
  const { run, runText, short } = yearExport, plan = lastRunPlan || state;
  const name = `${plan.project.name || tr("file.defaultName")} – ${tr("results.yearValues")} ${short}`.replace(/[\\/:*?"<>|]/g, "-");
  const text = yearCsv(run, runText);
  if (!Engine.inApp) {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob(["\uFEFF" + text], { type: "text/csv;charset=utf-8" }));
    a.download = `${name}.csv`; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
    return;
  }
  try {
    const p = await Engine.call("save_csv", { name, text });
    if (p) toast(tr("file.saved", { p: baseName(p) }));
  } catch (e) { toast(errText(e)); }
}
function singleKpis(s) {
  const dep = s.depleted ? ym2i(s.depleted) : null;
  return `<div class="rkpis">
    ${kpi(tr("kpi.wealthAtRetire"), s.totalAtRetirement != null ? fmtMio(s.totalAtRetirement) : "–", ymShow(i2ym(refMonth(state.pension.pk.at))))}
    ${kpi(shortfallLabel(tr("kpi.wealthAtEnd"), realView ? s.endTotalReal : s.endTotal), fmtMio(Math.abs(realView ? s.endTotalReal : s.endTotal)), `${tr("single.ageAt", { ageStr: ageStr(endM()) })} ${realView ? tr("single.todayPower") : tr("results.nominalLower")}`, s.endTotal > 0 ? "good" : "bad")}
    ${kpi(tr("kpi.moneyLasts"), dep !== null ? tr("kpi.age") + ageStr(dep) : tr("kpi.endOk"), dep !== null ? ymShow(s.depleted) : tr("kpi.wholePeriod"), dep !== null ? "bad" : "good")}
    ${kpi(tr("single.pkPension"), fmtMoney(s.pensionFundMonthly), tr("single.pkSub", { lumpsumNet: fmtMio(s.lumpsumNet) }))}
    ${kpi(tr("single.taxesTotal"), fmtMio(s.taxesTotal), tr("single.taxesSub"))}</div>`;
}

/** Charts of a single run (single run or percentile run). */
function runChartsHtml(res, p) {
  const recs = res.records, hasProp = recs.some(r => r.propertyValue > 0), hasPk = recs.some(r => r.pensionFund > 0 || r.pillar3a > 0);
  return card(tr("runCharts.wealth"), realNote(), chartBox(`${p}-wealth`, 300, true) + WEALTH_LEGEND)
    + card(tr("runCharts.liquidByAsset"), realNote(), `<div class="seg" style="margin-bottom:8px"><button class="${compPercent ? "" : "on"}" data-action="comp" data-v="0">${tr("runCharts.amounts")}</button><button class="${compPercent ? "on" : ""}" data-action="comp" data-v="1">${tr("runCharts.shares")}</button></div>`
      + chartBox(`${p}-comp`, 300, true) + legend([["--c1", tr("wealth.stocks")], ["--c2", tr("wealth.bonds")], ["--c3", tr("wealth.cash")]]))
    + card(tr("runCharts.flows"), realNote(), chartBox(`${p}-flows`, 300, true)
      + legend([["--c2", tr("runCharts.earned")], ["--c1", tr("single.pkPension")], ["--c4", tr("common.ahv")], ["--c3", tr("runCharts.living")], ["--warn", tr("runCharts.housing")],
        ...(recs.some(r => r.care) ? [["--accent", tr("runCharts.care")]] : []), ["--err", tr("runCharts.taxesEstimated")]])
      + `<p class="hint">${tr("runCharts.flowsHint")}</p>`)
    + card(tr("runCharts.withdrawal"), tr("runCharts.withdrawalSub"), chartBox(`${p}-draw`, 260, true)
      + `<p class="hint">${tr("runCharts.withdrawalHint")}</p>`)
    + (hasProp ? card(tr("section.realestate"), realNote(), chartBox(`${p}-prop`, 260, true) + legend([["--c2", tr("runCharts.marketValue")], ["--err", tr("runCharts.mortgage")], ["--c1", tr("runCharts.equity")]])) : "")
    + (hasPk ? card(tr("section.pension"), realNote(), chartBox(`${p}-pk`, 240, true) + legend([["--c3", tr("runCharts.pk")], ["--c2", tr("section.pillar3a")]])) : "")
    + card(tr("runCharts.returns"), `${mktPct ? tr("runCharts.change") : tr("runCharts.index")}, ${realNote()}`,
      mktSwitch()
      + chartBox(`${p}-mkt`, 240, true)
      + legend([["--c1", tr("wealth.stocks")], ["--c2", tr("wealth.bonds")], ["--muted", tr("runCharts.inflationIndex")]])
      + `<p class="hint">${mktPct ? tr("runCharts.changeHint") : tr("runCharts.indexHint")}${tr("runCharts.tooltipHint")}</p>`);
}
function drawRunCharts(res, p) {
  const recs = res.records, x = recs.map(r => ym2i(r.month));
  const tipHead = i => `${tr("runTip.head", { ymShow: ymShow(recs[i].month), ageStr: ageStr(x[i]) })}<br>`;
  const marks = res.events.filter(e => ["retirement", "ahvStart", "sale", "emergencySale", "purchase", "depleted", "liquidNegative"].includes(e.kind)).map(e => ({ x: ym2i(e.month), label: `${atAge(e.month)}: ${msgText(e)}`, color: e.kind === "depleted" || e.kind === "emergencySale" || e.kind === "liquidNegative" ? "--err" : "--muted" }));
  const w = k => recs.map(r => rv(r, k(r)));
  Charts.time($(`#${p}-wealth`), $(`#${p}-wealth-tip`), { x, xFmt: xLabel, view: resultView(), onZoom: zoomAbs, yFmt: fmtMio, marks,
    stack: [{ color: "--c3", values: w(r => Math.max(0, r.pensionFund + r.pillar3a)) }, { color: "--c2", values: w(r => Math.max(0, r.propertyEquity)) }, { color: "--c1", values: w(r => Math.max(0, r.liquid)) }],
    tip: i => tipHead(i) + `${tr("runTip.total", { money: fmtMoney(Math.max(0, rv(recs[i], recs[i].total))) })}${shortfallTip(rv(recs[i], recs[i].liquid))}<br><span style="color:var(--c1)">■</span> ${tr("runTip.liquid", { money: fmtMoney(Math.max(0, rv(recs[i], recs[i].liquid))) })}<br><span style="color:var(--c2)">■</span> ${tr("runTip.property", { money: fmtMoney(rv(recs[i], recs[i].propertyEquity)) })}<br><span style="color:var(--c3)">■</span> ${tr("runTip.pension", { money: fmtMoney(rv(recs[i], recs[i].pensionFund + recs[i].pillar3a)) })}` });
  Charts.time($(`#${p}-comp`), $(`#${p}-comp-tip`), { x, xFmt: xLabel, view: resultView(), onZoom: zoomAbs, yFmt: fmtMio, percent: compPercent,
    stack: [{ color: "--c3", values: w(r => r.cash) }, { color: "--c2", values: w(r => r.bonds) }, { color: "--c1", values: w(r => r.stocks) }],
    tip: i => { const r = recs[i], t = Math.max(1, r.cash + r.bonds + r.stocks), q = v => compPercent ? `${(Math.max(0, v) / t * 100).toFixed(1)} %` : fmtMoney(rv(r, v));
      return tipHead(i) + `<span style="color:var(--c1)">■</span> ${tr("runTip.stocks", { stocks: q(r.stocks) })}<br><span style="color:var(--c2)">■</span> ${tr("runTip.bonds", { bonds: q(r.bonds) })}<br><span style="color:var(--c3)">■</span> ${tr("runTip.cash", { cash: q(r.cash) })}`; } });
  // Bar charts: only the years that touch the zoom range
  const view = resultView(), allYears = yearFlows(res);
  const ys = view ? allYears.filter(a => +a.y * 12 + 11 >= view[0] && +a.y * 12 <= view[1]) : allYears;
  Charts.bars($(`#${p}-flows`), $(`#${p}-flows-tip`), { cats: ys.map(a => a.y), onSelect: (a, b) => setCustomZoom(+ys[a].y * 12 - startM(), +ys[b].y * 12 + 11 - startM()), yFmt: fmtMio,
    series: [{ group: "in", color: "--c2", values: ys.map(a => a.earned) }, { group: "in", color: "--c1", values: ys.map(a => a.pk) }, { group: "in", color: "--c4", values: ys.map(a => a.ahv) },
      { group: "out", color: "--c3", values: ys.map(a => a.living) }, { group: "out", color: "--warn", values: ys.map(a => a.housing) },
      ...(ys.some(a => a.care) ? [{ group: "out", color: "--accent", values: ys.map(a => a.care ?? 0) }] : []), { group: "out", color: "--c4", values: ys.map(a => a.p3a) }, { group: "out", color: "--err", values: ys.map(a => a.taxes) }],
    tip: i => { const a = ys[i]; return `${tr("runTip.flows", { y: a.y, months: a.months, money: fmtMoney(a.income), earned: fmtMoney(a.earned), pk: fmtMoney(a.pk), ahv: fmtMoney(a.ahv), money2: fmtMoney(a.spending), living: fmtMoney(a.living), housing: fmtMoney(a.housing) })}<br>${a.p3a ? `${tr("runTip.pillar3a", { p3a: fmtMoney(a.p3a) })}<br>` : ""}${a.care ? `${tr("runTip.care", { care: fmtMoney(a.care) })}<br>` : ""}${tr("runTip.taxes", { taxes: `${fmtTax(a.taxes)} ${cur()}` })}`; } });
  const rate = ys.map(a => a.rate);
  Charts.bars($(`#${p}-draw`), $(`#${p}-draw-tip`), { cats: ys.map(a => a.y), onSelect: (a, b) => setCustomZoom(+ys[a].y * 12 - startM(), +ys[b].y * 12 + 11 - startM()), yFmt: v => `${(v * 100).toFixed(1)} %`,
    series: [{ color: "--accent", values: rate }],
    tip: i => tr("runTip.withdrawal", { v: ys[i].y, money: fmtMoney(Math.max(0, ys[i].draw)), money2: fmtMoney(ys[i].liquidStart), pctTxt: pctTxt(rate[i]) }) });
  Charts.time($(`#${p}-prop`), $(`#${p}-prop-tip`), { x, xFmt: xLabel, view: resultView(), onZoom: zoomAbs, yFmt: fmtMio, marks,
    lines: [{ color: "--c2", values: w(r => r.propertyValue) }, { color: "--err", values: w(r => r.mortgage) }, { color: "--c1", values: w(r => r.propertyEquity), dash: "5 3" }],
    tip: i => tipHead(i) + tr("runTip.property2", { money: fmtMoney(rv(recs[i], recs[i].propertyValue)), money2: fmtMoney(rv(recs[i], recs[i].mortgage)), money3: fmtMoney(rv(recs[i], recs[i].propertyEquity)) }) });
  const idx = (k, i) => 100 * recs[i][k] / (realView ? recs[i].priceIndex : 1);
  const last12 = (k, i) => { const a = i >= 12 ? recs[i - 12][k] / (realView ? recs[i - 12].priceIndex : 1) : 1, b = recs[i][k] / (realView ? recs[i].priceIndex : 1); return b / a - 1; };
  const infl12 = i => i >= 12 ? recs[i].priceIndex / recs[i - 12].priceIndex - 1 : NaN;
  const pct12 = (k, i) => i >= 12 ? 100 * last12(k, i) : NaN;
  const priceIdx = i => 100 * recs[i].priceIndex;
  const inflTxt = i => Number.isFinite(infl12(i)) ? pctTxt(infl12(i)) : "–";
  const stockTxt = (k, i) => i >= 12 ? pctTxt(last12(k, i)) : "–";
  const all = recs.map((_, i) => i);
  Charts.time($(`#${p}-mkt`), $(`#${p}-mkt-tip`), { x, xFmt: xLabel, view: resultView(), onZoom: zoomAbs, marks, log: mktLog && !mktPct,
    // #114: Reference line at start = 100 or at 0 % change
    ref: mktPct ? 0 : 100,
    yFmt: mktPct ? v => `${fmtNum(v, 1)} %` : v => fmtNum(v, 0),
    lines: mktPct
      ? [{ color: "--c1", values: all.map(i => pct12("stockIndex", i)) }, { color: "--c2", values: all.map(i => pct12("bondIndex", i)) }, { color: "--muted", dash: "5 3", width: 1.5, values: all.map(i => 100 * infl12(i)) }]
      : [{ color: "--c1", values: all.map(i => idx("stockIndex", i)) }, { color: "--c2", values: all.map(i => idx("bondIndex", i)) }, { color: "--muted", dash: "5 3", width: 1.5, values: all.map(priceIdx) }],
    tip: i => tipHead(i) + (mktPct ? "" : `<span style="color:var(--c1)">■</span> ${tr("runTip.stocksIdx", { idx: idx("stockIndex", i).toFixed(1), stockTxt: stockTxt("stockIndex", i) })}<br><span style="color:var(--c2)">■</span> ${tr("runTip.bondsIdx", { idx: idx("bondIndex", i).toFixed(1), stockTxt: stockTxt("bondIndex", i) })}<br><span style="color:var(--muted)">■</span> ${tr("runTip.priceIdx", { i: priceIdx(i).toFixed(1), i2: inflTxt(i) })}`)
      + (mktPct ? `<span style="color:var(--c1)">■</span> ${tr("runTip.stocksChange", { stockTxt: stockTxt("stockIndex", i) })}<br><span style="color:var(--c2)">■</span> ${tr("runTip.bondsChange", { stockTxt: stockTxt("bondIndex", i) })}<br><span style="color:var(--muted)">■</span> ${tr("runTip.inflation", { i: inflTxt(i) })}` : "") });
  Charts.time($(`#${p}-pk`), $(`#${p}-pk-tip`), { x, xFmt: xLabel, view: resultView(), onZoom: zoomAbs, yFmt: fmtMio,
    lines: [{ color: "--c3", values: w(r => r.pensionFund) }, { color: "--c2", values: w(r => r.pillar3a) }],
    tip: i => tipHead(i) + tr("runTip.pension2", { money: fmtMoney(rv(recs[i], recs[i].pensionFund)), money2: fmtMoney(rv(recs[i], recs[i].pillar3a)) }) });
}

// ---------- Monte Carlo and multiple runs ----------
function histQuantile(h, q) {
  if (!h) return NaN;
  const total = h.counts.reduce((a, b) => a + b, 0); let acc = 0;
  for (let i = 0; i < h.counts.length; i++) { acc += h.counts[i]; if (acc >= q * total) return (h.edges[i] + h.edges[i + 1]) / 2; }
  return h.edges[h.edges.length - 1];
}
// #121: Axis of the chart «Wahrscheinlichkeit, dass das Geld reicht»: default 80–100 %, switchable to 0–100 %;
// the choice applies in the single result and in the comparison until it is changed.
const SURV_LO = 80;
let survFull = false;
const survRange = () => [survFull ? 0 : SURV_LO, 100];
const survSwitch = () => `<div class="seg" style="margin-bottom:8px"><button class="${survFull ? "" : "on"}" data-action="surv-scale" data-v="80">80–100 %</button><button class="${survFull ? "on" : ""}" data-action="surv-scale" data-v="0">0–100 %</button></div>`;
const survClipNote = min => !survFull && min < SURV_LO
  ? `<p class="hint survclip">${tr("batch.survClip", { survLo: SURV_LO, toLocaleString: fmtNum(min, 1) })}</p>` : "";
/** #122: Switches of the chart «Aktien, Obligationen und Inflation», the same in the single result and in the comparison. */
const mktSwitch = () => `<div class="seg" style="margin-bottom:8px"><button class="${mktPct ? "" : "on"}" data-action="mkt" data-v="idx">${tr("batch.index")}</button><button class="${mktPct ? "on" : ""}" data-action="mkt" data-v="pct">${tr("batch.change")}</button></div>`
  + (mktPct ? "" : ` <div class="seg" style="margin-bottom:8px"><button class="${mktLog ? "" : "on"}" data-action="mkt-log" data-v="0">${tr("batch.linear")}</button><button class="${mktLog ? "on" : ""}" data-action="mkt-log" data-v="1">${tr("batch.log")}</button></div>`);
function batchChartsHtml(b) {
  const st = b.stats;
  return card(tr("batch.band"), tr("batch.overRuns", { realNote: realNote() }), chartBox("mc-fan", 300, true)
      + FAN_LEGEND)
    + card(tr("batch.survival"), tr("batch.survivalSub"), survSwitch() + chartBox("mc-surv", 260, true) + survClipNote(Math.min(...st.survival) * 100))
    + card(tr("batch.endDist"), realNote(), chartBox("mc-end", 260) + legend([["--text", tr("batch.endDistSub"), null, "dashed"]]))
    + (st.atRetirement ? card(tr("batch.retireDist"), tr("results.nominalLower"), chartBox("mc-ret", 240)) : "")
    + (st.depletionAges.length ? card(tr("batch.depletionAge"), tr("batch.depletionSub"), chartBox("mc-dep", 220)) : "");
}
function drawBatchCharts(b) {
  const bands = realView && b.bands.real ? b.bands.real : b.bands, x = bands.months.map(ym2i), st = b.stats;
  Charts.time($("#mc-fan"), $("#mc-fan-tip"), { x, xFmt: xLabel, view: resultView(), onZoom: zoomAbs, yFmt: fmtMio,
    bands: [{ lo: bands.p5, hi: bands.p95, color: "--c1", opacity: 0.18 }, { lo: bands.p25, hi: bands.p75, color: "--c1", opacity: 0.35 }],
    lines: [{ color: "--c1", values: bands.p50 }, { color: "--warn", dash: "5 3", width: 1.5, values: bands.p99 }, { color: "--warn", dash: "5 3", width: 1.5, values: bands.p1 }, { color: "--err", width: 1.5, values: bands.min }],
    tip: i => { const bt = shortfallFmt(fmtMoney, "shortfall.tip"); return `${tr("batch.bandTip", { ymShow: ymShow(bands.months[i]), ageStr: ageStr(x[i]), money: bt(bands.p99[i]), money2: bt(bands.p95[i]), money3: bt(bands.p75[i]), money4: bt(bands.p50[i]), money5: bt(bands.p25[i]), money6: bt(bands.p5[i]), money7: bt(bands.p1[i]) })}<br><span style="color:var(--err)">${tr("batch.worstTip", { money: bt(bands.min[i]) })}</span>`; } });
  const surv = st.survival.map(v => v * 100);
  Charts.time($("#mc-surv"), $("#mc-surv-tip"), { x, xFmt: xLabel, view: resultView(), onZoom: zoomAbs, yFmt: v => `${v} %`, range: survRange(),
    lines: [{ color: "--ok", values: surv }],
    tip: i => tr("batch.survivalTip", { ymShow: ymShow(bands.months[i]), ageStr: ageStr(x[i]), v: fmtNum(surv[i], 1) }) });
  const h = realView ? st.endTotalReal : st.endTotal;
  const marks = [[0.01, "1."], [0.05, "5."], [0.5, tr("fan.median")], [0.95, "95."], [0.99, "99."]].map(([q, l]) => ({ value: histQuantile(h, q), label: l }));
  Charts.histogram($("#mc-end"), $("#mc-end-tip"), h, { xFmt: fmtMio, tipFmt: shortfallFmt(fmtMio, "shortfall.tip"), marks }); // #408/AK4
  Charts.histogram($("#mc-ret"), $("#mc-ret-tip"), st.atRetirement, { xFmt: fmtMio, color: "--c2", marks: [{ value: histQuantile(st.atRetirement, 0.5), label: tr("fan.median") }] });
  const runs = b.summary.runs;
  Charts.bars($("#mc-dep"), $("#mc-dep-tip"), { cats: st.depletionAges.map(([a]) => String(a)), yFmt: v => fmtInt(v),
    series: [{ color: "--err", values: st.depletionAges.map(([, n]) => n) }],
    tip: i => tr("batch.depletionTip", { v: st.depletionAges[i][0], int: fmtInt(st.depletionAges[i][1]), pctTxt: pctTxt(st.depletionAges[i][1] / runs) }) });
}
