// VivaPlan user interface: section «Optimierung», duration estimate and progress of calculations (#318; order of loading in index.html).
"use strict";

// ---------- Settings of the optimization ----------
let OPT_STRATS;
onLanguage(() => OPT_STRATS = [["standard", tr("strat.standard")], ["three_buckets", tr("strat.bucketsShort")], ["three_buckets_guardrails", tr("opt.bucketsGuardrails")], ["guardrails", tr("strat.guardrails")], ["fixed_rate", tr("strat.fixedRateShort")], ["vpw", "VPW"], ["endowment", tr("strat.endowmentShort")]]);
const OPT_DEFAULT = { goal: "consumption", minConsumption: 90, maxRuin: 5, ruinAge: "", weightMedian: 50, volWeight: 1, maxVol: "", paths: 5000, checkPaths: 10000, samples: 30, strategies: OPT_STRATS.map(x => x[0]).filter(k => k !== "three_buckets_guardrails"), ranges: {}, property: "planned" };
let optCfg = { ...OPT_DEFAULT };
let lastOpt = null, optBusy = false, optError = null;
// The settings are stored in the plan (`optimization`, shares as decimals) and are saved with it.
function optFromPlan() {
  const o = state.optimization; if (!o) return { ...OPT_DEFAULT };
  const d = OPT_DEFAULT;
  return { goal: o.goal ?? d.goal, minConsumption: optRound((o.minConsumption ?? 0.9) * 100), maxRuin: optRound((o.maxRuin ?? 0.05) * 100), ruinAge: o.ruinAge ?? "", weightMedian: optRound((o.weightMedian ?? 0.5) * 100), volWeight: o.volWeight ?? 1,
    maxVol: o.maxVol == null ? "" : optRound(o.maxVol * 100), paths: o.paths || d.paths, checkPaths: o.checkPaths || d.checkPaths, samples: o.samples ?? d.samples,
    strategies: o.strategies?.length ? o.strategies : d.strategies.slice(), ranges: JSON.parse(JSON.stringify(o.ranges ?? {})), property: o.property ?? d.property };
}
function optToPlan(c) {
  return { ...(c.goal && c.goal !== "consumption" ? { goal: c.goal } : {}), ...(c.minConsumption !== 90 ? { minConsumption: optRound(optNum(c.minConsumption, 90) / 100) } : {}),
    maxRuin: optRound(c.maxRuin / 100), ruinAge: c.ruinAge === "" ? null : optNum(c.ruinAge, null), weightMedian: optRound(clamp(c.weightMedian / 100, 0, 1)), volWeight: c.volWeight,
    maxVol: c.maxVol === "" ? null : optRound(optNum(c.maxVol, 0) / 100), paths: c.paths, checkPaths: c.checkPaths, samples: c.samples, strategies: c.strategies,
    ...(Object.keys(c.ranges ?? {}).length ? { ranges: c.ranges } : {}), ...(c.property && c.property !== "planned" ? { property: c.property } : {}) };
}
/** Copy with sorted object keys: the same plan gives the same text after saving and opening (#201). */
const sortedKeys = v => Array.isArray(v) ? v.map(sortedKeys) : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map(k => [k, sortedKeys(v[k])])) : v;
/** Key of the plan without the optimization settings: they do not change the result of an earlier optimization. */
// limits come from the settings, not the plan; #233: the affordability from the settings counts (as in the plan before)
const optKey = () => JSON.stringify(sortedKeys({ ...state, optimization: undefined, limits: undefined, realestate: { ...state.realestate, affordability: affordability() } }));
/** `quiet` (#474): starting an optimization stores its settings in the plan without marking the file as changed. */
function saveOptCfg(quiet = false) {
  const next = optToPlan(readOptCfg());
  if (JSON.stringify(next) === JSON.stringify(state.optimization)) return;
  if (quiet) History.quiet(o => { o.optimization = next; });
  else { state.optimization = next; markDirty(); }
}
document.addEventListener("change", e => {
  if (e.target?.id && /^opt(S)?-/.test(e.target.id) && e.target.closest("#main")) saveOptCfg();
  if (e.target?.id === "opt-goal") renderSection();
});
document.addEventListener("input", e => { if (e.target?.id && /^opt-/.test(e.target.id) && e.target.closest("#main")) updateEstimates(); });
document.addEventListener("change", e => { if (e.target?.id && /^optS-/.test(e.target.id) && e.target.closest("#main")) updateEstimates(); });

// ---------- Progress and cancelling of running calculations ----------
let job = null;
/** Id of the next calculation; starts from the time so that after a reload it does not coincide with an old one. */
let jobSeq = Date.now();
/** HTML of the progress display; `jobTick` fills it during the calculation. */
const jobCard = (title, note = "") => `<div class="card job"><h3 style="margin:0">${title}</h3><progress id="jobBar" max="1000" value="0"></progress>
  <div class="row"><span class="hint" id="jobTxt" style="margin:0">${tr("job.starting")}</span><button class="btn small" data-action="job-cancel" id="jobCancel">${tr("job.cancel")}</button></div>${note ? `<p class="hint" style="margin:0">${note}</p>` : ""}</div>`;
