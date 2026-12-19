# Abnahmeliste

Stand 14.11.2026 (#97), nachgeführt am 15.11.2026 mit der Sammelprüfung aller Funktions-Issues und am 17.12.2026 mit der Abnahme vor 1.0 (#455; siehe Spalte «Geprüft»). Die Liste nennt die Abnahmekriterien aller umgesetzten Issues und schätzt ein, ob sie zum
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

| | Anzahl |
|---|---|
| Issues in dieser Liste | 29 (davon 5 offen: #327, #328, #458, #467, #482) |
| Kriterien in dieser Liste | 174 |
| davon geprüft: teilweise | 28 |
| davon nicht geprüft (von Hand, lange Läufe) | 12 |
| im Issue nicht abgehakt | 12 |
| Issues im Archiv (`docs/ABNAHME-ARCHIV.md`) | 415 |

Am 17.12.2026 ins Archiv verschoben (alle Kriterien belegt oder begründet überholt): #7, #13, #15, #18, #20, #25, #28,
#31, #32, #34, #37, #41, #46, #57, #59, #60, #61, #70, #71, #72, #74, #75, #77, #78, #79, #80, #85, #86, #88, #89, #94,
#97, #116, #119, #132, #188, dazu #453, #456, #457, #465.

Am 19.12.2026 nach der Einzelprüfung ins Archiv eingetragen (Gruppe aus der KI-Abnahme): #481, #483, #484, #485, #486, #487, #488,
#489. Offen bleibt #482 (AK1 Handversuch in der App).

## Offene Punkte (Stand 17.12.2026)

### Von Hand

- **KI in anderen Programmen:** #208 AK5 (Skill in Claude Code ohne KI-Server), #210 AK8 (LM Studio), #213 AK1
  (`.mcpb` in Claude Desktop installieren), #269 AK6 (neue Planung über die KI in Claude Desktop). #208, #210 und #213 sind
  im Issue abgehakt, aber ohne festgehaltenes Ergebnis (`docs/QA.md` verlangt es); #269 ist geschlossen mit offenem AK6.
- **In der App:** #27 AK6 (Schliessen-Knopf des Fensters), #29 AK2 («Abbrechen» bei «Neu»), #30 AK2 (zweite Immobilie
  mit Meilenstein «Kauf ab»).

### Lange Läufe oder Belege

- `mutation-full.yml` ist nie gelaufen: #43 AK5, #44 AK6, #48 AK3. Start von Hand auf GitHub, mehrere Stunden.
- #38 AK2–AK4, #39 AK1/AK4, #40 AK1, #43 AK3/AK4/AK6: Laufzeiten und Vergleiche stehen nicht im Issue.
- #35 AK3, #36 AK4: Die Abdeckungsschwelle ist im Code gesetzt, ein Fehlschlag wurde nie erprobt.

### Warten auf andere Issues

- #327 AK1/AK4/AK5, #328 AK2/AK3/AK5: warten auf #324/#325 (Entscheid 16.12.2026: «Später»).
- #458 AK3: Changelog 1.0.0 mit #459.
- #20 AK4: geprüft über die Kommandozeile, Regressionstest folgt mit #463.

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

### #11 Gespeicherte Ergebnisse: Strategie-Tooltip mit Parametern

[Issue #11](https://github.com/ingen63/VivaPlan/issues/11) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-gespeichert.spec.js:295](../e2e/ui-gespeichert.spec.js#L295)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #11/AK1 | Mouseover über «3-Topf» zeigt Jahre Topf 1 und 2 und die Renditeschwelle mit den Werten des Ergebnisses (nicht der aktuellen Planung). | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok (Tooltip zeigt Werte des Ergebnisses, nicht der aktuellen Planung) |
| #11/AK2 | Jede der sechs Strategien zeigt genau ihre Parameter. | ☑ | **gilt**: Heute sieben Strategien (#6: «3-Topf + Guardrails»). | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 17.12.2026 teilweise: sieben Strategien passend; «Eigene Regel» fällt in `stratParams` (compare.js) in den Standardfall und zeigt falsche Parameter (Fehler); Test nur 3-Topf |
| #11/AK3 | Die Werte stimmen mit dem Reiter «Parameter» (#5) überein. | ☑ | **gilt** | [ui-einstieg.spec.js:241](../e2e/ui-einstieg.spec.js#L241) | 15.11.2026 ok (Test) |
| #11/AK4 | Der Tooltip ist per Tastaturfokus erreichbar. | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok (Tastaturfokus zeigt den Tooltip) |
| #11/AK5 | Ein altes Ergebnis ohne Kurzform zeigt «Parameter nicht verfügbar», ohne Fehler. | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok («Parameter nicht verfügbar») |
| #11/AK6 | Die Liste lädt nicht langsamer (Ergebnisdaten werden dafür nicht geladen). | ☑ | **gilt** | kein Test | 15.11.2026 ok (Prüfung in der App vom Anwender) |

### #27 Beenden mit ungespeicherten Änderungen fragt nicht nach

[Issue #27](https://github.com/ingen63/VivaPlan/issues/27) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-optimierung.spec.js:235](../e2e/ui-optimierung.spec.js#L235)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #27/AK1 | Schliessen-Knopf mit Änderungen: Dialog erscheint, «Abbrechen» lässt die App offen. | ☑ | **gilt** | e2e ui-optimierung.spec.js «quit: without changes …»; app `quit_asks_with_changes_and_not_otherwise` | 17.12.2026 ok (Test; Schliessen-Knopf im Code `on_window_event`) |
| #27/AK2 | ⌘Q mit Änderungen: dasselbe Verhalten. | ☑ | **gilt** | app `quit_menu_item_asks_with_changes_instead_of_quitting` | 17.12.2026 ok (Test) |
| #27/AK3 | «Speichern» speichert (bei neuer Planung mit Ortsabfrage) und beendet; bricht die Ortsabfrage ab, bleibt die App offen. | ☑ | **gilt** | e2e ui-optimierung.spec.js «quit: save quits only after saving successfully … (#27)» | 17.12.2026 ok (Test) |
| #27/AK4 | «Verwerfen» beendet ohne Speichern. | ☑ | **gilt** | e2e ui-optimierung.spec.js «quit: …» | 17.12.2026 ok (Test) |
| #27/AK5 | Ohne Änderungen schliesst die App ohne Dialog. | ☑ | **gilt** | e2e ui-optimierung.spec.js «quit: …»; app `quit_asks_with_changes_and_not_otherwise` | 17.12.2026 ok (Test) |
| #27/AK6 | Test für beide Wege (Fenster schliessen, ⌘Q). | ☑ | **gilt** | app `quit_menu_item_asks…`, `quit_asks_with_changes…` | 17.12.2026 teilweise: ⌘Q getestet, Schliessen-Knopf nur über die gemeinsame Funktion `ask_before_exit`; echtes Fenster nur von Hand |

### #29 «Neu» setzt die Planung nicht zurück

[Issue #29](https://github.com/ingen63/VivaPlan/issues/29) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-start.spec.js:52](../e2e/ui-start.spec.js#L52), [ui-optimierung.spec.js:331](../e2e/ui-optimierung.spec.js#L331)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #29/AK1 | «Neu» setzt alle Felder auf Standardwerte oder leer. | ☑ | **gilt** | e2e ui-start.spec.js «#29: New loads an empty plan …» | 17.12.2026 ok (Test) |
| #29/AK2 | Mit ungespeicherten Änderungen erscheint die Rückfrage; «Abbrechen» ändert nichts. | ☑ | **gilt** | e2e ui-planung.spec.js (Rückfrage nach «Neu») | 17.12.2026 teilweise: Rückfrage getestet; «Abbrechen» ändert nichts nur im Code (`confirmDiscard`) |
| #29/AK3 | Der Dateiname im Kopf zeigt «Neue Planung», das Speichern fragt nach einem Pfad. | ☑ | **gilt** | e2e ui-start.spec.js «#29: …» | 17.12.2026 ok (Test, Code) |
| #29/AK4 | Oberflächentest vorhanden. | ☑ | **gilt** | e2e ui-start.spec.js «#29: …» | 17.12.2026 ok (Test) |

### #30 Meilenstein «Verkauf Haus» lässt sich nicht löschen

[Issue #30](https://github.com/ingen63/VivaPlan/issues/30) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-start.spec.js:334](../e2e/ui-start.spec.js#L334), [ui-start.spec.js:347](../e2e/ui-start.spec.js#L347)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #30/AK1 | `Neu.rplan`: «Verkauf Haus» löschen fragt nach und nennt 2 Eingaben im Abschnitt Immobilien. | ☑ | **gilt**: Die Planung `Neu.rplan` mit «Verkauf Haus» gibt es nicht mehr (heute `new.vplan` ohne diesen Meilenstein); prüfen mit einer erfundenen Planung. | e2e ui-start.spec.js «#15/#30, #51/AK1: …» | 17.12.2026 ok (Test, sinngemäss mit der Beispielplanung statt `Neu.rplan`) |
| #30/AK2 | Nach «Löschen und umstellen» tragen Verkauf und Kauf das feste Datum 06.2041. | ☑ | **gilt**: Wie AK1: braucht eine erfundene Planung mit dem Meilenstein. | e2e ui-start.spec.js «#15/#30, #51/AK1: …» | 17.12.2026 teilweise: Umstellung auf festes Datum beim Verkauf getestet; «Kauf ab» einer zweiten Immobilie nur im Code (`milestoneRefs`) |
| #30/AK3 | Ein Meilenstein ohne Verwendung lässt sich ohne Rückfrage löschen. | ☑ | **gilt** | e2e ui-start.spec.js «#15: … unused ones deleted without dialog» | 17.12.2026 ok (Test) |

### #35 coverage.yml: Tauri-Abhängigkeiten fehlen auf dem Runner

[Issue #35](https://github.com/ingen63/VivaPlan/issues/35) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #35/AK1 | Ein Lauf von `coverage.yml` auf GitHub ist grün (Engine und App). | ☑ | **gilt** | kein Test | 17.12.2026 ok sinngemäss: `coverage.yml` entfällt (#80); Job tests-coverage grün (CI-Lauf 50000334610) |
| #35/AK2 | Die Abhängigkeiten stehen an einer Stelle und werden von `coverage.yml` und `pakete.yml` gemeinsam verwendet, oder sind in beiden gleich. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Code: `.github/actions/linux-deps` in test-quality.yml und pakete.yml) |
| #35/AK3 | Sinkt die Abdeckung von Engine oder App unter 80 %, schlägt der Lauf fehl (einmal geprüft). | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: `--fail-under-lines` je Paket unter `bash -e` (Code); kein Fehlschlag wegen Abdeckung im Verlauf |
| #35/AK4 | Die Laufzeit des Workflows ist im Issue vermerkt. | ☑ | **gilt** | kein Test | 17.12.2026 überholt durch #80: `coverage.yml` entfällt; tests-coverage heute 12 min (Push), 19 min (Nacht) |

### #36 Einheitliche Mindestabdeckung 80 % je Paket

[Issue #36](https://github.com/ingen63/VivaPlan/issues/36) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #36/AK1 | `test-quality.yml` prüft 80 % je Paket statt 92 % über alles. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Code, CI-Lauf 50011549520) |
| #36/AK2 | Hook, `coverage.yml`, `test-quality.yml`, `CLAUDE.md` und `TESTS.md` nennen dieselbe Schwelle. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht: Hook, Workflow, CLAUDE.md, TESTS.md) |
| #36/AK3 | Ein Pull Request, der Hook und `coverage.yml` besteht, besteht auch `test-quality.yml` bei der Abdeckung. | ☑ | **überholt**: durch die Arbeitsweise in `CLAUDE.md`: keine Pull Requests mehr, gearbeitet wird direkt auf `main`; sinngemäss für den Push prüfen. | kein Test | 17.12.2026 überholt (keine Pull Requests); sinngemäss ok: Hook und Push-Lauf lesen `tools/coverage-min` |
| #36/AK4 | Sinkt ein Paket unter 80 %, schlägt `test-quality.yml` fehl (einmal geprüft). | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: wie #35/AK3 |

### #38 Test-Agent: Mutationstest statt nur Abdeckung als Ziel

[Issue #38](https://github.com/ingen63/VivaPlan/issues/38) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #38/AK1 | Die Anweisung `.claude/agents/rust-test-agent.md` enthält den Mutationslauf, das neue Ziel und das Verbot von Tests ohne Prüfung. | ☑ | **gilt** | kein Test (Datei geprüft: `.claude/agents/rust-test-agent.md`) | 15.11.2026 ok (Mutationslauf und «Keine Tests ohne Prüfung» stehen in der Anweisung) |
| #38/AK2 | Ein Beispiellauf mit einer absichtlich schwach getesteten Änderung im Rechenkern meldet einen missed Mutanten, und der Agent ergänzt einen Test, der ihn tötet. | ☑ | **gilt** | kein Test | 17.12.2026 nicht geprüft: einmaliger Beispiellauf des Agenten, nicht wiederholt (langer Mutationslauf) |
| #38/AK3 | Der Bericht des Agenten listet verbleibende missed Mutanten. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: Anweisung des Agenten verlangt die Liste (`.claude/agents/rust-test-agent.md`); kein Bericht eingesehen |
| #38/AK4 | Die Laufzeit des pre-push-Hooks ist gemessen und im Issue vermerkt. | ☑ | **gilt** | kein Test | 17.12.2026 nicht geprüft: Laufzeit des Hooks steht nicht im Issue (Doku-Lücke) |
| #38/AK5 | `TESTS.md` beschreibt das neue Vorgehen. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (Mutationstest ist beschrieben) |

### #39 Abdeckung des geänderten Codes im Pull Request anzeigen

[Issue #39](https://github.com/ingen63/VivaPlan/issues/39) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #39/AK1 | Ein Pull Request mit neuem, ungetestetem Code zeigt in der Lauf-Zusammenfassung einen Diff-Abdeckungswert unter 100 % und die nicht abgedeckten Zeilen. | ☑ | **gilt**: Pull Requests werden nicht mehr verwendet (`CLAUDE.md`); sinngemäss für den Push und lokal mit `make coverage-diff` prüfen. | kein Test | 17.12.2026 teilweise: sinngemäss für den Push; `coverage_diff.py` lokal mit Beispiel ok, Schritt im Push-Lauf vorhanden |
| #39/AK2 | Ein Pull Request ohne Rust-Änderungen zeigt «keine Rust-Änderungen». | ☑ | **gilt**: Wie AK1. | kein Test | 17.12.2026 ok (CI-Lauf 50000334610, Übersichtsseite) |
| #39/AK3 | Die Diff-Abdeckung lässt den Lauf nicht fehlschlagen. | ☑ | **gilt** | kein Test (Datei geprüft: `.github/workflows/test-quality.yml`) | 15.11.2026 ok (Schritt mit continue-on-error) |
| #39/AK4 | Der lokale Befehl liefert dasselbe Ergebnis. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 17.12.2026 teilweise: `make coverage-diff` und Workflow nutzen dasselbe Skript; Ergebnisse nicht verglichen |
| #39/AK5 | `TESTS.md` und `CLAUDE.md` nennen die Diff-Abdeckung und dass die 80 % eine Untergrenze sind. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (TESTS.md und CLAUDE.md nennen es) |

### #40 Nicht erkannte Mutanten im Rechenkern einzeln beurteilen

[Issue #40](https://github.com/ingen63/VivaPlan/issues/40) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/src/api.rs:605](../crates/engine/src/api.rs#L605), [engine/src/batch.rs:398](../crates/engine/src/batch.rs#L398) (+16)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #40/AK1 | Ein voller Lauf `make mutants` auf `pensionsplaner-engine` ist ausgewertet; jeder missed Mutant ist getestet oder begründet ausgeschlossen. | ☑ | **gilt**: Das Paket heisst seit #44 `vivaplan-engine`. | kein Test | 17.12.2026 ok (Durchsicht `docs/TESTS.md`: Lauf vom 12.11.2026, 11 Mutanten beurteilt; nicht wiederholt) |
| #40/AK2 | Jeder Ausschluss trägt eine Begründung im Code oder in `.cargo/mutants.toml`. | ☑ | **gilt** | kein Test (Datei geprüft: `.cargo/mutants.toml`) | 15.11.2026 ok (Ausschlüsse mit Begründung) |
| #40/AK3 | Die Liste der offenen missed Mutanten ist dokumentiert (Ort in `TESTS.md` genannt). | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (offene Mutanten stehen dort) |
| #40/AK4 | `TESTS.md` beschreibt die Regel «einzeln beurteilen, kein Score-Ziel» und die Durchsicht pro Version. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (Regel «einzeln beurteilen, kein Score-Ziel») |

### #42 Übersichtsseite Testqualität (Stufe 2: Anforderungsbezug und Ergebnis)

[Issue #42](https://github.com/ingen63/VivaPlan/issues/42) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #42/AK1 | Ein Issue mit drei Kriterien, davon zwei mit gekennzeichnetem Test, erscheint mit 2 von 3 belegt. | ☑ | **gilt** | [tools/report/test_report.py:47](../tools/report/test_report.py#L47) | 15.11.2026 ok (2 von 3 belegt) |
| #42/AK2 | Ein Bug-Issue mit Label `found: usage` erscheint unter «Ergebnis» mit Ursache und Regressionstest. | ☑ | **gilt** | [test_report.py:134](../tools/report/test_report.py#L134) | 15.11.2026 ok (Test) |
| #42/AK3 | Der Vergleich zur vorherigen Version zeigt Veränderungen je Kennzahl. | ☑ | **gilt** | [test_report.py:145](../tools/report/test_report.py#L145) | 15.11.2026 ok (Test) |
| #42/AK4 | Ohne `gh`-Anmeldung erscheinen die beiden Schichten als «keine Daten», die übrige Seite bleibt vollständig. | ☑ | **gilt** | [test_report.py:161](../tools/report/test_report.py#L161) | 15.11.2026 ok (Test) |
| #42/AK5 | Labels und Kennzeichnung sind in `CLAUDE.md`, `TESTS.md` und den Issue-Vorlagen beschrieben. | ☑ | **gilt** | kein Test (Datei geprüft: `CLAUDE.md`) | 17.12.2026 teilweise: Labels in `fehler.md`, TESTS.md und Skill; `funktion.md` nennt die Kennzeichnung `#Nr/AKn` nicht |

### #43 Mutationstests beschleunigen (Timeout, schwere Tests, Shards)

[Issue #43](https://github.com/ingen63/VivaPlan/issues/43) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/all.rs:1](../crates/engine/tests/all.rs#L1), [engine/tests/all.rs:54](../crates/engine/tests/all.rs#L54)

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

### #50 Indirekte Amortisation nur bis zum AHV-Alter, danach direkt; 3a-Auszahlung beim AHV-Alter

[Issue #50](https://github.com/ingen63/VivaPlan/issues/50) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/src/validate/tests.rs:376](../crates/engine/src/validate/tests.rs#L376), [engine/src/validate/tests.rs:405](../crates/engine/src/validate/tests.rs#L405) (+4)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #50/AK1 | Bis zum Monat vor dem AHV-Bezug fliesst die Amortisation einer Tranche mit indirekter Amortisation (`amortMode: indirect`) in das 3a-Konto, wie bisher. | ☑ | **gilt** | [engine/tests/pillar3a.rs:215](../crates/engine/tests/pillar3a.rs#L215) | 15.11.2026 ok (Test grün) |
| #50/AK2 | Ab dem Monat des AHV-Bezugs wird dieselbe Amortisation als direkte Amortisation behandelt: Sie verringert die Hypothek und wird nicht mehr in die Säule 3a eingezahlt. Der Betrag je Quartal bleibt gleich. | ☑ | **gilt** | [engine/tests/pillar3a.rs:215](../crates/engine/tests/pillar3a.rs#L215) | 15.11.2026 ok (Test grün) |
| #50/AK3 | Beispiel mit erfundenen Zahlen: Hypothek 400'000, Tranche mit 750 pro Quartal indirekt, AHV-Bezug im Monat M. Vor M steigt der 3a-Saldo um 750 pro Quartal und die Hypothek bleibt 400'000. Ab M sinkt die Hypothek um 750 pro Quartal, und der 3a-Saldo bleibt unverändert (die Auszahlung des Rests in M ist Sache von #52). | ☑ | **gilt** | [engine/tests/pillar3a.rs:215](../crates/engine/tests/pillar3a.rs#L215) | 15.11.2026 ok (Test grün) |
| #50/AK4 | Eine Tranche oder Periode, die erst ab dem AHV-Alter beginnt (auch eine Erneuerung), kann nicht indirekt amortisieren; sie wird direkt behandelt. Die Eingabemaske schaltet die Auswahl auf «direkt» und nennt den Grund. | ☑ | **gilt** | [engine/tests/pillar3a.rs:243](../crates/engine/tests/pillar3a.rs#L243), [ui-planung.spec.js:52](../e2e/ui-planung.spec.js#L52) | 15.11.2026 ok (Test grün) |
| #50/AK5 | Gibt es keine Person mit AHV-Bezug in der Planung, bleibt das Verhalten unverändert. Das ist in der Hilfe benannt. | ☑ | **gilt** | kein Test | 17.12.2026 überholt durch #51: AHV-Bezug ist immer ein Meilenstein |
| #50/AK6 | Regressionstest für den Rechenkern; Golden-Dateien ändern nur mit Begründung im Issue. Hilfetexte (`app/ui/hilfe/`), `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt**: Pfad heute `crates/app/ui/hilfe/` (#48). | kein Test | 17.12.2026 überholt durch #341: indirekte Amortisation bis Ende der Säule 3a (Hilfe 10-editor, BESCHREIBUNG richtig); `50-ergebnisse.md:167` noch alt (Fehler) |

### #52 Säule 3a als eigenes Konto mit Auszahlungsplan, Rest spätestens im AHV-Alter

[Issue #52](https://github.com/ingen63/VivaPlan/issues/52) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/src/validate/tests.rs:376](../crates/engine/src/validate/tests.rs#L376), [engine/src/validate/tests.rs:444](../crates/engine/src/validate/tests.rs#L444) (+12)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #52/AK1 | Die Oberfläche hat einen eigenen Abschnitt «Säule 3a» (nicht unter Immobilien, nicht unter Pensionskasse) mit Guthaben bei Simulationsstart und Verzinsung. | ☑ | **gilt** | [ui-planung.spec.js:13](../e2e/ui-planung.spec.js#L13) | 15.11.2026 ok (Test grün) |
| #52/AK2 | Der Auszahlungsplan ist eine Liste aus Monat/Jahr und Betrag. Zeilen lassen sich hinzufügen und löschen. | ☑ | **gilt** | [ui-planung.spec.js:13](../e2e/ui-planung.spec.js#L13) | 15.11.2026 ok (Test grün) |
| #52/AK3 | Beispiel mit erfundenen Zahlen: Guthaben 120'000, Plan 2041: 50'000 und 2042: 50'000, AHV-Bezug im Jahr 2045. Wird der AHV-Bezug auf 2046 verschoben, bleibt der Plan gültig (frühester Zeitpunkt 2041) und der Rest wird erst 2046 ausbezahlt. Ergebnis: Auszahlungen von 50'000 in 2041 und 2042 und Auszahlung des Rests (20'000 plus Zins) im Monat des AHV-Bezugs. Danach ist das Guthaben 0. | ☑ | **gilt** | [engine/tests/pillar3a.rs:62](../crates/engine/tests/pillar3a.rs#L62) | 15.11.2026 ok (Test grün) |
| #52/AK4 | Ein Plan-Eintrag früher als 5 Jahre vor dem Meilenstein «AHV-Bezug» wird mit klarer Meldung abgelehnt (Validierung im Rechenkern und in der Oberfläche). Genau 5 Jahre vorher ist gültig. | ☑ | **gilt** | [engine/src/validate/tests.rs:417](../crates/engine/src/validate/tests.rs#L417) | 15.11.2026 ok (Test grün) |
| #52/AK5 | Ist ein Betrag grösser als das Guthaben zum Zeitpunkt, wird nur das Guthaben ausbezahlt (Hinweis in den Ereignissen). | ☑ | **gilt** | [engine/src/validate/tests.rs:417](../crates/engine/src/validate/tests.rs#L417), [engine/tests/pillar3a.rs:102](../crates/engine/tests/pillar3a.rs#L102) | 15.11.2026 ok (Test grün) |
| #52/AK6 | Jede Auszahlung ist ein Kapitalbezug mit Kapitalbezugssteuer; Bezüge im selben Jahr werden mit PK-Kapitalbezügen für die Progression zusammengerechnet (wie bisher). | ☑ | **gilt** | [engine/tests/pillar3a.rs:128](../crates/engine/tests/pillar3a.rs#L128) | 15.11.2026 ok (Test grün) |
| #52/AK7 | Das 3a-Konto hat das Feld «Einzahlung pro Jahr» (Standard 0). Gültig sind Werte von 0 bis zum Maximalbetrag (7'258), beide Grenzen eingeschlossen. Ein negativer Wert oder ein Wert über dem Maximalbetrag wird mit klarer Meldung abgelehnt (Oberfläche und Validierung im Rechenkern). | ☑ | **gilt**: Der Maximalbetrag ist seit #25 einstellbar (Standard 7'258). | [validate/pillar3a.rs:169](../crates/engine/src/validate/pillar3a.rs#L169) | 15.11.2026 ok (Test) |
| #52/AK8 | Die Einzahlung erhöht das 3a-Guthaben und zählt zu den Ausgaben: Sie erscheint in «Ausgaben total» der Jahreswerte, erhöht die Entnahme bzw. verringert den Überschuss und wirkt in den Ausgaben der Strategien (3-Topf, Guardrails, Netto-Bedarf). Die Einzahlung verteilt sich auf zwölf gleiche Monatsbeträge. Beispiel mit erfundenen Zahlen: Einzahlung 6'000 pro Jahr, Guthaben 10'000, Zins 0: nach einem Jahr 16'000, die Ausgaben des Jahres sind um 6'000 höher (500 pro Monat im Monatsdurchschnitt). | ☑ | **gilt** | [engine/tests/pillar3a.rs:146](../crates/engine/tests/pillar3a.rs#L146), [ui-planung.spec.js:37](../e2e/ui-planung.spec.js#L37) | 15.11.2026 ok (Test grün) |
| #52/AK9 | Einzahlungen enden spätestens im Monat vor dem Meilenstein «AHV-Bezug». Danach zahlt keine Einzahlung mehr ein (Hinweis in der Eingabe). | ☑ | **gilt** | [engine/tests/pillar3a.rs:173](../crates/engine/tests/pillar3a.rs#L173) | 15.11.2026 ok (Test grün) |
| #52/AK10 | Die Einzahlungen und die indirekte Amortisation (#50) zusammen dürfen im Jahr den Maximalbetrag nicht überschreiten. Die Prüfung meldet eine Überschreitung mit klarer Warnung (keine Sperre). | ☑ | **gilt** | [validate/pillar3a.rs:169](../crates/engine/src/validate/pillar3a.rs#L169) | 15.11.2026 ok (Test) |
| #52/AK11 | Der Maximalbetrag ist an einer Stelle gebündelt, damit #25 ihn später aus den Einstellungen liest. | ☑ | **überholt**: durch #25: Der Maximalbetrag kommt aus den Einstellungen. | kein Test | 17.12.2026 überholt durch #25: Höchstbetrag aus den Einstellungen |
| #52/AK12 | Die Pensionskasse enthält kein 3a-Guthaben mehr. In den Auswertungen bleibt «Säule 3a» getrennt von «Pensionskasse» (heute schon im Diagramm Vorsorge). | ☑ | **gilt** | [pillar3a.rs:350](../crates/engine/tests/pillar3a.rs#L350) | 15.11.2026 ok (Test) |
| #52/AK13 | Alte Planungsdateien (`realestate.properties[].mortgage.pillar3a` mit Guthaben, Zins, `payout`) werden beim Laden in das neue 3a-Konto übernommen: Guthaben und Zins bleiben erhalten, die frühere Auszahlung wird ein einzelner Plan-Eintrag über das ganze Guthaben, auf den frühesten erlaubten Zeitpunkt begrenzt, mit Hinweis beim Laden. Mehrere Immobilien mit je einer 3a werden zu einem Konto zusammengefasst (Hinweis). | ☑ | **gilt** | [engine/src/upgrade.rs:533](../crates/engine/src/upgrade.rs#L533), [engine/src/upgrade.rs:592](../crates/engine/src/upgrade.rs#L592) (+2) | 15.11.2026 ok (Test grün) |
| #52/AK14 | Regressionstest im Rechenkern; Golden-Dateien ändern nur mit Begründung im Issue. Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: BESCHREIBUNG stimmt; Hilfe `10-editor.md:65/67` nennt noch «5 Jahre vor dem AHV-Bezug» statt Referenzalter (#341), `50-ergebnisse.md:148` «3a nur bei indirekter Amortisation sichtbar» (Fehler) |

### #54 Cash getrennt vom Portfolio, Strategien erst ab Pensionierung, «Liquidität» heisst «Cash»

[Issue #54](https://github.com/ingen63/VivaPlan/issues/54) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/cash_housing.rs:1](../crates/engine/tests/cash_housing.rs#L1), [engine/tests/cash_housing.rs:192](../crates/engine/tests/cash_housing.rs#L192) (+4)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #54/AK1 | Die Aktienquote gilt nur für Aktien und Obligationen; Cash ist nicht Teil davon. Beschriftung und Hilfe sagen das. | ☑ | **gilt** | [ui-planung.spec.js:111](../e2e/ui-planung.spec.js#L111) | 15.11.2026 ok (Test grün) |
| #54/AK2 | Beispiel mit erfundenen Zahlen: Aktien 80'000, Obligationen 20'000, Cash 50'000, Aktienquote 80 %, keine Renditen, Einnahmen gleich Ausgaben: Bis zur Pensionierung bleiben Cash 50'000, Aktien 80'000, Obligationen 20'000 (kein Umschichten von Cash ins Portfolio). | ☑ | **gilt** | [engine/tests/cash_housing.rs:168](../crates/engine/tests/cash_housing.rs#L168) | 15.11.2026 ok (Test grün) |
| #54/AK3 | Beispiel Überschuss: wie oben, aber 2'000 Einkommen mehr als Ausgaben pro Monat. Cash bleibt 50'000, die 2'000 gehen ins Portfolio (1'600 Aktien, 400 Obligationen). | ☑ | **gilt** | [engine/tests/cash_housing.rs:180](../crates/engine/tests/cash_housing.rs#L180) | 15.11.2026 ok (Test grün) |
| #54/AK4 | Vor der Pensionierung gilt keine Entnahmestrategie, auch nicht «Standard»; die Liquiditäts- bzw. Cash-Reserve in Monaten wirkt erst ab der Pensionierung. | ☑ | **gilt** | [engine/tests/cash_housing.rs:214](../crates/engine/tests/cash_housing.rs#L214), [ui-planung.spec.js:111](../e2e/ui-planung.spec.js#L111) | 15.11.2026 ok (Test grün) |
| #54/AK5 | Ab der Pensionierung: «Standard» mit der konfigurierten Cash-Reserve (Monate), alle anderen Strategien wie bisher (3 Monate bzw. 3-Topf mit ihren Töpfen). | ☑ | **gilt** | [engine/tests/cash_housing.rs:214](../crates/engine/tests/cash_housing.rs#L214) | 15.11.2026 ok (Test grün) |
| #54/AK6 | «Liquidität…» heisst überall «Cash…» (Oberfläche, Hilfe, Jahreswerte, Grafiken, Berichte, Prüfmeldungen, Dokumentation). Die Feldnamen in der Planungsdatei bleiben (`wealth.cash`, `reserveMonths`), damit bestehende Dateien gültig bleiben. | ☑ | **gilt** | [docs.test.js:18](../e2e/unit/docs.test.js#L18) | 15.11.2026 ok (Test: «Liquidität» nur noch als Suchbegriff in den Stichwortzeilen der Hilfe) |
| #54/AK7 | Beispiel Nachfüllen und Teuerung: Cash 50'000, Teuerung 2 % pro Jahr, Ausgaben 1'000 über den Einnahmen pro Monat: Cash wird jeden Monat aus dem Portfolio auf den mit der Teuerung fortgeschriebenen Betrag gebracht (nach einem Jahr rund 51'000). | ☑ | **gilt** | [tests/cash_housing.rs:194](../crates/engine/tests/cash_housing.rs#L194) | 15.11.2026 ok (Nachfüllen und Teuerung) |
| #54/AK8 | Ältere Planungen rechnen nach dem neuen Verhalten; beim Öffnen weist ein Hinweis darauf hin, dass Cash vor der Pensionierung neu fest gehalten wird. | ☑ | **gilt** | [engine/tests/cash_housing.rs:143](../crates/engine/tests/cash_housing.rs#L143), [ui-planung.spec.js:121](../e2e/ui-planung.spec.js#L121) | 15.11.2026 ok (Test grün) |
| #54/AK9 | Regressionstest im Rechenkern; Golden-Dateien ändern nur mit Begründung im Issue. Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: Hilfe und BESCHREIBUNG ohne «Liquidität»; Beispiel `10-editor.md:298` «6 Monate bis zur Pensionierung» widerspricht der Reserve erst ab Pensionierung (Fehler) |

### #69 Anlagestrategie statt Renditewahl, Gewichtung von CH, EU und USA, Reiter «Renditen & Daten» entfällt

[Issue #69](https://github.com/ingen63/VivaPlan/issues/69) · geschlossen · Umsetzung: `c2b4e38`, `93adc88` (altes Repository) · Tests zum Issue ohne Kriterium: [cli/tests/cli.rs:111](../crates/cli/tests/cli.rs#L111), [engine/tests/strategy.rs:1](../crates/engine/tests/strategy.rs#L1) (+2)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #69/AK1 | Der Reiter «Renditen & Daten» ist weg; die Strategie wird bei den Anlagen gewählt (Aktien und Obligationen getrennt). | ☑ | **gilt** | [ui-start.spec.js:127](../e2e/ui-start.spec.js#L127) | 15.11.2026 ok (Test grün) |
| #69/AK2 | «Welt individuell»: Die Gewichte ergeben immer 100 %; ungültige Eingaben werden angezeigt. Beispiel: EU 40 % auf 20 % halbiert jeden EU-Länderanteil. | ☑ | **gilt** | [engine/tests/strategy.rs:60](../crates/engine/tests/strategy.rs#L60), [engine/tests/strategy.rs:82](../crates/engine/tests/strategy.rs#L82) (+1) | 15.11.2026 ok (Test grün) |
| #69/AK3 | 100 % USA in «Welt individuell» ergibt dieselbe Reihe wie die USA-Reihe der Welt (JST) (Test). | ☑ | **gilt** | [engine/tests/strategy.rs:46](../crates/engine/tests/strategy.rs#L46) | 15.11.2026 ok (Test grün) |
| #69/AK4 | Feste Renditen funktionieren wie bisher; der Import eigener CSV-Dateien ist entfernt, die Hilfe nennt das. | ☑ | **gilt**: Der Import eigener Zeitreihen ist entfernt; das betrifft auch #91. | [engine/tests/strategy.rs:242](../crates/engine/tests/strategy.rs#L242), [engine/tests/strategy.rs:407](../crates/engine/tests/strategy.rs#L407) (+1) | 15.11.2026 ok (Test grün) |
| #69/AK5 | Alte Planungen werden beim Öffnen auf die neue Strategie abgebildet; die Abbildung ist beschrieben und getestet. | ☑ | **gilt** | [engine/tests/strategy.rs:179](../crates/engine/tests/strategy.rs#L179), [engine/tests/strategy.rs:228](../crates/engine/tests/strategy.rs#L228) (+2) | 15.11.2026 ok (Test grün) |
| #69/AK6 | Vor der Umsetzung ist die Frage «CH Pictet bleibt oder nicht» geklärt. | ☑ | **überholt**: durch #90: «Schweiz (Pictet)» ist entfernt. | kein Test | 17.12.2026 überholt durch #90 |
| #69/AK7 | Hilfe, `BESCHREIBUNG.md`, `README.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 17.12.2026 teilweise: Hilfe und BESCHREIBUNG nachgeführt; README «S&P 500 seit 1872, alles in CHF» falsch (CHF-Reihe ab 1922) |
| #69/AK8 (Kommentar) | Die Kurzinfo zur Strategie nennt den gemeinsamen Zeitraum, auf den sich die mittleren Renditen beziehen. Wird ein Index gekürzt, weil der andere kürzer ist, erscheint ein Hinweis mit dem Index, seinem eigenen Zeitraum und dem gekürzten Zeitraum, und dass die Simulation (Monte Carlo und historische Verläufe) nur diesen Zeitraum nutzt. Ohne Kürzung kein Hinweis. Test in Rechenkern und Oberfläche. | ☑ | **gilt**: Nachtrag im Kommentar vom 14.11.2026. Das Beispiel dort nutzt Pictet (seit #90 entfernt); mit einer anderen Kombination prüfen. | engine tests/strategy.rs; e2e «#69 …» | 17.12.2026 ok (Test, Durchsicht Hilfe de/en/fr/it «Gemeinsamer Zeitraum») |

### #76 Obligationen: kurzfristige Eidgenossen in der Anlagestrategie

[Issue #76](https://github.com/ingen63/VivaPlan/issues/76) · geschlossen · Umsetzung: `9c44012` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #76/AK1 | Bei den Obligationen gibt es die Wahl «CH kurzfristig» neben CH, CH Pictet und USA. Hilfe und Info-Fenster nennen Quelle, Zeitraum und dass die Rendite praktisch dem Geldmarktsatz entspricht. | ☑ | **gilt**: «CH Pictet» gibt es seit #90 nicht mehr. | [engine/tests/strategy.rs:369](../crates/engine/tests/strategy.rs#L369), [ui-start.spec.js:138](../e2e/ui-start.spec.js#L138) | 15.11.2026 ok (Test grün) |
| #76/AK2 | Die Jahresrenditen stammen bis 2020 aus der JST-Datenbank (`bill_rate`, Schweiz, lückenlos ab 1870, verwendet ab 1900) und danach aus einer Reihe der SNB. Der Übergang hat keine Lücke; ein Test rechnet ein Jahr vor und ein Jahr nach dem Übergang von Hand nach. | ☑ | **gilt** | [engine/tests/strategy.rs:343](../crates/engine/tests/strategy.rs#L343) | 15.11.2026 ok (Test grün) |
| #76/AK3 | Eine Strategie mit «CH kurzfristig» rechnet jährlich über die gemeinsamen Jahre mit der gewählten Aktienreihe, wie die anderen gemischten Kombinationen (#69). | ☑ | **gilt** | [engine/tests/strategy.rs:369](../crates/engine/tests/strategy.rs#L369), [ui-start.spec.js:138](../e2e/ui-start.spec.js#L138) | 15.11.2026 ok (Test grün) |
| #76/AK4 | Bestehende Planungen rechnen unverändert (Golden-Dateien ohne Änderung). | ☑ | **gilt** | kein Test | 17.12.2026 ok (Test: Golden grün; keine Zeile «Golden:» nennt #76) |
| #76/AK5 | QUELLEN.md nennt Quelle, Abrufdatum und Lizenz der neuen Daten. | ☑ | **gilt** | kein Test (Datei geprüft: `crates/engine/data/QUELLEN.md`) | 17.12.2026 teilweise: QUELLEN.md nennt SNB, Würfel, Datei, Lizenz; Abrufdatum SARON fehlt weiterhin |

### #90 Pictet-Reihe aus App und Repository entfernen

[Issue #90](https://github.com/ingen63/VivaPlan/issues/90) · geschlossen · Umsetzung: `6f1ab9e` (altes Repository) · Tests zum Issue ohne Kriterium: [ui-start.spec.js:160](../e2e/ui-start.spec.js#L160)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #90/AK1 | `crates/engine/data/Pictet CH.csv` ist gelöscht; `git ls-files` findet keine Datei, deren Pfad `Pictet` enthält, und kein `include_str!` verweist mehr darauf. | ☑ | **gilt** | [engine/tests/library.rs:140](../crates/engine/tests/library.rs#L140) | 15.11.2026 ok (Test grün) |
| #90/AK2 | Die Anlagestrategie bietet «Schweiz (Pictet)» weder bei den Aktien noch bei den Obligationen an (Auswahl in der Oberfläche, Strategieangaben des Rechenkerns). | ☑ | **gilt** | [ui-start.spec.js:218](../e2e/ui-start.spec.js#L218) | 15.11.2026 ok (Test grün) |
| #90/AK3 | Eine Planung mit `"strategy": {"stocks": "chPictet", …}` öffnet ohne Fehler und erhält für die Aktien «Schweiz (JST)» (`chJst`); eine Planung mit `"bonds": "chPictet"` erhält «Eidgenossenschaft 10 Jahre» (`ch`). Ein Hinweis beim Öffnen nennt die Umstellung. | ☑ | **gilt** | [engine/tests/strategy.rs:475](../crates/engine/tests/strategy.rs#L475), [ui-start.spec.js:218](../e2e/ui-start.spec.js#L218) | 15.11.2026 ok (Test grün) |
| #90/AK4 | Eine ältere Planung mit `"series": "library:Pictet CH.csv"` öffnet ohne Fehler, erhält `chJst` + `ch` und denselben Hinweis. | ☑ | **gilt** | [engine/tests/strategy.rs:185](../crates/engine/tests/strategy.rs#L185), [ui-start.spec.js:209](../e2e/ui-start.spec.js#L209) | 15.11.2026 ok (Test grün) |
| #90/AK5 | Die App legt `Pictet CH.csv` nicht mehr im Datenordner an. Eine dort schon vorhandene Kopie wird weder gelöscht noch verändert und nicht mehr als mitgelieferte Reihe angeboten. | ☑ | **gilt** | [engine/tests/library.rs:140](../crates/engine/tests/library.rs#L140) | 15.11.2026 ok (Test grün) |
| #90/AK6 | Hilfe (`20-renditen.md`, `10-editor.md`, `60-referenz.md`), `README.md`, `docs/BESCHREIBUNG.md`, `crates/engine/data/QUELLEN.md` und die Spezifikation #69 sind nachgeführt. Die Erwähnung von Pictet als Quelle der Schweizer JST-Aktienreihe darf bleiben. | ☑ | **gilt** | kein Test | 17.12.2026 überholt durch #424: Pictet wieder mitgeliefert; Hilfe, README, BESCHREIBUNG, QUELLEN nennen es; README en/fr/it ohne Pictet (Fehler) |
| #90/AK7 | `make test` und die Oberflächentests (`e2e/`) laufen grün; die Abdeckung von Engine und App bleibt je mindestens 80 %; die Golden-Dateien (`crates/engine/tests/golden/`) bleiben unverändert. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Nachtlauf auf 8e44178 grün, Abdeckung ≥ 80 % je Paket) |

### #92 Test für eigene Konfigurationen ohne feste Dateinamen

[Issue #92](https://github.com/ingen63/VivaPlan/issues/92) · geschlossen · Umsetzung: `5158ee8` (altes Repository) · Tests zum Issue ohne Kriterium: [engine/tests/legacy_import.rs:48](../crates/engine/tests/legacy_import.rs#L48), [engine/tests/legacy_import.rs:84](../crates/engine/tests/legacy_import.rs#L84)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #92/AK1 | Der Test liest alle Dateien mit der Endung `.json` im Ordner `local/eigene/` statt einer festen Liste von Dateinamen. | ☑ | **gilt** | [engine/tests/legacy_import.rs:61](../crates/engine/tests/legacy_import.rs#L61) | 15.11.2026 ok (Test grün) |
| #92/AK2 | Fehlt der Ordner oder enthält er keine `.json`-Datei, wird der Test ohne Fehler übersprungen (wie heute). | ☑ | **gilt** | [engine/tests/legacy_import.rs:61](../crates/engine/tests/legacy_import.rs#L61) | 15.11.2026 ok (Test grün) |
| #92/AK3 | Im aktuellen Stand findet `git grep -i <Name aus #92>` keine Stelle mehr. | ☑ | **gilt**: Der gesuchte Name ist hier weggelassen, damit die Suche diese Datei nicht findet; er steht im Issue. | kein Test | 15.11.2026 ok (`git grep -i` auf den Namen findet im aktuellen Stand keine Stelle) |
| #92/AK4 | Mit den bisherigen Dateien in `local/eigene/` prüft der Test dieselben Konfigurationen wie vorher; `make test` läuft grün. | ☐ | **gilt** | kein Test | 17.12.2026 überholt laut Kommentar im Issue («AK4 obsolet»); `local/eigene/` fehlt, Test überspringt |

### #208 Agent Skill «VivaPlan» mitliefern

[Issue #208](https://github.com/ingen63/VivaPlan/issues/208) · geschlossen · Umsetzung: e6e2757

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #208/AK1 | Ein Ordner `vivaplan-skill/` mit `SKILL.md` erklärt Befehle, wichtige Felder mit Einheiten (Anteile statt Prozent), nominal und real, die Grenzen der Aussagen und den Haftungsausschluss. | ☑ | **gilt** | [skill.rs](../crates/cli/tests/skill.rs) `issue_208_ak1_…` (2 Tests) | 24.11.2026 ok (Format mit `name` = Ordnername; Beispiel «bis 95» rechnet auf der Beispielplanung) |
| #208/AK2 | Die Skill sagt, dass abgefragte Daten an den Anbieter der KI gehen. | ☑ | **gilt** | [skill.rs](../crates/cli/tests/skill.rs) `issue_208_ak1_ak2_format_and_contents` | 24.11.2026 ok (Regel 1: Hinweis vor dem ersten Lesen) |
| #208/AK3 | Ein automatischer Test prüft, dass alle in der Skill genannten Befehle und Optionen in `vivaplan --help` vorkommen. | ☑ | **gilt** | [skill.rs](../crates/cli/tests/skill.rs) `issue_208_ak3_…` (3 Tests) | 24.11.2026 ok (`--help` neu als Option auf der Standardausgabe; Gegenprobe mit unbekanntem Befehl) |
| #208/AK4 | Die Skill liegt dem Paket bei. Die Hilfe sagt, wo sie liegt und wie man sie in Claude Code oder Claude Desktop (Bereich «Code») einrichtet. | ☑ | **gilt** | kein Test (lokaler Paketbau, Durchsicht) | 24.11.2026 ok (macOS `Contents/Resources/vivaplan-skill/SKILL.md`; Hilfe §ref-skill de, en, fr, it); Windows- und Linux-Pfad nach Tauri-Regel, nicht gebaut |
| #208/AK5 | Von Hand nach der Prüfliste in `docs/QA.md`: Eingerichtet beantwortet Claude an der Beispielplanung «Reicht mein Vermögen bis 95?» mit einem Aufruf von `vivaplan run`. | ☑ | **gilt** | Prüfliste [QA.md](QA.md) «Prüfung von Hand: Agent Skill mit Claude» | 17.12.2026 nicht geprüft: von Hand (Skill in Claude Code ohne KI-Server); im Issue ☑ ohne festgehaltenes Ergebnis |

### #210 MCP-Server vivaplan mcp: Grundgerüst, nur lesend

[Issue #210](https://github.com/ingen63/VivaPlan/issues/210) · geschlossen · Umsetzung: 0fcba57 · Kriterien AK2, AK3, AK5, AK6 zu Arbeitsbeginn umformuliert (Kommentar im Issue)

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

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #327/AK1 | `describe`-Abschnitte `rules`, `assets`, `recipes` (eigene Regel, Regionen als Simplex, `cma` mit `holdout`); jedes Rezept besteht `evaluate`. | ☐ | **gilt** | [describe.rs](../crates/engine/tests/describe.rs) `issue_327_ak1_…` (5) | 17.12.2026 teilweise: `rules` und drei Rezepte ok (Test); `assets` und Rezept «Regionen» warten auf #324/#325 |
| #327/AK2 | Jeder Abschnitt unter 20 000 Zeichen; Übersicht nennt jeden Abschnitt mit einem Satz zum Zweck. | ☑ | **gilt** | `issue_219_ak4_json_under_20000_characters`, `issue_327_ak2_overview_names_every_section_with_its_purpose` | 12.12.2026 ok (Tests; ganzer Katalog 19 762 Zeichen) |
| #327/AK3 | `next` in `evaluate`: Gitter zu gross → `pattern`/`cma`; > 4 stetige Dimensionen mit `pattern` → `cma`; eigene Regel oder > 4 Dimensionen ohne `holdout` → Überanpassung. | ☑ | **gilt** | `experiment::next::tests::issue_327_ak3_…` (3), [experiment_search.rs](../crates/engine/tests/experiment_search.rs) `issue_327_ak3_answer_carries_next` | 12.12.2026 ok (Tests) |
| #327/AK4 | `limits` nennt Überanpassung und Grenzen der parametrischen Regionen. | ☐ | **gilt** | `issue_327_ak4_limits_name_overfitting` | 17.12.2026 teilweise: Überanpassung ok (Test); Grenzen der Regionen warten auf #325 |
| #327/AK5 | Anweisungen des MCP-Servers nennen eigene Regeln und Regionen, verweisen auf `describe rules`, `assets`, `recipes`. | ☐ | **gilt** | [mcp/tests.rs](../crates/cli/src/mcp/tests.rs) `issue_327_ak5_…` | 17.12.2026 teilweise: eigene Regel, `rules`, `recipes`, `holdout` ok (Test); Regionen und `assets` warten auf #324/#325 |

### #328 App und Hilfe

[Issue #328](https://github.com/ingen63/VivaPlan/issues/328) · offen · Umsetzung: 4a47167 · Annahmen als [Kommentar in #328](https://github.com/ingen63/VivaPlan/issues/328#issuecomment-7656991009), Ergebnis als [Kommentar](https://github.com/ingen63/VivaPlan/issues/328#issuecomment-7657298807) · Haltepunkte: #324, #325

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #328/AK1 | Strategie «Eigene Regel»: Editor zeigt den Baum als Formel und die Parameter als Tabelle, nur lesend. | ☑ | **gilt** | [ui-eigene-regel.spec.js](../e2e/ui-eigene-regel.spec.js) «AK1», [labels.rs](../crates/engine/tests/labels.rs) `issue_328_ak4_parameters_of_the_own_rule_have_a_label` | 12.12.2026 ok (e2e, Test); Variablen mit Namen der Hilfe (`planned`) |
| #328/AK2 | Anlage «Regionen»: Editor zeigt die Gewichte, Grafik der Aktien je Region, Spalte je Region in den Jahreswerten. | ☐ | **gilt** | – | 17.12.2026 nicht geprüft: wartet auf #324/#325 |
| #328/AK3 | Ereignisse der eigenen Regel (ungültiger Wert, alle Gewichte 0) erscheinen mit Monat in den Ereignissen. | ☐ | **gilt** | [ui-eigene-regel.spec.js](../e2e/ui-eigene-regel.spec.js) «AK3» | 17.12.2026 teilweise: ungültiger Wert ok (e2e); «alle Gewichte 0» wartet auf #324/#325 |
| #328/AK4 | `plan_apply` einer Variante aus `cma` übernimmt alle Parameter; die App zeigt den geänderten Plan. | ☑ | **gilt** | [mcp/tests.rs](../crates/cli/src/mcp/tests.rs) `issue_328_ak4_plan_apply_takes_over_every_parameter_of_a_cma_variant`, e2e «AK1» | 12.12.2026 ok (Test; App zeigt den Plan nach dem Öffnen der gespeicherten Datei) |
| #328/AK5 | Hilfe zu «Eigene Regel», «Regionen» und «Optimieren mit KI»; BESCHREIBUNG, Spezifikation, `de.json`; e2e je AK1–AK3. | ☐ | **gilt** | e2e «AK1», «AK3»; `make ui-texts` | 17.12.2026 teilweise: Hilfe «Eigene Regel», «Optimieren mit KI» ok; Regionen warten auf #324/#325 |

### #458 Signierung der Pakete für 1.0

[Issue #458](https://github.com/ingen63/VivaPlan/issues/458) · offen · Entscheid: unsigniert (16.12.2026), Signierung später #464

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #458/AK1 | Entscheid als Kommentar im Issue. | ☑ | **gilt** | Kommentar 16.12.2026 | 17.12.2026 ok (Durchsicht) |
| #458/AK2 | Bei «unsigniert»: vier README nennen Warnung und Weg zum Öffnen je System. | ☑ | **gilt** | README «Installation» | 17.12.2026 ok (Durchsicht, seit 0.8.0) |
| #458/AK3 | Bei «unsigniert»: Changelog 1.0.0 nennt es, vier Sprachen. | ☐ | **gilt** | – | 17.12.2026 offen: Eintrag 1.0.0 folgt mit #459 |
| #458/AK4 | Bei «signieren»: eigenes Issue. | ☑ | **entfällt** | – | 17.12.2026 entfällt (unsigniert; später #464) |

### #467 Abnahme vor 1.0: Hilfe, README und Oberfläche nach #341, #52, #54, #424 nachführen

[Issue #467](https://github.com/ingen63/VivaPlan/issues/467) · offen (AK9 von Hand) · umgesetzt in d66e06a

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #467/AK1 | Hilfe `10-editor.md:65/67` und `50-ergebnisse.md:167` nennen das Referenzalter (4 Sprachen); übrige Treffer begründet. | ☑ | **gilt** | Durchsicht Hilfe | 17.12.2026 ok (Durchsicht, Treffer im Issue begründet) |
| #467/AK2 | `50-ergebnisse.md:148`: 3a sichtbar mit Guthaben; Beispiel der Reserve nur ab Pensionierung (4 Sprachen). | ☑ | **gilt** | Durchsicht Hilfe | 17.12.2026 ok (Durchsicht) |
| #467/AK3 | Editor und Rechnung zeigen dieselben 3a-Monate (AHV aufgeschoben/vorgezogen, beide Personen, Erwerbseinkommen). | ☑ | **gilt** | e2e `ui-3a-ende.spec.js` AK3 (4 Tests) | 17.12.2026 ok (e2e) |
| #467/AK4 | Texte der 3a nennen das Referenzalter in 4 Sprachen; Test ohne «AHV/AVS», auch Feldfehler. | ☑ | **gilt** | e2e `ui-3a-ende.spec.js` AK4, `make ui-texts` | 17.12.2026 ok (e2e, Prüfskript) |
| #467/AK5 | Parameterkarte und Tooltip im Vergleich zeigen je Strategie die Parameter der Rechnung («Eigene Regel»: 3 Monate fest). | ☑ | **gilt** | e2e `ui-vergleich.spec.js` (#467) AK5 | 17.12.2026 ok (e2e) |
| #467/AK6 | Vier READMEs: CHF ab 1922, USD ab 1872, Pictet bei den Quellen. | ☑ | **gilt** | – | 17.12.2026 ok (Durchsicht) |
| #467/AK7 | SARON-Datum in `QUELLEN.md`, `#Nr/AKn` in `funktion.md`, Kommentar in `mutation-full.yml`. | ☑ | **gilt** | – | 17.12.2026 ok (Durchsicht) |
| #467/AK8 | `BESCHREIBUNG.md` und Spezifikation nachgeführt oder geprüft; Golden-Dateien unverändert. | ☑ | **gilt** | `git diff` Golden leer | 17.12.2026 ok (geprüft, keine Änderung nötig) |
| #467/AK9 | (Mensch) Zeilen zu #11, #42, #50, #52, #54, #69, #76, #90 erneut prüfen. | ☐ | **gilt** | – | offen: von Hand |

### #482 Neustart nach «Beenden → Verwerfen» wie beim ersten Start

[Issue #482](https://github.com/ingen63/VivaPlan/issues/482) · offen (AK1 von Hand) · Umsetzung: 66328be

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #482/AK1 | Nachstellversuch als Kommentar: je über Fenster schliessen und ⌘Q, Ergebnis ja/nein. | ☐ | **gilt** | Kommentar im Issue (Nachstellversuch mit Tests) | 19.12.2026 teilweise: nur mit Tests nachgestellt, Handversuch in der App fehlt |
| #482/AK2 | Test: `einstellungen.json` vor und nach «Beenden → Verwerfen» gleich, für beide Wege. | ☑ | **gilt** | `issue_482_ak2_ak3_quit_and_discard_keeps_the_settings` | 19.12.2026 ok (Test grün) |
| #482/AK3 | Nächster Start lädt die gespeicherte Datei ohne Nutzungshinweis und Update-Frage. | ☑ | **gilt** | `issue_482_ak2_ak3_quit_and_discard_keeps_the_settings` (über erhaltene Einstellungen) | 19.12.2026 ok (Test grün) |
| #482/AK4 | Ursache in der App behoben, mit Regressionstest. | ☑ | **gilt** | `issue_482_ak4_writes_at_the_same_time_keep_all_settings` | 19.12.2026 ok (Test grün) |
