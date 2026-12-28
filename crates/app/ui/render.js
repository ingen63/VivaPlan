// VivaPlan user interface: computed displays and drawing of the editor (#318; order of loading in index.html).
"use strict";

// ---------- Computed displays ----------
function sweepCount(s) {
  return sweepSteps(s.from, s.to, s.step, SWEEP_PARAMS.find(p => p.id === s.param)?.type === "month");
}
function rollingCount() {
  const i = seriesInfo; if (!i || i.error) return 0;
  const n = endM() - startM() + 1;
  if (i.monthly) return Math.max(0, i.entries - n + 1);
  return Math.max(0, i.entries - (Math.floor(endM() / 12) - Math.floor(startM() / 12) + 1) + 1);
}
function runsPerScenario() {
  const r = state.returns;
  return { fixed: 1, historical: 1, rolling: rollingCount(), bootstrap: r.bootstrap.paths, parametric: r.parametric.paths }[r.source];
}
const COMPUTED = {
  spendTax: i => spendTaxText(i),
  taxFigures: () => taxFigures(),
  taxSwitchHint: () => taxSwitchHint(),
  taxAssumptions: () => taxAssumptions(),
  inflAssumptions: () => inflAssumptions(),
  dedSum: i => dedSum(i),
  dedParts: i => dedParts(i),
  wtaxHint: () => wtaxHint(),
  wtaxTable: () => wtaxTable(),
  // #55: Payout plan of pillar 3a (row «k.j»): month and age, balance before and after the payout from the preview.
  p3aat: a => {
    const [k, j] = a.split(".").map(Number), acc = state.pillar3a[k], x = acc?.payouts[j];
    const m = x ? payoutMonth(x, acc.person) : NaN;
    return Number.isFinite(m) ? `<span data-p3a="at">${tr("computed.msAge", { ymShow: ymShow(i2ym(m)), m: fmtNum(ageAt(m, acc.person), 1, 1) })}</span>` : `<span data-p3a="at">${tr("computed.invalid")}</span>`;
  },
  p3apay: a => {
    const [k, j] = a.split(".").map(Number), pv = p3aViewOf(state.pillar3a[k]?.person)?.payouts.find(o => o.index === j);
    return `<span data-p3a="before">${pv ? fmtInt(pv.before) : "–"}</span> → <span data-p3a="after">${pv ? fmtInt(pv.after) : "–"}</span>`;
  },
  p3arest: k => {
    const acc = state.pillar3a[+k], end = acc ? p3aEnd(acc.person) : NaN;
    const view = p3aViewOf(acc?.person);
    return `${tr("computed.pillar3aRest", { end: Number.isFinite(end) ? ymShow(i2ym(end)) : "?" })} <b data-p3a="rest">${view ? fmtInt(view.rest?.amount ?? 0) + " " + cur() : "–"}</b>`;
  },
  // #470: preview of the payouts (engine events); computed so that it follows the language and every new preview
  p3aprev: k => {
    const pp = state.household.persons.find(q => q.id === state.pillar3a[+k]?.person);
    const events = (lastSim?.p3a || []).filter(e => state.household.persons.length < 2 || e.text.includes(`(${pp?.name})`));
    if (!lastSim) return "";
    return events.length ? events.map(e => tr("pillar3a.preview", { ymShow: ymShow(i2ym(e.m)), text: esc(e.text) })).join("<br>") : tr("pillar3a.previewNone");
  },
  housingshare: () => {
    if (!state.flows.spendingIncludesHousing) return "";
    const w = lastSim?.housingShare;
    return tr("computed.spendingHousing", { v: w != null ? fmtMoney(Math.round(w)) : "–" });
  },
  // #191: AHV pension the simulation computes with (reduction or supplement, for couples the capped share)
  ahvEff: arg => {
    const v = lastAhv.find(x => x.person === Number(arg));
    if (!v || !v.start) return "";
    const money = x => `${fmtNum(x, 2, 2)} ${cur()}`;
    const rate = `${v.rate < 0 ? "−" : "+"}${fmtPct(Math.abs(v.rate))}`;
    const eff = v.rate === 0 ? tr("computed.ahvEffective", { money: money(v.monthly) }) : tr("computed.ahvEffectiveRate", { rate, money: money(v.monthly) });
    return eff + (v.capped != null && v.cappedFrom ? tr("computed.ahvCapped", { ym: ymShow(v.cappedFrom), money: money(v.capped) }) : "");
  },
  ms: id => { const m = msMonth(id); return Number.isFinite(m) ? tr("computed.msAge", { ymShow: ymShow(i2ym(m)), m: ageStr(m) }) : tr("computed.invalid"); },
  age1: () => { const s = startM(); return Number.isFinite(s) && state.household.persons[1] ? tr("computed.ageAtStart", { s: fmtNum(ageAt(s, state.household.persons[1].id), 1, 1) }) : ""; },
  wdinit: () => { const e = lastSim?.events.find(x => x.kind === "withdrawal"); return e ? tr("computed.preview", { label: esc(e.label), ymShow: ymShow(i2ym(e.m)) }) : tr("computed.previewNone"); },
  // #485: retirement (end of employment) of a person from her fixed milestone, with a link to it
  retire: arg => {
    const i = Number(arg), id = i ? "retire2" : "retire", p = state.household.persons[i], m = msMonth(id);
    if (!p || !Number.isFinite(m)) return "";
    const after = m > endM() ? tr("computed.retireAfterEnd", { end: ymShow(i2ym(endM())) }) : "";
    const goesOn = !getP(i ? "partner.incomeEndsAtRetirement" : "flows.incomeEndsAtRetirement") ? tr("computed.retireIncomeGoesOn") : "";
    const link = `<a href="#" data-action="ms-goto" data-id="${id}">${tr("computed.retireLink", { name: esc(msName(id)) })}</a>`;
    return `${tr("computed.retireLine", { ym: ymShow(i2ym(m)), age: fmtNum(ageAt(m, p.id), 1) })}${after}${goesOn} · ${link}`;
  },
  age0: () => { const s = startM(); return Number.isFinite(s) ? tr("computed.ageAtStart", { s: ageStr(s) }) : ""; },
  pkresult: () => lastSim ? `${state.partner ? tr("computed.householdAtRetire") : tr("computed.atRetire")}${tr("computed.pkAtRetire", { lumpNet: fmtMoney(lastSim.lumpNet), lumpTax: `${fmtTax(lastSim.lumpTax)} ${cur()}`, pkPension: fmtMoney(lastSim.pkPension) })} ${tr("taxes.checkBeforeDecision")}` : "", // #143/AK2, AK6
  // #73: Share of stocks or bonds in the portfolio (without cash), integer; without a portfolio no value.
  wquote: arg => {
    const w = state.wealth, s = Math.max(0, +w.stocks || 0), b = Math.max(0, +w.bonds || 0);
    return s + b > 0 ? tr("computed.portfolioShare", { round: Math.round(100 * (arg === "stocks" ? s : b) / (s + b)) }) : "";
  },
  wealthsum: () => { const w = state.wealth; return tr("computed.total", { money: fmtMoney(w.stocks + w.bonds + w.cash) }); },
  rolling: () => {
    if (!seriesInfo) return tr("computed.seriesLoading");
    if (seriesInfo.error) return `<span style="color:var(--err)">${esc(seriesInfo.error)}</span>`;
    return tr("computed.rollingCover", { int: fmtInt(rollingCount()), v: ((endM() - startM()) / 12).toFixed(1) });
  },
  // #69: Sum of the weights of «Welt individuell»
  wsum: () => {
    const w = state.returns.strategy?.weights || {}, sum = REGION_KEYS.reduce((a, k) => a + (+w[k] || 0), 0);
    return `${tr("computed.sum")} <b${Math.abs(sum - 1) > 1e-6 ? ' style="color:var(--err)"' : ""}>${tr("computed.sumMust", { sum: fmtPct(sum) })}`;
  },
  // #69: Short info on the time series of the strategy
  strategyinfo: () => {
    const i = seriesInfo;
    if (!i) return "";
    if (i.error) return ["weights_range", "weights_sum"].includes(i.code) ? "" : `<span style="color:var(--err)">${esc(i.error)}</span>`; // weights: message at the field
    const p = v => v == null || Number.isNaN(v) ? "–" : `${fmtNum(v * 100, 1, 1)} %`;
    // #69/AK8: The means apply to the common period; a longer index is cut to it.
    const from = +String(i.first).slice(0, 4), to = +String(i.last).slice(0, 4), span = `${from}–${to}`;
    const cut = (i.parts || []).filter(x => x.first < from || x.last > to);
    const clip = cut.length ? `<span class="cliphint" id="strategyClip">⚠ ${cut.map(x => tr("computed.seriesRange", { label: esc(msgText(x.label)), first: x.first, last: x.last })).join(", ")} ${tr("computed.commonRange", { span })}</span>` : "";
    return `${i.monthly ? tr("computed.monthly") : tr("computed.annual")} ${tr("computed.indexRange", { first: ymShow(i.first), last: ymShow(i.last) })}${i.parts?.length ? ` ${tr("computed.inCommon", { span })}` : ""}${tr("computed.averages", { avgStocks: p(i.avgStocks), avgBonds: p(i.avgBonds), avgInflation: p(i.avgInflation), i: seriesTip(i), clip })}`;
  },
  seriesinfo: () => {
    if (!seriesInfo) return "";
    if (seriesInfo.error) return `<span style="color:var(--err)">${esc(seriesInfo.error)}</span>`;
    return "";
  },
  basis: () => esc(previewBasis ? msgText(previewBasis) : tr("computed.fixedValues")),
  // #100: Suggested value next to a field of the stock model (only with own values)
  psug: k => {
    const q = state.returns.parametric, s = paramSuggestion();
    return !s || q.auto ? "" : tr("computed.suggestion", { k: fmtParam(k, s[k]) });
  },
  pauto: () => {
    const q = state.returns.parametric, s = paramSuggestion();
    if (!seriesInfo) return tr("computed.suggestionLoading");
    if (!s) return tr("computed.noSuggestion");
    const st = state.returns.strategy, y = seriesInfo.parametric.stockYears;
    const name = state.returns.series ? seriesShort(state.returns.series) : STOCK_INDICES.find(x => x[0] === st?.stocks)?.[1] ?? "–";
    return q.auto ? tr("computed.followIndex", { name: esc(name), v: y[0], v2: y[1] })
      : `${tr("computed.ownValues", { name: esc(name) })} <button class="btn small" data-action="param-suggest">${tr("computed.adoptSuggestion")}</button>`;
  },
  // #101: Mean, spread and correlation of stocks, bonds and inflation of the series
  // #307/AK2: suggested real short-term rate and the rule of the rates in the parametric model
  rsug: () => {
    const j = paramJoint(), v = state.returns.parametric.realShortRate;
    if (!j) return "";
    const s = j.realShort ?? 0;
    return v == null ? tr("returns.realShortSuggested", { v: fmtPct(s) }) : tr("computed.suggestion", { k: `${fmtPct(s)} %` });
  },
  rhint: () => tr("returns.ratesHint", { spread: fmtPct(paramJoint()?.termSpread ?? 0.01), first: paramJoint()?.inflationFirst ?? "", last: paramJoint()?.inflationLast ?? "" }),
  pjoint: () => {
    const j = paramJoint();
    if (!seriesInfo) return "";
    if (!j) return tr("computed.noSeries");
    const p = v => `${fmtNum(v * 100, 1, 1)} %`;
    const c = v => fmtNum(v, 2, 2).replace("-", "−");
    const names = [tr("wealth.stocks"), tr("wealth.bonds"), tr("returns.inflation")];
    return `<table class="tbl num"><thead><tr><th>${tr("computed.correlation")}</th>${names.map(n => `<th>${n}</th>`).join("")}<th>${tr("computed.mean")}</th><th>${tr("computed.spread")}</th></tr></thead><tbody>
      ${names.map((n, a) => `<tr><td>${n}</td>${names.map((_, b) => `<td>${a === b ? "1" : c(j.corr[a][b])}</td>`).join("")}<td>${a === 1 ? p(j.bondsMean) : a === 2 ? p(j.inflationMean) : tr("computed.model")}</td><td>${a === 1 ? p(j.bondsSd) : a === 2 ? p(j.inflationSd) : tr("computed.model")}</td></tr>`).join("")}</tbody></table>
      <p class="hint" id="joint-inflation-years">${tr("computed.inflationYears", { first: j.inflationFirst, last: j.inflationLast })}</p>
      <p class="hint">${tr("computed.jointYears", { first: j.first, last: j.last })}</p>`;
  },
  bucket: k => {
    const rm = refMonth(state.pension.pk.at); if (!lastSim) return "–";
    const i = lastSim.m.indexOf(rm); if (i < 0) return "–";
    return fmtMoney(lastSim.pots[i][{ cash: 0, bond: 1, stock: 2 }[k]]);
  },
  mrow: a => {
    const [i, ti, k] = a.split(":").map(Number), p = state.realestate.properties[i], sch = trancheSchedule(i, ti);
    if (!sch) return "";
    const r = sch.find(x => x.index === k);
    if (!r) return `<span style="color:var(--faint)">${refMonth(p.buy) === Infinity ? tr("computed.startsAtPurchase") : tr("computed.afterSaleEnd")}</span>`;
    if (p.mortgage.amountMode === "maxLoan" && p.status !== "owned") return `${ymShow(i2ym(r.start))} – ${ymShow(i2ym(r.end))}`;
    const span = `<span style="white-space:nowrap">${ymShow(i2ym(r.start))} –</span> <span style="white-space:nowrap">${ymShow(i2ym(r.end))}</span>`;
    if (r.past) return `${span} <span style="color:var(--faint)">· ${tr("computed.expired")}</span>`;
    return `${span}${r.saron ? ` · ${fmtPct(r.rate)} %` : ""}<br><b>${fmtMoney(r.after)}</b>${!r.direct && r.amort ? ` <span style="color:var(--faint)">(+ 3a${r.toPillar3aEnd ? tr("computed.untilAhv") : ""})</span>` : ""}`;
  },
  mort: i => {
    const p = state.realestate.properties[i]; if (!p?.mortgage) return "";
    if (p.status !== "owned" && p.mortgage.amountMode === "maxLoan") {
      const a = affordability();
      return tr("computed.maxLoan", { money: fmtMoney(p.price * a.maxLoanToValue), maxLoanToValue: fmtPct(a.maxLoanToValue), price: fmtMoney(p.price) });
    }
    // #396: interest per month and amortization per quarter of the current (first) periods from the engine
    const m = previewMortgages?.[i]; if (!m) return "";
    const base = p.status === "owned" ? p.worth : p.price, total = mortTotal(p), multi = p.mortgage.tranches.length > 1;
    const parts = [];
    p.mortgage.tranches.forEach((t, ti) => {
      const sch = m.tranches[ti] || [], cur = sch.find(x => !x.past), last = sch[sch.length - 1];
      if (cur) {
        let s = `${multi ? `${esc(t.name)}: ` : ""}${p.status === "owned" ? tr("computed.currentPeriod") : tr("computed.firstPeriod")} ${tr("computed.until", { ymShow: ymShow(i2ym(cur.end)) })}`;
        if (p.status === "owned") s += ` ${tr("computed.remaining", { v: fmtNum((cur.end - cur.from) / 12, 1) })}`;
        if (last && t.after === "repay" && last.end <= endM()) s += tr("computed.thenRepay", { money: fmtMoney(last.after ?? t.amount) });
        else if (last?.renewal) s += tr("computed.thenExtend");
        parts.push(s);
      }
    });
    return `${tr("computed.mortgageTotal", { total: fmtMoney(total), v: fmtNum(total / base * 100, 1) })} ${p.status === "owned" ? tr("computed.today") : tr("computed.atPurchase")} ${tr("computed.interestMonth", { interest: fmtMoney(m.interestMonthly), direct: fmtMoney(m.directQuarterly) })}${m.indirectQuarterly ? `, ${tr("computed.indirect", { amount: fmtMoney(m.indirectQuarterly) })}` : ""}<br>${parts.join("<br>")}`;
  },
  sweep: i => fmtInt(sweepCount(state.scenarios.sweeps[i])),
  runs: () => {
    const sw = state.scenarios.sweeps.map(sweepCount), combos = sw.reduce((a, b) => a * b, 1), per = runsPerScenario();
    const over = combos > MAX_COMBINATIONS ? ` <span style="color:var(--err)">${tr("computed.maxCombos", { maxCombinations: fmtInt(MAX_COMBINATIONS), combos: fmtInt(combos) })}</span>` : "";
    return `${sw.length ? sw.map(fmtInt).join(" × ") + tr("computed.combos") : tr("computed.oneScenario")} × ${fmtInt(per)} ${per === 1 ? tr("computed.run") : tr("computed.runs")} ${tr("computed.totalRuns", { int: fmtInt(combos * per), over })}`;
  }
};
/** Section of the editor for a main key of the plan (for the messages when deleting a milestone). */
let SECTION_OF;
onLanguage(() => SECTION_OF = { household: tr("section.general"), pension: tr("section.pension"), partner: tr("section.pension"), pillar3a: tr("section.pillar3a"), flows: tr("section.flows"), wealth: tr("section.wealth"), returns: tr("section.returns"),
  withdrawal: tr("section.withdrawal"), optimization: tr("section.optimize"), taxes: tr("section.taxes"), realestate: tr("section.realestate"), scenarios: tr("section.scenarios") });
