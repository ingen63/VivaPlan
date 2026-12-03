#!/usr/bin/env python3
"""AI review of the personas (#386, part of #295): run the sessions, check the reports, write the summary.

Only the standard library. Called by run.sh (subcommand run) and summary.sh (subcommand summary).
"""

import argparse
import concurrent.futures
import datetime
import json
import os
import pathlib
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import personas  # noqa: E402

SCHEMA = HERE / "bericht.schema.json"
GUIDE = HERE / "pruefanleitung.md"
TARGET = personas.ROOT / "local" / "ki-durchsicht"
SERVER = "vivaplan"
# #386/AK4: built-in tools that change or run anything; also refused explicitly besides --tools "".
FORBIDDEN = ["Bash", "Edit", "Write", "NotebookEdit"]
RATINGS = ["Fehler wahrscheinlich", "fraglich", "Darstellung"]
RUN_SUFFIX = ".lauf.json"


# ---------------------------------------------------------------- schema (#386/AK2)

def load_schema(path=SCHEMA):
    return json.loads(pathlib.Path(path).read_text(encoding="utf-8"))


def cli_schema_text(schema=None):
    """Schema for `claude --json-schema`: without `$schema`, whose draft 2020-12 meta schema the CLI does not know."""
    return json.dumps({k: v for k, v in (schema or load_schema()).items() if k != "$schema"}, ensure_ascii=False)


def validate(value, schema, path="bericht"):
    """Errors of `value` against the subset of JSON Schema that bericht.schema.json uses; empty if valid."""
    kind = schema.get("type")
    types = {"object": dict, "array": list, "string": str}
    if kind and not isinstance(value, types[kind]):
        return [f"{path}: {kind} erwartet"]
    errors = []
    if "enum" in schema and value not in schema["enum"]:
        errors.append(f"{path}: «{value}» nicht erlaubt, erlaubt: {', '.join(schema['enum'])}")
    if kind == "string":
        if len(value) < schema.get("minLength", 0):
            errors.append(f"{path}: leer")
        if "pattern" in schema and not re.search(schema["pattern"], value):
            errors.append(f"{path}: «{value}» passt nicht zu {schema['pattern']}")
    elif kind == "array":
        for i, item in enumerate(value):
            errors += validate(item, schema.get("items", {}), f"{path}[{i}]")
    elif kind == "object":
        props = schema.get("properties", {})
        errors += [f"{path}.{k}: fehlt" for k in schema.get("required", []) if k not in value]
        if schema.get("additionalProperties") is False:
            errors += [f"{path}.{k}: unbekanntes Feld" for k in value if k not in props]
        for k, sub in props.items():
            if k in value:
                errors += validate(value[k], sub, f"{path}.{k}")
    return errors


def check_report(report, schema=None):
    return validate(report, schema or load_schema())


# ---------------------------------------------------------------- session (#386/AK3, AK4)

def mcp_config(vivaplan, folder, beta_token=None):
    """#386/AK4: the only MCP server of the session: vivaplan mcp, read-only, the copy of the personas released."""
    args = ["mcp", "--read-only", "--allow-dir", str(folder)]
    if beta_token:
        args.append(f"--beta-token={beta_token}")
    return {"mcpServers": {SERVER: {"command": str(vivaplan), "args": args}}}


def claude_args(config_path, model, budget, schema_text):
    """#386/AK4: `claude -p` without built-in tools, only the tools of vivaplan mcp, nothing else allowed."""
    return [
        "-p", "--output-format", "json", "--no-session-persistence",
        "--model", model, "--max-budget-usd", str(budget),
        "--tools", "",
        "--disallowedTools", *FORBIDDEN,
        "--strict-mcp-config", "--mcp-config", str(config_path),
        "--allowedTools", f"mcp__{SERVER}",
        "--permission-mode", "dontAsk",
        "--json-schema", schema_text,
    ]


def prompt(persona_id, plan_path, guide=GUIDE):
    description = (personas.OUT / f"{persona_id}.md").read_text(encoding="utf-8")
    return (
        f"{pathlib.Path(guide).read_text(encoding='utf-8')}\n\n---\n\n"
        f"Plan der Persona: {plan_path}\n\n{description}\n\n---\n\n"
        f"Gib als Antwort nur den Bericht als JSON (persona: «{persona_id}»)."
    )


def resolve(names, table=None):
    """Persona ids for the given names (full id or prefix like p03); all without names."""
    ids = [e["id"] for e in (table or personas.load_table())["personas"]]
    if not names:
        return ids
    out = []
    for name in names:
        hits = [i for i in ids if i == name or i.startswith(name + "-") or i.startswith(name)]
        if len(hits) != 1:
            raise SystemExit(f"Persona «{name}»: {'unbekannt' if not hits else 'mehrdeutig'}")
        out.append(hits[0])
    return out


