// VivaPlan user interface: variations of a run, verdict and drawing of the results (#318; order of loading in index.html).
"use strict";

// ---------- Scenarios ----------
const SWEEP_SHOW = { pct: v => `${fmtPct(v)} %`, month: v => ymShow(v) };
const sweepType = p => SWEEP_PARAMS.find(x => x.id === p)?.type || "pct";
const sweepLabel = p => SWEEP_PARAMS.find(x => x.id === p)?.label || p;
/** Current value of a variation parameter in the plan (undefined if it is not present as a single value). */
function sweepNow(id) {
  const one = v => (v && typeof v === "object" ? (v.mode === "const" ? v.value : undefined) : v);
  if (id === "wealth.stockShare") return one(state.wealth.stockShare);
  if (id === "pension.pk.lumpsum") return one(state.pension.pk.lumpsum);
  if (id === "returns.startDate") return state.returns.startDate;
  if (id === "flows.spendingFactor") return state.flows.spendingFactor ?? 1; // #333/AK6: the stored value
  if (id === "withdrawal.rate") return state.withdrawal.fixedRate?.rate;
  if (id === "milestone.retire") { const m = state.milestones.find(x => x.id === "retire"); return m?.kind === "date" ? m.date : undefined; }
}
/** The values of the variations that apply to this run (e.g. «Aktienanteil 60 %, Pensionierungsdatum 03.2027»). */
function variationText() {
  return state.scenarios.sweeps.map(s => {
    const v = sweepNow(s.param);
    return v == null ? null : `${sweepLabel(s.param)} ${SWEEP_SHOW[sweepType(s.param)](v)}`;
  }).filter(Boolean).join(", ");
}
/** Random paths have no meaningful label; for a single run the values of the variations are shown instead. */
const randomPath = label => ["path_bootstrap", "path_random"].includes(label?.code);
const runInfo = label => randomPath(label) ? variationText() : msgText(label);
/** Optimal value of a variation for a percentile, readable: «73 %» (step), «≈ 73 %» (interpolated), «< 50 %», «≥ 110 %». */
function optimumValueText(item) {
  if (item.kind === "na") return "–";
  const t = sweepType(item.param);
  const v = t === "pct" && typeof item.v === "number" ? Math.round(item.v * 1000) / 1000 : item.v;
  const s = SWEEP_SHOW[t](v);
  const pre = { exact: "", approx: "≈ ", below: "< ", atLeast: "≥ ", edgeLow: "≤ ", edgeHigh: "≥ " }[item.kind] ?? "";
  return pre + s + (item.reaches ? "" : tr("optimum.nowhere"));
}
/** Optimal values of all variations for the percentile (from the scenarios); empty without variations. */
function optimumText(sc, percent) {
  const o = Optimum.find(sc, percent);
  return o ? o.items.map(it => `${sweepLabel(it.param)} ${optimumValueText(it)}`).join(", ") : "";
}
// ----- Single run with variations: choose a variation step and view its run -----
let variationSel = null;          // chosen values per variation (null = plan values)
const variationRuns = new Map();  // selection → result of the single run of this step
const selKey = sel => JSON.stringify(sel);
const singleOf = r => (variationSel && variationRuns.get(selKey(variationSel))) || r.single;
/** #265: the runs of a step depend on the order of the display (real or nominal). */
const batchKey = sel => selKey(sel) + (realView ? "|real" : "");
const batchRuns = () => variationSel && variationRuns.get(batchKey(variationSel));
const detailsOf = r => batchRuns()?.details || batchDetails(r.batch);
/**
 * #265: Percentiles of several runs and their runs in the order of the display: nominal by the nominal end wealth, in
 * today's purchasing power by the real end wealth. Results saved before #265 have only the nominal order (`oldOrder`):
 * in today's purchasing power they show the real end wealth of the runs of the nominal order, with a notice.
 */
const realOrder = b => realView && !!b.summary.percentilesReal?.length;
const oldOrder = b => realView && !b.summary.percentilesReal?.length;
const pctsOf = b => realOrder(b) ? b.summary.percentilesReal : b.summary.percentiles;
const batchDetails = b => realOrder(b) && b.detailsReal?.length ? b.detailsReal : b.details;
/** End wealth of a percentile in the display; results before #126 take the real value from the detail run. */
const pctEnd = (b, p) => !realView ? p.endTotal
  : p.endTotalReal ?? b.details?.find(([q]) => q === p.percent)?.[1].summary.endTotalReal ?? p.endTotal;
