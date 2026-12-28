// VivaPlan user interface: saved results and their comparison (#318; order of loading in index.html).
"use strict";

// ---------- Saved simulations ----------
/** #201: saved optimization shown in the results view ({ meta, plan, opt }), otherwise null. */
let savedView = null, parkedState = null, savedOpt = null;
/** #120: Maximum number of results in the comparison; each has its own color (--r1 … --r10 in index.html). */
const CMP_MAX = 10;
const runsSel = new Set(), RUN_COLORS = Array.from({ length: CMP_MAX }, (_, i) => `--r${i + 1}`);
const runDate = iso => fmtDateTime(new Date(iso), "short", "short");
const stratName = id => id === "three_buckets_guardrails" ? tr("opt.bucketsGuardrails") : STRATS.find(x => x[0] === id)?.[1] || id;
const sourceName = id => SOURCES.find(x => x[0] === id)?.[1] || id;
/** Name of a new result: plan · source (for scenarios «Szenarien») · strategy · date, time. */
const runTitle = (base, m, iso) => [base, m.kind === "optimization" ? optKindName(m) : m.kind === "scenarios" ? tr("scen.title") : SOURCE_SHORT[m.source] || sourceName(m.source), stratTitle(m), runDate(iso)].join(" · ");
/** While viewing a saved simulation its plan applies; the editor state is set aside meanwhile. */
function unpark() { if (parkedState) { state = parkedState; parkedState = null; } savedView = null; }
/** Value of a time series of the plan as text: constant → value, otherwise «zeitabhängig». */
const serTxt = (v, f) => v && typeof v === "object" ? (v.mode === "const" ? f(v.value) : isCurve(v) ? tr("params.curve", { input: stateName(v.input) }) : tr("runs.timeDependent")) : v == null ? "–" : f(v);
/** Parameters of the withdrawal strategy of a plan as pairs [label, value] (labels and units as in the editor). */
function stratParams(plan) {
  const w = plan.withdrawal || {}, ws = plan.wealth || {}, pc = v => `${fmtPct(v)} %`, yrs = v => `${v} ${tr("unit.yearsShort")}`;
  const share = (label = tr("sweep.stockShare")) => [label, serTxt(ws.stockShare, pc)];
  // #477: 0 is «0 %», a missing value is «none» (the same for every strategy)
  const limit = v => v == null ? tr("results.none") : pc(v);
  const g = w.guardrails || {};
  const guard = () => [[tr("guardrails.startRate"), pc(g.initialRate)], [tr("stratParams.upper"), pc(g.upper)], [tr("stratParams.lower"), pc(g.lower)], [tr("guardrails.adjust"), pc(g.adjust)], ...limits()];
  const limits = () => [[tr("limits.lower"), limit(w.floor)], [tr("limits.upper"), limit(w.ceiling)]];
  switch (w.strategy) {
    case "three_buckets": { const b = w.buckets || {};
      return [[tr("withdrawal.bucket1"), yrs(b.cashYears)], [tr("withdrawal.bucket2"), yrs(b.bondYears)], [tr("withdrawal.sellRule"), pc(b.refillThreshold ?? 0)], ...(ws.stockShare != null ? [share(tr("stratParams.stockShareRest"))] : []),
        ...(bucketsGuardrails(w) ? guard() : [])]; }
    case "guardrails": return [...guard(), share()];
    case "fixed_rate": return [[tr("withdrawal.rate"), pc((w.fixedRate || {}).rate)], ...limits(), share()];
    case "vpw": { const v = w.vpw || {}; return [[tr("withdrawal.untilAge"), `${v.horizonAge} ${tr("unit.yearsShort")}`], [tr("withdrawal.realReturn"), pc(v.realReturn)], ...limits(), share()]; }
    case "endowment": { const e = w.endowment || {}; return [[tr("withdrawal.targetRate"), pc(e.rate)], [tr("withdrawal.weight"), pc(e.smoothing)], ...limits(), share()]; }
    // #467: the own rule uses the limits and, as every strategy but «Standard», the fixed cash reserve
    // (`FIXED_RESERVE_MONTHS`), not the reserve of the plan.
    case "custom": return [...limits(), share(), [tr("withdrawal.reserve"), tr("params.monthsFixed", { x: FIXED_RESERVE_MONTHS })]];
    default: return [share(), [tr("withdrawal.reserve"), serTxt(ws.reserveMonths, v => tr("params.months", { x: v }))]];
  }
}
/** Name of the time series used (without folder and extension); `null` if the return source has no time series. */
function seriesLabel() {
  const r = state.returns;
  if (r.source === "fixed" || r.source === "parametric" || !seriesRef()) return null;
  return (seriesInfo && !seriesInfo.error && (msgText(seriesInfo.title) || seriesInfo.name)) || (r.series ? seriesShort(r.series) : null);
}
/** #483/AK3: Name of the time series as message of the engine, so that the list shows it in the current language;
 *  `null` as with `seriesLabel()`. */
function seriesTitle() {
  const r = state.returns;
  if (r.source === "fixed" || r.source === "parametric" || !seriesRef()) return null;
  return (seriesInfo && !seriesInfo.error && seriesInfo.title) || null;
}
/** #483/AK3: Name of the time series of a saved result in the current language; older entries without the message
 *  keep the text of the language at the time of the computation. */
const seriesText = m => (m.seriesTitle && msgText(m.seriesTitle)) || m.seriesName;
/** Display of the column «Zeitreihe» (header data without a value: «–»). */
const seriesCell = m => m.seriesName === undefined ? "–" : seriesText(m) ? esc(seriesText(m))
  : m.source === "fixed" ? `<span class="muted">${tr("runs.fixedReturns")}</span>` : m.source === "parametric" ? `<span class="muted">${tr("runs.parametric")}</span>` : "–";