def prepare(out, vivaplan, beta_token=None):
    """Copy of the personas as the only released folder and the MCP configuration in the run folder."""
    out = pathlib.Path(out)
    copy = out / "personas"
    if copy.exists():
        shutil.rmtree(copy)
    shutil.copytree(personas.OUT, copy)
    config = out / "mcp.json"
    config.write_text(json.dumps(mcp_config(vivaplan, copy.resolve(), beta_token), indent=2) + "\n", encoding="utf-8")
    return copy.resolve(), config


def extract(output):
    """The report from the JSON output of `claude -p`: structured output or the JSON in the result text."""
    if isinstance(output.get("structured_output"), dict):
        return output["structured_output"]
    text = output.get("result") or ""
    start, end = text.find("{"), text.rfind("}")
    if start < 0 or end < start:
        raise ValueError("kein JSON in der Antwort")
    return json.loads(text[start:end + 1])


def run_one(persona_id, out, opts):
    """One session: writes the report and the run info (costs, duration, validity) of the persona."""
    out = pathlib.Path(out)
    plan = out / "personas" / f"{persona_id}.vplan"
    cmd = [opts["claude"], *claude_args(out / "mcp.json", opts["model"], opts["budget"], opts["schema_text"]),
           prompt(persona_id, plan.resolve())]
    info = {"persona": persona_id, "modell": opts["model"], "kosten_usd": None, "dauer_s": None, "fehler": []}
    with tempfile.TemporaryDirectory(prefix="ki-durchsicht-") as cwd:  # no CLAUDE.md of the project
        started = datetime.datetime.now()
        proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
        info["dauer_s"] = round((datetime.datetime.now() - started).total_seconds(), 1)
    try:
        output = json.loads(proc.stdout)
        info["kosten_usd"] = output.get("total_cost_usd")
        if output.get("duration_ms") is not None:
            info["dauer_s"] = round(output["duration_ms"] / 1000, 1)
        report = extract(output)
        info["fehler"] = check_report(report)
        (out / f"{persona_id}.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n",
                                                encoding="utf-8")
    except (ValueError, AttributeError) as e:
        info["fehler"] = [f"Antwort nicht lesbar: {e}", proc.stderr.strip()[-500:]]
    info["gueltig"] = not info["fehler"]
    (out / f"{persona_id}{RUN_SUFFIX}").write_text(json.dumps(info, ensure_ascii=False, indent=2) + "\n",
                                                   encoding="utf-8")
    return info


def run(ids, out, opts, jobs):
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, jobs)) as pool:
        results = list(pool.map(lambda i: run_one(i, out, opts), ids))
    for r in results:
        cost = "?" if r["kosten_usd"] is None else f"{r['kosten_usd']:.2f}"
        state = "gültig" if r["gueltig"] else "ungültig: " + "; ".join(r["fehler"][:2])
        print(f"{r['persona']}: {state}, {r['dauer_s']} s, USD {cost}")
    return results


# ---------------------------------------------------------------- summary (#386/AK5)

