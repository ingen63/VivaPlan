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
