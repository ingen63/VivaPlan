// VivaPlan user interface: welcome, first steps and start of the page (last script of the user interface, before help.js) (#318; order of loading in index.html).
"use strict";

// ---------- Welcome (#70) and first steps (#71) ----------
/** #184: Example plan with its names in the language of the user interface. */
const localExample = plan => localizeExample(plan, key => tr(key));
const examplePlan = async () => localExample(await Engine.call("example_plan"));
/** Loads the example plan as a new, unsaved plan (after asking if there are unsaved changes). */
async function loadExample() {
  if (!await confirmDiscard()) return false;
  await adopt(await examplePlan(), false); setFile(null, false, true); History.reset(); goto("general"); refreshSeriesInfo();
  return true;
}
/**
 * Welcome dialog: at the very first start and via «Hilfe → Willkommen …». Esc or closing leaves everything as it is
 * (at the first start that is the example plan, i.e. like «Beispiel erkunden», only without help).
 */
async function showWelcome() {
  const d = $("#welcome"); if (d.open) return;
  const choice = await dialogClosed(d);
  if (choice === "blank") return ACTIONS.new();
  if (choice !== "explore" && choice !== "own") return;
  if (!await loadExample()) return;
  if (choice === "explore") return Help.show("start");
  Steps.reset();
}
/** Steps of the checklist: the sections of the quick start and finally «Simulation starten». */
let STEPS;
onLanguage(() => STEPS = [["general", "s-general"], ["milestones", "s-milestones"], ["pension", "s-pension"], ["flows", "s-flows"],
  ["wealth", "s-wealth"], ["returns", "s-returns"], ["taxes", "s-taxes"], ["run", "quickstart"]]
  .map(([id, topic]) => ({ id, topic, title: SECTIONS.find(s => s.id === id)?.title ?? tr("shortcuts.run") })));
/**
 * Checklist «Erste Schritte». The progress applies to the user (setting «firstSteps»), not to a plan.
 * A section is done as soon as a value in it was changed or it was ticked by hand; undo does not remove the
 * tick. «Simulation starten» is done after a simulation without cancel.
 */
const Steps = {
  get() {
    const v = Pref.get("firstSteps", null) || {};
    return { done: Array.isArray(v.done) ? v.done.filter(id => STEPS.some(s => s.id === id)) : [], hidden: v.hidden === true, complete: v.complete === true };
  },
  put(v, open) { Pref.set("firstSteps", v); this.render(open); },
  /** Ticks a step; if all are done with it, a notice appears once and the list collapses. */
  mark(id, on = true) {
    const v = this.get();
    if (on === v.done.includes(id)) return;
    v.done = on ? [...v.done, id] : v.done.filter(x => x !== id);
    const all = STEPS.every(s => v.done.includes(s.id));
    if (all && !v.complete) { v.complete = true; toast(tr("steps.allDone")); return this.put(v, false); }
    this.put(v);
  },
  show() { const v = this.get(); v.hidden = false; this.put(v, true); this.reveal(); },
  hide() { const v = this.get(); v.hidden = true; this.put(v); },
  reset() { this.put({ done: [], hidden: false, complete: false }, true); this.reveal(); },
  /** The list sits below the preview and key figures, often outside the visible area: scroll there, focus on the header. */
  reveal() {
    const el = $("#steps"); if (!el || el.hidden) return;
    if (smallWindow()) openPreview(); // #499
    el.scrollIntoView({ block: "nearest" });
    el.querySelector("summary")?.focus({ preventScroll: true });
  },
  /** `open`: expanded (true), collapsed (false) or as before (undefined; default: open until everything is done). */
  render(open) {
    const el = $("#steps"); if (!el) return;
    const v = this.get(), was = el.querySelector("details");
    if (open === undefined) open = was ? was.open : !v.complete;
    el.hidden = v.hidden;
    el.innerHTML = `<details${open ? " open" : ""}><summary>${tr("steps.title")} <span class="prog" id="stepsProg">${tr("steps.progress", { length: v.done.length, length2: STEPS.length })}</span>
      <button type="button" class="x" data-action="steps-hide" title="${tr("steps.hideTitle")}" aria-label="${tr("steps.hideLabel")}">✕</button></summary>
      <ol>${STEPS.map((s, i) => { const done = v.done.includes(s.id); return `<li class="${done ? "done" : ""}" data-step="${s.id}">
        <input type="checkbox" data-action="steps-check" data-step="${s.id}"${done ? " checked" : ""} aria-label="${tr("steps.doneLabel", { title: esc(s.title) })}">
        <a data-action="steps-go" data-step="${s.id}">${i + 1}. ${esc(s.title)}</a><button type="button" class="hq" data-help="${s.topic}" title="${tr("steps.helpTitle")}" aria-label="${tr("steps.helpLabel")}">ⓘ</button></li>`; }).join("")}</ol>
      ${v.complete ? `<p class="stepsdone">${tr("steps.doneAll")}</p>` : ""}</details>`;
  },
};
/** A change in the editor ticks the section in which it happens. */
function stepTouched() {
  if ($(".layout").hidden || !STEPS.some(s => s.id === current)) return;
  if (!Steps.get().done.includes(current)) Steps.mark(current);
}
Object.assign(ACTIONS, {
  "steps-hide": () => Steps.hide(),
  "steps-check": (d, el) => Steps.mark(d.step, el.checked),
  "steps-go": d => d.step === "run" ? runSimulation() : goto(d.step),
  "help-topic": d => Help.show(d.topic),
  "ai-copy": aiCopy,
  "ai-folder": aiFolder,
  "mcpb-install": mcpbInstall,
  "ai-help": d => { $("#ask").close(); Help.show(d.topic); },
});

