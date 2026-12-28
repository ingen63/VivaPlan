# Changelog

## Version 1.1.0

VivaPlan gibt es jetzt auch als WebApp für Computer, Tablet und Smartphone, betrieben mit Docker auf dem eigenen Server (#501). Eine öffentliche Seite gibt es nicht. Automatisch geprüft ist die WebApp in Chrome am Computer; Safari, Firefox und die Bedienung auf iPhone, iPad und Android sind erst teilweise geprüft (#498, #500, #502). Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.1.0.0; Installationspakete gibt es für macOS, Windows und Linux. Die Pakete sind weiterhin nicht signiert (#458); wie man sie öffnet, steht im README unter «Installation».

### Neu, geändert, behoben

- **VivaPlan im Browser (#498):** Dieselbe Oberfläche und derselbe Rechenkern wie in der Desktop-App. Gerechnet wird auf dem eigenen Gerät, Planungen verlassen es nicht. Nicht enthalten sind KI-Anbindung, Suche nach Updates und das Aktualisieren der Datenreihen. Auf Geräten mit Fingerbedienung beginnen neue Planungen vorläufig mit 5'000 Pfaden.
- **Docker (#501):** `compose.yaml` und Image `ghcr.io/ingen63/vivaplan-web` für amd64 und arm64, ohne Root, mit schreibgeschütztem Dateisystem und ohne gespeicherte Daten; dazu ein Archiv für andere Webserver. Die Anleitung steht in `docs/WEBVERSION-BETRIEB.md`. Die Seite hat keine Anmeldung und ist für das Heimnetz gedacht.
- **Tablet, Smartphone und schmale Fenster (#499):** Eine Spalte mit unterer Leiste, einklappbare Navigation, grössere Tippflächen und Hinweistexte durch Tippen. Die neue Anordnung gilt unter 1100 px Breite auch in der Desktop-App.
- **Planungen im Browser (#500):** Öffnen und Speichern als `.vplan`-Datei, Warnung vor dem Verwerfen, Wiederherstellen nach dem Neuladen und «Alle Daten in diesem Browser löschen».
- **Ohne Netz und auf dem Startbildschirm (#502):** Mit HTTPS läuft die WebApp ohne Netz und lässt sich wie eine App ablegen; eine neue Version lädt sie erst auf Klick.
- **Eigene Datenreihen im Browser (#503):** Eigene Reihen lassen sich als CSV importieren und verwenden. Die Desktop-App ersetzt eine solche Reihe beim Öffnen der Planung durch «Welt (JST)» und weist darauf hin; die Ergebnisse sind dort dann anders.

### Tests und Entwicklung

- Rechenkern als WebAssembly ohne Dateisystem und Systemuhr (#496) und Rechnung in Teilen auf mehreren Kernen (#497), mit denselben Zahlen wie zuvor.
- Abhängigkeiten mit bekannter Lücke oder zurückgezogener Version aktualisiert (#494, #495); Prüfung mit clippy von Rust 1.101 (#88).

## Version 1.0.0

Erste stabile Version. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.9; Installationspakete gibt es für macOS, Windows und Linux. Die Pakete sind nicht signiert (#458): Beim ersten Start warnen macOS (Gatekeeper) und Windows (SmartScreen); wie man sie trotzdem öffnet, steht im README unter «Installation». Das automatische Update ist unter Linux (`.AppImage`) nicht geprüft; dort die neue Version von Hand laden (#460).

### Kann Ergebnisse ändern

- **Steuern in Teiljahren (#430):** Beginnt oder endet die Planung im Lauf eines Jahres, wird das Einkommen für den Steuersatz auf ein ganzes Jahr hochgerechnet; die Steuer gilt nur für die Monate der Planung.
- **Säule 3a (#478):** Die Einzahlungen enden mit dem Erwerbseinkommen und laufen nicht mehr bis zum Ende der 3a weiter; die Prüfung nennt den Monat.
- **AHV-Rente (#431, #488):** Eine AHV-Rente über der Maximalrente und eine AHV-Rente von 0 werden gemeldet.
- **Ereignisse (#444):** Ohne Altersguthaben nennt das Ereignis der Pensionierung keine Pensionskassen-Beträge mehr; die Zahlen bleiben gleich.

### Neu, geändert, behoben

- **KI-Server (#429, #445, #446, #449, #456):** Kompaktere, gerundete Antworten mit Jahreswerten im Spaltenformat, Aufteilung auf Cash, Obligationen und Aktien, Urteil in Worten, Notverkäufe und rollende Historie; `describe` erklärt die Besonderheiten der Ergebnisse. Ein Programmfehler beendet nur die Anfrage, nicht die Sitzung.
- **Fehler im KI-Server behoben (#432–#440, #443):** Neue Planung fragt nach Monatsbeträgen, Änderungstexte mit Beschriftungen statt Feldpfaden und ohne Platzhalter, Nebenbedingungen und Grenzen der Felder in `evaluate`, historischer Start innerhalb der Reihe, Fehler nicht doppelt, Hinweis auf den Rest gekürzter Antworten, Beschreibungen in `describe experiment`, Schema ohne interne Verweise.
- **Kommandozeile (#441, #442):** Kein Absturz bei abgebrochener Ausgabe; Beträge mit Tausendertrennung, richtige Ordnungszahlen und Einzahl.
- **Pakete und KI (#321, #427):** Das Ein-Klick-Paket `.mcpb` für Windows ist abgenommen, Linux folgt später (#462); die Skill über den KI-Server wartet auf Claude Desktop (#461).
- **Oberfläche (#468–#477, #480–#488):** Rückfrage vor «In Planung übernehmen», Grund bei inaktivem «Vergleichen», Prüfmeldungen am Zähler der Navigation, Pensionierung im Editor auffindbar, klarerer Strategievergleich und Ergebnisliste, Schweizer Zahlenformat, Info-Dialoge nur mit «OK», richtiger Planungsname im Kopf, Neustart nach «Verwerfen», Erfolgsquote, Kaufdatum, «ungespeichert» nach reiner Simulation, Beschriftungen und Übersetzungsreste.
- **Hilfe und README (#453, #467, #489):** Neue Teaser und Untertitel der Videos; Hilfe zur Säule 3a, zu den Meilensteinen je Rechenart und zur Cash-Reserve nachgeführt.

### Tests und Entwicklung

- Abhängigkeiten mit bekannten Lücken geprüft und aktualisiert (#457, #465); Tests unabhängig von der Systemsprache (#454); rote Tests auf main behoben (#448, #479).
- Tests für nicht erkannte Mutanten (#450, #451, #490), Regressionstest der Optimierungsziele (#463), Abnahme vor 1.0 bereinigt (#455).

## Version 1.0.0-rc.3

Dritter Release-Kandidat von 1.0. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.8; Installationspakete gibt es für macOS, Windows und Linux.

### Neu, geändert, behoben

- **Eigene Regel (#323, #328):** Neue Entnahmestrategie «Eigene Regel»: Die angebundene KI beschreibt die jährliche Entnahme als Ausdrucksbaum mit Parametern und Gedächtnis. Die App zeigt die Regel als Formel mit einer Tabelle der Parameter, nur lesend; Unter- und Obergrenze gelten wie bei den anderen Strategien.
- **Optimierung über viele Dimensionen (#326):** Experimente suchen mit `cma` (Evolutionsstrategie CMA-ES) über bis zu 30 stetige Dimensionen, variieren Gewichte auf einem Simplex, prüfen das Ergebnis auf einem zurückgehaltenen Teil der Daten (`holdout`) gegen Überanpassung und begrenzen den Aufwand mit `maxRuns`. Hilfe «Optimieren mit KI» (#328).
- **Hinweise für die KI (#327):** Der Katalog `describe` hat die Abschnitte `rules` und `recipes`, die Antwort von `evaluate` schlägt nächste Schritte vor (`next`).
- **Skill über den KI-Server (#427):** `vivaplan mcp` liefert die Skill «vivaplan» an KI-Programme, die Skills über MCP laden.
- **KI-Paket für Windows (#321):** Das Ein-Klick-Paket `.mcpb` für Claude Desktop gibt es auch für Windows.
- **Beta-Token entfernt (#426):** Aktivierungsdialog, Werkzeug und Feld «Beta token» im KI-Paket sind weg; ältere KI-Pakete starten weiter.

### Tests und Entwicklung

- CI-Fehler der Tests zur Skill über den KI-Server behoben (#427); Hilfetest zu den Grenzen der Kombinationen wieder grün (#428).

## Version 1.0.0-rc.2

Zweiter Release-Kandidat von 1.0. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.7; Installationspakete gibt es für macOS, Windows und Linux.

### Kann Ergebnisse ändern

- **Schweiz (Pictet) wieder da (#424):** Die Reihe «Schweiz (Pictet)» steht für Aktien und Obligationen wieder in der Anlagestrategie, mit Erlaubnis von Pictet Wealth Management. Planungen mit dieser Reihe rechnen wieder mit ihr statt mit dem Ersatz aus 1.0.0-beta.1 (#90); Planungen, die seither mit dem Ersatz gespeichert wurden, bleiben unverändert.

### Neu, geändert, behoben

- **Ohne Aktivierung (#425):** App, Kommandozeile und KI-Paket brauchen kein Beta-Token mehr.
- **KI-Paket nach einem Update (#412):** Ist das KI-Paket in Claude Desktop älter als die App, bietet die App beim Start das passende Paket zur Installation an.
- **Experimente (#423):** Ein Bereich mit Schrittweite 0 bringt den Rechenkern nicht mehr zum Absturz, sondern wird als ungültig gemeldet; sehr feine Bereiche werden gezählt, ohne alle Werte anzulegen.
- **Release-Kandidaten (#417):** Die Versionsprüfung lässt Versionen wie 1.0.0-rc.2 zu.
- **Sicherheit (#418):** Funde von Code Scanning in der Oberfläche behoben (Kopfzeilen des CSV-Exports, Setzen von Feldpfaden).

### Tests und Entwicklung

- Mutationstests: Wochenlauf in 8 Teilen mit Zeitgrenze relativ zur Testdauer, Prüfung der Ausschlüsse ohne Treffer, Tests für die nicht erkannten Mutanten vom 6.12.2026 (#419–#422).
- Test-Agent durch Hooks begrenzt, Prüfschranken aus dem Plugin dev-agents, MCP-Tests unabhängig von der Sprache der Umgebung (#413, #414, #416).

## Version 1.0.0-rc.1

Erster Release-Kandidat von 1.0. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.6; Installationspakete gibt es für macOS, Windows und Linux.

### Kann Ergebnisse ändern

Die Zahlen der Simulation bleiben gleich. Geändert hat sich, wie die App sie zeigt und welche Warnungen die Prüfung meldet.

- **Ungedeckter Fehlbetrag (#406, #408):** Ist das Vermögen aufgebraucht, zeigt die App den ungedeckten Fehlbetrag als positiven Betrag statt eines negativen Vermögens: in den Ergebnissen, den Szenarien, im Vergleich, in der Liste der Läufe und in der Optimierung. Reihenfolge und Farben richten sich weiter nach dem Vorzeichen.
- **Beiträge an die Pensionskasse nach dem Bezug (#409):** Die Prüfung warnt, wenn Beiträge über den Bezug der Pensionskasse hinaus erfasst sind; die Simulation rechnet sie wie bisher nicht.
- **Keine Warnung ohne Pensionskasse (#404):** Die Warnung zum Erwerbseinkommen nach der Auszahlung der Pensionskasse erscheint nicht mehr bei einer Person ohne Pensionskasse.

### Neu, geändert, behoben

- **CSV-Export (#108):** Die Jahreswerte lassen sich mit «Als CSV speichern…» als Tabelle speichern.
- **Auslöser von Verkäufen (#407):** Ein Verkauf, der nicht der geplante ist, nennt im Ereignisprotokoll seinen Auslöser mit den Werten (Notverkaufsschwelle, Tragbarkeit bei der Erneuerung, 3-Topf, Eintritt ins Pflegeheim).
- **Treppe (#410):** Die Stufen der Form «Treppe» bleiben beim Umschalten über «Faktor» erhalten.
- **Hilfe (#411):** Nur ein Klick auf das ⓘ öffnet die Hilfe; ein Klick auf das Feld oder seinen Namen setzt den Cursor ins Eingabefeld.
- **KI-Server (#405):** Gleiche Bezeichnungen von Einmalbeträgen erhalten im Ereignisprotokoll dieselben neutralen Namen wie in der Planung.

### Tests und Entwicklung

- KI-Durchsicht typischer Haushalte: zwölf erfundene Personas mit Prüfung der Abdeckung, Prüfanleitung, Ablaufskript und Folge-Tests (#295, #385–#387).
- Umbau für bessere Wartbarkeit ohne Verhaltensänderung abgeschlossen: gemeinsame Testhilfen, Eingaben je Person an einer Stelle, Rechenlogik aus der Oberfläche in den Rechenkern, grosse Dateien geteilt (#315, #392–#402).
- Bau im Hintergrund nach dem Commit läuft auch ohne Terminal (#403).

## Version 1.0.0-beta.5

Fünfte Vorabversion von 1.0. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.5; Installationspakete gibt es für macOS, Windows und Linux. Das KI-Paket für Claude Desktop startet jetzt den Rechenkern der installierten App: Wer das Paket von 1.0.0-beta.4 oder früher hat, installiert das neue Paket einmal, danach genügt nach jedem Update der App ein Neustart von Claude Desktop.

### Kann Ergebnisse ändern

Korrekturen aus einer Durchsicht der Simulation; sie betreffen meist nur Planungen mit der genannten Einstellung.

- **Vermögenssteuer (#360):** Sie rechnet mit dem liquiden Vermögen nach der Rendite des Dezembers (Stand 31. Dezember).
- **Start der Planung (#368):** Die Aufteilung beim Start rechnet die Lücke nach Renten und Heimkosten; Rentner beginnen mit einer kleineren Cash-Reserve.
- **Entnahme (#361, #362, #377, #378):** Bei Guardrails und Endowment zählt die erste Januar-Teuerung erst ab dem Monat der Pensionierung. Der Ausgabenfaktor wirkt bei der Entnahmerate nur auf Unter- und Obergrenze, in der Simulation gleich wie bei der Übernahme in die Planung. Die Entnahmerate im ersten Jahr rechnet nur die Einkommens- und Vermögenssteuer zum Startvermögen zurück, nicht die Kapitalbezugssteuer. Der geplante Konsum zählt die Einzahlung in die Säule 3a wie die Kennzahl Konsum.
- **3-Topf-Strategie (#364, #367):** Der Netto-Bedarf rechnet die 13. AHV-Rente und die indirekte Amortisation wie die Veranlagung. Beim Notverkauf in der Vorausschau fallen Steuer und Zins im Verkaufsmonat an, der Erlös kommt in Topf 3.
- **Immobilien und Hypotheken (#359, #365, #369, #372, #373, #374):** Die Tragbarkeit beim Kauf rechnet die Nebenkosten mit der Teuerung. Die Schätzung des Notverkaufs bei einer Erneuerung zählt Heimkosten, Einzahlung in die Säule 3a und Miete mit. Vor der ersten Hypothekarperiode gilt deren Zins. Ein Erlös, der für einen Kauf im Folgemonat reserviert ist, bleibt reserviert. Die Rückzahlung aus der Säule 3a erreicht die Tranche auch ohne eigenes Konto. Verkäufe eines Monats werden vor den Käufen gebucht, unabhängig von der Reihenfolge der Immobilien.
- **Optimierung und Vergleich (#363, #375):** Verläufe mit Meilenstein-Zeilen werden nach ihrem Monat geschnitten; ein Vergleich übernimmt fixe Renditen der Basis nur, wenn sie gleich verlaufen.
- **Kleinigkeiten (#379):** Rundung der 13. AHV-Rente; das steuerbare Vermögen in der Vorschau ist nie negativ.

### Neu, geändert, behoben

- **KI-Paket (#383, #384):** Das Paket enthält nur noch einen kleinen Starter, der den Rechenkern der installierten App startet; ein Update der App braucht kein neues Paket. Liegt die App nicht unter «Programme», nennt das neue Feld «VivaPlan app folder» ihren Ordner. Das passende Paket ist in der App enthalten: Ist das installierte Paket zu alt, weist die App beim Start darauf hin und installiert das neue mit einem Klick; unter *Hilfe → Mit KI verbinden …* steht derselbe Knopf.
- **Warnung «liquides Vermögen negativ» (#366)** erscheint nicht mehr, wenn ein Notverkauf ausgelöst wurde.
- **Hypothek ohne Tranche (#371):** «80 % des Kaufpreises» ohne Tranche meldet die Prüfung als Fehler, statt ohne Schuld zu rechnen.
- **macOS (#358):** Das Programm ist ad hoc signiert; macOS meldet die App aus der DMG nicht mehr als beschädigt.
- **Sicherheit (#381):** Abhängigkeit `cookie` aktualisiert.

### Tests und Entwicklung

- Durchsicht der Simulation mit Tests zu jeder Korrektur (#359–#380, #389); die Grenzen der Lebenshaltung sind auch mit indirekter Amortisation geprüft (#370), der Speicherbedarf vieler Läufe bleibt klein (#376).
- Umbau für bessere Wartbarkeit ohne Verhaltensänderung: Prüfung, Simulation und Oberfläche in kleinere Dateien geteilt, Grenzen für Funktionen und Dateien (#315–#320, #388, #390).
- Prüfablauf für das KI-Paket mit Start der App (#382); Prüfschranke gegen still abgeschwächte Tests, Checkliste für Anforderungen und Architekturentscheide (#391).

## Version 1.0.0-beta.4

Vierte Vorabversion von 1.0. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.4; Installationspakete gibt es für macOS, Windows und Linux. Das README verlinkt die Pakete direkt.

### Kann Ergebnisse ändern

- **Steuern nach Wohnort (#354, #355, #356, #357, #338):** Genf rechnet die Zusatzsteuer auf dem Vermögen, der Jura die Kirchensteuer in Prozent der Kantonssteuer, die Waadt die Reduktion der kantonalen Einkommenssteuer um 5 % (2026) und Uri die Kirchensteuer mit der eigenen einfachen Steuer der Landeskirchen. Im Wallis wird die Einkommenssteuer Verheirateter bei kleinem Einkommen nicht mehr negativ.
- **Säule 3a (#341):** Bezug und Einzahlungen richten sich nach dem Referenzalter statt nach dem AHV-Bezug: ordentlicher Bezug frühestens fünf Jahre davor, mit Erwerbseinkommen Aufschub bis fünf Jahre danach.
- **Grenzen der Lebenshaltung (#334):** Sie beziehen sich auf die Ausgaben einschliesslich Wohnen.
- **Einkünfte und Abzüge im Teiljahr (#342, #344):** Ein Eintrag mitten im Jahr gilt für die Monate bis zum nächsten Eintrag; ein Abzug ab einem Monat zählt anteilig im Steuerjahr.

### Neu, geändert, behoben

- **Negatives liquides Vermögen (#340):** Mit Wohneigentum und ohne Notverkauf warnt die Vorschau, die Kennzahl zeigt den tiefsten Wert, das Ereignis ist markiert.
- **Ausgaben im Editor (#335):** Hinweis pro Monat mit den geschätzten Steuern.
- **Mehr Platz für die Eingaben (#336, #337):** Die Vorschau lässt sich einklappen, die Felder sind so breit wie ihr Inhalt.
- **Listen mit Datum (#343)** sind nach Datum sortiert.
- **KI-Anbindung (#333, #345, #346, #347, #349, #350):** Die KI ändert im Ergebnis nur Felder, die die App zeigt, und nennt Änderungen, Ergebnisse und Einstellungen mit den Bezeichnungen der App; im KI-Paket verlangt nur das Speichern eine Rückfrage, und es startet auch mit dem Planordner «Dokumente».

### Tests und Entwicklung

- Referenzfälle aus den amtlichen Steuerrechnern für alle 26 Kantone (#293); Tessiner Tarif für Verheiratete bestätigt (#339); die Fälle aus dem ESTV-Steuerrechner sind nur noch Gegenprobe (#283).
- Fachliche Invarianten und Vergleichstests auf Zufallsplänen (#294, #352, #353); Tests der KI-Texte unabhängig von der Systemsprache (#351).

## Version 1.0.0-beta.3

Dritte Vorabversion von 1.0. Sie fasst die nicht veröffentlichten Vorabversionen 1.0.0-beta.4 bis 1.0.0-beta.6 zusammen und enthält alle Änderungen seither. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.3; Installationspakete gibt es für macOS, Windows und Linux. Ab dieser Version sucht die App auf Wunsch selbst nach neuen Versionen.

### Kann Ergebnisse ändern

- **Teuerung (#306, #279):** Beträge, die in der Realität mit der Teuerung wachsen, wachsen immer mit der Teuerung des Pfades; Ausnahmen für Stresstests unter «Experte». Die Teuerung im parametrischen Modell beginnt 1950, das Startjahr ist einstellbar. Bestehende Planungen rechnen wie bisher.
- **AHV (#284, #280):** Die AHV-Rente folgt alle zwei Jahre dem Mischindex, auch vor dem Bezug, mit der neuen Annahme «Reallohnsteigerung»; nominal sinkt sie nie unter den Vorjahreswert.
- **Hypothekarzinsen (#307):** SARON und erneuerte Festhypotheken folgen dem Zins- und Teuerungsumfeld des Pfades; die Margen stehen in den Einstellungen.
- **Steuerdaten aus Gesetzen (#287–#292, #296, #297):** Tarife, Abzüge und Regeln von Bund und Kantonen stammen aus Gesetzen und Verordnungen statt aus dem ESTV-Steuerrechner; das Wallis rechnet mit Indexierung und der Ermässigung für Verheiratete.
- **Neue Planungen (#303):** Sie beginnen mit Aktien «Welt (JST)» und kurzfristigen Obligationen.
- **Wohnanteil der Lebenshaltungskosten (#264):** Der abgezogene Wohnanteil umfasst Miete, Zins und Nebenkosten, nicht mehr die Amortisation. Ältere Planungen werden beim Öffnen angepasst (mit Hinweis); ihr Ergebnis bleibt gleich.
- **Perzentile (#265):** Die Ergebnisse öffnen in heutiger Kaufkraft; die Perzentile sind nach der gewählten Darstellung (nominal oder real) geordnet.
- **Steuerbarer Ertrag des Vermögens (#149):** Ein Satz pro Jahr für Aktien und Obligationen zählt zum steuerbaren Einkommen. Neue Planungen beginnen mit 2 % und 1 %, bestehende mit 0 %.
- **Ohne Pensionskasse (#253):** Der Schalter steht neu in der Karte «Pensionskasse» im Abschnitt Vorsorge. Ist er gesetzt, rechnet die Pensionskasse dieser Person mit 0 (kein Guthaben, keine Beiträge, keine Rente, kein Kapitalbezug); die erfassten Werte bleiben gespeichert, die Felder sind gesperrt.
- **Optimierung (#248):** Bei allen Verlaufsformen bleibt der Verlauf vor der Pensionierung erhalten; der optimierte Wert gilt ab der Pensionierung.
- **Verheiratet mit einer Person (#250):** «Verheiratet» gilt auch ohne zweite Person; dann rechnen die Steuern mit Tarifen und Abzügen für Verheiratete. Ältere Planungen mit einer Person werden beim Öffnen als unverheiratet übernommen und rechnen wie bisher (Hinweis); neue Planungen beginnen unverheiratet.
- **Steuern nach Kanton und Gemeinde (#63, #64, #65, #66):** Einkommens-, Vermögens- und Kapitalbezugssteuer rechnen im Modus «Wohnort» nach Kanton und Gemeinde, die Grundstückgewinnsteuer nach dem Kanton der Immobilie. Tarife wachsen mit der Teuerung, der Zweitverdienerabzug wirkt für Erwerbstätige.
- **Abzüge und Wohnort (#131, #151, #152, #228–#232):** Abzüge vom Einkommen mit Vorschlag des Kantons oder eigenen Zeilen, zusätzliche und einmalige Abzüge, Abzüge vom Vermögen, Steuerwert je Immobilie, Erwerbseinkommen als Jahresbetrag, zeitabhängiger Wohnort und grosse Säule 3a für Personen ohne Pensionskasse.
- **AHV (#190, #191, #198):** Die 13. AHV-Rente wird im Dezember ausbezahlt und zählt im Netto-Bedarf der 3-Topf-Strategie. Vorbezug und Aufschub kürzen bzw. erhöhen die Rente; der Plafond für Ehepaare gilt gesetzeskonform.
- **Immobilien und Strategien (#199, #204, #239):** Nicht tragbare Erneuerungen bei «Immobilien nie verkaufen» zählen; die Grenzen der Lebenshaltung gelten bei VPW und Endowment auch im Vergleich und in der Optimierung; Leitplanken ohne liquides Vermögen passen nichts an.
- **Erwerbseinkommen (#236):** Auf Wunsch endet das Erwerbseinkommen mit dem Bezug der Pensionskasse.

### Neu, geändert, behoben

- **Säule 3a (#300, #301, #310):** Bezug in Tranchen ab 60 bis 65 Jahren und Vorbezug für Wohneigentum in jedem Alter.
- **Automatische Updates (#309):** Beim ersten Start fragt die App, ob sie nach neuen Versionen suchen darf; ohne Zustimmung bleibt sie ganz ohne Netzwerk. Updates sind signiert.
- **Einstellungen in Reitern (#308):** Allgemein, Vorsorge, Simulation und Immobilien.
- **Steuern (#143, #281):** Steuerjahr, Quelle und Herkunft der Abzüge sind überall sichtbar, die Prüfung warnt bei alten Steuerdaten; das steuerbare Einkommen steht als Spalte neben den Steuern.
- **KI-Anbindung (#302, #304, #298):** Eine neue Planung lässt sich mit einem Dateinamen oder `~/` speichern; die KI kennt die Bezeichnungen der App für alle Auswahlfelder; Hinweis auf Inkognito-Chats und Datenschutz.
- **AHV-Rente in der Hilfe (#282):** erklärt als erwartete Rente mit 65.
- **Beta-Token (#270):** App und KI-Paket werden einmalig mit einem Beta-Token aktiviert.
- **Pflegeheim (#271):** Eigener Baustein mit Eintrittsalter, Kosten und Verkauf der Wohnung; Hinweis, wenn nach dem Verkauf der letzten Immobilie keine Wohnkosten mehr anfallen.
- **Steuern (#272–#275):** Neue Planungen rechnen mit den Steuern am Wohnort; der Abschnitt zeigt zuerst Gemeinde und Konfession, die übrigen Angaben als Annahmen, Einzelheiten unter «Experte». Abzüge lassen sich aus der letzten Steuerrechnung übernehmen, der Steuerwert der Immobilien hat eine Vorgabe in Prozent des Marktwerts, ein Einkauf in die Pensionskasse lässt sich direkt als Abzug erfassen.
- **Abzüge vom Vermögen (#249)** übersichtlich wie die Abzüge vom Einkommen.
- **Tragbarkeit (#266):** Wahlweise mit Vermögensverzehr und tieferer Belehnung ab der Pensionierung.
- **KI-Anbindung (#263, #269):** Der MCP-Server öffnet und speichert Planungen nur im freigegebenen Planordner, wahlweise nur lesend; eine neue Planung beginnt leer und die KI fragt die fehlenden Angaben ab.
- **README (#267, #277)** in vier Sprachen: Die App ist zu 100 % lokal, nur die KI-Anbindung sendet Daten an die gewählte KI.
- **Darstellung (#220):** Auswahl «Darstellung» im Einstellungsdialog mit Hintergrund des Themas.
- **VivaPlan mit einer KI nutzen (#208–#214, #216, #219):** Der MCP-Server `vivaplan mcp` öffnet, ändert, rechnet und vergleicht Planungen für Claude, ChatGPT, LM Studio und andere KIs, mit Fortschritt, Abbruch und Bestätigung langer Rechnungen. Menü «Hilfe» › «Mit KI verbinden» zeigt die Einrichtung; für Claude Desktop gibt es ein Ein-Klick-Paket `.mcpb` (#213). Daten gehen nur an die KI, die Sie selbst anbinden.
- **Verlaufsformen und Kennlinien (#217, #218, #243):** Werte können linear, nach Tabelle oder mit Faktor verlaufen und im Editor bearbeitet werden; Kennlinien machen Parameter vom Zustand abhängig.
- **Kommandozeile im Installationspaket (#206):** `vivaplan` nutzt denselben Datenordner wie die App.
- **Darstellung (#244, #255, #257, #259):** Zahlenfelder und die Auswahl «Steuerwert» werden in allen Sprachen nicht mehr abgeschnitten.
- **Steuerbares Vermögen in der Karte «Abzüge vom Vermögen» (#249):** Hinweis mit dem geschätzten steuerbaren Vermögen des ersten Steuerjahres und dem Anteil der Liegenschaften, Warnung bei fehlendem Steuerwert; die Details setzen es je Steuerjahr zusammen wie die Steuererklärung und bieten das Feld «Steuerwert» je Liegenschaft.
- **Eingabehilfe aus der Veranlagung (#251):** Neues Feld «davon Säule 3a laut Veranlagung», damit die Säule 3a mit «Einzahlungen in die Säule 3a abziehen» nicht doppelt abgezogen wird; Hinweis, solange das Feld leer ist.
- **Strategien vergleichen (#196, #197, #200, #201, #205):** Strategien lassen sich ohne Optimierung vergleichen, Ergebnisse der Optimierung speichern und wieder öffnen; Schalter «Immobilien nie verkaufen»; Hinweis, wenn die Untergrenze die Ausgaben bestimmt; Ergebnistabelle ohne waagrechtes Scrollen.
- **Dunkles Theme (#220, #235):** Einstellung «Darstellung» mit hellem und dunklem Theme; besserer Kontrast im Menü.
- **Bedienung (#143, #227, #233, #234, #241):** Steuern als Schätzung gekennzeichnet, zuletzt geöffnete Planungen im Menü «Datei», Tragbarkeit in den Einstellungen, lesbare Meldungen des Rechenkerns, übersichtlichere Karte «Abzüge vom Einkommen» mit Text für den Zweitverdienerabzug.
- **Einführungsvideos (#240, #242):** «VivaPlan in 2 Minuten» und «in 10 Minuten» in vier Sprachen, aus Menü «Hilfe», Willkommensdialog und Hilfe; sie öffnen den Browser.
- **Unterstützen (#237):** Freiwilliger Spendenlink «Buy me a coffee» im Menü «Hilfe», in der Navigation und unter «Über VivaPlan»; er öffnet den Browser.
- **Kommandozeile für KIs (#207, #215):** JSON-Ausgabe und Werte per Feldpfad ändern; Renditepfade werden für mehrere Varianten wiederverwendet (schneller).

### Tests und Entwicklung

- Schnellere und stabilere Tests (#226, #305, #311), Release Notes und Tests unter Windows (#278), veraltete Verweise auf die ESTV nachgeführt (#286).
- Linux-Paket enthält `vivaplan` wieder (#261), Speicherbedarf grosser Rechnungen gesenkt (#249), Clippy-Regel (#260), Messung des Steuereinflusses für weitere Haushalte (#276).
- Oberflächentests nachgeführt (#246, #247), Zeitgrenze im MCP-Test unabhängig von der Rechnergeschwindigkeit (#258).
- Golden-Zahlen im Push-Lauf verglichen (#195), Wertänderung der Liegenschaften unabhängig nachgerechnet (#194), Anforderungsbezug der Tests erweitert (#192).
- Robustheitstest aller Rechenbefehle (#221), Funde der Eigenschaftstests als Regressionstests (#223), Rust-Tests unter Windows (#225), übersprungene Tests als Fehler (#224), Laufzeitgrenze je Test (#226), Regeln für den Test-Agenten (#222).
- Release Notes in vier Sprachen mit sprachneutralem Titel (#188); mutants-diff wöchentlich (#202).

## Version 1.0.0-beta.2

Zweite Vorabversion von 1.0. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.2.

### Kann Ergebnisse ändern

- **Kapitalbezugssteuer unverheirateter Paare (#150):** Kapitalbezüge von Partnern, die nicht verheiratet sind, werden je Person besteuert und nicht mehr für den Haushalt zusammengerechnet. Das kann die Ergebnisse solcher Planungen ändern.

### Neu, geändert, behoben

- **Vier Sprachen (#170–#177):** Oberfläche, Menüs, Dateidialoge, Meldungen und Hilfe gibt es auf Deutsch, Englisch, Französisch und Italienisch. Beim ersten Start gilt die Sprache des Systems, danach die Wahl unter «Ansicht → Sprache». Zahlen und Daten bleiben in jeder Sprache im Schweizer Format. Namen aus dem Katalog der Optimierung und der Zeitreihen sind mitübersetzt.
- **Fachbegriffe und Prüfung der Übersetzungen (#179–#182):** Ein Fachglossar legt die amtlichen Begriffe je Sprache fest (z. B. AVS/LPP, caisse de pension, cassa pensione); eine automatische Prüfung vergleicht alle Übersetzungen mit dem Deutschen. Alle Texte haben in jeder Sprache Platz, auch mit den Schriften unter Linux und Windows.
- **Kommandozeile auf Englisch (#176):** `vivaplan` gibt Meldungen und Berichte englisch aus. Die Zahlen sind unverändert.
- **Neues App-Icon (#185):** «Gipfelweg – Abendrot», mit eigener Fassung für kleine Grössen und passendem Favicon.
- **Beispielplanung (#184):** Die Beispielplanung erscheint in der Sprache der Oberfläche.
- **Hilfe (#183):** Widersprüche zu Lebenshaltung, Kombinationen und 3a-Einzahlung behoben.

### Tests und Entwicklung

- Code intern englisch (#165–#169), Netzwerkfreiheit automatisch geprüft (#157), gemeinsame Testfälle der Steuerberechnung für Oberfläche und Rechenkern (#155, #156, #158).
- Beispieldateien englisch benannt und mit festen Zeilenenden (#186), Tests für bisher nicht erkannte Mutanten (#187).
- Release Notes in vier Sprachen mit automatischer Prüfung (#188).

## Version 1.0.0-beta.1

Erste Vorabversion von 1.0. Das Windows-Installationspaket `.msi` trägt die Versionsnummer 1.0.0.1, weil das MSI-Format keine Vorabversion wie «beta.1» kennt; die übrigen Pakete heissen 1.0.0-beta.1.

### Kann Ergebnisse ändern

- **Renditekriterium der 3-Topf-Strategie (#103):** Jeder Renditepfad trägt die Aktienrenditen der 12 Monate vor dem Simulationsstart mit. Das Renditekriterium gilt damit auch in den ersten 12 Monaten über volle 12 Monate. Das kann die Ergebnisse von Planungen mit 3-Topf-Strategie im ersten Jahr ändern.

### Neu, geändert, behoben

- **Vergleich der Ergebnisse (#115):** Der Vergleich gespeicherter Ergebnisse bietet dieselben Möglichkeiten wie ein einzelnes Ergebnis: nominal oder in heutiger Kaufkraft, alle Grafiken und die Jahreswerte, mit Wahl des Laufs (Perzentil).
- **Bezugslinie in den Grafiken (#114):** Die Linie bei 0 (bzw. bei 100 in der Wertentwicklung) ist in allen Ergebnisgrafiken deutlich hervorgehoben.
- **Menü (#112):** Ein Klick ins Menü links oder in die Prüfliste geht nicht mehr verloren, wenn gleichzeitig eine Vorschau eintrifft.

### Tests und Entwicklung

- Oberflächentests unabhängig von der Rechnerlast (#111), Übersichtsseite Testqualität mit geprüften Kriterien (#113), Speichergrenze für Testprozesse bei Mutationsläufen (#116).

## Version 0.8.1

- **Kommandozeile:** `vivaplan --version` nennt die Version (#93). Abbruch und Fortschritt gelten je Berechnung (#107, behebt #104); Abdeckungsschwelle und Mutationstests auch für Kommandozeile und App (#105, #106).
- **Monte Carlo parametrisch je Aktienindex (#100):** Die Vorschlagswerte für Rendite, Streuung und Kurssprünge entstehen zur Laufzeit aus der Reihe des gewählten Aktienindex (Welt, Schweiz, S&P 500, «Welt individuell») und liegen nahe am historischen Bootstrap. Von Hand geänderte Werte bleiben beim Wechsel des Index.
- **Monte Carlo parametrisch mit Obligationen und Inflation (#101):** Obligationen und Inflation sind zufällig und mit den Aktien korreliert (Matrix je Kombination, im Reiter «Simulation» sichtbar). **Das ändert die Ergebnisse bestehender parametrischer Planungen;** ihre eigenen Parameter bleiben, beim Öffnen erscheint ein einmaliger Hinweis.
- **Steuern nach Steuerjahr (#109):** Die Jahreswerte zeigen die Einkommens- und Vermögenssteuer in der Zeile des Steuerjahres, für das sie gelten. Bezahlt wird sie weiter im Mai des Folgejahres, Vermögen und Liquidität ändern sich nicht.
- **Speichern vor der Simulation (#110):** Bei ungespeicherten Änderungen fragt die Desktop-App vor der Simulation, ob gespeichert werden soll; abschaltbar in den Einstellungen.

## Version 0.8.0: erster öffentlicher Stand

VivaPlan ist ein lokales Planungswerkzeug für die Pensionsplanung in der Schweiz. Alle Daten bleiben auf dem eigenen
Rechner; die App nutzt kein Netzwerk.

Funktionen dieses Standes:

- **Planung:** Personen, Einkommen, Vermögen, Ausgaben, Steuern und Meilensteine; Immobilien mit Kauf, Verkauf,
  Hypothek und Grundstückgewinnsteuer (Modelle Zürich und Aargau).
- **Anlagestrategie:** Zeitreihen aus historischen Daten (Shiller, SNB, JST) mit Gewichtung der Anlageklassen; die
  3-Topf-Strategie für Entnahmen.
- **Simulation:** fixe Renditen, historische Verläufe ab einem Startmonat und Monte Carlo (Bootstrap oder
  parametrisch).
- **Ergebnisse:** Zeitleiste, Jahreswerte, Grafiken, gespeicherte Ergebnisse und Parameter zu jedem Lauf.
- **Variationen und Optimierung:** Vergleich mehrerer Werte und Optimierung nach zwei Zielen, zum Beispiel
  «Kein Notverkauf von Immobilien».
- **Kommandozeile:** `vivaplan` für Berechnung, Prüfung und Import alter Konfigurationen.
- **Hilfe:** ein Handbuch mit Suche in der App.
