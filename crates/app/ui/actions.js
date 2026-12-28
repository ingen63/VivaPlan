// VivaPlan user interface: actions of buttons and menu, files and dialogs (#318; order of loading in index.html).
"use strict";

/**
 * Empty plan for «Neu» (#269/AK1: built by the engine, `blank_plan`, the same plan as `plan_open` with `new: true` of
 * the AI server). Starts in the current month of `now`.
 */
const blankPlan = (now = new Date()) => Engine.call("blank_plan", { start: i2ym(now.getFullYear() * 12 + now.getMonth()) });
Object.assign(ACTIONS, {
  goto: d => goto(d.sec),
  // #336/AK2, AK3: fold or open the preview; the choice is kept in the settings of the app
  "aside-toggle": () => {
    const folded = $(".layout").classList.contains("folded");
    if (!smallWindow()) Pref.set("previewFolded", !folded); // #499/AK3: over the content the choice is not kept
    asideForced = folded && window.innerWidth < ASIDE_NEED;
    renderDerived();
  },
  // #249/AK7: from the warning to the field «Steuerwert» of the property in the card «Abzüge vom Vermögen»
  "wtax-edit": d => {
    wtax.open = true; renderSection();
    const el = $(`#tax-wealth-deductions [data-wtax-field="${d.i}"] select`);
    if (el) { el.scrollIntoView({ block: "center" }); el.focus(); }
  },
  // #273/AK3: an existing plan takes over the default tax value for properties without an own tax value
  "tax-value-default": () => { state.realestate.defaultTaxValue = true; markDirty(); renderSection(); },
  "ms-goto": d => { flashId = d.id; goto("milestones"); flashId = null; },
  set: d => { setP(d.path, d.value); markDirty(); renderSection(); if (d.path === "returns.source") refreshSeriesInfo(); },
  // #100: follow the suggested values of the stock index again
  "param-suggest": () => { state.returns.parametric.auto = true; followSuggestion(); markDirty(); renderSection(); },
  "series-mode": d => {
    const s = seriesDef(d.path); if (s.mode === d.mode) return;
    setP(d.path, convertSeries(s, d.mode)); markDirty(); renderSection();
  },
  // #243: a further support point one year after the last one, with its value
  "point-add": d => {
    const pts = getP(d.path), last = pts[pts.length - 1];
    if (!last) pts.push({ at: "start", value: 0 });
    else if (last.age != null) pts.push({ ...last, age: Math.round((last.age + 1) * 100) / 100 });
    else { const m = pointMonth(last); pts.push({ at: i2ym((Number.isFinite(m) ? m : startM()) + 12), value: last.value }); }
    markDirty(); renderSection();
  },
  "row-add": d => { const rows = getP(d.path), last = rows[rows.length - 1]; keepYearly(d.path, () => rows.push({ from: i2ym(Math.max(startM(), refMonth(last?.from ?? "start") === Infinity ? startM() : refMonth(last?.from ?? "start")) + 12), value: last?.value ?? 0 })); markDirty(); renderSection(); },
  "row-del": d => {
    keepYearly(d.path, () => getP(d.path).splice(+d.i, 1));
    if (d.path === "taxes.deductions") { dedExtraShown.clear(); dedDetailsOpen.clear(); } // #241: indexes shift
    markDirty(); renderSection();
  },
  "list-del": d => {
    if (d.path === "realestate.properties") {
      const id = state.realestate.properties[+d.i].id;
      const users = state.realestate.properties.filter(q => q.buy === "afterSale:" + id || q.from === "afterSale:" + id);
      if (users.length) return toast(tr("actions.stillUsedBy", { map: users.map(q => q.name).join(", ") }));
    }
    getP(d.path).splice(+d.i, 1); markDirty(); renderSection();
  },
  // #271: care home of a person on or off (default: entry at 85, 9 000 per month, no sale)
  "care-toggle": d => {
    const p = state.household.persons[+d.n];
    if (p.careHome) delete p.careHome; else p.careHome = { age: 85, monthly: 9000, sell: false };
    markDirty(); renderSection();
  },
  "extra-add": () => { state.flows.extras.push({ date: i2ym(startM() + 12), amount: -10000, label: tr("actions.newAmount") }); markDirty(); renderSection(); },
  "tax-add": d => { const t = getP("taxes." + d.key), last = t[t.length - 1] || [0, 0]; t.push([last[0] * 2 || 100000, last[1]]); markDirty(); renderSection(); },
  "ms-add": () => { state.milestones.splice(state.milestones.length - 1, 0, { id: "ms" + Date.now().toString(36), name: tr("actions.newMilestone"), kind: "date", date: i2ym(startM() + 60) }); markDirty(); renderSection(); },
  "ms-del": async d => {
    const ms = state.milestones[+d.i];
    if (!ms || msLocked(ms)) return;
    const refs = milestoneRefs(ms.id);
    if (!refs.length) { state.milestones.splice(+d.i, 1); markDirty(); renderSection(); return; }
    const m = msMonth(ms.id);
    if (!Number.isFinite(m)) return toast(tr("actions.noValidDate", { name: msLabel(ms) }));
    const date = i2ym(m), sections = [...new Set(refs.map(r => r.section))];
    const ok = await ask(tr("actions.deleteMilestone"), `${tr("actions.usedIn", { name: esc(msLabel(ms)), length: refs.length })} ${refs.length === 1 ? tr("actions.input") : tr("actions.inputs")} ${tr("actions.usedInTail", { esc: sections.map(esc).join(", "), date: ymShow(date) })}`, null, tr("actions.deleteAndSwitch"));
    if (!ok) return;
    History.commit();
    for (const r of refs) r.parent[r.key] = date;
    // Time series: same point in time in several rows → the later row applies
    let dups = 0;
    const fix = o => {
      if (!o || typeof o !== "object") return;
      if (o.mode === "timed" && Array.isArray(o.rows) && o.rows.some(r => r.from === date)) {
        const last = new Map(); o.rows.forEach((r, i) => last.set(refMonth(r.from), i));
        const keep = o.rows.filter((r, i) => last.get(refMonth(r.from)) === i);
        dups += o.rows.length - keep.length; o.rows = keep;
      }
      for (const [k, v] of Object.entries(o)) if (!(o === state && k === "milestones")) fix(v);
    };
    state.milestones.splice(+d.i, 1);
    fix(state);
    markDirty(); History.commit(); renderSection();
    toast(`${refs.length} ${refs.length === 1 ? tr("actions.input") : tr("actions.inputs")} ${tr("actions.switchedTo", { date: ymShow(date) })}${dups ? ` ${tr("actions.duplicateDate", { dups })}` : ""}`);
  },
  "p3a-add": d => { state.pillar3a.push(newAccount(d.person)); markDirty(); renderSection(); },
  "p3a-payout-add": d => {
    // #55, #467: one year after the last row (without a row: earliest allowed month, 5 years before the reference age),
    // at most at the end of the pillar 3a; amount = balance according to the preview at that point in time after the
    // earlier payouts, rounded down to 1'000.
    const a = state.pillar3a[+d.k], earliest = p3aEarliest(a.person), end = p3aEnd(a.person);
    const s0 = startM(), months = a.payouts.map(x => payoutMonth(x, a.person)).filter(Number.isFinite);
    let m = months.length ? Math.max(...months) + 12 : Math.max(s0, Number.isFinite(earliest) ? earliest : s0);
    if (Number.isFinite(end)) m = Math.min(m, end);
    const last = a.payouts.at(-1), row = { use: "wealth" };
    if (last?.kind === "age") Object.assign(row, { kind: "age", years: Math.round(ageAt(m, a.person) * 100) / 100 }); else row.date = i2ym(m);
    const bal = p3aViewOf(a.person)?.balances?.[m - s0];
    if (Number.isFinite(bal) && bal >= 1000) row.amount = Math.floor(bal / 1000) * 1000;
    a.payouts.push(row);
    markDirty(); renderSection();
  },
  settings: d => showSettings(d?.tab),
  "partner-add": () => {
    const a = state.household.persons[0], id = a.id === "B" ? "C" : "B";
    state.household.persons.push({ id, name: tr("general.person2"), birth: a.birth });
    state.partner = newPartner();
    // #250: new plans start unmarried; a couple starts married as before (the box can be cleared)
    state.household.married = true;
    const at = state.milestones.length - 1;
    state.milestones.splice(at, 0, { id: "retire2", kind: "age", person: id, years: 65 }, { id: "ahv2", kind: "age", person: id, years: 65 });
    markDirty(); renderSection();
  },
  "partner-del": () => {
    const b = state.household.persons[1], saved = state.partner;
    state.partner = null;
    const own = state.milestones.filter(m => m.kind === "age" && m.person === b.id);
    const used = own.find(m => countRefs(m.id));
    if (used) { state.partner = saved; return toast(tr("actions.usedReplaceFirst", { name: msLabel(used) })); }
    state.milestones = state.milestones.filter(m => !own.includes(m));
    // #250: the tables for married couples stay with «Verheiratet» (they also apply to a single person)
    state.household.persons.splice(1, 1); delete state.partner; if (!state.household.married) delete state.taxes.couple;
    state.pillar3a = state.pillar3a.filter(a => a.person !== b.id);
    markDirty(); renderSection();
  },
  // #272/AK6: switch a plan with own tables to the place of residence (undo like every change); the estimate of the
  // first year with the own tables stays for the hint «vorher, nachher» after the choice of the municipality
  "tax-to-location": () => {
    const before = taxEstimates.find(e => e.kind === "first");
    taxSwitch = before ? { amount: before.amount } : null;
    state.taxes.mode = "location"; state.taxes.location ??= { canton: "", church: "none" };
    // #131/AK4: in the mode «Wohnort» the proposal of the canton is the default (rows without an own value)
    for (const r of state.taxes.deductions ?? []) if (r.kind !== "canton" && !r.amount && !r.rate) { r.kind = "canton"; delete r.amount; delete r.rate; }
    taxOpen.settings = null;
    markDirty(); renderSection();
    $("#tax-muni")?.focus();
  },
  // #151/AK1: add a place of residence one year after the last row (canton and church of the last row, the
  // municipality is to be chosen); removing the last further row removes `relocations` from the file
  "loc-add": () => {
    const rows = locRows(), last = rows[rows.length - 1], lm = refMonth(last.from ?? "start");
    (state.taxes.relocations ??= []).push({ from: i2ym(Math.max(startM(), Number.isFinite(lm) ? lm : startM()) + 12), canton: last.loc.canton ?? "", church: last.loc.church ?? "none" });
    markDirty(); renderSection();
  },
  // #285: tax multipliers by hand (from the tax bill): the check box adds or removes `multipliers` of the row
  "loc-hand": d => {
    const loc = getP(d.loc) ?? (setP(d.loc, {}), getP(d.loc));
    if (loc.multipliers) delete loc.multipliers; else loc.multipliers = {};
    markDirty(); renderSection();
  },
  "loc-del": d => {
    state.taxes.relocations.splice(+d.i, 1);
    if (!state.taxes.relocations.length) delete state.taxes.relocations;
    markDirty(); renderSection();
  },
  // #131: store the shown rows to change them; add a row one year after the last one
  "ded-edit": () => { state.taxes.deductions = structuredClone(dedImplicit()); if (!state.taxes.deductions.length) state.taxes.deductions.push({ from: "start", kind: "own", amount: 0, rate: 0 }); markDirty(); renderSection(); },
  "ded-extra-show": d => { dedExtraShown.add(+d.i); renderSection(); },
  "ded-add": () => {
    const rows = state.taxes.deductions, last = rows[rows.length - 1], lm = refMonth(last?.from ?? "start");
    rows.push({ from: i2ym(Math.max(startM(), Number.isFinite(lm) ? lm : startM()) + 12), ...(isLocation(state) ? { kind: "canton" } : { kind: "own", amount: 0, rate: 0 }) });
    markDirty(); renderSection();
  },
  // #230/AK2: one-off deduction in the year after the start
  // #231/AK1: also for the deductions from wealth (`data-key` oneOffWealthDeductions)
  "ded-oneoff-add": d => {
    (state.taxes[d.key || "oneOffDeductions"] ??= []).push({ year: Math.floor(startM() / 12) + 1, label: tr("deductions.newOneOff"), amount: 0 });
    markDirty(); renderSection();
  },
  // #275/AK2: «Einkauf als Abzug erfassen» in the card of the pension fund: a one-off deduction (#230) in the year
  // after the start (the plan has no date of the buy-in; the year is to be set), then the section «Steuern» with the
  // year field of the new row focused
  "pk-buyin": d => {
    const who = state.partner ? state.household.persons[+d.n]?.name : "";
    const list = (state.taxes.oneOffDeductions ??= []), row = { year: Math.floor(startM() / 12) + 1, label: who ? tr("pension.buyInLabelWho", { who }) : tr("pension.buyInLabel"), amount: 0 };
    list.push(row);
    markDirty(); goto("taxes");
    const year = $(`#tax-oneoff [data-oneoff-row="${list.indexOf(row)}"] input`); // #343: the row stands sorted
    year?.scrollIntoView({ block: "center" }); year?.focus(); year?.select?.();
  },
  // #231/AK1: first row from the start, each further one a year after the previous one
  "wded-add": () => {
    const rows = (state.taxes.wealthDeductions ??= []), last = rows[rows.length - 1], lm = refMonth(last?.from ?? "start");
    rows.push({ from: last ? i2ym(Math.max(startM(), Number.isFinite(lm) ? lm : startM()) + 12) : "start", amount: 0 });
    markDirty(); renderSection();
  },
  "ded-calc-apply": d => {
    const v = dedCalcValue(), i = +($("#ded-calc-row")?.value ?? d.i), r = state.taxes.deductions?.[i];
    if (!Number.isFinite(v) || !r) return toast(tr("deductions.calcMissing"));
    Object.assign(r, { kind: "own", amount: Math.round(v), rate: r.rate ?? 0 }); delete r.taxBill; markDirty(); renderSection();
  },
  "taxbill-open": () => taxBillOpen(),
  "couple-tax": () => {
    if (state.taxes.couple) delete state.taxes.couple;
    else state.taxes.couple = { income: structuredClone(state.taxes.income), wealth: structuredClone(state.taxes.wealth), capital: structuredClone(state.taxes.capital) };
    markDirty(); renderSection();
  },
  pstat: d => {
    const p = state.realestate.properties[+d.i]; p.status = d.v;
    if (d.v === "rent") { p.from ??= "retire"; p.rent ??= 2000; }
    else { p.price ??= 800000; p.fixCosts ??= 400; p.inflation ??= true; p.mortgage ??= newMortgage(); }
    if (d.v === "owned") { p.worth ??= p.price; p.sell ??= "never"; p.mortgage.tranches.forEach(t => { t.start ??= i2ym(startM()); }); }
    if (d.v === "planned") { p.buy ??= "retire"; p.sell ??= "never"; }
    markDirty(); renderSection();
  },
  "prop-add": () => { state.realestate.properties.push({ id: newPropId(), name: tr("actions.newProperty"), status: "planned", buy: "retire", sell: "never", price: 800000, fixCosts: 400, mortgage: newMortgage() }); markDirty(); renderSection(); },
  "period-add": d => { const ps = state.realestate.properties[+d.i].mortgage.tranches[+d.t].periods, last = ps[ps.length - 1]; ps.push(newPeriod(last ? { ...last, term: 5 } : {})); markDirty(); renderSection(); },
  "tranche-add": d => {
    const p = state.realestate.properties[+d.i], ts = p.mortgage.tranches;
    ts.push({ name: tr("actions.trancheN", { v: ts.length + 1 }), amount: 100000, ...(p.status === "owned" ? { start: i2ym(startM()) } : {}), after: "renew", periods: [newPeriod()] });
    markDirty(); renderSection();
  },
  "sweep-add": () => { const sp = SWEEP_PARAMS.find(p => !state.scenarios.sweeps.some(s => s.param === p.id)) || SWEEP_PARAMS[0]; state.scenarios.sweeps.push({ param: sp.id, from: sp.def[0], to: sp.def[1], step: sp.def[2] }); markDirty(); renderSection(); },
  json: () => { $("#dlgPre").textContent = JSON.stringify(state, null, 2); $("#dlg").showModal(); },
  close: () => $("#dlg").close(),
  copy: () => { navigator.clipboard?.writeText(JSON.stringify(state, null, 2)).then(() => toast(tr("actions.copied")), () => toast(tr("actions.copyFailed"))); },
  download: () => download(),
  new: async () => {
    if (!await confirmDiscard()) return;
    await adopt(await blankPlan(), false); setFile(null); History.reset(); goto("general"); refreshSeriesInfo();
  },
  open: async () => {
    if (Engine.web) return Engine.web.files.open(); // #500
    if (!Engine.inApp) return $("#fileInput").click();
    if (!await confirmDiscard()) return;
    try { await showOpened(await Engine.call("open_plan")); } catch (e) { toast(errText(e)); }
  },
  save: () => save(false),
  saveas: () => save(true),
  import: async () => {
    if (!Engine.inApp) return toast(tr("actions.importAppOnly"));
    if (!await confirmDiscard()) return;
    const y = await ask(tr("actions.importTitle"), tr("actions.importStartYear"), String(new Date().getFullYear()));
    if (!y) return;
    if (!/^\d{4}$/.test(y)) return toast(tr("actions.enterYear"));
    try {
      const r = await Engine.call("import_legacy", { startYear: +y }); if (!r) return;
      const notes = [...r.notes, ...await adopt(r.plan)]; setFile(null, true); History.reset(); goto("general"); refreshSeriesInfo();
      if (notes.length) await inform(tr("actions.importNotes"), notes.map(n => `<p>${esc(msgText(n))}</p>`).join(""));
    } catch (e) { toast(errText(e)); }
  },
  "import-shiller": () => importData("import_shiller", tr("actions.shiller"),
    tr("actions.shillerHint")),
  "import-snb": () => importData("import_snb", tr("actions.snb"),
    tr("actions.snbHint")),
  run: () => runSimulation(),
  help: () => command("help"),
  about: () => command("about"),
  // #498: entries of the menu «Hilfe» in the navigation of the web version
  command: d => command(d.command),
  // #237: external address from the fixed list (links.json), e.g. the donation link
  link: d => openLink(d.link),
  // #240: introductory video in the language set (data-video: 2min or 10min)
  video: d => openLink(videoLink(d.video)),
  // #61/AK4: from the dialog «Über VivaPlan» to the full disclaimer in the help
  "about-disclaimer": () => { $("#ask").close(); Help.show("disclaimer"); },
  back: () => showResults(false),
  detail: d => showDetail(+d.p),
  rtab: d => { setResultTab(d.tab); renderResults(lastRun); },
  // #265: a chosen variation step of several runs needs the runs of the other order
  real: d => { realView = d.v === "1"; if (!compareOpen && variationSel && lastRun?.batch && lastRun.scenarios) pickBatchVariation(variationSel); else redrawResults(); },
  "surv-scale": d => { survFull = d.v === "0"; redrawResults(); },
  // #115: Tabs and selections in the comparison
  "cmp-tab": d => { compareTab = d.tab; compareRuns(); },
  "cmp-liquid": d => { cmpLiquid = d.v; compareRuns(); },
  "cmp-flow": d => { cmpFlow = d.v; compareRuns(); },
  "cmp-p": d => { cmpP = +d.p; compareRuns(); },
  // #118: first click ascending, each further one reverses the direction
  "cmp-sort": d => { cmpSort = cmpSort?.col === d.col ? { col: d.col, dir: -cmpSort.dir } : { col: d.col, dir: 1 }; compareRuns(); },
  "bk-toggle": d => { bucketOpen.has(d.y) ? bucketOpen.delete(d.y) : bucketOpen.add(d.y); renderResults(lastRun); },
  "info-toggle": (d, el) => { const open = !el.classList.contains("open"); document.querySelectorAll(".infopop.open").forEach(x => x.classList.remove("open")); if (open) el.classList.add("open"); },
  "year-csv": () => saveYearCsv(),
  "tax-cols": () => { showTaxCols = !showTaxCols; Pref.set("showTaxCols", showTaxCols); renderResults(lastRun); },
  comp: d => { compPercent = d.v === "1"; renderResults(lastRun); },
  // #122: applies in the single result and in the comparison
  mkt: d => { mktPct = d.v === "pct"; redrawResults(); },
  "mkt-log": d => { mktLog = d.v === "1"; redrawResults(); },
  // Zoom of the result charts: applies to all tabs and is kept when switching
  "var-opt": () => { const o = Optimum.find(lastRun?.scenarios, 50); if (o) pickVariation(o.items.map(it => it.grid)); },
  "var-plan": () => pickVariation(state.scenarios.sweeps.map(() => null)),
  "res-zoom": d => { stepZoom(+d.years); redrawResults(); },
  "mini-zoom": d => {
    const y = +d.years;
    if (y) miniZoom[d.path] = presetZoom(y);
    else delete miniZoom[d.path];
    document.querySelectorAll(`[data-action="mini-zoom"][data-path="${d.path}"]`).forEach(x => x.classList.toggle("on", x.dataset.years === d.years));
    renderDerived();
  }
});
/** Takes over an opened plan ({path, plan}) into the editor. */
async function showOpened(r) {
  if (!r) return;
  const notes = await adopt(r.plan); setFile(r.path); History.reset(); goto("general"); refreshSeriesInfo();
  toast(tr("file.opened", { path: baseName(r.path) }));
  await showNotes(notes);
  await reserveNotice(state);
}
// #44: Double-click on a plan in the Finder while the app is running.
if (window.__TAURI__?.event) window.__TAURI__.event.listen("open-file", async ev => {
  if (!await confirmDiscard()) return;
  try { await showOpened(await Engine.call("open_path", { path: ev.payload })); } catch (e) { toast(errText(e)); }
});
/** #227: «Datei → Zuletzt geöffnet → ‹Planung›»: same question as «Öffnen …»; a file that no longer exists is reported
 *  (the app removes it from the list). */
