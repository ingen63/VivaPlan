"""Tests for tools/web_offline.py (#502). Usage: python3 -m unittest discover -s tools -p 'test_web_offline.py'"""

import json
import pathlib
import re
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import web_offline  # noqa: E402

WWW = pathlib.Path(__file__).resolve().parent.parent / "crates/web/www"


class WebOfflineTest(unittest.TestCase):
    def build(self, **files):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        folder = pathlib.Path(tmp.name)
        (folder / "i18n").mkdir()
        content = {"index.html": f"<head>{web_offline.META}</head>", "sw.js": (WWW / "sw.js").read_text(encoding="utf-8"), "i18n/de.json": "{}"}
        for name, text in {**content, **files}.items():
            (folder / name).write_text(text, encoding="utf-8")
        return folder, web_offline.seal(folder)

    def test_issue_502_ak4_every_file_is_listed_with_its_checksum(self):
        folder, version = self.build()
        listed = json.loads(re.search(r"const BUILD = (\{.*?\n\});", (folder / "sw.js").read_text(encoding="utf-8"), re.S)[1])
        self.assertEqual(listed["version"], version)
        self.assertEqual(sorted(listed["files"]), ["i18n/de.json", "index.html"])
        for name, digest in listed["files"].items():
            self.assertEqual(digest, web_offline.sha256((folder / name).read_bytes()))
        self.assertIn(f'content="{version}"', (folder / "index.html").read_text(encoding="utf-8"))

    def test_issue_502_ak4_same_files_same_version_any_change_another(self):
        version = self.build()[1]
        self.assertEqual(self.build()[1], version)
        self.assertNotEqual(self.build(**{"i18n/de.json": "{ }"})[1], version)
        self.assertNotEqual(self.build(**{"sw.js": f"{web_offline.BUILD}\n//"})[1], version)
        self.assertNotEqual(self.build(**{"new.js": ""})[1], version)

    def test_issue_502_a_folder_is_sealed_only_once(self):
        with self.assertRaises(SystemExit):
            web_offline.seal(self.build()[0])


if __name__ == "__main__":
    unittest.main()
