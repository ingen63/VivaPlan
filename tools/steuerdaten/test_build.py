"""#63/AK11: Tests of the tool that builds the tax data file (invented tariffs and deductions).

Run: `python3 -I -m unittest discover -s tools/steuerdaten`
"""

import json
import math
import os
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build  # noqa: E402
import grundstueckgewinn  # noqa: E402


def row(canton, target, kind, ttype, split, group, i, amount, pct, taxes=0, formula=""):
    return {"Kanton": canton, "Hoheit": target, "Steuerart": kind, "Tariftyp": ttype, "Splitting": str(split),
            "Gruppe": group, "Zeile": str(i), "Betrag": str(amount), "Prozent": str(pct), "Steuer": str(taxes),
            "Formel": formula}


def ded(canton, target, ident, fmt, amount="0", pct="0", lo="0", hi="0", kind="EINKOMMENSSTEUER"):
    return {"Kanton": canton, "Hoheit": target, "Steuerart": kind, "ID": ident, "Format": fmt,
            "Betrag": amount, "Prozent": pct, "Minimum": lo, "Maximum": hi}


class TariffTypes(unittest.TestCase):
    def test_zuerich_brackets(self):
        t = build.Tariff("ZUERICH", 0, [(10_000, 0, 0, ""), (10_000, 5, 0, ""), (1e10, 10, 0, "")])
        self.assertAlmostEqual(t.simple(15_000), 250)
        self.assertAlmostEqual(t.simple(30_000), 500 + 1000)

    def test_bund_base_plus_marginal_rate(self):
        t = build.Tariff("BUND", 0, [(0, 0, 0, ""), (10_000, 2, 0, ""), (20_000, 4, 200, "")])
        self.assertEqual(t.simple(5_000), 0)
        self.assertAlmostEqual(t.simple(15_000), 100)
        self.assertAlmostEqual(t.simple(25_000), 400)

    def test_flat_and_freiburg_average_rate(self):
        self.assertAlmostEqual(build.Tariff("FLATTAX", 0, [(0, 1.5, 0, "")]).simple(10_000), 150)
        t = build.Tariff("FREIBURG", 0, [(0, 0, 0, ""), (10_000, 2, 0, ""), (20_000, 4, 0, "")])
        self.assertAlmostEqual(t.simple(15_000), 15_000 * 0.03)
        self.assertAlmostEqual(t.simple(50_000), 50_000 * 0.04)

    def test_formula_uses_natural_log(self):
        t = build.Tariff("FORMEL", 0, [(0, 0, 0, ""), (1000, 0, 0, "0.01 * $wert$ * (log $wert$ - 1)")])
        self.assertAlmostEqual(t.simple(5000), 0.01 * 5000 * (math.log(5000) - 1))
        self.assertEqual(t.simple(500), 0.0)
        with self.assertRaises(ValueError):
            build.evaluate_formula("__import__('os')", 1)

    def test_splitting_for_married_only(self):
        t = build.Tariff("ZUERICH", 2, [(10_000, 0, 0, ""), (1e10, 10, 0, "")])
        self.assertAlmostEqual(t.tax(40_000, married=False), 3000)
        # rate of 20 000 (5 %) on 40 000
        self.assertAlmostEqual(t.tax(40_000, married=True), 2000)

    def test_brackets_with_base_amount_count_as_bund(self):
        t = build.load_tariffs([row("XX", "KANTON", "EINKOMMENSSTEUER", "ZUERICH", 0, "ALLE", 0, 0, 0, 0),
                                row("XX", "KANTON", "EINKOMMENSSTEUER", "ZUERICH", 0, "ALLE", 1, 100, 2, 10)])
        self.assertEqual(t[("XX", "KANTON", "EINKOMMENSSTEUER")][0][1].kind, "BUND")


class Groups(unittest.TestCase):
    def test_pick_single_and_married(self):
        a, b = build.Tariff("FLATTAX", 0, [(0, 1, 0, "")]), build.Tariff("FLATTAX", 0, [(0, 2, 0, "")])
        groups = [("LEDIG_ALLEINE,LEDIG_KONKUBINAT,LEDIG_OHNE_KINDER", a),
                  ("LEDIG_ALLEINE,LEDIG_KONKUBINAT,VERHEIRATET,LEDIG_MIT_KINDER", b)]
        self.assertIs(build.pick(groups, False), a)
        self.assertIs(build.pick(groups, True), b)
        self.assertIs(build.pick([("ALLE", a)], True), a)
        self.assertIsNone(build.pick([], True))
        with self.assertRaises(ValueError):
            build.pick([("LEDIG_MIT_KINDER", a)], False)


class Deductions(unittest.TestCase):
    def test_rule_formats(self):
        # fixed amount, only a maximum (fixed deduction), percentage with limits
        self.assertEqual(build.rule_of(ded("XX", "KANTON", "A", "STANDARDIZED", "5300"))[0],
                         {"base": 5300.0, "rate": 0, "min": 0, "max": 0})
        self.assertEqual(build.rule_of(ded("XX", "KANTON", "A", "MAXIMUM", hi="2900"))[0],
                         {"base": 2900.0, "rate": 0, "min": 0, "max": 0})
        r = build.rule_of(ded("XX", "KANTON", "A", "PERCENT,MINIMUM,MAXIMUM", pct="20", lo="4300", hi="10000"))[0]
        self.assertEqual(r, {"base": 0, "rate": 0.2, "min": 4300.0, "max": 10000.0})
        self.assertEqual(build.rule_amount(r, 10_000), 4300)
        self.assertEqual(build.rule_amount(r, 30_000), 6000)
        self.assertEqual(build.rule_amount(r, 100_000), 10_000)

    def test_earned_rule_variants(self):
        """#63/AK3: flat deduction for professional expenses: percentage with limits, with the minimum of the ESTV
        data (STANDARDIZED), only a maximum (fixed deduction, marked as an approximation)."""
        zh = build.earned_rule(ded("ZH", "KANTON", "HauptErw_EK", "PERCENT,MINIMUM,MAXIMUM", pct="3", lo="2000",
                                   hi="4000"))
        self.assertEqual(zh, {"base": 0, "rate": 0.03, "min": 2000.0, "max": 4000.0})
        self.assertEqual(build.rule_amount(zh, 100_000), 3000)  # example of AK3
        ai = build.earned_rule(ded("AI", "KANTON", "HauptErw_EK", "STANDARDIZED,PERCENT,MAXIMUM", "1000", "5",
                                   hi="5000"))
        self.assertEqual(ai, {"base": 0, "rate": 0.05, "min": 1000.0, "max": 5000.0})
        sz = build.earned_rule(ded("SZ", "KANTON", "HauptErw_EK", "PERCENT,MAXIMUM", pct="20", hi="6900"))
        self.assertEqual(sz, {"base": 0, "rate": 0.2, "min": 0, "max": 6900.0})
        bl = build.earned_rule(ded("BL", "KANTON", "HauptErw_EK", "MAXIMUM", hi="500"))
        self.assertEqual(bl, {"base": 500.0, "rate": 0, "min": 0, "max": 500.0, "approx": True})

    def test_second_earner_rule(self):
        """#63/AK3: second-earner deduction: percentage of the lower earned income with limits (federal), fixed
        amount (ZH), percentage of the total earned income (BE), none without a row (TG)."""
        ch = build.second_earner_rule(ded("CH", "BUND", "ZweitVerdiener_EK", "PERCENT,MINIMUM,MAXIMUM", pct="50",
                                          lo="8600", hi="14100"), "CH")
        self.assertEqual(ch, {"base": 0, "rate": 0.5, "min": 8600.0, "max": 14100.0, "reference": "lower"})
        zh = build.second_earner_rule(ded("ZH", "KANTON", "ZweitVerdiener_EK", "MAXIMUM", hi="6200"), "ZH")
        self.assertEqual(zh, {"base": 6200.0, "rate": 0, "min": 0, "max": 0, "reference": "lower"})
        be = build.second_earner_rule(ded("BE", "KANTON", "ZweitVerdiener_EK", "PERCENT,MAXIMUM", pct="2",
                                          hi="9500"), "BE")
        self.assertEqual(be["reference"], "total")
        self.assertIsNone(build.second_earner_rule(None, "TG"))

    def test_variants_retired_and_working(self):
        """#63/AK3: insurance premiums «without» contributions to the 2nd and 3rd pillar for retired persons, «with»
        for working persons; the next available variant otherwise."""
        table = {r["ID"]: r for r in [
            ded("XX", "KANTON", "KKSparLedigOhneBVGS3a_EK", "MAXIMUM", hi="4350"),
            ded("XX", "KANTON", "KKSparLedigMitBVGS3a_EK", "MAXIMUM", hi="2900"),
            ded("XX", "KANTON", "SozLedig_EK", "STANDARDIZED", "5300"),
            ded("XX", "KANTON", "KKSparzVerhMitBVGS3a_EK", "MAXIMUM", hi="5800"),
            ded("XX", "KANTON", "HauptErw_EK", "PERCENT,MINIMUM,MAXIMUM", pct="3", lo="2000", hi="4000"),
        ]}
        d = build.deductions(table, "XX", [])
        self.assertEqual([(r["id"], r["kind"], r["base"]) for r in d["single"]["retired"]],
                         [("KKSparLedigOhneBVGS3a_EK", "insurance", 4350.0), ("SozLedig_EK", "social", 5300.0)])
        self.assertEqual(d["single"]["working"][0]["base"], 2900.0)
        # married: no variant «without», the variant «with» applies for both
        self.assertEqual([r["base"] for r in d["married"]["retired"]], [5800.0])
        self.assertEqual([r["base"] for r in d["married"]["working"]], [5800.0])
        self.assertEqual(d["earned"]["rate"], 0.03)
        with self.assertRaises(ValueError):
            build.deductions({}, "XX", [])

    def test_kind_of(self):
        self.assertEqual(build.kind_of("SparzinsenLedig_EK"), "savingsInterest")
        self.assertEqual(build.kind_of("SozZusAbzug_EK"), "social")
        self.assertEqual(build.kind_of("PrivVersLedig_EK"), "insurance")


