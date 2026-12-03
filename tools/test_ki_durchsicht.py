"""Tests of the personas of the AI review (#385, part of #295): files, generator, coverage, validate and run."""

import ast
import copy
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "ki-durchsicht"))
import personas  # noqa: E402

DIR = personas.OUT


def vivaplan():
    """The vivaplan binary; builds the debug binary when there is none."""
    builds = [personas.ROOT / "target/release/vivaplan", personas.ROOT / "target/debug/vivaplan"]
    if not any(p.is_file() for p in builds):
        subprocess.run(["cargo", "build", "-q", "-p", "vivaplan-cli"], cwd=personas.ROOT, check=True)
    return personas.binary()


def checked_in():
    table = personas.load_table()
    return [(json.loads((DIR / f"{e['id']}.vplan").read_text(encoding="utf-8")), e) for e in table["personas"]]


class FilesTest(unittest.TestCase):
    def test_issue_385_ak1_twelve_personas_with_description(self):
        table = personas.load_table()
        ids = [e["id"] for e in table["personas"]]
        self.assertEqual(len(ids), 12)
        files = sorted(p.name for p in DIR.iterdir())
        self.assertEqual(files, sorted([f"{i}.vplan" for i in ids] + [f"{i}.md" for i in ids]))
        for i in ids:
            text = (DIR / f"{i}.md").read_text(encoding="utf-8")
            for heading in ("## Lebenslage", "## Was man erwartet", "## Merkmale"):
                self.assertIn(heading, text, i)
            self.assertIn("erfunden", text, i)

    def test_issue_385_ak1_invented_names_only(self):
        # #385/AK1: persons carry neutral invented names only
        for plan, entry in checked_in():
            for p in plan["household"]["persons"]:
                self.assertRegex(p["name"], r"^Person [A-Z]$", entry["id"])
            self.assertEqual(plan["project"]["name"], entry["title"])


class GeneratorTest(unittest.TestCase):
    def test_issue_385_ak2_rerun_gives_same_files(self):
        exe = vivaplan()
        with tempfile.TemporaryDirectory() as tmp:
            personas.generate(tmp, exe)
            for f in sorted(DIR.iterdir()):
                self.assertEqual((pathlib.Path(tmp) / f.name).read_bytes(), f.read_bytes(),
                                 f"{f.name} differs: run python3 tools/ki-durchsicht/personas.py")
            self.assertEqual(len(list(pathlib.Path(tmp).iterdir())), len(list(DIR.iterdir())))

    def test_issue_385_ak2_based_on_new_plan_via_set(self):
        self.assertEqual(personas.BASE.name, "new.vplan")
        source = (HERE / "ki-durchsicht" / "personas.py").read_text(encoding="utf-8")
        self.assertIn('"set"', source)

    def test_issue_385_ak2_standard_library_only(self):
        tree = ast.parse((HERE / "ki-durchsicht" / "personas.py").read_text(encoding="utf-8"))
        modules = {a.name.split(".")[0] for n in ast.walk(tree) if isinstance(n, ast.Import) for a in n.names}
        modules |= {n.module.split(".")[0] for n in ast.walk(tree) if isinstance(n, ast.ImportFrom)}
        self.assertEqual(modules - set(sys.stdlib_module_names), set())

    def test_issue_385_ak2_removes_personas_no_longer_in_table(self):
        exe = vivaplan()
        table = personas.load_table()
        table["personas"] = table["personas"][:1]
        with tempfile.TemporaryDirectory() as tmp:
            (pathlib.Path(tmp) / "old.vplan").write_text("{}")
            personas.generate(tmp, exe, table)
            self.assertEqual(sorted(p.stem for p in pathlib.Path(tmp).iterdir()), [table["personas"][0]["id"]] * 2)


class CoverageTest(unittest.TestCase):
    def test_issue_385_ak3_all_features_covered(self):
        self.assertEqual(personas.missing(checked_in()), [])

    def test_issue_385_ak3_names_missing_feature(self):
        rest = [(p, e) for p, e in checked_in() if "Konkubinat" not in personas.features(p, e)]
        self.assertEqual(personas.missing(rest), ["Konkubinat"])

    def test_issue_385_ak3_names_missing_declared_feature_and_cantons(self):
        rest = [(p, e) for p, e in checked_in()
                if "Notverkauf" not in e.get("tags", []) and personas.canton(p) not in ("GE", "VD", "TI", "VS", "GR")]
        gaps = personas.missing(rest)
        self.assertIn("Notverkauf", gaps)
        self.assertTrue(any(g.startswith("mindestens 8 Kantone") for g in gaps), gaps)

    def test_issue_385_ak3_features_follow_the_plan(self):
        plan, entry = checked_in()[0]
        plan = copy.deepcopy(plan)
        plan["household"]["married"] = True
        plan["pension"]["pk"]["lumpsum"] = 0.5
        plan["milestones"][1]["years"] = 60
        found = personas.features(plan, dict(entry, children=1))
        self.assertTrue({"verheiratet", "gemischter Bezug", "Pensionierung früh", "mit Kindern"} <= found, found)


class RunTest(unittest.TestCase):
    def test_issue_385_ak4_validate_without_errors_and_run(self):
        exe = vivaplan()
        for plan, entry in checked_in():
            path = DIR / f"{entry['id']}.vplan"
            proc = subprocess.run([exe, "validate", str(path), "--json"], capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0, f"{entry['id']}: {proc.stdout}{proc.stderr}")
            check = json.loads(proc.stdout)
            self.assertTrue(check["valid"], entry["id"])
            self.assertEqual([i for i in check["issues"] if i["severity"] == "error"], [], entry["id"])
            proc = subprocess.run([exe, "run", str(path), "--json"], capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0, f"{entry['id']}: {proc.stderr}")
            result = json.loads(proc.stdout)
            self.assertIsNone(result["error"], entry["id"])
            single = result["single"]
            if "Notverkauf" in entry.get("tags", []):
                self.assertGreaterEqual(single["emergencySales"], 1, entry["id"])
            if "knappes Budget" in entry.get("tags", []):
                self.assertIsNotNone(single["depleted"], entry["id"])


class ExtensionTest(unittest.TestCase):
    def test_issue_385_ak5_new_row_gives_new_persona(self):
        exe = vivaplan()
        table = personas.load_table()
        row = copy.deepcopy(table["personas"][0])
        row["id"] = "p13-test"
        row["set"]["taxes.location"] = {"canton": "NE", "municipality": 6458, "church": "none"}
        table["personas"] = [table["personas"][0], row]
        with tempfile.TemporaryDirectory() as tmp:
            personas.generate(tmp, exe, table)
            plan = json.loads((pathlib.Path(tmp) / "p13-test.vplan").read_text(encoding="utf-8"))
            self.assertEqual(personas.canton(plan), "NE")
            self.assertTrue((pathlib.Path(tmp) / "p13-test.md").is_file())


if __name__ == "__main__":
    unittest.main()