/** Share of runs with an emergency sale from which the warning icon appears (configurable later, #25). */
const EMERGENCY_WARN_SHARE = 0.05;
/** Warning icon (house with warning sign) for the unplanned sale of a property; `tip` is the tooltip. */
const houseWarn = tip => `<span class="hwarn" role="img" aria-label="${esc(tip)}" title="${esc(tip)}">🏠⚠️</span>`;
/** Icon in the list of results: single run with emergency sale, Monte Carlo from the threshold; old entries without a value: none. */
function emergencyMark(m) {
  if (m.kind === "single") return m.emergencySaleRuns > 0 ? ` ${houseWarn(tr("runs.emergencyOne"))}` : "";
  if (m.kind !== "batch" || !(m.runs > 0) || !(m.emergencySaleRuns > 0)) return "";
  const share = m.emergencySaleRuns / m.runs;
  return share >= EMERGENCY_WARN_SHARE ? ` ${houseWarn(tr("runs.emergencyShare", { share: pctTxt(share), emergencySaleRuns: fmtInt(m.emergencySaleRuns), runs: fmtInt(m.runs) }))}` : "";
}
/** Strategy name with the parameters of the result as tooltip (also reachable by keyboard). */
const stratCell = (m, cls = "") => {
  const many = cmpStrats(m), name = many ? tr("runs.strategiesN", { n: many.length }) : stratName(m.strategy);
  const tip = many ? many.map(stratName).join("\n") : m.params ? m.params.map(([k, v]) => `${k}: ${v}`).join("\n") : tr("runs.paramsNA");
  return `<td class="ptip${cls}" tabindex="0" data-tip="${esc(tip)}" aria-label="${esc(name + ": " + tip.replace(/\n/g, ", "))}">${esc(name)}</td>`;
};
/** #487/AK5: Strategies of a saved strategy comparison (best first); null for other entries and for entries saved before. */
const cmpStrats = m => m.kind === "optimization" && m.compare && m.strategies?.length > 1 ? m.strategies : null;
/** Strategy in the proposed name of an entry: «3 Strategien» for a strategy comparison (#487/AK5), else the short name. */
const stratTitle = m => cmpStrats(m) ? tr("runs.strategiesN", { n: m.strategies.length }) : STRAT_SHORT[m.strategy] || stratName(m.strategy);
function runMeta(r) {
  const base = { source: state.returns.source, strategy: stratKey(state.withdrawal), seriesName: seriesLabel(), seriesTitle: seriesTitle(), params: stratParams(state) };
  if (r.single) return { ...base, kind: "single", runs: 1, endTotal: r.single.summary.endTotal, depleted: r.single.summary.depleted || null, emergencySaleRuns: r.single.summary.emergencySales > 0 ? 1 : 0 };
  if (r.batch) {
    const s = r.batch.summary, pc = q => s.percentiles.find(x => x.percent === q)?.endTotal;
    return { ...base, kind: "batch", runs: s.runs, successRate: s.successRate, emergencySaleRuns: s.emergencySaleRuns, end50: pc(50), end5: pc(5), end1: pc(1), end0: pc(0), end95: pc(95), earliest: s.earliestDepletion ? s.earliestDepletion[0] : null };
  }
  return { ...base, kind: "scenarios", runs: r.scenarios.results.length };
}
/** #201: «Optimierung» or «Strategievergleich» (comparison without search, #197). */
const optKindName = m => m.compare ? tr("savedOpt.compare") : tr("savedOpt.optimization");
const runKind = m => m.kind === "optimization" ? [optKindName(m), m.goal === "keepProperty" ? tr("savedOpt.goalKeep") : tr("savedOpt.goalConsumption"), tr("savedOpt.paths", { paths: fmtInt(m.runs) })].join(" · ")
  : m.kind === "single" ? tr("results.single") : m.kind === "scenarios" ? tr("runs.scenariosN", { runs: m.runs }) : tr("runs.runsSource", { runs: fmtInt(m.runs), source: sourceName(m.source) });
