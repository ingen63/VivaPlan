// #502: Service worker of the web version: keeps all files of a version on the device, so that the page works without a
// network, and delivers a new version only after the user has agreed. `make web` fills in BUILD (tools/web_offline.py).
// - Every version has a cache of its own. It counts only when all files are there and match their checksum: a server that
//   is being updated never leads to a mixture.
// - The files come from the version in use (STATE), not from the version of this script: browsers start a waiting service
//   worker on their own as soon as all tabs are closed. A new script therefore serves the old version until «use».
// - Messages of the page (offline.js): status, fill, claim, use. A page of an old version talks to a newer script: keep
//   their meaning when changing something here.
"use strict";
const BUILD = { version: "", files: {} };
const PREFIX = "vivaplan-", STATE = "vivaplan-state";
const SCOPE = self.registration.scope;
const cacheName = version => PREFIX + version;
const urlOf = path => new URL(path, SCOPE).href;
/** Entries that are no files: the version in use, and the number of files of a complete cache. */
const CURRENT = urlOf("current.version"), COMPLETE = urlOf("complete.version");
const PARALLEL = 6;

// ---------- Versions on the device ----------
async function complete(version) {
  if (!version || !await caches.has(cacheName(version))) return false;
  const cache = await caches.open(cacheName(version)), mark = await cache.match(COMPLETE);
  return !!mark && (await cache.keys()).length === +await mark.text() + 1;
}
/** Version in use. If its files are gone (deleted by the browser) this one takes over; null: none is complete. */
async function current() {
  const entry = await (await caches.open(STATE)).match(CURRENT), version = await entry?.text();
  if (version && await caches.has(cacheName(version))) return version;
  if (!await complete(BUILD.version)) return null;
  await use();
  return BUILD.version;
}
const use = async () => (await caches.open(STATE)).put(CURRENT, new Response(BUILD.version));
/** Deletes all versions except the one in use and this one. */
async function tidy() {
  const keep = [STATE, cacheName(await current()), cacheName(BUILD.version)];
  await Promise.all((await caches.keys()).filter(k => k.startsWith(PREFIX) && !keep.includes(k)).map(k => caches.delete(k)));
}

// ---------- Loading a version ----------
async function load(cache, path, checksum) {
  // the address of the page itself instead of index.html, which some servers redirect
  const r = await fetch(urlOf(path === "index.html" ? "./" : path), { cache: "no-cache" });
  if (!r.ok) throw new Error(`${path}: ${r.status}`);
  const bytes = await r.arrayBuffer(), digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  if ([...digest].map(b => b.toString(16).padStart(2, "0")).join("") !== checksum) throw new Error(`${path}: not from version ${BUILD.version}`);
  const headers = new Headers(r.headers); // with the security policy of the server
  headers.delete("content-encoding"); headers.delete("content-length"); // the bytes are unpacked
  await cache.put(urlOf(path), new Response(bytes, { headers }));
}
let filling = null;
/** Loads all files of this version; if one fails nothing stays. */
function fill() {
  return filling ||= (async () => {
    if (await complete(BUILD.version)) return;
    const name = cacheName(BUILD.version), files = Object.entries(BUILD.files);
    await caches.delete(name);
    try {
      const cache = await caches.open(name);
      let next = 0;
      await Promise.all(Array.from({ length: PARALLEL }, async () => { while (next < files.length) await load(cache, ...files[next++]); }));
      await cache.put(COMPLETE, new Response(String(files.length)));
    } catch (e) { await caches.delete(name); throw e; }
  })().finally(() => { filling = null; });
}

self.addEventListener("install", e => e.waitUntil(fill().then(() => self.skipWaiting())));
self.addEventListener("activate", e => e.waitUntil(tidy()));

// ---------- Delivering ----------
async function answer(request, path) {
  try {
    const version = await current();
    const file = version && await (await caches.open(cacheName(version))).match(urlOf(path || "index.html"));
    if (file) return file;
  } catch (e) { console.error(e); } // storage not usable: from the server
  return fetch(request);
}
self.addEventListener("fetch", e => {
  const url = new URL(e.request.url), scope = new URL(SCOPE);
  if (e.request.method !== "GET" || url.origin !== scope.origin || !url.pathname.startsWith(scope.pathname)) return;
  const path = url.pathname.slice(scope.pathname.length);
  if (path !== "sw.js") e.respondWith(answer(e.request, path));
});

// ---------- Messages of the page ----------
const COMMANDS = {
  /** `latest`: version of this script; `current`: version in use; `ready`: works without a network. */
  async status() { const version = await current(); return { latest: BUILD.version, current: version, ready: await complete(version) }; },
  async fill() { await fill(); return COMMANDS.status(); },
  /** A page that came from the server and has the version in use gets its other files from here from now on. */
  async claim() { await self.clients.claim(); return true; },
  /** The user wants this version: all open pages load again. */
  async use() {
    if (!await complete(BUILD.version)) await fill();
    await use(); await tidy();
    for (const c of await self.clients.matchAll({ includeUncontrolled: true, type: "window" })) c.postMessage({ changed: BUILD.version });
    return true;
  },
};
self.addEventListener("message", e => {
  const command = Object.hasOwn(COMMANDS, e.data?.op) ? COMMANDS[e.data.op] : null, port = e.ports[0];
  if (command && port) e.waitUntil(command().then(ok => port.postMessage({ ok }), error => port.postMessage({ error: String(error) })));
});
