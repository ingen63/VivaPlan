#!/usr/bin/env python3
"""Reference calculation for runtime and peak memory (#316/AK2).

Computes the shipped example plan (crates/engine/assets/example.vplan, invented data) with Monte Carlo from
history (bootstrap), fixed seed and a fixed number of paths, several times with the release build of the
command line. Reports the median wall time, the peak resident memory and a digest of the result (without the
computing time line), so a refactoring can show the same result at the same cost.

    python3 tools/reference_run.py              # 5 runs, 50'000 paths (as in the example plan), seed 42
    python3 tools/reference_run.py --runs 7 --paths 20000
"""

import argparse
import hashlib
import os
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXAMPLE = ROOT / "crates" / "engine" / "assets" / "example.vplan"
BINARY = ROOT / "target" / "release" / "vivaplan"
SEED = 42


def build() -> None:
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "vivaplan-cli"], cwd=ROOT, check=True)


def prepare(plan: Path, paths: int) -> None:
    """Writes the reference plan: the example plan with bootstrap returns, fixed paths and seed."""
    subprocess.run(
        [
            str(BINARY),
            "set",
            str(EXAMPLE),
            "returns.source=bootstrap",
            f"returns.bootstrap.paths={paths}",
            f"returns.bootstrap.seed={SEED}",
            "-o",
            str(plan),
            "--overwrite",
        ],
        check=True,
        capture_output=True,
    )


def peak_bytes(ru_maxrss: int) -> int:
    """ru_maxrss is in bytes on macOS and in kilobytes on Linux."""
    return ru_maxrss if sys.platform == "darwin" else ru_maxrss * 1024


def result_digest(output: str) -> str:
    """Digest of the printed result without the line with the measured computing time."""
    stable = "\n".join(line for line in output.splitlines() if not line.startswith("Computing time"))
    return hashlib.sha256(stable.encode()).hexdigest()[:16]


def measure(plan: Path) -> tuple[float, int, str]:
    """One run: wall time in seconds, peak resident memory in bytes, digest of the result."""
    start = time.perf_counter()
    proc = subprocess.Popen([str(BINARY), "run", str(plan)], stdout=subprocess.PIPE, text=True)
    output = proc.stdout.read()
    proc.stdout.close()
    # wait4 instead of communicate(): it reaps the child and returns its own resource usage.
    _, status, usage = os.wait4(proc.pid, 0)
    elapsed = time.perf_counter() - start
    proc.returncode = os.waitstatus_to_exitcode(status)
    if proc.returncode != 0:
        sys.exit(f"vivaplan run failed (exit {proc.returncode})")
    return elapsed, peak_bytes(usage.ru_maxrss), result_digest(output)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--paths", type=int, default=50_000)
    parser.add_argument("--no-build", action="store_true", help="use the existing release build")
    args = parser.parse_args(argv)
    if not args.no_build:
        build()
    with tempfile.TemporaryDirectory() as tmp:
        plan = Path(tmp) / "reference.vplan"
        prepare(plan, args.paths)
        runs = [measure(plan) for _ in range(args.runs)]
    times = [t for t, _, _ in runs]
    digests = {d for _, _, d in runs}
    print(f"Reference: example.vplan, bootstrap, {args.paths} paths, seed {SEED}, {args.runs} runs")
    print(f"Wall time: median {statistics.median(times):.2f} s (min {min(times):.2f}, max {max(times):.2f})")
    print(f"Peak memory: {max(r for _, r, _ in runs) / 2**20:.1f} MiB")
    print(f"Result digest: {', '.join(sorted(digests))}")
    if len(digests) != 1:
        print("Error: the result differs between runs", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