async function rememberRun(r) {
  if (r.error || (!r.single && !r.batch && !r.scenarios)) return;
  try {
    const plan = withAffordability(lastRunPlan && lastRun === r ? lastRunPlan : state), m = runMeta(r);
    const base = (currentPath && baseName(currentPath).replace(/\.[rv]plan$/, "")) || plan.project.name || tr("refs.plan");
    const now = new Date().toISOString();
    const meta = { id: Date.now().toString(36) + Math.random().toString(36).slice(2, 8), created: now, name: runTitle(base, m, now), note: "", ...m };
    await Runs.add(meta, { plan, result: r });
    Engine.web?.files.checkRuns(); // #500/AK7
    // #125: the result just shown gets its name into the header
    if (lastRun === r && !savedView) { lastRunName = meta.name; if (resultHead) setResultsTitle(); }
    document.documentElement.dataset.saved = (+document.documentElement.dataset.saved || 0) + 1;
  } catch (e) {
    // #147: report visibly (e.g. browser storage full); the user interface stays usable, the result stays displayed
    toast(tr("runs.notListed") + errText(e));
    noteError(tr("runs.notSaved") + errText(e));
    Engine.web?.files.failed("runs");
  }
}
let runsIds = [];
/** #201: ids of the saved optimizations in the list; they can be marked for deleting but are not compared. */
const runsOpt = new Set();
/** Marked simulations (without optimizations): only they are compared. */
const cmpMarked = () => [...runsSel].filter(id => !runsOpt.has(id));
/** #473: visible reason (not only a tooltip) why «Vergleichen» stays inactive although results are marked. */
function cmpWhy(k, c) {
  if (c > CMP_MAX || k < 1) return "";
  const why = k > c ? tr("runs.compareNoOpt", { n: k - c }) : c === 1 ? tr("runs.compareMin") : "";
  return why ? `<span class="cmpwhy hint" role="status">${why}</span>` : "";
}
function runsBar() {
  const k = runsSel.size, n = runsIds.length, c = cmpMarked().length, canCompare = c >= 2 && c <= CMP_MAX;
  $("#resultsTabs").innerHTML = `<button class="btn small" data-action="runs-compare" ${canCompare ? "" : "disabled"} title="${tr("runs.compareTitle", { cmpMax: CMP_MAX })}">${tr("runs.compare", { k: c })}</button>${c > CMP_MAX ? `<span class="cmpmax hint" role="status">${tr("runs.compareMax", { cmpMax: CMP_MAX })}</span>` : ""}${cmpWhy(k, c)}
    <button class="btn small" data-action="runs-delete" ${k < 1 ? "disabled" : ""}>${tr("runs.deleteMarked", { k })}</button>
    <button class="btn small" data-action="runs-delete-all" ${n < 1 ? "disabled" : ""}>${tr("runs.deleteAll")}</button>`;
  const all = document.querySelector('input[data-action="runs-all"]');
  if (all) { all.checked = n > 0 && k === n; all.indeterminate = k > 0 && k < n; }
}
async function openRuns() {
  showResults(true); lastRun = null; savedView = null; compareOpen = false;
  plainTitle(tr("runs.title"));
  let list = [];
  try { list = await Runs.list(); } catch (e) { noteError(errText(e)); }
  for (const id of [...runsSel]) if (!list.some(m => m.id === id)) runsSel.delete(id);
  runsIds = list.map(m => m.id);
  runsOpt.clear(); list.forEach(m => { if (m.kind === "optimization") runsOpt.add(m.id); });
  $("#resultsInfo").textContent = `${list.length} ${list.length === 1 ? tr("runs.entry") : tr("runs.entries")} ${tr("runs.localOnly")}`;
  runsBar();
  const cell = m => m.kind === "optimization" ? optCell(m) : (m.kind === "batch" ? `<span title="${tr("runs.medianTitle", { end50: shortfallFmt(fmtMio)(m.end50) })}">${runShareTxt(m.successRate)} · 5 %: ${shortfallCell(m.end5, fmtMio)}</span>` : m.kind === "single" ? (m.endTotal < 0 ? tr("runs.endShortfall", { endTotal: fmtMio(-m.endTotal) }) : tr("runs.endWealth", { endTotal: fmtMio(m.endTotal) })) : "–") + emergencyMark(m);
  $("#resultsBody").innerHTML = list.length ? `<div class="card"><table class="tbl" id="runsTbl">
    <tr><th><input type="checkbox" data-action="runs-all" title="${tr("runs.markAllTitle")}"></th><th>${tr("runs.name")}</th><th>${tr("runs.note")}</th><th>${tr("runs.date")}</th><th>${tr("runs.series")}</th><th>${tr("runs.strategy")}</th><th>${tr("runs.result")}</th><th></th></tr>
    ${list.map(m => `<tr><td><input type="checkbox" data-action="run-sel" data-id="${m.id}" ${runsSel.has(m.id) ? "checked" : ""} title="${m.kind === "optimization" ? tr("savedOpt.markTitle") : tr("runs.markTitle", { cmpMax: CMP_MAX })}"></td>
      <td><input class="runedit" data-id="${m.id}" data-f="name" value="${esc(m.name)}" title="${tr("runs.renameTitle")}"></td>
      <td><input class="runedit" data-id="${m.id}" data-f="note" value="${esc(m.note)}" placeholder="${tr("runs.notePlaceholder")}"></td>
      <td>${esc(runDate(m.created))}</td><td>${seriesCell(m)}</td>${stratCell(m)}<td>${cell(m)}<br><small class="muted">${esc(runKind(m))}</small></td>
      <td style="white-space:nowrap"><button class="btn small" data-action="run-view" data-id="${m.id}">${tr("runs.open")}</button> <button class="btn small" data-action="run-del" data-id="${m.id}" title="${tr("runs.deleteTitle")}">${tr("runs.delete")}</button></td></tr>`).join("")}
    </table><p class="hint">${tr("runs.hint", { cmpMax: CMP_MAX })}</p></div>`
    : `<div class="card"><p style="margin:0">${tr("runs.empty")}</p></div>`;
  document.documentElement.dataset.rendered = "runs";
}
/** #201: Result column of a saved optimization: ruin of the best strategy, with goal 2 the share of unplanned sales. */
const optCell = m => [m.goal === "keepProperty" && m.emergencyShare != null ? `${tr("optResult.unplanned")} ${runShareTxt(m.emergencyShare)}` : null,
  m.ruin != null ? `${tr("optResult.ruin")} ${runShareTxt(m.ruin)}` : null].filter(Boolean).join(" · ") || "–";
/** #201: A saved optimization in the wide results view, with the table of the section «Optimierung» (#200). */
function viewOpt(meta, data) {
  showResults(true); lastRun = null; savedView = null; compareOpen = false;
  savedOpt = { meta, plan: data.plan, opt: data.opt };
  const r = data.opt.report, plan = normalize(JSON.parse(JSON.stringify(data.plan)));
  const s = state; state = plan; let start; try { start = startM(); } finally { state = s; }
  plainTitle(meta.name);
  $("#resultsInfo").textContent = runKind(meta);
  $("#resultsTabs").innerHTML = "";
  const other = optKey() !== data.opt.planJson;
  $("#resultsPick").innerHTML = `<div class="card savedbar"><span>${tr("savedOpt.note", { date: esc(runDate(meta.created)), name: esc(meta.name), paths: fmtInt(r.checkPaths) })}${other ? `<br><span class="savedother" style="color:var(--warn)">${tr("savedOpt.otherHint")}</span>` : ""}</span><span class="spacer"></span>
    <button class="btn small" data-action="runs-open">${tr("results.backToList")}</button></div>`;
  $("#resultsBody").innerHTML = optResultCard(r, data.opt.req, false, start) + `<footer class="rfoot">${esc(DISCLAIMER_FOOT)}</footer>`;
  document.documentElement.dataset.rendered = "savedOpt";
}
async function viewRun(id) {
  const [meta] = (await Runs.list()).filter(m => m.id === id), data = await Runs.get(id);
  if (!meta || !data) { toast(tr("runs.gone")); return openRuns(); }
  if (meta.kind === "optimization") return viewOpt(meta, data);
  await derive(data.result);
  resetVariation();
  if (!parkedState) parkedState = state;
  state = normalize(JSON.parse(JSON.stringify(data.plan))); sortDated();
  savedView = meta; lastRun = data.result; lastRunPlan = state; setResultTab("overview"); detailP = 50;
  showResults(true); renderResults(lastRun);
  document.documentElement.dataset.rendered = "saved";
}
// ---------- Comparison of saved results (#115) ----------
// Tabs as for the single result: overview (key figures, range, percentiles, probability, depletion),
// trajectories (charts of the single run or median run), yearly values (one column per result) and plan (differences).
// The results are aligned by months or years since their start.
let compareTab = "overview", cmpYearKey = "total", cmpLiquid = "liquid", cmpFlow = "in", cmpP = 50;
/** #118: Sorting of the key figures in the comparison: { col, dir } (dir 1 ascending, −1 descending); null = order of the list. */
let cmpSort = null;
let CMP_TABS;
onLanguage(() => CMP_TABS = [["overview", tr("results.overview")], ["charts", tr("cmp.courses")], ["table", tr("results.yearValues")], ["plan", tr("refs.plan")]]);
let CMP_YEAR;
onLanguage(() => CMP_YEAR = [["total", tr("cmp.totalWealth")], ["liquid", tr("legend.liquid")], ["property", tr("section.realestate")], ["pension", tr("section.pension")],
  ["receipts", tr("yearTable.income")], ["spending", tr("yearTable.spending")], ["draw", tr("yearTable.withdrawal")], ["rate", tr("yearTable.rate")], ["taxTotal", tr("single.taxesTotal")]]);