/** Uses of a milestone outside the milestone table: [{ section, set(value) }]. */
function milestoneRefs(id) {
  const out = [];
  const walk = (o, top) => {
    if (!o || typeof o !== "object") return;
    for (const [k, v] of Object.entries(o)) {
      if (top === "" && k === "milestones") continue;
      if (v === id) out.push({ section: SECTION_OF[top || k] || tr("refs.plan"), parent: o, key: k });
      else walk(v, top || k);
    }
  };
  walk(state, "");
  return out;
}
const countRefs = id => milestoneRefs(id).length;
/** #51: Fixed milestones of a person («Bezug Pensionskasse», «AHV-Bezug»); `null` for all others. */
const SYS_MS = { retire: { kind: "pk", index: 0 }, ahv: { kind: "ahv", index: 0 }, retire2: { kind: "pk", index: 1 }, ahv2: { kind: "ahv", index: 1 } };
const sysMs = ms => SYS_MS[ms.id] ?? null;
/** Start, end and the fixed milestones of each person cannot be deleted. */
const msLocked = ms => !!ms.fixed || !!sysMs(ms);

// ---------- Rendering ----------
/** #498: In the web version there is no menu bar; its entries of the menu «Hilfe» that have no button stand here. */
const webMenu = () => !Engine.web ? "" : [["about", "about.title"], ["welcome", "menu.help.welcome"], ["steps", "menu.help.steps"], ["videos", "menu.help.videos"]]
  .map(([cmd, key]) => `<a class="navlink" href="#" data-action="command" data-command="${cmd}">${tr(key)}</a>`).join("");