// ---------- Start ----------
(async () => {
  const initial = location.hash.slice(1).split("/");
  if (Engine.web) $("#importBtn").remove(); // #498
  await Pref.load();
  applyFold();
  Theme.apply();
  showTaxCols = Pref.get("showTaxCols", false) === true;
  if (SECTIONS.some(s => s.id === initial[0])) current = initial[0];
  let startup = null;
  try {
    // #396: defaults of the settings first; the engine calls with a plan send the settings along
    setDefaults(await Engine.call("defaults"));
    // Desktop app: plan last opened, otherwise the bundled example plan (#4)
    if (Engine.inApp) startup = await Engine.call("startup_plan");
    // #184: without a path the app opens the example plan, with its names in the language of the user interface
    var startNotes = await adopt(startup?.path ? startup.plan : startup ? localExample(startup.plan) : await examplePlan(), !!startup?.path);
    gainTemplates = await Engine.call("gain_templates");
    taxLoc = await Engine.call("tax_locations");
  } catch (e) { document.body.innerHTML = `<p style="padding:24px">${tr("boot.engineUnreachable", { esc: esc(errText(e)) })}</p>`; return; }
  for (const src of ["historical", "rolling", "bootstrap", "parametric"]) if (initial.includes(src)) state.returns.source = src;
  if (initial.includes("buckets")) state.withdrawal.strategy = "three_buckets";
  if (initial.includes("fixedrate")) state.withdrawal.strategy = "fixed_rate";
  if (initial.includes("vpw")) state.withdrawal.strategy = "vpw";
  if (initial.includes("endowment")) state.withdrawal.strategy = "endowment";
  if (initial.includes("guardrails")) state.withdrawal.strategy = "guardrails";
  // #111: Test access without measuring the computing time; otherwise it would run in the background in every test
  if (initial.includes("nobench")) bench.off = true;
  // #111: Results in test access with 500 paths and a fixed random seed: fast and the same in every run. The tests
  // check display and flow; 50 000 paths made them depend on the computer's load.
  if (initial[0] === "results") for (const k of ["bootstrap", "parametric"]) Object.assign(state.returns[k], { paths: 500, seed: 42 });
  setFile(startup?.path ?? null, false, !startup?.path); History.reset(); // #481: without a path the example plan is loaded
  if (initial.includes("partner")) { ACTIONS["partner-add"](); state.partner.income = { mode: "const", value: 3000 }; History.reset(); }
  if (initial.includes("nosweep")) state.scenarios.sweeps = [];
  if (initial.includes("gainzh")) { ACTIONS["gain-zh"](); History.reset(); }
  if (initial.includes("optset")) { state.optimization = optToPlan({ ...OPT_DEFAULT, maxRuin: 2, weightMedian: 70, maxVol: 12, strategies: ["guardrails", "vpw"] }); History.reset(); }
  renderSection(); refreshSeriesInfo(); refreshLibrary(); Steps.render();
  // #141: Smoke test of the shipped app (`--smoke`): calculate the example plan with fixed returns and report; without
  // disclaimer and welcome, without writing settings. The app then exits.
  if (window.__VIVAPLAN_SMOKE__) {
    let ok = false, message;
    try {
      const plan = await Engine.call("example_plan");
      plan.returns.source = "fixed"; plan.scenarios.sweeps = [];
      const r = await Engine.call("run_simulation", { plan, path: null });
      ok = !r.error && !!r.single && r.single.records.length > 0 && window.__errors.length === 0;
      message = (r.error && errText(r.error)) || (window.__errors.length ? window.__errors.join("; ") : `${r.single.records.length} Monate gerechnet`); // i18n: allow (message of the smoke test, only in the log)
    } catch (e) { message = errText(e); }
    await Engine.call("smoke_done", { ok, message });
    return;
  }
  // #61: Confirm the disclaimer before everything else (desktop app and web version; in the development server only with the test access #disclaimer).
  if ((Engine.inApp || Engine.web || initial.includes("disclaimer")) && disclaimerPending()) {
    document.documentElement.dataset.disclaimer = "open";
    await disclaimerGate();
    document.documentElement.dataset.disclaimer = "ok";
  }
  const restored = !!Engine.web && await Engine.web.files.start(); // #500/AK4: offers unsaved changes from before
  // #309/AK1, AK2: ask once whether to search for updates (desktop app; in the browser test access #updateask),
  // then search in the background; test access #updateoffer shows a version found without the app.
  if ((Engine.inApp || (!Engine.web && initial.includes("updateask"))) && !updateAsked()) await updateConsentGate();
  if (Engine.inApp) updateSearch();
  mcpbCheck(initial);
  if (!Engine.web && initial.includes("updateoffer")) showUpdateOffer({ version: "9.9.9", notes: JSON.stringify({ de: "Neu: Test", en: "New: test", fr: "Nouveau : test", it: "Nuovo: test" }) });
  // #70: Welcome dialog at the very first start, after the disclaimer (test access in the browser: #welcome). This is remembered immediately so that it
  // does not come back even if the app is quit without a choice.
  if (startup?.first || (Engine.web && !restored && !Pref.get("welcomeShown", false)) || initial[0] === "welcome") { Pref.set("welcomeShown", true); showWelcome(); }
  // #170: the app reports the notice as key of the text table with the file name
  if (startup?.notice) inform(tr("boot.startupTitle"), `<p>${esc(tr(startup.notice.key, { file: startup.notice.file }))}</p>`);
  else if (startup?.path) { await showNotes(startNotes); reserveNotice(state); }
  // Test access: change a setting and check that it ends up in the plan
  if (initial.includes("optedit")) {
    const el = $("#opt-maxRuin"); el.value = "3"; el.dispatchEvent(new Event("change", { bubbles: true }));
    document.documentElement.dataset.optsaved = JSON.stringify(state.optimization);
    document.documentElement.dataset.optdirty = dirty ? "1" : "0";
  }
  // Test access: edit ranges (bucket 1 fixed, bucket 2 from 0 to 2 years, refill threshold −30 % to +10 %)
  if (initial.includes("rangeedit")) (async () => {
    while (!optCat.data) await new Promise(r => setTimeout(r, 50));
    const set = (id, v) => { const el = document.getElementById(id); el[el.type === "checkbox" ? "checked" : "value"] = v; el.dispatchEvent(new Event("change", { bubbles: true })); };
    set("optR-three_buckets-cashYears-var", false); set("optR-three_buckets-bondYears-lo", "0"); set("optR-three_buckets-bondYears-hi", "2");
    set("optR-three_buckets-refillThreshold-lo", "-30"); set("optR-three_buckets-refillThreshold-hi", "10");
    document.documentElement.dataset.ranges = JSON.stringify(state.optimization.ranges);
    document.documentElement.dataset.dirtyr = dirty ? "1" : "0";
    document.documentElement.dataset.rangesum = document.querySelector("details.optrange:nth-of-type(2) summary .computed")?.textContent ?? "";
  })();
  // Development and test access: #results/<source>/<tab>/real
  if (initial.includes("real")) realView = true;
  if (initial.includes("nominal")) realView = false;
  if (initial.includes("sweep2")) state.scenarios.sweeps.push({ param: "flows.spendingFactor", from: 0.9, to: 1.1, step: 0.1 });
  if (initial.includes("nosweep")) state.scenarios.sweeps = [];
  if (initial.includes("mem")) Runs.memoryOnly();
  if (initial[0] === "about") showAbout();
  if (initial[0] === "runs") openRuns();
  // Test access: store two simulations, then compare (…/view: view the first, …/del: delete one). 500 instead of 50 000 paths with
  // a fixed seed like #results (#111): the tests check list, comparison and display, not key figures (#79).
  if (initial[0] === "runsflow") (async () => {
    state.returns.source = "bootstrap"; Object.assign(state.returns.bootstrap, { paths: 500, seed: 42 });
    await rememberRun(await Engine.call("run_simulation", { plan: state, path: null }));
    setP("wealth.stockShare.value", 0.3);
    await rememberRun(await Engine.call("run_simulation", { plan: state, path: null }));
    const list = await Runs.list();
    if (initial.includes("view")) return viewRun(list[1].id);
    if (initial.includes("del")) { await Runs.remove([list[0].id]); return openRuns(); }
    list.forEach(m => runsSel.add(m.id)); compareRuns();
  })();
  if (initial[0] === "results") runSimulation(["charts", "runs", "scenarios", "table"].find(t => initial.includes(t)) || "overview", { noConfirm: true });
  document.documentElement.dataset.ready = "1";
})();
