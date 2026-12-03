"""Tests of the AI review run (#386, part of #295): guide, report schema, run script, read-only session, summary.

No real AI: a stand-in for `claude` (KI_CLAUDE) answers like `claude -p --output-format json`.
"""

import copy
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import textwrap
import unittest

HERE = pathlib.Path(__file__).resolve().parent
DIR = HERE / "ki-durchsicht"
sys.path.insert(0, str(DIR))
import durchsicht  # noqa: E402
import personas  # noqa: E402

SCHEMA = durchsicht.load_schema()
EXAMPLE = json.loads((DIR / "beispiel-bericht.json").read_text(encoding="utf-8"))

# Stand-in for claude: records its arguments and working folder, answers with a report for the persona of the prompt.
FAKE_CLAUDE = textwrap.dedent("""\
    #!/usr/bin/env python3
    import json, os, pathlib, re, sys
    args = sys.argv[1:]
    pid = re.search(r"persona: «([^»]+)»", args[-1]).group(1)
    log = pathlib.Path(os.environ["FAKE_LOG"])
    with open(log / f"{pid}.args.json", "w") as f:
        json.dump({"args": args, "cwd": os.getcwd()}, f)
    report = {"persona": pid, "geprueft": ["steuern"], "befunde": [{
        "titel": "Steuer zu hoch", "schluessel": "steuer-zu-hoch", "bereich": "steuern", "stelle": "2031",
        "beobachtet": "CHF 9 000", "erwartet": "CHF 6 000", "begruendung": "Tarif", "einstufung": "fraglich"}]}
    print(json.dumps({"type": "result", "total_cost_usd": 0.42, "duration_ms": 12300,
                      "result": "Bericht:\\n```json\\n" + json.dumps(report) + "\\n```"}))
    """)


def finding(**over):
    f = copy.deepcopy(EXAMPLE["befunde"][0])
    f.update(over)
    return f


def report(pid, *findings):
    return {"persona": pid, "geprueft": ["steuern"], "befunde": list(findings)}


class GuideTest(unittest.TestCase):
    TEXT = (DIR / "pruefanleitung.md").read_text(encoding="utf-8")

    def test_issue_386_ak1_guide_names_what_is_checked(self):
        # #386/AK1: every area of the issue in the guide, the same areas as in the schema
        for words in ("Verlauf des Vermögens", "Steuern", "AHV", "PK-Leistungen", "Warnungen", "Monte Carlo",
                      "Entnahmestrategien", "describe", "ein Jahr später pensioniert"):
            self.assertIn(words, self.TEXT)
        checked = self.TEXT.split("## Was geprüft wird")[1].split("\n## ")[0]
        areas = set(re.findall(r"^\| `([a-z-]+)` \|", checked, re.M))
        self.assertEqual(areas, set(SCHEMA["properties"]["geprueft"]["items"]["enum"]))

    def test_issue_386_ak1_guide_requires_finding_fields_and_ratings(self):
        for field in ("`persona`", "`stelle`", "`beobachtet`", "`erwartet`", "`begruendung`", "`einstufung`"):
            self.assertIn(field, self.TEXT)
        for rating in durchsicht.RATINGS:
            self.assertIn(f"`{rating}`", self.TEXT)
        self.assertIn("Ohne konkreten Wert kein Befund", self.TEXT)
        self.assertIn("## Bekannte Fehlalarme", self.TEXT)
        self.assertIn("Warum verworfen", self.TEXT.split("## Bekannte Fehlalarme")[1])