/**
 * #112: The menu is built once and afterwards only updated (active section, number of errors and warnings).
 * Rebuilding it on every preview replaced the entries; if that happened between pressing and releasing the mouse button, the
 * click was lost.
 */
function renderNav(vals) {
  const nav = $("#nav");
  if (nav.querySelectorAll("a[data-sec]").length !== SECTIONS.length)
    nav.innerHTML = navToggle() + SECTIONS.map((s, i) => `<a data-action="goto" data-sec="${s.id}"><span class="num">${i + 1}</span><span class="nt">${s.title}</span></a>`).join("")
      + `<div class="navfoot">${tr("nav.localData")}<a class="navsupport" href="#" data-action="link" data-link="donate" title="${esc(tr("nav.supportTitle"))}">${tr("nav.support")}</a>${webMenu()}</div>`;
  for (const a of nav.querySelectorAll("a[data-sec]")) {
    const id = a.dataset.sec, e = vals.filter(v => v.sec === id && v.sev === "err").length, w = vals.filter(v => v.sec === id && v.sev === "warn").length;
    a.classList.toggle("active", id === current);
    // #486/AK1: the counter is focusable and shows the messages of its section as tooltip (`#navTip`)
    const badge = (cls, n) => `<span class="badge ${cls}" tabindex="0" role="button" aria-describedby="navTip" data-action="nav-issues" data-sec="${id}">${n}</span>`;
    const want = e ? badge("err", e) : w ? badge("warn", w) : "", old = a.querySelector(".badge");
    if ((old?.outerHTML ?? "") === want) continue;
    old?.remove();
    if (want) a.insertAdjacentHTML("beforeend", want);
  }
  updateNavTip(vals); // #486/AK3
}
function renderSection() {
  const m = $("#main"), box = editorScroller(), y = box.scrollTop;
  sortDated(); // #343/AK2: a new row or a changed point in time stands at its place
  // #200: in «Optimierung» the right column (preview, validation) gives its width to the result table
  $(".layout").classList.toggle("wide", current === "optimize");
  m.innerHTML = R[current]();
  box.scrollTop = y;
  refresh();
  if (current === "optimize" || current === "scenarios") { updateEstimates(); ensureBench(); }
  if (current === "optimize") ensureOptCatalog();
}
function goto(sec) {
  current = sec; $("#main").scrollTop = 0; renderSection();
  sectionShown(); // #499
}

