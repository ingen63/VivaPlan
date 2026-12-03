# Checkliste für Anforderungen

Status: angenommen am 02.12.2026 (#391). Neue Fragen kommen über Fehler aus der Nutzung oder eine Durchsicht dazu.

Fragen, die ein Issue-Entwurf beantworten muss, bevor die Umsetzung beginnt. Der Agent `requirements-engineer` prüft jeden Entwurf damit (Skill `issue-anlegen`, Schritt «Prüfen»).

**So wird geprüft**

1. Abschnitt A gilt immer: Er prüft die Formulierung des Entwurfs, unabhängig vom Thema.
2. Von B bis J zählen nur die Abschnitte, die der Entwurf berührt. Eine passende Frage, die der Entwurf nicht beantwortet, wird entweder zu einem zusätzlichen Abnahmekriterium oder ausdrücklich als «bewusst ausserhalb» genannt. Ein Abschnitt, der nicht passt, wird übersprungen und auch nicht als «bewusst ausserhalb» aufgeführt.

**So wächst die Liste**

- Jeder Fehler aus der Nutzung (`found: usage`) bekommt in der Tabelle «Herkunft» eine Zeile mit der Frage, die ihn verhindert hätte. Gibt es diese Frage noch nicht, kommt sie in den passenden Abschnitt.
- Nummern bleiben fest, weil die Tabelle «Herkunft» und die Berichte des Agenten darauf verweisen. Eine überholte Frage wird gestrichen; ihre Nummer wird nicht neu vergeben. Neue Fragen bekommen die nächste freie Nummer im Abschnitt.
- Fragen mit *(vorbeugend)* stammen nicht aus einem bekannten Fehler, sondern aus einer Durchsicht der Liste.

## A Prüfbarkeit

- A1 Lässt sich jedes Kriterium mit einem Test oder einem eindeutigen Handgriff prüfen? Kein «übersichtlicher», «schneller», «korrekt» ohne Massstab.
- A2 Hat jede Rechenregel ein kleines, von Hand nachrechenbares Beispiel mit erfundenen Zahlen und dem erwarteten Ergebnis?
- A3 Ist gesagt, was mit bestehenden Planungen geschieht: rechnen sie unverändert (Golden-Dateien gleich), oder ändern sich Zahlen mit Begründung (`Golden: #Nr`)?
- A4 Sind Hilfe, `docs/BESCHREIBUNG.md` und die Spezifikation als Kriterium genannt, wenn sich Verhalten oder Begriffe ändern?
- A5 Ist gesagt, wie ältere Projektdateien beim Öffnen übernommen werden (fehlende, umbenannte oder entfallene Felder, Vorgabewerte)? *(vorbeugend)*

## B Zeit und Kalender

- B1 Was gilt, wenn eine Eingabe mitten im Jahr beginnt oder endet (Teiljahr)? Auf welche Monate wird ein Jahresbetrag verteilt?
- B2 In welchem **Steuerjahr** wirkt ein Betrag? Wird ein wiederkehrender Betrag im ersten Teiljahr gleich behandelt wie ein einmaliger?
- B3 Was gilt am Simulationsstart, am Jahreswechsel, beim Wechsel zum nächsten Eintrag und nach dem letzten Eintrag?
- B4 Hängt eine Vorgabe vom Startdatum ab (z. B. «Jahr nach dem Start»)? Ist das für den Nutzer sichtbar?
- B5 Was gilt nach dem letzten Jahr der mitgelieferten Daten (Steuertarife, Zeitreihen), wenn die Planung weiter reicht?

## C Personen und Zivilstand

- C1 Gilt die Regel bei **einer** und bei **zwei** Personen? Was ist mit «verheiratet», wenn nur eine Person geplant wird?
- C2 Welche Regeln brauchen zwingend zwei Personen (Plafond, Zweitverdienerabzug, getrennte Kapitalbezüge), und bleiben sie bei einer Person aus?
- C3 Bleibt die Regel richtig, obwohl der Todesfall einer Person nicht gerechnet wird (die Planung rechnet, als lebten beide bis zum Ende)? Ist die Grenze in der Hilfe genannt, wo sie das Ergebnis verändert?
- C4 Was gilt bei Vorbezug oder Aufschub von AHV und PK (Kürzung oder Zuschlag, Stichtag, Zusammenspiel mit Einkommen und Steuern)?

## D Bezugsgrösse und Doppelzählung

- D1 Worauf bezieht sich jeder Anteil und jede Grenze genau (inklusive oder ohne Wohnen, Kanton oder Bund, Person oder Haushalt, brutto oder netto)? Stimmt das zwischen Feldname, Hilfe und Rechenkern überein?
- D2 Kann ein Betrag doppelt zählen, weil eine andere Eingabe ihn schon enthält (z. B. ein Wert aus der Veranlagung, der die Säule 3a schon abzieht)?
- D3 Wird ein Wert in einen anderen umgerechnet (Faktor in Grenzen, Betrag in Prozent)? Sind Rundung, Reihenfolge und Rückrichtung festgelegt, und stimmt die Umrechnung überall, wo der Wert erscheint?
- D4 Lässt sich zwischen Formen eines Werts (Verlaufsformen Konstant, Treppe, Gerade, Tabelle, Faktor) hin und zurück wechseln, ohne dass Werte verloren gehen? Ist die Rundreise A → B → A für jede Ausgangsform beschrieben und getestet, auch mit 0 und negativen Werten?

## E Nominal, real, Teuerung

- E1 Ist jeder Betrag als nominal oder in heutiger Kaufkraft bezeichnet, in Eingabe, Rechnung, Anzeige, Export und in den Antworten an die KI?
- E2 Was geschieht bei **negativer Teuerung** (Deflation)? Gibt es eine Schweizer Regel dazu (z. B. AHV-Rente nominal nie tiefer)?
- E3 Bleiben Ordnungen und Monotonie in beiden Darstellungen erhalten (Perzentile aufsteigend nominal **und** real)? Wonach wird sortiert?

## F Grenzwerte und Extremfälle

- F1 Was gilt bei Vermögen null oder aufgebraucht, bei Betrag 0, bei Division durch null? Kann eine unendliche oder ungültige Zahl entstehen?
- F2 Was gilt bei leeren, fehlenden oder extremen Eingaben (sehr grosse Beträge, sehr hohes Alter, 0 %, 100 %)?
- F3 Was gilt bei vielen Läufen (Monte Carlo) mit seltenen Pfaden?

## G Gültigkeit über alle Varianten und Abläufe

- G1 Gilt die Regel für **alle** Varianten, die das Konzept betrifft (alle Entnahmestrategien, alle Renditequellen, Modus «Wohnort» und eigene Tabellen)?
- G2 Gilt sie überall, wo der Wert erscheint: Simulation, Vergleich, Optimierung, Ergebnisse, Kommandozeile, KI-Server?
- G3 Haben neue Planung («Neu»), Beispielplanung und `plan_open new: true` dieselben Vorgaben?
- G4 Machen Kommandozeile und App dieselben Prüfungen (z. B. auf ungültige Zahlen)?
- G5 Was geschieht beim Abbrechen eines Dialogs und bei Rückgängig/Wiederholen (App, `plan_undo`): Wird die Änderung ganz zurückgenommen und wiederhergestellt, auch abhängige Werte? *(vorbeugend)*
- G6 Übergeht oder kappt die Rechnung einen erfassten Wert still (z. B. Beitrag oder Einkommen nach dem Bezug)? Dann braucht es eine Warnung der Prüfung, auch in Kommandozeile und KI-Server.

## H Darstellung

- H1 Passt jedes neue oder geänderte Feld bei der kleinsten Fensterbreite, mit dem grössten sinnvollen Wert (z. B. 99'999'999) und in der längsten Sprache (fr/it)?
- H2 Wie viele Elemente stehen in einer Zeile, und was bricht um? Welche anderen Ansichten nutzen dasselbe Formular- oder Zeilen-Layout (dieselbe Klasse) und müssen mitgeprüft werden?
- H3 Hat jeder neue Text einen Schlüssel in allen vier Sprachen, auch Schlüssel, die zur Laufzeit zusammengesetzt werden?
- H4 Landet ein Klick auf jede Fläche eines Elements dort, wo man es erwartet? Steht ein Knopf oder Link in einem Label, Feld oder Ziel eines Klick-Handlers, darf er Klicks auf dessen leere Flächen nicht übernehmen.

## I KI-Schnittstelle (`vivaplan mcp`, KI-Paket)

- I1 Erscheint jeder Wert, den die KI dem Nutzer weitergibt, in den **Worten der App** (Bezeichnung, Einheit, Meilenstein mit Name und Alter, zusammengesetzte Werte aufgelöst, Hilfsfelder übersetzt)? Gilt das für jede Antwort (`evaluate`, `plan_apply`, `describe`, Fehler), nicht nur für die neue?
- I2 Wie wird die KI realistisch fragen und was wird sie angeben (Bezeichnungen der App statt interner Werte, geratene Pfade mit `~/` oder absolut, nur Dateinamen)? In welcher Form werden Pfade zurückgegeben, und nennt jede Fehlermeldung einen Ausweg?
- I3 Was gilt, wenn noch kein Ordner, keine Datei oder keine Planung besteht?
- I4 Wie speichert die Host-App (Claude Desktop) Vorgaben und Platzhalter im Manifest? Werden sie dort aufgelöst?

## J Auslieferung, Umgebung und Sicherheit

- J1 Lässt sich die App aus dem Download auf einem frischen Mac mit aktueller macOS-Version installieren (Quarantäne durch den Browser, Signatur)?
- J2 Hängt etwas vom Ordner, vom Benutzernamen oder von Einstellungen des Rechners ab?
- J3 Bleiben Lesen und Schreiben in den erlaubten Ordnern (freigegebene Planordner, Datenordner der App), auch bei Pfaden mit `..`, Verknüpfungen oder fremden Dateien gleichen Namens? Wird nichts unbeabsichtigt überschrieben? *(vorbeugend)*

## Hinweise für die Prüfung

Für den Agenten `requirements-engineer` (Plugin `dev-agents`), der projektneutral formuliert ist:

- Ein Kriterium zu Steuern berührt meist B, C, D und G; ein neues Feld H; jede Änderung am KI-Server I und meist J3; eine Änderung am Dateiformat A5.
- Bei G2 und I1 zuerst aufzählen, wo der Wert überall erscheint (jede Ansicht, jeder Befehl, jedes Werkzeug des KI-Servers wie `evaluate`, `describe`, `plan_apply`, Fehlermeldungen), und jede Stelle einzeln prüfen.
- Bei C1 immer den Fall «verheiratet, aber nur eine Person geplant» prüfen; bei H3 Schlüssel, die zur Laufzeit zusammengesetzt werden.
- Bei C3 keine Kriterien für Todesfall oder Hinterlassenenleistungen vorschlagen (nicht gerechnet), sondern nur prüfen, ob die Regel trotzdem stimmt und die Grenze genannt ist.
- Gewicht **hoch** auch bei einem falschen Ergebnis in Zahlen.

## Herkunft

Für Menschen zur Nachvollziehbarkeit; der Agent braucht die Tabelle beim Prüfen nicht.

| Fehler | Frage, die ihn verhindert hätte |
|---|---|
| #411 Klick auf leere Fläche eines Feldes öffnet die Hilfe | H4 |
| #410 Stufen der Treppe gehen beim Umschalten über «Faktor» verloren | D3, D4 |
| #409 PK-Beiträge nach dem Bezug ohne Warnung | G6, B3 |
| #403 Bau im Hintergrund bricht ohne Terminal ab | J2 |
| #358 DMG gilt als beschädigt | J1 |
| #350 Meilensteine und zusammengesetzte Werte roh an die KI | I1 |
| #347 KI nennt Hilfsfeld statt Feld der App | I1 |
| #345 Platzhalter `${DOCUMENTS}` im Manifest | I4 |
| #344 Abzug ab einem Monat im falschen Steuerjahr | B1, B2 |
| #342 Einkünfte im Teiljahr | B1 |
| #334 Grenzen ohne Wohnen | D1 |
| #304 KI versteht Bezeichnungen der App nicht | I2 |
| #303 neue Planung mit anderer Strategie als vorher | G3 |
| #302 KI rät einen Pfad | I2, I3 |
| #280 AHV-Rente bei Deflation gekürzt | E2 |
| #265 reale Perzentile nicht aufsteigend | E3 |
| #255 Feld «Steuerwert» zu schmal | H1 |
| #251 Säule 3a doppelt abgezogen | D2 |
| #250 verheiratet mit einer Person | C1 |
| #241 roher Schlüssel beim Zweitverdienerabzug | H3 |
| #239 unendlicher Entnahmesatz bei aufgebrauchtem Vermögen | F1, G4 |
| #228 Vorschlag des Kantons zusammengedrückt | H2 |
| #204 Grenzen bei VPW und Endowment fehlen | G1, G2 |
