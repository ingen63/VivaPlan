"""#316/AK5: reports embedded unit test blocks over 100 lines in crates/*/src.

Usage:  python3 tools/check_test_blocks.py [--root DIR] [--lines]
Exit code: 0 no hit, 1 hits or stale exceptions (with file, line and length).

Unit tests belong in their own file: `#[cfg(test)] mod tests;` in the module, the tests in `<module>/tests.rs`
(they still see the private functions and are only compiled for `cargo test`). An embedded block is a
`#[cfg(test)]` attribute followed by `mod <name> {`; its length counts from the attribute to the closing brace at
the same indentation (rustfmt layout). Files in EXCEPTIONS may keep their blocks until the issue named there
moves them; an exception whose file no longer has a long block (or no longer exists) is reported too, so the
list only shrinks. With --lines it prints the lines per package, code and tests apart (baseline of #316/AK1).
"""

import argparse
import pathlib
import re
import sys

LIMIT = 100
# Long blocks allowed until the issue named here moves them into tests.rs (the baseline of #316 was moved in #320).
EXCEPTIONS = {}
CFG_TEST = re.compile(r"\s*#\[cfg\(test\)\]\s*$")
ATTRIBUTE = re.compile(r"\s*#\[")
INLINE_MOD = re.compile(r"(\s*)(pub(\([^)]*\))?\s+)?mod\s+\w+\s*\{\s*$")


def test_blocks(text):
    """Yields (line of the attribute, length in lines) of every embedded #[cfg(test)] module."""
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        if CFG_TEST.match(lines[i]):
            j = i + 1
            while j < len(lines) and ATTRIBUTE.match(lines[j]):
                j += 1
            head = INLINE_MOD.match(lines[j]) if j < len(lines) else None
            if head:
                close = head.group(1) + "}"
                end = j + 1
                while end < len(lines) and lines[end].rstrip() != close:
                    end += 1
                yield i + 1, end - i + 1
                i = end
        i += 1


def scan(root):
    """Returns {relative path: [(line, length)]} of the blocks over LIMIT lines."""
    hits = {}
    for path in sorted(root.glob("crates/*/src/**/*.rs")):
        rel = path.relative_to(root).as_posix()
        long = [b for b in test_blocks(path.read_text(encoding="utf-8")) if b[1] > LIMIT]
        if long:
            hits[rel] = long
    return hits


def line_counts(root):
    """Lines per package: code in src (without embedded tests), embedded tests, src/**/tests.rs (and *_tests.rs), tests/."""
    rows = []
    for crate in sorted(p for p in root.glob("crates/*") if (p / "src").is_dir()):
        code = embedded = separate = 0
        for path in crate.glob("src/**/*.rs"):
            text = path.read_text(encoding="utf-8")
            if path.name == "tests.rs" or path.name.endswith("_tests.rs"):
                separate += len(text.splitlines())
            else:
                inline = sum(length for _, length in test_blocks(text))
                code += len(text.splitlines()) - inline
                embedded += inline
        integration = sum(len(p.read_text(encoding="utf-8").splitlines()) for p in crate.glob("tests/**/*.rs"))
        rows.append((crate.name, code, embedded, separate, integration))
    return rows


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", default=pathlib.Path(__file__).resolve().parent.parent, type=pathlib.Path)
    parser.add_argument("--lines", action="store_true", help="print lines per package, code and tests apart")
    args = parser.parse_args(argv)
    if args.lines:
        print("package\tcode\tembedded tests\ttests.rs\ttests/")
        for row in line_counts(args.root):
            print("\t".join(str(x) for x in row))
        return 0
    hits = scan(args.root)
    errors = []
    for rel, blocks in hits.items():
        if rel not in EXCEPTIONS:
            for line, length in blocks:
                errors.append(
                    f"{rel}:{line}: embedded test block with {length} lines (limit {LIMIT}); "
                    f"move it to <module>/tests.rs with `#[cfg(test)] mod tests;`"
                )
    for rel, issue in EXCEPTIONS.items():
        if rel not in hits:
            errors.append(f"{rel}: no test block over {LIMIT} lines any more; remove the exception (#{issue})")
    for e in errors:
        print(e)
    if not errors:
        waiting = sum(len(b) for rel, b in hits.items())
        print(f"Test blocks: none over {LIMIT} lines outside the exceptions ({waiting} blocks waiting).")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
