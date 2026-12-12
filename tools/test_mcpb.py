"""#213: one-click package for Claude Desktop (tools/mcpb.py). Run: python3 -m unittest tools/test_mcpb.py

Builds the package with the starter and the command line of the debug build (built here if missing) and checks it like
the package build in pakete.yml does: manifest, unpacking, start of the starter and through it of `vivaplan mcp`
(#383: the folder target/debug stands for the app), tool list.
"""
import json
import stat
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mcpb  # noqa: E402

BINARY = mcpb.ROOT / "target" / "debug" / "vivaplan"
STARTER = mcpb.ROOT / "target" / "debug" / "vivaplan-mcpb"
APP = BINARY.parent  # #383: a folder with vivaplan stands for the app

def cli() -> Path:
    if not (BINARY.exists() and STARTER.exists()):
        subprocess.run(["cargo", "build", "-q", "-p", "vivaplan-cli", "-p", "vivaplan-mcpb"], cwd=mcpb.ROOT, check=True)
    return BINARY


class McpbTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cli()
        cls.package = mcpb.build(STARTER, BINARY, Path(cls.tmp.name))
        with zipfile.ZipFile(cls.package) as z:
            cls.names = set(z.namelist())
            cls.manifest = json.loads(z.read("manifest.json"))
            cls.entry_mode = z.getinfo(mcpb.ENTRY).external_attr >> 16

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_issue_213_ak1_package_has_valid_manifest_and_starts_vivaplan_mcp(self):
        # #213/AK1: name of the file per version and architecture, manifest without errors, server starts
        self.assertRegex(self.package.name, r"^VivaPlan_\d+\.\d+\.\d+.*_(aarch64|x86_64)\.mcpb$")
        self.assertEqual(mcpb.check_manifest(self.manifest, self.names), [])
        self.assertEqual(mcpb.check(self.package, APP), [])
        m = self.manifest
        self.assertEqual(m["version"], mcpb.app_version())
        self.assertEqual(m["server"]["mcp_config"]["command"], "${__dirname}/server/vivaplan-mcpb")
        self.assertEqual(m["server"]["mcp_config"]["args"][:2], ["--app-dir=${user_config.app_folder}", "mcp"])
        self.assertEqual(m["compatibility"]["platforms"], ["darwin"])
        self.assertTrue(stat.S_ISREG(self.entry_mode) and self.entry_mode & 0o111, oct(self.entry_mode))
        self.assertEqual(self.names, {"manifest.json", "icon.png", "server/vivaplan-mcpb"})

    def test_issue_383_ak1_package_holds_the_starter_not_the_engine(self):
        # #383/AK1: the package holds the starter instead of vivaplan, far smaller than the command line
        with zipfile.ZipFile(self.package) as z:
            self.assertEqual(z.read(mcpb.ENTRY), STARTER.read_bytes())
        self.assertLess(STARTER.stat().st_size, BINARY.stat().st_size / 3)
        self.assertIn("needs the app", self.manifest["long_description"])

    def test_issue_383_ak7_check_needs_an_app(self):
        # #383/AK7: without an app (bundle or folder with vivaplan) the check cannot run
        with tempfile.TemporaryDirectory() as tmp:
            errors = mcpb.check(self.package, Path(tmp))
        self.assertTrue(errors and "no VivaPlan app" in errors[0], errors)
        self.assertEqual(mcpb.app_program(APP), BINARY)

    def test_issue_383_ak7_check_reports_wrong_refusals(self):
        # #383/AK7: the check reports a server that does not refuse as expected (here: the app itself without starter);
        # with a data folder of its own, so that the contract numbers are not recorded in the app's real data folder
        with tempfile.TemporaryDirectory() as tmp, tempfile.TemporaryDirectory() as data:
            command = lambda **kw: [str(BINARY), "mcp", "--mcpb-api=1", "--read-only=false",  # noqa: E731
                                    "--data-dir", data]
            errors = mcpb.check_refusals(command, Path(tmp))
            self.assertEqual(json.loads((Path(data) / "mcpb.json").read_text())["mcpbApi"], 9999)
        self.assertEqual(len(errors), 2, errors)  # missing app and wrong folder; the contract numbers are refused
        self.assertTrue(any(e.startswith("app missing (AK4)") for e in errors), errors)
        self.assertTrue(any(e.startswith("wrong folder (AK5)") for e in errors), errors)

    def test_issue_383_ak6_check_reads_the_record(self):
        with tempfile.TemporaryDirectory() as tmp:
            data = Path(tmp)
            self.assertIn("not recorded", mcpb.check_record(data, "1.0.0")[0])
            (data / "mcpb.json").write_text(json.dumps({"mcpbApi": mcpb.MCPB_API, "version": "1.0.0"}))
            self.assertEqual(mcpb.check_record(data, "1.0.0"), [])
            self.assertIn("wrongly", mcpb.check_record(data, "2.0.0")[0])

    def test_issue_383_ak9_contract_of_the_package_is_recorded(self):
        # #383/AK9: arguments and fields of the package are those of tools/mcpb-contract/<mcpb_api>.json; a change
        # without a new number is reported (and stops the build)
        self.assertEqual(mcpb.check_contract(), [])
        c = mcpb.contract()
        self.assertEqual(c["mcpb_api"], mcpb.MCPB_API)
        self.assertIn(f"--mcpb-api={mcpb.MCPB_API}", c["args"])
        saved = (mcpb.ARGS, mcpb.USER_CONFIG, mcpb.MCPB_API)
        try:
            mcpb.ARGS = [*saved[0], "--new"]
            self.assertIn("contract changed", mcpb.check_contract()[0])
            mcpb.ARGS = saved[0]
            mcpb.USER_CONFIG = {**saved[1], "read_only": {**saved[1]["read_only"], "type": "string"}}
            self.assertIn("user_config", mcpb.check_contract()[0])
            with self.assertRaisesRegex(SystemExit, "raise mcpb_api"):
                mcpb.build(STARTER, BINARY, Path(self.tmp.name))
            mcpb.USER_CONFIG = saved[1]
            mcpb.MCPB_API = 999
            self.assertIn("missing; raise mcpb_api", mcpb.check_contract()[0])
        finally:
            mcpb.ARGS, mcpb.USER_CONFIG, mcpb.MCPB_API = saved

    def test_issue_383_ak5_manifest_asks_for_the_app_folder(self):
        # #383/AK5: optional folder without default, passed to the starter as --app-dir=…
        app = self.manifest["user_config"]["app_folder"]
        self.assertEqual((app["type"], app["required"]), ("directory", False))
        self.assertNotIn("default", app)
        self.assertEqual(app["title"], "VivaPlan app folder")
        config = self.manifest["user_config"]
        for c in ({k: v for k, v in config.items() if k != "app_folder"},
                  {**config, "app_folder": {**app, "required": True}},
                  {**config, "app_folder": {**app, "default": "/Applications"}}):
            errors = mcpb.check_manifest({**self.manifest, "user_config": c}, self.names)
            self.assertTrue(any("user_config.app_folder" in e for e in errors), errors)

    def test_issue_213_ak1_tool_list_matches_the_server(self):
        # the tool list of the manifest is the server's (crates/cli/tests/mcp-tools.json), each with a short text
        tools = json.loads((mcpb.ROOT / "crates" / "cli" / "tests" / "mcp-tools.json").read_text())
        self.assertEqual([t["name"] for t in self.manifest["tools"]], [t["name"] for t in tools])
        for t in self.manifest["tools"]:
            self.assertTrue(t["description"].endswith((".", "!", "?")), t)
            self.assertNotIn("\n", t["description"])

    def test_issue_213_ak1_check_reports_broken_manifests(self):
        good = self.manifest
        cases = {
            "field version missing": {k: v for k, v in good.items() if k != "version"},
            "is not semantic versioning": {**good, "version": "1.0"},
            "does not start the entry point": {**good, "server": {**good["server"], "mcp_config": {"command": "vivaplan", "args": ["mcp"]}}},
            "mcp_config.args": {**good, "server": {**good["server"], "mcp_config": {**good["server"]["mcp_config"], "args": ["mcp"]}}},
            "is not in the package": {**good, "server": {**good["server"], "entry_point": "server/other"}},
            "instead of 'binary'": {**good, "server": {**good["server"], "type": "node"}},
            "only lower case": {**good, "name": "VivaPlan"},
            "platforms": {**good, "compatibility": {}},
        }
        for want, m in cases.items():
            with self.subTest(want):
                errors = mcpb.check_manifest(m, self.names)
                self.assertTrue(any(want in e for e in errors), errors)

    def test_issue_213_ak1_check_rejects_package_without_executable_or_manifest(self):
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad.mcpb"
            with zipfile.ZipFile(bad, "w") as z:
                z.writestr("readme.txt", "x")
            self.assertEqual(mcpb.check(bad, APP), ["manifest.json missing at the root of the package"])
            # entry point without execute permission and not a program: both are reported
            with zipfile.ZipFile(bad, "w") as z:
                z.writestr("manifest.json", json.dumps(self.manifest))
                z.writestr("icon.png", b"")
                info = zipfile.ZipInfo(mcpb.ENTRY)
                info.create_system = 3
                info.external_attr = (stat.S_IFREG | 0o644) << 16
                z.writestr(info, b"not a program")
            errors = mcpb.check(bad, APP)
            self.assertTrue(any("not executable" in e for e in errors), errors)
            self.assertTrue(any("server does not start" in e for e in errors), errors)

    def test_issue_213_ak1_every_version_builds_and_uploads_the_package_for_macos(self):
        # the package build (pakete.yml) builds the package before the bundle (#384), checks it and uploads it
        flow = (mcpb.ROOT / ".github" / "workflows" / "pakete.yml").read_text()
        build = flow[flow.index("name: npx tauri build"):]
        build = build[: build.index("- name:", 1)]
        self.assertIn('if [ "${{ matrix.name }}" = macos ]; then', build)
        self.assertIn("cargo build --release -p vivaplan-cli -p vivaplan-mcpb", build)
        self.assertIn("tools/mcpb.py build --starter target/release/vivaplan-mcpb", build)
        self.assertIn("--binary target/release/vivaplan --out target/release/bundle/mcpb", build)
        step = flow[flow.index("name: Ein-Klick-Paket für Claude Desktop"):]
        step = step[: step.index("- name:", 1)]
        self.assertIn("if: matrix.name == 'macos'", step)
        self.assertIn('tools/mcpb.py check "$mcpb" --app "$app"', step)
        self.assertIn("target/release/bundle/mcpb/*.mcpb", flow[flow.index("upload-artifact"):])

    def test_issue_384_ak1_the_bundle_contains_the_package(self):
        # #384/AK1: the package goes into the macOS bundle as a resource, and the check demands the same file there
        flow = (mcpb.ROOT / ".github" / "workflows" / "pakete.yml").read_text()
        build = flow[flow.index("name: npx tauri build"):]
        build = build[: build.index("- name:", 1)]
        self.assertIn('\\"resources\\":{\\"../../$pkg\\":\\"VivaPlan.mcpb\\"}', build)
        self.assertIn('"${mcpb[@]}"', build)
        app_rs = (mcpb.ROOT / "crates" / "app" / "src" / "mcpb.rs").read_text()
        self.assertIn('pub const RESOURCE: &str = "VivaPlan.mcpb";', app_rs)
        step = flow[flow.index("name: Ein-Klick-Paket für Claude Desktop"):]
        step = step[: step.index("- name:", 1)]
        self.assertIn('cmp "$mcpb" "$app/Contents/Resources/VivaPlan.mcpb"', step)

    def test_issue_263_ak1_ak5_manifest_asks_for_plan_folder_and_read_only(self):
        # #263/AK1: one folder, required, passed as --allow-dir; AK5: switch «read only», default off, as --read-only=…
        config = self.manifest["user_config"]
        self.assertEqual(config["plan_folder"]["type"], "directory")
        self.assertIs(config["plan_folder"]["required"], True)
        self.assertNotIn("multiple", config["plan_folder"])
        self.assertEqual(config["read_only"]["type"], "boolean")
        self.assertIs(config["read_only"]["default"], False)
        args = self.manifest["server"]["mcp_config"]["args"]
        version = self.manifest["version"]
        self.assertEqual(args, ["--app-dir=${user_config.app_folder}", "mcp", "--allow-dir", "${user_config.plan_folder}",
                                "--read-only=${user_config.read_only}",
                                "--mcpb-api=2", f"--mcpb-version={version}"])
        self.assertEqual(mcpb.with_config(args, {"plan_folder": Path("/a b"), "read_only": True, "app_folder": ""}),
                         ["--app-dir=", "mcp", "--allow-dir", "/a b", "--read-only=true",
                          "--mcpb-api=2", f"--mcpb-version={version}"])
        self.assertEqual(mcpb.with_config(args, {"plan_folder": "/a", "read_only": False})[4], "--read-only=false")
        self.assertIn("plan folder", self.manifest["long_description"])

    def test_issue_346_ak5_read_only_switch_says_what_it_does(self):
        # #346/AK5: the description names what the AI can do and that it cannot save; it promises no fewer prompts,
        # because Claude Desktop asks once per tool regardless of the hints (#346/AK7)
        text = self.manifest["user_config"]["read_only"]["description"]
        for part in ("open, change and compute", "not save", "When off", "also save"):
            self.assertIn(part, text)
        self.assertNotIn("prompt", text)

    def test_issue_345_ak1_plan_folder_has_no_default_with_placeholder(self):
        # #345/AK1: no default for the plan folder (Claude Desktop stored ${DOCUMENTS} literally); chosen at installation
        folder = self.manifest["user_config"]["plan_folder"]
        self.assertNotIn("default", folder)
        self.assertIs(folder["required"], True)
        self.assertNotIn("${", json.dumps(self.manifest["user_config"]))

    def test_issue_263_ak1_check_reports_missing_plan_folder_or_switch(self):
        good = self.manifest
        config = good["user_config"]
        cases = {
            "plan_folder": {**config, "plan_folder": {**config["plan_folder"], "required": False}},
            "plan_folder ": {**config, "plan_folder": {**config["plan_folder"], "multiple": True}},
            "plan_folder  ": {k: v for k, v in config.items() if k != "plan_folder"},
            "read_only": {**config, "read_only": {**config["read_only"], "default": True}},
            "no default": {**config, "plan_folder": {**config["plan_folder"], "default": "${DOCUMENTS}"}},
            "without title": {**config, "read_only": {**config["read_only"], "title": ""}},
        }
        for want, c in cases.items():
            with self.subTest(want):
                errors = mcpb.check_manifest({**good, "user_config": c}, self.names)
                self.assertTrue(any(want.strip() in e for e in errors), errors)

    def test_issue_263_ak2_ak3_check_proves_the_plan_folder(self):
        # #263/AK2, AK3: with the plan folder saving and opening there work, a plan outside is refused; a server that
        # ignores the folder is reported
        with tempfile.TemporaryDirectory() as tmp:
            plans, other = Path(tmp) / "plans", Path(tmp) / "other"
            plans.mkdir()
            other.mkdir()
            data = Path(tmp) / "data"
            data.mkdir()
            limited = [str(cli()), "mcp", "--data-dir", str(data), "--allow-dir", str(plans)]
            self.assertEqual(mcpb.check_plan_folder(limited, plans, other), [])
            self.assertTrue((plans / "check.vplan").is_file())
            (plans / "check.vplan").unlink()
            too_wide = [*limited, "--allow-dir", str(other)]
            errors = mcpb.check_plan_folder(too_wide, plans, other)
            self.assertTrue(any("outside the plan folder is opened" in e for e in errors), errors)
            (plans / "check.vplan").unlink()
            self.assertNotEqual(mcpb.check_plan_folder([str(cli()), "mcp", "--data-dir", str(data)], plans, other), [])
            # with «read only» plan_save is not a tool of the server
            with self.assertRaisesRegex(RuntimeError, "Unknown tool plan_save"):
                mcpb.check_plan_folder([*limited, "--read-only=true"], plans, other)

    def test_issue_426_ak3_package_without_beta_token(self):
        # #426/AK3: the new package has no field «Beta token», passes no --beta-token and does not mention the token;
        # the check reports a package that still has the field
        config = self.manifest["user_config"]
        self.assertNotIn("beta_token", config)
        self.assertFalse(any("beta" in a for a in self.manifest["server"]["mcp_config"]["args"]))
        self.assertNotIn("beta", self.manifest["long_description"].lower())
        old = {**config, "beta_token": {"type": "string", "title": "Beta token", "description": "x", "required": False}}
        errors = mcpb.check_manifest({**self.manifest, "user_config": old}, self.names)
        self.assertTrue(any("user_config.beta_token" in e for e in errors), errors)

    def test_issue_321_ak6_platform_file_name_and_program_per_platform(self):
        # #321/AK6: macOS darwin with server/vivaplan-mcpb, file per architecture; Windows win32 with
        # server/vivaplan-mcpb.exe, file x64; no Linux (AK3)
        self.assertEqual(mcpb.PLATFORMS, {"darwin": "server/vivaplan-mcpb", "win32": "server/vivaplan-mcpb.exe"})
        self.assertEqual(mcpb.package_name("1.2.3", "win32"), "VivaPlan_1.2.3_x64.mcpb")
        self.assertEqual(mcpb.package_name("1.2.3", "darwin"), f"VivaPlan_1.2.3_{mcpb.arch()}.mcpb")
        self.assertIn(mcpb.host_platform(), mcpb.PLATFORMS)
        m = mcpb.manifest("1.2.3", [], "win32")
        self.assertEqual(m["compatibility"]["platforms"], ["win32"])
        self.assertEqual(m["server"]["entry_point"], "server/vivaplan-mcpb.exe")
        self.assertEqual(m["server"]["mcp_config"]["command"], "${__dirname}/server/vivaplan-mcpb.exe")
        self.assertIn("vivaplan.exe", m["user_config"]["app_folder"]["description"])
        self.assertEqual(m["user_config"]["app_folder"]["type"], "directory")
        self.assertEqual(m["server"]["mcp_config"]["args"], mcpb.mcp_args("1.2.3"))

    def test_issue_321_ak4_macos_package_unchanged(self):
        # #321/AK4: by default (on macOS) the package keeps its name, its starter without .exe, its texts and darwin
        self.assertEqual(self.package.name, f"VivaPlan_{mcpb.app_version()}_{mcpb.arch()}.mcpb")
        self.assertEqual(self.names, {"manifest.json", "icon.png", "server/vivaplan-mcpb"})
        self.assertEqual(self.manifest["compatibility"]["platforms"], ["darwin"])
        self.assertEqual(self.manifest["user_config"], mcpb.USER_CONFIG)
        self.assertEqual(mcpb.manifest(self.manifest["version"], self.manifest["tools"]), self.manifest)

    def test_issue_321_ak1_ak2_windows_package_passes_the_check(self):
        # #321/AK1: the Windows package holds the starter as .exe and is meant for win32; AK2: the check of the Windows
        # run (manifest, start, tool list, plan folder, read only, refusals) passes; the starter of this computer
        # stands in for the Windows one
        with tempfile.TemporaryDirectory() as tmp:
            pkg = mcpb.build(STARTER, BINARY, Path(tmp), "win32")
            self.assertEqual(pkg.name, f"VivaPlan_{mcpb.app_version()}_x64.mcpb")
            with zipfile.ZipFile(pkg) as z:
                self.assertEqual(set(z.namelist()), {"manifest.json", "icon.png", "server/vivaplan-mcpb.exe"})
                m = json.loads(z.read("manifest.json"))
            self.assertEqual(m["compatibility"]["platforms"], ["win32"])
            self.assertEqual(mcpb.check(pkg, APP, "win32"), [])
            # AK6: checked as a package for macOS it is refused
            errors = mcpb.check(pkg, APP, "darwin")
            self.assertTrue(any("another platform" in e for e in errors), errors)

    def test_issue_321_ak6_check_rejects_wrong_platform_or_missing_program(self):
        # #321/AK6: the macOS package is refused as a Windows package; a Windows manifest without its program too
        errors = mcpb.check(self.package, APP, "win32")
        self.assertTrue(any("compatibility.platforms must be ['win32']" in e for e in errors), errors)
        self.assertTrue(any("is not the starter for win32" in e for e in errors), errors)
        win = mcpb.manifest(self.manifest["version"], self.manifest["tools"], "win32")
        errors = mcpb.check_manifest(win, {"manifest.json", "icon.png", "server/vivaplan-mcpb"}, "win32")
        self.assertTrue(any("'server/vivaplan-mcpb.exe' is not in the package" in e for e in errors), errors)
        self.assertEqual(mcpb.check_manifest(win, {"manifest.json", "icon.png", "server/vivaplan-mcpb.exe"}, "win32"), [])
        with self.assertRaises(SystemExit):
            mcpb.main(["check", str(self.package), "--app", str(APP), "--platform", "linux"])

    def test_issue_321_ak1_ak2_ak3_windows_run_builds_and_checks_the_package(self):
        # #321/AK1, AK2: the Windows run builds the package for win32 and checks it; a failing check fails the run
        # (set -e with pipefail); AK3: no package and no check in the Linux run
        flow = (mcpb.ROOT / ".github" / "workflows" / "pakete.yml").read_text()
        step = flow[flow.index("name: Ein-Klick-Paket für Claude Desktop unter Windows"):]
        step = step[: step.index("- name:", 1)]
        self.assertIn("if: matrix.name == 'windows'", step)
        self.assertIn("set -euo pipefail", step)
        self.assertIn("cargo build --release -p vivaplan-cli -p vivaplan-mcpb", step)
        self.assertIn("tools/mcpb.py build --platform win32 --starter target/release/vivaplan-mcpb.exe", step)
        self.assertIn("--binary target/release/vivaplan.exe --out target/release/bundle/mcpb", step)
        self.assertIn('tools/mcpb.py check "$mcpb" --platform win32 --app target/release', step)
        self.assertNotIn("linux", [line.split("==")[-1].strip(" '") for line in flow.splitlines()
                                   if "mcpb" in line and "matrix.name" in line])
        self.assertNotIn("linux", mcpb.PLATFORMS)

    def test_first_sentence(self):
        self.assertEqual(mcpb.first_sentence("Open a plan. Then more."), "Open a plan.")
        self.assertEqual(mcpb.first_sentence("No full stop"), "No full stop")
        self.assertEqual(mcpb.first_sentence("Two\nlines. x"), "Two lines.")


if __name__ == "__main__":
    unittest.main()
