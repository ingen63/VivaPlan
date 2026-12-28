"""#501: files of a release of the web version: archive, compose.yaml, SBOM and checksums, and the tags of the image.

Usage:
  python3 tools/web_image.py pack [--web target/web] [--out target/web-image]
      Gives the files of the web version fixed modes and times and writes the release files to the output folder.
      `make web-image` builds the image from the same folder.
  python3 tools/web_image.py name                 image name with version
  python3 tools/web_image.py tags [--tag v1.1.0]  all image names of the version, one per line; with --tag, exit 1 if the
                                                  tag, Cargo.toml and compose.yaml do not name the same version

Time of the files: the time of the commit, with uncommitted changes the current time. nginx derives the ETag from time and
size, and the browser keeps its copy as long as the ETag is the same (#501/AK3).
"""

import argparse
import gzip
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import tarfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
CONTAINER = ROOT / "crates/web/container"
IMAGE = "ghcr.io/ingen63/vivaplan-web"
TARGET = "wasm32-unknown-unknown"


def version(root=ROOT):
    """Version of the workspace."""
    return re.search(r'^version = "([^"]+)"', (root / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]


def compose_image(text):
    return re.search(r"^\s*image:\s*(\S+)", text, re.M)[1]


def tags(ver):
    """Image names of a version; `latest` never points to a pre-release (1.1.0-beta.1)."""
    return [f"{IMAGE}:{ver}"] + ([] if "-" in ver else [f"{IMAGE}:latest"])


def mismatch(ver, image, tag=None):
    """What does not name the version `ver`, or None."""
    if image != f"{IMAGE}:{ver}":
        return f"compose.yaml names {image}, Cargo.toml the version {ver}"
    if tag is not None and tag != f"v{ver}":
        return f"tag {tag}, but Cargo.toml has the version {ver}"
    return None


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout.strip()


def build_time():
    if os.environ.get("SOURCE_DATE_EPOCH"):
        return int(os.environ["SOURCE_DATE_EPOCH"])
    return int(time.time()) if git("status", "--porcelain") else int(git("log", "-1", "--format=%ct"))


def stamp(folder, when):
    """Fixed modes and times for everything in the folder."""
    for path in [folder, *folder.rglob("*")]:
        path.chmod(0o755 if path.is_dir() else 0o644)
        os.utime(path, (when, when))


def archive(folder, out, name, when):
    """Reproducible .tar.gz: sorted, without owner, with the given time."""
    def plain(info):
        info.uid = info.gid = 0
        info.uname = info.gname = ""
        info.mtime = when
        return info

    with open(out, "wb") as raw, gzip.GzipFile("", "wb", mtime=when, fileobj=raw) as packed, \
            tarfile.open(fileobj=packed, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for path in [folder, *sorted(folder.rglob("*"))]:
            tar.add(path, f"{name}/{path.relative_to(folder)}".removesuffix("/."), recursive=False, filter=plain)


def crates():
    """Crates in the WebAssembly module: (name, version, license), from `cargo tree`."""
    lines = subprocess.run(["cargo", "tree", "--locked", "-p", "vivaplan-web", "--target", TARGET, "-e", "normal",
                            "--prefix", "none", "-f", "{p}|{l}"], cwd=ROOT, check=True, capture_output=True, text=True).stdout
    return parse_tree(lines)


def parse_tree(text):
    found = set()
    for line in filter(None, text.splitlines()):
        package, _, rest = line.partition("|")
        name, ver = package.split()[:2]
        found.add((name, ver.removeprefix("v"), rest.removesuffix("(*)").strip()))
    return sorted(found)


def sbom(packages, ver, when, digest):
    """SPDX 2.3 document: the web version and the Rust crates in its WebAssembly module."""
    def entry(name, version, license_, own=False):
        out = {"SPDXID": "SPDXRef-" + re.sub(r"[^A-Za-z0-9.-]", "-", f"{name}-{version}"), "name": name,
               "versionInfo": version, "downloadLocation": "NOASSERTION", "filesAnalyzed": False,
               "licenseConcluded": "NOASSERTION", "licenseDeclared": license_ or "NOASSERTION", "copyrightText": "NOASSERTION"}
        if not own:
            out["externalRefs"] = [{"referenceCategory": "PACKAGE-MANAGER", "referenceType": "purl",
                                    "referenceLocator": f"pkg:cargo/{name}@{version}"}]
        return out

    # the two own crates are part of the main package
    crate_entries = [entry(*p) for p in packages if not p[0].startswith("vivaplan-")]
    main = entry("vivaplan-web-files", ver, "GPL-3.0-only", own=True)
    return {
        "spdxVersion": "SPDX-2.3", "dataLicense": "CC0-1.0", "SPDXID": "SPDXRef-DOCUMENT", "name": f"vivaplan-web-{ver}",
        "documentNamespace": f"https://github.com/ingen63/VivaPlan/spdx/vivaplan-web-{ver}-{digest}",
        "creationInfo": {"created": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(when)), "creators": ["Tool: web_image.py"]},
        "packages": [main, *crate_entries],
        "relationships": [{"spdxElementId": "SPDXRef-DOCUMENT", "relationshipType": "DESCRIBES", "relatedSpdxElement": main["SPDXID"]}]
        + [{"spdxElementId": main["SPDXID"], "relationshipType": "DEPENDS_ON", "relatedSpdxElement": c["SPDXID"]} for c in crate_entries],
    }


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def pack(web, out):
    ver, compose = version(), (CONTAINER / "compose.yaml").read_text(encoding="utf-8")
    problem = mismatch(ver, compose_image(compose))
    if problem:
        raise SystemExit(problem)
    if not (web / "vivaplan.wasm").exists():
        raise SystemExit(f"{web} is not a web version: first `make web`")
    when, name = build_time(), f"vivaplan-web-{ver}"
    stamp(web, when)
    out.mkdir(parents=True, exist_ok=True)
    for old in out.glob("vivaplan-web-*"):
        old.unlink()
    tar = out / f"{name}.tar.gz"
    archive(web, tar, name, when)
    (out / f"{name}.spdx.json").write_text(json.dumps(sbom(crates(), ver, when, sha256(tar)), indent=1) + "\n", encoding="utf-8")
    (out / "compose.yaml").write_text(compose, encoding="utf-8")
    files = [tar, out / f"{name}.spdx.json", out / "compose.yaml"]
    (out / f"{name}-SHA256SUMS").write_text("".join(f"{sha256(f)}  {f.name}\n" for f in files), encoding="utf-8")
    print(f"Release files: {out}")


def main():
    parser = argparse.ArgumentParser()
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("pack")
    p.add_argument("--web", type=pathlib.Path, default=ROOT / "target/web")
    p.add_argument("--out", type=pathlib.Path, default=ROOT / "target/web-image")
    sub.add_parser("name")
    sub.add_parser("tags").add_argument("--tag")
    args = parser.parse_args()
    if args.command == "pack":
        pack(args.web, args.out)
    elif args.command == "name":
        print(tags(version())[0])
    else:
        problem = mismatch(version(), compose_image((CONTAINER / "compose.yaml").read_text(encoding="utf-8")), args.tag)
        if problem:
            sys.exit(problem)
        print("\n".join(tags(version())))


if __name__ == "__main__":
    main()