let raf = 0;
function scheduleRefresh() { cancelAnimationFrame(raf); raf = requestAnimationFrame(refresh); }
function refresh() { if (state && seriesRef() !== seriesInfoRef) refreshSeriesInfo(); renderDerived(); requestPreview(); requestSpendTaxes(); }
/**
 * #336: The preview folds to a narrow strip: by the user (setting `previewFolded`, AK3) or because navigation, card
 * (at least 900 px plus the margin of the editor) and preview do not fit next to each other (AK4, not stored). Folded
 * only for lack of width, it opens again as soon as the window is wide enough (AK5). `asideForced`: the user opened it
 * although it is too narrow (then the editor scrolls sideways).
 */
const ASIDE_NEED = 230 + 900 + 48 + 400;
let asideForced = false;
function applyFold() {
  const layout = $(".layout"), btn = $("#asideToggle");
  if (!layout || !btn) return;
  const user = !smallWindow() && Pref.get("previewFolded", false) === true, auto = window.innerWidth < ASIDE_NEED;
  if (!auto) asideForced = false;
  const folded = !phoneWindow() && (user || (auto && !asideForced)); // #499: under 700 px the preview is a view of its own
  layout.classList.toggle("folded", folded);
  layout.dataset.fold = folded ? (user ? "user" : "auto") : "";
  btn.textContent = folded ? "◀" : "▶";
  btn.title = tr(folded ? "aside.expand" : "aside.collapse");
  btn.setAttribute("aria-label", btn.title);
}
function renderDerived() {
  applyFold();
  if (!state) return;
  const vals = collectIssues();
  renderNav(vals); applySmall(); renderVal(vals); renderTimeline(); renderChart("#chart", "#tip", lastSim); renderKpis();
  // #171: the basis of the preview (message of the engine) as subtitle «Einzellauf mit …» (keys `derived.<code>`)
  const sub = previewBasis ? engineText(previewBasis, key => I18n.text(key.replace(/^engine\./, "derived."))) : tr("derived.singleFixed");
  $("#previewSub").textContent = `${sub} ${tr("derived.live")}`;
  document.querySelectorAll("[data-computed]").forEach(el => { el.innerHTML = COMPUTED[el.dataset.computed](el.dataset.arg); });
  document.querySelectorAll("svg[data-mini]").forEach(drawMini);
  document.querySelectorAll("svg[data-taxmini]").forEach(drawTaxMini);
  if (!job && benchKey() !== bench.key) scheduleBench(); else updateEstimates();
  applyFieldIssues();
}

