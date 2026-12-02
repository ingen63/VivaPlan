// #395: Shared patterns of the scripts of the user interface (crates/app/ui/*.js), checked on their source text, without
// a browser. Run: `node --test e2e/unit/` (or `make ui-unit`).
const { test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("fs");
const path = require("path");
require("./tr.js"); // #170: texts from the text table
const u = require("../../crates/app/ui/util.js");

const UI = path.resolve(__dirname, "../../crates/app/ui");
const SCRIPTS = fs.readdirSync(UI).filter(f => f.endsWith(".js")).sort();
const src = f => fs.readFileSync(path.join(UI, f), "utf8");
/** Lines of all scripts (except `skip`) that match `re`, as «file:line: text». */
const hits = (re, skip = []) => SCRIPTS.filter(f => !skip.includes(f)).flatMap(f =>
  src(f).split("\n").map((l, i) => re.test(l) ? `${f}:${i + 1}: ${l.trim()}` : null).filter(Boolean));

test("#395/AK1: ACTIONS is created once in app.js, every script adds its actions with Object.assign", () => {
  assert.deepEqual(hits(/\bOPT_ACTIONS\b/), []);
  assert.deepEqual(hits(/\b(const|let|var)\s+ACTIONS\b/), ["app.js:" + (src("app.js").split("\n").findIndex(l => /^const ACTIONS = \{\};$/.test(l)) + 1) + ": const ACTIONS = {};"]);
  // No other way of adding an action: ACTIONS["x"] = …, ACTIONS.x = …
  assert.deepEqual(hits(/\bACTIONS(\[[^\]]+\]|\.\w+)\s*=[^=]/), []);
  const order = fs.readFileSync(path.join(UI, "index.html"), "utf8").match(/data-load="([^"]+)"/)[1].split(/\s+/);
  const users = SCRIPTS.filter(f => f !== "app.js" && /^Object\.assign\(ACTIONS,/m.test(src(f)));
  assert.ok(users.length >= 5, users.join(", "));
  for (const f of users) assert.ok(order.indexOf(f) > order.indexOf("app.js"), `${f} is loaded after app.js`);
});

test("#395/AK2: Pref and Theme are defined in app.js, pctTxt in util.js", () => {
  assert.deepEqual(hits(/^(const|let|var|function)\s+(Pref|Theme)\b/).map(h => h.split(":")[0]), ["app.js", "app.js"]);
  assert.deepEqual(hits(/^(const|let|var|function)\s+pctTxt\b/).map(h => h.split(":")[0]), ["util.js"]);
  // Every script that uses Pref or Theme comes after app.js (i18n.js checks with `typeof` whether Pref exists yet).
  const order = fs.readFileSync(path.join(UI, "index.html"), "utf8").match(/data-load="([^"]+)"/)[1].split(/\s+/);
  for (const f of SCRIPTS.filter(f => /\b(Pref|Theme)\./.test(src(f)) && f !== "i18n.js"))
    assert.ok(order.indexOf(f) >= order.indexOf("app.js"), `${f} uses Pref or Theme before app.js`);
});

test("#395/AK3: numbers and dates are formatted only in util.js (no own toLocaleString)", () => {
  assert.deepEqual(hits(/\.toLocale(String|DateString|TimeString)\(|new Intl\.NumberFormat/, ["util.js"]), []);
});

test("#395/AK3: fmtNum, pctTxt and fmtDateTime format in the Swiss format", () => {
  const T = "['’]";
  assert.match(u.fmtNum(1234.567), new RegExp(`^1${T}234\\.57$`));
  assert.equal(u.fmtNum(2.5, 1, 1), "2.5");
  assert.equal(u.fmtNum(2, 1, 1), "2.0");
  assert.equal(u.fmtNum(2.46, 0), "2");
  assert.equal(u.pctTxt(0.0525), "5.3 %");
  assert.equal(u.pctTxt(0.05), "5 %");
  assert.equal(u.fmtDateTime(new Date(2026, 11, 2, 9, 5), "short", "short"), "02.12.26, 09:05");
});

test("#395/AK4: the dialog pattern is in dialogClosed only, the tab of the results is set by setResultTab only", () => {
  assert.deepEqual(hits(/\.onclose\b|\.returnValue\b/).map(h => h.split(":")[0]).filter(f => f !== "app.js"), []);
  const app = src("app.js"), fn = app.slice(app.indexOf("function dialogClosed("));
  assert.ok(fn.length < app.length, "dialogClosed is in app.js");
  const body = fn.slice(0, fn.indexOf("\n}\n"));
  assert.equal(hits(/\.onclose\b|\.returnValue\b/).length, body.split("\n").filter(l => /\.onclose\b|\.returnValue\b/.test(l)).length,
    "onclose and returnValue only inside dialogClosed");
  assert.deepEqual(hits(/\bresultTab\s*=[^=]/), [
    "results.js:" + (src("results.js").split("\n").findIndex(l => l.startsWith("let resultTab =")) + 1) + `: ${src("results.js").split("\n").find(l => l.startsWith("let resultTab ="))}`,
    "results.js:" + (src("results.js").split("\n").findIndex(l => l.startsWith("function setResultTab(")) + 1) + ": function setResultTab(tab) { resultTab = tab; }",
  ]);
});

test("#395/AK5: no comment names app.js for what other scripts do; app.js has no unused helper tax", () => {
  assert.ok(!SCRIPTS.includes("editor-deductions.js"));
  assert.deepEqual(hits(/\bconst tax = /), []);
  assert.deepEqual(hits(/set by app\.js|addresses, app\.js|\(loaded last\)/), []);
});

test("#396/AK1, AK3: no amortization plan and no copy of the engine defaults in the user interface", () => {
  // AK1: the amortization plan (quarter ends, debt per period, interest per month) comes from the preview
  assert.deepEqual(hits(/\bquarterEnds\b|\bperRate\b|\.rate \/ 12\b/), []);
  assert.ok(/previewMortgages = adaptMortgages\(r\.mortgages\)/.test(src("app.js")));
  // AK3: defaults of the settings and percentiles/threshold of the optimization only from the command `defaults`
  assert.deepEqual(hits(/\b(7258|36288)\b|maxLoanToValue:\s*0\.|OPT_END_P = \[\d|OPT_FLOOR_HINT = \d/), []);
  assert.ok(/setDefaults\(await Engine\.call\("defaults"\)\)/.test(src("start.js")));
});