async function jobTick() {
  if (!job) return;
  let p; try { p = await Engine.call("progress_get", { jobId: job.id }); } catch { return; }
  const bar = document.getElementById("jobBar"), txt = document.getElementById("jobTxt");
  if (!job || !bar || !txt) return;
  const frac = p.total > 0 ? Math.min(0.99, p.done / p.total) : 0, el = (performance.now() - job.t0) / 1000;
  bar.value = Math.round(frac * 1000);
  txt.textContent = p.cancelled ? tr("job.cancelling") : tr("job.elapsed", { pct: Math.round(frac * 100), elapsed: fmtShort(el) }) + (frac > 0.05 && el > 2 ? ` ${tr("job.remaining", { short: fmtShort(el / frac - el) })}` : "");
}
/** Runs `fn` and shows the progress meanwhile; returns `undefined` if it was cancelled. */
async function withJob(fn) {
  job = { t0: performance.now(), id: ++jobSeq };
  job.timer = setInterval(jobTick, 250); document.documentElement.dataset.job = "on";
  try { return await fn(); } finally { clearInterval(job.timer); job = null; document.documentElement.dataset.job = "off"; }
}
const isCancelled = e => e?.code === "cancelled"; // #171: by the code of the message
const jobCancel = async () => {
  const b = document.getElementById("jobCancel"); if (b) b.disabled = true;
  try { await Engine.call("cancel_job", { jobId: job?.id }); } catch (e) { toast(errText(e)); }
};

