#!/usr/bin/env python3
"""#385: builds the personas of the AI review (#295) from the table personas.json.

Each persona is crates/engine/assets/new.vplan with the values of the table set by `vivaplan set`
(first the common values, then those of the persona). Next to every <id>.vplan the script writes <id>.md
with the situation, the expectations and the features the coverage check derives from the plan.
A second run gives the same files; files of personas no longer in the table are removed.

Usage (from the project root):
    python3 tools/ki-durchsicht/personas.py [--out <folder>] [--vivaplan <binary>]

Without --vivaplan: $VIVAPLAN, else target/release/vivaplan, else target/debug/vivaplan.
Standard library only.
"""

import argparse
import json
import os
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
TABLE = HERE / "personas.json"
OUT = HERE / "personas"
BASE = ROOT / "crates" / "engine" / "assets" / "new.vplan"

# Features of #295/AK1 in the order of the issue; the coverage check names the missing ones.
FEATURES = [
    "ledig", "verheiratet", "Konkubinat",
    "mit Kindern", "ohne Kinder",
    "Miete", "Eigenheim", "mehrere Liegenschaften",
    "Pensionierung früh", "Pensionierung regulär", "Pensionierung aufgeschoben",
    "Kapitalbezug", "Rentenbezug", "gemischter Bezug",
    "kleines Vermögen", "mittleres Vermögen", "grosses Vermögen",
    "Pflegeheim", "Notverkauf", "knappes Budget",
]
MIN_CANTONS = 8
# Features the plan cannot show by itself: declared in the table, checked by the run (Notverkauf,
# knappes Budget) or described in the text (children: VivaPlan has no children, #295).
DECLARED = {"Notverkauf", "knappes Budget"}
SMALL_WEALTH = 200_000  # free wealth plus pillar 3a below: small
LARGE_WEALTH = 1_000_000  # from: large


def binary(explicit=None):
    """Path of the vivaplan binary: the given one, $VIVAPLAN or the newer build in target/."""
    for cand in (explicit, os.environ.get("VIVAPLAN")):
        if cand and pathlib.Path(cand).is_file():
            return str(cand)
    builds = [p for p in (ROOT / "target/release/vivaplan", ROOT / "target/debug/vivaplan") if p.is_file()]
    if builds:
        return str(max(builds, key=lambda p: p.stat().st_mtime))
    sys.exit("vivaplan not found: cargo build -p vivaplan-cli or --vivaplan <binary>")


def load_table(path=TABLE):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def milestone_years(plan, mid):
    for ms in plan.get("milestones", []):
        if ms.get("id") == mid and ms.get("kind") == "age":
            return ms.get("years")
    return None


def civil_status(plan):
    household = plan["household"]
    if household.get("married"):
        return "verheiratet"
    return "Konkubinat" if len(household["persons"]) > 1 else "ledig"


def housing(plan):
    props = plan.get("realestate", {}).get("properties", [])
    owned = [p for p in props if p.get("status") in ("owned", "planned")]
    if len(owned) > 1:
        return "mehrere Liegenschaften"
    if owned:
        return "Eigenheim"
    return "Miete" if any(p.get("status") == "rent" for p in props) else None


def retirement(plan):
    ahv = milestone_years(plan, "ahv")
    retire = milestone_years(plan, "retire")
    if ahv is not None and ahv > 65:
        return "Pensionierung aufgeschoben"
    if retire is not None and retire < 64:
        return "Pensionierung früh"
    return "Pensionierung regulär"


def payout(plan):
    """Kind of payout of the pension funds of all persons with a pension fund."""
    shares = []
    persons = plan["household"]["persons"]
    for i, block in enumerate((plan.get("pension", {}), plan.get("partner", {}))):
        pk = block.get("pk")
        if i >= len(persons) or not pk or persons[i].get("noPensionFund") or not pk.get("capital"):
            continue
        shares.append(pk.get("lumpsum", 0))
    if not shares:
        return None
    if all(s >= 1 for s in shares):
        return "Kapitalbezug"
    if all(s <= 0 for s in shares):
        return "Rentenbezug"
    return "gemischter Bezug"