function renderVal(vals) {
  const order = { err: 0, warn: 1 };
  vals.sort((a, b) => order[a.sev] - order[b.sev]);
  const html = vals.length ? vals.map(v => `<li class="${v.sev}" data-action="goto" data-sec="${v.sec}"><span class="ic">${v.sev === "err" ? "!" : "▲"}</span><span>${v.text}</span><span class="sec">${SECTIONS.find(s => s.id === v.sec).title}</span></li>`).join("")
    : `<li class="ok"><span class="ic">✓</span><span>${tr("validation.noErrors")}</span></li>`;
  // #112: only rebuild if the messages change (otherwise a click on a message would be lost)
  if (html !== renderVal.html) { $("#val").innerHTML = html; renderVal.html = html; }
}

function renderKpis() {
  const s = lastSim, k = $("#kpis");
  // #336/AK2: the result in short in the folded strip
  const mini = $("#asideMini");
  if (mini) mini.textContent = !s ? tr("kpi.preview") : `${tr("kpi.moneyLasts")} ${s.depleted !== null ? tr("kpi.age") + ageStr(s.depleted) : tr("kpi.endOk")}`;
  if (!s) { k.innerHTML = `<div class="kpi bad"><div class="k">${tr("kpi.preview")}</div><div class="v">–</div><div class="s">${previewError ? tr("kpi.seeValidation") : tr("kpi.computing")}</div></div>`; return; }
  const last = s.total[s.total.length - 1], gap = s.shortfall?.[s.shortfall.length - 1] || 0, e = endM();
  k.innerHTML = `
    <div class="kpi"><div class="k">${tr("kpi.wealthAtRetire")}</div><div class="v">${s.totalAtRetire != null ? fmtMio(s.totalAtRetire) : "–"}</div><div class="s">${ymShow(i2ym(s.retireM))}</div></div>
    <div class="kpi ${last > 0 && !gap ? "good" : "bad"}"><div class="k">${shortfallLabel(tr("kpi.wealthAtEnd"), -gap)}</div><div class="v">${fmtMio(gap || last)}</div><div class="s">${tr("kpi.ageNominal", { e: ageStr(e) })}</div></div>
    <div class="kpi ${s.depleted !== null ? "bad" : "good"}"><div class="k">${tr("kpi.moneyLasts")}</div><div class="v">${s.depleted !== null ? tr("kpi.age") + ageStr(s.depleted) : tr("kpi.endOk")}</div><div class="s">${s.depleted !== null ? ymShow(i2ym(s.depleted)) : tr("kpi.wholePeriod")}</div></div>
    <div class="kpi"><div class="k">${s.minLiquid < 0 ? tr("kpi.maxShortfall") : tr("kpi.minLiquid")}</div><div class="v">${fmtMio(Math.abs(s.minLiquid))}</div><div class="s">${tr("kpi.ageAt", { minLiquidM: ageStr(s.minLiquidM) })}</div></div>`;
}

const css = n => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
function niceStep(max, n = 4) { const raw = max / n, p = Math.pow(10, Math.floor(Math.log10(raw || 1))); return [1, 2, 2.5, 5, 10].map(x => x * p).find(x => raw <= x); }