const resetVariation = () => { variationSel = null; variationRuns.clear(); };
/** Values of the variations for this run: the chosen step, otherwise the plan values. */
function selectedVariationText() {
  return state.scenarios.sweeps.map((s, i) => {
    const v = variationSel?.[i] ?? sweepNow(s.param);
    return v == null ? null : `${sweepLabel(s.param)} ${SWEEP_SHOW[sweepType(s.param)](v)}`;
  }).filter(Boolean).join(", ");
}
function variationPicker(r) {
  const sc = r.scenarios, o = Optimum.find(sc, 50);
  const selects = sc.params.map((p, i) => {
    const t = sweepType(p), now = sweepNow(p), cur = variationSel?.[i];
    const vals = [...new Set(sc.results.filter(x => !x.error).map(x => JSON.stringify(x.values[i])))].map(JSON.parse);
    return `<label class="field"><span>${esc(sweepLabel(p))}</span><select data-action="var-sel" data-i="${i}">
      <option value="plan" ${cur == null ? "selected" : ""}>${tr("variation.planValue")}${now != null ? ` (${SWEEP_SHOW[t](now)})` : ""}</option>
      ${vals.map(v => `<option value="${esc(JSON.stringify(v))}" ${JSON.stringify(v) === JSON.stringify(cur) ? "selected" : ""}>${SWEEP_SHOW[t](v)}</option>`).join("")}</select></label>`;
  }).join("");
  const opt = optimumText(sc, 50);
  const sub = r.single ? tr("variation.singleHint")
    : tr("variation.batchHint");
  return card(tr("variation.choose"), sub,
    `<div class="grid3">${selects}</div>
    <p class="computed" style="margin:8px 0 0">${opt ? `${tr("variation.optimum", { opt: esc(opt) })} ` : ""}${o && o.items.every(it => it.grid != null) ? `<button class="btn small" data-action="var-opt" title="${tr("variation.showOptimumTitle")}">${tr("variation.showOptimum")}</button>` : ""}
    ${variationSel ? `<button class="btn small" data-action="var-plan" title="${tr("variation.backTitle")}">${tr("variation.planValues")}</button>` : ""}</p>`);
}
const sameValue = (a, b) => typeof a === "number" && typeof b === "number" ? Math.abs(a - b) < 1e-9 : JSON.stringify(a) === JSON.stringify(b);
/** Calculated step for a selection; variations not chosen apply with their plan value. */
function levelOf(sc, sel) {
  const want = sc.params.map((p, i) => sel[i] ?? sweepNow(p));
  return sc.results.find(x => !x.error && x.values.every((v, i) => sameValue(v, want[i])));
}
/** Single runs and yearly values of a step: the runs of the percentiles are recalculated from the saved path numbers. */
async function pickBatchVariation(sel) {
  const sc = lastRun.scenarios;
  variationSel = sel.every(v => v == null) ? null : sel;
  if (variationSel && !variationRuns.has(batchKey(variationSel))) {
    const level = levelOf(sc, variationSel);
    if (!level || !level.percentiles?.length) {
      variationSel = null;
      toast(tr("variation.notComputed"));
      return renderResults(lastRun);
    }
    const real = realView && level.percentilesReal?.length > 0, pcts = real ? level.percentilesReal : level.percentiles;
    const picks = pcts.filter(p => [0, 1, 5, 50, 95, 99].includes(p.percent)).map(p => [p.percent, p.index]);
    const plan = JSON.parse(JSON.stringify(state));
    plan.scenarios = { sweeps: [], select: sc.params.map((p, i) => ({ param: p, value: variationSel[i] ?? sweepNow(p) })) };
    let out;
    try { out = await Engine.call("rerun_paths", { plan, picks, path: currentPath }); } catch (e) { out = { error: errText(e) }; }
    if (out.error) { variationSel = null; toast(tr("variation.batchFailed") + esc(errText(out.error))); return renderResults(lastRun); }
    await derive(out);
    // If a final wealth differs from the saved value (e.g. changed time series), the display stays available, with a notice
    const off = out.details.filter(([pc, res]) => {
      const e = pcts.find(p => p.percent === pc)?.endTotal;
      return e != null && Math.abs(res.summary.endTotal - e) > 1e-6 * Math.max(1, Math.abs(e));
    }).map(([pc]) => pc);
    variationRuns.set(batchKey(variationSel), { details: out.details, off });
  }
  renderResults(lastRun);
}
async function pickVariation(sel) {
  const sc = lastRun?.scenarios;
  if (sc && lastRun.batch) return pickBatchVariation(sel);
  if (!sc || !lastRun.single) return;
  variationSel = sel.every(v => v == null) ? null : sel;
  if (variationSel && !variationRuns.has(selKey(variationSel))) {
    const plan = JSON.parse(JSON.stringify(state));
    plan.scenarios = { sweeps: [], select: sc.params.map((p, i) => (variationSel[i] == null ? null : { param: p, value: variationSel[i] })).filter(Boolean) };
    const out = await Engine.call("run_simulation", { plan, path: currentPath });
    if (out.error || !out.single) { variationSel = null; toast(tr("variation.failed") + (out.error ? errText(out.error) : tr("variation.noResult"))); }
    else { await derive(out); variationRuns.set(selKey(variationSel), out.single); }
  }
  renderResults(lastRun);
}
document.addEventListener("change", e => {
  if (!e.target.matches?.('select[data-action="var-sel"]')) return;
  pickVariation([...document.querySelectorAll('select[data-action="var-sel"]')].map(el => (el.value === "plan" ? null : JSON.parse(el.value))));
});
/** Row for a percentile: optimal variation values, for historical runs additionally the start month. */
const percentInfo = (r, percent, label) => [optimumText(r.scenarios, percent), randomPath(label) ? "" : msgText(label)].filter(Boolean).join(" · ");
function scenarioTable(sc) {
  const types = sc.params.map(sweepType);
  const best = Math.max(...sc.results.map(r => r.error ? -1 : r.successRate));
  const single = sc.results.every(r => r.runs <= 1);
  const rows = sc.results.map(r => {
    const vals = r.values.map((v, i) => `<td class="l">${SWEEP_SHOW[types[i]](v)}</td>`).join("");
    if (r.error) return `<tr>${vals}<td class="l" colspan="6" style="color:var(--err)">${esc(errText(r.error))}</td></tr>`;
    const ok = r.successRate, cls = ok >= 0.95 ? "good" : ok < 0.8 ? "bad" : "";
    return `<tr class="${r.successRate === best ? "best" : ""}">${vals}
      <td class="${cls}">${single ? (ok ? "✓" : "✗") : runShareTxt(ok)}</td>
      <td>${r.atRetirement != null ? fmtInt(r.atRetirement) : "–"}</td>
      ${single ? `<td colspan="3">${shortfallCell(realView ? r.p50Real : r.p50, fmtInt)}</td>` : `<td>${shortfallCell(r.p5, fmtInt)}</td><td><b>${shortfallCell(realView ? r.p50Real : r.p50, fmtInt)}</b></td><td>${shortfallCell(r.p95, fmtInt)}</td>`}
      <td>${r.earliestDepletion ? tr("kpi.ageAt", { minLiquidM: ageStr(ym2i(r.earliestDepletion)) }) : "–"}</td></tr>`;
  }).join("");
  const heads = sc.params.map(p => `<th class="l">${esc(sweepLabel(p))}</th>`).join("");
  return card(tr("scen.title"), `${tr("scen.combos", { length: fmtInt(sc.results.length), int: fmtInt(sc.results[0]?.runs || 0) })} ${single ? tr("computed.run") : tr("computed.runs")}`,
    `<div class="tscroll"><table class="tbl num sctbl"><tr>${heads}<th>${single ? tr("scen.enough") : tr("scen.successRate")}</th><th>${tr("kpi.wealthAtRetire")}${single ? "" : tr("scen.median")}</th>${single ? `<th colspan="3">${tr("scen.endWealth")}</th>` : `<th>${tr("scen.endP5")}</th><th>${tr("scen.endMedian")}${realView ? tr("scen.todayPower") : ""}</th><th>${tr("scen.endP95")}</th>`}<th>${tr("scen.earliestDepletion")}</th></tr>${rows}</table></div>
    <p class="hint">${tr("scen.nominalIn", { cur: cur() })}${realView ? tr("scen.medianReal") : ""}${tr("scen.footer")}</p>`);
}
const sweepNames = sc => sc.params.map(p => esc(sweepLabel(p))).join(" × ");
function scenarioChartsHtml(sc) {
  const ok = sc.results.filter(r => !r.error);
  if (!ok.length) return "";
  const variation = `<div class="card"><p style="margin:0"><b>${tr("scen.shown")} ${sc.params.length === 1 ? tr("scen.variation") : tr("scen.variations")}:</b> ${sweepNames(sc)}</p></div>`;
  if (sc.params.length === 1) {
    const single = ok.every(r => r.runs <= 1);
    return variation + (single ? "" : card(tr("scen.successPerVariant"), tr("scen.variationLabel", { esc: esc(sweepLabel(sc.params[0])) }), chartBox("sc-succ", 240)))
      + card(tr("scen.endPerVariant"), `${tr("scen.variationLabelSep", { esc: esc(sweepLabel(sc.params[0])) })} ${realView ? tr("scen.medianToday") : tr("scen.nominalBand")}`, chartBox("sc-end", 280))
      + card(tr("scen.retirePerVariant"), tr("scen.variationMedian", { esc: esc(sweepLabel(sc.params[0])) }), chartBox("sc-ret", 220));
  }
  if (sc.params.length === 2) return variation + card(tr("scen.successRate"), tr("scen.variationsLabel", { sc: sweepNames(sc) }), heat(sc, r => r.successRate, runShareTxt, "high"))
    + card(tr("scen.endMedianTitle"), tr("scen.variationsReal", { sc: sweepNames(sc), realNote: realNote() }), heat(sc, r => realView ? r.p50Real : r.p50, shortfallFmt(fmtMio), "high"));
  return card(tr("scen.charts"), "", `<p class="hint" style="margin:0">${tr("scen.chartsLimit", { length: sc.params.length })}</p>`);
}
function heat(sc, f, fmt, good, range) {
  const [p1, p2] = sc.params, t1 = sweepType(p1), t2 = sweepType(p2);
  const xs = [...new Set(sc.results.map(r => JSON.stringify(r.values[0])))].map(JSON.parse);
  const ys = [...new Set(sc.results.map(r => JSON.stringify(r.values[1])))].map(JSON.parse);
  const find = (xi, yi) => sc.results.find(r => JSON.stringify(r.values[0]) === JSON.stringify(xs[xi]) && JSON.stringify(r.values[1]) === JSON.stringify(ys[yi]));
  return Charts.heatmap({ xs: xs.map(SWEEP_SHOW[t1]), ys: ys.map(SWEEP_SHOW[t2]), xLabel: sweepLabel(p1), yLabel: sweepLabel(p2),
    value: (xi, yi) => { const r = find(xi, yi); return r && !r.error ? f(r) : NaN; }, fmt, good, lo: range?.[0], hi: range?.[1] });
}
function drawScenarioCharts(sc) {
  if (sc.params.length !== 1) return;
  const ok = sc.results.filter(r => !r.error), xs = ok.map(r => SWEEP_SHOW[sweepType(sc.params[0])](r.values[0]));
  const head = i => `<b>${esc(sweepLabel(sc.params[0]))}: ${xs[i]}</b><br>`;
  Charts.category($("#sc-succ"), $("#sc-succ-tip"), { xs, yFmt: v => `${v} %`, range: [Math.max(0, Math.min(90, Math.floor((Math.min(...ok.map(r => r.successRate * 100)) - 2) / 5) * 5)), 100],
    lines: [{ color: "--ok", values: ok.map(r => r.successRate * 100) }], tip: i => head(i) + tr("scen.successTip", { pctTxt: runShareTxt(ok[i].successRate) }) });
  Charts.category($("#sc-end"), $("#sc-end-tip"), { xs, yFmt: fmtMio,
    bands: realView ? [] : [{ lo: ok.map(r => r.p5), hi: ok.map(r => r.p95), color: "--c1", opacity: 0.18 }],
    lines: [{ color: "--c1", values: ok.map(r => realView ? r.p50Real : r.p50) }],
    tip: i => { const m = shortfallFmt(fmtMoney); return head(i) + (realView ? tr("scen.medianTip", { money: m(ok[i].p50Real) }) : tr("scen.bandTip", { money: m(ok[i].p95), money2: m(ok[i].p50), money3: m(ok[i].p5) })); } });
  Charts.category($("#sc-ret"), $("#sc-ret-tip"), { xs, yFmt: fmtMio, lines: [{ color: "--c2", values: ok.map(r => r.atRetirement ?? 0) }],
    tip: i => head(i) + tr("scen.retireTip", { money: fmtMoney(ok[i].atRetirement ?? 0) }) });
}

