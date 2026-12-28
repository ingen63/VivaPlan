// #500: Web version: open and save plans, unsaved changes, storage of the browser. The dialogs of the browser for choosing a
// file cannot be operated by a test: they are replaced, the files behind them are real ones (file system of the page).
const { test, expect } = require("@playwright/test");
const fs = require("fs");
const path = require("path");
const { open, noErrors, nav, field, previewIdle } = require("./helpers");
const { NATIVE, LANGUAGES, prepare, requests, planText, simulate, done, differences, withoutPickers } = require("./web");

const ROOT = path.join(__dirname, "..");
const read = file => JSON.parse(fs.readFileSync(path.join(ROOT, file), "utf8"));
/** Invented plans with couple, properties, pillar 3a and other sections. */
const PLANS = {
  "example.vplan": read("crates/engine/assets/example.vplan"),
  "ehepaar.vplan": read("tools/ki-durchsicht/personas/p05-ehepaar-zwei-liegenschaften-ahv-aufschub-ge.vplan"),
};
const KEPT = "rp.recovery.";
const ask = page => page.locator("#ask");
const answer = (page, value) => page.locator(`#ask button[value="${value}"]`).click();
const button = (page, action) => page.locator(`header [data-action="${action}"]`).click();
const name = page => page.locator("#fileName");
const mark = page => page.locator("#dirty");
/** Entries of the kept plans in the storage of the browser. */
const kept = page => page.evaluate(prefix => Object.keys(localStorage).filter(k => k.startsWith(prefix)).map(k => JSON.parse(localStorage.getItem(k))), KEPT);
/** Changes the cash of the plan by typing. */
async function change(page, amount) {
  await nav(page, "Vermögen & Anlage");
  await field(page, "wealth.cash").fill(String(amount));
  await field(page, "wealth.cash").press("Tab");
  await previewIdle(page);
}
/** Browser with access to files; `picks`: file names the user chooses one after the other, null: cancels. */
async function withPickers(page) {
  await page.addInitScript(() => {
    if (!location.protocol.startsWith("http")) return;
    window.picks = []; window.suggested = [];
    const pick = async create => {
      const chosen = window.picks.shift();
      if (chosen == null) throw new DOMException("cancelled", "AbortError");
      return (await navigator.storage.getDirectory()).getFileHandle(chosen, { create });
    };
    window.showOpenFilePicker = async () => [await pick(false)];
    window.showSaveFilePicker = async o => { window.suggested.push(o.suggestedName); return pick(true); };
  });
}
const picks = (page, ...list) => page.evaluate(list => { window.picks = list; }, list);
const putFile = (page, file, text) => page.evaluate(async ([file, text]) => {
  const w = await (await (await navigator.storage.getDirectory()).getFileHandle(file, { create: true })).createWritable();
  await w.write(text); await w.close();
}, [file, text]);
const getFile = (page, file) => page.evaluate(async file => (await (await (await navigator.storage.getDirectory()).getFileHandle(file)).getFile()).text(), file);
/** Opens a file with the file field of the page (browser without access to files). */
async function choose(page, file, text) {
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), button(page, "open")]);
  await chooser.setFiles({ name: file, mimeType: "application/octet-stream", buffer: Buffer.from(text) });
  await expect(name(page)).toHaveText(file);
}
/** Closes the notices after opening a plan. */
async function closeNotices(page) {
  await previewIdle(page);
  await page.evaluate(() => document.querySelectorAll("dialog[open]").forEach(d => d.close("cancel")));
}
async function saveDownload(page, action = "save") {
  const [file] = await Promise.all([page.waitForEvent("download"), button(page, action)]);
  return { name: file.suggestedFilename(), text: fs.readFileSync(await file.path(), "utf8") };
}
/** The user interface as the desktop app shows it: opens `plan` and returns what it hands to `save_plan` (written as it is). */
async function desktop(page, plan) {
  await page.addInitScript(plan => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          if (cmd === "settings_get") return { disclaimerAccepted: 2, updateCheck: false, askSaveBeforeRun: false };
          if (cmd === "startup_plan") return { path: "/x/plan.vplan", plan };
          if (cmd === "save_plan") { window.savedPlan = args.plan; return "/x/plan.vplan"; }
          if (cmd === "save_csv") { window.savedCsv = args; return "/x/j.csv"; }
          if (["settings_set", "set_dirty", "set_window_title", "set_menu_language", "mcpb_status"].includes(cmd)) return null;
          const r = await fetch(`/api/${cmd}`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(args) });
          const j = await r.json(); if (!r.ok) throw new Error(j.error); return j;
        }
      },
      event: { listen: () => Promise.resolve(() => {}) }
    };
  }, plan);
  await page.goto(`${NATIVE}/#nobench`);
  await page.waitForSelector("html[data-ready='1']");
  await closeNotices(page);
  await button(page, "save");
  await page.waitForFunction(() => window.savedPlan);
  return page.evaluate(() => window.savedPlan);
}
const result = page => page.evaluate(async () => { const r = await Engine.call("run_simulation", { plan: state, path: null }); delete r.elapsedMs; return r; });