function renderChart(svgSel, tipSel, s) {
  const svg = $(svgSel); if (!svg) return;
  const W = svg.clientWidth || 360, H = svg.clientHeight || 250;
  svg.setAttribute("viewBox", `0 0 ${W} ${H}`);
  if (!s) { svg.innerHTML = ""; return; }
  const L = 48, Rr = 10, T = 10, Bm = 26, n = s.m.length;
  const maxV = Math.max(1, ...s.total), step = niceStep(maxV), top = Math.ceil(maxV / step) * step;
  const x = i => L + i / (n - 1) * (W - L - Rr), y = v => T + (1 - v / top) * (H - T - Bm);
  let g = "";
  for (let v = 0; v <= top + 1e-6; v += step) g += `<line x1="${L}" x2="${W - Rr}" y1="${y(v)}" y2="${y(v)}" stroke="${css("--grid")}"/><text x="${L - 6}" y="${y(v) + 4}" text-anchor="end" font-size="10.5" fill="${css("--muted")}">${fmtMio(v)}</text>`;
  for (let i = 0; i < n; i++) { const mm = s.m[i]; if (mm % 60 === 0) g += `<text x="${x(i)}" y="${H - 8}" text-anchor="middle" font-size="10.5" fill="${css("--muted")}">${mm / 12}</text>`; }
  // #114: Reference line at 0 as in the result charts
  g += `<line class="ref" x1="${L}" x2="${W - Rr}" y1="${y(0)}" y2="${y(0)}" stroke="${css("--text")}" stroke-opacity=".6" stroke-width="2"/>`;
  const stack = [s.pk, s.prop, s.liquid], cols = ["--c3", "--c2", "--c1"];
  let base = new Array(n).fill(0), areas = "";
  stack.forEach((arr, k) => {
    const topv = arr.map((v, i) => base[i] + v);
    const d = `M${topv.map((v, i) => `${x(i).toFixed(1)},${y(v).toFixed(1)}`).join("L")}L${base.map((v, i) => [i, v]).reverse().map(([i, v]) => `${x(i).toFixed(1)},${y(v).toFixed(1)}`).join("L")}Z`;
    areas += `<path d="${d}" fill="${css(cols[k])}" fill-opacity=".85"/>`;
    base = topv;
  });
  let ms = "";
  for (const m of state.milestones) { if (m.fixed) continue; const mm = msMonth(m.id), i = mm - s.m[0]; if (i > 0 && i < n) ms += `<line x1="${x(i)}" x2="${x(i)}" y1="${T}" y2="${H - Bm}" stroke="${css("--muted")}" stroke-dasharray="3 3" stroke-opacity=".6"/>`; }
  if (s.depleted !== null) { const i = s.depleted - s.m[0]; ms += `<line x1="${x(i)}" x2="${x(i)}" y1="${T}" y2="${H - Bm}" stroke="${css("--err")}" stroke-width="1.5"/>`; }
  svg.innerHTML = g + areas + ms + `<line id="hov" y1="${T}" y2="${H - Bm}" stroke="${css("--text")}" stroke-opacity=".5" visibility="hidden"/>`;
  svg.onmousemove = ev => {
    const r = svg.getBoundingClientRect(), px = (ev.clientX - r.left) * W / r.width;
    const i = clamp(Math.round((px - L) / (W - L - Rr) * (n - 1)), 0, n - 1), hov = svg.querySelector("#hov");
    hov.setAttribute("x1", x(i)); hov.setAttribute("x2", x(i)); hov.setAttribute("visibility", "visible");
    const tip = $(tipSel); tip.style.display = "block";
    tip.innerHTML = `${tr("chart.tip", { ymShow: ymShow(i2ym(s.m[i])), ageStr: ageStr(s.m[i]), money: fmtMoney(s.total[i]) })}${shortfallTip(-(s.shortfall?.[i] || 0))}<br><span style="color:var(--c1)">■</span> ${tr("chart.liquid", { money: fmtMoney(s.liquid[i]) })}<br><span style="color:var(--c2)">■</span> ${tr("chart.property", { money: fmtMoney(s.prop[i]) })}<br><span style="color:var(--c3)">■</span> ${tr("chart.pension", { money: fmtMoney(s.pk[i]) })}`;
    const left = x(i) * r.width / W; tip.style.left = (left > r.width / 2 ? left - tip.offsetWidth - 10 : left + 10) + "px"; tip.style.top = "8px";
  };
  svg.onmouseleave = () => { $(tipSel).style.display = "none"; svg.querySelector("#hov")?.setAttribute("visibility", "hidden"); };
}

/** #182/AK4: width of a text in pixels (the labels of the timeline are longer in French or Italian than estimated per character). */
const textCtx = document.createElement("canvas").getContext("2d");
function textWidth(text, size, weight = 400, el = document.body) {
  textCtx.font = `${weight} ${size}px ${getComputedStyle(el).fontFamily}`;
  return textCtx.measureText(text).width;
}

