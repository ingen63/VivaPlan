#!/usr/bin/env python3
"""#213: builds and checks the one-click package for Claude Desktop (.mcpb, MCP Bundle).

An .mcpb is a ZIP archive with `manifest.json` at its root (MCPB specification, formerly DXT). This package is of type
`binary`: #383: it contains only the starter `vivaplan-mcpb` (server/vivaplan-mcpb, without engine) and the app icon.
Claude Desktop runs the starter over standard input and output; the starter finds the installed VivaPlan app and starts
its command line `vivaplan mcp` with the arguments of the package, so the AI always computes with the version of the app.
Contract between package and app: `mcpb_api` and the files in tools/mcpb-contract/ (docs/ENTWICKLUNG.md). Only the
Python standard library, no network access.

Usage:
  python3 tools/mcpb.py build --starter target/release/vivaplan-mcpb --binary target/release/vivaplan \
          --out target/release/bundle/mcpb [--platform darwin|win32]
      writes VivaPlan_<version>_<arch>.mcpb (#321: Windows VivaPlan_<version>_x64.mcpb with vivaplan-mcpb.exe) and
      prints its path; the tool list comes from the server `--binary`; platform by default the one of this computer
  python3 tools/mcpb.py check FILE.mcpb --app VivaPlan.app [--platform darwin|win32]
      checks the manifest, unpacks the package into a temporary folder and starts the starter as Claude Desktop would,
      with the app `--app` (an app bundle or a folder with `vivaplan`) in the field «VivaPlan app folder»:
      initialize, tools/list, the tools compared, the version of the app answers; #263: with a temporary plan folder as
      the chosen folder it saves and opens a plan there, is refused a plan outside it and offers no plan_save with «read
      only»; always with a fresh data folder (--data-dir). #383: also app missing, wrong folder, package too old and
      app too old; the package is recorded in the data folder. #321: a package for another platform is refused.
      exit code 0 = in order, 1 = error
"""
import argparse
import json
import os
import platform
import re
import stat
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "crates" / "app"
ICON = APP / "icons" / "128x128@2x.png"  # 256 × 256
MANIFEST_VERSION = "0.2"
ENTRY = "server/vivaplan-mcpb"
# #321: platforms of Claude Desktop with a package (manifest `compatibility.platforms`) and their starter; no Linux,
# because there is no official Claude Desktop for Linux (reason in #321)
PLATFORMS = {"darwin": ENTRY, "win32": ENTRY + ".exe"}
# #383: contract number of this package (rules in docs/ENTWICKLUNG.md); what it sends is recorded per number in
# tools/mcpb-contract/<n>.json. 2: without the field «Beta token» and `--beta-token=` (#426)
MCPB_API = 2
CONTRACTS = ROOT / "tools" / "mcpb-contract"
# #383: for the checks, app bundles searched by the starter instead of /Applications (empty = none)
SEARCH_VAR = "VIVAPLAN_MCPB_SEARCH"
PROTOCOL = "2025-06-18"
SEMVER = re.compile(r"^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
# Required fields of the manifest and their type (MCPB specification, manifest_version 0.2)
REQUIRED = {"manifest_version": str, "name": str, "version": str, "description": str, "author": dict, "server": dict}
# #263: settings asked at installation (user_config) and how they reach the server; Claude Desktop replaces
# ${user_config.<key>} in the arguments. A switch cannot leave an argument out, so «read only» is passed as its value.
USER_CONFIG = {
    "plan_folder": {
        "type": "directory",
        "title": "Plan folder",
        "description": "Folder with your VivaPlan plans. The server opens and saves plans only in this folder and its "
                       "subfolders.",
        "required": True,
        # #345/AK1: no default; Claude Desktop stores a placeholder such as ${DOCUMENTS} literally as the value.
    },
    "read_only": {
        "type": "boolean",
        "title": "Read only",
        # #346/AK5: what the switch does; with it every offered tool counts as reading only. Claude Desktop still asks
        # once per tool until «Always allow» (#346/AK7), so the text promises no fewer prompts.
        "description": "The AI can open, change and compute plans but not save them. When off, the AI can also save "
                       "plans in the plan folder.",
        "required": False,
        "default": False,
    },
    # #383/AK5: optional folder of the app; it goes before the search in /Applications and ~/Applications.
    "app_folder": {
        "type": "directory",
        "title": "VivaPlan app folder",
        "description": "Only needed if the VivaPlan app is not in Applications: the folder that holds VivaPlan.app. "
                       "The extension uses the VivaPlan app installed on this computer and needs no reinstallation "
                       "after an update of the app.",
        "required": False,
    },
}
# #383: arguments the starter takes itself; the rest (ARGS) goes to `vivaplan mcp`, {version} = version of the package
STARTER_ARGS = ["--app-dir=${user_config.app_folder}"]
ARGS = ["mcp", "--allow-dir", "${user_config.plan_folder}", "--read-only=${user_config.read_only}",
        f"--mcpb-api={MCPB_API}", "--mcpb-version={version}"]
# #383/AK3, AK4, AK5: beginnings of the texts of the starter and the server
NOT_FOUND = "VivaPlan app not found"
WRONG_FOLDER = "No VivaPlan app in the given folder: "
PACKAGE_OUTDATED = "VivaPlan extension for Claude Desktop outdated"
APP_OUTDATED = "VivaPlan app outdated"


def app_version() -> str:
    """Version of the app (tauri.conf.json), the same as the command line's (workspace version)."""
    return json.loads((APP / "tauri.conf.json").read_text(encoding="utf-8"))["version"]


def arch() -> str:
    """Architecture in the naming of the Tauri packages (aarch64, x86_64)."""
    m = platform.machine().lower()
    return {"arm64": "aarch64", "amd64": "x86_64"}.get(m, m)


def host_platform() -> str:
    """#321: platform of this computer in the naming of the manifest; any other than Windows builds for macOS."""
    return "win32" if sys.platform == "win32" else "darwin"


def package_name(version: str, platform_: str) -> str:
    """#321: name of the package file; macOS per architecture of the build (#213), Windows x64 like the installer."""
    return f"VivaPlan_{version}_{'x64' if platform_ == 'win32' else arch()}.mcpb"


def first_sentence(text: str) -> str:
    """First sentence of a tool description (the manifest shows a short text per tool)."""
    m = re.match(r"(.+?[.!?])(\s|$)", text.strip(), re.S)
    return (m.group(1) if m else text.strip()).replace("\n", " ")


def talk(command: list[str], calls: list[tuple[str, dict]], timeout: float = 60, env: dict | None = None) -> list[dict]:
    """Starts the MCP server, signs on (initialize) and sends the requests (method, params) one after the other;
    returns the results in the same order, the first being the one of initialize."""
    lines = [
        {"jsonrpc": "2.0", "id": 0, "method": "initialize",
         "params": {"protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": {"name": "mcpb-check", "version": "1"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        *({"jsonrpc": "2.0", "id": i + 1, "method": m, "params": p} for i, (m, p) in enumerate(calls)),
    ]
    stdin = "".join(json.dumps(m) + "\n" for m in lines)
    run = subprocess.run(command, input=stdin, capture_output=True, text=True, encoding="utf-8", timeout=timeout,
                         env={**os.environ, **env} if env else None)
    answers = {}
    for line in run.stdout.splitlines():
        if line.strip():
            msg = json.loads(line)
            if "id" in msg:
                answers[msg["id"]] = msg
    ids = range(len(calls) + 1)
    if any(k not in answers for k in ids):
        raise RuntimeError(f"server did not answer (exit {run.returncode}): {run.stderr.strip()[:500]}")
    for k in ids:
        if "error" in answers[k]:
            raise RuntimeError(f"server error: {answers[k]['error']}")
    return [answers[k]["result"] for k in ids]


def ask_server(command: list[str], timeout: float = 60, env: dict | None = None) -> tuple[dict, list[dict]]:
    """Starts the MCP server, sends initialize and tools/list, returns (initialize result, tools)."""
    info, tools = talk(command, [("tools/list", {})], timeout, env)
    return info, tools["tools"]


def tool_call(name: str, arguments: dict) -> tuple[str, dict]:
    return "tools/call", {"name": name, "arguments": arguments}


def tool_text(result: dict) -> tuple[str, bool]:
    """Text of a tool result and whether it is an error."""
    return result["content"][0]["text"], result.get("isError") is True


def with_config(args: list[str], values: dict) -> list[str]:
    """The arguments as Claude Desktop passes them: ${user_config.<key>} replaced, a boolean as true or false."""
    def value(v) -> str:
        return ("true" if v else "false") if isinstance(v, bool) else str(v)
    out = []
    for a in args:
        for k, v in values.items():
            a = a.replace("${user_config." + k + "}", value(v))
        out.append(a)
    return out


def mcp_args(version: str) -> list[str]:
    """#383: the arguments of the manifest: those of the starter, then those for `vivaplan mcp` with the version."""
    return [*STARTER_ARGS, *(a.replace("{version}", version) for a in ARGS)]


def contract(n: int = MCPB_API) -> dict:
    """#383/AK9: what the package with contract number n sends (tools/mcpb-contract/<n>.json)."""
    return json.loads((CONTRACTS / f"{n}.json").read_text(encoding="utf-8"))


def check_contract() -> list[str]:
    """#383/AK9: STARTER_ARGS, ARGS and USER_CONFIG (keys and types) must be those of the file of MCPB_API."""
    path = CONTRACTS / f"{MCPB_API}.json"
    if not path.is_file():
        return [f"contract changed: {path.relative_to(ROOT)} missing; raise mcpb_api and create a new file"]
    c = contract()
    now = {"mcpb_api": MCPB_API, "starter_args": STARTER_ARGS, "args": ARGS,
           "user_config": {k: v["type"] for k, v in USER_CONFIG.items()}}
    changed = [k for k, v in now.items() if c.get(k) != v]
    if changed:
        return [f"contract changed ({', '.join(changed)} differ from {path.relative_to(ROOT)}): raise mcpb_api "
                "and create a new file"]
    return []


def user_config(platform_: str) -> dict:
    """The settings of the package; #321: on Windows the app folder is the installation folder with vivaplan.exe."""
    if platform_ != "win32":
        return USER_CONFIG
    app = {**USER_CONFIG["app_folder"],
           "description": "Only needed if the VivaPlan app is not installed in the usual place: the installation folder "
                          "that holds vivaplan.exe. The extension uses the VivaPlan app installed on this computer and "
                          "needs no reinstallation after an update of the app."}
    return {**USER_CONFIG, "app_folder": app}


def manifest(version: str, tools: list[dict], platform_: str = "darwin") -> dict:
    """Manifest of the package for the platform; texts in English like the server's."""
    entry = PLATFORMS[platform_]
    return {
        "manifest_version": MANIFEST_VERSION,
        "name": "vivaplan",
        "display_name": "VivaPlan",
        "version": version,
        "description": "Swiss retirement planning: open, check, simulate, change and save VivaPlan plans on this computer.",
        "long_description": (
            "VivaPlan simulates a Swiss retirement plan month by month (income, pension fund, AHV, pillar 3a, taxes, "
            "assets). This extension starts the VivaPlan app installed on this computer (`vivaplan mcp`); it needs "
            "the app, and after an update of the app a restart of Claude Desktop is enough. It opens and saves plans only "
            "in the plan folder you choose (optionally read only), computes on this computer and opens no network "
            "connection; what a tool returns becomes part of the conversation with your AI. Names of persons are replaced by neutral ones. Results are model "
            "calculations without warranty, not tax or investment advice."
        ),
        "author": {"name": "VivaPlan", "url": "https://vivaplan-app.ch"},
        "homepage": "https://vivaplan-app.ch",
        "license": "GPL-3.0",
        "icon": "icon.png",
        "keywords": ["retirement", "pension", "switzerland", "planning", "simulation"],
        "server": {
            "type": "binary",
            "entry_point": entry,
            "mcp_config": {"command": "${__dirname}/" + entry, "args": mcp_args(version)},
        },
        "user_config": user_config(platform_),
        "tools": [{"name": t["name"], "description": first_sentence(t.get("description", ""))} for t in tools],
        "compatibility": {"platforms": [platform_]},
    }


def build(starter: Path, binary: Path, out_dir: Path, platform_: str | None = None) -> Path:
    """Writes the package with the starter for the platform (#321, by default this computer's); the tool list is read
    from the server `binary` of the app (which proves that it starts). #383/AK9: only with the contract of MCPB_API
    unchanged."""
    platform_ = platform_ or host_platform()
    entry_name = PLATFORMS[platform_]
    for program in (starter, binary):
        if not os.access(program, os.X_OK):
            raise SystemExit(f"not an executable program: {program}")
    if errors := check_contract():
        raise SystemExit("; ".join(errors))
    version = app_version()
    info, tools = ask_server([str(binary), "mcp"])
    if info.get("serverInfo", {}).get("version") != version:
        raise SystemExit(f"version of the program {info.get('serverInfo')} differs from the app's {version}")
    out_dir.mkdir(parents=True, exist_ok=True)
    target = out_dir / package_name(version, platform_)
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("manifest.json",
                   json.dumps(manifest(version, tools, platform_), indent=2, ensure_ascii=False) + "\n")
        z.write(ICON, "icon.png")
        entry = zipfile.ZipInfo(entry_name, date_time=(2020, 1, 1, 0, 0, 0))
        entry.create_system = 3  # Unix, so that the permissions below count
        entry.external_attr = (stat.S_IFREG | 0o755) << 16
        entry.compress_type = zipfile.ZIP_DEFLATED
        z.writestr(entry, starter.read_bytes())
    return target


def check_manifest(m: dict, names: set[str], platform_: str = "darwin") -> list[str]:
    """Errors of the manifest against the specification (as far as known locally), the package contents and (#321)
    the platform."""
    errors = []
    for key, typ in REQUIRED.items():
        if not isinstance(m.get(key), typ):
            errors.append(f"field {key} missing or not {typ.__name__}")
    if errors:
        return errors
    if m["manifest_version"] != MANIFEST_VERSION:
        errors.append(f"manifest_version {m['manifest_version']} instead of {MANIFEST_VERSION}")
    if not re.fullmatch(r"[a-z0-9-]+", m["name"]):
        errors.append(f"name {m['name']!r}: only lower case letters, digits, hyphen")
    if not SEMVER.match(m["version"]):
        errors.append(f"version {m['version']!r} is not semantic versioning")
    if not m["author"].get("name"):
        errors.append("author.name missing")
    server = m["server"]
    if server.get("type") != "binary":
        errors.append(f"server.type {server.get('type')!r} instead of 'binary'")
    entry = server.get("entry_point")
    if entry not in names:
        errors.append(f"server.entry_point {entry!r} is not in the package")
    if entry != PLATFORMS[platform_]:
        errors.append(f"server.entry_point {entry!r} is not the starter for {platform_} ({PLATFORMS[platform_]})")
    cfg = server.get("mcp_config", {})
    if cfg.get("command") != "${__dirname}/" + str(entry):
        errors.append(f"mcp_config.command {cfg.get('command')!r} does not start the entry point")
    if cfg.get("args") != mcp_args(m["version"]):
        errors.append(f"mcp_config.args {cfg.get('args')!r} instead of {mcp_args(m['version'])}")
    # #263/AK1: the plan folder is asked at installation (folder, required) and reaches the server as --allow-dir.
    config = m.get("user_config", {})
    folder = config.get("plan_folder", {})
    if folder.get("type") != "directory" or folder.get("required") is not True or folder.get("multiple"):
        errors.append("user_config.plan_folder must be one folder (type directory), required")
    if "default" in folder:
        errors.append("user_config.plan_folder must have no default: the folder is chosen at installation (#345)")
    switch = config.get("read_only", {})
    if switch.get("type") != "boolean" or switch.get("default") is not False:
        errors.append("user_config.read_only must be a switch (type boolean), default off")
    if "beta_token" in config:
        errors.append("user_config.beta_token is gone since #426: the app needs no activation")
    app = config.get("app_folder", {})
    if app.get("type") != "directory" or app.get("required") is not False or "default" in app:
        errors.append("user_config.app_folder must be one folder (type directory), not required, without default")
    for key, c in config.items():
        if not (c.get("title") and c.get("description")):
            errors.append(f"user_config.{key} without title or description")
    if m.get("icon") and m["icon"] not in names:
        errors.append(f"icon {m['icon']!r} is not in the package")
    if m.get("compatibility", {}).get("platforms") != [platform_]:
        errors.append(f"compatibility.platforms must be ['{platform_}'] (package for another platform)")
    for t in m.get("tools", []):
        if not (t.get("name") and t.get("description")):
            errors.append(f"tool without name or description: {t}")
    return errors


def app_program(app: Path) -> Path | None:
    """#383: the `vivaplan` of an app bundle or of a folder (the same places as the starter looks at)."""
    for p in (app / "Contents" / "MacOS" / "vivaplan", app / "VivaPlan.app" / "Contents" / "MacOS" / "vivaplan",
              app / "vivaplan", app / "vivaplan.exe"):
        if os.access(p, os.X_OK) and p.is_file():
            return p
    return None


def check(package: Path, app: Path, platform_: str | None = None) -> list[str]:
    """Checks the package like Claude Desktop would install it: unpack, manifest, start, tool list. #383: the starter
    starts the app `app`, with a fresh data folder. #321: the package must be for `platform_` (by default this
    computer's)."""
    program = app_program(app)
    if program is None:
        return [f"no VivaPlan app (VivaPlan.app or a folder with vivaplan): {app}"]
    with zipfile.ZipFile(package) as z:
        names = set(z.namelist())
        if "manifest.json" not in names:
            return ["manifest.json missing at the root of the package"]
        m = json.loads(z.read("manifest.json"))
        errors = check_manifest(m, names, platform_ or host_platform())
        if errors:
            return errors
        entry = z.getinfo(m["server"]["entry_point"])
        if not (entry.external_attr >> 16) & 0o111:
            errors.append(f"{entry.filename} is not executable in the package")
        with tempfile.TemporaryDirectory() as tmp:
            z.extractall(tmp)
            (Path(tmp) / entry.filename).chmod((entry.external_attr >> 16) & 0o777 or 0o644)
            try:
                errors += check_started(m, tmp, app, program)
            except (OSError, RuntimeError, subprocess.TimeoutExpired, json.JSONDecodeError) as e:
                return errors + [f"server does not start: {e}"]
    return errors


def check_started(m: dict, tmp: str, app: Path, program: Path) -> list[str]:
    """The checks with the unpacked package in `tmp` and the app `app`."""
    cfg = m["server"]["mcp_config"]
    plans, other, data = Path(tmp) / "plans", Path(tmp) / "other", Path(tmp) / "data"
    for d in (plans, other, data):
        d.mkdir()
    starter = cfg["command"].replace("${__dirname}", tmp)

    def command(read_only: bool = False, app_folder: Path | str = app) -> list[str]:
        values = {"plan_folder": plans, "read_only": read_only, "app_folder": app_folder}
        return [starter, *with_config(cfg["args"], values), "--data-dir", str(data)]
    errors = []
    info, tools = ask_server(command())
    errors += check_plan_folder(command(), plans, other)
    if "plan_save" in [t["name"] for t in ask_server(command(read_only=True))[1]]:
        errors.append("with «read only» the server still offers plan_save")
    version = subprocess.run([str(program), "--version"], capture_output=True, text=True, encoding="utf-8",
                             check=True).stdout.split()[-1]
    if info.get("serverInfo", {}).get("name") != "vivaplan":
        errors.append(f"unexpected server {info.get('serverInfo')}")
    if info.get("serverInfo", {}).get("version") != version:
        errors.append(f"server version {info.get('serverInfo', {}).get('version')} is not the app's {version} (AK2)")
    listed = [t["name"] for t in m.get("tools", [])]
    if listed != [t["name"] for t in tools]:
        errors.append(f"tools in the manifest {listed} differ from the server's {[t['name'] for t in tools]}")
    return errors + check_record(data, m["version"]) + check_refusals(command, other)


def check_record(data: Path, version: str) -> list[str]:
    """#383/AK6: the server recorded the contract number and the version of the package in the data folder."""
    try:
        record = json.loads((data / "mcpb.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as e:
        return [f"package not recorded in the data folder: {e}"]
    if record.get("mcpbApi") != MCPB_API or record.get("version") != version:
        return [f"package recorded wrongly: {record}"]
    return []


def refusal(command: list[str], env: dict | None = None) -> str:
    """Text of a tool call after sign-on and tool list; '' if the call is not refused or the tool list is empty."""
    _, tools, call = talk(command, [("tools/list", {}), tool_call("describe", {})], env=env)
    text, error = tool_text(call)
    return text if error and tools.get("tools") else ""


def check_refusals(command, other: Path) -> list[str]:
    """#383/AK3–AK5: app missing, wrong folder, package too old, app too old: sign-on and tool list work, every tool
    call names what to do."""
    def contract_number(n: int) -> list[str]:
        return [f"--mcpb-api={n}" if a.startswith("--mcpb-api=") else a for a in command()]
    cases = [
        ("app missing (AK4)", command(app_folder=""), {SEARCH_VAR: ""}, NOT_FOUND),
        ("wrong folder (AK5)", command(app_folder=other), None, WRONG_FOLDER + str(other)),
        ("package too old (AK3)", contract_number(0), None, PACKAGE_OUTDATED),
        ("app too old (AK3)", contract_number(9999), None, APP_OUTDATED),
    ]
    errors = []
    for what, cmd, env, want in cases:
        text = refusal(cmd, env)
        if not text.startswith(want):
            errors.append(f"{what}: expected «{want} …», got {text[:200]!r}")
    return errors


def check_plan_folder(command: list[str], plans: Path, other: Path) -> list[str]:
    """#263/AK2, AK3: in the chosen plan folder a plan is saved and opened again; a plan outside is refused."""
    saved = plans / "check.vplan"
    _, opened, save, reopen = talk(command, [
        tool_call("plan_open", {"example": True}),
        tool_call("plan_save", {"plan": "p1", "path": str(saved)}),
        tool_call("plan_open", {"path": str(saved)}),
    ])
    errors = []
    for what, result in (("opening the example plan", opened), ("saving into the plan folder", save),
                         ("opening a plan in the plan folder", reopen)):
        text, error = tool_text(result)
        if error:
            errors.append(f"{what} fails: {text[:200]}")
    if not saved.is_file():
        errors.append("plan_save wrote no file into the plan folder")
        return errors
    outside = other / "outside.vplan"
    outside.write_bytes(saved.read_bytes())
    text, error = tool_text(talk(command, [tool_call("plan_open", {"path": str(outside)})])[1])
    if not (error and "outside the plan folder" in text):
        errors.append(f"a plan outside the plan folder is opened: {text[:200]}")
    return errors


def main(argv: list[str]) -> int:
    p = argparse.ArgumentParser(description="One-click package for Claude Desktop (.mcpb)")
    sub = p.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("build")
    b.add_argument("--starter", type=Path, required=True, help="the starter vivaplan-mcpb (#383)")
    b.add_argument("--binary", type=Path, required=True, help="vivaplan of the app, for the tool list")
    b.add_argument("--out", type=Path, required=True)
    c = sub.add_parser("check")
    c.add_argument("package", type=Path)
    c.add_argument("--app", type=Path, required=True, help="VivaPlan.app or a folder with vivaplan (#383)")
    for sp in (b, c):
        sp.add_argument("--platform", choices=sorted(PLATFORMS), help="default: this computer's (#321)")
    a = p.parse_args(argv)
    if a.cmd == "build":
        print(build(a.starter, a.binary, a.out, a.platform))
        return 0
    errors = check(a.package, a.app, a.platform)
    for e in errors:
        print(f"mcpb: {e}", file=sys.stderr)
    if not errors:
        print(f"mcpb: {a.package.name} in order")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
