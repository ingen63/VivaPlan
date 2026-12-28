// VivaPlan user interface: events, undo, shortcuts, links, videos, AI connection and menu (#318; order of loading in index.html).
"use strict";

// ---------- Events ----------
/** Tells the desktop app whether there are unsaved changes (for the question when quitting). */
function pushDirty() {
  if (Engine.inApp) Engine.call("set_dirty", { dirty }).catch(() => {});
  Engine.web?.files.changed(); // #500/AK4
}
/** Mark next to the file name: «ungespeichert», in the web version also «heruntergeladen» (#500/AK2). */
function showDirty() { $("#dirty").textContent = dirty ? tr("file.unsaved") : Engine.web?.files.downloaded ? tr("webFiles.mark") : ""; }
function markDirty() { dirty = true; showDirty(); pushDirty(); History.note(); stepTouched(); }

// ---------- Undo / redo ----------
/** History of the plan as JSON snapshots; quick inputs are merged. */
const History = {
  stack: [], pos: -1, timer: 0,
  /** #474: snapshot of the saved state (null: unsaved); undoing back to it clears the mark «ungespeichert». */
  saved: null,
  reset() { clearTimeout(this.timer); this.stack = [JSON.stringify(state)]; this.pos = 0; invalidFields.clear(); this.saved = dirty ? null : this.stack[0]; },
  markSaved() { this.commit(); this.saved = this.stack[this.pos]; },
  /** #474: change that does not count as an edit of the plan (e.g. the settings an optimization ran with): in the current and the saved snapshot. */
  quiet(f) {
    f(state);
    this.patch(f);
    if (this.saved !== null) { const o = JSON.parse(this.saved); f(o); this.saved = JSON.stringify(o); }
  },
  note() { clearTimeout(this.timer); this.timer = setTimeout(() => this.commit(), 400); },
  commit() {
    clearTimeout(this.timer);
    const j = JSON.stringify(state);
    if (j === this.stack[this.pos]) return;
    this.stack = this.stack.slice(0, this.pos + 1); this.stack.push(j);
    if (this.stack.length > 200) this.stack.shift();
    this.pos = this.stack.length - 1;
  },
  /** Changes the current step without creating a new one (derived values, #100). */
  patch(f) {
    if (this.pos < 0 || !this.stack[this.pos]) return;
    const o = JSON.parse(this.stack[this.pos]); f(o); this.stack[this.pos] = JSON.stringify(o);
  },
  undo() { this.commit(); if (this.pos <= 0) return toast(tr("history.nothingUndo")); this.pos--; this.apply(); },
  redo() { this.commit(); if (this.pos >= this.stack.length - 1) return toast(tr("history.nothingRedo")); this.pos++; this.apply(); },
  apply() {
    state = JSON.parse(this.stack[this.pos]); invalidFields.clear();
    dirty = this.saved === null || this.stack[this.pos] !== this.saved; showDirty(); pushDirty();
    if (!$("#results").hidden) showResults(false);
    renderSection(); refreshSeriesInfo();
  }
};