let CMP_LIQUID;
onLanguage(() => CMP_LIQUID = [["liquid", tr("yearTable.total")], ["stocks", tr("wealth.stocks")], ["bonds", tr("wealth.bonds")], ["cash", tr("wealth.cash")]]);
let CMP_FLOW;
onLanguage(() => CMP_FLOW = [["in", tr("cmp.income")], ["out", tr("cmp.spending")], ["taxes", tr("runCharts.taxesEstimated")]]);
/**
 * What a saved result provides for the comparison. `run` is the run for trajectories and yearly values: for a single run
 * this one, for multiple runs the run of the chosen percentile (`cmpP`, like «Lauf wählen» in the single result); if this
 * percentile is missing, the median run (`pMissing`).
 */
function cmpItem(m, d, i) {
  const res = d?.result || {}, batch = res.batch || null, single = res.single || null;
  const details = batch ? batchDetails(batch) : [];
  const det = q => details.find(([p]) => p === q)?.[1];
  const exact = batch ? det(cmpP) : null;
  const run = single || exact || (batch && (det(50) || details[0]?.[1])) || null;
  return { m, i, color: RUN_COLORS[i], name: m.name, plan: d?.plan || null, batch, single, run, pMissing: !!batch && !exact, scenariosOnly: !batch && !single };
}
/** Selection of the percentile for trajectories and yearly values; only for results with multiple runs. */
function cmpPicker(items) {
  const qs = [...new Set(items.filter(it => it.batch).flatMap(it => (it.batch.details || []).map(([p]) => p)))].sort((a, b) => a - b);
  if (!qs.length) return "";
  if (!qs.includes(cmpP)) cmpP = qs.includes(50) ? 50 : qs[0];
  return card(tr("runPicker.title"), tr("cmp.pickerSub"), `<div class="seg">${qs.map(p => `<button class="${p === cmpP ? "on" : ""}" data-action="cmp-p" data-p="${p}">${pName(p)}</button>`).join("")}</div>`);
}
/** Which run is shown per result, with a remark on single runs and missing percentiles. */
function cmpRunNotes(items) {
  const runs = items.filter(it => it.run), out = [];
  if (runs.some(it => it.batch)) out.push(`${tr("cmp.multiRuns", { cmpP: pName(cmpP) })}${cmpP === 50 ? tr("cmp.median") : ""}.`);
  const singles = runs.filter(it => it.single);
  if (singles.length) out.push(tr("cmp.singleNoPct", { map: singles.map(it => esc(it.name)).join(", ") }));
  const miss = runs.filter(it => it.pMissing);
  if (miss.length) out.push(tr("cmp.withoutPct", { cmpP: pName(cmpP), map: miss.map(it => esc(it.name)).join(", ") }));
  items.filter(it => !it.run).forEach(it => out.push(tr("cmp.noRun", { name: esc(it.name) })));
  return out;
}
const cmpSel = (action, opts, cur) => `<div class="seg" style="margin-bottom:8px">${opts.map(([k, t]) => `<button class="${k === cur ? "on" : ""}" data-action="${action}" data-v="${k}">${t}</button>`).join("")}</div>`;
const cmpNote = list => list.length ? `<p class="hint cmpnote">${list.join(" ")}</p>` : "";
const cmpLegend = items => legend(items.map(it => [it.color, esc(it.name)]));
/** #143/AK4: the line on the estimated tax in the comparison, once per different line of the compared plans. */
const cmpTaxLines = runs => [...new Set(runs.map(it => taxLine(it.plan)))].map(t => `<p class="hint taxline">${t}</p>`).join("");
/** Series of equal length (months since start); missing months stay gaps. */
const cmpPad = (n, v) => Array.from({ length: n }, (_, k) => k < v.length ? v[k] : NaN);
const cmpX = n => Array.from({ length: n }, (_, k) => k);
const cmpTime = (id, n, lines, tip, extra = {}) => Charts.time($(`#${id}`), $(`#${id}-tip`), { x: cmpX(n), xFmt: m => `${m / 12} ${tr("unit.yearsShort")}`,
  view: resultZoom ? [resultZoom.from, resultZoom.to] : null, onZoom: setCustomZoom, lines, tip: k => tr("cmp.yearTip", { v: fmtNum(k / 12, 1), k: tip(k) }), ...extra });
