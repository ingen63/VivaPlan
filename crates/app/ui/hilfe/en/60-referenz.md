# Reference

## @ref-shortcuts Keyboard shortcuts
Keywords: keyboard, shortcut, Ctrl, Command, F1

On the Mac, ⌘ (Command) applies; on Windows and Linux, **Ctrl**. ⇧ is the Shift key.

| Shortcut | Effect |
|---|---|
| **F1** | Help on the current topic (field, section or result chart) |
| ⌘⇧? | Manual (table of contents) |
| Esc | Close the help; otherwise back to the editor |
<!-- app -->
| ⌘N | New plan |
<!-- all -->
| ⌘O | Open |
| ⌘S | Save |
| ⇧⌘S | Save as |
<!-- app -->
| ⌘I | Import old `config.json` |
<!-- all -->
| ⌘↩ | Start simulation |
| ⌘Z | Undo |
| ⇧⌘Z | Redo |
<!-- app -->
| ⌘1 … ⌘9, ⌘0 | Section 1 to 10 in the editor, the tab in the results |
<!-- all -->
| ⌘↑ and ⌘↓ | previous or next section |
| ⌘/ | Overview of the keyboard shortcuts |

On some Mac keyboards, F1 is on the brightness key. Then press **fn+F1**, or use the button “? Help” or ⌘⇧?.

## @ref-checks Validation: errors and warnings
Keywords: validation, error, warning, note, check

On the right of the editor, the app checks the plan continuously.

- **Errors (red):** The plan is incomplete or contradictory. “Start simulation” is then not possible. A click on the error jumps to the section concerned. **“Start simulation” and “Start optimization” are blocked** as long as there are errors: an attempt shows “The plan has N errors …” and leads to the first section concerned. **Required fields** (for example name and date of birth of every person) carry an asterisk (*); an error appears directly at the field, and so does a value that cannot be read (for example an empty date). As long as you are typing in a field, **everything waits**: no message appears, and preview, computed values and validation list stay as they are. Only when you leave the field (Tab, click elsewhere or Enter) is everything recalculated and a message shown or removed. A half-typed value such as ‘6’ on the way to ‘65’ is therefore not reported. Selection lists and checkboxes take effect immediately. The complete list of required inputs is in the specification `docs/Pflichteingaben.md`.
- **Warnings (yellow):** The simulation runs, but a point deserves your attention, for example a time series in another currency or the combination of several lump-sum withdrawals.

Typical errors: start after the end, retirement outside the period, more than two persons, a missing time series for a historical source, an invalid parameter of a strategy. The message names the cause.

The line **Preview** on the right calculates one run with fixed returns. It shows where the inputs lead, but does not replace the simulation.

## @ref-file The plan file (.vplan)
Keywords: format, JSON, file, save, schema, project file

A plan is **a text file** in JSON format with the extension `.vplan`. It can be copied, archived and viewed with a text editor (“View file” in the editor shows the content).

