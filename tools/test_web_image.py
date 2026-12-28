"""Tests for tools/web_image.py and the files of the container (#501). The running container is checked by
e2e/web-image.container.js.

Usage: python3 -m unittest discover -s tools -p 'test_web_image.py'
"""

import os
import pathlib
import re
import sys
import tarfile
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import web_image  # noqa: E402

ROOT = web_image.ROOT


def read(path):
    return (ROOT / path).read_text(encoding="utf-8")


class WebImageTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = pathlib.Path(tmp.name)
        self.web = self.tmp / "web"
        (self.web / "i18n").mkdir(parents=True)
        (self.web / "index.html").write_text("page", encoding="utf-8")
        (self.web / "i18n/de.json").write_text("{}", encoding="utf-8")

    def test_issue_501_ak1_compose_names_the_version_of_the_workspace(self):
        self.assertIsNone(web_image.mismatch(web_image.version(), web_image.compose_image(read("crates/web/container/compose.yaml"))))

    def test_issue_501_ak3_header_and_page_have_the_same_policy(self):
        page = re.search(r'^csp="(.*)"$', read("tools/build-web.sh"), re.M)[1]
        header = re.search(r'Content-Security-Policy "(.*)" always;', read("crates/web/container/nginx.conf"))[1]
        self.assertEqual(header, f"{page}; frame-ancestors 'none'")
        self.assertNotRegex(header, r"https?:|\*")

    def test_issue_501_ak3_same_size_but_new_commit_gives_another_time(self):
        for when in (1_800_000_000, 1_800_000_060):
            web_image.stamp(self.web, when)
            for path in [self.web, *self.web.rglob("*")]:
                self.assertEqual(path.stat().st_mtime, when)
        self.assertEqual((self.web / "index.html").stat().st_mode & 0o777, 0o644)

    def test_issue_501_ak4_latest_never_points_to_a_prerelease(self):
        self.assertEqual(web_image.tags("1.1.0"), [f"{web_image.IMAGE}:1.1.0", f"{web_image.IMAGE}:latest"])
        self.assertEqual(web_image.tags("1.1.0-beta.1"), [f"{web_image.IMAGE}:1.1.0-beta.1"])

    def test_issue_501_ak4_tag_cargo_and_compose_must_name_the_same_version(self):
        image = f"{web_image.IMAGE}:1.1.0"
        self.assertIsNone(web_image.mismatch("1.1.0", image, "v1.1.0"))
        self.assertIn("v1.2.0", web_image.mismatch("1.1.0", image, "v1.2.0"))
        self.assertIn("compose.yaml", web_image.mismatch("1.1.0", f"{web_image.IMAGE}:1.0.0"))
        self.assertIn("compose.yaml", web_image.mismatch("1.1.0", f"{web_image.IMAGE}:latest"))

    def test_issue_501_ak4_archive_has_the_same_files_and_is_reproducible(self):
        for name in ("a", "b"):
            web_image.archive(self.web, self.tmp / name, "vivaplan-web-1.1.0", 1_800_000_000)
            os.utime(self.web / "index.html", (1, 1))
        self.assertEqual((self.tmp / "a").read_bytes(), (self.tmp / "b").read_bytes())
        with tarfile.open(self.tmp / "a") as tar:
            files = {m.name: tar.extractfile(m).read() for m in tar if m.isfile()}
        self.assertEqual(files, {"vivaplan-web-1.1.0/index.html": b"page", "vivaplan-web-1.1.0/i18n/de.json": b"{}"})

    def test_issue_501_ak4_sbom_lists_every_crate_once(self):
        tree = "vivaplan-web v1.1.0 (/x)|\nserde v1.0.1|MIT OR Apache-2.0\nserde v1.0.1|MIT OR Apache-2.0 (*)\nserde_derive v1.0.1 (proc-macro)|MIT\n"
        doc = web_image.sbom(web_image.parse_tree(tree), "1.1.0", 0, "abc")
        self.assertEqual([(p["name"], p["versionInfo"], p["licenseDeclared"]) for p in doc["packages"]],
                         [("vivaplan-web-files", "1.1.0", "GPL-3.0-only"), ("serde", "1.0.1", "MIT OR Apache-2.0"), ("serde_derive", "1.0.1", "MIT")])
        ids = {p["SPDXID"] for p in doc["packages"]} | {"SPDXRef-DOCUMENT"}
        self.assertEqual(len(ids), 4)
        for r in doc["relationships"]:
            self.assertLessEqual({r["spdxElementId"], r["relatedSpdxElement"]}, ids)

    def test_issue_501_ak5_base_images_have_version_and_digest(self):
        bases = re.findall(r"^FROM (\S+)", read("crates/web/container/Dockerfile"), re.M)
        self.assertTrue(bases)
        for base in bases:
            self.assertRegex(base, r":\d+\.\d+\.\d+[\w.-]*@sha256:[0-9a-f]{64}$")

    def test_issue_501_ak4_ak5_images_and_new_actions_in_the_workflows_are_fixed(self):
        for name in ("web-image.yml", "pakete.yml", "deps.yml"):
            text = read(f".github/workflows/{name}")
            for action in re.findall(r"uses: *((?:docker|actions/attest)[\w./-]*@\S+)", text):
                self.assertRegex(action, r"@[0-9a-f]{40}$")
            for image in re.findall(r"(?:anchore|docker|moby|tonistiigi)/(?:grype|buildkit|binfmt)[\w-]*:\S+", text):
                self.assertRegex(image, r"@sha256:[0-9a-f]{64}$")


if __name__ == "__main__":
    unittest.main()