// ---------- Duration estimate ----------
// We measure the time of one run of this plan on this computer (command bench_plan). From it we extrapolate the runs
// that scenarios and optimization need. The search steps per strategy come from measurements with 30 starting points.
const OPT_SEARCH_EVALS = { standard: 22, fixed_rate: 14, three_buckets: 46, three_buckets_guardrails: 110, endowment: 40, vpw: 74, guardrails: 90 };
// `off`: test access #nobench (#111). Without a measurement the app shows «Dauer wird geschätzt…» and calculates without asking.
const bench = { key: "", us: null, gen: 0, fixedPaths: null, cores: 0, busy: false, error: null, off: false };
const benchKey = () => JSON.stringify({ ...state, optimization: undefined, scenarios: undefined });
/** The paths of the search are generated once and then only calculated per candidate; the check paths are created anew for every evaluation. */
/** Evaluations per strategy; with fewer varied parameters there are fewer search steps. */
function optEvals(k, c) {
  const s = optCat.data?.find(x => x.key === k), search = OPT_SEARCH_EVALS[k] ?? 60;
  if (!s) return c.samples + 2 + search;
  const varied = s.params.filter(d => !(c.ranges?.[k]?.[d.key]?.fixed ?? d.fixed)).length, usual = Math.max(1, s.params.filter(d => !d.fixed).length);
  return varied === 0 ? 1 : c.samples + 2 + search * varied / usual;
}
function optSeconds(c) {
  const sec = optSecondsFor(bench, c, c.strategies.reduce((a, k) => a + optEvals(k, c), 0));
  // #498: in the web version every search uses only one worker
  return sec * (Engine.web?.searchFactor(c.strategies.length * (c.property === "both" ? 2 : 1)) ?? 1);
}
/** Estimated computing time from which a warning icon appears in the card «Umfang» (the question before the start has its own limit). */
const SLOW_RUN_SECONDS = 90;
function scenSeconds() {
  const sw = state.scenarios.sweeps, per = bench.fixedPaths ?? runsPerScenario(), combos = sw.map(sweepCount).reduce((a, b) => a * b, 1);
  return { runs: (sw.length ? combos : 1) * per, sec: (sw.length ? combos : 1) * per * bench.us / 1e6 };
}
function updateEstimates() {
  const o = document.getElementById("est-opt"), sc = document.getElementById("est-scen");
  const er = document.getElementById("est-run");
  if (er) { const { sec } = bench.us == null ? { sec: null } : scenSeconds(); er.textContent = sec == null ? "" : sec < 1 ? tr("estimate.underOne") : tr("estimate.approx", { sec: fmtShort(sec) }); }
  const wait = bench.error ? tr("estimate.notPossible", { error: esc(bench.error) }) : bench.us == null ? tr("estimate.running") : null;
  if (o) {
    const c = document.getElementById("opt-maxRuin") ? readOptCfg() : optFromPlan();
    o.innerHTML = wait ?? (c.strategies.length && c.paths > 0 && c.checkPaths > 0
      ? tr("estimate.optimization", { estimate: fmtEstimate(optSeconds(c)) }) : "");
  }
  const ew = document.getElementById("est-warn");
  if (ew) {
    const sec = bench.us == null ? null : scenSeconds().sec, slow = sec != null && sec > SLOW_RUN_SECONDS;
    ew.innerHTML = slow ? "⚠" : "";
    ew.title = slow ? tr("estimate.slowRun", { sec: fmtShort(sec), slowRunSeconds: SLOW_RUN_SECONDS }) : "";
    ew.setAttribute("role", slow ? "img" : "presentation"); ew.setAttribute("aria-label", ew.title);
  }
  if (sc) {
    const { runs, sec } = scenSeconds(), plain = !state.scenarios.sweeps.length;
    sc.innerHTML = wait ?? `${tr("estimate.title")} ${plain ? tr("estimate.simulation") : tr("estimate.scenarios")}: ${fmtEstimate(sec, [0.7, 1.5])}${plain ? "" : tr("estimate.runs", { runs: fmtInt(runs) })}.`;
  }
}
async function ensureBench() {
  const key = benchKey();
  if (bench.off || job || bench.busy || (bench.key === key && (bench.us != null || bench.error))) return;
  bench.busy = true;
  try {
    const r = await Engine.call("bench_plan", { plan: state, path: currentPath });
    Object.assign(bench, { key, us: r.usPerRun, gen: r.usGenerate, fixedPaths: r.fixedPaths, cores: r.cores, error: null });
  } catch (e) { Object.assign(bench, { key, us: null, error: errText(e) }); }
  bench.busy = false;
  updateEstimates();
  if (benchKey() !== bench.key) scheduleBench();
}
/** The measurement runs shortly after the last change so that it does not start constantly while typing. */
function scheduleBench() { if (bench.off) return; clearTimeout(scheduleBench.t); scheduleBench.t = setTimeout(ensureBench, 800); }
function optInput(id, label, unit, hint = "") {
  return `<label class="field"><span>${label}</span><div class="inp"><input class="num" id="opt-${id}" value="${esc(optCfg[id])}">${unit ? `<span class="unit">${unit}</span>` : ""}</div>${hint ? `<span class="computed">${hint}</span>` : ""}</label>`;
}
// ---------- Parameters of the strategies: fixed or varied within a range ----------
// The catalog (command opt_params) lists per strategy the parameters with unit, default range and value of the plan.
const optCat = { key: "", data: null, busy: false };
const optCatKey = () => JSON.stringify([state.withdrawal, state.wealth.stockShare, state.wealth.reserveMonths]);
async function ensureOptCatalog() {
  const key = optCatKey();
  if (optCat.busy || (optCat.key === key && optCat.data)) return;
  optCat.busy = true;
  try { optCat.data = await Engine.call("opt_params", { plan: state }); optCat.key = key; } catch (e) { noteError(errText(e)); }
  optCat.busy = false;
  if (current === "optimize" && !optBusy) renderSection();
  else updateEstimates();
}
const rangeOf = (s, d) => {
  const r = optCfg.ranges?.[s]?.[d.key] ?? {};
  return { fixed: r.fixed ?? d.fixed, lo: r.lo ?? d.lo, hi: r.hi ?? d.hi };
};
const rangeShow = (d, v) => d.percent ? optRound(v * 100) : v;
const rangeUnit = d => msgText(d.unit);
const variedParams = s => s.params.filter(d => !rangeOf(s.key, d).fixed);
function optRangesHtml() {
  if (!optCat.data) return `<p class="hint">${tr("optRanges.loading")}</p>`;
  return optCat.data.map(s => {
    const n = variedParams(s).length, sel = optCfg.strategies.includes(s.key);
    const rows = s.params.map(d => {
      const r = rangeOf(s.key, d), id = `optR-${s.key}-${d.key}`, off = r.fixed ? "disabled" : "";
      return `<tr><td>${esc(msgText(d.label))}</td><td class="r">${d.current == null ? "–" : `${fmtNum(rangeShow(d, d.current))} ${rangeUnit(d)}`}</td>
        <td><label class="check"><input type="checkbox" id="${id}-var" ${r.fixed ? "" : "checked"}> ${tr("optRanges.vary")}</label></td>
        <td style="white-space:nowrap">${tr("optRanges.from")} <input class="num" id="${id}-lo" value="${rangeShow(d, r.lo)}" ${off} style="width:68px"> ${tr("optRanges.to")} <input class="num" id="${id}-hi" value="${rangeShow(d, r.hi)}" ${off} style="width:68px"> ${rangeUnit(d)}</td></tr>`;
    }).join("");
    return `<details class="optrange" ${sel ? "" : "style=\"opacity:.7\""}><summary><b>${esc(msgText(s.name))}</b> <span class="computed">${n === 0 ? tr("optRanges.allFixed") : tr("optRanges.varied", { n, length: s.params.length })}${sel ? "" : tr("optRanges.notChosen")}</span></summary>
      <table class="tbl"><tr><th>${tr("optRanges.params")}</th><th class="r">${tr("optRanges.inPlan")}</th><th></th><th>${tr("optRanges.range")}</th></tr>${rows}</table>
      <div style="margin:6px 0 10px"><button class="btn small" data-action="opt-range-reset" data-s="${s.key}">${tr("optRanges.defaults")}</button></div></details>`;
  }).join("");
}
function onRangeInput(e) {
  const m = /^optR-([a-z_]+)-([A-Za-z]+)-(var|lo|hi)$/.exec(e.target.id || ""); if (!m || !optCat.data) return;
  const [, sk, pk, what] = m, d = optCat.data.find(s => s.key === sk)?.params.find(p => p.key === pk); if (!d) return;
  const cur = optCfg.ranges?.[sk]?.[pk] ?? {}, id = `optR-${sk}-${pk}`;
  const next = { ...cur };
  if (what === "var") { next.fixed = !e.target.checked; for (const x of ["lo", "hi"]) document.getElementById(`${id}-${x}`).disabled = next.fixed; }
  else {
    const v = optNum(e.target.value, NaN); if (!Number.isFinite(v)) return;
    next[what] = d.percent ? optRound(v / 100) : v;
  }
  optCfg.ranges = { ...(optCfg.ranges ?? {}), [sk]: { ...(optCfg.ranges?.[sk] ?? {}), [pk]: next } };
  saveOptCfg(); updateEstimates();
  const s = optCat.data.find(x => x.key === sk), sum = e.target.closest("details")?.querySelector("summary .computed");
  if (sum) { const n = variedParams(s).length; sum.textContent = (n === 0 ? tr("optRanges.allFixed") : tr("optRanges.varied", { n, length: s.params.length })) + (optCfg.strategies.includes(sk) ? "" : tr("optRanges.notChosen")); }
}
document.addEventListener("change", e => { if (/^optR-/.test(e.target.id || "") && e.target.closest("#main")) onRangeInput(e); });
// ---------- Results of the optimization ----------
/** Value of an optimization parameter as text (percent or number). */
const optVal = ([, , v, pc]) => pc ? fmtNum(v * 100, 1) + " %" : fmtNum(v, 1);
const optParam = p => `${esc(msgText(p[1]))} ${optVal(p)}`;
/** #197: Nominal end wealth at these percentiles (#396: from the engine, `END_PERCENTS`, see setDefaults). */
let OPT_END_P = [];
const optEndCells = m => OPT_END_P.map((p, i) => `<td class="r">${m.endTotal ? shortfallCell(m.endTotal[i], fmtInt) : "–"}</td>`).join("");
/** #205: From this share of months at the floor the hint appears (#396: from the engine, `FLOOR_HINT_SHARE`). */
let OPT_FLOOR_HINT = Infinity;
/** #205: Share of the months from retirement at the floor; «–» without a floor and in results saved before #205. */
const optFloorCell = m => `<td class="r optfloor">${m.floorShare == null ? "–" : pctTxt(m.floorShare)}</td>`;
const optFloorHint = m => m.floorShare >= OPT_FLOOR_HINT ? `<br><small class="optfloorhint" style="color:var(--warn)">${tr("optResult.floorHint")}</small>` : "";
const optFloorHead = () => `<th class="r" title="${tr("optResult.floorTitle")}">${tr("optResult.floor")}</th>`;
/** Two header rows: the columns `cols` (cells) span both, the end wealth gets a group heading over its percentiles. */
const optHead = cols => `<thead><tr>${cols.replace(/<th/g, '<th rowspan="2"')}<th colspan="5" class="optendh" title="${tr("optResult.endTitle")}"><span>${tr("optResult.endWealth")}</span></th></tr>
  <tr>${OPT_END_P.map(p => `<th class="r">${p} %</th>`).join("")}</tr></thead>`;
