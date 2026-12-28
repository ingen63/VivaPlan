"""#502: gives a build of the web version its version and writes the list of its files into the service worker.

Usage: python3 tools/web_offline.py <folder>     last step of tools/build-web.sh

The version is a checksum of all files: the same content gives the same version. index.html gets it as
`<meta name="vivaplan-build">`, sw.js together with the checksum of every file.
"""

import hashlib
import json
import pathlib
import sys

PAGE, WORKER = "index.html", "sw.js"
META = '<meta name="vivaplan-build" content="">'
BUILD = 'const BUILD = { version: "", files: {} };'


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def replace(path, old, new):
    text = path.read_text(encoding="utf-8")
    if text.count(old) != 1:
        raise SystemExit(f"{path}: {old} is not there exactly once")
    path.write_text(text.replace(old, new), encoding="utf-8")


def checksums(folder):
    names = sorted(p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file())
    return {name: sha256((folder / name).read_bytes()) for name in names}


def seal(folder):
    """Version of the folder; to be called once per build."""
    version = sha256(json.dumps(checksums(folder)).encode())[:16]
    replace(folder / PAGE, META, META.replace('""', f'"{version}"'))
    files = {name: digest for name, digest in checksums(folder).items() if name != WORKER}
    replace(folder / WORKER, BUILD, f"const BUILD = {json.dumps({'version': version, 'files': files}, indent=1)};")
    return version


if __name__ == "__main__":
    print(f"Version {seal(pathlib.Path(sys.argv[1]))}")
