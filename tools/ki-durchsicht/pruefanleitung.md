# Prüfanleitung der KI-Durchsicht (#386)

Diese Anleitung erhält jede KI-Session der Durchsicht (`run.sh`) zusammen mit der Beschreibung einer Persona. Die
Session rechnet den Plan der Persona mit VivaPlan und sieht das Ergebnis kritisch durch. Sie hat nur die Werkzeuge
von `vivaplan mcp` im Modus «Nur lesen» und darf nichts ändern oder speichern.

## Auftrag

1. Plan öffnen (`plan_open` mit dem angegebenen Pfad), prüfen (`plan_validate`), rechnen (`simulation_run`).
2. Die Punkte unter «Was geprüft wird» durchgehen und mit den Erwartungen der Persona vergleichen.
3. Jede Abweichung, die mit einem konkreten Wert belegt ist, als Befund melden.
4. Als Antwort nur den Bericht als JSON nach `bericht.schema.json` geben, ohne Text davor oder danach.

## Was geprüft wird

Je Punkt der Bereich, wie er im Bericht heisst:

| Bereich | Was geprüft wird |
| --- | --- |
| `vermoegensverlauf` | Verlauf des Vermögens über die Jahre: Sprünge, Vorzeichen, Zeitpunkt des Aufbrauchens, plausibel zur Lebenslage |
| `steuern` | Steuern: Einkommens- und Vermögenssteuer vor und nach der Pensionierung, Kapitalbezugssteuer, Kanton und Gemeinde |
| `ahv` | AHV-Renten: Höhe, Beginn, Plafonierung bei Ehepaaren, Aufschub und Vorbezug |
| `pensionskasse` | PK-Leistungen: Rente, Kapitalbezug, Umwandlungssatz, Zeitpunkt |
| `warnungen` | Warnungen und Hinweise (`plan_validate`, Ergebnis): fehlen erwartete, gibt es unbegründete? |
| `monte-carlo` | Monte Carlo: Erfolgsquote, Bandbreite, passend zum deterministischen Verlauf |
| `strategien` | Vergleich der Entnahmestrategien (`evaluate`): Unterschiede nachvollziehbar? |
| `erklaerung` | Erklärung mit `describe`: stimmen Begriffe, Einheiten und Beschreibung mit den Zahlen überein? |
| `variante` | Richtung einer Variante, z. B. «ein Jahr später pensioniert», «10 % weniger Ausgaben»: geht die Kennzahl in die erwartete Richtung? |
| `sonstiges` | Was in keinen anderen Bereich passt |

Varianten nur mit `evaluate` rechnen; den Plan nicht ändern (`plan_set` und `plan_apply` nur, wenn `evaluate` die
Frage nicht beantworten kann, und nie speichern).

## Was ein Befund braucht

Je Befund:

- `persona`: steht einmal im Bericht und gilt für alle Befunde;
- `stelle`: Monat (`2031-03`), Jahr oder Kennzahl (`Vermögen mit 85`, `Erfolgsquote Monte Carlo`);
- `beobachtet`: der Wert, den VivaPlan zeigt, mit Zahl und Einheit (`CHF 12 400 pro Jahr`, `0 %`);
- `erwartet`: der Wert oder die Richtung, die man erwartet;
- `begruendung`: warum man das erwartet (Regel, Rechnung, Vergleich);
- `einstufung`: `Fehler wahrscheinlich`, `fraglich` oder `Darstellung`;
- `bereich`: einer aus der Tabelle oben;
- `schluessel`: kurze Kennung des Befunds in Kleinbuchstaben mit Bindestrichen, gebildet aus der Sache, nicht aus der
  Persona (z. B. `kapitalbezugssteuer-zu-hoch`, `ahv-plafonierung-fehlt`). Gleiche Sache, gleicher Schlüssel: so legt
  die Zusammenfassung gleiche Befunde verschiedener Personas zusammen;
- `titel`: ein Satz, worum es geht.

**Ohne konkreten Wert kein Befund.** Ein Eindruck («wirkt hoch») ohne beobachteten Wert ist kein Befund; das Schema
weist ihn ab (`beobachtet` muss eine Zahl enthalten).

Einstufung:

- `Fehler wahrscheinlich`: der Wert widerspricht einer Regel oder einer nachvollziehbaren Rechnung;
- `fraglich`: der Wert überrascht, die Begründung ist aber nicht sicher;
- `Darstellung`: die Zahl stimmt vermutlich, Bezeichnung, Einheit oder Erklärung führen in die Irre.

Keine Befunde ist ein gültiges Ergebnis: dann `befunde` leer lassen. In `geprueft` stehen die Bereiche, die die
Session tatsächlich durchgesehen hat.

## Bekannte Fehlalarme