function renderTimeline() {
  const svg = $("#tl"), W = svg.clientWidth || 900, s0 = startM(), e = endM();
  $("#tlRange").textContent = Number.isFinite(s0) && e > s0 ? tr("timeline.range", { ymShow: ymShow(i2ym(s0)), ymShow2: ymShow(i2ym(e)), v: ((e - s0) / 12).toFixed(1) }) : tr("timeline.invalid");
  if (!(e > s0)) { svg.innerHTML = ""; return; }
  const P = 14, x = m => P + (m - s0) / (e - s0) * (W - 2 * P);
  /** Lane (row) per label: the first one free from the left; a new lane instead of overlapping (#182/AK4: longer texts). */
  const placeLane = (lanes, lx0, w) => { let k = lanes.findIndex(r => r < lx0 - 6); if (k < 0) k = lanes.push(-Infinity) - 1; lanes[k] = lx0 + w; return k; };
  const items = state.milestones.map(ms => ({ ms, m: msMonth(ms.id) })).filter(o => Number.isFinite(o.m)).sort((a, b) => a.m - b.m);
  const lanes = [-Infinity, -Infinity, -Infinity];
  for (const o of items) {
    o.when = `${ymShow(i2ym(o.m))} · ${ageStr(o.m)} ${tr("unit.yearsShort")}`; o.px = x(clamp(o.m, s0, e));
    o.w = textWidth(msLabel(o.ms), 11.5, 600, svg) + textWidth(" " + o.when, 11.5, 400, svg) + 6;
    o.anchorEnd = o.px + o.w > W - P; o.lx0 = o.anchorEnd ? o.px - o.w : o.px;
    o.lane = placeLane(lanes, o.lx0, o.w);
  }
  const base = 66 + (lanes.length - 3) * 15;
  let h = `<line x1="${P}" x2="${W - P}" y1="${base}" y2="${base}" stroke="${css("--border")}" stroke-width="4" stroke-linecap="round"/>`;
  const ret = refMonth(state.pension.pk.at);
  if (ret > s0 && ret < e) h += `<line x1="${x(ret)}" x2="${W - P}" y1="${base}" y2="${base}" stroke="${css("--accent")}" stroke-opacity=".35" stroke-width="4" stroke-linecap="round"/>`;
  for (let y = Math.ceil(s0 / 60) * 5; y * 12 <= e; y += 5) { const m = y * 12; h += `<line x1="${x(m)}" x2="${x(m)}" y1="${base + 4}" y2="${base + 9}" stroke="${css("--faint")}"/><text x="${x(m)}" y="${base + 21}" font-size="10.5" text-anchor="middle" fill="${css("--faint")}">${y} · ${Math.round(ageAt(m))} ${tr("unit.yearsShort")}</text>`; }
  for (const xx of state.flows.extras) { const m = ym2i(xx.date); if (m >= s0 && m <= e) h += `<rect x="${x(m) - 3.5}" y="${base - 3.5}" width="7" height="7" transform="rotate(45 ${x(m)} ${base})" fill="${css("--warn")}"><title>${tr("timeline.payout", { label: esc(xx.label), amount: fmtMoney(xx.amount), date: ymShow(xx.date), m: ageStr(m) })}</title></rect>`; }
  for (const ev of lastSim?.events || []) if (ev.tick) h += `<line x1="${x(ev.m)}" x2="${x(ev.m)}" y1="${base - 8}" y2="${base + 8}" stroke="${css("--c2")}" stroke-width="2.5"><title>${tr("timeline.event", { label: esc(ev.label), ymShow: ymShow(i2ym(ev.m)), m: ageStr(ev.m) })}</title></line>`;
  if (lastSim?.depleted != null) { const m = lastSim.depleted; h += `<line x1="${x(m)}" x2="${x(m)}" y1="${base - 9}" y2="${base + 9}" stroke="${css("--err")}" stroke-width="3"><title>${tr("timeline.depleted")}</title></line>`; }
  for (const { ms, when, px, w, anchorEnd, lx0, lane } of items) {
    const ly = 14 + lane * 15;
    h += `<g class="ms" data-action="ms-goto" data-id="${esc(ms.id)}"><line x1="${px}" x2="${px}" y1="${ly + 3}" y2="${base}" stroke="${css("--faint")}" stroke-width="1"/>
      <circle cx="${px}" cy="${base}" r="6" fill="${css(ms.fixed ? "--muted" : "--accent")}" stroke="${css("--panel")}" stroke-width="2"/>
      <text class="lbl" x="${anchorEnd ? px - 4 : px + 4}" y="${ly}" font-size="11.5" text-anchor="${anchorEnd ? "end" : "start"}" fill="${css("--text")}"><tspan font-weight="600">${esc(msLabel(ms))}</tspan> <tspan fill="${css("--muted")}">${when}</tspan></text>
      <rect x="${lx0}" y="${ly - 12}" width="${w}" height="16" fill="transparent"/></g>`;
  }
  // Property events (only with a simulation result): triangle below the line, label underneath, staggered.
  // Shape and position distinguish them from the milestones (circle on the line, label above).
  const pev = (lastSim?.propEvents || []).filter(o => o.m >= s0 && o.m <= e).sort((a, b) => a.m - b.m);
  const TL_EV = { purchase: tr("timeline.buy"), sale: tr("timeline.sell"), emergencySale: tr("timeline.emergency") }, compact = pev.length > 15;
  const evLanes = [-Infinity, -Infinity, -Infinity], top = base + 38;
  for (const o of pev) {
    const label = `${TL_EV[o.kind]} ${o.property} ${ymShow(i2ym(o.m))}`, w = textWidth(label, 11, 400, svg) + 6, px = x(o.m), color = css(o.kind === "emergencySale" ? "--warn" : "--ok");
    const anchorEnd = px + w > W - P, lx0 = anchorEnd ? px - w : px;
    const ly = top + placeLane(evLanes, lx0, w) * 14;
    h += `<g class="pev" data-kind="${o.kind}"><title>${tr("timeline.eventAge", { label: esc(label), m: ageStr(o.m) })}</title>
      ${compact ? "" : `<line x1="${px}" x2="${px}" y1="${base + 12}" y2="${ly - 9}" stroke="${color}" stroke-width="1" stroke-opacity=".6"/>`}
      <path d="M${px},${base + 3} l-5,9 h10 z" fill="${color}" stroke="${css("--panel")}" stroke-width="1.5"/>
      ${compact ? "" : `<text class="pelbl" x="${anchorEnd ? px - 4 : px + 4}" y="${ly}" font-size="11" text-anchor="${anchorEnd ? "end" : "start"}" fill="${color}">${esc(label)}</text>`}</g>`;
  }
  svg.setAttribute("height", pev.length && !compact ? top + evLanes.length * 14 - 4 : base + 30);
  svg.innerHTML = h;
}