def wealth_size(plan):
    w = plan.get("wealth", {})
    total = sum(w.get(k, 0) for k in ("cash", "bonds", "stocks"))
    total += sum(p.get("balance", 0) for p in plan.get("pillar3a", []))
    if total < SMALL_WEALTH:
        return "kleines Vermögen"
    return "grosses Vermögen" if total >= LARGE_WEALTH else "mittleres Vermögen"


def canton(plan):
    taxes = plan.get("taxes", {})
    return taxes.get("location", {}).get("canton") if taxes.get("mode") == "location" else None


def features(plan, entry):
    """Features of #295/AK1 of one persona: derived from the plan, children and declared tags from the table."""
    found = {civil_status(plan), "mit Kindern" if entry.get("children", 0) > 0 else "ohne Kinder",
             housing(plan), retirement(plan), payout(plan), wealth_size(plan)}
    if any("careHome" in p for p in plan["household"]["persons"]):
        found.add("Pflegeheim")
    found |= DECLARED & set(entry.get("tags", []))
    found.discard(None)
    return found


def missing(plans_and_entries):
    """Features of #295/AK1 no persona covers, plus a note when fewer than MIN_CANTONS cantons occur."""
    found, cantons = set(), set()
    for plan, entry in plans_and_entries:
        found |= features(plan, entry)
        cantons.add(canton(plan))
    cantons.discard(None)
    gaps = [f for f in FEATURES if f not in found]
    if len(cantons) < MIN_CANTONS:
        gaps.append(f"mindestens {MIN_CANTONS} Kantone (nur {len(cantons)}: {', '.join(sorted(cantons))})")
    return gaps


def set_args(values):
    return [f"{path}={json.dumps(value, ensure_ascii=False, separators=(',', ':'))}"
            for path, value in values.items()]


def build_plan(vivaplan, common, entry, target):
    """Writes the plan of one persona with vivaplan set."""
    args = set_args(common) + set_args({"project.name": entry["title"]}) + set_args(entry["set"])
    proc = subprocess.run([vivaplan, "set", str(BASE), *args, "-o", str(target)],
                          capture_output=True, text=True)
    if proc.returncode != 0:
        sys.exit(f"{entry['id']}: vivaplan set failed:\n{proc.stdout}{proc.stderr}")


def describe(entry, plan):
    lines = [f"# {entry['title']}", "", f"Persona `{entry['id']}` der KI-Durchsicht (#295). Alle Daten sind erfunden.",
             "", "## Lebenslage", "", entry["situation"], ""]
    if entry.get("children", 0) > 0:
        lines += [f"Kinder: {entry['children']}. VivaPlan kennt keine Kinder; sie stecken in den Ausgaben und "
                  "einmaligen Beträgen der Planung.", ""]
    lines += ["## Was man erwartet", ""] + [f"- {e}" for e in entry["expectations"]]
    feats = [f for f in FEATURES if f in features(plan, entry)]
    lines += ["", "## Merkmale", "", ", ".join(feats) + f"; Kanton {canton(plan)}", ""]
    return "\n".join(lines)


def generate(out=OUT, vivaplan=None, table=None):
    """Writes <id>.vplan and <id>.md for every persona of the table into out."""
    table = table or load_table()
    vivaplan = binary(vivaplan)
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    ids = [e["id"] for e in table["personas"]]
    if len(set(ids)) != len(ids):
        sys.exit("personas.json: duplicate id")
    with tempfile.TemporaryDirectory() as tmp:
        for entry in table["personas"]:
            plan_file = pathlib.Path(tmp) / f"{entry['id']}.vplan"
            build_plan(vivaplan, table.get("common", {}), entry, plan_file)
            (out / plan_file.name).write_bytes(plan_file.read_bytes())
            plan = json.loads(plan_file.read_text(encoding="utf-8"))
            (out / f"{entry['id']}.md").write_text(describe(entry, plan), encoding="utf-8")
    for old in list(out.glob("*.vplan")) + list(out.glob("*.md")):
        if old.stem not in ids:
            old.unlink()
    return ids


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", default=str(OUT))
    parser.add_argument("--vivaplan")
    args = parser.parse_args(argv)
    ids = generate(args.out, args.vivaplan)
    print(f"{len(ids)} personas in {args.out}")


if __name__ == "__main__":
    main()