const cmpRow = (it, v, f) => Number.isFinite(v) ? `<br><span style="color:var(${it.color})">■</span> ${esc(it.name)}: ${f(v)}` : "";
/** Calendar years equal: year number; otherwise «n. Jahr» since start (the year number is in the tooltip of the cell). */
function cmpYears(items, valuesOf) {
  const per = items.map(it => it.run ? valuesOf(it) : null);
  const firsts = per.filter(Boolean).map(v => v[0]?.y);
  const same = firsts.every(y => y === firsts[0]);
  const n = Math.max(0, ...per.map(v => v ? v.length : 0));
  return { per, n, same, label: k => same ? (per.find(v => v && v[k])?.[k].y ?? "") : tr("cmp.yearN", { v: k + 1 }) };
}
/** Saved results of the comparison by id until the list changes (`Runs.version`); the yearly values of the engine stay with them. */
let cmpDatas = { version: -1, byId: new Map() };
/** Key figures of the engine for the selection (ids in order), so that a toggle does not ask the engine again. */
let cmpKeyFigures = { key: null, cmp: null };
async function compareRuns() {
  const metas = (await Runs.list()).filter(m => runsSel.has(m.id) && m.kind !== "optimization").reverse().slice(0, CMP_MAX);
  const version = Runs.version, kept = cmpDatas.version === version ? cmpDatas.byId : new Map();
  const datas = await Promise.all(metas.map(m => kept.get(m.id) || Runs.get(m.id)));
  cmpDatas = { version, byId: new Map(metas.map((m, i) => [m.id, datas[i]])) };
  const items = metas.map((m, i) => cmpItem(m, datas[i], i));
  // #209: key figures side by side from the engine; yearly values of the shown runs
  const key = `${version}:${metas.map(m => m.id).join("|")}`;
  const [cmp] = await Promise.all([cmpKeyFigures.key === key ? cmpKeyFigures.cmp
    : Engine.call("compare_results", { items: datas.map(d => ({ result: slimResult(d?.result), plan: d?.plan || null })) }), deriveRuns(items.map(it => it.run))]);
  cmpKeyFigures = { key, cmp };
  lastRun = null; savedView = null; compareOpen = true;
  if (!CMP_TABS.some(([k]) => k === compareTab)) compareTab = "overview";
  plainTitle(tr("cmp.title", { length: metas.length })); $("#resultsInfo").textContent = realView ? tr("single.todayPower") : tr("results.nominalLower");
  $("#resultsPick").innerHTML = "";
  $("#resultsTabs").innerHTML = `<button class="btn small" data-action="runs-open">${tr("results.backToList")}</button>
    <div class="seg tabs">${CMP_TABS.map(([k, t]) => `<button class="${k === compareTab ? "on" : ""}" data-action="cmp-tab" data-tab="${k}">${t}</button>`).join("")}</div>
    <div class="seg"><button class="${realView ? "" : "on"}" data-action="real" data-v="0" title="${tr("results.nominalTitle")}">${tr("results.nominal")}</button><button class="${realView ? "on" : ""}" data-action="real" data-v="1" title="${tr("cmp.realTitle")}">${tr("results.realLabel")}</button></div>`;
  const body = $("#resultsBody");
  if (compareTab === "overview") cmpOverview(body, items, cmp);
  else if (compareTab === "charts") cmpCharts(body, items);
  else if (compareTab === "table") cmpTable(body, items);
  else cmpPlan(body, items, datas);
  document.documentElement.dataset.rendered = "compare";
}
const cmpSw = it => `<i class="sw" style="background:var(${it.color})"></i>`;
const cmpReal = () => realView ? tr("cmp.realNote") : tr("results.nominalLower");
function cmpOverview(body, items, cmp) {
  const num = v => v == null || !Number.isFinite(v) ? "–" : shortfallCell(v, fmtMio); // #408/AK2
  /** #209: Key figures of the engine (`compare_results`): final wealth of a percentile, nominal or in today's purchasing
   *  power with the inflation of the run (for results before #126 from the detail runs), and the depletion. */
  const kf = it => cmp.items[it.i];
  const endAt = (it, q) => { const e = kf(it).digest?.endWealth.find(x => x.percent === q); return (e && (realView ? e.real : e.nominal)) ?? null; };
  const depMonth = it => kf(it).depletion;
  const notes = [];
  // #118: Key figures sortable by column; colors and order of the other cards stay
  const depAt = it => depMonth(it) === undefined ? null : depMonth(it) ? ym2i(depMonth(it)) : Infinity;
  const cols = [["name", tr("runs.result"), "l", it => it.name], ["series", tr("runs.series"), "l", it => seriesText(it.m) || (it.m.source === "fixed" ? tr("runs.fixedReturns") : it.m.source === "parametric" ? tr("runs.parametric") : null)],
    ["strat", tr("runs.strategy"), "l", it => stratName(it.m.strategy)], ["succ", tr("scen.successRate"), "r", it => kf(it).digest?.successRate ?? null],
    ["p50", tr("cmp.medianOrEnd"), "r", it => endAt(it, 50)], ["p5", tr("cmp.p5"), "r", it => endAt(it, 5)], ["p1", tr("cmp.p1"), "r", it => endAt(it, 1)],
    ["p0", tr("fan.worstRun"), "r", it => endAt(it, 0)], ["dep", tr("scen.earliestDepletion"), "r", depAt]];
  const sc = cmpSort && cols.find(c => c[0] === cmpSort.col);
  const sorted = sc ? sortBy(items, sc[3], cmpSort.dir) : items;
  const head = cols.map(([k, t, al]) => { const on = sc && sc[0] === k, dir = on ? cmpSort.dir : 0;
    return `<th class="${al} sorth" aria-sort="${dir > 0 ? "ascending" : dir < 0 ? "descending" : "none"}"><button class="sortbtn" data-action="cmp-sort" data-col="${k}" title="${tr("cmp.sortTitle", { v: esc(t), v2: on ? (dir > 0 ? tr("cmp.descending") : tr("cmp.ascending")) : "" })}">${t}<span class="sorti${on ? " on" : ""}" aria-hidden="true">${dir > 0 ? "▲" : dir < 0 ? "▼" : "↕"}</span></button></th>`; }).join("");
  const rows = sorted.map(it => { const m = it.m; return `<tr><td class="l">${cmpSw(it)}${esc(m.name)}<br><small class="muted">${esc(runKind(m))}</small></td><td class="l">${seriesCell(m)}</td>${stratCell(m, " l")}
    <td class="r">${kf(it).digest?.successRate != null ? runShareTxt(kf(it).digest.successRate) : "–"}</td>
    <td class="r">${num(endAt(it, 50))}</td><td class="r">${num(endAt(it, 5))}</td><td class="r">${num(endAt(it, 1))}</td><td class="r">${num(endAt(it, 0))}</td>
    <td class="r">${depMonth(it) === undefined ? "–" : depMonth(it) ? ymShow(depMonth(it)) : tr("results.none")}</td></tr>`; }).join("");
  const scen = items.filter(it => it.scenariosOnly);
  if (scen.length) notes.push(tr("cmp.onlyKpi", { map: scen.map(it => esc(it.name)).join(", ") }));
  // Range: median (or single run) and 5th/95th percentile
  const bandOf = it => { if (!it.batch) return null; const b = it.batch.bands; return realView ? b.real || null : b; };
  const noReal = items.filter(it => it.batch && realView && !it.batch.bands.real);
  if (noReal.length) notes.push(tr("cmp.noReal", { map: noReal.map(it => esc(it.name)).join(", ") }));
  const partReal = realView ? items.filter(it => it.batch && it.batch.bands.real && it.batch.summary.percentiles.some(p => p.endTotalReal == null)) : [];
  if (partReal.length) notes.push(tr("cmp.partReal", { map: partReal.map(it => esc(it.name)).join(", ") }));
  const oldReal = items.filter(it => it.batch && it.batch.bands.real && oldOrder(it.batch) && !partReal.includes(it));
  if (oldReal.length) notes.push(tr("cmp.realOrder", { map: oldReal.map(it => esc(it.name)).join(", ") }));
  const singles = items.filter(it => it.single);
  if (singles.length) notes.push(tr("cmp.singleNoBand", { map: singles.map(it => esc(it.name)).join(", ") }));
  const fan = items.map(it => it.single ? { med: it.single.records.map(r => rv(r, r.total)) } : bandOf(it) ? { med: bandOf(it).p50, lo: bandOf(it).p5, hi: bandOf(it).p95 } : null);
  const n = Math.max(0, ...fan.map(f => f ? f.med.length : 0));
  const fanLines = [];
  fan.forEach((f, k) => { if (!f) return; fanLines.push({ color: items[k].color, values: cmpPad(n, f.med) });
    if (f.lo) fanLines.push({ color: items[k].color, dash: "5 3", width: 1.2, values: cmpPad(n, f.lo) }, { color: items[k].color, dash: "2 3", width: 1.2, values: cmpPad(n, f.hi) }); });
  // Percentiles: all percentiles of the results as rows
  const batches = items.filter(it => it.batch);
  const qs = cmp.percentiles;
  const pTable = batches.length ? `<div class="tscroll"><table class="tbl num"><tr><th class="l">${tr("results.percentile")}</th>${batches.map(it => `<th class="cmph">${cmpSw(it)}${esc(it.name)}</th>`).join("")}</tr>
    ${qs.map(q => `<tr><td class="l">${q === 0 ? tr("fan.worstRun") : q + "."}</td>${batches.map(it => { const v = endAt(it, q); return `<td>${v == null ? "–" : shortfallCell(v, fmtInt)}</td>`; }).join("")}</tr>`).join("")}</table></div>`
      + `<p class="hint">${tr("results.realPctHint")}</p>`
    : `<p class="hint" style="margin:0">${tr("cmp.noMulti")}</p>`;
  // Probability that the money lasts
  const surv = items.map(it => it.batch ? it.batch.stats.survival.map(v => v * 100) : null);
  const ns = Math.max(0, ...surv.map(v => v ? v.length : 0));
  // Age at depletion: share of runs per year of age (results with different numbers of runs stay comparable)
  const ages = cmp.depletionAges;
  body.innerHTML = card(tr("cmp.kpis"), tr("cmp.endWealth", { cmpReal: cmpReal() }), `<div class="tscroll"><table class="tbl cmpkpi"><tr>${head}</tr>${rows}</table></div>`
      )
    + cmpNote(notes)
    + (fanLines.length ? card(tr("batch.band"), tr("cmp.bandSub", { cmpReal: cmpReal() }), chartBox("cmp-wealth", 300, true) + cmpLegend(items.filter((_, k) => fan[k]))) : "")
    + card(tr("results.endByPercentile"), cmpReal(), pTable)
    + (batches.length ? card(tr("batch.survival"), tr("batch.survivalSub"), survSwitch() + chartBox("cmp-surv", 260, true) + cmpLegend(batches)
      + survClipNote(Math.min(...surv.filter(Boolean).flat()))) : "")
    + (batches.length ? card(tr("batch.depletionAge"), tr("cmp.depletionSub"),
      ages.length ? chartBox("cmp-dep", 220) + cmpLegend(batches) : `<p class="hint" style="margin:0">${tr("cmp.noDepletion")}</p>`) : "");
  if (fanLines.length) cmpTime("cmp-wealth", n, fanLines, k => fan.map((f, j) => f ? cmpRow(items[j], cmpPad(n, f.med)[k], shortfallFmt(fmtMoney)) : "").join(""), { yFmt: fmtMio });
  if (batches.length) cmpTime("cmp-surv", ns, surv.map((v, j) => v && { color: items[j].color, values: cmpPad(ns, v) }).filter(Boolean),
    k => surv.map((v, j) => v ? cmpRow(items[j], cmpPad(ns, v)[k], x => `${fmtNum(x, 1)} %`) : "").join(""), { yFmt: v => `${v} %`, range: survRange() });
  if (ages.length) {
    const shares = batches.map(it => kf(it).depletionShares);
    Charts.bars($("#cmp-dep"), $("#cmp-dep-tip"), { cats: ages.map(String), minBar: 3, yFmt: v => `${fmtNum(v * 100, 1)} %`,
      series: batches.map((it, j) => ({ group: String(j), color: it.color, values: shares[j] })),
      tip: k => tr("cmp.ageTip", { v: ages[k] }) + batches.map((it, j) => cmpRow(it, shares[j][k], pctTxt)).join("") });
  }
}
function cmpCharts(body, items) {
  const runs = items.filter(it => it.run);
  const notes = cmpRunNotes(items);
  if (!runs.length) { body.innerHTML = cmpNote(notes) || `<p class="hint">${tr("cmp.noCourses")}</p>`; return; }
  const hasProp = runs.filter(it => it.run.records.some(r => r.propertyValue > 0)), hasPk = runs.filter(it => it.run.records.some(r => r.pensionFund > 0 || r.pillar3a > 0));
  const noProp = runs.filter(it => !hasProp.includes(it)), noPk = runs.filter(it => !hasPk.includes(it));
  const n = Math.max(...runs.map(it => it.run.records.length));
  const series = (it, f) => cmpPad(n, it.run.records.map(r => rv(r, f(r))));
  const LQ = { liquid: r => r.liquid, stocks: r => r.stocks, bonds: r => r.bonds, cash: r => r.cash };
  // Yearly values of the bars: income, spending, taxes; withdrawal rate as in the single result
  const yrs = cmpYears(runs, it => yearFlows(it.run));
  const flowOf = a => cmpFlow === "in" ? a.income : cmpFlow === "out" ? a.spending : a.taxes;
  const rateOf = a => a.rate;
  const yearSeries = f => yrs.per.map(v => v ? Array.from({ length: yrs.n }, (_, k) => v[k] ? f(v[k]) : NaN) : null).filter(Boolean);
  const cats = Array.from({ length: yrs.n }, (_, k) => String(yrs.label(k)));
  const idx = (it, key) => cmpPad(n, it.run.records.map(r => 100 * r[key] / (realView ? r.priceIndex : 1)));
  body.innerHTML = cmpPicker(items) + cmpNote(notes)
    + card(tr("cmp.totalWealthShort"), cmpReal(), chartBox("cmp-total", 280, true) + cmpLegend(runs))
    + card(tr("runCharts.liquidByAsset"), cmpReal(), cmpSel("cmp-liquid", CMP_LIQUID, cmpLiquid) + chartBox("cmp-liq", 280, true) + cmpLegend(runs))
    + card(tr("runCharts.flows"), tr("cmp.flowsSub", { cmpReal: cmpReal() }), cmpSel("cmp-flow", CMP_FLOW, cmpFlow) + chartBox("cmp-flows", 260) + cmpLegend(runs) + (cmpFlow === "taxes" ? cmpTaxLines(runs) : ""))
    + card(tr("runCharts.withdrawal"), tr("runCharts.withdrawalSub"), chartBox("cmp-draw", 240) + cmpLegend(runs))
    + (hasProp.length ? card(tr("section.realestate"), tr("cmp.equitySub", { cmpReal: cmpReal() }), chartBox("cmp-prop", 240, true) + cmpLegend(hasProp) + cmpNote(noProp.length ? [tr("cmp.noProperty", { map: noProp.map(it => esc(it.name)).join(", ") })] : [])) : "")
    + (hasPk.length ? card(tr("section.pension"), tr("cmp.pensionSub", { cmpReal: cmpReal() }), chartBox("cmp-pk", 240, true) + cmpLegend(hasPk) + cmpNote(noPk.length ? [tr("cmp.noPension", { map: noPk.map(it => esc(it.name)).join(", ") })] : [])) : "")
    + card(tr("runCharts.returns"), `${mktPct ? tr("runCharts.change") : tr("runCharts.index")}${tr("cmp.returnsSub", { cmpReal: cmpReal() })}${mktPct ? "" : tr("cmp.priceIndexSuffix")}`,
      mktSwitch() + chartBox("cmp-mkt", 260, true) + cmpLegend(runs));
  const money = (id, f, list = runs) => cmpTime(id, n, list.map(it => ({ color: it.color, values: series(it, f) })), k => list.map(it => cmpRow(it, series(it, f)[k], fmtMoney)).join(""), { yFmt: fmtMio });
  money("cmp-total", r => r.total);
  money("cmp-liq", LQ[cmpLiquid] || LQ.liquid);
  if (hasProp.length) money("cmp-prop", r => r.propertyEquity, hasProp);
  if (hasPk.length) money("cmp-pk", r => r.pensionFund + r.pillar3a, hasPk);
  const flows = yearSeries(flowOf), rates = yearSeries(rateOf);
  Charts.bars($("#cmp-flows"), $("#cmp-flows-tip"), { cats, yFmt: fmtMio, minBar: 3, series: runs.map((it, j) => ({ group: String(j), color: it.color, values: flows[j].map(v => Number.isFinite(v) ? v : 0) })),
    tip: k => `<b>${cats[k]}</b>` + runs.map((it, j) => cmpRow(it, flows[j][k], fmtMoney)).join("") });
  Charts.bars($("#cmp-draw"), $("#cmp-draw-tip"), { cats, yFmt: v => `${(v * 100).toFixed(1)} %`, minBar: 3, series: runs.map((it, j) => ({ group: String(j), color: it.color, values: rates[j].map(v => Number.isFinite(v) ? v : 0) })),
    tip: k => `<b>${cats[k]}</b>` + runs.map((it, j) => cmpRow(it, rates[j][k], pctTxt)).join("") });
  // #122: as in the single result, performance (linear or logarithmic) or change over the last 12 months in %
  const real = (r, k) => r[k] / (realView ? r.priceIndex : 1);
  const chg = (it, k) => cmpPad(n, it.run.records.map((r, i) => i >= 12 ? 100 * (real(r, k) / real(it.run.records[i - 12], k) - 1) : NaN));
  const infl = it => cmpPad(n, it.run.records.map((r, i) => i >= 12 ? 100 * (r.priceIndex / it.run.records[i - 12].priceIndex - 1) : NaN));
  const price = it => cmpPad(n, it.run.records.map(r => 100 * r.priceIndex));
  const mser = runs.map(it => mktPct ? { s: chg(it, "stockIndex"), b: chg(it, "bondIndex"), p: infl(it) } : { s: idx(it, "stockIndex"), b: idx(it, "bondIndex"), p: price(it) });
  const mk = [];
  runs.forEach((it, j) => mk.push({ color: it.color, values: mser[j].s }, { color: it.color, dash: "6 3", width: 1.5, values: mser[j].b }, { color: it.color, dash: "2 3", width: 1.2, values: mser[j].p }));
  const f1 = v => Number.isFinite(v) ? fmtNum(v, 1) + (mktPct ? " %" : "") : "–";
  cmpTime("cmp-mkt", n, mk, k => runs.map((it, j) => cmpRow(it, mser[j].s[k], () => mktPct ? tr("cmp.returnsTipChange", { f1: f1(mser[j].s[k]), f12: f1(mser[j].b[k]), f13: f1(mser[j].p[k]) })
    : tr("cmp.returnsTipIndex", { f1: f1(mser[j].s[k]), f12: f1(mser[j].b[k]), f13: f1(mser[j].p[k]) }))).join(""),
    { ref: mktPct ? 0 : 100, log: mktLog && !mktPct, yFmt: mktPct ? v => `${fmtNum(v, 1)} %` : v => fmtNum(v, 0) });
}
function cmpTable(body, items) {
  const runs = items.filter(it => it.run);
  const yrs = cmpYears(runs, it => yearValues(it.run));
  const key = cmpYearKey, label = CMP_YEAR.find(([k]) => k === key)?.[1] || "";
  const cell = (v, y) => `<td title="${esc(String(y))}">${key === "rate" ? rateTxt(v) : !Number.isFinite(v) ? "–" : key === "taxTotal" ? fmtTax(v) : fmtInt(v)}</td>`; // #143/AK2; #480: a withdrawal rate, not a share of runs
  const notes = cmpRunNotes(items);
  const rows = Array.from({ length: yrs.n }, (_, k) => `<tr><td>${yrs.label(k)}</td>${yrs.per.map(v => v[k] ? cell(v[k][key], v[k].y) : "<td>–</td>").join("")}</tr>`).join("");
  body.innerHTML = cmpPicker(items) + cmpNote(notes) + card(tr("results.yearValues"), `${tr("cmp.tableSub", { label, cmpReal: cmpReal(), cur: cur() })}${runs.some(it => it.batch) ? ` · ${pName(cmpP)}` : ""}`,
    `<label class="field" style="max-width:320px"><span>${tr("cmp.measure")}</span><select data-action="cmp-year">${CMP_YEAR.map(([k, t]) => `<option value="${k}" ${k === key ? "selected" : ""}>${t}</option>`).join("")}</select></label>
    <div class="tscroll"><table class="tbl num yt cmpyear"><tr><th>${yrs.same ? tr("yearTable.year") : tr("cmp.yearSinceStart")}</th>${runs.map(it => `<th class="cmph">${cmpSw(it)}${esc(it.name)}</th>`).join("")}</tr>${rows}</table></div>
    <p class="hint">${tr("cmp.tableHint")}${yrs.same ? "" : tr("cmp.tableYearsHint")}</p>${key === "taxTotal" ? cmpTaxLines(runs) : ""}`, "yearcard");
}
document.addEventListener("change", e => { if (e.target.matches?.('select[data-action="cmp-year"]')) { cmpYearKey = e.target.value; compareRuns(); } });
/**
 * #123: Fields of the plan that do not appear in the comparison (technical or without an input field), with reason. All other
 * inputs are shown by `paramSections(plan, true)` with the labels of the editor; a user interface test checks the coverage.
 */