/** Name of a result row; with the property setting «both» or «never sell» also the variant (#197). */
const optName = (r, x) => msgText(x.strategy) + (r.property && r.property !== "planned" ? ` · ${x.neverSell ? tr("optResult.neverSell") : tr("optResult.asPlanned")}` : "");
/** Parameters of a result: after an optimization the found ones (and the fixed ones), in a comparison the plan's values. */
const optParamsHtml = (r, x) => r.compare ? `<small>${x.fixed.map(optParam).join(", ")}</small>`
  : `<small>${x.params.map(optParam).join(", ")}</small>${x.fixed?.length ? `<br><small class="computed">fix: ${x.fixed.map(optParam).join(", ")}</small>` : ""}`;
/** #200: One group per result: the metrics row and below it a sub-row over the full table width
 * (parameters, button «In Planung übernehmen»); the group keeps both together visibly. */
const optGroup = (cells, span, sub, cls = "") => `<tbody class="optgrp ${cls}"><tr class="optmain">${cells}</tr><tr class="optsub"><td colspan="${span}">${sub}</td></tr></tbody>`;
/** Content of the sub-row of a strategy: parameters left, notice and button right. */
const optSub = (r, x, i, violated) => `<div class="optsubin"><div>${optParamsHtml(r, x)}${optFloorHint(x.validated)}</div><div class="optact">${x.feasible ? "" : `<span style="color:var(--err)">${violated}</span> `}<button class="btn small" data-action="opt-apply" data-i="${i}">${tr("optResult.adopt")}</button></div></div>`;
/** #487/AK1: Why a strategy misses the constraints (as `Metrics::violation` in the engine), with value and limit. */
function optWhy(m, q) {
  const out = [];
  if (m.ruin > q.maxRuin) out.push(tr("optResult.whyRuin", { v: runShareTxt(m.ruin), max: pctTxt(q.maxRuin) }));
  if (q.goal === "keepProperty") {
    if (m.planned > 0 && m.median / m.planned < q.minConsumption) out.push(tr("optResult.whyConsumption", { v: pctTxt(m.median / m.planned), min: pctTxt(q.minConsumption) }));
  } else if (q.maxVol != null && m.volatility > q.maxVol) out.push(tr("optResult.whyVol", { v: pctTxt(m.volatility), max: pctTxt(q.maxVol) }));
  return out.join(" · ");
}
/** #487/AK1: Name cell of a strategy; a greyed one (constraints missed) names its reason below and as tooltip. */
const optNameCell = (name, why) => why ? `<td title="${esc(why)}"><b>${esc(name)}</b><br><small class="optwhy">${esc(why)}</small></td>` : `<td><b>${esc(name)}</b></td>`;
/** Result rows of a report: the reference (plan unchanged) and every strategy, each as a group (#200). */
const optRows = (r, q, cells, span, violated) => optGroup(cells(tr("optResult.reference", { strategy: esc(msgText(r.reference.strategy)) }), r.reference.metrics), span, `<small class="computed">${tr("optResult.asInPlan")}</small>${optFloorHint(r.reference.metrics)}`)
  + r.outcomes.map((x, i) => optGroup(cells(optName(r, x) + (i === 0 && x.feasible ? " ★" : ""), x.validated, x.feasible ? "" : optWhy(x.validated, q) || violated), span, optSub(r, x, i, violated), x.feasible ? "" : "off")).join("");
