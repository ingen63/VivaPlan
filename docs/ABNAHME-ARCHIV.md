# Abnahmeliste: Archiv

Abgeschlossene Issues aus [ABNAHME.md](ABNAHME.md): geschlossen, alle Kriterien geprüft (`ok`) oder überholt. Spalten und Vorgehen wie dort. Nur gezielt lesen (`grep -n '^### #<Nr> '`).

## Issues

### #1 Steuern 2029→2030 steigen stärker als die Einnahmen (False Positive)

[Issue #1](https://github.com/ingen63/VivaPlan/issues/1) · geschlossen, nicht geplant · Umsetzung: nicht vermerkt

Fehlalarm (`invalid`), keine Kriterien.

### #2 Kauf nach Verkauf einer Immobilie erfolgt erst Jahre später

[Issue #2](https://github.com/ingen63/VivaPlan/issues/2) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/reference.rs:369](../crates/engine/tests/reference.rs#L369), [engine/tests/simulation.rs:961](../crates/engine/tests/simulation.rs#L961)

Keine Kriterien im Issue; der Entscheid zum Verhalten steht im Issue-Text.

### #3 Zeitleiste: Immobilienereignisse beschriften

[Issue #3](https://github.com/ingen63/VivaPlan/issues/3) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #3/AK1 | Mit `examples/Test 1.rplan` hat jedes Kauf-, Verkaufs- und Notverkaufsereignis eine Beschriftung. | ☑ | **gilt**: Die Planung `examples/Test 1.rplan` gibt es nicht mehr (#26); prüfen mit der Beispielplanung `example.vplan` oder einer erfundenen Planung. | [ui-start.spec.js:10](../e2e/ui-start.spec.js#L10) (prüft alle fünf Kriterien, nennt die Kennungen nicht) | 15.11.2026 ok (e2e, grün) |
| #3/AK2 | Keine zwei Beschriftungen überdecken sich. | ☑ | **gilt** | [ui-start.spec.js:10](../e2e/ui-start.spec.js#L10) (prüft alle fünf Kriterien, nennt die Kennungen nicht) | 15.11.2026 ok (e2e, grün) |
| #3/AK3 | Ereignisse und Meilensteine sind ohne Farbunterscheidung auseinanderzuhalten. | ☑ | **gilt** | [ui-start.spec.js:10](../e2e/ui-start.spec.js#L10) (prüft alle fünf Kriterien, nennt die Kennungen nicht) | 15.11.2026 ok (e2e, grün) |
| #3/AK4 | Bei mehr als 15 Ereignissen erscheinen nur Symbole, Text beim Hover. | ☑ | **gilt** | [ui-start.spec.js:10](../e2e/ui-start.spec.js#L10) (prüft alle fünf Kriterien, nennt die Kennungen nicht) | 15.11.2026 ok (e2e, grün) |
| #3/AK5 | Ohne Ergebnis keine Ereignisse. | ☑ | **gilt** | [ui-start.spec.js:10](../e2e/ui-start.spec.js#L10) (prüft alle fünf Kriterien, nennt die Kennungen nicht) | 15.11.2026 ok (e2e, grün) |

### #4 Beim Start die letzte Planung öffnen

[Issue #4](https://github.com/ingen63/VivaPlan/issues/4) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/example_neu.rs:1](../crates/engine/tests/example_neu.rs#L1), [ui-optimierung.spec.js:98](../e2e/ui-optimierung.spec.js#L98) (+3)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #4/AK1 | Planung öffnen, App beenden, neu starten: dieselbe Planung ist geladen, der Dateiname steht im Kopf. | ☑ | **gilt** | [app/main.rs:1964](../crates/app/src/main.rs#L1964), [app/main.rs:2005](../crates/app/src/main.rs#L2005), [ui-optimierung.spec.js:162](../e2e/ui-optimierung.spec.js#L162) | 15.11.2026 ok (Tests grün; echter Neustart vom Anwender geprüft) |
| #4/AK2 | Speichern unter neuem Namen und Neustart: die neue Datei wird geöffnet. | ☑ | **gilt** | [app/main.rs:2020](../crates/app/src/main.rs#L2020), [app/main.rs:2005](../crates/app/src/main.rs#L2005) | 15.11.2026 ok (Tests grün; echter Neustart vom Anwender geprüft) |
| #4/AK3 | Erststart ohne Merkung: Beispielplanung, kein Hinweis. | ☑ | **überholt**: durch #70 und #61: Beim ersten Start erscheinen Haftungsausschluss und Willkommensdialog; ohne gemerkte Datei lädt die Desktop-App `new.vplan`. | [app/main.rs:1919](../crates/app/src/main.rs#L1919), [ui-optimierung.spec.js:162](../e2e/ui-optimierung.spec.js#L162) | 15.11.2026 ok (Tests grün); ohne Hinweis, dazu Willkommensdialog (#70) |
| #4/AK4 | Datei zwischen den Starts gelöscht: Beispielplanung und Hinweis «Zuletzt geöffnete Datei nicht gefunden». | ☑ | **gilt** | [app/main.rs:1977](../crates/app/src/main.rs#L1977), [ui-optimierung.spec.js:205](../e2e/ui-optimierung.spec.js#L205) | 15.11.2026 ok (Tests grün) |
| #4/AK5 | «Neue Planung» ohne Speichern, dann Neustart: die zuletzt gespeicherte Planung wird geöffnet. | ☑ | **gilt** | kein Test (Code: «Neue Planung» ruft `remember_plan` nicht auf) | 15.11.2026 ok (Code gelesen) |
| #4/AK6 | Beenden mit ungespeicherten Änderungen: Dialog mit Speichern, Verwerfen, Abbrechen; Abbrechen lässt die App offen. | ☑ | **gilt** | [app/main.rs:2042](../crates/app/src/main.rs#L2042), [ui-optimierung.spec.js:213](../e2e/ui-optimierung.spec.js#L213) | 15.11.2026 ok (Tests grün) |
| #4/AK7 | Die Merkung enthält nur den Dateipfad und bleibt lokal. | ☑ | **gilt** | [app/main.rs:2005](../crates/app/src/main.rs#L2005) | 15.11.2026 ok (Code gelesen: `lastPlan` ist der Pfad) |
| #4/AK8 | Die Beispielplanung enthält keine persönlichen Daten und ist ohne Fehler simulierbar. | ☑ | **gilt**: Beispielplanung heute `crates/engine/assets/example.vplan`. | [app/main.rs:1094](../crates/app/src/main.rs#L1094), [app/main.rs:1486](../crates/app/src/main.rs#L1486), [app/main.rs:2061](../crates/app/src/main.rs#L2061) | 15.11.2026 ok (Tests grün) |

### #5 Ergebnisse: Reiter «Parameter»

[Issue #5](https://github.com/ingen63/VivaPlan/issues/5) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #5/AK1 | Nach einem Lauf zeigt der Reiter alle Werte des Laufs; danach im Editor eine Zahl ändern: Der Reiter des bereits berechneten Ergebnisses bleibt unverändert. | ☑ | **gilt** | [ui-ergebnisse.spec.js:420](../e2e/ui-ergebnisse.spec.js#L420) (prüft mehrere Kriterien, nennt die Kennungen nicht) | 15.11.2026 ok (e2e grün) |
| #5/AK2 | Ein gespeichertes Ergebnis zeigt nach dem Öffnen dieselbe Zusammenfassung wie beim Berechnen. | ☑ | **gilt** | [ui-ergebnisse.spec.js:465](../e2e/ui-ergebnisse.spec.js#L465) (prüft mehrere Kriterien, nennt die Kennungen nicht) | 15.11.2026 ok (e2e grün; Gleichheit nicht Wert für Wert getestet, Code: gespeichert wird die Planung des Laufs) |
| #5/AK3 | Nichts im Reiter ist editierbar. | ☑ | **gilt** | [ui-ergebnisse.spec.js:420](../e2e/ui-ergebnisse.spec.js#L420) | 15.11.2026 ok (e2e grün) |
| #5/AK4 | Test: je einen Parameter pro Editorabschnitt ändern, neu rechnen: Die beiden Zusammenfassungen unterscheiden sich an dieser Stelle. | ☑ | **gilt** | [ui-ergebnisse.spec.js:420](../e2e/ui-ergebnisse.spec.js#L420) | 15.11.2026 ok (e2e grün) |
| #5/AK5 | Ein altes Ergebnis ohne Parameter zeigt «Nicht verfügbar» und keinen Fehler. | ☑ | **gilt** | [ui-ergebnisse.spec.js:420](../e2e/ui-ergebnisse.spec.js#L420) | 15.11.2026 ok (e2e grün) |

### #6 Guardrails und 3-Topf gemeinsam anwenden

[Issue #6](https://github.com/ingen63/VivaPlan/issues/6) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/src/optimize.rs:1566](../crates/engine/src/optimize.rs#L1566), [engine/tests/buckets_guardrails.rs:1](../crates/engine/tests/buckets_guardrails.rs#L1) (+2)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #6/AK1 | Auf der Karte «3-Topf» kann «Ausgaben ab Pensionierung» zwischen «wie geplant» und «mit Guardrails steuern» gewählt werden; bei «mit Guardrails» erscheinen die Karten «Guardrails» und «Grenzen der Lebenshaltung». | ☑ | **gilt** | [ui-gespeichert.spec.js:282](../e2e/ui-gespeichert.spec.js#L282) | 15.11.2026 ok (Test grün) |
| #6/AK2 | Bei «mit Guardrails» bestimmen Startrate, Teuerung, Leitplanken und Grenzen die Lebenshaltung genau wie bei der Strategie «Guardrails»; bei gleichen Eingaben und gleichem Vermögensverlauf ist die Entnahme in beiden identisch. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:99](../crates/engine/tests/buckets_guardrails.rs#L99) | 15.11.2026 ok (Test grün) |
| #6/AK3 | Die Guardrails (rein und kombiniert) starten mit der Pensionierung der ersten Person; in der Kombination gemeinsam mit den Töpfen. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:121](../crates/engine/tests/buckets_guardrails.rs#L121) | 15.11.2026 ok (Test grün) |
| #6/AK4 | Ein für einen Kauf reservierter Verkaufserlös zählt für die Guardrails-Rate (rein und kombiniert) nicht zum Vermögen. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:156](../crates/engine/tests/buckets_guardrails.rs#L156) | 15.11.2026 ok (Test grün) |
| #6/AK5 | Nach einem Zufluss rechnen die Guardrails (rein und kombiniert) die Entnahme neu; in der Kombination geht das Geld in Topf 3, und die Topfziele bleiben bis zum nächsten Januar. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:187](../crates/engine/tests/buckets_guardrails.rs#L187) | 15.11.2026 ok (Test grün) |
| #6/AK6 | Netto-Bedarf und Topfziele werden aus der Guardrails-Lebenshaltung berechnet; die Tabelle «3-Topf-Strategie» nennt diese Quelle. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:228](../crates/engine/tests/buckets_guardrails.rs#L228) | 15.11.2026 ok (Test grün) |
| #6/AK7 | Nach einer Kürzung durch die Leitplanke sinken die Ziele von Topf 1 und 2 in der nächsten Januar-Auffüllung entsprechend. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:276](../crates/engine/tests/buckets_guardrails.rs#L276) | 15.11.2026 ok (Test grün) |
| #6/AK8 | Die Topf-Regeln (Januar-Auffüllung, A, B, C, Renditekriterium, Notverkauf, Phase 8) gelten unverändert. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:292](../crates/engine/tests/buckets_guardrails.rs#L292) | 15.11.2026 ok (Test grün) |
| #6/AK9 | Planungen ohne das neue Feld rechnen unverändert, ausser mit der Strategie «Guardrails» bei zwei Personen mit verschiedenem Pensionierungsdatum oder mit reserviertem Verkaufserlös (Golden-Dateien unverändert, keine verwendet Guardrails). | ☑ | **gilt** | [ui-gespeichert.spec.js:282](../e2e/ui-gespeichert.spec.js#L282) | 15.11.2026 ok (Test grün) |
| #6/AK10 | Der Strategiename «3-Topf + Guardrails» erscheint in Ergebnissen, gespeicherten Ergebnissen, Vergleich und Tooltip (#11). | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:347](../crates/engine/tests/buckets_guardrails.rs#L347), [ui-gespeichert.spec.js:282](../e2e/ui-gespeichert.spec.js#L282) | 15.11.2026 ok (Test grün) |
| #6/AK11 | Die Optimierung bietet «3-Topf + Guardrails» als eigene Strategie an (standardmässig nicht angewählt; untere Leitplanke und Anpassung standardmässig fix). | ☑ | **gilt** | [optimize_ranges.rs:177](../crates/engine/tests/optimize_ranges.rs#L177) | 15.11.2026 ok (Test: eigene Strategie, Leitplanke und Anpassung fix; nicht angewählt: ui.spec.js «#6») |
| #6/AK12 | Hilfe, `BESCHREIBUNG.md` und Spezifikation beschreiben die Kombination. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Durchsicht: `BESCHREIBUNG.md:100`, `hilfe/30-entnahme.md:104`; die Spezifikation entfällt mit #99) |

### #7 Jahreswerte: Entnahmerate als Spalte

[Issue #7](https://github.com/ingen63/VivaPlan/issues/7) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #7/AK1 | Entnahme 40'000 pro Jahr bei Total 1'000'000 und Liquid 500'000 am Jahresanfang ergibt 4.0 % bzw. 8.0 %. | ☑ | **gilt** | [ui-ergebnisse.spec.js:475](../e2e/ui-ergebnisse.spec.js#L475) | 17.12.2026 überholt durch #37: Spalte «Liquid» entfällt; Total-Spalte getestet, Rate auf liquidem Vermögen im Diagramm «Entnahme» |
| #7/AK2 | Im ersten Jahr einer im November startenden Simulation: Entnahme der zwei Monate mal 6, geteilt durch das Startvermögen. | ☑ | **gilt** | [ui-ergebnisse.spec.js:475](../e2e/ui-ergebnisse.spec.js#L475) | 15.11.2026 ok (erstes Jahr mit Startvermögen als Basis) |
| #7/AK3 | Jahre mit Einkommen über den Ausgaben zeigen leere Zellen. | ☑ | **gilt** | [ui-ergebnisse.spec.js:475](../e2e/ui-ergebnisse.spec.js#L475) | 15.11.2026 ok (leere Zellen bei Entnahme 0) |
| #7/AK4 | Wechsel nominal/real ändert die Werte nicht. | ☑ | **gilt** | [ui-ergebnisse.spec.js:475](../e2e/ui-ergebnisse.spec.js#L475) | 15.11.2026 ok (nominal gleich real in der Rate) |
| #7/AK5 | Jede Zeile stimmt mit der manuellen Rechnung aus den Spalten «Entnahme», «Total» und «Liquid» (Test mit `examples/Test 1.rplan`). | ☑ | **gilt**: Die Planung `examples/Test 1.rplan` gibt es nicht mehr (#26); prüfen mit der Beispielplanung `example.vplan` oder einer erfundenen Planung. | [ui-ergebnisse.spec.js:475](../e2e/ui-ergebnisse.spec.js#L475) | 15.11.2026 ok (Zeilen stimmen mit der Rechnung aus Entnahme und Vermögen) |

### #8 Jahreswerte: Steuerspalten einklappbar

[Issue #8](https://github.com/ingen63/VivaPlan/issues/8) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-ergebnisse.spec.js:16](../e2e/ui-ergebnisse.spec.js#L16)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #8/AK1 | Beim ersten Öffnen (ohne gespeicherte Wahl) zeigt die Jahrestabelle keine Spalte mit «Steuer». | ☑ | **gilt** | [ui-ergebnisse.spec.js:16](../e2e/ui-ergebnisse.spec.js#L16) | 15.11.2026 ok |
| #8/AK2 | «Steuern anzeigen» blendet die fünf Spalten mit denselben Werten wie bisher ein, ein zweiter Klick blendet sie aus. | ☑ | **gilt** | [ui-ergebnisse.spec.js:16](../e2e/ui-ergebnisse.spec.js#L16) | 15.11.2026 ok (fünf Spalten, zweiter Klick blendet aus) |
| #8/AK3 | Nach Neustart der App gilt die zuletzt gewählte Einstellung. | ☑ | **gilt** | [ui-ergebnisse.spec.js:400](../e2e/ui-ergebnisse.spec.js#L400) | 15.11.2026 ok (Wahl bleibt nach dem Neuladen) |
| #8/AK4 | Kennzahl «Steuern total» bleibt sichtbar. | ☑ | **gilt** | [ui-einstieg.spec.js:161](../e2e/ui-einstieg.spec.js#L161) | 15.11.2026 ok (Test) |
| #8/AK5 | Die Berechnung und ein allfälliger Export sind unverändert. | ☑ | **gilt** | [ui-einstieg.spec.js:161](../e2e/ui-einstieg.spec.js#L161) | 15.11.2026 ok (Test) |
| #8/AK6 | Das Umschalten verschiebt keine anderen Spalten. | ☑ | **gilt** | [ui-einstieg.spec.js:161](../e2e/ui-einstieg.spec.js#L161) | 15.11.2026 ok (Test) |
| #8/AK7 | Steht die gespeicherte Einstellung nicht zur Verfügung (zum Beispiel Datenverzeichnis nicht lesbar), gilt eingeklappt. | ☑ | **gilt** | [ui-ergebnisse.spec.js:400](../e2e/ui-ergebnisse.spec.js#L400) | 15.11.2026 ok (Speicher nicht lesbar: eingeklappt) |

### #9 3-Topf-Herleitung aufklappbar in den Jahreswerten

[Issue #9](https://github.com/ingen63/VivaPlan/issues/9) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-ergebnisse.spec.js:375](../e2e/ui-ergebnisse.spec.js#L375)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #9/AK1 | Ein 3-Topf-Lauf hat keine Karte «3-Topf-Strategie, Herleitung …». | ☑ | **gilt** | [ui-ergebnisse.spec.js:362](../e2e/ui-ergebnisse.spec.js#L362) | 15.11.2026 ok (keine Karte) |
| #9/AK2 | In den Jahreswerten lässt sich zu einem Jahr mit Auffüllung die Herleitung aufklappen, mit allen Angaben nach Abschnitt 10. | ☑ | **gilt** | [ui-ergebnisse.spec.js:362](../e2e/ui-ergebnisse.spec.js#L362) | 15.11.2026 ok (Herleitung mit Netto-Bedarf, PK-Rente, Kriterium, Umbuchungen) |
| #9/AK3 | Jahre ohne Auffüllung haben keine Aufklapp-Zeile. | ☑ | **gilt** | [ui-einstieg.spec.js:185](../e2e/ui-einstieg.spec.js#L185) | 15.11.2026 ok (Test) |
| #9/AK4 | Läufe ohne 3-Topf-Strategie zeigen keine Aufklapp-Zeilen. | ☑ | **gilt** | [ui-einstieg.spec.js:185](../e2e/ui-einstieg.spec.js#L185) | 15.11.2026 ok (Test) |
| #9/AK5 | Der UI-Test zur Herleitung (`ui-tests/ui.spec.js:728`), die 3-Topf-Spezifikation (Abschnitt 10), die Hilfe und die Beschreibung sind nachgeführt. | ☑ | **gilt**: Einmalige Nachführung; der Test liegt heute in `e2e/ui-*.spec.js` (#48). | [ui-ergebnisse.spec.js:362](../e2e/ui-ergebnisse.spec.js#L362) | 15.11.2026 ok (Test, Hilfe und Beschreibung vorhanden) |
| #9/AK6 | Beim Wechsel des gewählten Einzellaufs zeigt die Tabelle die Herleitung des neuen Laufs. | ☑ | **gilt** | [ui-einstieg.spec.js:216](../e2e/ui-einstieg.spec.js#L216) | 15.11.2026 ok (Test) |

### #10 Ereignisliste ohne 3-Topf-Meldungen

[Issue #10](https://github.com/ingen63/VivaPlan/issues/10) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-ergebnisse.spec.js:375](../e2e/ui-ergebnisse.spec.js#L375)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #10/AK1 | Ein 3-Topf-Lauf zeigt in der Karte «Ereignisse» keine Zeile zu Auffüllung, Zufluss oder Reservierung. | ☑ | **gilt** | [ui-ergebnisse.spec.js:362](../e2e/ui-ergebnisse.spec.js#L362) | 15.11.2026 ok (Ereignisliste ohne «Topf 1») |
| #10/AK2 | Pensionierung, Kapitalbezug, Käufe, Verkäufe, Notverkäufe, Defizitphase und Geld aufgebraucht stehen weiterhin in der Liste. | ☑ | **gilt** | [ui-einstieg.spec.js:185](../e2e/ui-einstieg.spec.js#L185) | 15.11.2026 ok (Test) |
| #10/AK3 | Ein Lauf ohne 3-Topf-Strategie zeigt dieselbe Liste wie bisher. | ☑ | **gilt** | [ui-einstieg.spec.js:185](../e2e/ui-einstieg.spec.js#L185) | 15.11.2026 ok (Test) |
| #10/AK4 | Jeder reservierte Verkaufserlös ist in den Jahreswerten unter der Herleitung (#9) zu finden. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Sichtprüfung vom Anwender) |
| #10/AK5 | Zeitleiste und Grafikmarken sind unverändert. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Sichtprüfung vom Anwender) |
| #10/AK6 | Der UI-Test, der 3-Topf-Ereignisse in der Liste erwartet, ist angepasst. | ☑ | **gilt** | [ui-ergebnisse.spec.js:362](../e2e/ui-ergebnisse.spec.js#L362) | 15.11.2026 ok (Test erwartet keine 3-Topf-Ereignisse mehr) |

### #11 Gespeicherte Ergebnisse: Strategie-Tooltip mit Parametern

[Issue #11](https://github.com/ingen63/VivaPlan/issues/11) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-gespeichert.spec.js:295](../e2e/ui-gespeichert.spec.js#L295)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #11/AK1 | Mouseover über «3-Topf» zeigt Jahre Topf 1 und 2 und die Renditeschwelle mit den Werten des Ergebnisses (nicht der aktuellen Planung). | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok (Tooltip zeigt Werte des Ergebnisses, nicht der aktuellen Planung) |
| #11/AK2 | Jede der sechs Strategien zeigt genau ihre Parameter. | ☑ | **gilt**: Heute sieben Strategien (#6: «3-Topf + Guardrails»). | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 20.12.2026 ok (Handprüfung nach #467) |
| #11/AK3 | Die Werte stimmen mit dem Reiter «Parameter» (#5) überein. | ☑ | **gilt** | [ui-einstieg.spec.js:241](../e2e/ui-einstieg.spec.js#L241) | 15.11.2026 ok (Test) |
| #11/AK4 | Der Tooltip ist per Tastaturfokus erreichbar. | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok (Tastaturfokus zeigt den Tooltip) |
| #11/AK5 | Ein altes Ergebnis ohne Kurzform zeigt «Parameter nicht verfügbar», ohne Fehler. | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok («Parameter nicht verfügbar») |
| #11/AK6 | Die Liste lädt nicht langsamer (Ergebnisdaten werden dafür nicht geladen). | ☑ | **gilt** | kein Test | 15.11.2026 ok (Prüfung in der App vom Anwender) |

### #12 Gespeicherte Ergebnisse: Spalte «Zeitreihe» statt «Art»

[Issue #12](https://github.com/ingen63/VivaPlan/issues/12) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #12/AK1 | Liste und Vergleich haben keine Spalte «Art», aber eine Spalte «Zeitreihe». | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok (Spalte Zeitreihe, keine Spalte Art) |
| #12/AK2 | Ein historisches oder Bootstrap-Ergebnis zeigt den Reihennamen ohne Pfad und «.csv». | ☑ | **gilt**: in der neuen Fassung (Kommentar in #12 vom 15.11.2026): Die Spalte «Zeitreihe» zeigt den Namen der Anlagestrategie bzw. der Reihe | [ui-einstieg.spec.js:262](../e2e/ui-einstieg.spec.js#L262) | 15.11.2026 ok (Test, in der neuen Fassung vom 15.11.2026) |
| #12/AK3 | Feste und parametrische Ergebnisse zeigen «feste Renditen» bzw. «parametrisch» in Grau. | ☑ | **gilt** | [ui-einstieg.spec.js:262](../e2e/ui-einstieg.spec.js#L262) | 15.11.2026 ok (Test, auch Grau) |
| #12/AK4 | Ein Ergebnis zeigt auch nach Änderung der Zeitreihe in der aktuellen Planung weiterhin die Zeitreihe von damals. | ☑ | **gilt**: Sinngemäss: Änderung der Anlagestrategie statt der Zeitreihe (#69). | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok (Ergebnis behält die Werte von damals) |
| #12/AK5 | Einzellauf, Szenarien und Anzahl Läufe sind weiterhin erkennbar (zweite Zeile in «Ergebnis»). | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok («Einzellauf» in der zweiten Zeile) |
| #12/AK6 | Alte Einträge zeigen «–» ohne Fehler. | ☑ | **gilt** | [ui-gespeichert.spec.js:32](../e2e/ui-gespeichert.spec.js#L32) | 15.11.2026 ok (alte Einträge «–») |

### #13 Gespeicherte Ergebnisse: 5-%-Vermögen und Warnsymbol bei Notverkauf

[Issue #13](https://github.com/ingen63/VivaPlan/issues/13) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-gespeichert.spec.js:74](../e2e/ui-gespeichert.spec.js#L74)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #13/AK1 | Ein Monte-Carlo-Ergebnis zeigt «Erfolgsquote · 5 %: Betrag», der Betrag entspricht dem 5. Perzentil der Ergebnistabelle der Übersicht; der Median steht im Tooltip. | ☑ | **gilt** | [ui-gespeichert.spec.js:74](../e2e/ui-gespeichert.spec.js#L74) | 15.11.2026 ok («90 % · 5 %: 1.2 Mio», Median im Tooltip) |
| #13/AK2 | Mit `examples/Test 1.rplan` und einem Notverkauf in mindestens 5 % der Läufe erscheint das Symbol, der Tooltip nennt Anteil und Anzahl Läufe. | ☑ | **gilt**: Die Planung `examples/Test 1.rplan` gibt es nicht mehr (#26); prüfen mit der Beispielplanung `example.vplan` oder einer erfundenen Planung. Im Issue nicht abgehakt. | [ui-gespeichert.spec.js:74](../e2e/ui-gespeichert.spec.js#L74) | 15.11.2026 ok (Tooltip nennt Anteil und Anzahl Läufe) |
| #13/AK3 | Bei weniger als 5 % Läufen mit Notverkauf erscheint kein Symbol. | ☑ | **gilt** | [ui-gespeichert.spec.js:74](../e2e/ui-gespeichert.spec.js#L74) | 15.11.2026 ok |
| #13/AK4 | Eine Planung ohne Notverkauf oder ohne Immobilien zeigt kein Symbol. | ☑ | **gilt** | [ui-gespeichert.spec.js:74](../e2e/ui-gespeichert.spec.js#L74) | 15.11.2026 ok |
| #13/AK5 | Ein geplanter Verkauf löst das Symbol nicht aus. | ☑ | **gilt** | [ui-einstieg.spec.js:262](../e2e/ui-einstieg.spec.js#L262) | 15.11.2026 ok (Test) |
| #13/AK6 | Ein Einzellauf mit Notverkauf zeigt das Symbol. | ☑ | **gilt** | [ui-gespeichert.spec.js:74](../e2e/ui-gespeichert.spec.js#L74) | 15.11.2026 ok |
| #13/AK7 | Alte Einträge ohne Angabe werden fehlerfrei und ohne Symbol angezeigt. | ☑ | **gilt** | [ui-gespeichert.spec.js:74](../e2e/ui-gespeichert.spec.js#L74) | 15.11.2026 ok |
| #13/AK8 | Wird in den Einstellungen (#25) eine andere Schwelle gewählt, gilt sie. | ☑ | **überholt**: durch #25: Die Schwelle ist keine Einstellung geworden und gilt fest mit 5 % (Kommentar in #25). | kein Test | 17.12.2026 überholt durch #25: Schwelle fest 5 % (`EMERGENCY_WARN_SHARE`) |

### #14 Pflichteingaben prüfen und markieren

[Issue #14](https://github.com/ingen63/VivaPlan/issues/14) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/mandatory_inputs.rs:1](../crates/engine/tests/mandatory_inputs.rs#L1), [ui-start.spec.js:397](../e2e/ui-start.spec.js#L397) (+1)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #14/AK1 | Leerer Name: Fehler am Feld, Start blockiert. | ☑ | **gilt** | [ui-start.spec.js:397](../e2e/ui-start.spec.js#L397) | 15.11.2026 ok |
| #14/AK2 | Leeres oder ungültiges Geburtsdatum: Fehler am Feld, Start blockiert. | ☑ | **gilt** | [ui-start.spec.js:397](../e2e/ui-start.spec.js#L397) | 15.11.2026 ok |
| #14/AK3 | Jede Zeile der Pflichtliste hat einen Test, der den Fehler auslöst und die Meldung prüft. | ☑ | **gilt** | [tests/mandatory_inputs.rs:1](../crates/engine/tests/mandatory_inputs.rs#L1) | 15.11.2026 ok |
| #14/AK4 | Sind alle Pflichtfelder gültig, startet die Simulation wie bisher. | ☑ | **gilt** | [ui-start.spec.js:397](../e2e/ui-start.spec.js#L397) | 15.11.2026 ok |
| #14/AK5 | Beim Blockieren führt der Verweis in den ersten Abschnitt mit Fehler. | ☑ | **gilt** | [ui-start.spec.js:397](../e2e/ui-start.spec.js#L397) | 15.11.2026 ok (Meldung nennt «Haushalt») |
| #14/AK6 | Verkaufsdatum vor dem Simulationsstart: Warnung im Abschnitt Immobilien. | ☑ | **gilt** | [src/validate/realestate.rs:163](../crates/engine/src/validate/realestate.rs#L163) | 15.11.2026 ok (Warnung «Verkaufszeitpunkt liegt vor dem Simulationsstart» (Test in validate.rs:1295)) |
| #14/AK7 | Die Liste in der Spezifikation stimmt mit den Prüfungen in der Engine überein. | ☑ | **gilt** | [tests/mandatory_inputs.rs:1](../crates/engine/tests/mandatory_inputs.rs#L1) | 15.11.2026 ok (jede Zeile der Liste hat einen Test) |

### #15 Meilensteine: «Verwendet» entfällt, Löschen mit Umstellung

[Issue #15](https://github.com/ingen63/VivaPlan/issues/15) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-start.spec.js:334](../e2e/ui-start.spec.js#L334), [ui-start.spec.js:373](../e2e/ui-start.spec.js#L373)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #15/AK1 | Keine Spalte «Verwendet». | ☑ | **gilt** | [ui-start.spec.js:334](../e2e/ui-start.spec.js#L334) | 15.11.2026 ok |
| #15/AK2 | Meilenstein «AHV» löschen: Dialog nennt Verwendung und Datum; danach zeigt die AHV-Rente das feste Datum, die Rechnung liefert dieselben Zahlen wie vorher. | ☑ | **gilt** | [ui-start.spec.js:334](../e2e/ui-start.spec.js#L334) | 15.11.2026 ok (Dialog, Datum, gleiches Endvermögen) |
| #15/AK3 | Bei «Alter von» wird das berechnete Datum eingetragen. | ☑ | **gilt** | [ui-start.spec.js:373](../e2e/ui-start.spec.js#L373) | 15.11.2026 ok |
| #15/AK4 | Rückgängig stellt Meilenstein und Verwendungen wieder her. | ☑ | **gilt** | [ui-start.spec.js:334](../e2e/ui-start.spec.js#L334) | 15.11.2026 ok (Rückgängig) |
| #15/AK5 | «Pensionierung», «Simulationsstart» und «Simulationsende» lassen sich nicht löschen. | ☑ | **gilt**: «Pensionierung» heisst seit #51 «Bezug Pensionskasse»; gesperrt sind heute Simulationsstart, Simulationsende, Bezug Pensionskasse und AHV-Bezug (#51/AK1). | [ui-start.spec.js:334](../e2e/ui-start.spec.js#L334) | 15.11.2026 ok |
| #15/AK6 | Nicht verwendete Meilensteine lassen sich ohne Dialog löschen. | ☑ | **gilt** | [ui-start.spec.js:373](../e2e/ui-start.spec.js#L373) | 15.11.2026 ok |
| #15/AK7 | Doppelter Zeitpunkt in einer Reihe: genau eine Zeile bleibt, mit Hinweis. | ☑ | **gilt** | [ui-start.spec.js:373](../e2e/ui-start.spec.js#L373) | 15.11.2026 ok |
| #15/AK8 | Variation und Optimierung laufen nach dem Löschen eines anderen Meilensteins unverändert. | ☑ | **gilt** | [ui-start.spec.js:373](../e2e/ui-start.spec.js#L373) | 17.12.2026 ok (Test, Kommandozeile: `run --json` und `optimize --compare` mit und ohne Meilenstein byte-gleich) |

### #16 «Altersguthaben heute» → «per Simulationsstart»

[Issue #16](https://github.com/ingen63/VivaPlan/issues/16) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #16/AK1 | Bei Start 11.2026 heisst das Feld «Altersguthaben per Simulationsstart (11.2026)»; nach Änderung des Starts auf 03.2027 ändert sich der Text sofort. | ☑ | **gilt** | [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74) | 15.11.2026 ok |
| #16/AK2 | Die Bezeichnung gilt für beide Personen. | ☑ | **gilt** | [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74) | 15.11.2026 ok (zwei Personen) |
| #16/AK3 | «Altersguthaben heute» kommt in Editor, Hilfe und Beschreibung nicht mehr vor. | ☑ | **gilt** | [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74) | 15.11.2026 ok (alte Bezeichnungen in Editor, Hilfe und Beschreibung nicht mehr gefunden (grep)) |
| #16/AK4 | Oberflächentests sind nachgeführt. | ☑ | **gilt** | [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74) | 15.11.2026 ok |

### #17 «Bestände heute» → «per Simulationsstart»

[Issue #17](https://github.com/ingen63/VivaPlan/issues/17) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #17/AK1 | Karte und Einleitung tragen die neue Bezeichnung mit dem aktuellen Start. | ☑ | **gilt** | [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74) | 15.11.2026 ok |
| #17/AK2 | Die Felder 3a-Guthaben und Marktwert tragen die neue Bezeichnung. | ☑ | **gilt** | [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74) | 15.11.2026 ok |
| #17/AK3 | «Bestände heute», «Aktuelle Bestände», «Guthaben heute» und «Marktwert heute» kommen in Editor, Hilfe und Beschreibung nicht mehr vor. | ☑ | **gilt** | [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74) | 15.11.2026 ok (alte Bezeichnungen nicht mehr gefunden (grep)) |
| #17/AK4 | Oberflächentests sind nachgeführt. | ☑ | **gilt** | [ui-start.spec.js:74](../e2e/ui-start.spec.js#L74) | 15.11.2026 ok |

### #18 Liquiditätsreserve nur für die Strategie «Standard»

[Issue #18](https://github.com/ingen63/VivaPlan/issues/18) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/reserve_standard_only.rs:1](../crates/engine/tests/reserve_standard_only.rs#L1), [ui-optimierung.spec.js:61](../e2e/ui-optimierung.spec.js#L61)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #18/AK1 | «Vermögen & Anlage» enthält die Reserve nicht mehr, die Karte «Standard» enthält sie. | ☑ | **gilt**: «Liquiditätsreserve» heisst seit #54 «Cash-Reserve». | [ui-optimierung.spec.js:61](../e2e/ui-optimierung.spec.js#L61) | 15.11.2026 ok |
| #18/AK2 | Eine Planung mit Strategie Standard und Reserve 6 liefert dieselben Ergebnisse wie vor der Änderung (Regressionstest mit den Golden-Dateien). | ☑ | **gilt** | [tests/reserve_standard_only.rs:39](../crates/engine/tests/reserve_standard_only.rs#L39) | 15.11.2026 ok (Standard rechnet mit der Reserve; Golden-Dateien grün) |
| #18/AK3 | Eine Planung mit Guardrails und Reserve 6 rechnet mit 3 Monaten, der Hinweis erscheint beim Laden einmal. | ☑ | **überholt**: durch #74: Der Hinweis erscheint nur einmal, beim ersten Laden einer betroffenen Planung. | [ui-optimierung.spec.js:61](../e2e/ui-optimierung.spec.js#L61) | 15.11.2026 ok (Hinweis einmal (jetzt nach #74)) |
| #18/AK4 | Die Optimierung bietet die Reserve weiterhin nur für Standard an. | ☑ | **gilt** | [optimize_ranges.rs:168](../crates/engine/tests/optimize_ranges.rs#L168) | 15.11.2026 ok (Test) |
| #18/AK5 | Hilfe, Beschreibung und Tests sind nachgeführt. | ☑ | **gilt** | [ui-optimierung.spec.js:61](../e2e/ui-optimierung.spec.js#L61) | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, BESCHREIBUNG, Code); Beispiel `10-editor.md:298` falsch, siehe #54/AK9 |

### #19 Zeitreihen-Erklärungen in ein Info-Popup

[Issue #19](https://github.com/ingen63/VivaPlan/issues/19) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-start.spec.js:98](../e2e/ui-start.spec.js#L98)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #19/AK1 | Die Karte «Zeitreihe» enthält unter der Tabelle keine festen Erklärungstexte mehr. | ☑ | **überholt**: durch #69: Die Karte «Zeitreihe» gibt es nicht mehr; die Erklärung steht im Info-Popup der Anlagestrategie. | kein Test | 15.11.2026 überholt, nicht geprüft |
| #19/AK2 | Maus auf ⓘ öffnet das Popup mit dem bisherigen Text; Tastaturfokus und Klick öffnen es ebenfalls, Esc schliesst es. | ☑ | **gilt**: Heute für das Info-Popup der Anlagestrategie (Test #19/#69). | [ui-start.spec.js:98](../e2e/ui-start.spec.js#L98) | 15.11.2026 ok |
| #19/AK3 | Das Popup bleibt offen, wenn die Maus hineinbewegt wird. | ☑ | **gilt**: Heute für das Info-Popup der Anlagestrategie. | [ui-start.spec.js:98](../e2e/ui-start.spec.js#L98) | 15.11.2026 ok |
| #19/AK4 | Die Info zur gewählten Reihe bleibt sichtbar. | ☑ | **überholt**: durch den Kommentar im Issue (Info in der Tabellenzeile) und danach #69 (keine Tabelle der Reihen mehr). | kein Test | 15.11.2026 überholt, nicht geprüft |
| #19/AK5 | Der Ordnerpfad lässt sich aus dem Popup kopieren. | ☑ | **überholt**: durch #69: Seit #69 gibt es keine eigenen Dateien und keinen Ordnerpfad mehr (Kommentar in #19 vom 15.11.2026) | kein Test | 15.11.2026 überholt, nicht geprüft |
| #19/AK6 | Der Inhalt der Texte ist unverändert. | ☑ | **überholt**: durch den Kommentar im Issue (Texte gekürzt) und #69 (Texte zur Anlagestrategie). | kein Test | 15.11.2026 überholt, nicht geprüft |
| #19/K1 (Kommentar) | Unter der Tabelle steht keine Zeile «Gewählt:» mehr; ein Fehler zur Reihe wird weiterhin angezeigt. | ☑ | **überholt**: durch #69: keine Tabelle der Reihen mehr. | kein Test | – |
| #19/K2 (Kommentar) | Jede Reihe hat ein ⓘ; Maus, Tastaturfokus und Klick öffnen das Popup, Esc schliesst es. | ☑ | **überholt**: durch #69: keine Tabelle der Reihen mehr; das Popup gibt es je Anlagestrategie. | kein Test | – |
| #19/K3 (Kommentar) | Jeder Popup-Text hat höchstens 2 Zeilen. | ☑ | **unklar**: Gilt die Grenze von 2 Zeilen auch für die Texte der Anlagestrategie? | kein Test | – |
| #19/K4 (Kommentar) | Die Texte der vier mitgelieferten Reihen entsprechen dem Vorschlag oder der abgestimmten Fassung. | ☑ | **überholt**: durch #69 und #90: Die vier Reihen sind nicht mehr einzeln wählbar, Pictet ist entfernt. | kein Test | – |
| #19/K5 (Kommentar) | Die vollständigen Quellenangaben (mit Stand der Daten) bleiben in den Dateien erhalten. | ☑ | **gilt** | kein Test | – |
| #19/K6 (Kommentar) | Test und Hilfe nachgeführt. | ☑ | **gilt** | kein Test | – |

### #20 Optimierung: Ziel wählbar

[Issue #20](https://github.com/ingen63/VivaPlan/issues/20) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/optimize_goal.rs:1](../crates/engine/tests/optimize_goal.rs#L1), [ui-optimierung.spec.js:300](../e2e/ui-optimierung.spec.js#L300)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #20/AK1 | Die Optimierung hat die Auswahl «Ziel»; Standard ist Ziel 1; die Ergebnisse für Ziel 1 sind identisch mit denen vor der Änderung (Regressionstest). | ☑ | **gilt** | [tests/optimize_goal.rs:44](../crates/engine/tests/optimize_goal.rs#L44) | 15.11.2026 ok (Ziel 1 ist Standard und wertet wie bisher) |
| #20/AK2 | Bei Ziel 2 zeigt die Ergebnistabelle je Strategie den Anteil Läufe mit ungeplantem Immobilienverkauf; die Reihenfolge richtet sich nach diesem Anteil, bei Gleichstand nach der Ruinwahrscheinlichkeit. | ☑ | **gilt** | [tests/optimize_goal.rs:61](../crates/engine/tests/optimize_goal.rs#L61) | 15.11.2026 ok (sortiert nach Anteil, dann Ruin) |
| #20/AK3 | Strategien mit Konsum unter K % der geplanten Ausgaben werden nicht als beste gewählt. | ☑ | **gilt** | [tests/optimize_goal.rs:76](../crates/engine/tests/optimize_goal.rs#L76) | 15.11.2026 ok (Mindestkonsum als Nebenbedingung) |
| #20/AK4 | Mit `examples/Test 1.rplan` liefert Ziel 2 eine Strategie mit höchstens so vielen ungeplanten Verkäufen wie Ziel 1. | ☑ | **gilt**: Die Planung `examples/Test 1.rplan` gibt es nicht mehr (#26); prüfen mit der Beispielplanung `example.vplan` oder einer erfundenen Planung. | [engine/tests/optimize_goal.rs](../crates/engine/tests/optimize_goal.rs) `issue_463_ak1_goal_two_has_at_most_the_emergency_sales_of_goal_one` | 17.12.2026 ok (Kommandozeile: Ziel 1 → Guardrails, Ziel 2 → VPW, Bootstrap seed 1); 20.12.2026 ok (Test, #463) |
| #20/AK5 | Planungen ohne Immobilien: Ziel 2 ist nicht wählbar (mit Hinweis). | ☑ | **gilt** | [tests/optimize_goal.rs:136](../crates/engine/tests/optimize_goal.rs#L136) | 15.11.2026 ok (Ziel 2 braucht eine Immobilie) |
| #20/AK6 | Das Ziel steht in der Plandatei und in der Hilfe. | ☑ | **gilt** | [tests/optimize_goal.rs:155](../crates/engine/tests/optimize_goal.rs#L155) | 15.11.2026 ok (Ziel in der Plandatei; Hilfe nicht verglichen) |

### #21 Variationen ohne feste Obergrenze, Warnung ab 60 s

[Issue #21](https://github.com/ingen63/VivaPlan/issues/21) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-ergebnisse.spec.js:542](../e2e/ui-ergebnisse.spec.js#L542)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #21/AK1 | Mit 1'001 Kombinationen (bisher abgelehnt) wird die Berechnung angeboten. | ☑ | **gilt** | [ui-ergebnisse.spec.js:542](../e2e/ui-ergebnisse.spec.js#L542) | 15.11.2026 ok |
| #21/AK2 | Bei geschätzten 90 s erscheint die Warnung mit Dauer und Läufen; «Abbrechen» startet nichts, «Trotzdem starten» startet. | ☑ | **gilt** | [ui-ergebnisse.spec.js:542](../e2e/ui-ergebnisse.spec.js#L542) | 15.11.2026 ok |
| #21/AK3 | Bei geschätzten 30 s keine Warnung. | ☑ | **gilt** | [ui-ergebnisse.spec.js:542](../e2e/ui-ergebnisse.spec.js#L542) | 15.11.2026 ok |
| #21/AK4 | Die Zusammenfassung der Variationen nennt keine Grenze mehr ausser der technischen. | ☑ | **gilt** | [ui-ergebnisse.spec.js:542](../e2e/ui-ergebnisse.spec.js#L542) | 15.11.2026 ok |
| #21/AK5 | 1'000'001 Kombinationen werden mit der technischen Meldung abgelehnt, ohne die App zu belasten. | ☑ | **gilt** | [ui-ergebnisse.spec.js:542](../e2e/ui-ergebnisse.spec.js#L542) | 15.11.2026 ok |
| #21/AK6 | Abbrechen bleibt während der Berechnung möglich. | ☑ | **gilt** | [ui-cancel.spec.js:41](../e2e/ui-cancel.spec.js#L41) | 15.11.2026 ok (Abbrechen läuft (ui-cancel.spec.js:41)) |

### #22 Legenden: gestrichelte Linien

[Issue #22](https://github.com/ingen63/VivaPlan/issues/22) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-ergebnisse.spec.js:625](../e2e/ui-ergebnisse.spec.js#L625)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #22/AK1 | In «Bandbreite des Gesamtvermögens» zeigt die Legende «1. und 99. Perzentil» als gestricheltes Linien-Symbol in der Farbe des Diagramms. | ☑ | **gilt** | [ui-ergebnisse.spec.js:625](../e2e/ui-ergebnisse.spec.js#L625) | 15.11.2026 ok |
| #22/AK2 | Die Legende der Verteilung des Endvermögens nennt die fünf Perzentil-Linien mit gestricheltem Symbol. | ☑ | **gilt** | [ui-ergebnisse.spec.js:625](../e2e/ui-ergebnisse.spec.js#L625) | 15.11.2026 ok |
| #22/AK3 | Übersicht und Grafiken zeigen dieselben Legenden. | ☑ | **gilt** | [ui-ergebnisse.spec.js:625](../e2e/ui-ergebnisse.spec.js#L625) | 15.11.2026 ok |
| #22/AK4 | Jede Linie in den beiden Diagrammen hat einen Legendeneintrag und umgekehrt. | ☑ | **gilt** | [ui-ergebnisse.spec.js:625](../e2e/ui-ergebnisse.spec.js#L625) | 15.11.2026 ok (fünf gestrichelte Linien, Legende dazu) |
| #22/AK5 | Die Legenden sind im hellen und dunklen Erscheinungsbild lesbar. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Sichtprüfung vom Anwender, hell und dunkel) |

### #23 Übersicht: Immobilienverkäufe statt Notverkäufe und Einmalzahlungen

[Issue #23](https://github.com/ingen63/VivaPlan/issues/23) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-ergebnisse.spec.js:113](../e2e/ui-ergebnisse.spec.js#L113), [ui-ergebnisse.spec.js:510](../e2e/ui-ergebnisse.spec.js#L510)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #23/AK1 | Die Übersicht hat keine Karte und keine Spalte «Einmalzahlungen». | ☑ | **gilt** | [ui-ergebnisse.spec.js:510](../e2e/ui-ergebnisse.spec.js#L510) | 15.11.2026 ok |
| #23/AK2 | Die Spalte heisst «Immobilienverkäufe» und zeigt pro Verkauf eine Zeile «Haus: 05.2034». | ☑ | **gilt** | [ui-ergebnisse.spec.js:510](../e2e/ui-ergebnisse.spec.js#L510) | 15.11.2026 ok |
| #23/AK3 | Ein Notverkauf trägt das Warnsymbol, ein geplanter Verkauf nicht. | ☑ | **gilt** | [ui-ergebnisse.spec.js:510](../e2e/ui-ergebnisse.spec.js#L510) | 15.11.2026 ok |
| #23/AK4 | Ein Lauf mit zwei Verkäufen zeigt zwei Zeilen. | ☑ | **gilt** | [ui-ergebnisse.spec.js:510](../e2e/ui-ergebnisse.spec.js#L510) | 15.11.2026 ok |
| #23/AK5 | Die Kennzahlkarte «Notverkäufe» zeigt die Zahlen wie bisher. | ☑ | **gilt** | [ui-abnahme.spec.js:20](../e2e/ui-abnahme.spec.js#L20) | 15.11.2026 ok (Test) |
| #23/AK6 | Planungen ohne Immobilien zeigen die Spalte nicht. | ☑ | **gilt** | [ui-ergebnisse.spec.js:510](../e2e/ui-ergebnisse.spec.js#L510) | 15.11.2026 ok |
| #23/AK7 | Zahlen und Daten stimmen mit den Immobilienereignissen des jeweiligen Perzentil-Laufs überein. | ☑ | **gilt** | [ui-ergebnisse.spec.js:510](../e2e/ui-ergebnisse.spec.js#L510) | 15.11.2026 ok |

### #24 Berechnete Variationen in «Einzelne Läufe» und «Jahreswerte» wählbar

[Issue #24](https://github.com/ingen63/VivaPlan/issues/24) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/rerun_paths.rs:1](../crates/engine/tests/rerun_paths.rs#L1), [ui-optimierung.spec.js:264](../e2e/ui-optimierung.spec.js#L264)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #24/AK1 | Ein Monte-Carlo-Ergebnis mit zwei Variationen zeigt in «Einzelne Läufe» und «Jahreswerte» zwei Auswahlfelder mit den berechneten Stufen. | ☑ | **gilt** | [ui-optimierung.spec.js:265](../e2e/ui-optimierung.spec.js#L265) | 15.11.2026 ok |
| #24/AK2 | Die Auswahl «Aktienanteil 30 %, Kapitalbezug 60 %» zeigt den 50.-Perzentil-Lauf dieser Stufe; sein Endvermögen stimmt mit dem Wert in der Szenarientabelle überein. | ☑ | **gilt** | [ui-optimierung.spec.js:265](../e2e/ui-optimierung.spec.js#L265) | 15.11.2026 ok |
| #24/AK3 | Der Wechsel dauert wenige Sekunden und löst keinen vollständigen Durchlauf aus. | ☑ | **gilt** | [ui-optimierung.spec.js:265](../e2e/ui-optimierung.spec.js#L265) | 15.11.2026 ok (nur «rerun_paths», kein vollständiger Lauf) |
| #24/AK4 | Die Auswahl wirkt in beiden Reitern; die anderen Reiter zeigen Planwerte mit Vermerk. | ☑ | **gilt** | [ui-optimierung.spec.js:265](../e2e/ui-optimierung.spec.js#L265) | 15.11.2026 ok |
| #24/AK5 | Bei gespeicherten Ergebnissen funktioniert die Auswahl; bei abweichendem Endvermögen erscheint der Hinweis. | ☑ | **gilt** | [ui-abnahme.spec.js:31](../e2e/ui-abnahme.spec.js#L31) | 15.11.2026 ok (Test: Hinweis bei abweichendem Endvermögen; gespeicherte Ergebnisse laufen über dieselbe Funktion) |
| #24/AK6 | Der Einzellauf mit Variationen funktioniert wie bisher. | ☑ | **gilt** | [ui-abnahme.spec.js:31](../e2e/ui-abnahme.spec.js#L31) | 15.11.2026 ok (Test) |

### #25 Einstellungen (Grenzen AHV-/PK-Bezug, Maximalbetrag 3a)

[Issue #25](https://github.com/ingen63/VivaPlan/issues/25) · geschlossen · Umsetzung: `477381f` (altes Repository) · Tests zum Issue ohne Kriterium: [engine/src/upgrade.rs:488](../crates/engine/src/upgrade.rs#L488), [engine/src/validate/tests.rs:493](../crates/engine/src/validate/tests.rs#L493) (+3)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #25/AK1 | Die App hat einen erreichbaren Bereich «Einstellungen» mit den fünf Einstellungen der Tabelle, je mit Beschriftung, Einheit und Standardwert. | ☑ | **gilt**: Laut Kommentar fünf Einstellungen (die Schwelle von #13 entfällt). | [engine/src/settings.rs:69](../crates/engine/src/settings.rs#L69), [ui-optimierung.spec.js:421](../e2e/ui-optimierung.spec.js#L421) | 15.11.2026 ok (Test grün) |
| #25/AK2 | Eine Änderung wird gespeichert und gilt nach einem Neustart der App weiterhin. Ohne gespeicherten Wert gilt der Standardwert. | ☑ | **gilt** | [ui-optimierung.spec.js:421](../e2e/ui-optimierung.spec.js#L421) | 15.11.2026 ok (Test grün) |
| #25/AK3 | Eine Schaltfläche «Standardwerte» setzt alle Einstellungen (nach Rückfrage) auf die Standardwerte zurück. | ☑ | **gilt** | [ui-optimierung.spec.js:421](../e2e/ui-optimierung.spec.js#L421) | 15.11.2026 ok (Test grün) |
| #25/AK4 | Prüfung der Eingabe: Die untere Grenze ist höchstens so gross wie die obere Grenze. Alter sind ganze Jahre. Der Maximalbetrag ist 0 oder mehr. Ein ungültiger Wert wird mit klarer Meldung abgelehnt und nicht gespeichert (Beispiel: untere Grenze AHV 71 bei oberer Grenze 70). | ☑ | **gilt** | [engine/src/settings.rs:83](../crates/engine/src/settings.rs#L83), [ui-optimierung.spec.js:421](../e2e/ui-optimierung.spec.js#L421) | 15.11.2026 ok (Test grün) |
| #25/AK5 | Die Grenzen für AHV-Bezug und Bezug Pensionskasse (#51) und der Maximalbetrag der 3a (#52) werden an einer Stelle aus den Einstellungen gelesen und dem Rechenkern als Parameter übergeben. Der Rechenkern kennt die Standardwerte als Rückfall (für Kommandozeile und Tests). | ☑ | **gilt** | [engine/tests/milestones_limits.rs:169](../crates/engine/tests/milestones_limits.rs#L169) | 15.11.2026 ok (Test grün) |
| #25/AK6 | Beispiel: Obere Grenze Bezug Pensionskasse 67 statt 65: Ein Bezug mit 67 Jahren ist gültig, mit 68 wird er abgelehnt. Der Standard 65 des Meilensteins ändert sich dadurch nicht. | ☑ | **gilt** | [engine/tests/milestones_limits.rs:169](../crates/engine/tests/milestones_limits.rs#L169), [ui-optimierung.spec.js:456](../e2e/ui-optimierung.spec.js#L456) | 15.11.2026 ok (Test grün) |
| #25/AK7 | Die Einstellungen ändern keine Planungsdatei und kein gespeichertes Ergebnis. Liegt eine Planung nach einer Änderung ausserhalb der neuen Grenzen, meldet die Prüfung das mit klarer Meldung (siehe #51). | ☑ | **gilt** | [ui-abnahme.spec.js:67](../e2e/ui-abnahme.spec.js#L67) | 15.11.2026 ok (Test) |
| #25/AK8 | Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, BESCHREIBUNG; Spezifikation überholt durch #99) |

### #26 Repository öffentlich machen (Daten- und Plandateien bereinigen)

[Issue #26](https://github.com/ingen63/VivaPlan/issues/26) · geschlossen · Umsetzung: nicht vermerkt

Keine Kriterien im Issue; die Aufgaben stehen in den Kommentaren.

### #27 Beenden mit ungespeicherten Änderungen fragt nicht nach

[Issue #27](https://github.com/ingen63/VivaPlan/issues/27) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-optimierung.spec.js:235](../e2e/ui-optimierung.spec.js#L235)


| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #27/AK1 | Schliessen-Knopf mit Änderungen: Dialog erscheint, «Abbrechen» lässt die App offen. | ☑ | **gilt** | e2e ui-optimierung.spec.js «quit: without changes …»; app `quit_asks_with_changes_and_not_otherwise` | 17.12.2026 ok (Test; Schliessen-Knopf im Code `on_window_event`) |
| #27/AK2 | ⌘Q mit Änderungen: dasselbe Verhalten. | ☑ | **gilt** | app `quit_menu_item_asks_with_changes_instead_of_quitting` | 17.12.2026 ok (Test) |
| #27/AK3 | «Speichern» speichert (bei neuer Planung mit Ortsabfrage) und beendet; bricht die Ortsabfrage ab, bleibt die App offen. | ☑ | **gilt** | e2e ui-optimierung.spec.js «quit: save quits only after saving successfully … (#27)» | 17.12.2026 ok (Test) |
| #27/AK4 | «Verwerfen» beendet ohne Speichern. | ☑ | **gilt** | e2e ui-optimierung.spec.js «quit: …» | 17.12.2026 ok (Test) |
| #27/AK5 | Ohne Änderungen schliesst die App ohne Dialog. | ☑ | **gilt** | e2e ui-optimierung.spec.js «quit: …»; app `quit_asks_with_changes_and_not_otherwise` | 17.12.2026 ok (Test) |
| #27/AK6 | Test für beide Wege (Fenster schliessen, ⌘Q). | ☑ | **gilt** | app `quit_menu_item_asks…`, `quit_asks_with_changes…` | 20.12.2026 ok (Handprüfung in der App, Version 1.0.0) |

### #28 Immobilien: Verkauf auch bei «Kauf geplant» erfassen

[Issue #28](https://github.com/ingen63/VivaPlan/issues/28) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-optimierung.spec.js:395](../e2e/ui-optimierung.spec.js#L395)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #28/AK1 | Bei «Kauf geplant» erscheint das Feld «Verkauf ab» mit Vorgabe «Nie». | ☑ | **gilt** | e2e ui-optimierung.spec.js «#28: with purchase planned …» | 17.12.2026 ok (Test) |
| #28/AK2 | Datum und Meilenstein sind wählbar; die Simulation verkauft das Objekt zum gewählten Zeitpunkt (Ereignis «Verkauf»). | ☑ | **gilt** | engine `planned_property_is_sold_at_the_chosen_date`, `planned_property_is_sold_at_its_sale_date` | 17.12.2026 ok (Test; Meilenstein in der Auswahlliste nicht eigens getestet) |
| #28/AK3 | Verkauf vor oder im Monat des Kaufs: Fehler am Feld, Start blockiert (Engine und Oberfläche). | ☑ | **gilt** | engine `sale_must_come_after_the_purchase`; e2e «#28: …» | 17.12.2026 ok (Test) |
| #28/AK4 | Gleiche Prüfung bei «Besitz» gegenüber dem Kaufdatum. | ☑ | **gilt** | engine `sale_must_come_after_the_purchase` | 17.12.2026 ok (Test) |
| #28/AK5 | Bei Kauf «nach Verkauf von …» keine Fehlermeldung zum Datum. | ☑ | **gilt** | engine `sale_must_come_after_the_purchase` | 17.12.2026 ok (Test) |
| #28/AK6 | Testfall in der Engine für die Prüfung, Oberflächentest für das Feld. | ☑ | **gilt** | engine `sale_must_come_after_the_purchase`; e2e «#28: …» | 17.12.2026 ok (Test) |
| #28/AK7 | Hilfe (`app/ui/hilfe/`) und Spezifikation sind nachgeführt. | ☑ | **gilt**: Pfad heute `crates/app/ui/hilfe/` (#48). | kein Test | 17.12.2026 ok (Durchsicht `hilfe/de/10-editor.md`, `docs/Pflichteingaben.md`) |

### #29 «Neu» setzt die Planung nicht zurück

[Issue #29](https://github.com/ingen63/VivaPlan/issues/29) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-start.spec.js:52](../e2e/ui-start.spec.js#L52), [ui-optimierung.spec.js:331](../e2e/ui-optimierung.spec.js#L331)


| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #29/AK1 | «Neu» setzt alle Felder auf Standardwerte oder leer. | ☑ | **gilt** | e2e ui-start.spec.js «#29: New loads an empty plan …» | 17.12.2026 ok (Test) |
| #29/AK2 | Mit ungespeicherten Änderungen erscheint die Rückfrage; «Abbrechen» ändert nichts. | ☑ | **gilt** | e2e ui-planung.spec.js (Rückfrage nach «Neu») | 20.12.2026 ok (Handprüfung in der App, Version 1.0.0) |
| #29/AK3 | Der Dateiname im Kopf zeigt «Neue Planung», das Speichern fragt nach einem Pfad. | ☑ | **gilt** | e2e ui-start.spec.js «#29: …» | 17.12.2026 ok (Test, Code) |
| #29/AK4 | Oberflächentest vorhanden. | ☑ | **gilt** | e2e ui-start.spec.js «#29: …» | 17.12.2026 ok (Test) |

### #30 Meilenstein «Verkauf Haus» lässt sich nicht löschen

[Issue #30](https://github.com/ingen63/VivaPlan/issues/30) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-start.spec.js:334](../e2e/ui-start.spec.js#L334), [ui-start.spec.js:347](../e2e/ui-start.spec.js#L347)


| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #30/AK1 | `Neu.rplan`: «Verkauf Haus» löschen fragt nach und nennt 2 Eingaben im Abschnitt Immobilien. | ☑ | **gilt**: Die Planung `Neu.rplan` mit «Verkauf Haus» gibt es nicht mehr (heute `new.vplan` ohne diesen Meilenstein); prüfen mit einer erfundenen Planung. | e2e ui-start.spec.js «#15/#30, #51/AK1: …» | 17.12.2026 ok (Test, sinngemäss mit der Beispielplanung statt `Neu.rplan`) |
| #30/AK2 | Nach «Löschen und umstellen» tragen Verkauf und Kauf das feste Datum 06.2041. | ☑ | **gilt**: Wie AK1: braucht eine erfundene Planung mit dem Meilenstein. | e2e ui-start.spec.js «#15/#30, #51/AK1: …» | 20.12.2026 ok (Handprüfung in der App, Version 1.0.0) |
| #30/AK3 | Ein Meilenstein ohne Verwendung lässt sich ohne Rückfrage löschen. | ☑ | **gilt** | e2e ui-start.spec.js «#15: … unused ones deleted without dialog» | 17.12.2026 ok (Test) |

### #31 Pflicht: Grundstückgewinnsteuer bei Immobilien

[Issue #31](https://github.com/ingen63/VivaPlan/issues/31) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #31/AK1 | Immobilie «Besitz» oder «Kauf geplant» ohne Grundstückgewinnsteuer: Fehler im Abschnitt Steuern mit Meldung, Start blockiert (Engine und Oberfläche). | ☑ | **gilt** | [ui-optimierung.spec.js:332](../e2e/ui-optimierung.spec.js#L332) | 15.11.2026 ok (Engine- und Oberflächentest (#29)) |
| #31/AK2 | Nur Mietobjekte oder keine Immobilie: kein Fehler. | ☑ | **gilt** | [ui-optimierung.spec.js:332](../e2e/ui-optimierung.spec.js#L332) | 15.11.2026 ok |
| #31/AK3 | Mit Vorlage oder eigenen Regeln (auch Satz 0 %): kein Fehler. | ☑ | **gilt** | [ui-optimierung.spec.js:332](../e2e/ui-optimierung.spec.js#L332) | 15.11.2026 ok |
| #31/AK4 | Die Pflichtliste (#14) in der Spezifikation und die Hilfe nennen die neue Pflicht. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, Pflichteingaben.md; Test `property_gain_tax_is_mandatory`) |
| #31/AK5 | Test in der Engine und in der Oberfläche. | ☑ | **gilt** | [ui-optimierung.spec.js:332](../e2e/ui-optimierung.spec.js#L332) | 15.11.2026 ok |

### #32 Immobilien: einheitliche Feldreihenfolge

[Issue #32](https://github.com/ingen63/VivaPlan/issues/32) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-optimierung.spec.js:360](../e2e/ui-optimierung.spec.js#L360)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #32/AK1 | Reihenfolge und Plätze der Felder sind bei «Besitz» und «Kauf geplant» gleich. | ☑ | **gilt** | [ui-optimierung.spec.js:359](../e2e/ui-optimierung.spec.js#L359) | 15.11.2026 ok (Test grün) |
| #32/AK2 | Der Marktwert steht bei «Besitz» in der Kopfzeile neben dem Namen und fehlt bei «Kauf geplant». | ☑ | **gilt** | [ui-optimierung.spec.js:359](../e2e/ui-optimierung.spec.js#L359) | 15.11.2026 ok (Test grün) |
| #32/AK3 | Beim Statuswechsel bleiben Name, Kaufpreis, Verkauf und Nebenkosten an ihrem Platz. | ☑ | **gilt** | [ui-optimierung.spec.js:359](../e2e/ui-optimierung.spec.js#L359) | 15.11.2026 ok (Test grün) |
| #32/AK4 | Alle Felder bleiben erreichbar, erfasste Werte sind unverändert. | ☑ | **gilt** | [ui-optimierung.spec.js:359](../e2e/ui-optimierung.spec.js#L359) | 15.11.2026 ok (Test grün) |
| #32/AK5 | Schmales Fenster: Marktwert unter dem Namen. | ☑ | **gilt** | [ui-optimierung.spec.js:359](../e2e/ui-optimierung.spec.js#L359) | 15.11.2026 ok (Test grün) |
| #32/AK6 | Oberflächentest prüft die Reihenfolge. | ☑ | **gilt** | [ui-optimierung.spec.js:359](../e2e/ui-optimierung.spec.js#L359) | 15.11.2026 ok (Test grün) |
| #32/AK7 | Hilfe (`app/ui/hilfe/`) ist nachgeführt. | ☑ | **gilt**: Pfad heute `crates/app/ui/hilfe/` (#48). | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, Test) |

### #33 Mixed findings

[Issue #33](https://github.com/ingen63/VivaPlan/issues/33) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [optimum.spec.js:50](../e2e/optimum.spec.js#L50), [optimum.spec.js:55](../e2e/optimum.spec.js#L55) (+1)

Sammelbefund ohne Kriterien; die Punkte sind in #37 aufgenommen (dort AK3).

### #34 Optimum «≥ 100 %» bei Anteilen irreführend

[Issue #34](https://github.com/ingen63/VivaPlan/issues/34) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [optimum.spec.js:50](../e2e/optimum.spec.js#L50), [optimum.spec.js:55](../e2e/optimum.spec.js#L55) (+1)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #34/AK1 | Kapitalbezug Pensionskasse, bester Wert 100 %: Anzeige «100 %», nicht «≥ 100 %». | ☑ | **gilt** | e2e optimum.spec.js «#34: share at the natural limit …»; ui-start.spec.js | 17.12.2026 ok (Test) |
| #34/AK2 | Bester Wert 0 %: Anzeige «0 %», nicht «≤ 0 %». | ☑ | **gilt** | e2e optimum.spec.js «#34: …» | 17.12.2026 ok (Test) |
| #34/AK3 | Anteil mit Bereich kleiner als 0 bis 100 % (zum Beispiel 0 bis 50 %), bester Wert 50 %: weiterhin «≥ 50 %». | ☑ | **gilt** | e2e optimum.spec.js «#34: …»; ui-start.spec.js | 17.12.2026 ok (Test) |
| #34/AK4 | Ausgaben-Faktor am oberen Rand: weiterhin «≥». | ☑ | **gilt** | e2e optimum.spec.js «#34: …»; ui-start.spec.js | 17.12.2026 ok (Test) |
| #34/AK5 | Die Erklärung unter der Tabelle ist angepasst. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht: Text `results.variationHint` unter der Tabelle) |
| #34/AK6 | Test für `Optimum` und die Anzeige. | ☑ | **gilt** | [optimum.spec.js](../e2e/optimum.spec.js) «#34: …» | 17.12.2026 ok (Test) |

### #37 Abnahme-Befunde: Jahreswerte, Meilensteine, Texte

[Issue #37](https://github.com/ingen63/VivaPlan/issues/37) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [ui-start.spec.js:244](../e2e/ui-start.spec.js#L244), [ui-start.spec.js:278](../e2e/ui-start.spec.js#L278) (+2)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #37/AK1 | Spalte «Entnahme» steht nach «Ausgaben total», «Entnahmerate» nach «Einkommen total». | ☑ | **gilt** | e2e ui-start.spec.js «#37: …» | 17.12.2026 ok (Test, Nachtlauf 50011549520) |
| #37/AK2 | Der Knopf «Steuern anzeigen/ausblenden» ist sichtbar und blendet die fünf Steuerspalten ein und aus. | ☑ | **gilt** | e2e ui-start.spec.js «#37: …» | 17.12.2026 ok (Test) |
| #37/AK3 | Punkte 1 bis 12 sind umgesetzt oder durch Rückfrage geklärt. | ☑ | **gilt** | e2e ui-start.spec.js, ui-optimierung.spec.js «#37: …» | 17.12.2026 ok (Test, Durchsicht; Punkt 8 in #19) |
| #37/AK4 | Hilfe (`app/ui/hilfe/`) und Spezifikation sind nachgeführt, wo sich Texte oder Spalten ändern. | ☑ | **gilt**: Pfad heute `crates/app/ui/hilfe/` (#48). | kein Test | 17.12.2026 ok (Durchsicht `hilfe/de/50-ergebnisse.md`, `10-editor.md`) |
| #37/AK5 | Ein Oberflächentest je Änderung der Tabelle, der Meilensteine und der Warnung. | ☑ | **gilt** | e2e 4 Tests «#37: …» | 17.12.2026 ok (Test) |

### #40 Nicht erkannte Mutanten im Rechenkern einzeln beurteilen

[Issue #40](https://github.com/ingen63/VivaPlan/issues/40) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/src/api.rs:605](../crates/engine/src/api.rs#L605), [engine/src/batch.rs:398](../crates/engine/src/batch.rs#L398) (+16)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #40/AK1 | Ein voller Lauf `make mutants` auf `pensionsplaner-engine` ist ausgewertet; jeder missed Mutant ist getestet oder begründet ausgeschlossen. | ☑ | **gilt**: Das Paket heisst seit #44 `vivaplan-engine`. | kein Test | 17.12.2026 ok (Durchsicht `docs/TESTS.md`: Lauf vom 12.11.2026, 11 Mutanten beurteilt; nicht wiederholt) |
| #40/AK2 | Jeder Ausschluss trägt eine Begründung im Code oder in `.cargo/mutants.toml`. | ☑ | **gilt** | kein Test (Datei geprüft: `.cargo/mutants.toml`) | 15.11.2026 ok (Ausschlüsse mit Begründung) |
| #40/AK3 | Die Liste der offenen missed Mutanten ist dokumentiert (Ort in `TESTS.md` genannt). | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (offene Mutanten stehen dort) |
| #40/AK4 | `TESTS.md` beschreibt die Regel «einzeln beurteilen, kein Score-Ziel» und die Durchsicht pro Version. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (Regel «einzeln beurteilen, kein Score-Ziel») |

### #41 Übersichtsseite Testqualität (Stufe 1: Hygiene und Angemessenheit)

[Issue #41](https://github.com/ingen63/VivaPlan/issues/41) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #41/AK1 | `make report` erzeugt die Seite nach einem Lauf von `make test` und `make coverage`; sie öffnet sich ohne Netzwerk. | ☑ | **gilt** | kein Test | 15.11.2026 ok (`report.py` erzeugt die Seite, sie enthält weder Skripte noch Netzwerkadressen) |
| #41/AK2 | Mit einem absichtlich fehlschlagenden Test zeigt Hygiene «nicht erfüllt» und nennt den Test. | ☑ | **gilt** | [tools/report/test_report.py:29](../tools/report/test_report.py#L29) | 15.11.2026 ok (fehlschlagender Test wird genannt (9 Tests grün)) |
| #41/AK3 | Mit einem vorhandenen `mutants.out/` stehen die missed Mutanten einzeln mit Datei und Zeile auf der Seite. | ☑ | **gilt** | [test_report.py:116](../tools/report/test_report.py#L116) | 15.11.2026 ok (Test) |
| #41/AK4 | Ohne Mutationslauf zeigt der Bereich «keine Daten» statt eines Fehlers. | ☑ | **gilt** | [test_report.py:128](../tools/report/test_report.py#L128) | 15.11.2026 ok (Test) |
| #41/AK5 | Es gibt keine Gesamtnote; jede Schicht hat ihren eigenen Status mit genannter Regel. | ☑ | **gilt** | [tools/report/test_report.py:14](../tools/report/test_report.py#L14) | 17.12.2026 ok (Test `tools/report`, CI-Lauf 50000334610: Status je Schicht, keine Gesamtnote) |
| #41/AK6 | Ein Lauf von `test-quality.yml` enthält die Seite als Artefakt und die Kurzfassung in der Zusammenfassung. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Lauf 43753527025: Artefakt test-quality-reports mit report-html/index.html, Kurzfassung in der Zusammenfassung) |
| #41/AK7 | `TESTS.md` beschreibt die Seite, den Befehl und die Statusregeln. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok |

### #42 Übersichtsseite Testqualität (Stufe 2: Anforderungsbezug und Ergebnis)

[Issue #42](https://github.com/ingen63/VivaPlan/issues/42) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #42/AK1 | Ein Issue mit drei Kriterien, davon zwei mit gekennzeichnetem Test, erscheint mit 2 von 3 belegt. | ☑ | **gilt** | [tools/report/test_report.py:47](../tools/report/test_report.py#L47) | 15.11.2026 ok (2 von 3 belegt) |
| #42/AK2 | Ein Bug-Issue mit Label `found: usage` erscheint unter «Ergebnis» mit Ursache und Regressionstest. | ☑ | **gilt** | [test_report.py:134](../tools/report/test_report.py#L134) | 15.11.2026 ok (Test) |
| #42/AK3 | Der Vergleich zur vorherigen Version zeigt Veränderungen je Kennzahl. | ☑ | **gilt** | [test_report.py:145](../tools/report/test_report.py#L145) | 15.11.2026 ok (Test) |
| #42/AK4 | Ohne `gh`-Anmeldung erscheinen die beiden Schichten als «keine Daten», die übrige Seite bleibt vollständig. | ☑ | **gilt** | [test_report.py:161](../tools/report/test_report.py#L161) | 15.11.2026 ok (Test) |
| #42/AK5 | Labels und Kennzeichnung sind in `CLAUDE.md`, `TESTS.md` und den Issue-Vorlagen beschrieben. | ☑ | **gilt** | kein Test (Datei geprüft: `CLAUDE.md`) | 20.12.2026 ok (Handprüfung nach #467) |

### #45 Verwaltung, nicht öffentlich

[Issue #45](https://github.com/ingen63/VivaPlan/issues/45) · geschlossen, nicht geplant · Umsetzung: nicht vermerkt

Platzhalter «Verwaltung, nicht öffentlich», kein Inhalt.

### #46 Nächtlicher Fuzz-Job baut für musl und bricht ab

[Issue #46](https://github.com/ingen63/VivaPlan/issues/46) · geschlossen · Umsetzung: `b5c8990` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #46/AK1 | Der Job `fuzz` übergibt das Ziel-Triple des Hosts ausdrücklich (`--target`), unabhängig davon, welche Fassung von cargo-fuzz installiert ist. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Code test-quality.yml `--target "$host"`) |
| #46/AK2 | Im nächsten nächtlichen Lauf (oder einem von Hand gestarteten Lauf) laufen `parse_csv`, `parse_snb` und `validate_plan` je 5 Minuten ohne Baufehler. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Nachtlauf 50011549520: 6 Fuzz-Ziele ohne Baufehler) |
| #46/AK3 | Die Ursache ist im Workflow kommentiert. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Code) |

### #47 Fixe Rate, VPW und Endowment ab erster Pensionierung

[Issue #47](https://github.com/ingen63/VivaPlan/issues/47) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/buckets_guardrails.rs:1](../crates/engine/tests/buckets_guardrails.rs#L1), [engine/tests/buckets_guardrails.rs:413](../crates/engine/tests/buckets_guardrails.rs#L413)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #47/AK1 | Bei zwei Personen mit verschiedenem Pensionierungsdatum legen «Fixe Rate», «VPW» und «Endowment» die jährliche Entnahme im Monat der ersten Pensionierung fest (Rate × liquides Vermögen; bei VPW mit dem Alter der Hauptperson in diesem Monat). Ab diesem Monat gilt die Lebenshaltung der Strategie. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:416](../crates/engine/tests/buckets_guardrails.rs#L416) | 15.11.2026 ok (Test grün) |
| #47/AK2 | Ein noch laufendes Erwerbseinkommen der zweiten Person zählt zu «Einkommen und Renten»: Lebenshaltung = Entnahme + Einkommen und Renten − Wohnkosten, wie bei Guardrails. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:416](../crates/engine/tests/buckets_guardrails.rs#L416) | 15.11.2026 ok (Test grün) |
| #47/AK3 | Die Unter- und die Obergrenze der Lebenshaltung gelten ab demselben Monat. | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:416](../crates/engine/tests/buckets_guardrails.rs#L416) | 15.11.2026 ok (Test grün) |
| #47/AK4 | Bei einer Person und bei zwei Personen mit gleichem Pensionierungsdatum ändert sich nichts (Regressionstest, Golden-Dateien unverändert). | ☑ | **gilt** | [engine/tests/buckets_guardrails.rs:452](../crates/engine/tests/buckets_guardrails.rs#L452) | 15.11.2026 ok (Test grün) |
| #47/AK5 | Die Hilfe (Absatz «Wann gilt die Strategie?» und die Stellen der drei Strategien) und `BESCHREIBUNG.md` nennen den neuen Start. | ☑ | **gilt** | kein Test (Datei geprüft: `crates/app/ui/hilfe/30-entnahme.md`) | 15.11.2026 ok («Wann gilt die Strategie?») |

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

### #51 Meilensteine AHV-Bezug und Bezug Pensionskasse: immer vorhanden, nicht löschbar, Grenzen und Standard 65

[Issue #51](https://github.com/ingen63/VivaPlan/issues/51) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/src/optimize.rs:1180](../crates/engine/src/optimize.rs#L1180), [engine/src/resolve.rs:185](../crates/engine/src/resolve.rs#L185) (+7)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #51/AK1 | Jede Person hat die Meilensteine «AHV-Bezug» und «Bezug Pensionskasse». Beide lassen sich in der Oberfläche nicht löschen (keine Löschen-Schaltfläche, Hinweis warum). | ☑ | **gilt** | [engine/src/upgrade.rs:496](../crates/engine/src/upgrade.rs#L496), [engine/tests/milestones_limits.rs:108](../crates/engine/tests/milestones_limits.rs#L108) (+2) | 15.11.2026 ok (Test grün) |
| #51/AK2 | Beide lassen sich ändern (Alter oder Datum, wie die übrigen Meilensteine). Das Alter muss innerhalb der Grenzen liegen: AHV-Bezug 63 bis 70 Jahre, Bezug Pensionskasse 58 bis 65 Jahre. Die Grenzen selbst sind gültig (63 und 70, 58 und 65), ein Wert ausserhalb wird mit klarer Meldung abgelehnt (Oberfläche und Validierung im Rechenkern). | ☑ | **gilt**: Die Grenzen sind seit #25 einstellbar; 63 bis 70 und 58 bis 65 sind die Standardwerte. | [engine/tests/milestones_limits.rs:59](../crates/engine/tests/milestones_limits.rs#L59), [ui-eingaben.spec.js:126](../e2e/ui-eingaben.spec.js#L126) (+1) | 15.11.2026 ok (Test grün) |
| #51/AK3 | Neue Planung: Beide Meilensteine stehen auf 65 Jahren. | ☑ | **gilt** | [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) (#51/AK3) | 15.11.2026 ok |
| #51/AK4 | Beispiel: Geburt 1980-06. AHV-Bezug mit 65 liegt im Monat 2045-06, mit 63 im Monat 2043-06, mit 70 im Monat 2050-06. Bezug Pensionskasse mit 58 liegt im Monat 2038-06. | ☑ | **gilt** | [engine/tests/milestones_limits.rs:95](../crates/engine/tests/milestones_limits.rs#L95) | 15.11.2026 ok (Test grün) |
| #51/AK5 | Der Meilenstein «Pensionierung» heisst überall «Bezug Pensionskasse» (Oberfläche, Hilfe, Berichte). Die Id `retire` bleibt, damit Planungsdateien gültig bleiben. | ☑ | **gilt** | [engine/src/upgrade.rs:439](../crates/engine/src/upgrade.rs#L439), [ui-optimierung.spec.js:470](../e2e/ui-optimierung.spec.js#L470) | 15.11.2026 ok (Test grün) |
| #51/AK6 | Ältere Planungsdateien ohne einen der beiden Meilensteine erhalten ihn beim Laden mit dem Standard 65. Liegt ein vorhandenes Alter ausserhalb der Grenzen, wird es auf die nächste Grenze gesetzt, mit Hinweis beim Laden (kein stiller Datenverlust). | ☑ | **gilt** | [engine/src/upgrade.rs:439](../crates/engine/src/upgrade.rs#L439), [engine/src/upgrade.rs:459](../crates/engine/src/upgrade.rs#L459) (+2) | 15.11.2026 ok (Test grün) |
| #51/AK7 | Bis #25 umgesetzt ist, gelten die Grenzen fest. Die Stelle, die später die Einstellung liest, ist an einer Stelle gebündelt. | ☑ | **überholt**: durch #25: Die Grenzen kommen aus den Einstellungen. | kein Test | 15.11.2026 überholt, nicht geprüft |
| #51/AK8 | Prüfung (Warnung, keine Sperre): Beträgt das Erwerbseinkommen im Monat des Bezugs der Pensionskasse oder danach mehr als 0, meldet die Prüfung eine Warnung mit dem Betrag, z. B. «Das Erwerbseinkommen beträgt nach dem Bezug der Pensionskasse (06.2040) noch 12'500 pro Monat.» Bei Einkommen 0 ab dem Bezug erscheint keine Warnung. Die Warnung steht in der Prüfung des Rechenkerns (`Severity::Warning`) und in der Oberfläche. | ☑ | **gilt** | [engine/tests/milestones_limits.rs:123](../crates/engine/tests/milestones_limits.rs#L123), [ui-optimierung.spec.js:489](../e2e/ui-optimierung.spec.js#L489) | 15.11.2026 ok (Test grün) |
| #51/AK9 | Beispiel mit erfundenen Zahlen: Einkommen 12'500 ab 2035-02 ohne spätere Zeile mit 0, Bezug Pensionskasse 2040-06: Es erscheint die Warnung mit 12'500. Mit einer Zeile «ab Bezug Pensionskasse: 0» erscheint keine Warnung. Mit einer Zeile «ab 2040-06: 3'000» lautet die Warnung 3'000. | ☑ | **gilt** | [engine/tests/milestones_limits.rs:123](../crates/engine/tests/milestones_limits.rs#L123) | 15.11.2026 ok (Test grün) |
| #51/AK10 | Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt; Regressionstest im Rechenkern. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Hilfe, Beschreibung und Spezifikation stimmen überein) |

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
| #52/AK14 | Regressionstest im Rechenkern; Golden-Dateien ändern nur mit Begründung im Issue. Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 20.12.2026 ok (Handprüfung nach #467) |

### #53 Lebenshaltungskosten inklusive Wohnkosten, Simulation mit den echten Wohnkosten

[Issue #53](https://github.com/ingen63/VivaPlan/issues/53) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/src/scenarios.rs:257](../crates/engine/src/scenarios.rs#L257), [engine/tests/cash_housing.rs:1](../crates/engine/tests/cash_housing.rs#L1) (+5)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #53/AK1 | Beschriftung und Hilfe der Lebenshaltungskosten sagen «inklusive Miete bzw. Wohnkosten (Zins, Amortisation, Nebenkosten)». | ☑ | **gilt** | [ui-planung.spec.js:92](../e2e/ui-planung.spec.js#L92) | 15.11.2026 ok (Test grün) |
| #53/AK2 | Der Wohnanteil ist die Summe der simulierten Wohnkosten im Startmonat (Miete bzw. Hypothekarzins, Amortisation, Nebenkosten), mit der Teuerung fortgeschrieben. Er wird von jeder Zeile einer zeitabhängigen Lebenshaltung gleich abgezogen. | ☑ | **gilt** | [engine/src/housing.rs:99](../crates/engine/src/housing.rs#L99), [ui-planung.spec.js:92](../e2e/ui-planung.spec.js#L92) | 15.11.2026 ok (Test grün) |
| #53/AK3 | Beispiel mit erfundenen Zahlen: Eingabe 8'000, Wohnkosten im Startmonat 2'000 (Zins 1'000, Amortisation 500, Nebenkosten 500), Teuerung 0. Die Simulation rechnet mit 6'000 Lebenshaltung plus den echten Wohnkosten; solange sich nichts ändert, sind die «Ausgaben total» 8'000. Steigt der Zins bei einer Erneuerung um 300, sind sie 8'300; bei einem Wechsel in eine Miete von 2'500 sind sie 8'500. | ☑ | **gilt** | [engine/src/housing.rs:99](../crates/engine/src/housing.rs#L99), [engine/tests/cash_housing.rs:70](../crates/engine/tests/cash_housing.rs#L70) | 15.11.2026 ok (Test grün) |
| #53/AK4 | Ist der Wohnanteil grösser als eine Zeile der Lebenshaltung, meldet die Prüfung einen Fehler mit beiden Beträgen. | ☑ | **gilt** | [engine/tests/cash_housing.rs:85](../crates/engine/tests/cash_housing.rs#L85), [ui-planung.spec.js:100](../e2e/ui-planung.spec.js#L100) | 15.11.2026 ok (Test grün) |
| #53/AK5 | Ohne Wohnkosten im Startmonat (keine Immobilie, keine Miete) ändert sich nichts. | ☑ | **gilt** | [engine/src/housing.rs:122](../crates/engine/src/housing.rs#L122), [engine/tests/cash_housing.rs:85](../crates/engine/tests/cash_housing.rs#L85) | 15.11.2026 ok (Test grün) |
| #53/AK6 | Die Einzahlung in die Säule 3a (#52) ist nicht in der Eingabe enthalten und kommt wie bisher separat zu den Ausgaben. | ☑ | **gilt** | [engine/tests/cash_housing.rs:108](../crates/engine/tests/cash_housing.rs#L108) | 15.11.2026 ok (Test grün) |
| #53/AK7 | Ältere Planungen (Lebenshaltung bisher ohne Wohnkosten) werden beim Öffnen umgerechnet (Wohnanteil zu jeder Zeile addiert), mit Hinweis, damit sich das Ergebnis nicht ändert. | ☑ | **gilt** | [engine/tests/cash_housing.rs:118](../crates/engine/tests/cash_housing.rs#L118), [ui-planung.spec.js:121](../e2e/ui-planung.spec.js#L121) | 15.11.2026 ok (Test grün) |
| #53/AK8 | Jahreswerte («Ausgaben total», «Abweichung vom Plan»), Netto-Bedarf der 3-Topf-Strategie, Ausgabenregeln (Guardrails & Co.), Grenzen der Lebenshaltung und Ausgaben-Faktor der Variation verwenden die neue Aufteilung. Regressionstest im Rechenkern; Golden-Dateien ändern nur mit Begründung im Issue. Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | [engine/tests/cash_housing.rs:158](../crates/engine/tests/cash_housing.rs#L158) | 15.11.2026 ok (Test grün) |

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
| #54/AK9 | Regressionstest im Rechenkern; Golden-Dateien ändern nur mit Begründung im Issue. Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 20.12.2026 ok (Handprüfung nach #467) |

### #55 Säule 3a: Auszahlungsplan mit Datum oder Alter, Guthaben anzeigen, Restbetrag vorabfüllen

[Issue #55](https://github.com/ingen63/VivaPlan/issues/55) · geschlossen · Umsetzung: nicht vermerkt · Tests zum Issue ohne Kriterium: [engine/tests/pillar3a_plan.rs:1](../crates/engine/tests/pillar3a_plan.rs#L1), [engine/tests/pillar3a_plan.rs:119](../crates/engine/tests/pillar3a_plan.rs#L119) (+3)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #55/AK1 | Jede Zeile des Auszahlungsplans hat die Auswahl «Datum» oder «Alter». Beim Wechsel bleibt der Zeitpunkt gleich (wie bei Meilensteinen, #37). Daneben steht der berechnete Monat und das Alter. | ☑ | **gilt** | [ui-planung.spec.js:157](../e2e/ui-planung.spec.js#L157) | 15.11.2026 ok (Test grün) |
| #55/AK2 | Beispiel mit erfundenen Zahlen: Geburt 1980-06, Zeile «Alter 61.5» ergibt 12.2041; als «Datum» umgestellt steht 12.2041 im Feld. | ☑ | **gilt** | [engine/tests/pillar3a_plan.rs:44](../crates/engine/tests/pillar3a_plan.rs#L44), [ui-planung.spec.js:157](../e2e/ui-planung.spec.js#L157) | 15.11.2026 ok (Test grün) |
| #55/AK3 | Die Regel «frühestens 5 Jahre vor dem AHV-Bezug» (#52) gilt auch für eine Zeile nach Alter; die Meldung steht am Feld. | ☑ | **gilt** | [engine/tests/pillar3a_plan.rs:63](../crates/engine/tests/pillar3a_plan.rs#L63), [ui-planung.spec.js:175](../e2e/ui-planung.spec.js#L175) | 15.11.2026 ok (Test grün) |
| #55/AK4 | Jede Zeile zeigt «Guthaben vor Auszahlung» und «Rest danach» aus der Vorschau; unter dem Plan steht das Guthaben, das im AHV-Bezug ausbezahlt wird. Ohne Vorschau (Fehler in der Planung) steht «–». | ☑ | **gilt** | [engine/tests/pillar3a_plan.rs:94](../crates/engine/tests/pillar3a_plan.rs#L94), [ui-planung.spec.js:175](../e2e/ui-planung.spec.js#L175) (+1) | 15.11.2026 ok (Test grün) |
| #55/AK5 | Beispiel: Guthaben 120'000, Zins 0, keine Einzahlung, Zeile 2041 mit 50'000: vor 120'000, Rest 70'000; Rest im AHV-Bezug 70'000. | ☑ | **gilt** | [engine/tests/pillar3a_plan.rs:94](../crates/engine/tests/pillar3a_plan.rs#L94), [ui-planung.spec.js:185](../e2e/ui-planung.spec.js#L185) | 15.11.2026 ok (Test grün) |
| #55/AK6 | «+ Auszahlung» legt die neue Zeile ein Jahr nach der letzten an (ohne Zeile: frühester erlaubter Monat, 5 Jahre vor dem AHV-Bezug, nicht vor dem Start, höchstens im AHV-Bezug). Der Betrag ist das Guthaben laut Vorschau zu diesem Zeitpunkt nach den früheren Auszahlungen, abgerundet auf 1'000. Er bleibt danach frei änderbar. | ☑ | **gilt** | [ui-planung.spec.js:185](../e2e/ui-planung.spec.js#L185) | 15.11.2026 ok (Test grün) |
| #55/AK7 | Beispiel: wie oben; «+ Auszahlung» ergibt eine Zeile 2042 mit 70'000. | ☑ | **gilt** | [ui-planung.spec.js:185](../e2e/ui-planung.spec.js#L185) | 15.11.2026 ok (Test grün) |
| #55/AK8 | Ältere Planungen (Zeile nur mit Datum) bleiben gültig und erscheinen als «Datum». | ☑ | **gilt** | [engine/tests/pillar3a_plan.rs:130](../crates/engine/tests/pillar3a_plan.rs#L130), [ui-planung.spec.js:157](../e2e/ui-planung.spec.js#L157) | 15.11.2026 ok (Test grün) |
| #55/AK9 | Regressionstest im Rechenkern für die Zeile nach Alter; Oberflächentest für Umschalten, Anzeige und Vorabfüllen. Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | [tests/pillar3a_plan.rs:46](../crates/engine/tests/pillar3a_plan.rs#L46) | 15.11.2026 ok (Regressionstests und Oberflächentest vorhanden) |

### #56 Ganzes Projekt mit rustfmt formatieren, Formatierung prüfen, Agentenanleitung anpassen

[Issue #56](https://github.com/ingen63/VivaPlan/issues/56) · geschlossen · Umsetzung: nicht vermerkt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #56/AK1 | Im Wurzelverzeichnis liegt eine `rustfmt.toml` mit den gewählten Einstellungen (z. B. Zeilenlänge); sie gilt für alle Pakete. | ☑ | **gilt** | kein Test (Datei geprüft: `rustfmt.toml`) | 15.11.2026 ok (max_width = 120) |
| #56/AK2 | `cargo fmt --all --check` meldet im ganzen Workspace keine Abweichung. | ☑ | **gilt** | kein Test | 15.11.2026 ok (cargo fmt --all --check meldet nichts) |
| #56/AK3 | Die Umformatierung ist ein eigener Commit ohne inhaltliche Änderung; alle Rust-Tests (`make test`) laufen danach unverändert grün, die Golden-Dateien bleiben gleich. | ☑ | **gilt** | kein Test | 15.11.2026 vom Anwender geschlossen: nicht mehr belegbar (das öffentliche Repository hat nur einen Commit; die Tests laufen grün) |
| #56/AK4 | Der Commit der Umformatierung steht in `.git-blame-ignore-revs`, damit `git blame` die fachlichen Änderungen zeigt. | ☑ | **überholt**: durch #26: Das öffentliche Repository hat die alte Historie nicht; `.git-blame-ignore-revs` ist entfernt. | kein Test | 15.11.2026 überholt, nicht geprüft |
| #56/AK5 | Ein GitHub-Workflow (oder ein bestehender Job) prüft bei jedem Push `cargo fmt --all --check` und schlägt bei Abweichungen fehl. | ☑ | **gilt** | kein Test (Datei geprüft: `.github/workflows/test-quality.yml`) | 15.11.2026 ok (Job format) |
| #56/AK6 | `CLAUDE.md` beschreibt die neue Regel: Code wird mit `cargo fmt` formatiert, vor dem Commit läuft `cargo fmt --all --check`. | ☑ | **gilt** | kein Test (Datei geprüft: `CLAUDE.md`) | 15.11.2026 ok |
| #56/AK7 | Die Sperre von `cargo fmt` in `.claude/settings.json` ist aufgehoben (bzw. auf das Nötige beschränkt). | ☑ | **gilt** | kein Test | 15.11.2026 ok (Durchsicht: `.claude/settings.json` sperrt `cargo fmt` nicht mehr) |
| #56/AK8 | Die Agentenanleitung `.claude/agents/rust-test-agent.md` und die Aufträge in `.claude/hooks/after-commit.sh` und `scripts/git-hooks/pre-push` sagen nicht mehr «Kein cargo fmt (das Projekt ist nicht rustfmt-formatiert)», sondern verlangen formatierten Code. | ☑ | **gilt**: Der Hook liegt heute unter `tools/git-hooks/pre-push`. | kein Test (Datei geprüft: `.claude/agents/rust-test-agent.md`) | 15.11.2026 ok (verlangt cargo fmt) |
| #56/AK9 | Keine anderen Dokumente (`TESTS.md`, `QA.md`, `README.md`) beschreiben die alte Regel noch. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Durchsicht: `TESTS.md`, `QA.md`, `README.md`, `ENTWICKLUNG.md` nennen keine alte Regel; sie gilt in `CLAUDE.md`) |

### #57 Fehlermeldung am Feld erst beim Verlassen, nicht während der Eingabe

[Issue #57](https://github.com/ingen63/VivaPlan/issues/57) · geschlossen · Umsetzung: `88cf6fe`, `c6d2073` (altes Repository) · Tests zum Issue ohne Kriterium: [ui-start.spec.js:184](../e2e/ui-start.spec.js#L184), [ui-start.spec.js:417](../e2e/ui-start.spec.js#L417) (+7)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #57/AK1 | Solange ein Feld den Fokus hat, erscheint an diesem Feld keine neue Fehlermeldung (weder vom Rechenkern noch zu ungültiger Eingabe wie falschem Datumsformat). Beispiel: Alter 60 → 6 → 65 ohne Meldung. | ☑ | **gilt** | e2e ui-planung.spec.js «#57/AK1–AK4 …», «#57/AK1, AK2: …» | 17.12.2026 ok (Test) |
| #57/AK2 | Beim Verlassen des Feldes (Tab, Klick daneben, Enter) erscheint die Meldung, wenn der Wert ungültig ist. Beispiel: Alter 6 eingeben und das Feld verlassen: Meldung «ausserhalb der Grenzen». | ☑ | **gilt** | e2e ui-planung.spec.js «#57/…» | 17.12.2026 ok (Test: Tab und Enter; «Klick daneben» nicht eigens) |
| #57/AK3 | Ist an einem Feld bereits eine Meldung sichtbar und wird der Wert gültig, verschwindet sie sofort, schon während der Eingabe. | ☑ | **gilt**: Neu gefasst per Kommentar: Eine sichtbare Meldung bleibt während der Eingabe stehen und verschwindet erst beim Verlassen. | e2e ui-planung.spec.js «#57/AK1–AK4 …» | 17.12.2026 ok (Test) |
| #57/AK4 | Die Vorschau, die Meldungen an anderen Feldern und die Prüfliste rechnen weiter bei jeder Eingabe; nur die Anzeige am aktiven Feld wartet. | ☑ | **gilt**: Neu gefasst per Kommentar: Solange ein Feld den Fokus hat, wartet alles (Vorschau, Meldungen, Prüfliste); Auswahllisten und Kästchen wirken sofort. | e2e ui-planung.spec.js «#57/AK1–AK4 …» | 17.12.2026 ok (Test; Auswahllisten und Kästchen nur im Code) |
| #57/AK5 | Oberflächentest für die drei Beispiele; Hilfe nachgeführt. | ☑ | **gilt** | e2e ui-planung.spec.js «#57/…» | 17.12.2026 ok (Test, Hilfe `60-referenz.md`) |

### #58 Erwerbseinkommen optional mit der Teuerung

[Issue #58](https://github.com/ingen63/VivaPlan/issues/58) · geschlossen · Umsetzung: `ca1a939` (altes Repository) · Tests zum Issue ohne Kriterium: [engine/tests/income_indexed.rs:1](../crates/engine/tests/income_indexed.rs#L1), [engine/tests/income_indexed.rs:113](../crates/engine/tests/income_indexed.rs#L113) (+4)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #58/AK1 | Beim Erwerbseinkommen jeder Person gibt es eine Auswahl «steigt mit der Teuerung» (ja/nein). Ohne Angabe gilt «nein»; bestehende Planungen rechnen unverändert. | ☑ | **gilt** | [engine/tests/income_indexed.rs:52](../crates/engine/tests/income_indexed.rs#L52), [engine/tests/income_indexed.rs:189](../crates/engine/tests/income_indexed.rs#L189) (+1) | 15.11.2026 ok (Test grün) |
| #58/AK2 | Mit «ja» wird jeder Wert, auch jede Zeile eines zeitabhängigen Einkommens, als Betrag in Preisen des Simulationsstarts verstanden und mit dem Preisindex der Simulation fortgeschrieben (wie die Lebenshaltung). | ☑ | **gilt** | [engine/tests/income_indexed.rs:72](../crates/engine/tests/income_indexed.rs#L72) | 15.11.2026 ok (Test grün) |
| #58/AK3 | Beispiel mit erfundenen Zahlen: Einkommen 8'000 pro Monat, Teuerung 2 % pro Jahr, «ja»: nach 12 Monaten rund 8'160, nach 5 Jahren rund 8'830. Mit «nein» bleiben es 8'000. | ☑ | **gilt** | [engine/tests/income_indexed.rs:52](../crates/engine/tests/income_indexed.rs#L52) | 15.11.2026 ok (Test grün) |
| #58/AK4 | Die Auswahl wirkt in allen Renditequellen (fix, historisch, Monte Carlo) mit dem jeweiligen Preisindex des Pfades. | ☑ | **gilt** | [engine/tests/income_indexed.rs:87](../crates/engine/tests/income_indexed.rs#L87) | 15.11.2026 ok (Test grün) |
| #58/AK5 | Jahreswerte, Grafiken, Einkommenssteuer und die Warnung «Erwerbseinkommen nach dem Bezug der Pensionskasse» (#51) verwenden den angepassten Betrag. | ☑ | **gilt** | [engine/tests/income_indexed.rs:139](../crates/engine/tests/income_indexed.rs#L139) | 15.11.2026 ok (Test grün) |
| #58/AK6 | Regressionstest im Rechenkern; Golden-Dateien ändern nicht (Vorgabe «nein»). Oberflächentest für die Auswahl. Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Regressionstests und Oberflächentest vorhanden (E2633)) |

### #59 Einstellungen auf macOS im Programmmenü

[Issue #59](https://github.com/ingen63/VivaPlan/issues/59) · geschlossen · Umsetzung: `77f560b` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #59/AK1 | macOS: Das Menü «RetirementPlanner» zeigt «Über RetirementPlanner», Trennlinie, «Einstellungen…» (⌘,), Trennlinie, dann die Systemeinträge und «Beenden». | ☑ | **gilt**: Das Programmmenü heisst seit #44 «VivaPlan». | [app/src/main.rs:1370](../crates/app/src/main.rs#L1370) | 15.11.2026 ok (Test grün) |
| #59/AK2 | macOS: Das Menü «Datei» enthält keinen Eintrag «Einstellungen…». | ☑ | **gilt** | [app/src/main.rs:1370](../crates/app/src/main.rs#L1370) | 15.11.2026 ok (Test grün) |
| #59/AK3 | Windows und Linux: Das Menü «Datei» endet mit «Einstellungen…» (Ctrl+,), Trennlinie, «Beenden». | ☑ | **gilt** | [app/src/main.rs:1370](../crates/app/src/main.rs#L1370) | 15.11.2026 ok (Test grün) |
| #59/AK4 | Auf jedem System gibt es den Eintrag genau einmal; er öffnet den Dialog «Einstellungen» wie bisher. | ☑ | **gilt** | [app/src/main.rs:1370](../crates/app/src/main.rs#L1370) | 15.11.2026 ok (Test grün) |
| #59/AK5 | Hilfe, BESCHREIBUNG.md und Spezifikation nennen den Ort je System. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, Test `issue_59_settings_per_system`) |

### #60 Zeitreihen-CSV: Absturz bei Jahreszahl ausserhalb des Bereichs (Fuzz parse_csv)

[Issue #60](https://github.com/ingen63/VivaPlan/issues/60) · geschlossen · Umsetzung: `b900a7e` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #60/AK1 | Eine jährliche Zeitreihe mit Jahr ausserhalb 1000 bis 9999 (z. B. `99999999999`, `-2147483648`, `2147483647`) ergibt eine Fehlermeldung mit Zeilennummer, keinen Absturz. | ☑ | **gilt** | engine tests/data.rs `issue_60_extreme_years_are_errors_not_crashes` | 17.12.2026 ok (Test) |
| #60/AK2 | Die Prüfung auf fortlaufende Daten stürzt auch bei extremen Werten nicht ab. | ☑ | **gilt** | engine `issue_60_extreme_years_are_errors_not_crashes` | 17.12.2026 ok (Test) |
| #60/AK3 | Bestehende Zeitreihen (Monats- und Jahresdaten) lesen sich unverändert; alle Rust-Tests und Golden-Dateien bleiben gleich. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Test: `data::`, `golden::`, voller Rust-Lauf grün) |
| #60/AK4 | Regressionstest mit dem Absturzfall des Fuzzers; der Job `fuzz` läuft im nächsten nächtlichen oder von Hand gestarteten Lauf ohne Absturz in `parse_csv`. | ☑ | **gilt** | engine `issue_60_…`; Job `fuzz` | 17.12.2026 ok (Test; Job `fuzz` mit `parse_csv` grün im Nachtlauf 50011549520) |

### #61 Haftungsausschluss: Bestätigung beim ersten Start, Fusszeile in den Ergebnissen, vollständiger Text im Info-Bereich

[Issue #61](https://github.com/ingen63/VivaPlan/issues/61) · geschlossen · Umsetzung: `d713431` (altes Repository) · Tests zum Issue ohne Kriterium: [cli/tests/cli.rs:55](../crates/cli/tests/cli.rs#L55), [ui-optimierung.spec.js:101](../e2e/ui-optimierung.spec.js#L101) (+2)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #61/AK1 | Beim ersten Start erscheint die Kurzfassung als Dialog. Weiter geht es erst, wenn das Kästchen «Ich habe den Hinweis gelesen und verstanden» angekreuzt und bestätigt ist; ohne Bestätigung ist die App nicht bedienbar. | ☑ | **gilt** | [ui-optimierung.spec.js:124](../e2e/ui-optimierung.spec.js#L124) | 15.11.2026 ok (Test grün) |
| #61/AK2 | Die Bestätigung wird lokal gespeichert (wie die Einstellungen, nicht in der Planungsdatei); bei späteren Starts erscheint der Dialog nicht mehr. Ändert sich der Text (Versionsnummer des Hinweises), wird erneut gefragt. | ☑ | **gilt** | [ui-optimierung.spec.js:124](../e2e/ui-optimierung.spec.js#L124), [ui-optimierung.spec.js:153](../e2e/ui-optimierung.spec.js#L153) (+1) | 15.11.2026 ok (Test grün) |
| #61/AK3 | Alle Ergebnisseiten (Übersicht, Grafiken, Ereignisse, Jahreswerte, Szenarien, Optimierung) zeigen unten die Fusszeile «Modellrechnung ohne Gewähr. Keine Finanz- oder Steuerberatung.»; auch in Ausdruck bzw. PDF-Export, falls vorhanden. | ☑ | **gilt** | [ui-einstieg.spec.js:98](../e2e/ui-einstieg.spec.js#L98), [ui-einstieg.spec.js:111](../e2e/ui-einstieg.spec.js#L111) | 15.11.2026 ok (Test grün) |
| #61/AK4 | Der vollständige Haftungsausschluss ist jederzeit erreichbar: im Dialog «Über …» (Menü und Hilfe) und als Seite in der Hilfe, mit Stand-Datum. | ☑ | **gilt** | [ui-einstieg.spec.js:124](../e2e/ui-einstieg.spec.js#L124) | 15.11.2026 ok (Test grün) |
| #61/AK5 | Oberflächentests für AK1 bis AK4 (erster Start, gespeicherte Bestätigung, neue Version fragt erneut, Fusszeile, Info-Bereich). Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt**: Kommentar vom 14.11.2026: «AK-5. Nicht erfüllt.» Das Issue ist trotzdem geschlossen und abgehakt; nachprüfen. | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, BESCHREIBUNG; Spezifikation überholt durch #99) |

### #62 App mehrsprachig: Deutsch, Englisch, Italienisch, Französisch (Schweiz), Zahlen immer im Schweizer Format

[Issue #62](https://github.com/ingen63/VivaPlan/issues/62) · geschlossen · Sammel-Issue, Umsetzung in #165–#176, #179–#182

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #62/AK1 | Beim ersten Start gilt die Sprache des Betriebssystems (de, en, it, fr, unabhängig von der Region); sonst Deutsch. | ☑ | **gilt** | #170/AK2; [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «#172», «#174», «#175» «AK1» | 21.11.2026 ok: Playwright mit Systemsprache en-US, fr-CH, it-CH |
| #62/AK2 | Auswahl «Sprache» in den Einstellungen, lokal gespeichert, wirkt sofort, auch auf die nativen Menüs. | ☑ | **gilt** (geändert per Kommentar vom 19.11.2026: sofort statt nach Neustart) | #170/AK3; [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «#170» | 21.11.2026 ok; natives Menü nur Code und Rauchtest, nicht von Hand |
| #62/AK3 | Alle sichtbaren Texte in der gewählten Sprache; Test auf fehlende Übersetzungen. | ☑ | **gilt** (geändert per Kommentar vom 19.11.2026: Vollständigkeitstest) | #170/AK4; `make i18n-check` (#180); [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) | 21.11.2026 ok: 0 Befunde, Playwright 18 grün |
| #62/AK4 | Meldungen des Rechenkerns in der gewählten Sprache; Berechnung in allen Sprachen identisch. | ☑ | **gilt** (geändert per Kommentar vom 19.11.2026: Golden-Dateien einmalig in #176 neu, Zahlen unverändert) | #171, #176/AK2; Golden-Tests | 21.11.2026 ok: `issue_171_`, `issue_176_` und Golden-Tests grün |
| #62/AK5 | Zahlen, Beträge, Prozente und Daten in allen vier Sprachen im Schweizer Format. | ☑ | **gilt** | #170/AK5; [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) je Sprache | 21.11.2026 ok: Stichproben je Sprache |
| #62/AK6 | Eine Planung lässt sich in jeder Sprache öffnen und unverändert speichern; keine sprachabhängigen Texte in der Datei. | ☑ | **gilt** | #170/AK6 | 21.11.2026 ok: `issue_170_` grün |
| #62/AK7 | Oberflächentests je Sprache, Rust-Tests für übersetzte Meldungen, Doku nachgeführt. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js); Rust `issue_171_`, `issue_176_` | 21.11.2026 ok: README, BESCHREIBUNG «Sprache» (Durchsicht) |

### #63 Einkommens- und Vermögenssteuer nach Kanton und Gemeinde

[Issue #63](https://github.com/ingen63/VivaPlan/issues/63) · geschlossen · Umsetzung: 02fcbe5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #63/AK1 | Im Abschnitt Steuern lässt sich der Modus «Wohnort» oder «Eigene Tabellen» wählen. Im Modus «Wohnort» gibt es für … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK1» (#63) | 22.11.2026 ok (Test grün) |
| #63/AK2 | Alle 26 Kantone und alle Gemeinden des mitgelieferten Steuerjahres sind wählbar. | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_63_ak2_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK2» | 22.11.2026 ok (2110 Gemeinden) |
| #63/AK3 | Steuerbares Einkommen = Einkommen (Erwerb netto + PK-Rente + AHV) − Abzüge, nie negativ. Ohne eigene Abzüge (#131) … | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_63_ak3_…` (2 Tests) | 22.11.2026 ok (Beispiel Zürich 3000) |
| #63/AK4 | Einkommenssteuer = Kantonskurve(steuerbares Einkommen Kanton) × (Steuerfuss Kanton + Kirche der gewählten … | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_63_ak4_…` | 22.11.2026 ok |
| #63/AK5 | Bei Verheirateten (`household.married` und zweite Person) gelten die Kurven und Abzüge für Verheiratete. | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_63_ak5_…` | 22.11.2026 ok |
| #63/AK6 | Für je fünf Referenzfälle (Einkommen und Vermögen, Standardhaushalt ohne Kinder) in mindestens fünf Kantonen weicht … | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_63_ak6_…` (Rentner und Erwerbstätige, je 25 Fälle) | 26.11.2026 ok (Tests grün, beide unter 1 %; Erwerbstätige seit 2d235c0) |
| #63/AK7 | Bestehende Planungen öffnen im Modus «Eigene Tabellen» und rechnen unverändert; die Golden-Dateien ändern nicht. | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_63_ak7_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK7» | 22.11.2026 ok (Golden unverändert) |
| #63/AK8 | Fehlt der Kanton oder passt die Gemeinde nicht zum Kanton im Modus «Wohnort», meldet die Prüfung einen Fehler im … | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_63_ak8_…` (2 Tests); [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK8» | 22.11.2026 ok |
| #63/AK9 | Die Oberfläche nennt die Steuerfüsse der gewählten Gemeinde, das Steuerjahr und die Quelle der Daten und dass die … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK9» | 22.11.2026 ok (Test grün) |
| #63/AK10 | Die Übersicht der Annahmen und der Reiter «Parameter» eines Laufs nennen Modus und Wohnort mit dem Gemeindenamen … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK10» | 22.11.2026 ok (Test grün) |
| #63/AK11 | Ein Werkzeug unter `tools/steuerdaten/` erzeugt die Steuerdatei aus den ESTV-Grunddaten (Steuerfüsse als Excel-Export … | ☑ | **gilt** | [test_build.py](../tools/steuerdaten/test_build.py) (15 Tests) | 22.11.2026 ok (Tests grün, README mit Ablauf) |
| #63/AK12 | Hilfe (`crates/app/ui/hilfe/`), `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 22.11.2026 ok: Hilfe 10-editor in vier Sprachen, BESCHREIBUNG.md, ENTWICKLUNG.md |

### #64 Kapitalbezugssteuer nach Kanton und Gemeinde

[Issue #64](https://github.com/ingen63/VivaPlan/issues/64) · geschlossen · Umsetzung: 7d2dc59

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #64/AK1 | Im Modus «Wohnort» gibt es keine Eingabe für die Kapitalbezugssteuer; sie ergibt sich aus dem gewählten Wohnort. … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK1» (#64); [tax_capital_location.rs](../crates/engine/tests/tax_capital_location.rs) `issue_64_ak1_…` (2 Tests) | 22.11.2026 ok (Test grün) |
| #64/AK2 | Die Steuer enthält Kanton, Gemeinde, Kirche (falls gewählt) und Bund (ein Fünftel des Tarifs der direkten … | ☑ | **gilt** | [tax_capital_location.rs](../crates/engine/tests/tax_capital_location.rs) `issue_64_ak2_…` | 22.11.2026 ok (Bund 10 501 wie ESTV) |
| #64/AK3 | Alle 26 Kantone haben eine Regel. Kantone, deren Regel nur angenähert ist, sind in der Steuerdatei markiert, … | ☑ | **gilt** | [tax_capital_location.rs](../crates/engine/tests/tax_capital_location.rs) `issue_64_ak3_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK3» (#64); [test_build.py](../tools/steuerdaten/test_build.py) `Capital` | 22.11.2026 ok (VS, ZG mit ⚠) |
| #64/AK4 | Für je drei Referenzfälle (zum Beispiel 100 000, 500 000 und 1 000 000 Franken, alleinstehend und verheiratet) … | ☑ | **gilt** | [tax_capital_location.rs](../crates/engine/tests/tax_capital_location.rs) `issue_64_ak4_…` | 22.11.2026 ok (48 Fälle, acht Kantone, ±5 %) |
| #64/AK5 | Im Modus «Eigene Tabellen» rechnet die Kapitalbezugssteuer unverändert; die Golden-Dateien ändern nicht. | ☑ | **gilt** | [tax_capital_location.rs](../crates/engine/tests/tax_capital_location.rs) `issue_64_ak1_ak5_…` | 22.11.2026 ok (Golden unverändert, 905 Tests grün) |
| #64/AK6 | Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 22.11.2026 ok: Hilfe 10-editor in vier Sprachen, BESCHREIBUNG.md, ENTWICKLUNG.md |
| #64 (Kommentar, #150) | Bei unverheirateten Paaren wird die Kapitalbezugssteuer je Person berechnet; bei Verheirateten gilt der Haushalt. | – | **gilt** | [tax_capital_location.rs](../crates/engine/tests/tax_capital_location.rs) `issue_64_unmarried_couple_…` | 22.11.2026 ok |

### #65 Grundstückgewinnsteuer für alle Kantone

[Issue #65](https://github.com/ingen63/VivaPlan/issues/65) · geschlossen · Umsetzung: 6ccd002

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #65/AK1 | Im Modus «Wohnort» gilt automatisch der Regelsatz des Kantons, in dem die Immobilie liegt. Jede Immobilie hat … | ☑ | **gilt** | [gain_location.rs](../crates/engine/tests/gain_location.rs) `issue_65_ak1_…` (2 Tests); [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK1, AK3, AK5» (#65) | 22.11.2026 ok (Test grün) |
| #65/AK2 | Alle 26 Kantone haben einen Regelsatz in den bestehenden Modellen (Stufentarif mit Zu- und Abschlag nach … | ☑ | **gilt** | [property_gain_models.rs](../crates/engine/tests/property_gain_models.rs) `issue_65_ak2_…` (12 Tests); [test_build.py](../tools/steuerdaten/test_build.py) `PropertyGain` | 22.11.2026 ok (Test grün) |
| #65/AK3 | Kantone, deren Regel nur angenähert ist, sind in der Steuerdatei markiert, und die Oberfläche zeigt bei der … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK1, AK3, AK5», «AK3» (#65); [test_build.py](../tools/steuerdaten/test_build.py) `test_issue_65_ak3_…` | 22.11.2026 ok (BS, BL, SG, VD, VS mit ⚠) |
| #65/AK4 | Je Kanton prüft ein Test einen erfundenen Fall (Gewinn und Besitzdauer) gegen einen von Hand nachgerechneten … | ☑ | **gilt** | [tax_gain_cantons.rs](../crates/engine/tests/tax_gain_cantons.rs) `issue_65_ak4_…` (31 Tests) | 22.11.2026 ok (alle 26 Kantone, Quelle im Kommentar) |
| #65/AK5 | Eigene Regeln bleiben möglich: Im Modus «Wohnort» schaltet das Häkchen «Eigene Regeln statt der Regeln des … | ☑ | **gilt** | [gain_location.rs](../crates/engine/tests/gain_location.rs), [property_gain_models.rs](../crates/engine/tests/property_gain_models.rs) `issue_65_ak5_…` (3 Tests); e2e (#65) | 22.11.2026 ok (Golden unverändert, 953 Tests grün) |
| #65/AK6 | Prüfung: Im Modus «Wohnort» ohne eigene Regeln sind die eigenen Regeln keine Pflicht. Ein unbekannter Kanton … | ☑ | **gilt** | [gain_location.rs](../crates/engine/tests/gain_location.rs) `issue_65_ak6_…` | 22.11.2026 ok (Test grün) |
| #65/AK7 | Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 22.11.2026 ok: Hilfe 10-editor und 60-referenz in vier Sprachen, BESCHREIBUNG.md, ENTWICKLUNG.md, Pflichteingaben.md |

### #66 Steuertarife mit der Teuerung

[Issue #66](https://github.com/ingen63/VivaPlan/issues/66) · geschlossen · Umsetzung: 5e01d8f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #66/AK1 | Die Beträge der Tabellen für Einkommen, Vermögen und Kapitalbezug wachsen jedes Jahr mit der kumulierten simulierten … | ☑ | **gilt** | [tax_indexed.rs](../crates/engine/tests/tax_indexed.rs) `issue_66_ak1_…` (3 Tests) | 22.11.2026 ok (Einkommen, Vermögen, Kapitalbezug, Bedarf der 3-Topf-Strategie) |
| #66/AK2 | Beispiel: Tabelle `[[0, 0], [200000, 0.10]]`, Teuerung 2 % pro Jahr. Im Jahr 10 liegt die Stufe bei 243 799 … | ☑ | **gilt** | [tax_indexed.rs](../crates/engine/tests/tax_indexed.rs) `issue_66_ak2_…`, `issue_66_nonpositive_index_…` | 22.11.2026 ok (Satz 5 % statt 6.09 %) |
| #66/AK3 | Die Anpassung gilt im Modus «Eigene Tabellen», auch für die Tabellen der Verheirateten, und im Modus «Wohnort» (#63 … | ☑ | **gilt** | [tax_indexed.rs](../crates/engine/tests/tax_indexed.rs) `issue_66_ak3_…`; [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_66_ak3_location_…` | 25.11.2026 ok (`issue_66_ak3_…` erneut grün; im Issue abgehakt) |
| #66/AK4 | Eine Option «Tarife mit der Teuerung» ist für neue Planungen eingeschaltet; bestehende Planungen und der Import alter … | ☑ | **gilt** | [tax_indexed.rs](../crates/engine/tests/tax_indexed.rs) `issue_66_ak4_…` (2 Tests); [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK4» (#66) | 22.11.2026 ok (Kästchen, «Neu», Import, Übersicht ja/nein) |
| #66/AK5 | Die Grundstückgewinnsteuer bleibt unverändert (ihr Tarif bezieht sich auf den einzelnen Gewinn). | ☑ | **gilt** | [tax_indexed.rs](../crates/engine/tests/tax_indexed.rs) `issue_66_ak5_…` | 22.11.2026 ok |
| #66/AK6 | Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 22.11.2026 ok: Hilfe 10-editor in vier Sprachen, BESCHREIBUNG.md, ENTWICKLUNG.md |

### #67 Eigener Welt-Aktienindex aus den JST-Daten nach BIP gewichtet, Vergleich mit DMS

[Issue #67](https://github.com/ingen63/VivaPlan/issues/67) · geschlossen · Umsetzung: `2ccfc9e` (altes Repository) · Tests zum Issue ohne Kriterium: [engine/tests/jst.rs:1](../crates/engine/tests/jst.rs#L1), [engine/tests/jst.rs:63](../crates/engine/tests/jst.rs#L63) (+1)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #67/AK1 | Der Rechenweg ist beschrieben und aus den Rohdaten nachrechenbar: BIP in USD über den Wechselkurs, Gewicht = BIP-Anteil des Vorjahres, Umrechnung der Länderrenditen in CHF, Gewichte jährlich angepasst. | ☑ | **gilt** | [engine/tests/jst.rs:91](../crates/engine/tests/jst.rs#L91) | 15.11.2026 ok (Test grün) |
| #67/AK2 | Fehlende Länder oder Jahre (zum Beispiel Deutschland 1945 ohne Wechselkurs) sind benannt; die Gewichte der übrigen Länder werden neu auf 100 % gerechnet. | ☑ | **gilt** | [engine/tests/jst.rs:91](../crates/engine/tests/jst.rs#L91) | 15.11.2026 ok (Test grün) |
| #67/AK3 | Ein Test rechnet drei Jahre von Hand nach (Beispielwerte im Test). | ☑ | **gilt** | [engine/tests/jst.rs:61](../crates/engine/tests/jst.rs#L61) | 15.11.2026 ok (Test grün) |
| #67/AK4 | Vergleich mit den DMS-Kennzahlen (Rendite, Schwankung, schlechtestes Jahr) mit einem Absatz Bewertung. Die DMS-Zahlen dienen nur dem Vergleich und werden nicht ausgeliefert. | ☑ | **gilt** | [engine/tests/jst.rs:138](../crates/engine/tests/jst.rs#L138) | 15.11.2026 ok (Test grün) |
| #67/AK5 | Der Entscheid über Japan und Australien ist mit Begründung dokumentiert. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Durchsicht: `docs/Weltindex JST.md`, Abschnitt «Entscheid Japan und Australien») |
| #67/AK6 | Ist die Abweichung zu DMS unerwartet gross, ist die Ursache beschrieben, bevor #68 beginnt. | ☑ | **gilt** | kein Test | 15.11.2026 ok (Durchsicht: dieselbe Datei, «Bewertung» zum Vergleich mit DMS) |

### #68 Zeitreihen «Welt (JST)» und Schweizer Staatsanleihen aus SNB und JST

[Issue #68](https://github.com/ingen63/VivaPlan/issues/68) · geschlossen · Umsetzung: `2ccfc9e` (altes Repository) · Tests zum Issue ohne Kriterium: [engine/tests/jst.rs:1](../crates/engine/tests/jst.rs#L1), [engine/tests/jst.rs:63](../crates/engine/tests/jst.rs#L63)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #68/AK1 | Die Reihe «Welt (JST)» beginnt 1900 und endet mit dem letzten JST-Jahr; Teuerung aus JST bzw. Landesindex (BFS). | ☑ | **gilt** | [engine/tests/jst.rs:200](../crates/engine/tests/jst.rs#L200) | 15.11.2026 ok (Test grün) |
| #68/AK2 | Obligationen: jährlich aus JST vor 1988, monatlich aus der SNB ab 1988; der Übergang ist im Test ohne Sprung geprüft. | ☑ | **gilt** | [engine/tests/jst.rs:170](../crates/engine/tests/jst.rs#L170) | 15.11.2026 ok (Test grün) |
| #68/AK3 | `data/QUELLEN.md`, Dateikopf und Hilfe nennen die Quelle, die Zitate (Jordà, Schularick, Taylor 2017; Jordà et al. 2019), das Abrufdatum und die Lizenz CC BY-NC-SA 4.0. | ☑ | **gilt**: Die Datei liegt heute unter `crates/engine/data/QUELLEN.md`. | [engine/tests/jst.rs:200](../crates/engine/tests/jst.rs#L200) | 15.11.2026 ok (Test grün) |
| #68/AK4 | Die Reihen sind als Datei mit derselben Lizenz gekennzeichnet; in `QUELLEN.md` steht, dass die App kostenlos bleiben muss (nicht kommerziell). | ☑ | **gilt**: Wie AK3. | [engine/tests/jst.rs:200](../crates/engine/tests/jst.rs#L200) | 15.11.2026 ok (Test grün) |
| #68/AK5 | Ein Golden-Test hält die Werte fest. | ☑ | **gilt** | [engine/tests/jst.rs:37](../crates/engine/tests/jst.rs#L37) | 15.11.2026 ok (Test grün) |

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
| #69/AK7 | Hilfe, `BESCHREIBUNG.md`, `README.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 20.12.2026 ok (Handprüfung nach #467) |
| #69/AK8 (Kommentar) | Die Kurzinfo zur Strategie nennt den gemeinsamen Zeitraum, auf den sich die mittleren Renditen beziehen. Wird ein Index gekürzt, weil der andere kürzer ist, erscheint ein Hinweis mit dem Index, seinem eigenen Zeitraum und dem gekürzten Zeitraum, und dass die Simulation (Monte Carlo und historische Verläufe) nur diesen Zeitraum nutzt. Ohne Kürzung kein Hinweis. Test in Rechenkern und Oberfläche. | ☑ | **gilt**: Nachtrag im Kommentar vom 14.11.2026. Das Beispiel dort nutzt Pictet (seit #90 entfernt); mit einer anderen Kombination prüfen. | engine tests/strategy.rs; e2e «#69 …» | 17.12.2026 ok (Test, Durchsicht Hilfe de/en/fr/it «Gemeinsamer Zeitraum») |

### #70 Willkommensdialog beim ersten Start

[Issue #70](https://github.com/ingen63/VivaPlan/issues/70) · geschlossen · Umsetzung: `7ba159d` (altes Repository) · Tests zum Issue ohne Kriterium: [ui-planung.spec.js:306](../e2e/ui-planung.spec.js#L306), [ui-planung.spec.js:312](../e2e/ui-planung.spec.js#L312)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #70/AK1 | Beim allerersten Start (es gibt noch keine `einstellungen.json`) erscheint der Dialog «Willkommen bei VivaPlan». Er enthält einen Satz zum Zweck der App und drei Knöpfe: «Beispiel erkunden», «Eigene Planung beginnen» und «Leere Planung». | ☑ | **gilt** | [app/src/main.rs:1934](../crates/app/src/main.rs#L1934), [ui-planung.spec.js:313](../e2e/ui-planung.spec.js#L313) | 15.11.2026 ok (Test grün) |
| #70/AK2 | «Beispiel erkunden» lässt die Beispielplanung geladen, wie heute, und öffnet die Hilfe beim Thema «Was VivaPlan kann» (`@start`). | ☑ | **gilt** | [ui-planung.spec.js:327](../e2e/ui-planung.spec.js#L327) | 15.11.2026 ok (Test grün) |
| #70/AK3 | «Eigene Planung beginnen» lädt die Beispielplanung als Vorlage, öffnet den Abschnitt «Haushalt & Projekt» und blendet die Checkliste «Erste Schritte» ein (#71). Solange #71 noch nicht umgesetzt ist, öffnet sich stattdessen die Hilfe beim Schnellstart (`@quickstart`). | ☑ | **gilt**: Nacharbeit laut Kommentar: Die Checkliste wird in den Blick gescrollt und erhält den Fokus. | [ui-planung.spec.js:336](../e2e/ui-planung.spec.js#L336), [helpers.js:45](../e2e/helpers.js#L45) | 15.11.2026 ok (Test grün) |
| #70/AK4 | «Leere Planung» wirkt genau wie Datei → Neu. | ☑ | **gilt** | [ui-planung.spec.js:350](../e2e/ui-planung.spec.js#L350) | 15.11.2026 ok (Test grün) |
| #70/AK5 | Esc oder der Schliessen-Knopf wirken wie «Beispiel erkunden», nur ohne die Hilfe zu öffnen. | ☑ | **gilt** | [ui-planung.spec.js:360](../e2e/ui-planung.spec.js#L360) | 15.11.2026 ok (Test grün) |
| #70/AK6 | Bei späteren Starts erscheint der Dialog nicht mehr, auch nicht, wenn die zuletzt geöffnete Datei fehlt. | ☑ | **gilt** | [app/src/main.rs:1934](../crates/app/src/main.rs#L1934) | 15.11.2026 ok (Test grün) |
| #70/AK7 | Hilfe → «Willkommen …» öffnet den Dialog jederzeit. Bei ungespeicherten Änderungen fragt die App vor dem Laden nach, wie bei Datei → Neu. | ☑ | **gilt** | [app/src/main.rs:1956](../crates/app/src/main.rs#L1956), [ui-planung.spec.js:379](../e2e/ui-planung.spec.js#L379) | 15.11.2026 ok (Test grün) |
| #70/AK8 | Der Dialog lässt sich ganz mit der Tastatur bedienen (Tab, Enter, Esc). | ☑ | **gilt** | [ui-planung.spec.js:360](../e2e/ui-planung.spec.js#L360) | 15.11.2026 ok (Test grün) |
| #70/AK9 | Die Hilfe (`00-einstieg.md`, `@bedienung`), `docs/BESCHREIBUNG.md` und die Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, BESCHREIBUNG) |

### #71 Checkliste «Erste Schritte» im Editor

[Issue #71](https://github.com/ingen63/VivaPlan/issues/71) · geschlossen · Umsetzung: `7ba159d` (altes Repository) · Tests zum Issue ohne Kriterium: [ui-planung.spec.js:306](../e2e/ui-planung.spec.js#L306), [ui-planung.spec.js:394](../e2e/ui-planung.spec.js#L394)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #71/AK1 | Im Editor gibt es einen Kasten «Erste Schritte» mit den acht Schritten des Schnellstarts: Haushalt & Projekt, Meilensteine, Vorsorge, Einnahmen & Ausgaben, Vermögen & Anlage, Renditen & Daten, Steuern, Simulation starten. | ☑ | **gilt**: Der sechste Schritt heisst seit #69 «Simulation» statt «Renditen & Daten» (Kommentar im Issue). | [ui-planung.spec.js:395](../e2e/ui-planung.spec.js#L395) | 15.11.2026 ok (Test grün) |
| #71/AK2 | Ein Klick auf einen Schritt öffnet dessen Abschnitt. Das Zeichen ⓘ öffnet die Hilfe zum Schritt. | ☑ | **gilt** | [ui-planung.spec.js:404](../e2e/ui-planung.spec.js#L404) | 15.11.2026 ok (Test grün) |
| #71/AK3 | Ein Abschnitt-Schritt gilt als erledigt, sobald darin mindestens ein Wert geändert wurde oder der Benutzer ihn von Hand abhakt. «Simulation starten» ist erledigt, sobald eine Simulation ohne Abbruch durchgelaufen ist. | ☑ | **gilt** | [ui-planung.spec.js:413](../e2e/ui-planung.spec.js#L413), [ui-planung.spec.js:431](../e2e/ui-planung.spec.js#L431) | 15.11.2026 ok (Test grün) |
| #71/AK4 | Ein Haken bleibt, auch wenn die Änderung mit ⌘Z rückgängig gemacht wird. | ☑ | **gilt** | [ui-planung.spec.js:413](../e2e/ui-planung.spec.js#L413) | 15.11.2026 ok (Test grün) |
| #71/AK5 | Der Fortschritt steht im Kopf des Kastens, zum Beispiel «3 von 8». | ☑ | **gilt** | [ui-planung.spec.js:395](../e2e/ui-planung.spec.js#L395) | 15.11.2026 ok (Test grün) |
| #71/AK6 | Mit × lässt sich der Kasten ausblenden, über Hilfe → «Erste Schritte» wieder einblenden. | ☑ | **gilt** | [app/src/main.rs:1956](../crates/app/src/main.rs#L1956), [ui-planung.spec.js:438](../e2e/ui-planung.spec.js#L438) | 15.11.2026 ok (Test grün) |
| #71/AK7 | Sind alle acht Schritte erledigt, erscheint ein kurzer Hinweis. Danach klappt der Kasten zu. | ☑ | **gilt** | [ui-planung.spec.js:438](../e2e/ui-planung.spec.js#L438) | 15.11.2026 ok (Test grün) |
| #71/AK8 | Wählt der Benutzer im Willkommensdialog (#70) «Eigene Planung beginnen», wird die Checkliste eingeblendet und zurückgesetzt, auch wenn er sie vorher ausgeblendet hatte. Alle Schritte stehen dann auf offen. | ☑ | **gilt** | [ui-einstieg.spec.js:16](../e2e/ui-einstieg.spec.js#L16) | 15.11.2026 ok (Test grün) |
| #71/AK9 | Der Fortschritt wird in `einstellungen.json` gespeichert und gilt für den Benutzer, nicht für eine einzelne Planung. Das `.vplan`-Format bleibt unverändert. | ☑ | **gilt** | [ui-planung.spec.js:413](../e2e/ui-planung.spec.js#L413) | 15.11.2026 ok (Test grün) |
| #71/AK10 | Die Hilfe, `docs/BESCHREIBUNG.md` und die Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, BESCHREIBUNG) |

### #72 Ergebnis in Worten in der Übersicht

[Issue #72](https://github.com/ingen63/VivaPlan/issues/72) · geschlossen · Umsetzung: `7ba159d` (altes Repository) · Tests zum Issue ohne Kriterium: [ui-planung.spec.js:306](../e2e/ui-planung.spec.js#L306), [ui-einstieg.spec.js:28](../e2e/ui-einstieg.spec.js#L28)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #72/AK1 | **Mehrere Läufe:** Die Einordnung steht in Klammern hinter der Zahl, zum Beispiel «In 87 % (mittel) der Läufe reicht das Vermögen bis 12.2055 (Alter 95).» Die Einordnung ist ein Link auf die Hilfe «Wie viel Erfolgsquote ist genug?» (`@r-overview`). Die Grenzen sind dieselben wie bei der Ampel: «hoch» ab 95 %, «mittel» von 80 % bis unter 95 %, «tief» unter 80 %. | ☑ | **gilt** | [ui-einstieg.spec.js:29](../e2e/ui-einstieg.spec.js#L29) | 15.11.2026 ok (Test grün) |
| #72/AK2 | An den Grenzen gilt 95,0 % als «hoch» und 80,0 % als «mittel». Massgebend ist derselbe gerundete Wert, den die Kennzahl «Erfolgsquote» anzeigt. | ☑ | **gilt** | [ui-einstieg.spec.js:45](../e2e/ui-einstieg.spec.js#L45) | 15.11.2026 ok (Test grün) |
| #72/AK3 | Geht in mindestens einem Lauf das Geld aus, folgt der Satz «Im ungünstigsten Lauf ist das Geld mit Alter … aufgebraucht.» Er nennt dasselbe Alter wie die Kennzahl «Früheste Erschöpfung». | ☑ | **gilt** in neuer Fassung (#446): «Früheste Erschöpfung über alle Läufe: Das Geld ist mit Alter … aufgebraucht.» | [ui-einstieg.spec.js:29](../e2e/ui-einstieg.spec.js#L29) | 15.11.2026 ok (Test grün) |
| #72/AK4 | **Ein einzelner Lauf:** «Das Vermögen reicht bis zum Ende der Planung und beträgt dann CHF ….» oder «Das Vermögen ist im 03.2049 (Alter 84) aufgebraucht.» | ☑ | **gilt** | [ui-einstieg.spec.js:52](../e2e/ui-einstieg.spec.js#L52) | 15.11.2026 ok (Test grün) |
| #72/AK5 | Beträge im Text folgen dem Umschalter «Nominal» bzw. «Heutige Kaufkraft». | ☑ | **gilt** | [ui-einstieg.spec.js:52](../e2e/ui-einstieg.spec.js#L52) | 15.11.2026 ok (Test grün) |
| #72/AK6 | Ein Hinweis auf den nächsten Schritt mit Link in die Hilfe: Liegt die Erfolgsquote unter 95 %, verweist er auf die Optimierung. Sonst verweist er auf die Szenarien. | ☑ | **gilt** | [ui-einstieg.spec.js:29](../e2e/ui-einstieg.spec.js#L29), [ui-einstieg.spec.js:71](../e2e/ui-einstieg.spec.js#L71) | 15.11.2026 ok (Test grün) |
| #72/AK7 | Ergebnisse aus der Liste der Simulationen zeigen den Text ebenfalls. | ☑ | **gilt** | [ui-einstieg.spec.js:52](../e2e/ui-einstieg.spec.js#L52) | 15.11.2026 ok (Test grün) |
| #72/AK8 | Der Text entsteht in der Oberfläche aus den vorhandenen Kennzahlen. Der Rechenkern und die Golden-Dateien bleiben unverändert. | ☑ | **gilt** | kein Test | 17.12.2026 überholt durch #209: Ergebnis in Worten aus dem Rechenkern (`digest.rs`) |
| #72/AK9 | Die Hilfe (`@r-overview`), `docs/BESCHREIBUNG.md` und die Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it, BESCHREIBUNG, Code) |

### #73 Vermögen & Anlage: Quote von Aktien und Obligationen als Info neben den Beständen

[Issue #73](https://github.com/ingen63/VivaPlan/issues/73) · geschlossen · Umsetzung: `c5167d7` (altes Repository) · Tests zum Issue ohne Kriterium: [ui-optimierung.spec.js:21](../e2e/ui-optimierung.spec.js#L21)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #73/AK1 | Aktien 80 000, Obligationen 20 000, Cash 50 000: neben «Aktien» steht «80 %», neben «Obligationen» «20 %». | ☑ | **gilt** | [ui-optimierung.spec.js:21](../e2e/ui-optimierung.spec.js#L21) | 15.11.2026 ok |
| #73/AK2 | Die Quote wird ganzzahlig gerundet (Aktien 1, Obligationen 2: «33 %» und «67 %»). | ☑ | **gilt** | [ui-optimierung.spec.js:21](../e2e/ui-optimierung.spec.js#L21) | 15.11.2026 ok |
| #73/AK3 | Nach einer Änderung von Aktien oder Obligationen stimmt die Anzeige, sobald der Wert übernommen ist (beim Verlassen des Feldes, wie die übrigen Textfelder nach #57). | ☑ | **gilt** | [ui-optimierung.spec.js:21](../e2e/ui-optimierung.spec.js#L21) | 15.11.2026 ok |
| #73/AK4 | Sind Aktien und Obligationen beide 0 oder leer, erscheint keine Quote (kein «NaN», kein «0 %»). | ☑ | **gilt** | [ui-optimierung.spec.js:21](../e2e/ui-optimierung.spec.js#L21) | 15.11.2026 ok |
| #73/AK5 | Cash allein ändert die Quoten nicht (Beispiel AK1 mit Cash 0 oder 500 000: weiterhin 80 % / 20 %). | ☑ | **gilt** | [ui-optimierung.spec.js:21](../e2e/ui-optimierung.spec.js#L21) | 15.11.2026 ok |
| #73/AK6 | Die Quote wird nicht in der Planungsdatei gespeichert; Rechenergebnisse und Golden-Dateien bleiben unverändert. | ☑ | **gilt** | [ui-optimierung.spec.js:21](../e2e/ui-optimierung.spec.js#L21) | 15.11.2026 ok |
| #73/AK7 | Die Hilfe zu den Beständen erwähnt die angezeigte Quote. | ☑ | **gilt** | kein Test (Datei geprüft: `crates/app/ui/hilfe/10-editor.md`) | 15.11.2026 ok (Hilfe nennt die Quote) |

### #74 Hinweis zur Cash-Reserve nur einmal, beim ersten Laden einer betroffenen Planung

[Issue #74](https://github.com/ingen63/VivaPlan/issues/74) · geschlossen · Umsetzung: `b73b0d8` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #74/AK1 | Das erste Laden einer betroffenen Planung nach dem Update (beim Start, über «Öffnen» oder per Doppelklick) zeigt den Hinweis einmal. | ☑ | **gilt** | [ui-optimierung.spec.js:173](../e2e/ui-optimierung.spec.js#L173) | 15.11.2026 ok (Test grün) |
| #74/AK2 | Jeder weitere Start mit derselben oder einer anderen betroffenen Planung: Kein Hinweis. | ☑ | **gilt** | [ui-optimierung.spec.js:181](../e2e/ui-optimierung.spec.js#L181) | 15.11.2026 ok (Test grün) |
| #74/AK3 | Nachdem der Hinweis einmal erschienen ist, erscheint er auch beim Öffnen einer betroffenen Planung über «Öffnen» oder per Doppelklick nicht mehr. | ☑ | **gilt** | [ui-optimierung.spec.js:83](../e2e/ui-optimierung.spec.js#L83) | 15.11.2026 ok (Test grün) |
| #74/AK4 | Nicht betroffene Planungen (z. B. Strategie «Standard») zeigen keinen Hinweis und zählen nicht als «gezeigt»: Beispiel: erster Start mit einer Planung «Standard» ohne Hinweis, danach Öffnen einer betroffenen Planung zeigt den Hinweis einmal. | ☑ | **gilt** | [ui-optimierung.spec.js:188](../e2e/ui-optimierung.spec.js#L188) | 15.11.2026 ok (Test grün) |
| #74/AK5 | Dass der Hinweis gezeigt wurde, merkt sich die App in den lokalen Einstellungen (nicht in der Planungsdatei); die Planungsdatei bleibt unverändert. | ☑ | **gilt** | [ui-optimierung.spec.js:83](../e2e/ui-optimierung.spec.js#L83), [ui-optimierung.spec.js:173](../e2e/ui-optimierung.spec.js#L173) | 15.11.2026 ok (Test grün) |
| #74/AK6 | Die Rechenergebnisse ändern sich nicht (der Hinweis ist nur eine Information); Golden-Dateien unverändert. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Code, Golden grün, kein Golden-Commit nennt #74) |
| #74/AK7 | Hilfe und Spezifikation (#18) beschreiben das neue Verhalten. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht Hilfe de/en/fr/it) |

### #75 Rauchtest: Prüfung der Jahreswerte erwartet veraltete Steuerspalten

[Issue #75](https://github.com/ingen63/VivaPlan/issues/75) · geschlossen · Umsetzung: `96526b0` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #75/AK1 | `tools/ui-smoke.sh` meldet für `#results/bootstrap/table` «ok», wenn die Jahreswerte vollständig sind. | ☑ | **gilt** | tools/ui-smoke.sh | 17.12.2026 ok (Test: Rauchtest grün) |
| #75/AK2 | Die Prüfung erkennt weiterhin, wenn eine geforderte Spalte fehlt (z. B. «Ausgaben total»). | ☑ | **gilt** | tools/ui-smoke.sh | 17.12.2026 ok (Code ui-smoke.sh) |
| #75/AK3 | Die Steuerspalten werden mit den heutigen Namen geprüft, bei eingeblendeten Steuerspalten (oder die Prüfung prüft bewusst den eingeklappten Standard und die Begründung steht im Skript). | ☑ | **gilt** | kein Test | 17.12.2026 ok (Code ui-smoke.sh, e2e ui-ergebnisse.spec.js) |

### #76 Obligationen: kurzfristige Eidgenossen in der Anlagestrategie

[Issue #76](https://github.com/ingen63/VivaPlan/issues/76) · geschlossen · Umsetzung: `9c44012` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #76/AK1 | Bei den Obligationen gibt es die Wahl «CH kurzfristig» neben CH, CH Pictet und USA. Hilfe und Info-Fenster nennen Quelle, Zeitraum und dass die Rendite praktisch dem Geldmarktsatz entspricht. | ☑ | **gilt**: «CH Pictet» gibt es seit #90 nicht mehr. | [engine/tests/strategy.rs:369](../crates/engine/tests/strategy.rs#L369), [ui-start.spec.js:138](../e2e/ui-start.spec.js#L138) | 15.11.2026 ok (Test grün) |
| #76/AK2 | Die Jahresrenditen stammen bis 2020 aus der JST-Datenbank (`bill_rate`, Schweiz, lückenlos ab 1870, verwendet ab 1900) und danach aus einer Reihe der SNB. Der Übergang hat keine Lücke; ein Test rechnet ein Jahr vor und ein Jahr nach dem Übergang von Hand nach. | ☑ | **gilt** | [engine/tests/strategy.rs:343](../crates/engine/tests/strategy.rs#L343) | 15.11.2026 ok (Test grün) |
| #76/AK3 | Eine Strategie mit «CH kurzfristig» rechnet jährlich über die gemeinsamen Jahre mit der gewählten Aktienreihe, wie die anderen gemischten Kombinationen (#69). | ☑ | **gilt** | [engine/tests/strategy.rs:369](../crates/engine/tests/strategy.rs#L369), [ui-start.spec.js:138](../e2e/ui-start.spec.js#L138) | 15.11.2026 ok (Test grün) |
| #76/AK4 | Bestehende Planungen rechnen unverändert (Golden-Dateien ohne Änderung). | ☑ | **gilt** | kein Test | 17.12.2026 ok (Test: Golden grün; keine Zeile «Golden:» nennt #76) |
| #76/AK5 | QUELLEN.md nennt Quelle, Abrufdatum und Lizenz der neuen Daten. | ☑ | **gilt** | kein Test (Datei geprüft: `crates/engine/data/QUELLEN.md`) | 20.12.2026 ok (Handprüfung nach #467) |

### #77 Konzept: VivaPlan in Claude nutzen (MCP)

[Issue #77](https://github.com/ingen63/VivaPlan/issues/77) · geschlossen · Umsetzung: `5f3475f` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #77/AK1 | Das Konzept liegt als `docs/spezifikation/VivaPlan in Claude (MCP).md` vor. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/VivaPlan in Claude (MCP).md`) | 15.11.2026 ok (Datei liegt seit #99 in docs/) |
| #77/AK2 | Es beschreibt mindestens zwei Varianten und vergleicht sie, mindestens: (a) lokaler MCP-Server (stdio) auf Basis von `vivaplan-engine`/`vivaplan-cli`, der Werkzeuge bereitstellt, und (b) die Oberfläche als interaktive Ansicht in Claude (MCP Apps / UI-Ressourcen). Es enthält eine Empfehlung mit Begründung. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/VivaPlan in Claude (MCP).md`) | 15.11.2026 ok (Varianten (a), (b), (c) und Vergleich) |
| #77/AK3 | Es listet die Werkzeuge (Tools) mit Name, Zweck, Eingaben und Ausgaben, mindestens: Planung öffnen, prüfen, Werte ändern, Vorschau, Simulation, Optimierung, Ergebnisse abrufen und vergleichen, Planung speichern. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/VivaPlan in Claude (MCP).md`) | 15.11.2026 ok (Abschnitt «Werkzeuge») |
| #77/AK4 | Es legt fest, welche Daten an Claude gehen, und wie das zur Regel «Alle Daten bleiben lokal» passt (die App selbst bleibt ohne Netzwerkzugriff; der Benutzer entscheidet bewusst, Daten an Claude zu geben). Dazu Hinweise für den Benutzer in der Hilfe. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/VivaPlan in Claude (MCP).md`) | 15.11.2026 ok (Abschnitt «Daten und Datenschutz») |
| #77/AK5 | Es beschreibt, wie Änderungen durch Claude sichtbar und rückgängig zu machen sind und dass Planungsdateien nie ohne Bestätigung überschrieben werden. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/VivaPlan in Claude (MCP).md`) | 15.11.2026 ok (Abschnitt «Änderungen sichtbar machen …») |
| #77/AK6 | Es beschreibt Grenzen und Risiken (lange Rechenzeiten und Abbruch, Grösse der Ergebnisse, Fehlbedienung, Haftungsausschluss #61). | ☑ | **gilt** | kein Test (Datei geprüft: `docs/VivaPlan in Claude (MCP).md`) | 15.11.2026 ok (Abschnitt «Grenzen und Risiken») |
| #77/AK7 | Es beschreibt Installation und Einrichtung in Claude Desktop und Claude Code, die Tests (wie der MCP-Server automatisch geprüft wird) und eine Aufteilung der Umsetzung in Folge-Issues mit Abnahmekriterien. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/VivaPlan in Claude (MCP).md`) | 15.11.2026 ok (Abschnitte Installation, Tests, Folge-Issues) |
| #77/AK8 | Rechenkern und Oberfläche bleiben getrennt: Das Konzept nutzt die bestehende Schnittstelle (`api`) des Rechenkerns, ohne Berechnungen doppelt zu führen. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/VivaPlan in Claude (MCP).md`) | 17.12.2026 ok (Durchsicht Abschnitt «Aufbau» ganz, Code `crates/cli/src/mcp`, `engine::api`) |

### #78 Testdateien MSCI.csv und beispiel.rplan durch erfundene Daten ersetzen

[Issue #78](https://github.com/ingen63/VivaPlan/issues/78) · geschlossen · Umsetzung: `590a43d` (altes Repository)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #78/AK1 | `crates/engine/tests/fixtures/MSCI.csv` und `crates/engine/tests/fixtures/beispiel.rplan` sind gelöscht; `git ls-files` findet keine Datei mehr, deren Pfad `MSCI` oder `beispiel.rplan` enthält. | ☑ | **gilt** | kein Test | 15.11.2026 ok (git ls-files findet MSCI und beispiel.rplan nicht) |
| #78/AK2 | Eine erfundene Renditereihe (neutraler Dateiname ohne «MSCI», gleiches CSV-Format) ersetzt `MSCI.csv` in allen oben genannten Tests; die Tests prüfen weiterhin dasselbe Verhalten (Laden, historische Rendite, `series_info` relativ zur Planung). | ☑ | **gilt** | kein Test (Datei geprüft: `crates/engine/tests/fixtures/renditen-muster.csv`) | 15.11.2026 ok (erfundene Reihe vorhanden) |
| #78/AK3 | Eine erfundene Planung im alten Format `.rplan` (neutraler Name, keine echten Namen oder Beträge) ersetzt `beispiel.rplan` in `legacy_format.rs`; das Lesen des alten Formats bleibt abgedeckt. | ☑ | **gilt**: Die erfundene Planung heisst `crates/engine/tests/fixtures/planung-altformat.rplan`. | kein Test (Datei geprüft: `crates/engine/tests/fixtures/planung-altformat.rplan`) | 15.11.2026 ok |
| #78/AK4 | `make test` läuft grün, die Abdeckung von Engine und App bleibt je mindestens 80 %. | ☑ | **gilt** | kein Test | 17.12.2026 ok (CI-Lauf 50000334610: Tests grün, Engine 97,9 %, App 80,4 %) |
| #78/AK5 | Die Golden-Dateien (`crates/engine/tests/golden/`) bleiben unverändert. | ☑ | **gilt** | kein Test | 17.12.2026 überholt durch spätere, begründete Golden-Änderungen (#82, #132 u. a.); Job golden grün |

### #79 Oberflächentests schlagen bei vollem Lauf fehl

[Issue #79](https://github.com/ingen63/VivaPlan/issues/79) · geschlossen · Umsetzung: `62333d7` (altes Repository) · Tests zum Issue ohne Kriterium: [ui-cancel.spec.js:27](../e2e/ui-cancel.spec.js#L27), [helpers.js:26](../e2e/helpers.js#L26) (+3)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #79/AK1 | Die Ursache ist im Issue beschrieben. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht Issue-Kommentar «Ursache») |
| #79/AK2 | Drei volle Läufe nacheinander (`npx playwright test`, frischer Server) sind grün. | ☑ | **gilt** | kein Test | 17.12.2026 ok (drei Nachtläufe mit vollem e2e grün: 49656062429, 49808958583, 50011549520) |
| #79/AK3 | Welcher Test hätte ihn fangen müssen / Regressionstest: im Issue beantwortet. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Durchsicht, Regressionsprüfung in ui-optimierung.spec.js) |

### #80 CI: Tests und Abdeckung nur einmal je Push

[Issue #80](https://github.com/ingen63/VivaPlan/issues/80) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #80/AK1 | Ein Push auf `main` startet genau einen Lauf der Rust-Tests mit Abdeckung. | ☑ | **gilt** | kein Test (Datei geprüft: `.github/workflows/test-quality.yml`) | 15.11.2026 ok (Datei) |
| #80/AK2 | Liegt Engine oder App unter `tools/coverage-min`, schlägt der Lauf fehl (Beispiel: Schwelle vorübergehend 99). | ☑ | **gilt** | kein Test | 15.11.2026 ok (Schwelle 99: alle drei Pakete Exit 1) |
| #80/AK3 | Doku (`docs/TESTS.md`, Kommentare in den Workflows) nennt nur noch den verbleibenden Workflow. | ☑ | **gilt** | kein Test (Datei geprüft: `docs/TESTS.md`) | 15.11.2026 ok (Durchsicht) |

### #81 Invarianten- und Robustheitstests rechnen nachweislich genug Planungen

[Issue #81](https://github.com/ingen63/VivaPlan/issues/81) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #81/AK1 | `cash_flows_are_conserved_without_returns` und `buying_and_selling_at_book_value_keeps_total` schlagen fehl, wenn weniger als die Hälfte der Planungen gerechnet wurde. | ☑ | **gilt** | [invariants.rs:252](../crates/engine/tests/invariants.rs#L252) | 15.11.2026 ok (Test grün) |
| #81/AK2 | `mutated_plans_never_crash` verlangt einen begründeten Mindestanteil (statt 40 von 600). | ☑ | **gilt** | [robustness.rs](../crates/engine/tests/robustness.rs) | 15.11.2026 ok (Test grün) |
| #81/AK3 | Ist der Mindestanteil heute nicht erreicht, ist der Generator so angepasst, dass er erreicht wird. | ☑ | **gilt** | [robustness.rs](../crates/engine/tests/robustness.rs) | 15.11.2026 ok (Test grün) |

### #82 Golden Masters erkennen Änderungen in jedem Monat

[Issue #82](https://github.com/ingen63/VivaPlan/issues/82) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #82/AK1 | Je Fall wird zusätzlich eine Prüfsumme (oder Summe) über alle Monatswerte gespeichert und verglichen. | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs) | 15.11.2026 ok (Test grün) |
| #82/AK2 | `golden_cases_exercise_their_feature` prüft das frisch gerechnete Ergebnis. | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs) | 15.11.2026 ok (Test grün) |
| #82/AK3 | Beispiel: Ein künstlich veränderter Wert im März lässt den Test fehlschlagen. | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs) | 15.11.2026 ok (Test grün) |

### #83 Tests ohne feste Zeitgrenzen und feste Wartezeiten

[Issue #83](https://github.com/ingen63/VivaPlan/issues/83) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #83/AK1 | Rust-Tests prüfen keine absoluten Laufzeiten mehr, ausser in `#[ignore]`-Messungen; oder die Grenzen sind mit Begründung so gross, dass sie auf einem 2-Kern-Runner unter Abdeckungsmessung halten. | ☑ | **gilt** | kein Test (Durchsicht der Grenzen) | 15.11.2026 ok |
| #83/AK2 | In `e2e/` ersetzt ein Warten auf einen Zustand jedes `waitForTimeout`, wo das möglich ist; die übrigen sind begründet. | ☑ | **gilt** | kein Test (Durchsicht von `e2e/ui-*.spec.js`) | 15.11.2026 ok (fünf begründete Pausen) |

### #84 Testdoku auf den Stand bringen

[Issue #84](https://github.com/ingen63/VivaPlan/issues/84) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #84/AK1 | `README.md`, `docs/TESTS.md`, `docs/QA.md` nennen `make test` (nextest) statt `cargo test`, mit Grund. | ☑ | **gilt** | kein Test (Dokumente geprüft) | 15.11.2026 ok |
| #84/AK2 | Zahl der Oberflächentests, Abdeckung und Schichtentabelle (alle Dateien in `crates/engine/tests/`) stimmen. | ☑ | **gilt** | kein Test (Dokumente geprüft) | 15.11.2026 ok (Zahlen nicht neu gemessen) |
| #84/AK3 | `tools/test-quality.sh` schreibt den Stand nur nach erfolgreichem Lauf (Fehlercode 3 von cargo-mutants = nicht erkannte Mutanten ausgenommen, mit Kommentar). | ☑ | **gilt** | kein Test (Skript gelesen) | 15.11.2026 ok (nicht ausgeführt) |

### #85 Zufällige Planungen über alle Renditequellen und Entnahmestrategien, mit Verkleinerung

[Issue #85](https://github.com/ingen63/VivaPlan/issues/85) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #85/AK1 | Der Generator ist eine proptest-Strategie; ein Fehlschlag wird verkleinert und als Regression gespeichert. | ☑ | **gilt** | [proptest_plans.rs](../crates/engine/tests/proptest_plans.rs) | 15.11.2026 ok (Test grün) |
| #85/AK2 | Erzeugt werden alle Renditequellen und alle sechs Strategien sowie Planungen mit Partner. | ☑ | **gilt** | [proptest_plans.rs](../crates/engine/tests/proptest_plans.rs) | 15.11.2026 ok (Test grün) |
| #85/AK3 | Laufzeit im Standard unter 5 s; Monte-Carlo-Fälle mit wenigen Pfaden (ca. 20); schwere Fälle nicht im Profil `mutants`. | ☑ | **gilt** | [proptest_plans.rs](../crates/engine/tests/proptest_plans.rs) | 17.12.2026 ok (CI-Lauf 50000334610: Hauptlauf 3,9 s; Monte-Carlo-Fall 10,8 s mit `// slow:`-Begründung, Grenze nach #226) |

### #86 Fuzz-Ziel für die ganze Rechnung

[Issue #86](https://github.com/ingen63/VivaPlan/issues/86) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #86/AK1 | Neues Ziel verändert eine gültige Planung strukturiert und ruft `api::run` auf. | ☑ | **gilt** | kein Test (Fuzz-Ziel `fuzz/fuzz_targets/run_plan.rs`) | 15.11.2026 ok (clippy sauber) |
| #86/AK2 | Ein Startkorpus liegt im Repo; der nächtliche Lauf speichert den Korpus zwischen (Cache). | ☑ | **gilt** | kein Test | 17.12.2026 ok (Nachtlauf 50011549520: Korpus-Cache geladen und gespeichert) |
| #86/AK3 | Ein Fund lässt den nächtlichen Lauf fehlschlagen und wird als Artefakt abgelegt (wie bisher). | ☑ | **gilt** | kein Test | 17.12.2026 ok (CI-Lauf 46727326219: Fund liess den Job fehlschlagen, Artefakt vorhanden) |

### #87 Unit-Tests für die Hilfsfunktionen der Oberfläche

[Issue #87](https://github.com/ingen63/VivaPlan/issues/87) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #87/AK1 | Reine Funktionen liegen in einem eigenen Modul. | ☑ | **gilt** | kein Test (Datei `crates/app/ui/util.js`) | 15.11.2026 ok |
| #87/AK2 | `node --test` prüft sie, ohne Browser; Laufzeit unter 10 s. | ☑ | **gilt** | [util.test.js](../e2e/unit/util.test.js) | 15.11.2026 ok (14 Tests in 0.12 s) |
| #87/AK3 | Der Lauf ist in `test-quality.yml` eingebunden. | ☑ | **gilt** | kein Test (Datei geprüft: `test-quality.yml`) | 15.11.2026 ok (GitHub nicht gelaufen) |

### #88 clippy im Workflow

[Issue #88](https://github.com/ingen63/VivaPlan/issues/88) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #88/AK1 | `cargo clippy --workspace --all-targets -- -D warnings` läuft bei jedem Push und lässt ihn bei Warnungen fehlschlagen. | ☑ | **gilt** | kein Test (Datei geprüft: `test-quality.yml`) | 15.11.2026 ok (clippy-Job rot auf 7280069, grün auf 6bf8b21 und fb13872) |
| #88/AK2 | Bestehende Warnungen sind behoben oder begründet erlaubt. | ☑ | **gilt** | kein Test | 15.11.2026 ok (clippy sauber) |

### #89 Oberflächentests nächtlich auf GitHub

[Issue #89](https://github.com/ingen63/VivaPlan/issues/89) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #89/AK1 | Ein nächtlicher Job führt `e2e/` aus (nur bei neuem Commit, wie die übrigen nächtlichen Jobs). | ☑ | **gilt** | kein Test (Datei geprüft: `test-quality.yml`) | 17.12.2026 ok (Nachtlauf 50011549520, e2e grün) |
| #89/AK2 | Bei Fehlschlag sind Bericht und Traces als Artefakt abgelegt. | ☑ | **gilt** | kein Test (Datei geprüft: `test-quality.yml`) | 16.11.2026 ok: Artefakt e2e-failure mit Bericht und Traces vorhanden (Lauf 43746959803) |
| #89/AK3 | `e2e/results.json` fliesst in die Übersichtsseite ein. | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) | 17.12.2026 ok (CI-Lauf 50000334610: Übersicht «Oberfläche (Playwright): 547 bestanden») |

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

### #94 Shiller-Originaltabelle nicht im Repository, Bedingungen von SNB und BFS in den Quellen

[Issue #94](https://github.com/ingen63/VivaPlan/issues/94) · geschlossen · Umsetzung: `49bbd62` (altes Repository) · Tests zum Issue ohne Kriterium: [app/src/main.rs:1339](../crates/app/src/main.rs#L1339), [app/src/main.rs:1345](../crates/app/src/main.rs#L1345) (+6)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #94/AK1 | `git ls-files` findet `shiller-index.ods` nicht mehr; der Pfad steht in `.gitignore`; eine lokal vorhandene Datei bleibt unverändert. | ☑ | **gilt** | kein Test | 15.11.2026 ok (shiller-index.ods nicht im Index, in .gitignore) |
| #94/AK2 | Die Tests, die aus der Tabelle nachrechnen (`crates/engine/tests/library.rs`, `crates/engine/tests/data.rs`, `crates/cli/tests/cli.rs`, `crates/app/src/main.rs`), laufen mit vorhandener Datei wie bisher. Fehlt sie, werden sie ohne Fehler übersprungen und melden das. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Test mit Datei und `VIVAPLAN_DATA_REQUIRED=1`; ohne Datei grün auf GitHub) |
| #94/AK3 | Die ausgelieferten Reihen `Shiller USD.csv`, `Shiller CHF.csv` und `Shiller CHF + CH-Obligationen.csv` und die Golden-Dateien bleiben unverändert. | ☑ | **gilt** | kein Test | 17.12.2026 ok (Test `shipped_series_match_import`, Golden grün) |
| #94/AK4 | `crates/engine/data/QUELLEN.md` sagt, dass die Shiller-Tabelle nicht mitgeliefert wird und wo man sie herunterlädt; es nennt für die SNB-Daten die Bedingungen «nicht kommerziell», «Quellenangabe» und «nicht als Grundlage für Finanztransaktionen» und für die BFS-Daten die Quellenangabe mit Autor, Titel und Link. | ☑ | **gilt** | kein Test (Datei geprüft: `crates/engine/data/QUELLEN.md`) | 15.11.2026 ok |
| #94/AK5 | Die Hilfe (Datenquellen) nennt den Download der Shiller-Tabelle bei shillerdata.com und den Import in der App. | ☑ | **gilt** | kein Test (Datei geprüft: `crates/app/ui/hilfe/20-renditen.md`) | 15.11.2026 ok |
| #94/AK6 | `make test` und die Oberflächentests laufen grün; die Abdeckung von Engine und App bleibt je mindestens 80 %, auch ohne die Datei (wie auf GitHub). | ☑ | **gilt** | kein Test | 17.12.2026 ok (CI ohne Datei grün, Abdeckung ≥ 80 %) |

### #97 Abnahmeliste: Abnahmekriterien aller umgesetzten Issues auf den aktuellen Stand prüfen

[Issue #97](https://github.com/ingen63/VivaPlan/issues/97) · geschlossen · Umsetzung: siehe Kommentar im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #97/AK1 | Die Liste liegt als Datei im Repository (`docs/ABNAHME.md`) und nennt je Issue Nummer, ID, Titel, Status (offen/geschlossen) und, sofern bekannt, den Commit der Umsetzung. | ☑ | **gilt** | kein Test (Datei `docs/ABNAHME.md`) | 15.11.2026 ok |
| #97/AK2 | Je Abnahmekriterium stehen Kennung (`#Nr/AKn`), Text wie im Issue, Häkchenstand im Issue und eine Einschätzung: «gilt», «überholt durch <Issue>» mit kurzer Begründung, oder «unklar». | ☑ | **gilt** | kein Test (Datei `docs/ABNAHME.md`) | 15.11.2026 ok |
| #97/AK3 | Je Kriterium ist der belegende Test genannt, sofern einer mit der Kennung existiert (Rust oder `e2e/`), sonst «kein Test». | ☑ | **gilt** | kein Test (Datei `docs/ABNAHME.md`) | 15.11.2026 ok |
| #97/AK4 | Je Kriterium gibt es eine Spalte «Geprüft» (Datum, Ergebnis), die Claude bei einer Einzelprüfung auf Anweisung nachführt. Auf Anweisung hakt Claude dabei auch die erfüllten Kriterien im Issue ab und schliesst das Issue, wenn alle erfüllt sind (geändert per Kommentar am 15.11.2026). | ☑ | **gilt** | kein Test | 15.11.2026 ok (nach geänderter Fassung) |
| #97/AK5 | Überholte Kriterien werden in den Issues nicht geändert; die Liste schlägt vor, was zu tun ist (Kommentar im Issue oder neues Issue). | ☑ | **gilt** | kein Test (Datei `docs/ABNAHME.md`) | 15.11.2026 ok |
| #97/AK6 | Die Auswahl der Issues ist reproduzierbar beschrieben (Abfrage mit `gh`), damit die Liste später nachgeführt werden kann. | ☑ | **gilt** | kein Test (Datei `docs/ABNAHME.md`) | 15.11.2026 ok |

### #99 Ordner docs/spezifikation auflösen

[Issue #99](https://github.com/ingen63/VivaPlan/issues/99) · geschlossen · Umsetzung: 9f23216

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #99/AK1 | `Pflichteingaben.md`, `Weltindex JST.md` und `VivaPlan in Claude (MCP).md` liegen unter gleichem Namen in `docs/` (mit `git mv`, damit die Historie folgt). | ☑ | **gilt** | kein Test (`git show --stat 9f23216`: Umbenennung) | 15.11.2026 ok |
| #99/AK2 | Alle Verweise auf die verschobenen Dateien zeigen auf den neuen Pfad (Code, Tests, Hilfe, Doku, `CLAUDE.md`). `git grep "docs/spezifikation"` findet ausserhalb von `docs/ABNAHME.md` nichts mehr. | ☑ | **gilt** | kein Test (`git grep`) | 15.11.2026 ok |
| #99/AK3 | Die vier entbehrlichen Dateien sind gelöscht. | ☑ | **gilt** | kein Test (`git show --stat 9f23216`) | 15.11.2026 ok |
| #99/AK4 | Die Rechenregeln aus `3-topf-strategie-spezifikation.md` sind mit «Rechenregeln» in `docs/ENTWICKLUNG.md` abgeglichen; jede Abweichung ist im Issue aufgeführt und nachgetragen oder begründet verworfen. | ☑ | **gilt** | [engine/tests/buckets_need.rs](../crates/engine/tests/buckets_need.rs) (`issue_99_ak4_…`, `a_simulation_younger_than_12_months_…`) | 15.11.2026 ok (zwei Abweichungen entschieden: der Code gilt, in `ENTWICKLUNG.md` Punkt 8 nachgetragen) |
| #99/AK5 | Vor dem Löschen steht im Issue je Datei der Beschreibungen umgesetzter Issues, wo ihr Inhalt steht oder dass er entfällt. | ☑ | **gilt** | kein Test (Kommentar im Issue) | 15.11.2026 ok |
| #99/AK6 | `docs/spezifikation/` existiert nicht mehr. `CLAUDE.md` und `docs/ENTWICKLUNG.md` nennen den Ordner nicht mehr; der Satz zu `tools/github-issues/create.sh` in `CLAUDE.md` stimmt weiterhin. | ☑ | **gilt** | kein Test (Durchsicht) | 15.11.2026 ok (Satz zu `create.sh` sinngemäss, nicht wortgleich) |
| #99/AK7 | `make test` und `make ui-unit` sind grün; `tools/ui-smoke.sh` meldet keine kaputten Hilfeverweise. | ☑ | **gilt** | `make test`, `make ui-unit`, `tools/ui-smoke.sh` | 15.11.2026 ok (636 Rust, 18 UI-Unit grün; `#helpcheck` 0 Probleme; voller Rauchtest unter Last mit Zeitüberschreitungen, einzeln grün) |

### #103 Renditekriterium der 3-Topf-Strategie bei Simulationen unter 12 Monaten

[Issue #103](https://github.com/ingen63/VivaPlan/issues/103) · geschlossen · Umsetzung: cdbe449, e3a53ba

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #103/AK1 | Die Regel für Simulationen unter 12 Monaten ist entschieden und im Issue als Kommentar mit Begründung festgehalten. | ☑ | **gilt** (Entscheid «letzte 12 Monate mit Vorlauf», Kommentar vom 16.11.2026) | kein Test (Kommentar im Issue) | 16.11.2026 ok |
| #103/AK2 | Ein Test mit Start im Juli und bekannten Monatsrenditen belegt die gewählte Regel; der bisherige Test «seit Januar» ist ersetzt (angepasst im Kommentar vom 16.11.2026). | ☑ | **gilt** | [buckets_need.rs](../crates/engine/tests/buckets_need.rs) `issue_103_ak2_start_in_july_measures_the_last_twelve_months_with_the_pre_run`, [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_103_the_pre_run_supplies_the_months_before_the_start` | 16.11.2026 ok |
| #103/AK3 | `docs/ENTWICKLUNG.md` und die Hilfe zur 3-Topf-Strategie nennen dieselbe Regel. | ☑ | **gilt** | kein Test (Dateien geprüft: `docs/ENTWICKLUNG.md`, `hilfe/30-entnahme.md`) | 16.11.2026 ok |
| #103/AK4 | Der Geltungsbereich der Hochrechnung im Startjahr ist festgelegt, getestet und in `docs/ENTWICKLUNG.md` beschrieben. | ☑ | **gilt** | [buckets_need.rs](../crates/engine/tests/buckets_need.rs) `issue_99_ak4_a_pension_fund_withdrawal_recomputes_the_need_from_the_withdrawal_month` | 16.11.2026 ok |
| #103/AK5 | Ändert sich ein Ergebnis der Golden-Dateien, steht die Begründung im Issue. | ☑ | **gilt** | `golden::golden_masters` (nur 08 geändert, Begründung im Issue) | 16.11.2026 ok |

### #108 CSV-Export der Jahreswerte

[Issue #108](https://github.com/ingen63/VivaPlan/issues/108) · geschlossen · Umsetzung: aaafad7

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #108/AK1 | Knopf «Als CSV speichern…» in der Karte «Jahreswerte», Speichern-Dialog des Systems mit Vorschlag aus Planungsname und Lauf. | ☑ | **gilt** | `crates/app/src/tests.rs` «issue_108_ak1_…», [ui-csv.spec.js:39](../e2e/ui-csv.spec.js#L39), [ui-csv.spec.js:92](../e2e/ui-csv.spec.js#L92) | 02.12.2026 ok (Tests grün; installierte App nicht von Hand) |
| #108/AK2 | Eine Zeile je Kalenderjahr, alle Spalten der Tabelle und die fünf Steuerspalten, auch wenn sie ausgeblendet sind. | ☑ | **gilt** | [ui-csv.spec.js:39](../e2e/ui-csv.spec.js#L39) | 02.12.2026 ok (e2e grün) |
| #108/AK3 | Werte wie in der Tabelle gerundet; leere Zellen leer, «–» bleibt «–». | ☑ | **gilt** | [ui-csv.spec.js:39](../e2e/ui-csv.spec.js#L39) | 02.12.2026 ok (e2e vergleicht jede Zelle) |
| #108/AK4 | Semikolon, Dezimalpunkt, keine Tausendertrennzeichen, UTF-8 mit BOM; unvollständige Jahre in eigener Spalte. | ☑ | **gilt** | `crates/engine/tests/files.rs` «issue_108_ak4_…», [ui-csv.spec.js:39](../e2e/ui-csv.spec.js#L39) | 02.12.2026 ok (Tests grün) |
| #108/AK5 | Kopfzeilen mit Planung, Lauf, Sicht (mit Bezugsmonat) und Währung als Kommentarzeilen. | ☑ | **gilt** | [ui-csv.spec.js:39](../e2e/ui-csv.spec.js#L39) | 02.12.2026 ok (e2e grün) |
| #108/AK6 | Sicht «heutige Kaufkraft» schreibt reale, «nominal» nominale Werte; Test an derselben Planung. | ☑ | **gilt** | [ui-csv.spec.js:76](../e2e/ui-csv.spec.js#L76) | 02.12.2026 ok (e2e grün) |
| #108/AK7 | Abbrechen speichert nichts und zeigt keine Meldung; ein Schreibfehler zeigt eine Meldung mit Grund. | ☑ | **gilt** | `files.rs` «issue_108_ak7_…», `crates/app/src/tests.rs` «issue_108_ak7_…», [ui-csv.spec.js:104](../e2e/ui-csv.spec.js#L104) | 02.12.2026 ok (Tests grün) |
| #108/AK8 | Hilfe (Ergebnisse, Jahreswerte) und `docs/BESCHREIBUNG.md` beschreiben den Export. | ☑ | **gilt** | kein Test (Durchsicht; Hilfetests #173 grün) | 02.12.2026 ok |

### #111 Oberflächentests unabhängig von der Rechnerlast

[Issue #111](https://github.com/ingen63/VivaPlan/issues/111) · geschlossen · Umsetzung: a334c91, 200fc64

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #111/AK1 | Der Testzugang `#results/…` rechnet Bootstrap und Parametrisch mit 500 Pfaden und dem Zufallsstartwert 42; zwei Läufe mit derselben Adresse ergeben dieselben Kennzahlen. | ☑ | **gilt** | [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) «#111/AK1: …» | 16.11.2026 ok |
| #111/AK2 | Mit dem Testzugang `#nobench` misst die App die Rechenzeit nicht; Anzeige «Dauer wird geschätzt…», keine Rückfrage «Lange Berechnung». | ☑ | **gilt** | [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) «#111/AK2: …» (mit Gegenprobe) | 16.11.2026 ok |
| #111/AK3 | `open()` setzt `#nobench` standardmässig; nur Tests, die die echte Messung prüfen, schalten sie ein. | ☑ | **gilt** | kein Test (Durchsicht von `e2e/`) | 16.11.2026 ok |
| #111/AK4 | Kein Test wartet fest (`waitForTimeout`, `setTimeout` in der Seite); #57-Prüfungen mit `page.clock` und Zählung der Anfragen. | ☑ | **gilt** | [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) «#57/…», «#18: Cash-Reserve …» | 16.11.2026 ok (Nacharbeit 200fc64) |
| #111/AK5 | Ausser den Abbruchtests hat kein Test einen eigenen Timeout. | ☑ | **gilt** | kein Test (Durchsicht von `e2e/`) | 16.11.2026 ok |
| #111/AK6 | Tests, die auf bestimmte Ereignisse angewiesen sind, finden diese mit 500 Pfaden. | ☑ | **gilt** | ganzer Satz `e2e/` | 16.11.2026 ok (ohne Anpassung) |
| #111/AK7 | Die Oberflächentests laufen auf GitHub dreimal hintereinander grün. | ☑ | **gilt** | Läufe 43850404495, 43851543289, 43852527223 (beim Aufräumen der Runs am 16.11.2026 gelöscht, Ergebnis im Issue) | 16.11.2026 ok |
| #111/AK8 | `docs/TESTS.md` beschreibt die Regel; `#nobench` und `page.clock` mit Zweck. | ☑ | **gilt** | kein Test (Datei geprüft) | 16.11.2026 ok |

### #112 Klick ins Menü geht verloren, wenn gleichzeitig eine Vorschau eintrifft

[Issue #112](https://github.com/ingen63/VivaPlan/issues/112) · geschlossen · Umsetzung: 9383d82

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #112/AK1 | Das Menü wird beim Eintreffen einer Vorschau nicht neu aufgebaut; nachgeführt werden nur Markierung und Zahlen. | ☑ | **gilt** | [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) «#112/AK1, AK2: …» | 16.11.2026 ok |
| #112/AK2 | Ein Klick ins Menü mit Vorschau zwischen Drücken und Loslassen öffnet den Abschnitt. | ☑ | **gilt** | [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) «#112/AK1, AK2: …» (Gegenprobe mit altem Verhalten rot) | 16.11.2026 ok |
| #112/AK3 | Die Prüfliste wird nur neu aufgebaut, wenn sich ihre Meldungen ändern; ein Klick auf eine Meldung geht nicht verloren. | ☑ | **gilt** | [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) «#112/AK3: …» | 16.11.2026 ok |
| #112/AK4 | Zahlen am Menü und Markierung des aktiven Abschnitts stimmen weiterhin. | ☑ | **gilt** | [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) «#112/AK4: …», ganzer Satz `e2e/` | 16.11.2026 ok |

### #113 Anforderungsbezug erkennt Prüfungen, describe-Blöcke und Nummern mit Null

[Issue #113](https://github.com/ingen63/VivaPlan/issues/113) · geschlossen · Umsetzung: 3f6b3c7

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #113/AK1 | Kennzeichnungen werden unabhängig von führenden Nullen zugeordnet. | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) `test_issue_113_ak1_…` | 16.11.2026 ok (auch auf echten Daten: #8 findet seine Tests) |
| #113/AK2 | Ein Test mit `AKn` in einem `describe`-Block mit Issue-ID belegt das Kriterium n. | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) `test_issue_113_ak2_…` | 16.11.2026 ok |
| #113/AK3 | Ein in einer Prüfung als erfüllt festgehaltenes Kriterium zählt in der Spalte «geprüft». | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) `test_issue_113_ak3_…` (2 Tests) | 16.11.2026 ok (237 Kriterien «geprüft») |
| #113/AK4 | Spalten «mit Test», «geprüft», «nur manuell», «ohne»; Aufklappliste mit Art und Datum der Prüfung. | ☑ | **gilt** | kein Test (Seite aus `report.py` durchgesehen) | 16.11.2026 ok |
| #113/AK5 | Unittests in `tools/report/test_report.py` decken die drei Fälle ab. | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) (18 Tests grün) | 16.11.2026 ok |
| #113/AK6 | `docs/TESTS.md` beschreibt die Zuordnung. | ☑ | **gilt** | kein Test (Datei geprüft) | 16.11.2026 ok |

### #114 Bezugslinie (0 bzw. 100) in den Ergebnisgrafiken dicker zeichnen

[Issue #114](https://github.com/ingen63/VivaPlan/issues/114) · geschlossen · Umsetzung: 77a6423

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #114/AK1 | Nulllinie dicker in jeder Ergebnisgrafik mit 0 im Bereich, auch im Vergleich und in der Minigrafik. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#114/AK1, AK3, AK4: …» | 16.11.2026 ok |
| #114/AK2 | Aktien, Obligationen und Inflation: dicke Linie bei 100 (linear, logarithmisch), bei 0 % in «Änderung in %». | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#114/AK2: …» | 16.11.2026 ok |
| #114/AK3 | Ausserhalb des gezeigten Bereichs keine Bezugslinie. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#114/AK1, AK3, AK4: …» | 16.11.2026 ok |
| #114/AK4 | Bezugslinie hinter den Daten, hell und dunkel gut sichtbar. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#114/AK1, AK3, AK4: …» (Reihenfolge) | 16.11.2026 ok (hell und dunkel von Hand in der Vorschau) |
| #114/AK5 | Ein Oberflächentest prüft die dicke Linie. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «Bezugslinie in den Grafiken (#114)» | 16.11.2026 ok |

### #115 Vergleich der Ergebnisse an das Einzelergebnis angleichen

[Issue #115](https://github.com/ingen63/VivaPlan/issues/115) · geschlossen · Umsetzung: f036687, c48e278

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #115/AK1 | Umschalter Nominal / Heutige Kaufkraft für Kennzahlen, Grafiken und Jahreswerte, je Ergebnis mit seiner Inflation. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#115/AK1: …» | 16.11.2026 ok |
| #115/AK2 | Übersicht: Endvermögen nach Perzentil, Wahrscheinlichkeit, Alter bei Erschöpfung, Bandbreite je Ergebnis. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#115/AK2: …» | 16.11.2026 ok |
| #115/AK3 | Verläufe je Ergebnis überlagert (erweitert um «Lauf wählen», Kommentar zu c48e278). | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#115/AK3: …», «#115/AK3, AK4: Lauf wählen …» | 16.11.2026 ok |
| #115/AK4 | Jahreswerte mit einer Spalte je Ergebnis, gleich wie die Jahreswerte des Einzelergebnisses. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#115/AK4: …», «#115/AK3, AK4: Lauf wählen …» | 16.11.2026 ok |
| #115/AK5 | Sonderfälle: Start verschieden, fehlende Grössen mit Vermerk. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#115/AK5: …» | 16.11.2026 ok |
| #115/AK6 | Zoom und Registerkarten wie im Einzelergebnis. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#115/AK6: …» | 16.11.2026 ok |
| #115/AK7 | Hilfe «Ergebnisse vergleichen» nachgeführt; Oberflächentests für Umschalter, Grafiken und Jahreswerte. | ☑ | **gilt** | kein Test (Hilfe durchgesehen), Tests oben | 16.11.2026 ok |

### #116 Mutationslauf bringt den Mac zum Absturz (endlose Schleife füllt den Speicher)

[Issue #116](https://github.com/ingen63/VivaPlan/issues/116) · geschlossen · Umsetzung: 51395f5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #116/AK1 | Speichergrenze 1,5 GB in allen Testprogrammen von Engine, App und Kommandozeile. | ☑ | **gilt** | kein Test (Durchsicht der `#[global_allocator]`-Stellen) | 16.11.2026 ok |
| #116/AK2 | Grenze getestet: über der Grenze Fehler, normal gelingt, Zähler stimmt. | ☑ | **gilt** | [test_alloc.rs](../crates/engine/src/test_alloc.rs) «issue_116_ak2_allocations_above_the_limit_…», «issue_116_ak2_reserve_refuses_…» | 16.11.2026 ok |
| #116/AK3 | Schleife in `Parametric::path` prüft den Fortschritt; Mutanten an 288 und 299 enden sofort. | ☑ | **gilt** | kein Test (Mutanten von Hand eingesetzt) | 16.11.2026 ok (beide Mutanten: Fehler nach höchstens 5 s, kein Speicherwachstum) |
| #116/AK4 | Profil `mutants`: 4 Tests je Job, Mindestzeit 60 s. | ☑ | **gilt** | kein Test (Durchsicht der Konfiguration) | 16.11.2026 ok |
| #116/AK5 | Mutanten von `montecarlo.rs` laufen ohne Speicherwachstum durch. | ☑ | **gilt** | kein Test (Lauf mit `cargo mutants -f …`) | 16.11.2026 ok (im Issue abgehakt, nicht wiederholt) |
| #116/AK6 | `docs/TESTS.md` beschreibt Grenze und Einstellungen. | ☑ | **gilt** | kein Test (Durchsicht) | 16.11.2026 ok |

### #117 Issues nach GitHub-Konvention: Nummer statt eigener ID

[Issue #117](https://github.com/ingen63/VivaPlan/issues/117) · geschlossen · Umsetzung: 4bd1a25, 4c29de1, 2eccce0

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #117/AK1 | Kein Titel mit altem Präfix; genau ein Art-Label (`bug`, `enhancement`, `task`). | ☑ | **gilt** | kein Test (Abfrage mit `gh`) | 17.11.2026 ok |
| #117/AK2 | `docs/ISSUE-IDS.md` nennt jede alte ID mit Nummer, doppelte vermerkt. | ☑ | **gilt** | kein Test (Abgleich mit den Titeln vor der Umstellung) | 17.11.2026 ok |
| #117/AK3 | `git grep` findet alte IDs nur in `docs/ISSUE-IDS.md`. | ☑ | **gilt** | kein Test (`git grep`) | 17.11.2026 ok |
| #117/AK4 | Dateinamen ohne alte ID, `tools/github-issues/` entfernt. | ☑ | **gilt** | kein Test (Durchsicht) | 17.11.2026 ok |
| #117/AK5 | Bericht erkennt `#Nr/AKn`, `issue_Nr_akn_…` und `AKn` im `describe`; nicht weniger belegte Kriterien. | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) «test_issue_117_ak5_…» | 17.11.2026 ok (508 belegt vorher und nachher) |
| #117/AK6 | Dokumente und Vorlagen beschreiben die neue Konvention. | ☑ | **gilt** (Präzisierung 1: kein `Fixes`/`Closes`, Label `implemented`) | kein Test (Durchsicht) | 17.11.2026 ok |
| #117/AK7 | Labels migriert, Anzahl je Label gleich, englische Beschreibungen. | ☑ | **gilt** | kein Test (Abfrage mit `gh`) | 17.11.2026 ok (Abweichung: `task` 6 → 4, damit jedes Issue genau ein Art-Label hat) |
| #117/AK8 | Label `accepted` angelegt, `umgesetzt` gelöscht. | ☑ | **überholt** durch Präzisierung 1: `implemented` statt `accepted` | kein Test (Abfrage mit `gh`) | 17.11.2026 ok (`implemented` ersetzt `umgesetzt`) |
| #117/AK9 | Keine alten Labels mehr im Repo. | ☑ | **gilt** (Präzisierung 2: Labels in Backticks, `gefunden:`) | kein Test (`git grep`) | 17.11.2026 ok |
| #117/AK10 | `docs/ABNAHME.md` nach Nummer, Auswahl-Abfrage funktioniert. | ☑ | **gilt** | kein Test (Abfrage ausgeführt) | 17.11.2026 ok |
| #117/AK11 | Alle Tests grün, `cargo fmt` sauber, Golden-Dateien unverändert. | ☑ | **gilt** | alle Testsuiten | 17.11.2026 ok |

### #118 Vergleich: Kennzahlen nach Spalte sortieren (auf- und absteigend)

[Issue #118](https://github.com/ingen63/VivaPlan/issues/118) · geschlossen · Umsetzung: db2e666

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #118/AK1 | Klick auf den Spaltenkopf sortiert aufsteigend, zweiter Klick absteigend, andere Spalte wieder aufsteigend. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#118/AK1, AK2, AK3: …» | 16.11.2026 ok |
| #118/AK2 | Pfeil ▲/▼ in der sortierten Spalte, ↕ in den übrigen. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#118/AK1, AK2, AK3: …» | 16.11.2026 ok |
| #118/AK3 | Zahlen nach Wert, Daten nach Datum («keine» zuletzt), Texte alphabetisch. | ☑ | **gilt** | [util.test.js](../e2e/unit/util.test.js) «#118/AK3, AK4: …» | 16.11.2026 ok |
| #118/AK4 | Fehlende Werte in beiden Richtungen am Ende. | ☑ | **gilt** | [util.test.js](../e2e/unit/util.test.js) «#118/AK3, AK4: …» | 16.11.2026 ok |
| #118/AK5 | Ohne Klick Reihenfolge der Liste; Sortierung bleibt bei Registerkarte und Kaufkraft; Farben bleiben. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#118/AK5: …» | 16.11.2026 ok |
| #118/AK6 | Spaltenköpfe per Tastatur bedienbar, mit `aria-sort`. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#118/AK6: …» | 16.11.2026 ok |
| #118/AK7 | Hilfe beschreibt die Sortierung. | ☑ | **gilt** | kein Test (Hilfe durchgesehen) | 16.11.2026 ok |

### #119 Name eines Ergebnisses mit Abkürzung von Renditequelle und Strategie

[Issue #119](https://github.com/ingen63/VivaPlan/issues/119) · geschlossen · Umsetzung: a48c37e, 7628f6f (Nacharbeit AK4)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #119/AK1 | Name «Planung · Quelle · Strategie · Datum, Zeit», Zahl der Läufe in der Zeile darunter. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#119/AK1, AK2, AK3: …» | 16.11.2026 ok |
| #119/AK2 | Abkürzungen der Renditequelle, bei Szenarien «Szenarien». | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#119/AK1, AK2, AK3: …» | 16.11.2026 ok |
| #119/AK3 | Abkürzungen der Strategie. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#119/AK1, AK2, AK3: …», «#119/AK4: …» | 16.11.2026 ok |
| #119/AK4 | Abkürzungen an einer Stelle, zusammen mit `SOURCES` bzw. `STRATS`; Test auf Vollständigkeit. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#119/AK4: …» | 16.11.2026 ok (nach Nacharbeit 7628f6f; vorher teilweise: bei `sourceName` statt bei `SOURCES`/`STRATS`) |
| #119/AK5 | Gespeicherte Ergebnisse behalten ihren Namen. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#119/AK5: …» | 16.11.2026 ok |
| #119/AK6 | Hilfe nennt Aufbau und Abkürzungen. | ☑ | **gilt** | kein Test (Hilfe durchgesehen) | 16.11.2026 ok |

### #120 Vergleich auf 10 Ergebnisse erweitern und begrenzen

[Issue #120](https://github.com/ingen63/VivaPlan/issues/120) · geschlossen · Umsetzung: 2f6e114

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #120/AK1 | «Vergleichen» aktiv bei 2 bis 10, sonst gesperrt; Tooltip nennt die Grenze. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#120/AK1, AK2: …» | 16.11.2026 ok |
| #120/AK2 | Ab dem 11. markierten Ergebnis Hinweis; Markieren und Löschen bleiben möglich. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#120/AK1, AK2: …» | 16.11.2026 ok |
| #120/AK3 | Zehn unterscheidbare Farben, hell und dunkel, überall gleich. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#120/AK3: …» (light, dark) | 16.11.2026 ok (Bildschirmfotos hell und dunkel) |
| #120/AK4 | Mit 10 Ergebnissen lesbar: Tabellen und Balken scrollen waagrecht. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#120/AK4: …» | 16.11.2026 ok (Bildschirmfoto) |
| #120/AK5 | Ein Oberflächentest vergleicht 10 Ergebnisse. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «Vergleich mit bis zu 10 Ergebnissen (#120)» | 16.11.2026 ok |
| #120/AK6 | Hilfe nennt die Grenze von 10. | ☑ | **gilt** | kein Test (Hilfe durchgesehen) | 16.11.2026 ok |

### #121 Wahrscheinlichkeit, dass das Geld reicht: Achse 80–100 %, umschaltbar auf 0–100 %

[Issue #121](https://github.com/ingen63/VivaPlan/issues/121) · geschlossen · Umsetzung: 9b24b38

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #121/AK1 | Standard 80–100 % im Einzelergebnis und im Vergleich. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#121/AK1, AK2: …» | 16.11.2026 ok |
| #121/AK2 | Schalter 80–100 % / 0–100 % gilt für beide Ansichten und bleibt. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#121/AK1, AK2: …» | 16.11.2026 ok |
| #121/AK3 | Unter 80 % abgeschnitten, Hinweis mit Verweis auf 0–100 %. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#121/AK3, AK4: …», «#121/AK3: im Vergleich …» | 16.11.2026 ok |
| #121/AK4 | Tooltip zeigt den echten Wert. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#121/AK3, AK4: …» | 16.11.2026 ok |
| #121/AK5 | Hilfe beschreibt den Schalter. | ☑ | **gilt** | kein Test (Hilfe durchgesehen) | 16.11.2026 ok |

### #122 Vergleich: Aktien, Obligationen und Inflation linear, logarithmisch oder in %

[Issue #122](https://github.com/ingen63/VivaPlan/issues/122) · geschlossen · Umsetzung: 773898d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #122/AK1 | Dieselben Schalter wie im Einzelergebnis. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#122/AK1, AK3: …» | 16.11.2026 ok |
| #122/AK2 | Änderung in % je Ergebnis wie im Einzelergebnis; Bezugslinie bei 0 bzw. 100. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#122/AK2, AK5, AK6: …» | 16.11.2026 ok |
| #122/AK3 | Logarithmische Achse wie im Einzelergebnis. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#122/AK1, AK3: …» | 16.11.2026 ok |
| #122/AK4 | Wahl gilt im Einzelergebnis und im Vergleich gemeinsam. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#122/AK4: …» | 16.11.2026 ok |
| #122/AK5 | Tooltip je Ergebnis; Kennzeichnung der Linien bleibt. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#122/AK2, AK5, AK6: …» | 16.11.2026 ok (Linienarten im Bildschirmfoto) |
| #122/AK6 | Heutige Kaufkraft gilt in allen Darstellungen. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#122/AK2, AK5, AK6: …» | 16.11.2026 ok |
| #122/AK7 | Hilfe nachgeführt. | ☑ | **gilt** | kein Test (Hilfe durchgesehen) | 16.11.2026 ok |

### #123 Vergleich: Unterschiede in der Planung mit Bezeichnungen statt internen Feldnamen

[Issue #123](https://github.com/ingen63/VivaPlan/issues/123) · geschlossen · Umsetzung: 31c1d0f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #123/AK1 | Bezeichnung wie im Editor mit Abschnitt, keine internen Feldnamen. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#123/AK1, AK2, AK3: …» | 16.11.2026 ok (Bildschirmfoto) |
| #123/AK2 | Werte wie im Editor (Prozente, Beträge, Auswahltext, zeitabhängige Werte lesbar). | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#123/AK1, AK2, AK3: …», «#123/AK2, AK4: …» | 16.11.2026 ok |
| #123/AK3 | Gruppiert und sortiert nach den Abschnitten des Editors. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#123/AK1, AK2, AK3: …» | 16.11.2026 ok |
| #123/AK4 | Listen mit Namen statt Index. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#123/AK2, AK4: …» | 16.11.2026 ok |
| #123/AK5 | Felder ohne Bezeichnung erscheinen nicht; Test über alle Felder einer Beispielplanung. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#123/AK5: …» | 16.11.2026 ok |
| #123/AK6 | Hilfe nachgeführt. | ☑ | **gilt** | kein Test (Hilfe durchgesehen) | 16.11.2026 ok |

### #124 Nicht erkannte Mutanten aus dem vollen Mutationslauf

[Issue #124](https://github.com/ingen63/VivaPlan/issues/124) · geschlossen · Umsetzung: 181eed4

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #124/AK1 | 3a-Konto der zweiten Person (`account_of`, `try_buy`). | ☑ | **gilt** | [pillar3a.rs](../crates/engine/tests/pillar3a.rs) «issue_124_ak1_indirect_amortization_goes_to_the_second_person» | 17.11.2026 ok |
| #124/AK2 | 3a-Einzahlungen im Ruhestand. | ☑ | **gilt** | [pillar3a.rs](../crates/engine/tests/pillar3a.rs) «issue_124_ak2_…» | 17.11.2026 ok |
| #124/AK3 | Hypothek: Einmalzahlung, Zinsen, `after_sales`, Amortisation beim AHV-Bezug. | ☑ | **gilt** | [simulation.rs](../crates/engine/tests/simulation.rs), [pillar3a.rs](../crates/engine/tests/pillar3a.rs) «issue_124_ak3_…» | 17.11.2026 ok |
| #124/AK4 | `progress::cancel` bricht eine Berechnung ab. | ☑ | **gilt** | [cancel.rs](../crates/engine/tests/cancel.rs) «issue_124_ak4_cancel_stops_every_running_job» | 17.11.2026 ok |
| #124/AK5 | Kalibrierung: `corr`, `fit_moments`, `joint`. | ☑ | **gilt** | [calibrate.rs](../crates/engine/src/calibrate.rs) «issue_124_ak5_…»; `corr` begründet ausgeschlossen (gleichwertig) | 17.11.2026 ok (Abweichung begründet) |
| #124/AK6 | Import alter Dateien: Standardalter 3a (`upgrade.rs`). | ☑ | **gilt** | [upgrade.rs](../crates/engine/src/upgrade.rs) «issue_124_ak6_…»; unerreichbarer Zweig begründet ausgeschlossen | 17.11.2026 ok (Abweichung begründet) |
| #124/AK7 | Prüfung der Planung: Warnungen 3a, `PayoutAt::is_date`. | ☑ | **gilt** | [validate/tests.rs](../crates/engine/src/validate/tests.rs) «issue_124_ak7_…» | 17.11.2026 ok |
| #124/AK8 | Übrige Mutanten getötet oder begründet ausgeschlossen. | ☑ | **gilt** | `issue_124_ak8_…`, `.cargo/mutants.toml`, `docs/TESTS.md` | 17.11.2026 ok |
| #124/AK9 | Voller Lauf ohne unbegründete nicht erkannte Mutanten. | ☑ | **gilt** | kein Test (voller Lauf vom 16.11.2026: 0 nicht erkannt) | 17.11.2026 ok (Lauf nicht wiederholt) |

### #125 Kopfzeile des Ergebnisses mit dem Namen der Berechnung vor der Anzahl Läufe

[Issue #125](https://github.com/ingen63/VivaPlan/issues/125) · geschlossen · Umsetzung: e37f43c

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #125/AK1 | Mehrere Läufe: «<Name> · <Anzahl> Läufe», Name des gespeicherten Ergebnisses. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#125/AK1, AK3: …» | 16.11.2026 ok |
| #125/AK2 | Einzellauf: Name vorne, danach «Einzellauf · …». | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#125/AK2: …» | 16.11.2026 ok |
| #125/AK3 | Gilt für frisch berechnete und aus der Liste geöffnete Ergebnisse. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#125/AK1, AK3: …», «#125/AK3, AK4: …» | 16.11.2026 ok |
| #125/AK4 | Nach dem Umbenennen zeigt die Kopfzeile den neuen Namen. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#125/AK3, AK4: …» | 16.11.2026 ok |
| #125/AK5 | Langer Name gekürzt, Anzahl sichtbar, voller Name im Tooltip. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#125/AK5: …» | 16.11.2026 ok |
| #125/AK6 | Ohne gespeicherten Namen bleibt die Kopfzeile wie heute. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#125/AK6: …» | 16.11.2026 ok |
| #125/AK7 | Oberflächentest für frisches und geöffnetes Ergebnis; Hilfe nachgeführt. | ☑ | **gilt** | Tests oben; Hilfe `@r-overview` durchgesehen | 16.11.2026 ok |

### #126 Vergleich: Endvermögen nach Perzentil in heutiger Kaufkraft zeigt nur sechs Perzentile

[Issue #126](https://github.com/ingen63/VivaPlan/issues/126) · geschlossen · Umsetzung: 23d9807

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #126/AK1 | Der Rechenkern liefert zu jedem Perzentil den realen Endwert (`endTotalReal`), Rust-Test gegen den Lauf des Perzentils. | ☑ | **gilt** | [simulation.rs](../crates/engine/tests/simulation.rs) «issue_126_ak1_…» | 17.11.2026 ok (Test vergleicht die sechs Perzentile mit Detaillauf; die übrigen haben den Wert, entstehen im Code aber im selben Ausdruck) |
| #126/AK2 | Karte «Endvermögen nach Perzentil» zeigt in heutiger Kaufkraft für jedes Perzentil einen Wert. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#126/AK2, #126/AK3, #129/AK2: …» | 17.11.2026 ok |
| #126/AK3 | Die Karte trägt in heutiger Kaufkraft den Hinweis der Karte «Kennzahlen». | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#126/AK2, #126/AK3, #129/AK2: …» | 17.11.2026 ok |
| #126/AK4 | Perzentil-Zeilen der Kennzahlen-Karte unverändert. | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs); #115/#118/93 in [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) | 17.11.2026 ok (Golden-Dateien nur Zeilen hinzugefügt: 120, keine entfernt) |
| #126/AK5 | Hilfe und Doku nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht `hilfe/50-ergebnisse.md`) | 17.11.2026 ok |

### #128 Vergleich: fehlende Perzentile älterer Ergebnisse ohne Vermerk, Hilfe zur Perzentil-Tabelle zu allgemein

[Issue #128](https://github.com/ingen63/VivaPlan/issues/128) · geschlossen · Umsetzung: 8c3b4de

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #128/AK1 | Vermerk im Vergleich für ältere Ergebnisse ohne reale Werte je Perzentil; Detailläufe weiter mit Wert. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#128/AK1, #128/AK2: …» | 17.11.2026 ok |
| #128/AK2 | Oberflächentest mit Ergebnis ohne reale Werte je Perzentil: Vermerk und Rückfall. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#128/AK1, #128/AK2: …» | 17.11.2026 ok |
| #128/AK3 | Hilfe beschreibt die reale Perzentil-Tabelle nur im Thema «Vergleich». | ☑ | **gilt** | kein Test (Durchsicht `hilfe/50-ergebnisse.md`) | 17.11.2026 ok |
| #128/AK4 | Hinweistext in `app.js` einmal definiert. | ☑ | **gilt** | kein Test (Durchsicht `REAL_PCT_HINT`) | 17.11.2026 ok |

### #129 Tests zum realen Endvermögen je Perzentil schärfen

[Issue #129](https://github.com/ingen63/VivaPlan/issues/129) · geschlossen · Umsetzung: c9ea087, a140f88

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #129/AK1 | e2e-Test zu #126 im Bericht #126/AK2 und #126/AK3 zugeordnet. | ☑ | **gilt** | kein Test (`report.test_marks`) | 17.11.2026 ok |
| #129/AK2 | e2e-Test prüft jede Ergebnisspalte, ein Laden der Ergebnisse. | ☑ | **gilt** | [ui-vergleich.spec.js](../e2e/ui-vergleich.spec.js) «#126/AK2, #126/AK3, #129/AK2: …» | 17.11.2026 ok |
| #129/AK3 | Rust-Test prüft alle Perzentile gegen ihren Lauf. | ☑ | **gilt** | [simulation.rs](../crates/engine/tests/simulation.rs) «issue_126_ak1_…» | 17.11.2026 ok |
| #129/AK4 | Endlichkeitsprüfungen umfassen `end_total_real`. | ☑ | **gilt** | [robustness.rs](../crates/engine/tests/robustness.rs), [qa_matrix.rs](../crates/engine/tests/qa_matrix.rs) «stress_couple_four_properties_100_years», Fuzz-Ziel `run_plan` | 17.11.2026 ok (Stresstest mit `QA_PATHS=2000`; mit 50'000 Pfaden Abbruch an der Speichergrenze #116, unabhängig) |

### #130 Szenarien ohne reales Endvermögen je Perzentil

[Issue #130](https://github.com/ingen63/VivaPlan/issues/130) · geschlossen · Umsetzung: df40918

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #130/AK1 | Szenario-Perzentile ohne `endTotalReal`, Zusammenfassung mit. | ☑ | **gilt** | [simulation.rs](../crates/engine/tests/simulation.rs) «issue_130_ak1_…» | 17.11.2026 ok |
| #130/AK2 | Szenarientabelle, Optimum und Vergleich zeigen dieselben Werte. | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs); alle Oberflächentests | 17.11.2026 ok (Golden 09: nur 90 Zeilen `endTotalReal` entfernt) |

### #131 Abzüge vom Einkommen mit Vorschlag des Kantons

[Issue #131](https://github.com/ingen63/VivaPlan/issues/131) · geschlossen · Umsetzung: 023a9dc

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #131/AK1 | Die Einzahlung in die Säule 3a eines Jahres wird vom steuerbaren Einkommen abgezogen, höchstens bis zum … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak1_…` (3 Tests), `sim::tests_deductions::issue_131_ak1_…` | 23.11.2026 ok (Test grün, 93 000 von Hand) |
| #131/AK2 | Der Abzug der Säule 3a ist abschaltbar. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak2_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK1, AK2» (#131) | 23.11.2026 ok (Test grün) |
| #131/AK3 | Im Abschnitt Steuern gibt es das Feld «Abzüge vom Einkommen», zeitabhängig wie das Erwerbseinkommen. … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak3_…`, `sim::tests_deductions::issue_131_ak3_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK3» (#131) | 23.11.2026 ok (Test grün) |
| #131/AK4 | Jede Zeile ist entweder «Vorschlag des Kantons» (Standard im Modus «Wohnort», Regeln aus #63) oder … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK4, AK5» (#131) | 23.11.2026 ok (Test grün) |
| #131/AK5 | Beim Vorschlag zeigt die Oberfläche den Betrag für das erste Jahr der Zeile und seine Bestandteile … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak5_…`, `taxdata::tests::issue_131_ak5_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK4, AK5» (#131) | 23.11.2026 ok (ZH 5 900 von Hand, ⚠ bei BL) |
| #131/AK6 | Ein eigener Wert ist ein Betrag pro Jahr in Preisen des Simulationsstarts (wächst mit «Tarife mit der … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak6_…` (2 Tests); [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK6, AK7» (#131) | 23.11.2026 ok (40 000 → 80 000) |
| #131/AK7 | Eine Eingabehilfe rechnet den eigenen Wert aus «Einkommen» und «steuerbares Einkommen laut Veranlagung» … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK6, AK7» (#131) | 23.11.2026 ok (Test grün) |
| #131/AK8 | Ein eigener Wert bleibt, wenn Kanton, Gemeinde oder Zivilstand ändern; ein Vorschlag rechnet sich neu. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak8_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK8, AK9» (#131) | 23.11.2026 ok (Test grün) |
| #131/AK9 | Die Oberfläche erklärt beim eigenen Wert: Einkommen ist netto (nach AHV- und PK-Beiträgen, wie der … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK8, AK9» (#131) | 23.11.2026 ok (Test grün) |
| #131/AK10 | Hypothekarzinsen werden nicht automatisch abgezogen. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak10_…` | 23.11.2026 ok (Test grün) |
| #131/AK11 | Im Modus «Eigene Tabellen» gibt es keinen Vorschlag; Standard ist ein eigener Wert von 0. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak11_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK11, AK13» (#131) | 23.11.2026 ok (Test grün) |
| #131/AK12 | Das steuerbare Einkommen wird nicht negativ. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak12_…` | 23.11.2026 ok (Test grün) |
| #131/AK13 | Bestehende Planungen öffnen unverändert und rechnen mit denselben Abzügen wie vorher (keine neuen Abzüge … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak13_…`; [golden.rs](../crates/engine/tests/golden.rs); e2e «AK11, AK13» (#131) | 23.11.2026 ok (Golden unverändert, 972 Tests grün) |
| #131/AK14 | Ungültige Werte (negativer Betrag oder Prozentsatz, Prozentsatz über 100 %) meldet die Prüfung als Fehler … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak14_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK14» (#131) | 23.11.2026 ok (Test grün) |
| #131/AK15 | Die Simulation zeigt in der Steuerzerlegung das Einkommen, die Abzüge mit Herkunft («Vorschlag des … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_131_ak15_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK15» (#131) | 23.11.2026 ok (Jahreswerte mit Steuerspalten) |
| #131/AK16 | Ein Test je Abzugsart belegt die Beispiele mit Handwert. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) AK1, AK3, AK5, AK6 | 23.11.2026 ok (3a, eigener Wert, Vorschlag, Zeilen) |
| #131/AK17 | Hilfe, `BESCHREIBUNG.md`, Spezifikation und Pflichteingaben sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok: Hilfe 10-editor in vier Sprachen (Thema f-tax-deductions), BESCHREIBUNG.md, ENTWICKLUNG.md, Pflichteingaben.md |

### #132 Monte Carlo parametrisch rechnet schneller

[Issue #132](https://github.com/ingen63/VivaPlan/issues/132) · offen (`implemented`) · Umsetzung: 2f0d36a

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #132/AK1 | Referenzlauf: Musterplanung, Quelle «Monte Carlo parametrisch», 50'000 Pfade, Release-Build, Apple M1 Pro. Die Rechenzeit ist höchstens … | ☑ | **gilt** (Anforderung am 18.11.2026 von GPU auf Tempo umformuliert, Kommentar im Issue) | kein Test (Messung alt gegen neu, `batch::run_paths`) | 18.11.2026 ok (unter Last 2'954–2'997 gegen 1'445–1'511 ms, Verhältnis 0,50; ohne Last 0,46) |
| #132/AK2 | Die Ergebnisse sind auf macOS, Windows und Linux gleich: Die Golden-Tests laufen auf allen drei Plattformen mit der heutigen Toleranz … | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs) | 17.12.2026 ok (Nachtlauf 50011549520: `golden_masters` grün auf Linux, Windows, macOS) |
| #132/AK3 | Gleiche Einstellungen und gleicher Zufallsstartwert ergeben weiterhin dieselben Ergebnisse, und die Detailansicht eines Perzentils zeigt … | ☑ | **gilt** | [rerun_paths.rs](../crates/engine/tests/rerun_paths.rs) «issue_132_ak3_…» | 18.11.2026 ok |
| #132/AK4 | Die Verteilung der Renditen bleibt die des Modells (Mittelwert, Streuung, Fettschwänze `df`, Sprünge `jumpLambda`, `jumpMu`, `jumpSigma`); … | ☑ | **gilt** | [montecarlo.rs](../crates/engine/src/montecarlo.rs) «issue_132_ak4_…» (3 Tests) | 18.11.2026 ok |
| #132/AK5 | Die übrigen Quellen (fix, historisch, alle Startzeitpunkte, Monte Carlo historisch) werden nicht langsamer (Messung im Issue). | ☑ | **gilt** | kein Test (Messung alt gegen neu) | 18.11.2026 ok (Ergebnisse bitgleich; Bootstrap +1 % im Rauschen) |
| #132/AK6 | Die Golden-Dateien (`crates/engine/tests/golden/`) ändern sich nicht, oder die Änderung wird im Issue begründet. | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs) | 18.11.2026 ok (nur `08-parametrisch.json`, begründet im Issue) |
| #132/AK7 | Ändern sich die Zufallspfade, zeigt die App beim Öffnen einer älteren Planung mit «Monte Carlo parametrisch» einen Hinweis, dass sich das … | ☑ | **gilt** | [parametric_fit.rs](../crates/engine/tests/parametric_fit.rs) «issue_132_ak7_…», [ui-abnahme.spec.js](../e2e/ui-abnahme.spec.js) «AK7: …» | 18.11.2026 ok |
| #132/AK8 | Keine Netzwerkzugriffe und keine Abhängigkeit von Grafiktreibern; `docs/ENTWICKLUNG.md` (Abschnitt Monte Carlo) beschreibt das Verfahren. | ☑ | **gilt** | kein Test (Durchsicht `Cargo.toml`, `docs/ENTWICKLUNG.md`) | 18.11.2026 ok |

### #133 Geldfluss-Erhaltung über alle Bestandteile prüfen

[Issue #133](https://github.com/ingen63/VivaPlan/issues/133) · geschlossen · Umsetzung: b5640b1

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #133/AK1 | Der Monatsdatensatz (oder ein Testmodus des Rechenkerns) weist alle Geldflüsse und Bewertungsänderungen eines Monats einzeln aus: … | ☑ | **gilt** (Entscheid vom 18.11.2026: Umbuchungen und zusammengefasste Positionen angenommen) | kein Test (Durchsicht `sim::Ledger`) | 18.11.2026 ok (Entscheid des Anwenders) |
| #133/AK2 | Ein Eigenschaftstest (proptest) prüft für zufällige Planungen mit Immobilien, Hypotheken, PK, 3a, Renditen ungleich 0 und allen … | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs), [proptest_plans.rs](../crates/engine/tests/proptest_plans.rs), [qa_matrix.rs](../crates/engine/tests/qa_matrix.rs) | 18.11.2026 ok |
| #133/AK3 | Beispiel: Ein absichtlich doppelt gebuchter Verkaufserlös (Mutant in `sell`) lässt den Test fehlschlagen. | ☑ | **gilt** | Gegenprobe von Hand (Arbeitskopie, `sell` doppelt) | 18.11.2026 ok |
| #133/AK4 | Die Golden-Dateien bleiben unverändert; | ☑ | **gilt** | kein Test (Git-Verlauf Golden) | 18.11.2026 ok |
| #133/AK5 | `docs/TESTS.md` und `docs/QA.md` (Offene Punkte 1) sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |

### #134 Steuer nie negativ und monoton

[Issue #134](https://github.com/ingen63/VivaPlan/issues/134) · geschlossen · Umsetzung: edc1f0c

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #134/AK1 | Eigenschaftstest: Für beliebige Tabellen mit nicht fallender Steuer gilt `tax::tax(t, a + d, m) >= tax::tax(t, a, m) >= 0` für alle a, d … | ☑ | **gilt** | [proptest_tax.rs](../crates/engine/tests/proptest_tax.rs) | 18.11.2026 ok |
| #134/AK2 | Eigenschaftstest: `property_gain_tax_held` ist für jeden Gewinn, jede Besitzdauer (auch unbekannt) und beide Modelle (Zürich, Aargau) ≥ 0. | ☑ | **gilt** | [proptest_tax.rs](../crates/engine/tests/proptest_tax.rs) | 18.11.2026 ok |
| #134/AK3 | Beispiel: Kapitaltabelle [[0, 0.08], [1'000'000, 0.02]], zwei Kapitalbezüge im selben Jahr (200'000 und 300'000): Die Steuer auf keinem … | ☑ | **gilt** (Beispiel per Kommentar vom 17.11.2026 korrigiert: [[0, 0.10], [300'000, 0.01]]) | [household.rs](../crates/engine/tests/household.rs) | 18.11.2026 ok |
| #134/AK4 | Die Prüfung meldet eine Einkommens-, Vermögens- oder Kapitaltabelle, bei der die Steuer zwischen zwei Stufen fällt, mit Feldbezug; | ☑ | **gilt** (Präzisierung: Warnung, kein Fehler) | [proptest_tax.rs](../crates/engine/tests/proptest_tax.rs), [validate_extra.rs](../crates/engine/tests/validate_extra.rs) | 18.11.2026 ok |
| #134/AK5 | Hilfe (`crates/app/ui/hilfe/10-editor.md`, Steuern) nennt die neue Meldung. | ☑ | **gilt** | kein Test (Durchsicht `hilfe/10-editor.md`) | 18.11.2026 ok |

### #135 Absturz bei leerem Batch-Ergebnis nach frühem Abbruch

[Issue #135](https://github.com/ingen63/VivaPlan/issues/135) · geschlossen · Umsetzung: b5a03dc

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #135/AK1 | `summarize` und `Bands::from_columns` liefern mit 0 Läufen ein Ergebnis ohne Panik; | ☑ | **gilt** | [batch.rs](../crates/engine/src/batch.rs) | 18.11.2026 ok |
| #135/AK2 | Ein Test bricht eine Simulation ab, bevor der erste Block rechnet (`cancel_job` vor `run_as`), und erhält die Meldung «abgebrochen» ohne … | ☑ | **gilt** | [cancel.rs](../crates/engine/tests/cancel.rs) | 18.11.2026 ok |
| #135/AK3 | Dasselbe gilt für Szenarien und Optimierung (Test oder begründet im Issue). | ☑ | **gilt** | kein Test (Durchsicht `api.rs`, `optimize.rs`) | 18.11.2026 ok |

### #136 Planung atomar speichern

[Issue #136](https://github.com/ingen63/VivaPlan/issues/136) · geschlossen · Umsetzung: 9153c90

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #136/AK1 | Die Planung wird zuerst in eine temporäre Datei im selben Ordner geschrieben und auf den Datenträger gebracht; | ☑ | **gilt** | [files.rs](../crates/engine/tests/files.rs) | 18.11.2026 ok |
| #136/AK2 | Test: Schlägt das Schreiben fehl (z. | ☑ | **gilt** | [files.rs](../crates/engine/tests/files.rs) | 18.11.2026 ok |
| #136/AK3 | Test: Nach einem Fehler bleibt keine temporäre Datei im Ordner zurück. | ☑ | **gilt** | [files.rs](../crates/engine/tests/files.rs) | 18.11.2026 ok |
| #136/AK4 | In der Desktop-App erscheint bei einem Fehler beim Speichern eine Meldung, und die Planung gilt weiter als ungespeichert (Test in … | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs), [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) | 18.11.2026 ok |
| #136/AK5 | Gilt auch für «Speichern unter» und für die Kommandozeile, soweit sie Planungen schreibt. | ☑ | **gilt** | kein Test (Durchsicht `crates/cli/src/main.rs`) | 18.11.2026 ok |

### #137 Fuzzing und Eigenschaftstests für Upgrade und Altimport

[Issue #137](https://github.com/ingen63/VivaPlan/issues/137) · geschlossen · Umsetzung: 0701f24

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #137/AK1 | Neues Fuzz-Ziel `upgrade_plan`: beliebiges JSON → `api::upgrade_plan` → `api::validate`; | ☑ | **gilt** | Fuzz-Ziel `upgrade_plan` (Build) | 18.11.2026 ok |
| #137/AK2 | Neues Fuzz-Ziel `import_legacy`: beliebiger Text → `api::import_legacy`; | ☑ | **gilt** | Fuzz-Ziel `import_legacy` (Build) | 18.11.2026 ok |
| #137/AK3 | Beide Ziele laufen im nächtlichen Fuzz-Job von `test-quality.yml` mit; | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`) | 18.11.2026 ok (Schleife über `cargo fuzz list`; neue Ziele laufen ab der nächsten Nacht) |
| #137/AK4 | proptest: Für zufällige Planungen gilt `upgrade_plan(upgrade_plan(x).plan)` ergibt dieselbe Planung und keine Hinweise. | ☑ | **gilt** | [proptest_upgrade.rs](../crates/engine/tests/proptest_upgrade.rs) | 18.11.2026 ok |
| #137/AK5 | Test: Die Beispielplanung und jede Golden-Planung ergeben beim Nachführen keine Hinweise und keine Änderung. | ☑ | **gilt** | [proptest_upgrade.rs](../crates/engine/tests/proptest_upgrade.rs) | 18.11.2026 ok (Abweichung begründet: Golden-Planungen erst ab dem zweiten Nachführen ohne Änderung) |
| #137/AK6 | `docs/TESTS.md` (Abschnitt «Fuzzing» und Schicht 5f) ist nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |

### #138 Grundstückgewinnsteuer-Vorlagen gegen amtliche Beispiele prüfen

[Issue #138](https://github.com/ingen63/VivaPlan/issues/138) · geschlossen · Umsetzung: feb956c

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #138/AK1 | Die Werte jeder Vorlage sind an einer einzigen Stelle definiert; | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) | 18.11.2026 ok |
| #138/AK2 | Je Vorlage gibt es mindestens drei Referenzfälle mit verschiedenen Besitzdauern, gerechnet mit `tax::property_gain_tax_held`. | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) | 18.11.2026 ok |
| #138/AK3 | Beispiel Zürich: Gewinn 100'000 CHF, 10 volle Jahre Besitz, Steuerfuss-Option aus → Stufensteuer 29'400, Abzug 20 % → 23'520.00 CHF. | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) | 18.11.2026 ok (Abweichung begründet: kein amtlicher Rechner, gegen amtlichen Tarif nachgerechnet) |
| #138/AK4 | Zürich: Fälle für den Zuschlag (unter 1 Jahr: +50 %, unter 2 Jahren: +25 %), die Freigrenze (Gewinn 4'999 → 0) und den höchsten Abzug … | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_138_ak3_zurich_…» | 18.11.2026 ok |
| #138/AK5 | Aargau: Fälle für 0, 10, 11 und 25 volle Jahre (40 %, 20 %, 19 %, 5 %). | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) | 18.11.2026 ok |
| #138/AK6 | Ein Test prüft, dass die Vorlage, wie sie die Oberfläche übernimmt, dieselben Beträge ergibt (Parität Oberfläche ↔ Rechenkern). | ☑ | **gilt** | [ui-gespeichert.spec.js](../e2e/ui-gespeichert.spec.js) | 18.11.2026 ok |

### #139 Speichergrenze bei Monte Carlo

[Issue #139](https://github.com/ingen63/VivaPlan/issues/139) · geschlossen · Umsetzung: 4128e09

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #139/AK1 | Die Prüfung meldet einen Fehler, wenn Pfade × Monate eine Grenze überschreitet. | ☑ | **gilt** | [validate_extra.rs](../crates/engine/tests/validate_extra.rs) | 18.11.2026 ok |
| #139/AK2 | Beispiel: 1'000'000 Pfade, Planungsdauer 100 Jahre → Fehler mit Feldbezug auf die Anzahl Pfade und einem Vorschlag für die höchste … | ☑ | **gilt** | [validate_extra.rs](../crates/engine/tests/validate_extra.rs) | 18.11.2026 ok |
| #139/AK3 | Beispiel: 50'000 Pfade, Planungsdauer 30 Jahre → kein Fehler (heute übliche Rechnung). | ☑ | **gilt** | [validate_extra.rs](../crates/engine/tests/validate_extra.rs) | 18.11.2026 ok |
| #139/AK4 | Ein Test misst den höchsten Speicherverbrauch (über `engine::test_alloc`) einer Rechnung genau an der Grenze, und dieser bleibt unter … | ☑ | **gilt** | [qa_matrix.rs](../crates/engine/tests/qa_matrix.rs) | 18.11.2026 ok |
| #139/AK5 | Der Stresstest `stress_couple_four_properties_100_years` läuft wieder grün (mit einer Pfadzahl unter der Grenze) oder ist begründet … | ☑ | **gilt** | [qa_matrix.rs](../crates/engine/tests/qa_matrix.rs) «stress_couple_four_properties_100_years» | 18.11.2026 ok |
| #139/AK6 | Die Hilfe (Abschnitt Monte Carlo) nennt die Grenze. | ☑ | **gilt** | kein Test (Durchsicht `hilfe/20-renditen.md`) | 18.11.2026 ok |

### #140 Zahleneingabe mit Punkt als Tausendertrennzeichen wird still um den Faktor 1000 falsch übernommen

[Issue #140](https://github.com/ingen63/VivaPlan/issues/140) · geschlossen · Umsetzung: 0c4d328

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #140/AK1 | In Feldern mit einem Betrag in Währung wird eine Eingabe mit Punkt und genau drei folgenden Ziffern («1.234», «12.500», «1.234.567») … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) | 18.11.2026 ok |
| #140/AK2 | «0x10», «1e5» und «Infinity» werden in allen Zahlenfeldern abgelehnt. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) | 18.11.2026 ok |
| #140/AK3 | Unverändert gültig sind «1'234.50», «1’234,5», «12,5», «1 234», «-3» und in Prozent- und Jahresfeldern «1.25». | ☑ | **gilt** | [util.test.js](../e2e/unit/util.test.js) «#140/AK3» | 18.11.2026 ok |
| #140/AK4 | Unit-Tests in `e2e/unit/util.test.js` decken alle Beispiele dieser Liste ab; | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) | 18.11.2026 ok |
| #140/AK5 | Die Hilfe (Eingabe von Zahlen) nennt die erlaubten Schreibweisen. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |

### #141 Tests und Rauchtest unter Windows und macOS

[Issue #141](https://github.com/ingen63/VivaPlan/issues/141) · geschlossen · Umsetzung: 1ddc59d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #141/AK1 | Ein nächtlicher Job (nur nach neuem Commit, wie die übrigen nächtlichen Jobs) führt `cargo nextest run --workspace` unter … | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`) | 18.11.2026 ok |
| #141/AK2 | Die Golden Masters und `ods_reference` bestehen auf allen drei Betriebssystemen mit der heutigen Toleranz; | ☑ | **gilt** | Jobs `tests-os` (Windows, macOS) und `tests-coverage` (Linux), [Lauf 44274654652](https://github.com/ingen63/VivaPlan/actions/runs/44274654652) | 18.11.2026 ok: `golden::` und `ods_reference::` auf allen drei Systemen grün |
| #141/AK3 | Tests für Pfade unter Windows (Laufwerksbuchstabe, Backslash, Leerzeichen und Umlaute im Namen, `.rplan` → `.vplan`) laufen im Windows-Job. | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) | 18.11.2026 ok: `issue_141_ak3_windows_paths` grün in `tests-os (windows-latest)` |
| #141/AK4 | Vor dem Release-Entwurf startet jedes Paket in einem Rauchtest: Die App öffnet die Beispielplanung, rechnet einen festen Lauf und … | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs), [Lauf 44270687642](https://github.com/ingen63/VivaPlan/actions/runs/44270687642) | 18.11.2026 ok: Rauchtest auf Linux, macOS und Windows «ok – 472 Monate gerechnet» |
| #141/AK5 | `docs/TESTS.md` nennt die Plattformen und die Jobs. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |

### #142 Vertragstest zwischen Dev-Server und Tauri-Commands

[Issue #142](https://github.com/ingen63/VivaPlan/issues/142) · geschlossen · Umsetzung: b203250

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #142/AK1 | Eine gemeinsame Tabelle (eine Datei) nennt jeden Rechenbefehl, den beide Verteiler anbieten, mit Beispielargumenten, wie sie die … | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) | 18.11.2026 ok |
| #142/AK2 | Ein Test schickt jeden Eintrag durch die Tauri-IPC der Mock-App (`get_ipc_response`) und durch `devserver::call` und verlangt dieselbe … | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) | 18.11.2026 ok |
| #142/AK3 | Ein Test schlägt fehl, wenn ein Befehl in `generate_handler!` oder im Dev-Server dazukommt und in der Tabelle fehlt; | ☑ | **gilt** | [dispatch.rs](../crates/engine/src/dispatch.rs), [main.rs](../crates/app/src/main.rs) | 18.11.2026 ok |
| #142/AK4 | Beispiel: `run_simulation` mit `jobId` und anschliessend `progress_get` mit derselben Kennung liefern in beiden Verteilern denselben … | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) «issue_142_ak2_…» | 18.11.2026 ok |
| #142/AK5 | `docs/TESTS.md` (Schicht 6) nennt den Test. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |

### #143 Steuer als Schätzung kennzeichnen

[Issue #143](https://github.com/ingen63/VivaPlan/issues/143) · geschlossen 27.11.2026 · Umsetzung: 8ed364e, b535302

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #143/AK1 | Überschriften, Diagrammlegenden, Übersicht der Annahmen und Export sprechen von «geschätzter Steuer»; die Jahreswerte … | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK1» (#143); [cli/tests/cli.rs](../crates/cli/tests/cli.rs) `run_single_with_outputs` | 22.11.2026 ok (Kennzahl, Legende, Kopfzeilen «Steuer geschätzt», Übersicht, CSV `taxes_estimated`) |
| #143/AK2 | Die Oberfläche zeigt Steuerbeträge auf 100 Franken gerundet. Der Rechenkern rechnet weiter genau; Golden-Dateien … | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK2» (#143); [unit/util.test.js](../e2e/unit/util.test.js) `#143/AK2` | 22.11.2026 ok (Golden-Dateien unverändert, 865 Rust-Tests grün) |
| #143/AK3 | Der Abschnitt Steuern zeigt einen fest sichtbaren Hinweis: Steuerjahr und Quelle der Daten, Herkunft der Abzüge, … | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK3» (#143, 2 Tests) | 27.11.2026 ok (eigene Tabellen und «Wohnort»: Steuerjahr und Quelle der Datei, Herkunft der Abzüge, ⚠ Berufskosten, Kapitalbezug, Grundstückgewinn) |
| #143/AK4 | Unter der Steuerzerlegung und den Jahreswerten steht eine Zeile mit Steuerjahr der Daten, Herkunft der Abzüge und … | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK4» (#143, 3 Tests) | 27.11.2026 ok (Jahreswerte mit Steuerzerlegung, «Wohnort» mit Steuerjahr, Quelle, Abzügen; Vergleich Jahreswerte und Geldflüsse) |
| #143/AK5 | Ist das laufende Kalenderjahr grösser als das Steuerjahr der Daten + 1, meldet die Prüfung eine Warnung. | ☑ | **gilt** | [tests/tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_143_ak5_warning_when_tax_data_outdated` | 27.11.2026 ok (Jahr injiziert: +1 keine, +2 Warnung; eigene Tabellen keine) |
| #143/AK6 | Bei Kapitalbezugs- und Grundstückgewinnsteuer steht zusätzlich: «Vor dem Entscheid mit dem Steuerrechner des Kantons … | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK6» (#143, 2 Tests) | 22.11.2026 ok |
| #143/AK7 | Der Haftungsausschluss nennt ausdrücklich: keine Steuer- oder Anlageberatung. | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK7» (#143); [ui-einstieg.spec.js](../e2e/ui-einstieg.spec.js) #61 | 22.11.2026 ok (Version 2, wird erneut bestätigt) |
| #143/AK8 | Hilfe und `BESCHREIBUNG.md` haben einen Abschnitt «Wie genau ist die Steuer?» mit den Referenzfällen, den Näherungen … | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK8» (#143); BESCHREIBUNG.md Durchsicht | 22.11.2026 ok (Hilfe in vier Sprachen) |
| #143/AK9 | Eine Bandbreite (±x %) wird nicht angezeigt. | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK9» (#143) | 22.11.2026 ok |

### #144 Unbekannte Formatversion beim Öffnen melden

[Issue #144](https://github.com/ingen63/VivaPlan/issues/144) · geschlossen · Umsetzung: 4678dc0

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #144/AK1 | `"format": "vivaplan/1"`, `"pensionsplaner/1"` (alte Kennung) und eine fehlende Kennung öffnen wie heute. | ☑ | **gilt** | [legacy_format.rs](../crates/engine/tests/legacy_format.rs) | 18.11.2026 ok |
| #144/AK2 | `"format": "vivaplan/2"` (und jede andere unbekannte Kennung) ergibt beim Öffnen eine Fehlermeldung, die die Kennung nennt und sagt, … | ☑ | **gilt** | [legacy_format.rs](../crates/engine/tests/legacy_format.rs), [main.rs](../crates/app/src/main.rs), [ui-eingaben.spec.js](../e2e/ui-eingaben.spec.js) | 18.11.2026 ok |
| #144/AK3 | Dasselbe gilt für die Kommandozeile (`vivaplan run`, `vivaplan validate`): Fehlercode ungleich 0 und dieselbe Meldung. | ☑ | **gilt** | [cli.rs](../crates/cli/tests/cli.rs) | 18.11.2026 ok |
| #144/AK4 | Rust-Tests für alle Fälle oben; | ☑ | **gilt** | [ui-eingaben.spec.js](../e2e/ui-eingaben.spec.js) | 18.11.2026 ok |
| #144/AK5 | `docs/ENTWICKLUNG.md` (Dateiformat) beschreibt die Regel. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |

### #145 AHV-Plafond des Ehepaars steigt mit der doppelten Teuerung

[Issue #145](https://github.com/ingen63/VivaPlan/issues/145) · geschlossen · Umsetzung: d6c9a73

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #145/AK1 | Der Plafond steigt im Januar um dieselbe Teuerung wie eine einzelne angepasste Rente, unabhängig davon, wie viele Personen eine Rente … | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) | 18.11.2026 ok |
| #145/AK2 | Referenztest mit dem Beispiel oben: Januar 2031 = 3'893.40, Januar 2033 = 4'130.51 (Toleranz 0.01 CHF). | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) | 18.11.2026 ok |
| #145/AK3 | Referenztest: nur eine der beiden Renten mit Teuerung, beide laufend: Plafond und Summe wie von Hand nachgerechnet (Rechnung im Kommentar). | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) | 18.11.2026 ok |
| #145/AK4 | Referenztest: Die zweite Rente beginnt später als die erste; | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) | 18.11.2026 ok |
| #145/AK5 | Ändern sich Golden-Dateien (z. | ☑ | **gilt** | kein Test (Git-Verlauf Golden) | 18.11.2026 ok |

### #146 Golden Masters nächtlich im Release-Profil

[Issue #146](https://github.com/ingen63/VivaPlan/issues/146) · geschlossen · Umsetzung: 53dbf09

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #146/AK1 | Ein nächtlicher Job in `test-quality.yml` (nur nach neuem Commit, wie die übrigen nächtlichen Jobs) führt die Golden Masters … | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`) | 18.11.2026 ok |
| #146/AK2 | Die Golden Masters bestehen dort mit der heutigen Toleranz (1e-9 relativ), ohne `GOLDEN_UPDATE`. | ☑ | **gilt** | Job `release-golden`, [Lauf 44274654652](https://github.com/ingen63/VivaPlan/actions/runs/44274654652) | 18.11.2026 ok: 9 Tests im Release-Profil grün, ohne `GOLDEN_UPDATE` |
| #146/AK3 | Ein Fehlschlag lässt den Lauf fehlschlagen und ist in der Zusammenfassung sichtbar. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |
| #146/AK4 | `docs/TESTS.md` nennt den Job und den Grund. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |

### #147 Gespeicherte Ergebnisse in IndexedDB testen

[Issue #147](https://github.com/ingen63/VivaPlan/issues/147) · geschlossen · Umsetzung: 089585d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #147/AK1 | Unit-Tests ohne Browser (`node --test` in `e2e/unit/`, mit einer IndexedDB-Nachbildung als reine Testabhängigkeit) prüfen `add`, `list` … | ☑ | **gilt** | [runs.test.js](../e2e/unit/runs.test.js) «#147/AK1» | 18.11.2026 ok |
| #147/AK2 | Test: Bricht eine Transaktion ab (Kontingent erschöpft, nachgebildet), wird das Versprechen mit einem Fehler abgelehnt; | ☑ | **gilt** | [ui-gespeichert.spec.js](../e2e/ui-gespeichert.spec.js) | 18.11.2026 ok |
| #147/AK3 | Test: Ist IndexedDB nicht verfügbar, fällt die Liste wie heute auf den Arbeitsspeicher zurück. | ☑ | **gilt** | [runs.test.js](../e2e/unit/runs.test.js) «#147/AK3» | 18.11.2026 ok |
| #147/AK4 | Test: Ein gespeichertes Ergebnis einer älteren Version (ohne Felder, die später dazukamen, z. | ☑ | **gilt** | [runs.test.js](../e2e/unit/runs.test.js) «#147/AK4» | 18.11.2026 ok |
| #147/AK5 | Der Job `ui-unit` in `test-quality.yml` führt die neuen Tests aus. | ☑ | **gilt** | Job `ui-unit` (GitHub, c702e99) | 18.11.2026 ok |

### #148 Statistiktests der Renditepfade mit Vertrauensgrenzen

[Issue #148](https://github.com/ingen63/VivaPlan/issues/148) · geschlossen · Umsetzung: 5d8e2ec

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #148/AK1 | Bootstrap: Mittelwert und Streuung der Jahresrenditen von Aktien, Obligationen und Inflation über die Pfade liegen innerhalb von 4 … | ☑ | **gilt** | [statistics.rs](../crates/engine/tests/statistics.rs) | 18.11.2026 ok (Präzisierung: Monatswerte statt Streuung der Jahresrendite, begründet) |
| #148/AK2 | Parametrisch: Mittelwert und Streuung der Jahresrendite der Aktien liegen innerhalb von 4 Standardfehlern der Modellwerte (aus μ, σ und … | ☑ | **gilt** | [statistics.rs](../crates/engine/tests/statistics.rs) | 18.11.2026 ok |
| #148/AK3 | Parametrisch: Die Korrelation zwischen Aktien und Obligationen sowie zwischen Aktien und Inflation liegt im 99-%-Vertrauensintervall … | ☑ | **gilt** | [statistics.rs](../crates/engine/tests/statistics.rs) | 18.11.2026 ok |
| #148/AK4 | Beispiel: Eine künstlich um 1 Prozentpunkt pro Jahr verschobene Aktienrendite lässt den Test fehlschlagen (einmal von Hand gezeigt und … | ☑ | **gilt** | [statistics.rs](../crates/engine/tests/statistics.rs) (in den Tests zu AK1–AK3) | 18.11.2026 ok |
| #148/AK5 | Die Tests bleiben bei festem Startwert reproduzierbar und laufen im Standard unter 10 s; | ☑ | **gilt** | [statistics.rs](../crates/engine/tests/statistics.rs) | 18.11.2026 ok |

### #149 Steuerbarer Ertrag des Vermögens

[Issue #149](https://github.com/ingen63/VivaPlan/issues/149) · geschlossen · Umsetzung: 0a57109 · Analyse 22.11.2026 und Entscheide vor der Umsetzung (25.11.2026) im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #149/AK1 | Im Abschnitt Steuern je Anlageklasse ein steuerbarer Ertrag in Prozent pro Jahr. | ☑ | **gilt** (nach Entscheid nur Aktien und Obligationen, kein Cash; `taxes.investmentYield`, Karte im Abschnitt Steuern) | `investment_yield::issue_149_ak1_…`, e2e [ui-ertrag.spec.js](../e2e/ui-ertrag.spec.js) AK1 (#149) | 26.11.2026 ok (Tests) |
| #149/AK2 | Ertrag = Durchschnitt des Bestands im Jahr × Satz, zählt zum steuerbaren Einkommen; Beispiel 13 000. | ☑ | **gilt** (Startjahr anteilig) | `issue_149_ak2_…` (2) | 26.11.2026 ok (Tests) |
| #149/AK3 | Gesamtrendite ändert sich nicht, nur die Steuer ist neu. | ☑ | **gilt** | `issue_149_ak3_return_stays_the_same` | 26.11.2026 ok (Test) |
| #149/AK4 | Kapitalgewinne sind nicht steuerbar. | ☑ | **gilt** | `issue_149_ak4_capital_gains_are_not_taxable` | 26.11.2026 ok (Test) |
| #149/AK5 | Neue Planungen mit Vorgaben (mit Quelle), bestehende mit 0 %, Golden-Dateien unverändert. | ☑ | **gilt** (2 % / 1 % in `blank_plan`, Richtwerte in der Hilfe; Beispiel bleibt 0 %) | e2e AK5 (#149), e2e #269/AK1, MCP `issue_149_…`, `golden::*` | 26.11.2026 ok (Tests) |
| #149/AK6 | Steuerzerlegung zeigt den Ertrag als eigene Zeile. | ☑ | **gilt** (nach Entscheid: Spalte «Steuerbarer Ertrag» der Jahrestabelle; Bericht `taxableYield`) | `issue_149_ak6_…` (2), e2e AK6 (#149) | 26.11.2026 ok (Tests) |
| #149/AK7 | Netto-Bedarf der 3-Topf-Strategie berücksichtigt den Ertrag gleich. | ☑ | **gilt** (Steuer ja, Einnahme nein) | `issue_149_ak7_net_need_of_the_buckets` | 26.11.2026 ok (Test) |
| #149/AK8 | Ungültige Werte (negativ, über 100 %) sind Fehler im Abschnitt Steuern. | ☑ | **gilt** (am Feld) | `issue_149_ak8_…`, e2e AK8 (#149) | 26.11.2026 ok (Tests) |
| #149/AK9 | Test mit Handwert; Test der gleichbleibenden Rendite. | ☑ | **gilt** | AK2, AK3 | 26.11.2026 ok (Tests) |
| #149/AK10 | Hilfe, `BESCHREIBUNG.md` und Spezifikation nachgeführt. | ☑ | **gilt** (Hilfe 4 Sprachen, F1, `ENTWICKLUNG.md`, `GLOSSAR.md`, `describe`) | e2e AK10 (#149), `make i18n-check`, `make ui-texts` | 26.11.2026 ok (Tests, Durchsicht) |

### #150 Kapitalbezüge unverheirateter Paare werden für den Haushalt zusammengerechnet

[Issue #150](https://github.com/ingen63/VivaPlan/issues/150) · geschlossen · Umsetzung: a841d27

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #150/AK1 | Bei unverheirateten Paaren rechnet die Kapitalbezugssteuer die Bezüge eines Jahres je Person zusammen, nicht für den Haushalt. | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) «issue_150_ak1_…» | 20.11.2026 ok |
| #150/AK2 | Bei Verheirateten und bei einer Person bleibt die Rechnung unverändert; die Golden-Dateien ändern nicht (oder nur mit Begründung, … | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) «issue_150_ak3_…», «issue_155_…», Golden-Tests; `make golden-numbers` | 20.11.2026 ok (alle Zahlen unverändert) |
| #150/AK3 | Ein Test belegt das Beispiel (zwei Personen, nicht verheiratet, je 500 000 im selben Jahr) mit Handwert, ein zweiter Test den Fall … | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) «issue_150_ak1_…», «issue_150_ak3_…» | 20.11.2026 ok |
| #150/AK4 | Gilt auch für den Modus «Wohnort» (#64), sobald er umgesetzt ist. | ☑ | **nicht anwendbar** (#64 nicht umgesetzt; Anforderung als Kommentar in #64) | kein Test | 20.11.2026 nicht anwendbar |

### #151 Wohnort zeitabhängig

[Issue #151](https://github.com/ingen63/VivaPlan/issues/151) · geschlossen · Umsetzung: 157aef4

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #151/AK1 | Im Modus «Wohnort» lässt sich der Wohnort zeitabhängig angeben: erste Zeile ab Start, weitere Zeilen … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK1» (#151) | 23.11.2026 ok (Test grün) |
| #151/AK2 | Einkommens- und Vermögenssteuer eines Steuerjahres rechnen mit dem Wohnort am 31. Dezember dieses … | ☑ | **gilt** | [relocation.rs](../crates/engine/tests/relocation.rs) `issue_151_ak2_ak9_…` | 23.11.2026 ok (Test grün; StHG Art. 4b Abs. 1, Art. 17 Abs. 1 auf fedlex geprüft) |
| #151/AK3 | Die Kapitalbezugssteuer rechnet mit dem Wohnort im Monat des Bezugs. | ☑ | **gilt** | [relocation.rs](../crates/engine/tests/relocation.rs) `issue_151_ak3_ak9_…` | 23.11.2026 ok (Test grün; StHG Art. 4b Abs. 1 Satz 2, Art. 11 Abs. 3) |
| #151/AK4 | Die Grundstückgewinnsteuer einer Immobilie ohne eigenen Kanton (#65) rechnet mit dem Wohnkanton im … | ☑ | **gilt** | [relocation.rs](../crates/engine/tests/relocation.rs) `issue_151_ak4_…` | 23.11.2026 ok (Test grün) |
| #151/AK5 | Die Abzüge «Vorschlag des Kantons» (#131) richten sich nach dem Wohnort des Steuerjahres; ein eigener … | ☑ | **gilt** | [relocation.rs](../crates/engine/tests/relocation.rs) `issue_151_ak5_…` | 23.11.2026 ok (Test grün) |
| #151/AK6 | Die Prüfung meldet Fehler je Zeile (Kanton fehlt, Gemeinde passt nicht zum Kanton) und Zeilen, deren … | ☑ | **gilt** | [relocation.rs](../crates/engine/tests/relocation.rs) `issue_151_ak6_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK6» (#151) | 23.11.2026 ok (Test grün) |
| #151/AK7 | Übersicht, Parameter eines Laufs und Jahreswerte zeigen den Wohnort je Zeitraum bzw. Jahr. | ☑ | **gilt** | [relocation.rs](../crates/engine/tests/relocation.rs) `issue_151_ak7_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK7» (#151) | 23.11.2026 ok (Test grün) |
| #151/AK8 | Planungen mit einem einzigen Wohnort rechnen unverändert; die Golden-Dateien ändern nicht. | ☑ | **gilt** | [relocation.rs](../crates/engine/tests/relocation.rs) `issue_151_ak8_…`; [golden.rs](../crates/engine/tests/golden.rs) | 23.11.2026 ok (Golden unverändert, 979 Tests grün) |
| #151/AK9 | Tests belegen: Wechsel im Juni (ganzes Jahr nach neuem Wohnort), Kapitalbezug vor und nach dem Wechsel. | ☑ | **gilt** | [relocation.rs](../crates/engine/tests/relocation.rs) AK2, AK3 | 23.11.2026 ok (Tests grün) |
| #151/AK10 | Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok (Hilfe f-tax-location und Dateiformat in vier Sprachen, BESCHREIBUNG.md, ENTWICKLUNG.md, Pflichteingaben.md) |

### #152 Grosse Säule 3a für Personen ohne Pensionskasse

[Issue #152](https://github.com/ingen63/VivaPlan/issues/152) · geschlossen · Umsetzung: bb30559

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #152/AK1 | Je Person gibt es die Angabe «ohne Pensionskasse (grosse Säule 3a)». | ☑ | **gilt** | [large_pillar3a.rs](../crates/engine/tests/large_pillar3a.rs) `issue_152_ak1_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK1, AK4» (#152) | 23.11.2026 ok (Test grün) |
| #152/AK2 | Für diese Person gilt als Höchstbetrag des Abzugs 20 % ihres Erwerbseinkommens im Jahr, höchstens der … | ☑ | **gilt** | [large_pillar3a.rs](../crates/engine/tests/large_pillar3a.rs) `issue_152_ak2_…`, `settings::tests::issue_152_ak2_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK2, AK3, AK8» (#152) | 23.11.2026 ok (36 288 laut BSV, Stand 2025/26; indexiert) |
| #152/AK3 | Für die anderen Personen gilt weiter der Maximalbetrag der kleinen Säule 3a. | ☑ | **gilt** | [large_pillar3a.rs](../crates/engine/tests/large_pillar3a.rs) `issue_152_ak3_…` | 23.11.2026 ok (Paar 20 000 + 7 258) |
| #152/AK4 | Hat die Person eine Pensionskasse in der Planung und ist «ohne Pensionskasse» gesetzt, meldet die Prüfung … | ☑ | **gilt** | [large_pillar3a.rs](../crates/engine/tests/large_pillar3a.rs) `issue_152_ak4_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK1, AK4» (#152) | 23.11.2026 ok (Test grün) |
| #152/AK5 | Bestehende Planungen rechnen unverändert; die Golden-Dateien ändern nicht. | ☑ | **gilt** | [large_pillar3a.rs](../crates/engine/tests/large_pillar3a.rs) `issue_152_ak5_…`; [golden.rs](../crates/engine/tests/golden.rs) | 23.11.2026 ok (Golden unverändert, 987 Tests grün) |
| #152/AK6 | Ein Test belegt: Erwerb 100 000, Einzahlung 25 000, Abzug 20 000; Erwerb 300 000, Einzahlung 40 000, … | ☑ | **gilt** | [large_pillar3a.rs](../crates/engine/tests/large_pillar3a.rs) `issue_152_ak6_…` | 23.11.2026 ok (20 000 und 36 288 von Hand) |
| #152/AK7 | Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok: Hilfe 10-editor in vier Sprachen, BESCHREIBUNG.md, ENTWICKLUNG.md, Pflichteingaben.md, QUELLEN.md |
| #152/AK8 | Die Einzahlungsgrenze der Planung folgt derselben Regel wie der Abzug; ein Test belegt es (Kommentar … | Kommentar | **gilt** | [large_pillar3a.rs](../crates/engine/tests/large_pillar3a.rs) `issue_152_ak8_…`; [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «AK2, AK3, AK8» (#152) | 23.11.2026 ok (Fehler über Maximalbetrag, Warnung über 20 %) |

### #153 Mitgelieferte Planungen sind beim Aktienmodell nicht auf dem aktuellen Stand

[Issue #153](https://github.com/ingen63/VivaPlan/issues/153) · geschlossen · Umsetzung: 0c6a760

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #153/AK1 | `example.vplan` und `new.vplan` enthalten `"auto": true` bei `returns.parametric`; | ☑ | **gilt** | [proptest_upgrade.rs](../crates/engine/tests/proptest_upgrade.rs) «issue_137_ak5_…» | 18.11.2026 ok |
| #153/AK2 | Ändern sich dadurch Ergebnisse von Tests (z. | ☑ | **gilt** | kein Test (Git-Verlauf Golden) | 18.11.2026 ok |

### #154 Nachführen holt die Wohnkosten-Anpassung erst beim zweiten Öffnen nach

[Issue #154](https://github.com/ingen63/VivaPlan/issues/154) · geschlossen · Umsetzung: aa5bde3

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #154/AK1 | Der Schritt `housing` läuft nach den Schritten, die die Planung lesbar machen; | ☑ | **gilt** | [proptest_upgrade.rs](../crates/engine/tests/proptest_upgrade.rs) «proptest_upgrade_is_idempotent» | 18.11.2026 ok |
| #154/AK2 | Regressionstest mit dem verkleinerten Fall. | ☑ | **gilt** | [upgrade.rs](../crates/engine/src/upgrade.rs) «issue_154_…» | 18.11.2026 ok |

### #155 Referenztest: Kapitalbezug beider Partner im selben Jahr

[Issue #155](https://github.com/ingen63/VivaPlan/issues/155) · geschlossen · Umsetzung: d47cb6e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #155/AK1 | Ein Rust-Test (`household.rs` oder `reference.rs`) rechnet das Beispiel mit Handwerten nach: Steuer je Bezug und Jahressumme, Abzug im … | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) «issue_155_ak1_…» | 19.11.2026 ok |
| #155/AK2 | Ein zweiter Fall mit Bezügen in zwei verschiedenen Jahren zeigt, dass jedes Jahr für sich besteuert wird. | ☑ | **gilt** | [household.rs](../crates/engine/tests/household.rs) «issue_155_ak2_…» | 19.11.2026 ok |
| #155/AK3 | Rechenkern und Golden-Dateien bleiben unverändert. | ☑ | **gilt** | kein Test (Git-Diff d47cb6e) | 19.11.2026 ok |

### #156 Steuerberechnung von Oberfläche und Rechenkern mit gemeinsamen Testfällen prüfen

[Issue #156](https://github.com/ingen63/VivaPlan/issues/156) · geschlossen · Umsetzung: a3cd177

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #156/AK1 | Gemeinsame Testfälle (JSON: Tabelle, Betrag, Steuerfuss, erwartete Steuer) laufen in einem Rust-Test gegen `tax::rate_at`/`tax::tax` … | ☑ | **gilt** | [tax_parity.rs](../crates/engine/tests/tax_parity.rs) «issue_156_ak1_…», [tax-parity.test.js](../e2e/unit/tax-parity.test.js) «#156/AK1» | 20.11.2026 ok (18 Fälle; Gegenprobe mit altem `rateAt` scheitert) |
| #156/AK2 | Die Abweichung beim Steuerfuss 0 ist geklärt: entweder rechnet die Oberfläche wie der Rechenkern, oder die Prüfung der Planung lässt … | ☑ | **gilt** (Oberfläche rechnet wie der Rechenkern) | [tax-parity.test.js](../e2e/unit/tax-parity.test.js) «#156/AK2», [mandatory_inputs.rs](../crates/engine/tests/mandatory_inputs.rs) «issue_156_ak2_…» | 20.11.2026 ok |

### #157 Netzwerkfreiheit automatisch prüfen

[Issue #157](https://github.com/ingen63/VivaPlan/issues/157) · geschlossen · Umsetzung: c6c1ac4

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #157/AK1 | Test oder Workflow-Schritt prüft mit `cargo tree` (App, Engine, Kommandozeile, ohne Entwicklungsabhängigkeiten), dass keine Netzwerk-Bibliothek aus einer Sperrliste enthalten ist; ein Treffer lässt die Prüfung fehlschlagen. | ☑ | **gilt** (sechs Desktop-Ziele statt aller Ziele, Entscheid im Issue) | [check-network-free.sh](../tools/check-network-free.sh), [test_check_network_free.py](../tools/test_check_network_free.py) (#157/AK1), Job `network-free` in `test-quality.yml` | 19.11.2026 ok (Skript und Tests grün; Job auf GitHub vor dem Push noch nicht gelaufen) |
| #157/AK2 | Test prüft die CSP in `crates/app/tauri.conf.json`: `connect-src` erlaubt nur `'self'` und die IPC-Quellen. | ☑ | **gilt** | [app/tests/csp.rs](../crates/app/tests/csp.rs) «issue_157_ak2_…» (2 Tests) | 19.11.2026 ok |
| #157/AK3 | `docs/TESTS.md` nennt die Prüfung. | ☑ | **gilt** | kein Test (Durchsicht `docs/TESTS.md`) | 19.11.2026 ok |

### #158 Gemeinsamer Plan-Builder für Rust-Tests und Aufteilung von ui.spec.js

[Issue #158](https://github.com/ingen63/VivaPlan/issues/158) · geschlossen · Umsetzung: 2a92011 (AK2 bereits in 268d31a)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #158/AK1 | Gemeinsamer Plan-Builder unter `crates/engine/tests/`, in `all.rs` eingebunden, kennt die Pflichtfelder, Bausteine für Person, Paar, Immobilie, Monte Carlo parametrisch/Bootstrap; die mehrfach vorhandenen Planungen nutzen ihn. | ☑ | **gilt** | [plan_builder.rs](../crates/engine/tests/plan_builder.rs), genutzt in `simulation.rs`, `optimize_goal.rs`, `rerun_paths.rs`, `qa_matrix.rs` | 19.11.2026 ok (Paar und Immobilie nur durchgesehen, noch nicht genutzt) |
| #158/AK2 | `e2e/ui.spec.js` nach Bereichen aufgeteilt, gemeinsame Hilfen in eigener Datei. | ☑ | **gilt** | kein Test (Durchsicht: 11 Spec-Dateien, `e2e/helpers.js`) | 19.11.2026 ok |
| #158/AK3 | Anzahl und Ergebnis der Tests bleiben gleich; Zuordnung zu Abnahmekriterien im Bericht ändert sich nicht. | ☑ | **gilt** | kein Test (Vergleich vor/nach dem Commit) | 19.11.2026 ok (454 `#[test]` und 623 nextest-Einträge vorher wie nachher, keine Namen oder Kennungen geändert, Integrationstests grün; `make report` nicht ausgeführt) |

### #159 Nächtliche Läufe zuverlässig machen und von Hand vollständig startbar

[Issue #159](https://github.com/ingen63/VivaPlan/issues/159) · geschlossen · Umsetzung: b46150f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #159/AK1 | Beim Start von Hand lassen sich alle nächtlichen Jobs ausführen, auch `fuzz` und `mutants-diff`; ohne die Eingabe bleibt der Start von Hand wie heute. | ☑ | **gilt** | [Lauf 44280201847](https://github.com/ingen63/VivaPlan/actions/runs/44280201847) (`nightly=true`) | 18.11.2026 ok |
| #159/AK2 | Ein Push bricht einen laufenden nächtlichen Lauf (oder einen Start von Hand mit allen nächtlichen Jobs) nicht ab; | ☑ | **gilt** | Läufe 44280164629 (Push) und 44280201847 nebeneinander | 18.11.2026 ok (Abbruch des vorherigen Push-Laufs nur in der Konfiguration geprüft) |
| #159/AK3 | Der Cron-Zeitpunkt liegt nicht zur vollen oder halben Stunde. | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`) | 18.11.2026 ok |
| #159/AK4 | `mutants-diff` schliesst auch nach zwei ausgefallenen Nächten innerhalb seines Zeitlimits ab; | ☑ | **gilt** | [Lauf 44375155792](https://github.com/ingen63/VivaPlan/actions/runs/44375155792), Job `mutants-diff` | 18.11.2026 ok: 16 Teile, alle grün, längster Teil rund 40 Min. (Limit 120) |
| #159/AK5 | `docs/TESTS.md` beschreibt, wie man die nächtlichen Jobs von Hand startet und dass `schedule` verspätet sein oder ausfallen kann. | ☑ | **gilt** | kein Test (Durchsicht) | 18.11.2026 ok |

### #160 Weniger Kontext bei der Arbeit mit Claude Code

[Issue #160](https://github.com/ingen63/VivaPlan/issues/160) · geschlossen · Umsetzung: 5bdf2d5 (Beschreibung in `docs/TESTS.md` mit a4070d1)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #160/AK1 | Ein Make-Ziel (z. B. `make test-quiet`) führt dieselben Tests wie `make test` aus, gibt aber nur fehlgeschlagene und langsame Tests sowie … | ☑ | **gilt** | kein Test (Lauf `make test-quiet`, Probe mit rotem Test) | 18.11.2026 ok (6 Zeilen statt rund 740) |
| #160/AK2 | `CLAUDE.md` (Abschnitt Tests) nennt: beim Arbeiten gezielte Tests, vor dem Commit einmal der volle Lauf über das leise Ziel. | ☑ | **gilt** | kein Test (Durchsicht `CLAUDE.md`) | 18.11.2026 ok |
| #160/AK3 | `CLAUDE.md` (Abschnitt Regeln) nennt: Dateien über rund 500 Zeilen nur gezielt lesen; Golden-Dateien nie ganz lesen, … | ☑ | **gilt** | kein Test (Durchsicht `CLAUDE.md`) | 18.11.2026 ok |
| #160/AK4 | `CLAUDE.md` nennt: keine neue Abhängigkeit (Crate, npm-Paket) ohne Rückfrage. | ☑ | **gilt** | kein Test (Durchsicht `CLAUDE.md`) | 18.11.2026 ok |
| #160/AK5 | `CLAUDE.md` nennt eine Stopp-Regel: Ist ein Übersetzungs- oder Testfehler nach drei Versuchen nicht behoben, … | ☑ | **gilt** | kein Test (Durchsicht `CLAUDE.md`) | 18.11.2026 ok |
| #160/AK6 | Der Hook nach dem Commit (`.claude/hooks/after-commit.sh`) führt die Tests der geänderten Pakete selbst leise aus und meldet nur das … | ☑ | **gilt** | [test_after_commit.py](../tools/test_after_commit.py) «test_issue_160_ak6_…» | 18.11.2026 ok (dazu echter Lauf auf 2f0d36a: 82 s, 733 Tests, nur Zusammenfassung) |
| #160/AK7 | Die Regeln zu Tests je Abnahmekriterium, Abdeckung (80 %), Mutanten und Dokumentation in `CLAUDE.md` bleiben unverändert. | ☑ | **gilt** | kein Test (Diff `CLAUDE.md` in 5bdf2d5) | 18.11.2026 ok |
| #160/AK8 | `docs/TESTS.md` beschreibt das neue Make-Ziel und den geänderten Hook. | ☑ | **gilt** | kein Test (Durchsicht `docs/TESTS.md`) | 18.11.2026 ok |

### #161 Import alter Konfiguration stürzt bei extremem Startalter ab

[Issue #161](https://github.com/ingen63/VivaPlan/issues/161) · geschlossen · Umsetzung: e483d57

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #161/AK1 | Import mit extremem `General.StartAge` (±, auch ausserhalb `i32`) stürzt nicht ab. | ☑ | **gilt** | `legacy_import.rs` `issue_161_ak1_ak2_…` | 18.11.2026 ok |
| #161/AK2 | Regressionstest liest genau die gefundene Eingabe ein. | ☑ | **gilt** | `legacy_import.rs` `issue_161_ak1_ak2_…` | 18.11.2026 ok |
| #161/AK3 | Eingabe liegt im Startkorpus `fuzz/seeds/import_legacy/`. | ☑ | **gilt** | `issue-161-extremes-startalter` | 18.11.2026 ok; Fuzz-Lauf grün (Lauf 44375155792) |

### #162 Nicht erkannte Mutanten in den Änderungen vom 15. bis 18.11.2026

[Issue #162](https://github.com/ingen63/VivaPlan/issues/162) · geschlossen · Umsetzung: 23201ec

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #162/AK1 | Jeder genannte Mutant ist mit einem Test erkannt oder mit Begründung ausgeschlossen. | ☑ | **gilt** | 7 Tests `issue_162_ak1_…`, `.cargo/mutants.toml` | 18.11.2026 ok |
| #162/AK2 | `cargo mutants --in-diff` meldet keinen dieser Mutanten mehr als nicht erkannt. | ☑ | **gilt** | [Lauf 44375155792](https://github.com/ingen63/VivaPlan/actions/runs/44375155792), `mutants-diff` (16 Teile) | 18.11.2026 ok: alle Teile grün |

### #163 Tests der Desktop-App teilen sich den Datenordner und sind unzuverlässig

[Issue #163](https://github.com/ingen63/VivaPlan/issues/163) · geschlossen · Umsetzung: e81169a, 67f4e4c

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #163/AK1 | Jeder Testprozess hat einen eigenen Datenordner; nach dem Test bleibt keiner zurück. | ☑ | **gilt** | `main.rs` Tests der App | 18.11.2026 ok: 93 Tests grün, keine Ordner übrig |
| #163/AK2 | `issue_106_…` besteht in 20 Läufen hintereinander ohne Fehlversuch. | ☑ | **gilt** | `issue_106_einstellung_…` | 18.11.2026 ok: 20 von 20 |
| #163/AK3 | Lauf auf GitHub (`tests-coverage`) ist ohne `FLKY`-Meldung grün. | ☑ | **gilt** | [Lauf 44375155792](https://github.com/ingen63/VivaPlan/actions/runs/44375155792) | 18.11.2026 ok |

### #165 Code intern englisch: Regel, Glossar und Prüfskript

[Issue #165](https://github.com/ingen63/VivaPlan/issues/165) · geschlossen · Umsetzung: 7b8a175, afbf054

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #165/AK1 | `CLAUDE.md` und `docs/ENTWICKLUNG.md` enthalten die Regel «Code, Kommentare, Bezeichner und Testnamen englisch; Oberflächentexte, Hilfe, Doku, Issues und Commits deutsch». | ☑ | **gilt** | kein Test (Durchsicht `CLAUDE.md`, `ENTWICKLUNG.md` Abschnitt «Sprache im Code») | 19.11.2026 ok |
| #165/AK2 | Ein Glossar (`docs/GLOSSAR.md`) legt die englischen Bezeichner für Schweizer Fachbegriffe fest; Schweizer Kürzel bleiben als Bezeichner erlaubt. | ☑ | **gilt** (vorerst nur Fachbegriff → Bezeichner; Oberflächensprachen mit #172, #174, #175, Kommentar im Issue) | kein Test (Durchsicht `docs/GLOSSAR.md`: Beispiele des Issues und Abschnitt «Schweizer Kürzel» vorhanden) | 19.11.2026 ok |
| #165/AK3 | Ein Prüfskript (`tools/check-english.sh`, Ziel `make english`) meldet deutsche Kommentare und Testnamen mit Datei und Zeile; Oberflächentexte und Golden-Dateien ausgenommen. | ☑ | **gilt** | [test_check_english.py](../tools/test_check_english.py) «test_ak3_…» (10 Tests) | 19.11.2026 ok: Tests grün; `--all` auf dem Repo meldet 3926 Zeilen mit Datei:Zeile |
| #165/AK4 | Übergangsliste noch nicht umgestellter Pfade; ist sie leer, läuft die Prüfung in `make test-quiet` und im Workflow mit. | ☑ | **gilt** | [test_check_english.py](../tools/test_check_english.py) «test_ak4_…» (6 Tests) | 19.11.2026 ok: `make test-quiet` ruft `--gate` auf (übersprungen, 6 Pfade); Job `english` in `test-quality.yml` (YAML gültig, auf GitHub noch nicht gelaufen) |
| #165/AK5 | Tests des Skripts (Treffer, kein Treffer, Ausnahmen) wie bei `check-network-free.sh`. | ☑ | **gilt** | [test_check_english.py](../tools/test_check_english.py) (16 Tests) | 19.11.2026 ok |

### #166 Code intern englisch: Rechenkern

[Issue #166](https://github.com/ingen63/VivaPlan/issues/166) · geschlossen · Umsetzung: 0bd9e13 … 82be2e0 (Kommentare je Datei, 9730888 Bezeichner und Testnamen)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #166/AK1 | `tools/check-english.sh` meldet für `crates/engine/` keine Treffer; die Pfade sind aus der Übergangsliste entfernt. | ☑ | **gilt** | [test_check_english.py](../tools/test_check_english.py) «test_ak4_transition_list_holds_unconverted_paths»; `tools/check-english.sh --all crates/engine` | 19.11.2026 ok: keine Treffer in 88 Dateien; Übergangsliste nur noch App, e2e |
| #166/AK2 | Bezeichner und Testnamen folgen dem Glossar; Kriterien-Bezüge bleiben erhalten (`#27/AK2`, `issue_27_ak2_…`, `AK2` im Testnamen innerhalb von `test.describe("… (#27)")`). | ☑ | **gilt** | kein Test (Vergleich der Kennungen vor und nach der Umstellung) | 19.11.2026 ok: `#Nr/AKn`, `issue_Nr_akn` in `crates/engine` vor 06dd6ba und nach 82be2e0 identisch; Modul `example_neu` nach der Vorlage `new.vplan` benannt |
| #166/AK3 | Keine Verhaltensänderung: `make test-quiet` grün, Golden-Dateien unverändert, Zeilenabdeckung je Paket nicht gesunken. | ☑ | **gilt** | `make test-quiet` (744 Tests), [test_check_english.py](../tools/test_check_english.py) (16 Tests) | 19.11.2026 ok: alles grün, Golden-Dateien unverändert; Abdeckung vorher/nachher Engine 99,06/99,13 %, Kommandozeile 96,07/96,45 %, App 91,38/91,33 % (App unverändert, Unterschied durch lokale `shiller-index.ods`) |
| #166/AK4 | Oberflächentexte, Meldungstexte und Dateischlüssel der `.rplan`-Datei sind unverändert (bleiben deutsch bis #62). | ☑ | **gilt** | kein Test (Vergleich aller String-Literale vor und nach der Umstellung) | 19.11.2026 ok: einziger Unterschied das Formatargument `{ferien:?}` → `{holiday:?}`; Assert-Meldungen in Tests bleiben deutsch |

### #167 Code intern englisch: Desktop-App und Oberfläche

[Issue #167](https://github.com/ingen63/VivaPlan/issues/167) · geschlossen · Umsetzung: 554ac93 … 4f561fe (Kommentare 554ac93, f086a37, aa77996; Bezeichner und Testnamen f1cc28d, 3fa900c)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #167/AK1 | `tools/check-english.sh` meldet für `crates/app/` keine Treffer; die Pfade sind aus der Übergangsliste entfernt. | ☑ | **gilt** | [test_check_english.py](../tools/test_check_english.py) «test_ak4_transition_list_holds_unconverted_paths»; `tools/check-english.sh --all crates/app` | 19.11.2026 ok: keine Treffer in 34 Dateien; Übergangsliste nur noch e2e |
| #167/AK2 | Bezeichner und Testnamen folgen dem Glossar; Kriterien-Bezüge bleiben erhalten (`#27/AK2`, `issue_27_ak2_…`, `AK2` im Testnamen innerhalb von `test.describe("… (#27)")`). | ☑ | **gilt** | kein Test (Vergleich der Kennungen vor und nach der Umstellung) | 19.11.2026 ok: `#Nr/AKn`, `issue_Nr_akn` in `crates/app` vor 3f55d98 und nach 4f561fe identisch; IPC-Befehle, `data-*`, CSS-Klassen/IDs, Ergebnisschlüssel und von `e2e/` aufgerufene Funktionen unverändert |
| #167/AK3 | Keine Verhaltensänderung: `make test-quiet` grün, Golden-Dateien unverändert, Zeilenabdeckung je Paket nicht gesunken. | ☑ | **gilt** | `make test-quiet` (744 Tests), Playwright (221), `e2e/unit` (27), `tools/ui-smoke.sh`, [test_check_english.py](../tools/test_check_english.py) (16) | 19.11.2026 ok: alles grün, Golden-Dateien unverändert; Abdeckung App vorher/nachher 90,96/90,95 %, Produktivcode gleich abgedeckt (Unterschied nur im Testzweig der lokalen `shiller-index.ods`) |
| #167/AK4 | Oberflächentexte, Meldungstexte und Dateischlüssel der `.rplan`-Datei sind unverändert (bleiben deutsch bis #62). | ☑ | **gilt** | kein Test (Durchsicht aller geänderten Zeilen mit String-Literalen) | 19.11.2026 ok: nur Testdaten-Pfade und eine Assert-Meldung in `csp.rs` geändert; übrige Assert-Meldungen in Tests bleiben deutsch |

### #168 Code intern englisch: Oberflächentests

[Issue #168](https://github.com/ingen63/VivaPlan/issues/168) · geschlossen · Umsetzung: aee429e (Kommentare), c98b1d0 (Testtitel, Übergangsliste leer)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #168/AK1 | `tools/check-english.sh` meldet für `e2e/` keine Treffer; die Pfade sind aus der Übergangsliste entfernt. | ☑ | **gilt** | [test_check_english.py](../tools/test_check_english.py) «test_ak4_transition_list_is_empty», «test_ak4_gate_checks_e2e_with_real_list»; `tools/check-english.sh --all e2e`, `--gate` | 19.11.2026 ok: keine Treffer in 18 Dateien (`e2e/`) bzw. 205 Dateien (`--gate`); Übergangsliste leer, `--gate` läuft in `make test-quiet` und im Job `english`; ein Fehlalarm markiert (Suchbegriff «liquidity» in `docs.test.js`) |
| #168/AK2 | Bezeichner und Testnamen folgen dem Glossar; Kriterien-Bezüge bleiben erhalten (`#27/AK2`, `issue_27_ak2_…`, `AK2` im Testnamen innerhalb von `test.describe("… (#27)")`). | ☑ | **gilt** | kein Test (Vergleich der Kennungen vor und nach der Umstellung mit `scan_marks` aus `tools/report/report.py`) | 19.11.2026 ok: 179 Kriterien-Bezüge in `e2e/` vor 4a14360 und nach c98b1d0 identisch (inkl. Anzahl Fundstellen); Bezeichner waren bereits englisch; Zeilennummern unverändert |
| #168/AK3 | Keine Verhaltensänderung: `make test-quiet` grün, Golden-Dateien unverändert, Zeilenabdeckung je Paket nicht gesunken. | ☑ | **gilt** | `make test-quiet` (744 Tests + Englisch-Prüfung), Playwright (221), `e2e/unit` (27), `tools/ui-smoke.sh`, [test_check_english.py](../tools/test_check_english.py) (17) | 19.11.2026 ok: alles grün, gleiche Testanzahl wie vorher; `crates/` und Golden-Dateien unverändert, daher Abdeckung je Paket gleich |
| #168/AK4 | Oberflächentexte, Meldungstexte und Dateischlüssel der `.rplan`-Datei sind unverändert (bleiben deutsch bis #62). | ☑ | **gilt** | kein Test (Vergleich aller Zeilen ohne Kommentare und Testtitel) | 19.11.2026 ok: ausser Kommentaren und Titeln nur drei Assert-Meldungen in `e2e/unit` geändert; Suchen nach Oberflächentexten, `data-*`, CSS-Klassen/IDs, IPC-Namen und Planungsschlüssel unverändert |

### #169 Code intern englisch: Kommandozeile, fuzz und tools

[Issue #169](https://github.com/ingen63/VivaPlan/issues/169) · geschlossen · Umsetzung: da91d7b, 190c6b4

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #169/AK1 | `tools/check-english.sh` meldet für `crates/cli/`, `fuzz/`, `tools/` keine Treffer; die Pfade sind aus der Übergangsliste entfernt. | ☑ | **gilt** | [test_check_english.py](../tools/test_check_english.py) «test_ak4_transition_list_holds_unconverted_paths»; `tools/check-english.sh --all crates/cli fuzz tools` | 19.11.2026 ok: keine Treffer in 65 Dateien; Übergangsliste nur noch Engine, App, e2e |
| #169/AK2 | Bezeichner und Testnamen folgen dem Glossar; Kriterien-Bezüge bleiben erhalten (`#27/AK2`, `issue_27_ak2_…`, `AK2` im Testnamen innerhalb von `test.describe("… (#27)")`). | ☑ | **gilt** | kein Test (Vergleich der Kennungen vor und nach der Umstellung) | 19.11.2026 ok: `#Nr/AKn`, `issue_Nr_akn`, `test_akN` in den drei Pfaden vor 0bfc0e7 und nach 190c6b4 identisch |
| #169/AK3 | Keine Verhaltensänderung: `make test-quiet` grün, Golden-Dateien unverändert, Zeilenabdeckung je Paket nicht gesunken. | ☑ | **gilt** | `make test-quiet` (744 Tests), Python-Tests in `tools/` (27) und `tools/report` (20) | 19.11.2026 ok: alles grün, Golden-Dateien unverändert; im Produktivcode der Kommandozeile nur Kommentare geändert, Abdeckung `vivaplan-cli` 95,8 % |
| #169/AK4 | Oberflächentexte, Meldungstexte und Dateischlüssel der `.rplan`-Datei sind unverändert (bleiben deutsch bis #62). | ☑ | **gilt** | kein Test (Durchsicht des Diffs) | 19.11.2026 ok: keine Ausgabe der Kommandozeile und keine Meldung der Skripte geändert; nur Testdaten und Panik-Meldungen in Tests englisch |

### #170 Mehrsprachigkeit: Texttabellen, Sprachwahl und Menüs

[Issue #170](https://github.com/ingen63/VivaPlan/issues/170) · geschlossen · Umsetzung: 8299d5b (Meilensteine), f361107 (Texttabellen, Sprachwahl), 36ee629 (Menüs, Dialoge)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #170/AK1 | Alle sichtbaren Texte von Oberfläche, Tastenkürzel-Übersicht, Grafiken, Zeitleiste und nativen Menüs (inkl. Dateidialoge) kommen aus der Texttabelle; ein Test findet keine deutschen Texte mehr ausserhalb der Tabelle. | ☑ | **gilt** | [check_ui_texts.py](../tools/check_ui_texts.py) (`make ui-texts`, `make test-quiet`, Job `english`), [test_check_ui_texts.py](../tools/test_check_ui_texts.py); [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK1» | 19.11.2026 ok: keine Treffer; Pseudo-Sprache zeigt alle Beschriftungen der Editor-Abschnitte aus der Tabelle; alte und neue Oberfläche byte-gleich (Vergleich aller Ansichten). Texte des Rechenkerns (#171/#176) und Hilfe-Markdown (#173) nicht Teil dieses Schritts |
| #170/AK2 | Beim ersten Start gilt die Sprache des Betriebssystems unabhängig von der Region; ist sie keine von de/en/fr/it oder fehlt die Tabelle noch, gilt Deutsch. | ☑ | **gilt** | [i18n.rs](../crates/app/src/i18n.rs) «issue_170_ak2_…», [main.rs](../crates/app/src/main.rs) «issue_170_ak2_…», [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK2» | 19.11.2026 ok |
| #170/AK3 | In den Einstellungen gibt es die Auswahl «Sprache», angeboten werden nur vorhandene Sprachen; lokal gespeichert, wirkt sofort, auch auf die nativen Menüs. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK3, AK9», [main.rs](../crates/app/src/main.rs) «issue_170_ak9_ui_reports_language_and_choice» | 19.11.2026 ok; Neuaufbau des nativen Menüs im Code und im Rauchtest der App geprüft, nicht visuell |
| #170/AK4 | Vollständigkeitstest: jeder Schlüssel der deutschen Tabelle in jeder anderen Tabelle vorhanden und nicht leer, keine überzähligen Schlüssel. | ☑ | **gilt** | [i18n.rs](../crates/app/src/i18n.rs) «issue_170_ak4_tables_are_complete», «every_language_has_a_compiled_table» | 19.11.2026 ok (nur `de.json`; weitere Tabellen werden automatisch erfasst, auch Platzhalter) |
| #170/AK5 | Zahlen, Beträge, Prozente und Daten bleiben in jeder Sprache im Schweizer Format, in Anzeige, Eingabe und Export; ein Test prüft das je Sprache. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK5», «AK6, AK8» | 19.11.2026 ok (de und Pseudo-Sprache) |
| #170/AK6 | Eine gespeicherte Planung lässt sich in jeder Sprache öffnen und unverändert speichern; die Datei enthält keine sprachabhängigen Texte. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK6, AK8» | 19.11.2026 ok |
| #170/AK7 | Die bestehenden Oberflächentests starten ausdrücklich mit Deutsch; ein Test startet mit einer anderen Systemsprache und prüft den Rückfall auf Deutsch. Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | [helpers.js](../e2e/helpers.js) (`lang="de-CH"`), [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK7» | 19.11.2026 ok; Hilfe, BESCHREIBUNG, ENTWICKLUNG, TESTS nachgeführt |
| #170/AK8 | Feste Meilensteine zeigen ihren Namen aus der Texttabelle; neue Dateien speichern keinen `name`; `upgrade.rs` entfernt die deutschen Standardnamen, ein abweichender Name bleibt; Kennung `vivaplan/1`. | ☑ | **gilt** | [upgrade.rs](../crates/engine/src/upgrade.rs) «issue_170_ak8_…», [milestones_limits.rs](../crates/engine/tests/milestones_limits.rs) «issue_170_ak8_…», [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK6, AK8», «AK8» | 19.11.2026 ok; Golden-Dateien unverändert; «Pensionierung» wird wie seit #51 zu «Bezug Pensionskasse» und dann entfernt |
| #170/AK9 | Sprachumschalter im Menü «Ansicht → Sprache» mit Häkchen; Menü und Einstellungen zeigen dieselbe Wahl; Wechsel lässt Planung, Änderungen und Ansicht unverändert. | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) «issue_170_ak9_language_menu_entries», [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK3, AK9», «AK9» | 19.11.2026 ok; natives Menü nicht visuell geprüft |

### #171 Mehrsprachigkeit: Meldungscodes des Rechenkerns

[Issue #171](https://github.com/ingen63/VivaPlan/issues/171) · geschlossen · Umsetzung: 5c01f7b (Rechenkern), d173d62 (Oberfläche)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #171/AK1 | Jede Meldung trägt `code` (stabil, englisch, z. B. `pillar3a_over_max`) und `params` (Zahlen und Namen als Werte, nicht als formatierter Text). | ☑ | **gilt** | [message.rs](../crates/engine/src/message.rs) «issue_171_codes_and_templates_are_valid», «issue_171_message_serializes_code_params_text», [validate/tests.rs](../crates/engine/src/validate/tests.rs) «issue_171_ak1_issue_serializes_code_and_params», [devserver.rs](../crates/cli/src/devserver.rs) | 19.11.2026 ok: 339 Codes; Prüfmeldungen, Ereignisse, Gründe, Laufbezeichnungen, Vorschau-Basis, Hinweise von upgrade/Import, Fehler (auch Befehle der App). Beschreibungen der Zeitreihen und Katalog der Optimierung bewusst ohne Code (keine Meldungen) |
| #171/AK2 | Die Oberfläche zeigt Meldungen aus der Texttabelle anhand von `code` und `params`, formatiert Zahlen im Schweizer Format; ein unbekannter Code zeigt den mitgelieferten `text`. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «Messages of the engine (#171)» «AK2», [engine-messages.test.js](../e2e/unit/engine-messages.test.js) «#171/AK2» | 19.11.2026 ok (Pseudo-Sprache); Desktop-App nicht von Hand geprüft |
| #171/AK3 | Test: Für jeden Code ergibt die deutsche Tabelle mit den Parametern genau den deutschen `text` des Rechenkerns (Beispiele je Code). | ☑ | **gilt** | [message.rs](../crates/engine/src/message.rs) «issue_171_ak3_examples_file_is_current», [i18n.rs](../crates/app/src/i18n.rs) «issue_171_ak3_engine_codes_render_the_engine_text», [engine-messages.test.js](../e2e/unit/engine-messages.test.js) «#171/AK3» | 19.11.2026 ok |
| #171/AK4 | Die Berechnung ist unverändert: Golden-Dateien unverändert (der Golden-Vergleich ignoriert `code`/`params`), Rust-Tests je Meldungsart. | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs) «golden_masters» (`without_codes`), bestehende Texttests je Meldungsart | 19.11.2026 ok: Golden-Dateien ohne Änderung, 762 Rust-Tests grün; Laufzeit gleich oder schneller |
| #171/AK5 | Spezifikation und `docs/ENTWICKLUNG.md` beschreiben Codes und Parameter. | ☑ | **gilt** | – | 19.11.2026 ok: ENTWICKLUNG.md «Meldungscodes des Rechenkerns (#171)», Pflichteingaben.md (Durchsicht) |

### #172 Oberfläche auf Englisch

[Issue #172](https://github.com/ingen63/VivaPlan/issues/172) · geschlossen · Umsetzung: 4a1d98f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #172/AK1 | Die Tabelle `en` ist vollständig (Vollständigkeitstest aus #170 grün); «Englisch» erscheint in der Auswahl «Sprache». | ☑ | **gilt** | [i18n.rs](../crates/app/src/i18n.rs) «issue_170_ak4_tables_are_complete», «every_language_has_a_compiled_table», [main.rs](../crates/app/src/main.rs) «issue_172_ak3_menus_and_dialogs_in_english», [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «English user interface (#172)» «AK1, AK3» | 19.11.2026 ok: 1641 Schlüssel wie `de`, gleiche Platzhalter; «English» in Einstellungen und «Ansicht → Sprache» |
| #172/AK2 | Fachbegriffe folgen dem Glossar (`docs/GLOSSAR.md`, Abschnitt Englisch): englische Umschreibung mit Schweizer Kürzel in Klammern. | ☑ | **gilt** | kein Test (Durchsicht) | 19.11.2026 ok: Abschnitt «Englisch (Oberflächenbegriffe)» mit Regeln und rund 100 Begriffen; Tabelle danach geschrieben (volle Form mit Kürzel in Überschriften, Kurzform in Beschriftungen) |
| #172/AK3 | Oberflächentest in Englisch: Start mit Systemsprache `en`, Stichproben in Editor, Ergebnissen, Einstellungen, Menüs und Meldungen; Zahlen im Schweizer Format. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «English user interface (#172)» «AK1, AK3», [main.rs](../crates/app/src/main.rs) «issue_172_ak3_menus_and_dialogs_in_english» | 19.11.2026 ok: Playwright (Systemsprache en-US) und Rust (native Menüs, Dateidialoge); Desktop-App nicht von Hand geprüft |
| #172/AK4 | Die Texte sind fachlich geprüft (Entwurf durch Claude, Prüfung durch den Maintainer); Inhalte der Planung (Namen) bleiben unübersetzt. | ☑ | **gilt** | – | 21.11.2026 ok: fachliche Prüfung in #182 (Projektinhaber, Entscheide zu allen Befunden der Vorprüfung #181 und von Gemini, Korrekturen in 2f31420 und 276efa7); Namen der Planung werden nicht übersetzt (Daten der Datei) |
| #172/AK5 | `BESCHREIBUNG.md` und `README.md` nennen die Sprache. | ☑ | **gilt** | kein Test (Durchsicht) | 19.11.2026 ok: BESCHREIBUNG «Sprache», README «Deutsch und Englisch», dazu ENTWICKLUNG und Hilfe (Einstellungen) |

### #173 Hilfe auf Englisch

[Issue #173](https://github.com/ingen63/VivaPlan/issues/173) · geschlossen · Umsetzung: 89ff7e8 … 7021c0c

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #173/AK1 | Je Sprache ein eigener Ordner (`hilfe/de/`, `hilfe/en/`); jede deutsche Datei hat eine englische Entsprechung mit denselben Abschnitten und Sprungmarken (Test). | ☑ | **gilt** | [help.rs](../crates/app/tests/help.rs) «issue_173_ak1_every_language_has_the_files_topics_and_anchors_of_the_german_help», [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «Help in the chosen language (#173)» (`Help.check()`), `tools/ui-smoke.sh` `#helpcheck` | 20.11.2026 ok: 7 Dateien je Sprache, gleiche Themen in gleicher Reihenfolge, Unterüberschriften, Verweise und Stichwortzeilen; Test erfasst jeden Sprachordner (fr, it später) |
| #173/AK2 | Hilfe, kontextbezogene Hilfe (F1) und Suche zeigen die Hilfe der gewählten Sprache; fehlt eine Sprache, die deutsche. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «Help in the chosen language (#173)» «AK2» (3 Tests) | 20.11.2026 ok: Playwright (Handbuch, Suche, Sprachwechsel bei offener Hilfe, F1 im Feld und im Abschnitt, ⓘ, Rückfall je Kapitel und für eine Sprache ohne Hilfe); Desktop-App nicht von Hand geprüft |
| #173/AK3 | Fachbegriffe wie im Glossar; Bildschirmbegriffe stimmen mit der englischen Oberfläche überein (Test: in der Hilfe in «…» zitierte Beschriftungen kommen in der Tabelle `en` vor). | ☑ | **gilt** | [help.rs](../crates/app/tests/help.rs) «issue_173_ak3_quoted_screen_labels_are_in_the_text_table», «issue_173_ak3_label_matching» | 20.11.2026 ok: rund 130 in “…” zitierte Beschriftungen stehen in `en.json` (Gegenprobe: geänderte Beschriftung lässt den Test fehlschlagen); andere Zitate in ‘…’; Glossar per Durchsicht |
| #173/AK4 | Fachlich geprüft (Entwurf durch Claude, Prüfung durch den Maintainer). | ☑ | **gilt** | – | 21.11.2026 ok: fachliche Prüfung in #182 (Projektinhaber, Entscheide zu allen Befunden der Vorprüfung #181 und von Gemini, Korrekturen in 2f31420 und 276efa7); Namen der Planung werden nicht übersetzt (Daten der Datei) |

### #174 Oberfläche und Hilfe auf Französisch

[Issue #174](https://github.com/ingen63/VivaPlan/issues/174) · geschlossen · Umsetzung: 0a87619 … 0e57c46

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #174/AK1 | Die Tabelle `fr` ist vollständig (Vollständigkeitstest aus #170 grün); «Französisch» erscheint in der Auswahl «Sprache». | ☑ | **gilt** | [i18n.rs](../crates/app/src/i18n.rs) «issue_170_ak4_tables_are_complete», «every_language_has_a_compiled_table», [main.rs](../crates/app/src/main.rs) «issue_174_ak3_menus_and_dialogs_in_french», [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «French user interface (#174)» «AK1, AK3» | 20.11.2026 ok: 1709 Schlüssel wie `de` (inkl. #171, #177), gleiche Platzhalter; «Français» in Einstellungen und «Ansicht → Sprache» |
| #174/AK2 | Fachbegriffe folgen dem Glossar (`docs/GLOSSAR.md`, Abschnitt Französisch): Schweizer Amtsbegriffe (AVS, LPP, caisse de pension, pilier 3a). | ☑ | **gilt** | kein Test (Durchsicht); Hilfe-Beschriftungen in «…»: [help.rs](../crates/app/tests/help.rs) «issue_173_ak3_quoted_screen_labels_are_in_the_text_table» | 20.11.2026 ok: Abschnitt «Französisch (Oberflächenbegriffe)» mit Regeln und rund 110 Begriffen; Tabelle und Hilfe danach geschrieben |
| #174/AK3 | Oberflächentest in Französisch: Start mit Systemsprache `fr`, Stichproben von Texten in Editor, Ergebnissen, Einstellungen, Menüs und Meldungen; Zahlen im Schweizer Format. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «French user interface (#174)» «AK1, AK3», «Names of the optimization catalog and of the time series (#177)», [main.rs](../crates/app/src/main.rs) «issue_174_ak3_menus_and_dialogs_in_french» | 20.11.2026 ok: Playwright (Systemsprache fr-CH, auch Hilfe und F1) und Rust (native Menüs, Dateidialoge); Desktop-App nicht von Hand geprüft |
| #174/AK4 | Die Texte sind fachlich geprüft (Entwurf durch Claude, Prüfung durch den Maintainer); Inhalte der Planung (Namen) bleiben unübersetzt. | ☑ | **gilt** | – | 21.11.2026 ok: fachliche Prüfung in #182 (Projektinhaber, Entscheide zu allen Befunden der Vorprüfung #181 und von Gemini, Korrekturen in 2f31420 und 276efa7); Namen der Planung werden nicht übersetzt (Daten der Datei) |
| #174/AK5 | `BESCHREIBUNG.md` und `README.md` nennen die Sprache. | ☑ | **gilt** | kein Test (Durchsicht) | 20.11.2026 ok: BESCHREIBUNG «Sprache», README «Deutsch, Englisch und Französisch», dazu ENTWICKLUNG und Hilfe (Sprachwahl) |

### #175 Oberfläche und Hilfe auf Italienisch

[Issue #175](https://github.com/ingen63/VivaPlan/issues/175) · geschlossen · Umsetzung: 4c0af89 … 50f6aec

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #175/AK1 | Die Tabelle `it` ist vollständig (Vollständigkeitstest aus #170 grün); «Italienisch» erscheint in der Auswahl «Sprache». | ☑ | **gilt** | [i18n.rs](../crates/app/src/i18n.rs) «issue_170_ak4_tables_are_complete», «every_language_has_a_compiled_table», [main.rs](../crates/app/src/main.rs) «issue_175_ak3_menus_and_dialogs_in_italian», [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «Italian user interface (#175)» «AK1, AK3» | 20.11.2026 ok: 1709 Schlüssel wie `de` (inkl. #171, #177), gleiche Platzhalter; «Italiano» in Einstellungen und «Ansicht → Sprache» |
| #175/AK2 | Fachbegriffe folgen dem Glossar (`docs/GLOSSAR.md`, Abschnitt Italienisch): Schweizer Amtsbegriffe (AVS, LPP, cassa pensione, pilastro 3a). | ☑ | **gilt** | kein Test (Durchsicht); Hilfe-Beschriftungen in «…»: [help.rs](../crates/app/tests/help.rs) «issue_173_ak3_quoted_screen_labels_are_in_the_text_table» | 20.11.2026 ok: Abschnitt «Italienisch (Oberflächenbegriffe)» mit Regeln und rund 110 Begriffen; Tabelle und Hilfe danach geschrieben |
| #175/AK3 | Oberflächentest in Italienisch: Start mit Systemsprache `it`, Stichproben von Texten in Editor, Ergebnissen, Einstellungen, Menüs und Meldungen; Zahlen im Schweizer Format. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «Italian user interface (#175)» «AK1, AK3», «Names of the optimization catalog and of the time series (#177)», [main.rs](../crates/app/src/main.rs) «issue_175_ak3_menus_and_dialogs_in_italian» | 20.11.2026 ok: Playwright (Systemsprache it-CH, auch Hilfe und F1) und Rust (native Menüs, Dateidialoge); Desktop-App nicht von Hand geprüft |
| #175/AK4 | Die Texte sind fachlich geprüft (Entwurf durch Claude, Prüfung durch den Maintainer); Inhalte der Planung (Namen) bleiben unübersetzt. | ☑ | **gilt** | – | 21.11.2026 ok: fachliche Prüfung in #182 (Projektinhaber, Entscheide zu allen Befunden der Vorprüfung #181 und von Gemini, Korrekturen in 2f31420 und 276efa7); Namen der Planung werden nicht übersetzt (Daten der Datei) |
| #175/AK5 | `BESCHREIBUNG.md` und `README.md` nennen die Sprache. | ☑ | **gilt** | kein Test (Durchsicht) | 20.11.2026 ok: BESCHREIBUNG «Sprache», README «Deutsch, Englisch, Französisch und Italienisch», dazu ENTWICKLUNG und Hilfe (Sprachwahl) |

### #176 Texte des Rechenkerns, Golden-Dateien und Kommandozeile auf Englisch

[Issue #176](https://github.com/ingen63/VivaPlan/issues/176) · geschlossen · Umsetzung: 14c7baa (Rechenkern), 6983f34 (Golden-Dateien), 903fbf0 (Kommandozeile, Doku)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #176/AK1 | Alle Texte des Rechenkerns sind englisch; Test wie #171/AK3, nun gegen die Tabelle `en`. | ☑ | **gilt** | [i18n.rs](../crates/app/src/i18n.rs) «issue_171_ak3_engine_codes_render_the_engine_text», [engine-messages.test.js](../e2e/unit/engine-messages.test.js) «#176/AK1» | 19.11.2026 ok: 339 Vorlagen und 4 Upgrade-Hinweise = `en.json`; Namen aus Optimierungskatalog und Zeitreihen (Daten, keine Meldungen) noch deutsch |
| #176/AK2 | Golden-Dateien neu erzeugt; der Diff enthält nur Textfelder, alle Zahlenwerte sind unverändert (Test oder Prüfskript vergleicht … | ☑ | **gilt** | [golden_numbers.py](../tools/golden_numbers.py) mit [Tests](../tools/test_golden_numbers.py), `make golden-numbers BASE=6983f34~1` | 19.11.2026 ok: 10 Dateien, 62'443 Zahlen, Schlüssel, Listenlängen und Monate unverändert; nur Textfelder geändert |
| #176/AK3 | Die Kommandozeile gibt Meldungen und Ereignisse englisch aus; ihre Tests sind angepasst. | ☑ | **gilt** | [cli.rs](../crates/cli/tests/cli.rs), Tests in `crates/cli/src/optimize.rs`, `devserver.rs` | 19.11.2026 ok: 26 Tests grün, Stichprobe `run --events` |
| #176/AK4 | Die Oberfläche zeigt in jeder Sprache weiterhin die übersetzten Texte (keine englischen Resttexte in de/fr/it). | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «#176/AK4» | 19.11.2026 ok für de (mit Gegenprobe); fr/it noch nicht vorhanden (#174, #175), gleicher Weg über Codes |
| #176/AK5 | `BESCHREIBUNG.md`, `README.md` und Spezifikation zur Sprache der Kommandozeile nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 19.11.2026 ok: BESCHREIBUNG, README, ENTWICKLUNG, Hilfe (Kommandozeile, Optimierung) |

### #177 Namen aus dem Katalog der Optimierung und der Zeitreihen übersetzen

[Issue #177](https://github.com/ingen63/VivaPlan/issues/177) · geschlossen · Umsetzung: 81c03f5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #177/AK1 | Parameter der Optimierung, Strategienamen, Namen der Anlagestrategien und Indizes und die Beschreibungen der eingebauten … | ☑ | **gilt** | [i18n.rs](../crates/app/src/i18n.rs) «issue_170_ak4_tables_are_complete», «issue_177_ak1_stored_german_series_texts_are_the_table_de», [series_text.rs](../crates/engine/src/series_text.rs) «issue_177_ak1_*» | 20.11.2026 ok: 67 Schlüssel `engine.*` in de/en; deutsche Texte älterer Bibliotheksdateien werden erkannt |
| #177/AK2 | Der Text des Rechenkerns für diese Namen ist englisch, die Namen sind dieselben wie in der Tabelle `en` (Test wie #176/AK1). … | ☑ | **gilt** | [i18n.rs](../crates/app/src/i18n.rs) «issue_171_ak3_engine_codes_render_the_engine_text», [optimize_ranges.rs](../crates/engine/tests/optimize_ranges.rs) «invalid_ranges_are_reported» | 20.11.2026 ok: «Guardrails, Initial rate: the range from 8 % to 2 % is invalid …»; englische Namen fachlich noch nicht geprüft (wie #172) |
| #177/AK3 | In Deutsch zeigt die Oberfläche die bisherigen deutschen Namen, in Englisch die englischen; Oberflächentest mit Stichproben … | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «#177 AK3» | 20.11.2026 ok für de und en (Parametertabelle, Einheiten, Bandbreiten-Meldung, `#strategyClip`, Kurzinfo); fr/it mit #174/#175 |
| #177/AK4 | Die Berechnung ist unverändert: Ändern sich die Golden-Dateien, betrifft der Unterschied nur Textfelder (`make golden-numbers`), … | ☑ | **gilt** | `make golden-numbers` | 20.11.2026 ok: Golden-Dateien unverändert; nur Kommentarzeilen der mitgelieferten CSV-Dateien englisch (Begründung im Issue) |
| #177/AK5 | Gespeicherte Planungen und Ergebnisse bleiben lesbar; Schlüssel in der Datei (z. B. `optimization.ranges`, Strategie-Kennungen) … | ☑ | **gilt** | Durchsicht Diff, `engineText` mit Text | 20.11.2026 ok: Schlüssel unverändert; Namen als Text in älteren Ergebnissen werden unverändert angezeigt |

### #178 Testanalyse mit Soll-Testkonzept durchführen und Bericht ablegen

[Issue #178](https://github.com/ingen63/VivaPlan/issues/178) · geschlossen · Umsetzung: keine Dateiänderung im Repository (Bericht `local/test-quality/analyse-2026-11-23.md`, nicht versioniert)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #178/AK1 | Der Bericht liegt unter `local/test-quality/analyse-<Datum>.md` und folgt den 13 Kapiteln des Prompts. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Datei vorhanden, 13 Kapitel in der Reihenfolge des Prompts |
| #178/AK2 | Die Risk-Based Test Matrix (FMEA mit Severity, Occurrence, Detectability, RPN und Klassen P0–P3) steht im Bericht vor der Bewertung der vorhandenen Tests. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Kap. 4 und 5 vor Kap. 6 |
| #178/AK3 | Die RTM ordnet jede Anforderung einem Issue samt Abnahmekriterium oder einer Code-Stelle zu und nennt je Anforderung die vorhandenen und fehlenden Tests. Sie markiert jede Anforderung als nicht, teilweise oder vollständig getestet. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Kap. 5.1, R01–R53 je eine Zeile, Bilanz 34/17/2 |
| #178/AK4 | Die RTM prüft auch umgekehrt: Abnahmekriterien von Issues mit Label `implemented` ohne Test, und Tests mit einer Kennung, die auf kein Kriterium passt. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Kap. 5.3 a–c |
| #178/AK5 | Alle Befunde nennen Datei und Zeile (`datei:zeile`) und sind als «bestätigt» oder «plausibel» gekennzeichnet. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Durchsicht Kap. 1, 6–9 |
| #178/AK6 | Der Bericht bewertet Testqualität, Testabdeckung, Risikoreduktion und Wartbarkeit mit je 0–100 Punkten und begründet jede Zahl. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Kap. 10: 86 / 83 / 81 / 72 mit Begründung |
| #178/AK7 | Die Roadmap P0–P3 nennt je Empfehlung Nutzen, Risiko bei Nichtumsetzung, Aufwand und Testgewinn. Jede Empfehlung ist so formuliert, dass daraus direkt ein Issue entstehen kann. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Kap. 11, P0-1 bis P3-7 mit Häkchenlisten |
| #178/AK8 | Der Bericht hält fest, welche Befunde der früheren Analysen (`local/issues/test-review-2026-11-13.md`, `local/reports/test-analyse-2026-11-17.md`) inzwischen behoben sind. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Kap. 6.6, zusätzlich Analyse vom 21.11. (Entscheid im Issue) |
| #178/AK9 | Es werden keine Issues angelegt, kein Code geändert und nichts committet. Nach Abschluss liegt nur der Bericht vor. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: keine neuen Issues, kein Code geändert; einziger Commit ist dieser Abnahme-Eintrag (vom Anwender erlaubt) |
| #178/AK10 | Der Bericht enthält keine privaten Daten. | ☑ | **gilt** | – (Durchsicht des Berichts) | 23.11.2026 ok: Durchsicht und Suche nach Namen, Pfaden, Adressen |

### #179 Fachglossar in vier Sprachen

[Issue #179](https://github.com/ingen63/VivaPlan/issues/179) · geschlossen · Umsetzung: 3906724, d0833d8

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #179/AK1 | `docs/GLOSSAR.md` hat einen Abschnitt «Übersetzungen» mit einer Tabelle DE, EN, FR, IT, Quelle, verbotene Varianten. | ☑ | **gilt** | [test_glossary.py](../tools/test_glossary.py) «test_issue_179_ak1_section_has_both_tables_with_six_columns» | 20.11.2026 ok: Tabellen «Kürzel» und «Fachbegriffe» mit sechs Spalten |
| #179/AK2 | Die Tabelle enthält alle Fachbegriffe aus `de.json` und der deutschen Hilfe, mindestens die genannten. | ☑ | **gilt** | [test_glossary.py](../tools/test_glossary.py) «test_issue_179_ak2_minimum_terms_present», «test_issue_179_ak2_german_terms_unique» | 20.11.2026 ok: 97 Fachbegriffe, Mindestliste vollständig; Auswahl von Hand (Durchsicht in #181) |
| #179/AK3 | Begriffe mit amtlicher Übersetzung nennen die Quelle; Begriffe ohne amtliche Quelle sind markiert. | ☑ | **gilt** | [test_glossary.py](../tools/test_glossary.py) «test_issue_179_ak3_every_source_is_known_or_marked», «test_issue_179_ak3_official_sources_named_in_legend» | 20.11.2026 ok: 30 Zeilen mit Quelle (fedlex, Merkblätter AHV/IV), übrige markiert; TERMDAT nicht erreichbar |
| #179/AK4 | Unübersetzte Kürzel stehen in einer eigenen Liste mit ihrer Form je Sprache. | ☑ | **gilt** | [test_glossary.py](../tools/test_glossary.py) «test_issue_179_ak4_abbreviations_have_form_per_language» | 20.11.2026 ok: 11 Kürzel, z. B. AHV/AHV/AVS/AVS |
| #179/AK5 | Die Tabelle lässt sich maschinell lesen: Das Skript aus #180 liest sie ohne Fehler. | ☑ | **gilt** | [test_glossary.py](../tools/test_glossary.py) «test_issue_179_ak5_cli_reads_glossary»; [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_179_ak5_issue_180_ak2_the_real_glossary_is_read» | 20.11.2026 ok: `tools/check_i18n.py` (#180) liest das Glossar mit `glossary.parse` fehlerfrei, `make i18n-check` grün |

### #180 Automatische Prüfung der Übersetzungen

[Issue #180](https://github.com/ingen63/VivaPlan/issues/180) · geschlossen · Umsetzung: d0833d8

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #180/AK1 | `make i18n-check` prüft `i18n/{en,fr,it}.json` und `hilfe/{en,fr,it}/` gegen das Deutsche und endet bei einem Befund mit Fehler; jeder Befund nennt Datei, Schlüssel oder Zeile und Grund. | ☑ | **gilt** | [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_180_ak1_clean_files_pass_and_a_finding_names_file_key_and_reason», «…_missing_and_extra_keys_are_findings», «…_the_repository_is_clean» | 20.11.2026 ok: Exit 1 mit Datei, Schlüssel bzw. Zeile/Abschnitt, Prüfung, Grund; Bestand grün (22 Ausnahmen) |
| #180/AK2 | Begriffe: Glossarbegriff des deutschen Textes muss im Zieltext in der festgelegten Form stehen, verbotene Variante ist ein Befund; Hilfe je Abschnitt. | ☑ | **gilt** | [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_180_ak2_missing_glossary_term_is_a_finding», «…_forbidden_variant_and_abbreviation_as_whole_word», «…_help_is_compared_section_by_section» | 20.11.2026 ok: Endungen bis 3 Buchstaben in den Zielsprachen erlaubt (GLOSSAR.md) |
| #180/AK3 | Platzhalter und Werte: Platzhalter, Zahlen, CHF, % und Jahreszahlen stimmen überein; Hilfe je Abschnitt. | ☑ | **gilt** | [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_180_ak3_placeholders_numbers_chf_and_percent», «…_help_numbers_of_a_section_must_appear_in_the_target_section» | 20.11.2026 ok: Schweizer Schreibweisen (1'000, 1 000, 6,8/6.8) gleichwertig |
| #180/AK4 | Reste: Zieltext gleich dem deutschen ist ein Befund, ausser in der Liste erlaubter Ausnahmen. | ☑ | **gilt** | [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_180_ak4_text_identical_to_german_unless_allowed», «…_help_line_copied_from_german» | 20.11.2026 ok: 36 erlaubte Wörter in 4 Gruppen |
| #180/AK5 | Hilfe: Zahl und Reihenfolge der Überschriften, Anker, Links und Tabellenzeilen je Datei gleich. | ☑ | **gilt** | [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_180_ak5_help_headings_links_and_table_rows_match» | 20.11.2026 ok; am Commit-Stand ein Befund in `hilfe/en/60-referenz.md` (Link-Reihenfolge), behoben durch die noch nicht committete Umsortierung aus #182 |
| #180/AK6 | Anrede und Typografie: keine Du-Form in FR/IT, keine Anführungszeichen „…“. | ☑ | **gilt** | [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_180_ak6_informal_address_and_german_quotes» | 20.11.2026 ok |
| #180/AK7 | Länge: mehr als 40 % länger als Deutsch ist ein Hinweis, kein Fehler. | ☑ | **gilt** | [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_180_ak7_long_text_is_a_hint_not_a_finding» | 20.11.2026 ok: 113 Hinweise (`--hints`), deutsche Texte ab 20 Zeichen |
| #180/AK8 | Eigene Tests mit einem Fall je Prüfung; läuft in `make test-quiet` und in `test-quality.yml`. | ☑ | **gilt** | [test_check_i18n.py](../tools/test_check_i18n.py) «test_issue_180_ak8_exceptions_silence_a_finding_and_stale_ones_are_reported» und alle obigen | 20.11.2026 ok: 15 Tests; Makefile und Job `english` (CI nicht gelaufen, kein Push) |
| #180/AK9 | Keine neue Abhängigkeit (nur Standardbibliothek). | ☑ | **gilt** | kein Test (Durchsicht der Importe) | 20.11.2026 ok: argparse, json, pathlib, re, sys, `tools/glossary.py` |

### #181 Vorprüfung der Übersetzungen durch Claude

[Issue #181](https://github.com/ingen63/VivaPlan/issues/181) · geschlossen · Umsetzung: kein Commit (Ergebnisse nur in `local/i18n-review/`, Kommentar im Issue)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #181/AK1 | Je Sprache liegt `local/i18n-review/<sprache>.csv` mit den Spalten Ort, DE, Ist, Vorschlag, Art, Schwere. | ☑ | **gilt** | kein Test (Durchsicht der Dateien) | 20.11.2026 ok: `en.csv` 55, `fr.csv` 58, `it.csv` 66 Befunde; zusätzliche Spalte Begründung |
| #181/AK2 | Die Liste deckt alle 1'709 Schlüssel und alle 7 Hilfedateien ab; Zusammenfassung je Sprache mit geprüften Gruppen und Befunden je Art und Schwere. | ☑ | **gilt** | kein Test (Durchsicht der Protokolle) | 20.11.2026 ok: je Sprache 1'709 Schlüssel in 96 Gruppen, 7 Dateien mit 101 Abschnitten; `<sprache>-zusammenfassung.md` |
| #181/AK3 | «Hoch» bedeutet anderer fachlicher Sinn: falscher Begriff, Wert, falsche Bedingung oder verneinte Aussage. | ☑ | **gilt** | kein Test (Durchsicht) | 20.11.2026 ok nach einer Nachbesserung: 7 Befunde mit falschem Fachbegriff von mittel auf hoch; hoch EN 2, FR 3, IT 3 |
| #181/AK4 | Die Vorprüfung ändert keine Übersetzung und committet nichts. | ☑ | **gilt** | kein Test (Prüfsummen vorher/nachher) | 20.11.2026 ok: Prüfsummen von `i18n/*.json` und `hilfe/*/*.md` gleich, HEAD unverändert |
| #181/AK5 | Kein Befund enthält private Daten. | ☑ | **gilt** | kein Test (Suche in den Befundlisten) | 20.11.2026 ok: nur App-Texte mit erfundenen Beispielen |

### #182 Fachliche Prüfung der Übersetzungen durch Muttersprachler

[Issue #182](https://github.com/ingen63/VivaPlan/issues/182) · geschlossen · Umsetzung: 4221280, 2f31420, d9da4a7, die Nacharbeit zu AK5 und a9359be (AK4 unter Linux und Windows)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #182/AK1 | Gemeinsame Prüftabelle `local/i18n-review/tabelle.csv` mit allen Texten und Hilfeabsätzen, Spalten nach Vorgabe, per Skript erzeugt, direkt in Excel lesbar. | ☑ | **gilt** (geändert per Kommentar vom 20.11.2026: Tabelle statt Bildergalerie) | [test_i18n_review_table.py](../tools/test_i18n_review_table.py) | 21.11.2026 ok: 2347 Zeilen (1709 Schlüssel, 638 Hilfeblöcke), 675 kritisch, UTF-8 mit BOM und `;`; 6 Tests grün |
| #182/AK2 | Für jeden Befund aus `local/i18n-review/<sprache>.csv` ist der Entscheid vermerkt. | ☑ | **gilt** | kein Test (Auswertung `entscheidliste.csv`) | 21.11.2026 ok: 179 Befunde in 270 Zeilen aufgegangen, jede mit Entscheid (261 übernommen, 5 angepasst, 4 verworfen) |
| #182/AK3 | Die kritischen Texte sind vollständig geprüft (Felder, Meldungen, Haftungsausschluss, `60-referenz.md`, Stichworte). | ☑ | **gilt** | kein Test (Durchsicht der Prüfprotokolle) | 21.11.2026 ok mit Einschränkung: zwei maschinelle Durchgänge (#181, Gemini) und Abnahme durch den Projektinhaber; Gemini Teil 01 ohne Lesebestätigung; keine Muttersprachler |
| #182/AK4 | Playwright-Test: jede Ansicht, jeder Dialog und jede Hilfeseite in DE, EN, FR, IT ohne abgeschnittenen oder überlappenden Text. | ☑ | **gilt** (geändert per Kommentar vom 20.11.2026) | [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) «Text fits in every language (#182)» «AK4 …» | 21.11.2026 ok: 16 Tests grün; Fenster 1440 × 920, Desktop-App nicht von Hand geprüft. In CI (Linux) danach rot, wieder geöffnet; Nachprüfung 21.11.2026 nach a9359be ok: lokal 16 Tests grün, CI-Lauf 44912644203 `e2e` grün; Gegenprobe ohne Silbentrennung (wie Linux und WebView2) |
| #182/AK5 | Korrekturen in Texttabellen und Hilfe, Begriffe im Glossar, `make i18n-check` grün. | ☑ | **gilt** | [check_i18n.py](../tools/check_i18n.py) (`make i18n-check`), [help.rs](../crates/app/tests/help.rs) «issue_173_ak3_quoted_screen_labels_are_in_the_text_table» | 21.11.2026 ok nach Nacharbeit: Texttabellen (155) und Glossar ok, i18n-check 0 Befunde; Hilfe: Nr. 85 (EN) und 250 (IT) nachgetragen, Nr. 200 (FR) verworfen, weil zusammengesetzte Knopfbeschriftungen nach #173 in ‹…› stehen |
| #182/AK6 | Je Sprache ist im Issue vermerkt, wer geprüft hat (Rolle) und wann. | ☑ | **gilt** | kein Test (Durchsicht) | 21.11.2026 ok: Kommentar vom 20.11.2026 |

### #183 Widersprüche in der deutschen Hilfe (Lebenshaltung, Kombinationen, 3a-Einzahlung)

[Issue #183](https://github.com/ingen63/VivaPlan/issues/183) · geschlossen · Umsetzung: cc1e5ab

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #183/AK1 | Die Hilfe unterscheidet in `10-editor.md` (Lebenshaltung, Immobilien) die Eingabe der Lebenshaltungskosten (inklusive Wohnkosten) vom gerechneten Wert (ohne Wohnanteil), ohne Widerspruch. | ☑ | **gilt** | kein Test (Durchsicht, Abgleich mit `planned_living` in `sim.rs`) | 21.11.2026 ok: beide Stellen in DE, EN, FR, IT; Rechenkern zieht `housing_share` von der Eingabe ab und rechnet mit den simulierten Wohnkosten |
| #183/AK2 | Satz «Höchstens 400 Kombinationen sind erlaubt.» entfernt; einzige Grenze 1'000'000 (`MAX_COMBINATIONS`). | ☑ | **gilt** | [docs.test.js](../e2e/unit/docs.test.js) «#183/AK5: …» | 21.11.2026 ok: in allen vier Sprachen entfernt |
| #183/AK3 | 3a-Einzahlung bei den Leitplanken im Rechenkern nachgeprüft; Formel in `30-entnahme.md` bei fixer Rate und Leitplanken entsprechend; Rust-Test. | ☑ | **gilt** | [pillar3a.rs](../crates/engine/tests/pillar3a.rs) «issue_183_ak3_pillar3a_counts_towards_withdrawal_for_fixed_rate_and_guardrails» | 21.11.2026 ok: beide Strategien über `rule_living`, 3a zählt bei beiden zur Entnahme; Formel der Leitplanken ergänzt; kein Rechenfehler |
| #183/AK4 | Korrekturen in `hilfe/{de,en,fr,it}/`, `make i18n-check` grün. | ☑ | **gilt** | [check_i18n.py](../tools/check_i18n.py) (`make i18n-check`) | 21.11.2026 ok: 0 Befunde |
| #183/AK5 | Ein Test findet in der Hilfe keine Zahl der Kombinationen, die von `MAX_COMBINATIONS` abweicht. | ☑ | **gilt** | [docs.test.js](../e2e/unit/docs.test.js) «#183/AK5: the help names no number of combinations other than MAX_COMBINATIONS» | 21.11.2026 ok: Wert aus `scenarios.rs` gelesen; Gegenprobe mit der alten Fassung findet 400 in allen Sprachen |

### #184 Beispielplanung in der Sprache der Oberfläche

[Issue #184](https://github.com/ingen63/VivaPlan/issues/184) · geschlossen · Umsetzung: 123d4af

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #184/AK1 | Mit der Oberfläche auf EN, FR oder IT öffnen «Neu» und der erste Start die Beispielplanung mit allen Namen in dieser Sprache; kein deutsches Wort bleibt. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «Example plan in the language of the user interface (#184)» «AK1: …», [util.test.js](../e2e/unit/util.test.js) «#184/AK1: …» | 21.11.2026 ok: FR, IT, EN; «Tranche 1/2» nach Glossar in allen Sprachen gleich; Desktop-App nicht von Hand geprüft |
| #184/AK2 | Die Beispielplanungen der vier Sprachen ergeben dieselben Ergebnisse (nur Namen verschieden); ein Test prüft das. | ☑ | **gilt** | [util.test.js](../e2e/unit/util.test.js) «#184/AK2: …» | 21.11.2026 ok |
| #184/AK3 | Gespeicherte Planungen werden nicht übersetzt; eine gespeicherte Beispielplanung behält in einer anderen Sprache ihre Namen. | ☑ | **gilt** | [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK3: a saved plan keeps its names in another language» | 21.11.2026 ok |
| #184/AK4 | Die Namen folgen dem Glossar; die Person heisst landesüblich und ist erfunden. | ☑ | **gilt** | kein Test (Durchsicht `example.*` in `i18n/*.json` gegen `docs/GLOSSAR.md`) | 21.11.2026 ok: Planung → plan, planification, pianificazione; PPE/PPP landesüblich; Jane Smith, Marie Dupont, Maria Rossi |
| #184/AK5 | Hilfe und `docs/BESCHREIBUNG.md` nachgeführt, wo sie die Beispielplanung beschreiben. | ☑ | **gilt** | kein Test (Durchsicht) | 21.11.2026 ok: `hilfe/*/10-editor.md` in allen vier Sprachen, `BESCHREIBUNG.md` |

### #185 Neues App-Icon

[Issue #185](https://github.com/ingen63/VivaPlan/issues/185) · geschlossen · Umsetzung: 85edb19

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #185/AK1 | Die Quelldatei des Icons liegt als SVG im Repository (`crates/app/icons/icon.svg`) und zeigt die Variante «Abendrot» wie oben beschrieben. | ☑ | **gilt** (gilt auch für `icon-small.svg`, Kommentar im Issue) | [test_icons.py](../tools/test_icons.py) «issue_185_ak1_…» | 21.11.2026 ok |
| #185/AK2 | Alle Icon-Dateien aus `crates/app/tauri.conf.json` (32, 128, 256 px, `.icns`, `.ico`) und `icon.png` sind aus dieser SVG-Datei erzeugt; … | ☑ | **gilt** (kleine Grössen aus `icon-small.svg`) | [test_icons.py](../tools/test_icons.py) «issue_185_ak2_…» (2 Tests) | 21.11.2026 ok (`make icons`, zweimal erzeugt gleiche Dateien) |
| #185/AK3 | Das Icon bleibt mit 16 und 32 px erkennbar (Sonne und Bergkette unterscheidbar); ein Bild mit den Grössen 16/32/128/512 px liegt im Issue. | ☑ | **gilt** | kein Test (Vorschau `docs/bilder/icon-vorschau.png`) | 21.11.2026 ok (Urteil von Auge des Projektinhabers zur Vorschau) |
| #185/AK4 | Das Icon wirkt auf hellem und auf dunklem Hintergrund (macOS-Dock, Windows-Taskleiste hell und dunkel). | ☑ | **gilt** | kein Test (Vorschau `docs/bilder/icon-vorschau.png`) | 21.11.2026 ok (Urteil von Auge des Projektinhabers zur Vorschau) |
| #185/AK5 | Kein Schweizerkreuz oder anderes geschütztes Zeichen, keine fremden Marken, keine Schriftart mit Lizenzpflicht. | ☑ | **gilt** | kein Test (Durchsicht der SVG-Dateien; `<text>` prüft «issue_185_ak1_…») | 21.11.2026 ok |
| #185/AK6 | Die Installationspakete (`.github/workflows/pakete.yml`) bauen mit dem neuen Icon. | ☑ | **gilt** | kein Test (Lauf [44913969121](https://github.com/ingen63/VivaPlan/actions/runs/44913969121) von Hand auf a9359be) | 21.11.2026 ok (macOS, Linux, Windows erfolgreich) |

### #186 Beispieldatei der Meldungen unter Windows mit CRLF

[Issue #186](https://github.com/ingen63/VivaPlan/issues/186) · geschlossen · Umsetzung: 8d3b49d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #186/AK1 | `.gitattributes` checkt `e2e/unit/engine-messages.json` mit LF aus (`git check-attr eol` meldet `lf`). | ☑ | **gilt** | kein Test (`git check-attr eol`, `git ls-files --eol`) | 21.11.2026 ok |
| #186/AK2 | Job `tests-os (windows-latest)` im nächsten Lauf grün. | ☑ | **gilt** | `message::tests::issue_171_ak3_examples_file_is_current` unter Windows | 21.11.2026 ok: Läufe 44907095566 (7676c22) und 44912644203 (a9359be) |

### #187 Nicht erkannte Mutanten der Mehrsprachigkeit und der Meldungen

[Issue #187](https://github.com/ingen63/VivaPlan/issues/187) · geschlossen · Umsetzung: dcf8df2, 7676c22

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #187/AK1 | Tests erkennen die Mutanten in `message.rs` (Gleichheit, `param`, `render`, `number` fix1/fix2, `placeholders`, `bool`-Argument). | ☑ | **gilt** | [message.rs](../crates/engine/src/message.rs) «issue_187_ak1_…» (2 Tests) | 21.11.2026 ok; `render` (fehlender Parameter) und `placeholders` gleichwertig, Block «#187» in `.cargo/mutants.toml` |
| #187/AK2 | Tests erkennen die Mutanten in `model.rs`, `series_text.rs`, `import.rs`, `sim.rs`, `validate.rs`, oder ein Kommentar begründet einen gleichwertigen Mutanten. | ☑ | **gilt** | «issue_187_ak2_…» in [series_text.rs](../crates/engine/src/series_text.rs), [model.rs](../crates/engine/src/model.rs), [import.rs](../crates/engine/src/import.rs) | 21.11.2026 ok; `parts`, `capital_tax` gleichwertig; sechs `validate.rs`-Einträge mit verrutschter Zeile nachgeführt |
| #187/AK3 | Tests erkennen die Mutanten in `crates/app` (`pick`, `startup`, `language_menu`, `first_start_language`) und `devserver::content_type`. | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) «issue_187_ak3_first_start_language_via_command», [i18n.rs](../crates/app/src/i18n.rs) «startup_language_uses_the_saved_choice_or_the_system», [devserver.rs](../crates/cli/src/devserver.rs) «content_types_follow_the_extension» | 21.11.2026 ok; `pick` gleichwertig, `language_menu` nur im Hauptthread (begründet ausgeschlossen) |
| #187/AK4 | `cargo mutants` auf den betroffenen Dateien meldet keine nicht erkannten Mutanten mehr (ausser begründeten). | ☑ | **gilt** | `mutants-diff` in `test-quality.yml` | 21.11.2026 ok: lokal 44 von 44 erkannt; CI-Lauf 44907095566 1063 Mutanten, 0 nicht erkannt |

### #188 Release Notes in vier Sprachen

[Issue #188](https://github.com/ingen63/VivaPlan/issues/188) · offen (`implemented`) · Umsetzung: c17f7ff, 5ebe461 (Titel)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #188/AK1 | Neben `CHANGELOG.md` gibt es `CHANGELOG.en.md`, `CHANGELOG.fr.md` und `CHANGELOG.it.md`, jede mit einem Eintrag für jede Version ab … | ☑ | **gilt** | [test_changelog.py](../tools/test_changelog.py) «issue_188_ak1_…» (2 Tests) | 21.11.2026 ok |
| #188/AK2 | Jeder Eintrag in jeder Sprache trennt die Abschnitte «Neu/Geändert/Behoben», «Kann Ergebnisse ändern» und «Tests und Entwicklung». … | ☑ | **gilt** (Reihenfolge: «Kann Ergebnisse ändern» zuerst) | [test_changelog.py](../tools/test_changelog.py) «issue_188_ak2_…» (5 Tests) | 21.11.2026 ok |
| #188/AK3 | Eine Prüfung meldet einen Fehler, wenn sich eine Übersetzung von der deutschen Fassung unterscheidet: in den Versionsüberschriften, … | ☑ | **gilt** | [test_changelog.py](../tools/test_changelog.py) «issue_188_ak3_…» (9 Tests) | 21.11.2026 ok (Beispiel #185 in fr) |
| #188/AK4 | Die Prüfung meldet in den Übersetzungen verbotene Varianten aus `docs/GLOSSAR.md`. Beispiel: «Liquidità» in `CHANGELOG.it.md` … | ☑ | **gilt** | [test_changelog.py](../tools/test_changelog.py) «issue_188_ak4_…» (3 Tests) | 21.11.2026 ok |
| #188/AK5 | Die Prüfung läuft in `make test-quiet` und im GitHub-Lauf (Job `english` oder ein eigener Job). | ☑ | **gilt** | [test_changelog.py](../tools/test_changelog.py) «issue_188_ak5_…» | 21.11.2026 ok: `make test-quiet` lokal, Lauf [44922524561](https://github.com/ingen63/VivaPlan/actions/runs/44922524561) |
| #188/AK6 | Ein Skript in `tools/` erzeugt aus den vier Dateien den Text für den Release einer Version: Englisch zuerst und offen; … | ☑ | **gilt** | [test_changelog.py](../tools/test_changelog.py) «issue_188_ak6_…» (6 Tests) | 21.11.2026 ok (Entwurf v1.0.0-beta.2 trägt den Text) |
| #188/AK7 | `pakete.yml` setzt diesen Text als Beschreibung des Release-Entwurfs. Der Paketbau bricht ab, wenn die Version des Tags in einer der … | ☑ | **gilt** (dazu der Titel, Kommentar im Issue) | [test_changelog.py](../tools/test_changelog.py) «issue_188_ak7_…» | 17.12.2026 ok (Release v1.0.0-rc.3, Lauf 49080143834: Text gleich `changelog.py notes`) |
| #188/AK8 | `docs/ENTWICKLUNG.md` beschreibt den Ablauf pro Release: deutschen Eintrag schreiben, übersetzen, prüfen, taggen. | ☑ | **gilt** | [test_changelog.py](../tools/test_changelog.py) «issue_188_ak8_…» | 21.11.2026 ok |

### #190 13. AHV-Rente im Dezember

[Issue #190](https://github.com/ingen63/VivaPlan/issues/190) · geschlossen · Umsetzung: 44a0619

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #190/AK1 | Die rechtliche Grundlage (Gesetz, Beginn, Höhe) ist im Issue mit Quelle festgehalten, bevor die Umsetzung beginnt. | ☑ | **gilt** | – | 21.11.2026 ok (Kommentar mit Quellen im Issue) |
| #190/AK2 | Im Dezember jedes Jahres ab 2026 wird zusätzlich zur AHV-Rente des Monats eine 13. Rente in gleicher Höhe ausbezahlt; … | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_190_ak2_…» | 21.11.2026 ok |
| #190/AK3 | Beginnt die AHV im Laufe eines Jahres, ist die Höhe der 13. Rente in diesem Jahr nach der gesetzlichen Regel entschieden … | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_190_ak3_…» (2) | 21.11.2026 ok (anteilig, 1'260) |
| #190/AK4 | Für Ehepaare ist entschieden und getestet, ob und wie der Plafond (`ahvCoupleCap`) für die 13. Rente gilt; … | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_190_ak4_…» (2) | 21.11.2026 ok (2'205 + 945, keine zweite Deckelung) |
| #190/AK5 | Referenztest mit Handrechnung in `crates/engine/tests/reference.rs`; jede Änderung der Golden-Dateien ist im Issue begründet. | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_190_…», `golden.rs` | 21.11.2026 ok (Golden 02–04, Begründung im Issue) |
| #190/AK6 | Jahreswerte zeigen die 13. Rente im Dezember im AHV-Einkommen. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK6» | 21.11.2026 ok |
| #190/AK7 | Hilfe (Abschnitt AHV, vier Sprachen), `docs/BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | – | 21.11.2026 ok (Durchsicht) |
| #190/AK8 | Das Eingabefeld «Rente pro Monat bei Bezugsbeginn» zeigt einen Hinweis, welcher Betrag gemeint ist: … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK8» | 21.11.2026 ok |
| #190/AK9 | Der Monatsanteil wird auf Rappen, die Summe im Dezember kaufmännisch auf ganze Franken gerundet (Kommentar). | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_190_ak9_…» | 21.11.2026 ok |
| #190/AK10 | Endet die Simulation vor Dezember, wird für dieses Jahr keine 13. Rente ausbezahlt (Kommentar). | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_190_ak10_…» | 21.11.2026 ok |
| #190/AK11 | Eine 13. Rente gibt es erst ab Dezember 2026, auch wenn die Simulation früher beginnt (Kommentar). | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_190_ak11_…» | 21.11.2026 ok |
| #190/AK12 | Beim Öffnen einer älteren Planung erscheint der Hinweis zur 13. Rente einmalig; Test mit einer alten Datei (Kommentar). | ☑ | **gilt** | [upgrade_api.rs](../crates/engine/tests/upgrade_api.rs) «issue_190_ak12_…», [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK12» | 21.11.2026 ok |

### #191 AHV-Vorbezug und -Aufschub: Kürzung und Zuschlag berechnen

[Issue #191](https://github.com/ingen63/VivaPlan/issues/191) · geschlossen · Umsetzung: e3eed8f, 0477c2e (Nachbesserung Plafond)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #191/AK1 | Die Sätze sind im Issue mit Quelle festgehalten (Merkblatt 3.04, Stand 1.1.2026): … | ☑ | **gilt** | – | 21.11.2026 ok (Kommentar mit Tabellen im Issue) |
| #191/AK2 | Die Sätze stehen an einer Stelle im Rechenkern mit Gültigkeitsjahr und Quelle; ein Test prüft die Tabellenwerte. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak2_…» | 21.11.2026 ok |
| #191/AK3 | Bezug mit 63, Rente 2'520: die App rechnet mit 2'520 − 343 = 2'177.00 pro Monat, auch nach Erreichen von 65. | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak3_…» | 21.11.2026 ok |
| #191/AK4 | Bezug 15 Monate vor 65: Kürzung 8,5 % (Tabelle); Rente 2'000 → 1'830.00. | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak4_…» | 21.11.2026 ok |
| #191/AK5 | Bezug mit 68, Rente 2'520: Zuschlag 17,1 % (431) → 2'951.00; zwischen 65 und 68 keine AHV-Rente. | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak5_…» | 21.11.2026 ok |
| #191/AK6 | Bezug mit 65: Rente unverändert; Golden-Dateien mit AHV-Bezug bei 65 unverändert. | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak6_…», `golden.rs` | 21.11.2026 ok (nur Golden 02 geändert: Person 2 Vorbezug, begründet) |
| #191/AK7 | Die Anpassung gilt je Person nach ihrem eigenen Alter; Plafond, Kürzungsbetrag und Zuschlag folgen dem Gesetz (AK11–AK24). | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak7_…» | 21.11.2026 ok |
| #191/AK8 | Neben dem Eingabefeld steht immer die effektive monatliche AHV-Rente, bei Ehepaaren zusätzlich die Rente nach Plafond und Kürzung/Zuschlag; … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK8» | 21.11.2026 ok (Prozent mit Punkt im Zahlenformat der App) |
| #191/AK9 | Bestehende Planungen: beim Öffnen nicht doppelt gekürzt; Vorgehen entschieden und mit alter Datei getestet (`upgrade.rs`). | ☑ | **gilt** | [upgrade_api.rs](../crates/engine/tests/upgrade_api.rs) «issue_191_ak9_…», [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK9» | 21.11.2026 ok (gerechnet 2'177 statt 2'177.28, Franken-Rundung) |
| #191/AK10 | Hilfe (Abschnitt AHV, vier Sprachen), `docs/BESCHREIBUNG.md` und Spezifikation sind nachgeführt; … | ☑ | **gilt** | – | 21.11.2026 ok (Durchsicht) |
| #191/AK11 | Beide beziehen mit 65: Plafond ab dem 65. der zweiten Person; je 1'890. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak11_…» | 21.11.2026 ok |
| #191/AK12 | Summe unter dem Plafond: A 1'728, B 1'500. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak12_…» | 21.11.2026 ok |
| #191/AK13 | Nicht verheiratet: kein Plafond; A 2'177, B 2'520. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak13_…», [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak7_…» | 21.11.2026 ok |
| #191/AK14 | Vorbezug ohne Anspruch des Ehepartners: Kürzung 343; ab Plafond A 1'547, B 1'890. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak14_…» | 21.11.2026 ok |
| #191/AK15 | Ehepartner wird während des Vorbezugs 65: 2'177, dann 1'633; ab 65 Kürzung 300, A 1'590. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak15_…» | 21.11.2026 ok |
| #191/AK16 | Beide gleichzeitig mit 63: je 1'633, auch nach 65. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak16_…» | 21.11.2026 ok |
| #191/AK17 | Aufschub 3 Jahre, Ehepartner bezieht: B ab dem 65. von A 1'890; A ab 68 2'213; Summe 4'103. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak17_…» | 21.11.2026 ok |
| #191/AK18 | Aufschub 1 Jahr ohne Anspruch des Ehepartners: Zuschlag 131, A 2'651; ab Plafond 2'021 und 1'890. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak18_…» | 21.11.2026 ok |
| #191/AK19 | Bezug weniger als ein Jahr nach 65: kein Zuschlag; die Prüfung warnt. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak19_…», [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak19_…» | 21.11.2026 ok |
| #191/AK20 | Bezug vor 63 oder nach 70 im eigenen Alter: die Prüfung meldet es; höchstens 13,6 % bzw. 31,5 %. | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak20_…» | 21.11.2026 ok |
| #191/AK21 | Teuerung: Rente, Plafond, Kürzungsbetrag und Zuschlag steigen im Januar gleich. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak21_…» | 21.11.2026 ok |
| #191/AK22 | Simulationsstart während oder nach Vorbezug/Aufschub: Monate davor mit den Beträgen beim Start. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak22_…» | 21.11.2026 ok |
| #191/AK23 | Eine Person bezieht nie AHV: die andere wird nie plafoniert. | ☑ | **gilt** | [ahv.rs](../crates/engine/src/ahv.rs) «issue_191_ak23_…» | 21.11.2026 ok |
| #191/AK24 | 13. Rente auf den ausbezahlten Renten nach Plafond, Kürzung und Zuschlag (Fall AK14: 3'437). | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_191_ak7_…» | 21.11.2026 ok |

### #192 Anforderungsbezug: Kennungslisten erkennen und verwaiste Kennungen melden

[Issue #192](https://github.com/ingen63/VivaPlan/issues/192) · geschlossen · Umsetzung: 7e93347

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #192/AK1 | `#98/AK1–AK3` zählt für AK1, AK2 und AK3; `#76/AK1, AK3` für AK1 und AK3; `#85/AK1 und AK2` für beide; `issue_53_ak4_ak5` … | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) «test_issue_192_ak1_…» | 21.11.2026 ok (433 statt 382 Kriterien mit Test) |
| #192/AK2 | In `e2e/` zählt ein Testname «AK3, AK9» innerhalb von `test.describe("… (#170)")` weiterhin für beide. | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) «test_issue_192_ak2_…» | 21.11.2026 ok |
| #192/AK3 | Die Übersichtsseite listet verwaiste Kennungen (Issue oder Kriterium existiert nicht) mit Fundstelle; Issue `#0` … | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) «test_issue_192_ak3_…» (2) | 21.11.2026 ok (am echten Stand keine) |
| #192/AK4 | Tests in `tools/report/test_report.py` für jedes Beispiel oben. | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) «test_issue_192_…» | 21.11.2026 ok (Durchsicht; 26 Tests grün) |
| #192/AK5 | `docs/TESTS.md` beschreibt die erkannten Schreibweisen. | ☑ | **gilt** | – | 21.11.2026 ok (Durchsicht) |
| #192/AK6 | Ein per Kommentar nachgetragenes Kriterium zählt als vorhanden; Beispiel #69/AK8 und #170/AK9 sind nicht verwaist. … | ☑ | **gilt** | [test_report.py](../tools/report/test_report.py) «test_issue_192_ak6_…» | 21.11.2026 ok (am echten Stand nicht verwaist) |

### #193 Verwaiste Kennungen #69/AK8 und #170/AK9 zuordnen

[Issue #193](https://github.com/ingen63/VivaPlan/issues/193) · geschlossen · Umsetzung: keine Dateiänderung (Entscheid im Issue)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #193/AK1 | `#69/AK8`: Für die Fundstellen `crates/engine/tests/strategy.rs` …, `strategy.rs`, `library.rs` und `e2e/ui-start.spec.js` ist entschieden, … | ☑ | **gilt** | [strategy.rs](../crates/engine/tests/strategy.rs) «issue_69_ak8_…» (2), [ui-start.spec.js](../e2e/ui-start.spec.js) «#69/AK8: …» | 21.11.2026 ok: Entscheid «per Kommentar bereits nachgetragen» im Issue; Tests grün |
| #193/AK2 | `#170/AK9`: dasselbe für `crates/app/src/main.rs` (Test `issue_170_ak9_language_menu_entries`) und `e2e/ui-sprache.spec.js` (zwei Tests). | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) «issue_170_ak9_…» (2), [ui-sprache.spec.js](../e2e/ui-sprache.spec.js) «AK9» (2) | 21.11.2026 ok: Entscheid im Issue; Tests grün |
| #193/AK3 | Danach findet der Anforderungsbezug (`make report`, mit #192) keine verwaiste Kennung ausser `#0`. | ☑ | **gilt** | `tools/report/report.py` | 21.11.2026 ok: «Verwaiste Kennungen (0)» |
| #193/AK4 | Alle Tests bleiben grün; geändert werden nur Kennungen, Kommentare und Testnamen. | ☑ | **gilt** | `make test-quiet`, e2e gezielt | 21.11.2026 ok: keine Änderung, 789 Rust-Tests und 5 e2e-Tests grün |

### #194 Wertänderung der Liegenschaften im Hauptbuch unabhängig prüfen

[Issue #194](https://github.com/ingen63/VivaPlan/issues/194) · geschlossen · Umsetzung: 933c1e4

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #194/AK1 | Ein Test rechnet die Wertänderung eines Monats unabhängig nach und vergleicht `ledger.revaluation` auf 0.01 CHF. Beispiel: … | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «issue_194_ak1_…» | 21.11.2026 ok |
| #194/AK2 | `value_and_fix_costs_inflation_are_independent` prüft den hergeleiteten Wert: Wert 500'000, Teuerung 10 % p. a., Januar 2031 = … | ☑ | **gilt** | [reference.rs](../crates/engine/tests/reference.rs) «value_and_fix_costs_inflation_are_independent» | 21.11.2026 ok |
| #194/AK3 | Ein Wert, der die Teuerung doppelt anwendet (`base × infl_idx²` in `worth()`), lässt beide Tests fehlschlagen; im Issue mit … | ☑ | **gilt** | kein Test (vorübergehende Änderung, Beleg im Issue) | 21.11.2026 ok: beide Tests rot, Änderung rückgängig |
| #194/AK4 | Rechenergebnisse und Golden-Dateien bleiben unverändert (es ändern sich nur Tests). | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs) | 21.11.2026 ok (Commit ändert nur `reference.rs`) |

### #195 Golden-Zahlen im Workflow vergleichen

[Issue #195](https://github.com/ingen63/VivaPlan/issues/195) · geschlossen · Umsetzung: 8b36be7

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #195/AK1 | Der Push-Lauf von `test-quality.yml` vergleicht die Golden-Dateien mit dem Stand vor dem Push (`tools/golden_numbers.py --base …`) … | ☑ | **gilt** | Job `golden` in [test-quality.yml](../.github/workflows/test-quality.yml); [test_golden_numbers.py](../tools/test_golden_numbers.py) «test_issue_195_ak3_changed_monthly_value_without_reason_fails» (Pfad in der Ausgabe) | 21.11.2026 ok: Schritt lokal in einem Klon nachgestellt (Zusammenfassung mit `05-immobilie-hypothek.single.records[1].age`), actionlint ohne Befund; echter Lauf nach dem nächsten Push steht aus |
| #195/AK2 | Ändern sich Zahlen, schlägt der Lauf fehl, ausser die Commit-Nachricht eines der gepushten Commits begründet die Änderung … | ☑ | **gilt** | [test_golden_numbers.py](../tools/test_golden_numbers.py) «test_issue_195_ak2_…» (2), «test_issue_195_ak3_…» (6) | 21.11.2026 ok: Regel `Golden: #Nr Begründung` (Kommentar im Issue); im Klon ohne Zeile Code 1, mit Zeile Code 0 |
| #195/AK3 | Beispiel: Ein Commit, der in `05-immobilie-hypothek.json` nur einen Monatswert ändert, lässt den Lauf ohne Begründung fehlschlagen; … | ☑ | **gilt** | [test_golden_numbers.py](../tools/test_golden_numbers.py) «test_issue_195_ak3_…» | 21.11.2026 ok: Tests im Kleinen; im Klon mit der echten Datei nachgestellt |
| #195/AK4 | `tools/test_golden_numbers.py` läuft im Workflow. | ☑ | **gilt** | Job `golden`, Schritt «Tests des Prüfskripts» | 21.11.2026 ok (Durchsicht; 12 Tests lokal grün) |
| #195/AK5 | `docs/TESTS.md` (Abschnitt Golden) und `CLAUDE.md` (Regel zu Golden-Dateien) nennen die Prüfung. | ☑ | **gilt** | [TESTS.md](TESTS.md) Zeile 5c, [CLAUDE.md](../CLAUDE.md) Abschnitt Tests | 21.11.2026 ok (Durchsicht) |

### #196 Schalter «Immobilien nie verkaufen»

[Issue #196](https://github.com/ingen63/VivaPlan/issues/196) · geschlossen · Umsetzung: 02a5e37

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #196/AK1 | Der Reiter «Immobilien» hat oben den Schalter «Immobilien nie verkaufen» (Standard: aus). Er gilt für alle Immobilien der … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK1» (#196); [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_196_ak1_…» | 21.11.2026 ok |
| #196/AK2 | Ist der Schalter an, sind alle übrigen Felder des Reiters (auch Hypotheken und Kosten) grau und nur lesbar. Die Werte … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK2» (#196) | 21.11.2026 ok |
| #196/AK3 | Ist der Schalter an, verkauft der Rechenkern keine Immobilie: kein geplanter Verkauf, kein Notverkauf, kein Verkauf wegen … | ☑ | **gilt** | [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_196_ak3_…» (4) | 21.11.2026 ok |
| #196/AK4 | Ein geplanter Kauf, der nicht an einen Verkauf gebunden ist, findet auch bei eingeschaltetem Schalter statt. Käufe «nach … | ☑ | **gilt** | [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_196_ak4_…» | 21.11.2026 ok |
| #196/AK5 | Reicht das liquide Vermögen nicht mehr, zählt der Lauf als «Vermögen aufgebraucht» (Ruin), wie ohne Immobilie. Beispiel: … | ☑ | **gilt** | [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_196_ak5_…» (2) | 21.11.2026 ok (Beispielplanung, Bootstrap 200 Läufe) |
| #196/AK6 | Die Prüfung der Planung meldet einen Hinweis, wenn der Schalter an ist und die Planung Verkäufe oder Käufe «nach Verkauf» … | ☑ | **gilt** | [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_196_ak6_…»; [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK6» (#196) | 21.11.2026 ok |
| #196/AK7 | Die Kommandozeile (`run`, `optimize`) rechnet mit dem Schalter aus der Datei. | ☑ | **gilt** | [cli.rs](../crates/cli/tests/cli.rs) «issue_196_ak7_…» | 21.11.2026 ok |
| #196/AK8 | Regressionstest im Rechenkern. Bei ausgeschaltetem Schalter bleiben die Golden-Dateien unverändert. | ☑ | **gilt** | [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_196_ak8_…»; [golden.rs](../crates/engine/tests/golden.rs) | 21.11.2026 ok (Commit ändert keine Golden-Datei) |
| #196/AK9 | Hilfe (Immobilien, Notverkauf) und `docs/BESCHREIBUNG.md` sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 21.11.2026 ok: Hilfe in vier Sprachen, neuer Abschnitt `f-re-never-sell` |

### #197 Entnahmestrategien ohne Optimierung vergleichen

[Issue #197](https://github.com/ingen63/VivaPlan/issues/197) · geschlossen · Umsetzung: 793fdd9

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #197/AK1 | In der Optimierung startet ein Knopf «Strategien vergleichen (ohne Optimierung)» die gewählten Entnahmestrategien mit den … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK1» (#197); [compare_strategies.rs](../crates/engine/tests/compare_strategies.rs) «issue_197_ak1_…» | 22.11.2026 ok |
| #197/AK2 | Die Ergebnistabelle zeigt je Strategie zusätzlich das nominale Endvermögen bei 1, 5, 50, 95 und 99 %, auch nach einer … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK2» (#197); [compare_strategies.rs](../crates/engine/tests/compare_strategies.rs) «issue_197_ak2_…» | 22.11.2026 ok |
| #197/AK3 | Eine Auswahl legt fest, womit verglichen wird: «wie geplant», «Immobilien nie verkaufen» oder «beide». Bei «beide» steht … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK3» (#197); [compare_strategies.rs](../crates/engine/tests/compare_strategies.rs) «issue_197_ak3_…» | 22.11.2026 ok |
| #197/AK4 | Die Kommandozeile kann dasselbe (Vergleich ohne Suche, Auswahl «wie geplant / nie verkaufen / beide»; Namen der Optionen … | ☑ | **gilt** | [cli.rs](../crates/cli/tests/cli.rs) «issue_197_ak4_…»; [optimize.rs](../crates/cli/src/optimize.rs) «issue_197_ak4_…» (2) | 22.11.2026 ok (Optionen `--compare`, `--property planned\|never-sell\|both`; von Hand mit der Beispielplanung) |
| #197/AK5 | Für den Vergleich ohne Optimierung gibt es einen Test mit der Beispielplanung. Die Kennzahlen sind dieselben wie bei `run` … | ☑ | **gilt** | [compare_strategies.rs](../crates/engine/tests/compare_strategies.rs) «issue_197_ak5_…» | 22.11.2026 ok (7 Strategien; von Hand: 50 % gleich wie `run`) |
| #197/AK6 | Hilfe (Optimierung) und `docs/BESCHREIBUNG.md` sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht); Hilfe-Tests [help.rs](../crates/app/tests/help.rs) | 22.11.2026 ok: vier Sprachen, neuer Abschnitt `o-compare` |

### #198 13. AHV-Rente im Netto-Bedarf der 3-Topf-Strategie

[Issue #198](https://github.com/ingen63/VivaPlan/issues/198) · geschlossen · Umsetzung: 7a73566

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #198/AK1 | Ab 2026 zählt im Netto-Bedarf die AHV eines Jahres mit 13. Rente: 13 × Monatsrente. Wird hochgerechnet (Auslöser A), gilt … | ☑ | **gilt** | [buckets_need.rs](../crates/engine/tests/buckets_need.rs) «issue_198_ak1_…», «start_in_march_…» | 22.11.2026 ok |
| #198/AK2 | Beispiel aus `buckets_need.rs`: AHV 2'500 pro Monat, Lebenshaltung 100'000, Wohnen 24'000, PK-Rente 54'000, Steuersatz … | ☑ | **gilt** | [buckets_need.rs](../crates/engine/tests/buckets_need.rs) «issue_198_ak2_…» | 22.11.2026 ok |
| #198/AK3 | Die Einkommenssteuer im Netto-Bedarf rechnet mit dem Jahreseinkommen inklusive 13. Rente, gleich wie die Simulation (#190). | ☑ | **gilt** | [buckets_need.rs](../crates/engine/tests/buckets_need.rs) «issue_198_ak2_…», «earned_income_…» | 22.11.2026 ok |
| #198/AK4 | Ehepaare: Basis ist die plafonierte AHV des Haushalts, ohne zweite Deckelung (wie #190/AK4). | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) «issue_198_ak4_…» | 22.11.2026 ok |
| #198/AK5 | Die Tabelle «3-Topf-Strategie» in den Ergebnissen zeigt bei «AHV» den Wert mit 13. Rente. Ein Oberflächentest prüft das. | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK5» (#198) | 22.11.2026 ok |
| #198/AK6 | Hilfe (Netto-Bedarf, vier Sprachen) und Spezifikation in `docs/ENTWICKLUNG.md` sind nachgeführt; der Vermerk «ohne 13. … | ☑ | **gilt** | kein Test (Durchsicht) | 22.11.2026 ok: Hilfe vier Sprachen, Tooltip, Spezifikation |
| #198/AK7 | Ändern sich Golden-Zahlen, ist das im Issue begründet (Zeile `Golden: #Nr …`). | ☑ | **gilt** | [golden.rs](../crates/engine/tests/golden.rs) | 22.11.2026 ok (keine Golden-Datei geändert) |

### #199 Nicht tragbare Erneuerungen bei «Immobilien nie verkaufen» zählen

[Issue #199](https://github.com/ingen63/VivaPlan/issues/199) · geschlossen · Umsetzung: 2f25184

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #199/AK1 | Jeder Lauf zählt die Erneuerungen, die nur dank «Immobilien nie verkaufen» voll erneuert wurden. Das sind die Fälle mit dem … | ☑ | **gilt** | [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_199_ak1_…» | 22.11.2026 ok |
| #199/AK2 | Die Auswertung vieler Läufe nennt die Zahl der Läufe mit mindestens einer solchen Erneuerung. | ☑ | **gilt** | [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_199_ak2_…»; [batch.rs](../crates/engine/src/batch.rs) «summary_of_no_runs_and_counters» | 22.11.2026 ok |
| #199/AK3 | In den Ergebnissen erscheint die Zahl bei eingeschaltetem Schalter neben dem Notverkauf, als Anzahl Läufe und Anteil. … | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) «AK3» (#199) | 22.11.2026 ok |
| #199/AK4 | Die Kommandozeile (`run`) gibt die Zahl im Bericht und im JSON aus. | ☑ | **gilt** | [cli.rs](../crates/cli/tests/cli.rs) «issue_199_ak4_…» (2) | 22.11.2026 ok (von Hand: Beispielplanung, Bootstrap 200 Läufe, 31 Läufe = 15.5 %) |
| #199/AK5 | Bei ausgeschaltetem Schalter ist die Zahl immer 0. Ist sie 0, fehlt das Feld im Ergebnis-JSON; die Golden-Dateien bleiben … | ☑ | **gilt** | [never_sell.rs](../crates/engine/tests/never_sell.rs) «issue_199_ak5_…», «issue_199_ak2_…»; [golden.rs](../crates/engine/tests/golden.rs) | 22.11.2026 ok (keine Golden-Datei geändert) |
| #199/AK6 | Texte in vier Sprachen. Hilfe (Immobilien nie verkaufen, Ergebnisse) und `docs/BESCHREIBUNG.md` sind nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht); i18n-check; Hilfe-Tests [help.rs](../crates/app/tests/help.rs) | 22.11.2026 ok: vier Sprachen, Hilfe, Beschreibung, Spezifikation |

### #200 Ergebnistabelle der Optimierung ohne waagrechtes Scrollen

[Issue #200](https://github.com/ingen63/VivaPlan/issues/200) · geschlossen · Umsetzung: 0b81624

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #200/AK1 | Die gefundenen Parameter und der Knopf «In Planung übernehmen» stehen je Strategie in einer eigenen Unterzeile über die … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK1» (#200) | 22.11.2026 ok (beide Ziele) |
| #200/AK2 | Die Ergebniskarte der Optimierung ist höchstens 1400 px breit statt 900 px. Die Karte mit den Einstellungen und alle … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK2, AK3» (#200) | 22.11.2026 ok |
| #200/AK3 | Im Abschnitt «Optimierung» ist die rechte Spalte (Vorschau und Prüfung) ausgeblendet, sodass `main` deren Breite bekommt. … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK2, AK3» (#200) | 22.11.2026 ok |
| #200/AK4 | Bei 1440 × 900 px Fenstergrösse zeigt die Tabelle mit fünf Ergebniszeilen (Ausgangslage und vier Strategien) in allen vier … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK4, AK6» (#200) | 22.11.2026 ok (de, en, fr, it; beide Ziele) |
| #200/AK5 | Bei 2560 px Fensterbreite ist die Tabelle höchstens 1400 px breit. | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK5» (#200) | 22.11.2026 ok |
| #200/AK6 | Die Hinweistexte unter der Tabelle bleiben auf eine lesbare Zeilenlänge begrenzt (höchstens 900 px). | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK4, AK6» (#200) | 22.11.2026 ok |
| #200/AK7 | Unter 760 px Fensterbreite bleibt das bisherige Verhalten: Die Tabelle scrollt waagrecht innerhalb der Karte, die Seite … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK7» (#200) | 22.11.2026 ok (700 px) |
| #200/AK8 | Die Textbreiten-Tests (#182) bleiben grün. | ☑ | **gilt** | [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) (#182) | 22.11.2026 ok (16 Tests) |

### #201 Ergebnis der Optimierung speichern und wieder öffnen

[Issue #201](https://github.com/ingen63/VivaPlan/issues/201) · geschlossen · Umsetzung: a36db89

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #201/AK1 | Nach jeder abgeschlossenen Optimierung entsteht automatisch ein Eintrag in «Gespeicherte Ergebnisse», mit Bericht, … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK1» (#201) | 22.11.2026 ok (Abbruch und Fehler ohne Eintrag) |
| #201/AK2 | Der Eintrag ist als Optimierung erkennbar und zeigt in der Liste die beste Strategie, ihre Ruinwahrscheinlichkeit und … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK2» (#201) | 22.11.2026 ok (Optimierung und Strategievergleich, beide Ziele) |
| #201/AK3 | «Öffnen» zeigt das gespeicherte Ergebnis in der breiten Ergebnisansicht mit derselben Tabelle wie im Abschnitt … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK3» (#201) | 22.11.2026 ok |
| #201/AK4 | Nach einem Neustart der App ist der Eintrag noch vorhanden und lässt sich öffnen. | ☑ | **gilt** | [runs.test.js](../e2e/unit/runs.test.js) «#201/AK4» | 22.11.2026 ok (fake-indexeddb; nicht von Hand in der Desktop-App) |
| #201/AK5 | «In Planung übernehmen» aus einem geöffneten Eintrag übernimmt die Parameter in die offene Planung, wenn der … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK5» (#201) | 22.11.2026 ok |
| #201/AK6 | Optimierungen lassen sich nicht mit Simulationen vergleichen. Beim Markieren für den Vergleich werden sie ausgelassen, … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK6» (#201) | 22.11.2026 ok (markierbar zum Löschen, Vergleich zählt nur Simulationen) |
| #201/AK7 | Öffnet man eine Planung, deren Stand zu einem gespeicherten Optimierungsergebnis passt, zeigt der Abschnitt … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK7» (#201) | 22.11.2026 ok |
| #201/AK8 | Ohne IndexedDB (gesperrter Speicher) bleibt das Ergebnis bis zum Schliessen im Arbeitsspeicher, wie bei Simulationen. … | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK8» (#201) | 22.11.2026 ok |
| #201/AK9 | Hilfe und `docs/BESCHREIBUNG.md` beschreiben das Speichern und Öffnen von Optimierungen. | ☑ | **gilt** | kein Test (Durchsicht); Hilfe-Tests [help.rs](../crates/app/tests/help.rs) | 22.11.2026 ok: vier Sprachen, Beschreibung, Spezifikation |

### #202 GitHub-Actions-Verbrauch senken

[Issue #202](https://github.com/ingen63/VivaPlan/issues/202) · geschlossen · Umsetzung: 12c3a2f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #202/AK1 | `mutants-diff` startet nicht mehr nächtlich, sondern einmal pro Woche zu einer festen Zeit (`schedule`). Die übrigen nächtlichen … | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`, `actionlint`) | 29.11.2026 ok: wöchentlicher Lauf 46252251593 nur mit `mutants-diff`; nächtlicher Lauf 46253191203 ohne `mutants-diff`, übrige Jobs liefen |
| #202/AK2 | `mutants-diff` läuft in 4 Teilen (`--shard i/4`) statt in 16. | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`) | 22.11.2026 ok |
| #202/AK3 | Der wöchentliche Lauf mutiert nur die geänderten Zeilen des Rechenkerns (`crates/engine`). Er vergleicht mit dem letzten … | ☑ | **gilt** | kein Test (Durchsicht; Abfrage `gh run list`/`gh run view` lokal gegen vorhandene Läufe) | 29.11.2026 ok: Lauf 46252251593, nur `crates/engine/*.rs`, Basis = Commit vor 7 Tagen (kein früherer grüner Wochenlauf), in der Zusammenfassung; der Lauf selbst rot (Zeitlimit, 15 nicht erkannte Mutanten, Kommentar im Issue) |
| #202/AK4 | Ein Start von Hand mit `nightly` startet `mutants-diff` weiterhin. Bei einem Pull Request bleibt das Verhalten gleich. | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`) | 22.11.2026 ok |
| #202/AK5 | «Installationspakete» baut nur das `.dmg` für macOS, als Start von Hand und durch ein Versions-Tag. Der Release-Entwurf … | ☑ | **gilt** | kein Test (Durchsicht `pakete.yml`, `actionlint`) | 25.11.2026 überholt durch #203: neues Verhalten geprüft (Lauf 45577107168 baut alle drei Plattformen, Release-Entwurf mit allen Paketen) |
| #202/AK6 | `docs/TESTS.md` und die Kommentare in den Workflows beschreiben den neuen Ablauf. Hilfe und Übersicht nennen die Pakete für … | ☑ | **gilt** | kein Test (Durchsicht, `grep`) | 22.11.2026 ok: TESTS, ENTWICKLUNG, BESCHREIBUNG, README; Hilfe nannte nie Pakete |

### #203 Installationspakete für Linux und Windows wieder einschalten

[Issue #203](https://github.com/ingen63/VivaPlan/issues/203) · geschlossen · Umsetzung: 14af567

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #203/AK1 | «Installationspakete» baut wieder .msi/.exe und .deb/.AppImage; .rpm nur ohne Vorabversion. | ☑ | **gilt** | Lauf 45577107168 | 25.11.2026 ok (Pakete gebaut, .rpm bei Vorabversion entfallen) |
| #203/AK2 | Der Rauchtest läuft auf allen drei Systemen. | ☑ | **gilt** | Lauf 45577107168 | 25.11.2026 ok («Rauchtest der App» grün auf allen drei) |
| #203/AK3 | Der Release-Entwurf enthält die Pakete aller drei Systeme. | ☑ | **gilt** | Lauf 45577107168 | 25.11.2026 ok (Entwurf Beta 5 mit .dmg, .mcpb, .msi, .exe, .deb, .AppImage) |
| #203/AK4 | Hilfe, BESCHREIBUNG.md und TESTS.md nennen die Pakete wieder. | ☑ | **gilt** | kein Test | 25.11.2026 ok (Durchsicht) |

### #204 Grenzen der Lebenshaltung bei VPW und Endowment im Vergleich und in der Optimierung zeigen

[Issue #204](https://github.com/ingen63/VivaPlan/issues/204) · geschlossen · Umsetzung: 62d3230

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #204/AK1 | Vergleich und Optimierung führen bei VPW und Endowment Untergrenze und Obergrenze als feste Parameter mit dem Wert der … | ☑ | **gilt** | [optimize_ranges.rs](../crates/engine/tests/optimize_ranges.rs) `issue_204_ak1_…`; [cli.rs](../crates/cli/tests/cli.rs) `issue_204_ak1_…`; [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK1» (#204) | 22.11.2026 ok (App, Kommandozeile mit und ohne `--compare`) |
| #204/AK2 | Eine Grenze von 0 (keine Grenze) wird bei allen fünf Strategien gleich behandelt wie heute bei Fixe Rate und Guardrails. | ☑ | **gilt** | [optimize_ranges.rs](../crates/engine/tests/optimize_ranges.rs) `issue_204_ak2_…`; [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK2» (#204) | 22.11.2026 ok |
| #204/AK3 | Übernehmen einer VPW- oder Endowment-Zeile lässt die Grenzen der Planung unverändert. | ☑ | **gilt** | [optimize_ranges.rs](../crates/engine/tests/optimize_ranges.rs) `issue_204_ak3_…`; [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK3» (#204) | 22.11.2026 ok |
| #204/AK4 | Die Hilfe zur Optimierung nennt bei den Grenzen alle fünf Strategien; heute nennt sie nur Guardrails und Fixe Rate. | ☑ | **gilt** | kein Test (Durchsicht) | 22.11.2026 ok: vier Sprachen, beide Stellen |

### #205 Hinweis in der Ergebnistabelle, wenn die Untergrenze die Ausgaben bestimmt

[Issue #205](https://github.com/ingen63/VivaPlan/issues/205) · geschlossen · Umsetzung: 2e44810

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #205/AK1 | Die Ergebnistabelle (Vergleich und Optimierung, App und Kommandozeile) zeigt je Strategie mit Untergrenze den Anteil der … | ☑ | **gilt** | [optimize.rs](../crates/engine/src/optimize.rs) `issue_205_ak1_…`; [optimize.rs](../crates/cli/src/optimize.rs) `issue_205_ak1_ak2_ak3_…`; [cli.rs](../crates/cli/tests/cli.rs) `issue_197_ak4_cli_…`; [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK1» (#205) | 22.11.2026 ok (App beide Ziele, Kommandozeile `--compare` mit Bootstrap-Pfaden, JSON `floorShare`) |
| #205/AK2 | Ab 50 % dieser Monate steht bei der Strategie ein Hinweis: «Die Untergrenze bestimmt meist die Ausgaben; die Strategie … | ☑ | **gilt** | [optimize.rs](../crates/cli/src/optimize.rs) `issue_205_ak1_ak2_ak3_…`; [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK2» (#205) | 22.11.2026 ok (Grenze 50 % / 49.9 %) |
| #205/AK3 | Strategien ohne Untergrenze (Standard, 3 Töpfe, Grenze 0) zeigen «–» und keinen Hinweis. | ☑ | **gilt** (3 Töpfe mit Guardrails hat eine Untergrenze, Kommentar im Issue) | [optimize.rs](../crates/engine/src/optimize.rs) `issue_205_ak3_…`; [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK3» (#205) | 22.11.2026 ok |
| #205/AK4 | Beispiel: Vermögen 300'000, Renten 3'000 pro Monat, Ausgaben 9'000 pro Monat, Untergrenze 80 %, fixe Renditen. Bei Fixe … | ☑ | **gilt** | [optimize.rs](../crates/engine/src/optimize.rs) `issue_205_ak1_ak4_…`, `issue_205_ak4_…` | 22.11.2026 ok (100 %; bei 3'000'000 im ersten Jahr 0 %) |
| #205/AK5 | Hilfe (Optimierung, Grenzen der Lebenshaltung) und Beschreibung erklären die Kennzahl. | ☑ | **gilt** | kein Test (Durchsicht) | 22.11.2026 ok: vier Sprachen, 40-optimierung und 30-entnahme; BESCHREIBUNG.md |
| #205/AK6 | Ein gespeichertes Optimierungsergebnis (#201) zeigt die Kennzahl nach dem Öffnen wieder. | ☑ | **gilt** (vor #205 gespeichert: «–», Kommentar im Issue) | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «AK6» (#205) | 22.11.2026 ok |

### #206 Kommandozeile im Installationspaket mit dem Datenordner der App

[Issue #206](https://github.com/ingen63/VivaPlan/issues/206) · geschlossen · Umsetzung: a5484e8

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #206/AK1 | Das Paket enthält das Programm `vivaplan` neben `vivaplan-app` (nach Kommentar: alle drei Systeme). | ☑ | **gilt** | `pakete.yml` Schritt «Kommandozeile im Paket» | 25.11.2026 ok (Lauf 45577107168: .deb mit `usr/bin/vivaplan`, Installer mit `vivaplan.exe`, .app mit `vivaplan`; `--version` auf allen drei) |
| #206/AK2 | Ohne `--library`/`--data-dir` nimmt die Kommandozeile den Datenordner der App; `--data-dir` übersteuert. | ☑ | **gilt** | `issue_206_ak2_…` (CLI, Rechenkern, App) | 24.11.2026 ok (Test grün) |
| #206/AK3 | Grenzen aus den Einstellungen wirken gleich wie in der App. | ☑ | **gilt** | `issue_206_ak3_settings_give_the_same_result_as_in_the_app` | 24.11.2026 ok (Test grün) |
| #206/AK4 | Eine in der App importierte Reihe ist in der Kommandozeile verwendbar. | ☑ | **gilt** | `issue_206_ak4_series_of_the_app_library` | 24.11.2026 ok (Test grün) |
| #206/AK5 | Fehlt der Datenordner, eingebaute Reihen und Standardgrenzen, einmal gemeldet. | ☑ | **gilt** | `issue_206_ak5_…` | 24.11.2026 ok (Test grün) |
| #206/AK6 | Die Referenz in der Hilfe nennt den Pfad des Programms je Betriebssystem. | ☑ | **gilt** | – | 24.11.2026 ok (Durchsicht, vier Sprachen; Windows-Pfad aus NSIS-Vorlage, auf Windows nicht nachgeprüft) |

### #207 Kommandozeile für KIs: JSON-Ausgabe und Werte per Feldpfad ändern

[Issue #207](https://github.com/ingen63/VivaPlan/issues/207) · geschlossen · Umsetzung: 147c34e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #207/AK1 | `run`, `optimize`, `validate` und `bench` geben mit `--json` ein festes, dokumentiertes Format auf die Standardausgabe aus. | ☑ | **gilt** | [cli.rs](../crates/cli/tests/cli.rs) `issue_207_ak1_…`; [report.rs](../crates/engine/src/report.rs) `issue_207_ak1_…` (2 Tests) | 22.11.2026 ok (vier Befehle und `diff`; Format in der Hilfe «Ausgabe als JSON», vier Sprachen) |
| #207/AK2 | `vivaplan set <plan> <pfad>=<wert> …` setzt Werte über die Feldpfade der Prüfmeldungen. Ein unbekannter Pfad oder ein … | ☑ | **gilt** | [fieldpath.rs](../crates/engine/src/fieldpath.rs) `issue_207_ak2_…` (2 Tests); [cli.rs](../crates/cli/tests/cli.rs) `issue_207_ak2_ak3_…` | 22.11.2026 ok (keine Änderung, keine Datei bei Fehler) |
| #207/AK3 | Ohne `-o` schreibt `set` eine neue Datei neben der alten. Eine vorhandene Datei wird nur mit `--overwrite` ersetzt, … | ☑ | **gilt** (nächste freie Nummer `plan-1.vplan` …, Entscheid im Issue vom 22.11.2026) | [cli.rs](../crates/cli/tests/cli.rs) `issue_207_ak2_ak3_…` | 22.11.2026 ok (`-o`, `--overwrite`, `.bak`) |
| #207/AK4 | `vivaplan diff <a> <b>` listet je Unterschied Feldpfad, alten und neuen Wert. | ☑ | **gilt** | [fieldpath.rs](../crates/engine/src/fieldpath.rs) `issue_207_ak4_…`; [cli.rs](../crates/cli/tests/cli.rs) `issue_207_ak4_…` | 22.11.2026 ok (Text und `--json`) |
| #207/AK5 | Die JSON-Ausgabe von `run` bleibt an der Beispielplanung unter 20'000 Zeichen. | ☑ | **gilt** | [report.rs](../crates/engine/src/report.rs) `issue_207_ak5_…` | 22.11.2026 ok (6 212 Zeichen mit 8 Variationen; 200 Pfade ebenfalls darunter) |
| #207/AK6 | Die Prüfung von Pfad und Typ liegt im Rechenkern (`api`), nicht in der Kommandozeile. | ☑ | **gilt** | [api.rs](../crates/engine/src/api.rs) `issue_207_ak6_…` | 22.11.2026 ok (`api::set_fields` → `engine::fieldpath`) |
| #207/AK7 | (Kommentar) Feldpfade erlauben einen Zeitpunkt in Verläufen: `@<meilenstein>`, `@age:<n>`, `@<JJJJ-MM>` wählt die Stufe … | – | **gilt** | [fieldpath.rs](../crates/engine/src/fieldpath.rs) `issue_207_ak7_…` (2 Tests) | 22.11.2026 ok (bestehende Stufe geändert, sonst neue Stufe; konstanter Wert wird zeitabhängig) |

### #209 Jahreswerte, Kurzfassung und Vergleich im Rechenkern

[Issue #209](https://github.com/ingen63/VivaPlan/issues/209) · geschlossen · Umsetzung: aa98d49

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #209/AK1 | `api` liefert Jahreswerte, Kennzahlen mit Ergebnis in Worten und den Vergleich mehrerer Ergebnisse. | ☑ | **gilt** (Befund strukturiert statt Text, nach Kommentar) | [tests/digest.rs](../crates/engine/tests/digest.rs) `issue_209_ak1_…` (6 Tests), Vertragstest #142, `command_sweep` (#221) | 24.11.2026 ok (Test grün) |
| #209/AK2 | Die Oberfläche nutzt diese Funktionen; `yearly` und der Rechenteil von `compareRuns` in `app.js` entfallen. | ☑ | **gilt** | [ui-kurzfassung.spec.js](../e2e/ui-kurzfassung.spec.js) `AK2` | 24.11.2026 ok (Test grün) |
| #209/AK3 | Die Anzeige der Beispielplanung ist unverändert (Oberflächentest). | ☑ | **gilt** | [ui-kurzfassung.spec.js](../e2e/ui-kurzfassung.spec.js) `AK3`, Referenz `e2e/fixtures/issue-209-display.json` | 24.11.2026 ok (Test grün; einzige Abweichung «-0» → «0», alter Darstellungsfehler) |
| #209/AK4 | Die Golden-Dateien ändern nicht. | ☑ | **gilt** | `golden_masters`, `issue_209_ak4_…` | 24.11.2026 ok (Golden unverändert, Test grün) |

### #211 MCP-Server: Simulation und Optimierung mit Fortschritt und Abbruch

[Issue #211](https://github.com/ingen63/VivaPlan/issues/211) · geschlossen · Umsetzung: 832adf8 · Kriterien AK1, AK3, AK4 zu Arbeitsbeginn umformuliert (Kommentar im Issue)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #211/AK1 | `simulation_run` und `evaluate` arbeiten wie in Abschnitt 5 des Konzepts; die Schätzung liefern die Werkzeuge selbst. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_211_ak1_simulation_run_and_evaluate`; Unit-Tests in `crates/cli/src/mcp/compute.rs` `issue_211_ak1_…` (2) | 24.11.2026 ok (über stdio: Ergebnis in der Sitzung, `result_get`, Befund aus `api::digest`, Haftungsausschluss, Eingabefehler als Werkzeugfehler) |
| #211/AK2 | Lange Rechnungen melden Fortschritt und lassen sich abbrechen. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_211_ak2_progress_and_cancel_of_simulation_run`, `…_of_evaluate` | 24.11.2026 ok (`notifications/progress` steigend mit Token, `notifications/cancelled` mitten in der Rechnung ohne Antwort, zweite Rechnung abgelehnt, Ende der Eingabe bricht ab) |
| #211/AK3 | Ab 60 s geschätzter Dauer startet die Rechnung nur mit `"confirm": true`. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_211_ak3_confirmation_from_60_seconds` | 24.11.2026 ok (beide Werkzeuge: `needsConfirmation` mit Schätzung, kein Ergebnis) |
| #211/AK4 | Die Kennzahlen stimmen mit `api::run` bzw. `api::evaluate` überein. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_211_ak4_key_figures_as_api_run_and_evaluate` | 24.11.2026 ok (Kurzfassung und Varianten gleich bis auf die letzte Stelle beim Einlesen von JSON, rel. 1e-12) |

### #212 MCP-Server: Ändern, Rückgängig, Vergleichen, Speichern

[Issue #212](https://github.com/ingen63/VivaPlan/issues/212) · geschlossen · Umsetzung: a599872 · Kriterium AK1 zu Arbeitsbeginn umformuliert (Kommentar im Issue)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #212/AK1 | `plan_set`, `plan_changes`, `plan_undo` und `plan_apply` (Variante eines `evaluate`-Ergebnisses nach Rang übernehmen) arbeiten wie in Abschnitt 5 und 7 des Konzepts; Vergleich und Optimierung laufen über `evaluate` (#211). | ☑ | **gilt** | Unit-Tests in `crates/cli/src/mcp/edit.rs` `issue_212_ak1_…` (3); [mcp.rs](../crates/cli/tests/mcp.rs) `issue_212_ak1_ak2_change_undo_and_save_over_stdio` | 24.11.2026 ok (alter/neuer Wert, alles oder nichts, Änderungsliste, Rückgängig, Übernehmen aus echtem `evaluate` über stdio) |
| #212/AK2 | `plan_save` hält die Regeln 1 bis 6 aus Abschnitt 7 ein; jede Regel hat einen Test. | ☑ | **gilt** | `issue_212_ak2_rule1_…` bis `issue_212_ak2_rule6_…` in `edit.rs`; [mcp.rs](../crates/cli/tests/mcp.rs) `issue_212_ak1_ak2_…`, `issue_212_ak2_ak3_…` | 24.11.2026 ok (je Regel ein Test; Rückfrage `elicitation/create` ablehnen und annehmen über stdio) |
| #212/AK3 | `--read-only` entfernt `plan_save` aus der Werkzeugliste. | ☑ | **gilt** | `issue_212_ak3_read_only_without_plan_save`; [mcp.rs](../crates/cli/tests/mcp.rs) `issue_212_ak2_ak3_read_only_and_released_folders_over_stdio` | 24.11.2026 ok (`tools/list` ohne `plan_save`, Aufruf ist Protokollfehler) |

### #214 Messebene: Kennzahlen frei zusammensetzen, im Strom gerechnet

[Issue #214](https://github.com/ingen63/VivaPlan/issues/214) · geschlossen · Umsetzung: 2955114

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #214/AK1 | Eine Kennzahl besteht aus Grösse, nominal/real, Zeitfenster, Reduktion je Pfad und Aggregation über Pfade. | ☑ | **gilt** | `issue_214_ak1_…` (6 Tests) | 24.11.2026 ok (Test grün; Fehler gesammelt als Liste) |
| #214/AK2 | Die Kennzahlen werden während der Simulation gesammelt, ohne Monatsaufzeichnung. | ☑ | **gilt** | `issue_214_ak2_…` | 24.11.2026 ok (Test grün) |
| #214/AK3 | `evaluate` und `batch::summarize` lassen sich so ausdrücken und ergeben exakt dieselben Werte wie heute (Golden). | ☑ | **gilt** | `issue_214_ak3_…`, Golden | 24.11.2026 ok (bitgenauer Vergleich, 5 Strategien und 3 Golden-Planungen; Golden-Dateien unverändert) |
| #214/AK4 | Beispiel: Median, P10 und Mittel des realen Konsums für die Jahre 1–15 ab Pensionierung; ganze Laufzeit gleich wie `optimize --compare`. | ☑ | **gilt** | `issue_214_ak4_…` | 24.11.2026 ok (Test grün) |
| #214/AK5 | Wahrscheinlichkeiten kommen mit Standardfehler. | ☑ | **gilt** | `issue_214_ak5_…` | 24.11.2026 ok (Test grün) |
| #214/AK6 | Kommandozeile `run --metric <json>` (mehrfach), Ausgabe in `--json`; Referenz in der Hilfe nachgeführt. | ☑ | **gilt** | CLI-Test `issue_214_ak6_…` | 24.11.2026 ok (Test grün; Hilfe «Eigene Kennzahlen» de, en, fr, it, Beispiele von Hand ausgeführt) |

### #215 Renditepfade für mehrere Varianten wiederverwenden

[Issue #215](https://github.com/ingen63/VivaPlan/issues/215) · geschlossen · Umsetzung: 50fa01d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #215/AK1 | Variationen erzeugen jeden Pfad einmal und rechnen alle Kombinationen darauf. | ☑ | **gilt** | [batch.rs](../crates/engine/src/batch.rs) `issue_215_ak1_…` | 22.11.2026 ok (`PathCache`: gleiche Pfad-Eingaben einmal erzeugt, andere `seed` neu; Hauptlauf verwendet sie mit) |
| #215/AK2 | Die Optimierung verwendet die Pfade über alle Bewertungen einer Suche wieder, entweder als Zwischenspeicher oder mit … | ☑ | **gilt** | [batch.rs](../crates/engine/src/batch.rs) `issue_215_ak2_…`; [optimize.rs](../crates/engine/src/optimize.rs) `issue_215_ak2_…` (2 Tests) | 22.11.2026 ok (`batch::prepare` für Such-, Prüf- und Vergleichspfade; Suche und Vergleich bitgleich zu ohne Zwischenspeicher) |
| #215/AK3 | Die Ergebnisse sind bitgleich zu vorher: Golden-Dateien unverändert, und ein Test vergleicht Variationen und … | ☑ | **gilt** | [path_reuse.rs](../crates/engine/tests/path_reuse.rs) `issue_215_ak3_…` (2 Tests, vor der Umstellung grün); `golden::*` | 22.11.2026 ok (Golden-Dateien im Commit unverändert; Fingerabdrücke von `variants_bench` vorher und nachher gleich) |
| #215/AK4 | Bei 8 Varianten auf parametrischen Pfaden braucht die Rechnung höchstens die halbe Zeit wie vorher. Gemessen wird auf … | ☑ | **gilt** | [variants_bench.rs](../crates/engine/examples/variants_bench.rs) (Messprogramm, kein Test) | 22.11.2026 ok: M1 Pro, 1 Kern, 1000 Pfade, bestes von 5: Variationen 2143 → 1038 ms (48 %); Strategievergleich 2036 → 1082 ms (53 %, nur Hinweis) |
| #215/AK5 | Der Speicherbedarf für zwischengespeicherte Pfade ist begrenzt (Obergrenze dokumentiert). Darüber wird ohne … | ☑ | **gilt** (512 MB, Entscheid im Issue vom 22.11.2026) | [batch.rs](../crates/engine/src/batch.rs) `issue_215_ak5_…`, `issue_215_ak2_prepare_…` | 22.11.2026 ok (`PATH_CACHE_BYTES`, `docs/ENTWICKLUNG.md`; darüber Erzeugung im Lauf) |

### #216 Experiment-Aufruf: Änderungen, Variationsraum, Nebenbedingungen und Ziel in einem Aufruf

[Issue #216](https://github.com/ingen63/VivaPlan/issues/216) · geschlossen · Umsetzung: 5561762

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #216/AK1 | Schema des Experiments in `schema_json()`; ungültiges Experiment ergibt Meldungen (Pfad, Grund, gültige Werte), nichts gerechnet. | ☑ | **gilt** | `issue_216_ak1_…` (2 Tests) | 24.11.2026 ok (Test grün; Pfade und gültige Werte in den Meldungen) |
| #216/AK2 | `set` und `vary` mit allen Feldpfaden nach #207, mit Zeitpunkt, als Liste, Bereich oder Gruppe; Gruppen nicht kombiniert. | ☑ | **gilt** | `issue_216_ak2_…` | 24.11.2026 ok (Test grün; Variante gleich wie `set` + `measure`) |
| #216/AK3 | Gekoppelte Werte `{"path", "follows", "offset"}`. | ☑ | **gilt** | `issue_216_ak3_…` | 24.11.2026 ok (Test grün) |
| #216/AK4 | Nebenbedingungen `{"metric", "op", "value"}`; Ziel `maximize`/`minimize` oder gewichtete Liste. | ☑ | **gilt** | `issue_216_ak4_…` | 24.11.2026 ok (Test grün) |
| #216/AK5 | Raster oder Mustersuche, zweistufig mit Marge, Bestätigung der besten k auf unabhängigen Pfaden; beide Werte im Ergebnis. | ☑ | **gilt** | `issue_216_ak5_…` | 24.11.2026 ok (Test grün; Startwert + 7919) |
| #216/AK6 | Rangliste mit Werten, Kennzahlen, Standardfehlern, Hinweis «am Rand des Rasters», vollständiges Experiment mit Version und Startwert. | ☑ | **gilt** | `issue_216_ak6_…` | 24.11.2026 ok (Test grün) |
| #216/AK7 | Dauer geschätzt; Fortschritt und Abbruch; ab 60 s nur mit Bestätigung. | ☑ | **gilt** | `issue_216_ak7_…` (3 Tests, CLI 1 Test) | 24.11.2026 ok (Test grün; CLI bricht ohne `--yes` ab) |
| #216/AK8 | Variationen, Optimierung und Strategievergleich als Experiment mit denselben Zahlen. | ☑ | **gilt** | `issue_216_ak8_…` (3 Tests) | 24.11.2026 ok (Test grün; bitgleich) |
| #216/AK9 | `vivaplan evaluate <plan> <experiment.json> [--json]`, Ausgabe unter 20'000 Zeichen. | ☑ | **gilt** | CLI `issue_216_ak9_…` | 24.11.2026 ok (Test grün) |
| #216/AK10 | Beispiel mit 30 Varianten, Rangliste, beste bestätigt. | ☑ | **gilt** | `issue_216_ak10_…` | 24.11.2026 ok (Test grün) |
| #216/AK11 | Hilfe-Referenz beschreibt Experiment und Ergebnis mit Beispielen. | ☑ | **gilt** | Hilfe `ref-experiment` | 24.11.2026 ok (vier Sprachen; i18n-check ohne Befund) |

### #217 Verlaufsformen linear, table und factor

[Issue #217](https://github.com/ingen63/VivaPlan/issues/217) · geschlossen · Umsetzung: e5446b4

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #217/AK1 | `linear`: von a zu t1 auf b zu t2; Zeitpunkte als Datum, Alter oder Meilenstein. | ☑ | **gilt** | `issue_217_ak1_…` | 24.11.2026 ok (Test grün; ungültige Stützpunkte gemeldet) |
| #217/AK2 | `table`: Stützpunkte nach Alter oder Datum, linear oder Treppe. | ☑ | **gilt** | `issue_217_ak2_…` | 24.11.2026 ok (Test grün) |
| #217/AK3 | `factor`: Grundwert mal Verlauf. | ☑ | **gilt** | `issue_217_ak3_…` | 24.11.2026 ok (Test grün; gleich wie entsprechende Treppe) |
| #217/AK4 | Neue Formen für alle Verlaufsfelder; Schema, Prüfung, Upgrade nachgeführt. | ☑ | **gilt** | `issue_217_ak4_…` | 24.11.2026 ok (Test grün; Speichern/Laden) |
| #217/AK5 | Aktienanteil `linear` 0.9 mit 55 → 0.5 mit 65 ergibt mit 60 den Wert 0.7. | ☑ | **gilt** | `issue_217_ak5_…` | 24.11.2026 ok (Test grün, auch in der Simulation) |
| #217/AK6 | Bestehende Planungen rechnen unverändert (Golden). | ☑ | **gilt** | `golden_masters` | 24.11.2026 ok (Golden unverändert) |
| #217/AK7 | Hilfe und Beschreibung nachgeführt (Editor ausgelagert nach #243). | ☑ | **gilt** (nach Kommentar) | e2e lesende Anzeige im Editor | 24.11.2026 ok (Hilfe vier Sprachen, BESCHREIBUNG; Editor zeigt die Formen lesend) |

### #218 Kennlinien: Parameter abhängig vom Zustand

[Issue #218](https://github.com/ingen63/VivaPlan/issues/218) · geschlossen · Umsetzung: 535c968

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #218/AK1 | Zustandsgrössen `age`, `liquidReal`, `withdrawalRate`, `fundedRatio`, `stockReturn12m`, `drawdown`, in Hilfe und Schema definiert. | ☑ | **gilt** | `issue_218_ak1_…` | 24.11.2026 ok (Test grün; Hilfe vier Sprachen; Deckungsgrad ohne Abzinsung, nach Kommentar) |
| #218/AK2 | `wealth.stockShare` als Kennlinie, ausgewertet beim Umschichten (`yearly`/`monthly`). | ☑ | **gilt** | `issue_218_ak2_…`, e2e lesende Anzeige | 24.11.2026 ok (Test grün) |
| #218/AK3 | Stützpunkte [[0.02, 0.8], [0.06, 0.4]] über `withdrawalRate`: 4 % ergibt 0.6. | ☑ | **gilt** | `issue_218_ak3_…` | 24.11.2026 ok (Test grün, in der Simulation) |
| #218/AK4 | Ohne Kennlinie unverändert (Golden), Rechenzeit im Messrauschen. | ☑ | **gilt** | Golden, `variants_bench` | 24.11.2026 ok (Golden unverändert, bitgleich; variations 1086–1097 → 1056–1075 ms, compare 1243–1255 → 1202–1220 ms) |
| #218/AK5 | Hilfe nennt die Grenze des parametrischen Modells. | ☑ | **gilt** | – | 24.11.2026 ok (Durchsicht, vier Sprachen) |

### #219 describe: maschinenlesbarer Katalog für KIs

[Issue #219](https://github.com/ingen63/VivaPlan/issues/219) · geschlossen · Umsetzung: 4b43dfb

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #219/AK1 | `vivaplan describe [--json]`: Felder mit Typ, Einheit, Wertebereich und Bedeutung, Zustandsgrössen, Bausteine für Kennzahlen, Formen für Variationsraum und Ziel, drei Beispiel-Experimente, gemessene µs je Lauf. | ☑ | **gilt** | `issue_219_ak1_…` (5 Tests), CLI `issue_219_ak1_…` | 24.11.2026 ok (Test grün; Messung beim Aufruf, Release 0,3 s; Bedeutung der Felder in `describe fields`, nach Kommentar) |
| #219/AK2 | Katalog aus Schema und Code erzeugt; Test schlägt fehl, wenn ein Feld des Schemas fehlt oder ein Feld des Katalogs nicht im Schema steht. | ☑ | **gilt** | `issue_219_ak2_…` (2 Tests) | 24.11.2026 ok (Test grün; Tabellen `UNITS`/`MEANINGS` in beiden Richtungen, Werte echter Planungen) |
| #219/AK3 | Die drei Beispiel-Experimente laufen im Test fehlerfrei. | ☑ | **gilt** | `issue_219_ak3_…` (4 Tests), CLI `issue_219_ak3_…` | 24.11.2026 ok (Test grün; auch über `vivaplan evaluate`) |
| #219/AK4 | Ausgabe unter 20'000 Zeichen; einzelne Abschnitte mit `describe <abschnitt>`. | ☑ | **gilt** | `issue_219_ak4_…`, CLI `issue_219_ak4_…` | 24.11.2026 ok (Test grün; ganz 17'793/17'899, `fields` 18'672/18'872 Zeichen Text/JSON) |

### #220 Auswahlmenu ohne kontrast

[Issue #220](https://github.com/ingen63/VivaPlan/issues/220) · geschlossen · Umsetzung: 1774c54, f78c56c · Kriterien im Klärungskommentar vom 23.11.2026

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #220/AK1 | In den Einstellungen gibt es «Darstellung: System / Hell / Dunkel», Vorgabe «System». Die Wahl wird in den … | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK1` (2 Tests) | 23.11.2026 ok (Browser-Speicher und App-Einstellungen über `settings_set`, Neuladen, «Standardwerte») |
| #220/AK2 | Bei «System» folgt die App `prefers-color-scheme`, auch wenn das Thema zur Laufzeit wechselt. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK2` | 23.11.2026 ok |
| #220/AK3 | Im dunklen Theme sind Oberfläche, Auswahlmenüs (`select`/`option`), Eingabefelder, Dialoge, Menüs und Hilfe lesbar … | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK3 AK6` (4 Tests) | 23.11.2026 ok (Kontrast ≥ 4,5:1; bei der Abnahme behoben: ⓘ-Knöpfe mit nativem Hintergrund, f78c56c) |
| #220/AK4 | Die Diagramme (Achsen, Gitter, Beschriftungen, Linien, Flächen) sind im dunklen Theme lesbar. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK4` | 23.11.2026 ok (dazu Sichtprüfung am Bildschirmfoto der Ergebnisse) |
| #220/AK5 | Im hellen Theme ändert sich das Aussehen nicht, auch nicht unter einem dunklen Systemthema (Ursache dieses Fehlers). | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK5` | 23.11.2026 ok (berechnete Farben aller Elemente gleich; aktiver Menüeintrag hell 4,1:1, bestehendes Design) |
| #220/AK6 | Ein e2e-Test prüft den Kontrast der wichtigsten Elemente (inkl. Auswahlmenü) in beiden Themen bei emuliertem … | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK3 AK6` | 23.11.2026 ok |
| #220/AK7 | Texte als Schlüssel in `i18n`; Hilfe und `BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** | `make ui-texts` | 23.11.2026 ok (Hilfe de/en/fr/it) |
| #220/AK8 | Unter Linux (AppImage, dunkles Systemthema) sind die Auswahlmenüs lesbar. Prüfbar erst mit dem nächsten Paket. | ☑ | **gilt** | kein Test | 28.11.2026 ok (Sichtprüfung von Hand im AppImage, dunkles Systemthema) |

### #221 Robustheitstest über alle Rechenbefehle mit unsinnigen Argumenten

[Issue #221](https://github.com/ingen63/VivaPlan/issues/221) · geschlossen · Umsetzung: 4162603

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #221/AK1 | Ein Test schickt jeden Befehl der Tabelle mit unsinnigen Argumenten an `engine::dispatch`: falscher Typ, fehlendes … | ☑ | **gilt** (Mengenfelder mit Fehlermeldung, Kommentar vom 23.11.2026) | [command_sweep.rs](../crates/engine/tests/command_sweep.rs) `issue_221_ak1_…` (2 Tests); [optimize.rs](../crates/engine/src/optimize.rs) `issue_221_ak1_…` (2 Tests) | 23.11.2026 ok (Push-Umfang 133 Aufrufe in 9 s; nächtlicher Umfang lokal 1'358 Aufrufe in 89 s ohne Absturz) |
| #221/AK2 | Jeder Aufruf endet mit einem Ergebnis oder einer Fehlermeldung; ein Absturz in irgendeinem Thread (auch Rayon) lässt … | ☑ | **gilt** | [command_sweep.rs](../crates/engine/tests/command_sweep.rs) `issue_221_ak1_every_command_…` (Panic-Hook) | 23.11.2026 ok (während der Umsetzung meldete er echte Funde mit Befehl und Argumenten: `bench_plan` mit Liste als Planung, Speicherabbruch bei `rerun_paths` mit 10'000 Läufen; behoben) |
| #221/AK3 | Ein Hänger wird beendet und lässt den Lauf fehlschlagen (Zeitgrenze im nextest-Profil `ci`); die letzte Ausgabe … | ☑ | **gilt** | `.config/nextest.toml` (Override `command_sweep`) | 26.11.2026 ok (lokal: vorübergehender hängender Test im Profil `ci` mit verkürzter Zeitgrenze → `TMT`, Lauf schlägt fehl, Ausgabe nennt den Befehl; Probe entfernt) |
| #221/AK4 | Ein neuer Befehl in `ipc-commands.json` ist ohne weiteres Zutun im Test enthalten. | ☑ | **gilt** | [command_sweep.rs](../crates/engine/tests/command_sweep.rs) `issue_221_ak4_…` | 23.11.2026 ok (Befehle und Beispielargumente aus der Tabelle gelesen) |
| #221/AK5 | Ein Befehl mit gültigen Argumenten, der ein Ergebnis mit NaN oder ∞ liefert, lässt den Test fehlschlagen. | ☑ | **gilt** | [command_sweep.rs](../crates/engine/tests/command_sweep.rs) `issue_221_ak5_…`; [finite.rs](../crates/engine/src/finite.rs) `issue_221_ak5_…` | 23.11.2026 ok (`dispatch` meldet NaN/∞ als `result_not_finite`, der Test verlangt mit gültigen Argumenten ein Ergebnis) |
| #221/AK6 | Die Fallzahl folgt dem Budget wie bei proptest (wenige Fälle bei jedem Push, viele nächtlich). | ☑ | **gilt** | [command_sweep.rs](../crates/engine/tests/command_sweep.rs) `issue_221_ak6_…` | 23.11.2026 ok (`PROPTEST_CASES` 256 → 133 Aufrufe, 10'000 → alle systematischen und 625 zufällige) |
| #221/AK7 | `docs/TESTS.md` nennt den Test in der Schicht 5. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok |

### #222 Regel gegen überflüssige Tests für den rust-test-agent

[Issue #222](https://github.com/ingen63/VivaPlan/issues/222) · geschlossen · Umsetzung: a2a4afe

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #222/AK1 | `.claude/agents/rust-test-agent.md` enthält die drei Angaben als Pflicht vor jedem neuen Test. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok (Schritt 3: Regel, Bruch, nur dieser Test) |
| #222/AK2 | Die Anleitung nennt, was kein eigener Test wird: Code, der sich durch Lesen prüfen lässt (wenige Zeilen, höchstens … | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok (alle sieben Kategorien) |
| #222/AK3 | Ausgenommen bleiben Regressionstests zu Speichern, Rechenregeln und Golden Masters. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok (dazu benannte Fehlerfunde, #223) |
| #222/AK4 | Der Bericht des Agenten nennt je neuem Test die geschützte Regel und die Änderung, die ihn fehlschlagen lässt. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok (Schritt 5; Verhalten im echten Lauf nicht geprüft) |
| #222/AK5 | `docs/TESTS.md` beschreibt die Regel im Abschnitt «Testqualität». | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok |

### #223 Funde der Eigenschaftstests als benannte Regressionstests

[Issue #223](https://github.com/ingen63/VivaPlan/issues/223) · geschlossen · Umsetzung: b57777b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #223/AK1 | Jeder Eintrag in den proptest-Regressionsdateien hat einen benannten Test (`issue_<Nr>_…`), der die verkleinerte … | ☑ | **gilt** | [proptest_tax.rs](../crates/engine/tests/proptest_tax.rs) `issue_223_ak2_…` | 23.11.2026 ok (keine Einträge mehr; früherer Fall schlägt mit dem alten Orakel fehl, lokal geprüft) |
| #223/AK2 | Ein Eintrag ohne gefundenen Fehler (zum Beispiel ein falsch formulierter Test) ist mit Begründung entfernt. | ☑ | **gilt** | [proptest_tax.rs](../crates/engine/tests/proptest_tax.rs) `issue_223_ak2_…` | 23.11.2026 ok (Fehler im Prüforakel `really_falls` von #134, Eintrag entfernt) |
| #223/AK3 | `docs/TESTS.md` (Schicht 3) und `.claude/agents/rust-test-agent.md` schreiben vor: neuer Fund → benannter … | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok |
| #223/AK4 | Die Regressionsdateien bleiben eingecheckt, gelten aber nicht als Dokumentation des Fundes. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok (`git ls-files`, TESTS.md) |

### #224 Übersprungene Tests in CI als Fehler werten

[Issue #224](https://github.com/ingen63/VivaPlan/issues/224) · geschlossen · Umsetzung: ab71e68

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #224/AK1 | Jeder bedingt laufende Test meldet beim Überspringen einen Grund in der Testausgabe; kein stilles `return`. | ☑ | **gilt** | [test_resource.rs](../crates/engine/src/test_resource.rs) `issue_224_ak1_…` | 23.11.2026 ok (Windows-, Unix- und Datentests über `test_resource`, Grund mit `--success-output immediate` gesehen; `#[ignore]` mit Grund; e2e und `ui-smoke.sh` überspringen nichts) |
| #224/AK2 | Eine Umgebungsvariable je Ressource (z. B. `VIVAPLAN_WINDOWS_REQUIRED`): leer oder nicht gesetzt = überspringen, `1` = … | ☑ | **gilt** | [test_resource.rs](../crates/engine/src/test_resource.rs) `issue_224_ak2_…` (2 Tests) | 23.11.2026 ok (`WINDOWS`, `UNIX`, `DATA`; ungültiger Wert von Hand) |
| #224/AK3 | Die Jobs in `test-quality.yml`, die die Ressource haben (z. B. `tests-os` unter Windows für `issue_141_ak3_windows_paths`), … | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`, `actionlint`) | 25.11.2026 ok (Lauf 45580396772: `issue_141_ak3_windows_paths` und #136-Tests PASS, nicht übersprungen) |
| #224/AK4 | Ein Test prüft, dass bei gesetzter Pflicht und fehlender Ressource ein Fehler entsteht. | ☑ | **gilt** | [test_resource.rs](../crates/engine/src/test_resource.rs) `issue_224_ak4_…` (2 Tests) | 23.11.2026 ok (zusätzlich von Hand: `VIVAPLAN_WINDOWS_REQUIRED=1` auf macOS → Fehler) |
| #224/AK5 | `docs/TESTS.md` listet die Variablen und die Jobs, die sie setzen. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok |

### #225 Rust-Tests unter Windows bei jedem Push

[Issue #225](https://github.com/ingen63/VivaPlan/issues/225) · geschlossen · Umsetzung: 0099b33

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #225/AK1 | `test-quality.yml` führt die Rust-Tests bei jedem Push auf `main` auch unter Windows aus (ohne Abdeckung, ohne … | ☑ | **gilt** | kein Test (Durchsicht `test-quality.yml`, `actionlint`) | 25.11.2026 ok (Push-Lauf 45574420572: `tests-os (windows-latest)` 1213 Tests grün) |
| #225/AK2 | Der Windows-Job läuft nur, wenn Rust-Code, `Cargo.toml`/`Cargo.lock` oder der Workflow geändert wurden (wie der Job … | ☑ | **gilt** | kein Test (Filter von Hand gegen echte Pushes) | 23.11.2026 ok: Ausgabe `rust` des Jobs `changes`; Compare-API gegen 4 Pushes mit Rust-Code (`true`) und 1 nur mit Doku (`false`); unbekannter Stand → `true` |
| #225/AK3 | Die Dauer des Jobs und die zusätzlichen Actions-Minuten pro Woche sind gemessen und im Issue festgehalten; überschreiten … | ☑ | **gilt** (Budget 300 min/Woche, Klärung vom 23.11.2026) | kein Test | 25.11.2026 ok (gemessen 12–13 min je Lauf, ≤ 15 Push-Läufe/Woche → höchstens ≈ 190 min, unter 300) |
| #225/AK4 | macOS bleibt nächtlich. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok: Matrix beim Push nur `windows-latest`, sonst Windows und macOS |
| #225/AK5 | `docs/TESTS.md`, Abschnitt «Plattformen», ist nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok |

### #226 Laufzeitgrenze für einzelne Tests

[Issue #226](https://github.com/ingen63/VivaPlan/issues/226) · geschlossen · Umsetzung: 3c97ec3

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #226/AK1 | Ein Skript liest die Laufzeiten aus `target/nextest/ci/junit.xml` und listet jeden Test über der Grenze ohne … | ☑ | **gilt** (Grenze je Testart, Klärung vom 23.11.2026) | [test_slow_tests.py](../tools/test_slow_tests.py) `test_issue_226_ak1_ak3_…` | 23.11.2026 ok (9 Tests grün; am echten Lauf: 80 Funde vor, 30 nach den Begründungen) |
| #226/AK2 | Der Befund erscheint in der Zusammenfassung von `test-quality.yml` und auf der Übersichtsseite (Schicht «Hygiene» … | ☑ | **gilt** | [test_slow_tests.py](../tools/test_slow_tests.py) `test_issue_226_ak2_…`; [test_report.py](../tools/report/test_report.py) `test_issue_226_ak2_…` | 25.11.2026 ok (CI-Lauf 45580396772: Schritte «Laufzeitgrenzen der Tests (Hinweis)» und «Übersichtsseite Testqualität» grün) |
| #226/AK3 | Das Skript hat eigene Tests mit gestellten junit-Dateien (Test unter Grenze, über Grenze mit und ohne Begründung). | ☑ | **gilt** | [test_slow_tests.py](../tools/test_slow_tests.py) `test_issue_226_ak3_…` (3 Tests) | 23.11.2026 ok |
| #226/AK4 | Die heute langsamen Tests sind entweder schneller oder begründet; die Liste steht im Issue. | ☑ | **gilt** (Kommentar «alle schneller machen» vom 26.11.2026) | kein Test (Messung `--profile ci` mit `tools/slow_tests.py`) | 27.11.2026 ok (13e4e55: Testprofil `opt-level = 1`, voller Lauf 305 → 90 s; 50 begründet, 1 knapp über der Grenze nur unter Last: `issue_197_ak1_…` 1,02 s, allein 0,39 s; Liste im Issue) |
| #226/AK5 | `docs/TESTS.md` nennt Grenze und Begründungsform. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok |

### #227 Zuletzt geöffnete Planungen im Menü Datei

[Issue #227](https://github.com/ingen63/VivaPlan/issues/227) · geschlossen · Umsetzung: fede6bc

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #227/AK1 | Das Menü «Datei» hat ein Untermenü «Zuletzt geöffnet» mit bis zu 10 Planungen, die zuletzt verwendete zuoberst. … | ☑ | **gilt** | [recent.rs](../crates/app/src/recent.rs) `issue_227_ak1_…`, [main.rs](../crates/app/src/main.rs) `issue_227_ak1_ak5_…` | 23.11.2026 ok (Einträge, Reihenfolge, Name ohne `.vplan`, Ordner bei gleichem Namen; natives Menü nicht von Hand angesehen) |
| #227/AK2 | Öffnen, «Speichern unter» und das erste Speichern einer neuen Planung setzen sie an die erste Stelle. … | ☑ | **gilt** | [recent.rs](../crates/app/src/recent.rs) `issue_227_ak2_…`, [main.rs](../crates/app/src/main.rs) `issue_227_ak2_…` | 23.11.2026 ok (über die Befehle `open_plan`, `save_plan`; Grenze 10) |
| #227/AK3 | Ein Klick auf einen Eintrag öffnet die Planung wie «Öffnen …». Hat die offene Planung ungespeicherte Änderungen, … | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) `issue_227_ak3_…`, [ui-zuletzt.spec.js](../e2e/ui-zuletzt.spec.js) `AK3` | 23.11.2026 ok (Rückfrage, Abbrechen, Öffnen ohne Dialog) |
| #227/AK4 | Gibt es die Datei nicht mehr, meldet die App das und entfernt den Eintrag aus der Liste. | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) `issue_227_ak4_…`, [ui-zuletzt.spec.js](../e2e/ui-zuletzt.spec.js) `AK4` | 23.11.2026 ok |
| #227/AK5 | Am Ende des Untermenüs steht «Liste löschen». Ist die Liste leer, zeigt das Untermenü den deaktivierten Eintrag … | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) `issue_227_ak1_ak5_…`, `issue_227_ak5_…` | 23.11.2026 ok (Menüeintrag und Löschen über das Menüereignis; übrige Einstellungen bleiben) |
| #227/AK6 | Die Liste bleibt über Neustarts erhalten und liegt in den Einstellungen der App. … | ☑ | **gilt** | [recent.rs](../crates/app/src/recent.rs) `issue_227_ak6_…`, [main.rs](../crates/app/src/main.rs) `issue_227_ak6_…` | 23.11.2026 ok (`recentPlans` in `einstellungen.json`, Start mit erstem Eintrag, Übernahme von `lastPlan`, «Darstellung» bleibt) |
| #227/AK7 | Das Untermenü folgt der gewählten Sprache; die Texte stehen als Schlüssel in `i18n`. | ☑ | **gilt** | [main.rs](../crates/app/src/main.rs) `issue_227_ak7_…` | 23.11.2026 ok (de/en/fr/it; Neuaufbau wie beim Sprachwechsel) |
| #227/AK8 | Hilfe und `BESCHREIBUNG.md` sind nachgeführt. | ☑ | **gilt** | – | 23.11.2026 ok (Hilfe de/en/fr/it, Durchsicht) |

### #228 Vorschlag des Kantons bei den Abzügen ganz rechts zusammengedrückt

[Issue #228](https://github.com/ingen63/VivaPlan/issues/228) · geschlossen · Umsetzung: aade95a

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #228/AK1 | Bei einer Zeile «Vorschlag des Kantons» steht der Text (Jahr, Kanton, Bund, Bestandteile) über die verfügbare Breite … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1–AK3, AK5` | 23.11.2026 ok (nicht angepasst und angepasst, Text bricht um, nichts abgeschnitten; Sichtprüfung hell und dunkel) |
| #228/AK2 | Bei einer Zeile «eigener Wert» stehen Betrag pro Jahr und Prozentsatz nebeneinander, beide lesbar, der Knopf ✕ am … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1–AK3, AK5` | 23.11.2026 ok (gleiche Höhe, ✕ rechts vom Wert; Sichtprüfung) |
| #228/AK3 | Der Knopf ✕ bleibt in derselben Zeile wie ihre Werte. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1–AK3, AK5` | 23.11.2026 ok |
| #228/AK4 | Andere Zeitreihen, die `.row` verwenden (z. B. Erwerbseinkommen, Wohnort #151), sehen aus wie vorher. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK4` | 23.11.2026 ok (`.row` unverändert, Wohnort mit 4 Spalten; Tests #151, ui-eingaben, ui-textfit grün) |
| #228/AK5 | Ein Oberflächentest prüft für beide Arten von Zeilen, dass der Wert mindestens 200 px breit ist und der Knopf ✕ auf … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1–AK3, AK5` | 23.11.2026 ok |

### #229 Steuerwert je Immobilie für die Vermögenssteuer

[Issue #229](https://github.com/ingen63/VivaPlan/issues/229) · geschlossen · Umsetzung: 7a77f92

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #229/AK1 | Jede Immobilie im Besitz oder mit geplantem Kauf hat ein Feld «Steuerwert»: entweder als Betrag oder in % des … | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1` | 23.11.2026 ok (Besitz und Kauf geplant mit Feld, Miete ohne; Wechsel Betrag ↔ % behält den Wert) |
| #229/AK2 | Das steuerbare Vermögen enthält je Immobilie den Steuerwert minus die Hypothek, statt Marktwert minus Hypothek. … | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_229_ak2_…` | 23.11.2026 ok (Handwert 1'000'000 / 650'000 / 400'000 ergibt 250'000; als Betrag und als 65 %) |
| #229/AK3 | Ein Steuerwert als Betrag behält sein Verhältnis zum Marktwert: Steigt der Marktwert mit der Teuerung, steigt der … | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_229_ak3_…` | 23.11.2026 ok (Verhältnis 65 % mit 2 % Teuerung; geplanter Kauf bezogen auf den Kaufpreis; Basis 0) |
| #229/AK4 | Ohne Steuerwert gilt der Marktwert wie bisher; es gibt keine Vorgabe (auch nicht für neue Immobilien). … | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_229_ak4_…`, Golden-Tests, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1` | 23.11.2026 ok (Golden unverändert, keine Vorgabe in der Oberfläche) |
| #229/AK5 | Vermögen, Ergebnisse, Grundstückgewinnsteuer, Tragbarkeit und Notverkauf rechnen weiter mit dem Marktwert; nur … | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_229_ak5_…` | 23.11.2026 ok (Marktwert, Eigenkapital, Grundstückgewinnsteuer gleich; Tragbarkeit und Notverkauf im Code: nur die Vermögenssteuer nutzt `tax_equity`) |
| #229/AK6 | Ungültige Werte (negativer Betrag, Prozent ausserhalb von 0–100 %) meldet die Prüfung als Fehler an der Immobilie. | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_229_ak6_…`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK6` | 23.11.2026 ok (Fehler am Feld `taxValue.value`) |
| #229/AK7 | Die Steuerzerlegung zeigt beim Vermögen den Steuerwert der Immobilien als eigene Zeile. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK7` | 23.11.2026 ok (eigene Spalte «Steuerwert Immobilien» in den Jahreswerten mit Steuerspalten) |
| #229/AK8 | Ein Test belegt das Beispiel aus AK2 mit Handwert; ein Test belegt, dass Planungen ohne Steuerwert unverändert … | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_229_ak2_…`, `issue_229_ak4_…` | 23.11.2026 ok |
| #229/AK9 | Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. Die Hilfe nennt: oft 60–80 % des Marktwerts, bei … | ☑ | **gilt** | – | 23.11.2026 ok (Hilfe de/en/fr/it, `BESCHREIBUNG.md`, `ENTWICKLUNG.md`, Glossar; Durchsicht) |

### #230 Zusätzliche und einmalige Abzüge vom Einkommen

[Issue #230](https://github.com/ingen63/VivaPlan/issues/230) · geschlossen · Umsetzung: b825f83

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #230/AK1 | Eine Zeile «Vorschlag des Kantons» hat das Feld «zusätzlich … pro Jahr» (Betrag in Preisen des Simulationsstarts, … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_230_ak1_…`, [sim/tests.rs](../crates/engine/src/sim/tests.rs) `issue_230_ak1_extra_hand_value`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1` | 23.11.2026 ok (Handwert 20'000 + 3'000 = 23'000; Kanton und Bund; Teuerung; Sichtprüfung hell und dunkel, abgeschnittene Beschriftung in 04ce32d behoben) |
| #230/AK2 | Die Liste «Einmalige Abzüge» hat je Eintrag Steuerjahr, Beschreibung und Betrag (nominal). Der Betrag zählt in … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_230_ak2_…`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK2` | 23.11.2026 ok (Handwert 2027: 40'000, übrige Jahre 90'000; mit Vorschlag und eigenen Tabellen) |
| #230/AK3 | Das steuerbare Einkommen wird nicht negativ. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_230_ak3_…` | 23.11.2026 ok (beide Modi) |
| #230/AK4 | Die Steuerzerlegung zeigt «zusätzlich» und «einmalig» als eigene Zeilen mit Herkunft. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_230_ak4_…`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK4` | 23.11.2026 ok (Herkunft im Tooltip der Abzüge, `extra` und `oneOff` im Ergebnis) |
| #230/AK5 | Die Schätzung des Netto-Bedarfs (3-Topf) nutzt die laufenden Abzüge. Einmalige Abzüge zählen nur im Steuerjahr … | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_230_ak5_…` | 23.11.2026 ok |
| #230/AK6 | Die Prüfung meldet negative Beträge und ein Steuerjahr ausserhalb der Simulation als Fehler. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_230_ak6_…`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK6` | 23.11.2026 ok (Fehler am Feld) |
| #230/AK7 | Bestehende Planungen rechnen unverändert; die Golden-Dateien ändern nicht. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_230_ak7_…`, Golden-Tests | 23.11.2026 ok |
| #230/AK8 | Je Fall gibt es einen Test mit Handwert; Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_230_…` | 23.11.2026 ok (Hilfe de/en/fr/it, `BESCHREIBUNG.md`, `ENTWICKLUNG.md`, Glossar; Durchsicht) |

### #231 Abzüge vom Vermögen

[Issue #231](https://github.com/ingen63/VivaPlan/issues/231) · offen (Abhaken und Schliessen durch den Nutzer) · Umsetzung: 4e2eaac, daaf072

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #231/AK1 | Im Abschnitt Steuern gibt es die Karte «Abzüge vom Vermögen» mit zeitabhängigen Zeilen «zusätzlich … pro Jahr» und … | ☐ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1` | 23.11.2026 ok (Darstellung `.dedrow` wie bei den Abzügen vom Einkommen; Sichtprüfung hell und dunkel) |
| #231/AK2 | Im Modus «Wohnort» kommen die Abzüge zu den Sozialabzügen des Kantons dazu, die in den Kurven der Steuerdatei … | ☐ | **gilt** | [wealth_deductions.rs](../crates/engine/tests/wealth_deductions.rs) `issue_231_ak2_…`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK2, AK3` | 23.11.2026 ok (800'000 mit 50'000 Abzug wie 750'000 ohne, Zürich; Hinweis auf der Karte) |
| #231/AK3 | Mit eigenen Tabellen sind diese Beträge der ganze Abzug. | ☐ | **gilt** | [wealth_deductions.rs](../crates/engine/tests/wealth_deductions.rs) `issue_231_ak3_…`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK2, AK3` | 23.11.2026 ok (1 % auf 750'000 = 7'500) |
| #231/AK4 | Steuerbares Vermögen = Vermögen − Abzüge, nie negativ. Ein einmaliger Abzug gilt für den Stichtag 31.12. seines … | ☐ | **gilt** | [wealth_deductions.rs](../crates/engine/tests/wealth_deductions.rs) `issue_231_ak4_…` | 23.11.2026 ok (Handwert 2027 650'000, sonst 750'000; Zeile vom 31.12.; nie negativ) |
| #231/AK5 | Die Steuerzerlegung zeigt die Abzüge vom Vermögen mit Herkunft. | ☐ | **gilt** | [wealth_deductions.rs](../crates/engine/tests/wealth_deductions.rs) `issue_231_ak4_hand_value_example`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK5` | 23.11.2026 ok (Spalten «Abzüge Vermögen» mit Herkunft im Tooltip und «Steuerbares Vermögen») |
| #231/AK6 | Die Prüfung meldet negative Beträge und ein Steuerjahr ausserhalb der Simulation als Fehler. | ☐ | **gilt** | [wealth_deductions.rs](../crates/engine/tests/wealth_deductions.rs) `issue_231_ak6_…`, [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK6` | 23.11.2026 ok (Fehler am Feld) |
| #231/AK7 | Bestehende Planungen rechnen unverändert; die Golden-Dateien ändern nicht. | ☐ | **gilt** | [wealth_deductions.rs](../crates/engine/tests/wealth_deductions.rs) `issue_231_ak7_…`, Golden-Tests | 23.11.2026 ok |
| #231/AK8 | Tests mit Handwert; Hilfe, `BESCHREIBUNG.md` und Spezifikation sind nachgeführt. | ☐ | **gilt** | [wealth_deductions.rs](../crates/engine/tests/wealth_deductions.rs) `issue_231_…` | 23.11.2026 ok (Hilfe de/en/fr/it, `BESCHREIBUNG.md`, `ENTWICKLUNG.md`, Glossar, Pflichteingaben; Durchsicht) |

### #232 Erwerbseinkommen als Jahresbetrag wie in der Steuererklärung

[Issue #232](https://github.com/ingen63/VivaPlan/issues/232) · geschlossen · Umsetzung: 5b581d1

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #232/AK1 | Das Feld heisst «Einkünfte aus Erwerb netto / Jahr». Der Hinweis lautet: «wie Nettolohn im Lohnausweis (Ziffer 11), … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `#232/AK1–AK5: AK6` | 23.11.2026 ok (Bezeichnung und Hinweis wörtlich; Sichtprüfung) |
| #232/AK2 | Neben dem Feld steht der Betrag pro Monat. Beispiel: Eingabe 120 000 pro Jahr ergibt die Anzeige «= 10 000 / Monat». | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `#232/AK1–AK5: AK6` | 23.11.2026 ok |
| #232/AK3 | Das gilt für jede Zeile der Zeitreihe und für beide Personen. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `#232/AK1–AK5: AK6` | 23.11.2026 ok (zwei Zeilen, Person 2) |
| #232/AK4 | Gespeichert wird wie bisher pro Monat (Jahresbetrag / 12). Planungsdateien, Kommandozeile und Golden-Dateien ändern … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `#232/AK1–AK5: AK6` | 23.11.2026 ok (gespeicherter Wert 10 000; Commit ohne Rechenkern, Kommandozeile, Golden) |
| #232/AK5 | Parameter eines Laufs, Übersicht und Meldungen nennen das Erwerbseinkommen pro Jahr, wo sie heute den Monatsbetrag … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `#232/AK1–AK5: AK6`, [engine-messages.test.js](../e2e/unit/engine-messages.test.js) `#232/AK5` | 23.11.2026 ok (Parameter und Warnung pro Jahr; Übersicht ohne Monatsbetrag des Erwerbs) |
| #232/AK6 | Ein Oberflächentest prüft die Eingabe 120 000, die Anzeige 10 000 / Monat und den gespeicherten Wert 10 000. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `#232/AK1–AK5: AK6` | 23.11.2026 ok |
| #232/AK7 | Hilfe und `BESCHREIBUNG.md` sind nachgeführt. | ☑ | **gilt** | – | 23.11.2026 ok (Hilfe de/en/fr/it, Durchsicht) |

### #233 Tragbarkeit der Immobilien in die Einstellungen verschieben

[Issue #233](https://github.com/ingen63/VivaPlan/issues/233) · geschlossen · Umsetzung: 7b983ac

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #233/AK1 | Der Abschnitt «Immobilien» hat keine Karte «Tragbarkeit» mehr; ein Hinweis nennt die geltenden Werte (z. B. … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK1` | 23.11.2026 ok (Hinweis «Tragbarkeit: 33.3 % des Einkommens, Zins 5 %, Nebenkosten 1 %, Belehnung 80 % – änderbar in den Einstellungen.», Verweis öffnet den Dialog) |
| #233/AK2 | Die Einstellungen haben die vier Felder mit denselben Grenzen und Prüfungen wie bisher; Standardwerte 33 %, 5 %, 1 %, … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK2` | 23.11.2026 ok (Prüfung wie bisher: Zahl; Standard ein Drittel, angezeigt 33.333; «Standardwerte» setzt zurück; übrige Einstellungen bleiben) |
| #233/AK3 | Eine Änderung in den Einstellungen wirkt sofort auf Vorschau und Simulation (Beispiel: Belehnung 70 % statt 80 % … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK3`, [simulation.rs](../crates/engine/tests/simulation.rs) `issue_233_ak3_…` | 23.11.2026 ok (Hypothek 800'000 → 700'000 in Vorschau und Simulation) |
| #233/AK4 | Die Planungsdatei enthält die Tragbarkeit nicht mehr. Öffnet man eine ältere Datei, deren Werte von den Einstellungen … | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK4` | 23.11.2026 ok (gespeicherte Datei ohne `affordability`; ältere Datei: Hinweis mit übernommenen und bisherigen Werten; gleiche Werte: kein Hinweis) |
| #233/AK5 | Gespeicherte Ergebnisse und der Vergleich der Planungen zeigen weiterhin die Werte, mit denen gerechnet wurde. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK5` | 23.11.2026 ok (gespeichertes Ergebnis behält 70 % nach Änderung der Einstellungen) |
| #233/AK6 | Hilfe (de, en, fr, it), `docs/BESCHREIBUNG.md` und Spezifikation beschreiben den neuen Ort. | ☑ | **gilt** | – | 23.11.2026 ok (Hilfe de/en/fr/it «Einstellungen» und «Tragbarkeit», `BESCHREIBUNG.md`, `ENTWICKLUNG.md`; Durchsicht, `check_i18n` 0 Befunde) |

### #234 Kennzahl «Früheste Erschöpfung» zeigt «[object Object]»

[Issue #234](https://github.com/ingen63/VivaPlan/issues/234) · geschlossen · Umsetzung: b1ddfc9

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #234/AK1 | Die Kennzahl zeigt Datum und den Lauf als lesbaren Text in der gewählten Sprache, nie «[object Object]». | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) `AK3` | 23.11.2026 ok («09.2033 · Historisch ab …», englisch «Historical from …»; Gegenprobe ohne Korrektur: «[object Object]») |
| #234/AK2 | Alle anderen Stellen, die `earliestDepletion` oder andere Meldungen des Rechenkerns anzeigen, sind geprüft und … | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) `AK2` | 23.11.2026 ok (Durchsicht `crates/app/ui/`; korrigiert: Fehler einer Variante in der Tabelle, de/en getestet; Toast beim Fehlschlag einer Variante nur Code-Durchsicht) |
| #234/AK3 | Ein e2e-Test prüft den Text der Kennzahl (inkl. einer zweiten Sprache). | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) `AK3` | 23.11.2026 ok (Deutsch und Englisch) |

### #235 Kontrast des aktiven Menüeintrags im hellen Theme

[Issue #235](https://github.com/ingen63/VivaPlan/issues/235) · geschlossen · Umsetzung: ec6c1a4

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #235/AK1 | Der aktive Menüeintrag im hellen Theme hat einen Kontrast von mindestens 4,5:1. Er bleibt klar als aktiv erkennbar. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK1` | 23.11.2026 ok (4,79:1, #2864d0 auf #e8f0fd; Hintergrund, Farbe und Schriftgewicht anders als bei den übrigen Einträgen) |
| #235/AK2 | Die Ausnahme im Test von #220 ist entfernt. Der Test verlangt 4,5:1 für alle Elemente in beiden Themen. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK2`, #220 `AK3 AK6` | 23.11.2026 ok (`LIGHT_EXCEPTIONS` entfernt, alle Elemente hell und dunkel ≥ 4,5:1) |
| #235/AK3 | Das übrige helle Aussehen bleibt gleich; die Änderung betrifft nur diesen Eintrag oder eine eigene Variable. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) `AK3` | 23.11.2026 ok (eigene Variable `--accent-text`; übrige Farbvariablen hell und dunkel unverändert, dunkel aktiver Eintrag weiter #6c9cf5; nur berechnete Farben, kein Bildvergleich) |

### #236 Erwerbseinkommen endet mit dem Bezug der Pensionskasse

[Issue #236](https://github.com/ingen63/VivaPlan/issues/236) · geschlossen · Umsetzung: bdff79d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #236/AK1 | Neue Planung: Der Schalter ist für beide Personen eingeschaltet; ab dem Monat des Meilensteins «Bezug Pensionskasse» der Person ist ihr Erwerbseinkommen 0, auch wenn die Zeitreihe danach einen Wert hat. | ☑ | **gilt** | [engine/tests/income_ends.rs](../crates/engine/tests/income_ends.rs) `issue_236_ak1_…`, [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK1` | 23.11.2026 ok (Test grün: 8'000 bis 12.2044, ab 01.2045 0, auch mit Zeile «ab Bezug 5'000»; neue Planung und neue zweite Person mit Häkchen) |
| #236/AK2 | Schalter aus: Das Erwerbseinkommen folgt nach dem Bezug der Pensionskasse der Zeitreihe wie bisher. | ☑ | **gilt** | [engine/tests/income_ends.rs](../crates/engine/tests/income_ends.rs) `issue_236_ak2_…`, [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK2` | 23.11.2026 ok (Test grün) |
| #236/AK3 | Der Schalter wirkt je Person auf ihren eigenen Meilenstein (`retire` für Person 1, `retire2` für Person 2); verschiebt man den Meilenstein, verschiebt sich das Ende des Einkommens mit. | ☑ | **gilt** | [engine/tests/income_ends.rs](../crates/engine/tests/income_ends.rs) `issue_236_ak3_…` | 23.11.2026 ok (Test grün) |
| #236/AK4 | Ältere Dateien ohne den Schalter öffnen mit ausgeschaltetem Schalter; die Golden-Dateien ändern sich nicht. | ☑ | **gilt** | [engine/tests/income_ends.rs](../crates/engine/tests/income_ends.rs) `issue_236_ak4_…`, [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK4`, `golden::golden_masters` | 23.11.2026 ok (Test grün; Golden-Dateien im Commit unverändert) |
| #236/AK5 | Der Schalter wird gespeichert und wieder geladen; Validierung, CLI und Schema kennen ihn. | ☑ | **gilt** | [engine/tests/income_ends.rs](../crates/engine/tests/income_ends.rs) `issue_236_ak5_…`, [cli/tests/cli.rs](../crates/cli/tests/cli.rs) `issue_236_ak5_…`, [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK5` | 23.11.2026 ok (Test grün: Speichern/Laden, Schema, Warnung entfällt nur mit Schalter, CLI schema/set/validate/run) |
| #236/AK6 | Folgen fürs Erwerbseinkommen (Säule 3a, Pauschalabzug Berufskosten, Steuervariante «erwerbstätig») richten sich nach dem wirksamen Einkommen, also 0 nach dem Bezug bei eingeschaltetem Schalter. | ☑ | **gilt** | [engine/tests/income_ends.rs](../crates/engine/tests/income_ends.rs) `issue_236_ak6_…` (3 Tests) | 23.11.2026 ok (Test grün: grosse Säule 3a 10'000 statt 20'000 bzw. 0; ZH Berufskosten 0 und Variante ohne Erwerb; kein Zweitverdienerabzug) |
| #236/AK7 | Hilfe und `docs/BESCHREIBUNG.md` beschreiben den Schalter. | ☑ | **gilt** | – | 23.11.2026 ok (nachgelesen: Hilfe de, en, fr, it, Meilensteine und Einnahmen; BESCHREIBUNG) |

### #237 Spendenlink «Buy me a coffee»

[Issue #237](https://github.com/ingen63/VivaPlan/issues/237) · geschlossen · Umsetzung: 0806a57

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #237/AK1 | Im Info-/Hilfebereich steht ein Eintrag «Kaffee spendieren» (Text über `de.json`, Anrede «Sie»). | ☑ | **gilt** (Ort und Text nach Entscheid im Issue: Menü Hilfe «VivaPlan unterstützen…», Navigation, Fenster «Über VivaPlan») | `main.rs` `issue_237_ak1_…`, [ui-spende.spec.js](../e2e/ui-spende.spec.js) `AK1` (4 Tests) | 23.11.2026 ok (Eintrag vor «Über VivaPlan», graue Zeile unter `nav.localData`, Zeile «Unterstützen» unter «Website»; Texte in de, en, fr, it; Tooltip «Freiwillig einen Kaffee spendieren …») |
| #237/AK2 | Ein Klick öffnet die festgelegte Buy-me-a-coffee-Adresse im Standardbrowser, nicht in einem App-Fenster. | ☑ | **gilt** | [links.rs](../crates/app/src/links.rs) `issue_237_ak2_…` (2 Tests), `main.rs` `issue_237_ak2_open_link_rejects_addresses`, [ui-spende.spec.js](../e2e/ui-spende.spec.js) `AK2` | 23.11.2026 ok (Befehl `open_link` mit Kennung aus `links.json` über `tauri_plugin_opener::open_url`; fremde Adressen abgewiesen; im Browser neuer Tab; Klick in der installierten App nicht von Hand geprüft) |
| #237/AK3 | Die App sendet keine Anfrage ins Netz. Sie lädt weder Logo noch Zähler und prüft nicht, ob die Seite erreichbar ist. | ☑ | **gilt** | [ui-spende.spec.js](../e2e/ui-spende.spec.js) (alle Tests prüfen: keine Anfrage ausser an den lokalen Server) | 23.11.2026 ok (kein Bild, kein Abruf; CSP unverändert) |
| #237/AK4 | Der Hinweis stört nicht: kein Popup, kein Hinweis beim Start, keine Wiederholung. | ☑ | **gilt** | [ui-spende.spec.js](../e2e/ui-spende.spec.js) `AK4` | 23.11.2026 ok |
| #237/AK5 | Die Hilfe (`crates/app/ui/hilfe/`) und `docs/BESCHREIBUNG.md` erwähnen den Link. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok (Hilfe de, en, fr, it «Bedienung und Tastenkürzel»; BESCHREIBUNG «Hilfe und Bedienung»; zusätzlich ENTWICKLUNG) |
| #237/AK6 | `README.md` hat vor dem Abschnitt «Lizenz» einen kurzen Absatz … mit Link auf https://buymeacoffee.com/vivaplan. | ☑ | **gilt** | kein Test (Durchsicht) | 23.11.2026 ok (Abschnitt «Unterstützen») |
| #237/AK7 | `.github/FUNDING.yml` enthält `buy_me_a_coffee: vivaplan`; auf der Repo-Seite erscheint der Knopf «Sponsor». | ☑ | **gilt** | kein Test (Durchsicht) | 26.11.2026 ok («Sponsorships» eingeschaltet, `fundingLinks` BUY_ME_A_COFFEE, Repo-Seite zeigt «Sponsor this project») |
| #237/AK8 | `tools/check-network-free.sh` bleibt grün (`tauri-plugin-opener` zieht keine Netzwerkbibliothek nach). | ☑ | **gilt** | `tools/check-network-free.sh` | 23.11.2026 ok (neu u. a. `open`, `zbus`; keine gesperrte Bibliothek) |

### #238 Aussagen zur Internetverbindung an KI-Anbindung anpassen

[Issue #238](https://github.com/ingen63/VivaPlan/issues/238) · geschlossen · Umsetzung: 4ba3b93, 628a08f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #238/AK1 | Die Aussage unterscheidet: Rechnen und Speichern ohne Internet; Daten verlassen den Rechner nur über eine selbst angebundene KI; Links öffnen den Browser, die App lädt nichts. | ☑ | **gilt** | kein Test (Durchsicht Oberfläche, Hilfe, README, BESCHREIBUNG) | 28.11.2026 ok (dazu die Update-Suche mit Zustimmung, #309) |
| #238/AK2 | Alle Fundstellen angepasst (`about.local`, `nav.localData`, Hilfe Datenschutz, README, BESCHREIBUNG). | ☑ | **gilt** | `make ui-texts`, [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) | 28.11.2026 ok (zusätzlich `welcome.intro`; den früheren Schritt 6 gibt es nicht mehr) |
| #238/AK3 | Die Hilfe zur KI-Anbindung sagt, dass die KI Planungsdaten an ihren Anbieter senden kann, und verweist auf den Datenschutz. | ☑ | **gilt** | `help.rs` (Verweise, zitierte Bezeichnungen) | 28.11.2026 ok (4 Sprachen) |
| #238/AK4 | Die Suche nach «nie mit dem Internet», «nie aufs Netzwerk», «Keine Verbindung ins Internet» findet keine unzutreffende Aussage. | ☑ | **gilt** | kein Test (Suche) | 28.11.2026 ok (nur zutreffende bedingte Sätze «Mit Nein … nie») |
| #238/AK5 | Die Regel «Keine Netzwerkzugriffe in der App» in `CLAUDE.md` ist präzisiert. | ☑ | **gilt** | kein Test (Durchsicht) | 28.11.2026 ok |

### #239 Monte Carlo bricht ab: Leitplanken-Ereignis mit unendlichem Entnahmesatz bei aufgebrauchtem Vermögen

[Issue #239](https://github.com/ingen63/VivaPlan/issues/239) · geschlossen · Umsetzung: 6e4cf3d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #239/AK1 | Bei liquidem Vermögen ≤ 0 keine Anpassung und kein Ereignis der Leitplanken. | ☑ | **gilt** | `issue_239_ak1_ak2_…` | 25.11.2026 ok (Test grün) |
| #239/AK2 | Planung mit «3-Topf + Leitplanken» und aufgebrauchtem Vermögen rechnet fehlerfrei (Regressionstest). | ☑ | **gilt** | `issue_239_ak1_ak2_…` | 25.11.2026 ok (Test grün) |
| #239/AK3 | Kein Ereignis der Entnahme enthält einen nicht-endlichen Wert. | ☑ | **gilt** | `issue_239_ak3_…` | 25.11.2026 ok (Test grün) |

### #240 Einführungsvideos aus der App öffnen

[Issue #240](https://github.com/ingen63/VivaPlan/issues/240) · geschlossen · Umsetzung: b45576d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #240/AK1 | Menü Hilfe › «Einführungsvideos …» öffnet einen Dialog mit beiden Videos (Titel, Länge, Hinweis «öffnet den Browser, Video auf Deutsch»). | ☑ | **gilt** (Vermerk «Video auf Deutsch» entfällt nach Kommentar: jede Sprache hat ihr Video) | `main.rs` `issue_240_ak1_help_menu_videos`, [ui-videos.spec.js](../e2e/ui-videos.spec.js) `AK1` (3 Tests) | 23.11.2026 ok (Test grün: Eintrag nach «Erste Schritte»; Dialog mit Titel, Länge, Kurztext, Hinweis Browser; Video der eingestellten Sprache) |
| #240/AK2 | Der Willkommensdialog hat unter den drei Auswahlen den Link «VivaPlan in 2 Minuten ansehen». | ☑ | **gilt** | [ui-videos.spec.js](../e2e/ui-videos.spec.js) `AK2` | 23.11.2026 ok (Test grün; Link unterhalb der Auswahlen, Dialog bleibt offen; Screenshot angesehen) |
| #240/AK3 | Die Hilfeseiten «Was VivaPlan kann» und «Erste Planung in zehn Minuten» verlinken das jeweils passende Video, in allen vier Sprachen; bei en/fr/it mit dem Vermerk «Deutsch, mit Untertiteln». | ☑ | **gilt** (Vermerk entfällt nach Kommentar) | [ui-videos.spec.js](../e2e/ui-videos.spec.js) `AK3`, `Help.check()` | 23.11.2026 ok (Test grün: 2-Minuten-Video bei «start», 10-Minuten-Video bei «quickstart», de, en, fr, it, ohne Vermerk Untertitel) |
| #240/AK4 | Die Adressen der Videos stehen an einer einzigen Stelle im Code; der Befehl zum Öffnen nimmt nur diese fest eingetragenen Adressen an. | ☑ | **gilt** (Liste enthält auch den Spendenlink, nach Kommentar) | [links.rs](../crates/app/src/links.rs) `issue_240_ak4_…` (2 Tests), `main.rs` `issue_240_ak4_open_link_rejects_video_addresses` | 23.11.2026 ok (Test grün: `links.json` enthält genau Spendenlink und 8 Videos; Adressen, fremde Sprache oder Länge abgewiesen; Adressen gleich wie in README) |
| #240/AK5 | Keine neue Abhängigkeit; CSP und die Prüfung der Netzwerkfreiheit (#157) sind unverändert und bestehen. Im Browser-Modus öffnet der Link einen neuen Tab. | ☑ | **gilt** (Öffnen über `tauri-plugin-opener` aus #237, nach Kommentar) | `tools/check-network-free.sh`, [ui-videos.spec.js](../e2e/ui-videos.spec.js) `AK5` | 23.11.2026 ok (Cargo.toml, Cargo.lock, tauri.conf.json, capabilities im Commit unverändert; Prüfung grün; neuer Tab im Test; keine Anfrage ausser an den lokalen Server; Klick in der installierten App nicht von Hand geprüft) |
| #240/AK6 | `docs/BESCHREIBUNG.md` und die Hilfe «Datenschutz und lokale Daten» erwähnen, dass nur diese Links den Browser öffnen. | ☑ | **gilt** (inkl. Spendenlink, nach Kommentar) | [ui-videos.spec.js](../e2e/ui-videos.spec.js) `AK6` | 23.11.2026 ok (Hilfe «privacy» in de, en, fr, it; BESCHREIBUNG Abschnitt «Links in den Browser») |

### #241 Abzüge vom Einkommen: Text für Zweitverdienerabzug und übersichtlichere Darstellung

[Issue #241](https://github.com/ingen63/VivaPlan/issues/241) · geschlossen · Umsetzung: bf7e378

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #241/AK1 | Der Zweitverdienerabzug hat in de, en, fr und it einen Text nach `docs/GLOSSAR.md` (de «Zweitverdienerabzug»); kein roher Schlüssel mehr in der Karte. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK1` | 23.11.2026 ok (Test grün; Begriff im Glossar ergänzt; Ehepaar ZH, Zeile in den Details) |
| #241/AK2 | Ein Test prüft, dass jeder Teil aus `DED_PARTS` in allen vier Sprachen einen Text hat (ein neuer Teil ohne Text lässt den Test fehlschlagen). | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK2` | 23.11.2026 ok (Test grün; liest `DED_PARTS` aus der Oberfläche) |
| #241/AK3 | Jede Zeile zeigt eine Kopfzeile: «Ab [Zeitpunkt]», «[Vorschlag des Kantons \| eigener Wert]» und die Summe für Kanton und Bund, bzw. beim eigenen Wert den Betrag. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK3` | 23.11.2026 ok (Test grün; Bildschirmfotos 1440 und 1000 px angesehen) |
| #241/AK4 | «Details» klappt je Zeile eine Tabelle auf: Teile × Kanton/Bund, Total, Jahr als «erstes Jahr der Zeile»; Teile mit 0 fehlen; Standard zugeklappt. | ☑ | **gilt** (nur Zeilen mit Vorschlag des Kantons; der eigene Wert hat keine Teile) | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK4` | 23.11.2026 ok (Test grün; Total = Summe = Kopfzeile; bleibt nach neuer Vorschau offen) |
| #241/AK5 | Das Feld «zusätzlich» erscheint nur mit Betrag ≠ 0 oder nach «+ Zusätzlicher Abzug»; gespeicherte Werte und Rechnung bleiben gleich. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK5`, angepasst #230 `AK1` | 23.11.2026 ok (Test grün; Klick ändert die Planung nicht) |
| #241/AK6 | Erklärungsabsätze (Vorschlag/eigener Wert, Säule 3a) in ⓘ-Infos; Kästchen «Einzahlungen in die Säule 3a abziehen» mit Höchstbeträgen im ⓘ. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK6` | 23.11.2026 ok (Test grün) |
| #241/AK7 | «Einmalige Abzüge» unter eigenem Zwischentitel, getrennt von den Zeilen. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK7` | 23.11.2026 ok (Test grün; am Ende der Karte) |
| #241/AK8 | Gleiches Verhalten in «Wohnort» und «Eigene Tabellen»; Dateiformat unverändert; Hilfe (4 Sprachen) und `e2e/ui-steuern.spec.js` nachgeführt. | ☑ | **gilt** | [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) `AK8` | 23.11.2026 ok (Test grün; Hilfe de, en, fr, it und BESCHREIBUNG nachgelesen; Modell unverändert) |

### #242 README: ein Bildschirmfoto, Teaser und Links zu den Einführungsvideos

[Issue #242](https://github.com/ingen63/VivaPlan/issues/242) · geschlossen · Umsetzung: 7e3b609

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #242/AK1 | Im Kopf nur `docs/bilder/uebersicht.png`. | ☑ | **gilt** | kein Test | 25.11.2026 ok (Durchsicht README) |
| #242/AK2 | Darunter der Teaser als Video-Player von GitHub, ohne Autostart. | ☑ | **gilt** | kein Test | 25.11.2026 ok (Durchsicht README) |
| #242/AK3 | Links «VivaPlan in 2 Minuten» und «in 10 Minuten» auf archive.org. | ☑ | **gilt** | kein Test | 25.11.2026 ok (Durchsicht README) |
| #242/AK4 | Bildunterschrift: Beispielplanung mit erfundenen Daten. | ☑ | **gilt** | kein Test | 25.11.2026 ok (Durchsicht README) |

### #243 Editor für die Verlaufsformen linear, table und factor

[Issue #243](https://github.com/ingen63/VivaPlan/issues/243) · geschlossen · Umsetzung: a91e892

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #243/AK1 | Für jedes Feld mit Verlauf lässt sich im Editor die Form wählen: konstant, Treppe, linear, Tabelle, Faktor. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK1` | 24.11.2026 ok (Test grün; alle Verläufe aller Abschnitte, Wert bei Simulationsstart bleibt beim Wechsel) |
| #243/AK2 | `linear`: Eingabe von Wert a, Zeitpunkt t1, Wert b, Zeitpunkt t2; Zeitpunkte als Datum, Alter oder Meilenstein. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK2` | 24.11.2026 ok (Test grün; 70 % mit 60) |
| #243/AK3 | `table`: Stützpunkte nach Alter oder Datum hinzufügen, ändern und löschen; Auswahl linear oder Treppe. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK3` | 24.11.2026 ok (Test grün) |
| #243/AK4 | `factor`: Grundwert und Faktorverlauf bearbeiten. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK4` | 24.11.2026 ok (Test grün; 6000 bis 80, danach 4800) |
| #243/AK5 | Eine Vorschau zeigt den Verlauf über die Zeit. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK5` | 24.11.2026 ok (Test grün; Minigrafik folgt jeder Änderung) |
| #243/AK6 | Eine Planung mit den neuen Formen lässt sich öffnen, bearbeiten und speichern, ohne dass Werte verloren gehen (e2e-Test). | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `AK6` | 24.11.2026 ok (Test grün; Öffnen, Bearbeiten, Speichern, erneut Öffnen) |
| #243/AK7 | Hilfe (vier Sprachen) und `docs/BESCHREIBUNG.md` sind nachgeführt. | ☑ | **gilt** | `make i18n-check`, `make ui-texts` | 24.11.2026 ok (`10-editor.md` de/en/fr/it, BESCHREIBUNG; durchgesehen) |

### #244 Zahlenfeld im Abschnitt Flüsse abgeschnitten (Textfit)

[Issue #244](https://github.com/ingen63/VivaPlan/issues/244) · geschlossen · Umsetzung: 2460902

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #244/AK1 | Die Ursache ist benannt (welches Feld, welcher Inhalt, seit welchem Commit). | ☑ | **gilt** | – | 24.11.2026 ok (Kommentar: `flows.income.rows.0.value`, «120'000», seit #232 5b581d1; dazu Meilenstein-Auswahl in fr/it) |
| #244/AK2 | Das Feld zeigt seinen Inhalt in allen vier Sprachen vollständig; `ui-textfit.spec.js` grün. | ☑ | **gilt** | [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) `AK2` (#244) | 24.11.2026 ok (20 Tests grün, 1'200'000 pro Jahr passt) |
| #244/AK3 | Kein anderer Abschnitt verliert dadurch Platz. | ☑ | **gilt** | [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) alle Abschnitte | 24.11.2026 ok (Test grün; nur Regeln für `.row.peryear` geändert) |

### #245 README in vier Sprachen mit Videos und Bildschirmfoto in der jeweiligen Sprache

[Issue #245](https://github.com/ingen63/VivaPlan/issues/245) · geschlossen · Umsetzung: 3790556

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #245/AK1 | Alle vier Dateien beginnen mit derselben Sprachleiste «Deutsch · English · Français · Italiano»; jeder Eintrag verlinkt die entsprechende Datei, die eigene Sprache ist nicht verlinkt (fett). | ☑ | **gilt** | – | 24.11.2026 ok (Prüfskript: erste Zeile je Datei genau verglichen) |
| #245/AK2 | Die Übersetzungen haben dieselben Abschnitte in derselben Reihenfolge wie `README.md`; Begriffe nach `docs/GLOSSAR.md`. | ☑ | **gilt** | – | 24.11.2026 ok (9 Abschnitte nebeneinander verglichen; verbotene Varianten des Glossars mit den Mustern aus `tools/changelog.py` geprüft) |
| #245/AK3 | Jede Fassung zeigt den Teaser in ihrer Sprache als GitHub-Player (`user-attachments`, startet nicht automatisch). | ☑ | **gilt** | – | 24.11.2026 ok (Adressen gleich wie im Kommentar im Issue, eigene Zeile wie in `README.md`; Darstellung auf GitHub vor dem Push nicht geprüft) |
| #245/AK4 | Jede Fassung verlinkt «VivaPlan in 2 Minuten» und «VivaPlan in 10 Minuten» (Titel in der jeweiligen Sprache) auf das archive.org-Item ihrer Sprache. | ☑ | **gilt** | – | 24.11.2026 ok (Prüfskript: genau die beiden Adressen der eigenen Sprache; Titel wie `videos.long` der App) |
| #245/AK5 | Bildschirmfoto in der jeweiligen Sprache mit der Planung der Videos (`Demo.vplan`, Namen je Sprache, Werte gleich); Dateien `docs/bilder/uebersicht*.png`; Bildunterschrift erfundene Daten. | ☑ | **gilt** | – | 24.11.2026 ok (mit Playwright aufgenommen, alle vier angesehen: Namen und Werte stimmen) |
| #245/AK6 | Links innerhalb der Übersetzungen funktionieren; `docs/ENTWICKLUNG.md` nennt die vier README-Dateien im Ablauf pro Release. | ☑ | **gilt** | – | 24.11.2026 ok (Prüfskript: relative Pfade und Anker; ENTWICKLUNG Abschnitt «Release Notes», Schritt 3) |

### #246 Oberflächentest Navigation zählt 13 statt 12 Einträge

[Issue #246](https://github.com/ingen63/VivaPlan/issues/246) · geschlossen · Umsetzung: 6aefa8e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #246/AK1 | Die Ursache ist benannt (welcher zusätzliche Eintrag, seit welchem Commit). | ☑ | **gilt** | – | 24.11.2026 ok (Kommentar: Link «VivaPlan unterstützen» in `#nav .navfoot`, seit #237 0806a57) |
| #246/AK2 | Entweder zählt der Test nur Abschnitte der Navigation, oder die Erwartung ist begründet angepasst; `npx playwright test ui-start.spec.js` ist grün. | ☑ | **gilt** | [ui-start.spec.js](../e2e/ui-start.spec.js) `#246/AK2` | 24.11.2026 ok (Selektor `#nav a[data-sec]`; ui-start und ui-spende 26 Tests grün) |

### #247 Oberflächentest #232: Meldung «noch 90'000 pro Jahr» fehlt

[Issue #247](https://github.com/ingen63/VivaPlan/issues/247) · geschlossen · Umsetzung: ba8513b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #247/AK1 | Die Ursache ist benannt (Verhalten geändert oder Test veraltet, seit welchem Commit). | ☑ | **gilt** | – | 24.11.2026 ok (Kommentar: Test veraltet; seit #236 bdff79d endet das Erwerbseinkommen einer neuen Person 2 mit dem PK-Bezug, die Warnung entfällt absichtlich) |
| #247/AK2 | Ist das Verhalten richtig, passt der Test zur neuen Meldung; sonst ist der Fehler im Code behoben. `npx playwright test ui-planung.spec.js` ist grün. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) `#232/AK1–AK5` | 24.11.2026 ok (Test angepasst: ohne Meldung bei eingeschaltetem Schalter, «noch 90'000 pro Jahr» bei ausgeschaltetem; 46 Tests grün) |

### #248 Optimierung ersetzt Verläufe der neuen Formen auch vor der Pensionierung

[Issue #248](https://github.com/ingen63/VivaPlan/issues/248) · geschlossen · Umsetzung: 1fc2fde

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #248/AK1 | Bei allen Verlaufsformen bleibt der Verlauf vor der Pensionierung unverändert; ab der Pensionierung gilt der optimierte Wert. | ☑ | **gilt** (Kennlinie wird ersetzt, nach Kommentar) | `issue_248_ak1_optimized_patch_keeps_the_line_before_retirement` | 24.11.2026 ok (Test grün, Monat für Monat verglichen) |
| #248/AK2 | Test je Form (`const`, `timed`, `linear`, `table`, `factor`) für Aktienanteil und Reserve. | ☑ | **gilt** | `issue_248_ak2_…` (dazu `curve`) | 24.11.2026 ok (Tests grün; ohne Korrektur scheitern linear, table, factor) |
| #248/AK3 | Golden unverändert. | ☑ | **gilt** | `golden_masters` | 24.11.2026 ok (Golden-Dateien unverändert) |

### #249 Abzüge vom Vermögen übersichtlich wie die Abzüge vom Einkommen

[Issue #249](https://github.com/ingen63/VivaPlan/issues/249) · geschlossen · Umsetzung: 360246e, a504e7e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #249/AK1 | Zusammenstellung des steuerbaren Vermögens für ein wählbares Jahr. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK1, AK3» (#249) | 25.11.2026 ok (e2e grün) |
| #249/AK2 | Summe stimmt mit dem steuerbaren Vermögen überein (Beispiel 500 000). | ☑ | **gilt** | `issue_249_ak2_…` | 25.11.2026 ok (Test grün) |
| #249/AK3 | Ohne Steuerwert «wie Marktwert» mit Hinweis und Eingabefeld. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK1, AK3» (#249) | 25.11.2026 ok (e2e grün) |
| #249/AK4 | Ohne Immobilien entfallen die Liegenschaftszeilen. | ☑ | **gilt** | `issue_249_ak4_…`, e2e `ui-steuern.spec.js` «AK4» | 25.11.2026 ok (Tests grün) |
| #249/AK5 | Bestehende Planungen unverändert, Golden-Dateien unverändert. | ☑ | **gilt** | Job `golden` | 25.11.2026 ok (keine Golden-Datei geändert, CI grün; Speicher-Nachbesserung a504e7e) |
| #249/AK6 | Tests für AK1–AK3, AK7; Hilfe, BESCHREIBUNG.md, Spezifikation nachgeführt. | ☑ | **gilt** | wie oben | 25.11.2026 ok (Durchsicht) |
| #249/AK7 | Hinweis mit geschätztem steuerbarem Vermögen des ersten Steuerjahres. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK7» (#249) | 25.11.2026 ok (e2e grün) |

### #250 Verheiratet mit nur einer Person rechnet mit dem Tarif für Alleinstehende

[Issue #250](https://github.com/ingen63/VivaPlan/issues/250) · geschlossen · Umsetzung: 7363c92

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #250/AK1 | «Verheiratet» auch mit einer Person; Hilfe erklärt es. | ☑ | **gilt** | e2e `ui-planung.spec.js` «AK1» (#250) | 25.11.2026 ok (e2e grün, Hilfe 4 Sprachen) |
| #250/AK2 | Tarife und Abzüge für Verheiratete bei einer Person. | ☑ | **gilt** | `issue_250_ak2_…` (2) | 25.11.2026 ok (Tests grün) |
| #250/AK3 | Regeln für zwei Personen bleiben aus. | ☑ | **gilt** | `issue_250_ak3_…` | 25.11.2026 ok (Test grün) |
| #250/AK4 | Bestehende Planungen unverändert, Golden-Dateien unverändert. | ☑ | **gilt** | `issue_250_ak4_…` (2) | 25.11.2026 ok (Tests grün, keine Golden-Datei geändert) |
| #250/AK5 | Tests mit Handwert; Hilfe, BESCHREIBUNG.md, Spezifikation nachgeführt. | ☑ | **gilt** | wie oben | 25.11.2026 ok (Durchsicht) |

### #251 Eingabehilfe aus der Veranlagung: Säule 3a nicht doppelt abziehen

[Issue #251](https://github.com/ingen63/VivaPlan/issues/251) · geschlossen · Umsetzung: dd4e473

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #251/AK1 | Feld «davon Säule 3a laut Veranlagung», Abzug bei eingeschalteter Säule 3a. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK1» (#251) | 25.11.2026 ok (e2e grün) |
| #251/AK2 | Hinweis bei leerem Feld. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK2, AK3» (#251) | 25.11.2026 ok (e2e grün) |
| #251/AK3 | Hinweis beim eigenen Wert nennt die Doppelzählung. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK2, AK3» (#251) | 25.11.2026 ok (e2e grün) |
| #251/AK4 | e2e-Test für AK1 und AK2; Hilfe nachgeführt. | ☑ | **gilt** | wie oben | 25.11.2026 ok (Hilfe 4 Sprachen) |

### #253 «Ohne Pensionskasse» im Abschnitt Vorsorge, Pensionskasse dann gesperrt

[Issue #253](https://github.com/ingen63/VivaPlan/issues/253) · geschlossen · Umsetzung: 0286c98

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #253/AK1 | Schalter zuoberst in der Karte «Pensionskasse», nicht mehr unter «Haushalt & Projekt»; gespeichert in `household.persons.N.noPensionFund`. | ☑ | **gilt** | e2e `ui-steuern.spec.js` AK1 (#253) | 24.11.2026 ok (e2e grün) |
| #253/AK2 | Gesetzt: alle PK-Felder der Person schreibgeschützt und grau, AHV bleibt bearbeitbar. | ☑ | **gilt** (Link «ändern» zu Meilensteinen bleibt klickbar) | e2e `ui-steuern.spec.js` AK2 (#253) | 24.11.2026 ok (e2e grün) |
| #253/AK3 | PK rechnet mit 0, Werte bleiben gespeichert, Warnung #152 entfällt. | ☑ | **gilt** | `tests/no_pension_fund.rs` | 24.11.2026 ok (Handwerte 2 083.33 / 0) |
| #253/AK4 | Ohne Schalter unverändert, Golden unverändert. | ☑ | **gilt** | `golden_masters` | 24.11.2026 ok (1206/1206 grün) |
| #253/AK5 | Tests, Hilfe 4 Sprachen, BESCHREIBUNG, Spezifikation nachgeführt. | ☑ | **gilt** | — | 24.11.2026 ok (Durchsicht) |

### #255 Feld «Steuerwert» der Liegenschaft zu schmal

[Issue #255](https://github.com/ingen63/VivaPlan/issues/255) · geschlossen · Umsetzung: b0d6f2a

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #255/AK1 | Betrag bis 99 999 999 und Prozentwert ganz sichtbar, auch in der kleinsten Fensterbreite. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK1, AK3» (#255) | 25.11.2026 ok (e2e grün) |
| #255/AK2 | Andere Felder mit Auswahl und Betrag unverändert. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK2» (#255) | 25.11.2026 ok (e2e grün) |
| #255/AK3 | e2e-Test mit 1 250 000. | ☑ | **gilt** | e2e `ui-steuern.spec.js` «AK1, AK3» (#255) | 25.11.2026 ok (e2e grün) |

### #256 e2e-Test #232: Warnung zum Erwerbseinkommen für Person 2 fehlt

[Issue #256](https://github.com/ingen63/VivaPlan/issues/256) · geschlossen · Umsetzung: ba8513b (#247)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #256/AK1 | Ursache benannt (Test oder App, seit welchem Commit). | ☑ | **gilt** (Test veraltet seit #236, bdff79d: zweite Person mit Schalter «Einkommen endet» angelegt; behoben durch #247, ba8513b) | – | 25.11.2026 ok (Durchsicht) |
| #256/AK2 | Warnung für Person 2 nennt den Betrag pro Jahr bei ausgeschaltetem Schalter; mit Schalter entfällt sie. | ☑ | **gilt** | e2e `ui-planung.spec.js` #232/AK1–AK5 | 25.11.2026 ok (e2e grün) |
| #256/AK3 | `npx playwright test ui-planung.spec.js -g "232"` ist grün. | ☑ | **gilt** | e2e `ui-planung.spec.js` #232/AK1–AK5 | 25.11.2026 ok (1 passed) |

### #257 Auswahl «Steuerwert» bei Immobilien in Französisch und Italienisch abgeschnitten

[Issue #257](https://github.com/ingen63/VivaPlan/issues/257) · geschlossen · Umsetzung: 4c5de87

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #257/AK1 | Die Auswahl für den Steuerwert zeigt in de, en, fr und it jede Wahl vollständig, ohne Abschneiden. | ☑ | **gilt** (Auswahl so breit wie die längste Wahl, Betrag bricht bei Platzmangel um; Ursache war die feste Breite aus #255) | e2e `ui-textfit.spec.js` AK1 (#257) | 24.11.2026 ok (e2e grün, 4 Sprachen, 1440 und 1000 px, alle drei Wahlen) |
| #257/AK2 | `npx playwright test ui-textfit.spec.js` ist in allen vier Sprachen grün. | ☑ | **gilt** | e2e `ui-textfit.spec.js` | 24.11.2026 ok (72/72 grün zusammen mit `ui-steuern.spec.js`) |

### #258 Test «Bestätigung ab 60 Sekunden» scheitert im Abdeckungslauf an fester Zeitgrenze

[Issue #258](https://github.com/ingen63/VivaPlan/issues/258) · geschlossen · Umsetzung: d0ac8dc

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #258/AK1 | «Nichts gerechnet» vergleicht mit der geschätzten Rechenzeit statt festen 30 s. | ☑ | **gilt** | `issue_211_ak3_confirmation_from_60_seconds` | 24.11.2026 ok (Durchsicht) |
| #258/AK2 | Test mit und ohne Abdeckung grün; Push-Hook läuft durch. | ☑ | **gilt** | `issue_211_ak3_confirmation_from_60_seconds` | 24.11.2026 ok (94/94 mit Abdeckung, Push-Hook grün) |

### #259 Sprachtest meldet Namen der Immobilie in «Abzüge vom Vermögen» als fehlende Übersetzung

[Issue #259](https://github.com/ingen63/VivaPlan/issues/259) · geschlossen · Umsetzung: 0a1b51c

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #259/AK1 | Beschriftung aus Daten der Planung gekennzeichnet, nicht als fehlende Übersetzung gemeldet; ohne Namen bleibt «Steuerwert» geprüft. | ☑ | **gilt** (auch Währung als Spaltenüberschrift, nach Kommentar) | `ui-sprache.spec.js` #170/AK1 | 25.11.2026 ok (e2e grün) |
| #259/AK2 | `npx playwright test ui-sprache.spec.js` ist grün. | ☑ | **gilt** | `ui-sprache.spec.js` | 25.11.2026 ok (63/63, dreifach wiederholt) |

### #261 Linux-Paket enthält /usr/bin/vivaplan nicht, Release-Entwurf fehlt

[Issue #261](https://github.com/ingen63/VivaPlan/issues/261) · geschlossen · Umsetzung: c81dbd2, b1f9d01

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #261/AK1 | Ursache benannt (Inhalt des .deb im Protokoll). | ☑ | **gilt** | Lauf 45577107168 | 25.11.2026 ok (Pfade im .deb ohne `./`) |
| #261/AK2 | Das .deb enthält `/usr/bin/vivaplan`, die Prüfung erkennt es. | ☑ | **gilt** | Lauf 45577107168 | 25.11.2026 ok (Schritt «Kommandozeile im Paket» grün) |
| #261/AK3 | `pakete.yml` läuft für Linux grün durch. | ☑ | **gilt** | Lauf 45577107168 | 25.11.2026 ok (grün) |

### #262 Vor jedem Versions-Tag Pakete für alle Plattformen von Hand bauen

[Issue #262](https://github.com/ingen63/VivaPlan/issues/262) · geschlossen · Umsetzung: 429c81d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #262/AK1 | Ablauf in `docs/ENTWICKLUNG.md` «Ablauf pro Release». | ☑ | **gilt** | kein Test | 25.11.2026 ok (Durchsicht) |
| #262/AK2 | `rust-test-agent.md` hält Hinweis bzw. Auslösen vor einem Tag fest. | ☑ | **gilt** | kein Test | 25.11.2026 ok (Durchsicht) |

### #260 Clippy-Regel chunks_exact_to_as_chunks in measure.rs

[Issue #260](https://github.com/ingen63/VivaPlan/issues/260) · geschlossen · Umsetzung: 043779c

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #260/AK1 | `cargo clippy --workspace --all-targets -- -D warnings` ohne Befund, lokal und in CI. | ☑ | **gilt** | Job `clippy` | 25.11.2026 ok (lokal und Lauf 45594073984) |
| #260/AK2 | Test in `measure.rs` rechnet unverändert (`as_chunks::<12>()`). | ☑ | **gilt** | `crates/engine/tests/measure.rs` | 25.11.2026 ok (Engine-Tests grün) |

### #263 MCP-Server: Pläne nur in freigegebenen Ordnern, für alle KIs

[Issue #263](https://github.com/ingen63/VivaPlan/issues/263) · geschlossen · Umsetzung: bb206f3, 5b62f84, df8b47e · Kriterien vor Beginn geändert (keine Sandbox), Entscheid zu AK4 im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #263/AK1 | Manifest fragt beim Installieren nach einem Planordner (`user_config`, Ordner, Pflicht) und übergibt ihn als `--allow-dir`; `tools/mcpb.py check` prüft das. | ☑ | **gilt** | [test_mcpb.py](../tools/test_mcpb.py) `issue_263_ak1_…` (2 Tests), `mcpb.py check` auf lokal gebautem Paket; [QA.md](QA.md) «Mit KI verbinden», Ein-Klick-Paket | 28.11.2026 ok (Tests; von Hand in Claude Desktop: fragt nach dem Planordner) |
| #263/AK2 | Mit `--allow-dir` endet `plan_open` ausserhalb mit verständlichem Fehler (`..`, symbolische Links); ohne wie heute. | ☑ | **gilt** (Unterordner zählen dazu) | `edit::tests::issue_263_ak2_…`, `mcp::tests::issue_263_ak2_…`, MCP `issue_263_ak2_ak3_plan_folder_over_stdio`, `issue_263_ak2_allow_dir_needs_an_existing_folder` | 25.11.2026 ok (Tests) |
| #263/AK3 | Mit `--allow-dir` laufen `plan_open`, `plan_set`, `simulation_run`, `evaluate`, `result_get`, `plan_apply`, `plan_save` wie heute. | ☑ | **gilt** | MCP `issue_263_ak2_ak3_plan_folder_over_stdio`, `edit::tests::issue_263_ak3_…`, `test_mcpb.py` `issue_263_ak2_ak3_…` | 25.11.2026 ok (Tests) |
| #263/AK4 | Dialog «Mit KI verbinden» lässt einen Planordner wählen und setzt ihn als `--allow-dir` in die Zeilen für alle vier KI-Programme. | ☑ | **gilt** (Vorschlag: Ordner der zuletzt geöffneten Planung, sonst Dokumente) | e2e [ui-ki.spec.js](../e2e/ui-ki.spec.js) AK4 (#263, 4 Tests), `issue_263_ak4_…` (App, 2 Tests; Rechenkern 1 Test) | 25.11.2026 ok (Tests); nativer Ordnerdialog nur von Hand ([QA.md](QA.md) Schritt 5) |
| #263/AK5 | Schalter «nur lesen» (Standard aus) im Paket und im Dialog: eingeschaltet kein `plan_save`; Rechnen und Ändern gehen weiter. | ☑ | **gilt** (Paket übergibt `--read-only=true\|false`) | MCP `issue_263_ak5_read_only_switch_over_stdio`, `mcp::tests::issue_263_ak5_…`, e2e AK5 (#263), `mcpb.py check` | 28.11.2026 ok (Tests; von Hand in Claude Desktop: «nur lesen» ohne `plan_save`) |
| #263/AK6 | Hilfe «KI-Programme verbinden» und `docs/BESCHREIBUNG.md` erklären Warnung, Planordner und «nur lesen». | ☑ | **gilt** | `make i18n-check`, e2e `ui-sprache`, Durchsicht 4 Sprachen | 25.11.2026 ok (Durchsicht) |

### #264 Wohnanteil der Lebenshaltungskosten ohne Amortisation

[Issue #264](https://github.com/ingen63/VivaPlan/issues/264) · geschlossen · Umsetzung: 838dc12

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #264/AK1 | Wohnanteil mit Miete, Zins, Nebenkosten, ohne Amortisation; Beispiel ergibt 6'500. | ☑ | **gilt** | `housing::tests::issue_264_ak1_housing_share_without_amortization` | 25.11.2026 ok (Test) |
| #264/AK2 | Änderung der Amortisation ändert die Lebenshaltung ohne Wohnen nicht. | ☑ | **gilt** | `cash_housing::issue_264_ak2_…`, e2e `ui-planung.spec.js` AK2 | 25.11.2026 ok (Test, e2e) |
| #264/AK3 | Amortisation fliesst weiter als Ausgabe (Schuldabbau bzw. Einzahlung). | ☑ | **gilt** | `cash_housing::issue_264_ak3_amortization_still_paid` | 25.11.2026 ok (Test) |
| #264/AK4 | Bestehende Planungen beim Öffnen angepasst, Ergebnis gleich, Hinweis. | ☑ | **gilt** | `cash_housing::issue_264_ak4_…`, `upgrade::tests::issue_264_ak4_map_series_forms` | 25.11.2026 ok (Test; Upgrade mit Marke `flows.amortExcluded`, Golden unverändert) |
| #264/AK5 | `spending_below_housing` verwendet denselben Wohnanteil. | ☑ | **gilt** | `cash_housing::issue_264_ak5_check_uses_share_without_amortization` | 25.11.2026 ok (Test) |
| #264/AK6 | Feldtext, Hilfe und `docs/BESCHREIBUNG.md` nennen die neue Abgrenzung. | ☑ | **gilt** | e2e `ui-planung.spec.js` AK6 | 25.11.2026 ok (e2e, Durchsicht) |

### #265 Reale Endvermögen je Perzentil nicht aufsteigend

[Issue #265](https://github.com/ingen63/VivaPlan/issues/265) · geschlossen · Umsetzung: c9df8b7

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #265/AK1 | Rechenkern liefert Perzentile nach nominaler und realer Ordnung mit Lauf, Endvermögen und Ereignissen. | ☑ | **gilt** | `batch::tests::issue_265_ak1_…`, `simulation::issue_265_ak3_…` | 25.11.2026 ok (Tests) |
| #265/AK2 | Beim Öffnen steht der Umschalter auf «Heutige Kaufkraft». | ☑ | **gilt** | e2e `ui-ergebnisse.spec.js` AK2 (#265) | 25.11.2026 ok (e2e) |
| #265/AK3 | Tabelle, Einzelläufe, Jahreswerte, Immobilienverkäufe und Kennzahlen folgen der gewählten Ordnung; Werte steigen in beiden Stellungen. | ☑ | **gilt** | e2e AK3 (#265), `ui-optimierung.spec.js` #24 | 25.11.2026 ok (e2e) |
| #265/AK4 | Vergleich und Szenarien (realer Median) folgen derselben Regel; Hinweis angepasst. | ☑ | **gilt** | `simulation::issue_265_ak4_…`, e2e `ui-vergleich.spec.js` #126/AK2 | 25.11.2026 ok (Test, e2e) |
| #265/AK5 | Ältere Ergebnisse ohne reale Ordnung: Hinweis und bisherige Darstellung, ohne Fehler. | ☑ | **gilt** | e2e AK5 (#265), `ui-vergleich.spec.js` #128 | 25.11.2026 ok (e2e) |
| #265/AK6 | Bericht und Kurzfassung (digest, MCP) nennen die reale Ordnung und welche gilt. | ☑ | **gilt** | `digest::issue_265_ak6_…`, `report::tests::issue_265_ak6_…`, MCP `issue_265_ak6_…` | 25.11.2026 ok (Tests) |
| #265/AK7 | Hilfe und BESCHREIBUNG erklären die Ordnung; Golden mit `Golden: #265` nachgeführt. | ☑ | **gilt** | `golden_masters`, `#helpcheck`, `make i18n-check` | 25.11.2026 ok (Durchsicht 4 Sprachen, nur neue Golden-Felder) |

### #266 Vermögensverzehr und Belehnung ab der Pensionierung in der Tragbarkeit

[Issue #266](https://github.com/ingen63/VivaPlan/issues/266) · geschlossen · Umsetzung: 051b363, d06e4b2

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #266/AK1 | Einstellungen mit Schalter Vermögensverzehr (aus), Satz 3 %, Belehnung ab der Pensionierung 65 %; ältere Einstellungen erhalten Standardwerte. | ☑ | **gilt** | e2e `ui-planung.spec.js` AK1 (#266), `issue_266_ak1_affordability_defaults_and_saved_values` | 25.11.2026 ok (Tests grün) |
| #266/AK2 | Einkommen der Tragbarkeit mit Satz × freies Vermögen bei Kauf und Erneuerung; Handwert 120'000; ausgeschaltet wie heute. | ☑ | **gilt** | `issue_266_ak2_…` | 25.11.2026 ok (Tests grün) |
| #266/AK3 | Beim Kauf nur Vermögen nach Eigenkapital, negatives ohne Vermögensverzehr. | ☑ | **gilt** | `issue_266_ak3_…` | 25.11.2026 ok (Handwert 625'000, Simulation) |
| #266/AK4 | Nach der Pensionierung aller: Erneuerung auf 650'000 begrenzt, Kauf höchstens 65 %. | ☑ | **gilt** | `issue_266_ak4_…` | 25.11.2026 ok (Tests grün) |
| #266/AK5 | Golden-Dateien mit Begründung nachgeführt, falls nötig. | ☑ | **gilt** (keine Änderung nötig) | `golden_masters` | 25.11.2026 ok (unverändert) |
| #266/AK6 | Planung, Kommandozeile und MCP-Server mit denselben Einstellungen; `describe` nennt sie. | ☑ | **gilt** | `appdata`-Tests, `describe` | 25.11.2026 ok (Durchsicht, Tests grün) |
| #266/AK7 | Hinweis, Werte, Hilfe und BESCHREIBUNG nennen die neuen Werte und die verschiedene Praxis der Banken. | ☑ | **gilt** | e2e AK1 (#266), `make i18n-check` | 25.11.2026 ok (Durchsicht, 4 Sprachen) |

### #267 README in vier Sprachen auf den aktuellen Stand, KI-Anbindung herausstreichen

[Issue #267](https://github.com/ingen63/VivaPlan/issues/267) · geschlossen · Umsetzung: d30a77f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #267/AK1 | Eigener Abschnitt zur KI-Anbindung in allen vier README (Beispielfrage, KI-Programme, Einrichtung, Daten, Planordner und «nur lesen»); Hinweis weit oben. | ☑ | **gilt** | [docs.test.js](../e2e/unit/docs.test.js) `#267/AK1, #267/AK3, #267/AK4` | 25.11.2026 ok (Test, Durchsicht 4 Sprachen) |
| #267/AK2 | Liste «Was VivaPlan kann» entspricht dem aktuellen Stand; nichts Veraltetes. | ☑ | **gilt** | Durchsicht gegen `CHANGELOG.md`, `docs/BESCHREIBUNG.md` | 25.11.2026 ok (Durchsicht) |
| #267/AK3 | Installation nennt das `.mcpb`-Paket auf der Release-Seite und stimmt mit den Paketen überein. | ☑ | **gilt** (Assets v1.0.0-beta.5: dmg, mcpb, deb, AppImage, exe, msi; Link auf die Release-Seite allgemein) | [docs.test.js](../e2e/unit/docs.test.js) `#267/AK1, #267/AK3, #267/AK4` | 25.11.2026 ok (Test, `gh release view`) |
| #267/AK4 | Vier Sprachfassungen mit gleichem Inhalt und gleicher Gliederung; Begriffe wie in der App; «ss», «Sie». | ☑ | **gilt** | [docs.test.js](../e2e/unit/docs.test.js) `#267/AK1, #267/AK3, #267/AK4` (Gliederung) | 25.11.2026 ok (Test, Begriffe aus `i18n/*.json` und Hilfe) |
| #267/AK5 | Alle Links funktionieren; Bildschirmfotos aktuell oder unverändert. | ☑ | **gilt** (Bilder aus #245 unverändert) | [docs.test.js](../e2e/unit/docs.test.js) `#267/AK5`, `make ui-unit` | 25.11.2026 ok (Test; externe Links 200, Videos `user-attachments` ohne Anmeldung 403, unverändert) |

### #268 Teaser-Video: KI-Anbindung zeigen, privat und lokal auch ohne KI

[Issue #268](https://github.com/ingen63/VivaPlan/issues/268) · geschlossen · Umsetzung ausserhalb des Repos in `local/video/` (`ki-bild.js` neu, `szenen.js` `TEASER_EXTRA`, `schnitt.js` Teaser 40 s mit Musikschleife), kein Code-Commit; Upload vorbereitet in `local/video/UPLOAD-268.md`

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #268/AK1 | Der Teaser enthält mindestens eine Szene zur KI-Anbindung mit Bild aus der App (Dialog «Mit KI verbinden») und einer Texttafel, die zeigt, was man die KI fragen kann. | ☑ | **gilt** (8.5 s ab 23 s: App mit offenem Dialog, dann vergrössert Planordner und «Nur lesen» mit Mauszeiger und Häkchen; Tafel «Fragen Sie Ihre KI: «Reicht es, wenn ich mit 63 gehe?»»; Programmpfad und Planordner als Beispielwerte, keine Pfade des Rechners) | Standbilder mit `ffmpeg` bei 21–38.5 s, 16:9 und Quadrat, je Sprache | 25.11.2026 ok (Durchsicht der Standbilder) |
| #268/AK2 | Eine Tafel sagt klar, dass VivaPlan privat und lokal ist und ohne KI voll funktioniert; mit einem lokalen Modell verlassen die Daten den Rechner nicht. | ☑ | **gilt** (ganzflächige Tafel 5 s: «Privat und lokal – auch ganz ohne KI» / «Mit einem lokalen Modell bleibt alles auf Ihrem Rechner.»; die Schlusstafel «VivaPlan – lokal und privat» entfällt, damit es sich nicht wiederholt) | Standbilder bei 33 s, 16:9 und Quadrat, je Sprache | 25.11.2026 ok (Durchsicht) |
| #268/AK3 | Texttafeln in de, en, fr, it (Begriffe wie in `crates/app/ui/i18n/*.json`); Teaser und quadratische Fassung in allen vier Sprachen neu erzeugt. | ☑ | **gilt** (KI/AI/IA, Planordner, «Nur lesen» aus dem Dialog selbst; it mit «Sua/Suo» wie `it.json`; Länge 40 s, Musik mit Überblendung wiederholt) | 8 Dateien, je 40 s, Ton ohne Lücke (`silencedetect`); Standbilder: Tafeln lesbar, nichts abgeschnitten (fr/it zweizeilig) | 25.11.2026 ok (Durchsicht; angehört nicht) |
| #268/AK4 | Die neuen Videos sind wie die bisherigen auf archive.org abgelegt; ändern sich die Adressen, sind `links.json`, README und Hilfe nachgeführt und `e2e/ui-videos.spec.js` grün. | ☑ | **gilt** (gleiche Dateinamen in den bestehenden Items `vivaplan-video-<l>`, Adressen bleiben; Teaser ist im Repo nicht verlinkt) | Upload-Anleitung `local/video/UPLOAD-268.md` | 26.11.2026 ok (laut Benutzer hochgeladen, gleiche Adressen; nichts nachzuführen) |

### #271 Pflegeheim als eigener Baustein mit Wohnkosten und Verkauf

[Issue #271](https://github.com/ingen63/VivaPlan/issues/271) · geschlossen · Umsetzung: 1a029ac · Entscheide vor der Umsetzung im Issue (AK9 im Kommentar)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #271/AK1 | Je Person Pflegeheim-Eintritt (Alter oder Datum), monatliche Kosten (mit Teuerung) und «Wohneigentum verkaufen ja/nein» erfassbar; ohne Eintrag wie heute (Golden-Dateien unverändert). | ☑ | **gilt** (`household.persons[i].careHome`, Karte im Reiter «Vorsorge»; Eintritt auch als Meilenstein) | `care_home::issue_271_ak1_…` (2), `golden::*`, e2e [ui-pflegeheim.spec.js](../e2e/ui-pflegeheim.spec.js) AK1 (#271) | 26.11.2026 ok (Tests) |
| #271/AK2 | Alleinstehend mit Miete, Heim ab 85 mit 9 000/Monat: ab dem Eintrittsmonat keine Miete, Heimkosten in den Ausgaben (eigene Spalte in den Jahreswerten). | ☑ | **gilt** (Spalte «Heimkosten», Balken, Ereignis) | `issue_271_ak2_…` (2), e2e AK2 (#271) | 26.11.2026 ok (Tests) |
| #271/AK3 | Eigentumswohnung, «verkaufen ja», Miete «nach Verkauf»: Verkauf im Eintrittsmonat, Miete beginnt nicht; Hypothek, Unterhalt und Eigenmietwert enden. | ☑ | **gilt** (Eigenmietwert bildet der Rechenkern nicht eigens ab, er ist Teil des eigenen Abzugswerts) | `issue_271_ak3_…` (2) | 26.11.2026 ok (Tests) |
| #271/AK4 | «verkaufen nein»: Liegenschaft bleibt mit Kosten, Heimkosten zusätzlich; Notverkauf wie heute, auch dann keine Miete. | ☑ | **gilt** | `issue_271_ak4_keep_the_property` | 26.11.2026 ok (Test) |
| #271/AK5 | Paar, eine Person im Heim: Wohnkosten laufen weiter, Heimkosten dazu, kein Verkauf bis beide im Heim sind. | ☑ | **gilt** (ohne Todesfall, wie entschieden; «verkaufen» bei einer der beiden Personen genügt) | `issue_271_ak5_couple_…` | 26.11.2026 ok (Test) |
| #271/AK6 | Hinweis in der Prüfung, wenn nach dem Verkauf der letzten Liegenschaft weder Pflegeheim noch Miete erfasst ist; kein Hinweis, wenn eines greift. | ☑ | **gilt** (`housing_missing_after_sale`; nach einem Verkauf wegen des Heims folgt das Heim immer) | `issue_271_ak6_…` (2), e2e AK6 (#271) | 26.11.2026 ok (Tests) |
| #271/AK7 | «Immobilien nie verkaufen» hat Vorrang vor «verkaufen ja». | ☑ | **gilt** (Warnung `care_home_never_sell`) | `issue_271_ak7_…` (2) | 26.11.2026 ok (Tests) |
| #271/AK8 | CLI, MCP (`plan_set`, `describe`) und Bericht kennen die Felder; Hilfe (4 Sprachen) und `docs/BESCHREIBUNG.md`; Texte in `de.json`. | ☑ | **gilt** (Bericht mit Spalte `care`) | `report::tests::issue_271_ak8_…`, `mcp::tools::tests::issue_271_ak8_…`, e2e AK8 (#271), `make ui-texts`, `make i18n-check` | 26.11.2026 ok (Tests, CLI von Hand, Durchsicht 4 Sprachen) |
| #271/AK9 | Heimkosten als Krankheitskosten bei Bund und Kanton abziehbar über 5 % des Nettoeinkommens; Beispiel 60 000 / 108 000 → Abzug 105 000, steuerbar nicht unter 0. | ☑ | **gilt** (Kriterium aus dem Kommentar; Regel in Hilfe und `docs/ENTWICKLUNG.md`) | `issue_271_ak9_…` (3) | 26.11.2026 ok (Tests) |

### #272 Steuern: Wohnort als Standard, übrige Angaben als Annahmen

[Issue #272](https://github.com/ingen63/VivaPlan/issues/272) · geschlossen · Umsetzung: df3ab5a, fafd7b3 · Entscheide vor der Umsetzung (25.11.2026) und Messung #276 im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #272/AK1 | Im Modus «Wohnort» zuerst nur Gemeinde (Suche über alle Gemeinden, Kanton ergibt sich) und Konfession. | ☑ | **gilt** | e2e [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) AK1, AK2, AK4 (#272); #63 AK1, AK2 | 26.11.2026 ok (Tests) |
| #272/AK2 | Zeile «Annahmen» mit den Vorgaben in Worten; Klick öffnet die Einstellungen. | ☑ | **gilt** (nach Entscheid: Säule-3a-Abzug ein, Vorschlag des Kantons bis und ab Pensionierung gesetzt) | e2e AK1, AK2, AK4 (#272), `issue_272_ak4_…` | 26.11.2026 ok (Tests) |
| #272/AK3 | Zwei Zahlen in heutigen Preisen, auf 100 gerundet; nur eine, wenn die Pensionierung vor dem Start liegt. | ☑ | **gilt** (Wert aus dem Rechenkern: `PreviewOut.taxEstimates`) | `issue_272_ak3_…` (4), e2e AK3 (#272) | 26.11.2026 ok (Tests) |
| #272/AK4 | Neue Planungen im Modus «Wohnort» ohne Gemeinde; Prüfung meldet die fehlende Gemeinde. | ☑ | **gilt** (`blank_plan`, auch MCP `plan_open` mit `new`) | `issue_272_ak4_…`, `issue_63_ak8_…`, `issue_151_ak6_…`, `issue_269_…`, e2e #269 AK1, #14 | 26.11.2026 ok (Tests) |
| #272/AK5 | «Eigene Tabellen» unter «Experte», nicht mehr gleichrangiger Modus. | ☑ | **gilt** (nach Entscheid nur für Planungen, die sie benutzen) | e2e AK5, AK6 (#272) | 26.11.2026 ok (Test) |
| #272/AK6 | Bestehende Planungen unverändert, Golden unverändert; Knopf «Auf Wohnort umstellen» mit vorher/nachher, rückgängig. | ☑ | **gilt** | e2e AK5, AK6 (#272), `golden::*` | 26.11.2026 ok (Tests) |
| #272/AK7 | e2e-Tests: neue Planung, eigene Tabellen mit Umstellknopf, zwei Kennzahlen. | ☑ | **gilt** | e2e «… (#272)» (5 Tests) | 26.11.2026 ok (Tests) |
| #272/AK8 | Hilfe (Editor, Referenz), `BESCHREIBUNG.md` und Spezifikation nachgeführt. | ☑ | **gilt** (Hilfe 4 Sprachen, `ENTWICKLUNG.md`) | e2e AK8 (#272), `make i18n-check`, `make ui-texts` | 26.11.2026 ok (Tests, Durchsicht) |

### #273 Vorgabe für den Steuerwert der Immobilien

[Issue #273](https://github.com/ingen63/VivaPlan/issues/273) · geschlossen · Umsetzung: a1f9a3d · Entscheide vor der Umsetzung (25.11.2026) und Messung #276 im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #273/AK1 | Neue Planungen: Liegenschaften (Besitz, Kauf geplant) ohne eigenen Steuerwert mit einer Vorgabe als Anteil am Marktwert, je Kanton oder einheitlich. | ☑ | **gilt** (nach Entscheid einheitlich 50 %; Kennzeichen `realestate.defaultTaxValue` aus `blank_plan`, Anteil aus dem Rechenkern) | `issue_273_ak1_…` (2), `mcp::tools::tests::issue_273_…`, e2e [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) AK1, AK2 (#273) | 26.11.2026 ok (Tests) |
| #273/AK2 | Karte zeigt «Steuerwert: Vorgabe (xx % des Marktwerts)» und das Feld zum Überschreiben; eigener Wert ersetzt die Vorgabe. | ☑ | **gilt** | e2e AK1, AK2 (#273) | 26.11.2026 ok (Test) |
| #273/AK3 | Bestehende Planungen unverändert mit dem Marktwert, Golden-Dateien unverändert; Hinweis bietet die Vorgabe an. | ☑ | **gilt** | `issue_273_ak3_…`, `golden::*`, e2e AK3 (#273) | 26.11.2026 ok (Tests) |
| #273/AK4 | Beispiel mit Handwert (Marktwert 1 000 000, Hypothek 400 000). | ☑ | **gilt** (nach Entscheid: Vorgabe 50 % → 100 000; eigener Anteil 70 % → 300 000) | `issue_273_ak4_example_by_hand` | 26.11.2026 ok (Test) |
| #273/AK5 | Zusammenstellung des steuerbaren Vermögens (#249) nennt die Herkunft «Vorgabe». | ☑ | **gilt** | `issue_273_ak5_…`, e2e AK5 (#273) | 26.11.2026 ok (Tests) |
| #273/AK6 | Hilfe, `BESCHREIBUNG.md` und Spezifikation nachgeführt, mit Quelle der Vorgabe. | ☑ | **gilt** (Hilfe 4 Sprachen, `ENTWICKLUNG.md`, `GLOSSAR.md`, `describe`) | e2e AK6 (#273), `make i18n-check`, `make ui-texts` | 26.11.2026 ok (Tests, Durchsicht) |

### #274 Abzüge aus der letzten Steuerrechnung übernehmen

[Issue #274](https://github.com/ingen63/VivaPlan/issues/274) · geschlossen · Umsetzung: 624a171 · Entscheide vor der Umsetzung (25.11.2026) und Messung #276 im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #274/AK1 | Dialog «Aus der Steuerrechnung übernehmen» mit Steuerjahr, steuerbarem Einkommen, steuerbarem Vermögen, optional Total Steuern. | ☑ | **gilt** (nach Entscheid zusätzlich Total der Einkünfte) | e2e [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) AK1, AK2, AK3, AK7 (#274) | 26.11.2026 ok (Tests) |
| #274/AK2 | Vor der Pensionierung: Abzug = Einkommen − steuerbares Einkommen, nie negativ, als eigener Wert ab Start. | ☑ | **gilt** (nach Entscheid: Total der Einkünfte statt Einkommen der Planung; Säule 3a separat) | `issue_274_ak2_…` (2), `issue_274_ak3_example_by_hand`, e2e AK1, AK2, AK3, AK7 | 26.11.2026 ok (Tests) |
| #274/AK3 | Ab der Pensionierung: Vorschlag ohne Erwerb + persönlicher Rest; Handwert-Beispiel 25 000 / 21 000 / 4 000 / 9 000 → 13 000. | ☑ | **gilt** (nach Entscheid: Standardabzug mit Erwerb für den ganzen Haushalt) | `issue_274_ak3_…` (4), `issue_274_ak2_ak3_rows_…` | 26.11.2026 ok (Tests) |
| #274/AK4 | Pensionierung vor dem Start: übernommener Abzug ab Start, kein Rest. | ☑ | **gilt** | `issue_274_ak4_retired_before_the_start`, e2e AK4 | 26.11.2026 ok (Tests) |
| #274/AK5 | Steuerbares Vermögen: Differenz zur Planung, Vorschlag Steuerwert-Anteil oder Vermögensabzug, nur nach Bestätigung. | ☑ | **gilt** (31.12. des ersten Jahres, Sozialabzüge aus dem Vermögenstarif geschätzt) | `issue_274_ak5_…` (4), e2e AK5 | 26.11.2026 ok (Tests) |
| #274/AK6 | Mit Total Steuern eigene Schätzung und Abweichung; kein Korrekturfaktor; Hinweis ab 15 %. | ☑ | **gilt** | `issue_274_ak6_…`, `issue_274_ak5_ak6_values_by_hand`, e2e AK6 | 26.11.2026 ok (Tests) |
| #274/AK7 | Herkunft «aus Steuerrechnung <Jahr>» im Tooltip der Abzüge und in den Parametern des Laufs. | ☑ | **gilt** (auch Kopfzeile und Annahmen; von Hand geändert entfällt sie) | e2e AK1, AK2, AK3, AK7 und AK7 (#274) | 26.11.2026 ok (Tests) |
| #274/AK8 | Nur im Modus «Wohnort»; mit eigenen Tabellen kein Knopf. | ☑ | **gilt** | e2e AK8, `issue_274_ak8_…` | 26.11.2026 ok (Tests) |
| #274/AK9 | Prüfung: Steuerjahr nicht nach dem Start, Beträge ≥ 0 (Fehler am Feld). | ☑ | **gilt** (auch fehlende Pflichtwerte) | `issue_274_ak9_…`, e2e AK9 | 26.11.2026 ok (Tests) |
| #274/AK10 | Tests: Handwert-Beispiel, Pensionierung vor dem Start, e2e für den Dialog. | ☑ | **gilt** | `issue_274_…` (14), e2e «… (#274)» (8) | 26.11.2026 ok (Tests) |
| #274/AK11 | Hilfe, `BESCHREIBUNG.md` und Spezifikation nachgeführt. | ☑ | **gilt** (Hilfe 4 Sprachen mit Referenz, `ENTWICKLUNG.md`, `describe`) | `make i18n-check`, `make ui-texts`, Hilfe-Tests | 26.11.2026 ok (Tests) |

### #275 Abzüge im Einzelnen unter «Experte»

[Issue #275](https://github.com/ingen63/VivaPlan/issues/275) · geschlossen · Umsetzung: 9de30d6

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #275/AK1 | Abzüge vom Einkommen (Zeilen, zusätzlich), Abzüge vom Vermögen, Tarife mit der Teuerung und eigene Tabellen zugeklappt unter «Experte»; Planungen mit eigenen Werten darin öffnen ihn. | ☑ | **gilt** (Häkchen Säule 3a bleibt bei den Annahmen; auch bei Fehlern darin offen) | e2e [ui-steuern.spec.js](../e2e/ui-steuern.spec.js) «… (#275)» AK1, AK4 (2), AK1 | 26.11.2026 ok (Tests) |
| #275/AK2 | Einmalige Abzüge (#230) ausserhalb, direkt erreichbar; Link «Einkauf als Abzug erfassen» in der PK-Karte legt einen einmaligen Abzug im Jahr des Einkaufs an. | ☑ | **gilt** (eigene Karte «Einmalige Abzüge»; Vorgabe Jahr nach dem Start, da die Planung kein Einkaufsdatum kennt; Fokus auf dem Steuerjahr) | e2e AK2, AK4 und AK2 (zwei Personen) | 26.11.2026 ok (Tests) |
| #275/AK3 | Rechnung und Speicherformat ändern nicht. | ☑ | **gilt** (kein Engine-Code, Golden unverändert) | `golden::*`, e2e AK1, AK4 (Planung unverändert) | 26.11.2026 ok (Tests) |
| #275/AK4 | e2e-Tests für Zuklappen, automatisches Aufklappen und Link aus der Pensionskasse. | ☑ | **gilt** | e2e «… (#275)» (6) | 26.11.2026 ok (Tests) |
| #275/AK5 | Hilfe nachgeführt. | ☑ | **gilt** (4 Sprachen, BESCHREIBUNG, ENTWICKLUNG) | e2e AK5, `make i18n-check`, `make ui-texts`, Hilfe-Tests | 26.11.2026 ok (Tests) |

### #276 Einfluss der Steuern für weitere Haushalte messen

[Issue #276](https://github.com/ingen63/VivaPlan/issues/276) · geschlossen · Umsetzung: nur Auswertung in `local/steuer/messung-276/` (nicht im Repo) · Entscheide vor der Umsetzung im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #276/AK1 | Drei erfundene Planungen: Ehepaar mit zwei Erwerbseinkommen, Mieter ohne Immobilien, Person mit 35 Jahren. | ☑ | **gilt** | `vivaplan validate` der drei Planungen | 26.11.2026 ok (CLI) |
| #276/AK2 | Je Planung gemessen (parametric, gleiche Pfade): Steuerfuss ±10 %, vier Wohnorte, Abzüge Vorschlag gegen keine, Steuerwert 100 % gegen Vorgabe; Kennzahlen Risiko, Endvermögen Median und 10 %-Quantil, Vermögen bei Pensionierung, Steuern vor und nach der Pensionierung. | ☑ | **gilt** (Steuerfuss im Modus «Eigene Tabellen», Steuerwert-Vorgabe 50 %, 5 000 Pfade) | `vivaplan evaluate` mit `exp-*.json` | 26.11.2026 ok (CLI) |
| #276/AK3 | Ergebnis als Tabelle in `local/steuer/` und Zusammenfassung im Konzept; ein Kommentar in #272, #273 und #274, falls sich die Rangliste der Stellschrauben ändert. | ☑ | **gilt** (Rangliste geändert: Abzüge vom Einkommen Rang 6 → 2; Kommentare geschrieben) | Durchsicht `tabellen.md`, Konzept 1e/2, Issue-Kommentare | 26.11.2026 ok (Durchsicht) |
| #276/AK4 | Planungen und Experimente sind abgelegt, damit die Messung wiederholbar ist. | ☑ | **gilt** | `./run_all.sh` zweimal, Tabellen identisch | 26.11.2026 ok (Wiederholung) |

### #277 README: App zu 100 % lokal, KI-Anbindung sendet Daten an die KI

[Issue #277](https://github.com/ingen63/VivaPlan/issues/277) · geschlossen · Umsetzung: 272df7f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #277/AK1 | Einleitung und Abschnitt «Ihre Daten bleiben bei Ihnen» sagen, dass die App zu 100 % lokal ist, und nennen die KI-Anbindung ausdrücklich als Ausnahme. | ☑ | **gilt** | kein Test (Durchsicht) | 26.11.2026 ok (Durchsicht, vier Sprachen) |
| #277/AK2 | Der KI-Abschnitt beginnt mit einem gut sichtbaren Hinweis: Mit einer Cloud-KI gehen die Daten, die die KI liest, an deren Anbieter; nur mit einem lokalen Modell bleibt alles auf dem Rechner; die Anbindung ist freiwillig. | ☑ | **gilt** (`[!IMPORTANT]`) | kein Test (Durchsicht) | 26.11.2026 ok (Durchsicht) |
| #277/AK3 | Alle vier Sprachfassungen haben denselben Inhalt; Deutsch mit «ss», Anrede «Sie». | ☑ | **gilt** | kein Test (Durchsicht) | 26.11.2026 ok (Durchsicht, kein «ß») |
| #277/AK4 | Links und Anker funktionieren (`make ui-unit`). | ☑ | **gilt** | `make ui-unit` | 26.11.2026 ok (42/42 grün) |

### #279 Teuerung im parametrischen Modell ab 1950, Startjahr einstellbar

[Issue #279](https://github.com/ingen63/VivaPlan/issues/279) · geschlossen · Umsetzung: 7a0dce2 · Entscheide: Fehler bei zu wenigen Jahren beim Rechnen (Feld `limits.inflationFrom`), gültig 1000–3000; Vorschau zeigt die Teuerung ebenfalls ab dem Startjahr

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #279/AK1 | In den Einstellungen gibt es das Feld «Teuerung im parametrischen Modell ab Jahr» mit dem Standardwert 1950. Es wird wie die übrigen Einstellungen lokal gespeichert, nicht in der Planungsdatei. | ☑ | **gilt** | `settings::tests::issue_279_ak1_…`, e2e `ui-planung.spec.js` «AK1, AK5 … (#279)» | 26.11.2026 ok (Tests) |
| #279/AK2 | Mittelwert und Streuung der Teuerung sowie ihre Korrelation mit Aktien und Obligationen stammen nur aus den Jahren ab dem Startjahr (Welt (JST) ab 1950: ≈ 2,2 %, ≈ 2,3 %). | ☑ | **gilt** (2.22 % / 2.34 %; ab 1900 2.26 % / 5.02 %) | `parametric_fit::issue_279_ak2_…`, `api::tests::issue_279_ak2_preview_…` | 26.11.2026 ok (Tests) |
| #279/AK3 | Die Parameter der Aktien und Mittelwert und Streuung der Obligationen ändern sich durch das Startjahr nicht. | ☑ | **gilt** | `parametric_fit::issue_279_ak3_…` | 26.11.2026 ok (Tests) |
| #279/AK4 | Ein Startjahr vor dem ersten Jahr der Reihe nutzt die ganze Reihe. Bleiben ab dem Startjahr weniger als 10 Jahre, meldet die Prüfung einen Fehler im Feld, und das Modell rechnet nicht mit zu wenigen Jahren. | ☑ | **gilt** (Fehler `inflation_from_too_few` beim Rechnen) | `parametric_fit::issue_279_ak4_…`, `api::tests::issue_279_ak4_ak7_…` | 26.11.2026 ok (Tests) |
| #279/AK5 | Der Tab «Simulation» zeigt bei den vorgeschlagenen Werten den Zeitraum, aus dem die Teuerung geschätzt ist (z. B. «Teuerung 1950–2020»). | ☑ | **gilt** | e2e «AK1, AK5 … (#279)», `dispatch::tests::issue_279_ak5_…` | 26.11.2026 ok (Tests) |
| #279/AK6 | Kommandozeile und `vivaplan mcp` übernehmen das Startjahr aus den Einstellungen der App (#206); ohne Einstellungen gilt 1950. | ☑ | **gilt** | `appdata::tests::issue_279_ak6_…` | 26.11.2026 ok (Tests, Code) |
| #279/AK7 | Historische Quellen (fest, historisch, rollierend, Bootstrap) sind nicht betroffen. | ☑ | **gilt** (nur Golden `08-parametrisch` geändert) | `api::tests::issue_279_ak4_ak7_…`, `golden::*` | 26.11.2026 ok (Tests) |
| #279/AK8 | Hilfe, `docs/BESCHREIBUNG.md` und Spezifikation beschreiben das Startjahr; die Golden-Dateien sind mit `Golden: #Nr` begründet nachgeführt. | ☑ | **gilt** (Hilfe in 4 Sprachen, BESCHREIBUNG, ENTWICKLUNG) | kein Test (Durchsicht), `make test-quiet` | 26.11.2026 ok (Durchsicht) |

### #280 AHV-Rente nominal nie tiefer als im Vorjahr

[Issue #280](https://github.com/ingen63/VivaPlan/issues/280) · geschlossen · Umsetzung: 3b2dcc6 · Klärung im Issue: Untergrenze ab dem Anspruch, Eingabe davor unverändert

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #280/AK1 | Bei negativer Teuerung des Vorjahres bleibt die AHV-Rente im Januar nominal gleich (30 000, −8,4 % → 30 000). | ☑ | **gilt** | `ahv::tests::issue_280_ak1_ak2_…`, `household::issue_280_ak1_ak3_capped_ahv_never_falls_nominally` | 26.11.2026 ok (Tests) |
| #280/AK2 | Nach einer Deflation steigt die Rente erst über dem bisher höchsten Indexstand, nur um den Teil darüber (≈ 31 790, nicht 34 710). | ☑ | **gilt** (genau 31 794.36; auch zwei Deflationsjahre in Folge) | `ahv::tests::issue_280_ak1_ak2_…`, `household::issue_280_ak1_ak3_…` | 26.11.2026 ok (Tests) |
| #280/AK3 | Plafond des Ehepaars, Kürzung bei Vorbezug und Zuschlag bei Aufschub folgen derselben Regel (#145, #191). | ☑ | **gilt** (Höchststand je Person ab Anspruch, Plafond eigener) | `ahv::tests::issue_280_ak3_…`, `issue_280_floor_per_person_…`, `household::issue_280_ak1_ak3_…` | 26.11.2026 ok (Tests) |
| #280/AK4 | Bei durchgehend positiver Teuerung ändert sich nichts (Golden mit fester Teuerung gleich). | ☑ | **gilt** | `ahv::tests::issue_280_ak4_…`, `golden::*` unverändert, `issue_145_*`, `issue_191_ak21_*` | 26.11.2026 ok (Tests) |
| #280/AK5 | Renten ohne Teuerungsanpassung bleiben unverändert. | ☑ | **gilt** | `ahv::tests::issue_280_ak5_pension_not_indexed_stays` | 26.11.2026 ok (Tests) |
| #280/AK6 | Hilfe, `docs/BESCHREIBUNG.md` und Spezifikation beschreiben die Untergrenze. | ☑ | **gilt** (Hilfe AHV in 4 Sprachen, BESCHREIBUNG, ENTWICKLUNG) | kein Test (Durchsicht), `make test-quiet` (i18n-check) | 26.11.2026 ok (Durchsicht) |

### #281 Steuerbares Einkommen als Spalte neben den Steuern

[Issue #281](https://github.com/ingen63/VivaPlan/issues/281) · geschlossen · Umsetzung: d1cca30 · Entscheide: Spalte mit «Steuern anzeigen», Spalte «Steuerbar» der Zerlegung (#131) entfällt

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #281/AK1 | Die Tabelle «Jahreswerte» hat die Spalte «Steuerbares Einkommen» direkt links von «Steuern». Die Spalte «Einnahmen» bleibt unverändert. | ☑ | **gilt** (direkt vor «Steuer geschätzt Einkommen», mit den Steuerspalten; «Einkommen total» unverändert) | e2e AK1 (#281), `ui-start` #37, `ui-abnahme` #8 | 26.11.2026 ok (Tests) |
| #281/AK2 | Der Wert ist das steuerbare Einkommen des Steuerjahres beim Kanton (`taxableCanton`). Weicht der Bund ab, zeigt der Tooltip beide Werte. | ☑ | **gilt** (ältere Ergebnisse: Wert aus der Zerlegung) | `issue_281_ak2_…` (3), e2e AK2 (#281) | 26.11.2026 ok (Tests) |
| #281/AK3 | Jahre ohne Steuerrechnung (Steuern 0, kein steuerbares Einkommen) zeigen 0. | ☑ | **gilt** | `issue_281_ak3_zero_without_an_assessment`, e2e AK3 (#281) | 26.11.2026 ok (Tests) |
| #281/AK4 | Die Spalte folgt der Umschaltung nominal / real wie die übrigen Beträge. | ☑ | **gilt** | `issue_281_ak4_real_like_the_other_amounts`, e2e AK4 (#281) | 26.11.2026 ok (Tests) |
| #281/AK5 | Die Jahreswerte in Kommandozeile und `vivaplan mcp` (`result_get` yearly) enthalten das steuerbare Einkommen ebenfalls. | ☑ | **gilt** (Bericht: Spalte `taxableIncome`; MCP: Feld `taxableIncome`) | `issue_281_ak5_report_column_taxable_income`, `issue_207_ak1_json_on_standard_output`, `issue_281_ak5_yearly_values_with_taxable_income` | 26.11.2026 ok (Tests) |
| #281/AK6 | Der Spaltentitel steht als Schlüssel in `i18n/de.json`; die Hilfe zu den Jahreswerten erklärt die Spalte. | ☑ | **gilt** (Schlüssel in 4 Sprachen, Hilfe in 4 Sprachen) | `make ui-texts`, `make i18n-check`, Hilfe-Tests; Inhalt Durchsicht | 26.11.2026 ok (Tests, Durchsicht) |

### #282 Hilfe: AHV-Rente als erwartete Rente mit 65, nicht in heutigen Preisen

[Issue #282](https://github.com/ingen63/VivaPlan/issues/282) · geschlossen · Umsetzung: 60d4901 · Entscheide: Eingabe als «nominal (bis zum Anspruch ohne Teuerung)», erste Anpassung im Januar nach dem Anspruch in der Hilfe genannt; `docs/ENTWICKLUNG.md` war schon richtig

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #282/AK1 | Hilfe (4 Sprachen), Oberflächentexte (`i18n`) und `docs/BESCHREIBUNG.md` beschreiben die AHV-Rente als erwartete Rente mit 65 (nominal, ohne Teuerung bis zum Anspruch); keine Stelle nennt sie «in heutigen Preisen». | ☑ | **gilt** (Feldhinweis, Hilfe «AHV» in 4 Sprachen, BESCHREIBUNG) | `#282/AK1` in `e2e/unit/docs.test.js`, `make i18n-check`, `make ui-texts`, e2e `ui-sprache`, `ui-textfit` | 26.11.2026 ok (Tests, Durchsicht) |
| #282/AK2 | Der Rechenkern bleibt unverändert; Golden-Dateien unverändert. | ☑ | **gilt** | `git diff` ohne `crates/engine`, `make test-quiet` (`golden::*`) | 26.11.2026 ok (Tests) |

### #283 Herkunft und Weitergabe der ESTV-Steuerdaten klären

[Issue #283](https://github.com/ingen63/VivaPlan/issues/283) · geschlossen · Umsetzung über #286, #285; README 7517a86

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #283/AK1 | README hält den Stand der ESTV-Antwort fest: keine API, keine Datenlieferung, Weiterverwendung offen, Datum der Antwort. | ☑ | **überholt** (Entscheid 30.11.2026: Antwort der ESTV nicht mehr relevant, Daten aus Erlassen #286) | – | 30.11.2026 ok (Entscheid des Menschen) |
| #283/AK2 | Kein Werkzeug fragt den Steuerrechner automatisch ab. | ☑ | **gilt** | Suche in `tools/`, `nachweis.py` | 28.11.2026 ok (Code, Prüflauf) |
| #283/AK3 | Entscheid im Issue festgehalten. | ☑ | **gilt** (Variante b) | – | 28.11.2026 ok (Kommentar) |
| #283/AK4 | Ohne Steuerdatei bleibt «Eigene Tabellen» nutzbar. | ☑ | **gilt** | `tax_location::issue_285_ak3_…` | 28.11.2026 ok (Test) |
| #283/AK5 | Solange AK3 offen: keine öffentliche Weitergabe von ESTV-Daten. | ☑ | **gilt** nach Entscheid des Menschen (beta.3 geschlossene Beta mit 5 Testern und Token, #270) | `git show v1.0.0-beta.3:…/steuern-2026.json` | 28.11.2026 ok (Entscheid; Pakete und Git-Historie öffentlich, offen gelegt) |

### #284 AHV nach Mischindex alle zwei Jahre, auch vor dem Bezug

[Issue #284](https://github.com/ingen63/VivaPlan/issues/284) · geschlossen · Umsetzung: a5f7662 · Entscheide: Feld `returns.realWageGrowth` unter «Simulation» › «Experte»; der Test zu #282/AK1 prüft neu «in heutigen Werten, nach dem Mischindex»; 3a-Höchstbetrag nach Mischindex als Nebenbaustelle vorgeschlagen

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #284/AK1 | Annahme «Reallohnsteigerung» (Vorgabe 0,5 %) bei den Annahmen zur Teuerung, gespeichert, Warnung ausserhalb −2 % bis +3 %, ohne Feld die Vorgabe. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK1 (#284), `indexation.rs` `issue_306_ak1_…` | 27.11.2026 ok (Tests) |
| #284/AK2 | Lohnindex = Preisindex × (1 + Reallohn)^Jahre, Mischindex = Mittel, ab Simulationsstart. | ☑ | **gilt** | `ahv.rs` `issue_284_ak2_ak3_…` | 27.11.2026 ok (Test, Handwert) |
| #284/AK3 | Anpassung im Januar ungerader Jahre (2 025.05 / 2 025.05 / Mischindex nach 3 Jahren). | ☑ | **gilt** | `ahv.rs` `issue_284_ak2_ak3_…`, `qa_matrix.rs` `indexed_ahv_changes_only_in_january` | 27.11.2026 ok (Tests, Handwert) |
| #284/AK4 | Über 4 % Teuerung seit dem letzten Januar: Anpassung auch im geraden Jahr. | ☑ | **gilt** | `ahv.rs` `issue_284_ak4_…`, `household.rs` `issue_280_ak1_ak3_…` | 27.11.2026 ok (Tests) |
| #284/AK5 | Eingegebene Rente in Werten des Starts, angepasst bis zum Bezug (≈ 2 237.58). | ☑ | **gilt** | `ahv.rs` `issue_284_ak5_…`, `indexation.rs` `issue_306_ak1_…` | 27.11.2026 ok (Tests, Handwert) |
| #284/AK6 | Plafond, Kürzung und Zuschlag folgen derselben Anpassung; Untergrenze #280 für den Mischindex. | ☑ | **gilt** | `ahv.rs` `issue_284_ak6_…`, `issue_280_…`, `household.rs` `issue_145_…` | 27.11.2026 ok (Tests) |
| #284/AK7 | Renten ohne Anpassung bleiben vor und nach dem Bezug nominal. | ☑ | **gilt** | `ahv.rs` `issue_284_ak7_…`, `qa_matrix.rs` `ahv_fixed_and_indexed` | 27.11.2026 ok (Tests) |
| #284/AK8 | Golden mit Begründung; Hilfe (4 Sprachen), BESCHREIBUNG und Spezifikation nachgeführt. | ☑ | **gilt** | `golden`, [docs.test.js](../e2e/unit/docs.test.js) #282/AK1, #284/AK5 | 27.11.2026 ok (Durchsicht, Tests) |

### #285 Steuerfüsse der Gemeinden und Kirchen ohne weitergegebene ESTV-Daten

[Issue #285](https://github.com/ingen63/VivaPlan/issues/285) · geschlossen · Umsetzung: f9a7446, de14a81, f4e239f, abf66f6, a910110, ab6aa38, f3384cc

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #285/AK1 | Weg festgehalten: (a) ESTV, (b1) Eingabe von Hand, (b2) eigener Export, (b3) offene Behördendaten. | ☑ | **gilt** (b3 plus b1) | `tax_location::issue_285_ak1_…` (3), e2e «Tax multipliers by hand (#285)» | 28.11.2026 ok (Tests, Sichtprüfung von Hand) |
| #285/AK2 | Verteilte Version ohne Steuerfüsse aus dem ESTV-Steuerrechner. | ☑ | **gilt** | `tools/steuerdaten/nachweis.py` (alle PASS) | 28.11.2026 ok (Prüflauf) |
| #285/AK3 | Fehlende Steuerfüsse gemeldet, «Eigene Tabellen» nutzbar. | ☑ | **gilt** | `tax_location::issue_285_ak3_…` | 28.11.2026 ok (Test) |
| #285/AK4 | Bestehende Planungen öffnen ohne Verlust und rechnen nach dem gewählten Weg. | ☑ | **gilt** | `tax_location::issue_285_ak4_…` | 28.11.2026 ok (Test) |
| #285/AK5 | BFS-Nummern und Namen aus dem Gemeindeverzeichnis des BFS. | ☑ | **gilt** (2110 Gemeinden, Stand 1.1.2026) | `nachweis.py` (Hash `gemeinden.csv`) | 28.11.2026 ok (Prüflauf) |
| #285/AK6 | Hilfe und `BESCHREIBUNG.md` erklären Herkunft und Eingabe. | ☑ | **gilt** | – | 28.11.2026 ok (Durchsicht de) |

### #286 Steuerdaten unabhängig vom ESTV-Steuerrechner: Tarife, Abzüge und Regeln aus Erlassen

[Issue #286](https://github.com/ingen63/VivaPlan/issues/286) · geschlossen · Sammel-Issue, Umsetzung in #287–#292, #285, Referenzfälle #293

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #286/AK1–AK7, AK9 | Tarife, Abzüge, Kapital- und Grundstückgewinnregeln aus Erlassen mit Quelle; `build.py` ohne ESTV-Export; Abgleich; Doku. | ☑ | **gilt** | `tools/steuerdaten/` (`nachweis.py`, `vergleich.py`), `tax_location.rs` | 28.11.2026 ok (Prüfläufe, Durchsicht) |
| #286/AK8 | Referenzfälle aus den kantonalen Steuerrechnern statt aus dem ESTV-Steuerrechner, ±5 %. | ☑ | **gilt** nach Entscheid des Menschen: kantonale Rechner sind der Massstab, ESTV-Fälle bleiben nur als Gegenprobe | [tax_cantonal_calculators.rs](../crates/engine/tests/tax_cantonal_calculators.rs) `issue_293_…` | 30.11.2026 ok (Test, Entscheid) |

### #287 Pilot Bund und Zürich: Steuerdaten aus Erlassen

[Issue #287](https://github.com/ingen63/VivaPlan/issues/287) · geschlossen · Umsetzung: f0e8cd2 · Teil von #286; Aufwand im Kommentar vom 26.11.2026

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #287/AK1 | Quelldatei je Kanton und Bund unter `tools/steuerdaten/quellen/<Jahr>/` mit Spalte `Quelle`; für Bund und ZH vollständig. | ☑ | **gilt** | `test_build.py` `issue_287_ak1_…` (2) | 27.11.2026 ok (Tests) |
| #287/AK2 | `build.py` nimmt für Kantone mit Quelldatei deren Zeilen statt der ESTV-Tabellen; der Bericht nennt je Kanton die Herkunft. | ☑ | **gilt** | `test_build.py` `issue_287_ak2_…` (2) | 27.11.2026 ok (Tests; Neuaufbau byteweise gleich, Bericht mit Herkunft) |
| #287/AK3 | Bund: Tarif, Standardabzüge, Berufskostenpauschale und Zweitverdienerabzug aus DBG und SR 642.119.2. | ☑ | **gilt** | `test_build.py` `issue_287_ak3_…` | 27.11.2026 ok (Test, Durchsicht `CH_*.csv`) |
| #287/AK4 | ZH: Tarife und Abzüge aus StG ZH und Verordnungen; Kapitalbezugs- und Grundstückgewinnregel nennen den Artikel. | ☑ | **gilt** | `test_build.py` `issue_287_ak4_…` (2) | 27.11.2026 ok (Tests) |
| #287/AK5 | `vergleich.py` vergleicht zwei Steuerdateien je Kanton und meldet Abweichungen über 1 %; für Bund und ZH keine unerklärte. | ☑ | **gilt** | [test_vergleich.py](../tools/steuerdaten/test_vergleich.py) `issue_287_ak5_…` (4) | 27.11.2026 ok (Tests; vor/nach f0e8cd2 «no differences») |
| #287/AK6 | Referenzfälle ZH zusätzlich mit dem Steuerrechner des Kantons Zürich geprüft (±5 %). | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_287_ak6_…` | 27.11.2026 ok (Test) |
| #287/AK7 | Aufwand für Bund und ZH im Issue festgehalten. | ☑ | **gilt** | kein Test (Kommentar im Issue) | 27.11.2026 ok (Durchsicht) |

### #288 Steuerdaten aus Erlassen: Zentralschweiz

[Issue #288](https://github.com/ingen63/VivaPlan/issues/288) · geschlossen · Umsetzung: 92f642d · Teil von #286

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #288/AK1 | Vollständige Quelldatei je Kanton (LU, UR, SZ, OW, NW, ZG) mit Quelle. | ☑ | **gilt** | `test_build.py` `issue_288_ak1_…` (2) | 27.11.2026 ok (Tests) |
| #288/AK2 | Kapitalbezugs- und Grundstückgewinnregel nennen den Gesetzesartikel. | ☑ | **gilt** | `test_build.py` `issue_288_ak2_…` (2) | 27.11.2026 ok (Tests) |
| #288/AK3 | `vergleich.py` ohne unerklärte Abweichung über 1 %. | ☑ | **gilt** | `vergleich.py` vor/nach 92f642d | 27.11.2026 ok (nur OW Sozialabzug, LU Grundstückgewinn, ZG Kapitalbezug; im Commit erklärt) |
| #288/AK4 | Referenzfälle mit dem kantonalen Steuerrechner geprüft (±5 %), wo es einen gibt. | ☑ | **gilt** | [tax_capital_location.rs](../crates/engine/tests/tax_capital_location.rs) `issue_288_ak4_…`, `test_build.py` `issue_288_ak4_…` | 27.11.2026 ok (Tests) |

### #289 Steuerdaten aus Erlassen: Mittelland und Nordwestschweiz

[Issue #289](https://github.com/ingen63/VivaPlan/issues/289) · geschlossen · Umsetzung: 78e5afa · Teil von #286

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #289/AK1 | Vollständige Quelldatei je Kanton (BE, SO, BS, BL, AG) mit Quelle. | ☑ | **gilt** | `test_build.py` `issue_289_ak1_…` | 27.11.2026 ok (Test) |
| #289/AK2 | Kapitalbezugs- und Grundstückgewinnregel nennen den Gesetzesartikel. | ☑ | **gilt** | `test_build.py` `issue_289_ak2_…` | 27.11.2026 ok (Test) |
| #289/AK3 | `vergleich.py` ohne unerklärte Abweichung über 1 %. | ☑ | **gilt** | `vergleich.py` vor/nach 78e5afa | 27.11.2026 ok (nur SO Grundstückgewinn § 57; im Commit erklärt) |
| #289/AK4 | Referenzfälle mit dem kantonalen Steuerrechner geprüft (±5 %), wo es einen gibt. | ☑ | **gilt** | `test_build.py` `issue_289_ak4_…` (AG Rechner, SO und BL Tarifblätter) | 27.11.2026 ok (Test) |

### #290 Steuerdaten aus Erlassen: Ostschweiz

[Issue #290](https://github.com/ingen63/VivaPlan/issues/290) · geschlossen · Umsetzung: c3e8d17 · Teil von #286

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #290/AK1 | Vollständige Quelldatei je Kanton (GL, SH, AR, AI, SG, GR, TG) mit Quelle. | ☑ | **gilt** | `test_build.py` `issue_290_ak1_…` | 27.11.2026 ok (Test) |
| #290/AK2 | Kapitalbezugs- und Grundstückgewinnregel nennen den Gesetzesartikel. | ☑ | **gilt** | `test_build.py` `issue_290_ak2_…` | 27.11.2026 ok (Test) |
| #290/AK3 | `vergleich.py` ohne unerklärte Abweichung über 1 %. | ☑ | **gilt** | `vergleich.py` vor/nach c3e8d17 | 27.11.2026 ok (nur GR Kapitalbezug Art. 40a; im Commit erklärt) |
| #290/AK4 | Referenzfälle mit dem kantonalen Steuerrechner geprüft (±5 %), wo es einen gibt. | ☑ | **gilt** | `test_build.py` `issue_290_ak4_…` (GR) | 27.11.2026 ok (Test) |

### #291 Steuerdaten aus Erlassen: Westschweiz und Tessin

[Issue #291](https://github.com/ingen63/VivaPlan/issues/291) · geschlossen · Umsetzung: a5498f4 · Teil von #286; Wallis nach Kommentar vom 27.11.2026 in #296

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #291/AK1 | Vollständige Quelldatei je Kanton mit Quelle. | ☑ | **gilt** (FR, VD, NE, GE, JU, TI; VS in #296) | `test_build.py` `issue_291_ak1_…` | 27.11.2026 ok (Test) |
| #291/AK2 | Kapitalbezugs- und Grundstückgewinnregel nennen den Gesetzesartikel. | ☑ | **gilt** | `test_build.py` `issue_291_ak2_…` | 27.11.2026 ok (Test) |
| #291/AK3 | `vergleich.py` ohne unerklärte Abweichung über 1 %. | ☑ | **gilt** | `vergleich.py` vor/nach a5498f4 | 27.11.2026 ok (nur JU Abzug für Ledige; im Commit erklärt) |
| #291/AK4 | Referenzfälle mit dem kantonalen Steuerrechner geprüft (±5 %), wo es einen gibt. | ☑ | **gilt** | `test_build.py` `issue_291_ak4_…` (Tarifblätter VD, JU, GE) | 27.11.2026 ok (Test) |

### #292 Steuerdaten aus Erlassen: Abschluss der Umstellung

[Issue #292](https://github.com/ingen63/VivaPlan/issues/292) · geschlossen · Umsetzung: b62c798, 87e56e9 · Teil von #286; AK1 und AK2 per Kommentar vom 27.11.2026 geändert

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #292/AK1 | Alle 26 Kantone und der Bund aus Quelldateien; `build.py` liest die ESTV-Tabellen nur noch für die Steuerfüsse. | ☑ | **gilt** (seit #296 auch das Wallis, `ESTV_ONLY` leer) | `test_build.py` `issue_292_ak1_…` | 27.11.2026 ok (Test; Neuaufbau: alle «laws (source files)», byteweise gleich) |
| #292/AK2 | Referenzfälle aus den kantonalen Steuerrechnern. | ☑ | **gilt** (nach Kommentar: ESTV-Fälle als zweite Prüfung, dazu Rechner ZH, ZG, AG, GR, VS und Tarifblätter LU, SO, BL, VD, JU, GE) | `issue_287_ak6_…`, `issue_288_ak4_…`, `issue_289_ak4_…`, `issue_290_ak4_…`, `issue_291_ak4_…`, `issue_296_ak4_…` | 27.11.2026 ok (Tests) |
| #292/AK3 | `source`, README mit Ablauf für ein neues Steuerjahr, BESCHREIBUNG, ENTWICKLUNG und Hilfe nachgeführt. | ☑ | **gilt** | kein Test (Durchsicht) | 27.11.2026 ok (Durchsicht; Hinweis: README «Alle anderen Kantone treffen die 364 Rechnungen auf 1 % genau» gilt für GR seit #290 nicht mehr) |

### #293 Steuer-Referenzfälle aus den kantonalen Steuerrechnern

[Issue #293](https://github.com/ingen63/VivaPlan/issues/293) · geschlossen · Umsetzung: dab9c84 … 8c7172b, 1c2323f, d428ab9

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #293/AK1 | Je Kanton mindestens vier Haushalte mit Gemeinde, Steuerjahr, Konfession, Eingaben; erfundene Daten. | ☑ | **gilt** (17 Kantone; Kinder als bekannte Abweichung, Entscheid des Menschen) | [tax_cantonal_calculators.rs](../crates/engine/tests/tax_cantonal_calculators.rs) `issue_293_ak1_…` | 30.11.2026 ok (Test) |
| #293/AK2 | Je Kanton ein Fall mit Kirchensteuer und Kapitalbezug ledig und verheiratet. | ☑ | **gilt** (GE-Kapital nur als Excel, `LUMP_SUMS_OPEN`; Entscheid) | `issue_293_ak2_…` (2 Tests) | 30.11.2026 ok (Test) |
| #293/AK3 | Bund, Kanton, Gemeinde getrennt (Kapitalbezug: Summe), ±5 %. | ☑ | **gilt** (SG, TG, BS zusammen; grösste Abweichung 3.8 %) | `issue_293_ak1_ak3_…` | 30.11.2026 ok (Test) |
| #293/AK4 | Quelle je Referenzwert; Kantone ohne Rechner mit Begründung. | ☑ | **gilt** (9 ohne eigenen Rechner in `WITHOUT_CALCULATOR`; alle 26 Kantone geprüft) | `issue_293_ak1_ak4_…` | 30.11.2026 ok (Test) |
| #293/AK5 | Fünf zufällige Fälle von Hand nachgeprüft. | ☑ | **entfällt** nach Entscheid des Menschen | – | 30.11.2026 ok (Entscheid) |
| #293/AK6 | Abweichungen über der Toleranz behoben, eigenes Issue oder begründet markiert. | ☑ | **gilt** (#354, #355, #356; #339 geklärt) | `issue_293_ak1_ak3_…` (`GE_WEALTH_SUPPLEMENT`, `VD_CANTON_INCOME_REDUCTION`, `JU_CHURCH_ON_CANTONAL_TAX`) | 30.11.2026 ok (Test) |
| #293/AK7 | Tests ohne Netz; kein Werkzeug fragt einen Rechner ab. | ☑ | **gilt** | `tools/check-network-free.sh` | 30.11.2026 ok (Durchsicht) |
| #293/AK8 | TESTS.md und `tools/steuerdaten/README.md` beschreiben das Nachführen, auch mit Claude in Chrome. | ☑ | **gilt** | – | 30.11.2026 ok (Durchsicht) |

### #294 Fachliche Invarianten und Vergleichstests auf Zufallsplänen

[Issue #294](https://github.com/ingen63/VivaPlan/issues/294) · geschlossen · Umsetzung: e365f19, 09ef765 (#338), 75788aa (#339) · Funde #338, #340, #352, #353 (behoben), #339 (geltendes Recht)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #294/AK1 | Generator typischer Haushalte, verkleinerter Plan im Protokoll. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak2_…` | 29.11.2026 ok (Test; Kinder per Entscheid gestrichen) |
| #294/AK2 | Grenzen je Monat: Steuer, AHV-Satz, PK-Rente, Reserve. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak2_…` | 29.11.2026 ok (Test; Ausnahme nach #340 entfernt) |
| #294/AK3 | Mehr Einkommen / Ausgaben: Endvermögen nicht kleiner / grösser. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak3_…` | 29.11.2026 ok (Test) |
| #294/AK4 | Höhere Renditen: Endvermögen nicht kleiner. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak4_…` | 29.11.2026 ok (Test) |
| #294/AK5 | Inflation 0: real = nominal. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak5_…` | 29.11.2026 ok (Test) |
| #294/AK6 | Steuer jeder Gemeinde steigend, Verheiratete vs. Ledige. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak6_…` | 30.11.2026 ok (Test; geänderter Vergleich per Entscheid, Ausnahme Tessin mit Quelle nach #339) |
| #294/AK7 | Unter 30 s, nachts mehr Fälle. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) | 29.11.2026 ok (rund 3 s) |
| #294/AK8 | Funde als Issue mit Regressionstest. | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_338_ak1_…`, `issue_340_ak2_…`, [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_352_ak3_…`, `issue_353_ak3_…` | 30.11.2026 ok (Tests; #339 als geltendes Recht im Test begründet) |
| #294/AK9 | `docs/TESTS.md` beschreibt die Invarianten. | ☑ | **gilt** | – | 29.11.2026 ok (Doku) |

### #295 KI-Durchsicht typischer Haushalte (Personas)

[Issue #295](https://github.com/ingen63/VivaPlan/issues/295) · geschlossen · Umsetzung in #385, #386, #387 (Folge-Issues #404–#407)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #295/AK1 | 20–30 Personas als `.vplan` mit erfundenen Daten, Abdeckung der Lebenslagen, mindestens 8 Kantone, Kurzbeschreibung. | ☑ | **gilt mit Abweichung** (12 Personas, vom Menschen so abgenommen; 12 Kantone) | «issue_385_ak3_…» | 03.12.2026 ok (Test grün, Abnahme Mensch) |
| #295/AK2 | Feste Prüfanleitung mit Prüfbereichen und Form der Befunde. | ☑ | **gilt** (`pruefanleitung.md`, `bericht.schema.json`) | #386 | 03.12.2026 ok (Tests grün) |
| #295/AK3 | Ablauf startet die Sessions parallel, Berichte unter `local/`, einzelne Persona neu prüfbar. | ☑ | **gilt** (`run.sh`) | `tools/test_ki_durchsicht_lauf.py` | 03.12.2026 ok (27 Tests grün) |
| #295/AK4 | Sessions nur lokal mit CLI bzw. `vivaplan mcp`, ändern nichts. | ☑ | **gilt** | `tools/test_ki_durchsicht_lauf.py` | 03.12.2026 ok (Tests grün) |
| #295/AK5 | Zusammenfassung gleicher Befunde nach Einstufung; Mensch entscheidet je Befund. | ☑ | **gilt** (`summary.sh`, 25 Befunde entschieden) | `tools/test_ki_durchsicht.py` | 03.12.2026 ok (Tests grün, Durchsicht) |
| #295/AK6 | Erster Lauf durchgeführt, Befunde entschieden, Issues angelegt, Ergebnis als Kommentar. | ☑ | **gilt** (Lauf 03.12.2026, #404–#407) | Kommentar im Issue | 03.12.2026 ok (Durchsicht) |
| #295/AK7 | Zu jedem bestätigten Fehler ein Regressionstest oder eine Invariante. | ☑ | **gilt** (#404, #405; dazu #406, #407) | «issue_404_…», «issue_405_…» | 03.12.2026 ok (6 Tests grün) |
| #295/AK8 | `docs/TESTS.md` beschreibt Ablauf, Zeitpunkt und Kosten. | ☑ | **gilt** | `docs/TESTS.md` | 03.12.2026 ok (Durchsicht) |

### #296 Steuerdaten Wallis aus Erlassen, mit Indexierung von Kanton und Gemeinden

[Issue #296](https://github.com/ingen63/VivaPlan/issues/296) · geschlossen · Umsetzung: 87e56e9 · Teil von #286, aus #291 herausgelöst

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #296/AK1 | Kantonssteuer auf das Einkommen nach der amtlichen Tabelle 2026 (Index 173 %), mit Quelldatei. | ☑ | **gilt** | `test_build.py` `issue_296_ak1_…` | 27.11.2026 ok (Test; `vergleich.py`: Walliser Einkommenssteuer rund −40 %, gewollt) |
| #296/AK2 | Gemeindesteuer mit dem Index jeder Gemeinde. | ☑ | **gilt** | `test_build.py` `issue_296_ak2_…`, `tax_location.rs` `issue_296_ak4_…` | 27.11.2026 ok (Test; `municipalIndex` = alle 122 Walliser Gemeinden) |
| #296/AK3 | Abzüge, Vermögen, Kapitalbezugs- und Grundstückgewinnregel mit Artikel; Näherung beim Kapitalbezug geklärt. | ☑ | **gilt** (LF Art. 33b, Divisor 19,77 statt 40; verbleibende Näherung Alter 65 und Höchstsatz Gemeinde aus Sitten in `capitalApprox`) | `test_build.py` `issue_296_ak3_…` | 27.11.2026 ok (Test, Durchsicht) |
| #296/AK4 | Referenzfälle für mindestens zwei Gemeinden mit verschiedenem Index stimmen mit dem Walliser Steuerrechner (±5 %). | ☑ | **gilt** | `tax_location.rs` `issue_296_ak4_…`, `tax_capital_location.rs` `issue_296_ak4_…` | 27.11.2026 ok (Tests) |

### #297 Ermässigung der Einkommenssteuer für Verheiratete und Alleinerziehende im Wallis

[Issue #297](https://github.com/ingen63/VivaPlan/issues/297) · geschlossen · Umsetzung: 88586e0 · folgt aus #296

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #297/AK1 | Die Steuerdatei beschreibt die Ermässigung als Regel (Satz, Mindest- und Höchstbetrag) mit Gesetzesartikel. | ☑ | **gilt** | `test_build.py` `issue_297_ak1_…` | 27.11.2026 ok (Test) |
| #297/AK2 | Die Engine wendet sie für Verheiratete auf die Steuer von Kanton und Gemeinde an. | ☑ | **gilt** (Alleinerziehende kennt das Modell nicht) | `tax_location.rs` `issue_297_ak2_…` | 27.11.2026 ok (Test) |
| #297/AK3 | Fälle für Verheiratete aus dem Walliser Steuerrechner stimmen auf ±5 %. | ☑ | **gilt** (vier Fälle in Sitten) | `tax_location.rs` `issue_297_ak3_…` | 27.11.2026 ok (Test) |
| #297/AK4 | Hilfe und Doku sind nachgeführt. | ☑ | **gilt** | – | 27.11.2026 ok (Durchsicht) |

### #298 Hinweis auf Inkognito-Chats und Datenschutz in Hilfe und «Mit KI verbinden»

[Issue #298](https://github.com/ingen63/VivaPlan/issues/298) · geschlossen · Umsetzung: a3a44dd, feafcc4 · Entscheid vor der Umsetzung im Issue (AK1 von Hand später)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #298/AK1 | Das Verhalten ist geprüft und im Issue festgehalten, getrennt für `.mcpb`-Paket und Konfigurationseintrag; AK2 und AK3 beschreiben nur das geprüfte Verhalten. | ☑ | **gilt** | [QA.md](QA.md) «Claude Desktop, Inkognito-Chat (#298/AK1)» | 28.11.2026 ok (von Hand in Claude Desktop: verfügbar; Texte nachgeführt in feafcc4) |
| #298/AK2 | Absatz «Inkognito-Chats» in `#ref-mcp`: nicht verfügbar, VivaPlan kann nichts tun, Alternativen (normaler Chat und löschen, Gedächtnis aus, LM Studio); Stichwort «Inkognito». | ☑ | **gilt** | [ui-ki.spec.js](../e2e/ui-ki.spec.js) «Incognito chats and privacy (#298)» AK2, AK5 | 28.11.2026 ok (e2e, vier Sprachen, Text «verfügbar») |
| #298/AK3 | Dialog «Mit KI verbinden» zeigt beim Datenschutzhinweis einen Satz zu Inkognito-Chats mit Verweis auf den Absatz. | ☑ | **gilt** | ui-ki.spec.js AK6, AK3 (#298) | 28.11.2026 ok (e2e) |
| #298/AK4 | Hinweis im Dialog: Namen werden ersetzt, Beträge und Daten gehen an den Anbieter. | ☑ | **gilt** | ui-ki.spec.js AK4 (#298) | 27.11.2026 ok (Test) |
| #298/AK5 | Neue Texte in de, en, fr, it; `make ui-texts` und Prüfung der Übersetzungen ohne Fehler. | ☑ | **gilt** | ui-ki.spec.js AK2, AK5 (#298), `make ui-texts`, `tools/check_i18n.py` | 27.11.2026 ok (Prüfläufe) |
| #298/AK6 | Ein e2e-Test prüft Inkognito-Satz und Verweis im Dialog. | ☑ | **gilt** | ui-ki.spec.js AK6, AK3 (#298) | 27.11.2026 ok (Lauf, 3 bestanden) |

### #300 Säule 3a in Tranchen beziehen

[Issue #300](https://github.com/ingen63/VivaPlan/issues/300) · geschlossen · Umsetzung: 09d6092

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #300/AK1 | Schalter «In Tranchen beziehen» im 3a-Konto mit «ab Alter» (60–65) und «Anzahl Tranchen» (1–6). | ☑ | **gilt** | `pillar3a_tranches.rs` `issue_300_ak1_…`, [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK1, AK5, AK6 (#300) | 27.11.2026 ok (Tests) |
| #300/AK2 | Je Jahr eine Tranche im Geburtsmonat, Guthaben ÷ verbleibende Tranchen, letzte = Rest (150 000 → 3 × 50 000). | ☑ | **gilt** | `pillar3a_tranches.rs` `issue_300_ak2_…`, e2e AK2, AK4, AK7 (#300) | 27.11.2026 ok (Tests, Handwerte) |
| #300/AK3 | Mit Einzahlungen oder Zins folgen die Tranchen dem Guthaben, je Pfad verschieden. | ☑ | **gilt** | `pillar3a_tranches.rs` `issue_300_ak3_…` | 27.11.2026 ok (Tests, Handwerte) |
| #300/AK4 | Letzte Tranche spätestens im AHV-Bezug, sonst Fehler mit Alter und AHV-Bezug. | ☑ | **gilt** | `pillar3a_tranches.rs` `issue_300_ak4_…`, e2e AK2, AK4, AK7 (#300) | 27.11.2026 ok (Tests) |
| #300/AK5 | Mit Schalter Auszahlungsplan gesperrt mit Hinweis; Verwendung gilt für alle Tranchen. | ☑ | **gilt** | `pillar3a_tranches.rs` `issue_300_ak5_…`, e2e AK1, AK5, AK6 (#300) | 27.11.2026 ok (Tests) |
| #300/AK6 | Hinweis beim Konto zur Vereinfachung (ein Konto, Teilbezüge, steuerlich gleich). | ☑ | **gilt** (Info-Symbol neben dem Schalter, 4 Sprachen) | e2e AK1, AK5, AK6 (#300) | 27.11.2026 ok (Test) |
| #300/AK7 | Kapitalbezugssteuer je Jahr wie heute (mit PK-Bezug, Haushalt nach #150); Jahreswerte und Ereignisse zeigen jede Tranche. | ☑ | **gilt** | `pillar3a_tranches.rs` `issue_300_ak7_…`, e2e AK2, AK4, AK7 (#300) | 27.11.2026 ok (Tests; Haushalt über denselben Weg wie jede 3a-Auszahlung, Durchsicht) |
| #300/AK8 | Ohne Schalter unverändert, Golden-Dateien unverändert. | ☑ | **gilt** | `pillar3a_tranches.rs` `issue_300_ak8_…`, `golden` | 27.11.2026 ok (Tests) |
| #300/AK9 | `describe`, Schema und `plan_set` kennen Schalter und Angaben. | ☑ | **gilt** | `pillar3a_tranches.rs` `issue_300_ak9_…` | 27.11.2026 ok (Test) |
| #300/AK10 | Tests mit Handwert; Hilfe, BESCHREIBUNG und Spezifikation nachgeführt. | ☑ | **gilt** | `make i18n-check` | 27.11.2026 ok (Durchsicht) |

### #302 Neue Planung lässt sich über die KI nicht speichern, wenn die KI einen Pfad rät

[Issue #302](https://github.com/ingen63/VivaPlan/issues/302) · geschlossen · Umsetzung: 0e6ca40 · Fehler aus der Nutzung (Claude Desktop, beta.6)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #302/AK1 | Beschreibung von `plan_save.path`: bei einer Planung ohne Datei genügt ein Dateiname, die Datei landet im ersten freigegebenen Planordner. | ☑ | **gilt** | `mcp/edit.rs` `issue_302_ak1_…`, [mcp-tools.json](../crates/cli/tests/mcp-tools.json) | 27.11.2026 ok (Test) |
| #302/AK2 | Hinweis `next` von `plan_open new: true` sagt dasselbe. | ☑ | **gilt** | `mcp/tools.rs` `issue_302_ak2_…` | 27.11.2026 ok (Test) |
| #302/AK3 | `~/` am Anfang von `path` ist bei `plan_save` und `plan_open` der Home-Ordner wie bei `--allow-dir`; Regel 6 unverändert. | ☑ | **gilt** | `mcp/edit.rs` `issue_302_ak3_…` | 27.11.2026 ok (Test) |
| #302/AK4 | Fehlender oder nicht freigegebener Zielordner: Meldung nennt den Dateinamen allein als Ausweg, ohne Ordnernamen. | ☑ | **gilt** | `mcp/edit.rs` `issue_302_ak4_…` | 27.11.2026 ok (Test) |
| #302/AK5 | Ein Test je Kriterium; Speichern einer neuen Planung mit `~/`-Pfad unter gestelltem Home-Ordner. | ☑ | **gilt** | `issue_302_ak1_…` bis `issue_302_ak4_…` | 27.11.2026 ok (Tests) |
| #302/AK6 | Hilfe (MCP-Server) und `docs/BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** (auch `vivaplan-skill/SKILL.md`) | – | 27.11.2026 ok (Durchsicht, 4 Sprachen) |

### #303 Neue Planung und Beispielplanung mit Welt (JST) und kurzfristigen Obligationen statt Shiller

[Issue #303](https://github.com/ingen63/VivaPlan/issues/303) · geschlossen · Umsetzung: 3eebc19 · Fehler aus der Nutzung (seit #269)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #303/AK1 | `blank_plan` setzt `returns.strategy` auf `worldJst`, `chShort`; gilt für «Neu» und `plan_open` mit `new: true`. | ☑ | **gilt** | `strategy.rs` `issue_303_ak5_…` | 27.11.2026 ok (Test, Durchsicht `app.js`, `mcp/tools.rs`) |
| #303/AK2 | Die Beispielplanung hat ebenfalls `worldJst`, `chShort`. | ☑ | **gilt** | `strategy.rs` `issue_303_ak5_…` | 27.11.2026 ok (Test) |
| #303/AK3 | Bestehende Planungen rechnen unverändert; Golden-Dateien ändern nicht. | ☑ | **gilt** (Tests mit früherer Beispielstrategie setzen sie ausdrücklich; Referenz #209/AK3 neu aufgenommen) | Golden-Tests, `make test-quiet` | 27.11.2026 ok (Tests, Commit ohne Golden-Änderung) |
| #303/AK4 | `assets/new.vplan` hat dieselbe Strategie wie `blank_plan`. | ☑ | **gilt** | `strategy.rs` `issue_69_strategy_info_and_new_plans` | 27.11.2026 ok (Test) |
| #303/AK5 | Test: neue Planung aus `blank_plan` hat `worldJst` und `chShort`. | ☑ | **gilt** | `strategy.rs` `issue_303_ak5_…` | 27.11.2026 ok (Test) |
| #303/AK6 | Hilfe und `BESCHREIBUNG.md` nennen die Vorgabe, falls sie dort steht. | ☑ | **gilt** (keine Vorgabe genannt, nichts zu ändern) | – | 27.11.2026 ok (Durchsicht) |

### #304 KI-Server: Auswahlfelder mit den Bezeichnungen der App erklären

[Issue #304](https://github.com/ingen63/VivaPlan/issues/304) · geschlossen · Umsetzung: 06f3073 · Fehler aus der Nutzung (AK6, AK9 von Hand)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #304/AK1 | `describe` erklärt jeden Wert jedes Auswahlfelds einzeln mit Bedeutung und Bezeichnung in der App. | ☑ | **gilt** (eigener Abschnitt `choices`) | `describe.rs` `issue_304_ak1_…`, `issue_304_ak5_…`; `choices.rs` `issue_304_ak1_…` | 27.11.2026 ok (Tests, Durchsicht) |
| #304/AK2 | Bezeichnungen in de, en, fr, it, in der Sprache der Oberfläche, aus `i18n`. | ☑ | **gilt** (`=SARON` als Name ohne Übersetzung) | `describe.rs` `issue_304_ak2_…`, `choices.rs` `issue_304_ak2_…`, `tools.rs` `issue_304_ak3_…` | 27.11.2026 ok (Tests) |
| #304/AK3 | `simulation_run` verweist für die Quelle auf die Erklärung. | ☑ | **gilt** | `tools.rs` `issue_304_ak3_…`, `mcp-tools.json` | 27.11.2026 ok (Test) |
| #304/AK4 | Test: jeder Wert hat eine Bezeichnung in vier Sprachen; neuer Wert ohne Bezeichnung scheitert. | ☑ | **gilt** (Ausnahmen begründet in `WITHOUT_LABEL`) | `describe.rs` `issue_304_ak4_…` | 27.11.2026 ok (Test, Gegenversuch) |
| #304/AK5 | Test: «Monte Carlo · historisch» für `bootstrap`, «Alle historischen Startzeitpunkte» für `rolling`. | ☑ | **gilt** | `describe.rs` `issue_304_ak5_…` | 27.11.2026 ok (Test) |
| #304/AK6 | Von Hand in Claude Desktop: «Rechne mit Monte Carlo historisch» setzt `bootstrap`. | ☑ | offen | – | 28.11.2026 ok (von Hand in Claude Desktop: setzt `bootstrap`) |
| #304/AK7 | `BESCHREIBUNG.md` (KI-Server) nachgeführt. | ☑ | **gilt** (auch Hilfe `#ref-describe`, `vivaplan-skill`) | – | 27.11.2026 ok (Durchsicht) |
| #304/AK8 | Jede Entnahmestrategie einzeln mit Wert, Bezeichnung und Bedeutung in einem Satz. | ☑ | **gilt** | `describe.rs` `issue_304_ak8_…` | 27.11.2026 ok (Test) |
| #304/AK9 | Anweisungen: eingestellte Strategie nennen, auf weitere hinweisen, nur auf Wunsch wechseln; Handprüfung. | ☑ | **gilt** im Text | `mod.rs` `issue_304_ak9_…` | 28.11.2026 ok (Test; von Hand in Claude Desktop: nennt Strategie, weist auf weitere hin) |

### #305 e2e-Test #190/AK8 erwartet alten Hinweistext zur AHV-Rente

[Issue #305](https://github.com/ingen63/VivaPlan/issues/305) · geschlossen · Umsetzung: 6804c15 · Fehler aus dem Test (Lauf zu #303)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #305/AK1 | Der Test #190/AK8 prüft den Hinweis gegen den aktuellen Text, ohne den Inhalt des Tests sonst zu ändern. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) «13th AHV pension (#190)» AK8 | 27.11.2026 ok (Test, Diff) |
| #305/AK2 | Der e2e-Lauf `npx playwright test e2e/ui-planung.spec.js` ist grün. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) | 27.11.2026 ok (Lauf, 52 bestanden) |

### #306 Beträge wie in der Realität mit der Teuerung, Ausnahmen unter «Experte»

[Issue #306](https://github.com/ingen63/VivaPlan/issues/306) · geschlossen · Umsetzung: 47130f3 · ersetzt #299

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #306/AK1 | Immer mit der Teuerung (Preise beim Start): Lebenshaltung, Heim, Erwerbseinkommen, PK- und 3a-Beiträge, 3a-Höchstbetrag, AHV, Tarife und laufende Abzüge, einmalige Beträge und Abzüge, Wert und Fixkosten der Liegenschaften. | ☑ | **gilt** (AHV ab dem Anspruch; vor dem Bezug folgt #284) | `indexation.rs` `issue_306_ak1_…` | 27.11.2026 ok (Tests, Handwerte) |
| #306/AK2 | Immer nominal: PK-Rente, Hypothek, PK- und 3a-Guthaben samt Verzinsung. | ☑ | **gilt** | `indexation.rs` `issue_306_ak2_…` | 27.11.2026 ok (Test, Durchsicht) |
| #306/AK3 | Miete wächst bis zum Einzug, danach nominal; beim Start laufende Miete nominal (2 500 → rund 2 760). | ☑ | **gilt** | `indexation.rs` `issue_306_ak3_…` | 27.11.2026 ok (Test) |
| #306/AK4 | Unter «Experte» je Betrag die Ausnahme «nominal»; Zeile Annahmen nennt sie. | ☑ | **gilt** («Simulation» › «Experte») | `indexation.rs` `issue_306_ak4_…`, [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK4, AK6 / AK3, AK4 (#306) | 27.11.2026 ok (Tests) |
| #306/AK5 | Bisherige Schalter werden Ausnahmen, bestehende Planungen rechnen unverändert, Golden unverändert. | ☑ | **gilt** | `indexation.rs` `issue_306_ak5_…`, `golden`, [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK5 (#306) | 27.11.2026 ok (Tests) |
| #306/AK6 | Neue Planungen haben keine Ausnahme. | ☑ | **gilt** | `indexation.rs` `issue_306_ak6_…`, e2e AK4, AK6 (#306) | 27.11.2026 ok (Tests) |
| #306/AK7 | 3a-Einzahlung höchstens bis zum Höchstbetrag des Jahres; Prüfung in Preisen des Starts. | ☑ | **gilt** | `indexation.rs` `issue_306_ak7_…` | 27.11.2026 ok (Test) |
| #306/AK8 | Hilfe-Übersicht «Was wächst mit der Teuerung» mit «ohne Teuerung = Teuerung 0 %». | ☑ | **gilt** (Thema `#inflation`, 4 Sprachen) | `make i18n-check` | 27.11.2026 ok (Durchsicht) |
| #306/AK9 | `describe`, Schema und `plan_set` kennen die Ausnahmen. | ☑ | **gilt** | `indexation.rs` `issue_306_ak9_…` | 27.11.2026 ok (Test) |
| #306/AK10 | Tests mit Handwert; Hilfe, BESCHREIBUNG und Spezifikation nachgeführt. | ☑ | **gilt** | – | 27.11.2026 ok (Durchsicht) |

### #307 Hypothekarzinsen folgen dem Zins- und Teuerungsumfeld des Pfades

[Issue #307](https://github.com/ingen63/VivaPlan/issues/307) · geschlossen · Umsetzung: 9374af6

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #307/AK1 | SARON ohne SARON-Daten (vor 1999, auch in Bootstrap-Blöcken): kurzfristiger Zins desselben Pfades (JST). | ☑ | **gilt** | `rates.rs`, `interest_environment.rs`, `library.rs` `issue_307_ak1_…` | 27.11.2026 ok (Test) |
| #307/AK2 | Parametrisch: SARON = Teuerung + realer Kurzfristzins (Untergrenze 0), Parameter mit Vorgabe aus den Daten. | ☑ | **gilt** | `calibrate.rs`, `interest_environment.rs` `issue_307_ak2_…`; [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK2 (#307) | 27.11.2026 ok (Test) |
| #307/AK3 | Festhypothek «Fest (Markt)»: bei Erneuerung Rendite Bundesobligationen 10 J. + Marge der Einstellungen. | ☑ | **gilt** | `interest_environment.rs` `issue_307_ak3_ak4_…`; [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK3 (#307) | 27.11.2026 ok (Test) |
| #307/AK4 | Ereignisse zeigen bei jeder Erneuerung den neuen Satz und seine Herkunft. | ☑ | **gilt** | `interest_environment.rs` `issue_307_ak3_ak4_…`, `issue_307_ak4_…` | 27.11.2026 ok (Test) |
| #307/AK5 | Kalkulatorische Werte der Tragbarkeit unverändert. | ☑ | **gilt** | `interest_environment.rs` `issue_307_ak5_…` | 27.11.2026 ok (Test) |
| #307/AK6 | Bestehende Planungen unverändert oder `Golden:`-Begründung. | ☑ | **gilt** (Entscheid: AK1/AK2 immer, Golden nachgeführt) | `golden.rs` | 27.11.2026 ok (Test; nur Ereignistext geändert) |
| #307/AK7 | Test über die Daten: Korrelation Teuerung/Hypothekarzins positiv; Pfad ab 1972 mit SARON über 4 %. | ☑ | **gilt** | `interest_environment.rs` `issue_307_ak7_…` | 27.11.2026 ok (Test) |
| #307/AK8 | Tests mit Handwert; Hilfe, `BESCHREIBUNG.md`, Spezifikation nachgeführt. | ☑ | **gilt** | `help.rs`, `make i18n-check` | 27.11.2026 ok (Test, Durchsicht) |
| #307/AK9 | Einstellungen «Marge SARON» (1.0 %) und «Marge Festhypothek» (1.2 %); Vorschlag für SARON-Perioden; Hilfe nennt Quelle und Stand. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK9 (#307) | 27.11.2026 ok (Test) |

### #308 Einstellungen nach Themen in Reitern

[Issue #308](https://github.com/ingen63/VivaPlan/issues/308) · geschlossen · Umsetzung: 916e80e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #308/AK1 | Reiter Allgemein, Vorsorge, Simulation, Immobilien mit den passenden Einstellungen. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK1/AK5 (#308) | 27.11.2026 ok (Test) |
| #308/AK2 | Öffnet beim zuletzt gewählten Reiter; ein Link aus der App öffnet den passenden Reiter. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK2 (#308) | 27.11.2026 ok (Test) |
| #308/AK3 | Ungültiger Wert markiert seinen Reiter; «Speichern» springt zum ersten Reiter mit Fehler. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK3/AK8 (#308) | 27.11.2026 ok (Test) |
| #308/AK4 | «Standardwerte» setzt alle Werte aller Reiter zurück (nach Rückfrage). | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK4 (#308) | 27.11.2026 ok (Test) |
| #308/AK5 | Bedienung mit Pfeiltasten und Tab; Rollen tablist, tab, tabpanel. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK1/AK5 (#308) | 27.11.2026 ok (Test; Bildschirmleser nicht geprüft) |
| #308/AK6 | Texte der Reiter in i18n (de, en, fr, it). | ☑ | **gilt** | `make ui-texts`, `make i18n-check` | 27.11.2026 ok (Prüfläufe) |
| #308/AK7 | Hilfe `@f-settings`: Tabelle nach Reitern gegliedert. | ☑ | **gilt** | `help.rs` `issue_173_…` | 27.11.2026 ok (Test, Durchsicht) |
| #308/AK8 | Test in `e2e/`: Reiter wechseln, ungültiger Wert in anderem Reiter, Sprung zum Fehler. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK3/AK8 (#308) | 27.11.2026 ok (Test) |

### #301 Säule 3a: Vorbezug für Wohneigentum vor 60

[Issue #301](https://github.com/ingen63/VivaPlan/issues/301) · geschlossen · Umsetzung: 46ee441 · Abgleich mit BVV 3 und WEFV im Kommentar vom 27.11.2026 (AK4: «Hypothek zurückzahlen» vor der Grenze zählt mit)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #301/AK1 | Verwendung «Wohneigentum (Vorbezug)»; das Geld geht ins Vermögen. | ☑ | **gilt** | [pillar3a_home.rs](../crates/engine/tests/pillar3a_home.rs) `issue_301_ak1_…`, e2e [ui-planung.spec.js](../e2e/ui-planung.spec.js) «AK1, AK2» (#301) | 27.11.2026 ok (Tests, Handwert) |
| #301/AK2 | «Wohneigentum (Vorbezug)» und «Hypothek zurückzahlen» in jedem Alter; für «Vermögen» bleibt die Regel. | ☑ | **gilt** | `issue_301_ak2_…`, e2e «AK1, AK2» (#301) | 27.11.2026 ok (Tests) |
| #301/AK3 | Teilbetrag möglich; ohne Betrag das ganze Guthaben. | ☑ | **gilt** | `issue_301_ak1_…`, `issue_301_ak3_ak6_…` | 27.11.2026 ok (Tests) |
| #301/AK4 | Zwischen zwei Vorbezügen vor der Grenze mindestens 5 Jahre; sonst Fehler mit beiden Daten. | ☑ | **gilt** (zählt auch «Hypothek zurückzahlen» vor der Grenze, Kommentar) | `issue_301_ak4_…` | 27.11.2026 ok (Test) |
| #301/AK5 | Nur mit selbst bewohnter Immobilie im Monat oder Kauf im selben Monat; sonst Fehler. | ☑ | **gilt** | `issue_301_ak5_…`, e2e «AK5» (#301) | 27.11.2026 ok (Tests) |
| #301/AK6 | Besteuerung als Kapitalleistung, zusammengerechnet nach #150; Einzahlungen danach möglich. | ☑ | **gilt** | `issue_301_ak6_…`, `issue_301_ak3_ak6_…` | 27.11.2026 ok (Tests, Handwert) |
| #301/AK7 | Hilfe nennt die Bedingungen (selbst bewohnt, alle 5 Jahre, Zustimmung, Nachweis). | ☑ | **gilt** | kein Test (Durchsicht) | 27.11.2026 ok (Durchsicht de, en, fr, it) |
| #301/AK8 | Bestehende Planungen rechnen unverändert; Golden-Dateien ändern nicht. | ☑ | **gilt** | `golden::*` | 27.11.2026 ok (Tests; 46ee441 ohne Golden-Datei) |
| #301/AK9 | `describe`, Schema und `plan_set` kennen die neue Verwendung. | ☑ | **gilt** | `issue_301_ak9_…` | 27.11.2026 ok (Test) |
| #301/AK10 | Tests mit Handwert; Hilfe, `BESCHREIBUNG.md` und Spezifikation nachgeführt. | ☑ | **gilt** | `make i18n-check`, Durchsicht | 27.11.2026 ok (Tests, Durchsicht) |

### #310 Abschnitt Säule 3a auf Französisch und Italienisch zu breit

[Issue #310](https://github.com/ingen63/VivaPlan/issues/310) · geschlossen · Umsetzung: 926ef28 · Ursache: Auswahl «Verwendung» mit der Option `pillar3a.homeEarly` aus #301

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #310/AK1 | Ursache festgehalten (Element und Text). | ☑ | **gilt** | Commit 926ef28, Kommentar im Issue | 27.11.2026 ok (Messung im Browser) |
| #310/AK2 | Säule 3a passt in allen vier Sprachen; Kürzungen nur nach `docs/GLOSSAR.md`. | ☑ | **gilt** («Versement anticipé», «Prelievo anticipato») | [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) AK4 (#182), `make ui-texts`, `tools/check_i18n.py` | 27.11.2026 ok (Tests) |
| #310/AK3 | `npx playwright test e2e/ui-textfit.spec.js` grün. | ☑ | **gilt** | [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) | 27.11.2026 ok (Test, 24/24) |

### #311 Test #216/AK7 schlägt unter Last gelegentlich fehl

[Issue #311](https://github.com/ingen63/VivaPlan/issues/311) · geschlossen · Umsetzung: 5f0d406 · Ursache: Die kurze Messung der Pfaderzeugung (`us_generate`) kann unter Last fast den ganzen Lauf ausmachen; die Schätzung fiel dann unter 60 s

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #311/AK1 | Ursache festgehalten, mit Ausgabe eines Fehllaufs. | ☑ | **gilt** (alte Formel unter Last: 2 von 40 Läufen rechnen statt abzubrechen) | Kommentar im Issue | 27.11.2026 ok (Nachstellung unter Last) |
| #311/AK2 | Test prüft weiter #216/AK7, unabhängig vom Tempo. | ☑ | **gilt** (Lauf zählt mindestens die Hälfte der gemessenen Zeit) | `experiment::tests::issue_311_…`, `issue_216_ak7_evaluate_stops_without_yes` | 27.11.2026 ok (Tests) |
| #311/AK3 | 20 Läufe unter Last grün. | ☑ | **gilt** | `issue_216_ak7_evaluate_stops_without_yes`, `issue_216_ak7_long_experiment_needs_confirmation` | 27.11.2026 ok (20/20 parallel zu `cargo nextest run --workspace`) |
| #311/AK4 | Schwestertest in `experiment.rs` ebenso. | ☑ | **gilt** (dieselbe Formel, mitbehoben) | `issue_216_ak7_long_experiment_needs_confirmation` | 27.11.2026 ok (Test, in AK3) |

### #316 Baseline messen und Grenzen für neuen Code

[Issue #316](https://github.com/ingen63/VivaPlan/issues/316) · geschlossen · Umsetzung: a015231 (Doku `docs/ENTWICKLUNG.md` in c32320e) · Baseline als Kommentar in [#315](https://github.com/ingen63/VivaPlan/issues/315#issuecomment-7327747523)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #316/AK1 | Kommentar in #315 nennt die Baseline: Tests, Abdeckung je Paket, clippy-Warnungen, Funktionen über 60 Zeilen / Komplexität 15, Dateien über 500 Zeilen, Laufzeit und Speicher der Referenzrechnung. | ☑ | **gilt** | Kommentar in #315; `tools/check_test_blocks.py --lines` | 01.12.2026 ok (Durchsicht) |
| #316/AK2 | Referenzrechnung reproduzierbar (fester Seed, feste Läufe), Befehl in `docs/TESTS.md`, Median über 5 Läufe, Spitzenspeicher. | ☑ | **gilt** (`example.vplan`, Bootstrap, 50'000 Pfade, Seed 42) | [reference_run.py](../tools/reference_run.py), `make reference-run` | 01.12.2026 ok (3 Läufe, gleicher Fingerabdruck) |
| #316/AK3 | `clippy.toml` mit 100 / 25, Lints als Warnung, Ausnahmen mit `#[allow]` und Teil-Issue, clippy ohne Warnung. | ☑ | **gilt** (22 Ausnahmen) | `make clippy` | 01.12.2026 ok (Lauf, Gegenprobe mit 60 Zeilen) |
| #316/AK4 | `docs/ENTWICKLUNG.md` nennt die Grenzen (Ziel 60 / 15) und das Vorgehen beim Umbau. | ☑ | **gilt** | Abschnitt «Grenzen für Funktionen und Dateien (#316)» | 01.12.2026 ok (Durchsicht) |
| #316/AK5 | Unit-Tests in `<modul>/tests.rs`; Regel in `docs/ENTWICKLUNG.md` und `CLAUDE.md`; Baseline zählt Code und Tests getrennt; Prüfung meldet eingebettete Testblöcke über 100 Zeilen, Ausnahmen mit Teil-Issue. (Kommentar) | ☑ | **gilt** (34 Dateien als Ausnahme: #317, #319, #320) | [test_check_test_blocks.py](../tools/test_check_test_blocks.py) `test_issue_316_ak5_…`; `make test-blocks` | 01.12.2026 ok (Tests grün) |

### #317 Prüfung (`validate.rs`) nach Abschnitten aufteilen

[Issue #317](https://github.com/ingen63/VivaPlan/issues/317) · geschlossen · Umsetzung: 9d05588 · Ergebnis als [Kommentar in #317](https://github.com/ingen63/VivaPlan/issues/317#issuecomment-7328938118)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #317/AK1 | Für jede Beispiel- und Golden-Planung und für die Testplanungen der Prüfung liefert die Prüfung dieselben Meldungen in derselben Reihenfolge wie vorher (Charakterisierungstest vor dem Umbau). | ☑ | **gilt** | [validate_characterization.rs](../crates/engine/tests/validate_characterization.rs) `issue_317_ak1_validation_messages_unchanged` | 02.12.2026 ok (Test; dazu einmalig alle Aufrufe der Testsuite vor/nach dem Umbau verglichen) |
| #317/AK2 | Keine Funktion in `validate.rs` hat mehr als 100 Zeilen oder Komplexität über 25; die Ausnahme aus #316 ist entfernt. | ☑ | **gilt** | `make clippy` | 02.12.2026 ok (Lauf, Gegenprobe mit 60 / 15) |
| #317/AK3 | Die Datei ist in ein Modul `validate/` mit einer Datei je Abschnitt geteilt, keine über rund 500 Zeilen. | ☑ | **gilt** (10 Dateien, grösste 402 Zeilen) | Durchsicht `crates/engine/src/validate/` | 02.12.2026 ok (Durchsicht) |
| #317/AK4 | Abdeckung des Pakets nicht unter der Baseline. | ☑ | **gilt** | `cargo llvm-cov nextest --workspace` | 02.12.2026 ok (Rechenkern 98.65 %, Baseline 98.21 %) |
| #317/AK5 | Unit-Tests in `validate/tests.rs`; Grenze von rund 500 Zeilen für den Code ohne Tests; Ausnahme aus #316/AK5 entfernt. | ☑ | **gilt** | `make test-blocks` | 02.12.2026 ok (Lauf, Durchsicht) |

### #318 Oberfläche (`app.js`) in mehrere Skripte teilen

[Issue #318](https://github.com/ingen63/VivaPlan/issues/318) · geschlossen · Umsetzung: 15b5b4b · Ergebnis als [Kommentar in #318](https://github.com/ingen63/VivaPlan/issues/318#issuecomment-7332742104)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #318/AK1 | Alle e2e-Tests laufen unverändert grün (keine Anpassung der Tests ausser Dateipfaden in Text-Prüfungen). | ☑ | **gilt** (einziger Fehlschlag #209/AK3 ist #388, schon vorher rot) | alle Tests in `e2e/` | 02.12.2026 ok (508/509 mit Chromium von Playwright) |
| #318/AK2 | Keine Datei der Oberfläche über rund 800 Zeilen; die Ladereihenfolge steht in `index.html` und in `docs/ENTWICKLUNG.md`. | ☑ | **gilt** (14 Skripte, grösste 538 Zeilen) | [labels.rs](../crates/engine/tests/labels.rs) `issue_318_…` | 02.12.2026 ok (Test, Durchsicht) |
| #318/AK3 | `make ui-texts`, `make english` und der Rauchtest `tools/ui-smoke.sh` sind grün; die App startet in Tauri wie vorher (Stichprobe von Hand: Planung öffnen, rechnen, Ergebnisse, Strategievergleich, speichern). | ☑ | **gilt** | `make ui-texts`, `make english`, `tools/ui-smoke.sh` | 02.12.2026 ok (Stichprobe von Hand in der Tauri-App; Prüfläufe aus der Umsetzung grün) |
| #318/AK4 | Die Regel «Wenig Kontext» in `CLAUDE.md` nennt statt `app.js` die neuen Dateien, soweit sie gross bleiben. | ☑ | **gilt** (keine bleibt gross; Verweis auf `docs/ENTWICKLUNG.md`) | – | 02.12.2026 ok (Durchsicht) |

### #319 Monatsschritt der Simulation (`sim.rs`) zerlegen

[Issue #319](https://github.com/ingen63/VivaPlan/issues/319) · geschlossen · Umsetzung: 5278d51 · Ergebnis als [Kommentar in #319](https://github.com/ingen63/VivaPlan/issues/319#issuecomment-7332414119)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #319/AK1 | Alle Golden-Dateien unverändert (bitgleich), alle Tests grün, ohne geänderte Erwartungen. | ☑ | **gilt** | Golden-Tests, `make test-quiet` | 02.12.2026 ok (Lauf; dazu einmalig alle Simulationsergebnisse der Testsuite vor/nach dem Umbau verglichen, bitgleich) |
| #319/AK2 | Laufzeit und Spitzenspeicher der Referenzrechnung aus #316 höchstens 5 % schlechter (Median über 5 Läufe), Messung im Kommentar. | ☑ | **gilt** (vorher 2.05 s / 30.8 MiB, nachher 2.02 s / 30.6 MiB, gleicher Fingerabdruck) | `make reference-run` | 02.12.2026 ok (7 Runden abwechselnd alt/neu, Rechner belastet) |
| #319/AK3 | Keine Funktion in `sim.rs` über 100 Zeilen oder Komplexität 25; die Ausnahmen aus #316 sind entfernt. `sim.rs` ist, wo sinnvoll, in Untermodule geteilt. | ☑ | **gilt** (Modul `sim/`, 12 Dateien, grösste 791 Zeilen) | `make clippy` | 02.12.2026 ok (Lauf, Gegenprobe mit 60 / 15) |
| #319/AK4 | Keine neuen nicht erkannten Mutanten im geänderten Code (`make mutants-diff`). | ☑ | **gilt** (2 vorbestehende Mutanten → #389) | [sim/tests.rs](../crates/engine/src/sim/tests.rs) `issue_319_ak4_…`; `cargo mutants --in-diff` auf die neuen Zeilen | 02.12.2026 ok (423 Mutanten, Überlebende mit voller Suite nachgeprüft) |
| #319/AK5 | Die Unit-Tests von `sim.rs` stehen in eigenen Dateien (`sim/tests.rs` bzw. je Untermodul); die Ausnahme aus #316/AK5 ist entfernt. | ☑ | **gilt** | `make test-blocks` | 02.12.2026 ok (Lauf, Durchsicht) |

### #320 Übrige lange Funktionen

[Issue #320](https://github.com/ingen63/VivaPlan/issues/320) · geschlossen · Umsetzung: 67039e1, 9cdf2e7, 9ff80f2, 8f312b6, d33bedb · Ergebnis als [Kommentar in #320](https://github.com/ingen63/VivaPlan/issues/320#issuecomment-7333733715), Messung und Listen in [#315](https://github.com/ingen63/VivaPlan/issues/315#issuecomment-7333718187)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #320/AK1 | Golden unverändert, alle Tests grün, MCP- und CLI-Ausgaben gleich (bestehende Tests in `crates/cli/tests`). | ☑ | **gilt** (gleicher Fingerabdruck der Referenzrechnung) | Golden-Tests, `make test-quiet`, `crates/cli/tests` | 02.12.2026 ok (Lauf; e2e 508/509, Fehlschlag #388 vorbestehend) |
| #320/AK2 | Ausser `legacy.rs` keine `#[allow]`-Ausnahme aus #316 mehr; `clippy.toml` senkt die Grenzen auf 60 / 15, bestehende Überschreitungen als Liste in #315. | ☑ | **gilt** (80 bestehende mit `existing before #320`) | `make clippy` | 02.12.2026 ok (Lauf, Suche nach `split up in #3`) |
| #320/AK3 | Schlussmessung wie in #316, Vorher/Nachher als Kommentar in #315. | ☑ | **gilt** (1.81 → 1.48 s, 30.8 → 30.6 MiB) | Kommentar in #315; `make reference-run` | 02.12.2026 ok (Durchsicht) |
| #320/AK4 | Alle übrigen Dateien mit eingebettetem Testblock über 100 Zeilen haben ihre Unit-Tests in `<modul>/tests.rs`; keine Ausnahme aus #316/AK5 mehr; Liste in #315. | ☑ | **gilt** (32 Dateien, `EXCEPTIONS` leer) | `make test-blocks` | 02.12.2026 ok (Lauf, Durchsicht) |

### #323 Ausdrucksbaum für die Ausgaben

[Issue #323](https://github.com/ingen63/VivaPlan/issues/323) · geschlossen · Umsetzung: 7a9faad · Annahmen und Ergebnis als [Kommentar in #323](https://github.com/ingen63/VivaPlan/issues/323#issuecomment-7653095625)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #323/AK1 | `withdrawal.strategy = "custom"` mit `params`, `budget`, `memory`; Knoten und Operatoren; Auswertung beim Start und jeden Januar; `floor`/`ceiling` danach. | ☑ | **gilt** (zusätzlich `pow`, Annahme 2) | [custom_rule.rs](../crates/engine/tests/custom_rule.rs) `issue_323_ak1_…` (3), `expr::tests::issue_323_ak1_operators` | 12.12.2026 ok (Tests) |
| #323/AK2 | Variablen von #218 und der Entnahme; jede in Schema und Hilfe definiert. | ☑ | **gilt** | `issue_323_ak2_…` (5), `custom::tests::issue_323_ak2_…` (2) | 12.12.2026 ok (Tests; Hilfe in 4 Sprachen) |
| #323/AK3 | Grenzen 32/500/20; Ergebnis unter 0 gilt als 0; nicht endlich lässt das Vorjahr mit Ereignis und Monat. | ☑ | **gilt** | `issue_323_ak3_…` (3), `expr::tests::issue_323_ak3_…` (3) | 12.12.2026 ok (Test je Fall) |
| #323/AK4 | Fixe Rate, VPW, Endowment, Guardrails als Baum gleich wie die festen Strategien (historisch und 100 Bootstrap-Pfade, 0.005); Bäume als Testdaten. | ☑ | **gilt** (Bäume in `crates/engine/assets/rules/`, Vorlagen in der App mit #327/#328) | `issue_323_ak4_templates_give_the_values_of_the_strategies` | 12.12.2026 ok (Test) |
| #323/AK5 | `plan_validate` meldet Fehler mit Pfad zum Knoten, Grund, gültigen Werten und ähnlichstem Namen. | ☑ | **gilt** | `issue_323_ak5_…`, `expr::tests::issue_323_ak5_…` (3), `custom::tests::issue_323_ak5_…` | 12.12.2026 ok (Tests; Gegenprobe mit `vivaplan validate`) |
| #323/AK6 | `evaluate` variiert `withdrawal.custom.params.<name>` (Liste, Bereich, Mustersuche) und vergleicht in einer Gruppe mit festen Strategien. | ☑ | **gilt** | `issue_323_ak6_…` (2) | 12.12.2026 ok (Tests) |
| #323/AK7 | Beispielplan in Monte Carlo mit eigener Regel höchstens 10 % langsamer als mit fixer Rate (gemessen, Wert im Issue). | ☑ | **gilt** | `vivaplan bench` (Release, 50 000 Läufe, 9 Runden) | 12.12.2026 ok (31.9 gegen 31.5 µs/Lauf, +1.3 %; Rechner stark belastet; ohne neue Strategie im Rauschen) |

### #326 Optimierung über viele Dimensionen

[Issue #326](https://github.com/ingen63/VivaPlan/issues/326) · geschlossen · Umsetzung: 3cf2f0b · Annahmen und Ergebnis als [Kommentar in #326](https://github.com/ingen63/VivaPlan/issues/326#issuecomment-7654738257)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #326/AK1 | Variation `simplex` mit `total` und `step`; Gitter nur mit Summe `total`, die Suche bleibt darauf; 3 Gewichte, Schritt 0.1: 66 Varianten. | ☑ | **gilt** | [experiment_search.rs](../crates/engine/tests/experiment_search.rs) `issue_326_ak1_…` (4), `space::tests::issue_326_ak1_…` (2), `evaluate::tests::issue_326_ak1_start_values_of_a_simplex` | 12.12.2026 ok (Tests) |
| #326/AK2 | Suchverfahren `cma` bis 30 stetige Dimensionen; Listen und Gruppen als äussere Schleife; eine Generation auf denselben Pfaden; gleicher `seed`, gleiches Ergebnis. | ☑ | **gilt** (ausserhalb [0, 1] Randpunkt ohne Strafe, siehe Kommentar) | `issue_326_ak2_cma_per_combination_and_same_seed`, `cma::tests::issue_326_ak2_…` (5) | 12.12.2026 ok (Tests) |
| #326/AK3 | `cma` findet die optimale fixe Rate bis auf einen Schritt eines feinen Gitters. | ☑ | **gilt** | `issue_326_ak3_cma_finds_the_optimum_of_the_fixed_rate` | 12.12.2026 ok (Test, Gitter 0.0005) |
| #326/AK4 | `budget.holdout.splitYear`: Suche vor, Bestätigung ab dem Jahr (historisch, rollierend, Bootstrap); je Variante beide Werte. | ☑ | **gilt** | `issue_326_ak4_…` (4), `stages::tests::issue_326_ak4_…` (2) | 12.12.2026 ok (Tests; Gegenprobe mit vertauschten Seiten schlägt fehl) |
| #326/AK5 | Schätzung und Bestätigung ab 60 s auch für `cma`; `budget.maxRuns` begrenzt die Läufe. | ☑ | **gilt** | `issue_326_ak5_…` (2) | 12.12.2026 ok (Tests) |
| #326/AK6 | Bestehende Experimente rechnen unverändert. | ☑ | **gilt** | `make test-quiet` (1794 Tests), Golden unverändert | 12.12.2026 ok (Tests; 3 erwartete Änderungen mit `Test:`-Zeile) |

### #334 Grenzen der Lebenshaltung auf die Ausgaben inkl. Wohnen beziehen

[Issue #334](https://github.com/ingen63/VivaPlan/issues/334) · geschlossen · Umsetzung: 4919fa7, a91f63e · Fehler aus der Nutzung

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #334/AK1 | Grenzen beziehen sich auf die Ausgaben inkl. Wohnen; Lebenshaltung + tatsächliche Wohnkosten zwischen den Grenzen. | ☑ | **gilt** | `living_bounds::issue_334_ak1_ak2_…`, `issue_334_ak1_ceiling_…` | 28.11.2026 ok (Tests) |
| #334/AK2 | Beispiel 7'200 inkl. 1'100 Wohnen, Untergrenze 95 % → 6'840 insgesamt. | ☑ | **gilt** | `living_bounds::issue_334_ak1_ak2_…` | 28.11.2026 ok (Test) |
| #334/AK3 | Wohnkosten über der Untergrenze → Lebenshaltung 0; Obergrenze kürzt nie die Wohnkosten. | ☑ | **gilt** | `living_bounds::issue_334_ak3_…` | 28.11.2026 ok (Test) |
| #334/AK4 | Ohne «Ausgaben inkl. Wohnen» unverändert. | ☑ | **gilt** | `living_bounds::issue_334_ak4_…` | 28.11.2026 ok (Test) |
| #334/AK5 | «Auf Untergrenze» (#205) und Hinweis folgen der neuen Grösse. | ☑ | **gilt** (`at_floor` aus `rule_living_bound`) | `living_bounds::issue_334_ak1_ak2_…` | 28.11.2026 ok (Test, Code) |
| #334/AK6 | Hilfe, `BESCHREIBUNG.md` und `describe` nennen den Bezug inkl. Wohnen. | ☑ | **gilt** | `living_bounds::issue_334_ak6_…` | 28.11.2026 ok (Test, Durchsicht) |
| #334/AK7 | Golden-Dateien mit Begründung nachgeführt. | ☑ | **gilt** (keine Golden-Datei betroffen) | `golden::…` unverändert grün | 28.11.2026 ok (Prüflauf) |

### #335 Ausgaben im Editor: Hinweis pro Monat mit geschätzten Steuern

[Issue #335](https://github.com/ingen63/VivaPlan/issues/335) · geschlossen · Umsetzung: 255f5d5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #335/AK1 | Hinweis «mit Steuern ≈ … / Monat (Jahr)» je Zeile, erstes volles Kalenderjahr, heutige Preise. | ☑ | **gilt** | `spending_taxes::issue_335_ak1_ak5_…`; [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK1 (#335) | 28.11.2026 ok (Tests) |
| #335/AK2 | Unabhängig von der Vorschau; Schätzung im Rechenkern ohne Monte Carlo. | ☑ | **gilt** | `spending_taxes::issue_335_ak2_…`; [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK2 (#335) | 28.11.2026 ok (Tests) |
| #335/AK3 | «Steuern nicht berechenbar» mit Grund. | ☑ | **gilt** | `spending_taxes::issue_335_ak3_…`; [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK3 (#335) | 28.11.2026 ok (Tests) |
| #335/AK4 | Neu nach jeder Eingabe, auch in anderen Abschnitten. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK4 (#335) | 28.11.2026 ok (Test; von Hand in der App offen) |
| #335/AK5 | Höchstens 5 % Abweichung zu den Jahreswerten mit fixen Renditen. | ☑ | **gilt** | `spending_taxes::issue_335_ak1_ak5_…` | 28.11.2026 ok (Test) |
| #335/AK6 | Schweizer Format, Texte in vier Sprachen. | ☑ | **gilt** | `make ui-texts`, i18n-Prüfung | 28.11.2026 ok (Prüfläufe) |
| #335/AK7 | Hilfe beschreibt den Hinweis als Schätzung. | ☑ | **gilt** | – | 28.11.2026 ok (Durchsicht) |

### #336 Mehr Platz für die Eingaben, Vorschau einklappbar

[Issue #336](https://github.com/ingen63/VivaPlan/issues/336) · geschlossen · Umsetzung: fcff11a

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #336/AK1 | Karten ohne Höchstbreite, mindestens 900 px, wachsen mit dem Fenster. | ☑ | **gilt** (Feldbreiten: #337) | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK1 (#336) | 28.11.2026 ok (Test) |
| #336/AK2 | Vorschau ein- und ausklappbar, Streifen mit Knopf und Ergebnis in Kurzform. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK2 AK3 (#336) | 28.11.2026 ok (Test) |
| #336/AK3 | Zustand bleibt beim Abschnittswechsel und nach Neustart. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK2 AK3 (#336) | 28.11.2026 ok (Test) |
| #336/AK4 | Zu schmal: zuerst Vorschau einklappen, dann waagrecht scrollen, nie umordnen. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK4 AK5 (#336) | 28.11.2026 ok (Test) |
| #336/AK5 | Wieder breit genug: klappt auf, ausser von Hand eingeklappt. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK4 AK5 (#336) | 28.11.2026 ok (Test) |
| #336/AK6 | Tests bei 2'400, 1'600, 1'300 und 700 px. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) (#336) | 28.11.2026 ok (Tests) |
| #336/AK7 | Hilfe nennt das Einklappen. | ☑ | **gilt** | – | 28.11.2026 ok (Durchsicht) |

### #333 KI-Anbindung: im Ergebnis nur Felder ändern, die die App zeigt, und die Änderungen nennen

[Issue #333](https://github.com/ingen63/VivaPlan/issues/333) · geschlossen · Umsetzung: 27f71e5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #333/AK1 | Liste der Felder ohne Eingabe mit Zweck; Test bei neuem Feld. | ☑ | **gilt** | `hidden_fields::issue_333_ak1_…` | 28.11.2026 ok (Test) |
| #333/AK2 | `evaluate` darf variieren, `plan_set` lehnt ab und nennt das sichtbare Feld. | ☑ | **gilt** | `mcp::edit::tests::issue_333_ak2_…` | 28.11.2026 ok (Test) |
| #333/AK3 | `plan_apply` übersetzt den Faktor in sichtbare Felder. | ☑ | **gilt** (Näherung seit #334, genannt) | `hidden_fields::issue_333_ak3_…`, `mcp::edit::tests::issue_333_ak3_ak5_…` | 28.11.2026 ok (Tests) |
| #333/AK4 | Beispiel «spending» in `describe` erklärt den Faktor. | ☑ | **gilt** | – | 28.11.2026 ok (Durchsicht) |
| #333/AK5 | Antworten nennen jede Änderung mit Bezeichnung der App; Hinweise verlangen es. | ☑ | **gilt** | `mcp::edit::tests::issue_333_ak3_ak5_…`, `issue_333_ak5_…` | 28.11.2026 ok (Tests; in Claude Desktop von Hand offen) |
| #333/AK6 | App zeigt versteckten Wert und bietet Zurücksetzen; Variation nimmt den gespeicherten Wert. | ☑ | **gilt** | `hidden_fields::issue_333_ak6_…`; [ui-ki.spec.js](../e2e/ui-ki.spec.js) AK6 (#333) | 28.11.2026 ok (Tests) |
| #333/AK7 | Hilfe und Konzept beschreiben es. | ☑ | **gilt** | – | 28.11.2026 ok (Durchsicht) |

### #337 Feldbreiten nach Inhalt, wenig Versatz in der Karte

[Issue #337](https://github.com/ingen63/VivaPlan/issues/337) · geschlossen · Umsetzung: 2b757d0 · AK3 per Entscheid ok

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #337/AK1 | Feste Breiten je Feldart, überall gleich. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK1 AK2 AK3 AK6 (#337) | 29.11.2026 ok (Test) |
| #337/AK2 | Felder der Verläufe so breit wie ihre Feldart. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK1 AK2 AK3 AK6 (#337) | 29.11.2026 ok (Test) |
| #337/AK3 | Spalten mit gemeinsamen Kanten, Felder einer Spalte gleich breit. | ☑ | **gilt** (per Entscheid: gleiche Art = gleiche Breite) | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK1 AK2 AK3 AK6 (#337) | 29.11.2026 ok (Test, Entscheid des Menschen: gemischte Feldarten einer Spalte dürfen ungleich breit sein) |
| #337/AK4 | Längster Wert und Bezeichnung passen in vier Sprachen. | ☑ | **gilt** | [ui-textfit.spec.js](../e2e/ui-textfit.spec.js) | 28.11.2026 ok (Test) |
| #337/AK5 | Meldungen neben den Feldern lesbar, überdecken nichts. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK5 (#337) | 29.11.2026 ok (Test) |
| #337/AK6 | Oberflächentest Breiten, Einkünfte schmaler, Kanten ≤ 1 px. | ☑ | **gilt** | [ui-darstellung.spec.js](../e2e/ui-darstellung.spec.js) AK1 AK2 AK3 AK6 (#337) | 29.11.2026 ok (Test) |

### #338 Wallis: Einkommenssteuer Verheirateter bei kleinem Einkommen um einen Rappen negativ

[Issue #338](https://github.com/ingen63/VivaPlan/issues/338) · geschlossen · Umsetzung: 09ef765 · Fund aus #294/AK6

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #338/AK1 | Einkommenssteuer von Kanton und Gemeinde nach der Ermässigung nie negativ; Regressionstest Walliser Gemeinde. | ☑ | **gilt** | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_338_ak1_…` | 29.11.2026 ok (Test, Code `Resolved::income_tax_on`) |
| #338/AK2 | Test #294/AK6 läuft für das Wallis ohne Ausnahme. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak6_…` | 29.11.2026 ok (Test; einzige Ausnahme ist TI, #339) |

### #339 Tessin: Verheiratete zahlen ab rund 630'000 Franken mehr Kantonssteuer als Ledige

[Issue #339](https://github.com/ingen63/VivaPlan/issues/339) · geschlossen · Umsetzung: 75788aa · Quelle: amtlicher Tessiner Steuerrechner (#293)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #339/AK1 | Geklärt, ob das Tessiner Recht das vorsieht (Quelle im Issue). | ☑ | **gilt** (ja, geltendes Recht) | [tax_cantonal_calculators.rs](../crates/engine/tests/tax_cantonal_calculators.rs) `issue_293_ticino_high_incomes_as_the_calculator` | 30.11.2026 ok (Kommentar 29.11.2026 mit Rechner des Kantons, Test) |
| #339/AK2 | Kurve korrigiert und Ausnahme entfernt, oder Ausnahme nennt die Quelle. | ☑ | **gilt** (Fall «ja») | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak6_…` | 30.11.2026 ok (Code, Test; Ausnahme nennt die Quelle, Steuerdatei unverändert) |

### #340 Negatives liquides Vermögen mit Wohneigentum ohne Notverkauf und ohne Warnung

[Issue #340](https://github.com/ingen63/VivaPlan/issues/340) · geschlossen · Umsetzung: fc2ef88 · Fund aus #294/AK2

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #340/AK1 | Entscheid: Notverkauf, Warnung oder Überbrückung. | ☑ | **gilt** | – | 29.11.2026 ok (Entscheid: Warnung) |
| #340/AK2 | Umgesetzt mit Regressionstest für das Beispiel. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_340_ak2_…` | 29.11.2026 ok (Test) |
| #340/AK3 | Kennzahl zeigt negativen Wert. | ☑ | **gilt** | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) AK3 (#340) | 29.11.2026 ok (Test) |
| #340/AK4 | Ausnahme in #294/AK2 entfernt. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak2_…` | 29.11.2026 ok (Test) |

### #341 Säule 3a: Bezug und Einzahlungen nach dem Referenzalter statt dem AHV-Bezug

[Issue #341](https://github.com/ingen63/VivaPlan/issues/341) · geschlossen · Umsetzung: cfeb7e7 · Befund 4 aus dem Code-Review von `validate.rs`

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #341/AK1 | Frühester Bezug 5 Jahre vor dem Referenzalter. | ☑ | **gilt** | [pillar3a_reference_age.rs](../crates/engine/tests/pillar3a_reference_age.rs) `issue_341_ak1_…` | 29.11.2026 ok (Test) |
| #341/AK2 | Ohne Erwerb Rest spätestens im Referenzalter. | ☑ | **gilt** | [pillar3a_reference_age.rs](../crates/engine/tests/pillar3a_reference_age.rs) `issue_341_ak2_…` | 29.11.2026 ok (Test) |
| #341/AK3 | Mit Erwerb Aufschub bis höchstens 5 Jahre. | ☑ | **gilt** | [pillar3a_reference_age.rs](../crates/engine/tests/pillar3a_reference_age.rs) `issue_341_ak3_…` | 29.11.2026 ok (Test) |
| #341/AK4 | Prüfung nach dem Ende der Säule 3a. | ☑ | **gilt** | [pillar3a_reference_age.rs](../crates/engine/tests/pillar3a_reference_age.rs) `issue_341_ak4_…` | 29.11.2026 ok (Test) |
| #341/AK5 | Indirekte Amortisation nach denselben Regeln. | ☑ | **gilt** | [pillar3a_reference_age.rs](../crates/engine/tests/pillar3a_reference_age.rs) `issue_341_ak5_…`, [ui-planung.spec.js](../e2e/ui-planung.spec.js) #50/AK4 | 29.11.2026 ok (Test) |
| #341/AK6 | Regressionstests, Golden mit Begründung. | ☑ | **gilt** | – | 29.11.2026 ok (Commit cfeb7e7) |
| #341/AK7 | Hilfe und `docs/BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** | – | 29.11.2026 ok (Doku) |

### #342 Einkünfte im Teiljahr auf die Monate bis zum nächsten Eintrag umrechnen

[Issue #342](https://github.com/ingen63/VivaPlan/issues/342) · geschlossen · Umsetzung: acbfbbd · Fund aus der Nutzung

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #342/AK1 | 01.2027 bis 06.2027: 50 000 ergibt 10 000 / Monat. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK1 (#342) | 29.11.2026 ok (Test) |
| #342/AK2 | Ohne nächste Zeile bis Dezember, Monatsbetrag bleibt ab Januar. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK2 (#342) | 29.11.2026 ok (Test) |
| #342/AK3 | Nächste Zeile im Folgejahr: Umrechnung bis Jahresende. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK3 (#342) | 29.11.2026 ok (Test) |
| #342/AK4 | Ab Januar ohne nächste Zeile im Jahr: / 12. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK4 (#342), #232 | 29.11.2026 ok (Test) |
| #342/AK5 | Einfügen oder Verschieben: Beträge bleiben, Monatsbeträge neu. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK5 (#342) | 29.11.2026 ok (Test) |
| #342/AK6 | Meilenstein zählt mit seinem Monat, fester Wert / 12. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK6 (#342) | 29.11.2026 ok (Test; Annahme: «ab Simulationsstart» = ganzes Startjahr) |
| #342/AK7 | Beide Personen, Monatsbetrag gespeichert, Rechenkern unverändert. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK7 (#342) | 29.11.2026 ok (Test, Commit acbfbbd) |
| #342/AK8 | Oberflächentests, Hilfe und `BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** | – | 29.11.2026 ok (Tests, Doku) |


### #343 Listen mit Datum nach Datum sortieren

[Issue #343](https://github.com/ingen63/VivaPlan/issues/343) · geschlossen · Umsetzung: bdecdcc

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #343/AK1 | Nach dem Ändern eines Datums (beim Verlassen) neu sortiert. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK1 (#343) | 29.11.2026 ok (Test) |
| #343/AK2 | Eine neue Zeile erscheint an ihrer Stelle. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK2 (#343) | 29.11.2026 ok (Test) |
| #343/AK3 | Meilenstein zählt mit seinem Monat, gleiches Datum behält die Reihenfolge. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK3 (#343) | 29.11.2026 ok (Test) |
| #343/AK4 | Beim Öffnen sortiert, Rechnung unverändert. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK4 (#343), AK1 AK2 (#342) | 29.11.2026 ok (Test, Lauf vorher/nachher gleich) |
| #343/AK5 | Gilt für jede genannte Liste; Oberflächentest an Zeitreihe, einmaligen Beträgen, Steuern. | ☑ | **gilt** | [ui-planung.spec.js](../e2e/ui-planung.spec.js) AK5 (#343) | 29.11.2026 ok (Test; volle e2e-Suite 510 grün) |

### #344 Abzug vom Einkommen ab einem Monat zählt anteilig im Steuerjahr

[Issue #344](https://github.com/ingen63/VivaPlan/issues/344) · geschlossen · Umsetzung: 889b56b · Fund aus der Nutzung

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #344/AK1 | Entscheid (a) Jahresbetrag oder (b) anteilig mit Hinweis. | ☑ | **gilt** | Kommentar im Issue: (a) Jahresbetrag | 29.11.2026 ok (Entscheid, Code) |
| #344/AK2 | Regressionstest 50 000 ab 11.2026, nächste Zeile 01.2027 mit 0. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_344_ak2_…` | 29.11.2026 ok (Test) |
| #344/AK3 | Einmaliger Abzug 2026 zählt 2026, nicht 2027. | ☑ | **gilt** | [income_deductions.rs](../crates/engine/tests/income_deductions.rs) `issue_344_ak3_…` | 29.11.2026 ok (Test) |
| #344/AK4 | Hilfe und `BESCHREIBUNG.md` beschreiben den Abzug ab einem Monat. | ☑ | **gilt** | – | 29.11.2026 ok (Doku, vier Sprachen) |

### #345 KI-Paket startet nicht, wenn der Planordner «${DOCUMENTS}» lautet

[Issue #345](https://github.com/ingen63/VivaPlan/issues/345) · geschlossen · Umsetzung: b3ff995 · Fund aus der Nutzung

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #345/AK1 | Manifest ohne Vorgabe mit Platzhalter für `plan_folder`; Ordner wird bei der Installation gewählt. | ☑ | **gilt** | [test_mcpb.py](../tools/test_mcpb.py) `test_issue_345_ak1_…` | 29.11.2026 ok (Test) |
| #345/AK2 | Ungültiger Ordner: Start läuft, stderr nennt Ordner und Abhilfe. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_345_ak2_ak5_…` | 29.11.2026 ok (Test) |
| #345/AK3 | Kein Ordner freigegeben: `plan_open` mit Datei und `plan_save` lehnen mit Abhilfe ab, Übriges geht. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_345_ak3_ak5_…` | 29.11.2026 ok (Test) |
| #345/AK4 | Mit einem weiteren gültigen Ordner gilt nur dieser; ungültige gemeldet. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_345_ak4_ak5_…` | 29.11.2026 ok (Test) |
| #345/AK5 | Tests der Kommandozeile für AK2–AK4. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_345_…` | 29.11.2026 ok (Test) |
| #345/AK6 | Hilfe «Mit KI verbinden» und `BESCHREIBUNG.md` nennen Pflichtangabe und Abhilfe. | ☑ | **gilt** | – | 29.11.2026 ok (Doku, vier Sprachen) |

### #347 Ergebnisse der KI-Experimente in den Feldern der App nennen

[Issue #347](https://github.com/ingen63/VivaPlan/issues/347) · geschlossen · Umsetzung: 32c2d01 · Fund aus der Nutzung

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #347/AK1 | `evaluate` nennt je Variante mit Hilfsfeld die Übersetzung in sichtbare Felder, mit Bezeichnung, altem und neuem Wert. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_347_ak1_ak2_ak5_…`, [labels.rs](../crates/engine/tests/labels.rs) `issue_347_ak1_…` | 29.11.2026 ok (Test) |
| #347/AK2 | Übersetzung aus derselben Funktion wie `plan_apply`; ein Test vergleicht beide. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_347_ak1_ak2_ak5_…` | 29.11.2026 ok (Test) |
| #347/AK3 | `instructions` und Beschreibung von `evaluate` verlangen die Worte der App, nie Hilfsfelder. | ☑ | **gilt** | [mod.rs](../crates/cli/src/mcp/mod.rs) `issue_347_ak3_ak4_…` | 29.11.2026 ok (Test) |
| #347/AK4 | Beispiel «spending» in `describe` sagt dasselbe. | ☑ | **gilt** | [mod.rs](../crates/cli/src/mcp/mod.rs) `issue_347_ak3_ak4_…` | 29.11.2026 ok (Test) |
| #347/AK5 | Test einer Optimierung mit `flows.spendingFactor` für Entnahmerate und geplante Ausgaben. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_347_ak1_ak2_ak5_…` | 29.11.2026 ok (Test) |
| #347/AK6 | Hilfe «Mit KI verbinden» und `docs/VivaPlan in Claude (MCP).md` nachgeführt. | ☑ | **gilt** | – | 29.11.2026 ok (Doku, vier Sprachen) |

### #349 Einstellungen der KI-Ergebnisse immer mit Bezeichnung und Übersetzung der App nennen

[Issue #349](https://github.com/ingen63/VivaPlan/issues/349) · geschlossen · Umsetzung: 4ce772c · Fund aus der Nutzung

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #349/AK1 | Einstellung zu internem Feld trägt `text` «<Bezeichnung>: <Wert> entspricht <Änderungen>», dieselben wie in `inAppTerms.changes`. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_349_ak1_ak3_ak4_ak6_…`, [labels.rs](../crates/engine/tests/labels.rs) `issue_349_ak1_ak3_…` | 29.11.2026 ok (Test) |
| #349/AK2 | Alle Felder aus #333/AK1: Bezeichnung und Übersetzung oder Verweis auf das sichtbare Feld; Test über die ganze Liste. | ☑ | **gilt** | [labels.rs](../crates/engine/tests/labels.rs) `issue_349_ak2_…` | 29.11.2026 ok (Test) |
| #349/AK3 | Einstellungen sichtbarer Felder mit Bezeichnung und Wert der App. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_349_ak1_ak3_ak4_ak6_…`, [labels.rs](../crates/engine/tests/labels.rs) `issue_349_ak1_ak3_…` | 29.11.2026 ok (Test) |
| #349/AK4 | `field_label`/`change_text` mit Bezeichnungen der Auswahlfelder und -werte (`returns.source`, `withdrawal.strategy`). | ☑ | **gilt** | [labels.rs](../crates/engine/tests/labels.rs) `issue_349_ak4_…`, [mcp.rs](../crates/cli/tests/mcp.rs) `issue_349_ak1_ak3_ak4_ak6_…` | 29.11.2026 ok (Test) |
| #349/AK5 | `instructions` und Beschreibung von `evaluate` verlangen, nur diese Texte zu nennen. | ☑ | **gilt** | [mod.rs](../crates/cli/src/mcp/mod.rs) `issue_349_ak5_…` | 29.11.2026 ok (Test) |
| #349/AK6 | Tests über stdio: VPW mit Faktor 0.85, geplante Ausgaben, AK4 für beide Auswahlfelder. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_349_ak1_ak3_ak4_ak6_…` | 29.11.2026 ok (Test) |
| #349/AK7 | Hilfe «Mit KI verbinden» und `docs/VivaPlan in Claude (MCP).md` nachgeführt. | ☑ | **gilt** | – | 29.11.2026 ok (Doku, vier Sprachen) |

### #351 Tests der MCP-Texte unabhängig von der Systemsprache

[Issue #351](https://github.com/ingen63/VivaPlan/issues/351) · geschlossen · Umsetzung: 4c66795

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #351/AK1 | Tests mit Texten einer Sprache legen die Sprache selbst fest. | ☑ | **gilt** | `mcp::edit::tests::issue_333_…`, [mcp.rs](../crates/cli/tests/mcp.rs) `issue_347_…`, `issue_349_…`, `issue_350_…` | 29.11.2026 ok (Code, Tests mit fremder Locale) |
| #351/AK2 | `make test-quiet` grün mit `LANG=en_US.UTF-8` und `LANG=fr_CH.UTF-8`. | ☑ | **gilt** | `make test-quiet` | 29.11.2026 ok (Lauf der Umsetzung; erneut `vivaplan-cli` 137/137 mit `LC_ALL=en_US.UTF-8` und `LC_ALL=fr_CH.UTF-8`) |
| #351/AK3 | Job `tests-os (macos-latest)` im geplanten Lauf grün. | ☑ | **gilt** | CI «Test quality» | 30.11.2026 ok: geplanter Lauf 46412946095 (10959c8), `tests-os (macos-latest)` grün |

### #352 Proptest: mehr Einkommen ergibt weniger Endvermögen (#294/AK3)

[Issue #352](https://github.com/ingen63/VivaPlan/issues/352) · geschlossen · Umsetzung: 8156261 · Fund aus Test (geplanter Lauf «Test quality»)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #352/AK1 | Ursache geklärt und im Issue beschrieben (Fehler im Rechenkern oder fachlich begründete Ausnahme). | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_352_ak3_…` | 29.11.2026 ok (Kommentar: weniger Pflicht-Amortisation bei mehr Einkommen, Hypothekarzins über Rendite) |
| #352/AK2 | Ausnahme erkennt `not_less` mit Begründung, ohne pauschal gelockerte Toleranz. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak3_…`, `issue_352_ak3_…` | 29.11.2026 ok (Test, auch mit 20'000 Fällen) |
| #352/AK3 | Gefundener Fall als fester Regressionstest. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_352_ak3_…` | 29.11.2026 ok (Test) |
| #352/AK4 | Golden-Änderungen nur mit Begründung. | ☑ | **gilt** | – | 29.11.2026 ok (keine Golden-Datei geändert) |

### #350 Einstellungen der KI-Ergebnisse: Meilensteine und zusammengesetzte Werte in Worten der App

[Issue #350](https://github.com/ingen63/VivaPlan/issues/350) · geschlossen · Umsetzung: 5366fe9, 8c8ec8b · Fund aus der Nutzung

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #350/AK1 | Verweis auf einen Meilenstein mit Name und Alter wie in der App; «never» mit der Bezeichnung der App. | ☑ | **gilt** | [labels.rs](../crates/engine/tests/labels.rs) `issue_350_ak1_…`, [mcp.rs](../crates/cli/tests/mcp.rs) `issue_350_ak4_…` | 29.11.2026 ok (Test) |
| #350/AK2 | Zusammengesetzter Wert als Liste seiner Felder mit Bezeichnung und Wert, nie als JSON. | ☑ | **gilt** | [labels.rs](../crates/engine/tests/labels.rs) `issue_350_ak2_…` | 29.11.2026 ok (Test) |
| #350/AK3 | Dasselbe in `changes[].text` bei `plan_set` und `plan_apply`. | ☑ | **gilt** | [labels.rs](../crates/engine/tests/labels.rs) `issue_350_ak3_…`, [mcp.rs](../crates/cli/tests/mcp.rs) `issue_350_ak4_…` | 29.11.2026 ok (Test) |
| #350/AK4 | Test für Planung mit Liegenschaft: kein Text enthält Meilenstein-Kennung oder `{`. | ☑ | **gilt** | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_350_ak4_…` | 29.11.2026 ok (Test) |

### #346 Nur das Speichern verlangt im KI-Paket eine Rückfrage

[Issue #346](https://github.com/ingen63/VivaPlan/issues/346) · geschlossen · Umsetzung: f8bc291, 7bccfdb, f104c72, f82a821 · Fund aus der Nutzung

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #346/AK1 | `plan_set`, `plan_undo`, `plan_apply`, `plan_changes` mit `readOnlyHint: true`, `destructiveHint: false`, `openWorldHint: false`. | ☑ | **gilt** | `mcp/tools.rs` `issue_346_ak1_ak2_…`, [mcp-tools.json](../crates/cli/tests/mcp-tools.json) | 29.11.2026 ok (Test) |
| #346/AK2 | `plan_save` bleibt `readOnlyHint: false`, `destructiveHint: true`, als einziges nicht «nur lesend». | ☑ | **gilt** | `mcp/tools.rs` `issue_346_ak1_ak2_…` | 29.11.2026 ok (Test) |
| #346/AK3 | Mit `--read-only` sind alle angebotenen Werkzeuge «nur lesend». | ☑ | **gilt** | `mcp/tools.rs` `issue_346_ak3_…` | 29.11.2026 ok (Test) |
| #346/AK4 | Test zu #212 zur Einteilung angepasst und begründet. | ☑ | **gilt** | `mcp/tools.rs` `issue_210_ak2_tool_list_reading_only` | 29.11.2026 ok (Test, Kommentar #346/AK4) |
| #346/AK5 | Beschreibung des Schalters im Manifest sagt, was er bewirkt. | ☑ | **gilt** | [test_mcpb.py](../tools/test_mcpb.py) `test_issue_346_ak5_…` | 29.11.2026 ok (Test) |
| #346/AK6 | Hilfe und `BESCHREIBUNG.md` erklären die Rückfragen. | ☑ | **gilt** | – | 29.11.2026 ok (Doku, vier Sprachen) |
| #346/AK7 | Handtest in Claude Desktop: nur `plan_save` nicht «nur lesend»; Rückfrage höchstens einmal je Werkzeug; Texte versprechen nicht weniger Rückfragen. | ☑ | **gilt** | [test_mcpb.py](../tools/test_mcpb.py) `test_issue_346_ak5_…` | 29.11.2026 ok (Handtest im Chat: Rückfrage je Werkzeug einmal, `tools/list` des installierten Servers geprüft; Code-Session nicht getrennt geprüft) |

### #353 Ausnahme debt_costs_more im Proptest auf «mehr Einkommen» begrenzen

[Issue #353](https://github.com/ingen63/VivaPlan/issues/353) · geschlossen · Umsetzung: a7ab99f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #353/AK1 | Ausnahme nur in `check_income_spending` bei «mehr Einkommen»; «mehr Ausgaben» und «höhere Rendite» ohne sie. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak3_…`, `issue_294_ak4_…` | 30.11.2026 ok (Code) |
| #353/AK2 | Fall aus #352/AK3 mit festem Test grün. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_352_ak3_…` | 30.11.2026 ok (Test) |
| #353/AK3 | Je ein Beispiel für «mehr Ausgaben» und «höhere Rendite» mit Hypothek über der tieferen Rendite, ohne Ausnahme. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_353_ak3_…` | 30.11.2026 ok (Test) |
| #353/AK4 | Fehlschlag: Ursache im Issue, behoben oder als eigene Ausnahme dokumentiert. | ☑ | **gilt** | – | 30.11.2026 ok (kein Fehlschlag) |
| #353/AK5 | Doku-Kommentar von `not_less` nennt die Annahme zum Schuldenabbau. | ☑ | **gilt** | – | 30.11.2026 ok (Code) |
| #353/AK6 | `PROPTEST_CASES=10000` für `proptest_domain` grün. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) | 30.11.2026 ok (Lauf, 9 Tests) |


### #354 Genf: Zuschlag auf der Vermögenssteuer fehlt

[Issue #354](https://github.com/ingen63/VivaPlan/issues/354) · geschlossen · Umsetzung: f187463

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #354/AK1 | Zuschlag auf der Genfer Vermögenssteuer nach Gesetz, Artikel und Stand in der Quelle. | ☑ | **gilt** (LIPP GE Art. 59 Abs. 2, RCEPF Art. 18 Abs. 2; `wealthSupplement` nur GE, ohne Steuerfüsse) | `tax_cantonal_calculators.rs` `issue_354_ak1_ak2_…`, `tools/steuerdaten` `test_issue_354_ak1_…` | 30.11.2026 ok (Tests, `nachweis.py`, `vergleich.py`) |
| #354/AK2 | Vier Fälle treffen den Rechner auf ±1 %; `GE_WEALTH_SUPPLEMENT` entfällt. | ☑ | **gilt** | `issue_354_ak1_ak2_…`, `issue_293_ak1_ak3_…` ohne Korrektur | 30.11.2026 ok (Test) |
| #354/AK3 | Hilfe und `tools/steuerdaten/README.md` nennen die Regel. | ☑ | **gilt** (auch BESCHREIBUNG, STEUERDATEN-HERKUNFT) | – | 30.11.2026 ok (Durchsicht) |

### #355 Jura: Kirchensteuer auf der Kantonssteuer statt auf der einfachen Steuer rechnen

[Issue #355](https://github.com/ingen63/VivaPlan/issues/355) · geschlossen · Umsetzung: 8bae83f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #355/AK1 | Kirchensteuer im Jura nach der Kantonssteuer, Erlass und Stand in der Quelle. | ☑ | **gilt** (LREE RSJU 471.1 Art. 17 Abs. 1 lit. a, ab 1.1.2026; Kirchensteuerfuss = Satz × 2.85, auch Vermögen und Kapital) | `tax_cantonal_calculators.rs` `issue_355_ak1_ak2_…`, `tools/steuerdaten/test_steuerfuesse.py` `test_issue_355_ak1_…` | 30.11.2026 ok (Tests, `nachweis.py`) |
| #355/AK2 | Fall Delémont reformiert trifft die Calculette auf ±1 %; `JU_CHURCH_ON_CANTONAL_TAX` entfällt. | ☑ | **gilt** | `issue_355_ak1_ak2_…`, `issue_293_ak1_ak3_…` ohne Korrektur | 30.11.2026 ok (Test) |
| #355/AK3 | Andere Kantone mit Kirchensteuer auf der Kantonssteuer geprüft. | ☑ | **gilt** (BS, TI, NE nicht betroffen; BE, OW, AR, GL, FR, SO, SH wie VivaPlan; Uri weicht anders ab → #357; BL aus #314 bekannt) | – | 30.11.2026 ok (Erlasse, Kommentar im Issue) |

### #356 Waadt: Reduktion der kantonalen Einkommenssteuer um 5 % (2026) fehlt

[Issue #356](https://github.com/ingen63/VivaPlan/issues/356) · geschlossen · Umsetzung: f162f90 · Fund aus Test (#293)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #356/AK1 | Steuerdatei bildet die Reduktion 2026 nach Erlass ab (Artikel und Stand), nur kantonale Einkommenssteuer, nicht Kapitalleistungen. | ☑ | **gilt** (LRIPP Art. 4 Abs. 2, BLV 642.12) | [tax_cantonal_calculators.rs](../crates/engine/tests/tax_cantonal_calculators.rs) `issue_356_ak1_ak2_…`, `issue_356_vaud_lump_sums_…`; `test_build.test_issue_356_ak1_…` | 30.11.2026 ok (Tests, `nachweis.py` PASS, `vergleich.py`) |
| #356/AK2 | Fälle treffen die Calculette auf ±1 %; `VD_CANTON_INCOME_REDUCTION` entfällt. | ☑ | **gilt** | [tax_cantonal_calculators.rs](../crates/engine/tests/tax_cantonal_calculators.rs) `issue_356_ak1_ak2_…`, `issue_293_ak1_ak3_…` | 30.11.2026 ok (Test, Code) |
| #356/AK3 | Hilfe und `tools/steuerdaten/README.md` nennen die Regel. | ☑ | **gilt** | – | 30.11.2026 ok (Durchsicht de, en, fr, it) |

### #357 Uri: Kirchensteuer mit der einfachen Steuer der Landeskirchen rechnen

[Issue #357](https://github.com/ingen63/VivaPlan/issues/357) · geschlossen · Umsetzung: 7fc7dc6

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #357/AK1 | Kirchensteuer Uri mit der einfachen Steuer der Landeskirchen × Kirchensteuerfuss; Erlass und Stand in der Quelle. | ☑ | **gilt** (StG UR Art. 42, 45, 57; `churchBase`) | [tax_location.rs](../crates/engine/tests/tax_location.rs) `issue_357_ak1_…`, `tools/steuerdaten/test_build.py` `test_issue_357_ak1_…` | 30.11.2026 ok (Tests, `nachweis.py`) |
| #357/AK2 | Fall Altdorf 920 Fr. ±1 %; je ein Test für Vermögen und Kapitalleistung. | ☑ | **gilt** (Erwartung aus dem Gesetz, kein Rechner des Kantons) | `issue_357_ak2_…` | 30.11.2026 ok (Test) |
| #357/AK3 | Hilfe und Beschreibung nennen die Regel; Kopfsteuer der Kirchen erwähnt. | ☑ | **gilt** (nicht gerechnet, ausdrücklich genannt) | – | 30.11.2026 ok (Durchsicht) |

### #360 Vermögenssteuer ohne die Rendite des Dezembers

[Issue #360](https://github.com/ingen63/VivaPlan/issues/360) · geschlossen · Umsetzung: 98613d3

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #360/AK1 | Das steuerbare Vermögen enthält das liquide Vermögen nach den Renditen des Dezembers; Test mit festem Pfad. | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_360_ak1_…` | 01.12.2026 ok (Test) |
| #360/AK2 | Die Vorschau der Vermögenssteuer (#249) zeigt denselben Wert. | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_360_ak2_…` | 01.12.2026 ok (Test) |
| #360/AK3 | Ändern sich Golden-Dateien, ist das im Commit begründet. | ☑ | **gilt** (Golden 01–10 geändert) | `make test-quiet`, Commit-Zeile `Golden: #360 …` | 01.12.2026 ok (Prüflauf, Commit) |


### #361 Guardrails/Endowment: Die erste Januar-Teuerung zählt Monate vor der Pensionierung

[Issue #361](https://github.com/ingen63/VivaPlan/issues/361) · geschlossen · Umsetzung: 2e109c9

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #361/AK1 | Die erste Anpassung rechnet die Teuerung ab dem Monat des Starts; Test mit Pensionierung im Oktober. | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_361_ak1_…` (Guardrails, Endowment) | 01.12.2026 ok (Test) |
| #361/AK2 | Bei Pensionierung im Januar oder beim Start der Simulation ändert sich nichts. | ☑ | **gilt** (Golden unverändert) | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_361_ak2_…` | 01.12.2026 ok (Test, Prüflauf) |

### #362 Ausgabenfaktor: Simulation und Übernahme in den Plan rechnen verschieden

[Issue #362](https://github.com/ingen63/VivaPlan/issues/362) · geschlossen · Umsetzung: 282da37

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #362/AK1 | Plan mit Faktor und übersetzter Plan liefern für alle Strategien dieselben Records; Test. | ☑ | **gilt** (Golden unverändert) | [hidden_fields.rs](../crates/engine/tests/hidden_fields.rs) `issue_362_ak1_…` | 01.12.2026 ok (Test) |
| #362/AK2 | Hilfe (60-referenz.md) beschreibt die Übersetzung passend. | ☑ | **gilt** | [60-referenz.md](../crates/app/ui/hilfe/de/60-referenz.md) (de, en, fr, it) | 01.12.2026 ok (Durchsicht) |

### #363 Optimierung schneidet Verläufe mit Meilenstein-Zeilen falsch

[Issue #363](https://github.com/ingen63/VivaPlan/issues/363) · geschlossen · Umsetzung: 4ea51fa

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #363/AK1 | Meilenstein-Zeilen werden aufgelöst und wie Datumszeilen nach «Monat < Pensionierung» gefiltert; Test mit «ahv» nach dem Schnitt. | ☑ | **gilt** (Golden unverändert) | [optimize.rs](../crates/engine/src/optimize.rs) `issue_363_ak1_ak3_…` | 01.12.2026 ok (Test) |
| #363/AK2 | Test mit `retire2` als letzter Pensionierung: Die Zeile «retire» davor bleibt. | ☑ | **gilt** | [optimize.rs](../crates/engine/src/optimize.rs) `issue_363_ak2_ak3_…` | 01.12.2026 ok (Test) |
| #363/AK3 | Gilt für Aktienanteil und Reserve. | ☑ | **gilt** | [optimize.rs](../crates/engine/src/optimize.rs) `issue_363_ak1_ak3_…`, `issue_363_ak2_ak3_…` | 01.12.2026 ok (Test) |

### #364 3-Topf: Netto-Bedarf weicht von der Veranlagung ab

[Issue #364](https://github.com/ingen63/VivaPlan/issues/364) · geschlossen · Umsetzung: 7291fc2

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #364/AK1 | Im Dezember ab 2026 bekommt die Regel-Lebenshaltung in `plan_basis` die 13. Rente wie in `execute`; Test: Netto-Bedarf = Entnahme + Steuer (ohne Grenzen, ohne Wohnkosten). | ☑ | **gilt** (Golden unverändert) | [buckets_need.rs](../crates/engine/tests/buckets_need.rs) `issue_364_ak1_…` | 01.12.2026 ok (Test) |
| #364/AK2 | `plan_basis` zählt die indirekte Amortisation zum 3a-Abzug wie die Veranlagung; Test. | ☑ | **gilt** | [buckets_need.rs](../crates/engine/tests/buckets_need.rs) `issue_364_ak2_…` | 01.12.2026 ok (Test) |

### #365 Erneuerung: Die Schätzung des Notverkaufs lässt Heimkosten, 3a-Beitrag und Miete weg

[Issue #365](https://github.com/ingen63/VivaPlan/issues/365) · geschlossen · Umsetzung: 8249b9d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #365/AK1 | Schätzung und Kriterium rechnen über dieselbe Funktion (Heimkosten, 3a-Beitrag, Miete); Test mit Pflegeheim. | ☑ | **gilt** (Golden unverändert) | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_365_ak1_…` | 01.12.2026 ok (Test) |
| #365/AK2 | `ENTWICKLUNG.md` (Abschnitt Erneuerung) ist nachgeführt. | ☑ | **gilt** | [ENTWICKLUNG.md](ENTWICKLUNG.md) Tragbarkeit/Erneuerung | 01.12.2026 ok (Durchsicht) |

### #366 Warnung «liquides Vermögen negativ» trotz ausgelöstem Notverkauf

[Issue #366](https://github.com/ingen63/VivaPlan/issues/366) · geschlossen · Umsetzung: 4ca4348

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #366/AK1 | Keine Warnung, wenn im selben Monat ein Notverkauf ausgelöst ist; Test. | ☑ | **gilt** (Golden unverändert) | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_366_ak1_…` | 01.12.2026 ok (Test) |
| #366/AK2 | Der Proptest verlangt die Warnung nur, wenn kein Notverkauf folgt. | ☑ | **gilt** | [proptest_domain.rs](../crates/engine/tests/proptest_domain.rs) `issue_294_ak2_…` (`check_bounds`) | 01.12.2026 ok (Test) |

### #367 3-Topf: Notverkauf in der Vorausschau bucht Steuer, Zins und Erlös falsch

[Issue #367](https://github.com/ingen63/VivaPlan/issues/367) · geschlossen · Umsetzung: 38d8c7b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #367/AK1 | Gewinnsteuer und Zins des Notverkaufs stehen im Verkaufsmonat in `taxes` bzw. den Wohnkosten; Test, auch für den letzten Monat. | ☑ | **gilt** (Golden unverändert) | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_367_ak1_…` | 01.12.2026 ok (Test) |
| #367/AK2 | Der Erlös dieses Notverkaufs geht nach Topf 3, und Ereignis, Notiz und Protokoll stimmen; Test mit Folgekauf. | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_367_ak2_…` | 01.12.2026 ok (Test) |

### #368 Startaufteilung rechnet die Lücke ohne Renten und Heimkosten

[Issue #368](https://github.com/ingen63/VivaPlan/issues/368) · geschlossen · Umsetzung: 74d4707

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #368/AK1 | Die Lücke beim Start rechnet wie die Monatsrechnung (Heimkosten, Renten aus `pensions_at`); Test. | ☑ | **gilt** (Golden geändert: #368) | [state_curves.rs](../crates/engine/tests/state_curves.rs) `issue_368_ak1_…` | 01.12.2026 ok (Test) |

### #369 Vor der ersten Hypothekarperiode gilt der Zins der letzten

[Issue #369](https://github.com/ingen63/VivaPlan/issues/369) · geschlossen · Umsetzung: 2dd2787

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #369/AK1 | Vor der ersten Periode gilt eine dokumentierte Regel (Zins der ersten Periode oder kein Zins), an allen drei Stellen gleich; Test. | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_369_ak1_…` | 01.12.2026 ok (Test) |
| #369/AK2 | Die Hilfe beschreibt die Regel. | ☑ | **gilt** | – | 01.12.2026 ok (Hilfe 10-editor.md) |

### #371 «80 % des Kaufpreises» ohne Tranche: Hypothek ohne Schuld

[Issue #371](https://github.com/ingen63/VivaPlan/issues/371) · geschlossen · Umsetzung: dbf8e6b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #371/AK1 | Die Validierung meldet «Hypothek ohne Tranche» als Fehler; Test. | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_371_ak1_…` | 01.12.2026 ok (Test) |
| #371/AK2 | `try_buy` bucht ohne Tranche keine Hypothek; Test. | ☑ | **gilt** | [sim/tests.rs](../crates/engine/src/sim/tests.rs) `issue_371_ak2_…` | 01.12.2026 ok (Test) |

### #372 Rest der Reservierung nimmt eine neue Reservierung desselben Monats mit

[Issue #372](https://github.com/ingen63/VivaPlan/issues/372) · geschlossen · Umsetzung: 0ad4a2e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #372/AK1 | Nur der Rest der alten Reservierung wird frei, die neue bleibt reserviert; Test mit dieser Kette. | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_372_ak1_…` | 01.12.2026 ok (Test) |

### #373 3a-Rückzahlung erreicht die Tranche nicht, wenn das Konto fehlt

[Issue #373](https://github.com/ingen63/VivaPlan/issues/373) · geschlossen · Umsetzung: 5d7483e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #373/AK1 | Amortisation und Rückzahlung verwenden dasselbe Konto (Index beim Kompilieren geklemmt); Test. | ☑ | **gilt** | [pillar3a.rs](../crates/engine/tests/pillar3a.rs) `issue_373_ak1_…` | 01.12.2026 ok (Test) |

### #374 Kauf mit Datum (max. Belehnung) hängt von der Reihenfolge der Liegenschaften ab

[Issue #374](https://github.com/ingen63/VivaPlan/issues/374) · geschlossen · Umsetzung: 7dc5441

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #374/AK1 | Verkäufe eines Monats werden vor den Käufen desselben Monats gebucht (oder die Validierung meldet den Fall); Test mit beiden Reihenfolgen. | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_374_ak1_…` | 01.12.2026 ok (Test) |

### #375 Experiment verwendet zeitabhängige fixe Renditen der Basis

[Issue #375](https://github.com/ingen63/VivaPlan/issues/375) · geschlossen · Umsetzung: b225078

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #375/AK1 | Pfade werden nur wiederverwendet, wenn auch die kompilierten fixen Kurven gleich sind; Test. | ☑ | **gilt** | [experiment.rs](../crates/engine/tests/experiment.rs) `issue_375_ak1_…` | 01.12.2026 ok (Test) |

### #376 Bänder-Lauf behält die 3a-Monatssalden jedes Pfads

[Issue #376](https://github.com/ingen63/VivaPlan/issues/376) · geschlossen · Umsetzung: 44c9e91

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #376/AK1 | `summary_only` leert auch `pillar3a`; Test wie `issue_249_summary_only_drops_wealth_tax`. | ☑ | **gilt** | [batch.rs](../crates/engine/src/batch.rs) `issue_376_ak1_…` | 01.12.2026 ok (Test) |
| #376/AK2 | Der Speichertest #139/AK4 läuft auch mit einer 30-Jahre-Planung für ein Paar. | ☑ | **gilt** | [qa_matrix.rs](../crates/engine/tests/qa_matrix.rs) `issue_376_ak2_…` (nächtlich, Release) | 01.12.2026 ok (Test im Release-Profil, Spitze 551 MB) |

### #377 Entnahmerate im ersten Jahr zählt die Kapitalbezugssteuer nicht mehr zum Startvermögen

[Issue #377](https://github.com/ingen63/VivaPlan/issues/377) · geschlossen · Umsetzung: 871baf2

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #377/AK1 | Nur Einkommens- und Vermögenssteuer werden zurückgerechnet; Test mit Kapitalbezug im ersten Monat. | ☑ | **gilt** | [optimize.rs](../crates/engine/src/optimize.rs) `issue_377_ak1_…` | 01.12.2026 ok (Test, Mutanten) |
| #377/AK2 | Die Hilfe sagt, ob der Netto-Bezug zum Startvermögen zählt. | ☑ | **gilt** (zählt nach Kapitalbezugssteuer) | Hilfe 40-optimierung.md, 60-referenz.md (de, en, fr, it) | 01.12.2026 ok (gelesen) |

### #378 Geplanter Konsum zählt die 3a-Einzahlung wie der Konsum

[Issue #378](https://github.com/ingen63/VivaPlan/issues/378) · geschlossen · Umsetzung: 2fdc0bd

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #378/AK1 | Zähler und Nenner rechnen auf derselben Basis; Test. | ☑ | **gilt** (geplanter Konsum mit 3a-Einzahlung) | [measure.rs](../crates/engine/src/measure.rs) `issue_378_ak1_…` | 01.12.2026 ok (Test, Mutanten) |
| #378/AK2 | Der Doku-Kommentar von `MonthRecord.spending` nennt 3a-Einzahlung und Pflegeheim. | ☑ | **gilt** | [sim/result.rs](../crates/engine/src/sim/result.rs) Doku-Kommentar | 01.12.2026 ok (gelesen) |

### #379 Kleinigkeiten: Rundung der 13. AHV, negatives steuerbares Vermögen in der Vorschau

[Issue #379](https://github.com/ingen63/VivaPlan/issues/379) · geschlossen · Umsetzung: 05b7d0a

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #379/AK1 | Die 13. Rente rundet erst auf ganze Rappen und teilt dann ganzzahlig mit «half away from zero»; Test mit 1'024.86 und 1'536.54. | ☑ | **gilt** | [sim/tests.rs](../crates/engine/src/sim/tests.rs) `issue_379_ak1_…` | 01.12.2026 ok (Test, Mutanten) |
| #379/AK2 | Das steuerbare Vermögen in der Vorschau ist nie negativ; Test. | ☑ | **gilt** | [property_tax_value.rs](../crates/engine/tests/property_tax_value.rs) `issue_379_ak2_…`, [sim/tests.rs](../crates/engine/src/sim/tests.rs) `issue_379_ak2_…` | 01.12.2026 ok (Test, Mutanten) |

### #315 Refactoring für bessere Wartbarkeit ohne Verhaltensänderung

[Issue #315](https://github.com/ingen63/VivaPlan/issues/315) · geschlossen (Epic) · Teil-Issues #316–#320 · Folge-Issues #392–#397 · Ergebnis als [Kommentar in #315](https://github.com/ingen63/VivaPlan/issues/315#issuecomment-7333914886)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #315/AK1 | Keine Verhaltensänderung: Tauri-Commands, `.vplan`-Format und MCP-Schnittstelle wie vorher; bestehende Dateien öffnen unverändert. | ☑ | **gilt** | Golden, CLI- und MCP-Tests (`crates/cli/tests`), `make reference-run` (Fingerabdruck gleich) | 02.12.2026 ok (Tests) |
| #315/AK2 | Alle bestehenden Tests grün, ohne angepasste fachliche Erwartungen. | ☑ | **gilt** | `make test-quiet`, `make ui-unit` (45), e2e (517) | 02.12.2026 ok (nach #388, #390 alle grün) |
| #315/AK3 | Golden-Master identisch. | ☑ | **gilt** | Golden-Dateien seit `2a3b524` unverändert | 02.12.2026 ok (Diff, Tests) |
| #315/AK4 | Keine neuen Regressionen: Stichproben von Hand an den Kernprozessen. | ☑ | **gilt** | Prüfliste im Kommentar in #315 | 02.12.2026 ok (von Hand in der Tauri-App, Prüfliste im Kommentar) |
| #315/AK5 | Schutznetz für den umgebauten Code. | ☑ | **gilt** | `validate::tests` #317/AK1, Golden, `make mutants-diff` (#319/AK4) | 02.12.2026 ok (Durchsicht) |
| #315/AK6 | Coverage nicht unter der Baseline. | ☑ | **gilt** (nicht abgedeckte Zeilen 410→370, 230→188, 304→254; Prozent wegen `tests.rs` nicht vergleichbar) | `cargo llvm-cov nextest` | 02.12.2026 ok (Messung) |
| #315/AK7 | Reduzierte Komplexität (Komplexität ≤ 15, Verschachtelung ≤ 4, Funktionen ≤ 60, Dateien ≤ 500). | ☑ | **gilt** in der Fassung der Teil-Issues (≤ 100/25 ausser `legacy.rs::import`, 60/15 für neuen Code) | `make clippy` (`clippy.toml` 60/15) | 02.12.2026 ok (Messung) |
| #315/AK8 | Keine neuen Linter-Warnungen. | ☑ | **gilt** (ESLint bewusst weggelassen) | `make clippy` | 02.12.2026 ok (0 Warnungen) |
| #315/AK9 | Weniger Duplikate. | ☑ | **gilt** (Entscheid: Rest in Folge-Issues) | – | 02.12.2026 nicht erfüllt (Review Claude: Doppelungen in `validate/`, `sim/`, Testhilfen, Oberfläche; Kommentar in #315); Folge: #392, #393, #395 |
| #315/AK10 | Klare Struktur und Benennung. | ☑ | **gilt** (Entscheid: Rest in Folge-Issues) | – | 02.12.2026 teilweise (Review Claude: `sim/compile.rs` zu gross, `Run` in `mod.rs`, Namen, Aktionen/`Pref` in der Oberfläche, Rechenlogik in der Oberfläche); Folge: #394, #395, #396, #397 |
| #315/AK11 | Performance stabil (±5 %). | ☑ | **gilt** | `make reference-run` | 02.12.2026 ok (1.81 → 1.65 s, 30.8 → 30.5 MiB) |
| #315/AK12 | Saubere Dokumentation. | ☑ | **gilt** (Entscheide in `docs/adr/`, #391) | Durchsicht, `check_refs.py` | 02.12.2026 ok (Links #390, ADRs angenommen, ein Hilfe-Pfad korrigiert) |
| #315/AK13 | Code-Review durch den Menschen und eine nicht beteiligte Claude-Instanz, freigegeben. | ☑ | **gilt** | – | 02.12.2026 ok (Review durch Claude, drei Durchgänge; Freigabe durch den Menschen) |

### #380 sim.rs: Namen nach Glossar, Testname und Testkommentar

[Issue #380](https://github.com/ingen63/VivaPlan/issues/380) · geschlossen · Umsetzung: 65b85be

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #380/AK1 | `tax_worth` und `dwelling` sind nach `docs/GLOSSAR.md` umbenannt, Doku-Kommentare inklusive. | ☑ | **gilt** | [sim/](../crates/engine/src/sim/mod.rs) (Code) | 01.12.2026 ok (Code, `git grep`) |
| #380/AK2 | Der Testname nennt beide Kriterien, oder AK2 hat einen eigenen Test. | ☑ | **gilt** | [sim/tests.rs](../crates/engine/src/sim/tests.rs) `issue_230_ak1_ak2_extra_hand_value` | 01.12.2026 ok (Test) |
| #380/AK3 | Der Kommentar in Z. 4536 rechnet richtig. | ☑ | **gilt** | [sim/tests.rs](../crates/engine/src/sim/tests.rs) `issue_266_ak2_counted_income_example` | 01.12.2026 ok (Code, nachgerechnet) |
| #380/AK4 | `make english` und `make test-quiet` sind grün. | ☑ | **gilt** | `make english`, `make test-quiet` | 01.12.2026 ok (1555 Tests) |

### #382 Versuch: KI-Paket startet die Kommandozeile der installierten App

[Issue #382](https://github.com/ingen63/VivaPlan/issues/382) · geschlossen · Umsetzung: 1fd1474 (Ablauf in [QA.md](QA.md))

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #382/AK1 | Versuchspaket mit Starter startet `vivaplan` aus dem App-Bundle; Werkzeugliste, `describe` antwortet. | ☑ | **gilt** | von Hand in Claude Desktop | 01.12.2026 ok (von Hand) |
| #382/AK2 | Felder der Installation (Planordner, «Nur lesen», Beta-Token) kommen an. | ☑ | **gilt** | von Hand, `tools/mcpb.py check` | 01.12.2026 ok (von Hand) |
| #382/AK3 | Kein Gatekeeper; nach App-Update neue Version nach Neustart von Claude. | ☑ | **gilt** (Entscheid: wie #383/AK2) | von Hand nach Update auf 1.0.0-beta.5 | 02.12.2026 ok (von Hand; laufende Sitzung während des Updates nicht beobachtet) |
| #382/AK4 | Ergebnis im Issue: geht / geht nicht. | ☑ | **gilt** | Kommentar im Issue | 01.12.2026 ok (geht) |

### #383 KI-Paket startet immer den Rechenkern der installierten App

[Issue #383](https://github.com/ingen63/VivaPlan/issues/383) · geschlossen · Umsetzung: 04cc9c9

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #383/AK1 | Starter statt `server/vivaplan`, Suche Feld → /Applications → ~/Applications, startet `vivaplan mcp`, kein Netz. | ☑ | **gilt** (245 KB statt 3.6 MB) | `crates/mcpb` `issue_383_ak1_…`, `test_mcpb.py` `test_issue_383_ak1_…`, `check-network-free.sh` | 02.12.2026 ok (Tests) |
| #383/AK2 | Nach App-Update neue Version ohne Neuinstallation; Version der App bei der Anmeldung. | ☑ | **gilt** (Entscheid: Wechsel beta.4 → beta.5 genügt) | `tools/mcpb.py check` (`serverInfo.version`), [QA.md](QA.md) «KI-Paket mit Starter (#383)» | 02.12.2026 ok (von Hand: neues Paket meldet 1.0.0-beta.5 der App) |
| #383/AK3 | `--mcpb-api`, Bereich der App, Meldungen Paket/App veraltet, Anmelden geht weiter. | ☑ | **gilt** (Texte englisch) | `mcp::contract::tests::issue_383_ak3_…`, `tests/mcpb.rs` `issue_383_ak3_…` | 02.12.2026 ok (Tests) |
| #383/AK4 | Ohne App: Anmeldung, jeder Aufruf mit Hinweis und Adresse, kein Download. | ☑ | **gilt** | `crates/mcpb` `issue_383_ak4_…` | 02.12.2026 ok (Tests) |
| #383/AK5 | Feld «Ordner der VivaPlan-App», Vorrang, Meldung bei falschem Ordner. | ☑ | **gilt** | `crates/mcpb` `issue_383_ak5_…`, `test_issue_383_ak5_…` | 02.12.2026 ok (Tests) |
| #383/AK6 | Nummer und Version im Datenordner, ohne Nummer nichts. | ☑ | **gilt** (`mcpb.json`) | `issue_383_ak6_…` (Unit, stdio), `check_record` | 02.12.2026 ok (Tests) |
| #383/AK7 | `tools/mcpb.py check` gegen App: fünf Fälle, bisherige Prüfungen, Lauf bricht ab. | ☑ | **gilt** | `test_mcpb.py` `test_issue_383_ak7_…`, `pakete.yml` | 02.12.2026 ok (Test, Release-Lauf v1.0.0-beta.5) |
| #383/AK8 | Hilfe, README, BESCHREIBUNG, Release Notes. | ☑ | **gilt** | Durchsicht 4 Sprachen, `help.rs` `issue_173_ak3_…`, `CHANGELOG*.md` 1.0.0-beta.5 | 02.12.2026 ok (Durchsicht) |
| #383/AK9 | Regel in ENTWICKLUNG.md, Test gegen festgehaltene Argumentliste. | ☑ | **gilt** (Präzisierung im Kommentar) | `test_issue_383_ak9_…`, `tests/mcpb.rs` `issue_383_ak9_…` | 02.12.2026 ok (Tests) |

### #384 App erkennt ein veraltetes KI-Paket und bietet das passende an

[Issue #384](https://github.com/ingen63/VivaPlan/issues/384) · geschlossen · Umsetzung: 6a00c62, e658178

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #384/AK1 | Das App-Bundle enthält das passende `.mcpb` (Release-Ablauf baut es mit). | ☑ | **gilt** | `pakete.yml` (`cmp` im Bundle), `test_mcpb.py` `test_issue_384_ak1_…`, `tools/build-install.sh` | 02.12.2026 ok (lokal und Release-Lauf v1.0.0-beta.5) |
| #384/AK2 | Hinweis «KI-Paket veraltet» mit Knopf bei zu kleiner Nummer, sonst kein Hinweis. | ☑ | **gilt** | `issue_384_ak2_…` (Rechenkern, App, Devserver), [ui-ki.spec.js](../e2e/ui-ki.spec.js) `(#384)` AK2 | 02.12.2026 ok (Tests) |
| #384/AK3 | Der Knopf öffnet das `.mcpb` aus dem Bundle mit dem Standardprogramm, kein Netz. | ☑ | **gilt** | `mcpb::tests::issue_384_ak3_…`, von Hand in der installierten App | 02.12.2026 ok (Test, von Hand: Dialog von Claude Desktop öffnet sich) |
| #384/AK4 | *Hilfe → Mit KI verbinden …* bietet den Knopf immer an. | ☑ | **gilt** | [ui-ki.spec.js](../e2e/ui-ki.spec.js) `(#384)` AK4 | 02.12.2026 ok (Test) |
| #384/AK5 | Texte in i18n (de, en, fr, it), Hilfe nachgeführt. | ☑ | **gilt** | `make ui-texts`, [ui-ki.spec.js](../e2e/ui-ki.spec.js) AK5, `hilfe/*/60-referenz.md` | 02.12.2026 ok (Tests, Durchsicht) |
| #384/AK6 | e2e für Hinweis/kein Hinweis, Rust-Test für das Öffnen. | ☑ | **gilt** | wie AK2, AK3 | 02.12.2026 ok (Tests vorhanden und grün) |

### #385 KI-Durchsicht: Personas mit Prüfung der Abdeckung

[Issue #385](https://github.com/ingen63/VivaPlan/issues/385) · geschlossen · Umsetzung: 5aa2466

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #385/AK1 | Unter `tools/ki-durchsicht/personas/` liegen 12 Personas als `<id>.vplan` mit `<id>.md` (Lebenslage, was man erwartet). Alle Daten sind erfunden. | ☑ | **gilt** (p01–p12, nur «Person A/B») | `tools/test_ki_durchsicht.py` «issue_385_ak1_…» (2 Tests) | 03.12.2026 ok (Test grün) |
| #385/AK2 | `tools/ki-durchsicht/personas.py` erzeugt die Personas aus einer Tabelle (JSON) über `vivaplan set` auf Basis von `new.vplan`; ein erneuter Lauf ergibt dieselben Dateien. Nur Standardbibliothek. | ☑ | **gilt** (`personas.json`, bytegleich bei erneutem Lauf) | «issue_385_ak2_…» (4 Tests) | 03.12.2026 ok (Test grün) |
| #385/AK3 | Ein Test prüft die Abdeckung jeder Dimension aus #295/AK1 und mindestens 8 Kantone; fehlt eine, nennt der Test sie. | ☑ | **gilt** (20 Lebenslagen, 12 Kantone) | «issue_385_ak3_…» (4 Tests) | 03.12.2026 ok (Test grün) |
| #385/AK4 | Jede Persona besteht `vivaplan validate` ohne Fehler und `vivaplan run` läuft durch. | ☑ | **gilt** (Notverkauf p07 und aufgebrauchtes Vermögen p06 mit `run` geprüft) | «issue_385_ak4_…» | 03.12.2026 ok (Test grün, auch in `make test-quiet`) |
| #385/AK5 | Die Erweiterung auf 20–30 Personas ist als Tabelle vorbereitet: nur neue Zeilen, kein neuer Code. | ☑ | **gilt** (Format in `tools/ki-durchsicht/README.md`) | «issue_385_ak5_…» | 03.12.2026 ok (Test grün) |

### #386 KI-Durchsicht: Prüfanleitung, Ablaufskript und Zusammenfassung

[Issue #386](https://github.com/ingen63/VivaPlan/issues/386) · geschlossen · Umsetzung: 95d0626, 91496bf

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #386/AK1 | `tools/ki-durchsicht/pruefanleitung.md` legt fest, was geprüft wird, und verlangt je Befund Persona, Monat oder Kennzahl, beobachteten und erwarteten Wert mit Begründung und Einstufung; ohne konkreten Wert kein Befund; Abschnitt «Bekannte Fehlalarme». | ☑ | **gilt** (Bereiche der Anleitung = Bereiche des Schemas) | `tools/test_ki_durchsicht_lauf.py` «issue_386_ak1_…» (2 Tests) | 03.12.2026 ok (Test grün) |
| #386/AK2 | Der Bericht je Persona ist JSON nach einem festen Schema; ein Test prüft ein Beispiel gegen das Schema und weist einen Befund ohne Wert ab. | ☑ | **gilt** (`bericht.schema.json`, `beispiel-bericht.json`; `beobachtet` muss eine Zahl enthalten) | «issue_386_ak2_…» (4 Tests) | 03.12.2026 ok (Test grün) |
| #386/AK3 | `tools/ki-durchsicht/run.sh [<persona>…]` startet je Persona eine Session `claude -p`, ohne Angabe alle, mehrere parallel (einstellbar); Berichte nach `local/ki-durchsicht/<Datum>/<id>.json`, dazu Kosten und Dauer. | ☑ | **gilt** (`-j`, `--modell`, `--budget`, `--trocken`; Kosten und Dauer in `<id>.lauf.json`) | «issue_386_ak3_…» (4 Tests, Ersatz für `claude`; Schema ohne `$schema` an die CLI, 91496bf) | 03.12.2026 ok (Test grün, ohne KI) |
| #386/AK4 | Die Session erreicht nur `vivaplan mcp --read-only` mit einer Kopie der Personas als einzigem freigegebenen Ordner; Bash, Bearbeiten und Schreiben nicht erlaubt; ein Test prüft die erzeugte Konfiguration. | ☑ | **gilt** (`--tools ""`, `--disallowedTools`, `--strict-mcp-config`, nur `mcp__vivaplan`, `dontAsk`, Arbeitsordner ausserhalb des Projekts) | «issue_386_ak4_…» (2 Tests) | 03.12.2026 ok (Test grün; von Hand: kein `plan_save` mit `--read-only`) |
| #386/AK5 | `tools/ki-durchsicht/summary.sh <Ordner>` legt gleiche Befunde über Personas zusammen, ordnet nach Einstufung, leere Spalte «Entscheid», als `zusammenfassung.md`. | ☑ | **gilt** (gleich: Bereich und Schlüssel; schwerste Einstufung zählt) | «issue_386_ak5_…» | 03.12.2026 ok (Test grün) |
| #386/AK6 | Ein Probelauf mit einer Persona läuft durch und ergibt einen gültigen Bericht (Kosten im Issue festhalten). | ☑ | **gilt** (p01: gültiger Bericht ohne Befunde, USD 0.13, 29 s, Modell sonnet) | `tools/ki-durchsicht/run.sh p01`, `durchsicht.py check`, `summary.sh` | 03.12.2026 ok (Probelauf von Hand gegen die echte KI; erster Versuch scheiterte am Schema, behoben in 91496bf) |

### #387 KI-Durchsicht: erster Lauf, Folge-Tests und Doku

[Issue #387](https://github.com/ingen63/VivaPlan/issues/387) · geschlossen · Umsetzung: a680f8f, d3e5589; Fehler in #404, #405

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #387/AK1 | Ein Lauf über alle Personas ist durchgeführt; die Zusammenfassung liegt unter `local/ki-durchsicht/<Datum>/`. | ☑ | **gilt** (03.12.2026: 12 gültige Berichte, 25 Befunde) | `local/ki-durchsicht/2026-12-03/zusammenfassung.md` | 03.12.2026 ok (Lauf von Hand, Datei vorhanden) |
| #387/AK2 | Der Mensch hat jeden Befund entschieden; verworfene und als richtig erklärte Befunde stehen mit Begründung unter «Bekannte Fehlalarme». | ☑ | **gilt** (13 verworfen, 4 richtig, 8 als Issue) | `tools/test_ki_durchsicht_lauf.py` «issue_387_ak2_…» | 03.12.2026 ok (Entscheid im Gespräch, Test grün) |
| #387/AK3 | Zu jedem echten Fehler ein Issue (`bug`, `found: test`); Ergebnis des Laufs als Kommentar in #295. | ☑ | **gilt** (#404, #405; dazu #406, #407 zur Darstellung) | Issues, Kommentar in #295 | 03.12.2026 ok (Durchsicht) |
| #387/AK4 | Zu jedem bestätigten Fehler ein Regressionstest oder eine Invariante, im jeweiligen Issue. | ☑ | **gilt** | `issue_404_…` (2), `issue_405_…` (4) | 03.12.2026 ok (6 Tests grün) |
| #387/AK5 | `docs/TESTS.md` beschreibt Ablauf, Zeitpunkt und die gemessenen Kosten pro Lauf. | ☑ | **gilt** (1.03 USD für 12 Personas, Sonnet) | «issue_387_ak5_…» | 03.12.2026 ok (Test grün) |

### #388 Oberflächentest «Anzeige der Beispielplanung unverändert» (#209/AK3) schlägt fehl

[Issue #388](https://github.com/ingen63/VivaPlan/issues/388) · geschlossen · Umsetzung: d42b3b7

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #388/AK1 | Ursache benannt (Datum, veraltete Referenz oder Rechenänderung). | ☑ | **gilt** | Gegenprobe mit Rechenkern `46f8273` | 02.12.2026 ok (veraltete Referenz, nicht das Datum) |
| #388/AK2 | Der Test ist unabhängig vom heutigen Datum und läuft auf `main` grün. | ☑ | **gilt** | [ui-kurzfassung.spec.js](../e2e/ui-kurzfassung.spec.js) `(#209)` AK3 | 02.12.2026 ok (Test) |

### #389 Tests für Pflegeheimkosten im Restbedarf und für die Entnahme der Kennlinie

[Issue #389](https://github.com/ingen63/VivaPlan/issues/389) · geschlossen · Umsetzung: 71ce8fd

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #389/AK1 | Ein Test zeigt, dass Pflegeheimkosten erst ab dem Eintritt in `need_rest` zählen (Kennlinie über `fundedRatio`). | ☑ | **gilt** | [state_curves.rs](../crates/engine/tests/state_curves.rs) `issue_389_ak1_…` | 02.12.2026 ok (Test) |
| #389/AK2 | Ein Test zeigt die Entnahme der Kennlinie mit Wohnkosten und Pflegeheimkosten im selben Monat. | ☑ | **gilt** | [state_curves.rs](../crates/engine/tests/state_curves.rs) `issue_389_ak2_…` | 02.12.2026 ok (Test) |
| #389/AK3 | Beide Mutanten werden erkannt (`cargo mutants` gezielt auf die zwei Stellen). | ☑ | **gilt** | `cargo mutants` auf `care_at` und `month.rs:446` | 02.12.2026 ok (15 von 15 erkannt) |

### #390 Tote Links in docs/ABNAHME.md und Archiv nach Zerlegung von validate.rs und sim.rs

[Issue #390](https://github.com/ingen63/VivaPlan/issues/390) · geschlossen · Umsetzung: 9c57af3

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #390/AK1 | Die Links zeigen auf die neuen Dateien (`validate/…`, `sim/…`) mit passender Zeile oder ohne. | ☑ | **gilt** | Suche nach `validate.rs`/`sim.rs`, Zeilenangaben nachgesehen | 02.12.2026 ok (Durchsicht) |
| #390/AK2 | `make ui-unit` ist grün (Test `#48/AK7`). | ☑ | **gilt** | `e2e/unit/docs.test.js` `#48/AK7` | 02.12.2026 ok (45 Tests grün) |

### #391 Prüfschranken für Tests und Anforderungen, Entscheide als ADRs

[Issue #391](https://github.com/ingen63/VivaPlan/issues/391) · geschlossen · Umsetzung: a5bff22, c9cd993, 9ce28fa, e7e173e, 05d36b6

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #391/AK1 | Hook nach `git commit` blockiert entfernte Assertions/Testfälle, gelöschte Testdatei, neuen Skip-/Ignore-/Only-Marker, grössere Toleranz, ausser Zeile `Test: #Nr Begründung`. | ☑ | **gilt** | `tools/test_test_weakening.py` (`…_blocks`, `test_hook_is_registered`) | 02.12.2026 ok (Tests) |
| #391/AK2 | Geänderte Erwartung, verschobene Tests, `.skip(n)`, reiner Code lösen nichts aus; Tests in `make test-quiet`. | ☑ | **gilt** | `tools/test_test_weakening.py` (`…_passes`), `Makefile` `test-quiet` | 02.12.2026 ok (24 Tests grün) |
| #391/AK3 | Über die letzten 300 Commits nur echte Verletzungen. | ☑ | **gilt** | `test_weakening.py --commit` je Commit | 02.12.2026 ok (1 Fund: 44c9e91, neues `#[ignore]` ohne `Test:`, echter Fall) |
| #391/AK4 | `CLAUDE.md` und `rust-test-agent` nennen Regel und Zeile `Test:`. | ☑ | **gilt** | Durchsicht | 02.12.2026 ok (Durchsicht) |
| #391/AK5 | Checkliste mit Prüffragen, alle 19 `found: usage`-Fehler zugeordnet. | ☑ | **gilt** | [CHECKLISTE-ANFORDERUNGEN.md](CHECKLISTE-ANFORDERUNGEN.md), Abgleich mit `gh issue list` | 02.12.2026 ok (19 von 19) |
| #391/AK6 | Agent `requirements-engineer` nur lesend, höchstens drei Kriterien; `issue-anlegen` ruft ihn auf, Zeile bei `found: usage`. | ☑ | **gilt** | Durchsicht Agent und Skill | 02.12.2026 ok (Durchsicht) |
| #391/AK7 | Rückwärtsprüfung an fünf alten Issues dokumentiert. | ☑ | **gilt** | Analyse in Djangolizer, Abschnitt 3.2c | 02.12.2026 ok (Durchsicht) |
| #391/AK8 | `docs/adr/` mit Quelle, Status «Vorgeschlagen», Prüfung; fehlende Begründungen als Lücke. | ☑ | **gilt** | [docs/adr/](adr/README.md) | 02.12.2026 ok (11 ADRs, Lücken in 0001 und 0003 markiert) |
| #391/AK9 | Freigabe der Checkliste und der ADRs durch den Menschen. | ☑ | **gilt** | Freigabe durch den Menschen | 02.12.2026 ok (freigegeben, Status «Angenommen») |

### #392 Gemeinsame Hilfsfunktionen für die Tests des Rechenkerns

[Issue #392](https://github.com/ingen63/VivaPlan/issues/392) · geschlossen · Umsetzung: 0bdc614

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #392/AK1 | Modul `crates/engine/tests/common/mod.rs` mit Rechnung bei festen Renditen und Vergleich mit Toleranz (absolut, relativ, Text bei Fehler). | ☑ | **gilt** | `common::issue_392_ak1_tolerances`, Durchsicht `common/mod.rs` | 02.12.2026 ok (Test grün) |
| #392/AK2 | Keine Testdatei definiert eine eigene `run`- oder `close`-Funktion; ein Test meldet neue Kopien. | ☑ | **gilt** | `common::issue_392_ak2_no_copies_of_run_or_close`, `…_search_for_copies` | 02.12.2026 ok (Tests grün) |
| #392/AK3 | Jede Toleranz so streng wie vorher; Abweichungen mit Grund. | ☑ | **gilt** | `const TOL` mit Doku-Kommentar je Datei, `test_weakening.py --commit 0bdc614` | 02.12.2026 ok (Durchsicht, Hook ohne Fund; `tax_indexed`, `ods_reference` jetzt strenger) |
| #392/AK4 | Alle Tests grün, Golden-Dateien unverändert, Meldungen englisch. | ☑ | **gilt** | `make test-quiet`, `golden::*`, `make english` | 02.12.2026 ok (1590 Tests grün, keine Golden-Änderung) |

### #393 Eingaben je Person an einer Stelle: Prüfung und Simulation ohne doppelte Zweige

[Issue #393](https://github.com/ingen63/VivaPlan/issues/393) · geschlossen · Umsetzung: 265c967

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #393/AK1 | Zugriffsfunktion auf `Plan` liefert Einkommen, PK und AHV der Person `i`; die fünf Stellen in `validate/pension.rs`, `validate/pillar3a.rs`, `sim/compile.rs` verwenden sie. | ☑ | **gilt** (`Plan::person_inputs`, ab Index 1 der Partner wie `person_milestones`) | `person_inputs::issue_393_ak1_person_inputs_per_person`, Suche nach `if i == 0` in `validate/`, `sim/` ohne Fund | 02.12.2026 ok (Test grün, Durchsicht) |
| #393/AK2 | `validate/pension.rs` `check` und `check_partner` sind eine Funktion je Person; Meldungsschlüssel und Präfix sind Parameter. | ☑ | **gilt** (`check_person` mit `PersonKeys`) | `person_inputs::issue_393_ak2_pension_check_per_person_with_prefix`, `validate_characterization::issue_317_ak1_…` | 02.12.2026 ok (Tests grün) |
| #393/AK3 | Tranchen-Suffix (`sim/property.rs`) und Prüfung der Einmalabzüge (`validate/taxes.rs`) je in einer Hilfsfunktion. | ☑ | **gilt** (`TrancheMonth::tranche_name`, `check_one_off`) | `person_inputs::issue_393_ak3_one_off_deductions_income_and_wealth`, `…_ak3_tranche_name_only_with_several_tranches` | 02.12.2026 ok (Tests grün) |
| #393/AK4 | Meldungen der Prüfung unverändert (Charakterisierungstest #317/AK1 grün), Golden-Dateien unverändert. | ☑ | **gilt** | `validate_characterization::issue_317_ak1_…`, `golden::*`, `make test-quiet` | 02.12.2026 ok (1594 Tests grün, keine Golden-Änderung) |

### #394 Simulation: `compile.rs` teilen, Zustand des Laufs an einem Ort, klare Namen

[Issue #394](https://github.com/ingen63/VivaPlan/issues/394) · geschlossen · Umsetzung: 18caa5a

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #394/AK1 | `sim/compile.rs` unter rund 500 Zeilen Code; das Kompilieren der Liegenschaften (`compile_property`, `schedule`, `account_of`) steht in einer eigenen Datei. | ☑ | **gilt** (`sim/compile_property.rs`, dazu `compile_properties` mit der Begrenzung aus #373; `compile.rs` 470 Zeilen Code) | Durchsicht, `sim::tests` (`schedule`) | 02.12.2026 ok (Durchsicht, Tests grün) |
| #394/AK2 | `Run`, `PersonState` und `PropState` stehen in `sim/run.rs` bei ihren Methoden. | ☑ | **gilt** | Durchsicht (Suche in `sim/mod.rs` ohne Fund) | 02.12.2026 ok (Durchsicht) |
| #394/AK3 | Hilfsstrukturen nur zum Durchreichen (`Parts`) und Tupel statt Typen (`Confirmed`, `search`, `cash_flow_plan`) sind durch benannte Strukturen oder direkte Übergabe ersetzt. | ☑ | **gilt** (`Parts` entfällt; `Confirmed`, `Found`, `SearchResult`, `CashFlowPlan`) | `issue_216_*`, `qa_matrix::monthly_cash_flow_identity_with_returns_and_taxes` | 02.12.2026 ok (Tests grün, Durchsicht) |
| #394/AK4 | Namen nach Inhalt: `pillar3a_end` statt `ahv`/`ahv_of`; `blank_rest` nennt, was es prüft; überflüssige Begrenzung `t.account.min(len-1)` in `sim/property.rs` entfernt. | ☑ | **gilt** (`blank_wealth_properties_returns_and_withdrawal`; Begrenzung in `compile_properties` und `purchase_schedule`) | `issue_269_ak1_*`, `issue_373_*`, Suche ohne Fund | 02.12.2026 ok (Tests grün, Durchsicht) |
| #394/AK5 | `.cargo/mutants.toml` nennt `sim/` statt `sim.rs`; Golden-Dateien unverändert. | ☑ | **gilt** (dazu feste Zeile in `after_sales` 1351 → 158) | `golden::*`, `cargo mutants --list`, `make reference-run` (Fingerabdruck `1c08c7ccfc2ce5e6` gleich) | 02.12.2026 ok (1594 Tests grün, keine Golden-Änderung) |

### #395 Oberfläche: Aktionen, Grundbausteine und Formatierung vereinheitlichen

[Issue #395](https://github.com/ingen63/VivaPlan/issues/395) · geschlossen · Umsetzung: bab1e56

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #395/AK1 | Alle Skripte melden ihre Aktionen gleich an (`Object.assign(ACTIONS, …)`, `ACTIONS` im ersten Skript angelegt); `OPT_ACTIONS` entfällt. | ☑ | **gilt** (`ACTIONS` in `app.js`) | `e2e/unit/ui-scripts.test.js` «#395/AK1» | 02.12.2026 ok (Test grün) |
| #395/AK2 | `Pref` und `Theme` stehen in einem Grundskript, das vor allen Nutzern geladen wird; `pctTxt` steht in `util.js`. | ☑ | **gilt** (`app.js`) | «#395/AK2» | 02.12.2026 ok (Test grün) |
| #395/AK3 | Zahlen nur über die Hilfsfunktionen in `util.js` (kein eigenes `toLocaleString("de-CH", …)` ausserhalb); ein Test meldet neue Stellen. | ☑ | **gilt** (`fmtNum`, `pctTxt`, `fmtDateTime`) | «#395/AK3» (zwei Tests) | 02.12.2026 ok (Tests grün) |
| #395/AK4 | Das Dialogmuster steht in einer Hilfsfunktion; die Registerkarte der Ergebnisse wird nur über eine Funktion gesetzt. | ☑ | **gilt** (`dialogClosed`, `setResultTab`) | «#395/AK4» | 02.12.2026 ok (Test grün) |
| #395/AK5 | Aufgeräumt: Kommentare, `const tax` entfernt, Abschnitte in `editor-optimize.js` zusammengeführt, `editor-deductions.js` heisst nach seinem Inhalt. | ☑ | **gilt** (`editor-deductions-realestate-scenarios.js`) | «#395/AK5», Durchsicht | 02.12.2026 ok (Test grün, Durchsicht) |
| #395/AK6 | Alle e2e-Tests grün, `make ui-texts` und Rauchtest grün. | ☑ | **gilt** | e2e (517), `make ui-texts`, `make ui-unit`, `tools/ui-smoke.sh` | 02.12.2026 ok (alle grün; Tauri-App von Hand nicht geprüft) |

### #396 Rechenlogik aus der Oberfläche in den Rechenkern

[Issue #396](https://github.com/ingen63/VivaPlan/issues/396) · geschlossen · Umsetzung: 06a0a5b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #396/AK1 | Tilgungsplan der Hypothek (`trancheSchedule` in `app.js`) und Zins pro Monat (`render.js`) kommen vom Rechenkern (bestehender oder neuer Befehl); die Oberfläche zeigt nur an. | ☑ | **gilt** (Vorschau `mortgages`, `sim::mortgage_views`) | `schedule_view/tests.rs` «issue_396_ak1_…», `api/tests.rs` «issue_396_preview_…», `e2e/unit/ui-scripts.test.js` «#396/AK1, AK3» | 02.12.2026 ok (Tests grün; Gegenprobe alte Oberfläche gegen Rechenkern in 5 Varianten gleich) |
| #396/AK2 | Die Interpolation von Verläufen (`pointsAt`, `seriesAt` in `app.js`) kommt vom Rechenkern oder ist als reine Darstellungshilfe begründet. | ☑ | **gilt** (Darstellungshilfe `seriesValueAt` in `util.js`, gemeinsame Fälle mit `resolve::Curve`; Wohnanteil aus der Vorschau) | [series_parity.rs](../crates/engine/tests/series_parity.rs), `e2e/unit/series-parity.test.js` «#396/AK2», «issue_396_preview_…» | 02.12.2026 ok (Tests grün; Wohnanteil alt/neu gleich) |
| #396/AK3 | Standardwerte (`settings.js`) und Perzentile/Schwelle der Optimierung (`editor-optimize.js`) kommen vom Rechenkern wie `gain_templates`; keine Kopie in der Oberfläche. | ☑ | **gilt** (Befehl `defaults`) | `api/tests.rs` «issue_396_ak3_defaults», «#396/AK1, AK3» | 02.12.2026 ok (Tests grün) |
| #396/AK4 | Anzeige unverändert (e2e-Referenz #209 grün), neue Befehle im Vertragstest (`ipc-commands.json`, #142). | ☑ | **gilt** | e2e (517), App-Vertragstest, `make test-quiet`, `tools/ui-smoke.sh` | 02.12.2026 ok (alle grün; Tauri-App von Hand nicht geprüft) |

### #397 Grosse Dateien der Kommandozeile und der App aufteilen

[Issue #397](https://github.com/ingen63/VivaPlan/issues/397) · geschlossen · Umsetzung: 7294337

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #397/AK1 | `crates/cli/src/main.rs` ist in Befehlsmodule geteilt; die viermal kopierte Folge «Projektdatei aus den Argumenten, Datenordner, laden» steht in einer Funktion. | ☑ | **gilt** (`cmd/`, `args.rs`, `data::project`) | `crates/cli/tests/layout.rs` «issue_397_ak1_…» | 02.12.2026 ok (Test grün) |
| #397/AK2 | `crates/cli/src/mcp/tools.rs` ist in Plan- und Ergebnis-Werkzeuge geteilt; `mcp/edit.rs` und `mcp/mod.rs` unter rund 500 Zeilen Code. | ☑ | **gilt** (`tools/plan.rs`, `tools/result.rs`, `edit/save.rs`, `options.rs`, `fit.rs`) | `layout.rs` «issue_397_ak2_…», `mcp.rs` (Werkzeugliste unverändert) | 02.12.2026 ok (Tests grün) |
| #397/AK3 | `crates/app/src/main.rs` unter rund 500 Zeilen Code (Befehle nach Bereich in Module). | ☑ | **gilt** (277 Zeilen Code; `compute`, `files`, `plans`, `menu`, `settings`, `info`) | `layout.rs` «issue_397_ak3_…», App-Vertragstest #142 | 02.12.2026 ok (Tests grün; App nicht von Hand gestartet) |
| #397/AK4 | Für `model.rs`, `describe.rs`, `optimize.rs`, `message.rs`, `experiment.rs`, `api.rs` je ein Entscheid: teilen (eigenes Issue) oder Ausnahme mit Grund in `docs/ENTWICKLUNG.md`. | ☑ | **gilt** (teilen: #398–#402; Ausnahme `api.rs` in `docs/ENTWICKLUNG.md`) | Sichtprüfung `docs/ENTWICKLUNG.md`, Issues #398–#402 | 02.12.2026 ok (Entscheid des Menschen: Vorschlag angenommen) |
| #397/AK5 | Jede verbleibende `#[allow(clippy::too_many_lines)]`/`cognitive_complexity` nennt im `reason` den inhaltlichen Grund oder die Funktion ist geteilt. | ☑ | **gilt** (`cmd_run` geteilt, übrige mit Grund) | `layout.rs` «issue_397_ak5_…» | 02.12.2026 ok (Test grün) |
| #397/AK6 | Alle Tests grün, `make clippy` ohne Warnungen. | ☑ | **gilt** | `make test-quiet` (1602 + 4), `make clippy`, `cargo fmt --check` | 02.12.2026 ok (alle grün; e2e nicht gelaufen, Oberfläche unverändert) |

### #398 Datenmodell model.rs nach Bereichen teilen

[Issue #398](https://github.com/ingen63/VivaPlan/issues/398) · geschlossen · Umsetzung: 0f10a37

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #398/AK1 | `model.rs` ist in Module unter `model/` geteilt; jede Datei hat höchstens rund 500 Zeilen Code (ohne Tests). | ☑ | **gilt** (`model.rs` 303, `household.rs` 203, `wealth.rs` 195, `withdrawal.rs` 135, `taxes.rs` 228, `real_estate.rs` 203, `pillar3a.rs` 120 Zeilen Code) | `model/tests.rs` «issue_398_ak1_…» | 02.12.2026 ok (Test grün) |
| #398/AK2 | Alle Pfade `engine::model::…` gelten unverändert (`pub use`); Schema (`plan_schema`) und Projektdateien sind gleich. | ☑ | **gilt** (Fingerabdruck von `schema_json()` und der geschriebenen `example.vplan`/`new.vplan` vorher/nachher gleich; Lesen und Schreiben bytegleich; App, CLI und Fuzz bauen unverändert) | `model/tests.rs` «issue_398_ak2_…» | 02.12.2026 ok (Test grün) |
| #398/AK3 | Alle Tests grün (`make test-quiet`), `make clippy` ohne Warnungen, Golden-Dateien unverändert. | ☑ | **gilt** | `make test-quiet` (1619 + 4), `make clippy`, `cargo fmt --check` | 02.12.2026 ok (alle grün; e2e nicht gelaufen, Oberfläche unverändert) |

### #399 describe.rs je Abschnitt in Module teilen

[Issue #399](https://github.com/ingen63/VivaPlan/issues/399) · geschlossen · Umsetzung: d47abd5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #399/AK1 | `describe.rs` ist je Abschnitt in Module unter `describe/` geteilt; jede Datei hat höchstens rund 500 Zeilen Code (ohne Tests). | ☑ | **gilt** (`describe.rs` 27, `answer.rs` 234, `units.rs` 483, `schema.rs` 236, `sections.rs` 162, `examples.rs` 110 Zeilen Code) | `describe/tests.rs` «issue_399_ak1_…» | 02.12.2026 ok (Test grün) |
| #399/AK2 | Die Antwort von `describe` (alle Abschnitte) ist unverändert; ein bestehender oder neuer Test vergleicht sie. | ☑ | **gilt** (Ausgabe vorher/nachher bytegleich, ohne gemessene `performance`) | Vergleich mit `cmp`, `describe/tests.rs` «issue_399_ak2_…», `tests/describe.rs` | 02.12.2026 ok (Vergleich und Tests) |
| #399/AK3 | Alle Tests grün (`make test-quiet`), `make clippy` ohne Warnungen, Golden-Dateien unverändert. | ☑ | **gilt** | `make test-quiet` (1613 + 4), `make clippy`, `cargo fmt --check` | 02.12.2026 ok (alle grün; e2e nicht gelaufen, Oberfläche unverändert) |

### #400 optimize.rs je Abschnitt in Module teilen

[Issue #400](https://github.com/ingen63/VivaPlan/issues/400) · geschlossen · Umsetzung: ad5ddba

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #400/AK1 | `optimize.rs` ist je Abschnitt in Module unter `optimize/` geteilt; jede Datei hat höchstens rund 500 Zeilen Code (ohne Tests). | ☑ | **gilt** (`optimize.rs` 384, `adjust.rs` 168, `metrics.rs` 71, `search.rs` 190, `request.rs` 394 Zeilen Code) | `optimize/tests.rs` «issue_400_ak1_…» | 02.12.2026 ok (Test grün) |
| #400/AK2 | Ergebnisse der Optimierung sind unverändert (bestehende Tests der Optimierung grün, Referenzrechnung `make reference-run` höchstens 5 % langsamer). | ☑ | **gilt** (Fingerabdruck der Berichte von `run_request` vorher/nachher gleich; Referenzrechnung Median 1.90 s → 1.95 s, +2.6 %, Ergebnis `1c08c7ccfc2ce5e6` gleich) | `optimize/tests.rs` «issue_400_ak2_…», Tests in `optimize::`, `make reference-run` | 02.12.2026 ok (Tests und Messung; die Referenzrechnung misst `vivaplan run`, nicht die Optimierung) |
| #400/AK3 | Alle Tests grün (`make test-quiet`), `make clippy` ohne Warnungen, Golden-Dateien unverändert. | ☑ | **gilt** | `make test-quiet` (1617 + 4), `make clippy`, `cargo fmt --check` | 02.12.2026 ok (alle grün; e2e nicht gelaufen, Oberfläche unverändert) |

### #401 experiment.rs je Abschnitt in Module teilen

[Issue #401](https://github.com/ingen63/VivaPlan/issues/401) · geschlossen · Umsetzung: e6792a5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #401/AK1 | `experiment.rs` ist je Abschnitt in Module unter `experiment/` geteilt; jede Datei hat höchstens rund 500 Zeilen Code (ohne Tests). | ☑ | **gilt** (`experiment.rs` 236, `format.rs` 153, `result.rs` 93, `check.rs` 314, `space.rs` 124, `evaluate.rs` 493 Zeilen Code) | `experiment/tests.rs` «issue_401_ak1_…» | 02.12.2026 ok (Test grün) |
| #401/AK2 | Format und Prüfung der Experimente (`evaluate`) sind unverändert, einschliesslich der Fehlermeldungen. | ☑ | **gilt** (Antwort von `evaluate` für 7 ungültige Experimente und `experiment::schema()` vorher/nachher bytegleich) | Vergleich mit `cmp`, `experiment/tests.rs` «issue_401_ak2_…», `tests/experiment.rs` | 02.12.2026 ok (Vergleich und Tests) |
| #401/AK3 | Alle Tests grün (`make test-quiet`), `make clippy` ohne Warnungen, Golden-Dateien unverändert. | ☑ | **gilt** | `make test-quiet` (1615 + 4), `make clippy`, `cargo fmt --check` | 02.12.2026 ok (alle grün; e2e nicht gelaufen, Oberfläche unverändert) |

### #402 Tabelle der Meldungen aus message.rs auslagern

[Issue #402](https://github.com/ingen63/VivaPlan/issues/402) · geprüft, Abhaken und Schliessen durch die Leitung · Umsetzung: 6c8ed35

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #402/AK1 | Die Tabelle der Meldungen steht in `message/table.rs`; `message.rs` hat höchstens rund 500 Zeilen Code (ohne Tests). | ☐ | **gilt** (`message.rs` 344 Zeilen Code; `table.rs` 571, reine Datentabelle) | `message/tests.rs` «issue_402_ak1_…» | 02.12.2026 ok (Test grün) |
| #402/AK2 | Codes und Texte aller Meldungen sind unverändert. | ☐ | **gilt** (verschobener Block bitgleich) | Vergleich mit `cmp`, Tests «issue_171_…» | 02.12.2026 ok (Vergleich und Tests) |
| #402/AK3 | Alle Tests grün (`make test-quiet`), `make clippy` ohne Warnungen, Golden-Dateien unverändert. | ☐ | **gilt** | `make test-quiet` (1611 + 4), `make clippy`, `cargo fmt --check` | 02.12.2026 ok (alle grün; e2e nicht gelaufen, Oberfläche unverändert) |

### #403 Bau im Hintergrund nach dem Commit bricht ohne Terminal ab (nohup)

[Issue #403](https://github.com/ingen63/VivaPlan/issues/403) · geschlossen · Umsetzung: 4d8162d, dfcca3d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #403/AK1 | Ein Commit, der `crates/app/` oder `crates/engine/` ändert, startet den Bau auch ohne Terminal; `target/build-install.log` enthält «… Commit <hash> installiert in /Applications/VivaPlan.app.» und keine Meldung von `nohup`. | ☑ | **gilt** (Helfer `tools/git-hooks/background.sh`, `run_detached` statt `nohup`; echter Start ohne Terminal: «Commit a423ca3 installiert in /Applications/VivaPlan.app.», keine nohup-Meldung) | `tools/test_git_hooks.py` «test_issue_403_ak1_ak2_ak4_…» | 02.12.2026 ok (Test grün, echter Bau ohne Terminal installiert) |
| #403/AK2 | Der Commit wartet nicht auf den Bau (Hook endet in unter 2 Sekunden). | ☑ | **gilt** (Start 0,02 s) | `tools/test_git_hooks.py` «test_issue_403_ak1_ak2_ak4_…» | 02.12.2026 ok (Test grün) |
| #403/AK3 | `tools/git-hooks/pre-push` startet `fetch-report.sh` auf dieselbe Art; dessen Protokoll enthält keine Meldung von `nohup`. | ☑ | **gilt** (gleicher Helfer; echter Abruf nach Push nicht geprüft) | `tools/test_git_hooks.py` «test_issue_403_ak3_ak4_…» | 02.12.2026 ok (Test grün, Attrappe) |
| #403/AK4 | Ein Test oder Prüfskript in `tools/` startet den Hook ohne Terminal (Attrappe) und prüft, dass der Hintergrundprozess läuft. | ☑ | **gilt** (Gegenprobe mit `nohup`: beide Tests scheitern) | `tools/test_git_hooks.py`, `Makefile` `test-quiet` | 02.12.2026 ok (2 Tests grün) |
| #403/AK5 | `docs/ENTWICKLUNG.md` (Abschnitt Git-Hooks) nennt die Art des Hintergrundstarts. | ☑ | **gilt** | – (Doku) | 02.12.2026 ok (gelesen) |

### #404 Warnung «Erwerbseinkommen nach der PK-Auszahlung» bei Person ohne Pensionskasse

[Issue #404](https://github.com/ingen63/VivaPlan/issues/404) · geschlossen · Umsetzung: 82c28c2

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #404/AK1 | `validate` liefert für eine Person mit `noPensionFund: true` weder `income_after_pk` noch `income_after_pk_indexed`, mit und ohne Teuerung des Einkommens; allein und im Paar. | ☑ | **gilt** (Gegenprobe ohne Fix: Test scheitert) | [no_pension_fund.rs](../crates/engine/tests/no_pension_fund.rs) `issue_404_ak1_…` | 03.12.2026 ok (Test grün) |
| #404/AK2 | Person mit PK und Erwerbseinkommen über die PK-Auszahlung hinaus erhält die Warnung wie bisher (Text und Betrag); im Paar genau einmal für die Person mit PK, mit `noPensionFund: false` auch für die andere. | ☑ | **gilt** | [no_pension_fund.rs](../crates/engine/tests/no_pension_fund.rs) `issue_404_ak2_…` | 03.12.2026 ok (Test grün) |
| #404/AK3 | Je Kriterium ein Regressionstest mit erfundenen Zahlen; Golden-Dateien unverändert. | ☑ | **gilt** | `issue_404_ak1_…`, `issue_404_ak2_…`; `make test-quiet` | 03.12.2026 ok (1621 Tests grün, Golden unverändert) |

### #405 KI-Server: gleiche Bezeichnungen von Einmalbeträgen im Ereignisprotokoll anders ersetzt als in der Planung

[Issue #405](https://github.com/ingen63/VivaPlan/issues/405) · geschlossen · Umsetzung: d11989a, a9ff85c · Annahme im Issue: zusätzliches Feld `entry` statt Name im `text`

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #405/AK1 | `result_get` (Ereignisliste) und `evaluate` nennen den Einmalbetrag `flows.extras[k]` «Expense k+1» wie `plan_get`, auch wenn mehrere Einträge dieselbe Bezeichnung haben (Test mit drei Beträgen «Ausbildung Kinder»). | ☑ | **gilt** (Rechenkern rechnet mit der neutralen Planung; evaluate: `entry` der Einstellung; Gegenprobe ohne Fix: Test scheitert) | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_405_ak1_…` | 03.12.2026 ok (Test grün) |
| #405/AK2 | Dasselbe in `plan_set`/`plan_apply` (`changes[].text`) und in den Prüfmeldungen: Ändert die KI `flows.extras[1].amount` bei zwei Beträgen «Reise», nennt die Antwort «Expense 2». | ☑ | **gilt** (`changes[].entry` «Expense 2», auch `plan_undo`; Prüfmeldung mit «Expense 2») | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_405_ak2_…` | 03.12.2026 ok (Test grün) |
| #405/AK3 | Gleiche Bezeichnung über Listen hinweg (Einmalbetrag, Meilenstein und Immobilie je «Haus») ergibt je den neutralen Namen der eigenen Liste. | ☑ | **gilt** (Expense 1, Milestone 4, Property 1) | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_405_ak3_…` | 03.12.2026 ok (Test grün) |
| #405/AK4 | Kein echter Name in einer Antwort: Plan mit drei Einmalbeträgen «Ausbildung Kinder» und Person «Anna Muster»; weder «Ausbildung Kinder» noch «Anna» oder «Muster» erscheinen in `plan_get`, `evaluate`, `result_get`, `plan_validate`. Bestehende Datenschutz-Tests grün. | ☑ | **gilt** | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_405_ak4_…`; `make test-quiet` | 03.12.2026 ok (1625 Tests grün) |
| #405/AK5 | Je Kriterium ein Regressionstest (`issue_<Nr>_akN_…`). | ☑ | **gilt** | `issue_405_ak1_…` bis `issue_405_ak4_…` | 03.12.2026 ok (4 Tests) |

### #406 Nach dem Aufbrauchen ungedeckten Fehlbetrag statt negatives Vermögen zeigen

[Issue #406](https://github.com/ingen63/VivaPlan/issues/406) · geschlossen · Umsetzung: 848720b · Annahme im Issue: Fehlbetrag je Jahr aus dem liquiden Vermögen, beim Endvermögen (auch je Perzentil) −Endvermögen; Rest in #408

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #406/AK1 | «Aufgebraucht» heisst liquides Vermögen unter null; ab dann weist das Ergebnis je Jahr den kumulierten ungedeckten Fehlbetrag als positiven Betrag aus (nominal und real), 0 solange nichts fehlt. Beispiel 100 000, Bedarf 150 000/Jahr, 0 %: 50 000, dann 200 000. | ☑ | **gilt** (Feld `shortfall` der Jahreswerte) | [shortfall.rs](../crates/engine/tests/shortfall.rs) `issue_406_ak1_…` | 03.12.2026 ok (Test grün) |
| #406/AK2 | Oberfläche (Kennzahlen, Jahreswerte, CSV, Grafik) bezeichnet den Wert als «ungedeckter Fehlbetrag»; das Endvermögen zeigt dann den Fehlbetrag mit dieser Bezeichnung. | ☑ | **gilt** (Szenarien, Vergleich, Läufe-Liste, Optimierung in #408) | [ui-fehlbetrag.spec.js](../e2e/ui-fehlbetrag.spec.js) AK2 | 03.12.2026 ok (3 Tests grün) |
| #406/AK3 | KI-Server (`simulation_run`, `result_get`, `evaluate`) und `describe` nennen den Fehlbetrag mit demselben Begriff; Perzentile bleiben nach dem Vermögen geordnet. | ☑ | **gilt** («uncovered shortfall», `shortfallNominal`/`shortfallReal`) | [shortfall.rs](../crates/engine/tests/shortfall.rs), [mcp/tests.rs](../crates/cli/src/mcp/tests.rs), [shortfall/tests.rs](../crates/cli/src/mcp/shortfall/tests.rs) `issue_406_ak3_…` | 03.12.2026 ok (Tests grün) |
| #406/AK4 | Steuern, Entnahmen, Erfolgsquote und Golden-Dateien bleiben unverändert (nur Darstellung und neue Felder). | ☑ | **gilt** | `golden::…`; `make test-quiet` | 03.12.2026 ok (1634 Tests grün) |
| #406/AK5 | Tests je Kriterium (Rechenkern, KI-Server, `e2e/`); Texte in de/en/fr/it, Hilfe und `docs/BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** | `issue_406_…`, e2e AK2; i18n-Prüfung 0 Befunde | 03.12.2026 ok |

### #407 Verkaufsereignisse nennen ihren Auslöser

[Issue #407](https://github.com/ingen63/VivaPlan/issues/407) · geschlossen · Umsetzung: 49359f0 · Ursache p08 im Issue: Verkauf beim Eintritt ins Pflegeheim («Wohneigentum beim Eintritt verkaufen»), nur «Immobilien nie verkaufen» verhindert ihn

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #407/AK1 | Jedes Verkaufsereignis ausser dem geplanten nennt seinen Auslöser mit Werten: Notreserve (Monate, vorhandene Monate), Tragbarkeit bei der Erneuerung, Grund des Verkaufs trotz «Verkauf: nie» (Ursache im Issue). | ☑ | **gilt** (`reason_emergency_reserve`, `reason_renewal_wealth`, `reason_renewal_reserve`, `reason_pots_insufficient`, `reason_care_home_sale`) | [sale_trigger.rs](../crates/engine/tests/sale_trigger.rs) `issue_407_ak1_…` | 03.12.2026 ok (5 Tests grün, Personas p07/p08) |
| #407/AK2 | Derselbe Auslöser in der Oberfläche (Ereignisse) und in der Antwort des KI-Servers. | ☑ | **gilt** (Ereignistext und `propertyEvents[].reason`) | [ui-ergebnisse.spec.js](../e2e/ui-ergebnisse.spec.js) AK2, [mcp/tests.rs](../crates/cli/src/mcp/tests.rs) `issue_407_ak2_…` | 03.12.2026 ok (Tests grün) |
| #407/AK3 | Je Auslöser ein Test im Rechenkern; Texte de/en/fr/it, Hilfe nachgeführt; Golden-Dateien höchstens im Text der Ereignisse (mit `Golden:`-Zeile). | ☑ | **gilt** (nur `10-notverkauf.json`, Zahlen unverändert) | `issue_407_…`; i18n-Prüfung 0 Befunde; `make test-quiet` | 03.12.2026 ok (1640 Tests grün) |

### #408 Ungedeckter Fehlbetrag auch in Szenarien, Vergleich, Läufe-Liste und Optimierung

[Issue #408](https://github.com/ingen63/VivaPlan/issues/408) · geschlossen · Umsetzung: e661154

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #408/AK1 | Szenarien: Tabelle, Tooltips der Szenariengrafiken und Heatmaps zeigen bei Wert < 0 den Fehlbetrag mit positivem Betrag. | ☑ | **gilt** | `e2e/ui-fehlbetrag.spec.js` «AK1 AK5: …» | 03.12.2026 ok (e2e grün) |
| #408/AK2 | Vergleich (Kennzahlen, Zusammenfassungszelle), Liste der Läufe und Run-Picker ebenso. | ☑ | **gilt** | «AK2 AK5 AK6: …» | 03.12.2026 ok (e2e grün) |
| #408/AK3 | Optimierungsergebnisse (Spalten Endvermögen je Perzentil) ebenso. | ☑ | **gilt** | «AK3: …» | 03.12.2026 ok (e2e grün) |
| #408/AK4 | Tooltips von Bandbreite und Verteilung nennen negative Werte als «Ungedeckter Fehlbetrag». | ☑ | **gilt** | «AK4: …» | 03.12.2026 ok (e2e grün) |
| #408/AK5 | Rechnung, Sortierung und Auswahl bleiben vorzeichenrichtig; Golden-Dateien unverändert. | ☑ | **gilt** (nur Formatierung geändert) | «AK1 AK5», «AK2 AK5 AK6» | 03.12.2026 ok (e2e grün, Durchsicht) |
| #408/AK6 | Bezugsgrösse Endvermögen, nominal und real gleich; 0 ist kein Fehlbetrag; ältere Ergebnisse nur anders angezeigt. | ☑ | **gilt** | «AK3», `ui-vergleich.spec.js` #128 | 03.12.2026 ok (e2e grün) |
| #408/AK7 | Tests je Kriterium in `e2e/`; Texte de/en/fr/it, Hilfe und `docs/BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** | ganze e2e-Suite (532 grün), `check_i18n.py`, `check_ui_texts.py` | 03.12.2026 ok |

### #409 Warnung bei Beiträgen an die Pensionskasse nach deren Bezug

[Issue #409](https://github.com/ingen63/VivaPlan/issues/409) · geschlossen · Umsetzung: 62fbe76

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #409/AK1 | Beitrag ab dem Bezugsmonat über 0.005 → Warnung im Abschnitt Vorsorge mit Bezugsmonat und erstem Betrag; mit Teuerung eigene Meldung. | ☑ | **gilt** | «issue_409_ak1_…» (3 Tests) | 03.12.2026 ok (Test grün) |
| #409/AK2 | Bezugsmonat zählt dazu; Beitrag bis Vormonat oder Bezug nach Simulationsende → keine Warnung. | ☑ | **gilt** | «issue_409_ak2_…» | 03.12.2026 ok (Test grün) |
| #409/AK3 | Zwei Personen: Prüfung je Person, Meldung mit Namen. | ☑ | **gilt** | «issue_409_ak3_…» | 03.12.2026 ok (Test grün) |
| #409/AK4 | Beiträge und Erwerbseinkommen nach dem Bezug → beide Warnungen getrennt. | ☑ | **gilt** | «issue_409_ak4_…» | 03.12.2026 ok (Test grün) |
| #409/AK5 | Ohne Pensionskasse (grosse Säule 3a) keine Warnung. | ☑ | **gilt** | «issue_409_ak5_…» | 03.12.2026 ok (Test grün) |
| #409/AK6 | Rechnung unverändert, Golden-Dateien gleich; Vergleichstest mit und ohne Beitrag nach dem Bezug. | ☑ | **gilt** | «issue_409_ak6_…» | 03.12.2026 ok (Test grün, keine Golden-Änderung) |
| #409/AK7 | Warnung auch bei `vivaplan validate` und `plan_validate`, in den Worten der App. | ☑ | **gilt** | «issue_409_ak7_…» (2 Tests) | 03.12.2026 ok (Test grün) |
| #409/AK8 | Meldungskatalog, i18n de/en/fr/it, Hilfe @f-pk und `docs/BESCHREIBUNG.md`. | ☑ | **gilt** | Durchsicht | 03.12.2026 ok (Durchsicht) |

### #410 Stufen der Treppe gehen beim Umschalten über «Faktor» verloren

[Issue #410](https://github.com/ingen63/VivaPlan/issues/410) · geschlossen · Umsetzung: 934f626

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #410/AK1 | Treppe 1000 / 0 ab Bezug PK → Faktor → Treppe ergibt wieder beide Stufen, zweite beim Meilenstein. | ☑ | **gilt** | `e2e/ui-verlauf.spec.js` (#410) AK1 | 03.12.2026 ok (e2e grün) |
| #410/AK2 | Aus dem Faktor übernehmen Treppe, Gerade und Tabelle die Zeitpunkte mit Grundwert mal Faktor. | ☑ | **gilt** | AK2 | 03.12.2026 ok (e2e grün) |
| #410/AK3 | Wert 0 am Start: Grundwert ist der erste Stützpunkt ungleich 0. | ☑ | **gilt** | AK3 | 03.12.2026 ok (e2e grün) |
| #410/AK4 | Negative Werte und nur Nullen ohne ungültige Zahl. | ☑ | **gilt** | AK4 | 03.12.2026 ok (e2e grün) |
| #410/AK5 | Rückrichtung genau (3000 / 1000, nicht 999.999). | ☑ | **gilt** | AK5 | 03.12.2026 ok (e2e grün) |
| #410/AK6 | Gerade, Tabelle und Konstant → Faktor → gleiche Form ergeben die ursprünglichen Stützpunkte. | ☑ | **gilt** | AK6 | 03.12.2026 ok (e2e grün) |
| #410/AK7 | Hilfe «Zeitabhängige Werte» (4 Sprachen); Tests zu #243 bleiben grün. | ☑ | **gilt** | `ui-planung.spec.js` (#243), Durchsicht | 03.12.2026 ok (6 Tests grün, Durchsicht) |

### #411 Klick auf leere Fläche eines Feldes öffnet die Hilfe

[Issue #411](https://github.com/ingen63/VivaPlan/issues/411) · geschlossen · Umsetzung: 33b2dcb

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #411/AK1 | In allen Abschnitten des Editors zeigt das Label eines Feldes mit ⓘ auf sein Eingabefeld, nicht auf das ⓘ; auch nach dem Neuzeichnen. | ☑ | **gilt** | `e2e/ui-eingaben.spec.js` (#411) AK1 | 03.12.2026 ok (e2e grün) |
| #411/AK2 | Klick auf den rechten Rand der Feldzeile (Vorsorge → Pensionskasse): Hilfe bleibt zu, Fokus im Eingabefeld. | ☑ | **gilt** | AK2 | 03.12.2026 ok (e2e grün) |
| #411/AK3 | Klick auf ⓘ, F1 im Feld und Shift+Tab → ⓘ → Enter öffnen das Thema des Feldes. | ☑ | **gilt** | AK3, bestehende Hilfe-Tests | 03.12.2026 ok (e2e grün) |
| #411/AK4 | Zugänglicher Name des Eingabefelds beginnt mit dem Feldnamen. | ☑ | **gilt** | AK4 | 03.12.2026 ok (e2e grün) |

### #412 KI-Paket nach einem App-Update von selbst zur Installation anbieten

[Issue #412](https://github.com/ingen63/VivaPlan/issues/412) · geschlossen · Umsetzung: f861c93

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #412/AK1 | `mcpb_status` liefert `older`: aufgezeichnete Paketversion nach SemVer kleiner als die App-Version (Vorabversionen, ohne Build-Metadaten); sonst falsch, auch ohne oder mit ungültiger Version. | ☑ | **gilt** | [mcpb/tests.rs](../crates/engine/src/mcpb/tests.rs) `issue_412_ak1_…`, devserver `issue_412_ak1_…`, `e2e/ui-ki.spec.js` (#412) AK1 | 03.12.2026 ok (Test, e2e grün) |
| #412/AK2 | Bei älterem Paket, Paket im Bundle und noch nicht angeboten: Dialog beim Start mit «Öffnen» und «Später». | ☑ | **gilt** | [app mcpb/tests.rs](../crates/app/src/mcpb/tests.rs) `issue_412_ak2_…`, e2e AK2 | 03.12.2026 ok (Test, e2e grün) |
| #412/AK3 | «Öffnen» öffnet das `.mcpb` ohne Netz und merkt die App-Version in den Einstellungen; einmal je Version, «Später» merkt nichts. | ☑ | **gilt** | `issue_412_ak3_ak4_…`, e2e AK3 | 03.12.2026 ok (Test, e2e grün) |
| #412/AK4 | Fehler beim Öffnen: Meldung mit Ausweg, Version nicht gemerkt. | ☑ | **gilt** | `issue_412_ak3_ak4_…`, e2e AK4 | 03.12.2026 ok (Test, e2e grün) |
| #412/AK5 | Einstellung «KI-Paket nach Updates automatisch anbieten», Standard ein; aus: kein Dialog. | ☑ | **gilt** | `issue_412_ak5_ak6_…`, e2e AK5 | 03.12.2026 ok (Test, e2e grün) |
| #412/AK6 | Bei veraltetem Vertrag nur der Hinweis von #384; dessen Knopf merkt die Version. | ☑ | **gilt** | `issue_412_ak5_ak6_…`, e2e AK6 | 03.12.2026 ok (Test, e2e grün) |
| #412/AK7 | Texte in vier Sprachen, Hilfe (KI-Anbindung) nachgeführt. | ☑ | **gilt** | e2e AK7, `make ui-texts`, `hilfe/*/60-referenz.md` | 03.12.2026 ok (e2e, Durchsicht) |
| #412/AK8 | Rust- und e2e-Tests zu den Fällen von AK1–AK6. | ☑ | **gilt** | 12 Rust-, 14 e2e-Tests (#412, #384) | 03.12.2026 ok (Prüflauf); echter Dialog von Claude Desktop nicht geprüft |

### #413 Test-Agent durch Hooks begrenzen

[Issue #413](https://github.com/ingen63/VivaPlan/issues/413) · geschlossen · Umsetzung: bf510da, Wächter seit f248f2f im Plugin `dev-agents` (#414)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #413/AK1 | `agent_guard.py` lehnt im Agenten Write/Edit ausserhalb der Testpfade ab (Exit 2, Grund auf stderr); erlaubte Produktiv- und Build-Dateien gehen. | ☑ | **gilt** (Skript seit #414 im Plugin) | Plugin `tests/test_agent_guard.py` (Hooks, ConfigExamples) | 04.12.2026 ok (48 Plugin-Tests grün; Hook simuliert: Testdatei und `sim.rs` erlaubt, `docs/`, `.github/`, `/etc` abgelehnt) |
| #413/AK2 | Bash nur aus der Freigabeliste; `git checkout/stash/reset/clean/push`, `--amend`, `git add -A`, `rm -r`, `curl` abgelehnt, auch zusammengesetzt und in `$(…)`. | ☑ | **gilt** | Plugin `tests/test_agent_guard.py` (Segments, ConfigExamples) | 04.12.2026 ok (Hook simuliert: alle genannten mit Exit 2, `cargo nextest`, `git add <Datei>` erlaubt) |
| #413/AK3 | Beim Beenden Vergleich mit dem Stand beim ersten Aufruf, einmal Bericht über Produktiv- oder fremde Dateien; ältere Änderungen zählen nicht. | ☑ | **gilt** | Plugin `tests/test_agent_guard.py` (`test_stop_*`) | 04.12.2026 ok (Tests grün) |
| #413/AK4 | `maxTurns` gesetzt; `tools:` ohne Web und Agent. | ☑ | **gilt** | `.claude/agents/rust-test-agent.md` | 04.12.2026 ok (Durchsicht: `maxTurns: 120`, `tools: Read, Write, Edit, Bash, Grep, Glob`) |
| #413/AK5 | Tests der Beispiele und Hooks im temporären Repo, in den Make-Zielen der Tool-Tests. | ☑ | **überholt durch #414**: Tests im Plugin, im Projekt `make dev-agents-config` in `make test-quiet` | Plugin-Tests, `make dev-agents-config` | 04.12.2026 ok (beide grün) |

### #414 Prüfschranken aus dem Plugin dev-agents

[Issue #414](https://github.com/ingen63/VivaPlan/issues/414) · geschlossen · Umsetzung: f248f2f

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #414/AK1 | `test_weakening.py` und `agent_guard.py` laufen aus dem Plugin; Kopien und ihre Tests im Projekt entfernt, Konfiguration in `.claude/dev-agents/`. | ☑ | **gilt** | Plugin `hooks/hooks.json` | 04.12.2026 ok (Durchsicht: keine Kopien unter `.claude/hooks/`, `tools/`; zwei JSON in `.claude/dev-agents/`) |
| #414/AK2 | Wächter greift nur im Test-Agenten des Projekts (`agents`, `agent_type`); Agentendatei ohne eigene Hooks. | ☑ | **gilt** | Plugin `test_main_session_and_other_agents_pass` | 04.12.2026 ok (Hook simuliert: `git stash` in Hauptsession und `Explore` frei, im Test-Agenten abgelehnt; Kopf ohne `hooks:`) |
| #414/AK3 | `make dev-agents-config` prüft die Beispiele, läuft in den Tool-Tests, ohne Plugin übersprungen mit Meldung. | ☑ | **gilt** | `make dev-agents-config` | 04.12.2026 ok (grün; mit `DEV_AGENTS=/nonexistent` Meldung und Exit 0) |
| #414/AK4 | `.claude/settings.json` kennt den Marktplatz und aktiviert `dev-agents@projekte`; `claude plugin list` zeigt es aktiviert. | ☑ | **gilt** | `claude plugin list` | 04.12.2026 ok (Scope project, enabled) |
| #414/AK5 | ADR zu Test-Abschwächung nennt die neue Prüfstelle. | ☑ | **gilt** | `docs/adr/0007-tests-nicht-abschwaechen.md` | 04.12.2026 ok (Durchsicht) |

### #416 MCP-Test hängt von der Sprache der Umgebung ab (macOS rot)

[Issue #416](https://github.com/ingen63/VivaPlan/issues/416) · geschlossen · Umsetzung: 6ec8fec

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #416/AK1 | MCP-Unit-Tests mit Texten in den Worten der App legen Deutsch fest und bestehen unabhängig von `LC_ALL`, `LC_MESSAGES`, `LANG`. | ☑ | **gilt** | [mcp/tests.rs](../crates/cli/src/mcp/tests.rs) `german()`, `issue_405_ak3_…` | 04.12.2026 ok (70 Tests mit `en_US.UTF-8` grün) |
| #416/AK2 | Nächtlicher Lauf «Test quality» unter macOS wieder grün. | ☑ | **gilt** | `tests-os (macos-latest)` | 04.12.2026 ok (Run 47315014886, von Hand gestartet, grün) |

### #417 Versionsprüfung lehnt Release-Kandidaten (rc) ab

[Issue #417](https://github.com/ingen63/VivaPlan/issues/417) · geschlossen · Umsetzung: 9071705

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #417/AK1 | Versionsprüfungen in `e2e/unit/docs.test.js` lassen `x.y.z`, `-beta.N` und `-rc.N` zu, sonst nichts; `make ui-unit` mit 1.0.0-rc.1 grün. | ☑ | **gilt** | `e2e/unit/docs.test.js` #417/AK1 | 04.12.2026 ok (52 Tests grün) |
| #417/AK2 | Changelog-Prüfung lässt `Version 1.0.0-rc.N` zu und schliesst 1.1.x weiter aus. | ☑ | **gilt** | `e2e/unit/docs.test.js` #417/AK2 | 04.12.2026 ok (Durchsicht, Test grün) |
| #417/AK3 | Job `ui-unit` in «Test quality» wieder grün. | ☑ | **gilt** | `ui-unit` | 04.12.2026 ok (Run 47307322707) |

### #418 Funde von Code Scanning in der Oberfläche beheben

[Issue #418](https://github.com/ingen63/VivaPlan/issues/418) · geschlossen · Umsetzung: 78f3b22

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #418/AK1 | CSV-Kopfzeilen ohne Entfernen von Tags per regulärem Ausdruck (`<br>` als Leerzeichen, Rest `textContent`), Zeichen für Zeichen gleich. | ☑ | **gilt** | `e2e/ui-csv.spec.js` (#108) | 05.12.2026 ok (4 Tests grün; Kopfzeilen aller Sprachen nur mit `<br>`) |
| #418/AK2 | e2e liest die Kopfzeilen über den Textinhalt statt `innerHTML` und regulären Ausdruck; Vergleich gleich streng. | ☑ | **gilt** | `e2e/ui-csv.spec.js` #418/AK2 | 05.12.2026 ok (grün) |
| #418/AK3 | `setPath` nur über eigene Eigenschaften (`Object.hasOwn`), Prototypkette abgelehnt. | ☑ | **gilt** | `e2e/unit/util.test.js` #418/AK3 | 05.12.2026 ok (53 Unit-Tests grün) |
| #418/AK4 | Nach dem CodeQL-Lauf auf `main` Alerts 5, 13, 14 behoben, kein neuer Fund. | ☑ | **gilt** | CodeQL | 05.12.2026 ok (Lauf 47544014121, keine offenen Alerts) |

### #419 Nicht erkannte Mutanten aus dem Wochenlauf vom 6.12.2026

[Issue #419](https://github.com/ingen63/VivaPlan/issues/419) · geschlossen · Umsetzung: 2df3e1e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #419/AK1 | Test mit erfundenen Zahlen prüft die Wohnkosten im Monatsbuch bei Zins aus einem Notverkauf (`late_bookings`); Mutant `month.rs:490` erkannt. | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_419_ak1_…` | 12.12.2026 ok (grün) |
| #419/AK2 | Test prüft `course_as_steps` mit Wechsel genau im Pensionierungsmonat; Mutant `adjust.rs:67` erkannt. | ☑ | **gilt** in neuer Fassung: Mutant gleichwertig, mit Begründung ausgeschlossen (Kommentar im Issue) | `.cargo/mutants.toml`, `make mutants-excludes` | 12.12.2026 ok (Ausschluss trifft) |
| #419/AK3 | Mutanten `search.rs:123` und `mortgage.rs:90` getestet oder begründet ausgeschlossen. | ☑ | **gilt** | `.cargo/mutants.toml` | 12.12.2026 ok (Pfade nachgeführt, Ausschlüsse treffen) |
| #419/AK4 | Gezielter Lauf über die vier Stellen ohne nicht erkannten Mutanten. | ☑ | **gilt** | `mutants-diff` | 12.12.2026 ok (Lauf 47918970501 von Hand, 8 Teile, 0 missed) |
| #419/AK5 | `docs/TESTS.md` nennt den Stand. | ☑ | **gilt** | kein Test (Durchsicht) | 12.12.2026 ok |

### #420 Wochenlauf mutants-diff passt nicht ins 6-Stunden-Limit

[Issue #420](https://github.com/ingen63/VivaPlan/issues/420) · geschlossen · Umsetzung: 08ead8e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #420/AK1 | Ursache der Zeitüberschreitungen geklärt und in `docs/TESTS.md` festgehalten (Testdauer, Stichprobe echter Endlosschleifen). | ☑ | **gilt** | kein Test (Durchsicht, Lauf 47918970501) | 12.12.2026 ok (Ursache in TESTS.md; Stichprobe im Issue-Kommentar: 6 von 6 Zeitüberschreitungen echte Endlosschleifen) |
| #420/AK2 | Ein nur verlangsamender Mutant zählt auf dem Runner nicht mehr als Zeitüberschreitung. | ☑ | **gilt** | `.cargo/mutants.toml` (`timeout_multiplier = 3.0`), `.config/nextest.toml` | 12.12.2026 ok (Grenze 114 s bei Testlauf 37 s; 6 statt rund 390 Zeitüberschreitungen) |
| #420/AK3 | Lauf von Hand mit rund 4 000 Mutanten in allen Teilen innerhalb der Grenze, oder Warnung vor dem Start. | ☑ | **gilt** | `mutants-diff` | 12.12.2026 ok (Lauf 47918970501: 8 × 498 Mutanten, längster Teil 3 h 33 min) |
| #420/AK4 | Kommentar am Job und `docs/TESTS.md` geben Teile, Grenze und Dauer wieder. | ☑ | **gilt** | kein Test (Durchsicht) | 12.12.2026 ok |

### #421 Mutanten-Ausnahmen, die keinen Mutanten mehr treffen

[Issue #421](https://github.com/ingen63/VivaPlan/issues/421) · geschlossen · Umsetzung: d42b132, 91d3373

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #421/AK1 | Die 16 Einträge neu beurteilt: nachgeführt, durch Test ersetzt oder entfernt; Begründung nennt #Nr. | ☑ | **gilt** | kein Test (Durchsicht `.cargo/mutants.toml`) | 12.12.2026 ok |
| #421/AK2 | Jeder Eintrag in `exclude_re` trifft mindestens einen Mutanten. | ☑ | **gilt** | `make mutants-excludes` | 12.12.2026 ok (alle 105 treffen, lokal und Lauf 47918970501) |
| #421/AK3 | Skript mit `make`-Ziel meldet Einträge ohne Treffer und endet mit Fehler; Test belegt das. | ☑ | **gilt** | `tools/test_check_mutants_excludes.py` `test_issue_421_ak3_…` | 12.12.2026 ok (5 Tests grün) |
| #421/AK4 | Prüfung läuft regelmässig; `docs/TESTS.md` nennt sie. | ☑ | **gilt** | `make test-quiet`, `mutants-diff` Teil 0 | 12.12.2026 ok (Schritt im Lauf 47918970501 grün) |
| #421/AK5 | Einträge mit fester Zeilennummer auf `\d+` umgestellt. | ☑ | **gilt** | kein Test (Durchsicht) | 12.12.2026 ok |

### #422 Nicht erkannte Mutanten aus dem Probelauf vom 6.12.2026 (#420)

[Issue #422](https://github.com/ingen63/VivaPlan/issues/422) · geschlossen · Umsetzung: a2176a8, a815299

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #422/AK1 | Mutanten in `digest.rs`, `sim/*`, `taxbill.rs`, `housing.rs` erkannt oder begründet ausgeschlossen. | ☑ | **gilt** | `issue_422_ak1_…` | 12.12.2026 ok (grün) |
| #422/AK2 | Dasselbe für `experiment/*` und `experiment.rs`. | ☑ | **gilt** | [experiment_checks.rs](../crates/engine/tests/experiment_checks.rs) `issue_422_ak2_…` | 12.12.2026 ok (grün) |
| #422/AK3 | Dasselbe für `describe/*`, `validate/*`, `optimize/*`, `mcpb.rs`. | ☑ | **gilt** | `issue_422_ak3_…` | 12.12.2026 ok (grün) |
| #422/AK4 | Kein «missed» mehr für diese Mutanten; nächster Wochenlauf in allen 8 Teilen grün. | ☑ | **gilt** | `mutants-diff` | 12.12.2026 ok (Lauf 47918970501 von Hand mit `nightly`, gleicher Job, 0 missed) |
| #422/AK5 | Neue Ausschlüsse treffen je einen Mutanten. | ☑ | **gilt** | `make mutants-excludes` | 12.12.2026 ok |

### #423 Absturz bei einem Bereich mit Schrittweite 0 im Experiment

[Issue #423](https://github.com/ingen63/VivaPlan/issues/423) · geschlossen · Umsetzung: a815299, 189beb0

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #423/AK1 | Schrittweite 0 ergibt `experiment_range_invalid`, kein Absturz. | ☑ | **gilt** | [experiment_checks.rs](../crates/engine/tests/experiment_checks.rs) `issue_423_ak1_…` | 12.12.2026 ok (grün) |
| #423/AK2 | Zahl der Varianten ohne alle Werte anzulegen; `[0, 1, 1e-9]` ergibt `experiment_too_many_variants`. | ☑ | **gilt** | [experiment_checks.rs](../crates/engine/tests/experiment_checks.rs) `issue_423_ak2_…` | 12.12.2026 ok (grün) |
| #423/AK3 | Richtige Werte an den Grenzen, Anzahl über `u64` begrenzt. | ☑ | **gilt** | `experiment::tests::issue_423_ak3_…` | 12.12.2026 ok (grün) |
| #423/AK4 | Gezielter Mutantenlauf erkennt `check_vary` (`>` → `>=`); Wochenlauf meldet ihn nicht mehr. | ☑ | **gilt** | `cargo mutants -F check_vary` | 12.12.2026 ok (20 von 20 erkannt; Lauf 47918970501 ohne missed) |

### #424 Pictet-Reihe «Schweiz (Pictet)» wieder mitliefern

[Issue #424](https://github.com/ingen63/VivaPlan/issues/424) · geschlossen · Umsetzung: eb3c3d2, 20ec32d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #424/AK1 | `Pictet CH.csv` wieder mitgeliefert: 99 Jahre (1926–2024), CHF, nominal, unverändert; Test der Jahre 1926, 1975, 2024. | ☑ | **gilt** | `tests/pictet.rs` #424/AK1, `tests/library.rs` #424/AK1 | 08.12.2026 ok (grün; verglichen mit der bis #90 mitgelieferten Datei) |
| #424/AK2 | «Schweiz (Pictet)» bei Aktien und Obligationen in Oberfläche und Strategieangaben. | ☑ | **gilt** | `tests/pictet.rs` #424/AK2, e2e `ui-start.spec.js` #424 | 08.12.2026 ok (grün) |
| #424/AK3 | Quellenangabe in `QUELLEN.md`, Hilfe und Info-Popup, seit 8.12.2026 ohne Haftungssatz (Kommentar im Issue); getrennt von Pictet und Cie (1998). | ☑ | **gilt** (geändert) | `tests/pictet.rs` #424/AK3 (2), e2e `ui-start.spec.js` #424 | 08.12.2026 ok (grün; Hilfe de, en, fr, it) |
| #424/AK4 | Umstellungsschritt und `note_pictet*` entfallen; Planungen mit Pictet oder `chJst`/`ch` öffnen unverändert ohne Hinweis. | ☑ | **gilt** | `tests/strategy.rs` #424/AK4, e2e `ui-start.spec.js` #424 | 08.12.2026 ok (grün; Commit mit `Test: #424`) |
| #424/AK5 | Reihe rechnet in Simulation, Monte Carlo, Vergleich, Optimierung, CLI und KI-Server. | ☑ | **gilt** | `tests/pictet.rs` #424/AK5, `cli` #424/AK5, `mcp` #424/AK5 | 08.12.2026 ok (grün; Vergleich und Optimierung nur über die CLI) |
| #424/AK6 | Für die KI mit der Bezeichnung der App; Texte als Schlüssel in `de.json`. | ☑ | **gilt** | `tests/describe.rs` #424/AK6, `make ui-texts` | 08.12.2026 ok (grün) |
| #424/AK7 | Hilfe, README, `BESCHREIBUNG.md` nachgeführt; Golden unverändert; `make test` und e2e grün. | ☑ | **gilt** | Golden, `make test`, e2e | 08.12.2026 ok (Golden seit 91d3373 unverändert; CI auf aa5b74b grün) |

### #425 Beta-Token vor dem Release abschalten

[Issue #425](https://github.com/ingen63/VivaPlan/issues/425) · geschlossen · Umsetzung: 2d5a0f6

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #425/AK1 | `beta-token` nicht mehr in `default`; `beta_status` meldet `required: false`. | ☑ | **gilt** | `beta/tests.rs` #425/AK1 | 08.12.2026 ok (grün; `default = []`) |
| #425/AK2 | App startet ohne Aktivierungsdialog, `vivaplan mcp` ohne Token. | ☑ | **gilt** | app `tests.rs` #425/AK1/AK2, `mcp` #425/AK2 | 08.12.2026 ok (grün; Release-Build nicht von Hand gestartet) |
| #425/AK3 | Aktivierungstests laufen mit dem Feature; Mutanten-Ausschlüsse zu `beta.rs` nachgeführt. | ☑ | **gilt** | `issue_270_*` mit `--features vivaplan-engine/beta-token`, `make mutants-excludes` | 08.12.2026 ok (19 Tests grün; 105 Ausschlüsse treffen) |
| #425/AK4 | `ENTWICKLUNG.md`, Hilfe und `BESCHREIBUNG.md` ohne Aktivierung; `make test` und e2e grün. | ☑ | **gilt** | Durchsicht, CI | 08.12.2026 ok (CI auf aa5b74b grün) |

### #426 Beta-Token ausbauen

[Issue #426](https://github.com/ingen63/VivaPlan/issues/426) · geschlossen · Umsetzung: 67d26c6

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #426/AK1 | Rechenkern ohne `beta.rs` und ohne Feature `beta-token`; Meldungscodes `beta_*` und ihre Texte (de, en, fr, it) entfernt. | ☑ | **gilt** | `message::tests::issue_171_ak3_…` (Beispiele neu geschrieben), UI-Unit `#171`, Durchsicht | 12.12.2026 ok (Tests, Durchsicht; `ed25519-dalek` entfällt) |
| #426/AK2 | App ohne Dialog `#beta`, ohne `betaGate` und ohne Befehle `beta_status`/`beta_activate` (`ipc-commands.json`, Entwicklungsserver); «Über VivaPlan» zeigt kein Kürzel mehr. | ☑ | **gilt** | app `tests.rs` `issue_426_ak2_app_without_beta_activation` | 12.12.2026 ok (Test, e2e 541 grün) |
| #426/AK3 | `vivaplan mcp` ohne `--beta-token`; ein altes `.mcpb`, das `--beta-token=…` noch übergibt, startet weiter. Neues Paket ohne Feld «Beta token». | ☑ | **gilt** (neues Paket = Vertrag 2, `mcpb_api` 2; Vertrag 1 weiter angenommen) | [mcp.rs](../crates/cli/tests/mcp.rs) `issue_426_ak3_…`, [mcpb.rs](../crates/cli/tests/mcpb.rs) `issue_383_ak9_…` (Verträge 1 und 2), `tools/test_mcpb.py` `test_issue_426_ak3_…` | 12.12.2026 ok (Tests; Paket nicht von Hand in Claude Desktop installiert) |
| #426/AK4 | Werkzeug `beta-token` und Tests dazu entfernt; Mutanten-Ausschlüsse zu `beta.rs` entfernt (`make mutants-excludes` grün). | ☑ | **gilt** | `make mutants-excludes` | 12.12.2026 ok (102 Ausschlüsse treffen) |
| #426/AK5 | Hilfe (Abschnitt `@beta`), `docs/BESCHREIBUNG.md`, `docs/ENTWICKLUNG.md` und README nachgeführt; `make test` und e2e grün. | ☑ | **gilt** | `help.rs` `issue_173_…`, `make test-quiet`, e2e, `tools/ui-smoke.sh` | 12.12.2026 ok (1743 Rust auch mit `--all-features`, e2e 541, Rauchtest) |

### #428 Hilfetest #183/AK5 hält Grenzen von cma für Anzahl Kombinationen

[Issue #428](https://github.com/ingen63/VivaPlan/issues/428) · geschlossen · Umsetzung: b6a10a8

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #428/AK1 | `node --test e2e/unit/` grün; die Hilfe nennt die Grenzen von `cma` weiter, ohne dass der Test sie für eine Anzahl Kombinationen hält; Test nicht abgeschwächt. | ☑ | **gilt** (Zeile `search` in `60-referenz.md` de/en/fr/it: Grenzen und «je Kombination» in getrennten Sätzen; Test unverändert) | UI-Unit `#183/AK5` in [docs.test.js](../e2e/unit/docs.test.js), `make test-quiet` | 12.12.2026 ok (UI-Unit 53 grün, 1815 Rust-Tests grün) |

### #458 Signierung der Pakete für 1.0

[Issue #458](https://github.com/ingen63/VivaPlan/issues/458) · geschlossen · Entscheid: unsigniert (16.12.2026), Signierung später #464


| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #458/AK1 | Entscheid als Kommentar im Issue. | ☑ | **gilt** | Kommentar 16.12.2026 | 17.12.2026 ok (Durchsicht) |
| #458/AK2 | Bei «unsigniert»: vier README nennen Warnung und Weg zum Öffnen je System. | ☑ | **gilt** | README «Installation» | 17.12.2026 ok (Durchsicht, seit 0.8.0) |
| #458/AK3 | Bei «unsigniert»: Changelog 1.0.0 nennt es, vier Sprachen. | ☑ | **gilt** | Changelog 1.0.0, Einleitung | 20.12.2026 ok (Durchsicht, vier Sprachen) |
| #458/AK4 | Bei «signieren»: eigenes Issue. | ☑ | **entfällt** | – | 17.12.2026 entfällt (unsigniert; später #464) |

### #465 Abhängigkeiten mit bekannten Lücken aktualisieren (serde_json, url, calamine)

[Issue #465](https://github.com/ingen63/VivaPlan/issues/465) · geschlossen · Umsetzung: 5676be5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #465/AK1 | `make deny` ohne Lücke und zurückgezogene Version, keine neue Ausnahme. | ☑ | **gilt** | `make deny` | 17.12.2026 ok (Lauf, CI `Dependencies`) |
| #465/AK2 | `calamine` ≥ 0.39; Import liefert dieselben Werte, Golden unverändert. | ☑ | **gilt** | Tests `import`, `jst`; Golden-Diff leer | 17.12.2026 ok (Test) |
| #465/AK3 | Tests, Clippy, Netzwerkfreiheit grün; keine neue Abhängigkeit. | ☑ | **gilt** mit Entscheid 17.12.2026: indirektes `cfb` (via `calamine` 0.39) zugelassen, keine neue direkte Abhängigkeit | `make test-quiet`, `make clippy`, `make network-free` | 17.12.2026 ok (Läufe grün; `cfb` nach Entscheid zugelassen) |

### #457 Abhängigkeiten auf bekannte Sicherheitslücken prüfen

[Issue #457](https://github.com/ingen63/VivaPlan/issues/457) · geschlossen · Umsetzung: c771f57 (Updates in #465, 5676be5)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #457/AK1 | Lauf über `Cargo.lock` (Workspace und `fuzz/`) ohne bekannte Lücke, Ausnahmen mit Grund. | ☑ | **gilt** | `make deny` | 17.12.2026 ok (Lauf; 4 Ausnahmen «unmaintained» Linux mit Grund) |
| #457/AK2 | Lizenzen der ausgelieferten Abhängigkeiten mit GPL-3.0 verträglich, Liste im Repository. | ☑ | **gilt** | `deny.toml` `[licenses]`, `make deny` | 17.12.2026 ok (Lauf, Durchsicht) |
| #457/AK3 | CI wöchentlich und bei Änderung an `Cargo.lock`; neue Lücke macht den Lauf rot. | ☑ | **gilt** | `.github/workflows/deps.yml` | 17.12.2026 ok (CI grün auf c771f57; rot vor #465 belegt) |
| #457/AK4 | Keine Netzwerkzugriffe in App, Rechenkern, `vivaplan mcp`; `check-network-free.sh` grün. | ☑ | **gilt** | `make network-free` | 17.12.2026 ok (Lauf) |
| #457/AK5 | `docs/TESTS.md` beschreibt Prüfung und lokalen Start. | ☑ | **gilt** | Absatz «Abhängigkeiten (#457)» | 17.12.2026 ok (Doku) |

### #456 KI-Server: Ein Fehler in einer Anfrage beendet nicht die ganze Sitzung

[Issue #456](https://github.com/ingen63/VivaPlan/issues/456) · geschlossen · Umsetzung: 129decc

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #456/AK1 | Panic im Werkzeug: Antwort mit gleicher id, -32603, Werkzeugname, «Programmfehler», «melden»; alte und neue Antwortform; Prozess läuft weiter. | ☑ | **gilt** (Auslöser `Session::fail_in` nur unter `#[cfg(test)]` statt eigenem Testwerkzeug, Annahme im Issue) | `issue_456_ak1_*` in `crates/cli/src/mcp/guard/tests.rs` | 17.12.2026 ok (Test) |
| #456/AK2 | Panic im rechnenden Werkzeug: wie AK1, Rechnung danach beendet, nächstes `evaluate` liefert Ergebnis. | ☑ | **gilt** | `issue_456_ak2_program_error_in_a_computation` | 17.12.2026 ok (Test) |
| #456/AK3 | Panic mitten in einer Änderung: Planung, `plan_changes`, `plan_undo`, `result_list` wie vorher; Sperre benutzbar. | ☑ | **gilt** | `issue_456_ak3_*` | 17.12.2026 ok (Test) |
| #456/AK4 | Fehlerantwort ohne Panic-Meldung, Quellpfade und Planungstexte («Muster Anna»). | ☑ | **gilt** | `issue_456_ak1_ak4_program_error_answers_only_the_request` | 17.12.2026 ok (Test) |
| #456/AK5 | Jede `expect`/`unreachable!`-Stelle auf Pfaden mit KI-Eingaben: Grenztest ohne Panic oder umgebaut (Liste im Issue). | ☑ | **gilt** | `issue_456_ak5_limits_cause_no_program_error` | 17.12.2026 ok (Test, Liste im Issue-Kommentar) |
| #456/AK6 | `crates/cli/tests/broken_pipe.rs` unverändert grün. | ☑ | **gilt** | `broken_pipe` | 17.12.2026 ok (Test, Datei seit 129decc unverändert) |
| #456/AK7 | Hilfe und `docs/BESCHREIBUNG.md` nennen das Verhalten bei internem Fehler. | ☑ | **gilt** | Absatz «Interne Fehler» in `60-referenz.md` (4 Sprachen) und BESCHREIBUNG | 17.12.2026 ok (Doku) |

### #454 Tests laufen lokal mit englischer Systemsprache wie der macOS-Runner

[Issue #454](https://github.com/ingen63/VivaPlan/issues/454) · geschlossen · Umsetzung: 371e6ed (dazu b23be4c)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #454/AK1 | nextest, `make test-quiet`, Commit-Hook und CI laufen mit `LC_ALL=en_US.UTF-8`, auch in deutscher Umgebung. | ☑ | **gilt** | `data::tests::issue_454_ak1_tests_run_with_an_english_locale` | 16.12.2026 ok (Test, mit `de_CH.UTF-8`) |
| #454/AK2 | Probe: Test der Art von b23be4c^ schlägt lokal mit `LANG=de_CH.UTF-8` fehl. | ☑ | **gilt** | Test aus b23be4c^ eingesetzt: `issue_449_ak6_to_ak9_ak11_evaluate_compact` rot | 16.12.2026 ok (Probe) |
| #454/AK3 | Alle Tests grün; Tests mit Sprachprüfung setzen die Sprache selbst. | ☑ | **gilt** | `make test-quiet` (1940), Nachtlauf auf 371e6ed | 16.12.2026 ok (Test, CI) |
| #454/AK4 | `docs/TESTS.md` nennt die Regel. | ☑ | **gilt** | Absatz «Systemsprache der Tests (#454)» | 16.12.2026 ok (Doku) |
| #454/AK5 | Nächster Nachtlauf «Test quality» auf macOS grün. | ☑ | **gilt** | Nachtlauf 16.12.2026, `tests-os (macos-latest)` | 16.12.2026 ok (CI) |

### #453 Neue Teaser in den Readmes und Untertitel auf archive.org

[Issue #453](https://github.com/ingen63/VivaPlan/issues/453) · geschlossen · Umsetzung: 66a4181, 8e44178 · AK5 in der Fassung des Entscheids vom 16.12.2026

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #453/AK1 | Teaser in jedem Readme bitgleich (MD5) mit der lokalen Datei und dem Item auf archive.org. | ☑ | **gilt** | `local/video/pruefe-upload.py`, MD5 der GitHub-Adressen | 17.12.2026 ok (Lauf) |
| #453/AK2 | Eingebettete Teaser je 40 s (±0,2 s), Sprache des Readme. | ☑ | **gilt** | ffprobe | 17.12.2026 ok (40,0–40,1 s) |
| #453/AK3 | Player spielt den Teaser in allen vier Readmes ab. | ☑ | **gilt** | Browser, `readyState` 4 | 17.12.2026 ok (Browser) |
| #453/AK4 | Je Item `vivaplan-2min.srt` und `vivaplan-10min.srt`, bitgleich mit lokal. | ☑ | **gilt** | `pruefe-upload.py` | 17.12.2026 ok (Lauf) |
| #453/AK5 | Player bietet die Untertitel an (Beschriftung «2min»/«10min»), synchron am Anfang und Ende. | ☑ | **gilt** | Zeiten der SRT gegen Dauer der Videos | 17.12.2026 ok (Stichprobe über Zeiten, alle acht) |
| #453/AK6 | Sonst Readmes und Items gleich; Links zu Videos und Downloads funktionieren; Videos unverändert. | ☑ | **gilt** | `git diff`, HTTP-Status, MD5 | 17.12.2026 ok (Lauf) |
| #453/AK7 | `UPLOAD-268.md` berichtigt, `pruefe-upload.py` prüft Untertitel. | ☑ | **gilt** | Durchsicht | 17.12.2026 ok (Durchsicht) |

### #451 Nicht erkannte Mutanten «delete field» im Import alter Planungen und in market.rs

[Issue #451](https://github.com/ingen63/VivaPlan/issues/451) · geschlossen · Umsetzung: 1fb0a3b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #451/AK1 | Test importiert vier abweichende Werte der Tragbarkeit und prüft sie. | ☑ | **gilt** | `legacy::tests::issue_451_ak1_affordability_taken_over` | 14.12.2026 ok (Test) |
| #451/AK2 | `max_loan_to_value` und `yield10` ausgeschlossen oder Zuweisung entfernt. | ☑ | **gilt** | Zuweisungen entfernt; `make test-quiet`, Golden unverändert | 14.12.2026 ok (Code, Test) |
| #451/AK3 | Gezielter Mutationslauf: keiner der 6 missed. | ☑ | **gilt** | `cargo mutants --re 'delete field .* in (import\|DataSet::parse_csv)$'`: 62 caught | 14.12.2026 ok (Mutationslauf) |
| #451/AK4 | `make mutants-excludes` bleibt grün. | ☑ | **gilt** | `tools/check_mutants_excludes.py` (108 Einträge) | 14.12.2026 ok (Test) |

### #450 Nicht erkannte Mutanten im wöchentlichen Lauf vom 13.12.2026

[Issue #450](https://github.com/ingen63/VivaPlan/issues/450) · geschlossen · Umsetzung: 3f17aaf

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #450/AK1 | Jeder der 15 Mutanten von einem Test erkannt oder begründet ausgeschlossen. | ☑ | **gilt** | `issue_450_ak1_…` (8 Tests), 6 Einträge in `.cargo/mutants.toml` | 14.12.2026 ok (Test, Mutationslauf) |
| #450/AK2 | Neue Tests prüfen fachliches Verhalten. | ☑ | **gilt** | `issue_450_ak1_…` | 14.12.2026 ok (Code) |
| #450/AK3 | `cargo mutants` meldet keinen der 15 mehr als missed. | ☑ | **gilt** | gezielter Lauf über 9 Stellen: 9 caught | 14.12.2026 ok (Mutationslauf) |
| #450/AK4 | `make mutants-excludes` bleibt grün. | ☑ | **gilt** | `tools/check_mutants_excludes.py` (108 Einträge) | 14.12.2026 ok (Test) |

### #449 Antworten des KI-Servers kompakt und vollständig

[Issue #449](https://github.com/ingen63/VivaPlan/issues/449) · geschlossen · Umsetzung: 9efe163 … 63900ef · Annahmen als [Kommentar in #449](https://github.com/ingen63/VivaPlan/issues/449#issuecomment-7691232658)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #449/AK1 | `result_get` yearly im Spaltenformat (`columns`, `rows` als Listen, `flows.*` flach, fehlend `null`). | ☑ | **gilt** | `mcp::compact::tests::issue_449_ak1_rows_in_columns`, `issue_449_ak1_ak2_yearly_columns_hold_every_value` | 14.12.2026 ok (Test) |
| #449/AK2 | Jahreswerte der Beispielplanung (40 Jahre) ungekürzt, Felder und Werte gleich bis auf Rundung. | ☑ | **gilt** | `issue_449_ak1_ak2_…`, `issue_449_ak2_ak3_ak4_answers_rounded_and_complete` | 14.12.2026 ok (Test) |
| #449/AK3 | Berechnete Werte nach Einheit gerundet; Eingaben der Planung ungerundet. | ☑ | **gilt** | `issue_449_ak3_rounding_by_unit`, `issue_449_ak2_ak3_ak4_…` | 14.12.2026 ok (Test) |
| #449/AK4 | Nur im KI-Server; Rechenkern, Kommandozeile, App, Golden unverändert. | ☑ | **gilt** | `issue_449_ak2_ak3_ak4_…` (`tools::call` ungerundet), Golden-Lauf, `make test-quiet` | 14.12.2026 ok (Test) |
| #449/AK5 | `describe` ohne section nur Abschnitte mit Zweck (≤ 1'500 Zeichen), mit section ohne Liste. | ☑ | **gilt** | `issue_449_ak5_describe_overview_and_sections` | 14.12.2026 ok (Test) |
| #449/AK6 | `evaluate` nennt vom Experiment nur ergänzte Vorgabewerte. | ☑ | **gilt** | `issue_449_ak6_to_ak9_ak11_evaluate_compact` (`defaults`) | 14.12.2026 ok (Test) |
| #449/AK7 | Änderungen aus `set` einmal in `commonChanges`; Test mit 3 Varianten. | ☑ | **gilt** | `issue_449_ak6_to_ak9_ak11_…` | 14.12.2026 ok (Test) |
| #449/AK8 | `plan_apply` übernimmt `set` und Variante; `changes[].text` nennt beide (Rang 2). | ☑ | **gilt** | `issue_449_ak6_to_ak9_ak11_…` | 14.12.2026 ok (Test) |
| #449/AK9 | Beschriftung einer Zeilenliste in `settings[].text` höchstens einmal. | ☑ | **gilt** | `issue_449_ak9_label_of_a_list_once`, `issue_449_ak6_to_ak9_ak11_…` | 14.12.2026 ok (Test) |
| #449/AK10 | Notfälle mit Monat nur im Urteil, `digest` nur Anzahl. | ☑ | **gilt** | `issue_449_ak10_emergencies_once` | 14.12.2026 ok (Test) |
| #449/AK11 | Beispiel spending (top 3) ≤ 2'831 Zeichen mit Rang, Kennzahlen, Standardfehler, Texten der App. | ☑ | **gilt** | `issue_449_ak6_to_ak9_ak11_…` (2'425 Zeichen) | 14.12.2026 ok (Test) |
| #449/AK12 | Formfehler nennen die Form mit kurzem Beispiel (≤ 300 Zeichen). | ☑ | **gilt** | `issue_449_ak12_errors_name_the_form` | 14.12.2026 ok (Test) |
| #449/AK13 | Jede Regel an einer Stelle; Anweisungen und Werkzeugliste ≤ 12'000 Zeichen. | ☑ | **gilt** | `issue_449_ak13_fixed_context_small_and_every_rule_once` (11'976) | 14.12.2026 ok (Test) |
| #449/AK14 | Keine Regel verloren (Suchtext je Regel). | ☑ | **gilt** | `issue_449_ak14_no_rule_lost` (11 Regeln) | 14.12.2026 ok (Test) |
| #449/AK15 | Hilfe, `VivaPlan in Claude (MCP).md`, describe results, Skill beschreiben das neue Format. | ☑ | **gilt** | `issue_449_ak15_docs_describe_the_new_format`, `describe::tests::issue_449_ak15_results_name_the_compact_format` | 14.12.2026 ok (Test, Hilfe nur de) |

### #448 Drei Oberflächentests der Ergebnisse schlagen auf main fehl

[Issue #448](https://github.com/ingen63/VivaPlan/issues/448) · geschlossen · Umsetzung: 4f3f361

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #448/AK1 | Die drei Tests laufen auf `main` grün, ohne Abschwächung (sonst mit Zeile `Test: #Nr Begründung`). | ☑ | **gilt** (Erwartungen auf Tausendertrennung aus #442; Muster verlangen Dreiergruppen; dazu derselbe Fall in `ui-planung.spec.js`; Commit mit `Test: #448`) | e2e `ui-ergebnisse.spec.js` Zeilen 319, 865, 1193; `ui-planung.spec.js` Zeile 225; ganze Suite 547 grün | 13.12.2026 ok (Test) |
| #448/AK2 | Die Ursache je Test steht im Issue. | ☑ | **gilt** (Ursache 63af974, #442: `fix0` → `int` in den Ereignistexten) | Kommentare im Issue | 13.12.2026 ok (Durchsicht) |

### #446 KI-Server: Urteil in Worten, Notverkäufe und rollende Historie in den Antworten

[Issue #446](https://github.com/ingen63/VivaPlan/issues/446) · geschlossen · Umsetzung: 164970b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #446/AK1 | Urteil in Worten nennt die früheste Erschöpfung über alle Läufe statt «In the worst run»; App und KI-Server gleich; de, fr, it sagen dasselbe. | ☑ | **gilt** (`verdict.worstDepleted` beginnt in jeder Sprache mit dem Begriff der Kennzahl «Früheste Erschöpfung») | [tests](../crates/cli/src/mcp/tools/tests.rs) `issue_446_ak1_…`; e2e «#72 Result in words», `ui-kurzfassung.spec.js` | 13.12.2026 ok (Test) |
| #446/AK2 | Einzellauf: Zusammenfassung nennt Notverkäufe und erzwungene Rückzahlungen mit Monat (MM.JJJJ); Beispielplan mit, Plan ohne Notverkauf ohne Eintrag. | ☑ | **gilt** (`digest.emergencies`, Satz «Not planned: …» im Urteil) | [tests](../crates/cli/src/mcp/rolling/tests.rs) `issue_446_ak2_…`, [Engine](../crates/engine/src/digest/tests.rs) `issue_446_ak2_…` | 13.12.2026 ok (Test) |
| #446/AK3 | `simulation_run` mit `rolling` nennt Zahl der Läufe und gemeinsamen Zeitraum; unter 50 Läufen Hinweis auf Überlappung; Test mit 49 und 50. | ☑ | **gilt** (Feld `rolling` mit `runs`, `period`, `text`, `overlap`) | [tests](../crates/cli/src/mcp/rolling/tests.rs) `issue_446_ak3_…` | 13.12.2026 ok (Test) |
| #446/AK4 | Hilfe (`60-referenz.md`, vier Sprachen) und `docs/BESCHREIBUNG.md` nachgeführt; keine Zahl einer Golden-Datei ändert sich. | ☑ | **gilt** (auch `50-ergebnisse.md` und `describe results`) | Golden-Tests in `make test-quiet`; Durchsicht | 13.12.2026 ok (Test, Durchsicht) |

### #445 KI-Server: gewollte Besonderheiten der Ergebnisse in describe erklären

[Issue #445](https://github.com/ingen63/VivaPlan/issues/445) · geschlossen · Umsetzung: b6147c2

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #445/AK1 | Jahreszeilen: `describe` erklärt je Feld Einheit und Bezug (Monatsmittel, `flows.*` Jahressummen, `yearDraw` und `rate` nominal auch bei `real: true`, zwei Entnahmeraten, veranlagte gegen bezahlte Steuer); die Antwort mit `real: true` nennt die Felder, die nominal bleiben. | ☑ | **gilt** (neuer, nur einzeln abgefragter Abschnitt `results`, weil der ganze Katalog und `fields` knapp unter 20'000 Zeichen liegen; `result_get` yearly mit `real: true` hat `nominal`) | [tests](../crates/engine/tests/describe_results.rs) `issue_445_ak1_…`, [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_445_ak1_ak3_…` | 13.12.2026 ok (Tests; jedes Feld jeder Jahreszeile der Beispielplanung hat einen Eintrag) |
| #445/AK2 | Reale Werte: `taxableIncome` mit dem Preisstand des Veranlagungsmonats, `flows.income` Monat für Monat, darum real leicht verschieden. | ☑ | **gilt** (`results.real`) | [tests](../crates/engine/tests/describe_results.rs) `issue_445_ak2_…` | 13.12.2026 ok (Test) |
| #445/AK3 | Marge: `describe experiment` und die Antwort von `evaluate` erklären `search.feasible`. | ☑ | **gilt** (`experiment.feasible` = `describe::FEASIBLE`, dasselbe in der Antwort von `evaluate` und in der Werkzeugbeschreibung) | [tests](../crates/engine/tests/describe_results.rs) `issue_445_ak3_…`, [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_445_ak1_ak3_…` | 13.12.2026 ok (Tests) |
| #445/AK4 | Grenzen `>0..1` für `withdrawal.fixedRate.rate` und `>-1..1` für `returns.fixed.stocks`; Test vergleicht `describe` und `validate` an den Rändern. | ☑ | **gilt** (Prüfung lehnt Aktienrenditen schon unter −0.99 ab; Test an 0, 0.0001, 1, 1.0001 bzw. −1, −0.99, 1; `field_bounds` liest bei `>0..1` nur die obere Grenze) | [tests](../crates/engine/tests/describe_results.rs) `issue_445_ak4_…`, `issue_439_ak3_…` | 13.12.2026 ok (Tests) |
| #445/AK5 | Notverkauf-Auslöser: Hilfe und `describe` sagen, dass die ungedeckten Ausgaben von Auslöser und Cash-Reserve die Steuern nicht enthalten. | ☑ | **gilt** (Bedeutung der Felder «no taxes», `results.triggers`; Hilfe `10-editor.md` Notverkauf und Cash-Reserve, `60-referenz.md`, vier Sprachen) | [tests](../crates/engine/tests/describe_results.rs) `issue_445_ak5_…`; Hilfe nachgesehen | 13.12.2026 ok (Test, Hilfe im Text) |
| #445/AK6 | Teiljahr und Konkubinat: dokumentierte Vereinfachungen genannt (Veranlagung nur im Dezember, bis #430; unverheiratete Paare zum Tarif für Alleinstehende auf dem Haushaltseinkommen). | ☑ | **gilt** (`results.simplifications`; der erste Eintrag entfällt mit #430) | [tests](../crates/engine/tests/describe_results.rs) `issue_445_ak6_…` | 13.12.2026 ok (Test) |
| #445/AK7 | Ein Test prüft, dass jeder genannte Eintrag in `describe` einen nicht leeren Text hat. | ☑ | **gilt** | [tests](../crates/engine/tests/describe_results.rs) `issue_445_ak7_…` | 13.12.2026 ok (Test) |
| #445/AK8 | Hilfe (`60-referenz.md`, vier Sprachen) und `docs/BESCHREIBUNG.md` nachgeführt; keine Zahl einer Golden-Datei ändert sich. | ☑ | **gilt** (Golden-Dateien unverändert, i18n-Prüfung ohne Befund) | `make test-quiet`, Golden-Tests | 13.12.2026 ok (1886 Rust-Tests grün, Diff ohne Golden-Datei) |

### #444 Ereignis «Pension fund payout» mit lauter Nullen

[Issue #444](https://github.com/ingen63/VivaPlan/issues/444) · geschlossen · Umsetzung: 78930a5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #444/AK1 | Ist das Altersguthaben beim Bezug 0, bleibt das Ereignis der Pensionierung (Art `Retirement`) bestehen, sein Text nennt aber nur die Pensionierung der Person, ohne Beträge der Pensionskasse. Die Pensionierung selbst (Ende des Erwerbs) wirkt unverändert. | ☑ | **gilt** (Meldung `event_retirement` in `sim/month.rs`; `retired` wird wie bisher gesetzt, die Entnahmephase beginnt im selben Monat) | [issue_444.rs](../crates/engine/src/sim/tests/issue_444.rs) `issue_444_ak1_…` | 13.12.2026 ok (Tests) |
| #444/AK2 | Mit Guthaben über 0 erscheint das Ereignis wie bisher, auch bei Kapitalbezug 0 % mit Rente über 0. | ☑ | **gilt** | [issue_444.rs](../crates/engine/src/sim/tests/issue_444.rs) `issue_444_ak2_…` | 13.12.2026 ok (Tests) |
| #444/AK3 | Die Zahlen der Golden-Dateien ändern sich nicht; entfällt dort ein Ereignistext, trägt der Commit `Golden: #Nr`. | ☑ | **gilt** (nur 29 Ereignistexte in 7 Golden-Dateien; Commit mit `Golden: #444`) | `golden::golden_masters`, `make test-quiet` | 13.12.2026 ok (1850 Rust-Tests grün, e2e #10/AK2 und #143/AK2 grün) |

### #443 Schema: Titel mit internen Nummern, Rust-Verweisen und abgeschnittenen Sätzen

[Issue #443](https://github.com/ingen63/VivaPlan/issues/443) · geschlossen · Umsetzung: f6b0a5b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #443/AK1 | Kein `title` und keine `description` im Schema beginnt mit einer Issue-Nummer oder enthält `crate::` oder einen Rust-Verweis in eckigen Klammern. Test über das ganze Schema. | ☑ | **gilt** (`engine::schema_text` bereinigt die Texte in `schema_json()`; Doku-Kommentare unverändert) | [tests.rs](../crates/engine/src/schema_text/tests.rs) `issue_443_ak1_…` | 13.12.2026 ok (Tests, 483 Texte) |
| #443/AK2 | Titel enden nicht mitten im Satz: der Titel ist der erste Satz, der Rest steht in `description`. Abkürzungen beenden den Satz nicht. | ☑ | **gilt** (Satzende nicht in Klammern und Code; «e.g.», «i.e.», «p.a.» u. a. ausgenommen) | [tests.rs](../crates/engine/src/schema_text/tests.rs) `issue_443_ak2_…` | 13.12.2026 ok (Tests) |
| #443/AK3 | Die Struktur des Schemas ändert sich nicht (Schlüssel, Typen, Pflichtfelder ohne `title`/`description`); gilt für `vivaplan schema` und `plan_schema` gleich. | ☑ | **gilt** | [tests.rs](../crates/engine/src/schema_text/tests.rs) `issue_443_ak3_…`, [mcp.rs](../crates/cli/tests/mcp.rs) `issue_443_ak3_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1847 Rust-Tests grün) |

### #442 Ereignistexte und Kommandozeile: Beträge ohne Tausendertrennung, «1th», «1 paths»

[Issue #442](https://github.com/ingen63/VivaPlan/issues/442) · geschlossen · Umsetzung: 63af974

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #442/AK1 | Frankenbeträge in Ereignistexten erscheinen im Schweizer Format mit Apostroph (2'116'961), in allen vier Sprachen; Tests prüfen mindestens `vivaplan run` und `result_get` `view: events` einzeln. | ☑ | **gilt** (Platzhalter `{x:int}` statt `{x:fix0}` in `message/table.rs` und `i18n/*.json`) | [cli.rs](../crates/cli/tests/cli.rs) `issue_442_ak1_run_events_…`, [mcp/tests.rs](../crates/cli/src/mcp/tests.rs) `issue_442_ak1_result_get_…`, [engine-messages.test.js](../e2e/unit/engine-messages.test.js) `#442/AK1, AK5` | 13.12.2026 ok (Tests) |
| #442/AK2 | Zahlen, die keine Beträge sind (Jahre, Monate, Anzahl), bleiben ohne Trennzeichen. | ☑ | **gilt** | [message/tests.rs](../crates/engine/src/message/tests.rs) `issue_442_ak2_…`, `issue_442_ak1_run_events_…` | 13.12.2026 ok (Tests) |
| #442/AK3 | Die Kommandozeile schreibt englische Ordnungszahlen richtig («1st», «2nd», «3rd», «5th», «11th», «21st») und Einzahl/Mehrzahl («1 path», «2 paths»). | ☑ | **gilt** (`ordinal`, `count` in `crates/cli/src/args.rs`) | [args/tests.rs](../crates/cli/src/args/tests.rs) `issue_442_ak3_…`, [cli.rs](../crates/cli/tests/cli.rs) `issue_442_ak3_run_percentiles_…` | 13.12.2026 ok (Tests) |
| #442/AK4 | Golden-Dateien ändern sich höchstens in den Texten; der Commit trägt dann `Golden: #Nr`. | ☑ | **gilt** (28 Texte in 6 Golden-Dateien; `tools/golden_numbers.py`: Zahlen unverändert) | `golden::golden_masters`, `make test-quiet` | 13.12.2026 ok (1857 Rust-Tests grün, e2e `ui-planung.spec.js` 3a grün) |
| #442/AK5 | Ein Test über alle Ereignistexte der vier Sprachen findet mit erfundenen Beträgen kein Muster aus vier oder mehr Ziffern vor «CHF» ohne Apostroph. | ☑ | **gilt** | [engine-messages.test.js](../e2e/unit/engine-messages.test.js) `#442/AK1, AK5`, [message/tests.rs](../crates/engine/src/message/tests.rs) `issue_442_ak5_…` | 13.12.2026 ok (Tests) |

### #441 Kommandozeile: Panic bei abgebrochener Ausgabe (| head)

[Issue #441](https://github.com/ingen63/VivaPlan/issues/441) · geschlossen · Umsetzung: 22db9f5

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #441/AK1 | Schliesst der Leser die Ausgabe vorzeitig, endet `vivaplan` still ohne Panic und ohne Meldung auf stderr. Test: Unterbefehl mit langer Ausgabe (`schema`), Leser liest eine Zeile und schliesst. | ☑ | **gilt** (Panic-Hook in `pipe.rs` erkennt genau die Panic von `print!` bei geschlossener Pipe) | [broken_pipe.rs](../crates/cli/tests/broken_pipe.rs) `issue_441_ak1_ak4_…`, `pipe::tests::issue_441_ak1_…` | 13.12.2026 ok (Test; Gegenprobe ohne Hook rot) |
| #441/AK2 | Andere Schreibfehler auf stdout führen weiter zu einer Fehlermeldung und einem Exit-Code ungleich 0. | ☑ | **gilt** (übrige Panics laufen über den Standard-Hook: Meldung, Exit-Code 101) | `pipe::tests::issue_441_ak2_…`; [broken_pipe.rs](../crates/cli/tests/broken_pipe.rs) `issue_441_ak2_device_full_…` (nur Linux) | 13.12.2026 ok (Unit-Test; /dev/full-Test unter macOS nicht ausgeführt) |
| #441/AK3 | `vivaplan mcp` (stdio) ist davon nicht verändert: schliesst der Client, endet der Server wie bisher. | ☑ | **gilt** (MCP schreibt über eigenen Writer) | [broken_pipe.rs](../crates/cli/tests/broken_pipe.rs) `issue_441_ak3_…`, [mcp.rs](../crates/cli/tests/mcp.rs) | 13.12.2026 ok (Tests) |
| #441/AK4 | Der Exit-Code bei vorzeitig geschlossener Ausgabe ist 0; der Test prüft ihn. | ☑ | **gilt** | [broken_pipe.rs](../crates/cli/tests/broken_pipe.rs) `issue_441_ak1_ak4_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1841 Rust-Tests grün) |

### #440 describe experiment: constraints, search und objective ohne Beschreibung

[Issue #440](https://github.com/ingen63/VivaPlan/issues/440) · geschlossen · Umsetzung: 7a8ba20

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #440/AK1 | Jeder Eintrag des Abschnitts `experiment` hat eine nicht leere Beschreibung; ein Test geht über alle Einträge. | ☑ | **gilt** (Schlüssel, Formen von `vary` und `objective`, Verfahren; Katalog bleibt unter 20'000 Zeichen, #219/AK4) | [tests.rs](../crates/engine/src/describe/sections/tests.rs) `issue_440_ak1_…`, `issue_219_ak4_…` | 13.12.2026 ok (Test) |
| #440/AK2 | Die Beschreibung von `constraints` nennt die Operatoren (`le`, `lt`, `ge`, `gt`), die von `search` alle Verfahren, die der Code kennt (der Test vergleicht mit der Aufzählung im Code), und die von `objective` je Art, was maximiert oder minimiert wird. | ☑ | **gilt** (Vergleich mit `Method` über einen vollständigen `match`) | [tests.rs](../crates/engine/src/describe/sections/tests.rs) `issue_440_ak2_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1837 Rust-Tests grün) |

### #439 evaluate: Hinweis «kleinerer Wert könnte besser sein» an der Grenze des Feldes

[Issue #439](https://github.com/ingen63/VivaPlan/issues/439) · geschlossen · Umsetzung: da0088e

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #439/AK1 | Liegt der beste Wert an der Grenze des Wertebereichs des Feldes (aus `describe/units.rs`), entfällt der Hinweis in dieser Richtung. Test: `pension.pk.lumpsum` 0 am unteren Rand → kein Hinweis; 1 am oberen Rand → kein Hinweis. | ☑ | **gilt** (`describe::field_bounds` aus `UNITS`; gilt für Raster und Bereiche der Suche) | [tests.rs](../crates/engine/src/experiment/evaluate/tests.rs) `issue_439_ak1_ak4_…` | 13.12.2026 ok (Test) |
| #439/AK2 | Liegt der beste Wert am Rand des Rasters, aber innerhalb des Wertebereichs, bleibt der Hinweis (Regression). | ☑ | **gilt** | [tests.rs](../crates/engine/src/experiment/evaluate/tests.rs) `issue_439_ak2_…`, `issue_422_ak2_…` | 13.12.2026 ok (Tests) |
| #439/AK3 | Felder ohne Bereich in `describe` verhalten sich wie bisher. | ☑ | **gilt** | [tests.rs](../crates/engine/src/experiment/evaluate/tests.rs) `issue_439_ak3_…` | 13.12.2026 ok (Test) |
| #439/AK4 | Das gilt in beide Richtungen: auch «grösserer Wert könnte besser sein» entfällt an der oberen Grenze des Feldes. | ☑ | **gilt** | [tests.rs](../crates/engine/src/experiment/evaluate/tests.rs) `issue_439_ak1_ak4_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1835 Rust-Tests grün) |

### #438 result_get variations: gekürzte Antwort ohne Weg zum Rest

[Issue #438](https://github.com/ingen63/VivaPlan/issues/438) · geschlossen · Umsetzung: ccf0998

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #438/AK1 | `result_get view: variations` nimmt einen Parameter für die Auswahl (Name oder Index der Variante) an; mit ihm kommt die gewählte Variante vollständig. | ☑ | **gilt** (Parameter `variation`: Nummer ab 1, auch als Text, oder Name `feld=wert, …`; `mcp/variations.rs`) | [variations/tests.rs](../crates/cli/src/mcp/variations/tests.rs) `issue_438_ak1_…`, [tools/tests.rs](../crates/cli/src/mcp/tools/tests.rs) `issue_438_ak2_ak3_…` | 13.12.2026 ok (Tests) |
| #438/AK2 | Ohne Auswahl kommt je Variante eine Kurzfassung (Name, Kennzahlen), die für den Beispielplan unter 20'000 Zeichen bleibt (Test mit Zeichenzahl); wird auch sie gekürzt, nennt der Hinweis den Parameter. | ☑ | **gilt** (Kurzfassung ohne Perzentil-Listen, mit `select`; der allgemeine Kürzungshinweis in `fit.rs` nennt `variation`) | [variations/tests.rs](../crates/cli/src/mcp/variations/tests.rs) `issue_438_ak2_…`, [tools/tests.rs](../crates/cli/src/mcp/tools/tests.rs) `issue_438_ak2_ak3_…` | 13.12.2026 ok (Tests) |
| #438/AK3 | Bei einem Einzellauf (ein Pfad) erscheinen keine identischen Perzentil-Einträge, sondern ein Wert. | ☑ | **gilt** (`endWealth`/`endWealthReal` statt p5/p50/p95/p50Real, vollständig mit `run` statt 2 × 10 Perzentil-Einträgen) | [variations/tests.rs](../crates/cli/src/mcp/variations/tests.rs) `issue_438_ak3_…`, [tools/tests.rs](../crates/cli/src/mcp/tools/tests.rs) `issue_438_ak2_ak3_…` | 13.12.2026 ok (Tests, Beispielplan) |
| #438/AK4 | Werkzeugbeschreibung und `describe` nennen den Parameter. | ☑ | **gilt** (Beschreibung und Argument von `result_get`, aufgezeichnete Werkzeugliste `mcp-tools.json` nachgeführt; `describe` Sektion `limits`, weil der Katalog ohne Sektion und die Sektion `fields` knapp unter 20'000 Zeichen liegen) | [tools/tests.rs](../crates/cli/src/mcp/tools/tests.rs) `issue_438_ak4_…`, [mcp.rs](../crates/cli/tests/mcp.rs) `issue_210_ak1_…` | 13.12.2026 ok (Tests) |
| #438/AK5 | Gibt es die gewählte Variante nicht, kommt ein Fehler, der die gültigen Namen nennt. | ☑ | **gilt** (Nummer und Name, höchstens 30, dann die Anzahl) | [variations/tests.rs](../crates/cli/src/mcp/variations/tests.rs) `issue_438_ak5_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1878 Rust-Tests grün) |

### #437 simulation_run gibt Fehler der Prüfung doppelt aus

[Issue #437](https://github.com/ingen63/VivaPlan/issues/437) · geschlossen · Umsetzung: bc454bf

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #437/AK1 | Die Fehlerantwort von `simulation_run` nennt jeden Fehler der Prüfung genau einmal, mit dem Feld. Test mit einem echten ungültigen Plan (zwei Fehler), nicht mit einem erfundenen Fehlertext. | ☑ | **gilt** (`compute::failure`: Zeilen des Fehlertexts, die schon ein Fehler der Prüfung sind, fallen weg; jeder Fehler als `Feld: Text`) | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_437_ak1_…` | 13.12.2026 ok (Test) |
| #437/AK2 | Dasselbe gilt für `evaluate` mit einem ungültigen Plan. | ☑ | **gilt** (bisher einmal, aber ohne Feld; neu mit Feld aus der Prüfung wie `plan_validate`) | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_437_ak2_…` | 13.12.2026 ok (Test) |
| #437/AK3 | `plan_validate` meldet weiter dieselben Fehler (Regression). | ☑ | **gilt** | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_437_ak3_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1832 Rust-Tests grün) |

### #436 Änderungstexte nennen Feldpfade statt Beschriftungen

[Issue #436](https://github.com/ingen63/VivaPlan/issues/436) · geschlossen · Umsetzung: 4d5e067

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #436/AK1 | Kanton und Gemeinde erscheinen mit der Beschriftung der App; die Gemeinde mit ihrem Namen statt der Nummer, ein leerer alter Wert als «–». Das gilt für `plan_set`, `plan_changes`, `plan_apply` und `evaluate` `settings[].text`. | ☑ | **gilt** (Kanton mit Namen wie im Feld der App; auch weitere Wohnorte, Kanton einer Liegenschaft und der ganze `taxes.location` als «Wohnort»; `plan_changes` liefert keine Texte) | [edit/tests.rs](../crates/cli/src/mcp/edit/tests.rs) `issue_436_ak1_…`, [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_436_ak1_…` | 13.12.2026 ok (Tests) |
| #436/AK2 | Teilpfade eines Verlaufs (`flows.income.value`, `flows.spending.value`) bekommen die Beschriftung des Feldes. | ☑ | **gilt** | [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_436_ak2_…` | 13.12.2026 ok (Tests) |
| #436/AK3 | Ein Test geht über alle Felder, die `plan_set` annimmt (Liste aus `describe`), und findet keinen Änderungstext, der mit dem Feldpfad beginnt; Ausnahmen stehen mit Begründung in einer Liste im Test. | ☑ | **gilt** (122 Ausnahmen in `UNLABELLED`, nach Grund gruppiert; der Test schlägt auch bei einer nicht mehr nötigen Ausnahme fehl; Beschriftungen folgen in #447) | [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_436_ak3_…` | 13.12.2026 ok (Test, alle vier Sprachen) |
| #436/AK4 | Eine Gemeindenummer ohne Namen in den Steuerdaten erscheint als Nummer, ohne Fehler und ohne Absturz. | ☑ | **gilt** (ohne Tausendertrennung) | [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_436_ak4_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1867 Rust-Tests grün) |

### #435 Prüfung nimmt historischen Start ausserhalb der Reihe an, die Rechnung bricht ab

[Issue #435](https://github.com/ingen63/VivaPlan/issues/435) · geschlossen · Umsetzung: 1a30728

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #435/AK1 | `validate` meldet einen Fehler am Feld `returns.startDate`, wenn das Startdatum ausserhalb des Zeitraums liegt, den die Rechnung nutzen kann; der Text nennt den erlaubten Zeitraum. Die Prüfung bezieht den Zeitraum aus derselben Funktion wie die Rechnung. Beispiel: Reihe ab 01.1970, Start 01.1960 → Fehler. | ☑ | **gilt** (`market::check_historical_start`; die Reihe lädt `api::validate_with_data` wie die Rechnung: Befehl `validate` der App mit `path`, Dispatcher/MCP, Vorschau, `vivaplan validate`) | [historical_start.rs](../crates/engine/tests/historical_start.rs) `issue_435_ak1_…`, App `issue_435_ak1_…`, CLI `issue_435_ak1_…` | 13.12.2026 ok (Tests) |
| #435/AK2 | Grenzen: der erste und der letzte Monat der Reihe sind gültig, wenn die Rechnung sie annimmt; Prüfung und Rechnung entscheiden für dasselbe Datum gleich (ein Test vergleicht beide an den Rändern). | ☑ | **gilt** (Monats- und Jahresreihe) | [historical_start.rs](../crates/engine/tests/historical_start.rs) `issue_435_ak2_…` | 13.12.2026 ok (Tests) |
| #435/AK3 | Lässt sich die Reihe in der Prüfung nicht laden (z. B. `library:`-Datei fehlt), bleibt die bisherige Meldung; es entsteht kein zweiter Fehler und kein Absturz. | ☑ | **gilt** | [historical_start.rs](../crates/engine/tests/historical_start.rs) `issue_435_ak3_…` | 13.12.2026 ok (Test) |
| #435/AK4 | Bei `source: rolling` entsteht kein Fehler am Startdatum; die Rechnung ist unverändert. | ☑ | **gilt** | [historical_start.rs](../crates/engine/tests/historical_start.rs) `issue_435_ak4_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1829 Rust-Tests grün) |

### #434 evaluate: Suche hält Varianten trotz erfüllter Nebenbedingung für unzulässig

[Issue #434](https://github.com/ingen63/VivaPlan/issues/434) · geschlossen · Umsetzung: ddad10b

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #434/AK1 | Die Grenze mit Marge wird für Wahrscheinlichkeiten auf 0..1 begrenzt: `le`/`lt` nicht unter 0, `ge`/`gt` nicht über 1. Test: fixe Renditen, `ruin le 0.05`, Ruin 0 → `search.feasible: true`. | ☑ | **gilt** (begrenzt wird die Marge; eine Grenze ausserhalb 0..1 bleibt wie erfasst) | [experiment_margin.rs](../crates/engine/tests/experiment_margin.rs) `issue_434_ak1_…`, `experiment::tests::issue_434_ak1_ak3_…` | 13.12.2026 ok (Tests) |
| #434/AK2 | Ein Fall mit vielen Pfaden, bei dem die Marge greift (gemessener Wert zwischen Grenze − Marge × SE und Grenze), bleibt in der Suche unzulässig (Regression der Marge). | ☑ | **gilt** | [experiment_margin.rs](../crates/engine/tests/experiment_margin.rs) `issue_434_ak2_…` (200 Pfade), `experiment::tests::issue_434_ak2_…` | 13.12.2026 ok (Tests) |
| #434/AK3 | Ein Wert, der die Nebenbedingung ohne Marge erfüllt und an der Grenze des Bereichs liegt (Ruin 0 bei `le`/`lt 0.05`, Erfolg 1 bei `ge`/`gt 0.95`), gilt in der Suche als zulässig. `lt 0` selbst bleibt für Ruin 0 verletzt (streng). | ☑ | **gilt** (`lt 0` war vor der Umsetzung als zulässig ausgewiesen: Gleichheit lag auf der Schwelle 1e-12; neu `STRICT_VIOLATION`) | [experiment_margin.rs](../crates/engine/tests/experiment_margin.rs) `issue_434_ak3_…`, `experiment::tests::issue_434_ak1_ak3_…` | 13.12.2026 ok (Tests) |
| #434/AK4 | Die Golden-Dateien der Tests zu `evaluate` bleiben unverändert; ändert sich eine, trägt der Commit `Golden: #Nr`. | ☑ | **gilt** | `git show --stat ddad10b` (keine Golden-Datei), `make test-quiet` | 13.12.2026 ok (Durchsicht, 1821 Rust-Tests grün) |
| #434/AK5 | Mit `budget.margin: 0` fällen Suche und Bestätigung für dieselbe Variante dasselbe Urteil. | ☑ | **gilt** (geprüft mit fixen Renditen: beide Stufen rechnen denselben Pfad) | [experiment_margin.rs](../crates/engine/tests/experiment_margin.rs) `issue_434_ak5_…` | 13.12.2026 ok (Test) |

### #433 Nicht ersetzter Platzhalter {startTxt} in Änderungstexten

[Issue #433](https://github.com/ingen63/VivaPlan/issues/433) · geschlossen · Umsetzung: 75c7f52

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #433/AK1 | Änderungstexte (`plan_set`, `plan_changes`, `plan_apply`, `evaluate` `settings[].text`) enthalten für diese vier Beschriftungen den Simulationsstart des Plans im Format der App (MM.JJJJ) statt `{startTxt}`; fehlt der Start, entfällt die Klammer. | ☑ | **gilt** (`plan_field_label` in `labels.rs`; `plan_changes` liefert keine Texte; `pillar3a.*.balance`, `realestate.properties.*.worth` und `wealth` haben neu eine Bezeichnung) | [edit/tests.rs](../crates/cli/src/mcp/edit/tests.rs) `issue_433_ak1_…`, [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_433_ak1_ak3_…` | 13.12.2026 ok (Tests) |
| #433/AK2 | Ein Test geht über alle Beschriftungen, die `field_label` liefern kann, in allen vier Sprachen und findet keine geschweifte Klammer mit Platzhalter im Ergebnis. | ☑ | **gilt** (fand zusätzlich `{esc}` in `partner.income`, gefüllt mit dem Namen der Person) | [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_433_ak2_…` | 13.12.2026 ok (Tests) |
| #433/AK3 | Das Datum erscheint in allen vier Sprachen als MM.JJJJ. | ☑ | **gilt** | [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_433_ak1_ak3_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1861 Rust-Tests grün) |

### #432 Neue Planung im KI-Server fragt nach Jahresbeträgen, die Felder sind Monatsbeträge

[Issue #432](https://github.com/ingen63/VivaPlan/issues/432) · geschlossen · Umsetzung: fc6a776

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #432/AK1 | Jeder Text in `missing` von `plan_open new` nennt die Einheit des Feldes, wie `describe` sie führt (z. B. «per month»). Test: für jeden Eintrag von `NEEDED` mit Einheit `CHF/month` enthält der Text «per month» und nicht «per year». | ☑ | **gilt** (Einkommen, Lebenshaltung, Sparbeiträge PK pro Monat; beim Einkommen der Hinweis, dass die App den Jahresbetrag zeigt) | [tools/tests.rs](../crates/cli/src/mcp/tools/tests.rs) `issue_432_ak1_ak5_…` | 13.12.2026 ok (Test) |
| #432/AK2 | Der Änderungstext von `plan_set` für ein Feld, das die App pro Jahr zeigt und pro Monat speichert (`flows.income`), nennt die Beschriftung der App («/ Jahr») mit dem Zwölffachen des gespeicherten Werts. Beispiel: 10'000 pro Monat → «… / Jahr: 0 → 120'000». | ☑ | **gilt** (`flows.income` und `partner.income`, konstanter Wert, Zeilen und Punkte; immer das Zwölffache, auch wo die App bei einer Zeile innerhalb eines Jahres weniger Monate nimmt, #342) | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_432_ak2_ak3_…`, [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_432_ak2_…` | 13.12.2026 ok (Tests) |
| #432/AK3 | Ein Verlauf mit konstantem Wert erscheint im Änderungstext als Zahl, nicht als «mode: const, value: 0». | ☑ | **gilt** (seit #436; Test für Einkommen beider Personen, Lebenshaltung, Sparbeiträge PK) | [labels/tests.rs](../crates/engine/src/labels/tests.rs) `issue_432_ak3_…`, [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_432_ak2_ak3_…` | 13.12.2026 ok (Tests) |
| #432/AK4 | Die Beschreibung von `plan_get` und die Server-Anweisungen enthalten den Satz «amounts are per year» nicht mehr und verweisen auf die Einheit je Feld in `describe`. | ☑ | **gilt** (aufgezeichnete Werkzeugliste `mcp-tools.json` nachgeführt) | [tests.rs](../crates/cli/src/mcp/tests.rs) `issue_432_ak4_…` | 13.12.2026 ok (Test) |
| #432/AK5 | Ein Test vergleicht für jeden Eintrag von `NEEDED` die im Text genannte Einheit mit `describe/units.rs`. | ☑ | **gilt** (`CHF/month` → «per month», `CHF/year` → «per year», sonst keines) | [tools/tests.rs](../crates/cli/src/mcp/tools/tests.rs) `issue_432_ak1_ak5_…`, `make test-quiet` | 13.12.2026 ok (Tests, 1872 Rust-Tests grün) |

### #431 Hinweis bei AHV-Rente über der Maximalrente

[Issue #431](https://github.com/ingen63/VivaPlan/issues/431) · geschlossen · Umsetzung: 70c92c9, 2b027f9

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #431/AK1 | Monatsrente über der Maximalrente: Warnung (kein Fehler) am Feld der Rente mit Betrag und Grenze; bei 2'520 warnt 2'521, 2'520 nicht. | ☑ | **gilt** (Code `ahv_above_max`, Feld `pension.ahv.monthly` bzw. `partner.ahv.monthly`) | [tests](../crates/engine/src/validate/tests/issue_431.rs) `issue_431_ak1_…`; e2e #431 AK1, AK5 | 13.12.2026 ok (Test) |
| #431/AK2 | Grenze = `household.ahvCoupleCap` / 1.5 (3'780 → 2'520), folgt dem Plafond; kein neues Feld. | ☑ | **gilt** (Plafond 0: keine Grenze, Fehler des Haushalts) | [tests](../crates/engine/src/validate/tests/issue_431.rs) `issue_431_ak2_…` | 13.12.2026 ok (Test) |
| #431/AK3 | Verglichen wird der eingegebene Betrag vor Zuschlag oder Kürzung; 2'520 mit Aufschub oder Vorbezug warnt nicht. | ☑ | **gilt** | [tests](../crates/engine/src/validate/tests/issue_431.rs) `issue_431_ak3_…` (63, 65, 68, 70) | 13.12.2026 ok (Test) |
| #431/AK4 | Je Person: 3'000 und 2'000 genau eine Warnung; 2 × 2'500 keine. | ☑ | **gilt** | [tests](../crates/engine/src/validate/tests/issue_431.rs) `issue_431_ak4_…` | 13.12.2026 ok (Test) |
| #431/AK5 | Warnung in App, `vivaplan validate` und `plan_validate` mit Beschriftung statt Feldpfad, in vier Sprachen. | ☑ | **gilt** (eine Prüfung für alle; Begriff `term_ahv_monthly`) | [tests](../crates/engine/src/validate/tests/issue_431.rs) `issue_431_ak5_…`; e2e #431 AK1, AK5; `check_i18n.py`, `engine-messages.test.js`; CLI von Hand | 13.12.2026 ok (Test) |
| #431/AK6 | Zahlen gleich, Golden-Dateien unverändert. | ☑ | **gilt** (keine Kappung) | [reference](../crates/engine/tests/reference.rs) `issue_431_ak6_…`; Golden-Tests | 13.12.2026 ok (Test) |
| #431/AK7 | Abschnitt AHV der Hilfe nennt die Warnung. | ☑ | **gilt** (de, en, fr, it) | `crates/app/ui/hilfe/*/10-editor.md`, Punkt «Rente pro Monat bei Bezugsbeginn» | 13.12.2026 ok (Test) |

### #430 Steuern in Teiljahren am Anfang und am Ende der Planung

[Issue #430](https://github.com/ingen63/VivaPlan/issues/430) · geschlossen · Umsetzung: f4da096

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #430/AK1 | Startjahr mit m < 12 Monaten: Steuer(steuerbar × 12/m) × m/12 für Kanton, Gemeinde, Kirche, Bund; Beispiel und Stufentarif. | ☑ | **gilt** (`income_tax_of_year`, Faktor 12/m) | [tests](../crates/engine/tests/part_year_taxes.rs) `issue_430_ak1_…` (Beispiel 1'500, steigender Satz, Zürich mit Kirche) | 13.12.2026 ok (Test) |
| #430/AK2 | Jahresabzüge anteilig (4'000 bei m = 3 → 1'000); Zeile ab einem Monat (#344) nicht doppelt gekürzt. | ☑ | **gilt** (Abzüge nach tatsächlichen Beträgen voll, Säule-3a-Maximum ungekürzt) | [tests](../crates/engine/tests/part_year_taxes.rs) `issue_430_ak2_…`, [Einheit](../crates/engine/src/sim/tests/issue_430.rs) `issue_430_ak2_…`; e2e #131/AK15, #230/AK4 | 13.12.2026 ok (Test) |
| #430/AK3 | Endjahr vor Dezember im letzten Monat veranlagt und mit der offenen Vorjahressteuer bezahlt; Ende Juni → `taxIncome` 3'000. | ☑ | **gilt** | [tests](../crates/engine/tests/part_year_taxes.rs) `issue_430_ak3_…` (Juni, März); `issue_281_ak3_…`, e2e #281/AK3 | 13.12.2026 ok (Test) |
| #430/AK4 | Vermögenssteuer m/12 auf dem Vermögen am Ende des Teiljahres; 500'000 × 0.2 % × 3/12 = 250. | ☑ | **gilt** (Start- und Endjahr) | [tests](../crates/engine/tests/part_year_taxes.rs) `issue_430_ak4_…` | 13.12.2026 ok (Test) |
| #430/AK5 | Kapitalbezüge PK und 3a nicht hochgerechnet; nur wiederkehrende Einkünfte. | ☑ | **gilt** | [tests](../crates/engine/tests/part_year_taxes.rs) `issue_430_ak5_…` | 13.12.2026 ok (Test) |
| #430/AK6 | Einkommen 0 → Steuer 0 ohne NaN; Start im Dezember (m = 1) endlich. | ☑ | **gilt** | [tests](../crates/engine/tests/part_year_taxes.rs) `issue_430_ak6_…` | 13.12.2026 ok (Test) |
| #430/AK7 | Je ein Test: eine Person, Ehepaar mit zwei Personen, Verheiratete allein geplant. | ☑ | **gilt** | [tests](../crates/engine/tests/part_year_taxes.rs) `issue_430_ak1_ak7_location_households` | 13.12.2026 ok (Test) |
| #430/AK8 | Planungen Januar bis Dezember unverändert. | ☑ | **gilt** (Faktor 1, Ergebnis gleich `income_tax`) | `issue_430_ak8_…` (Einheit und Integration), Golden-Tests | 13.12.2026 ok (Test) |
| #430/AK9 | Golden-Dateien ändern sich nur in Start- und Endjahren mit Teiljahr. | ☑ | **gilt** (keine Golden-Planung hat ein Teiljahr, daher keine Änderung; keine Zeile `Golden:` nötig) | `make golden-numbers`: alle Zahlen unverändert | 13.12.2026 ok (Test) |
| #430/AK10 | Hilfe `10-editor.md` (vier Sprachen), `docs/ENTWICKLUNG.md`, `docs/BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** (zusätzlich `50-ergebnisse.md`, `60-referenz.md`, `describe results`) | Durchsicht; `issue_445_ak6_…` | 13.12.2026 ok (Durchsicht) |

### #370 Grenzen der Lebenshaltung ziehen die Amortisation als Wohnkosten ab

[Issue #370](https://github.com/ingen63/VivaPlan/issues/370) · geschlossen · Umsetzung: 218e6b4, Test 9615242

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #370/AK1 | Entscheid festgehalten: Zählt die Amortisation bei den Grenzen als Wohnkosten? | ☑ | **gilt** (nein) | Issue-Kommentar | 01.12.2026 ok (Durchsicht) |
| #370/AK2 | Bei «nein»: Die Grenzen ziehen die Wohnkosten ohne Amortisation ab, in `execute` und `plan_basis` gleich; Test. | ☑ | **gilt** | [living_bounds.rs](../crates/engine/tests/living_bounds.rs) `issue_370_ak2_…`, [buckets_need.rs](../crates/engine/tests/buckets_need.rs) `issue_370_ak2_…` | 01.12.2026 ok (Test, Mutanten) |

### #270 Beta-Token zur einmaligen Aktivierung von App und KI-Paket

[Issue #270](https://github.com/ingen63/VivaPlan/issues/270) · geschlossen · Umsetzung: e642c53 · Entscheide vor der Umsetzung im Issue

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #270/AK1 | Ein mit dem Werkzeug erzeugtes Token mit Einlösefrist in der Zukunft aktiviert die App. Nach dem Neustart erscheint kein Dialog mehr. | ☑ | **gilt** | `beta::tests::issue_270_ak1_…` (2), App `issue_270_ak1_ak10_activate_and_status`, Werkzeug `issue_270_ak1_keygen_issue_check`, e2e `ui-beta.spec.js` AK1 (#270; entfernt mit #426) | 25.11.2026 ok (Tests mit Testschlüssel; die echte App nimmt erst nach `keygen` und eingesetztem Schlüssel Tokens an, [QA.md](QA.md) «Beta-Token») |
| #270/AK2 | Ein Token mit abgelaufener Einlösefrist wird beim Einlösen abgelehnt. Die Meldung sagt, dass ein neues Token nötig ist. | ☑ | **gilt** | `beta::tests::issue_270_ak2_…`, App `issue_270_ak2_ak3_refused_tokens`, e2e AK2 (#270) | 25.11.2026 ok (Tests) |
| #270/AK3 | Ein verändertes Token (ein Zeichen geändert) und ein Token mit fremdem Schlüssel werden abgelehnt. | ☑ | **gilt** (jede Stelle einzeln geändert; Platzhalter-Schlüssel nimmt nichts an) | `beta::tests::issue_270_ak3_…` (3), App `issue_270_ak2_ak3_refused_tokens`, e2e AK3 (#270) | 25.11.2026 ok (Tests) |
| #270/AK4 | Ohne Aktivierung ist in der App nur der Dialog «Beta-Token eingeben» erreichbar: kein Öffnen, Anlegen oder Rechnen einer Planung. | ☑ | **gilt** (Dialog vor dem Laden der Startplanung; Menü, Tastenkürzel, «Datei öffnen» gesperrt; Entwicklungsserver frei, Testzugang `#beta`) | e2e AK4 (#270), `devserver::tests::issue_270_ak4_…` | 25.11.2026 ok (Tests); in der echten App von Hand: [QA.md](QA.md) «Beta-Token» Schritt 1 |
| #270/AK5 | Eine vorhandene Aktivierung läuft weiter, auch wenn die Einlösefrist ihres Tokens vorbei ist (Uhr nach der Frist). Es erscheint weder ein Dialog noch ein Hinweis. | ☑ | **gilt** (Status prüft nur die Signatur) | `beta::tests::issue_270_ak5_activation_outlives_the_deadline` | 25.11.2026 ok (Test) |
| #270/AK6 | Ein Update auf eine neuere Version übernimmt die Aktivierung ohne neue Eingabe. | ☑ | **gilt** (Aktivierung im Datenordner der App, nicht im Paket) | [QA.md](QA.md) «Beta-Token» Schritt 5 | 01.12.2026 ok (von Hand: Update beta.3 → beta.4 unter macOS, kein Dialog; Mensch) |
| #270/AK7 | `vivaplan mcp` läuft ohne Token, wenn die App schon aktiviert ist. | ☑ | **gilt** | MCP `issue_270_ak7_…`, `mcpb.py check` | 25.11.2026 ok (Tests) |
| #270/AK8 | Ohne Aktivierung aktiviert `vivaplan mcp` mit einem gültigen Token aus dem Installationsfeld. Danach startet auch die App ohne Dialog. | ☑ | **gilt** (`user_config.beta_token`, Text, freiwillig, verdeckt; `--beta-token=…`) | MCP `issue_270_ak8_…`, [test_mcpb.py](../tools/test_mcpb.py) `issue_270_ak8_…` (2), `mcpb.py check --beta-token` auf lokal gebautem Paket | 28.11.2026 ok (Tests; von Hand: Token im Installationsfeld, App startet ohne Dialog) |
| #270/AK9 | Ohne Aktivierung und ohne einlösbares Token beantwortet `vivaplan mcp` jeden Aufruf mit einer verständlichen Fehlermeldung und bricht nicht stumm ab. | ☑ | **gilt** (`initialize`, `tools/list`, `ping` gehen weiter) | MCP `issue_270_ak9_…`, `test_mcpb.py` `issue_270_ak8_ak9_…` | 25.11.2026 ok (Tests) |
| #270/AK10 | «Über VivaPlan» zeigt das Kürzel und das Datum der Aktivierung. | ☑ | **gilt** | App `issue_270_ak1_ak10_…`, e2e AK1, AK10 (#270) | 25.11.2026 ok (Tests) |
| #270/AK11 | Tests verwenden einen eigenen Testschlüssel. Der echte private Schlüssel kommt weder im Code noch in Tests oder im Repository vor. | ☑ | **gilt** (`TEST_SEED`; Debug-Build mit `VIVAPLAN_BETA_TEST_KEY`; `keygen` schreibt nicht ins Repository; `.gitignore`) | `beta::tests::issue_270_ak11_…` (2), Werkzeug `issue_270_ak1_…` | 25.11.2026 ok (Tests, Durchsicht) |
| #270/AK12 | Hilfe, README (Installation) und `docs/BESCHREIBUNG.md` beschreiben Aktivierung und Einlösefrist. Neue Texte stehen als Schlüssel in `de.json`. | ☑ | **gilt** | Hilfe `@beta` und `@ref-mcp` in 4 Sprachen, 4 README, `make ui-texts`, `make i18n-check`, App `help`-Tests | 25.11.2026 ok (Durchsicht, Prüfläufe) |

### #309 Automatische Updates mit Zustimmung beim ersten Start

[Issue #309](https://github.com/ingen63/VivaPlan/issues/309) · geschlossen · Umsetzung: 12a1d03

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #309/AK1 | Frage beim ersten Start nach der Beta-Aktivierung mit «Ja»/«Nein», nennt die übertragenen Daten, nur einmal. | ☑ | **gilt** | [ui-update.spec.js](../e2e/ui-update.spec.js) AK1 (#309) | 27.11.2026 ok (Test; in der echten App von Hand offen) |
| #309/AK2 | Wahl im Reiter «Allgemein» änderbar; bestehende Installationen einmal gefragt. | ☑ | **gilt** (fehlender Schlüssel `updateCheck` = nicht gefragt) | [ui-update.spec.js](../e2e/ui-update.spec.js) AK2, AK4 (#309) | 27.11.2026 ok (Test) |
| #309/AK3 | Mit «Ja» Suche bei jedem Start, Version und Änderungen mit «Jetzt installieren»/«Später», Neustart nach Installation. | ☑ | **gilt** im Ablauf | `update.rs` `issue_309_ak3_…`; [ui-update.spec.js](../e2e/ui-update.spec.js) AK3 (#309) | 01.12.2026 ok: echtes Update beta.3 → beta.4 unter macOS (Mensch); Ablauf und «Später» per Test; Windows/Linux nicht von Hand |
| #309/AK4 | Ohne Zustimmung nie Netzwerk; Test belegt es. | ☑ | **gilt** | `update.rs` `issue_309_ak4_…`, `main.rs` `issue_309_ak4_commands_…`, `csp.rs` `issue_309_ak4_…`, `test_check_network_free.py` | 27.11.2026 ok (Tests) |
| #309/AK5 | Ohne Internet oder bei Serverfehler normaler Start ohne Meldung, Fehler im Protokoll. | ☑ | **gilt** | `update.rs` `issue_309_ak5_…` | 27.11.2026 ok (Test; WLAN aus von Hand offen) |
| #309/AK6 | Updates signiert; ungültige Signatur wird nicht installiert, Hinweis nennt Grund. | ☑ | **gilt** im Code | `update.rs` `issue_309_ak6_…` | 01.12.2026 ok (Code; gültige Signatur beim echten Update ok; Entscheid des Menschen: Prüfung im Code genügt, QA.md «Updates» Schritt 6 entfällt) |
| #309/AK7 | Rechenkern, Kommandozeile, `vivaplan mcp` ohne Netzwerk. | ☑ | **gilt** | `make network-free`, `test_check_network_free.py` `test_309_ak7_…` | 27.11.2026 ok (Prüflauf) |
| #309/AK8 | Netzwerkregel in BESCHREIBUNG, README, CLAUDE.md, Hilfe Datenschutz nennt die Ausnahme. | ☑ | **gilt** | – | 27.11.2026 ok (Durchsicht) |
| #309/AK9 | Texte in i18n (4 Sprachen); Hilfe Einstellungen und Datenschutz nachgeführt. | ☑ | **gilt** | `make ui-texts`, `make i18n-check`, `help.rs` | 27.11.2026 ok (Prüfläufe, Durchsicht) |
| #309/AK10 | Release erzeugt Manifest und Signaturen für drei Plattformen; QA.md mit Prüfliste. | ☑ | **gilt** | `test_update_manifest.py`, `actionlint` | 28.11.2026 ok: Release v1.0.0-beta.3 mit `latest.json` (darwin-aarch64, linux-x86_64, windows-x86_64, je mit Signatur) und `.sig`-Dateien; Prüfliste QA.md «Updates» (das Update von der Vorversion gehört zu AK3/AK6) |

### #358 macOS: App aus der DMG gilt als beschädigt, weil das Bundle nicht signiert ist

[Issue #358](https://github.com/ingen63/VivaPlan/issues/358) · geschlossen · Umsetzung: aa63f14

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #358/AK1 | `tauri.conf.json` signiert das Bundle unter macOS ad hoc (`signingIdentity: "-"`); Ressourcen und `Info.plist` von der Signatur erfasst. | ☑ | **gilt** | [tauri.conf.json](../crates/app/tauri.conf.json), `pakete.yml` (`codesign -dv`) | 01.12.2026 ok (Code; Mensch) |
| #358/AK2 | `pakete.yml` prüft das `.app` aus `.dmg` und `.app.tar.gz` mit `codesign --verify --deep --strict` und bricht bei Fehler ab. | ☑ | **gilt** | [pakete.yml](../.github/workflows/pakete.yml) | 01.12.2026 ok (Durchsicht) |
| #358/AK3 | Die Kommandozeile im Bundle ist mitsigniert und läuft (#206/AK1 grün). | ☑ | **gilt** | `codesign --deep` im Workflow | 01.12.2026 ok (Mensch) |
| #358/AK4 | Von Hand: Das im Browser geladene `.dmg` zeigt nicht mehr «beschädigt», Start mit «Dennoch öffnen». | ☑ | **gilt** | [QA.md](QA.md) | 01.12.2026 ok (von Hand; Mensch) |
| #358/AK5 | README, `docs/BESCHREIBUNG.md` und Hilfe beschreiben den Ablauf, mit `xattr` bis beta.4. | ☑ | **gilt** | README «Installation», BESCHREIBUNG | 01.12.2026 ok (Durchsicht; Mensch) |

### #359 Tragbarkeit beim Kauf rechnet die Nebenkosten ohne Teuerung

[Issue #359](https://github.com/ingen63/VivaPlan/issues/359) · geschlossen · Umsetzung: 0ebcf44

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #359/AK1 | Beim Kauf zählen erfasste Nebenkosten mit Teuerung, wenn die Liegenschaft sie mit Teuerung führt (wie bei der Erneuerung). | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_359_ak1_…` | 01.12.2026 ok (Test) |
| #359/AK2 | Nebenkosten ohne Teuerung rechnen unverändert. | ☑ | **gilt** | [sim_rules.rs](../crates/engine/tests/sim_rules.rs) `issue_359_ak2_…` | 01.12.2026 ok (Test) |
| #359/AK3 | Ändern sich Golden-Dateien, ist das im Commit begründet. | ☑ | **gilt** (keine Golden-Datei geändert) | `make test-quiet` | 01.12.2026 ok (Prüflauf) |

### #429 Aufteilung des Vermögens auf Cash, Obligationen und Aktien im KI-Server

[Issue #429](https://github.com/ingen63/VivaPlan/issues/429) · geschlossen · Umsetzung: 4760c41

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #429/AK1 | Jede Jahreszeile von `result_get` `view: yearly` enthält `cash`, `bonds`, `stocks` des letzten Monats der Zeile; Summe = `liquid` (< 0.01); ohne Anlagen drei Nullen. | ☑ | **gilt** (Felder in `YearRow`, `digest.rs`) | [year_buckets.rs](../crates/engine/tests/year_buckets.rs) «issue_429_ak1_…», `mcp/tools/tests.rs` «issue_429_ak1_ak4_…» | 13.12.2026 ok (Test) |
| #429/AK2 | Mit `real: true` Nominalwert durch Preisindex desselben Monats; Summe = reales `liquid`. | ☑ | **gilt** | [year_buckets.rs](../crates/engine/tests/year_buckets.rs) «issue_429_ak2_…» | 13.12.2026 ok (Test) |
| #429/AK3 | Summe stimmt auch bei aufgebrauchtem Vermögen; festgelegt, ob Töpfe negativ werden; kein NaN; Engine-Test mit Lauf, der das Vermögen aufbraucht. | ☑ | **gilt** (Festlegung im Issue: Fehlbetrag als negatives Cash, Obligationen und Aktien 0; auch «3-Topf») | [year_buckets.rs](../crates/engine/tests/year_buckets.rs) «issue_429_ak3_…» | 13.12.2026 ok (Test) |
| #429/AK4 | Werte entsprechen den Monatsdaten des Diagramms für denselben Lauf (Einzellauf oder Perzentil); Rust-Test gegen `MonthRecord`. | ☑ | **gilt** (Diagramm «Liquides Vermögen nach Anlage» zeichnet aus `records[].cash/bonds/stocks`) | «issue_429_ak1_ak4_…» in [year_buckets.rs](../crates/engine/tests/year_buckets.rs) (Einzellauf) und `crates/cli/src/mcp/tools/tests.rs` (Perzentile 5 und 50) | 13.12.2026 ok (Test) |
| #429/AK5 | `describe` nennt die drei Felder mit den Namen der App und der Einheit; Test auf die Ausgabe. | ☑ | **gilt** (Eintrag `cash, bonds, stocks` in `results.yearly`; Umrechnung in `results.real`) | [describe_results.rs](../crates/engine/tests/describe_results.rs) «issue_429_ak5_…» | 13.12.2026 ok (Test) |
| #429/AK6 | Bestehende Felder unverändert; Golden-Dateien nur um die drei Schlüssel. | ☑ | **gilt** (Golden-Dateien enthalten keine Jahreszeilen, unverändert) | `make golden-numbers` (alle Zahlen, Schlüssel unverändert), `make test-quiet` 1917 grün | 13.12.2026 ok (Test) |
| #429/AK7 | Hilfe `60-referenz.md` (de, en, fr, it) und `docs/BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** | Durchsicht der Zeile `result_list`, `result_get` und des Abschnitts `describe` | 13.12.2026 ok (Durchsicht) |

### #427 Skill über den KI-Server ausliefern (Skills over MCP)

[Issue #427](https://github.com/ingen63/VivaPlan/issues/427) · geschlossen · Umsetzung: a85ad0e · Kriterien AK2, AK3, AK4, AK8 nach dem Abgleich mit der Spezifikation (AK1) per Kommentar angepasst; AK10 am 16.12.2026 nach dem Handtest per Kommentar angepasst

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #427/AK1 | Feldnamen, Methoden, Fehlercodes und Fassung vor der Umsetzung mit der Spezifikation abgeglichen; Abweichungen als Kommentar, Kriterien angepasst. | ☑ | **gilt** | kein Test (Kommentar im Issue) | 10.12.2026 ok (Kommentar mit Abgleich und angepassten Kriterien) |
| #427/AK2 | Fassung 2026-07-28 vollständig unterstützt (discover, `_meta`, `resultType`, Fehlercodes, Rückfrage als `input_required`, Werkzeuge wie mit 2025-11-25). | ☑ | **gilt** (in diesem Issue, Entscheid des Menschen) | `mcp::modern::tests::issue_427_ak2_…` (4), [mcp_modern.rs](../crates/cli/tests/mcp_modern.rs) `issue_427_ak2_…` (2) | 10.12.2026 ok (Tests: plan_open, simulation_run mit Fortschritt und Abbruch, evaluate, plan_save mit Ablehnen, Annehmen, fremdem Zustand) |
| #427/AK3 | Bei Fassung 2026-07-28 meldet der Server Erweiterung und `resources`; `skills/list` liefert genau die Skill `vivaplan` mit Frontmatter und Manifest. | ☑ | **gilt** (Auslöser allein die Fassung) | `mcp::modern::tests::issue_427_ak2_ak3_discover`, `…_ak3_ak4_skill_methods`, `mcp::skills::tests::issue_427_ak3_…`, [mcp_modern.rs](../crates/cli/tests/mcp_modern.rs) `issue_427_ak3_ak4_ak7_…` | 10.12.2026 ok (Tests) |
| #427/AK4 | `skills/get` und `resources/read` liefern den Text; SHA-256 und Grösse stimmen; Frontmatter gültig (`name` `vivaplan`, `description` ≤ 1024). | ☑ | **gilt** | `mcp::skills::tests::issue_427_ak4_…` (2), `mcp::sha256::tests::issue_427_ak4_…` (Prüfwerte FIPS 180-4) | 10.12.2026 ok (Tests) |
| #427/AK5 | Eigene Fassung der Skill: nur Werkzeuge des Servers, kein Aufruf der Kommandozeile, Worte der App. | ☑ | **gilt** | `mcp::skills::tests::issue_427_ak5_…` | 10.12.2026 ok (Test; zusätzlich: jedes Werkzeug ist genannt) |
| #427/AK6 | Regeln zu Datenschutz, Beratung und Plantexten lauten in `INSTRUCTIONS` und Skill gleich. | ☑ | **gilt** | `mcp::skills::tests::issue_427_ak6_…` | 10.12.2026 ok (Test, vier Sätze) |
| #427/AK7 | Mit älterer Fassung `initialize` unverändert, `skills/list` -32601, bestehende MCP-Tests grün. | ☑ | **gilt** | `mcp::modern::tests::issue_427_ak7_…`, [mcp_modern.rs](../crates/cli/tests/mcp_modern.rs) `issue_427_ak3_ak4_ak7_…`, `make test-quiet` | 10.12.2026 ok (Tests, 1763 grün) |
| #427/AK8 | Fremde und unbekannte URIs geben -32602 mit der gültigen URI; Skill eingebaut, kein Dateizugriff, kein Netz. | ☑ | **gilt** | `mcp::skills::tests::issue_427_ak8_…`, `mcp::modern::tests::issue_427_ak8_…`, `make network-free` | 10.12.2026 ok (Tests; `include_str!`) |
| #427/AK9 | Skill lesbar auch gesperrt (#270) und schreibgeschützt. | ☑ | **gilt** | `mcp::modern::tests::issue_427_ak9_…` | 10.12.2026 ok (Test, drei Zustände) |
| #427/AK10 | Handtest mit Claude Code ≥ 2.1.331 über `vivaplan mcp`: Skill `vivaplan` des Servers in der Skill-Liste der Sitzung (`<Servername>:vivaplan`), lässt sich laden. | ☑ | **gilt** | Prüfliste [QA.md](QA.md) «Prüfung von Hand: Skill über den KI-Server (#427)» | 16.12.2026 ok von Hand über `vivaplan mcp` (`vivaplan:vivaplan` geladen); Weg über `.mcpb` ausgelagert nach #461 (Claude Desktop fragt keine Skills an) |
| #427/AK11 | Hilfe, `BESCHREIBUNG.md`, `ENTWICKLUNG.md`, `TESTS.md` nachgeführt; `make ui-texts` und Hilfeprüfung grün; `vivaplan-skill` bleibt. | ☑ | **gilt** | `make ui-texts`, `vivaplan-app::help`, `tools/check_i18n.py`, Durchsicht 4 Sprachen | 10.12.2026 ok (dazu Konzept «VivaPlan in Claude (MCP)» und QA.md) |

### #321 Ein-Klick-Paket für Claude Desktop (.mcpb) auch für Windows und Linux

[Issue #321](https://github.com/ingen63/VivaPlan/issues/321) · geschlossen · Umsetzung: 3d8aacf · Annahmen im Issue-Kommentar (Starter `vivaplan-mcpb.exe` statt `vivaplan.exe` seit #383, kein Linux-Paket); AK3 am 16.12.2026 per Kommentar angepasst (Linux ausgelagert nach #462)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #321/AK1 | Versions-Tag legt `VivaPlan_<Version>_x64.mcpb` bei, mit Windows-Programm, `platforms` `["win32"]`. | ☑ | **gilt** (Programm ist seit #383 der Starter `server/vivaplan-mcpb.exe`) | [test_mcpb.py](../tools/test_mcpb.py) `test_issue_321_ak1_ak2_windows_package_passes_the_check`, `…_windows_run_builds_and_checks_the_package` | 16.12.2026 ok (Lauf «Installationspakete» zu v1.0.0-rc.3 vom 13.12.2026 erfolgreich; `VivaPlan_1.0.0-rc.3_x64.mcpb` im Release) |
| #321/AK2 | `tools/mcpb.py check` prüft das Windows-Paket im Windows-Lauf; Fehler bricht den Lauf ab. | ☑ | **gilt** (ohne Beta-Aktivierung seit #426) | `test_issue_321_ak1_ak2_…` (2), Schritt «Ein-Klick-Paket für Claude Desktop unter Windows» in `pakete.yml` | 16.12.2026 ok (Schritt «Ein-Klick-Paket für Claude Desktop unter Windows» im Lauf zu v1.0.0-rc.3 grün: `build --platform win32`, `check`) |
| #321/AK3 | Kein Linux-Paket in diesem Issue; Linux in #462 (AK3 am 16.12.2026 per Kommentar angepasst: Claude Desktop für Linux ist inzwischen Beta). | ☑ | **gilt** (neue Fassung) | `test_issue_321_ak1_ak2_ak3_windows_run_builds_and_checks_the_package` (kein Linux), e2e «Package for Claude Desktop per platform (#321)» AK5 (Linux ohne Hinweis) | 16.12.2026 ok (kein Linux-Paket, kein Hinweis unter Linux; Auslagerung im Kommentar) |
| #321/AK4 | macOS-Paket unverändert, bestehende Tests in `tools/test_mcpb.py` laufen. | ☑ | **gilt** | `test_issue_321_ak4_macos_package_unchanged`, alle 24 Tests in `tools/test_mcpb.py` | 12.12.2026 ok (Tests); Häkchen offen wie AK3 |
| #321/AK5 | «Mit KI verbinden» nennt das Paket der eigenen Plattform; ohne Paket kein Hinweis. | ☑ | **gilt** | [ui-ki.spec.js](../e2e/ui-ki.spec.js) «Package for Claude Desktop per platform (#321)» AK5 (3) | 12.12.2026 ok (e2e: Windows x64, macOS aarch64, Linux ohne Hinweis); Häkchen offen wie AK3 |
| #321/AK6 | Unit-Tests: Plattform, Dateiname, Programmname je Plattform; falsche Plattform oder fehlendes Programm abgewiesen. | ☑ | **gilt** | `test_issue_321_ak6_…` (2), `crates/mcpb` `issue_321_ak1_windows_places` | 12.12.2026 ok (Tests); Häkchen offen wie AK3 |
| #321/AK7 | Hilfe (`60-referenz.md`, 4 Sprachen), `BESCHREIBUNG.md` und `ai.claudeDesktop.mcpb` nennen die Pakete je Plattform. | ☑ | **gilt** | `make ui-texts`, `node --test e2e/unit/`, Durchsicht | 12.12.2026 ok (dazu `ENTWICKLUNG.md`, `QA.md`); Häkchen offen wie AK3 |

### #467 Abnahme vor 1.0: Hilfe, README und Oberfläche nach #341, #52, #54, #424 nachführen

[Issue #467](https://github.com/ingen63/VivaPlan/issues/467) · geschlossen · umgesetzt in d66e06a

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
| #467/AK9 | (Mensch) Zeilen zu #11, #42, #50, #52, #54, #69, #76, #90 erneut prüfen. | ☑ | **gilt** | – | 20.12.2026 ok (Handprüfung) |

### #468 Abnahme-App übernimmt Altdaten der alten Kennung

[Issue #468](https://github.com/ingen63/VivaPlan/issues/468) · geschlossen · Umsetzung: d6d4dfc

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #468/AK1 | Übernahme nur bei `ch.vivaplan-app.desktop`; bei jeder anderen Kennung wird nichts kopiert und nichts in den Altordner geschrieben. | ☑ | **gilt** | `issue_468_ak1_ak3_other_identifier_copies_nothing` | 18.12.2026 ok (Test) |
| #468/AK2 | Bei der Produktkennung wird weiter übernommen (Attrappen-Ordner); zweite Übernahme überschreibt nichts. | ☑ | **gilt** | `issue_468_ak2_product_identifier_takes_over_once`, `issue_468_product_identifier_matches_tauri_conf` | 18.12.2026 ok (Test) |
| #468/AK3 | Datenordner der Abnahme-Kennung enthält nach dem Start keine kopierten Dateien. | ☑ | **gilt** | `issue_468_ak1_ak3_other_identifier_copies_nothing` | 18.12.2026 ok (Test; echter App-Start nicht geprüft) |

### #469 Hinweis zur Cash-Reserve erscheint bei selbst gespeicherter Planung

[Issue #469](https://github.com/ingen63/VivaPlan/issues/469) · geschlossen · Umsetzung: 9443f26

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #469/AK1 | Der Dialog erscheint nur bei Planungen aus der Zeit vor #74 (ohne das Feld `withdrawal.buckets.reserveMonths` in der Datei). | ☑ | **gilt** | [ui-optimierung.spec.js](../e2e/ui-optimierung.spec.js) «#469/AK1, AK2» (Feld vorhanden: kein Dialog), «#74/AK1, AK5» (Feld fehlt: Dialog) | 18.12.2026 ok (e2e) |
| #469/AK2 | Eine neu erstellte Planung mit Guardrails, gespeichert und wieder geöffnet, zeigt keinen Dialog. | ☑ | **gilt** | «#469/AK1, AK2» (Plan aus dem Editorzustand, der `normalize` durchlaufen hat) | 18.12.2026 ok (e2e; echtes Speichern über die App nicht bedient) |
| #469/AK3 | Eine ältere Planung ohne das Feld und mit Reserve ungleich 3 Monaten zeigt ihn weiterhin einmal. | ☑ | **gilt** | «#74/AK1, AK5», «#74/AK2», «#74/AK4», «#18 … notice on loading» (Datei ohne Feld) | 18.12.2026 ok (e2e) |

### #470 Deutsche Reste in en, fr, it (Säule-3a-Vorschau, Steuer-Quellen)

[Issue #470](https://github.com/ingen63/VivaPlan/issues/470) · geschlossen · Umsetzung: 89507aa

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #470/AK1 | Vorschauzeile Säule 3a (alle Varianten) und Quellenzeile Steuern sind in en, fr, it übersetzt. | ☑ | **gilt** | [ui-sprache-reste.spec.js](../e2e/ui-sprache-reste.spec.js) AK1, AK2 (en, fr, it) | 18.12.2026 ok (e2e) |
| #470/AK2 | Ein Test prüft die zur Laufzeit zusammengesetzten Texte in en/fr/it auf deutsche Wörter. | ☑ | **gilt** | ui-sprache-reste.spec.js (Säule, Steuer, Auszahlung, Hypothek, Gemeinde, Verordnung) | 18.12.2026 ok (e2e) |
| #470/AK3 | `make ui-texts` bleibt grün. | ☑ | **gilt** | `make ui-texts` | 18.12.2026 ok |

### #471 Kaufdatum einer neuen Immobilie enthält «—» als Wert

[Issue #471](https://github.com/ingen63/VivaPlan/issues/471) · geschlossen · Umsetzung: 971788d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #471/AK1 | Das Feld ist leer und zeigt einen Platzhalter (MM.JJJJ); Tippen von «06.2010» ergibt «06.2010». | ☑ | **gilt** | [ui-kaufdatum.spec.js](../e2e/ui-kaufdatum.spec.js) AK1 | 18.12.2026 ok (e2e) |
| #471/AK2 | Leer gilt als «kein Kaufdatum», nicht als ungültig, und bleibt nach Speichern und Öffnen leer. | ☑ | **gilt** | ui-kaufdatum.spec.js AK2 | 18.12.2026 ok (e2e) |
| #471/AK3 | Bestehende Planungen laden unverändert. | ☑ | **gilt** | ui-kaufdatum.spec.js AK3, `ui-gespeichert.spec.js`, `ui-eingaben.spec.js`, `ui-planung.spec.js` | 18.12.2026 ok (e2e) |

### #472 «In Planung übernehmen» fragt vor der Übernahme nach

[Issue #472](https://github.com/ingen63/VivaPlan/issues/472) · geschlossen · Umsetzung: 32a9f9d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #472/AK1 | Vor der Übernahme erscheint eine Rückfrage mit der Liste der Änderungen in den Texten der App. | ☑ | **gilt** | [ui-uebernahme.spec.js](../e2e/ui-uebernahme.spec.js) AK1; angepasste Tests in `ui-optimierung.spec.js` | 18.12.2026 ok (e2e) |
| #472/AK2 | «Abbrechen» ändert nichts und setzt keine Markierung «ungespeichert». | ☑ | **gilt** | ui-uebernahme.spec.js AK2 | 18.12.2026 ok (e2e) |
| #472/AK3 | «Übernehmen» lässt sich mit Rückgängig zurücknehmen. | ☑ | **gilt** | ui-uebernahme.spec.js AK3 | 18.12.2026 ok (e2e; Ergebnis synthetisch, keine echte Optimierung) |

### #473 «Vergleichen» bleibt ohne Erklärung inaktiv

[Issue #473](https://github.com/ingen63/VivaPlan/issues/473) · geschlossen · Umsetzung: f62f407

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #473/AK1 | Ein sichtbarer Text (nicht nur Tooltip) nennt den Grund, wenn Ergebnisse gewählt sind, die sich nicht vergleichen lassen. | ☑ | **gilt** | [ui-vergleichen-grund.spec.js](../e2e/ui-vergleichen-grund.spec.js) | 18.12.2026 ok (e2e) |
| #473/AK2 | Der Text steht in de, en, fr, it. | ☑ | **gilt** | ui-vergleichen-grund.spec.js (4 Sprachen), `make ui-texts` | 18.12.2026 ok (e2e) |
| #473/AK3 | Test für Optimierung und Strategievergleich. | ☑ | **gilt** | ui-vergleichen-grund.spec.js; Strategievergleiche sind gespeicherte Optimierungen (kind optimization), daher gleiche Bedingung; ui-optimierung AK6 unverändert grün | 18.12.2026 ok (e2e; Markierung synthetisch gesetzt) |

### #474 Datei gilt nach reiner Simulation als «ungespeichert»

[Issue #474](https://github.com/ingen63/VivaPlan/issues/474) · geschlossen · Umsetzung: b17dc07

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #474/AK1 | Simulieren, Optimieren und Strategievergleich ändern die Markierung nicht. | ☑ | **gilt** | [ui-ungespeichert.spec.js](../e2e/ui-ungespeichert.spec.js) AK1, AK3 (Simulation, Optimierung, Vergleich) | 18.12.2026 ok (e2e) |
| #474/AK2 | Eine echte Änderung setzt sie weiterhin; Rückgängig bis zum Speicherstand löscht sie. | ☑ | **gilt** | ui-ungespeichert.spec.js AK2 | 18.12.2026 ok (e2e) |
| #474/AK3 | Test für Simulation und Optimierung. | ☑ | **gilt** | ui-ungespeichert.spec.js | 18.12.2026 ok (e2e) |

### #475 Beschriftung «ab Simulationsstart» überlappt das Feld Gemeinde

[Issue #475](https://github.com/ingen63/VivaPlan/issues/475) · geschlossen · Umsetzung: c3b6382

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #475/AK1 | Keine Überlappung in de, en, fr, it bei Fensterbreite 1100 und 1440. | ☑ | **gilt** | [ui-steuern-layout.spec.js](../e2e/ui-steuern-layout.spec.js) (8 Fälle); ohne die Korrektur schlagen 5 davon fehl, `ui-textfit`, `ui-steuern`, `ui-darstellung` grün | 18.12.2026 ok (e2e, gemessen; nicht mit blossem Auge in der App) |
| #475/AK2 | Playwright-Test prüft, dass sich die Rechtecke nicht schneiden. | ☑ | **gilt** | ui-steuern-layout.spec.js (Zeilenrechtecke des Texts gegen das Feld «Gemeinde») | 18.12.2026 ok (e2e) |

### #476 Erfolgsquote zeigt 100 %, obwohl ein Lauf scheitert

[Issue #476](https://github.com/ingen63/VivaPlan/issues/476) · geschlossen · Umsetzung: 3e177d0

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #476/AK1 | Die Quote wird nie als 100 % angezeigt, solange mindestens ein Lauf scheitert (stattdessen «>99.9 %»), und nie als 0 %, solange ein Lauf gelingt. | ☑ | **gilt** | `e2e/unit/util.test.js` AK1, AK3 (`runShareTxt`) | 18.12.2026 ok (Unit) |
| #476/AK2 | Die Regel gilt in Übersicht, Vergleich, Optimierung und Strategievergleich. | ☑ | **gilt** | `e2e/unit/util.test.js` AK2 (kein `pctTxt` mehr auf Quote, Ruin, Notverkauf-Anteil); e2e `ui-vergleich`, `ui-ergebnisse`, `ui-gespeichert`, `ui-optimierung` grün | 18.12.2026 ok (Unit, e2e; Anzeige nicht von Hand mit 9'999 von 10'000 Läufen geprüft) |
| #476/AK3 | Test mit 9'999 von 10'000 Läufen und mit 100 Läufen (99 % bleibt «99 %»). | ☑ | **gilt** | `e2e/unit/util.test.js` AK1, AK3 | 18.12.2026 ok (Unit) |

### #477 Parameter-Reiter: Meilensteine ohne Namen, uneinheitliche Grenzen-Texte

[Issue #477](https://github.com/ingen63/VivaPlan/issues/477) · geschlossen · Umsetzung: 9db7297

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #477/AK1 | Jede Meilenstein-Zeile zeigt einen Namen (Ersatzname, wenn keiner da ist). | ☑ | **gilt** | [ui-parameter.spec.js](../e2e/ui-parameter.spec.js) AK1 | 18.12.2026 ok (e2e) |
| #477/AK2 | Regel: Wert 0 heisst «0 %», fehlender Wert «keine»; gilt für alle Strategien in Tooltip und Parametervergleich; Test je Strategie. | ☑ | **gilt** | ui-parameter.spec.js AK2 (Guardrails, 3-Topf mit Guardrails, Fixe Rate, VPW, Endowment, Eigene Regel); `ui-vergleich`, `ui-ergebnisse`, `ui-planung`, `ui-optimierung` grün | 18.12.2026 ok (e2e; ohne die Korrektur schlagen die Fälle fehl) |

### #478 Säule-3a-Einzahlung läuft über das Ende des Erwerbseinkommens hinaus

[Issue #478](https://github.com/ingen63/VivaPlan/issues/478) · geschlossen · Umsetzung: 2894c09

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #478/AK1 | Einzahlungen enden mit dem Erwerbseinkommen der Person (letzter Monat mit Einkommen); danach keine mehr. Regel für das Teiljahr wird im Issue-Kommentar festgehalten. | ☑ | **gilt** | `issue_478_ak1_contributions_end_with_the_earned_income`, `issue_478_ak1_income_until_the_end_of_the_pillar_3a_keeps_the_contributions`, `issue_478_ak1_plan_without_earned_income_is_unchanged` (crates/engine/tests/pillar3a_contribution_end.rs) | 18.12.2026 ok (Test); Regel im Issue-Kommentar |
| #478/AK2 | Gilt je Person und in Simulation, Optimierung, CLI und KI-Server; die Prüfung nennt die Kürzung. | ☑ | **gilt** | `issue_478_ak2_the_check_names_the_cut`; Rechenkern gemeinsam für App, Optimierung, CLI und KI-Server (je Konto der Person) | 18.12.2026 ok (Test Rechenkern; CLI und KI-Server nicht einzeln ausgeführt; Zweipersonen-Fall nicht eigens getestet) |
| #478/AK3 | Regressionstest im Rechenkern; Golden nur mit Begründung (`Golden: #Nr …`). | ☑ | **gilt** | Tests oben; alle Golden-Dateien unverändert (1549 Rechenkern-Tests grün), daher keine `Golden:`-Zeile; Meldungsbeispiel `validate-messages.txt` +1 Zeile (`Test:`-Zeile im Commit) | 18.12.2026 ok (Test) |
| #478/AK4 | Hilfe, BESCHREIBUNG und Spezifikation nachgeführt. | ☑ | **gilt** | `hilfe/de/10-editor.md`, `docs/BESCHREIBUNG.md`, `docs/ENTWICKLUNG.md`; Meldungstext in de, en, fr, it (`make ui-texts`) | 18.12.2026 ok (Durchsicht; Hilfe nur de) |

### #479 Job english rot: deutsche Oberflächentexte und ${lang} in Testnamen

[Issue #479](https://github.com/ingen63/VivaPlan/issues/479) · geschlossen · Umsetzung: f0fa7e6

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #479/AK1 | Platzhalter `${…}` in Testnamen von JS-Tests zählen bei der Sprachprüfung nicht als Text (Test in `tools/test_check_english.py`). | ☑ | **gilt** | `test_issue_479_ak1_template_placeholders_in_test_names` (tools/test_check_english.py) | 18.12.2026 ok (Test) |
| #479/AK2 | Die drei Testnamen mit zitierten deutschen Oberflächentexten tragen die Markierung `check-english: allow (UI text)`. | ☑ | **gilt** | ui-parameter.spec.js:28, ui-steuern-layout.spec.js:5, ui-uebernahme.spec.js:44 | 18.12.2026 ok (Durchsicht) |
| #479/AK3 | `./tools/check-english.sh --gate` ist lokal grün, der Job `english` auf `main` wieder grün. | ☑ | **gilt** | `./tools/check-english.sh --gate`; Lauf «Test quality» 50328987074 auf f0fa7e6, Job `english` grün | 18.12.2026 ok (Test lokal und GitHub) |
| #479/AK4 | `python3 tools/check_i18n.py` und `python3 tools/check_mutants_excludes.py` sind ohne Befund (Kriterium aus Kommentar). | ☑ | **gilt** | beide Skripte, auch in `make test-quiet` | 18.12.2026 ok (Test lokal; Job `mutants-diff` auf GitHub übersprungen) |

### #480 Vergleich: Entnahmerate der Jahreswerte als Anteil der Läufe formatiert

[Issue #480](https://github.com/ingen63/VivaPlan/issues/480) · geschlossen · Umsetzung: f49c8ee

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #480/AK1 | Die Zeile Entnahmerate im Vergleich der Jahreswerte zeigt wieder dieselbe Form wie die Jahreswerte eines Laufs (eine Nachkommastelle, leer ohne Rate). | ☑ | **gilt** | `compare.js:387` mit `rateTxt`; [ui-kurzfassung.spec.js:77](../e2e/ui-kurzfassung.spec.js#L77) (#209/AK3) | 19.12.2026 ok (Durchsicht und Test) |
| #480/AK2 | `e2e/ui-kurzfassung.spec.js` #209/AK3 ist mit unveränderter Referenz `e2e/fixtures/issue-209-display.json` grün, lokal und im Lauf «Test quality». | ☑ | **gilt** | [ui-kurzfassung.spec.js:77](../e2e/ui-kurzfassung.spec.js#L77); Lauf «Test quality» von Hand 50482768537 auf f49c8ee (e2e 585 grün) | 19.12.2026 ok (Test lokal und GitHub) |
| #480/AK3 | Erfolgsquote und Ruin im Vergleich behalten die Regel aus #476 (`runShareTxt`). | ☑ | **gilt** | `compare.js:126, 139–140, 284`; `e2e/unit/util.test.js` (#476) | 19.12.2026 ok (Durchsicht und Test) |

### #481 Kopf zeigt «Neue Planung», obwohl die Beispielplanung geladen ist

[Issue #481](https://github.com/ingen63/VivaPlan/issues/481) · geschlossen · Umsetzung: e2e5d34, 31fb066

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #481/AK1 | Beispielplanung nach Start ohne Datei, erstem Start und «Datei nicht gefunden» in Kopf und Fenstertitel, nach Sprachwechsel übersetzt. | ☑ | **gilt** | `e2e/ui-beispielplanung.spec.js` AK1; `issue_481_ak1_window_title_names_plan_without_file` | 19.12.2026 ok (Test grün) |
| #481/AK2 | Nach «Neu» weiter «Neue Planung». | ☑ | **gilt** | `ui-beispielplanung.spec.js` AK2 | 19.12.2026 ok (Test grün) |
| #481/AK3 | Geänderte Beispielplanung bleibt benannt und ungespeichert; «Speichern» fragt nach Pfad. | ☑ | **gilt** | `ui-beispielplanung.spec.js` AK3 | 19.12.2026 ok (Test grün) |
| #481/AK4 | Nach «Öffnen» Dateiname, nach «Neu» «Neue Planung»; passt bei 1000 × 680 in fr und it. | ☑ | **gilt** | `ui-beispielplanung.spec.js` AK4, AK4 fr/it | 19.12.2026 ok (Test grün) |
| #481/AK5 | e2e-Test für AK1–AK4. | ☑ | **gilt** | `ui-beispielplanung.spec.js` | 19.12.2026 ok (Test grün) |

### #482 Neustart nach «Beenden → Verwerfen» wie beim ersten Start

[Issue #482](https://github.com/ingen63/VivaPlan/issues/482) · geschlossen · Umsetzung: 66328be

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #482/AK1 | Nachstellversuch als Kommentar: je über Fenster schliessen und ⌘Q, Ergebnis ja/nein. | ☑ | **gilt** | Kommentar im Issue (Tests und Handversuch) | 20.12.2026 ok (Handversuch in der App durch den Menschen) |
| #482/AK2 | Test: `einstellungen.json` vor und nach «Beenden → Verwerfen» gleich, für beide Wege. | ☑ | **gilt** | `issue_482_ak2_ak3_quit_and_discard_keeps_the_settings` | 19.12.2026 ok (Test grün) |
| #482/AK3 | Nächster Start lädt die gespeicherte Datei ohne Nutzungshinweis und Update-Frage. | ☑ | **gilt** | `issue_482_ak2_ak3_quit_and_discard_keeps_the_settings` (über erhaltene Einstellungen) | 19.12.2026 ok (Test grün) |
| #482/AK4 | Ursache in der App behoben, mit Regressionstest. | ☑ | **gilt** | `issue_482_ak4_writes_at_the_same_time_keep_all_settings` | 19.12.2026 ok (Test grün) |

### #483 Schweizer Zahlenformat und Übersetzungsreste in Hilfe und Oberfläche

[Issue #483](https://github.com/ingen63/VivaPlan/issues/483) · geschlossen · Umsetzung: 4076f5a

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #483/AK1 | Hilfe aller vier Sprachen schreibt Zahlen ab 1'000 mit «'»; Ausnahme Erklärung der Zahleneingabe. | ☑ | **gilt** | `make i18n-check` Prüfung `format` (0 Befunde) | 19.12.2026 ok (Test grün) |
| #483/AK2 | Test über `hilfe/*/` und `i18n/*.json` findet keine Leerzeichen-Tausender (auch U+00A0, U+202F). | ☑ | **gilt** | `tools/check_i18n.py` `format`; `test_issue_483_*` | 19.12.2026 ok (Test grün) |
| #483/AK3 | Indexnamen der Zeitreihen in vier Sprachen, Ergebnisliste übersetzt. | ☑ | **gilt** | `e2e/ui-zahlenformat.spec.js` AK3 | 19.12.2026 ok (Test grün) |
| #483/AK4 | `job.cancel` in fr und it wie die übrigen Abbrechen-Knöpfe. | ☑ | **gilt** | `ui-zahlenformat.spec.js` AK4 | 19.12.2026 ok (Test grün) |
| #483/AK5 | Keine «» in en; «Zurich» in en/fr-Fliesstext, Gemeindenamen aus Steuerdaten bleiben. | ☑ | **gilt** | `make i18n-check` Prüfung `address`; Durchsicht | 19.12.2026 ok (Test und Durchsicht) |
| #483/AK6 | `make ui-texts`, `make i18n-check` grün; Hilfe-Suche findet «7'258». | ☑ | **gilt** | `ui-zahlenformat.spec.js` AK6 | 19.12.2026 ok (Test grün) |

### #484 Info-Dialoge «Über VivaPlan» und «Tastenkürzel» mit «OK» und «Abbrechen»

[Issue #484](https://github.com/ingen63/VivaPlan/issues/484) · geschlossen · Umsetzung: 952c015

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #484/AK1 | «Über VivaPlan» und «Tastenkürzel» nur mit «OK» (vier Sprachen); Esc und Return schliessen; Plan unverändert. | ☑ | **gilt** | `e2e/ui-infodialoge.spec.js` «AK1, AK3» | 19.12.2026 ok (Test grün) |
| #484/AK2 | Übrige Info-Dialoge im Issue aufgezählt, nur «OK»; Rückfragen behalten ihre Knöpfe. | ☑ | **gilt** | `ui-infodialoge.spec.js` «AK2, AK3»; Liste im Issue-Kommentar | 19.12.2026 ok (Test grün) |
| #484/AK3 | e2e-Test für AK1 und AK2. | ☑ | **gilt** | `ui-infodialoge.spec.js` | 19.12.2026 ok (Test grün) |

### #485 Pensionierung im Editor und in der Hilfe auffindbar

[Issue #485](https://github.com/ingen63/VivaPlan/issues/485) · geschlossen · Umsetzung: 4037b2d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #485/AK1 | Zeile «Pensionierung (Erwerbsende)» je Person mit Monat, Alter und Link zum Meilenstein; Hinweis nach Simulationsende. | ☑ | **gilt** | `e2e/ui-pensionierung.spec.js` AK1 | 19.12.2026 ok (Test grün) |
| #485/AK2 | Zwei Personen mit eigenen Werten; eine Person genau eine Zeile. | ☑ | **gilt** | `ui-pensionierung.spec.js` AK2 | 19.12.2026 ok (Test grün) |
| #485/AK3 | Hilfe-Suche findet Pensionierungs-Begriffe in vier Sprachen. | ☑ | **gilt** | `ui-pensionierung.spec.js` AK3 | 19.12.2026 ok (Test grün) |
| #485/AK4 | Meilenstein-Tabelle der Hilfe bei 1000 × 680 ohne waagrechtes Scrollen. | ☑ | **gilt** | `ui-pensionierung.spec.js` AK4 de/en/fr/it | 19.12.2026 ok (Test grün) |
| #485/AK5 | Neue Texte in vier Sprachen, kein Abschneiden in fr/it; Hilfe und `BESCHREIBUNG.md` nachgeführt. | ☑ | **gilt** | `ui-pensionierung.spec.js` AK5 de/en/fr/it | 19.12.2026 ok (Test grün) |

### #486 Prüfmeldungen bei eingeklappter Vorschau lesbar

[Issue #486](https://github.com/ingen63/VivaPlan/issues/486) · geschlossen · Umsetzung: f880c4c

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #486/AK1 | Tooltip am Zähler mit höchstens fünf Meldungen, dann «… und N weitere»; Tastatur, Esc. | ☑ | **gilt** | `e2e/ui-zaehler.spec.js` AK1 | 19.12.2026 ok (Test grün) |
| #486/AK2 | Klick öffnet den Abschnitt am ersten betroffenen Feld, ohne Feld die Vorschau. | ☑ | **gilt** | `ui-zaehler.spec.js` AK2 | 19.12.2026 ok (Test grün) |
| #486/AK3 | Zähler und Tooltip folgen jeder Eingabe; Tooltip im Fenster bei 1000 × 680. | ☑ | **gilt** | `ui-zaehler.spec.js` AK3 | 19.12.2026 ok (Test grün) |
| #486/AK4 | e2e-Test für AK1–AK3. | ☑ | **gilt** | `ui-zaehler.spec.js` | 19.12.2026 ok (Test grün) |

### #487 Strategievergleich, Optimierung und Ergebnisliste klarer

[Issue #487](https://github.com/ingen63/VivaPlan/issues/487) · geschlossen · Umsetzung: 9f3e186

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #487/AK1 | Ausgegraute Strategie nennt ihren Grund am Eintrag. | ☑ | **gilt** | `e2e/ui-strategievergleich.spec.js` AK1 | 19.12.2026 ok (Test grün) |
| #487/AK2 | Spaltenüberschriften bei 1000 × 680 in vier Sprachen nicht abgeschnitten. | ☑ | **gilt** | `ui-strategievergleich.spec.js` AK2 | 19.12.2026 ok (Test grün) |
| #487/AK3 | Parameter heissen überall gleich; Tabelle im Issue; Test für «Gewicht des aktuellen Vermögens». | ☑ | **gilt** | `ui-strategievergleich.spec.js` AK3; Tabelle im Issue-Kommentar | 19.12.2026 ok (Test grün) |
| #487/AK4 | Erstes Markieren verschiebt die Liste um höchstens 1 px. | ☑ | **gilt** | `ui-strategievergleich.spec.js` AK4 | 19.12.2026 ok (Test grün) |
| #487/AK5 | Gespeicherter Vergleich nennt alle Strategien; ältere Einträge lesbar. | ☑ | **gilt** | `ui-strategievergleich.spec.js` AK5 | 19.12.2026 ok (Test grün) |
| #487/AK6 | e2e-Tests für AK1, AK2, AK4, AK5. | ☑ | **gilt** | `ui-strategievergleich.spec.js` | 19.12.2026 ok (Test grün) |

### #488 Prüfung «AHV-Rente 0», Erklärung der Notverkäufe, Planungsalter der VPW

[Issue #488](https://github.com/ingen63/VivaPlan/issues/488) · geschlossen · Umsetzung: e8f4e7d

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #488/AK1 | Ein Hinweis bei AHV-Rente 0 mit Bezug in der Simulation, nur für die betroffene Person. | ☑ | **gilt** | `issue_488_ak1_*` (5 Rust-Tests) | 19.12.2026 ok (Test grün) |
| #488/AK2 | Hinweis gleich in App, `vivaplan validate` und `plan_validate`. | ☑ | **gilt** | `ui-planung.spec.js` «AHV pension of 0 (#488)»; `issue_488_ak2_*` (cli, mcp) | 19.12.2026 ok (Test grün) |
| #488/AK3 | Notverkäufe per Tooltip und in der Hilfe erklärt (vier Sprachen). | ☑ | **gilt** | `e2e/ui-ergebnisse.spec.js` AK3; Hilfe `50-ergebnisse.md` Durchsicht | 19.12.2026 ok (Test und Durchsicht) |
| #488/AK4 | Planungsalter der VPW nach Simulationsende ist kein Fehler; Hilfe erklärt es. | ☑ | **gilt** | Hilfe `30-entnahme.md`, `40-optimierung.md` (vier Sprachen) | 19.12.2026 ok (Durchsicht) |

### #489 Hilfe: Meilensteine je nach Rechenart und 3a-Grafik

[Issue #489](https://github.com/ingen63/VivaPlan/issues/489) · geschlossen · Umsetzung: ab89e11

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #489/AK1 | Hilfe erklärt, dass errechnete Meilensteine je nach Rechenart auf andere Monate fallen; vier Sprachen. | ☑ | **gilt** | `e2e/unit/docs.test.js` «#489/AK1» | 19.12.2026 ok (Test grün) |
| #489/AK2 | `50-ergebnisse.md` nennt 3a solange Guthaben, auch bei direkter Amortisation; vier Sprachen. | ☑ | **gilt** | `e2e/unit/docs.test.js` «#489/AK2, #467/AK2» | 19.12.2026 ok (Test grün) |
| #489/AK3 | Verschieben ist gewollt, sonst Fehler-Issue. | ☑ | **gilt** | Begründung im Issue-Kommentar | 19.12.2026 ok (Durchsicht) |

### #490 Nicht erkannte Mutanten aus dem Wochenlauf vom 20.12.2026

[Issue #490](https://github.com/ingen63/VivaPlan/issues/490) · geschlossen · Umsetzung: 759eadf

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #490/AK1 | Für jede der 14 Mutanten ein Test oder ein begründeter Ausschluss. | ☑ | **gilt** | Rust `issue_490_ak1_*` (5 Tests), 2 gleichwertige Mutanten mit dem Code entfernt | 20.12.2026 ok (Tests grün) |
| #490/AK2 | Lokaler `cargo mutants`-Lauf über die Dateien ohne nicht erkannte Mutanten. | ☑ | **gilt** | `cargo mutants` über die betroffenen Funktionen | 20.12.2026 ok (lokaler Lauf) |
| #490/AK3 | Nächster Wochenlauf grün; Zeitüberschreitungen in `drop_rust_paths` geprüft. | ☑ | **gilt** | Run 50624301451 (manuell, mit wöchentlichem `mutants-diff`) | 20.12.2026 ok (CI grün) |
| #490/AK4 | Keine Golden-Änderung, keine Abschwächung von Tests. | ☑ | **gilt** | Diff von 759eadf | 20.12.2026 ok (Durchsicht) |

### #497 Monte-Carlo-Lauf in Teilen rechnen und zusammenführen

[Issue #497](https://github.com/ingen63/VivaPlan/issues/497) · geschlossen · Umsetzung: 73b2712 · Annahmen als [Kommentar in #497](https://github.com/ingen63/VivaPlan/issues/497#issuecomment-8156383164)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #497/AK1 | 1'000 Pfade, zerlegt in 1, 3 und 8 Teile, ergeben dieselbe Antwort wie der ungeteilte Lauf (ohne Rechendauer), für Bootstrap, parametrisch und rollend. | ☑ | **gilt** | [parts.rs](../crates/engine/tests/parts.rs), [wasm/main.rs](../crates/engine/tests/wasm/main.rs) `issue_497_ak1_…` | 28.12.2026 ok (Tests nativ und WebAssembly in Node, Zeichen für Zeichen gleich); rollend mit der Pfadzahl der Datenreihe |
| #497/AK2 | Dasselbe gilt für Szenarien und für die nachgerechneten Einzelpfade (`rerun_paths`). | ☑ | **gilt** | [parts.rs](../crates/engine/tests/parts.rs) `issue_497_ak2_…` | 28.12.2026 ok (Tests nativ und WebAssembly) |
| #497/AK3 | Eine Optimierung liefert zerlegt dieselbe Empfehlung und dieselben Kennzahlen wie ungeteilt. | ☑ | **gilt** | [parts.rs](../crates/engine/tests/parts.rs) `issue_497_ak3_…` | 28.12.2026 ok (Tests); geteilt nach Strategien, eine einzelne Strategie rechnet auf einem Kern |
| #497/AK4 | Sonderfälle: weniger Pfade als Teile und ein einziger Pfad (feste Renditen) rechnen richtig. | ☑ | **gilt** | [parts.rs](../crates/engine/tests/parts.rs), [parts/tests.rs](../crates/engine/src/parts/tests.rs) `issue_497_ak4_…` | 28.12.2026 ok (Tests) |
| #497/AK5 | Ergebnisse und Rechendauer der Desktop-App bleiben gleich (Golden-Dateien unverändert, `bench` höchstens 5 % langsamer). | ☑ | **gilt** | `golden::golden_masters`; Messung gegen 8d65e3b | 28.12.2026 ok: Golden unverändert; `bench` 22 Läufe im Wechsel, Median +1,0 %, Instruktionen +0,3 % (`run`: −1,4 %, +1,3 %) |

### #499 Bedienung auf Tablet und Smartphone

[Issue #499](https://github.com/ingen63/VivaPlan/issues/499) · geschlossen · Umsetzung: 47166e2 · Annahmen als [Kommentar in #499](https://github.com/ingen63/VivaPlan/issues/499#issuecomment-8159649971), Ergebnis als [Kommentar](https://github.com/ingen63/VivaPlan/issues/499#issuecomment-8160746698)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #499/AK1 | Bei 375, 768 und 1024 px hat in keinem der 12 Abschnitte und in keiner Ergebnisansicht die Seite, der Inhaltsbereich oder ein Dialog waagrechten Überlauf (`scrollWidth` nicht grösser als `clientWidth`), in allen vier Sprachen und mit Beträgen bis 99'999'999; nur Tabellen und Diagramme scrollen in sich. | ☑ | **gilt** | [ui-klein.spec.js](../e2e/ui-klein.spec.js) «AK1» | 28.12.2026 ok (e2e, 3 Breiten, 4 Sprachen) |
| #499/AK2 | Unter 700 px: eine Spalte, untere Leiste mit Eingaben, Vorschau und Ergebnissen; «Simulation starten» ist immer erreichbar, die übrigen Knöpfe der Kopfzeile stehen in einem Menü. | ☑ | **gilt** | [ui-klein.spec.js](../e2e/ui-klein.spec.js) «AK2» | 28.12.2026 ok (e2e) |
| #499/AK3 | 700 bis 1099 px: Die Navigation lässt sich einklappen, die Vorschau öffnet sich über dem Inhalt. | ☑ | **gilt** | [ui-klein.spec.js](../e2e/ui-klein.spec.js) «AK3» | 28.12.2026 ok (e2e) |
| #499/AK4 | Bei 1100 und 1600 px bleiben Spaltenbreiten und Verhalten der Vorschau wie in 1.0.0; bestehende e2e-Tests unverändert grün. | ☑ | **gilt** | [ui-klein.spec.js](../e2e/ui-klein.spec.js) «AK4» | 28.12.2026 ok (e2e; zwei Tests zu #336 nach Entscheid von 700 auf 1100 px gesetzt, c062d5a) |
| #499/AK5 | Knöpfe, Eingabe- und Auswahlfelder, Häkchen, ✕, ⓘ und Links ausserhalb von Fliesstext haben unter 1100 px eine Tippfläche von mindestens 44 px Höhe. | ☑ | **gilt** | [ui-klein.spec.js](../e2e/ui-klein.spec.js) «AK5» | 28.12.2026 ok (e2e, gemessen) |
| #499/AK6 | Durch Tippen erreichbar sind: Hinweistexte (`title`, `td.ptip`), Zähler in der Navigation, Diagrammwerte sowie Zoom und Zurücksetzen in den Diagrammen. | ☑ | **gilt** | [ui-klein.spec.js](../e2e/ui-klein.spec.js) «AK6» | 28.12.2026 ok (e2e) |
| #499/AK7 | Zahlenfelder öffnen eine Tastatur, mit der sich jeder gültige Wert eingeben lässt, auch Minus und Dezimalpunkt (z. B. -1.5 %). Beim Öffnen und Schliessen der Tastatur bleiben Fokus und getippter Wert erhalten, und das Feld bleibt sichtbar. | ☑ | **gilt** | [ui-klein.spec.js](../e2e/ui-klein.spec.js) «AK7» | 28.12.2026 ok (e2e, Bildschirmtastatur nachgestellt); echte Geräte im Handtest zu AK8 |
| #499/AK8 | e2e-Test bei 375 px nur mit Tippen: Beispielplanung öffnen, Betrag ändern, simulieren, Ergebnis lesen, vergleichen, speichern. Dazu ein Handtest auf je einem echten Smartphone und Tablet, sobald #498 umgesetzt ist. | ☑ | **gilt** | [ui-web.spec.js](../e2e/ui-web.spec.js) «AK8» | 28.12.2026 ok (e2e, «speichern» als Download bis #500; Handtest auf einem iPhone SE (3. Generation) ok; Entscheid des Autors: ein Gerät genügt) |
| #499/AK9 | Hilfe und `docs/BESCHREIBUNG.md` beschreiben die Bedienung auf kleinen Geräten. | ☑ | **gilt** | [ui-klein.spec.js](../e2e/ui-klein.spec.js) «AK9» | 28.12.2026 ok (e2e je Sprache); Übersetzungen nicht von einem Menschen geprüft |

### #503 Eigene Datenreihen im Browser

[Issue #503](https://github.com/ingen63/VivaPlan/issues/503) · geschlossen · Umsetzung: a1ff392 · Annahmen als [Kommentar in #503](https://github.com/ingen63/VivaPlan/issues/503#issuecomment-8164706103)

| Kennung | Kriterium | Im Issue | Einschätzung | Test | Geprüft |
|---|---|---|---|---|---|
| #503/AK1 | Eine eigene Reihe (CSV) lässt sich importieren, erscheint in der Auswahl und bleibt beim nächsten Besuch verfügbar; die Simulation damit liefert dieselben Zahlen wie in der Desktop-App. | ☑ | **gilt** | [ui-web-reihen.spec.js](../e2e/ui-web-reihen.spec.js) «AK1»; [web/tests.rs](../crates/web/src/tests.rs) und [wasm/main.rs](../crates/engine/tests/wasm/main.rs) `issue_503_ak1_…` | 28.12.2026 ok (e2e mit 1 und 4 Workern, nativ, WebAssembly); verglichen mit dem nativen Rechenkern und derselben Datei, weil die Desktop-App seit #69 keine eigenen Reihen mehr verwendet |
| #503/AK2 | Verweist eine Planung auf eine Reihe, die im Browser fehlt (auch mit Pfad der Desktop-App), öffnet sie, nennt den Dateinamen und bietet den Import an. Es wird nicht mit einer anderen Reihe gerechnet, und Speichern lässt den Verweis unverändert. | ☑ | **gilt** | [ui-web-reihen.spec.js](../e2e/ui-web-reihen.spec.js) «AK2» | 28.12.2026 ok (e2e) |
| #503/AK3 | Eine fehlerhafte Datei meldet denselben Fehler wie die Desktop-App; die vorhandenen Reihen bleiben unverändert. | ☑ | **gilt** | [ui-web-reihen.spec.js](../e2e/ui-web-reihen.spec.js) «AK3» | 28.12.2026 ok (e2e, sieben fehlerhafte Dateien; bei falscher Zeichenkodierung nur der Dateiname statt des Pfads) |
| #503/AK4 | Hilfe und `docs/BESCHREIBUNG.md` sind nachgeführt. | ☑ | **gilt** | [ui-web-reihen.spec.js](../e2e/ui-web-reihen.spec.js) «AK4» | 28.12.2026 ok (e2e je Sprache); Übersetzungen nicht von einem Menschen geprüft |
