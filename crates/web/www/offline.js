// #502: Works without a network and offers new versions. Registers the service worker (sw.js), says when the page is ready
// for use without a network, and loads a new version only on click. Only the page built by `make web` loads this script
// (after files.js, before start.js). Without https there is no service worker: then the page says nothing about it (AK5).
"use strict";
VivaPlanWeb.offline = (() => {
  const container = window.isSecureContext ? navigator.serviceWorker : undefined;
  /** Version of this page, filled in by `make web`. */
  const VERSION = document.querySelector('meta[name="vivaplan-build"]').content;
  /** An open page looks for a new version when it is shown again, at most this often. */
  const LOOK_MS = 3600_000;
  /** The first visit loads all files a second time: only after the page has started, or if it does not start. */
  const START_MS = 10_000;
  const ANSWER_MS = 30_000, PEERS_MS = 500;
  /** «Alle Daten löschen» has just reloaded the page: nothing is stored again before the next visit. */
  const cleared = !!history.state?.cleared;
  if (cleared) history.replaceState(null, "");

  let ready = false, looked = 0, leaving = false, newer = false;

  /** Answer of the service worker; null: none, or an error. */
  async function askWorker(op) {
    const worker = (await container.getRegistration())?.active;
    if (!worker) return null;
    return new Promise(ok => {
      const { port1, port2 } = new MessageChannel(), timer = setTimeout(ok, ANSWER_MS, null);
      port1.onmessage = ({ data }) => { clearTimeout(timer); if (data.error) console.warn(data.error); ok(data.ok ?? null); };
      worker.postMessage({ op }, [port2]);
    });
  }

  // ---------- State ----------
  const stateText = () => tr(ready ? "webOffline.ready" : "webOffline.notReady");
  function setReady(value) {
    const first = value && !ready;
    ready = value;
    const el = document.getElementById("offlineState");
    if (el) el.textContent = stateText();
    return first;
  }
  /** Compares this page with what is on the device. `said`: it was ready before this visit, no message. */
  async function check(said = false) {
    let s = await askWorker("status");
    if (s && !s.ready) s = await askWorker("fill"); // the browser has deleted files
    newer = !!s && (s.latest !== VERSION || s.current !== VERSION);
    if (s && !newer && !container.controller) await askWorker("claim");
    if (setReady(!!s?.ready) && !said && !newer) toast(tr("webOffline.nowReady"));
    showNotice();
  }
  function showNotice() {
    const old = document.getElementById("updateNote");
    if (!newer) return old?.remove();
    const el = old ?? document.createElement("div");
    el.id = "updateNote"; el.setAttribute("role", "status");
    el.innerHTML = `<span>${tr("webOffline.newVersion")}</span><button type="button" class="btn small" data-action="web-update">${tr("webOffline.load")}</button>`;
    if (old) return;
    const header = document.querySelector("header");
    if (header) return header.after(el);
    el.querySelector("button").onclick = update; // the page did not start: a new version may help
    document.body.prepend(el);
  }

  // ---------- Loading the new version (AK3) ----------
  /** What would be lost in this tab: unsaved changes, a computation; `safe`: the plan can be handed over. */
  function situation() {
    document.activeElement?.blur?.(); // takes over what is being typed
    return { dirty, busy: document.documentElement.dataset.job === "on", safe: !state || VivaPlanWeb.files.handOver(true) };
  }
  const channel = container && window.BroadcastChannel ? new BroadcastChannel("vivaplan-tabs") : null;
  if (channel) channel.onmessage = ({ data }) => {
    if (data.question) channel.postMessage({ answer: data.question, ...situation() });
  };
  /** Situation of the other open tabs; one that is asleep does not answer, it keeps its plan when it wakes up. */
  async function peers() {
    if (!channel) return [];
    const list = [], question = Math.random().toString(36).slice(2), take = ({ data }) => { if (data.answer === question) list.push(data); };
    channel.addEventListener("message", take);
    channel.postMessage({ question });
    await new Promise(ok => setTimeout(ok, PEERS_MS));
    channel.removeEventListener("message", take);
    return list;
  }
  async function update() {
    const tabs = [situation(), ...await peers()], title = tr("webOffline.title");
    if (tabs.some(t => !t.safe)) return inform(title, `<p>${tr("webOffline.notSafe")}</p>`);
    const lost = [tabs.some(t => t.dirty) && "webOffline.dirtyText", tabs.some(t => t.busy) && "webOffline.busyText"].filter(Boolean);
    if (lost.length && await ask(title, lost.map(k => `<p>${tr(k)}</p>`).join(""), null, tr("webOffline.load")) !== true) return;
    if (!await askWorker("use")) return inform(title, `<p>${tr("webOffline.failed")}</p>`);
    changeOver();
  }
  /** The version in use has changed, here or in another tab: load it with the same plan. */
  function changeOver() {
    if (leaving) return;
    if (!situation().safe || (state && !VivaPlanWeb.files.handOver())) { newer = true; return showNotice(); }
    leaving = true;
    location.reload();
  }

  // ---------- Start ----------
  async function look() {
    looked = Date.now();
    try {
      const before = await container.getRegistration();
      const registration = await container.register("sw.js", { updateViaCache: "none" });
      registration.onupdatefound = () => {
        const worker = registration.installing;
        worker?.addEventListener("statechange", () => { if (worker.state === "activated") check().catch(console.warn); });
      };
      registration.onupdatefound();
      if (before?.active) await registration.update();
    } catch (e) { console.warn(e); } // without a network, or not allowed
    await check(); // also what the browser has found on its own while the page was starting
  }
  async function start() {
    container.addEventListener("message", ({ data }) => { if (data?.changed && data.changed !== VERSION) changeOver(); });
    container.startMessages();
    const known = !!(await container.getRegistration())?.active;
    if (known) await check(true);
    const root = document.documentElement;
    await new Promise(ok => {
      setTimeout(ok, START_MS);
      new MutationObserver((_, o) => { if (root.dataset.ready) { o.disconnect(); ok(); } }).observe(root, { attributes: true, attributeFilter: ["data-ready"] });
    });
    await look();
    addEventListener("online", () => { if (!ready) look(); });
    document.addEventListener("visibilitychange", () => { if (!document.hidden && Date.now() - looked > LOOK_MS) look(); });
  }
  if (container && !cleared) start().catch(console.warn);

  Object.assign(ACTIONS, { "web-update": update });
  I18n.onChange(showNotice);
  return {
    /** Line for the settings; empty where the browser cannot do it. */
    settings: () => (container ? `<p class="hint" id="offlineState" style="grid-column:1/-1">${stateText()}</p>` : ""),
    /** True if the server answers; the service worker does not deliver its own script. */
    online: () => fetch("sw.js", { cache: "no-store" }).then(r => r.ok, () => false),
  };
})();