// ---------- Keyboard shortcuts ----------
const IS_MAC = /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
const MOD = IS_MAC ? "⌘" : "Ctrl+", SHIFT = IS_MAC ? "⇧" : "Shift+";
/** #498: Shortcuts the web version does not have: those of the browser (new window, choice of the tab, zoom) and the import. */
const NOT_IN_WEB = /^(n|i|[0-9])$/;
let SHORTCUTS;
onLanguage(() => SHORTCUTS = [
  [`${MOD}N`, tr("shortcuts.new"), "new"], [`${MOD}O`, tr("shortcuts.open"), "open"], [`${MOD}S`, tr("shortcuts.save"), "save"], [`${SHIFT}${MOD}S`, tr("shortcuts.saveAs"), "saveas"],
  [`${MOD}I`, tr("shortcuts.import"), "import"], [`${MOD},`, tr("shortcuts.settings"), "settings"], [`${MOD}↩`, tr("shortcuts.run"), "run"], ["Esc", tr("shortcuts.back"), "back"],
  [`${MOD}Z`, tr("shortcuts.undo"), "undo"], [`${SHIFT}${MOD}Z`, tr("shortcuts.redo"), "redo"],
  [`${MOD}1 … ${MOD}9, ${MOD}0`, tr("shortcuts.sections"), null],
  [`${MOD}↑ / ${MOD}↓`, tr("shortcuts.prevNext"), null], [`${MOD}/`, tr("shortcuts.overview"), "help"],
  ["F1", tr("shortcuts.helpTopic"), null], [`${SHIFT}${MOD}?`, tr("shortcuts.manual"), null]
].filter(([k]) => !Engine.web || !NOT_IN_WEB.test(k.split(" ")[0].replace(MOD, "").toLowerCase())));
let lastCommand = { id: "", t: 0 };
/** Runs a command (menu of the desktop app or keyboard); a duplicate trigger is ignored. */
function command(id) {
  const now = performance.now();
  if (lastCommand.id === id && now - lastCommand.t < 250) return;
  lastCommand = { id, t: now };
  if ($("#ask").open && id !== "help") return;
  if ($("#welcome").open) return;
  if ($("#disclaimer").open) return;
  if (id === "undo") return History.undo();
  if (id === "redo") return History.redo();
  if (id === "help") return inform(tr("shortcuts.title"), `<div class="kbd">${SHORTCUTS.map(([k, t]) => `<kbd>${esc(k)}</kbd><span>${esc(t)}</span>`).join("")}</div>`);
  if (id === "about") return showAbout();
  if (id === "welcome") return showWelcome();
  if (id === "steps") return Steps.show();
  if (id === "support") return openLink("donate");
  if (id === "videos") return showVideos();
  if (id === "connectai") return showConnectAi();
  if (id === "back") { if (!$("#results").hidden) showResults(false); return; }
  if (/^recent-\d+$/.test(id)) return openRecent(+id.slice(7));
  ACTIONS[id]?.({});
}
// #237: External addresses: fixed list in links.json (id → address), the same file the desktop app compiles in. The desktop
// app opens an entry in the default browser (command open_link takes only ids of the list), the development server
// in a new browser tab. Nothing is loaded from the internet.
let linkTable = null;
async function linkUrl(id) {
  linkTable ??= fetch("links.json").then(r => r.json());
  return (await linkTable)[id];
}
async function openLink(id) {
  try {
    if (Engine.inApp) return await Engine.call("open_link", { id });
    const url = await linkUrl(id);
    if (url) window.open(url, "_blank", "noopener");
  } catch (e) { toast(errText(e)); }
}
// #240: Introductory videos, one per length (2min, 10min) and language; opened like every external address via the
// fixed list (ids video-<length>-<language>), in the language set.
const videoLink = len => `video-${len}-${I18n.language()}`;
function showVideos() {
  const row = (len, min, key) => `<li><a href="#" data-action="video" data-video="${len}"><b>${tr(`videos.${key}`)}</b></a>
    · ${tr("videos.length", { min })}<br><span class="hint">${tr(`videos.${key}Text`)}</span></li>`;
  inform(tr("videos.title"), `<ul id="videoList" style="margin:0;padding-left:18px;line-height:1.6">${row("2min", 2, "short")}${row("10min", 10, "long")}</ul>
    <p class="hint">${tr("videos.browser")}</p>`);
}
// #213: «Mit KI verbinden»: one instruction per AI program with the place of its configuration and a setup line to
// copy. The app only shows and copies; it writes no configuration and loads nothing. #263: every line carries the
// plan folder (--allow-dir) and, if chosen, --read-only. The path of the program comes
// from the desktop app (`cliPath` of app_info, the program next to the app); without it the usual path of the system.
const IS_WIN = /Win/.test(navigator.platform || navigator.userAgent);
const CLI_DEFAULT = IS_MAC ? "/Applications/VivaPlan.app/Contents/MacOS/vivaplan"
  : IS_WIN ? "%LOCALAPPDATA%\\VivaPlan\\vivaplan.exe" : "/usr/bin/vivaplan";
let aiLines = [];
/** #263: what the dialog shows: program path, version, plan folder (--allow-dir) and switch «read only». */
const aiSetup = { cli: "", version: "…", dir: "", readOnly: false, bundled: false };
/** Arguments of the server: #263/AK4 the plan folder as --allow-dir, AK5 «read only» as --read-only. */
const aiArgs = (dir, readOnly) => ["mcp", "--allow-dir", dir, ...(readOnly ? ["--read-only"] : [])];
/** #321: name of the package for Claude Desktop of this system (as tools/mcpb.py names it); "" without a package. */
const mcpbFile = version => IS_MAC ? `VivaPlan_${version}_aarch64.mcpb` : IS_WIN ? `VivaPlan_${version}_x64.mcpb` : "";
/** #384/AK4: Claude Desktop: the package of the app bundle with one click, otherwise the download (#321: macOS and
 * Windows; Linux has no Claude Desktop and no package). */