// ---------- Layout ----------
/** #72: Word of the class of the success rate (the engine classifies, #209): key of the text table. */
const RATE_WORD = { high: "hoch", medium: "mittel", low: "tief" };
const helpLink = (topic, text, title = "") => `<a data-action="help-topic" data-topic="${topic}"${title ? ` title="${esc(title)}"` : ""}>${text}</a>`;
/**
 * #72: Result in words above the key figures of the overview. #209: The verdict (category and values) comes from the
 * engine (`digest`); here it is only worded in the language of the user interface, with the links into the help.
 */
function verdictHtml(r, sg) {
  const d = digestOf(sg || r);
  if (!d) return "";
  const lines = [];
  if (sg) {
    const end = d.endWealth[0];
    lines.push(d.verdict === "depleted" ? tr("verdict.depleted", { depleted: ymShow(d.depleted), ageStr: ageStr(ym2i(d.depleted)) })
      : `${tr("verdict.lasts", { money: fmtMoney(realView ? end.real : end.nominal) })}${realView ? tr("verdict.real") : ""}.`);
  } else {
    const end = endM();
    lines.push(`${tr("verdict.successPre")} <b>${runShareTxt(d.successRate)}</b> (${helpLink("r-overview", tr(`verdict.rate_${RATE_WORD[d.verdict]}`), tr("verdict.enoughQuestion"))}${tr("verdict.successTail", { ymShow: ymShow(i2ym(end)), end: ageStr(end) })}`);
    if (d.depleted) lines.push(tr("verdict.worstDepleted", { ageStr: ageStr(ym2i(d.depleted)) }));
  }
  const next = d.next === "optimize"
    ? `${tr("verdict.nextOptPre")} ${helpLink("s-optimize", tr("section.optimize"))} ${tr("verdict.nextOptPost")}`
    : `${tr("verdict.nextScenPre")} ${helpLink("s-scenarios", tr("scen.title"))} ${tr("verdict.nextScenPost")}`;
  return `<div class="card verdict" id="verdict"><p>${lines.join(" ")}</p><p class="next">${next}</p></div>`;
}
function renderResults(r) {
  compareOpen = false;
  const info = `${r.elapsedMs < 1 ? r.elapsedMs.toFixed(2) : r.elapsedMs.toFixed(0)} ms`;
  if (r.error) {
    plainTitle(tr("results.notPossible")); $("#resultsInfo").textContent = ""; $("#resultsTabs").innerHTML = "";
    $("#resultsBody").innerHTML = `<div class="card errcard"><p style="margin-top:0">${esc(errText(r.error))}</p>
      <ul class="val">${r.issues.filter(i => i.severity === "error").map(i => `<li class="err" data-action="back"><span class="ic">!</span><span>${esc(msgText(i))}</span></li>`).join("")}</ul></div>`;
    return;
  }
  const tabs = [["overview", tr("results.overview")], ["charts", tr("scen.charts")]];
  if (r.batch) tabs.push(["runs", tr("results.runs")]);
  if (r.scenarios) tabs.push(["scenarios", tr("scen.title")]);
  tabs.push(["table", tr("results.yearValues")], ["params", tr("optRanges.params")]);
  if (!tabs.some(([k]) => k === resultTab)) setResultTab("overview");
  // Single run with variations: chosen step (otherwise the plan run)
  const sg = r.single ? singleOf(r) : null;
  setResultsTitle(sg ? [tr("results.single"), runInfo(sg.label), r.scenarios ? selectedVariationText() : ""].filter(Boolean).join(" · ") : tr("results.runsN", { runs: fmtInt(r.batch.summary.runs) }));
  const varied = r.batch && r.scenarios && !!variationSel;
  $("#resultsPick").innerHTML = r.single && r.scenarios ? variationPicker(r)
    : r.batch && r.scenarios && (resultTab === "runs" || resultTab === "table") ? variationPicker(r)
    : varied && resultTab !== "params" ? `<div class="card variednote"><span class="muted">${tr("results.planValuesNote", { esc: esc(selectedVariationText()) })}</span></div>` : "";
  $("#resultsInfo").textContent = sg ? tr("results.oneRun", { info }) : info;
  $("#resultsTabs").innerHTML = `<div class="seg tabs">${tabs.map(([k, t], i) => `<button class="${k === resultTab ? "on" : ""}" data-action="rtab" data-tab="${k}" title="${t} (${MOD}${i + 1})">${t}</button>`).join("")}</div>
    <div class="seg"><button class="${realView ? "" : "on"}" data-action="real" data-v="0" title="${tr("results.nominalTitle")}">${tr("results.nominal")}</button><button class="${realView ? "on" : ""}" data-action="real" data-v="1" title="${tr("results.realTitle")}">${tr("results.realLabel")}</button></div>`;
  const body = $("#resultsBody");
  const detailRun = () => sg || (r.batch && (detailsOf(r).find(([q]) => q === detailP)?.[1] || detailsOf(r)[0][1]));
  if (resultTab === "overview") {
    if (sg) {
      const res = sg;
      body.innerHTML = verdictHtml(r, res) + singleKpis(res.summary) + card(tr("runCharts.wealth"), realNote(), chartBox("ov-wealth", 300, true) + WEALTH_LEGEND) + propertyEvents(res) + card(tr("results.events"), "", eventList(res.events));
      drawRunCharts(res, "ov");
    } else {
      const b = r.batch, s = b.summary, pcts = pctsOf(b), pc = q => pcts.find(x => x.percent === q), ed = s.earliestDepletion;
      const end = q => pctEnd(b, pc(q));
      body.innerHTML = verdictHtml(r, null) + `<div class="rkpis">
        ${kpi(tr("scen.successRate"), runShareTxt(s.successRate), tr("results.lastsToEnd"), s.successRate >= 0.95 ? "good" : s.successRate < 0.8 ? "bad" : "")}
        ${kpi(shortfallLabel(tr("results.endMedian"), end(50)), fmtMio(Math.abs(end(50))), esc(percentInfo(r, 50, pc(50).label)), end(50) < 0 ? "bad" : "")}
        ${kpi(shortfallLabel(tr("results.endP5"), end(5)), fmtMio(Math.abs(end(5))), esc(percentInfo(r, 5, pc(5).label)), end(5) > 0 ? "" : "bad")}
        ${kpi(shortfallLabel(tr("results.endP1"), end(1)), fmtMio(Math.abs(end(1))), esc(percentInfo(r, 1, pc(1).label)), end(1) > 0 ? "" : "bad")}
        ${kpi(shortfallLabel(tr("fan.worstRun"), end(0)), fmtMio(Math.abs(end(0))), esc(percentInfo(r, 0, pc(0).label)), end(0) > 0 ? "" : "bad")}
        ${kpi(shortfallLabel(tr("results.endP95"), end(95)), fmtMio(Math.abs(end(95))), esc(percentInfo(r, 95, pc(95).label)), end(95) < 0 ? "bad" : "")}
        ${kpi(shortfallLabel(tr("results.endP99"), end(99)), fmtMio(Math.abs(end(99))), esc(percentInfo(r, 99, pc(99).label)), end(99) < 0 ? "bad" : "")}
        ${kpi(tr("scen.earliestDepletion"), ed ? tr("kpi.age") + ageStr(ym2i(ed[0])) : tr("results.none"), ed ? `${ymShow(ed[0])} · ${esc(msgText(ed[1]))}` : tr("results.inNoRun"), ed ? "bad" : "good")}
        ${hasProperties() ? kpi(tr("results.emergencySales"), tr("results.runsN", { runs: fmtInt(s.emergencySaleRuns) }), `${tr("results.ofRuns", { pctTxt: pctTxt(s.emergencySaleRuns / s.runs) })}${s.affordabilitySaleRuns ? tr("results.affordabilityPart", { affordabilitySaleRuns: fmtInt(s.affordabilitySaleRuns) }) : ""}`, s.emergencySaleRuns > 0 ? "bad" : "good", tr("results.emergencySalesTip")) : ""}
        ${hasProperties() && (lastRunPlan || state).realestate.neverSell ? kpi(tr("results.unaffordableRenewals"), tr("results.runsN", { runs: fmtInt(s.unaffordableRenewalRuns || 0) }), tr("results.unaffordableRenewalsSub", { pctTxt: pctTxt((s.unaffordableRenewalRuns || 0) / s.runs) }), s.unaffordableRenewalRuns > 0 ? "bad" : "good") : ""}</div>`
        + card(tr("batch.band"), tr("batch.overRuns", { realNote: realNote() }), chartBox("mc-fan", 300, true) + FAN_LEGEND)
        + card(tr("results.endByPercentile"), realNote(), `<table class="tbl num"><tr><th class="l">${tr("results.percentile")}</th><th>${tr("scen.endWealth")}</th>${hasProperties() ? `<th class="l" title="${tr("results.salesTitle")}">${tr("results.sales")}</th>` : ""}<th class="l">${tr("scen.variation")}</th></tr>
          ${pcts.map(p => `<tr><td class="l">${p.percent === 0 ? tr("fan.worstRun") : p.percent + "."}</td><td>${shortfallCell(pctEnd(b, p), fmtInt)}</td>${hasProperties() ? `<td class="l">${propertySales(batchDetails(b).find(([q]) => q === p.percent)?.[1])}</td>` : ""}<td class="l">${esc(percentInfo(r, p.percent, p.label))}</td></tr>`).join("")}</table>
          <p class="hint">${oldOrder(b) ? tr("results.oldOrder") : tr("results.realPctHint")}</p>
          ${r.scenarios ? `<p class="hint">${tr("results.variationHint")}</p>` : ""}`);
      drawBatchCharts(b);
    }
  } else if (resultTab === "charts") {
    if (sg) { body.innerHTML = runChartsHtml(sg, "rc"); drawRunCharts(sg, "rc"); }
    else { body.innerHTML = batchChartsHtml(r.batch); drawBatchCharts(r.batch); }
  } else if (resultTab === "runs") {
    const res = detailRun();
    $("#resultsPick").innerHTML = (r.scenarios ? variationPicker(r) : "") + runPicker(r, res);
    body.innerHTML = runChartsHtml(res, "dr") + propertyEvents(res) + card(tr("results.events"), "", eventList(res.events));
    drawRunCharts(res, "dr");
  } else if (resultTab === "scenarios") {
    body.innerHTML = scenarioTable(r.scenarios) + scenarioChartsHtml(r.scenarios);
    drawScenarioCharts(r.scenarios);
  } else if (resultTab === "params") {
    body.innerHTML = paramsHtml(lastRunPlan);
  } else {
    const res = detailRun();
    if (r.batch) $("#resultsPick").innerHTML = (r.scenarios ? variationPicker(r) : "") + runPicker(r, res);
    const info = r.batch ? [pName(detailP), percentInfo(r, detailP, res.label)].filter(Boolean).join(" · ") : "";
    // #108: run of the CSV export: as the title (single run) or the card (percentile) names it, with the chosen step
    const step = r.scenarios ? selectedVariationText() : "";
    yearExport = { run: res, short: sg ? tr("results.single") : pName(detailP),
      runText: (sg ? [tr("results.single"), runInfo(sg.label), step] : [tr("results.runsN", { runs: fmtInt(r.batch.summary.runs) }), info, step]).filter(Boolean).join(" · ") };
    body.innerHTML = card(tr("results.yearValues"), `${tr("results.realAmounts", { realNote: realNote(), cur: cur() })}${info ? ` · ${esc(info)}` : ""}`, yearTable(res, res.bucketRefills || []), "yearcard");
  }
  // #209: a result drawn before the engine delivered its yearly values and digest (e.g. directly after a computation)
  // is drawn again once they are there
  const shown = [sg, r.batch ? detailRun() : null, ...(r.batch?.details || []).map(([, x]) => x)].filter(Boolean);
  if (shown.some(x => !DERIVED.has(x)) || (r.batch && !DERIVED.has(r)))
    Promise.all([derive(r), deriveRuns(shown)]).then(() => { if (lastRun === r && !compareOpen) renderResults(r); });
  if (savedView) $("#resultsPick").insertAdjacentHTML("afterbegin", `<div class="card savedbar"><span>${tr("results.savedNote", { esc: esc(runDate(savedView.created)), name: esc(savedView.name) })}</span><span class="spacer"></span>
    <button class="btn small" data-action="runs-open">${tr("results.backToList")}</button><button class="btn small primary" data-action="run-restore" title="${tr("results.adoptPlanTitle")}">${tr("results.adoptPlan")}</button></div>`);
}
/**
 * Parameters of a plan as sections [title, [[label, value], …]], structured like the editor sections.
 * Person names are intentionally missing (only the birth month), technical values only as far as they make the result reproducible.
 * `full` (#123, comparison of the plans): additionally the remaining inputs of the editor (affordability, inflation of the
 * properties, end of the mortgage, rest of pillar 3a, property gains tax by holding period).
 */
