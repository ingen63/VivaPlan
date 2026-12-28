// #502: Web version without a network and with new versions. The tests have a web server of their own, whose version they
// change (A and B are builds that differ in every kind of file) and which can fail or be switched off.
const { test, expect } = require("@playwright/test");
const { execFileSync } = require("child_process");
const fs = require("fs"), http = require("http"), os = require("os"), path = require("path");
const { open, noErrors, nav, field, previewIdle, setOpt } = require("./helpers");
const { LANGUAGES, prepare, setPlan, simulate, done, jobOff, differences, withoutPickers, LONG } = require("./web");

const ROOT = path.join(__dirname, "..");
const BUILD = path.join(process.env.CARGO_TARGET_DIR || path.join(ROOT, "target"), "web");
const TYPES = { html: "text/html", js: "text/javascript", css: "text/css", svg: "image/svg+xml", md: "text/markdown", json: "application/json", wasm: "application/wasm", png: "image/png" };
let builds, A, B;

/** The build with a mark in user interface, engine, texts and help, sealed as a version of its own. */
function variant(name) {
  const dir = path.join(builds, name), mark = `VERSION-${name}`, file = f => path.join(dir, f);
  fs.cpSync(BUILD, dir, { recursive: true });
  const edit = (f, change) => fs.writeFileSync(file(f), change(fs.readFileSync(file(f), "utf8")));
  edit("index.html", t => t.replace(/(name="vivaplan-build" content=")\w+/, "$1").replace("<body", `<!-- ${mark} --><body`));
  edit("sw.js", t => t.replace(/const BUILD = \{[\s\S]*?\n\};/, 'const BUILD = { version: "", files: {} };'));
  edit("util.js", t => `${t}\nwindow.UI_VERSION = "${mark}";\n`);
  edit("worker.js", t => `${t}\n// ${mark}\n`);
  for (const l of LANGUAGES) {
    edit(`i18n/${l}.json`, t => JSON.stringify({ ...JSON.parse(t), "test.version": mark }));
    edit(`hilfe/${l}/00-einstieg.md`, t => t.replace(/^(# .*)$/m, `$1 ${mark}`));
  }
  // custom section at the end of the WebAssembly module: id 0, length, name
  const text = Buffer.from(mark);
  fs.appendFileSync(file("vivaplan.wasm"), Buffer.concat([Buffer.from([0, text.length + 1, text.length]), text]));
  execFileSync("python3", [path.join(ROOT, "tools/web_offline.py"), dir]);
  return { dir, mark, version: fs.readFileSync(file("index.html"), "utf8").match(/vivaplan-build" content="(\w+)"/)[1] };
}
/** `served`: folder; `fail`: address that answers with an error; `log`: requests; `close()`: no network. */
async function server() {
  const s = { served: A.dir, fail: null, log: [] };
  const handle = (req, res) => {
    s.log.push({ method: req.method, url: req.url, length: req.headers["content-length"] ?? null });
    const file = path.join(s.served, req.url === "/" ? "index.html" : req.url);
    if (req.url === s.fail || !fs.statSync(file, { throwIfNoEntry: false })?.isFile()) return res.writeHead(404).end();
    res.writeHead(200, { "content-type": TYPES[path.extname(file).slice(1)], "cache-control": "no-cache" });
    fs.createReadStream(file).pipe(res);
  };
  let running;
  s.start = port => new Promise(ok => { running = http.createServer(handle).listen(port, "127.0.0.1", () => ok(running.address().port)); });
  s.close = () => new Promise(ok => { running.close(ok); running.closeAllConnections(); });
  s.port = await s.start(0); s.url = `http://127.0.0.1:${s.port}/`;
  return s;
}
let site;
const start = async page => { await page.goto(`${site.url}#nobench`); await ready(page); };
const ready = page => page.waitForSelector("html[data-ready='1']");
/** What the service worker says; null: there is none. */
const status = page => page.evaluate(async () => {
  const worker = (await navigator.serviceWorker.getRegistration())?.active;
  if (!worker) return null;
  return new Promise(ok => { const c = new MessageChannel(); c.port1.onmessage = e => ok(e.data.ok); worker.postMessage({ op: "status" }, [c.port2]); });
});
const offlineReady = page => expect.poll(async () => (await status(page))?.ready, { timeout: 20_000 }).toBe(true);
const controlled = page => expect.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller)).toBe(true);
const settingsLine = page => page.evaluate(() => { const el = document.createElement("div"); el.innerHTML = Engine.web.offline.settings(); return el.textContent; });
const note = page => page.locator("#updateNote");
/** Versions of user interface, page, engine, worker, texts and help that this page gets. */
const versions = page => page.evaluate(async () => {
  const text = async f => new TextDecoder("latin1").decode(await (await fetch(f)).arrayBuffer());
  const files = ["./", "util.js", "vivaplan.wasm", "worker.js", ...["de", "en", "fr", "it"].flatMap(l => [`i18n/${l}.json`, `hilfe/${l}/00-einstieg.md`])];
  return [...new Set([window.UI_VERSION, tr("test.version"), ...(await Promise.all(files.map(text))).map(t => t.match(/VERSION-[AB]/)?.[0])])];
});
/** Puts B on the server and lets the page look for it like at a visit. */
async function publishB(page) {
  site.served = B.dir;
  await page.reload(); await ready(page);
  await expect(note(page)).toContainText("neue Version", { timeout: 20_000 });
}
async function change(page, amount) {
  await nav(page, "Vermögen & Anlage");
  await field(page, "wealth.cash").fill(String(amount));
  await field(page, "wealth.cash").press("Tab");
  await previewIdle(page);
}
/** The plan as «Speichern» writes it. */
const fileText = page => page.evaluate(() => JSON.parse(JSON.stringify(planForFile(state))));
const cash = page => page.evaluate(() => state.wealth.cash);
const loadB = page => note(page).locator("button").click();

test.beforeAll(() => { builds = fs.mkdtempSync(path.join(os.tmpdir(), "vivaplan-ab-")); A = variant("A"); B = variant("B"); expect(A.version).not.toBe(B.version); });
test.afterAll(() => fs.rmSync(builds, { recursive: true }));
test.beforeEach(async ({ page }) => { site = await server(); await prepare(page); });
test.afterEach(async () => { await site.close().catch(() => {}); });

test.describe("Web version without a network (#502)", () => {
  test("AK1: after the first visit simulation, optimization, series, taxes and all languages with help work without a network", async ({ page, context }) => {
    test.setTimeout(180_000);
    await start(page);
    await expect(page.locator("#toast")).toContainText("offline bereit", { timeout: 20_000 });
    await offlineReady(page);
    expect(await settingsLine(page)).toContain("Offline bereit");
    // #498/AK2: also loading ahead only fetches own files, without parameters and content
    expect(site.log.length).toBeGreaterThan(80);
    expect(site.log.filter(r => r.method !== "GET" || r.length || r.url.includes("?"))).toEqual([]);
    await page.close();
    await site.close();
    const p = await context.newPage(), errors = [];
    p.on("pageerror", e => errors.push(e.message));
    await prepare(p);
    await start(p);
    await setPlan(p, { "returns.source": "bootstrap", "returns.bootstrap.paths": 400 });
    await simulate(p); await done(p);
    await p.locator('#results [data-action="back"], .rbar [data-action="back"]').first().click();
    await setPlan(p, { "returns.source": "historical" });
    await simulate(p); await done(p);
    await p.locator('#results [data-action="back"], .rbar [data-action="back"]').first().click();
    const engine = await p.evaluate(async () => ({ library: JSON.stringify(await Engine.call("library_list", {})).length, taxes: await Engine.call("spending_taxes", { plan: state, path: null }) }));
    expect(engine.library).toBeGreaterThan(100);
    expect(JSON.stringify(engine.taxes)).toMatch(/[1-9]/);
    await setPlan(p, { "returns.source": "bootstrap" });
    await nav(p, "Optimierung");
    await setOpt(p, { strategies: ["fixed_rate"], paths: 200, checkPaths: 200, samples: 4 });
    await p.locator('[data-action="opt-run"]').click();
    await expect(p.locator("#main .optendh").first()).toBeVisible({ timeout: 60_000 });
    await jobOff(p);
    expect(await p.evaluate(() => !!lastOpt && !optError)).toBe(true);
    const titles = [];
    for (const l of LANGUAGES) {
      await p.evaluate(l => I18n.use(l), l);
      await p.evaluate(() => Help.show("offline"));
      await expect(p.locator("#helpBody h1").first()).toBeVisible();
      await expect.poll(async () => titles.includes(await p.locator("#helpBody h1").first().innerText())).toBe(false);
      titles.push(await p.locator("#helpBody h1").first().innerText());
    }
    expect(new Set(titles).size).toBe(4);
    await noErrors(p, errors);
  });

  test("AK1: an incomplete first visit never says that it is ready, the next one completes it", async ({ page }) => {
    site.fail = "/hilfe/it/60-referenz.md";
    await start(page);
    await page.waitForFunction(() => performance.now() > 0);
    await expect.poll(() => site.log.filter(r => r.url === site.fail).length, { timeout: 20_000 }).toBeGreaterThan(0);
    await page.waitForTimeout(1500);
    expect(await status(page)).toBeNull();
    expect(await settingsLine(page)).toContain("Noch nicht offline bereit");
    expect(await page.locator("#toast").textContent()).not.toContain("offline");
    expect(await page.evaluate(() => caches.keys())).toEqual([]);
    site.fail = null;
    await page.reload(); await ready(page);
    await offlineReady(page);
    await expect.poll(() => settingsLine(page)).toContain("Offline bereit");
  });

  test("AK2: the browser finds name, icons and window of the app and could install it", async ({ page }) => {
    await start(page);
    await offlineReady(page);
    const session = await page.context().newCDPSession(page);
    const { data, errors } = await session.send("Page.getAppManifest");
    expect(errors).toEqual([]);
    expect(JSON.parse(data)).toMatchObject({ name: "VivaPlan", short_name: "VivaPlan", display: "standalone", start_url: "./" });
    expect((await session.send("Page.getInstallabilityErrors")).installabilityErrors.map(e => e.errorId).filter(e => e !== "in-incognito")).toEqual([]);
    const sizes = await page.evaluate(async () => {
      const list = [...(await (await fetch("manifest.json")).json()).icons.filter(i => i.type === "image/png").map(i => [i.src, i.sizes]), [document.querySelector('link[rel="apple-touch-icon"]').getAttribute("href"), "180x180"]];
      return Promise.all(list.map(async ([src, size]) => { const b = await createImageBitmap(await (await fetch(src)).blob()); return [size, `${b.width}x${b.height}`]; }));
    });
    expect(sizes.length).toBe(3);
    for (const [named, real] of sizes) expect(real).toBe(named);
  });

  test("AK4: until the click everything comes from A, also after a restart without a network; then from B", async ({ page, context }) => {
    test.setTimeout(120_000);
    await start(page); await offlineReady(page); await controlled(page);
    await publishB(page);
    expect(await versions(page)).toEqual([A.mark]);
    // closing all tabs lets the browser start the new service worker; still A
    await page.close();
    await site.close();
    let p = await context.newPage(); await prepare(p);
    await start(p);
    expect(await versions(p)).toEqual([A.mark]);
    await setPlan(p, { "returns.source": "bootstrap", "returns.bootstrap.paths": 200 });
    await simulate(p); await done(p);
    await expect(note(p)).toBeVisible();
    expect(await status(p)).toEqual({ latest: B.version, current: A.version, ready: true });
    // click without a network: B is complete on the device
    const loaded = p.waitForEvent("load");
    await loadB(p); await loaded; await ready(p);
    expect(await versions(p)).toEqual([B.mark]);
    await expect(note(p)).toHaveCount(0);
    await p.close();
    p = await context.newPage(); await prepare(p);
    await start(p);
    expect(await versions(p)).toEqual([B.mark]);
    expect((await p.evaluate(() => caches.keys())).sort()).toEqual([`vivaplan-${B.version}`, "vivaplan-state"].sort());
  });

  for (const [name, break_] of Object.entries({
    "a missing file": () => { site.served = B.dir; site.fail = "/vivaplan.wasm"; },
    "files of two versions": () => {
      const mixed = path.join(builds, "mixed");
      fs.cpSync(B.dir, mixed, { recursive: true }); fs.copyFileSync(path.join(A.dir, "i18n/fr.json"), path.join(mixed, "i18n/fr.json"));
      site.served = mixed;
    },
  }))
    test(`AK4: with ${name} B is not offered and A stays usable`, async ({ page, context }) => {
      await start(page); await offlineReady(page); await controlled(page);
      break_(); site.log.length = 0;
      await page.reload(); await ready(page);
      await expect.poll(() => site.log.filter(r => r.url === "/vivaplan.wasm").length, { timeout: 20_000 }).toBeGreaterThan(0);
      await expect.poll(async () => (await page.evaluate(() => caches.keys())).includes(`vivaplan-${B.version}`)).toBe(false);
      await expect(note(page)).toHaveCount(0);
      await page.close(); await site.close();
      const p = await context.newPage(); await prepare(p);
      await start(p);
      expect(await versions(p)).toEqual([A.mark]);
      await setPlan(p, { "returns.source": "bootstrap", "returns.bootstrap.paths": 200 });
      await simulate(p); await done(p);
      // complete again: now it is offered
      await site.start(site.port); site.fail = null; site.served = B.dir;
      await p.reload(); await ready(p);
      await expect(note(p)).toBeVisible({ timeout: 20_000 });
    });

  test("AK3: with unsaved changes it asks; afterwards both tabs have their plan and mark again", async ({ page, context }) => {
    test.setTimeout(120_000);
    await withoutPickers(page);
    await start(page); await offlineReady(page); await controlled(page);
    await publishB(page);
    const other = await context.newPage(); await prepare(other);
    await start(other); await expect(note(other)).toBeVisible();
    await change(other, 222000);
    // question also for the changes of the other tab; cancelling changes nothing
    await loadB(page);
    await expect(page.locator("#ask")).toContainText("ungespeicherte Änderungen");
    await page.locator('#ask button[value="cancel"]').click();
    expect(await versions(page)).toEqual([A.mark]);
    await change(page, 111000);
    const plans = [await fileText(page), await fileText(other)];
    await loadB(page);
    await expect(page.locator("#ask")).toContainText("ungespeicherte Änderungen");
    const loaded = [page.waitForEvent("load"), other.waitForEvent("load")];
    await page.locator('#ask button[value="ok"]').click();
    await Promise.all(loaded);
    for (const [i, p] of [page, other].entries()) {
      await ready(p);
      expect(await versions(p)).toEqual([B.mark]);
      expect(differences(plans[i], await fileText(p))).toEqual([]);
      expect(await cash(p)).toBe([111000, 222000][i]);
      await expect(p.locator("#dirty")).toHaveText("● ungespeichert");
      expect(await p.evaluate(() => current)).toBe("wealth");
      await expect(p.locator("dialog[open]")).toHaveCount(0);
    }
    // each has kept its own change once
    const kept = await page.evaluate(() => Object.keys(localStorage).filter(k => k.startsWith("rp.recovery.")).map(k => JSON.parse(localStorage.getItem(k)).plan.wealth.cash).sort());
    expect(kept).toEqual([111000, 222000]);
  });

  test("AK3: a saved plan comes back without a question and without the mark; a computation is mentioned", async ({ page }) => {
    await withoutPickers(page);
    await start(page); await offlineReady(page); await controlled(page);
    await publishB(page);
    await change(page, 333000);
    await Promise.all([page.waitForEvent("download"), page.locator('header [data-action="save"]').click()]);
    const [file, mark] = await page.evaluate(() => [document.getElementById("fileName").textContent, document.getElementById("dirty").textContent]);
    await setPlan(page, LONG);
    await simulate(page);
    await expect(page.locator("html")).toHaveAttribute("data-job", "on");
    await page.evaluate(() => document.querySelector('#updateNote button').click());
    await expect(page.locator("#ask")).toContainText("Berechnung wird abgebrochen");
    await page.locator('#ask button[value="cancel"]').click();
    await page.evaluate(() => document.getElementById("jobCancel").click());
    await jobOff(page);
    const loaded = page.waitForEvent("load");
    await page.evaluate(() => document.querySelector('#updateNote button').click());
    await loaded; await ready(page);
    expect(await versions(page)).toEqual([B.mark]);
    expect(await cash(page)).toBe(333000);
    await expect(page.locator("#fileName")).toHaveText(file);
    await expect(page.locator("#dirty")).toHaveText(mark);
  });

  test("#503: an own time series computes without a network and stays after the change to a new version", async ({ page }) => {
    test.setTimeout(120_000);
    await start(page); await offlineReady(page); await controlled(page);
    await publishB(page);
    const text = `Years,Stocks,Bonds,Inflation\n${Array.from({ length: 90 }, (_, i) => `${1930 + i},${i % 3 ? 0.09 : -0.1},0.02,0.01`).join("\n")}\n`;
    await nav(page, "Vermögen & Anlage");
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.locator('[data-action="series-import"]').click()]);
    await chooser.setFiles({ name: "Eigene.csv", mimeType: "text/csv", buffer: Buffer.from(text) });
    await page.locator("#seriesFrom").selectOption({ label: "Eigene" });
    await setPlan(page, { "returns.source": "bootstrap", "returns.bootstrap.paths": 200 });
    const result = () => page.evaluate(async () => { const r = await Engine.call("run_simulation", { plan: state, path: null }); delete r.elapsedMs; return r; });
    const before = await result();
    expect([before.error, !!before.batch]).toEqual([null, true]);
    await site.close();
    await loadB(page);
    await expect(page.locator("#ask")).toContainText("ungespeicherte Änderungen");
    const loaded = page.waitForEvent("load");
    await page.locator('#ask button[value="ok"]').click();
    await loaded; await ready(page);
    expect(await versions(page)).toEqual([B.mark]);
    expect(await page.evaluate(() => state.returns.series)).toBe("library:Eigene.csv");
    expect(differences(await result(), before).slice(0, 5)).toEqual([]);
    await simulate(page); await done(page);
  });

  test("AK3: if the browser cannot keep the plan, the new version is not loaded", async ({ page }) => {
    await start(page); await offlineReady(page); await controlled(page);
    await publishB(page);
    await change(page, 444000);
    await page.evaluate(() => { Storage.prototype.setItem = () => { throw new DOMException("full", "QuotaExceededError"); }; });
    await loadB(page);
    await expect(page.locator("#ask")).toContainText("Speichern Sie sie als Datei");
    await page.locator('#ask button[value="ok"]').click();
    expect(await cash(page)).toBe(444000);
    expect((await status(page)).current).toBe(A.version);
    expect(await versions(page)).toEqual([A.mark]);
  });

  test("#500/AK6: deleting all data also removes files and service worker; they come back at the next visit", async ({ page }) => {
    await start(page); await offlineReady(page); await controlled(page);
    const left = () => page.evaluate(async () => [(await navigator.serviceWorker.getRegistrations()).length, (await caches.keys()).length, !!navigator.serviceWorker.controller]);
    expect(await left()).toEqual([1, 2, true]);
    await page.locator('header [data-action="settings"]').click();
    await expect(page.locator("#offlineState")).toContainText("Offline bereit");
    await page.locator('#settings [data-action="web-clear"]').click();
    await expect(page.locator("#ask")).not.toContainText("nicht erreichbar");
    const loaded = page.waitForEvent("load");
    await page.locator('#ask button[value="ok"]').click();
    await loaded; await ready(page);
    await page.waitForTimeout(1500);
    expect(await left()).toEqual([0, 0, false]);
    await page.reload(); await ready(page);
    await offlineReady(page);
  });

  test("#500/AK6: without a network deleting warns first and ends with a message", async ({ page }) => {
    await start(page); await offlineReady(page); await controlled(page);
    await site.close();
    await page.evaluate(() => { ACTIONS["web-clear"](); });
    await expect(page.locator("#ask")).toContainText("Server ist zurzeit nicht erreichbar");
    await page.locator('#ask button[value="ok"]').click();
    await expect(page.locator("body")).toContainText("sind gelöscht");
    expect(await page.evaluate(async () => [(await caches.keys()).length, localStorage.length, (await navigator.serviceWorker.getRegistrations()).length])).toEqual([0, 0, 0]);
  });
});

test.describe("Web version without https (#502)", () => {
  test("AK5: the page computes and says nothing about offline use or installing", async ({ page }) => {
    site.url = `http://vivaplan.test:${site.port}/`; // playwright.config.js: a name for this computer
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    await start(page);
    expect(await page.evaluate(() => [isSecureContext, "serviceWorker" in navigator])).toEqual([false, false]);
    await setPlan(page, { "returns.source": "bootstrap", "returns.bootstrap.paths": 200 });
    await simulate(page); await done(page);
    await page.locator('header [data-action="settings"]').click();
    await expect(page.locator('#settings [data-action="web-clear"]')).toBeVisible();
    await expect(page.locator("#offlineState")).toHaveCount(0);
    await expect(note(page)).toHaveCount(0);
    expect(site.log.some(r => r.url === "/sw.js")).toBe(false);
    await noErrors(page, errors);
  });
});