def minimal_inputs():
    tariffs, deductions = [], []
    for c in ["CH"] + sorted(build.NAMES):
        target = "BUND" if c == "CH" else "KANTON"
        tariffs.append(row(c, target, "EINKOMMENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 10))
        if c != "CH":
            tariffs.append(row(c, target, "VERMOEGENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 0.5))
        deductions.append(ded(c, target, "HauptErw_EK", "PERCENT,MINIMUM,MAXIMUM", pct="3", lo="2000", hi="4000"))
    tariffs.append(row("SZ", "GEMEINDE", "EINKOMMENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 5))
    deductions += [ded("ZH", "KANTON", "KKSparLedigOhneBVGS3a_EK", "MAXIMUM", hi="5000"),
                   ded("ZH", "KANTON", "SozLedigOhneKinder_VM", "STANDARDIZED", "100000", kind="VERMOEGENSSTEUER")]
    return tariffs, deductions


def write_sources(directory, tariffs, deductions, skip=()):
    """#292: The rows of the invented inputs as source files per authority, except the cantons in `skip`."""
    import csv
    os.makedirs(directory, exist_ok=True)
    for kind, rows in (("tarife", tariffs), ("abzuege", deductions)):
        by = {}
        for r in rows:
            by.setdefault(r["Kanton"], []).append({**r, "Quelle": "q"})
        for c in ["CH"] + sorted(build.NAMES):
            if c in skip:
                continue
            items = by.get(c) or []
            if not items:
                continue
            with open(os.path.join(directory, f"{c}_{kind}.csv"), "w", encoding="utf-8", newline="") as f:
                w = csv.DictWriter(f, fieldnames=list(items[0]))
                w.writeheader()
                w.writerows(items)


class ChurchBase(unittest.TestCase):
    """#357: own simple tax of the churches (Uri) as a share of the cantonal flat tax."""

    def tariffs(self, church_kind="FLATTAX"):
        rows = []
        for kind, canton, church in (("EINKOMMENSSTEUER", 7.1, 1), ("VERMOEGENSSTEUER", 0.1, 0.03),
                                     ("VORSORGESTEUER", 1.9, 0.5)):
            rows.append(row("UR", "KANTON", kind, "FLATTAX", 0, "ALLE", 0, 0, canton))
            rows.append(row("UR", "KIRCHE", kind, church_kind, 0, "ALLE", 0, 0, church))
        return build.load_tariffs(rows)

    def test_issue_357_ak1_church_base_from_the_flat_taxes(self):
        self.assertEqual(build.church_base(self.tariffs(), "UR"),
                         {"income": round(1 / 7.1, 6), "wealth": 0.3, "capital": round(0.5 / 1.9, 6)})

    def test_issue_357_ak1_no_church_rows_no_base(self):
        rows = [row("ZH", "KANTON", "EINKOMMENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 5)]
        self.assertIsNone(build.church_base(build.load_tariffs(rows), "ZH"))

    def test_issue_357_ak1_only_flat_taxes(self):
        with self.assertRaises(ValueError):
            build.church_base(self.tariffs("ZUERICH"), "UR")


class Build(unittest.TestCase):
    def test_income_curve_is_the_tariff_and_deductions_are_rules(self):
        """#63: The income curves are the tariff on the taxable income; the deductions are rules beside it."""
        tariffs, deductions = minimal_inputs()
        data, report = build.build(tariffs, deductions, 2030, [[1, "Musterdorf", "ZH", [1, 1, 0.1, 0.1, 0.1],
                                                                 [1, 1, 0, 0, 0]]])
        zh = next(c for c in data["cantons"] if c["id"] == "ZH")
        self.assertEqual(next(p for p in zh["income"]["single"] if p[0] == 50_000)[1], 0.1)
        self.assertEqual(zh["deductions"]["single"]["retired"],
                         [{"id": "KKSparLedigOhneBVGS3a_EK", "kind": "insurance", "base": 5000.0, "rate": 0,
                           "min": 0, "max": 0}])
        self.assertEqual(zh["deductions"]["earned"], {"base": 0, "rate": 0.03, "min": 2000.0, "max": 4000.0})
        # wealth: social deduction included in the rate before deductions
        self.assertAlmostEqual(next(p for p in zh["wealth"]["single"] if p[0] == 200_000)[1], 0.0025)
        self.assertEqual(data["year"], 2030)
        self.assertEqual(len(data["cantons"]), 26)
        self.assertEqual(data["federalDeductions"]["earned"]["max"], 4000.0)
        sz = next(c for c in data["cantons"] if c["id"] == "SZ")
        self.assertIn("municipalIncome", sz)
        self.assertNotIn("municipalIncome", zh)
        self.assertTrue(data["source"] and data["note"] and report)

    def test_missing_tariff_is_an_error(self):
        tariffs, deductions = minimal_inputs()
        tariffs = [t for t in tariffs if not (t["Kanton"] == "JU" and t["Steuerart"] == "VERMOEGENSSTEUER")]
        with self.assertRaises(ValueError):
            build.build(tariffs, deductions, 2030, [])


class Capital(unittest.TestCase):
    """#64: Rules for lump sums from pension savings."""

    def tariffs(self):
        rows = [row("XX", "KANTON", "EINKOMMENSSTEUER", "ZUERICH", 2, "ALLE", 0, 10_000, 0),
                row("XX", "KANTON", "EINKOMMENSSTEUER", "ZUERICH", 2, "ALLE", 1, 1e10, 10),
                row("XX", "KANTON", "VORSORGESTEUER", "ZUERICH", 0, "ALLE", 0, 0, 0, 0),
                row("XX", "KANTON", "VORSORGESTEUER", "ZUERICH", 0, "ALLE", 1, 100_000, 2, 1000)]
        return build.load_tariffs(rows)

    def test_income_rule_with_share_divisor_min_max(self):
        t = self.tariffs()
        rule = {"kind": "income", "share": 0.5, "divisor": 2}
        # rate for 50 000: (40 000 × 10 %) / 50 000 = 8 %, half of it
        self.assertAlmostEqual(build.capital_tax(rule, t, "XX", False, 100_000), 100_000 * 0.04)
        self.assertAlmostEqual(build.capital_tax({**rule, "max": 0.03}, t, "XX", False, 100_000), 3000)
        self.assertAlmostEqual(build.capital_tax({**rule, "min": 0.05}, t, "XX", False, 100_000), 5000)
        # married: splitting 2 of the tariff, rate for 25 000 = 6 %, half of it
        self.assertAlmostEqual(build.capital_tax(rule, t, "XX", True, 100_000), 100_000 * 0.03)
        self.assertEqual(build.capital_tax(rule, t, "XX", False, 0), 0.0)

    def test_table_with_base_amount_and_overrides(self):
        t = self.tariffs()
        # brackets with a base amount count as type BUND: 1000 + 50 000 × 2 %
        rule = {"kind": "table", "married": {"rebate": {"rate": 0.002, "max": 500}}}
        self.assertAlmostEqual(build.capital_tax(rule, t, "XX", False, 150_000), 2000)
        self.assertAlmostEqual(build.capital_tax(rule, t, "XX", True, 150_000), 1700)
        self.assertAlmostEqual(build.capital_tax(rule, t, "XX", True, 1_000_000), 19_000 - 500)

    def test_unknown_rule_and_missing_table_are_errors(self):
        t = self.tariffs()
        with self.assertRaises(ValueError):
            build.capital_tax({"kind": "flat"}, t, "XX", False, 1000)
        with self.assertRaises(ValueError):
            build.capital_tax({"kind": "table"}, t, "YY", False, 1000)

    def test_rules_file_covers_all_cantons(self):
        rules = build.read_rules(build.RULES)
        self.assertEqual(set(rules), set(build.NAMES))
        for cid, r in rules.items():
            self.assertTrue(r["text"], cid)
            self.assertIn(r["kind"], ("table", "income"), cid)
        # #288: Zug follows the law (StG ZG § 37 Abs. 2)
        self.assertEqual(sorted(c for c, r in rules.items() if r.get("approx")), ["VS"])

    def test_build_writes_curves_rule_and_federal_fifth(self):
        tariffs, deductions = minimal_inputs()
        rules = {c: {"kind": "income", "share": 0.2, "text": "ein Fünftel"} for c in build.NAMES}
        rules["SZ"] = {"kind": "income", "share": 0.5, "text": "Hälfte", "approx": "angenähert",
                       "municipal": {"kind": "income", "target": "GEMEINDE"}}
        rules["FR"] = {"kind": "income", "cantonMultiplier": 1.0, "text": "Steuerfuss 100 %"}
        munis = [[1, "Musterdorf", "FR", [0.8, 1, 0, 0, 0], [0.8, 1, 0, 0, 0]]]
        data, report = build.build(tariffs, deductions, 2030, munis, rules)
        zh = next(c for c in data["cantons"] if c["id"] == "ZH")
        # 10 % flat tariff, one fifth of it
        self.assertAlmostEqual(next(p for p in zh["capital"]["single"] if p[0] == 500_000)[1], 0.02)
        self.assertEqual(zh["capitalRule"], "ein Fünftel")
        self.assertNotIn("capitalMunicipal", zh)
        self.assertNotIn("capitalApprox", zh)
        sz = next(c for c in data["cantons"] if c["id"] == "SZ")
        self.assertAlmostEqual(next(p for p in sz["capitalMunicipal"]["married"] if p[0] == 100_000)[1], 0.05)
        self.assertEqual(sz["capitalApprox"], "angenähert")
        fr = next(c for c in data["cantons"] if c["id"] == "FR")
        # curve scaled by 1.0 / 0.8 so that curve × 0.8 gives the tax with multiplier 100 %
        self.assertAlmostEqual(next(p for p in fr["capital"]["single"] if p[0] == 100_000)[1], 0.125)
        self.assertAlmostEqual(next(p for p in fr["capitalMunicipal"]["single"] if p[0] == 100_000)[1], 0.1)
        # federal: one fifth of the federal tariff (10 %)
        self.assertAlmostEqual(next(p for p in data["federalCapital"]["married"] if p[0] == 1_000_000)[1], 0.02)
        self.assertTrue(any("capital" in line for line in report))
        # without rules no lump-sum fields
        data, _ = build.build(tariffs, deductions, 2030, munis)
        self.assertNotIn("federalCapital", data)
        # missing canton or non-uniform cantonal multiplier
        with self.assertRaises(ValueError):
            build.build(tariffs, deductions, 2030, munis, {k: v for k, v in rules.items() if k != "JU"})
        with self.assertRaises(ValueError):
            build.build(tariffs, deductions, 2030, munis + [[2, "Beispielwil", "FR", [0.9] * 5, [0.9] * 5]], rules)


class PropertyGain(unittest.TestCase):
    """#65: Rule sets of the property gain tax."""

    MODELS = {"zurich", "aargau", "curve", "return"}
    KEYS = {"model", "brackets", "uniformAbove", "longBrackets", "durationRates", "rateCurve", "returnBounds",
            "returnMaxDuration", "shortSurcharge", "durationAbove", "duration", "gainDuration", "exemptBelow",
            "allowance", "maxShare", "useMultiplier", "text", "source", "approx"}

    def test_issue_65_ak2_rules_cover_all_cantons_with_known_fields(self):
        """#65/AK2: every canton has a rule set in one of the four models, with text and source."""
        rules = grundstueckgewinn.rules()
        self.assertEqual(set(rules), set(build.NAMES))
        for cid, r in rules.items():
            self.assertIn(r["model"], self.MODELS, cid)
            self.assertLessEqual(set(r), self.KEYS, cid)
            self.assertTrue(r["text"] and r["source"], cid)
            if r["model"] == "zurich":
                self.assertTrue(r["brackets"], cid)
            if r["model"] == "aargau":
                self.assertTrue(r["durationRates"], cid)
        self.assertEqual({r["model"] for r in rules.values()}, self.MODELS)
        self.assertEqual(sorted(c for c, r in rules.items() if r.get("useMultiplier")),
                         ["BE", "JU", "OW", "SH", "SO"])  # #288: Lucerne with the fixed multiplier 4.2

    def test_issue_65_ak3_approximations_are_marked(self):
        """#65/AK3: the simplified rules carry a note."""
        rules = grundstueckgewinn.rules()
        self.assertEqual(sorted(c for c, r in rules.items() if r.get("approx")), ["BL", "BS", "SG", "VD", "VS"])

    def test_steps_and_monthly_surcharge(self):
        self.assertEqual(grundstueckgewinn.steps(5, -0.05, -0.03, -0.12), [[5, -0.05], [6, -0.08], [7, -0.11],
                                                                           [8, -0.12]])
        self.assertEqual(grundstueckgewinn.steps(1, 0.1, 0.1, 1.0, end_year=2), [[1, 0.1], [2, 0.2]])
        self.assertEqual(grundstueckgewinn.monthly_surcharge(3, 0.01), [[0.0, 0.03], [round(1 / 12, 6), 0.02],
                                                                        [round(2 / 12, 6), 0.01], [0.25, 0.0]])

    def test_issue_65_ak1_build_writes_rule_text_approx_and_median_multiplier(self):
        """#65/AK1: the tax data file holds the rule, its text, the note and the median tax multiplier."""
        tariffs, deductions = minimal_inputs()
        rules = {c: {"model": "aargau", "durationRates": [[0, 0.3]], "text": f"Regel {c}", "source": "S. 1"}
                 for c in build.NAMES}
        rules["BE"] = {"model": "zurich", "brackets": [[1e12, 0.02]], "useMultiplier": True, "text": "Bern",
                       "source": "S. 9", "approx": "angenähert"}
        munis = [[1, "A", "BE", [1.0, 1.0, 0, 0, 0], [0] * 5], [2, "B", "BE", [1.0, 1.5, 0, 0, 0], [0] * 5],
                 [3, "C", "BE", [1.0, 2.0, 0, 0, 0], [0] * 5]]
        munis += [[10 + i, "X", c, [0.5, 0.5, 0, 0, 0], [0] * 5] for i, c in enumerate(build.NAMES) if c != "BE"]
        data, report = build.build(tariffs, deductions, 2030, munis, None, rules)
        be = next(c for c in data["cantons"] if c["id"] == "BE")
        self.assertEqual(be["propertyGain"], {"model": "zurich", "brackets": [[1e12, 0.02]], "useMultiplier": True})
        self.assertEqual(be["propertyGainRule"], "Bern")
        self.assertEqual(be["propertyGainApprox"], "angenähert")
        self.assertEqual(be["gainMultiplier"], 2.5)
        zh = next(c for c in data["cantons"] if c["id"] == "ZH")
        self.assertNotIn("propertyGainApprox", zh)
        self.assertEqual(zh["gainMultiplier"], 1.0)
        self.assertTrue(data["propertyGainSource"])
        self.assertTrue(any("property gain" in line and "S. 9" in line for line in report))
        # the input rules stay unchanged
        self.assertIn("text", rules["BE"])
        # without rules no property gain fields
        data, _ = build.build(tariffs, deductions, 2030, munis)
        self.assertNotIn("propertyGainSource", data)
        self.assertNotIn("propertyGain", data["cantons"][0])
        # missing canton or canton without municipality
        with self.assertRaises(ValueError):
            build.build(tariffs, deductions, 2030, munis, None, {k: v for k, v in rules.items() if k != "JU"})
        with self.assertRaises(ValueError):
            build.build(tariffs, deductions, 2030, [m for m in munis if m[2] != "ZH"], None, rules)

    def test_issue_65_ak2_tax_file_holds_the_rules(self):
        """#65/AK2: the built-in tax data file was built from grundstueckgewinn.py."""
        path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "crates", "engine", "data",
                            "steuern-2026.json")
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
        rules = grundstueckgewinn.rules()
        for c in data["cantons"]:
            r = json.loads(json.dumps(rules[c["id"]]))
            self.assertEqual(c["propertyGainRule"], r.pop("text"), c["id"])
            r.pop("source")
            self.assertEqual(c.get("propertyGainApprox"), r.pop("approx", None), c["id"])
            self.assertEqual(c["propertyGain"], r, c["id"])
            self.assertGreater(c["gainMultiplier"], 0, c["id"])


class Inputs(unittest.TestCase):
    def test_read_multipliers_from_xlsx(self):
        """Tax multipliers from a minimal Excel export (inline strings): year, BFS number, rates as shares."""
        cells = lambda r, vals: "".join(  # noqa: E731
            f'<c r="{col}{r}" t="inlineStr"><is><t>{v}</t></is></c>' if isinstance(v, str)
            else f'<c r="{col}{r}"><v>{v}</v></c>' for col, v in zip("ABCDEFGHIJKLMN", vals))
        rows = [(1, ["2026"]), (2, ["Kantons-Id", "Kanton", "BfS-Id", "Gemeinde"]),
                (3, [1, "ZH", 261, "Zürich", 95, 119, 10, 10.5, 14, 95, 119, 10, 10.5, 14])]
        sheet = ('<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>'
                 + "".join(f'<row r="{r}">{cells(r, v)}</row>' for r, v in rows) + "</sheetData></worksheet>")
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "rates.xlsx")
            with zipfile.ZipFile(path, "w") as z:
                z.writestr("xl/worksheets/sheet1.xml", sheet)
            year, munis = build.read_multipliers(path)
        self.assertEqual(year, 2026)
        self.assertEqual(munis, [[261, "Zürich", "ZH", [0.95, 1.19, 0.1, 0.105, 0.14], [0.95, 1.19, 0.1, 0.105, 0.14]]])

    def test_main_writes_file_and_report(self):
        tariffs, deductions = minimal_inputs()
        with tempfile.TemporaryDirectory() as d:
            def write_csv(name, rows):
                import csv
                path = os.path.join(d, name)
                with open(path, "w", encoding="utf-8", newline="") as f:
                    w = csv.DictWriter(f, fieldnames=list(rows[0]))
                    w.writeheader()
                    w.writerows(rows)
                return path
            t, a = write_csv("t.csv", tariffs), write_csv("a.csv", deductions)
            rules = os.path.join(d, "rules.json")
            with open(rules, "w", encoding="utf-8") as f:
                json.dump({"_info": "x", **{c: {"kind": "income", "text": c} for c in build.NAMES}}, f)
            orig = build.read_multipliers
            # one municipality per canton for the median tax multiplier of the property gain tax (#65)
            build.read_multipliers = lambda path: (2030, [[i, f"Ort {c}", c, [1, 1, 0, 0, 0], [1, 1, 0, 0, 0]]
                                                          for i, c in enumerate(sorted(build.NAMES))])
            try:
                out, rep = os.path.join(d, "out.json"), os.path.join(d, "report.txt")
                q = os.path.join(d, "quellen")
                write_sources(q, tariffs, deductions)  # #292, #296: all authorities from source files
                build.main(["--steuerfuesse", "x.xlsx", "--tarife", t, "--abzuege", a, "--kapitalregeln", rules,
                           "--quellen", q, "--out", out, "--bericht", rep])
            finally:
                build.read_multipliers = orig
            with open(out, encoding="utf-8") as f:
                data = json.load(f)
            self.assertEqual(data["year"], 2030)
            self.assertEqual(data["cantons"][0]["capitalRule"], data["cantons"][0]["id"])
            self.assertTrue(os.path.getsize(rep) > 0)
            # #65: the property gain rules come from grundstueckgewinn.py
            first = data["cantons"][0]
            self.assertEqual(first["propertyGainRule"], grundstueckgewinn.rules()[first["id"]]["text"])
            self.assertTrue(data["propertyGainSource"])


def write_rows(path, rows):
    import csv
    with open(path, "w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)


class Sources(unittest.TestCase):
    """#287: Source files from the laws replace the ESTV rows of their canton."""

    REPO = os.path.join(os.path.dirname(os.path.abspath(__file__)), "quellen", "2026")

    def test_issue_287_ak1_read_sources_checks_canton_and_source(self):
        """#287/AK1: every row of a source file names its source and belongs to the canton of the file."""
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(build.read_sources(os.path.join(d, "fehlt")), ([], [], set()))
            good = {**row("ZH", "KANTON", "EINKOMMENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 7), "Quelle": "StG § 1"}
            write_rows(os.path.join(d, "ZH_tarife.csv"), [good])
            write_rows(os.path.join(d, "ZH_abzuege.csv"),
                       [{**ded("ZH", "KANTON", "HauptErw_EK", "STANDARDIZED", "100"), "Quelle": "StG § 26"}])
            write_rows(os.path.join(d, "notiz.csv"), [{"x": "1"}])  # other files are ignored
            tariffs, deductions, covered = build.read_sources(d)
            self.assertEqual((len(tariffs), len(deductions), covered), (1, 1, {"ZH"}))
            write_rows(os.path.join(d, "CH_abzuege.csv"),
                       [{**ded("CH", "BUND", "HauptErw_EK", "STANDARDIZED", "100"), "Quelle": "DBG Art. 26"}])
            with self.assertRaisesRegex(ValueError, "CH_tarife.csv missing"):
                build.read_sources(d)
            os.remove(os.path.join(d, "CH_abzuege.csv"))
            write_rows(os.path.join(d, "ZH_tarife.csv"), [{**good, "Quelle": " "}])
            with self.assertRaisesRegex(ValueError, "source missing"):
                build.read_sources(d)
            write_rows(os.path.join(d, "ZH_tarife.csv"), [{**good, "Kanton": "BE"}])
            with self.assertRaisesRegex(ValueError, "instead of ZH"):
                build.read_sources(d)
            write_rows(os.path.join(d, "XX_tarife.csv"), [{**good, "Kanton": "XX"}])
            with self.assertRaisesRegex(ValueError, "unknown canton"):
                build.read_sources(d)

    def test_issue_287_ak2_sources_replace_the_estv_rows_of_their_canton(self):
        """#287/AK2: cantons with a source file come from it, the others unchanged from the ESTV tables; the report
        names the origin per canton."""
        tariffs, deductions = minimal_inputs()
        src = [{**row("ZH", "KANTON", "EINKOMMENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 7), "Quelle": "q"},
               {**row("ZH", "KANTON", "VERMOEGENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 0.2), "Quelle": "q"}]
        merged = build.merge_sources(tariffs, src, {"ZH"})
        self.assertEqual([r["Prozent"] for r in merged if r["Kanton"] == "ZH"], ["7", "0.2"])
        self.assertEqual(len([r for r in merged if r["Kanton"] == "BE"]), 2)
        src_ded = [{**ded("ZH", "KANTON", "HauptErw_EK", "STANDARDIZED", "1500"), "Quelle": "q"}]
        data, _ = build.build(merged, build.merge_sources(deductions, src_ded, {"ZH"}), 2030, [])
        zh = next(c for c in data["cantons"] if c["id"] == "ZH")
        be = next(c for c in data["cantons"] if c["id"] == "BE")
        self.assertEqual(next(p for p in zh["income"]["single"] if p[0] == 50_000)[1], 0.07)
        self.assertEqual(next(p for p in be["income"]["single"] if p[0] == 50_000)[1], 0.1)
        self.assertEqual(zh["deductions"]["earned"]["base"], 1500.0)
        self.assertEqual(zh["deductions"]["single"]["retired"], [])  # the ESTV deductions of ZH are gone
        rep = build.origin_report({"CH", "ZH"})
        self.assertEqual(len(rep), 27)
        self.assertIn("ZH origin: laws (source files)", rep)
        self.assertIn("BE origin: ESTV tables", rep)

    def test_issue_287_ak2_main_reads_the_source_directory(self):
        """#287/AK2: `main` takes the rows of `--quellen` and writes the origin into the report."""
        tariffs, deductions = minimal_inputs()
        with tempfile.TemporaryDirectory() as d:
            t, a = os.path.join(d, "t.csv"), os.path.join(d, "a.csv")
            write_rows(t, tariffs)
            write_rows(a, deductions)
            q = os.path.join(d, "quellen")
            write_sources(q, tariffs, deductions, skip=("ZH",))
            write_rows(os.path.join(q, "ZH_tarife.csv"),
                       [{**row("ZH", "KANTON", "EINKOMMENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 7), "Quelle": "q"},
                        {**row("ZH", "KANTON", "VERMOEGENSSTEUER", "FLATTAX", 0, "ALLE", 0, 0, 0.2), "Quelle": "q"}])
            write_rows(os.path.join(q, "ZH_abzuege.csv"),
                       [{**ded("ZH", "KANTON", "HauptErw_EK", "STANDARDIZED", "1500"), "Quelle": "q"}])
            rules = os.path.join(d, "rules.json")
            with open(rules, "w", encoding="utf-8") as f:
                json.dump({c: {"kind": "income", "text": c} for c in build.NAMES}, f)
            orig = build.read_multipliers
            build.read_multipliers = lambda path: (2030, [[i, f"Ort {c}", c, [1, 1, 0, 0, 0], [1, 1, 0, 0, 0]]
                                                          for i, c in enumerate(sorted(build.NAMES))])
            try:
                out, rep = os.path.join(d, "out.json"), os.path.join(d, "report.txt")
                build.main(["--steuerfuesse", "x.xlsx", "--tarife", t, "--abzuege", a, "--kapitalregeln", rules,
                            "--quellen", q, "--out", out, "--bericht", rep])
            finally:
                build.read_multipliers = orig
            with open(out, encoding="utf-8") as f:
                zh = next(c for c in json.load(f)["cantons"] if c["id"] == "ZH")
            self.assertEqual(next(p for p in zh["income"]["single"] if p[0] == 50_000)[1], 0.07)
            with open(rep, encoding="utf-8") as f:
                self.assertIn("ZH origin: laws (source files)", f.read())

    def test_issue_287_ak1_repository_sources_for_federal_and_zurich(self):
        """#287/AK1: the source files 2026 for the federal tax and Zurich exist and name a source per row."""
        tariffs, deductions, covered = build.read_sources(self.REPO)
        self.assertLessEqual({"CH", "ZH"}, covered)
        ids = {(r["Kanton"], r["ID"]) for r in deductions}
        for cid in ("CH", "ZH"):
            self.assertIn((cid, "HauptErw_EK"), ids)
            self.assertIn((cid, "ZweitVerdiener_EK"), ids)
            for ident in ("KKSparzVerhMitBVGS3a_EK", "KKSparVerhOhneBVGS3a_EK", "KKSparLedigMitBVGS3a_EK",
                          "KKSparLedigOhneBVGS3a_EK"):
                self.assertIn((cid, ident), ids)

    def test_issue_287_ak3_federal_tariff_amounts_are_consistent(self):
        """#287/AK3: DBG Art. 36: the amount of each bracket follows from the previous bracket and its rate (the law
        rounds to 5 centimes), and the tariff gives the amounts printed in the law."""
        tariffs, _, _ = build.read_sources(self.REPO)
        fed = build.load_tariffs(tariffs)[("CH", "BUND", "EINKOMMENSSTEUER")]
        for married in (False, True):
            t = build.pick(fed, married)
            for (a0, p0, t0, _), (a1, _, t1, _) in zip(t.rows, t.rows[1:]):
                if t1:
                    self.assertAlmostEqual(t0 + (a1 - a0) * p0 / 100, t1, delta=0.05, msg=(married, a1))
        single, married = build.pick(fed, False), build.pick(fed, True)
        self.assertAlmostEqual(single.tax(185_100, False), 10_936.55, places=2)
        self.assertAlmostEqual(single.tax(1_000_000, False), 91_310 + 206_000 * 0.115, places=2)
        self.assertAlmostEqual(married.tax(152_400, True), 5_692, places=2)

    def test_issue_287_ak4_zurich_tariffs_from_the_law(self):
        """#287/AK4: StG ZH § 35 and § 47 (2026): the brackets add up to the thresholds of the law."""
        tariffs, _, _ = build.read_sources(self.REPO)
        t = build.load_tariffs(tariffs)
        inc = t[("ZH", "KANTON", "EINKOMMENSSTEUER")]
        wealth = t[("ZH", "KANTON", "VERMOEGENSSTEUER")]
        # sum of the widths up to the top rate: 266 700 / 370 600 (income), 3 304 000 / 3 385 000 (wealth)
        for tariffs_, married, top in ((inc, False, 266_700), (inc, True, 370_600), (wealth, False, 3_304_000),
                                       (wealth, True, 3_385_000)):
            self.assertEqual(sum(r[0] for r in build.pick(tariffs_, married).rows[:-1]), top)
        self.assertAlmostEqual(build.pick(inc, False).tax(266_700, False), 24_655)

    def test_issue_287_ak4_zurich_rules_name_the_law(self):
        """#287/AK4: the lump-sum and property gain rules of Zurich name the article of the tax law."""
        self.assertTrue(build.read_rules(build.RULES)["ZH"]["source"].startswith("StG ZH § 37"))
        self.assertTrue(grundstueckgewinn.rules()["ZH"]["source"].startswith("StG ZH § 225"))

    CENTRAL = ("LU", "UR", "SZ", "OW", "NW", "ZG")

    def test_issue_288_ak1_central_switzerland_sources_are_complete(self):
        """#288/AK1: source files 2026 for LU, UR, SZ, OW, NW and ZG with tariffs for income and wealth, the
        deductions used and a source per row (checked by `read_sources`)."""
        tariffs, deductions, covered = build.read_sources(self.REPO)
        self.assertLessEqual(set(self.CENTRAL), covered)
        kinds = {(r["Kanton"], r["Steuerart"]) for r in tariffs}
        ids = {(r["Kanton"], r["ID"]) for r in deductions}
        for cid in self.CENTRAL:
            self.assertIn((cid, "EINKOMMENSSTEUER"), kinds)
            self.assertIn((cid, "VERMOEGENSSTEUER"), kinds)
            self.assertIn((cid, "HauptErw_EK"), ids)
            self.assertIn((cid, "ZweitVerdiener_EK"), ids)
            self.assertIn((cid, "KKSparLedigMitBVGS3a_EK"), ids)
            self.assertIn((cid, "KKSparVerhOhneBVGS3a_EK"), ids)
        self.assertIn(("SZ", "GEMEINDE", "EINKOMMENSSTEUER"),
                      {(r["Kanton"], r["Hoheit"], r["Steuerart"]) for r in tariffs})

    def test_issue_288_ak1_values_from_the_laws(self):
        """#288/AK1: spot checks against the laws: LU § 57 Abs. 1 (last bracket, then 5.7 % on the whole income), NW
        Art. 40 (divisor 1.85), OW Art. 37 Abs. 1 lit. e Ziff. 2 (10 000 francs also for single persons, missing in
        the ESTV tables), ZG Grundtarif 2026 of the tax administration."""
        tariffs, deductions, _ = build.read_sources(self.REPO)
        t = build.load_tariffs(tariffs)
        lu = build.pick(t[("LU", "KANTON", "EINKOMMENSSTEUER")], False)
        self.assertAlmostEqual(lu.tax(2_096_800, False) / 2_096_800, 0.057, places=3)
        nw = build.pick(t[("NW", "KANTON", "EINKOMMENSSTEUER")], True)
        self.assertAlmostEqual(nw.tax(185_000, True), 185_000 * nw.tax(100_000, False) / 100_000, places=2)
        ow = {r["ID"]: r for r in deductions if r["Kanton"] == "OW"}
        self.assertEqual(float(ow["SozLedig_EK"]["Betrag"]), 10_000)
        self.assertIn("Art. 37 Abs. 1 lit. e Ziff. 2", ow["SozLedig_EK"]["Quelle"])
        zg = build.pick(t[("ZG", "KANTON", "EINKOMMENSSTEUER")], False)
        self.assertAlmostEqual(zg.tax(149_900, False), 10_326.50, places=2)

    def test_issue_288_ak2_rules_name_the_law(self):
        """#288/AK2: the lump-sum and property gain rules of these cantons name the article of the law; Zug's lump-sum
        rule is no longer an approximation."""
        capital = build.read_rules(build.RULES)
        gain = grundstueckgewinn.rules()
        for cid in self.CENTRAL:
            self.assertRegex(capital[cid]["source"], rf"^StG {cid} (§|Art\.) \d+", cid)
            self.assertRegex(gain[cid]["source"], rf"^(GG)?StG {cid} (§|Art\.)", cid)
        self.assertNotIn("approx", capital["ZG"])

    def test_issue_288_ak4_zug_lump_sums_by_parts(self):
        """#288/AK4: Zug, StG § 37 Abs. 2: 30 % of the tariff tax on the first 230 600 francs and 40 % on the rest,
        at least 1 %; values of the tax calculator of the canton of Zug 2026 (simple tax)."""
        tariffs, _, _ = build.read_sources(self.REPO)
        t = build.load_tariffs(tariffs)
        rule = build.read_rules(build.RULES)["ZG"]
        for married, amount, want in ((False, 30_000, 300.00), (False, 500_000, 13_655.55),
                                      (True, 300_000, 6_834.70), (True, 1_000_000, 29_234.70)):
            self.assertAlmostEqual(build.capital_tax(rule, t, "ZG", married, amount), want, delta=0.05,
                                   msg=(married, amount))

    def test_issue_288_ak2_lucerne_property_gain_with_fixed_multiplier(self):
        """#288/AK2: Lucerne, GGStG §§ 22–24: income tariff 2026 × 4.2 without the multiplier of the municipality."""
        lu = grundstueckgewinn.rules()["LU"]
        self.assertFalse(lu.get("useMultiplier", False))
        self.assertEqual(lu["brackets"][3], [1200, 0.084])
        self.assertEqual(lu["uniformAbove"], [2096800, 0.2394])


    NORTHWEST = ("BE", "SO", "BS", "BL", "AG")

    def test_issue_289_ak1_northwest_sources_are_complete(self):
        """#289/AK1: source files 2026 for BE, SO, BS, BL and AG with tariffs for income and wealth and the deductions
        used, a source per row (checked by `read_sources`)."""
        tariffs, deductions, covered = build.read_sources(self.REPO)
        self.assertLessEqual(set(self.NORTHWEST), covered)
        kinds = {(r["Kanton"], r["Steuerart"]) for r in tariffs}
        ids = {(r["Kanton"], r["ID"]) for r in deductions}
        for cid in self.NORTHWEST:
            self.assertIn((cid, "EINKOMMENSSTEUER"), kinds)
            self.assertIn((cid, "VERMOEGENSSTEUER"), kinds)
            self.assertIn((cid, "HauptErw_EK"), ids)
            self.assertIn((cid, "ZweitVerdiener_EK"), ids)
            self.assertIn((cid, "KKSparzVerhMitBVGS3a_EK"), ids)
        self.assertIn(("BL", "FORMEL"), {(r["Kanton"], r["Tariftyp"]) for r in tariffs})

    def test_issue_289_ak4_values_of_the_cantons(self):
        """#289/AK4: simple tax by the source files against the cantons: tax calculator of Aargau 2026 (taxable 120 000,
        single: 8 887, rounded down to the franc; wealth 800 000: 1 055.30), official tariff table 2026 of
        BL (formula, single and full splitting), official tariff table 2026 of SO
        (40 200: 2 111.50)."""
        tariffs, _, _ = build.read_sources(self.REPO)
        t = build.load_tariffs(tariffs)
        ag = build.pick(t[("AG", "KANTON", "EINKOMMENSSTEUER")], False)
        self.assertEqual(int(ag.tax(120_000, False)), 8_887)
        self.assertAlmostEqual(build.pick(t[("AG", "KANTON", "VERMOEGENSSTEUER")], False).tax(800_000, False),
                               1_055.30, places=2)
        bl = t[("BL", "KANTON", "EINKOMMENSSTEUER")]
        for x, single, split in ((17_000, 94.30, 83.30), (100_000, 11_218.95, 6_981.50), (440_000, 72_717.60, 64_640.15)):
            self.assertAlmostEqual(build.pick(bl, False).tax(x, False), single, delta=0.05)
            self.assertAlmostEqual(build.pick(bl, True).tax(x, True), split, delta=0.05)
        so = build.pick(t[("SO", "KANTON", "EINKOMMENSSTEUER")], False)
        self.assertAlmostEqual(so.tax(40_200, False), 2_111.50, places=2)

    def test_issue_289_ak2_rules_name_the_law(self):
        """#289/AK2: the lump-sum and property gain rules of these cantons name the article of the law; Solothurn
        reduces the gain (§ 57), not the tax."""
        capital = build.read_rules(build.RULES)
        gain = grundstueckgewinn.rules()
        for cid in self.NORTHWEST:
            self.assertRegex(capital[cid]["source"], rf"^StG {cid} (§|Art\.) \d+", cid)
            self.assertRegex(gain[cid]["source"], rf"^StG {cid} (§|§§|Art\.) \d+", cid)
        self.assertIn("gainDuration", gain["SO"])
        self.assertNotIn("duration", gain["SO"])
        self.assertEqual(gain["SO"]["uniformAbove"], [319900, 0.105])


    EAST = ("GL", "SH", "AR", "AI", "SG", "GR", "TG")

    def test_issue_290_ak1_eastern_sources_are_complete(self):
        """#290/AK1: source files 2026 for GL, SH, AR, AI, SG, GR and TG with tariffs for income and wealth and the
        deductions used, a source per row (checked by `read_sources`); Thurgau has no second-earner deduction."""
        tariffs, deductions, covered = build.read_sources(self.REPO)
        self.assertLessEqual(set(self.EAST), covered)
        kinds = {(r["Kanton"], r["Steuerart"]) for r in tariffs}
        ids = {(r["Kanton"], r["ID"]) for r in deductions}
        for cid in self.EAST:
            self.assertIn((cid, "EINKOMMENSSTEUER"), kinds)
            self.assertIn((cid, "VERMOEGENSSTEUER"), kinds)
            self.assertIn((cid, "HauptErw_EK"), ids)
            self.assertIn((cid, "KKSparLedigMitBVGS3a_EK"), ids)
            self.assertEqual((cid, "ZweitVerdiener_EK") in ids, cid != "TG", cid)

    def test_issue_290_ak4_graubuenden_against_the_cantonal_calculator(self):
        """#290/AK4: GR, tax calculator of the canton 2026: simple income tax 120 000 single = 8.478633 %
        (index step 109 %); lump sums by StG Art. 40a (rate for one fifteenth, 1.5 % to 2 %): 340 000 single 1.5 %,
        370 000 about 1.708 % (the canton rounds the fifteenth down to 100 francs), 1 000 000 at 2 %."""
        tariffs, _, _ = build.read_sources(self.REPO)
        t = build.load_tariffs(tariffs)
        gr = build.pick(t[("GR", "KANTON", "EINKOMMENSSTEUER")], False)
        self.assertAlmostEqual(gr.tax(120_000, False), 120_000 * 0.08478633, delta=0.05)
        rule = build.read_rules(build.RULES)["GR"]
        for amount, rate in ((340_000, 0.015), (370_000, 0.0170813), (1_000_000, 0.02)):
            self.assertAlmostEqual(build.capital_tax(rule, t, "GR", False, amount) / amount, rate, delta=0.0003,
                                   msg=amount)

    def test_issue_290_ak2_rules_name_the_law(self):
        """#290/AK2: the lump-sum and property gain rules of these cantons name the article of the law."""
        capital = build.read_rules(build.RULES)
        gain = grundstueckgewinn.rules()
        for cid in self.EAST:
            self.assertRegex(capital[cid]["source"], rf"^StG {cid} (§|Art\.) \d+", cid)
            self.assertRegex(gain[cid]["source"], rf"^StG {cid} (§|§§|Art\.) \d+", cid)
        self.assertEqual(capital["GR"]["divisor"], 15)


    WEST = ("FR", "VD", "NE", "GE", "JU", "TI")  # #291 without Valais (own issue)

    def test_issue_291_ak1_western_sources_are_complete(self):
        """#291/AK1: source files 2026 for FR, VD, NE, GE, JU and TI with tariffs for income and wealth and the
        deductions used, a source per row (Valais: #296)."""
        tariffs, deductions, covered = build.read_sources(self.REPO)
        self.assertLessEqual(set(self.WEST), covered)
        kinds = {(r["Kanton"], r["Steuerart"]) for r in tariffs}
        ids = {(r["Kanton"], r["ID"]) for r in deductions}
        for cid in self.WEST:
            self.assertIn((cid, "EINKOMMENSSTEUER"), kinds)
            self.assertIn((cid, "VERMOEGENSSTEUER"), kinds)
            self.assertIn((cid, "HauptErw_EK"), ids)
            self.assertIn((cid, "ZweitVerdiener_EK"), ids)
        # JU: the deduction of 1 800 francs is only for divorced or separated persons (arrêté 2026 art. 34 al. 1 let. b)
        self.assertNotIn(("JU", "SozLedig_EK"), ids)

    def test_issue_291_ak4_values_of_the_cantons(self):
        """#291/AK4: simple tax by the source files against the official tables 2026: VD «Barème de l'impôt sur le
        revenu 2026» (5 100: 103, 291 700: 35 049) and wealth (200 000: 260.85), JU «Tarifs 2026» at a quotité of
        2.85 (single 100 000: 11 190.65, married 100 000: 8 868.25), GE RCEPF 2026 (no tax up to 18 700)."""
        tariffs, _, _ = build.read_sources(self.REPO)
        t = build.load_tariffs(tariffs)
        vd = build.pick(t[("VD", "KANTON", "EINKOMMENSSTEUER")], False)
        self.assertAlmostEqual(vd.tax(5_100, False), 103.0, places=2)
        self.assertAlmostEqual(vd.tax(291_700, False), 35_049.0, places=2)
        self.assertAlmostEqual(build.pick(t[("VD", "KANTON", "VERMOEGENSSTEUER")], False).tax(200_000, False),
                               260.85, delta=0.02)
        ju = t[("JU", "KANTON", "EINKOMMENSSTEUER")]
        self.assertAlmostEqual(build.pick(ju, False).tax(100_000, False) * 2.85, 11_190.65, delta=0.1)
        self.assertAlmostEqual(build.pick(ju, True).tax(100_000, True) * 2.85, 8_868.25, delta=0.1)
        self.assertEqual(build.pick(t[("GE", "KANTON", "EINKOMMENSSTEUER")], False).tax(18_700, False), 0)

    def test_issue_291_ak2_rules_name_the_law(self):
        """#291/AK2: the lump-sum and property gain rules of these cantons name the article of the law."""
        capital = build.read_rules(build.RULES)
        gain = grundstueckgewinn.rules()
        for cid in self.WEST:
            self.assertRegex(capital[cid]["source"], rf"^(LICD|LI|LCdir|LIPP|LT) {cid} Art\. \d+", cid)
            self.assertRegex(gain[cid]["source"], rf"^(LICD|LI|LCdir|LCP|LT) {cid} Art\. \d+", cid)


    def test_issue_292_ak1_estv_tables_only_for_valais(self):
        """#292/AK1, #296: every authority comes from source files (Valais since #296); the ESTV rows are ignored except
        for the cantons in `ESTV_ONLY`, and a missing source file stops the build."""
        self.assertEqual(build.ESTV_ONLY, set())
        _, _, covered = build.read_sources(self.REPO)
        self.assertEqual(({"CH"} | set(build.NAMES)) - covered, set())
        build.check_coverage(covered, build.ESTV_ONLY)
        with self.assertRaisesRegex(ValueError, "source files missing for ZH"):
            build.check_coverage(covered - {"ZH"}, build.ESTV_ONLY)
        estv = [{"Kanton": "VS", "x": 1}, {"Kanton": "ZH", "x": 2}, {"Kanton": "BE", "x": 3}]
        merged = build.merge_sources(estv, [{"Kanton": "ZH", "x": 4}], {"ZH"}, {"VS"})
        self.assertEqual([r["x"] for r in merged], [1, 4])


    def test_issue_296_ak1_valais_cantonal_tariff_indexed(self):
        """#296/AK1: Valais, cantonal income tax with the classes at 100 % times the factor of the index 173 %
        (1.1^7 × 1.03); against the table «Taux d'impôt cantonaux 2026» (100 000: 8.6763 %, 200 000: 13.4928 %)."""
        self.assertAlmostEqual(build.index_factor(173), 1.1 ** 7 * 1.03)
        self.assertAlmostEqual(build.index_factor(125), 1.1 * 1.1 * 1.05)  # SCC example
        tariffs, _, _ = build.read_sources(self.REPO)
        vs = build.pick(build.load_tariffs(tariffs)[("VS", "KANTON", "EINKOMMENSSTEUER")], False)
        self.assertAlmostEqual(vs.tax(100_000, False) / 100_000, 0.086763, delta=0.00002)
        self.assertAlmostEqual(vs.tax(200_000, False) / 200_000, 0.134928, delta=0.00002)

    def test_issue_296_ak2_municipal_index_per_municipality(self):
        """#296/AK2: an index per municipality from the official list (Brig-Glis and Sion 176 %, Veysonnaz 110 %)."""
        idx = build.read_municipal_index(self.REPO)["VS"]
        self.assertEqual(len(idx), 122)
        self.assertAlmostEqual(idx[6002], build.index_factor(176))
        self.assertAlmostEqual(min(idx.values()), build.index_factor(110))

    def test_issue_296_ak3_capital_rule_names_the_law(self):
        """#296/AK3: lump sums in Valais by LF Art. 33b (rate of the equivalent annuity, divisor 19.77 for age 65)."""
        rule = build.read_rules(build.RULES)["VS"]
        self.assertTrue(rule["source"].startswith("LF VS Art. 33b"))
        self.assertEqual(rule["divisor"], 19.77)
        self.assertTrue(grundstueckgewinn.rules()["VS"]["source"])

    def test_issue_297_ak1_valais_rebate_rule_from_the_source_files(self):
        """#297/AK1: the reduction for married couples in Valais (35 %, at least 680, at most 4900 in 2026) is a rule of
        canton and municipality with the article of the law; a wrong format stops the build."""
        _, deductions_, _ = build.read_sources(self.REPO)
        rows = {r["Hoheit"]: r for r in deductions_ if r["Kanton"] == "VS" and r["ID"] == build.TAX_REBATE}
        canton, municipal = build.tax_rebate(rows["KANTON"]), build.tax_rebate(rows["GEMEINDE"])
        self.assertEqual((canton["rate"], canton["min"], canton["max"]), (0.35, 680.0, 4900.0))
        self.assertEqual((municipal["rate"], municipal["min"], municipal["max"]), (0.35, 680.0, 4900.0))
        self.assertTrue(canton["source"].startswith("LF VS Art. 32 Abs. 3 lit. a"))
        self.assertTrue(municipal["source"].startswith("LF VS Art. 178 Abs. 3 lit. a"))
        self.assertIsNone(build.tax_rebate(None))
        with self.assertRaisesRegex(ValueError, "PERCENT,MINIMUM,MAXIMUM"):
            build.tax_rebate({**rows["KANTON"], "Format": "PERCENT"})
        with open(os.path.join(os.path.dirname(build.SOURCES), "..", "..", "crates", "engine", "data",
                               "steuern-2026.json"), encoding="utf-8") as f:
            cantons = {c["id"]: c for c in json.load(f)["cantons"]}
        self.assertEqual(cantons["VS"]["incomeRebate"]["canton"], canton)
        self.assertEqual(sorted(k for k, c in cantons.items() if "incomeRebate" in c), ["VD", "VS"])
        self.assertNotIn("everyone", cantons["VS"]["incomeRebate"]["canton"])

    def test_issue_356_ak1_vaud_reduction_for_everyone_from_the_source_file(self):
        """#356/AK1: Vaud reduces the cantonal income tax by 5 % in 2026 for every household (LRIPP Art. 4 Abs. 2), only
        the canton (not the municipality); a canton may not have both kinds of reduction."""
        _, deductions_, _ = build.read_sources(self.REPO)
        rows = [r for r in deductions_ if r["Kanton"] == "VD" and r["ID"] == build.TAX_REDUCTION]
        self.assertEqual([r["Hoheit"] for r in rows], ["KANTON"])
        rule = build.income_rebate({build.TAX_REDUCTION: rows[0]}, "VD", "KANTON")
        self.assertEqual((rule["rate"], rule["min"], rule["max"], rule["everyone"]), (0.05, 0.0, 0.0, True))
        self.assertTrue(rule["source"].startswith("LRIPP Art. 4 Abs. 2"))
        self.assertIn("2026", rule["source"])
        self.assertIsNone(build.income_rebate({}, "VD", "GEMEINDE"))
        with self.assertRaisesRegex(ValueError, "only one of"):
            build.income_rebate({build.TAX_REDUCTION: rows[0], build.TAX_REBATE: rows[0]}, "VD", "KANTON")
        with open(os.path.join(os.path.dirname(build.SOURCES), "..", "..", "crates", "engine", "data",
                               "steuern-2026.json"), encoding="utf-8") as f:
            cantons = {c["id"]: c for c in json.load(f)["cantons"]}
        self.assertEqual(cantons["VD"]["incomeRebate"], {"canton": rule})

    def test_issue_354_ak1_geneva_wealth_supplement_from_the_source_file(self):
        """#354/AK1: Geneva levies a supplementary wealth tax by its own tariff (LIPP GE Art. 59 Abs. 2, brackets 2026 by
        RCEPF Art. 18 Abs. 2) on the wealth after the same social deductions; the tax data file holds it as the curve
        `wealthSupplement` of Geneva only."""
        tariffs, _, _ = build.read_sources(self.REPO)
        rows = [r for r in tariffs if r["Steuerart"] == build.WEALTH_SUPPLEMENT]
        self.assertEqual({r["Kanton"] for r in rows}, {"GE"})
        for r in rows:
            self.assertIn("LIPP GE Art. 59 Abs. 2", r["Quelle"])
            self.assertIn("Art. 18 Abs. 2", r["Quelle"])
            self.assertIn("1.1.2026", r["Quelle"])
        t = build.pick(build.load_tariffs(tariffs)[("GE", "KANTON", build.WEALTH_SUPPLEMENT)], False)
        # «Impôt total» of the law at the end of the brackets: 11.35, 25.25, 2 462.35
        self.assertAlmostEqual(t.tax(237_443, False), 11.35, delta=0.02)
        self.assertAlmostEqual(t.tax(356_165, False), 25.25, delta=0.05)
        self.assertAlmostEqual(t.tax(3_561_646, False), 2_462.35, delta=0.05)
        self.assertEqual(t.tax(118_722, False), 0)
        with open(os.path.join(os.path.dirname(build.SOURCES), "..", "..", "crates", "engine", "data",
                               "steuern-2026.json"), encoding="utf-8") as f:
            cantons = {c["id"]: c for c in json.load(f)["cantons"]}
        self.assertEqual([k for k, c in cantons.items() if "wealthSupplement" in c], ["GE"])
        # social deduction (single 87 872) included: 150 000 before deductions -> 62 128 taxable, no supplement
        curve = dict(map(tuple, cantons["GE"]["wealthSupplement"]["single"]))
        self.assertEqual(curve[150_000], 0.0)
        self.assertGreater(curve[300_000], 0.0)

    def test_issue_354_supplement_takes_the_wealth_deductions(self):
        """#354: an invented supplement tariff becomes the curve `wealthSupplement`, before the social deductions of
        the wealth tax; cantons without it have no such curve."""
        tariffs, deductions = minimal_inputs()
        tariffs.append(row("ZH", "KANTON", build.WEALTH_SUPPLEMENT, "FLATTAX", 0, "ALLE", 0, 0, 0.1))
        data, report = build.build(tariffs, deductions, 2030, [])
        cantons = {c["id"]: c for c in data["cantons"]}
        self.assertEqual([k for k, c in cantons.items() if "wealthSupplement" in c], ["ZH"])
        # 200 000 minus 100 000 deduction at 0.1 % = 100 on 200 000
        self.assertAlmostEqual(dict(map(tuple, cantons["ZH"]["wealthSupplement"]["single"]))[200_000], 0.0005)
        self.assertIn("ZH wealth supplement single: FLATTAX, deductions ['SozLedigOhneKinder_VM']", report)


if __name__ == "__main__":
    unittest.main()