function claudePackage(version, bundled) {
  if (bundled) return `${tr("ai.claudeDesktop.bundled")} <button type="button" class="btn" data-action="mcpb-install">${tr("ai.claudeDesktop.install")}</button>`;
  const file = mcpbFile(version);
  return file ? tr("ai.claudeDesktop.mcpb", { file }) : "";
}
/** Setup per AI program: name (product names, not translated), text key, configuration file, line to copy. */
function aiPrograms({ cli, version, dir, readOnly, bundled }) {
  const home = IS_WIN ? "%USERPROFILE%" : "~";
  const sep = IS_WIN ? "\\" : "/";
  const args = aiArgs(dir, readOnly);
  const json = JSON.stringify({ mcpServers: { vivaplan: { command: cli, args } } });
  const shell = a => /\s/.test(a) ? `"${a}"` : a;
  const claudeConfig = IS_MAC ? "~/Library/Application Support/Claude/claude_desktop_config.json"
    : IS_WIN ? "%APPDATA%\\Claude\\claude_desktop_config.json" : "~/.config/Claude/claude_desktop_config.json";
  return [
    { id: "claudeDesktop", name: "Claude Desktop", config: claudeConfig, line: json, extra: claudePackage(version, bundled) },
    { id: "claudeCode", name: "Claude Code", config: "", line: `claude mcp add --scope user vivaplan -- ${[cli, ...args].map(shell).join(" ")}` },
    // TOML: the program as a literal string (backslashes stay); the arguments as basic strings, escaped like JSON
    { id: "chatgpt", name: "ChatGPT Desktop", config: `${home}${sep}.codex${sep}config.toml`,
      line: `[mcp_servers.vivaplan]\ncommand = '${cli}'\nargs = [${args.map(a => JSON.stringify(a)).join(", ")}]` },
    { id: "lmstudio", name: "LM Studio", config: `${home}${sep}.lmstudio${sep}mcp.json`, line: json },
  ];
}
/** #263: writes the plan folder and the setup lines anew after «Ordner wählen …» or the switch «read only». */
function aiRender() {
  aiLines = [aiSetup.cli, ...aiPrograms(aiSetup).map(p => p.line)];
  const dir = $("#aiDir");
  if (dir) dir.textContent = aiSetup.dir;
  document.querySelectorAll("#connectAi section.aiprog pre").forEach((pre, i) => { pre.textContent = aiLines[i + 1]; });
}
async function showConnectAi() {
  let info = null;
  try { info = await Engine.call("app_info"); } catch { /* without the engine the usual path */ }
  let pkg = null;
  try { pkg = await Engine.call("mcpb_status"); } catch { /* without the command no package to offer */ }
  Object.assign(aiSetup, { cli: info?.cliPath || CLI_DEFAULT, version: info?.version ?? "…", bundled: !!pkg?.bundled,
    dir: info?.planDir || (IS_WIN ? "%USERPROFILE%\\Documents" : "~/Documents"), readOnly: false });
  const programs = aiPrograms(aiSetup);
  aiLines = [aiSetup.cli, ...programs.map(p => p.line)];
  const copy = i => `<button type="button" class="btn aicopy" data-action="ai-copy" data-copy="${i}" title="${esc(tr("ai.copyTitle"))}">${tr("ai.copy")}</button>`;
  const code = i => `<div class="aicode"><pre>${esc(aiLines[i])}</pre>${copy(i)}</div>`;
  const section = (p, i) => `<section class="aiprog" data-program="${p.id}"><h4>${esc(p.name)}</h4>
    ${p.extra ? `<p class="hint">${p.extra}</p>` : ""}
    <p class="hint">${tr(`ai.${p.id}.steps`, { config: `<code>${esc(p.config)}</code>` })}</p>${code(i + 1)}</section>`;
  const pick = Engine.inApp ? `<button type="button" class="btn aipick" data-action="ai-folder">${tr("ai.chooseFolder")}</button>` : "";
  inform(tr("ai.title"), `<div id="connectAi"><p style="margin-top:0">${tr("ai.intro")}</p>
    <p class="hint">${tr("ai.path")}</p>${code(0)}
    <p class="hint">${tr("ai.folder")}</p><div class="aidir"><pre id="aiDir">${esc(aiSetup.dir)}</pre>${pick}</div>
    <label class="aiopt"><input type="checkbox" id="aiReadOnly"> ${tr("ai.readOnly")}</label>
    ${programs.map(section).join("")}
    <p class="hint">${tr("ai.privacy")} <a href="#" data-action="ai-help" data-topic="privacy">${tr("ai.privacyLink")}</a> ·
    <a href="#" data-action="ai-help" data-topic="ref-mcp">${tr("ai.moreLink")}</a></p>
    <p class="hint" id="aiIncognito">${tr("ai.incognito", { link: `<a href="#" data-action="ai-help" data-topic="ref-mcp">${tr("ai.incognitoLink")}</a>` })}</p></div>`);
}
/** #263/AK4: «Ordner wählen …»: the folder dialog of the system, opened at the shown folder. */
async function aiFolder() {
  try {
    const dir = await Engine.call("pick_plan_folder", { start: aiSetup.dir });
    if (dir) { aiSetup.dir = dir; aiRender(); }
  } catch (e) { toast(errText(e)); }
}
document.addEventListener("change", e => {
  if (e.target?.id === "aiReadOnly") { aiSetup.readOnly = e.target.checked; aiRender(); }
});
/** #384/AK3: opens the package of the app bundle with the default program (Claude Desktop asks to install it). */
async function mcpbInstall() {
  try { await Engine.call("mcpb_install"); } catch (e) { toast(errText(e)); }
}
/** #384/AK2: at the start, the hint at a package in Claude Desktop older than the app accepts. #412: otherwise, after an
 * update of the app, the offer of the package of the bundle. In the browser only with the test access `#mcpb=<n>`
 * (recorded number <n>; `none`: no record) or `#mcpbv=<version>` (recorded version of the package). */
