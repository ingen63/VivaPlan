"""Every entry of `exclude_re` in .cargo/mutants.toml must match at least one mutant (#421).

The entries are bound to file, column and function. After a refactoring (a function moves to another file, a
condition to another column) an entry can match nothing any more; the mutant it excluded is then reported as missed
again, although its reasoning still holds. This check lists all mutants without the configuration
(`cargo mutants --workspace --list --no-config`) and reports every entry that matches none of them.

Usage:
    python3 tools/check_mutants_excludes.py              # lists the mutants with cargo mutants
    python3 tools/check_mutants_excludes.py --list FILE  # mutant names from a file (one per line, for tests)
    python3 tools/check_mutants_excludes.py --config FILE

Exit code 0: every entry matches; 1: at least one entry matches nothing; 2: cargo mutants is missing or failed.
"""
import argparse
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CONFIG = ROOT / ".cargo" / "mutants.toml"


def entries(config: Path) -> list[str]:
    """The regular expressions of `exclude_re` (the same syntax in Rust's regex crate and Python for these entries)."""
    with config.open("rb") as f:
        return list(tomllib.load(f).get("exclude_re", []))


def unmatched(patterns: list[str], names: list[str]) -> list[str]:
    """Entries that match no mutant name (search, not full match, as cargo mutants does)."""
    return [p for p in patterns if not any(re.search(p, n) for n in names)]


def list_mutants() -> list[str]:
    if shutil.which("cargo-mutants") is None:
        sys.exit("cargo-mutants fehlt (cargo install cargo-mutants); Prüfung der Ausschlüsse nicht möglich.")
    out = subprocess.run(
        # without colors: CI sets CARGO_TERM_COLOR=always, the escape codes would break every match
        ["cargo", "mutants", "--workspace", "--list", "--no-config", "--colors", "never"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
        sys.exit(2)
    return out.stdout.splitlines()


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--list", type=Path, help="mutant names, one per line (instead of cargo mutants)")
    ap.add_argument("--config", type=Path, default=CONFIG)
    args = ap.parse_args(argv)
    names = args.list.read_text(encoding="utf-8").splitlines() if args.list else list_mutants()
    patterns = entries(args.config)
    missing = unmatched(patterns, names)
    if missing:
        print(f"{args.config.name}: {len(missing)} von {len(patterns)} Ausschlüssen treffen keinen Mutanten (#421):")
        for p in missing:
            print(f"  {p}")
        print("Ort nachführen (Datei, Spalte, Funktion), durch einen Test ersetzen oder entfernen; docs/TESTS.md.")
        return 1
    print(f"Mutanten-Ausschlüsse: alle {len(patterns)} treffen mindestens einen Mutanten.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