class SchemaTest(unittest.TestCase):
    def test_issue_386_ak2_example_is_valid(self):
        self.assertEqual(durchsicht.check_report(EXAMPLE), [])
        self.assertEqual(durchsicht.check_report(report("p02-x")), [])  # no findings is a result

    def test_issue_386_ak2_finding_without_value_refused(self):
        without = finding()
        del without["beobachtet"]
        self.assertIn("bericht.befunde[0].beobachtet: fehlt", durchsicht.check_report(report("p01-x", without)))
        for vague in ("", "wirkt hoch"):
            errors = durchsicht.check_report(report("p01-x", finding(beobachtet=vague)))
            self.assertTrue(any(".beobachtet:" in e for e in errors), vague)

    def test_issue_386_ak2_rating_area_and_fields_checked(self):
        cases = {"einstufung": "schlimm", "bereich": "wetter", "schluessel": "Gross Geschrieben", "stelle": ""}
        for field, value in cases.items():
            errors = durchsicht.check_report(report("p01-x", finding(**{field: value})))
            self.assertTrue(any(f".{field}:" in e for e in errors), field)
        self.assertIn("bericht.extra: unbekanntes Feld", durchsicht.check_report({**EXAMPLE, "extra": 1}))
        self.assertIn("bericht.befunde: array erwartet", durchsicht.check_report({**EXAMPLE, "befunde": {}}))

    def test_issue_386_ak2_check_command(self):
        cmd = [sys.executable, str(DIR / "durchsicht.py"), "check"]
        self.assertEqual(subprocess.run(cmd + [str(DIR / "beispiel-bericht.json")], capture_output=True).returncode, 0)
        with tempfile.TemporaryDirectory() as tmp:
            bad = pathlib.Path(tmp) / "b.json"
            bad.write_text(json.dumps(report("p01-x", finding(beobachtet="hoch"))), encoding="utf-8")
            proc = subprocess.run(cmd + [str(bad)], capture_output=True, text=True)
        self.assertEqual(proc.returncode, 1)
        self.assertIn("beobachtet", proc.stdout)


