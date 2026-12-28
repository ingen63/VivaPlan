# Einstieg

## @start Was VivaPlan kann
Stichworte: Übersicht, Zweck, Pensionsplanung, Simulation

VivaPlan beantwortet die Frage, die sich vor der Pensionierung stellt: **Reicht das Geld, und wie sicher ist das?**

> Video: [VivaPlan in 2 Minuten](video:2min) zeigt den Überblick (öffnet den Browser).

Die App rechnet Ihre finanzielle Zukunft Monat für Monat durch, vom heutigen Tag bis zum Ende der Planung. Sie kennt die Schweizer Eigenheiten:

- Pensionskasse (2. Säule) mit Umwandlungssatz und Kapitalbezug, AHV (1. Säule) und Säule 3a
- Einkommens-, Vermögens-, Kapitalbezugs- und Grundstückgewinnsteuer
- Eigenheim mit SARON- oder Festhypothek, Tragbarkeitsrechnung der Banken, Miete
- eine zweite Person mit eigener Vorsorge (Ehepaar-Regeln)

Die Zukunft ist unsicher, vor allem die Börsenrenditen. Deshalb rechnet die App nicht nur einen Verlauf, sondern je nach Einstellung **tausende** (Monte Carlo oder alle historischen Startzeitpunkte) und zeigt, in wie vielen davon das Geld reicht. Wie die Renditen entstehen, ist das wichtigste Thema der App: siehe [Renditen & Daten](#s-returns).

Der Aufbau:

1. **Editor:** Sie erfassen die Planung in elf Abschnitten (links). Rechts sehen Sie sofort eine Vorschau des Vermögensverlaufs.
2. **Simulation starten:** Die App rechnet alle Läufe und zeigt die [Ergebnisse](#r-overview).
3. **Optimierung:** Die App sucht die [Entnahmestrategie](#s-optimize), die zu Ihren Zielen passt.
4. **Ergebnisse:** Jede Simulation wird als Ergebnis in der [Liste](#r-list) abgelegt, damit Sie sie später ansehen und vergleichen können.

## @quickstart Erste Planung in zehn Minuten
Stichworte: Anleitung, Beginn, Tutorial, Schritte

> Video: [VivaPlan in 10 Minuten](video:10min) führt durch die erste Planung (öffnet den Browser).

Starten Sie mit der Beispielplanung, die beim Öffnen geladen ist, und ändern Sie sie Schritt für Schritt auf Ihre Verhältnisse.

Die Checkliste **«Erste Schritte»** rechts über der Prüfung führt durch dieselben acht Schritte. Ein Klick auf einen Schritt öffnet den Abschnitt, ⓘ die Hilfe dazu. Ein Abschnitt gilt als erledigt, sobald Sie darin einen Wert ändern oder ihn von Hand abhaken; «Rückgängig» nimmt den Haken nicht weg. «Simulation starten» ist erledigt, sobald eine Simulation ohne Abbruch durchgelaufen ist. Mit ✕ blenden Sie die Liste aus,
<!-- app -->
über *Hilfe → Erste Schritte* wieder ein.
<!-- web -->
über «Erste Schritte» unten in der Navigation wieder ein.
<!-- all -->
Sind alle Schritte erledigt, klappt sie zu. Der Fortschritt gilt für Sie auf diesem Gerät, nicht für eine einzelne Planung, und steht nicht in der Planungsdatei.

1. **[Haushalt & Projekt](#s-general):** Name und Geburtsmonat eintragen.
2. **[Meilensteine](#s-milestones):** Bezug Pensionskasse, AHV-Bezug, Start und Ende der Simulation festlegen. Das Ende sollte so spät sein, dass Sie es nicht überleben möchten (zum Beispiel Alter 95).
3. **[Vorsorge](#s-pension):** Aktuelles Pensionskassenguthaben, Umwandlungssatz, Kapitalbezug und AHV-Rente aus Ihren Vorsorgeausweisen eintragen.
4. **[Einnahmen & Ausgaben](#s-flows):** Erwerbseinkommen pro Jahr (wie in der Steuererklärung) und Lebenshaltungskosten pro Monat. Die Kosten brauchen einen realistischen Wert, hier steckt der grösste Hebel.
5. **[Vermögen & Anlage](#s-wealth):** Aktien, Obligationen und Cash per Simulationsstart, dazu der angestrebte Aktienanteil.
6. **[Simulation](#s-returns):** Für eine erste Einschätzung «Monte Carlo · historisch» wählen. Die Indizes (zum Beispiel «Welt (JST)») legen Sie bei der [Anlagestrategie](#f-ret-series) unter «Vermögen & Anlage» fest.
7. **[Steuern](#s-taxes):** Die Sätze der Beispielplanung durch die Ihres Wohnorts ersetzen (Steuerrechner Ihres Kantons).
8. **Simulation starten** (Knopf oben rechts oder ⌘↩). Links neben dem Knopf steht eine grobe Schätzung der **Dauer**. Während der Berechnung zeigt ein **Fortschrittsbalken** den Stand und die geschätzte Restzeit; mit **Abbrechen** stoppen Sie die Rechnung und kehren zur Planung zurück.

Die Prüfung rechts unten zeigt Fehler und Hinweise, noch bevor Sie rechnen. Fehler verhindern die Simulation, Hinweise nicht. Die Zahl neben einem Abschnitt in der Navigation links nennt seine Meldungen, wenn Sie mit der Maus darauf zeigen oder sie mit der Tabulatortaste ansteuern (höchstens fünf, Esc schliesst). Ein Klick darauf öffnet den Abschnitt beim ersten betroffenen Feld; gehört die Meldung zu keinem Feld, öffnet sich die Vorschau mit der Prüfung.

> Tipp: Drücken Sie **F1** in einem Eingabefeld, dann erscheint genau die Hilfe zu diesem Feld.

## @bedienung Bedienung und Tastenkürzel
Stichworte: Menü, Tastatur, speichern, öffnen, rückgängig, F1, Sprache, zuletzt geöffnet, unterstützen, Spende, Kaffee, Video, Einführungsvideo

- **Datei:** Neu (eine **leere Planung mit Standardwerten**: Start im aktuellen Monat, ohne Projektname, eine Person ohne Namen, keine Beträge und Immobilien; Renditen, Steuertabellen und Strategieparameter übernehmen die Standardwerte), Öffnen,
<!-- app -->
  Zuletzt geöffnet,
<!-- all -->
  Speichern, Speichern unter. Eine Planung ist eine einzelne Datei mit der Endung `.vplan`. Sie lässt sich kopieren und archivieren.
<!-- web -->
  «Speichern» schreibt in Chrome und Edge in die geöffnete Datei; bei einer neuen Planung fragt der Browser nach dem Ort. Andere Browser (zum Beispiel Safari und Firefox, auch auf iPhone und iPad) können das nicht: Dort lädt «Speichern» die Datei in den Ordner für Downloads herunter, und die Planung gilt als «heruntergeladen». «Speichern unter» fragt dann nach dem Dateinamen.
<!-- all -->
<!-- app -->
- **Zuletzt geöffnet:** Das Untermenü unter Datei → Öffnen zeigt die bis zu 10 Planungen, die Sie zuletzt geöffnet oder gespeichert haben, die neueste zuoberst (Dateiname ohne `.vplan`; bei gleichen Namen mit dem Ordner). Ein Klick öffnet die Planung wie «Öffnen …»; bei ungespeicherten Änderungen fragt die App zuerst nach. Gibt es die Datei nicht mehr, meldet die App das und entfernt den Eintrag. «Liste löschen» leert die Liste; ist sie leer, steht dort «Keine Einträge».
<!-- all -->
<!-- app -->
- **Start und Beenden:** Die Desktop-App öffnet beim Start die Planung, die Sie zuletzt geöffnet oder gespeichert haben; der Dateiname steht im Kopf und im Fenstertitel. Gibt es keine, ist die Datei verschwunden oder nicht lesbar, öffnet sie die mitgelieferte **Beispielplanung** (mit Hinweis auf den Dateinamen, ausser beim allerersten Start). Die Beispielplanung gilt als neue, ungespeicherte Planung: «Speichern» fragt nach einem Ort, sie wird nie überschrieben. Solange sie keine Datei hat, zeigen Kopf und Fenstertitel «Beispielplanung»; eine leere Planung (Datei → Neue Planung) heisst «Neue Planung». Beim Beenden mit ungespeicherten Änderungen (Schliessen-Knopf des Fensters, ⌘Q bzw. Ctrl+Q oder Datei → Beenden) fragt die App, ob Sie speichern, verwerfen oder abbrechen wollen. «Abbrechen» lässt die App offen; bricht die Ortsabfrage beim Speichern ab, bleibt sie ebenfalls offen. Gemerkt wird nur der Dateipfad, lokal im Datenordner der App.
<!-- web -->
- **Start und Ende:** VivaPlan beginnt im Browser immer mit der mitgelieferten **Beispielplanung**; Ihre eigene Planung öffnen Sie mit «Öffnen» aus Ihrer Datei. Die Beispielplanung gilt als neue, ungespeicherte Planung und wird nie überschrieben. Bei ungespeicherten Änderungen warnt der Browser, bevor Sie die Seite schliessen oder neu laden (Safari auf iPhone und iPad warnt meist nicht).
- **Wiederherstellen:** VivaPlan sichert ungespeicherte Änderungen wenige Sekunden nach der Eingabe im Browser. Wird die Seite geschlossen oder neu geladen, bietet sie beim nächsten Mal **«Wiederherstellen»** oder **«Verwerfen»** an, mit Dateiname und Zeitpunkt; «Abbrechen» verschiebt die Wahl. Auch eine heruntergeladene Planung bleibt so gesichert. Jeder offene Tab sichert für sich. Nach dem Wiederherstellen gilt die Planung als ungespeichert, und «Speichern» fragt wieder nach der Datei. **Das ersetzt das Speichern nicht:** Der Browser kann seinen Speicher löschen, sicher ist nur die Datei. Sagt ein Hinweis oben «Der Browser speichert nicht», ist der Speicher voll oder gesperrt; rechnen können Sie trotzdem.
<!-- all -->
<!-- app -->
- **Speichern vor der Simulation:** Hat die Planung ungespeicherte Änderungen, fragt die Desktop-App vor jeder Simulation, ob Sie speichern wollen: «Speichern» (bei einer neuen Planung mit Ortsabfrage), «Ohne Speichern simulieren» oder «Abbrechen». Die Rückfrage lässt sich in den Einstellungen abschalten.
<!-- all -->
- **Willkommen:** Beim allerersten Start fragt die App, wie Sie beginnen möchten: **Beispiel erkunden** (lädt die Beispielplanung und öffnet die Hilfe [Was VivaPlan kann](#start)), **Eigene Planung beginnen** (lädt die Beispielplanung als Vorlage, öffnet «Haushalt & Projekt» und setzt die Checkliste [Erste Schritte](#quickstart) zurück) oder **Leere Planung**
<!-- app -->
  (wie Datei → Neu).
<!-- web -->
  (wie der Knopf «Neu»).
<!-- all -->
  Esc schliesst den Dialog ohne Änderung.
<!-- app -->
  Danach erscheint er nicht mehr von selbst; *Hilfe → Willkommen …* öffnet ihn jederzeit, bei ungespeicherten Änderungen mit Rückfrage. Wird die App mit einer Datei gestartet (Doppelklick), erscheint er nicht.
<!-- web -->
  Danach erscheint er in diesem Browser nicht mehr von selbst; «Willkommen …» unten in der Navigation öffnet ihn jederzeit, bei ungespeicherten Änderungen mit Rückfrage.
<!-- all -->
- **Rückgängig / Wiederholen:** ⌘Z und ⇧⌘Z (unter Windows und Linux Ctrl+Z und Ctrl+Shift+Z) machen Eingaben rückgängig.
- **Abschnitte wechseln:**
<!-- app -->
  ⌘1 bis ⌘9 und ⌘0 springen zu den Abschnitten, ⌘↑ und ⌘↓ gehen einen weiter oder zurück.
<!-- web -->
  ⌘↑ und ⌘↓ gehen einen Abschnitt weiter oder zurück.
<!-- all -->
  In den Ergebnissen wechseln dieselben Tasten die Registerkarte.
- **Hilfe:** **F1** öffnet die Hilfe zum aktuellen Thema (je nachdem, wo Sie gerade sind: Feld, Abschnitt, Ergebnisgrafik). Der Knopf «? Hilfe» und die Zeichen ⓘ neben Feldern tun dasselbe. ⌘⇧? öffnet das Inhaltsverzeichnis, Esc schliesst die Hilfe.
- **Vorschau einklappen:** Der Knopf ▶ oben in der Vorschau klappt sie zu einem schmalen Streifen ein (mit dem Ergebnis in Kurzform); ◀ klappt sie wieder aus. Der Editor nimmt die frei gewordene Breite. Die Wahl bleibt beim Wechsel des Abschnitts und beim nächsten Start erhalten. Ist das Fenster ab 1100 px Breite zu schmal für Navigation, Eingaben (mindestens 900 px) und Vorschau, klappt die App die Vorschau selbst ein und öffnet sie wieder, sobald das Fenster breit genug ist; reicht auch das nicht, lassen sich die Eingaben waagrecht scrollen. Die Felder werden dabei nicht umgeordnet. Schmalere Fenster: siehe [Smartphone, Tablet und schmale Fenster](#small).
- **Zeitleiste:** Über dem Editor zeigt sie alle Meilensteine. Ein Klick darauf öffnet die Meilensteine. Unter der Linie stehen die **Immobilienereignisse** der Vorschau (grüne Dreiecke für Kauf und Verkauf, orange für Notverkäufe) mit Kurzbeschriftung wie «Kauf Wohnung 09.2027». Bei mehr als 15 Ereignissen erscheinen nur die Symbole, der Text steht dann im Tooltip.
- **Zeitabhängige Werte:** Viele Beträge lassen sich als Konstante oder als Abfolge von Werten erfassen, siehe [Zeitabhängige Werte](#f-timed).
- **Sprache:**
<!-- app -->
  Menü *Ansicht → Sprache* oder die [Einstellungen](#f-settings).
<!-- web -->
  In den [Einstellungen](#f-settings).
<!-- all -->
  Der Wechsel wirkt sofort; Planung und Ansicht bleiben. Die Hilfe erscheint in der gewählten Sprache; ist ein Kapitel noch nicht übersetzt, erscheint es deutsch.
- **Einführungsvideos:**
<!-- app -->
  *Hilfe → Einführungsvideos …* zeigt
<!-- web -->
  «Einführungsvideos …» unten in der Navigation zeigt
<!-- all -->
  die Videos «VivaPlan in 2 Minuten» und «VivaPlan in 10 Minuten»; der Willkommensdialog hat den Link «VivaPlan in 2 Minuten ansehen». Ein Klick öffnet das Video in der eingestellten Sprache
<!-- app -->
  in Ihrem Browser (Internet Archive).
<!-- web -->
  in einem neuen Tab (Internet Archive).
<!-- all -->
<!-- app -->
- **Mit KI verbinden:** *Hilfe → Mit KI verbinden …* zeigt, wie Sie VivaPlan in Claude Desktop, Claude Code, der ChatGPT-Desktop-App oder LM Studio einrichten, je mit dem Ort der Einrichtung und einer Zeile zum Kopieren ([KI-Programme verbinden](#ref-mcp)). VivaPlan richtet dabei nichts selbst ein.
<!-- all -->
- **VivaPlan unterstützen:** VivaPlan ist kostenlos. Wenn Sie den Autor freiwillig mit einem Kaffee unterstützen möchten:
<!-- app -->
  *Hilfe → VivaPlan unterstützen…*, die Zeile «☕ VivaPlan unterstützen» unten in der Navigation oder der Link im Fenster «Über VivaPlan» öffnen die Seite buymeacoffee.com/vivaplan in Ihrem Browser. Die App selbst lädt dabei nichts aus dem Internet.
<!-- web -->
  Die Zeile «☕ VivaPlan unterstützen» unten in der Navigation oder der Link im Fenster «Über VivaPlan» öffnen die Seite buymeacoffee.com/vivaplan in einem neuen Tab.
<!-- all -->

Die vollständige Liste der Tastenkürzel
<!-- app -->
steht im Menü *Hilfe → Tastenkürzel* und im [Referenzkapitel](#ref-shortcuts).
<!-- web -->
zeigt ⌘/; sie steht auch im [Referenzkapitel](#ref-shortcuts).
<!-- all -->
Fenster, die nur informieren (zum Beispiel «Über VivaPlan» und die Tastenkürzel), haben einen einzigen Knopf «OK»; Esc und Return schliessen sie.

## @small Smartphone, Tablet und schmale Fenster
Stichworte: Handy, Smartphone, Tablet, Finger, tippen, antippen, kleiner Bildschirm, schmal, Menü

Unter 1100 px Breite ordnet sich die Oberfläche neu; Funktionen und Ergebnisse bleiben dieselben.

- **Menü ☰:** Oben bleiben «Simulation starten» und ☰. Hinter ☰ liegen «Neu», «Öffnen», «Speichern» und die übrigen Knöpfe.
- **Tablet (700 bis 1099 px):** Die Navigation lässt sich mit dem Knopf an ihrem oberen Rand einklappen. ◀ öffnet die Vorschau über den Eingaben, ▶ schliesst sie.
- **Smartphone (unter 700 px):** Alle Felder stehen untereinander. Die Leiste unten wechselt zwischen «Eingaben», «Vorschau» und «Ergebnisse»; die Zeitleiste steht in der Vorschau. Breite Tabellen und Grafiken lassen sich für sich seitlich schieben.
- **Hinweise mit dem Finger:** Was sonst beim Zeigen mit der Maus erscheint, kommt beim Antippen. Bei Knöpfen und Feldern halten Sie den Finger etwa eine halbe Sekunde darauf. Der Zähler in der Navigation zeigt beim ersten Tippen seine Meldungen, beim zweiten springt er zum Feld.
- **Grafiken:** Antippen zeigt die Werte des Jahres. In den Ergebnissen wählen Sie einen Bereich, indem Sie den Finger darüber ziehen; «Alles» zeigt wieder den ganzen Zeitraum.

<!-- web -->
## @offline Ohne Netz und auf dem Startbildschirm
Stichworte: offline, ohne Internet, installieren, App, Startbildschirm, Home-Bildschirm, neue Version, aktualisieren, iPhone, iPad, Android

VivaPlan funktioniert nach dem ersten Besuch auch ohne Netz: Simulation, Optimierung, Zeitreihen, Steuertarife, alle Sprachen und die Hilfe. Beim ersten Besuch lädt der Browser dafür alle Dateien der Seite. Sind sie vollständig da, meldet VivaPlan **«offline bereit»**; danach steht das auch in den [Einstellungen](#f-settings), Reiter «Allgemein».

Voraussetzung ist eine Adresse mit **HTTPS** und ein Browser, der das unterstützt. Fehlt etwas davon, steht in den Einstellungen nichts dazu; VivaPlan rechnet trotzdem, braucht aber zum Laden der Seite das Netz.

**Auf dem Startbildschirm ablegen:** VivaPlan öffnet sich dann wie eine App in einem eigenen Fenster.

- **iPhone und iPad:** in Safari auf *Teilen* tippen, dann *Zum Home-Bildschirm*.
- **Android:** in Chrome das Menü ⋮ öffnen, dann *Zum Startbildschirm hinzufügen* oder *App installieren*.
- **Chrome und Edge am Computer:** das Installationssymbol rechts in der Adresszeile.

**Eigener Speicher auf iPhone und iPad:** Die abgelegte App hat dort einen anderen Speicher als Safari. Einstellungen, Ergebnisliste und nicht gespeicherte Planungen aus Safari erscheinen in ihr nicht, und umgekehrt. Speichern Sie Ihre Planung deshalb zuerst in Safari als Datei und öffnen Sie diese in der App. Öffnen Sie die App einmal mit Netz und warten Sie auf «offline bereit». «Alle Daten in diesem Browser löschen …» wirkt nur dort, wo Sie es wählen.

**Neue Version:** Gibt es eine, erscheint oben ein Hinweis. VivaPlan arbeitet mit der bisherigen Version weiter, bis Sie **«Neue Version laden»** wählen, auch nach einem Neustart. Danach laden alle offenen Tabs neu, und Ihre Planung ist wieder da, bei ungespeicherten Änderungen weiterhin als ungespeichert. «Speichern» fragt danach einmal nach der Datei.
<!-- all -->

## @privacy Datenschutz und lokale Daten
Stichworte: Internet, Cloud, Speicherort, Sicherheit, Netzwerk, Updates

<!-- app -->
Berechnen und Speichern laufen ganz auf Ihrem Rechner, ohne Internet; die App lädt keine Daten und sendet keine Auswertungen. Daten verlassen den Rechner nur, wenn Sie selbst eine KI anbinden und nutzen (siehe den Punkt zu KI-Programmen unten). **Die App selbst verbindet sich nur für die Suche nach Updates mit dem Internet, und nur mit Ihrer Zustimmung:** Beim ersten Start fragt VivaPlan, ob es beim Start nach neuen Versionen suchen darf. Mit «Ja» fragt die App die Download-Seite von VivaPlan auf GitHub ab; übertragen werden nur die Version von VivaPlan und das Betriebssystem (und wie bei jedem Internetzugriff die IP-Adresse), nie Planungsdaten. Mit «Nein» bleibt die App ganz ohne Internet. Die Wahl lässt sich jederzeit ändern ([Einstellungen](#f-settings), Reiter «Allgemein»). Nur zwei Arten von Links öffnen Ihren Browser: die [Einführungsvideos](#start) und der Spendenlink «VivaPlan unterstützen» ([Bedienung](#bedienung)). Die Adressen stehen fest in der App; die App selbst lädt dabei nichts.
<!-- web -->
VivaPlan läuft ganz in Ihrem Browser. Der Server liefert nur die Dateien der Seite aus (Programm, Texte, Hilfe und Zeitreihen); gerechnet wird auf Ihrem Gerät. **Ihre Planung, Ihre Eingaben und Ihre Ergebnisse werden nie an einen Server gesendet**, es gibt weder Benutzerkonto noch Auswertungen noch Cookies. Wie bei jeder Webseite sieht der Betreiber des Servers beim Laden Ihre IP-Adresse und die Angaben, die der Browser von sich aus mitschickt (zum Beispiel Name und Version des Browsers). Nur zwei Arten von Links öffnen eine andere Seite, und nur auf Ihren Klick: die [Einführungsvideos](#start) und der Spendenlink «VivaPlan unterstützen» ([Bedienung](#bedienung)).
<!-- all -->

- **Planungen** liegen dort, wo Sie die `.vplan`-Datei speichern.
<!-- app -->
  Die Pfade der zuletzt geöffneten oder gespeicherten Planungen (Liste «Zuletzt geöffnet») stehen in der Datei `einstellungen.json` im Datenordner der App.
<!-- web -->
  Die Einstellungen und nicht gespeicherte Planungen ([Wiederherstellen](#bedienung)) stehen im Speicher Ihres Browsers. Wer diesen Browser auf Ihrem Gerät benutzen kann, kann sie lesen.
<!-- all -->
<!-- app -->
- **Zeitreihen** (die Datenbibliothek) liegen im Datenordner der App. Unter macOS ist das `~/Library/Application Support/ch.vivaplan-app.desktop/Zeitreihen`.
<!-- web -->
- **Zeitreihen** (die Datenbibliothek) sind ein fester Teil der Seite und werden mit ihr geladen.
<!-- all -->
<!-- app -->
- **Die Liste der Ergebnisse** liegt im lokalen Speicher der App (nicht in der Planungsdatei). Wer Ihren Benutzer-Account auf diesem Rechner hat, kann sie lesen. Löschen Sie Einträge, die Sie nicht aufbewahren möchten.
<!-- web -->
- **Die Liste der Ergebnisse** liegt im Speicher Ihres Browsers (nicht in der Planungsdatei). Wer diesen Browser auf Ihrem Gerät benutzen kann, kann sie lesen. Löschen Sie Einträge, die Sie nicht aufbewahren möchten. Löschen Sie die Websitedaten im Browser oder benutzen Sie ein privates Fenster, gehen die Liste, die Einstellungen, eigene Zeitreihen und nicht gespeicherte Planungen verloren. Auch der Browser selbst kann seinen Speicher löschen, zum Beispiel wenn der Platz knapp wird oder Sie die Seite länger nicht besuchen. Sicher ist nur Ihre Datei.
- **Alles löschen:** «Alle Daten in diesem Browser löschen …» in den [Einstellungen](#f-settings) (Reiter «Allgemein») entfernt nach einer Rückfrage alles, was VivaPlan in diesem Browser gespeichert hat. Ihre Dateien bleiben. Benutzen Sie das vor allem auf einem fremden oder gemeinsamen Gerät. Auch die Dateien für den Betrieb [ohne Netz](#offline) werden entfernt; beim nächsten Besuch lädt der Browser sie neu.
<!-- all -->
<!-- app -->
- **KI-Programme:** Verbinden Sie VivaPlan mit einer KI ([KI-Programme verbinden](#ref-mcp)), liest die KI über das Programm `vivaplan mcp` Daten Ihrer Planung. Mit einer Cloud-KI (zum Beispiel Claude oder ChatGPT) gehen diese Daten an deren Anbieter. Mit einem lokalen Modell (zum Beispiel in LM Studio) bleiben sie auf Ihrem Rechner. VivaPlan selbst sendet nichts.
<!-- all -->

<!-- app -->
Neue Daten der Bibliothek (Shiller, SNB) laden Sie selbst von deren Webseiten herunter und lesen sie über die Knöpfe bei der [Anlagestrategie](#f-ret-series) ein.
<!-- all -->

## @limits Grenzen des Modells
Stichworte: Annahmen, nicht berücksichtigt, Beratung, Haftung, Todesfall

VivaPlan ist ein **Rechenwerkzeug**, keine Anlage-, Steuer- oder Vorsorgeberatung. Ein Ergebnis gilt nur für die eingegebenen Annahmen. Besonders wichtig:

- **Die Zukunft ist nicht die Vergangenheit.** Historische Renditen sind keine Prognose. Siehe [Fallstricke bei den Renditen](#ret-pitfalls).
- **Steuern sind vereinfacht:** Satztabellen, linear interpoliert, mal Steuerfuss. Abzüge, Progression im Detail und Kantonsbesonderheiten fehlen. Die Ergebnisse zeigen deshalb eine **geschätzte Steuer**, siehe [Wie genau ist die Steuer?](#tax-accuracy).
- **Nicht gerechnet werden:** Todesfälle und Hinterlassenenrenten, Erbschaften ausser als einmaliger Betrag, Pflegekosten (ausser Sie erfassen sie als Ausgaben), Gesetzesänderungen, Anlagekosten und Gebühren, Zinsen auf Cash.
- **Immobilien** sind vereinfacht: Marktwert mit Teuerung, Hypotheken in Tranchen, Notverkauf nach einfacher Regel.
- **Optimierte Strategien** gelten nur für die Eingaben, mit denen sie berechnet wurden, siehe [Fallstricke der Optimierung](#o-pitfalls).

Prüfen Sie wichtige Entscheide immer mit Fachpersonen. Den vollständigen [Haftungsausschluss](#disclaimer) finden Sie im nächsten Abschnitt.

## @disclaimer Haftungsausschluss
Stichworte: Haftung, Gewähr, Disclaimer, Beratung, Verantwortung, Recht, Hinweis

Beim ersten Start bestätigen Sie eine Kurzfassung dieses Hinweises. Ändert sich der Text, fragt die App erneut. Alle Ergebnisseiten tragen unten den Vermerk «Modellrechnung ohne Gewähr. Keine Steuer- oder Anlageberatung.».

**1. Kostenloses Angebot.** VivaPlan wird aus der Schweiz unentgeltlich zur Verfügung gestellt. Es besteht kein Anspruch auf Verfügbarkeit, Updates, Fehlerbehebung oder Support.

**2. Keine Beratung.** Die App ist ein Rechenhilfsmittel für die persönliche Planung. Sie ist **keine Steuer- oder Anlageberatung**. Sie bietet keine Anlage-, Finanz-, Steuer-, Vorsorge- oder Rechtsberatung und gibt keine Empfehlungen zum Kauf oder Verkauf von Finanzinstrumenten oder Immobilien.

**3. Modellrechnungen ohne Gewähr.** Alle Ergebnisse beruhen auf Ihren Eingaben sowie auf vereinfachten Annahmen zu Rendite, Kosten, Teuerung, Steuern und Lebenserwartung. Tatsächliche Entwicklungen können erheblich abweichen. Steuerberechnungen sind Schätzungen und bilden nicht alle kantonalen und kommunalen Regeln, Abzüge und Gesetzesänderungen ab. Für die Richtigkeit, Vollständigkeit und Aktualität der Berechnungen wird keine Gewähr übernommen.

**4. Eigene Verantwortung.** Entscheidungen, die Sie auf Grundlage der App treffen, liegen allein in Ihrer Verantwortung. Vor wichtigen finanziellen Entscheidungen, etwa zu Kapitalbezug, Hausverkauf oder Entnahmestrategie, sollten Sie eine qualifizierte Fachperson beiziehen.

**5. Haftung.** Die Haftung für Schäden jeder Art, insbesondere für Vermögensverluste, entgangenen Gewinn, Datenverlust oder Folgeschäden aus der Nutzung oder Nichtnutzung der App, wird ausgeschlossen, soweit gesetzlich zulässig. Ausgenommen ist die Haftung für Vorsatz und grobe Fahrlässigkeit.

**6. Daten.** Die App speichert Ihre Eingaben lokal auf Ihrem Gerät und überträgt keine Daten (siehe [Datenschutz und lokale Daten](#privacy)). Die Sicherung dieser Daten liegt in Ihrer Verantwortung.

**7. Anwendbares Recht.** Es gilt schweizerisches Recht.

Stand: 22. November 2026