const optStale = stale => stale ? `<p class="hint" style="color:var(--warn);margin:0 0 8px">${tr("optResult.stale")}</p>` : "";
/** Result for goal 2 «Kein Notverkauf von Immobilien»: per strategy the share of runs with an unplanned sale. */
function optResultKeep(r, q, stale, start = startM()) {
  const cells = (name, m, why) => `${optNameCell(name, why)}<td class="r"><b>${runShareTxt(m.emergencyShare)}</b></td><td class="r">${runShareTxt(m.ruin)}</td><td class="r">${fmtInt(m.median)}</td>
    <td class="r">${m.planned > 0 ? pctTxt(m.median / m.planned) : "–"}</td>${optFloorCell(m)}${optEndCells(m)}`;
  const none = !r.outcomes.some(x => x.feasible);
  return `<div class="card optres"><h3>${r.compare ? tr("optResult.titleGoal2Compare") : tr("optResult.titleGoal2")} <span class="sub">${r.compare ? tr("optResult.compareChecked", { paths: fmtInt(r.checkPaths), ymShow: ymShow(i2ym(start)) }) : tr("optResult.checked", { checkPaths: fmtInt(r.checkPaths), ymShow: ymShow(i2ym(start)) })}</span></h3>
    ${optStale(stale)}
    ${none ? `<p class="hint" style="color:var(--warn);margin:0 0 8px">${tr("optResult.none", { maxRuin: pctTxt(q.maxRuin), minConsumption: pctTxt(q.minConsumption) })}</p>` : ""}
    <div class="tscroll"><table class="tbl opttbl">${optHead(`<th>${tr("optResult.strategy")}</th><th class="r" title="${tr("optResult.unplannedTitle")}">${tr("optResult.unplanned")}</th><th class="r">${tr("optResult.ruin")}</th><th class="r">${tr("optResult.medianConsumption")}</th><th class="r" title="${tr("optResult.medianTitle")}">${tr("optResult.shareOfPlan")}</th>${optFloorHead()}`)}
    ${optRows(r, q, cells, 6 + OPT_END_P.length, tr("optResult.constraintsViolated"))}
    </table></div>
    <p class="hint">${tr("optResult.order")}${q.ruinAge ? ` ${tr("optResult.untilAge", { ruinAge: q.ruinAge })}` : tr("optResult.untilEnd")} ${tr("optResult.footer", { v: (r.elapsedMs / 1000).toFixed(1) })}</p></div>`;
}
/** Result for goal 1 «Konsum»: metrics, combined goal value with bar, withdrawal rate. */
function optResultConsumption(r, q, stale, start = startM()) {
  const w = q.weightMedian;
  const goal = m => (w * m.median + (1 - w) * m.p10) * Math.max(0, 1 - q.volWeight * m.volatility);
  const best = Math.max(1, goal(r.reference.metrics), ...r.outcomes.map(x => goal(x.validated)));
  const cells = (name, m, why) => `${optNameCell(name, why)}<td class="r">${runShareTxt(m.ruin)}</td><td class="r">${fmtInt(m.median)}</td><td class="r">${fmtInt(m.p10)}</td><td class="r">${pctTxt(m.volatility)}</td>
    <td class="r">${fmtInt(goal(m))}<div style="height:4px;background:var(--accent);opacity:.5;width:${Math.max(0, Math.min(100, goal(m) / best * 100))}%;margin-top:2px;border-radius:2px"></div></td><td class="r">${pctTxt(m.drawRate ?? 0)}</td>${optFloorCell(m)}${optEndCells(m)}`;
  return `<div class="card optres"><h3>${r.compare ? tr("optimize.compareResult") : tr("optimize.result")} <span class="sub">${r.compare ? tr("optimize.compareChecked", { paths: fmtInt(r.checkPaths), ymShow: ymShow(i2ym(start)) }) : tr("optimize.checked", { checkPaths: fmtInt(r.checkPaths), ymShow: ymShow(i2ym(start)) })}</span></h3>
    ${optStale(stale)}
    <div class="tscroll"><table class="tbl opttbl">${optHead(`<th>${tr("optResult.strategy")}</th><th class="r">${tr("optResult.ruin")}</th><th class="r">${tr("optimize.median")}</th><th class="r">P10</th><th class="r">${tr("optimize.volatility")}</th><th class="r">${tr("optimize.goal")}</th><th class="r" title="${tr("optimize.goalTitle")}">${tr("optimize.rate")}</th>${optFloorHead()}`)}
    ${optRows(r, q, cells, 8 + OPT_END_P.length, tr("optimize.ruinViolated"))}
    </table></div>
    <p class="hint">${tr("optimize.ruinDef")}${q.ruinAge ? ` ${tr("optResult.untilAge", { ruinAge: q.ruinAge })}` : tr("optResult.untilEnd")} ${tr("optimize.ruinFooter", { maxRuin: pctTxt(q.maxRuin), round: Math.round(w * 100), round2: Math.round((1 - w) * 100), volWeight: q.volWeight })}</p>
    <p class="hint">${r.compare ? tr("optimize.compareFooter", { v: (r.elapsedMs / 1000).toFixed(1) }) : tr("optimize.searchFooter", { fitPaths: fmtInt(r.fitPaths), v: (r.elapsedMs / 1000).toFixed(1) })}</p></div>`;
}
/** #200: Result card of an optimization or comparison, rendered from the report `r` and its request `q` only. */
const optResultCard = (r, q, stale, start) => q.goal === "keepProperty" ? optResultKeep(r, q, stale, start) : optResultConsumption(r, q, stale, start);
R.optimize = () => {
  optCfg = optFromPlan();
  const o = lastOpt, stale = o && optKey() !== o.planJson;
  const single = ["fixed", "historical"].includes(state.returns.source);
  const singleWhy = single ? tr("optimize.singlePathPre") + (state.returns.source === "fixed" ? tr("optimize.fixedReturns") : tr("optimize.historicalPath")) + tr("optimize.singlePathPost") : "";
  let res = "";
  if (optBusy) res = jobCard(tr("optimize.running"), tr("optimize.runningHint"));
  else if (optError) res = `<div class="card errcard">${esc(optError)}</div>`;
  else if (o) res = optResultCard(o.report, o.req, stale);
  return `<h2>${tr("section.optimize")}</h2><p class="lead">${tr("optimize.intro")}</p>
  ${single ? `<div class="card errcard">${singleWhy}</div>` : ""}
  <div class="card"><h3>${tr("optimize.goal")}</h3>
    <label class="field" style="max-width:520px"><span>${tr("optimize.goalTitle2")}</span><select class="plain" id="opt-goal">
      <option value="consumption" ${optCfg.goal === "consumption" ? "selected" : ""}>${tr("optimize.goal1")}</option>
      <option value="keepProperty" ${optCfg.goal === "keepProperty" ? "selected" : ""} ${hasProperties() ? "" : "disabled"}>${tr("optimize.goal2")}</option></select>
      ${hasProperties() ? "" : `<span class="computed">${tr("optimize.goal2NeedsProperty")}</span>`}</label>
    <div class="grid3" style="margin-top:10px">
    ${optInput("maxRuin", tr("optimize.maxRuin"), "%")}
    ${optInput("ruinAge", tr("optimize.ruinAge"), tr("unit.yearsShort"), tr("optimize.ruinAgeHint"))}
    ${optCfg.goal === "keepProperty" ? optInput("minConsumption", tr("optimize.minConsumption"), "%", tr("optimize.minConsumptionHint"))
      : `${optInput("weightMedian", tr("optimize.weightMedian"), "%", tr("optimize.weightMedianHint"))}
    ${optInput("volWeight", tr("optimize.volWeight"), "×", tr("optimize.volWeightHint"))}
    ${optInput("maxVol", tr("optimize.maxVol"), "%", tr("optimize.maxVolHint"))}`}</div>
    ${optCfg.goal === "keepProperty" ? `<p class="hint">${tr("optimize.goal2Intro")}</p>` : ""}
    <h3 style="margin-top:14px">${tr("optimize.strategies")}</h3>
    <div style="display:flex;flex-wrap:wrap;gap:6px 20px">${OPT_STRATS.map(([k, t]) => `<label class="check"><input type="checkbox" id="optS-${k}" ${optCfg.strategies.includes(k) ? "checked" : ""}> ${t}</label>`).join("")}</div>
    ${hasProperties() ? `<label class="field" style="max-width:520px;margin-top:10px"><span>${tr("optimize.property")}</span><select class="plain" id="opt-property">
      ${[["planned", "optimize.propertyPlanned"], ["neverSell", "optimize.propertyNeverSell"], ["both", "optimize.propertyBoth"]].map(([v, k]) => `<option value="${v}" ${optCfg.property === v ? "selected" : ""}>${tr(k)}</option>`).join("")}</select></label>` : ""}
    <h3 style="margin-top:14px">${tr("optimize.strategyParams")}</h3>
    <p class="hint" style="margin:0 0 6px">${tr("optimize.strategyParamsHint")}</p>
    ${optRangesHtml()}
    <details style="margin-top:12px"><summary class="hint">${tr("optimize.advanced")}</summary><div class="grid3" style="margin-top:8px">
      ${optInput("paths", tr("optimize.fitPaths"), "", tr("optimize.fitPathsHint"))}${optInput("checkPaths", tr("optimize.checkPaths"), "")}${optInput("samples", tr("optimize.samples"), "")}</div></details>
    <div style="margin-top:14px;display:flex;flex-wrap:wrap;gap:8px"><button class="btn primary" data-action="opt-run" ${optBusy || single ? "disabled" : ""}>${optBusy ? tr("optimize.runningShort") : tr("optimize.start")}</button>
      <button class="btn" data-action="opt-compare" title="${tr("optimize.compareTitle")}" ${optBusy || single ? "disabled" : ""}>${tr("optimize.compare")}</button>${single ? `<span class="hint optrunwhy" role="status">${singleWhy}</span>` : ""}</div>
    <p class="hint est" id="est-opt" style="margin:8px 0 0"></p></div>
  ${res}${o && !optBusy && !optError ? `<footer class="rfoot" id="optFoot">${esc(DISCLAIMER_FOOT)}</footer>` : ""}`;
};
// ---------- Start, saving and restoring ----------
/** #140: Integer of the optimization; «50.000» is ambiguous and is not taken as 50 (the previous value stays). */
function optInt(text, prev) {
  if (ambiguousThousands(text)) { toast(ambiguousText()); return prev; }
  return Math.round(optNum(text, prev));
}
function readOptCfg() {
  const v = id => document.getElementById("opt-" + id)?.value ?? optCfg[id];
  const goalEl = document.getElementById("opt-goal");
  optCfg = { goal: goalEl ? goalEl.value : optCfg.goal, minConsumption: optNum(v("minConsumption"), 90), maxRuin: optNum(v("maxRuin"), 5), ruinAge: String(v("ruinAge")).trim(), weightMedian: optNum(v("weightMedian"), 50), volWeight: optNum(v("volWeight"), 1),
    maxVol: String(v("maxVol")).trim(), paths: optInt(v("paths"), optCfg.paths ?? 5000), checkPaths: optInt(v("checkPaths"), optCfg.checkPaths ?? 10000), samples: optInt(v("samples"), optCfg.samples ?? 30),
    strategies: OPT_STRATS.map(x => x[0]).filter(k => document.getElementById("optS-" + k)?.checked), ranges: optCfg.ranges ?? {}, property: v("property") ?? "planned" };
  return optCfg;
}
/** Optimization, or with `compare` (#197) the comparison of the strategies with the plan's values without search. */
async function optStart(compare) {
  if (await blockedByErrors()) return;
  const c = readOptCfg();
  if (!c.strategies.length) return toast(tr("optimize.chooseStrategy"));
  const req = { goal: c.goal, minConsumption: c.minConsumption / 100, strategies: c.strategies, maxRuin: c.maxRuin / 100, ruinAge: c.ruinAge === "" ? null : optNum(c.ruinAge, null), weightMedian: clamp(c.weightMedian / 100, 0, 1),
    volWeight: c.volWeight, maxVol: c.maxVol === "" ? null : optNum(c.maxVol, 0) / 100, paths: c.paths, checkPaths: c.checkPaths, samples: c.samples, seed: 1, ranges: c.ranges,
    compare, property: hasProperties() ? c.property : "planned" };
  saveOptCfg(true);
  optBusy = true; optError = null; renderSection();
  const planJson = optKey(), plan = withAffordability(state), path = currentPath;
  let done = null;
  try { const report = await withJob(() => Engine.call("optimize", { plan: state, request: req, path: currentPath, jobId: job.id })); lastOpt = done = { report, req, planJson }; }
  catch (e) { if (isCancelled(e)) toast(tr("optimize.cancelled")); else optError = errText(e); }
  optBusy = false;
  if (current === "optimize") renderSection();
  // #201: only a finished optimization or comparison is kept, not a cancelled or failed one
  if (done) await rememberOpt(done, plan, path);
  document.documentElement.dataset.optimized = optError ? "error" : "ok";
}
/** #201: Short hash (cyrb53) of a text: finds saved optimizations matching the plan from their header data alone. */
function textHash(s) {
  let h1 = 0xdeadbeef, h2 = 0x41c6ce57;
  for (let i = 0; i < s.length; i++) { const c = s.charCodeAt(i); h1 = Math.imul(h1 ^ c, 2654435761); h2 = Math.imul(h2 ^ c, 1597334677); }
  h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909);
  h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909);
  return (4294967296 * (2097151 & h2) + (h1 >>> 0)).toString(36);
}
/** #201: Header data of a saved optimization: best strategy (first outcome) with its ruin and goal value. */
function optMeta(o, plan) {
  const r = o.report, best = r.outcomes[0], v = best?.validated || {};
  return { kind: "optimization", compare: !!r.compare, goal: o.req.goal, source: plan.returns.source, seriesName: seriesLabel(), seriesTitle: seriesTitle(),
    strategy: best ? stratKey(best.patch?.withdrawal) : null, neverSell: !!best?.neverSell, feasible: !!best?.feasible,
    // #487/AK5: all compared strategies (keys, best first; with «both» each once)
    strategies: [...new Set(r.outcomes.map(x => stratKey(x.patch?.withdrawal)).filter(Boolean))],
    ruin: v.ruin ?? null, emergencyShare: v.emergencyShare ?? null, runs: r.checkPaths, planHash: textHash(o.planJson),
    params: best ? [...(best.params || []), ...(best.fixed || [])].map(p => [msgText(p[1]), optVal(p)]) : null };
}
/** #201: Keeps a finished optimization in «Gespeicherte Ergebnisse», with report, request and the plan at its start. */
async function rememberOpt(o, plan, path) {
  try {
    const m = optMeta(o, plan), now = new Date().toISOString();
    const base = (path && baseName(path).replace(/\.[rv]plan$/, "")) || plan.project.name || tr("refs.plan");
    const meta = { id: Date.now().toString(36) + Math.random().toString(36).slice(2, 8), created: now, name: runTitle(base, m, now), note: "", ...m };
    await Runs.add(meta, { plan, opt: o });
    Engine.web?.files.checkRuns(); // #500/AK7
    document.documentElement.dataset.saved = (+document.documentElement.dataset.saved || 0) + 1;
  } catch (e) {
    toast(tr("runs.notListed") + errText(e));
    noteError(tr("runs.notSaved") + errText(e));
    Engine.web?.files.failed("runs");
  }
}
/** #201: After opening a plan the newest saved optimization matching it becomes the result of the section «Optimierung». */
async function restoreOpt() {
  const key = optKey(), hash = textHash(key);
  try {
    for (const m of await Runs.list()) {
      if (m.kind !== "optimization" || m.planHash !== hash) continue;
      const d = await Runs.get(m.id);
      if (!d?.opt || d.opt.planJson !== key) continue;
      if (optKey() !== key || optBusy) return; // another plan opened meanwhile, or a new optimization running
      lastOpt = { report: d.opt.report, req: d.opt.req, planJson: key }; optError = null;
      if (current === "optimize" && $("#results").hidden) renderSection();
      return;
    }
  } catch { /* without the list there is nothing to show; no message (#201/AK8) */ }
  finally { document.documentElement.dataset.optRestored = (+document.documentElement.dataset.optRestored || 0) + 1; }
}
Object.assign(ACTIONS, {
  "opt-range-reset": d => {
    const r = { ...(optCfg.ranges ?? {}) }; delete r[d.s]; optCfg.ranges = r; saveOptCfg(); renderSection();
  },
  "opt-run": () => optStart(false),
  "opt-compare": () => optStart(true),
  "opt-apply": async d => {
    // #201: from a saved optimization; the plan of that time must match the open plan, otherwise ask first
    if (savedOpt) {
      const o = savedOpt, x = o.opt.report.outcomes[+d.i]; if (!x) return;
      const same = optKey() === o.opt.planJson;
      if (!same && !await ask(tr("savedOpt.otherTitle"), tr("savedOpt.otherText"), null, tr("optResult.adopt"))) return;
      if (!await confirmAdopt(x.patch)) return; // #472
      History.commit(); optPatch(x.patch); markDirty(); History.commit();
      if (same) lastOpt = { ...o.opt, planJson: optKey() };
      showResults(false); goto("optimize");
      toast(o.opt.report.compare ? tr("optimize.appliedCompare", { strategy: msgText(x.strategy) }) : tr("optimize.applied", { strategy: msgText(x.strategy) }));
      return;
    }
    const x = lastOpt?.report.outcomes[+d.i]; if (!x) return;
    if (!await confirmAdopt(x.patch)) return; // #472
    History.commit(); optPatch(x.patch);
    markDirty(); History.commit(); lastOpt.planJson = optKey(); renderSection();
    toast(lastOpt.report.compare ? tr("optimize.appliedCompare", { strategy: msgText(x.strategy) }) : tr("optimize.applied", { strategy: msgText(x.strategy) }));
  },
});
/** Takes the parameters of an optimization result over into the open plan. */
function optPatch(pt, plan = state) {
  plan.withdrawal = { ...plan.withdrawal, ...pt.withdrawal };
  plan.wealth.stockShare = pt.wealth.stockShare;
  plan.wealth.reserveMonths = pt.wealth.reserveMonths;
  // #197: a result computed with «Immobilien nie verkaufen» switches it on in the plan
  if (pt.neverSell) plan.realestate.neverSell = true;
}
/** #472: the changes `optPatch` would make, in the words of the app: [label, before, after]. */
function optChanges(pt) {
  const after = JSON.parse(JSON.stringify(state)); optPatch(pt, after);
  const name = w => STRAT_SHORT[stratKey(w)] || w.strategy;
  const rows = [[tr("optResult.strategy"), name(state.withdrawal), name(after.withdrawal)]];
  const was = new Map(stratParams(state)), now = stratParams(after);
  for (const [k, v] of now) rows.push([k, was.get(k) ?? "–", v]);
  for (const [k, v] of was) if (!now.some(r => r[0] === k)) rows.push([k, v, "–"]);
  if (after.realestate.neverSell && !state.realestate.neverSell) rows.push([tr("realestate.neverSell"), tr("optResult.off"), tr("optResult.on")]);
  return rows.filter(r => r[1] !== r[2]);
}
/** #472: asks before the parameters of an optimization result change the plan; the list shows every change. */
async function confirmAdopt(pt) {
  const rows = optChanges(pt);
  const list = rows.length ? `<ul>${rows.map(([k, a, b]) => `<li>${tr("optResult.adoptChange", { label: esc(k), before: esc(a), after: esc(b) })}</li>`).join("")}</ul>` : `<p>${tr("optResult.adoptNone")}</p>`;
  return !!await ask(tr("optResult.adoptTitle"), `<p>${tr("optResult.adoptIntro")}</p>${list}`, null, tr("optResult.adopt"));
}