- The format is marked with `"format": "vivaplan/1"`. Older plans with the extension `.rplan` and the identifier `pensionsplaner/1` can still be opened; saving always produces a `.vplan` file (the old file remains unchanged).
- **Points in time** are calendar months (`"2027-05"`) or references to milestones (`"retire"`); `"never"` means never.
- **Amounts** apply per month, **rates** per year as a decimal number (0.05 = 5 %).
- **Time-dependent values** are a number or `{"mode": "timed", "rows": [{"from": "start", "value": 9500}, {"from": "retire", "value": 8500}]}`.
- **Further forms** ([Time-dependent values](#f-timed)): straight line `{"mode": "linear", "start": {"age": 55, "value": 0.9}, "end": {"age": 65, "value": 0.5}}`, table `{"mode": "table", "interpolation": "step", "points": [{"at": "start", "value": 1}, {"age": 80, "value": 0.8}]}` (`interpolation` `linear` or `step`, `linear` if missing), factor `{"mode": "factor", "base": 6000, "factor": <course>}`. A support point has either `at` (date or milestone) or `age` (age, with `person`, otherwise of the first person).
- **Characteristic curve** (only `wealth.stockShare`, [Characteristic curve](#f-curve)): `{"mode": "curve", "input": "withdrawalRate", "points": [[0.02, 0.8], [0.06, 0.4]], "eval": "yearly"}`; `input` is `age`, `liquidReal`, `withdrawalRate`, `fundedRatio`, `stockReturn12m` or `drawdown`, `eval` `yearly` (default) or `monthly`.
- **Optimization:** goal, strategies, paths and the **ranges of the parameters** per strategy are under `optimization` (`ranges`: strategy, parameter, then `fixed` or `lo`/`hi`, shares as a decimal number).
- **Property gains tax:** `taxes.propertyGain` with `brackets` (width, rate), `duration` (from full years, surcharge or reduction), `exemptBelow` and `reduction`; the purchase date of an owned property is in `bought`. In the mode “Place of residence” the rule set of the canton of the property applies (`canton` per property, without an entry the canton of residence); `taxes.propertyGainOwn: true` switches to the own rules.
- **Place of residence:** `taxes.location` (`canton`, `municipality` as BFS number, `church`) applies from the start, with `taxes.mode: "location"` (new plans; without `mode` the own tables apply); further places of residence are in `taxes.relocations` as rows `{"from": "2031-01", "canton": "ZG", "municipality": 1711, "church": "none"}`. Tax multipliers by hand are in `multipliers` per place of residence (`canton`, `municipal`, `church` as a factor, 1.19 = 119 %); each one given replaces the value of the tax data file.
- **Taxable yield:** `taxes.investmentYield` with `stocks` and `bonds` as a rate per year (0.02 = 2 %); if missing, 0 % applies.
- **Default tax value:** `realestate.defaultTaxValue: true` (new plans); properties without `taxValue` then count at 50 % of the market value. If the field is missing, the market value applies.
- **Origin tax bill:** rows of `taxes.deductions` taken over from the tax bill ([Deductions from the tax bill](#f-tax-bill)) carry `taxBill` with the tax year, for example `{"from": "start", "kind": "own", "amount": 25000, "taxBill": 2025}`; it does not change the calculation.
<!-- app -->
- The complete format is provided by `vivaplan schema` in the terminal.
<!-- all -->

The file contains **no results**. The app stores results in the [list of results](#r-list).

<!-- app -->
## @ref-cli Command line
Keywords: terminal, vivaplan, command, script, CLI

The engine is also available in the terminal (program `vivaplan`):

| Command | Purpose |
|---|---|
| `run <plan>` | Calculate a plan (`--csv`, `--json`, `--events`, `--metric`, see [Custom metrics](#ref-metric)) |
| `validate <plan>` | Validate a plan (`--json`) |
| `set <plan> <path>=<value>…` | Change values by field path, see [Changing values](#ref-set) |
| `diff <a> <b>` | List the differences between two plans (`--json`) |
| `optimize <plan>` | Optimize the strategy, see [Command line](#o-cli) |
| `describe [<section>]` | Catalog for AIs: what can be changed, varied and measured (`--plan`, `--json`), see [Catalog for AIs](#ref-describe) |
| `mcp` | MCP server for AI programs, reads, computes, changes and saves (`--data-dir`, `--library`, `--names`, `--read-only`, `--allow-dir`), see [Connecting AI programs](#ref-mcp) |
| `evaluate <plan> <experiment.json>` | Compute an experiment (`--json`, `--yes`), see [Experiment](#ref-experiment) |
| `bench <plan>` | Measure the calculation time (`--paths`, `--json`) |
| `schema` | Output the JSON schema of the plan file |
| `library` | List the time series of the data library |
| `import-shiller <file>` | Import Shiller data again (.xls, .xlsx, .ods) |
| `import-snb <file>…` | Import SNB cubes (devkum, plkopr, zimoma, rendoblim) |
| `import-legacy <config.json>` | Take over the configuration of the earlier program as a starting point |
| `ui-dev` | User interface in the browser, local only (development) |

The command line outputs its texts, messages and events in English, regardless of the language of the user interface; numbers and dates are in the Swiss format.

**Program and data folder.** The program `vivaplan` is part of the installation package and lies next to the app. It is not added to the search path; call it with the full path:

| System | Path of the program |
|---|---|
| macOS | `/Applications/VivaPlan.app/Contents/MacOS/vivaplan` |
| Windows (installer `.exe`) | `%LOCALAPPDATA%\VivaPlan\vivaplan.exe` |
| Windows (`.msi`) | `C:\Program Files\VivaPlan\vivaplan.exe` |
| Linux (`.deb`, `.rpm`) | `/usr/bin/vivaplan` |

With the AppImage the program lies inside the image and cannot be called directly. `vivaplan --help` shows all commands. A [guide](#ref-skill) for AI assistants is included.

Like the app, the command line calculates with the app's data folder: with the time series in the subfolder `Zeitreihen`, including series imported in the app (`library:<file>`), and with the limits and the affordability from the [settings](#f-settings) (`einstellungen.json`). The data folder is `~/Library/Application Support/ch.vivaplan-app.desktop` on macOS, `%APPDATA%\ch.vivaplan-app.desktop` on Windows and `~/.local/share/ch.vivaplan-app.desktop` on Linux. `--data-dir <folder>` takes another data folder, `--library <folder>` another data library. If the data folder is missing, the command line calculates with the built-in series and the default limits and says so once.

## @ref-json Output as JSON
Keywords: JSON, machine-readable, AI, script, standard output, format

With `--json` and no file name, `run`, `validate`, `optimize`, `bench` and `diff` print the result in a fixed format on the standard output, for scripts and AI assistants. Notes and errors go to the error output; on an error the command ends with an error code. `--json <file.json>` saves the detailed result in a file, as before.

Every output starts with `format` and the version. Amounts are rounded to whole units of the currency, shares to four decimals (0.9512 = 95.12 %), months are given as `"YYYY-MM"`. Messages have `code`, `params` and the English `text`; validation messages also have `severity`, `section` and `field` (field path).

| `format` | Content |
|---|---|
| `vivaplan-run/1` | `error` (or `null`), `issues`, `elapsedMs` and, depending on the method, `single`, `batch` and `scenarios`; with `--metric` also `metrics` |
| `vivaplan-validate/1` | `valid` (no errors), `issues` |
| `vivaplan-optimize/1` | settings, `reference` (the plan as it is) and `outcomes` (best strategy first, with `params`, `validated`, `feasible` and `patch`) |
| `vivaplan-bench/1` | `runs`, `months`, `elapsedMs`, `usPerRun`, `cores`, `check` |
| `vivaplan-diff/1` | `changes`: per difference `path`, `old`, `new` |

**`single`** (one return path): key figures of the run (`endTotal`, `endTotalReal`, `totalAtRetirement`, `depleted`, `minLiquid`, `taxesTotal` …), `years` as a table with `columns` and one row per year (`year`, `age`, `liquid`, `propertyEquity`, `pensionFund`, `pillar3a`, `total`: value at the end of the year; `income`, `spending`, `taxes`: sum of the year) and `events` as pairs of month and text.

**`batch`** (several paths): `runs`, `successRate`, `earliestDepletion`, `percentiles` (final wealth `endTotal` and `endTotalReal` at 0 = worst run, 1, 5, 10, 25, 50, 75, 90, 95 and 99 %, runs ordered by the nominal final wealth), `percentilesReal` (the same with the runs ordered by the final wealth in today's purchasing power; the run of a percentile may differ) and `years` with `p5` to `p95` of the total wealth, the real median `p50Real` and the share of runs with wealth left, `survival`.

**`scenarios`** (variations): `params` and per combination `values`, `successRate`, `p5`, `p50`, `p95`, `p50Real`, `atRetirement`, `earliestDepletion`.

For the example plan, the output of `run --json` has fewer than 20'000 characters.

## @ref-set Changing values by field path
Keywords: set, diff, field path, change, variant, AI, compare

`vivaplan set <plan> <path>=<value> …` changes values of a plan without editing the file by hand. A **field path** names the keys of the plan file separated by dots, list entries by their number from 0: `wealth.stockShare`, `household.persons.0.name`, `milestones.1.years`. These are the same paths that the validation messages give under `field`.

- The **value** is read as JSON (`0.6`, `true`, `null`, `"text"`, `{…}`); anything else counts as text, for example `project.name=Variant B` or `returns.startDate=1990-01`.
- **Point in time** for time-dependent values: `path@<time>=<number>` changes the step from this point in time; if there is none, a new one begins there. A point in time is a milestone (`@retire`), an age of the first person (`@age:62.5`) or a month (`@2035-01`). Example: `wealth.stockShare@start=0.8 wealth.stockShare@retire=0.5` sets the stock allocation before and after retirement; a constant value becomes time-dependent. A straight line, a table, a factor or a characteristic curve takes no point in time; `set` then reports an error.
- **Checking:** an unknown path, a wrong type or an unknown point in time gives a message, and **none** of the changes is applied. The other validation messages of the changed plan appear as notes; the file is written all the same.
- **File:** without `-o`, `set` writes a new file next to the old one, under the next free number (`plan-1.vplan`, `plan-2.vplan`, …), and prints its name. With `-o <file>` it writes there. `set` replaces an existing file only with `--overwrite`, after a backup `<file>.bak`. `--overwrite` without `-o` replaces the plan itself.

`vivaplan diff <a> <b>` lists per difference the field path, the old and the new value, for example `withdrawal.floor: 0 → 0.8`; with `--json` in the format `vivaplan-diff/1`.

## @ref-metric Custom metrics (--metric)
Keywords: metric, measurement, quantile, median, probability, window, consumption, AI

`vivaplan run <plan> --metric '<json>'` also computes metrics that you compose from building blocks, on the same return paths as `run` (without variations). `--metric` can be given several times and takes one metric or a list of them. With `--json` the values are under `metrics`, otherwise at the end of the report. The metrics are collected during the simulation; no monthly values are stored for them.

| Building block | Key | Choices |
|---|---|---|
| Quantity | `quantity` | a field of the monthly values (`total`, `liquid`, `income`, `spending`, `taxes`, `withdrawal`, `housing`, `mortgage`, `pensionFund`, `age` …) or derived: `consumption` (spending; after depletion only what income covers), `plannedConsumption` (planned spending with housing costs, care home and pillar 3a contribution, like `consumption`), `depleted` (1 from depletion), `atFloor` (1 when the floor sets the spending), the counters `emergencySales`, `lumpSums`, `affordabilitySales`, `unaffordableRenewals` |
| Unit | `real` | `true`: in prices of the start month (amounts only); otherwise nominal |
| Window | `window` | `from`, `to` (inclusive): `start`, `retirement`, `end`, a milestone id or `YYYY-MM`; `fromAge`, `toAge`: age of the first person; `years`: only the first n years. Without it the whole duration |
| Reduction per path | `reduce` | `annualSums` (sum per 12 months, a yearly series), `sum`, `mean`, `min`, `max`, `atStart`, `atEnd`, `firstWhen` (age in the first month meeting the condition), `share` (share of months meeting the condition), `any`, `volatility` (mean change of the annual sums), `shareOfStartLiquid` (sum relative to the liquid wealth at the start of the window, including a lump sum of the first month net of the lump-sum tax) |
| Aggregation over paths | `aggregate` | `{"kind": "quantile", "q": 0.5}`, `mean`, `min`, `max`, `probability` and `count` (with `condition`), `conditionalMean` (with `lowest` or `highest` as a share, or `condition`) |

A condition reads, for example, `{"op": "lt", "value": 50000}` (`gt`, `ge`, `lt`, `le`); without one, “greater than 0” applies, that is “yes” for `depleted` and `atFloor`. `condition` next to `reduce` checks the months (`firstWhen`, `share`, `any`), `condition` in `aggregate` the values per path. With `annualSums` the aggregation takes all yearly values of all paths together, as the optimization does. `name` names the metric in the result.

Every entry in `metrics` has `name`, `value` (or `null`), `values` (number of values), the standard error `stdError` for probabilities and for means per path, the path `path` for quantile, minimum and maximum, and the definition `metric`. Errors in the metrics come together as one message with the list; nothing is computed then. `vivaplan schema` describes the plan, not the metrics.

Examples:

```
--metric '{"name": "Consumption years 1–15, median", "quantity": "consumption", "real": true, "window": {"from": "retirement", "years": 15}, "reduce": "annualSums", "aggregate": {"kind": "quantile", "q": 0.5}}'
--metric '{"name": "Ruin up to 85", "quantity": "depleted", "window": {"toAge": 85}, "reduce": "any", "aggregate": {"kind": "probability"}}'
--metric '{"name": "Share of months at the floor", "quantity": "atFloor", "window": {"from": "retirement"}, "reduce": "share", "aggregate": {"kind": "mean"}}'
```

Median and P10 of `consumption` (real, whole duration from `retirement`) are the same values as in `optimize --compare`.

## @ref-experiment Experiment (evaluate)
Keywords: experiment, evaluate, variation, grid, pattern search, constraint, objective, budget, AI

`vivaplan evaluate <plan> <experiment.json> [--json] [--yes]` asks the plan a question as one JSON structure and computes it in one call: changes, variations, [metrics](#ref-metric), constraints and objective. Everything is structured JSON without formulas in strings; the schema is under `definitions.Experiment` in `vivaplan schema`.

| Key | Content |
|---|---|
| `set` | Changes for all variants: field path → value, as with [`set`](#ref-set), also with a point in time (`"wealth.stockShare@retire": 0.4`) |
| `vary` | Variations, each combined with each: `{"path", "values": […]}` (list), `{"path", "range": [from, to, step]}` (range), `{"path", "follows", "offset"}` (coupled: value of the other path plus `offset`) or `{"group": [{"set", "vary"}, …]}` (group: the members are not combined with each other) or `{"simplex": [paths], "total": 1, "step": 0.1}` (weights with the sum `total`: in the grid all multiples of `step`, in the searches any shares) |
| `metrics` | Metrics as with `--metric`, each with a `name` |
| `constraints` | Constraints `{"metric", "op", "value"}` with `op` = `le`, `lt`, `ge`, `gt` |
| `objective` | exactly one: `{"maximize": "<metric>"}`, `{"minimize": "<metric>"}`, `{"weighted": [{"metric", "weight"}, …]}` (maximize the weighted sum) or `{"score": {…}}` (objective of the [optimization](#o-cli) with `maxRuin`, `weightMedian`, `volWeight` …). Without an objective all variants are listed (at most 50) |
| `search` | `method`: `grid` (all variants; default), `pattern` (pattern search within the ranges like the optimization; `samples` random starting points, default 30; `seed`) or `cma` (evolution strategy CMA-ES for up to 30 continuous dimensions from ranges and weights; `generations` most generations, default 40; `seed`). `pattern` and `cma` search per combination of the other values. |
| `budget` | `paths` search paths (1'000), `margin` margin on the constraints in standard errors (2), `top` number of confirmed variants (5), `confirmPaths` confirmation paths (10'000), `maxRuns` most runs (with `cma` the generations are cut), `holdout` `{"splitYear": year}` (test outside the sample: search on the years of the time series before the year, confirmation on the years after it; only with returns from a time series) |
| `confirm` | `true`: compute even if it takes long |

**Flow.** First the whole experiment is checked: errors come as a list with the path in the experiment (for example `vary[0].values[1]`), the reason and the valid values, and nothing is computed. Then the duration is estimated; from 60 seconds `evaluate` computes only with `--yes` (or `"confirm": true`) and otherwise reports the estimate. The search uses few paths; a constraint must be met with the margin. For a probability (for example ruin) the margin never reaches beyond 0 % or 100 %: a ruin of 0 meets `ruin le 0.05` even with few paths or fixed returns. The best `top` variants are confirmed on **independent** paths (other seed); the ranking orders by the confirmed values. All variants compute on the same paths, so differences between them are more precise than the single values. With fixed paths (historical, all start dates) there are no independent paths; a hint says so.

**Result** (with `--json` under `result`): `ranking` with `rank`, the values of the variant (`settings`), `search` and `confirm` (each `objective`, `feasible`, `figures` with `value` and `stdError`; `search.feasible` means: constraints met with the margin `budget.margin` × standard error, `confirm.feasible`: met without margin; with `score` also `optimization`), `hints` (for example at the edge of the grid: the best variant lies at the edge of a range; not when the value also lies at the bound of the field, such as a lump sum of 0 %), `paths` (number and seeds of both stages, `independent`, `holdout`), the complete `experiment` with all defaults and the `version` of the engine. `status` is `done`, `invalid`, `needsConfirmation`, `cancelled` or `failed`; `estimate` gives variants, runs and seconds. The output stays short (under 20'000 characters). `next` gives hints on the next step, also when nothing was computed: a grid with too many variants → pattern search or `cma`; more than 4 continuous dimensions with the pattern search → `cma`; an own rule or more than 4 varied dimensions without `holdout` → risk of overfitting.

Example: 10 years to retirement, stock allocation 40, 60 or 80 % before and 30 or 50 % after, withdrawal with a fixed rate of 3, 4 or 5 % or endowment 3 or 4 %, the highest real consumption in the first 15 years of retirement with at most 2 % ruin – 30 variants:

```
{
  "vary": [
    { "path": "wealth.stockShare@start", "values": [0.4, 0.6, 0.8] },
    { "path": "wealth.stockShare@retire", "values": [0.3, 0.5] },
    { "group": [
      { "set": { "withdrawal.strategy": "fixed_rate" },
        "vary": [ { "path": "withdrawal.fixedRate.rate", "values": [0.03, 0.04, 0.05] } ] },
      { "set": { "withdrawal.strategy": "endowment" },
        "vary": [ { "path": "withdrawal.endowment.rate", "values": [0.03, 0.04] } ] }
    ] }
  ],
  "metrics": [
    { "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } },
    { "name": "cons15", "quantity": "consumption", "real": true, "window": { "from": "retire", "years": 15 },
      "reduce": "annualSums", "aggregate": { "kind": "mean" } }
  ],
  "constraints": [ { "metric": "ruin", "op": "le", "value": 0.02 } ],
  "objective": { "maximize": "cons15" }
}
```

Variations, comparison of strategies and optimization can be expressed this way: variations are a grid without an objective; the comparison of strategies is a group of the strategies with `"objective": {"score": {}}` and `budget.paths` = paths of the plan; the optimization is a pattern search with `score` and `"margin": 1.5`.

## @ref-describe Catalog for AIs (describe)
Keywords: describe, catalog, AI, fields, unit, range, state variable, metric, computing time

`vivaplan describe [<section>] [--plan <plan>] [--json]` tells a program or an AI without the source code what it can change, vary and measure in a plan. The catalog is generated from the schema and the code and is in English like the rest of the command line. It stays under 20'000 characters; single sections with `describe <section>`:

| Section | Content |
|---|---|
| `fields` | Fields of the plan grouped by object, each with type, unit, range and (only in this section) meaning; `*` stands for the number in a list |
| `series` | Forms of a value over time (`const`, `timed`, `linear`, `table`, `factor`, `curve`) and the points in time (milestone, `YYYY-MM`, `age:<years>`, `path@<point in time>`) |
| `state` | State variables of a [characteristic curve](#f-curve) |
| `metrics` | Building blocks of a [metric](#ref-metric): quantities, window, reduction per path, aggregation over the paths, comparisons |
| `experiment` | Forms of the [experiment](#ref-experiment): variations, constraint, objective, search methods, defaults |
| `examples` | three example experiments (spending at most 5 % ruin, pension or lump sum, stock allocation and withdrawal rule) that run on the example plan |
| `performance` | Microseconds per run, measured at the call (about half a second) on the plan of `--plan`, otherwise on the example plan with parametric returns; it gives an estimate of the duration of an experiment |
| `limits` | Limits of the model: independent years in the parametric model, selection error and overfitting with many variants or an own rule, uncertainty, nominal and real, computing time |
| `choices` | only asked for on its own: every value of every choice field with its label in the app (in the language of the user interface) and its meaning, e.g. `bootstrap` = “Monte Carlo · historical” |
| `rules` | only asked for on its own: the own withdrawal rule (strategy “Own rule”, `custom`) as an expression tree: nodes with their number of arguments, variables with their meaning, limits (depth, nodes, parameters) and the four fixed strategies (fixed rate, VPW, endowment, guardrails) as trees to adapt |
| `recipes` | only asked for on its own: three experiments that run on the example plan: an own rule with varied parameters, weights of an own rule on a simplex, `cma` over five dimensions; all with a test outside the sample (`holdout`) |
| `results` | only asked for on its own: what the results mean: every field of a year row (`result_get` with `view: yearly`) with its unit and basis (monthly averages such as `spending`, `draw`, `receipts`; sums of the year `flows.*`; `yearDraw` and `rate` stay nominal also with `real: true`; `rate` on the total wealth before taxes, `flows.rate` on the liquid wealth after taxes; assessed against paid tax), real values (`taxableIncome` at the price level of the assessment month December, `flows.income` month by month, hence slightly different in real terms), the uncovered spending of the emergency sale and the cash reserve without taxes, and the simplifications of the model (part years at the start and end converted to twelve months for the rate; unmarried couples assessed together on the household income at the rates for single persons), and the fields of the summary (earliest depletion in any run, `digest.emergencies`, `rolling`) |

Without a section, `sections` names every section with one sentence on its purpose. With `--json` the catalog comes in the fixed format `vivaplan-describe/1`. The full descriptions and the exact structure are shown by `vivaplan schema`.

## @ref-skill Guide for AI assistants (agent skill)
Keywords: skill, agent skill, SKILL.md, Claude, Claude Code, AI, assistant, set up

The installation package contains a guide for AI assistants that can run commands: the agent skill `vivaplan-skill` in the open format (folder with the file `SKILL.md`). It explains to the AI the [command line](#ref-cli), the important fields with their units (shares instead of percent), nominal and real, the limits of the results and the disclaimer. The guide is in English; the AI still answers in your language.

| System | Folder of the skill |
|---|---|
| macOS | `/Applications/VivaPlan.app/Contents/Resources/vivaplan-skill` |
| Windows (installer `.exe`) | `%LOCALAPPDATA%\VivaPlan\vivaplan-skill` |
| Windows (`.msi`) | `C:\Program Files\VivaPlan\vivaplan-skill` |
| Linux (`.deb`, `.rpm`) | `/usr/lib/VivaPlan/vivaplan-skill` |

**Set up in Claude Code and in Claude Desktop (section *Code*):** Both read personal skills from the folder `.claude/skills` in your user folder. Copy the folder `vivaplan-skill` there, on macOS for example in the Terminal:

```
mkdir -p ~/.claude/skills && cp -R /Applications/VivaPlan.app/Contents/Resources/vivaplan-skill ~/.claude/skills/
```

On Windows copy the folder to `%USERPROFILE%\.claude\skills`. Then start a new session. Ask for example: *Does my wealth last until 95? My plan is ~/Documents/plan.vplan*. Claude calls `vivaplan` for this and asks beforehand whether it may run commands. After a new version of VivaPlan copy the folder again.

**Privacy:** What the AI reads from your plan or from the results (birth dates, income, wealth, pensions) goes to the provider of the AI. The skill tells the AI to point this out to you before it reads the first time. VivaPlan itself sends nothing.

The results are model calculations without guarantee, no tax or investment advice; taxes are estimates.

## @ref-mcp Connecting AI programs (MCP server)
Keywords: MCP, Model Context Protocol, server, vivaplan mcp, LM Studio, Claude Desktop, AI, tool, privacy, save, undo, plan_set, plan_save, plan folder, read only, permission prompt, warning, allow-dir, new plan, own figures, incognito, memory, mcpb, app update

`vivaplan mcp` is an MCP server: AI programs that support the Model Context Protocol (for example Claude Desktop, Claude Code, ChatGPT Desktop or LM Studio) start it themselves and talk to it over the standard input and output. It opens no network connection. The server changes a working copy in memory; only `plan_save` writes to the disk, by fixed rules (see below).

| Tool | Purpose |
|---|---|
| `plan_open` | Open a plan (`.vplan`, `.rplan`), an empty plan (`new`) or the example plan; overview without values and number of check messages |
| `plan_get` | Read a section or a single field (field path) |
| `plan_schema` | Look up the structure of the project file |
| `plan_validate` | Check the plan as the app does |
| `describe` | [Catalog for AIs](#ref-describe) |
| `result_list`, `result_get` | Results of the session (summary, yearly values, events, bands, variations); with `real: true` the yearly values name under `nominal` the fields that stay nominal; every year row has `cash`, `bonds` and `stocks` (Cash, Bonds, Stocks as in the chart [Liquid wealth by asset class](#r-comp), balance at the end of the year, nominal or with `real: true` in today’s purchasing power; together `liquid`, a shortfall appears as negative cash); `describe results` explains every field |
| `library_list` | Time series of the [data library](#ref-library) |
| `simulation_run` | Simulate the plan as the app does (with its variations); key figures and the result in words. Several runs: the result in words names the earliest depletion in any run. One run: emergency sales and forced mortgage repayments with their month (MM.YYYY), also as `digest.emergencies`. “All historical start dates”: `rolling` with the number of runs and the common period of the series, below 50 runs with the note that the runs overlap strongly |
| `evaluate` | [Experiment](#ref-experiment) on the plan: changes, variations, metrics, constraints, objective; optimization and comparison run through it |
| `plan_set` | Change values of the working copy by field path (as [`vivaplan set`](#ref-cli)); all changes of a call are one step, with old and new value and the check messages afterwards |
| `plan_changes` | All differences of the working copy against the file |
| `plan_undo` | Take back the last step, with `all` all of them |
| `plan_apply` | Take over a variant of an `evaluate` result (by rank) into the plan, as one step |
| `plan_save` | Save the working copy as `.vplan`; the only tool that writes to the disk |

Before every computation the server estimates its duration. From 60 seconds it computes only if the AI confirms explicitly (`"confirm": true`); it should ask you first. Long computations report their progress and can be cancelled in the AI program. Only one computation runs at a time.

**Instructions from the server (skill):** AI programs that speak the Model Context Protocol in revision 2026-07-28 (for example Claude Code from version 2.1.331) also get instructions for its tools from the server: the skill `vivaplan` (extension Skills, still beta). You do not need to set anything up; in Claude Code it appears as `vivaplan:vivaplan` under `/skills`. The skill is built into the program and comes with every new version of the app; the server reads no file for it. Older AI programs work without it as before. The [instructions for AI assistants](#ref-skill) in the installation package remain for AI programs that run commands.

**Starting with your own figures:** If you ask the AI to compute with your own figures and you have no plan file yet, it opens an empty plan with `plan_open` and `new`, the same as *File → New* in the app. The answer lists the inputs still missing (name or label of the person, income, spending, wealth, pension fund, AHV) and the assumed values (date of birth, retirement age, tax tariffs). The AI should ask you for them and not invent any values; it adds a partner, pillar 3a, properties and one-off expenses only if you have them. The new plan is saved with `plan_save` as a new file in the (first) plan folder; a file name such as `My plan.vplan` is enough. The example plan only serves to try out and demonstrate.

**Saving:** `plan_save` keeps these rules itself, whatever the AI does: (1) Without a path a **new file** is created next to the opened one, `<name> (AI).vplan` (with a number if needed); an existing file stays untouched. (2) The server replaces an existing file only with `overwrite` and only after the AI program has asked you and shown the changes; if it cannot ask, the server refuses. (3) A backup `<file>.bak` is made first; writing goes through a temporary file. (4) If the file was changed since it was opened, it is not replaced. (5) Old `.rplan` files are never replaced; plans are saved as `.vplan`. (6) The server writes only into the folder of the opened plan or into a folder released with `--allow-dir <folder>` (subfolders included). A path may start with `~/` for your home folder, as with `--allow-dir`. If the AI names a folder that does not exist or is not released, the server answers that a file name alone saves into the plan folder; it names no folders. With `--read-only` the server does not offer `plan_save` at all. Do not edit a plan in the app and in the AI at the same time: the app does not notice changes to the file.

**What the AI changes:** The AI changes only fields of the plan that the app shows. For calculations it may vary helper fields, for example a factor on living expenses; when it takes over the result, the server translates it into visible fields (with strategies with a withdrawal rate into the floor and ceiling of living expenses, otherwise into the spending). The calculation with the factor works the same way: with a strategy with a withdrawal rate it acts only on floor and ceiling, the living expenses before retirement stay; the plan taken over therefore gives the same result (up to rounding to whole percent or francs). Every answer names the changes with the labels of the app, for example `Untergrenze`: 95 % → 81 % in a German app, and the AI should name them to you that way. This also applies to the variants of an optimization before anything is taken over: the result of `evaluate` names for every variant with a helper field what taking it over would change, for example `Untergrenze`: 95 % → 81 % instead of a spending factor of 0.85. Every setting of a variant also carries a text with the label and value of the app, for a helper field with its translation, for example `Faktor auf die Lebenshaltung (ohne Wohnen)`: 0.85 `entspricht` `Obergrenze`: 150 % → 128 %; `Untergrenze`: 95 % → 81 % in a German app. Choice fields appear with the label of the choice, for example `Renditequelle` (the return source): `Monte Carlo · historisch` → `Monte Carlo · parametrisch`. A row of a course is named like the course, with its number (`Lebenshaltung …, Zeile 1` in a German app). A point in time appears as in the choice of the app, a milestone with its name and age (“Sale from: Milestone 6 (age 85)”), otherwise for example `never` or `after sale`; a compound value such as the affordability as the list of its fields with label and value (“Wealth drawdown per year”: 3 %). *File → View file* and the comparison show all values. If a plan still contains a value without an input field (for example saved by an older version), the app names it when opening and offers to reset it.

**Compact answers:** So that the answers take up little space in the conversation, the server keeps them short. The yearly values (`result_get` with `yearly`) name the columns once (`columns`) and give one row per year as a list (`rows`); a missing value is empty (`null`). This way all years of the plan fit into one answer. Calculated numbers are rounded: amounts to whole francs, shares, rates and standard errors to 4 significant digits, computing times to whole milliseconds; the values of the plan (`plan_get`, `plan_set`, the changes) stay unrounded. An experiment (`evaluate`) names the fixed changes from `set` once (`commonChanges`) and, of the settings of the experiment, only those the server added (`defaults`). Emergency sales appear with their month only in the result in words; the summary gives their number. If the form of an experiment does not fit, the error message names the expected form with a short example. `describe` without a section names only the sections with their purpose.

**Internal errors:** If the server runs into an internal program error in a request, only that request fails: the answer names the tool in the language of the app and asks you to report the error. Open plans, their changes and the results of the session stay as they were before the request, and the session goes on. The server writes the exact error text only to the log of the AI program on your computer.

**Plan folder and “Read only”:** When setting up you choose a plan folder; it reaches the server as `--allow-dir <folder>` (several folders: `--allow-dir` several times). The server then opens and saves plans only in this folder and its subfolders. It refuses paths with `..` and symbolic links leading out of the folder; for a plan outside it reports that the plan is outside the plan folder. The data folder of the app (time series, settings) stays readable, so that the server computes as the app does. Opening, computing, fetching results, changing and saving in the plan folder work as without a plan folder. With the switch “Read only” (`--read-only`, off by default) the AI can open, change and compute plans but not save them. **Permission prompts:** opening, computing and changing the working copy (`plan_set`, `plan_undo`, `plan_apply`, `plan_changes`) change no file; the server marks them as read only, only saving not. Whether it asks is decided by the AI program: Claude Desktop asks for permission the first time each tool is called, read-only ones included, and again after the extension is reinstalled. If you choose *Always allow*, it no longer asks for that tool. If the AI replaces an existing file, the server asks as well (rule 2 under “Saving”). With “Read only” the server does not offer saving. In Claude Code its own permissions may apply as well. Without `--allow-dir` the server reads every plan named and writes only into its folder. If a plan folder is not usable (missing, not a folder, or a placeholder not replaced such as `${DOCUMENTS}`), the server starts anyway and reports the folder in the log of the extension (`Plan folder not usable`). If no other plan folder applies, none is released: the server then opens and saves no plan files and names the remedy; a new plan, the example plan, explanations and computing still work. Remedy: in Claude Desktop under *Settings → Extensions → VivaPlan* choose the plan folder and switch the extension off and on again.

**The warning of Claude Desktop:** When installing the package, Claude Desktop warns that the extension gets access to everything on the computer. Claude Desktop shows this for every extension, because the package format knows no permissions: the server runs with your user rights, in the other AI programs as well, only without a warning. VivaPlan itself enforces the limit to the plan folder, not the operating system. The server reads plans only in the plan folder, plus the data folder of the app and the data that comes with it; it writes only with `plan_save` into the plan folder and opens no network connection.

**Set up with one click:** The menu *Help → Connect to AI …* shows for Claude Desktop, Claude Code, the ChatGPT desktop app (through the configuration of Codex) and LM Studio where the entry belongs, and the matching line with the path of the program on your computer to copy. Every line contains the plan folder: suggested is the folder of the plan opened last, otherwise the documents folder; *Choose folder …* changes it. The switch “Read only” adds `--read-only`. VivaPlan sets up nothing itself. For Claude Desktop on macOS every version comes with the package `VivaPlan_<version>_aarch64.mcpb`: a double click installs VivaPlan as an extension in Claude Desktop; the package contains only a small starter and needs the installed app: it starts the app’s program `vivaplan` (looked for in *Applications* and *~/Applications*; if the app is elsewhere, enter the folder that contains `VivaPlan.app` in the field *VivaPlan app folder* when installing). On Windows every version likewise comes with the package `VivaPlan_<version>_x64.mcpb`; it looks for the app in its installation folder (*%LOCALAPPDATA%\VivaPlan* or *C:\Program Files\VivaPlan*; if the app is elsewhere, enter the folder that contains `vivaplan.exe` in the field *VivaPlan app folder*). There is no package for Linux, because Claude Desktop is not officially available for Linux. After an update of the app, restarting Claude Desktop is enough for the AI to compute with the new version. So that the extension in Claude Desktop carries the new version as well, VivaPlan on macOS offers the matching package at the first start after the update: “Open” shows the installation dialog of Claude Desktop; confirm it and then restart Claude Desktop. The offer comes once per version (“Later” asks again at the next start) and can be switched off under *Settings* with “Offer the AI package for Claude Desktop automatically after updates”. If you installed the package of version 1.0.0-beta.4 or earlier, install the new package once. If the package does not find the app, it answers every call with the advice to install the app or to enter its folder; if the package or the app is too old, the advice says what to update. On macOS the matching package also comes with the app: *Help → Connect to AI …* offers the button “Install AI package” for Claude Desktop. If the installed package is too old for the app, VivaPlan points this out at the start and offers “Update AI package”. Both buttons open the app’s package with Claude Desktop, which shows its installation dialog; VivaPlan downloads nothing for it. When installing, Claude Desktop asks for the plan folder (Plan folder, required, without a suggestion: choose the folder) and the switch “Read only”.

**Set up:** In the AI program, enter the program `vivaplan` with its full path (see [command line](#ref-cli)) with the arguments `mcp --allow-dir <plan folder>` (`~` stands for your home folder). In Claude Desktop and LM Studio the entry looks like this on macOS:

```
{
  "mcpServers": {
    "vivaplan": {
      "command": "/Applications/VivaPlan.app/Contents/MacOS/vivaplan",
      "args": ["mcp", "--allow-dir", "~/Documents"]
    }
  }
}
```

In Claude Code, `claude mcp add --scope user vivaplan -- /Applications/VivaPlan.app/Contents/MacOS/vivaplan mcp --allow-dir ~/Documents` is enough. Like the command line, the server computes with the data folder of the app (limits, time series); `--data-dir` and `--library` override it.

**Privacy:** Everything a tool returns becomes part of the conversation with your AI and goes to its provider; with a local model (for example in LM Studio) everything stays on the computer. The server only reads plans whose path is named explicitly, with a plan folder only those inside it, and searches no folders. It replaces names of persons and freely entered labels with neutral ones (Person 1, Property 1), except with `--names`; answers name only the file name, not the folder. No answer is longer than 20'000 characters. The texts of the server are in English; the AI still answers in your language. See also [Privacy and local data](#privacy).

**Incognito chats:** In an incognito chat of Claude Desktop VivaPlan is available as in a normal chat (checked in November 2026; the AI program decides this, it may change). An incognito chat does not appear in your history and does not feed into the memory. The data VivaPlan gives the AI still go to the provider there; what the provider keeps of it is governed by its privacy policy. Other ways to share your plan data sparingly: (1) Use a normal chat and delete it afterwards. (2) Switch off the memory for these conversations in the privacy area of the settings of your AI program, so that it remembers nothing from them. (3) Use a local model in LM Studio; then the data does not leave the computer.

The results are model calculations without warranty, not tax or investment advice; taxes are estimates.

## @ref-library Data library: folders and files
Keywords: folder, time series, storage location, Application Support, CSV

The desktop app keeps the library in the data folder of the app and creates missing bundled series there. The [investment strategy](#f-ret-series) uses `Shiller CHF.csv`, `Shiller CHF + CH-Obligationen.csv` and the SNB data in the subfolder `quellen` from it, so that updated Shiller and SNB data take effect; if a file is missing, the built-in one applies. The app no longer uses your own files in the folder. On macOS: `~/Library/Application Support/ch.vivaplan-app.desktop/Zeitreihen`. Plans refer to a series of the library with `library:Name.csv`, regardless of where the plan is saved.

The app does not add newly bundled series to an existing library on its own. Copy them into the folder if needed. The indices are described under [Investment strategy](#f-ret-series).

<!-- all -->
## @glossar Glossary
Keywords: terms, lexicon, meaning, abbreviations

**AHV:** Old-age and survivors' insurance (Alters- und Hinterlassenenversicherung), pillar 1. The app only calculates the old-age pension. See [AHV](#f-ahv).

**Retirement savings:** The capital saved with the pension fund (Altersguthaben). See [Pension fund](#f-pk).

**Annuity:** Constant payments that use up a sum of capital over a certain period. Basis of the [VPW](#f-wd-vpw).

**Bootstrap:** Method of randomly assembling new courses from real data. See [Bootstrap](#f-ret-bootstrap).

**Success rate:** Share of the runs in which the wealth lasts until the end. See [Overview](#r-overview).

**Fat tails:** Thick tails of the return distribution: extreme events are more frequent than with a normal distribution. See [parametric model](#f-ret-parametric).

**Guardrails:** Bounds around the initial rate that cut or raise the withdrawal when it moves too far from it. See [Guardrails](#f-wd-guardrails).

**Lump-sum withdrawal:** Payout of pension capital as a single amount instead of a pension, with lump-sum tax (Kapitalbezug). See [Lump-sum share](#f-pk-lumpsum).

**Median:** Middle value: half of the values are above it, half below.

**Monte Carlo:** Calculation of many random courses to estimate probabilities. See [Simulation](#s-returns).

**Nominal / real:** Nominal amounts are in future francs, real amounts in today's purchasing power. See [Return, inflation and real values](#ret-concepts).

**Percentile:** The *n*th percentile is the value that *n* % of the values fall below. See [Final wealth by percentile](#r-percentiles).

**Pension fund (PK, BVG):** Occupational pension provision, pillar 2. See [Pension fund](#f-pk).

**Rebalancing:** Restoring the desired split between stocks and bonds. See [Stock allocation](#f-stockshare).

**Ruin:** The wealth (liquid and real estate) is used up. See [Optimization: goal](#o-goal).

**SARON:** Reference interest rate for mortgages in Switzerland. See [SARON](#ret-saron).

**Pillar 3a:** Tied private pension provision (Säule 3a), one account per person. See [Pillar 3a](#s-pillar3a).

**Seed (random seed):** Start value of the random generator that makes results reproducible. See [Random seed](#ret-seed).

**Sequence risk:** The risk that bad stock market years come right at the beginning of the withdrawal phase. See [Pitfalls](#ret-pitfalls).

**Affordability:** Bank rule by which the mortgage costs must not exceed a share of the income (Tragbarkeit). See [Affordability](#f-re-afford).

**Tranche:** Part of a mortgage with its own term and its own interest rate. See [Mortgages](#f-re-mortgage).

**Conversion rate:** Share of the pension capital that is paid out annually as a pension (Umwandlungssatz). See [Conversion rate](#f-pk-conversion).

**VPW:** Variable percentage withdrawal. See [VPW](#f-wd-vpw).

**Volatility:** Measure of the fluctuation of returns, usually as a standard deviation per year. See [parametric model](#f-ret-parametric).
