// #503: The user's own time series (CSV) in the web version: import, choice under «Anlagestrategie», notice if a plan refers
// to one that this browser does not have. Only the page built by `make web` loads this script (before start.js); the user
// interface calls it as `Engine.web.series`. Nothing is sent anywhere.
// - The files stay in IndexedDB. A plan only refers to them (`returns.series`): `library:<file>`, or a path of the desktop
//   app, of which the file name counts.
// - web.js adds the text of the series to every request that needs it (`forRequest`), so all workers have the same one.
"use strict";
VivaPlanWeb.series = (() => {
  const DB = "vivaplan-series", STORE = "files", PREFIX = "library:";
  /** File name of a reference, also of a Windows path. File names from macOS may have decomposed umlauts. */
  const fileOf = ref => ref.replace(/^library:/, "").split(/[\\/]/).pop().normalize("NFC");
  /** Windows and macOS do not distinguish upper and lower case in file names. */
  const keyOf = ref => fileOf(ref).toLowerCase();
  const short = file => file.replace(/\.csv$/i, "");
  const isFile = ref => typeof ref === "string" && !!ref && !ref.startsWith("strategy:");

  // ---------- Storage ----------
  /** Series the browser could not store: they last as long as the page. */
  const memory = new Map();
  /** File names of all own series, sorted. */
  let files = [];
  let opened = null;
  function connect() {
    return opened ||= new Promise((ok, fail) => {
      const q = indexedDB.open(DB, 1);
      q.onupgradeneeded = () => q.result.createObjectStore(STORE, { keyPath: "key" });
      q.onsuccess = () => {
        q.result.onversionchange = () => { q.result.close(); opened = null; }; // lets «Alle Daten löschen» delete it (#500)
        ok(q.result);
      };
      q.onerror = () => fail(q.error);
    }).catch(e => { opened = null; throw e; });
  }
  async function transact(mode, act) {
    const db = await connect();
    return new Promise((ok, fail) => {
      const t = db.transaction(STORE, mode), q = act(t.objectStore(STORE));
      t.oncomplete = () => ok(q.result);
      t.onerror = t.onabort = () => fail(t.error || new Error("aborted"));
    });
  }
  /** Reads without creating the database: without own series nothing is stored. */
  async function read(act) {
    try {
      if (!opened && !(await indexedDB.databases()).some(d => d.name === DB)) return undefined;
      return await transact("readonly", act);
    } catch (e) { console.warn(e); return undefined; } // blocked: holds nothing
  }
  const find = async ref => memory.get(keyOf(ref)) ?? await read(s => s.get(keyOf(ref))) ?? null;
  async function store(entry) {
    try {
      await transact("readwrite", s => s.put(entry));
      memory.delete(entry.key); VivaPlanWeb.files.works("series");
    } catch (e) { console.warn(e); memory.set(entry.key, entry); VivaPlanWeb.files.failed("series"); }
  }
  async function list() {
    const names = new Map((await read(s => s.getAll()) ?? []).map(e => [e.key, e.file]));
    for (const e of memory.values()) names.set(e.key, e.file);
    files = [...names.values()].sort((a, b) => a.localeCompare(b));
  }
  /** Keys of the bundled series. */
  let bundled = null;
  const bundledKeys = () => bundled ||= VivaPlanWeb.call("library_list", {}).then(l => new Set(l.entries.map(e => keyOf(e.file))))
    .catch(e => { bundled = null; throw e; });
  const isBundled = async ref => ref.startsWith(PREFIX) && (await bundledKeys()).has(keyOf(ref));
  const isMissing = async ref => !await find(ref) && !await isBundled(ref);

  // ---------- Requests to the engine ----------
  const unknown = ref => ({ code: "library_unknown", params: { file: fileOf(ref) }, text: "" });
  /** The own series that a request needs (see `series` in crates/web/src/lib.rs); null: none, otherwise a promise. */
  function forRequest(cmd, args) {
    const ref = cmd === "series_info" ? args?.path : args?.plan?.returns?.series;
    return isFile(ref) ? find(ref).then(async entry => {
      // The preview would otherwise compute with the fixed returns of the plan, without a word
      if (!entry && ["preview", "spending_taxes"].includes(cmd) && args.plan.returns.source !== "fixed" && !await isBundled(ref)) throw unknown(ref);
      return { [ref]: entry?.text ?? null };
    }) : null;
  }

  // ---------- Import ----------
  /** Text of the file; other bytes than UTF-8 give the message of the desktop app. */
  async function textOf(file, name) {
    const bytes = await file.arrayBuffer();
    try { return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes); }
    catch { throw { code: "series_unreadable", params: { path: name, detail: "stream did not contain valid UTF-8" }, text: "" }; }
  }
  /** Takes over the file if the engine can read it; false if not, or if the user keeps the series of the same name. */
  async function take(file) {
    const name = file.name.normalize("NFC"), ref = PREFIX + name;
    try {
      if ((await bundledKeys()).has(keyOf(ref))) throw new Error(tr("webSeries.nameTaken", { file: name }));
      const text = await textOf(file, name);
      await VivaPlanWeb.call("series_info", { path: ref, planPath: null, inflationFrom: limits().inflationFrom }, { [ref]: text });
      const old = await find(ref);
      if (old && old.text !== text && await ask(tr("webSeries.replaceTitle"), `<p>${tr("webSeries.replaceText", { name: esc(short(old.file)) })}</p>`, null, tr("webSeries.replace")) !== true) return false;
      await store({ key: keyOf(ref), file: name, text });
    } catch (e) {
      await inform(tr("webSeries.failedTitle"), `<p>${esc(errText(e))}</p><p>${tr("webSeries.unchanged")}</p>`);
      return false;
    }
    await list();
    channel?.postMessage("changed");
    return true;
  }
  async function imported(file) {
    const needed = state.returns.series, before = isFile(needed) && await isMissing(needed);
    if (!await take(file)) return;
    show();
    const name = esc(short(file.name.normalize("NFC")));
    if (before && await isMissing(needed)) await inform(tr("webSeries.doneTitle"), `<p>${tr("webSeries.otherName", { name, file: esc(fileOf(needed)) })}</p>`);
    else toast(tr(before ? "webSeries.doneNeeded" : "webSeries.done", { name: short(file.name.normalize("NFC")) }));
  }
  /** Lets the user choose a file. Called right in a click: only then the browser opens its dialog. */
  function pick() {
    const input = document.createElement("input");
    input.type = "file"; input.id = "seriesInput"; input.hidden = true;
    if (!matchMedia("(pointer: coarse)").matches) input.accept = ".csv,text/csv"; // phones may not know the type
    document.getElementById("seriesInput")?.remove(); // left over from a cancelled choice
    document.body.append(input);
    input.onchange = () => { const [file] = input.files; input.remove(); if (file) imported(file); };
    input.click();
  }
  /** #503/AK2: after opening a plan: names the series that is missing and offers the import. */
  async function offer() {
    const ref = state?.returns.series;
    if (!isFile(ref) || !await isMissing(ref)) return;
    if (await ask(tr("webSeries.missingTitle"), `<p>${tr("webSeries.missingText", { file: esc(fileOf(ref)) })}</p>`, null, tr("webSeries.missingImport")) === true) pick();
  }

  // ---------- Choice under «Anlagestrategie» ----------
  /** Shows a changed list or content of the series. */
  function show() {
    if (!state) return;
    if (current === "wealth" && !document.querySelector("#main :focus:is(input, select, textarea)")) renderSection();
    if (isFile(state.returns.series)) { refreshSeriesInfo(); refresh(); }
  }
  function field() {
    const ref = state.returns.series ?? "", key = ref && keyOf(ref);
    const options = [["", tr("webSeries.indices")], ...files.map(f => [keyOf(f) === key ? ref : PREFIX + f, short(f)])];
    if (ref && !options.some(([value]) => value === ref)) options.push([ref, tr("webSeries.missing", { name: short(fileOf(ref)) })]);
    return `<label class="field" style="margin-bottom:12px"><span>${tr("webSeries.from")}</span><select class="plain" id="seriesFrom">${options
      .map(([value, label]) => `<option value="${esc(value)}"${value === ref ? " selected" : ""}>${esc(label)}</option>`).join("")}</select></label>`;
  }
  const button = () => `<div class="libbtns"><button type="button" class="btn small" data-action="series-import">${tr("webSeries.import")}</button></div>`;
  const hint = () => `<p class="hint">${tr("webSeries.chosenHint")}</p>`;
  /** Indices to return to from an own series. */
  let indices = null;
  function choose(value) {
    const r = state.returns;
    if (value) { indices = r.strategy ?? indices; r.series = value; delete r.strategy; }
    else {
      delete r.series;
      r.strategy ??= indices ?? { stocks: "worldJst", bonds: "ch", weights: { ch: 0.2, usa: 0.4, eu: 0.3, apac: 0.1 } };
    }
    markDirty(); History.commit(); renderSection(); refresh();
  }
  document.addEventListener("change", e => { if (e.target.id === "seriesFrom") choose(e.target.value); });
  ACTIONS["series-import"] = pick;

  /** Other tabs show an imported series as well. */
  const channel = window.BroadcastChannel ? new BroadcastChannel(DB) : null;
  if (channel) channel.onmessage = () => list().then(show);
  list().then(show);
  return { forRequest, offer, field, button, hint };
})();