def read_folder(folder, schema=None):
    """Valid reports, invalid ones (with errors) and run infos of a run folder."""
    folder = pathlib.Path(folder)
    schema = schema or load_schema()
    reports, invalid, runs = [], [], []
    for path in sorted(folder.glob("p[0-9][0-9]-*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        if path.name.endswith(RUN_SUFFIX):
            runs.append(data)
            continue
        errors = check_report(data, schema)
        (invalid.append((path.name, errors)) if errors else reports.append(data))
    return reports, invalid, runs


def group(reports):
    """Equal findings across personas merged by area and key; the most severe rating counts."""
    groups = {}
    for report in reports:
        for f in report["befunde"]:
            g = groups.setdefault((f["bereich"], f["schluessel"]), {"befunde": [], "personas": []})
            g["befunde"].append((report["persona"], f))
            if report["persona"] not in g["personas"]:
                g["personas"].append(report["persona"])
    for g in groups.values():
        g["einstufung"] = min((f["einstufung"] for _, f in g["befunde"]), key=RATINGS.index)
    return sorted(groups.items(), key=lambda kv: (RATINGS.index(kv[1]["einstufung"]), -len(kv[1]["personas"]), kv[0]))


def cell(text):
    return str(text).replace("|", "\\|").replace("\n", " ")


def summary_text(folder, reports, invalid, runs):
    lines = [f"# Zusammenfassung der KI-Durchsicht {pathlib.Path(folder).name}", ""]
    cost = sum(r["kosten_usd"] or 0 for r in runs)
    lines += [f"Berichte: {len(reports)} gültig, {len(invalid)} ungültig. Kosten: USD {cost:.2f}.", "",
              "Spalte «Entscheid» je Befund ausfüllen: Issue / richtig / verwerfen. Verworfene Befunde mit Begründung",
              "in `tools/ki-durchsicht/pruefanleitung.md` unter «Bekannte Fehlalarme» aufnehmen.", ""]
    groups = group(reports)
    number = 0
    for rating in RATINGS:
        part = [g for g in groups if g[1]["einstufung"] == rating]
        lines += [f"## {rating} ({len(part)})", ""]
        if not part:
            lines += ["Keine.", ""]
            continue
        lines += ["| Nr | Bereich | Schlüssel | Befund | Personas | Belege | Entscheid |",
                  "| --- | --- | --- | --- | --- | --- | --- |"]
        for (area, key), g in part:
            number += 1
            proofs = "<br>".join(
                f"{p}: {cell(f['stelle'])}: {cell(f['beobachtet'])}, erwartet {cell(f['erwartet'])} "
                f"({cell(f['begruendung'])})" for p, f in g["befunde"])
            lines.append(f"| {number} | {area} | `{key}` | {cell(g['befunde'][0][1]['titel'])} | "
                         f"{', '.join(g['personas'])} | {proofs} |  |")
        lines.append("")
    lines += runs_table(runs, invalid)
    return "\n".join(lines).rstrip() + "\n"


def runs_table(runs, invalid):
    lines = []
    if invalid:
        lines += ["## Ungültige Berichte", ""]
        lines += [f"- `{name}`: {'; '.join(errors)}" for name, errors in invalid] + [""]
    if runs:
        lines += ["## Läufe", "", "| Persona | Modell | Dauer (s) | Kosten (USD) | gültig |", "| --- | --- | --- | --- | --- |"]
        for r in runs:
            cost = "" if r.get("kosten_usd") is None else f"{r['kosten_usd']:.2f}"
            lines.append(f"| {r['persona']} | {r.get('modell', '')} | {r.get('dauer_s', '')} | {cost} | "
                         f"{'ja' if r.get('gueltig') else 'nein'} |")
        lines.append("")
    return lines


def summary(folder):
    reports, invalid, runs = read_folder(folder)
    path = pathlib.Path(folder) / "zusammenfassung.md"
    path.write_text(summary_text(folder, reports, invalid, runs), encoding="utf-8")
    return path


# ---------------------------------------------------------------- command line

def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run", help="Sessions je Persona (run.sh)")
    r.add_argument("personas", nargs="*", help="Persona-Kennungen oder Präfixe (p03); ohne: alle")
    r.add_argument("-j", "--parallel", type=int, default=int(os.environ.get("KI_PARALLEL", "3")))
    r.add_argument("--modell", default=os.environ.get("KI_MODELL", "sonnet"))
    r.add_argument("--budget", default=os.environ.get("KI_BUDGET", "2"), help="Kostendeckel je Session in USD")
    r.add_argument("--ziel", help="Berichtsordner (Vorgabe local/ki-durchsicht/<Datum>)")
    r.add_argument("--vivaplan")
    r.add_argument("--trocken", action="store_true", help="nur Ordner, Konfiguration und Befehl zeigen")
    s = sub.add_parser("summary", help="Zusammenfassung eines Berichtsordners (summary.sh)")
    s.add_argument("ordner")
    c = sub.add_parser("check", help="einen Bericht gegen das Schema prüfen")
    c.add_argument("bericht")
    args = parser.parse_args(argv)
    if args.cmd == "summary":
        print(summary(args.ordner))
    elif args.cmd == "check":
        errors = check_report(json.loads(pathlib.Path(args.bericht).read_text(encoding="utf-8")))
        print("\n".join(errors) or "gültig")
        sys.exit(1 if errors else 0)
    else:
        main_run(args)


def main_run(args):
    ids = resolve(args.personas)
    out = pathlib.Path(args.ziel or TARGET / datetime.date.today().isoformat())
    out.mkdir(parents=True, exist_ok=True)
    _, config = prepare(out, personas.binary(args.vivaplan), os.environ.get("VIVAPLAN_BETA_TOKEN"))
    opts = {"claude": os.environ.get("KI_CLAUDE", "claude"), "model": args.modell, "budget": args.budget,
            "schema_text": cli_schema_text()}
    if args.trocken:
        print(f"Ordner: {out}\nPersonas: {', '.join(ids)}")
        print(shlex.join([opts["claude"], *claude_args(config, args.modell, args.budget, "<schema>"), "<prompt>"]))
        return
    results = run(ids, out, opts, args.parallel)
    print(f"Berichte in {out}; Zusammenfassung: tools/ki-durchsicht/summary.sh {out}")
    sys.exit(0 if all(r["gueltig"] for r in results) else 1)


if __name__ == "__main__":
    main()