class RunTest(unittest.TestCase):
    def run_script(self, tmp, *names):
        fake = tmp / "claude"
        fake.write_text(FAKE_CLAUDE, encoding="utf-8")
        fake.chmod(0o755)
        (tmp / "log").mkdir()
        env = {**os.environ, "KI_CLAUDE": str(fake), "FAKE_LOG": str(tmp / "log")}
        out = tmp / "lauf"
        proc = subprocess.run([str(DIR / "run.sh"), "-j", "2", "--ziel", str(out), *names],
                              env=env, capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        return out, tmp / "log"

    def test_issue_386_ak3_report_cost_and_duration_per_persona(self):
        with tempfile.TemporaryDirectory() as t:
            out, _ = self.run_script(pathlib.Path(t), "p01", "p07-ehepaar-notverkauf-vd")
            ids = ["p01-ledig-miete-zh", "p07-ehepaar-notverkauf-vd"]
            for pid in ids:
                rep = json.loads((out / f"{pid}.json").read_text(encoding="utf-8"))
                self.assertEqual(rep["persona"], pid)
                run = json.loads((out / f"{pid}.lauf.json").read_text(encoding="utf-8"))
                self.assertEqual((run["kosten_usd"], run["dauer_s"], run["gueltig"]), (0.42, 12.3, True))
            self.assertEqual(sorted(p.name for p in out.glob("p*.json")),
                             sorted([f"{i}.json" for i in ids] + [f"{i}.lauf.json" for i in ids]))

    def test_issue_386_ak3_all_personas_without_names_and_options(self):
        self.assertEqual(durchsicht.resolve([]), [e["id"] for e in personas.load_table()["personas"]])
        self.assertEqual(durchsicht.resolve(["p03"]), ["p03-konkubinat-miete-frueh-kapital-lu"])
        with self.assertRaises(SystemExit):
            durchsicht.resolve(["p99"])
        proc = subprocess.run([str(DIR / "run.sh"), "--help"], capture_output=True, text=True)
        for option in ("--parallel", "--modell", "--budget", "--ziel", "--trocken"):
            self.assertIn(option, proc.stdout)
        self.assertEqual(durchsicht.TARGET, personas.ROOT / "local" / "ki-durchsicht")

    def test_issue_386_ak3_unreadable_answer_marked_invalid(self):
        with tempfile.TemporaryDirectory() as t:
            tmp = pathlib.Path(t)
            fake = tmp / "claude"
            fake.write_text("#!/bin/sh\necho '{\"result\": \"keine Antwort\", \"total_cost_usd\": 0.1}'\n")
            fake.chmod(0o755)
            durchsicht.prepare(tmp, "vivaplan")
            opts = {"claude": str(fake), "model": "sonnet", "budget": "1", "schema_text": "{}"}
            info = durchsicht.run_one("p01-ledig-miete-zh", tmp, opts)
        self.assertFalse(info["gueltig"])
        self.assertIn("kein JSON", info["fehler"][0])

    def test_issue_386_ak3_schema_for_cli_without_meta_schema(self):
        # #386/AK3: `claude --json-schema` refused the draft 2020-12 meta schema; the rest of the schema goes unchanged
        with tempfile.TemporaryDirectory() as t:
            _, log = self.run_script(pathlib.Path(t), "p01")
            args = json.loads((log / "p01-ledig-miete-zh.args.json").read_text(encoding="utf-8"))["args"]
        passed = json.loads(args[args.index("--json-schema") + 1])
        self.assertNotIn("$schema", passed)
        self.assertIn("$schema", SCHEMA)
        self.assertEqual(passed, {k: v for k, v in SCHEMA.items() if k != "$schema"})

    def test_issue_386_ak4_session_reaches_only_read_only_mcp(self):
        with tempfile.TemporaryDirectory() as t:
            out, log = self.run_script(pathlib.Path(t), "p02")
            call = json.loads((log / "p02-ehepaar-eigenheim-kinder-be.args.json").read_text(encoding="utf-8"))
            args = call["args"]
            config = json.loads((out / "mcp.json").read_text(encoding="utf-8"))
            copy_dir = (out / "personas").resolve()
            self.assertEqual(sorted(p.name for p in copy_dir.iterdir()), sorted(p.name for p in personas.OUT.iterdir()))
            cwd = pathlib.Path(call["cwd"]).resolve()
        # #386/AK4: the only server is vivaplan mcp --read-only with the copy as the only released folder
        self.assertEqual(list(config["mcpServers"]), ["vivaplan"])
        server_args = config["mcpServers"]["vivaplan"]["args"]
        self.assertEqual(server_args[:2], ["mcp", "--read-only"])
        self.assertEqual([server_args[i + 1] for i, a in enumerate(server_args) if a == "--allow-dir"], [str(copy_dir)])
        # no built-in tools, Bash/Edit/Write refused, only the MCP tools allowed, no other MCP server
        self.assertEqual(args[args.index("--tools") + 1], "")
        refused = args[args.index("--disallowedTools") + 1:args.index("--strict-mcp-config")]
        for tool in ("Bash", "Edit", "Write"):
            self.assertIn(tool, refused)
        self.assertEqual(args[args.index("--mcp-config") + 1], str(out / "mcp.json"))
        self.assertEqual(args[args.index("--allowedTools") + 1], "mcp__vivaplan")
        self.assertEqual(args[args.index("--permission-mode") + 1], "dontAsk")
        self.assertEqual(args[args.index("--model") + 1], "sonnet")
        self.assertIn(str(copy_dir / "p02-ehepaar-eigenheim-kinder-be.vplan"), args[-1])
        self.assertFalse(cwd.is_relative_to(personas.ROOT.resolve()), "no CLAUDE.md of the project")

    def test_issue_386_ak4_config_function(self):
        cfg = durchsicht.mcp_config("/bin/vivaplan", "/x/personas", beta_token="t")
        self.assertEqual(cfg["mcpServers"]["vivaplan"]["args"],
                         ["mcp", "--read-only", "--allow-dir", "/x/personas", "--beta-token=t"])
        args = durchsicht.claude_args("/x/mcp.json", "opus", "3", "{}")
        self.assertNotIn("--dangerously-skip-permissions", args)
        self.assertNotIn("bypassPermissions", args)


class SummaryTest(unittest.TestCase):
    def write(self, folder, name, data):
        (folder / name).write_text(json.dumps(data, ensure_ascii=False), encoding="utf-8")

    def make_folder(self, folder):
        tax = dict(schluessel="steuer-zu-hoch", bereich="steuern")
        self.write(folder, "p01-a.json", report("p01-a", finding(**tax, einstufung="fraglich"),
                                                finding(schluessel="label-unklar", bereich="erklaerung",
                                                        einstufung="Darstellung")))
        self.write(folder, "p02-b.json", report("p02-b", finding(**tax, einstufung="Fehler wahrscheinlich",
                                                                 stelle="2040", beobachtet="CHF 1 | 2")))
        self.write(folder, "p03-c.json", report("p03-c", finding(beobachtet="hoch")))
        self.write(folder, "p01-a.lauf.json", {"persona": "p01-a", "modell": "sonnet", "kosten_usd": 0.5,
                                               "dauer_s": 30, "gueltig": True, "fehler": []})

    def test_issue_386_ak5_summary_merges_orders_and_has_decision_column(self):
        with tempfile.TemporaryDirectory() as t:
            folder = pathlib.Path(t)
            self.make_folder(folder)
            proc = subprocess.run([str(DIR / "summary.sh"), str(folder)], capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            text = (folder / "zusammenfassung.md").read_text(encoding="utf-8")
        # same finding of p01 and p02 is one row, rated by the more severe rating
        rows = [line for line in text.splitlines() if line.startswith("| ") and line[2].isdigit()]
        self.assertEqual(len(rows), 2)
        self.assertIn("`steuer-zu-hoch`", rows[0])
        self.assertIn("p01-a, p02-b", rows[0])
        self.assertIn("CHF 1 \\| 2", rows[0])
        self.assertTrue(rows[0].endswith("|  |"), "empty column «Entscheid»")
        # ordered by rating
        sections = [text.index(f"## {r}") for r in durchsicht.RATINGS]
        self.assertEqual(sections, sorted(sections))
        self.assertLess(text.index("steuer-zu-hoch"), text.index("## fraglich"))
        self.assertGreater(text.index("label-unklar"), text.index("## Darstellung"))
        self.assertIn("| Entscheid |", text)
        self.assertIn("Issue / richtig / verwerfen", text)
        # invalid report named, not merged; costs of the runs listed
        self.assertIn("`p03-c.json`", text.split("## Ungültige Berichte")[1])
        self.assertIn("Kosten: USD 0.50", text)
        self.assertIn("| p01-a | sonnet | 30 | 0.50 | ja |", text)


class DocsTest(unittest.TestCase):
    TEXT = (personas.ROOT / "docs" / "TESTS.md").read_text(encoding="utf-8")

    def test_issue_387_ak5_tests_md_describes_procedure_timing_and_costs(self):
        # #387/AK5: procedure, when it runs (not per commit/push) and costs per run in docs/TESTS.md
        section = self.TEXT.split("### Ablauf der KI-Durchsicht")[1].split("\n## ")[0]
        for words in ("vor jeder Version", "Änderungen am Rechenkern", "nicht bei jedem Commit oder Push",
                      "run.sh", "summary.sh", "Bekannte Fehlalarme", "`found: test`", "Regressionstest", "#295",
                      "**Kosten pro Lauf:**", "USD"):
            self.assertIn(words, section)

    def test_issue_387_ak2_guide_lists_rejected_and_correct_findings(self):
        # #387/AK2: the false-alarm table takes rejected and correct findings, each with a reason
        guide = (DIR / "pruefanleitung.md").read_text(encoding="utf-8")
        alarms = guide.split("## Bekannte Fehlalarme")[1]
        self.assertIn("verworfen oder als richtig erklärt", alarms)
        rows = re.findall(r"^\| `([a-z0-9-]+)` \| (.+?) \| (.+?) \|$", alarms, re.M)
        self.assertTrue(rows)
        for key, _, reason in rows:
            self.assertTrue(reason.strip(), f"no reason for {key}")


if __name__ == "__main__":
    unittest.main()