function paramSections(plan, full = false) {
  const c = plan.project?.currency || "";
  const money = v => v == null ? "–" : `${fmtInt(v)} ${c}`, moneyYear = v => money(v == null ? v : v * 12), pc = v => v == null ? "–" : `${fmtPct(v)} %`, num = v => v == null ? "–" : String(v);
  const yn = v => v ? tr("common.yes") : tr("common.no");
  const msName = id => msLabel(plan.milestones?.find(m => m.id === id));
  const at = r => isYM(r) ? ymShow(r) : (msName(r) ?? String(r ?? "–"));
  const ser = (v, f) => !v || typeof v !== "object" ? (v == null ? "–" : f(v))
    : v.mode === "const" ? f(v.value) : isNewForm(v) ? formName(v.mode) : isCurve(v) ? tr("params.curve", { input: stateName(v.input) })
    : (v.rows || []).map(r => tr("params.fromValue", { from: at(r.from), value: f(r.value) })).join("; ") || "–";
  const table = rows => (rows || []).map(([x, r]) => tr("params.fromValue", { from: fmtInt(x), value: `${fmtPct(r)} %` })).join("; ") || "–";
  const out = [];
  const persons = plan.household?.persons || [];
  out.push([tr("params.household"), [[tr("general.currency"), c], ...persons.map((p, i) => [tr("params.personBirth", { v: i + 1 }), ymShow(p.birth)]),
    [tr("params.married"), yn(plan.household?.married)], ...(persons.length > 1 && plan.household?.married ? [[tr("general.ahvCap"), money(plan.household.ahvCoupleCap)]] : [])]]);
  out.push([tr("section.milestones"), (plan.milestones || []).map((m, i) => [msLabel(m) || tr("params.milestoneUnnamed", { n: i + 1 }), m.kind === "date" ? ymShow(m.date) : tr("params.ageOfPerson", { years: m.years, max: Math.max(1, persons.findIndex(p => p.id === m.person) + 1) })])]);
  const pens = (pre, o, ahv) => [
    [tr("params.pkCapital", { pre }), money(o.pk?.capital)], [tr("params.pkFrom", { pre }), at(o.pk?.at)], [tr("params.lumpsum", { pre }), pc(o.pk?.lumpsum)],
    [tr("params.conversion", { pre }), pc(o.pk?.conversion)], [tr("params.pkContribution", { pre }), ser(o.pk?.contribution, money)], [tr("params.pkInterest", { pre }), ser(o.pk?.interest, pc)],
    [tr("params.ahvMonth", { pre }), money(ahv?.monthly)], [tr("params.ahvFrom", { pre }), at(ahv?.at)], [tr("params.ahvIndexed", { pre }), yn(indexedOf(plan, ahv?.indexed))]];
  const part = plan.partner;
  out.push([tr("section.pension"), [...pens(part ? tr("params.person1") : "", plan.pension || {}, plan.pension?.ahv),
    ...(part ? pens(tr("params.person2"), part, part.ahv) : [])]]);
  // #306/AK4: the exceptions «nominal, ohne Teuerung»
  out.push([tr("infl.expert"), [[tr("infl.paramsExceptions"), inflationExceptions(plan).join(", ") || tr("infl.none")],
    [tr("infl.realWage"), pc(plan.returns?.realWageGrowth ?? 0.005)]]]);
  out.push([tr("params.flows"), [[tr("params.incomeYear"), ser(plan.flows?.income, moneyYear)], ...(part ? [[tr("params.income2Year"), ser(part.income, moneyYear)]] : []),
    [tr("params.spendingMonth"), ser(plan.flows?.spending, money)],
    ...(plan.flows?.extras || []).map(e => [tr("params.oneOff", { date: ymShow(e.date), v: e.label ? " " + e.label : "" }), money(e.amount)])]]);
  const w = plan.wealth || {};
  out.push([tr("params.wealth"), [[tr("wealth.stocks"), money(w.stocks)], [tr("wealth.bonds"), money(w.bonds)], [tr("wealth.cash"), money(w.cash)],
    [tr("sweep.stockShare"), ser(w.stockShare, pc)]]]);
  const r = plan.returns || {}, f = r.fixed || {};
  const src = r.source;
  const rrows = [[tr("params.source"), sourceName(src)]];
  if (src === "fixed") rrows.push([tr("params.stocksYear"), pc(f.stocks)], [tr("params.bondsYear"), pc(f.bonds)], [tr("params.inflationYear"), pc(f.inflation)], ["SARON", pc(f.saron)]);
  else {
    if (r.series && src !== "parametric") rrows.push([tr("params.series"), seriesShort(r.series)]);
    else if (r.strategy && src !== "parametric") {
      const name = (list, k) => list.find(x => x[0] === k)?.[1] ?? k, st = r.strategy, wt = st.weights || {};
      rrows.push([tr("params.stocksStrategy"), name(STOCK_INDICES, st.stocks)], [tr("params.bondsStrategy"), name(BOND_INDICES, st.bonds)]);
      if (st.stocks === "worldCustom") rrows.push([tr("computed.weights"), tr("params.weightsText", { ch: pc(wt.ch), usa: pc(wt.usa), eu: pc(wt.eu), apac: pc(wt.apac) })]);
    }
    if (src === "historical") rrows.push([tr("sweep.histStart"), ymShow(r.startDate)]);
    if (src === "bootstrap") rrows.push([tr("params.paths"), num(r.bootstrap?.paths)], [tr("params.blockLength"), num(r.bootstrap?.block)], [tr("returns.seed"), num(r.bootstrap?.seed)]);
    if (src === "parametric") { const q = r.parametric || {};
      rrows.push([tr("params.paths"), num(q.paths)], [tr("optRanges.params"), q.auto ? tr("params.suggestedValues") : tr("params.ownValues")], [tr("params.expectedReturn"), pc(q.mu)], [tr("optimize.volatility"), pc(q.sigma)], [tr("params.dof"), num(q.df)], [tr("returns.jumps"), num(q.jumpLambda)], [tr("params.jumpMean"), pc(q.jumpMu)], [tr("params.jumpSpread"), pc(q.jumpSigma)], [tr("returns.seed"), num(q.seed)]);
      if (r.strategy) { const st = r.strategy, name = (list, k) => list.find(x => x[0] === k)?.[1] ?? k;
        rrows.push([tr("params.stocksStrategy"), name(STOCK_INDICES, st.stocks)], [tr("returns.bondsInfl"), tr("params.randomCorrelated", { bondIndices: name(BOND_INDICES, st.bonds) })]); }
      else if (r.series) rrows.push([tr("params.series"), seriesShort(r.series)]); // #503
      else rrows.push([tr("params.bondsYear"), pc(f.bonds)], [tr("params.inflationYear"), pc(f.inflation)]); }
    if (r.extrapolation) rrows.push([tr("returns.extrapolationTitle"), `${r.extrapolation.method ?? "–"}${r.extrapolation.range ? ` (${r.extrapolation.range} ${tr("unit.yearsShort")})` : ""}`]);
  }
  out.push([tr("params.sourceSeries"), rrows]);
  out.push([tr("section.withdrawal"), [[tr("optResult.strategy"), stratName(stratKey(plan.withdrawal))], ...stratParams(plan)]]);
  const props = plan.realestate?.properties || [];
  const STATUS = { owned: tr("params.owned"), planned: tr("params.planned"), rent: tr("params.rent") };
  out.push([tr("section.realestate"), [[tr("params.emergencyBelow"), ser(plan.realestate?.emergencyMonths, num)], ...props.flatMap(p => {
    const nm = p.name || tr("params.property");
    return [[tr("params.status", { nm }), STATUS[p.status] || p.status], ...(p.price != null ? [[tr("params.price", { nm }), money(p.price)]] : []), ...(p.worth != null ? [[tr("params.marketValue", { nm }), money(p.worth)]] : []),
      // #229: tax value (not for rentals)
      ...(p.taxValue && p.status !== "rent" ? [[tr("params.taxValue", { nm }), p.taxValue.kind === "rate" ? tr("params.taxValueRate", { pc: pc(p.taxValue.value) }) : money(p.taxValue.value)]] : []),
      // #273: the default tax value
      ...(!p.taxValue && p.status !== "rent" && plan.realestate?.defaultTaxValue ? [[tr("params.taxValue", { nm }), tr("params.taxValueDefault", { pc: taxValueDefaultPc() })]] : []),
      ...(p.buy ? [[tr("params.buy", { nm }), at(p.buy)]] : []), ...(p.sell ? [[tr("params.sell", { nm }), at(p.sell)]] : []),
      ...(p.fixCosts != null ? [[tr("params.costsMonth", { nm }), money(p.fixCosts)]] : []), ...(p.rent != null ? [[tr("params.rentMonth", { nm }), money(p.rent)]] : []),
      ...(p.mortgage?.tranches || []).map(t => [`${nm}: ${t.name || tr("mortgage.tranche")}`, `${money(t.amount)}${t.start ? ` ${tr("common.fromDate", { date: ymShow(t.start) })}` : ""}; ${(t.periods || []).map(d => tr("params.periodText", { v: d.type === "saron" ? "SARON" : d.type === "market" ? tr("mortgage.market") : tr("mortgage.fixedLower"), term: num(d.term), rate: pc(d.rate), margin: pc(d.margin), amort: money(d.amort), v2: d.amortMode === "indirect" ? tr("mortgage.indirect") : tr("mortgage.direct") })).join(" → ")}`]),
    ];
  })]]);
  out.push([tr("section.pillar3a"), (plan.pillar3a || []).flatMap(a => {
    const nm = (plan.household?.persons || []).find(q => q.id === a.person)?.name || a.person;
    return [[tr("params.pillar3aText", { nm }), `${money(a.balance)}, ${pc(a.rate)}, ${money(a.contribution ?? 0)}`],
      ...(a.tranches?.enabled ? [[tr("params.tranches", { nm }), tr("params.tranchesText", { fromAge: a.tranches.fromAge, count: a.tranches.count })]] : []),
      // #301: with tranches only the early withdrawals (home ownership, mortgage) can still apply
      ...(a.payouts || []).filter(x => !a.tranches?.enabled || x.use === "home" || x.use === "repay").map(x => [`${tr("params.payout", { nm })} ${x.kind === "age" ? tr("params.atYears", { years: x.years }) : ymShow(x.date)}`, `${x.amount != null ? money(x.amount) : tr("params.wholeBalance")} (${x.use === "repay" ? tr("mortgage.title") : x.use === "home" ? tr("pillar3a.homeEarly") : tr("params.wealthShort")})`])];
  })]);
  const t = plan.taxes || {}, g = t.propertyGain;
  // #63/AK10: mode and place of residence with the name of the municipality instead of the own tables
  // #64: the lump-sum tax by the place of residence with the rule of the canton
  // #151/AK7: one line per place of residence («Wohnort ab …»), the lump-sum rule of each canton once
  const places = locRows(plan), cantons = [...new Set(places.map(r => r.loc.canton).filter(Boolean))];
  const lumpsum = isLocation(plan) ? (cantons.length ? cantons.map(c => tr("params.lumpsumLocation", { rule: (cantons.length > 1 ? `${c}: ` : "") + tr(`capitalRule.${c}`) })).join("; ") : tr("taxes.modeLocation")) : table(t.capital);
  const incomeWealth = isLocation(plan) ? [[tr("params.taxMode"), tr("taxes.modeLocation")], ...places.map(r => [r.from == null ? tr("taxes.location") : tr("params.locationFrom", { when: at(r.from) }), locationText(r.loc)])]
    : [[tr("params.taxMode"), tr("taxes.modeOwn")], [tr("taxes.incomeTax"), table(t.income)], [tr("taxes.wealthTax"), table(t.wealth)]];
  // #149: taxable yield of the wealth (stocks / bonds)
  const yieldText = tr("params.investmentYieldValue", { stocks: pc(t.investmentYield?.stocks ?? 0), bonds: pc(t.investmentYield?.bonds ?? 0) });
  // #274/AK7: deductions from income taken over from the tax bill
  const bill = (t.deductions ?? []).find(r => r.taxBill)?.taxBill;
  out.push([tr("params.taxAssumptions"), [[tr("params.multiplier"), num(t.multiplier)], [tr("params.taxIndexed"), yn(indexedOf(plan, t.indexed))], ...incomeWealth, ...(bill ? [[tr("taxBill.params"), tr("taxBill.origin", { year: bill })]] : []), [tr("params.investmentYield"), yieldText], [tr("taxes.lumpsumTax"), lumpsum],
    // #65: in the mode «Wohnort» without own rules the rule of the canton of each property
    [tr("gain.title"), !gainOwn(plan) ? tr("params.gainCanton") : g ? `${g.model === "aargau" ? tr("params.modelAg") : tr("params.steps")}${tr("params.reduction", { pc: pc(g.reduction ?? 0) })}${g.exemptBelow ? tr("params.exemptBelow", { exemptBelow: money(g.exemptBelow) }) : ""}` : tr("results.none")]]]);
  out.push([tr("scen.variations"), (plan.scenarios?.sweeps || []).length ? plan.scenarios.sweeps.map(sw => [sweepLabel(sw.param), tr("params.rangeStep", { v: SWEEP_SHOW[sweepType(sw.param)]?.(sw.from) ?? sw.from, v2: SWEEP_SHOW[sweepType(sw.param)]?.(sw.to) ?? sw.to, step: sw.step })]) : [[tr("scen.variations"), tr("results.none")]]]);
  if (full) {
    const add = (title, rows) => { const sec = out.find(x => x[0] === title); if (sec) sec[1].push(...rows); else if (rows.length) out.push([title, rows]); };
    const a = plan.realestate?.affordability || affordability(); // #233: values of the calculation, otherwise the settings
    add(tr("section.realestate"), [[tr("params.affIncome"), pc(a.sustainability)], [tr("params.affRate"), pc(a.imputedRate)],
      [tr("params.affCosts"), pc(a.fixCosts)], [tr("params.affLtv"), pc(a.maxLoanToValue)],
      ...props.flatMap(p => { const nm = p.name || tr("params.property"); return [
        ...(p.status === "owned" ? [[tr("params.buyDate", { nm }), ymShow(p.bought)]] : []),
        ...(!gainOwn(plan) && p.status !== "rent" ? [[tr("params.gainCantonOf", { nm }), p.canton || cantons.join(" → ") || "–"]] : []),
        ...(p.status === "rent" ? [[tr("params.rentFrom", { nm }), at(p.from)], [tr("params.rentIndexed", { nm }), tr(`infl.rentParam.${rentInflation(plan, p)}`)]]
          : [[tr("params.valueIndexed", { nm }), yn(indexedOf(plan, p.inflationValue, p.inflation))], [tr("params.costsIndexed", { nm }), yn(indexedOf(plan, p.inflationFixCosts, p.inflation))]]),
        ...(p.mortgage?.tranches || []).map(t => [`${nm}: ${t.name || tr("mortgage.tranche")}${tr("params.afterLast")}`, t.after === "repay" ? tr("mortgage.repay") : tr("params.extendLower")])]; })]);
    add(tr("section.pillar3a"), (plan.pillar3a || []).map(x => [tr("params.restAtEnd", { v: (plan.household?.persons || []).find(q => q.id === x.person)?.name || x.person }), x.use === "repay" ? tr("mortgage.title") : tr("params.wealthShort")]));
    // Time-dependent values of the strategy as a list instead of «zeitabhängig», so that differences are visible
    const ws = plan.wealth || {}, strat = out.find(x => x[0] === tr("section.withdrawal"));
    if (strat) strat[1] = strat[1].map(([k, v]) => k === tr("withdrawal.reserve") ? [k, ser(ws.reserveMonths, x => tr("params.months", { x }))] : k.startsWith(tr("sweep.stockShare")) ? [k, ser(ws.stockShare, pc)] : [k, v]);
    if (g && gainOwn(plan)) add(tr("params.taxAssumptions"), [[tr("params.gainMultiplier"), yn(g.useMultiplier)],
      ...(g.durationRates?.length ? [[tr("params.gainHolding"), g.durationRates.map(([y, r]) => tr("params.holdingRate", { y, rate: fmtPct(r) })).join("; ")]] : [])]);
  }
  return out;
}
/** Tab «Parameter»: read-only summary of the plan in the state of the run. */
function paramsHtml(plan) {
  if (!plan) return card(tr("optRanges.params"), "", `<p style="margin:0">${tr("params.notAvailable")}</p>`);
  return `<p class="hint" style="margin:0 0 10px">${tr("params.snapshotHint")}</p>`
    + paramSections(plan).map(([title, rows]) => card(title, "", `<table class="tbl params">${rows.map(([k, v]) => `<tr><td class="l">${esc(k)}</td><td class="l">${esc(v)}</td></tr>`).join("")}</table>`)).join("");
}
/** #408/AK2: Line of the run picker with the end wealth; a negative one as uncovered shortfall. */
const runPickerInfo = (info, end) => end < 0 ? tr("runPicker.infoShortfall", { info: esc(info), endTotal: fmtMoney(-end) }) : tr("runPicker.info", { info: esc(info), endTotal: fmtMoney(end) });
/** Selection of the run (percentile) together with the values of the variations; sits above the scrolling area. */
function runPicker(r, res) {
  const info = [pName(detailP), percentInfo(r, detailP, res.label)].filter(Boolean).join(" · ");
  return card(tr("runPicker.title"), "", `<div class="seg">${detailsOf(r).map(([p]) => `<button class="${p === detailP ? "on" : ""}" data-action="detail" data-p="${p}">${pName(p)}</button>`).join("")}</div>
    ${batchRuns()?.off?.length ? `<p class="hint" style="color:var(--warn,#b45309)">${tr("runPicker.deviates", { batchRuns: batchRuns().off.map(pName).join(", ") })}</p>` : ""}
    <p class="computed" style="margin-bottom:0">${runPickerInfo(info, realView ? res.summary.endTotalReal : res.summary.endTotal)}${res.summary.depleted ? ` · ${tr("runPicker.depleted", { atAge: atAge(res.summary.depleted) })}` : ""}</p>`);
}
function showDetail(p) { detailP = p; bucketOpen.clear(); if (lastRun) renderResults(lastRun); }
