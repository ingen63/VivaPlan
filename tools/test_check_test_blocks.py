"""Tests for tools/check_test_blocks.py (#316/AK5).

Run: python3 -m unittest discover -s tools -p 'test_check_test_blocks.py'
Each case writes files into a temporary folder and runs the check on it (option --root).
"""

import contextlib
import io
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import check_test_blocks  # noqa: E402


def block(lines, name="tests", indent=""):
    """An embedded test module of exactly `lines` lines."""
    body = "".join(f"{indent}    fn t{i}() {{}}\n" for i in range(lines - 3))
    return f"{indent}#[cfg(test)]\n{indent}mod {name} {{\n{body}{indent}}}\n"


def run(files, exceptions=None):
    with tempfile.TemporaryDirectory() as d:
        root = pathlib.Path(d)
        for rel, content in files.items():
            p = root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(content, encoding="utf-8")
        out = io.StringIO()
        with mock.patch.dict(check_test_blocks.EXCEPTIONS, exceptions or {}, clear=True):
            with contextlib.redirect_stdout(out):
                code = check_test_blocks.main(["--root", str(root)])
        return code, out.getvalue()


class CheckTestBlocks(unittest.TestCase):
    def test_issue_316_ak5_reports_long_embedded_block(self):
        code, out = run({"crates/engine/src/a.rs": "fn f() {}\n\n" + block(103)})
        self.assertEqual(code, 1)
        self.assertIn("crates/engine/src/a.rs:3: embedded test block with 103 lines", out)

    def test_issue_316_ak5_limit_is_100_lines(self):
        code, out = run({"crates/engine/src/a.rs": block(100) + block(101, "more")})
        self.assertEqual(code, 1)
        self.assertNotIn("a.rs:1:", out)
        self.assertIn("a.rs:101: embedded test block with 101 lines", out)

    def test_issue_316_ak5_counts_until_closing_brace_at_same_indentation(self):
        lines = list(check_test_blocks.test_blocks("x\n" + block(21, indent="    ") + "}\n"))
        self.assertEqual(lines, [(2, 21)])

    def test_issue_316_ak5_attributes_between_cfg_and_mod_and_other_names(self):
        text = "#[cfg(test)]\n#[allow(clippy::x)]\npub(crate) mod helpers {\n    fn a() {}\n}\n"
        self.assertEqual(list(check_test_blocks.test_blocks(text)), [(1, 5)])

    def test_issue_316_ak5_separate_test_file_is_not_a_block(self):
        files = {"crates/engine/src/a.rs": "#[cfg(test)]\nmod tests;\n", "crates/engine/src/a/tests.rs": "x\n" * 400}
        code, _ = run(files)
        self.assertEqual(code, 0)

    def test_issue_316_ak5_exception_allows_block(self):
        code, out = run({"crates/engine/src/a.rs": block(201)}, {"crates/engine/src/a.rs": 320})
        self.assertEqual(code, 0, out)

    def test_issue_316_ak5_stale_exception_is_reported(self):
        code, out = run({"crates/engine/src/a.rs": block(21)}, {"crates/engine/src/a.rs": 317})
        self.assertEqual(code, 1)
        self.assertIn("remove the exception (#317)", out)

    def test_issue_316_ak1_lines_count_code_and_tests_apart(self):
        with tempfile.TemporaryDirectory() as d:
            root = pathlib.Path(d)
            files = {
                "crates/engine/src/a.rs": "fn f() {}\n" + block(5),
                "crates/engine/src/b/tests.rs": "x\n" * 7,
                "crates/engine/tests/t.rs": "y\n" * 3,
            }
            for rel, content in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(content, encoding="utf-8")
            self.assertEqual(check_test_blocks.line_counts(root), [("engine", 1, 5, 7, 3)])

    def test_issue_316_ak5_repository_passes(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(check_test_blocks.main([]), 0, out.getvalue())


if __name__ == "__main__":
    unittest.main()