test.describe("Web version: files (#500)", () => {
  for (const [file, source] of Object.entries(PLANS))
    test(`AK1: ${file} stays the same from the desktop app to the browser and back, with the same result`, async ({ page, context }) => {
      test.setTimeout(120_000);
      const app = await context.newPage(), written = await desktop(app, source);
      await prepare(page);
      await withoutPickers(page);
      const errors = await open(page);
      await choose(page, file, JSON.stringify(written, null, 2));
      await closeNotices(page);
      const saved = await saveDownload(page);
      expect(saved.name).toBe(file);
      expect(JSON.parse(saved.text)).toEqual(written);
      // the same result, with fewer paths; in the browser with the settings of a new browser as in the app
      for (const p of [page, app]) await p.evaluate(() => { for (const k of ["bootstrap", "parametric"]) state.returns[k].paths = 500; });
      expect(differences(await result(app), await result(page)).slice(0, 10)).toEqual([]);
      // and back
      const back = await context.newPage();
      expect(await desktop(back, JSON.parse(saved.text))).toEqual(written);
      await noErrors(page, errors);
    });

  test("AK2: saving writes into the opened file, saving as into another one", async ({ page }) => {
    await prepare(page);
    await withPickers(page);
    const errors = await open(page), sent = requests(page);
    await putFile(page, "a.vplan", JSON.stringify(PLANS["example.vplan"]));
    await picks(page, "a.vplan");
    await button(page, "open");
    await expect(name(page)).toHaveText("a.vplan");
    await closeNotices(page);
    await change(page, 111000);
    await button(page, "save");
    await expect(page.locator("#toast")).toContainText("Gespeichert: a.vplan");
    await expect(mark(page)).toHaveText("");
    expect(JSON.parse(await getFile(page, "a.vplan")).wealth.cash).toBe(111000);
    expect(await kept(page)).toEqual([]);
    // cancelled: everything as before
    await change(page, 222000);
    await button(page, "saveas");
    await expect(mark(page)).toHaveText("● ungespeichert");
    await expect(name(page)).toHaveText("a.vplan");
    // another file; the first one stays
    await picks(page, "b.vplan");
    await button(page, "saveas");
    await expect(name(page)).toHaveText("b.vplan");
    await expect(mark(page)).toHaveText("");
    expect(JSON.parse(await getFile(page, "b.vplan")).wealth.cash).toBe(222000);
    expect(JSON.parse(await getFile(page, "a.vplan")).wealth.cash).toBe(111000);
    expect(await page.evaluate(() => window.suggested)).toEqual(["a.vplan", "a.vplan"]);
    // a new plan has no file: «Speichern» asks for one
    await button(page, "new");
    await expect(name(page)).toHaveText("Neue Planung");
    await picks(page, "c.vplan");
    await button(page, "save");
    await expect(name(page)).toHaveText("c.vplan");
    expect(JSON.parse(await getFile(page, "b.vplan")).wealth.cash).toBe(222000);
    expect(sent.filter(r => r.method !== "GET" || r.body !== null || r.url.includes("?"))).toEqual([]); // #498/AK2
    await noErrors(page, errors);
  });

  test("AK2: without permission or with a lost file nothing counts as saved", async ({ page }) => {
    await prepare(page);
    await withPickers(page);
    await open(page);
    await putFile(page, "a.vplan", JSON.stringify(PLANS["example.vplan"]));
    await picks(page, "a.vplan");
    await button(page, "open");
    await expect(name(page)).toHaveText("a.vplan");
    await closeNotices(page);
    await change(page, 111000);
    for (const [reason, stub] of [
      ["darf nicht in die Datei schreiben", () => { FileSystemFileHandle.prototype.queryPermission = async () => "prompt"; FileSystemFileHandle.prototype.requestPermission = async () => "denied"; }],
      ["Datei weg", () => { FileSystemFileHandle.prototype.queryPermission = async () => "granted"; FileSystemFileHandle.prototype.createWritable = async () => { throw new Error("Datei weg."); }; }],
    ]) {
      await page.evaluate(stub);
      await button(page, "save");
      await expect(ask(page)).toContainText(reason);
      await expect(ask(page)).toContainText("Speichern unter");
      await answer(page, "ok");
      await expect(mark(page)).toHaveText("● ungespeichert");
      expect(JSON.parse(await getFile(page, "a.vplan")).wealth.cash).not.toBe(111000);
    }
  });

  test("AK2, AK4: a download says so, counts as downloaded and stays kept", async ({ page }) => {
    await prepare(page);
    await withoutPickers(page);
    const errors = await open(page);
    await change(page, 111000);
    const saved = await saveDownload(page);
    expect(JSON.parse(saved.text).wealth.cash).toBe(111000);
    await expect(page.locator("#toast")).toContainText(`«${saved.name}» heruntergeladen`);
    await expect(mark(page)).toHaveText("heruntergeladen");
    await expect(name(page)).toHaveText(saved.name);
    expect((await kept(page)).map(k => [k.name, k.plan.wealth.cash])).toEqual([[saved.name, 111000]]);
    // «Speichern unter» asks for the name
    await button(page, "saveas");
    await page.locator("#askInput").fill("Meine: Planung");
    const [second] = await Promise.all([page.waitForEvent("download"), answer(page, "ok")]);
    expect(second.suggestedFilename()).toBe("Meine- Planung.vplan");
    // no question: the plan is not unsaved; what was downloaded stays kept until the next change
    await button(page, "new");
    await expect(name(page)).toHaveText("Neue Planung");
    await page.waitForTimeout(1500);
    expect((await kept(page)).map(k => k.plan.wealth.cash)).toEqual([111000]);
    await page.reload();
    await expect(ask(page)).toContainText("Meine- Planung.vplan");
    await answer(page, "ok");
    await expect(name(page)).toHaveText("Meine- Planung.vplan");
    expect(await page.evaluate(() => state.wealth.cash)).toBe(111000);
    await noErrors(page, errors);
  });

  test("AK3: opening, a new plan and the example plan ask before discarding; cancelling changes nothing", async ({ page }) => {
    await prepare(page);
    await withPickers(page);
    const errors = await open(page);
    await putFile(page, "a.vplan", JSON.stringify(PLANS["example.vplan"]));
    await change(page, 111000);
    const plan = await planText(page);
    const same = async () => {
      expect(await planText(page)).toBe(plan);
      await expect(mark(page)).toHaveText("● ungespeichert");
      await expect(name(page)).toHaveText("Beispielplanung");
    };
    const example = async () => { await page.locator('#nav [data-command="welcome"]').click(); await page.locator('#welcome [value="own"]').click(); };
    await picks(page, "a.vplan");
    for (const start of [() => button(page, "open"), () => button(page, "new"), example]) {
      await start();
      await expect(ask(page)).toContainText("ungespeicherte Änderungen");
      await answer(page, "cancel");
      await expect(ask(page)).toBeHidden();
      await same();
    }
    expect(await page.evaluate(() => window.picks)).toEqual(["a.vplan"]); // no file chosen before the question
    // discard, but then cancel the choice of the file: still unchanged
    await picks(page, null);
    await button(page, "open");
    await answer(page, "ok");
    await same();
    // a file that is no plan: unchanged as well
    await putFile(page, "x.vplan", "kein Plan");
    await picks(page, "x.vplan");
    await button(page, "open");
    await answer(page, "ok");
    await expect(page.locator("#toast")).toContainText("keine Projektdatei");
    await same();
    // discard
    await picks(page, "a.vplan");
    await button(page, "open");
    await answer(page, "ok");
    await expect(name(page)).toHaveText("a.vplan");
    await expect.poll(() => kept(page)).toEqual([]);
    await noErrors(page, errors);
  });

  test("AK3: closing the tab warns only with unsaved changes", async ({ page, context }) => {
    await prepare(page);
    await withoutPickers(page);
    await open(page);
    const warned = [];
    page.on("dialog", d => { warned.push(d.type()); return d.dismiss(); });
    await change(page, 111000);
    await page.close({ runBeforeUnload: true });
    await expect.poll(() => warned).toEqual(["beforeunload"]);
    expect(page.isClosed()).toBe(false);
    expect(await page.evaluate(() => state.wealth.cash)).toBe(111000);
    // without unsaved changes it closes
    await saveDownload(page);
    await expect(mark(page)).toHaveText("heruntergeladen");
    const closed = page.waitForEvent("close");
    await page.close({ runBeforeUnload: true });
    await closed;
    expect(warned.length).toBe(1);
    expect(context.pages().length).toBe(0);
  });

  test("AK4: an unsaved change is kept within 5 seconds; after loading again the page offers to restore or discard it", async ({ page }) => {
    await prepare(page);
    await withPickers(page);
    const errors = await open(page);
    await putFile(page, "a.vplan", JSON.stringify(PLANS["example.vplan"]));
    await picks(page, "a.vplan");
    await button(page, "open");
    await closeNotices(page);
    expect(await kept(page)).toEqual([]);
    // changes without a break: the first one is kept in time all the same
    const waited = await page.evaluate(async prefix => {
      const t0 = performance.now();
      while (!Object.keys(localStorage).some(k => k.startsWith(prefix))) {
        state.wealth.cash = 100000 + Math.round(performance.now() - t0); markDirty();
        await new Promise(r => setTimeout(r, 50));
        if (performance.now() - t0 > 10_000) break;
      }
      return performance.now() - t0;
    }, KEPT);
    expect(waited).toBeLessThan(5000);
    // a change just before closing is kept as well
    await change(page, 333000);
    await page.reload();
    await expect(ask(page)).toContainText("a.vplan");
    await expect(ask(page)).toContainText(new Date().toLocaleString("de-CH", { dateStyle: "medium" }));
    await expect(ask(page).locator('button[value="ok"]')).toHaveText("Wiederherstellen");
    await expect(ask(page).locator('button[value="discard"]')).toHaveText("Verwerfen");
    // later: asks again
    await page.keyboard.press("Escape");
    await page.reload();
    await expect(ask(page)).toContainText("a.vplan");
    await answer(page, "ok");
    await expect(name(page)).toHaveText("a.vplan");
    await expect(mark(page)).toHaveText("● ungespeichert");
    expect(await page.evaluate(() => state.wealth.cash)).toBe(333000);
    expect((await kept(page)).length).toBe(1);
    // and again after a restored plan, now discarded
    await page.reload();
    await expect(ask(page)).toContainText("a.vplan");
    await answer(page, "discard");
    await page.waitForSelector("html[data-ready='1']");
    await expect(name(page)).toHaveText("Beispielplanung");
    expect(await kept(page)).toEqual([]);
    await page.reload();
    await page.waitForSelector("html[data-ready='1']");
    await expect(ask(page)).toBeHidden();
    await noErrors(page, errors);
  });

  test("AK4: two open tabs do not overwrite each other's plan and do not offer it", async ({ page, context }) => {
    const other = await context.newPage();
    for (const p of [page, other]) { await prepare(p); await open(p); }
    await change(page, 111000);
    await change(other, 222000);
    const cash = async p => (await kept(p)).map(k => k.plan.wealth.cash).sort();
    await expect.poll(() => cash(page)).toEqual([111000, 222000]);
    // a third tab: both others are open, nothing to offer
    const third = await context.newPage();
    await prepare(third); await open(third);
    await expect(ask(third)).toBeHidden();
    // deleted from outside: the open tab keeps its plan again
    await third.evaluate(prefix => Object.keys(localStorage).filter(k => k.startsWith(prefix)).forEach(k => localStorage.removeItem(k)), KEPT);
    await expect.poll(() => cash(third)).toEqual([111000, 222000]);
    // one closes, the other stays open: only the plan of the closed one is offered
    await other.close();
    await third.reload();
    await expect(ask(third)).toBeVisible();
    await answer(third, "ok");
    await expect.poll(() => third.evaluate(() => state.wealth.cash)).toBe(222000);
    expect(await cash(third)).toEqual([111000, 222000]);
    // both close: the newest first, with the number of the others
    await page.close(); await third.close();
    const last = await context.newPage();
    await prepare(last); await last.goto("/#nobench");
    await expect(ask(last)).toContainText("Weitere solche Stände: 1");
    await answer(last, "discard");
    await expect(ask(last)).not.toContainText("Weitere solche Stände");
    await answer(last, "ok");
    await expect.poll(() => last.evaluate(() => state.wealth.cash)).toBe(111000);
  });

  for (const language of LANGUAGES)
    test(`AK5, AK9: the page says that only the file is safe, the help describes saving (${language})`, async ({ page }) => {
      const words = { de: ["Speicher jederzeit löschen", "Wiederherstellen", "Alle Daten in diesem Browser löschen"], en: ["delete its storage", "Restore", "Delete all data in this browser"],
        fr: ["effacer sa mémoire", "Restaurer", "Supprimer toutes les données de ce navigateur"], it: ["cancellare la sua memoria", "Ripristinare", "Eliminare tutti i dati in questo browser"] }[language];
      await prepare(page, { language });
      await page.goto("/#nobench");
      await page.waitForSelector("html[data-ready='1']");
      const note = page.locator("#storeNote");
      await expect(note).toBeVisible();
      await expect(note).toContainText(words[0]);
      await note.locator("button").click();
      await expect(note).toHaveCount(0);
      await page.reload();
      await page.waitForSelector("html[data-ready='1']");
      await expect(note).toHaveCount(0);
      await expect(page.locator("#nav .navfoot")).toContainText({ de: "sicher ist nur Ihre Datei", en: "only your file is safe", fr: "seul votre fichier est sûr", it: "solo il Suo file è sicuro" }[language]);
      const help = await page.evaluate(async () => {
        const out = [];
        for (const id of ["bedienung", "privacy", "f-settings"]) { await Help.show(id); await new Promise(r => setTimeout(r, 200)); out.push(document.getElementById("helpBody").innerText); }
        return out;
      });
      expect(help[0]).toContain(words[1]);
      expect(help[1]).toContain(words[2]);
      expect(help[2]).toContain(words[2]);
    });

  test("AK6: deleting all data asks, then removes every storage of the page", async ({ page, context, baseURL }) => {
    test.setTimeout(120_000);
    await prepare(page);
    await open(page, "bootstrap");
    await page.evaluate(() => { state.returns.bootstrap.paths = 200; });
    await change(page, 111000);
    await simulate(page); await done(page);
    // what later functions store: own series (#503), files for offline use (#502)
    await page.evaluate(async () => {
      sessionStorage.setItem("x", "1");
      await (await caches.open("offline")).put("/x.js", new Response("x"));
      await new Promise(ok => { const q = indexedDB.open("series", 1); q.onsuccess = () => { q.result.close(); ok(); }; });
      const dir = await navigator.storage.getDirectory();
      await dir.getFileHandle("own.csv", { create: true }); await (await dir.getDirectoryHandle("folder", { create: true })).getFileHandle("y", { create: true });
    });
    const stored = p => p.evaluate(async () => {
      const files = []; for await (const f of (await navigator.storage.getDirectory()).keys()) files.push(f);
      return { local: Object.keys(localStorage).filter(k => k !== "rp.settings"), theme: JSON.parse(localStorage.getItem("rp.settings") || "{}").theme ?? null, session: sessionStorage.getItem("x"),
        databases: (await indexedDB.databases()).map(d => d.name).filter(n => n !== "retirementplanner"), runs: (await Runs.list()).length, caches: await caches.keys(), files: files.sort() };
    });
    await page.evaluate(() => Pref.set("theme", "dark"));
    await expect.poll(async () => (await kept(page)).length).toBe(1);
    await expect.poll(async () => (await stored(page)).runs).toBe(1);
    // another tab with the list of results open does not block the deletion
    const other = await context.newPage();
    await prepare(other); await open(other);
    await other.evaluate(() => Runs.list());
    // #502: next to the stand-in the real files for offline use, complete before anything is deleted
    const version = await page.evaluate(() => document.querySelector('meta[name="vivaplan-build"]').content);
    await expect.poll(async () => (await stored(page)).caches.sort()).toEqual(["offline", `vivaplan-${version}`, "vivaplan-state"].sort());
    const before = await stored(page);
    expect([before.theme, before.session, before.databases, before.caches, before.files]).toEqual(["dark", "1", ["series"], expect.arrayContaining(["offline", `vivaplan-${version}`]), ["folder", "own.csv"]]);
    const clear = async () => { await button(page, "settings"); await page.locator('#settings [data-action="web-clear"]').click(); await expect(ask(page)).toContainText("nicht rückgängig"); };
    await clear();
    await answer(page, "cancel");
    expect(await stored(page)).toEqual(before);
    await page.locator('#settings button[value="cancel"]').click();
    await clear();
    const loaded = page.waitForEvent("load");
    await answer(page, "ok");
    await loaded;
    await page.waitForSelector("html[data-ready='1']");
    expect(await stored(page)).toEqual({ local: [], theme: null, session: null, databases: [], runs: 0, caches: [], files: [] });
    await expect(name(page)).toHaveText("Beispielplanung");
    expect(await page.evaluate(() => state.wealth.cash)).not.toBe(111000);
    expect(page.url().startsWith(baseURL)).toBe(true);
  });

  const BLOCKED = {
    blocked: () => {
      Object.defineProperty(window, "localStorage", { get() { throw new DOMException("denied", "SecurityError"); } });
      indexedDB.open = () => { throw new DOMException("denied", "SecurityError"); };
    },
    full: () => {
      const full = () => { throw new DOMException("full", "QuotaExceededError"); };
      Storage.prototype.setItem = full; IDBObjectStore.prototype.put = full;
    },
  };
  for (const [state, stub] of Object.entries(BLOCKED))
    test(`AK7: with ${state} storage the page computes and says what is not kept`, async ({ page }) => {
      const errors = [];
      page.on("pageerror", e => errors.push(e.message));
      await page.addInitScript(stub);
      await withoutPickers(page);
      await page.goto("/#bootstrap/nobench");
      await page.locator("#disclaimerCheck").check();
      await page.locator("#disclaimerOk").click();
      await expect(page.locator("#welcome")).toBeVisible();
      await page.keyboard.press("Escape");
      await page.waitForSelector("html[data-ready='1']");
      const note = page.locator("#storeNote");
      await expect(note).toContainText("Der Browser speichert nicht");
      await expect(note).toContainText("Wiederherstellung");
      await expect(note).toContainText("Einstellungen");
      await page.evaluate(() => { state.returns.bootstrap.paths = 200; });
      await change(page, 111000);
      await simulate(page); await done(page);
      await expect(note).toContainText("Wiederherstellung, Ergebnisliste, Einstellungen");
      expect(JSON.parse((await saveDownload(page)).text).wealth.cash).toBe(111000);
      await expect(note).toBeVisible();
      expect(errors).toEqual([]);
    });

  test("AK8: the CSV file of the yearly values is the one of the desktop app", async ({ page, context }) => {
    test.setTimeout(120_000);
    const app = await context.newPage(), written = await desktop(app, PLANS["ehepaar.vplan"]);
    await prepare(page);
    await withoutPickers(page);
    await open(page);
    await choose(page, "plan.vplan", JSON.stringify(written));
    await closeNotices(page);
    for (const p of [page, app]) {
      await p.evaluate(() => { state.returns.source = "fixed"; state.scenarios.sweeps = []; });
      await simulate(p);
      await p.locator('[data-action="rtab"][data-tab="table"]').click();
    }
    const [file] = await Promise.all([page.waitForEvent("download"), page.locator('[data-action="year-csv"]').click()]);
    await app.locator('[data-action="year-csv"]').click();
    const csv = await app.evaluate(() => window.savedCsv);
    // the desktop app writes the byte order mark in front of the text (write_csv in crates/engine/src/api.rs)
    expect(fs.readFileSync(await file.path()).equals(Buffer.from("\uFEFF" + csv.text))).toBe(true);
    expect(csv.text.split("\n").length).toBeGreaterThan(20);
    expect(file.suggestedFilename()).toBe(`${csv.name}.csv`);
  });
});