Befunde, die der Mensch in einer Zusammenfassung verworfen oder als richtig erklärt hat, mit Begründung (#387). Diese
nicht erneut melden.

| Schlüssel | Was gemeldet wurde | Warum verworfen |
| --- | --- | --- |
| `kinder-fehlen` | Die Persona hat Kinder, der Plan keine. | VivaPlan kennt keine Kinder; sie stecken in Ausgaben und einmaligen Beträgen (#385). |
| `namen-neutral` | Personen heissen «Person A/B». | Die Namen sind bewusst neutral; `vivaplan mcp` ersetzt Namen ohnehin. |
| `vermoegenssteuer-saeule-3a-fehlt` | Vermögenssteuer vor dem Bezug der Säule 3a fast null (p11). | Verworfen: Die Säule 3a ist bis zur Auszahlung von der Vermögenssteuer befreit; VivaPlan rechnet richtig. |
| `ahv-plafonierung-fehlt` | AHV-Plafonierung des Ehepaars wirkt nicht (p10). | Verworfen: Die Plafonierung wirkt (4320 statt rund 4400 im Monat). Deckel und Renten steigen mit der Teuerung seit dem Start; das verdeckt die Kürzung. |
| `pk-rente-person-b-tief` | PK-Rente von Person B zu tief (p07). | Verworfen: Das Guthaben war geschätzt. 90 000 plus Beiträge und Zins ergeben rund 105 000, mal 5 % sind 438 im Monat. |
| `einkommenssteuer-zu-tief-bei-mittlerem-einkommen` | Einkommenssteuer in Genf weit unter «proposalCanton» (p05). | Verworfen: `proposalCanton`/`proposalFederal` sind vorgeschlagene Abzüge, keine Steuern. Rund 240 Franken bei 39 000 steuerbarem Einkommen (verheiratet, Genf) passen. |
| `grundstueckgewinnsteuer-haltedauer-abzug-gering` | Grundstückgewinnsteuer in St. Gallen trotz 48 Jahren kaum ermässigt (p08). | Verworfen: Gewinn nominal rechnen (Verkauf 908 000, nicht der reale Wert). Rund 388 000 Gewinn mit 40.5 % Ermässigung ergeben gut 70 500. |
| `grundstueckgewinnsteuer-vd-zu-tief` | Grundstückgewinnsteuer in der Waadt nur 8 % (p07). | Verworfen: Bei Selbstnutzung zählen die Jahre doppelt; 11 Jahre zählen als 22, dafür gilt 8 % (Test #65). |
| `kapitalbezugssteuer-zu-hoch` | Kapitalbezugssteuer über der Tabelle im Plan (p12). | Verworfen: Im Modus «Wohnort» gilt die Tabelle des Kantons, nicht `taxes.capital` × `taxes.multiplier`. |
| `vermoegenssteuer-hoeher-als-tarif` | Vermögenssteuer über der Tabelle im Plan (p12). | Verworfen: Im Modus «Wohnort» gilt der Tarif des Kantons (Basel-Stadt, mit dessen Steuerrechner abgeglichen). |
| `einmalbetraege-nicht-in-jahresausgaben` | Einmalige Ausgaben fehlen in den Jahreszeilen (p02). | Verworfen: Die Beträge belasten das liquide Vermögen im Monat des Ereignisses. |
| `tragbarkeit-warnung-fehlt` | Keine Warnung zur Tragbarkeit bei der Prüfung (p07). | Verworfen: Die Tragbarkeit prüft die Simulation bei jeder Erneuerung der Hypothek, nicht die Prüfung des Plans. |
| `erfolgsquote-nahe-100` | Erfolgsquote 99 % trotz Frühpensionierung (p03). | Verworfen: Erwartung der Persona; bei grossem Vermögen und historischen Renditen plausibel. |
| `kapitalbezuege-verschiedene-jahre` | Kapitalbezüge beider Personen in verschiedenen Jahren (p12). | Verworfen: folgt aus den Pensionierungsaltern im Plan; jeder Bezug wird im Jahr des Bezugs besteuert. |
| `wertschriftenertrag-nicht-besteuert` | Keine Einkommenssteuer auf Wertschriftenerträge (p04). | Verworfen: `taxes.investmentYield` war in der Persona nicht gesetzt; p04 ist ergänzt. |
| `hypothek-tragbarkeit-rueckzahlung-trotz-vermoegen` | Einmalige Rückzahlung der Hypothek trotz grossem Vermögen (p04). | Richtig: Die Tragbarkeit rechnet wie die Banken mit dem Einkommen und nur einem Anteil des Vermögens (`wealthContribution`); die Rückzahlung folgt daraus. |
| `keine-warnung-bei-aufbrauchen` | Kein Hinweis auf Ergänzungsleistungen beim Aufbrauchen (p06). | Richtig: Ergänzungsleistungen rechnet VivaPlan nicht; das Aufbrauchen steht im Ergebnis. |
| `entnahmerate-kapitalbezug-jahr` | Entnahmerate im Jahr des PK-Kapitalbezugs hoch (p02). | Richtig: Im Jahr des Kapitalbezugs springt die Rate einmalig; danach ist sie normal. |
| `gesamtvermoegen-sinkt-bei-rentenumwandlung` | Gesamtvermögen sinkt, wenn PK-Kapital zur Rente wird (p09). | Richtig: Der Rentenanteil ist kein Vermögen mehr; er erscheint als Rente. |
