# Abnahmeliste

Stand 14.11.2026 (#97), nachgeführt am 15.11.2026 mit der Sammelprüfung aller Funktions-Issues am 17.12.2026 mit der Abnahme vor 1.0 (#455; siehe Spalte «Geprüft») und am 20.12.2026 mit den Vermerken für 1.0 (#455 AK1). Die Liste nennt die Abnahmekriterien aller umgesetzten Issues und schätzt ein, ob sie zum
heutigen Funktionsstand noch passen. Sie ist die Grundlage für Einzelprüfungen: Claude prüft auf Anweisung ein Issue oder
ein Kriterium und trägt das Ergebnis in der Spalte «Geprüft» ein.

## Auswahl

Einbezogen sind alle geschlossenen Issues und alle offenen Issues mit dem Label `implemented`. Nicht einbezogen sind nur
offene Issues ohne `implemented` (noch nicht umgesetzt). Die Issues stehen nach Nummer (`#115`); alte IDs wie `FEA-…` aus
der Git-Historie führt `docs/ISSUE-IDS.md` auf die Nummer. Abfrage zum Nachführen:

```bash
gh issue list --state all --limit 500 --json number,title,state,labels,body,comments \
  | jq '[.[] | select(.state == "CLOSED" or (.labels | map(.name) | index("implemented")))] | sort_by(.number)'
```

Kriterien sind die Häkchen im Abschnitt «Abnahmekriterien» des Issues, gezählt in ihrer Reihenfolge (`AK2` = zweites
Häkchen); ohne diesen Abschnitt alle Häkchen im Text. Kriterien, die später in einem Kommentar dazukamen, stehen mit dem
Vermerk «(Kommentar)» in der Liste. Änderungen an Kriterien per Kommentar sind in der Einschätzung genannt.

## Spalten

- **Im Issue:** Häkchen im Issue (☑ abgehakt, ☐ offen).
- **Einschätzung:** **gilt** (passt zum heutigen Stand, allenfalls mit Hinweis auf geänderte Namen oder Pfade),
  **überholt** (ein späteres Issue oder eine spätere Entscheidung hat das Verhalten geändert; der Grund steht dabei) oder
  **unklar** (braucht einen Entscheid).
- **Test:** Tests, die das Kriterium mit seiner Kennung nennen (`#Nr/AKn` im Kommentar, `issue_Nr_akn_…` im Rust-Testnamen, in `e2e/`
  auch als `AKn` innerhalb eines Blocks mit der Issue-Nummer). Tests, die nur das Issue nennen, stehen beim Issue. Die Zeilennummern
  gelten für den Stand dieser Liste.
- **Geprüft:** Datum und Ergebnis der letzten Prüfung: `ok` (Test oder Durchsicht belegt das Kriterium), `teilweise: …`
  (nur ein Teil belegt), `überholt, nicht geprüft`, `Fehler: …` oder `nicht geprüft: …` (kein Test, keine Durchsicht möglich;
  braucht eine Prüfung von Hand oder einen neuen Test). Die Sammelprüfung vom 15.11.2026 (#3 bis #94) stützt sich auf
  den grünen Lauf aller Testsuiten (612 Rust, 156 e2e, 14 UI-Unit, 9 Berichtswerkzeuge) und auf die Durchsicht von
  Dateien und Hilfetexten; die Desktop-App und GitHub-Workflows wurden dabei nicht gestartet.

## Vorgehen bei der Einzelprüfung

1. Anweisung zum Beispiel «Prüfe #55» oder «Prüfe #55/AK4».
2. Claude prüft das Kriterium am heutigen Stand: vorhandenen Test laufen lassen, sonst in der Oberfläche oder im Code
   nachsehen. Bei «überholt» wird nur geprüft, ob das neue Verhalten gilt.
3. Claude trägt das Ergebnis in den Spalten «Test» und «Geprüft» ein, schreibt einen Kommentar ins Issue, hakt erfüllte
   Kriterien dort ab und schliesst das Issue, wenn alle erfüllt sind (`CLAUDE.md`, Ablauf Schritt 6). Kriterien werden
   nicht geändert.
4. Ein Fehler wird als neues Issue vorgeschlagen (Label `bug`, `found: acceptance`). Ein überholtes Kriterium bekommt
   auf Wunsch einen Kommentar im Issue.

## Übersicht

Stand 17.12.2026 (Abnahme vor 1.0, #455). Grundlage: voller Lauf `make test-quiet` (1947 Rust-Tests und Prüfskripte grün),
UI-Unit (54 grün), e2e lokal (547 grün), Nachtlauf «Test quality» 50011549520 auf 8e44178 (alle Jobs grün, darunter e2e mit 547 Tests, Windows,
macOS, Fuzz), gezielte Tests je Issue, Durchsicht von Hilfe (de/en/fr/it), `docs/BESCHREIBUNG.md` und Code. Die Desktop-App
selbst wurde nicht gestartet; was nur von Hand prüfbar ist, steht unten.

Nachgeführt am 20.12.2026 (#455): Jedes Issue dieser Liste trägt einen «Vermerk 1.0» mit dem offenen Kriterium und dem
Grund; #40 ist ins Archiv verschoben (alle Kriterien ok). Nach der Handprüfung in der App (Version 1.0.0) sind auch
#27, #29 und #30 im Archiv.

| | Anzahl |
|---|---|
| Issues in dieser Liste | 19 (davon 7 offen: #327, #328, #496, #498, #500, #501, #502) |
| Kriterien in dieser Liste | 117 |
| davon geprüft: teilweise | 25 |
| davon nicht geprüft (von Hand, lange Läufe) | 11 |
| im Issue nicht abgehakt | 17 |
| Issues im Archiv (`docs/ABNAHME-ARCHIV.md`) | 433 |

Am 17.12.2026 ins Archiv verschoben (alle Kriterien belegt oder begründet überholt): #7, #13, #15, #18, #20, #25, #28,
#31, #32, #34, #37, #41, #46, #57, #59, #60, #61, #70, #71, #72, #74, #75, #77, #78, #79, #80, #85, #86, #88, #89, #94,
#97, #116, #119, #132, #188, dazu #453, #456, #457, #465.

Am 19./20.12.2026 nach der Einzelprüfung ins Archiv eingetragen (Gruppe aus der KI-Abnahme): #481 bis #489; dazu #490.

Am 20.12.2026 nach der Handprüfung von #467/AK9 ins Archiv verschoben: #11, #42, #50, #52, #54, #69, #76, #90, #467.

Am 28.12.2026 nach der Einzelprüfung ins Archiv eingetragen: #497, #499, #503.

## Offene Punkte (Stand 20.12.2026)

### Von Hand

Entscheid vom 20.12.2026 (#455 AK3): Die Prüfungen in der App (#27 AK6, #29 AK2, #30 AK2) kommen vor 1.0 (am 20.12.2026
von Hand geprüft, ok); die KI in
anderen Programmen, #321 AK1–AK7 und der volle Mutationslauf (`mutation-full.yml`) sind auf nach 1.0 verschoben.

- **KI in anderen Programmen:** #208 AK5 (Skill in Claude Code ohne KI-Server), #210 AK8 (LM Studio), #213 AK1
  (`.mcpb` in Claude Desktop installieren), #269 AK6 (neue Planung über die KI in Claude Desktop). #208, #210 und #213 sind
  im Issue abgehakt, aber ohne festgehaltenes Ergebnis (`docs/QA.md` verlangt es); #269 ist geschlossen mit offenem AK6.

### Lange Läufe oder Belege

- `mutation-full.yml` ist nie gelaufen: #43 AK5, #44 AK6, #48 AK3. Start von Hand auf GitHub, mehrere Stunden.
- #38 AK2–AK4, #39 AK1/AK4, #40 AK1, #43 AK3/AK4/AK6: Laufzeiten und Vergleiche stehen nicht im Issue.
- #35 AK3, #36 AK4: Die Abdeckungsschwelle ist im Code gesetzt, ein Fehlschlag wurde nie erprobt.

### Warten auf andere Issues

- #327 AK1/AK4/AK5, #328 AK2/AK3/AK5: warten auf #324/#325 (Entscheid 16.12.2026: «Später»).
- #20 AK4: Regressionstest seit #463 (`issue_463_ak1_…`).

### Entscheide vom 16.12.2026 (#455 AK2, AK4), vermerkt

- #102 / #85 AK3: 5 s für den Hauptlauf, in CI die Grenze aus #226; #85 AK3 damit ok (Archiv).
- #61 AK5: nicht wieder geöffnet; geprüft am 17.12.2026, ok (Archiv).
- #19 K3: überholt durch #69. #50 AK5: überholt durch #51.
- #39 AK1/AK2: sinngemäss für den Push-Lauf und `make coverage-diff`; AK2 ok, AK1 teilweise.
- #20 AK4: über die Kommandozeile geprüft, Test folgt mit #463 (Archiv).
- #327 AK1 (Regionen), AK4, AK5 und #328 AK2, AK3, AK5: verschoben bis #324/#325.

### Fehler aus der Prüfung (gesammelt in #467)

Behoben in d66e06a, geprüft am 17.12.2026 (AK1–AK8 ok, AK9 von Hand, siehe Abschnitt #467 unten).

- **Hilfe nach #341/#52/#54 nicht nachgeführt:** `10-editor.md:65/67` («5 Jahre vor dem AHV-Bezug» statt Referenzalter),
  `50-ergebnisse.md:167` (Wechsel der Amortisation «im AHV-Bezug»), `50-ergebnisse.md:148` («3a nur bei indirekter
  Amortisation sichtbar»), `10-editor.md:298` (Reserve «6 Monate bis zur Pensionierung»); je de/en/fr/it. Betrifft #50,
  #52, #54.
- **Oberfläche 3a nach #341:** Texte in `de.json` (`pillar3a.*`, `mortgage.indirectHint`, `params.restAtAhv`) sagen
  «AHV-Bezug»; `editor.js` rechnet Beginn und Ende der 3a vom AHV-Meilenstein statt vom Referenzalter.
- **Parameter der «Eigenen Regel» im Vergleich:** `stratParams` in `compare.js` hat keinen Fall `custom` und zeigt
  Aktienanteil und Cash-Reserve des Plans (#11 AK2).
- **README:** «S&P 500 seit 1872, alles in CHF» (die CHF-Reihe beginnt 1922; #69 AK7); README en/fr/it nennen Pictet
  nicht (#90, #424).
- **Kleinigkeiten:** Abrufdatum des SARON fehlt in `QUELLEN.md` (#76 AK5); Vorlage `funktion.md` nennt die Kennung
  `#Nr/AKn` nicht (#42 AK5); Kommentar in `mutation-full.yml` veraltet (2 Minuten je Mutant, private Repos).

## Issues

Abgeschlossene Issues (geschlossen, alle Kriterien `ok` oder überholt) stehen in [ABNAHME-ARCHIV.md](ABNAHME-ARCHIV.md); die Übersicht oben zählt beide Dateien. Nach einer Einzelprüfung, die ein Issue abschliesst, wandert sein Abschnitt dorthin.

### #35 coverage.yml: Tauri-Abhängigkeiten fehlen auf dem Runner

[Issue #35](https://github.com/ingen63/VivaPlan/issues/35) · geschlossen · Umsetzung: nicht vermerkt

Vermerk 1.0 (20.12.2026): AK3 bleibt offen, nach 1.0: Ein Fehlschlag der Abdeckungsschwelle wurde nie erprobt; die Schwelle ist im Code gesetzt, kein Einfluss auf die App.

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #35/AK1 | Ein Lauf von `coverage.yml` auf GitHub ist grün (Engine und App). | ☑ | **gilt** | kein Test | 17.12.2026 ok sinngemäss: `coverage.yml` entfällt (#80); Job tests-coverage grün (CI-Lauf 50000334610) |
| #35/AK2 | Die Abhängigkeiten stehen an einer Stelle und werden von `coverage.yml` und `pakete.yml` gemeinsam verwendet, oder sind in beiden gleich. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Code: `.github/actions/linux-deps` in test-quality.yml und pakete.yml) |
| #35/AK3 | Sinkt die Abdeckung von Engine oder App unter 80 %, schlägt der Lauf fehl (einmal geprüft). | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: `--fail-under-lines` je Paket unter `bash -e` (Code); kein Fehlschlag wegen Abdeckung im Verlauf |
| #35/AK4 | Die Laufzeit des Workflows ist im Issue vermerkt. | ☑ | **gilt** | kein Test | 17.12.2026 überholt durch #80: `coverage.yml` entfällt; tests-coverage heute 12 min (Push), 19 min (Nacht) |

### #36 Einheitliche Mindestabdeckung 80 % je Paket

[Issue #36](https://github.com/ingen63/VivaPlan/issues/36) · geschlossen · Umsetzung: nicht vermerkt

Vermerk 1.0 (20.12.2026): AK4 bleibt offen, nach 1.0 (wie #35 AK3).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #36/AK1 | `test-quality.yml` prüft 80 % je Paket statt 92 % über alles. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Code, CI-Lauf 50011549520) |
| #36/AK2 | Hook, `coverage.yml`, `test-quality.yml`, `CLAUDE.md` und `TESTS.md` nennen dieselbe Schwelle. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht: Hook, Workflow, CLAUDE.md, TESTS.md) |
| #36/AK3 | Ein Pull Request, der Hook und `coverage.yml` besteht, besteht auch `test-quality.yml` bei der Abdeckung. | ☑ | **überholt**: durch die Arbeitsweise in `CLAUDE.md`: keine Pull Requests mehr, gearbeitet wird direkt auf `main`; sinngemäss für den Push prüfen. | kein Test | 17.12.2026 überholt (keine Pull Requests); sinngemäss ok: Hook und Push-Lauf lesen `tools/coverage-min` |
| #36/AK4 | Sinkt ein Paket unter 80 %, schlägt `test-quality.yml` fehl (einmal geprüft). | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: wie #35/AK3 |

### #38 Test-Agent: Mutationstest statt nur Abdeckung als Ziel

[Issue #38](https://github.com/ingen63/VivaPlan/issues/38) · geschlossen · Umsetzung: nicht vermerkt

Vermerk 1.0 (20.12.2026): AK2–AK4 bleiben offen, nach 1.0: Belege (Beispiellauf, Laufzeit des Hooks) fehlen im Issue; Werkzeug der Entwicklung, kein Einfluss auf die App.

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #38/AK1 | Die Anweisung `.claude/agents/rust-test-agent.md` enthält den Mutationslauf, das neue Ziel und das Verbot von Tests ohne Prüfung. | ☑ | **gilt** | kein Test (Datei geprüft: `.claude/agents/rust-test-agent.md`) | 15.11.2026 ok (Mutationslauf und «Keine Tests ohne Prüfung» stehen in der Anweisung) |
| #38/AK2 | Ein Beispiellauf mit einer absichtlich schwach getesteten Änderung im Rechenkern meldet einen missed Mutanten, und der Agent ergänzt einen Test, der ihn tötet. | ☑ | **gilt** | kein Test | 17.12.2026 nicht geprüft: einmaliger Beispiellauf des Agenten, nicht wiederholt (langer Mutationslauf) |
| #38/AK3 | Der Bericht des Agenten listet verbleibende missed Mutanten. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: Anweisung des Agenten verlangt die Liste (`.claude/agents/rust-test-agent.md`); kein Bericht eingesehen |
| #38/AK4 | Die Laufzeit des pre-push-Hooks ist gemessen und im Issue vermerkt. | ☑ | **gilt** | kein Test | 17.12.2026 nicht geprüft: Laufzeit des Hooks steht nicht im Issue (Doku-Lücke) |
| #38/AK5 | `TESTS.md` beschreibt das neue Vorgehen. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (Mutationstest ist beschrieben) |

### #39 Abdeckung des geänderten Codes im Pull Request anzeigen

[Issue #39](https://github.com/ingen63/VivaPlan/issues/39) · geschlossen · Umsetzung: nicht vermerkt

Vermerk 1.0 (20.12.2026): AK1 und AK4 bleiben teilweise, nach 1.0: gelten sinngemäss für den Push-Lauf und `make coverage-diff` (Entscheid 16.12.2026).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #39/AK1 | Ein Pull Request mit neuem, ungetestetem Code zeigt in der Lauf-Zusammenfassung einen Diff-Abdeckungswert unter 100 % und die nicht abgedeckten Zeilen. | ☑ | **gilt**: Pull Requests werden nicht mehr verwendet (`CLAUDE.md`); sinngemäss für den Push und lokal mit `make coverage-diff` prüfen. | kein Test | 17.12.2026 teilweise: sinngemäss für den Push; `coverage_diff.py` lokal mit Beispiel ok, Schritt im Push-Lauf vorhanden |
| #39/AK2 | Ein Pull Request ohne Rust-Änderungen zeigt «keine Rust-Änderungen». | ☑ | **gilt**: Wie AK1. | kein Test | 17.12.2026 ok (CI-Lauf 50000334610, Übersichtsseite) |
| #39/AK3 | Die Diff-Abdeckung lässt den Lauf nicht fehlschlagen. | ☑ | **gilt** | kein Test (Datei geprüft: `.github/workflows/test-quality.yml`) | 15.11.2026 ok (Schritt mit continue-on-error) |
| #39/AK4 | Der lokale Befehl liefert dasselbe Ergebnis. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 17.12.2026 teilweise: `make coverage-diff` und Workflow nutzen dasselbe Skript; Ergebnisse nicht verglichen |
| #39/AK5 | `TESTS.md` und `CLAUDE.md` nennen die Diff-Abdeckung und dass die 80 % eine Untergrenze sind. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (TESTS.md und CLAUDE.md nennen es) |

### #43 Mutationstests beschleunigen (Timeout, schwere Tests, Shards)

[Issue #43](https://github.com/ingen63/VivaPlan/issues/43) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/all.rs:1](../crates/engine/tests/all.rs#L1), [engine/tests/all.rs:54](../crates/engine/tests/all.rs#L54)

Vermerk 1.0 (20.12.2026): AK3–AK6 bleiben offen, nach 1.0: Messungen fehlen im Issue, `mutation-full.yml` auf nach 1.0 verschoben (Entscheid #455 AK3).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #43/AK1 | `.cargo/mutants.toml` setzt den Timeout; ein Mutant mit Endlosschleife bricht nach der Höchstdauer ab. | ☑ | **gilt** | kein Test (Datei geprüft: `.cargo/mutants.toml`) | 17.12.2026 ok (Code `.cargo/mutants.toml`, Zeitgrenze max(60 s, 3×)) |
| #43/AK2 | Mutationsläufe verwenden das eigene nextest-Profil ohne die schweren Tests; `make test` führt sie weiterhin aus. | ☑ | **gilt** | kein Test (Datei geprüft: `.config/nextest.toml`) | 15.11.2026 ok (Profil mutants; make test führt alle aus (612)) |
| #43/AK3 | Voller Lauf lokal (`make mutants`): Wanduhrzeit vorher und nachher im Issue, Ziel unter 8 h. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: 86 min laut TESTS.md (vorher 24 h); Wert steht nicht im Issue |
| #43/AK4 | `--in-diff` für eine mittlere Änderung (50–100 Zeilen im Rechenkern) dauert lokal unter 10 min. | ☑ | **gilt** | kein Test | 17.12.2026 nicht geprüft: keine Messung von `--in-diff`, lokaler Lauf nötig |
| #43/AK5 | `mutation-full.yml` läuft auf GitHub mit allen Shards innerhalb der Zeitgrenze durch. | ☑ | **gilt** | kein Test | 17.12.2026 nicht geprüft: `mutation-full.yml` lief in diesem Repository nie (Start von Hand, mehrere Stunden) |
| #43/AK6 | Vergleich vorher/nachher: Anteil erkannter Mutanten und Liste neu nicht erkannter Mutanten im Issue. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: Ergebnis in TESTS.md, kein Vergleich im Issue |
| #43/AK7 | `TESTS.md` beschreibt Timeout, Profil und ausgenommene Tests. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok |

### #44 App umbenennen: RetirementPlanner → VivaPlan (im bestehenden Repository, GitHub-Repository am Schluss umbenennen)

[Issue #44](https://github.com/ingen63/VivaPlan/issues/44) · geschlossen · Umsetzung: `0b67d93` (altes Repository) · Tests zum Issue ohne Kriterium: [engine/tests/legacy_format.rs:1](../crates/engine/tests/legacy_format.rs#L1), [engine/tests/legacy_format.rs:102](../crates/engine/tests/legacy_format.rs#L102) (+2)

Vermerk 1.0 (20.12.2026): AK1 und AK6 bleiben teilweise, nach 1.0: AK6 braucht den vollen Mutationslauf (verschoben, #455 AK3); alte Namen nur an markierten Stellen.

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #44/AK1 | Die Suche ohne Beachtung der Gross- und Kleinschreibung nach `retirement`, `rplan` und `pensionsplaner` findet nur noch markierte `legacy`-Stellen und die im Bericht genannten fachlichen Begriffe. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: alte Namen nur an markierten Legacy-Stellen; «retirement» ist seit #166 englischer Fachbegriff |
| #44/AK2 | Die App startet als «VivaPlan»: Dock, Programmmenü, About-Dialog, Fenstertitel `VivaPlan - ‹Dateiname›`. | ☑ | **gilt** | [app/src/main.rs:1791](../crates/app/src/main.rs#L1791) | 15.11.2026 ok (Test grün) |
| #44/AK3 | Eine `.rplan`-Datei öffnet mit identischen Werten; «Speichern unter» schlägt `.vplan` vor; die `.vplan` öffnet wieder und ergibt dieselben Ergebnisse; die `.rplan` ist unverändert (Prüfsumme). | ☑ | **gilt** | [app/src/main.rs:1731](../crates/app/src/main.rs#L1731), [engine/tests/legacy_format.rs:82](../crates/engine/tests/legacy_format.rs#L82) | 15.11.2026 ok (Test grün) |
| #44/AK4 | Beim ersten Start werden die App-Daten aus dem alten Datenordner übernommen; der alte Ordner existiert danach noch. | ☑ | **gilt** | [app/src/migrate.rs:92](../crates/app/src/migrate.rs#L92) | 15.11.2026 ok (Test grün) |
| #44/AK5 | Ein Doppelklick auf eine `.vplan`-Datei im Finder öffnet VivaPlan. | ☑ | **gilt** | [app/src/main.rs:1803](../crates/app/src/main.rs#L1803) | 15.11.2026 ok (Test grün) |
| #44/AK6 | Alle Tests sind grün (`make test`, Oberflächentests, Rauchtest), Golden-Ergebnisse unverändert, ein Release-Build läuft durch, alle GitHub-Workflows laufen mit den neuen Paketnamen. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: Tests, Rauchtest, Release-Build (CI-Lauf 49080143834) grün; `mutation-full.yml` nie gelaufen |
| #44/AK7 | Die Git-Historie umbenannter Dateien bleibt erhalten (`git log --follow`). | ☑ | **überholt**: durch #26: Das öffentliche Repository beginnt mit einem einzigen Commit; die Historie liegt nur im alten, privaten Repository. | kein Test | 15.11.2026 überholt, nicht geprüft |
| #44/AK8 | Das GitHub-Repository heisst `VivaPlan`, `origin` zeigt auf die neue Adresse, Push und Workflows funktionieren, im Repository verweist nichts mehr auf `RetirementPlanning` (ausser Weiterleitungs-Hinweis, falls gewünscht). | ☑ | **gilt**: Seit #26 ist `ingen63/VivaPlan` ein neues Repository; das alte heisst wieder `RetirementPlanning` und bleibt privat. | kein Test | 17.12.2026 ok (Code: `origin` = ingen63/VivaPlan, Workflows laufen) |

### #48 Projektstruktur vereinfachen (Workspace mit crates/, docs/, tools/)

[Issue #48](https://github.com/ingen63/VivaPlan/issues/48) · geschlossen · Umsetzung: `faba2aa` (altes Repository)

Vermerk 1.0 (20.12.2026): AK2–AK4 bleiben teilweise, nach 1.0: AK3 braucht den vollen Mutationslauf (verschoben, #455 AK3); Abdeckung und Builds sind grün.

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #48/AK1 | `make test` läuft grün, die Golden-Dateien sind unverändert | ☑ | **gilt** | kein Test | 15.11.2026 ok (make test grün; Golden-Dateien seit #82 mit Summen ergänzt (begründet im Issue)) |
| #48/AK2 | Die Abdeckung von Engine und App erreicht weiterhin die Schwelle in `coverage-min`; `make coverage`, `make mutants` und `make report` laufen mit den neuen Pfaden | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: Abdeckung je Paket ≥ 80 % (CI 50011549520, App 80,4 %); make-Ziele `coverage`, `mutants` nicht lokal ausgeführt |
| #48/AK3 | Alle GitHub-Workflows (Abdeckung, Pakete, Mutationen, Testqualität) laufen mit den neuen Pfaden grün | ☐ | **gilt**: Im Issue nicht abgehakt; im neuen Repository mit `gh run list` prüfbar. | kein Test | 17.12.2026 teilweise: Testqualität und Pakete grün; `mutation-full.yml` nie gelaufen |
| #48/AK4 | Die Desktop-App lässt sich bauen und starten (`scripts/build-install.sh` bzw. dessen neuer Pfad, Git-Hook und Rauchtest `ui-smoke.sh` inbegriffen); die Oberflächentests laufen | ☑ | **gilt**: Das Skript heisst heute `tools/build-install.sh`. | kein Test | 17.12.2026 teilweise: App-Build (CI 49080143834), Rauchtest, e2e grün; `tools/build-install.sh` nicht geprüft |
| #48/AK5 | Die Engine enthält ihre Daten und Beispiele selbst; `cargo package -p <engine>` schlägt nicht an fehlenden Dateien fehl | ☑ | **gilt** | kein Test | 15.11.2026 ok (`cargo package -p vivaplan-engine --allow-dirty --offline` baut das Paket aus den verpackten Dateien) |
| #48/AK6 | Im Wurzelverzeichnis liegen keine `mutants.out*`-Ordner mehr, neue Mutationsläufe schreiben nach `target/` oder `local/` | ☑ | **gilt** | kein Test | 15.11.2026 ok (keine mutants.out*-Ordner im Wurzelverzeichnis) |
| #48/AK7 | Hooks, `.claude/`, Makefile, CLAUDE.md, README, `docs/` und Spezifikation verweisen auf die neuen Pfade, keine toten Verweise | ☑ | **gilt** | [docs.test.js:40](../e2e/unit/docs.test.js#L40) | 15.11.2026 ok (Test auf tote Verweise in README, CLAUDE.md und docs/) |
| #48/AK8 | Die Git-Historie der verschobenen Dateien bleibt erhalten (`git mv`) | ☑ | **überholt**: durch #26: keine übernommene Historie im öffentlichen Repository. | kein Test | 17.12.2026 überholt durch #26: keine übernommene Historie |

### #92 Test für eigene Konfigurationen ohne feste Dateinamen

[Issue #92](https://github.com/ingen63/VivaPlan/issues/92) · geschlossen · Umsetzung: `5158ee8` (altes Repository) · Tests zum Issue ohne Kriterium: [engine/tests/legacy_import.rs:48](../crates/engine/tests/legacy_import.rs#L48), [engine/tests/legacy_import.rs:84](../crates/engine/tests/legacy_import.rs#L84)

Vermerk 1.0 (20.12.2026): AK4 ist laut Kommentar im Issue überholt; im Issue nicht abgehakt, bleibt so.

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #92/AK1 | Der Test liest alle Dateien mit der Endung `.json` im Ordner `local/eigene/` statt einer festen Liste von Dateinamen. | ☑ | **gilt** | [engine/tests/legacy_import.rs:61](../crates/engine/tests/legacy_import.rs#L61) | 15.11.2026 ok (Test grün) |
| #92/AK2 | Fehlt der Ordner oder enthält er keine `.json`-Datei, wird der Test ohne Fehler übersprungen (wie heute). | ☑ | **gilt** | [engine/tests/legacy_import.rs:61](../crates/engine/tests/legacy_import.rs#L61) | 15.11.2026 ok (Test grün) |
| #92/AK3 | Im aktuellen Stand findet `git grep -i <Name aus #92>` keine Stelle mehr. | ☑ | **gilt**: Der gesuchte Name ist hier weggelassen, damit die Suche diese Datei nicht findet; er steht im Issue. | kein Test | 15.11.2026 ok (`git grep -i` auf den Namen findet im aktuellen Stand keine Stelle) |
| #92/AK4 | Mit den bisherigen Dateien in `local/eigene/` prüft der Test dieselben Konfigurationen wie vorher; `make test` läuft grün. | ☐ | **gilt** | kein Test | 17.12.2026 überholt laut Kommentar im Issue («AK4 obsolet»); `local/eigene/` fehlt, Test überspringt |

### #208 Agent Skill «VivaPlan» mitliefern

[Issue #208](https://github.com/ingen63/VivaPlan/issues/208) · geschlossen · Umsetzung: e6e2757

Vermerk 1.0 (20.12.2026): AK5 nach 1.0 verschoben (KI in anderen Programmen, Entscheid #455 AK3).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #208/AK1 | Ein Ordner `vivaplan-skill/` mit `SKILL.md` erklärt Befehle, wichtige Felder mit Einheiten (Anteile statt Prozent), nominal und real, die Grenzen der Aussagen und den Haftungsausschluss. | ☑ | **gilt** | [skill.rs](../crates/cli/tests/skill.rs) `issue_208_ak1_…` (2 Tests) | 24.11.2026 ok (Format mit `name` = Ordnername; Beispiel «bis 95» rechnet auf der Beispielplanung) |
| #208/AK2 | Die Skill sagt, dass abgefragte Daten an den Anbieter der KI gehen. | ☑ | **gilt** | [skill.rs](../crates/cli/tests/skill.rs) `issue_208_ak1_ak2_format_and_contents` | 24.11.2026 ok (Regel 1: Hinweis vor dem ersten Lesen) |
| #208/AK3 | Ein automatischer Test prüft, dass alle in der Skill genannten Befehle und Optionen in `vivaplan --help` vorkommen. | ☑ | **gilt** | [skill.rs](../crates/cli/tests/skill.rs) `issue_208_ak3_…` (3 Tests) | 24.11.2026 ok (`--help` neu als Option auf der Standardausgabe; Gegenprobe mit unbekanntem Befehl) |
| #208/AK4 | Die Skill liegt dem Paket bei. Die Hilfe sagt, wo sie liegt und wie man sie in Claude Code oder Claude Desktop (Bereich «Code») einrichtet. | ☑ | **gilt** | kein Test (lokaler Paketbau, Durchsicht) | 24.11.2026 ok (macOS `Contents/Resources/vivaplan-skill/SKILL.md`; Hilfe §ref-skill de, en, fr, it); Windows- und Linux-Pfad nach Tauri-Regel, nicht gebaut |
| #208/AK5 | Von Hand nach der Prüfliste in `docs/QA.md`: Eingerichtet beantwortet Claude an der Beispielplanung «Reicht mein Vermögen bis 95?» mit einem Aufruf von `vivaplan run`. | ☑ | **gilt** | Prüfliste [QA.md](QA.md) «Prüfung von Hand: Agent Skill mit Claude» | 17.12.2026 nicht geprüft: von Hand (Skill in Claude Code ohne KI-Server); im Issue ☑ ohne festgehaltenes Ergebnis |

### #210 MCP-Server vivaplan mcp: Grundgerüst, nur lesend

[Issue #210](https://github.com/ingen63/VivaPlan/issues/210) · geschlossen · Umsetzung: 0fcba57 · Kriterien AK2, AK3, AK5, AK6 zu Arbeitsbeginn umformuliert (Kommentar im Issue)

Vermerk 1.0 (20.12.2026): AK8 nach 1.0 verschoben (LM Studio, Entscheid #455 AK3).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #210/AK1 | `vivaplan mcp` meldet sich über stdio an und listet die Werkzeuge. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_210_ak1_sign_on_tool_list_and_call_over_stdio`; Unit-Tests in `crates/cli/src/mcp/` `issue_210_ak1_…` (2) | 24.11.2026 ok (initialize, tools/list gegen `mcp-tools.json`, tools/call, Fehler nach JSON-RPC) |
| #210/AK2 | `plan_open`, `plan_get`, `plan_schema`, `plan_validate`, `result_get`, `result_list`, `library_list` und `describe` arbeiten wie in Abschnitt 5 des Konzepts. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_210_ak2_reading_tools_on_a_plan_file`; Unit-Tests `issue_210_ak2_…` (5) | 24.11.2026 ok (alle acht Werkzeuge über stdio; `result_get` mit Ergebnis nur im Unit-Test, Rechnen ab #211) |
| #210/AK3 | Jeder Rechenbefehl des Servers läuft über `engine::dispatch::call`; die Kennzahlen von `result_get` stimmen mit der App überein (Vertragstest). | ☑ | **gilt** | Unit-Tests `issue_210_ak3_key_figures_as_in_the_app`, `…_computations_only_through_dispatch`, `…_verdict_in_words` | 24.11.2026 ok (Kurzfassung und Jahreswerte = `dispatch::call` `digest`/`yearly`, Vertrag #142) |
| #210/AK4 | Grenzen und Datenbibliothek kommen aus dem Datenordner der App; `--data-dir` übersteuert. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_210_ak4_data_folder_of_the_app_and_data_dir` | 24.11.2026 ok |
| #210/AK5 | Kein Werkzeugergebnis überschreitet 20'000 Zeichen (gekürzt mit Hinweis); Namen und Bezeichnungen sind ersetzt (ausser `--names`), Antworten nennen nur Dateinamen. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_210_ak5_…` (2); Unit-Tests `issue_210_ak5_…` (4) | 24.11.2026 ok |
| #210/AK6 | Jede Ergebnisantwort trägt den Haftungsausschluss. Der Datenschutzhinweis beim ersten Öffnen spricht von «Ihrer KI und deren Anbieter», nicht von einem bestimmten Anbieter. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_210_ak6_privacy_note_and_disclaimer`; Unit-Test `issue_210_ak5_ak6_tool_results` | 24.11.2026 ok (Server englisch: «your AI … its provider») |
| #210/AK7 | Die Kommandozeile hat keine Netzwerkabhängigkeit (Prüfung im Workflow). | ☑ | **gilt** | Job `network-free` (`tools/check-network-free.sh`); Unit-Test `issue_210_ak7_no_network_in_the_server` | 24.11.2026 ok (lokal ohne Treffer) |
| #210/AK8 | Der Server läuft auch mit einem MCP-Programm, das nicht von Anthropic ist; geprüft von Hand mit LM Studio, Prüfliste in `docs/QA.md`. | ☑ | **gilt** | Prüfliste [QA.md](QA.md) «Prüfung von Hand: MCP-Server mit LM Studio» | 17.12.2026 nicht geprüft: von Hand (LM Studio); im Issue ☑ ohne festgehaltenes Ergebnis |

### #213 Einrichtung für mehrere KIs: Ein-Klick-Paket und Hilfe «Mit KI verbinden»

[Issue #213](https://github.com/ingen63/VivaPlan/issues/213) · geschlossen · Umsetzung: 0abd169, 4f12fa6, ae6de51 · Entscheide und Unsicherheiten des Manifests im Kommentar des Issues

Vermerk 1.0 (20.12.2026): AK1 nach 1.0 verschoben (Installation in Claude Desktop von Hand, Entscheid #455 AK3).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #213/AK1 | Jede Version enthält für macOS ein `.mcpb`-Paket. Es lässt sich in Claude Desktop per Doppelklick installieren und startet `vivaplan mcp`. | ☑ | **gilt** | [test_mcpb.py](../tools/test_mcpb.py) `issue_213_ak1_…` (4 Tests); Schritt «Ein-Klick-Paket für Claude Desktop» in `pakete.yml`; Prüfliste [QA.md](QA.md) «Prüfung von Hand: Mit KI verbinden» | 17.12.2026 teilweise: Paketbau, Manifest, Start belegt (27./28.11.); Installation in Claude Desktop von Hand nicht festgehalten |
| #213/AK2 | «Hilfe → Mit KI verbinden» zeigt Anleitungen für Claude Desktop, Claude Code, die ChatGPT-Desktop-App und LM Studio, jeweils mit Programmpfad und Einrichtungszeile zum Kopieren. | ☑ | **gilt** (Programmpfad = Pfad von `vivaplan` aus der laufenden App, dazu Ort der Konfiguration je Programm) | `main.rs` `issue_213_ak2_…` (2), `dispatch.rs` `issue_213_ak2_…`, [ui-ki.spec.js](../e2e/ui-ki.spec.js) `AK2` (5 Tests), [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) «dialogs» | 24.11.2026 ok (Kopieren, Pfad mit Leerzeichen, vier Sprachen; Einfügen in den echten Programmen nicht geprüft) |
| #213/AK3 | Das Hilfekapitel zum Datenschutz erklärt den Unterschied: Mit einer Cloud-KI gehen Daten an deren Anbieter, mit einem lokalen Modell bleiben sie auf dem Rechner. | ☑ | **gilt** | [ui-ki.spec.js](../e2e/ui-ki.spec.js) `AK3`, `Help.check()` | 24.11.2026 ok (de, en, fr, it) |
| #213/AK4 | Die App richtet nichts selbst ein und greift nicht aufs Netzwerk zu. | ☑ | **gilt** | [ui-ki.spec.js](../e2e/ui-ki.spec.js) `AK2` (nur `app_info`, keine Anfrage nach aussen), `tools/check-network-free.sh` | 24.11.2026 ok (keine neue Abhängigkeit) |
| #213/AK5 | `docs/QA.md` enthält eine Prüfliste je KI-Programm. | ☑ | **gilt** | Durchsicht [QA.md](QA.md) «Prüfung von Hand: Mit KI verbinden (#213)» | 24.11.2026 ok (Claude Desktop Paket und von Hand, Claude Code, ChatGPT Desktop, LM Studio) |
| #213/AK6 | `BESCHREIBUNG.md`, `README.md` und `CLAUDE.md` nennen die präzisierte Netzwerkregel: Sie gilt für App, Rechenkern und `vivaplan mcp`. | ☑ | **gilt** (nur ergänzt; übrige Aussagen in #238) | Durchsicht | 24.11.2026 ok |

### #269 MCP-Server: neue Planung leer beginnen und fehlende Angaben erfragen

[Issue #269](https://github.com/ingen63/VivaPlan/issues/269) · geschlossen · Umsetzung: 33864ab

Vermerk 1.0 (20.12.2026): AK6 nach 1.0 verschoben (Claude Desktop von Hand, Entscheid #455 AK3).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #269/AK1 | Der Rechenkern liefert die leere Planung (`blank_plan`); die App benutzt dieselbe Funktion, «Neu» ergibt dieselbe Planung wie bisher. | ☑ | **gilt** (Befehl `blank_plan` mit `start`, ohne: aktueller Monat UTC) | `api::tests::issue_269_ak1_…`, `dispatch::tests::issue_269_ak1_…`, Vertragstest `issue_142_ak2_…`, e2e [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK1 (#269) gegen den alten Aufbau | 25.11.2026 ok (Tests, Mutanten) |
| #269/AK2 | `plan_open` mit `new: true` öffnet eine leere Planung ohne Datei; die Antwort nennt die fehlenden Angaben; `new` mit `path` oder `example` ist ein Fehler. | ☑ | **gilt** (`missing`, `assumed`, `alsoAsk`) | `mcp::tools::tests::issue_269_ak2_…` (2 Tests), MCP `issue_269_ak2_ak4_new_plan_over_stdio` | 25.11.2026 ok (Tests) |
| #269/AK3 | Anweisungen des Servers und Beschreibung von `plan_open`: mit `new: true` beginnen, Fehlendes erfragen, nichts erfinden, Beispielplan nur zum Vorführen. | ☑ | **gilt** | `mcp::tests::issue_269_ak3_…`, Werkzeugliste [mcp-tools.json](../crates/cli/tests/mcp-tools.json) | 25.11.2026 ok (Test) |
| #269/AK4 | `plan_save` speichert eine neue Planung als neue Datei in einem freigegebenen Ordner. | ☑ | **gilt** (relativer Pfad im ersten freigegebenen Ordner; ohne `--allow-dir` Fehler mit Hinweis) | `mcp::edit::tests::issue_269_ak4_…`, MCP `issue_269_ak2_ak4_new_plan_over_stdio` | 25.11.2026 ok (Tests) |
| #269/AK5 | `vivaplan-skill/SKILL.md`, Hilfe und `docs/BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** (dazu [QA.md](QA.md) «Neue Planung über die KI») | `make i18n-check`, Durchsicht 4 Sprachen | 25.11.2026 ok (Durchsicht) |
| #269/AK6 | Von Hand: In Claude Desktop führt «Rechne meine Pension mit VivaPlan» zu einer leeren Planung und Rückfragen. | ☐ | **gilt** | [QA.md](QA.md) «Neue Planung über die KI (#269)» | 17.12.2026 nicht geprüft: von Hand in Claude Desktop («Rechne meine Pension mit VivaPlan» → `plan_open` mit `new: true`) |

### #327 Hinweise für die KI

[Issue #327](https://github.com/ingen63/VivaPlan/issues/327) · offen · Umsetzung: 039cb82 · Annahmen und Ergebnis als [Kommentar in #327](https://github.com/ingen63/VivaPlan/issues/327#issuecomment-7656564856) · Haltepunkte: #324, #325

Vermerk 1.0 (20.12.2026): AK1 (Regionen), AK4, AK5 warten auf #324/#325 (Epic #491, nach 1.0).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #327/AK1 | `describe`-Abschnitte `rules`, `assets`, `recipes` (eigene Regel, Regionen als Simplex, `cma` mit `holdout`); jedes Rezept besteht `evaluate`. | ☐ | **gilt** | [describe.rs](../crates/engine/tests/describe.rs) `issue_327_ak1_…` (5) | 17.12.2026 teilweise: `rules` und drei Rezepte ok (Test); `assets` und Rezept «Regionen» warten auf #324/#325 |
| #327/AK2 | Jeder Abschnitt unter 20 000 Zeichen; Übersicht nennt jeden Abschnitt mit einem Satz zum Zweck. | ☑ | **gilt** | `issue_219_ak4_json_under_20000_characters`, `issue_327_ak2_overview_names_every_section_with_its_purpose` | 12.12.2026 ok (Tests; ganzer Katalog 19 762 Zeichen) |
| #327/AK3 | `next` in `evaluate`: Gitter zu gross → `pattern`/`cma`; > 4 stetige Dimensionen mit `pattern` → `cma`; eigene Regel oder > 4 Dimensionen ohne `holdout` → Überanpassung. | ☑ | **gilt** | `experiment::next::tests::issue_327_ak3_…` (3), [experiment_search.rs](../crates/engine/tests/experiment_search.rs) `issue_327_ak3_answer_carries_next` | 12.12.2026 ok (Tests) |
| #327/AK4 | `limits` nennt Überanpassung und Grenzen der parametrischen Regionen. | ☐ | **gilt** | `issue_327_ak4_limits_name_overfitting` | 17.12.2026 teilweise: Überanpassung ok (Test); Grenzen der Regionen warten auf #325 |
| #327/AK5 | Anweisungen des MCP-Servers nennen eigene Regeln und Regionen, verweisen auf `describe rules`, `assets`, `recipes`. | ☐ | **gilt** | [mcp/tests.rs](../crates/cli/src/mcp/tests.rs) `issue_327_ak5_…` | 17.12.2026 teilweise: eigene Regel, `rules`, `recipes`, `holdout` ok (Test); Regionen und `assets` warten auf #324/#325 |

### #328 App und Hilfe

[Issue #328](https://github.com/ingen63/VivaPlan/issues/328) · offen · Umsetzung: 4a47167 · Annahmen als [Kommentar in #328](https://github.com/ingen63/VivaPlan/issues/328#issuecomment-7656991009), Ergebnis als [Kommentar](https://github.com/ingen63/VivaPlan/issues/328#issuecomment-7657298807) · Haltepunkte: #324, #325

Vermerk 1.0 (20.12.2026): AK2, AK3, AK5 warten auf #324/#325 (Epic #491, nach 1.0).

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #328/AK1 | Strategie «Eigene Regel»: Editor zeigt den Baum als Formel und die Parameter als Tabelle, nur lesend. | ☑ | **gilt** | [ui-eigene-regel.spec.js](../e2e/ui-eigene-regel.spec.js) «AK1», [labels.rs](../crates/engine/tests/labels.rs) `issue_328_ak4_parameters_of_the_own_rule_have_a_label` | 12.12.2026 ok (e2e, Test); Variablen mit Namen der Hilfe (`planned`) |
| #328/AK2 | Anlage «Regionen»: Editor zeigt die Gewichte, Grafik der Aktien je Region, Spalte je Region in den Jahreswerten. | ☐ | **gilt** | – | 17.12.2026 nicht geprüft: wartet auf #324/#325 |
| #328/AK3 | Ereignisse der eigenen Regel (ungültiger Wert, alle Gewichte 0) erscheinen mit Monat in den Ereignissen. | ☐ | **gilt** | [ui-eigene-regel.spec.js](../e2e/ui-eigene-regel.spec.js) «AK3» | 17.12.2026 teilweise: ungültiger Wert ok (e2e); «alle Gewichte 0» wartet auf #324/#325 |
| #328/AK4 | `plan_apply` einer Variante aus `cma` übernimmt alle Parameter; die App zeigt den geänderten Plan. | ☑ | **gilt** | [mcp/tests.rs](../crates/cli/src/mcp/tests.rs) `issue_328_ak4_plan_apply_takes_over_every_parameter_of_a_cma_variant`, e2e «AK1» | 12.12.2026 ok (Test; App zeigt den Plan nach dem Öffnen der gespeicherten Datei) |
| #328/AK5 | Hilfe zu «Eigene Regel», «Regionen» und «Optimieren mit KI»; BESCHREIBUNG, Spezifikation, `de.json`; e2e je AK1–AK3. | ☐ | **gilt** | e2e «AK1», «AK3»; `make ui-texts` | 17.12.2026 teilweise: Hilfe «Eigene Regel», «Optimieren mit KI» ok; Regionen warten auf #324/#325 |

### #496 Rechenkern ohne Dateisystem und ohne Systemuhr nutzbar

[Issue #496](https://github.com/ingen63/VivaPlan/issues/496) · offen · Umsetzung: 8fd1a5f · Annahmen als [Kommentar in #496](https://github.com/ingen63/VivaPlan/issues/496#issuecomment-8155285911)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #496/AK1 | `engine::dispatch::call` beantwortet in `wasm32-unknown-unknown` alle Befehle aus `compute` in `crates/app/ipc-commands.json` ohne Absturz; ein automatischer Test führt sie aus. | ☑ | **gilt** | [wasm/main.rs](../crates/engine/tests/wasm/main.rs) `issue_496_ak1_…` | 28.12.2026 ok (`make wasm`, Node) |
| #496/AK2 | Die Golden-Fälle liefern in WebAssembly dieselben Zahlen wie nativ (Toleranz der Golden-Tests); Golden-Dateien unverändert. | ☑ | **gilt** | [wasm/main.rs](../crates/engine/tests/wasm/main.rs) `issue_496_ak2_…` | 28.12.2026 ok (`make wasm`, Node) |
| #496/AK3 | Die mitgelieferten Datenreihen sind ohne Datenordner verfügbar, in der Berechnung und in `library_list`. | ☑ | **gilt** | [wasm/main.rs](../crates/engine/tests/wasm/main.rs), [library/tests.rs](../crates/engine/src/library/tests.rs) `issue_496_ak3_…` | 28.12.2026 ok (Tests) |
| #496/AK4 | Der aktuelle Monat und die Rechendauer kommen im Browser vom Browser; ohne Angabe des Startmonats beginnt eine neue Planung dort im aktuellen Monat. | ☑ | **gilt** | [wasm/main.rs](../crates/engine/tests/wasm/main.rs) `issue_496_ak4_…` | 28.12.2026 ok (Node mit vorgegebener Uhr; im Browser erst mit #498) |
| #496/AK5 | Fehlt eine eigene Datenreihe, erscheint die bestehende Fehlermeldung, kein Absturz. | ☑ | **gilt** | [wasm/main.rs](../crates/engine/tests/wasm/main.rs), [library/tests.rs](../crates/engine/src/library/tests.rs) `issue_496_ak5_…` | 28.12.2026 ok (Tests) |
| #496/AK6 | CI übersetzt den Rechenkern für WebAssembly; `make network-free` prüft auch dieses Ziel. | ☐ | **gilt** | Job `wasm` in `test-quality.yml`; [test_check_network_free.py](../tools/test_check_network_free.py) `test_496_ak6_…`, [wasm/main.rs](../crates/engine/tests/wasm/main.rs) `issue_496_ak6_…` | 28.12.2026 teilweise: `make network-free` und `make wasm` lokal ok; Job auf GitHub vor dem Push noch nicht gelaufen |

### #498 VivaPlan rechnet im Browser

[Issue #498](https://github.com/ingen63/VivaPlan/issues/498) · offen · Umsetzung: 0f9e3b0 · Annahmen als [Kommentar in #498](https://github.com/ingen63/VivaPlan/issues/498#issuecomment-8157931789), Ergebnis als [Kommentar](https://github.com/ingen63/VivaPlan/issues/498#issuecomment-8159390157) · Haltepunkt: #493/AK2

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #498/AK1 | Die Webseite besteht nur aus statischen Dateien; Beispielplanung laden, ändern, simulieren, optimieren und vergleichen funktioniert in den zwei neusten Hauptversionen von Chrome, Safari und Firefox. | ☐ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK1» | 28.12.2026 teilweise: Chrome 159 (e2e) und Firefox 162 (derselbe Test, einmalig) ok; Safari nur über die WebKit-Ansicht von macOS; zweitneuste Versionen nicht geprüft |
| #498/AK2 | Nach dem Laden gehen beim Bearbeiten und Rechnen nur GET-Anfragen ohne Parameter an statische Dateien derselben Herkunft hinaus (e2e-Test). | ☑ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK2» | 28.12.2026 ok (e2e) |
| #498/AK3 | Gleiche Planung und gleicher Startwert liefern dieselben Zahlen wie in der Desktop-App, unabhängig von der Zahl der Worker. e2e-Test: Beispielplanung, Bootstrap, 5'000 Pfade, Startwert 42, mit 1 und 4 Workern (Golden-Toleranz). | ☑ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK3» | 28.12.2026 ok (e2e, gegen den nativen Rechenkern des Entwicklungsservers) |
| #498/AK4 | Während einer Berechnung bleibt die Oberfläche bedienbar, der Fortschritt ändert sich mindestens alle 2 Sekunden, und «Abbrechen» wirkt innert 1 Sekunde; danach lässt sich sofort neu rechnen. | ☑ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK4», [wasm/main.rs](../crates/engine/tests/wasm/main.rs) `issue_498_ak4_…` | 28.12.2026 ok (e2e, `make wasm`); langsame Geräte nicht gemessen |
| #498/AK5 | Fällt ein Worker aus (z. B. zu wenig Speicher) oder lädt der Rechenkern nicht, erscheint innert 5 Sekunden eine Meldung mit Ausweg. Es wird kein Teilergebnis angezeigt, die Planung bleibt unverändert. | ☑ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK5» | 28.12.2026 ok (e2e; Ausfall nachgestellt) |
| #498/AK6 | Neue Planungen beginnen auf kleinen Geräten mit der in #493/AK2 festgelegten Pfadzahl; eine in der Planung gespeicherte Pfadzahl wird nicht geändert. | ☐ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK6» | 28.12.2026 offen: Pfadzahl vorläufig 5'000 (`SMALL_DEVICE_PATHS`), wartet auf #493/AK2; Verhalten ok (e2e) |
| #498/AK7 | Im Web erscheinen weder als Knopf, Tastenkürzel, Einstellung noch Startdialog: KI einrichten, Update-Suche, zuletzt geöffnete Dateien, Beenden, Import alter Planungen, Aktualisieren von Shiller und SNB. Kürzel, die der Browser belegt (⌘N, ⌘1 bis ⌘9), werden nicht angezeigt. | ☑ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK7» | 28.12.2026 ok (e2e) |
| #498/AK8 | Texte wie «auf diesem Rechner» und die Hilfe stimmen auch für das Web, in allen vier Sprachen; der Info-Dialog zeigt die Version. `docs/BESCHREIBUNG.md` ist nachgeführt. | ☑ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK8» | 28.12.2026 ok (e2e je Sprache); Übersetzungen nicht von einem Menschen gelesen |
| #498/AK9 | Neues ADR zur Webversion; ADR 0004 und `CLAUDE.md` sagen, was «keine Netzwerkzugriffe» im Web heisst. | ☑ | **gilt** | – | 28.12.2026 ok (gelesen); ADR 0012 «Vorgeschlagen» |
| #498/AK10 | Desktop-App unverändert; bestehende Tests grün. | ☑ | **gilt** | alle | 28.12.2026 ok (Rust-Tests, e2e, Rauchtest; Golden unverändert) |

### #500 Planungen im Browser öffnen und speichern

[Issue #500](https://github.com/ingen63/VivaPlan/issues/500) · offen · Umsetzung: 22a8040 · Annahmen als [Kommentar in #500](https://github.com/ingen63/VivaPlan/issues/500#issuecomment-8161217953), Ergebnis und Anleitung als [Kommentar](https://github.com/ingen63/VivaPlan/issues/500#issuecomment-8162051198) · Haltepunkt: Handtest auf echten Geräten

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #500/AK1 | Eine `.vplan`-Datei ist nach Öffnen und Speichern ohne Änderung feldweise gleich, von der Desktop-App in den Browser und umgekehrt; das Ergebnis ist dasselbe. Geprüft auch auf iOS und Android. | ☐ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK1» | 28.12.2026 teilweise: e2e in Chrome ok (Desktop-App mit Ersatz für Tauri); Handtest auf iOS und Android offen (Anleitung im Issue) |
| #500/AK2 | «Speichern» schreibt in dieselbe Datei, wo der Browser das erlaubt. Sonst lädt es die Datei herunter und sagt das; die Planung gilt danach als heruntergeladen, die Wiederherstellung (AK4) bleibt bestehen. | ☑ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK2» | 28.12.2026 ok (e2e; Dateiauswahl des Browsers im Test ersetzt) |
| #500/AK3 | Bei ungespeicherten Änderungen fragen «Öffnen», «Neu» und Beispielplanung vor dem Verwerfen, und das Schliessen des Tabs warnt. Abbrechen lässt alles unverändert. | ☑ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK3» | 28.12.2026 ok (e2e) |
| #500/AK4 | Spätestens 5 Sekunden nach einer Änderung ist der Stand im Browser gesichert. Nach Neuladen bietet die Seite «Wiederherstellen» oder «Verwerfen» mit Dateiname und Zeitpunkt an. Zwei offene Tabs überschreiben den Stand des anderen nicht. | ☑ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK4» | 28.12.2026 ok (e2e) |
| #500/AK5 | Ein sichtbarer Hinweis sagt, dass der Browser seinen Speicher löschen kann und nur die Datei sicher ist. | ☑ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK5» | 28.12.2026 ok (e2e je Sprache) |
| #500/AK6 | «Alle Daten in diesem Browser löschen» entfernt nach einer Rückfrage Planung, Ergebnisse, Einstellungen, eigene Datenreihen und den Offline-Speicher. | ☑ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK6» | 28.12.2026 ok (e2e; Offline-Speicher echt seit #502, eigene Datenreihen seit #503: [ui-web-reihen.spec.js](../e2e/ui-web-reihen.spec.js) «#500/AK6») |
| #500/AK7 | Ist der Speicher voll oder gesperrt (privates Fenster), rechnet die Seite weiter und sagt, was nicht gesichert ist (Wiederherstellung, Ergebnisliste, Einstellungen). | ☑ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK7» | 28.12.2026 ok (e2e, nachgestellt) |
| #500/AK8 | Der Export der Jahreswerte liefert dieselbe CSV-Datei wie in der Desktop-App. | ☑ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK8» | 28.12.2026 ok (e2e) |
| #500/AK9 | Hilfe und `docs/BESCHREIBUNG.md` sind nachgeführt. | ☑ | **gilt** | [ui-web-dateien.spec.js](../e2e/ui-web-dateien.spec.js) «AK5, AK9» | 28.12.2026 ok (e2e je Sprache, gelesen); Übersetzungen nicht von einem Menschen geprüft |

### #501 Webversion als Container mit Docker Compose

[Issue #501](https://github.com/ingen63/VivaPlan/issues/501) · offen · Umsetzung: 747b6d6 · Annahmen als [Kommentar in #501](https://github.com/ingen63/VivaPlan/issues/501#issuecomment-8162407085), Ergebnis als Kommentar im Issue · Haltepunkt: Push und Versions-Tag

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #501/AK1 | `docker compose up -d` mit der `compose.yaml` aus dem Release startet die Seite; der Healthcheck wird innert 30 Sekunden grün. | ☑ | **gilt** | [web-image.container.js](../e2e/web-image.container.js) «AK1» | 28.12.2026 ok (arm64 auf dem Mac, 11 s; amd64 dort nur mit Emulation; Image lokal gebaut, noch kein Release) |
| #501/AK2 | Der Container läuft ohne Root, mit schreibgeschütztem Dateisystem, ohne Zusatzrechte und ohne Volume (Test in CI). | ☐ | **gilt** | [web-image.container.js](../e2e/web-image.container.js) «AK2», `web-image.yml` | 28.12.2026 teilweise: lokal ok; Lauf auf GitHub nach dem Push offen |
| #501/AK3 | Antworten tragen eine CSP nur mit eigenen Quellen, `nosniff` und `Referrer-Policy: no-referrer`; `.wasm` kommt als `application/wasm`. Nach einem Update des Containers erhält der Browser die neue Version, keine alte aus seinem Zwischenspeicher. Das Zugriffsprotokoll ist aus. | ☑ | **gilt** | [web-image.container.js](../e2e/web-image.container.js) «AK3» (2), [test_web_image.py](../tools/test_web_image.py) `test_issue_501_ak3_…` | 28.12.2026 ok (Chrome; Gegenprobe mit `max-age` scheitert; dazu alle 38 Tests der Webversion gegen den Container) |
| #501/AK4 | Ein Versions-Tag baut das Image für amd64 und arm64 mit fester Version, dazu ein Archiv mit denselben Dateien, SBOM, Prüfsummen und Herkunftsnachweis. `latest` zeigt nie auf eine Vorabversion. | ☐ | **gilt** | [test_web_image.py](../tools/test_web_image.py) `test_issue_501_ak4_…`, `pakete.yml` | 28.12.2026 teilweise: Archiv, SBOM, Prüfsummen, Namen und beide Plattformen einzeln lokal ok; Veröffentlichung und Herkunftsnachweis erst mit einem Versions-Tag |
| #501/AK5 | Basis-Images sind mit Digest festgelegt; bekannte Lücken meldet der Workflow `deps.yml`. | ☐ | **gilt** | [test_web_image.py](../tools/test_web_image.py) `test_issue_501_ak5_…`, `deps.yml` | 28.12.2026 teilweise: Digest ok, Prüfung mit grype lokal ohne Lücke; Lauf auf GitHub nach dem Push offen |
| #501/AK6 | Anleitung in `docs/`: Start, Update, HTTPS hinter einem Reverse Proxy, Betrieb nur im Heimnetz als Vorgabe. | ☑ | **gilt** | [WEBVERSION-BETRIEB.md](WEBVERSION-BETRIEB.md) | 28.12.2026 ok (gelesen; Weg über einen nginx-Proxy ausprobiert, ohne HTTPS; Beispiel für Caddy nicht ausprobiert) |

### #502 Webversion ohne Netz und auf dem Startbildschirm

[Issue #502](https://github.com/ingen63/VivaPlan/issues/502) · offen · Umsetzung: 0753805 · Annahmen und Quelle zu iOS als [Kommentar in #502](https://github.com/ingen63/VivaPlan/issues/502#issuecomment-8163701328), Ergebnis und Anleitung als Kommentar im Issue · Haltepunkt: Handtest auf echten Geräten

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #502/AK1 | Nach einem vollständigen ersten Besuch über HTTPS funktionieren ohne Netz Simulation, Optimierung, mitgelieferte Datenreihen, Steuertarife und der Wechsel zwischen allen vier Sprachen samt Hilfe. Bricht der erste Besuch vorher ab, meldet die Seite nicht «offline bereit». | ☑ | **gilt** | [ui-web-offline.spec.js](../e2e/ui-web-offline.spec.js) «AK1» (2) | 28.12.2026 ok (e2e in Chrome über `localhost`) |
| #502/AK2 | Auf iPhone, iPad und Android lässt sie sich installieren, mit Name und Symbol von VivaPlan (Handtest mit je der neusten Hauptversion von Safari und Chrome). | ☐ | **gilt** | [ui-web-offline.spec.js](../e2e/ui-web-offline.spec.js) «AK2» | 28.12.2026 teilweise: Manifest und Symbole in Chrome am Computer ok; Handtest auf Geräten offen (Anleitung im Issue) |
| #502/AK3 | Eine neue Version wird gemeldet und erst auf Klick geladen. Bei ungespeicherten Änderungen wird zuerst gefragt; nach dem Neuladen ist der Stand samt Ungespeichert-Zeichen wieder da, auch in einem zweiten offenen Tab. | ☑ | **gilt** | [ui-web-offline.spec.js](../e2e/ui-web-offline.spec.js) «AK3» (3) | 28.12.2026 ok (e2e) |
| #502/AK4 | Test mit zwei Versionen A und B: Vor dem Klick laden Oberfläche, Rechenkern, Texte und Hilfe nur aus A, auch nach Neustart ohne Netz; nach dem Klick nur aus B. Schlägt das Laden von B teilweise fehl, bleibt A nutzbar. | ☑ | **gilt** | [ui-web-offline.spec.js](../e2e/ui-web-offline.spec.js) «AK4» (3), [test_web_offline.py](../tools/test_web_offline.py) | 28.12.2026 ok (e2e) |
| #502/AK5 | Ohne HTTPS gelten die Kriterien von #498 weiter; Installation und Offline-Betrieb werden nicht angeboten. | ☑ | **gilt** | [ui-web-offline.spec.js](../e2e/ui-web-offline.spec.js) «AK5», [ui-web.spec.js](../e2e/ui-web.spec.js) (Projekt `web-http`) | 28.12.2026 ok (e2e) |
| #502/AK6 | Hilfe und `docs/BESCHREIBUNG.md` nennen Installation, Offline-Betrieb und dass die installierte App auf iOS einen eigenen Speicher hat (vor dem Schreiben prüfen). | ☑ | **gilt** | Hilfe `@offline`, [BESCHREIBUNG.md](BESCHREIBUNG.md) | 28.12.2026 ok (gelesen; Aussage zu iOS nach der Dokumentation von WebKit); Übersetzungen nicht von einem Menschen geprüft |
