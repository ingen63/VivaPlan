// #500: Files and browser storage of the web version: open and save plans, warn before closing, keep unsaved changes for
// a restart, delete everything. Only the page built by `make web` loads this script (before start.js); the user interface
// calls it as `Engine.web.files`. Nothing is sent anywhere.
// - «Speichern» writes into the opened file if the browser can (File System Access API), otherwise it is a download.
// - The unsaved plan is kept in localStorage, one entry per loaded page: several tabs never overwrite each other.
"use strict";
VivaPlanWeb.files = (() => {
  /** #500/AK4: an unsaved change is kept after this time (at most 5 s are allowed). */
  const KEEP_MS = 1000;
  /** Entries of the kept plans: `<PREFIX><id of the page>`. A lock of the same name tells that the page is still open. */
  const PREFIX = "rp.recovery.", TAB = "rp.tab";
  const ID = Date.now().toString(36) + Math.random().toString(36).slice(2, 8), KEY = PREFIX + ID;
  /** After a reload the lock of the page before may last a moment longer. */
  const LOCK_WAIT_MS = 2000;
  const FILE_TYPES = () => matchMedia("(pointer: coarse)").matches ? {} // systems for phones do not know the extension
    : { types: [{ description: "VivaPlan", accept: { "application/json": [".vplan", ".rplan", ".json"] } }] };
  const SAVE_TYPES = [{ description: "VivaPlan", accept: { "application/json": [".vplan"] } }];

  /** File that «Speichern» writes to (FileSystemFileHandle), null: none. */
  let handle = null;
  /** The plan was last saved as a download: not unsaved, but the page does not learn whether the file arrived. */
  let downloaded = false;
  /** The entry holds a downloaded plan that another plan has replaced since; it stays until the next change. */
  let foreign = false;
  /** The page is loading again with a new version and takes its plan along (#502). */
  const HANDOVER = "rp.update";
  let timer = 0, wiped = false, saving = false, leaving = false;

  // ---------- What the browser does not keep (#500/AK5, AK7) ----------
  const failures = new Set();
  let hidden = "";
  /** `what`: recovery, runs or settings. */
  function failed(what) { if (!failures.has(what)) { failures.add(what); showNotice(); } }
  function works(what) { if (failures.delete(what)) showNotice(); }
  const failureKey = () => [...failures].sort().join();
  function showNotice() {
    const old = document.getElementById("storeNote"), bad = failures.size > 0;
    if (bad ? hidden === failureKey() : Pref.get("storeNoteRead", false)) return old?.remove();
    const el = old ?? document.createElement("div");
    el.id = "storeNote"; el.setAttribute("role", "status"); el.className = bad ? "bad" : "";
    const what = ["recovery", "runs", "settings", "series"].filter(k => failures.has(k)).map(k => tr(`webFiles.${k}`)).join(", ");
    el.innerHTML = `<span>${bad ? tr("webFiles.notKept", { what }) : tr("webFiles.notice")}</span>
      <button type="button" class="btn ghost small" data-action="store-note" aria-label="${esc(tr("webFiles.hideNotice"))}" title="${esc(tr("webFiles.hideNotice"))}">✕</button>`;
    if (!old) document.querySelector("header").after(el);
  }
  function hideNotice() {
    if (failures.size) hidden = failureKey(); else Pref.set("storeNoteRead", true);
    showNotice();
  }
  const checkRuns = async () => { if (await Runs.persistent()) works("runs"); else failed("runs"); };
  async function checkStorage() {
    try { localStorage.setItem("rp.probe", "1"); localStorage.removeItem("rp.probe"); }
    catch { failed("recovery"); failed("settings"); }
    await checkRuns();
  }

  // ---------- Keeping unsaved changes (#500/AK4) ----------
  /** Called at every change of the plan or of its state «ungespeichert». */
  function changed() { if (!wiped) timer ||= setTimeout(keep, KEEP_MS); }
  function keep() {
    clearTimeout(timer); timer = 0;
    if (wiped || !state) return;
    try {
      if (dirty || downloaded) {
        localStorage.setItem(KEY, JSON.stringify({ time: new Date().toISOString(), name: currentPath, example: exampleOpen, plan: planForFile(state) }));
        foreign = false;
      } else if (!foreign) localStorage.removeItem(KEY);
      works("recovery");
    } catch { failed("recovery"); }
  }
  const keepNow = () => { if (timer) keep(); };
  addEventListener("pagehide", keepNow);
  document.addEventListener("visibilitychange", () => { if (document.hidden) keepNow(); });
  addEventListener("storage", e => {
    if (e.key === null) { clearTimeout(timer); timer = 0; } // another tab has deleted everything
    else if (e.key === KEY && e.newValue === null && (dirty || downloaded)) keep(); // this page is still open
  });
  // #500/AK3: the browser asks before the page with unsaved changes closes
  addEventListener("beforeunload", e => {
    if (!dirty || wiped || leaving) return;
    keepNow(); e.preventDefault(); e.returnValue = true;
  });
  navigator.locks?.request(KEY, () => new Promise(() => {})).catch(() => {});
  let previous = null;
  try { previous = sessionStorage.getItem(TAB); sessionStorage.setItem(TAB, ID); } catch { /* blocked: AK7 */ }

  /** Whether the page of this entry is closed. */
  async function abandoned(key) {
    if (!navigator.locks) return true; // only over https and on localhost; an open page keeps its entry anyway («storage»)
    if (await navigator.locks.request(key, { ifAvailable: true }, lock => !!lock)) return true;
    if (key !== PREFIX + previous) return false;
    return navigator.locks.request(key, { signal: AbortSignal.timeout(LOCK_WAIT_MS) }, () => true).catch(() => false);
  }
  /** Kept plans of closed pages, newest first. */
  async function keptPlans() {
    let keys = [];
    try { keys = Object.keys(localStorage).filter(k => k.startsWith(PREFIX) && k !== KEY); } catch { return []; }
    const list = [];
    for (const key of keys) {
      if (!await abandoned(key)) continue;
      try {
        const entry = JSON.parse(localStorage.getItem(key));
        if (entry?.plan && !Number.isNaN(Date.parse(entry.time))) list.push({ ...entry, key });
      } catch { /* not readable: nothing to offer */ }
    }
    return list.sort((a, b) => b.time.localeCompare(a.time));
  }
  /** «Wiederherstellen» or «Verwerfen»; cancelling keeps the plans until the next start. True if one was restored. */
  async function offerKept() {
    const list = await keptPlans();
    for (const [i, entry] of list.entries()) {
      const name = entry.name || tr(entry.example ? "example.name" : "shortcuts.new"), more = list.length - i - 1;
      const text = `<p>${tr("webFiles.restoreText", { name: esc(name), time: esc(fmtDateTime(new Date(entry.time), "medium", "short")) })}</p>`
        + (more ? `<p>${tr("webFiles.restoreMore", { n: more })}</p>` : "") + `<p class="hint">${tr("webFiles.restoreHint")}</p>`;
      const answer = await ask(tr("webFiles.restoreTitle"), text, null, tr("webFiles.restore"), tr("webFiles.discard"));
      if (answer === null) return false;
      if (answer === "discard") { localStorage.removeItem(entry.key); continue; }
      const restored = await restore(entry);
      if (restored) await VivaPlanWeb.series.offer(); // #503
      return restored;
    }
    return false;
  }
  /** `unsaved`, `loaded` (only downloaded) and `section`: as before the change to a new version (#502). */
  async function restore(entry, { unsaved = true, loaded = false, section = "general" } = {}) {
    let notes;
    try { notes = await adopt(entry.plan, false); } catch { toast(tr("file.notProject")); return false; }
    setFile(entry.name, unsaved, entry.example); downloaded = loaded; showDirty();
    History.reset(); goto(section); refreshSeriesInfo();
    keep();
    if (entry.key && !failures.has("recovery")) localStorage.removeItem(entry.key); // only once this page has kept it itself
    await showNotes(notes);
    return true;
  }

  /**
   * #502/AK3: leaves the plan as it is to the next version, which loads in this tab right after; false if the browser does
   * not store it. `trial`: only tries it.
   */
  function handOver(trial = false) {
    try {
      const entry = { key: foreign ? null : KEY, name: currentPath, example: exampleOpen, plan: planForFile(state) };
      sessionStorage.setItem(HANDOVER, JSON.stringify({ entry, as: { unsaved: dirty, loaded: downloaded, section: current } }));
      if (trial) sessionStorage.removeItem(HANDOVER);
    } catch { return false; }
    if (!trial) { keepNow(); leaving = true; }
    return true;
  }
  /** The plan from before the change to a new version, without a question. */
  async function takeOver() {
    let kept = null;
    try { kept = JSON.parse(sessionStorage.getItem(HANDOVER)); sessionStorage.removeItem(HANDOVER); } catch { /* nothing readable */ }
    return !!kept && restore(kept.entry, kept.as);
  }

  // ---------- Open and save (#500/AK1, AK2) ----------
  /** Another plan is taking the place of the current one (setFile). */
  function replaced() { foreign = downloaded && !dirty; handle = null; downloaded = false; }
  /** A plan was opened from the file `h` (null: the browser gives only its content). */
  function opened(h) { handle = /\.rplan$/i.test(h?.name ?? "") ? null : h; } // legacy: like the desktop app a new file
  const cancelled = e => e?.name === "AbortError";
  async function open() {
    if (!await confirmDiscard()) return;
    const input = document.getElementById("fileInput");
    if (matchMedia("(pointer: coarse)").matches) input.removeAttribute("accept"); // iOS would grey out .vplan files
    if (!window.showOpenFilePicker) return input.click();
    let h;
    try { [h] = await showOpenFilePicker(FILE_TYPES()); } catch (e) { return cancelled(e) ? undefined : input.click(); }
    try { await openPlanFile(await h.getFile(), h); } catch (e) { toast(errText(e)); }
  }
  /** Text of the plan file as the desktop app writes it. */
  const fileText = () => JSON.stringify({ ...planForFile(state), format: KNOWN_FORMATS[0] }, null, 2);
  const withExtension = name => name.replace(/(\.(vplan|rplan|json))+$/i, "") + ".vplan";
  const proposedName = () => withExtension(currentPath || planFileName());
  /** Writes into the file; false if the user does not allow it. The browser replaces the file only when all is written. */
  async function writeInto(h, text) {
    const mode = { mode: "readwrite" };
    if (await h.queryPermission?.(mode) !== "granted" && h.requestPermission && await h.requestPermission(mode) !== "granted") return false;
    const w = await h.createWritable();
    try { await w.write(text); await w.close(); } catch (e) { await w.abort().catch(() => {}); throw e; }
    return true;
  }
  /** Saves as file or download: `{name, handle}`, null if the user cancels. */
  async function put(as, text) {
    let target = as ? null : handle;
    if (!target && window.showSaveFilePicker) {
      try { target = await showSaveFilePicker({ suggestedName: proposedName(), types: SAVE_TYPES }); }
      catch (e) { if (cancelled(e)) return null; } // not possible here: download
    }
    if (target) {
      if (await writeInto(target, text)) return { name: target.name, handle: target };
      throw new Error(tr("webFiles.noAccess"));
    }
    let name = proposedName();
    if (as) {
      name = await ask(tr("page.saveAs"), tr("webFiles.nameText"), name);
      if (!name) return null;
      name = withExtension(name.replace(/[\\/:*?"<>|]/g, "-"));
    }
    downloadFile(text, name, "application/octet-stream"); // with a JSON type phones append «.json»
    return { name, handle: null };
  }
  async function save(as) {
    if (saving) return;
    saving = true;
    try {
      History.commit();
      const step = History.stack[History.pos], done = await put(as, fileText());
      if (!done) return;
      const same = JSON.stringify(state) === step; // changed while the file was written: stays unsaved
      setFile(done.name, !same);
      if (!same) History.saved = step;
      handle = done.handle; downloaded = !handle; foreign = false;
      showDirty(); keep();
      toast(handle ? tr("file.saved", { p: done.name }) : tr("webFiles.downloaded", { name: done.name }));
    } catch (e) {
      await inform(tr("webFiles.notSavedTitle"), `<p>${tr("webFiles.notSaved", { reason: esc(errText(e)) })}</p>`);
    } finally { saving = false; }
  }

  // ---------- Delete everything (#500/AK6) ----------
  const deleteDatabase = name => new Promise((ok, fail) => {
    const q = indexedDB.deleteDatabase(name);
    q.onsuccess = ok; q.onerror = () => fail(q.error);
    q.onblocked = () => setTimeout(() => fail(new Error(`${name}: blocked`)), 3000); // other tabs close it first (runs.js)
  });
  /** Every kind of storage of this web address, also what later functions put there (own series #503) and the files for offline use (#502). */
  const STORAGES = [
    () => localStorage.clear(),
    () => sessionStorage.clear(),
    async () => Promise.all((await indexedDB.databases()).map(d => deleteDatabase(d.name))),
    async () => Promise.all((await navigator.serviceWorker?.getRegistrations() ?? []).map(r => r.unregister())),
    async () => { if (window.caches) await Promise.all((await caches.keys()).map(k => caches.delete(k))); },
    async () => {
      const dir = await navigator.storage?.getDirectory?.().catch(() => null);
      if (dir) for await (const name of dir.keys()) await dir.removeEntry(name, { recursive: true });
    },
  ];
  async function clearAll() {
    // #502: without the server the page cannot load again once its files are deleted
    const online = await VivaPlanWeb.offline.online();
    const text = tr("webFiles.clearText") + (online ? "" : `<br><br><b>${tr("webOffline.clearWithout")}</b>`);
    if (await ask(tr("webFiles.clearTitle"), text, null, tr("webFiles.clearOk")) !== true) return;
    wiped = true; clearTimeout(timer); timer = 0;
    let complete = true;
    for (const clear of STORAGES) {
      try { await clear(); } catch (e) { if (e?.name !== "SecurityError") { complete = false; console.error(e); } } // blocked: holds nothing
    }
    if (complete && !online) { document.body.innerHTML = `<p style="padding:24px">${tr("webOffline.cleared")}</p>`; return; }
    if (complete) { history.replaceState({ cleared: true }, ""); return location.reload(); } // offline.js stores nothing now
    wiped = false;
    await inform(tr("webFiles.clearTitle"), `<p>${tr("webFiles.clearFailed")}</p>`);
  }

  Object.assign(ACTIONS, { "store-note": hideNotice, "web-clear": clearAll });
  I18n.onChange(showNotice);
  return {
    open, save, handOver, opened, replaced, changed, failed, works, checkRuns,
    get downloaded() { return downloaded; },
    /** At the start of the page: checks the storage, offers what was kept. True if a plan was restored. */
    async start() { showNotice(); await checkStorage(); return await takeOver() || offerKept(); },
  };
})();