/** Visible range per mini chart (month indices); without an entry the whole period. */
const miniZoom = {};
/** Shared by editor and result charts: zoom buttons, default «the first N years» and visible range. */
let ZOOMS;
onLanguage(() => ZOOMS = [["0", tr("zoom.all")], ...["10", "5", "2"].map(y => [y, `${y} ${tr("unit.yearsShort")}`])]);
const zoomButtons = (action, active, attrs = "") => ZOOMS.map(([y, l]) => `<button data-action="${action}" ${attrs} data-years="${y}" class="${String(active ?? 0) === y ? "on" : ""}">${l}</button>`).join("");
const presetZoom = years => (years ? { from: startM(), to: Math.min(endM(), startM() + years * 12), years } : null);
function zoomRange(z) {
  const s0 = startM(), e = endM();
  if (!z) return [s0, e];
  const span = clamp(z.to - z.from, 6, e - s0), from = clamp(z.from, s0, e - span);
  return [from, from + span];
}
const miniRange = path => zoomRange(miniZoom[path]);
function miniValue(t, v) { return t === "chfyear" ? fmtInt(v * 12) : t === "pct" ? fmtPct(v) + " %" : t === "months" ? `${v} ${tr("unit.monthsShort")}` : t === "years" ? `${v} ${tr("unit.yearsShort")}` : fmtInt(v); }
function drawMini(svg) {
  const path = svg.dataset.mini, ser = getP(path), t = svg.dataset.type;
  if (!ser || !(endM() > startM())) { svg.innerHTML = ""; return; }
  const [a, b] = miniRange(path), W = svg.clientWidth || 220, H = svg.clientHeight || 96, T = 14, Bm = 16;
  svg.setAttribute("viewBox", `0 0 ${W} ${H}`);
  // Exact steps: value at the start of the section and at every change within it.
  // #217: a straight line or table month by month.
  const changes = ser.mode === "timed" ? (ser.rows || []).map(r => refMonth(r.from)).filter(m => m > a && m <= b)
    : isNewForm(ser) ? Array.from({ length: Math.max(0, b - a) }, (_, i) => a + i + 1) : [];
  const pts = [a, ...[...new Set(changes)].sort((x, y) => x - y)], vals = pts.map(m => seriesAt(ser, m));
  const max = Math.max(...vals, 1e-9), min = Math.min(0, ...vals);
  const X = m => (m - a) / (b - a) * W, Y = v => T + (1 - (v - min) / (max - min || 1)) * (H - T - Bm);
  let d = `M0,${Y(vals[0])}`;
  pts.forEach((m, i) => { if (i > 0) d += `H${X(m).toFixed(1)}V${Y(vals[i]).toFixed(1)}`; });
  d += `H${W}`;
  const years = (b - a) / 12, step = years > 25 ? 10 : years > 10 ? 5 : years > 4 ? 2 : 1;
  let g = "";
  for (let y = Math.ceil(a / 12); y * 12 <= b; y++) {
    const x = X(y * 12);
    if (y % step === 0) g += `<line x1="${x}" x2="${x}" y1="${T}" y2="${H - Bm}" stroke="${css("--grid")}"/><text x="${x}" y="${H - 4}" font-size="9.5" text-anchor="middle" fill="${css("--faint")}">${y}</text>`;
    else if (years <= 4) g += `<line x1="${x}" x2="${x}" y1="${H - Bm - 3}" y2="${H - Bm}" stroke="${css("--faint")}"/>`;
  }
  for (const m of state.milestones) {
    if (m.fixed) continue;
    const mm = msMonth(m.id);
    if (mm > a && mm < b) g += `<line x1="${X(mm)}" x2="${X(mm)}" y1="${T}" y2="${H - Bm}" stroke="${css("--accent")}" stroke-opacity=".35" stroke-dasharray="2 3"><title>${esc(msLabel(m))}</title></line>`;
  }
  const dots = isNewForm(ser) ? "" : pts.slice(1).map((m, i) => `<circle cx="${X(m)}" cy="${Y(vals[i + 1])}" r="3" fill="${css("--accent")}"/>`).join("");
  svg.innerHTML = g + `<path d="${d}V${H - Bm}H0Z" fill="${css("--accent")}" fill-opacity=".12"/><path d="${d}" fill="none" stroke="${css("--accent")}" stroke-width="2"/>${dots}
    <text x="4" y="10" font-size="9.5" fill="${css("--muted")}" style="font-variant-numeric:tabular-nums">max ${miniValue(t, max)}</text>
    <line class="hov" y1="${T}" y2="${H - Bm}" stroke="${css("--text")}" stroke-opacity=".4" visibility="hidden"/>`;

  const tip = svg.parentElement.querySelector(".tip"), monthAt = ev => {
    const r = svg.getBoundingClientRect();
    return clamp(Math.round(a + (ev.clientX - r.left) / r.width * (b - a)), a, b);
  };
  const setZoom = (from, to) => {
    miniZoom[path] = { from, to, years: null };
    document.querySelectorAll(`[data-action="mini-zoom"][data-path="${path}"]`).forEach(x => x.classList.remove("on"));
    drawMini(svg);
  };
  svg.onwheel = ev => {
    ev.preventDefault();
    const c = monthAt(ev), f = ev.deltaY > 0 ? 1.25 : 0.8, span = clamp((b - a) * f, 6, endM() - startM());
    setZoom(c - (c - a) * span / (b - a), c - (c - a) * span / (b - a) + span);
  };
  svg.onmousedown = ev => {
    const x0 = ev.clientX, w = svg.getBoundingClientRect().width;
    svg.style.cursor = "grabbing";
    const move = e2 => { const dm = Math.round((x0 - e2.clientX) / w * (b - a)); setZoom(a + dm, b + dm); };
    const up = () => { svg.style.cursor = ""; window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", up);
  };
  svg.ondblclick = () => { delete miniZoom[path]; renderDerived(); document.querySelectorAll(`[data-action="mini-zoom"][data-path="${path}"]`).forEach(x => x.classList.toggle("on", x.dataset.years === "0")); };
  svg.onmousemove = ev => {
    if (ev.buttons) return;
    const m = monthAt(ev), hov = svg.querySelector(".hov");
    hov.setAttribute("x1", X(m)); hov.setAttribute("x2", X(m)); hov.setAttribute("visibility", "visible");
    tip.style.display = "block";
    tip.innerHTML = tr("mini.tip", { ymShow: ymShow(i2ym(m)), m: ageStr(m), v: miniValue(t, seriesAt(ser, m)) });
    const left = X(m) * svg.getBoundingClientRect().width / W;
    tip.style.left = (left > W / 2 ? left - tip.offsetWidth - 8 : left + 8) + "px"; tip.style.top = "4px";
  };
  svg.onmouseleave = () => { tip.style.display = "none"; svg.querySelector(".hov")?.setAttribute("visibility", "hidden"); };
}
function drawTaxMini(svg) {
  const t = getP("taxes." + svg.dataset.taxmini); if (!t.length) { svg.innerHTML = ""; return; }
  const xmax = Math.max(...t.map(r => r[0])) * 1.25 || 1, N = 100, vals = [];
  for (let i = 0; i <= N; i++) vals.push(rateAt(t, xmax * i / N));
  const ymax = Math.max(...vals, 1e-9), Y = v => 58 - v / ymax * 50;
  const d = vals.map((v, i) => `${i ? "L" : "M"}${i * 3},${Y(v).toFixed(2)}`).join("");
  svg.innerHTML = `<path d="${d}" fill="none" stroke="${css("--accent")}" stroke-width="2" vector-effect="non-scaling-stroke"/><text x="4" y="11" font-size="10" fill="${css("--muted")}">${tr("mini.rateUpTo", { ymax: fmtPct(ymax) })}</text>`;
}
