# KI-Durchsicht typischer Haushalte (#295)

Erfundene Haushalte (Personas), die eine KI-Session rechnet und kritisch durchsieht: Personas (#385), Prüfanleitung,
Ablaufskript und Zusammenfassung (#386).

## Personas

- `personas.json`: die Tabelle, Quelle aller Personas. Alle Daten sind erfunden.
  - `common`: Feldpfad → Wert, gilt für alle Personas (Steuern nach Wohnort, kantonale Abzüge).
  - `personas`: je Persona
    - `id`: Dateiname, `pNN-<stichworte>-<kanton>`;
    - `title`: Name der Planung;
    - `situation`: Lebenslage;
    - `expectations`: was man erwartet (Liste);
    - `children`: Zahl der Kinder (VivaPlan kennt keine Kinder; sie stecken in den Ausgaben und einmaligen Beträgen);
    - `tags`: nur «Notverkauf» und «knappes Budget», die die Planung allein nicht zeigt; der Test prüft sie mit
      `vivaplan run` (Notverkauf bzw. aufgebrauchtes Vermögen);
    - `set`: Feldpfad → Wert (JSON) für `vivaplan set`, auf Basis von `crates/engine/assets/new.vplan`.
- `personas.py`: erzeugt `personas/<id>.vplan` und `personas/<id>.md` neu; ein zweiter Lauf ergibt dieselben Dateien,
  Dateien nicht mehr aufgeführter Personas entfernt es. Aufruf aus dem Projektordner:

  ```bash
  python3 tools/ki-durchsicht/personas.py
  ```

- `personas/`: die erzeugten Dateien, nicht von Hand ändern.

Die übrigen Merkmale (Zivilstand, Wohnen, Zeitpunkt der Pensionierung, Art des Bezugs, Grösse des Vermögens,
Pflegeheim, Kanton) leitet `personas.py` aus der Planung ab:

| Merkmal | Regel |
| --- | --- |
| ledig, verheiratet, Konkubinat | `household.married`; unverheiratet mit zwei Personen: Konkubinat |
| Miete, Eigenheim, mehrere Liegenschaften | Liegenschaften mit Status `owned`/`planned`: keine (nur Miete), eine, mehrere |
| Pensionierung früh, regulär, aufgeschoben | aufgeschoben: AHV-Bezug nach 65; früh: Bezug Pensionskasse vor 64; sonst regulär |
| Kapital-, Renten-, gemischter Bezug | Kapitalanteil aller Pensionskassen: alle 100 %, alle 0 %, sonst gemischt |
| kleines, mittleres, grosses Vermögen | freies Vermögen und Säule 3a: unter 200 000, bis unter 1 Mio., ab 1 Mio. |
| Pflegeheim | eine Person hat einen Pflegeheim-Eintritt |

Eine weitere Persona (Erweiterung auf 20–30, #295) ist eine neue Zeile in `personas.json`, danach `personas.py`
laufen lassen. Tests: `python3 -m unittest -q tools/test_ki_durchsicht.py` (auch in `make test-quiet`).

## Durchsicht (#386)

- `pruefanleitung.md`: was die Session prüft, was ein Befund braucht, Einstufung, «Bekannte Fehlalarme». Verworfene
  Befunde einer Zusammenfassung kommen mit Begründung in diese Tabelle.
- `bericht.schema.json`: Schema des Berichts je Persona; `beispiel-bericht.json` zeigt das Format (erfunden). Ein Befund
  ohne Zahl in `beobachtet` ist ungültig. Prüfen: `python3 tools/ki-durchsicht/durchsicht.py check <bericht.json>`.
- `run.sh [<persona>…]`: je Persona eine Session `claude -p` (ohne Angabe alle; Kennung oder Präfix wie `p03`).
  Optionen: `-j N` parallel (Vorgabe 3, `KI_PARALLEL`), `--modell` (Vorgabe `sonnet`, `KI_MODELL`), `--budget` Kostendeckel
  je Session in USD (Vorgabe 2, `KI_BUDGET`), `--ziel <Ordner>`, `--trocken` (nur Ordner, Konfiguration und Befehl).
  Ergebnis in `local/ki-durchsicht/<Datum>/`: `<id>.json` (Bericht), `<id>.lauf.json` (Modell, Kosten, Dauer, gültig),
  `personas/` (Kopie), `mcp.json`.
- Abschottung der Session: keine eingebauten Werkzeuge (`--tools ""`), Bash, Edit, Write und NotebookEdit verboten, als
  einziger MCP-Server `vivaplan mcp --read-only --allow-dir <Kopie der Personas>` (`--strict-mcp-config`), nur dessen
  Werkzeuge erlaubt (`--permission-mode dontAsk`), Arbeitsordner ausserhalb des Projekts. Verlangt `vivaplan mcp` während
  der Beta ein Token, gibt `VIVAPLAN_BETA_TOKEN` es weiter.
- `summary.sh <Ordner>`: legt gleiche Befunde (gleicher Bereich und Schlüssel) über Personas zusammen, ordnet nach
  Einstufung (die schwerste zählt) und schreibt `zusammenfassung.md` mit leerer Spalte «Entscheid» (Issue / richtig /
  verwerfen), dazu ungültige Berichte und Kosten der Läufe.
- `durchsicht.py`: die Logik der Skripte, nur Standardbibliothek. Tests ohne KI: `tools/test_ki_durchsicht_lauf.py`
  (ersetzt `claude` über `KI_CLAUDE` durch ein Ersatzskript).

`claude -p` ist ein Entwicklungswerkzeug, kein Teil von App, Rechenkern oder `vivaplan mcp` (#213 gilt nicht für das
Skript). Ein Lauf braucht Netz und kostet Geld.

```bash
tools/ki-durchsicht/run.sh p01
tools/ki-durchsicht/summary.sh local/ki-durchsicht/2026-12-03
```