let PLAN_HIDDEN;
onLanguage(() => PLAN_HIDDEN = [
  [/^format$/, tr("planHidden.format")], [/^project\.name$/, tr("planHidden.name")], [/(^|\.)id$/, tr("planHidden.id")],
  [/^household\.persons\.\d+\.name$/, tr("planHidden.persons")], [/^milestones\.\d+\.fixed$/, tr("planHidden.fixedMilestone")],
  [/\.mode$/, tr("planHidden.seriesKind")], [/^flows\.spendingIncludesHousing$/, tr("planHidden.noField")], [/^flows\.amortExcluded$/, tr("planHidden.noField")],
  [/^realestate\.affordability\.wealthContribution$/, tr("planHidden.noField")], [/^withdrawal\.buckets\.reserveMonths$/, tr("planHidden.noField")],
  [/^realestate\.properties\.\d+\.inflation$/, tr("planHidden.legacyField")],
  [/^returns\.parametric\.sampler$/, tr("planHidden.sampling")],
  [/(^|\.)ahv\.thirteenthNoted$/, tr("planHidden.noField")], [/^household\.marriedNoted$/, tr("planHidden.noField")], [/(^|\.)ahv\.referenceAge$/, tr("planHidden.noField")],
]);
function cmpPlan(body, items, datas) {
  // Sections in the order of the editor, within them the labels in the order of their first occurrence
  const secs = new Map();
  datas.forEach((d, j) => paramSections(d.plan || {}, true).forEach(([title, rows]) => {
    if (!secs.has(title)) secs.set(title, new Map());
    const m = secs.get(title);
    rows.forEach(([k, v]) => { if (!m.has(k)) m.set(k, []); m.get(k)[j] = v; });
  }));
  const groups = [...secs].map(([title, m]) => [title, [...m].filter(([, vs]) => datas.some((_, j) => (vs[j] ?? "—") !== (vs[0] ?? "—")))]).filter(([, rows]) => rows.length);
  const n = groups.reduce((a, [, rows]) => a + rows.length, 0), cols = items.length + 1;
  body.innerHTML = card(tr("cmpPlan.title"), tr("cmpPlan.sub"),
    n ? `<div class="tscroll"><table class="tbl cmpplan"><tr><th class="l">${tr("cmpPlan.input")}</th>${items.map(it => `<th class="l cmph">${cmpSw(it)}${esc(it.name)}</th>`).join("")}</tr>
      ${groups.map(([title, rows]) => `<tr class="grp"><th class="l" colspan="${cols}">${esc(title)}</th></tr>${rows.map(([k, vs]) => `<tr><td class="l">${esc(k)}</td>${items.map((_, j) => `<td class="l">${esc(vs[j] ?? "—")}</td>`).join("")}</tr>`).join("")}`).join("")}</table></div>`
      : `<p style="margin:0">${tr("cmpPlan.identical")}</p>`);
}
Object.assign(ACTIONS, {
  "runs-open": () => openRuns(),
  "run-view": d => viewRun(d.id),
  "run-sel": d => {
    const el = document.querySelector(`input[data-action="run-sel"][data-id="${d.id}"]`);
    el.checked ? runsSel.add(d.id) : runsSel.delete(d.id); runsBar();
  },
  "runs-all": () => {
    const on = document.querySelector('input[data-action="runs-all"]').checked;
    runsSel.clear(); if (on) runsIds.forEach(id => runsSel.add(id));
    document.querySelectorAll('input[data-action="run-sel"]').forEach(el => { el.checked = on; });
    runsBar();
  },
  "runs-delete-all": async () => {
    const n = runsIds.length; if (!n) return;
    if (!await ask(tr("runsDelete.allTitle"), `${tr("runsDelete.allText", { n })} ${n === 1 ? tr("runsDelete.resultIs") : tr("runsDelete.resultsAre")} ${tr("runsDelete.deletedTail")}`)) return;
    await Runs.remove([...runsIds]); runsSel.clear(); openRuns();
  },
  "runs-compare": () => compareRuns(),
  "run-del": async d => {
    const [m] = (await Runs.list()).filter(x => x.id === d.id);
    if (!await ask(tr("runsDelete.oneTitle"), tr("runsDelete.oneText", { esc: esc(m?.name || "") }))) return;
    await Runs.remove([d.id]); runsSel.delete(d.id); openRuns();
  },
  "runs-delete": async () => {
    const ids = [...runsSel]; if (!ids.length) return;
    if (!await ask(tr("runsDelete.markedTitle"), `${tr("runsDelete.markedText", { length: ids.length })} ${ids.length === 1 ? tr("runsDelete.resultIs") : tr("runsDelete.resultsAre")} ${tr("runsDelete.deletedTail")}`)) return;
    await Runs.remove(ids); runsSel.clear(); openRuns();
  },
  "run-restore": async () => {
    if (!await confirmDiscard()) return;
    parkedState = null; savedView = null; lastRun = null;
    delete state.realestate.affordability; // #233: the settings apply
    showResults(false); setFile(null, true); History.reset(); goto("general"); refreshSeriesInfo();
    toast(tr("runsDelete.planLoaded"));
  }
});
document.addEventListener("change", e => {
  const el = e.target.closest(".runedit"); if (!el) return;
  Runs.update(el.dataset.id, { [el.dataset.f]: el.value.trim() });
});
