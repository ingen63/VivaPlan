// #396: Shared courses (crates/engine/tests/fixtures/series-cases.json) against seriesValueAt of the user interface.
// The same cases run in the engine (crates/engine/tests/series_parity.rs), so the editor shows the values the engine
// computes with. Run: `node --test e2e/unit/` (or `make ui-unit`).
const { test } = require("node:test");
const assert = require("node:assert/strict");
require("./tr.js");
const u = require("../../crates/app/ui/util.js");
const { cases } = require("../../crates/engine/tests/fixtures/series-cases.json");

test("#396/AK2: the user interface computes the shared courses like the engine", () => {
  assert.ok(cases.length >= 8);
  const monthOf = p => u.ym2i(p.at);
  for (const c of cases)
    for (const [m, want] of Object.entries(c.at)) {
      const got = u.seriesValueAt(c.series, u.ym2i(m), monthOf);
      assert.ok(Math.abs(got - want) < 1e-9, `${c.name}: ${m} gives ${got}, expected ${want}`);
    }
});