test.describe("Web version: files on a small device (#500)", () => {
  test.use({ hasTouch: true, isMobile: true, viewport: { width: 375, height: 667 } });
  test("AK1, AK5: every file can be chosen, the hint is visible; open and save keep the plan", async ({ page }) => {
    await prepare(page);
    await withoutPickers(page);
    await page.goto("/#nobench");
    await page.waitForSelector("html[data-ready='1']");
    await expect(page.locator("#storeNote")).toBeInViewport();
    const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(wide).toBe(0);
    const close = await page.locator("#storeNote button").boundingBox();
    expect(Math.min(close.width, close.height)).toBeGreaterThanOrEqual(44); // #499/AK5
    await page.locator("#menuBtn").tap();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.locator('#headMenu [data-action="open"]').tap()]);
    expect(await page.locator("#fileInput").getAttribute("accept")).toBe(null); // iOS cannot choose files with an unknown extension otherwise
    await chooser.setFiles({ name: "a.vplan", mimeType: "application/octet-stream", buffer: Buffer.from(JSON.stringify(PLANS["ehepaar.vplan"])) });
    await expect(name(page)).toHaveText("a.vplan");
    await closeNotices(page);
    const first = await page.evaluate(() => JSON.stringify(planForFile(state), null, 2));
    await page.locator("#menuBtn").tap();
    const [file] = await Promise.all([page.waitForEvent("download"), page.locator('#headMenu [data-action="save"]').tap()]);
    expect(file.suggestedFilename()).toBe("a.vplan");
    expect(fs.readFileSync(await file.path(), "utf8")).toBe(first);
  });
});