async function openRecent(index) {
  if (!await confirmDiscard()) return;
  try {
    const r = await Engine.call("open_recent", { index });
    if (r?.missing) return toast(tr("file.recentMissing", { file: r.missing }));
    if (r?.opened) await showOpened(r.opened);
  } catch (e) { toast(errText(e)); }
}
/** #481: Text key of the plan without a file: «Beispielplanung» while the example plan is loaded, otherwise «Neue Planung». */
const unnamedKey = () => exampleOpen ? "example.name" : "shortcuts.new";
/** #44: Window title «VivaPlan - ‹file name›»; without a file «VivaPlan - Beispielplanung» or «VivaPlan - Neue Planung» (#481). */
function showTitle(name) {
  const label = name || tr(unnamedKey());
  document.title = `VivaPlan - ${label}`;
  if (Engine.inApp) Engine.call("set_window_title", { path: currentPath, name: label }).catch(() => {});
}
/** File name in the header; without a file «Beispielplanung» or «Neue Planung» in the current language (#170, #481). */
function showFileName(name) {
  const el = $("#fileName");
  if (name) { delete el.dataset.i18n; el.textContent = name; } else { el.dataset.i18n = unnamedKey(); el.textContent = tr(unnamedKey()); }
}
/** #170: After a change of language everything is drawn again in the new language; plan, unsaved changes and the
 *  view (section, results tab, time range) stay as they are. */