async function mcpbCheck(initial) {
  if (Engine.web) return; // #498
  const test = initial.find(p => p.startsWith("mcpb="));
  const testVersion = initial.find(p => p.startsWith("mcpbv="));
  if (!Engine.inApp && !test && !testVersion) return;
  const api = test ? Number(test.slice(5)) : NaN;
  const args = { ...(Number.isInteger(api) ? { api } : {}), ...(testVersion ? { version: decodeURIComponent(testVersion.slice(6)) } : {}) };
  let st = null;
  try { st = await Engine.call("mcpb_status", args); } catch { return; }
  if (st?.outdated) mcpbOutdated(st);
  else if (st?.offer) mcpbOfferUpdate(st);
}
/** #384/AK2: the hint at an outdated contract, with the button when the bundle has a package. */
function mcpbOutdated(st) {
  const d = $("#mcpbOffer"), install = $("#mcpbInstall");
  install.hidden = !st.bundled;
  install.onclick = async e => { e.preventDefault(); d.close(); await mcpbInstall(); };
  d.showModal();
}
/** #412/AK2–AK4: says what happens and opens the package of the bundle on «Öffnen» (the app then remembers the
 * version); an error stays in the dialog with the way out over «Mit KI verbinden …», «Später» remembers nothing. */
function mcpbOfferUpdate(st) {
  const d = $("#mcpbUpdate"), status = $("#mcpbUpdateStatus");
  $("#mcpbUpdateText").textContent = tr("mcpb.updateText", { version: st.version });
  status.textContent = "";
  $("#mcpbUpdateOpen").onclick = async e => {
    e.preventDefault();
    try { await Engine.call("mcpb_install"); d.close(); }
    catch (err) { status.textContent = tr("mcpb.openFailed", { reason: errText(err) }); }
  };
  d.showModal();
}
/** Copies a setup line; the button confirms it, because a toast would lie behind the open dialog. */
function aiCopy(d, el) {
  const done = ok => { el.textContent = tr(ok ? "ai.copied" : "actions.copyFailed"); setTimeout(() => { el.textContent = tr("ai.copy"); }, 1600); };
  const text = aiLines[+d.copy];
  if (!navigator.clipboard || text === undefined) return done(false);
  navigator.clipboard.writeText(text).then(() => done(true), () => done(false));
}
async function showAbout() {
  let info = null, donate = null;
  try { info = await Engine.call("app_info"); } catch { /* without the engine no details */ }
  try { donate = (await linkUrl("donate"))?.replace(/^https:\/\//, ""); } catch { /* without the list no link */ }
  const built = info?.buildEpoch ? fmtDateTime(new Date(info.buildEpoch * 1000), "medium", "medium") : tr("about.unknownBuild");
  inform(tr("about.title"), `<p style="margin-top:0">${tr("about.tagline")}</p>
    <table class="tbl" id="aboutTbl"><tr><td class="l">${tr("about.version")}</td><td class="l"><b>${esc(info?.version ?? tr("about.unknownVersion"))}</b></td></tr>
    ${Engine.web ? "" : `<tr><td class="l">${tr("about.built")}</td><td class="l"><b>${esc(built)}</b></td></tr>`}
    <tr><td class="l">${tr("about.website")}</td><td class="l">vivaplan-app.ch</td></tr>
    ${donate ? `<tr id="aboutSupport"><td class="l">${tr("about.support")}</td><td class="l"><a href="#" data-action="link" data-link="donate" title="${esc(tr("nav.supportTitle"))}">${esc(donate)}</a></td></tr>` : ""}</table>
    <p class="hint">${tr("about.local")}</p>
    <p class="hint" id="aboutDisclaimer">${tr("about.disclaimer", { disclaimerFoot: esc(DISCLAIMER_FOOT) })}</p>`);
}
function gotoIndex(i) {
  if (!$("#results").hidden) { const b = [...document.querySelectorAll('[data-action="rtab"]')][i]; if (b) b.click(); return; }
  if (SECTIONS[i]) goto(SECTIONS[i].id);
}
document.addEventListener("keydown", e => {
  const mod = IS_MAC ? e.metaKey : e.ctrlKey, k = e.key.toLowerCase();
  if (e.key === "Enter" && e.target.matches?.("input[data-path]")) releaseField(e.target); // #57
  if (e.key === "Escape" && (hideNavTip() || closeInfoPops())) return; // #486/AK1: Esc closes the tooltip of a counter first
  if (e.key === "Escape" && !document.querySelector("dialog[open]")) return command("back");
  if (!mod || e.altKey || (Engine.web && NOT_IN_WEB.test(k))) return;
  const map = { n: "new", o: "open", s: e.shiftKey ? "saveas" : "save", i: "import", enter: "run", "/": "help", ",": "settings", y: "redo", z: e.shiftKey ? "redo" : "undo" };
  if (map[k]) { e.preventDefault(); return command(map[k]); }
  if (/^[0-9]$/.test(e.key)) { e.preventDefault(); return gotoIndex(e.key === "0" ? 9 : +e.key - 1); }
  if ((e.key === "ArrowDown" || e.key === "ArrowUp") && $("#results").hidden && !e.target.matches("input, select, textarea")) {
    e.preventDefault();
    const i = SECTIONS.findIndex(s => s.id === current) + (e.key === "ArrowDown" ? 1 : -1);
    if (SECTIONS[i]) goto(SECTIONS[i].id);
  }
});
// Menu of the desktop app
if (window.__TAURI__?.event) window.__TAURI__.event.listen("menu", ev => command(ev.payload));
/** Quitting with unsaved changes: save, discard or cancel. */
async function confirmQuit() {
  if (dirty) {
    const r = await ask(tr("quit.title"), tr("quit.text"), null, tr("quit.save"), tr("quit.discard"));
    if (r === null) return;
    if (r === true) { await save(false); if (dirty) return; }
  }
  Engine.call("quit_app").catch(e => toast(errText(e)));
}
if (window.__TAURI__?.event) window.__TAURI__.event.listen("quit-requested", confirmQuit);
async function importData(cmd, title, help) {
  if (!Engine.inApp) return toast(tr("import.appOnly", { replace: cmd.replace("_", "-") }));
  if (!await ask(tr("import.title", { title }), `<p>${help}</p><p>${tr("import.continue")}</p>`)) return;
  try {
    const r = await Engine.call(cmd); if (!r) return;
    const lines = r.written.map(([f, i]) => `<p><b>${esc(f)}</b>: ${ymShow(i.first)} – ${ymShow(i.last)}${i.saronRange ? tr("import.saronUntil", { ymShow: ymShow(i.saronRange[1]) }) : ""}</p>`);
    await inform(tr("import.done"), [...lines, ...r.notes.map(n => `<p>${esc(msgText(n))}</p>`)].join("") || tr("import.nothingChanged"));
    await refreshLibrary(); refreshSeriesInfo();
  } catch (e) { toast(errText(e)); }
}

function toast(msg) { const t = $("#toast"); t.textContent = msg; t.classList.add("show"); clearTimeout(toast.t); toast.t = setTimeout(() => t.classList.remove("show"), 3200); }

function readInput(el) {
  const t = el.dataset.type;
  if (t === "bool") return el.checked;
  // #306: exception «nominal, ohne Teuerung» (false) or none (flag removed: with inflation)
  if (t === "nominal") return el.checked ? false : undefined;
  if (t === "rentinfl") return el.value === "always" ? true : el.value === "nominal" ? false : undefined;
  if (t === "select" || t === "radio" || t === "text") return el.value;
  // #471: the date of purchase of an owned property is optional: empty = no date (not invalid)
  if (t === "month" && el.value.trim() === "" && /^realestate\.properties\.\d+\.bought$/.test(el.dataset.path)) return undefined;
  if (t === "month") return parseShow(el.value);
  if ((t === "chfopt" || t === "pctopt") && el.value.trim() === "") return undefined;
  // #140: Amounts and integers do not take «1.234» as 1.234
  const v = ["chf", "chfopt", "chfyear"].includes(t) || el.dataset.int ? parseAmount(el.value) : parseNum(el.value);
  if (v === null) return null;
  return t === "pct" || t === "pctopt" ? v / 100 : t === "chfyear" ? v / yearMonths(el.dataset.path) : v;
}
/** #274: a row of the deductions from income changed by hand is no longer the one of the tax bill. */
function dropTaxBill(path) {
  const m = /^(taxes\.deductions\.(\d+))\.(from|kind|amount|rate|extra)$/.exec(path);
  if (!m || getP(m[1])?.taxBill == null) return;
  delete getP(m[1]).taxBill;
  document.querySelector(`[data-ded-taxbill="${m[2]}"]`)?.remove();
}
function onEdit(el) {
  const path = el.dataset.path; if (!path) return;
  if (el.dataset.type === "point") { setPointWhen(getP(path), el.value); markDirty(); renderSection(); return; } // #243
  if (el.dataset.type === "carewhen") { setCareWhen(getP(path), el.value, +el.dataset.n); markDirty(); renderSection(); return; } // #271
  if (el.dataset.type === "ref") {
    const prev = getP(path);
    keepYearly(path.replace(/\.\d+\.from$/, ""), () => setP(path, el.value === "__date" ? i2ym(Number.isFinite(refMonth(prev)) && refMonth(prev) !== Infinity ? refMonth(prev) : startM()) : el.value));
    dropTaxBill(path); markDirty(); renderSection(); return;
  }
  const v = readInput(el);
  // #57: only text fields wait; checkboxes and radio buttons take effect immediately
  const typing = document.activeElement === el && el.matches("input:not([type=checkbox]):not([type=radio])");
  if (typing) holdField(el);
  if (v === null) {
    const ambiguous = (["chf", "chfopt", "chfyear"].includes(el.dataset.type) || el.dataset.int) && ambiguousThousands(el.value);
    invalidFields.set(path, { section: current, message: el.dataset.type === "month" ? tr("input.invalidDate") : ambiguous ? ambiguousText() : tr("input.invalidNumber") });
    if (!typing) { el.classList.add("invalid"); applyFieldIssues(); }
    return;
  }
  invalidFields.delete(path);
  if (!typing) el.classList.remove("invalid");
  const kindMs = /^milestones\.\d+\.kind$/.test(path) ? getP(path.replace(/\.kind$/, "")) : null;
  const resulting = kindMs ? msMonth(kindMs.id) : NaN; // point in time before the change (column «Ergibt»)
  const kindPay = /^pillar3a\.\d+\.payouts\.\d+\.kind$/.test(path) ? getP(path.replace(/\.kind$/, "")) : null;
  const payPid = kindPay ? state.pillar3a[+path.split(".")[1]].person : null, payAt = kindPay ? payoutMonth(kindPay, payPid) : NaN;
  const trOf = /^(pillar3a\.\d+)\.tranches\.enabled$/.exec(path); // #300: first switched on: defaults
  if (trOf && !getP(trOf[1]).tranches) getP(trOf[1]).tranches = tranchesDefault(getP(trOf[1]).person);
  keepYearly(path.replace(/\.\d+\.from$/, ""), () => setP(path, v)); dropTaxBill(path); markDirty();
  // #307/AK9: a period switched to SARON takes the margin of the settings as a suggestion
  if (/\.periods\.\d+\.type$/.test(path) && v === "saron") setP(path.replace(/\.type$/, ".margin"), affordability().saronMargin);
  if (el.dataset.type === "chfyear") { const pm = [...document.querySelectorAll("[data-permonth]")].find(x => x.dataset.permonth === path); if (pm) pm.textContent = perMonthText(v); }
  // #100: an own input in the stock model ends following the suggested values
  if (/^returns\.parametric\.(mu|sigma|df|jumpLambda|jumpMu|jumpSigma)$/.test(path)) state.returns.parametric.auto = false;
  if (/\.amortMode$/.test(path) && v === "indirect") {
    // #52: Indirect amortization needs a 3a account (first person or chosen person of the tranche).
    const t = getP(path.split(".").slice(0, 6).join(".")), pid = t?.pillar3a ?? state.household.persons[0].id;
    if (!state.pillar3a.some(a => a.person === pid)) state.pillar3a.push(newAccount(pid));
  }
  if (/^milestones\.\d+\.kind$/.test(path)) { // «Alter von» needs a person and years, «Datum» a date
    const m = getP(path.replace(/\.kind$/, ""));
    // The point in time stays the same: «Alter von» takes over the age, «Datum» the date from the column «Ergibt»
    if (v === "age") {
      if (sysMs(m)) m.person = state.household.persons[sysMs(m).index]?.id;
      m.person ??= state.household.persons[0]?.id;
      m.years = Number.isFinite(resulting) ? Math.round((resulting - ym2i(person(m.person).birth)) / 12 * 100) / 100 : m.years ?? 65;
    } else m.date = Number.isFinite(resulting) ? i2ym(resulting) : m.date ?? i2ym(startM() + 60);
  }
  if (kindPay) { // #55: as with milestones the point in time stays the same on change
    if (v === "age") { kindPay.years = Number.isFinite(payAt) ? Math.round(ageAt(payAt, payPid) * 100) / 100 : 60; delete kindPay.date; }
    else { kindPay.date = i2ym(Number.isFinite(payAt) ? payAt : startM()); delete kindPay.years; delete kindPay.kind; }
  }
  if (path === "returns.series" || (path.startsWith("returns.strategy") && el.dataset.rerender)) refreshSeriesInfo();
  if (path.startsWith("scenarios.sweeps.") && path.endsWith(".param")) {
    const sp = SWEEP_PARAMS.find(p => p.id === v), s = getP(path.replace(/\.param$/, ""));
    [s.from, s.to, s.step] = sp.def;
  }
  if (el.dataset.rerender) renderSection(); else if (typing) pendingRefresh = true; else scheduleRefresh();
}
document.addEventListener("input", e => { const el = e.target; if (el.matches("input[data-path]:not([type=checkbox]):not([type=radio])")) onEdit(el); });
document.addEventListener("change", e => { const el = e.target; if (el.matches("select[data-path], input[type=checkbox][data-path], input[type=radio][data-path]")) onEdit(el); });
document.addEventListener("focusout", e => {
  const el = e.target; if (!el.matches("input[data-path]")) return;
  releaseField(el);
  if (el.classList.contains("invalid")) return;
  const t = el.dataset.type; if (["chf", "chfopt", "chfyear", "pct", "pctopt", "month"].includes(t)) el.value = showVal(t, getP(el.dataset.path), el.dataset.path);
  // #343/AK1: leaving a field sorts the lists; a click on a button sorts with its own new rendering
  if (!e.relatedTarget?.closest?.("button, a, [data-action]")) sortKeepFocus(e.relatedTarget?.dataset?.path);
});
/** #343/AK1: sorts the lists with a date and renders anew if a row moved; the field focused next keeps the focus,
 *  also when its row moved. */
function sortKeepFocus(next) {
  const hit = next && datedLists().map(([l]) => l).find(l => next.startsWith(l + "."));
  const rest = hit ? next.slice(hit.length + 1).split(".") : [], row = hit ? getP(`${hit}.${rest[0]}`) : null;
  if (!sortDated()) return;
  renderSection();
  const path = row ? [hit, getP(hit).indexOf(row), ...rest.slice(1)].join(".") : next;
  if (path) setTimeout(() => $(`#main [data-path="${path}"]`)?.focus());
}
