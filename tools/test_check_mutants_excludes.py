"""Tests for tools/check_mutants_excludes.py (#421).

Usage: python3 -m unittest discover -s tools -p 'test_check_mutants_excludes.py'
"""
import contextlib
import io
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_mutants_excludes as check  # noqa: E402

CONFIG = r'''
exclude_re = [
    # moved: the function is now in optimize/search.rs
    "optimize\\.rs:\\d+:16: replace > with >= in search",
    "optimize/search\\.rs:\\d+:16: replace > with >= in search",
    "sim/mortgage\\.rs:\\d+:(30|49): replace < with <= in Run<'a>::renewal_obstacle",
]
'''

NAMES = """crates/engine/src/optimize/search.rs:123:16: replace > with >= in search
crates/engine/src/sim/mortgage.rs:242:30: replace < with <= in Run<'a>::renewal_obstacle
crates/engine/src/sim/mortgage.rs:252:49: replace < with <= in Run<'a>::renewal_obstacle
"""


class CheckMutantsExcludes(unittest.TestCase):
    def run_check(self, config: str, names: str) -> tuple[int, str]:
        with tempfile.TemporaryDirectory() as d:
            c, n = Path(d) / "mutants.toml", Path(d) / "list.txt"
            c.write_text(config, encoding="utf-8")
            n.write_text(names, encoding="utf-8")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = check.main(["--config", str(c), "--list", str(n)])
        return code, out.getvalue()

    def test_issue_421_ak3_reports_an_entry_that_matches_nothing(self):
        code, out = self.run_check(CONFIG, NAMES)
        self.assertEqual(code, 1)
        self.assertIn("1 von 3", out)
        self.assertIn(r"optimize\.rs:\d+:16: replace > with >= in search", out)
        self.assertNotIn("optimize/search", out)

    def test_issue_421_ak3_passes_when_every_entry_matches(self):
        config = CONFIG.replace('    "optimize\\\\.rs:\\\\d+:16: replace > with >= in search",\n', "")
        code, out = self.run_check(config, NAMES)
        self.assertEqual(code, 0, out)
        self.assertIn("alle 2", out)

    def test_issue_421_ak3_search_not_full_match(self):
        # cargo mutants searches the name: an entry without the path prefix crates/... matches
        self.assertEqual(check.unmatched([r"search\.rs:\d+:16"], NAMES.splitlines()), [])

    def test_issue_421_ak3_no_entries_no_findings(self):
        self.assertEqual(check.unmatched([], NAMES.splitlines()), [])

    def test_issue_421_lists_the_mutants_without_colors(self):
        # CI sets CARGO_TERM_COLOR=always; colored names matched no entry (run 47819542960)
        calls = []

        def run(args, **kwargs):
            calls.append(args)
            return subprocess.CompletedProcess(args, 0, stdout=NAMES, stderr="")

        with mock.patch.object(check.shutil, "which", return_value="/bin/cargo-mutants"), \
                mock.patch.object(check.subprocess, "run", run):
            self.assertEqual(check.list_mutants(), NAMES.splitlines())
        self.assertEqual(calls[0][-2:], ["--colors", "never"])


if __name__ == "__main__":
    unittest.main()