function redrawTexts() {
  if (!state) return;
  showDirty();
  // #481: window title in the new language; a file opened in the browser keeps its name (header without data-i18n)
  showTitle(currentPath ? baseName(currentPath) : $("#fileName").dataset.i18n ? null : $("#fileName").textContent);
  $("#disclaimerText").textContent = DISCLAIMER_SHORT;
  $("#nav").innerHTML = ""; // built again with the section titles by renderSection → refresh
  renderSection();
  Steps.render();
  requestPreview(); // #470: the texts of the preview (engine events) are fixed in the language of the computation
  if (!$("#results").hidden) {
    if (compareOpen) compareRuns();
    else if (lastRun) renderResults(lastRun);
    else openRuns();
  }
}
I18n.onChange(redrawTexts);
/** `example`: the plan without a file is the example plan (#481); any other plan ends that state. */
function setFile(path, isDirty = false, example = false) {
  Engine.web?.files.replaced(); // #500
  currentPath = path; dirty = isDirty; exampleOpen = !path && example;
  if (!isDirty && typeof History !== "undefined" && state) History.markSaved(); // #474
  showTitle(path ? baseName(path) : null);
  showFileName(path ? baseName(path) : null);
  showDirty();
  pushDirty();
}
async function confirmDiscard() {
  return !dirty || !!await ask(tr("quit.title"), tr("file.discardText"));
}
async function save(as) {
  if (Engine.web) return Engine.web.files.save(as); // #500
  if (!Engine.inApp) { download(); setFile(currentPath, false, exampleOpen); return; }
  try {
    const p = await Engine.call("save_plan", { plan: planForFile(state), path: as ? null : currentPath });
    if (!p) return;
    setFile(p); toast(tr("file.saved", { p: baseName(p) }));
  } catch (e) { toast(errText(e)); }
}
/** Own dialog (instead of prompt/confirm). With `value` there is an input field; `info` shows only «OK» (#484). */
async function ask(title, html, value = null, okLabel = "OK", discardLabel = null, info = false) {
  const d = $("#ask"), inp = $("#askInput"), dis = d.querySelector('button[value="discard"]'), ok = d.querySelector('button[value="ok"]');
  dis.hidden = !discardLabel; if (discardLabel) dis.textContent = discardLabel;
  d.querySelector('button[value="cancel"]').hidden = info;
  ok.textContent = okLabel;
  $("#askTitle").textContent = title; $("#askText").innerHTML = html;
  inp.hidden = value === null; inp.value = value ?? "";
  const closed = dialogClosed(d);
  if (value !== null) inp.select(); else if (info) ok.focus(); // #484/AK1: Return closes, even with a link in the text
  const v = await closed;
  return v === "discard" ? "discard" : v === "ok" ? (value === null ? true : inp.value.trim()) : null;
}
/** #484: pure information without a decision: a single button «OK»; Esc and Return close. */
function inform(title, html) { return ask(title, html, null, tr("page.ok"), null, true); }
/** Download of a text. The address stays valid for a while: Safari on iPhone and iPad asks first and reads it only then. */
function downloadFile(text, name, type) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([text], { type }));
  a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 600_000);
}
/** File name proposed for the plan, from its name. */
const planFileName = () => ((state.project.name || "").replace(/[^\w\-äöüÄÖÜ ]/g, "").trim() || tr("file.defaultName")) + ".vplan";
const download = () => downloadFile(JSON.stringify(planForFile(state), null, 2), planFileName(), "application/json");
Object.assign(ACTIONS, { "job-cancel": jobCancel });
document.addEventListener("change", e => { if (/^opt(S)?-/.test(e.target.id || "")) readOptCfg(); });
document.addEventListener("click", e => {
  // A click outside closes open info popups; inside the popup text stays selectable and copyable.
  if (!e.target.closest(".infopop")) document.querySelectorAll(".infopop.open").forEach(x => x.classList.remove("open"));
  if (e.target.closest(".infobody")) return;
  const el = e.target.closest("[data-action]"); if (!el) return;
  const fn = ACTIONS[el.dataset.action]; if (!fn) return;
  // Checkboxes keep their state (preventDefault would reset the tick).
  if (el.type !== "checkbox") e.preventDefault();
  fn(el.dataset, el);
});
/** Opens a plan file that the browser gives; `handle`: the file for saving again (#500, web version). */
async function openPlanFile(f, handle = null) {
  try {
    const obj = JSON.parse(await f.text());
    // #44: old format id pensionsplaner/1 stays readable (legacy: RetirementPlanner). #144: another format id comes
    // from a newer version and is rejected with its own message.
    if (typeof obj?.format === "string" && !KNOWN_FORMATS.includes(obj.format)) throw Object.assign(new Error(unknownFormatText(obj.format)), { unknownFormat: true });
    if (!KNOWN_FORMATS.includes(obj?.format)) throw 0;
    const notes = await adopt(obj); setFile(Engine.web ? f.name : null); Engine.web?.files.opened(handle);
    History.reset(); showFileName(f.name); showTitle(f.name); goto("general"); refreshSeriesInfo();
    toast(tr("file.opened", { path: f.name }));
    await showNotes(notes);
    await reserveNotice(state);
    await Engine.web?.series.offer(); // #503
  } catch (err) { toast(err?.unknownFormat ? err.message : tr("file.notProject")); }
}
$("#fileInput").addEventListener("change", async e => {
  const f = e.target.files[0]; if (!f) return;
  await openPlanFile(f);
  e.target.value = "";
});
let drawnWidth = window.innerWidth;
window.addEventListener("resize", () => {
  // #499/AK7: on small devices the keyboard and the address bar change only the height: nothing to draw again
  if (smallWindow() && window.innerWidth === drawnWidth) return;
  drawnWidth = window.innerWidth;
  renderDerived(); if (lastRun) renderResults(lastRun);
});
