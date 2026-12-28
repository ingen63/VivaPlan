# VivaPlan – Entwicklung

Technische Beschreibung für Entwicklerinnen und Entwickler: Aufbau des Repos, Bauen, Kommandozeile, Datenbibliothek,
Projektdatei und die Rechenregeln Schritt für Schritt. Was die App kann, steht im [README](../README.md) und in
[BESCHREIBUNG.md](BESCHREIBUNG.md).

## Aufbau

| Ordner | Inhalt |
|---|---|
| `crates/engine/` | Bibliothek: Datenmodell, Simulation, Zeitreihen, Steuern, Prüfung, Import alter Konfigurationen; Tests unter `tests/` |
| `crates/engine/src/model/` | Datenmodell der Planung (#398): `model.rs` (Planung als Ganzes `Plan`, Format, Ziel, Optimierung, Projekt, Zeitreihen `Series`, Szenarien) und je Bereich ein Modul, über `pub use` unter `model::…` erreichbar: `household.rs` (Haushalt und Personen: Personen, Partner, Pflegeheim, Meilensteine, Pensionskasse, AHV, Einkommen und Ausgaben `Flows`), `wealth.rs` (Vermögen und Renditen), `withdrawal.rs` (Entnahme: Strategien und Parameter), `taxes.rs` (Steuern, Abzüge, Grundstückgewinnsteuer), `real_estate.rs` (Immobilien, Tragbarkeit, Hypotheken, Tranchen), `pillar3a.rs` (Säule 3a: Konten, Tranchen, Bezug), Unit-Tests in `tests.rs` |
| `crates/engine/src/sim/` | Monatliche Simulation (#319): `mod.rs` (Simulator), `run.rs` (Zustand des Laufs: `Run`, `PersonState`, `PropState`, #394), `compile.rs` (Planung übersetzen), `compile_property.rs` (Liegenschaften übersetzen, #394), `month.rs` (Monatsschritt in der Reihenfolge der Modulbeschreibung), `property.rs` und `mortgage.rs` (Immobilien, Hypothek, Tragbarkeit), `pillar3a.rs`, `withdrawal.rs` und `buckets.rs` (Entnahme, «3-Topf»), `taxes.rs`, `result.rs` (Ergebnisse), `views.rs` (Ansichten AHV und Säule 3a), `schedule_view.rs` (Tilgungsplan der Vorschau, #396), Unit-Tests in `tests.rs` |
| `crates/engine/data/` | Datenbibliothek: ausgelieferte Zeitreihen (`Shiller CHF.csv`, `Shiller USD.csv`, `Welt (JST).csv`, `Pictet CH.csv`), die Steuerdatei `steuern-<Jahr>.json` (#63) sowie in `crates/engine/data/quellen/` SNB-Auszüge und die JST-Tabelle mit Auszug (die Shiller-Originaldatei wird nicht mitgeliefert, siehe `QUELLEN.md`) |
| `crates/engine/assets/` | Beispielplanungen (`example.vplan`, Vorlage `new.vplan`) |
| `crates/cli/` | Kommandozeile `vivaplan` (Rechnen, Prüfen, Import, Vergleich, Entwicklungsserver); `main.rs` verteilt die Befehle, `args.rs` (Optionen, JSON-Ausgabe), `data.rs` (Datenordner der App, Projektdatei laden: `project`), Befehle in `cmd/` (`run`, `bench`, `validate`, `set`, `diff`, `import`, `library`, #397), `optimize.rs`, `evaluate.rs`, `describe.rs`, MCP-Server in `mcp/` |
| `crates/mcpb/` | Starter `vivaplan-mcpb` des KI-Pakets für Claude Desktop: startet die `vivaplan` der installierten App (#383) |
| `crates/web/` | Rechenkern als WebAssembly-Modul für den Browser (#496): `lib.rs` (Anfrage und Antwort als JSON, Teile #497), `abi.rs` (Funktionen für die Seite); `www/` Skripte der Webversion (#498): `web.js` (Vermittler), `worker.js`, `sw.js` und `offline.js` (ohne Netz, neue Versionen, #502), `files.js` (Dateien und Browser-Speicher, #500), `series.js` (eigene Zeitreihen, #503); `container/` Image und `compose.yaml` (#501) |
| `crates/app/` | Desktop-App (Tauri 2): Fenster, Dateidialoge, Anbindung an den Rechenkern; `src/main.rs` (Aufbau, Beenden, Rauchtest, Befehlsliste), Befehle nach Bereich (#397): `compute.rs` (Rechenkern), `files.rs` (Dateidialoge, Planungen, Importe), `plans.rs` (Start, Öffnen, zuletzt geöffnet, Fenstertitel), `menu.rs` (Menüs), `settings.rs` (Einstellungen, Updates), `info.rs` (Info, Beta, KI verbinden, Links) |
| `crates/app/ui/` | Oberfläche: Editor, Live-Vorschau, Ergebnisansicht (HTML/JS ohne externe Bibliotheken), Hilfe in `hilfe/` |
| `crates/app/ui/*.js` | Skripte der Oberfläche (#318), normale `<script>`-Dateien mit gemeinsamen globalen Namen, ohne Build-Schritt. Ladereihenfolge (`data-load` in `index.html`, danach `i18n.js` nach `api.js`): `util.js`, `charts.js`, `runs.js`, `optimum.js`, `app.js` (Grundgerüst: Konstanten, Zustand, `ACTIONS`, Einstellungen `Pref`, Darstellung `Theme`, Dialoge `dialogClosed`, Hilfsfunktionen, Zeit, Anbindung an den Rechenkern), `form.js` (Formularbausteine, Pflichteingaben, Meldungen am Feld und an den Zählern der Navigation), `editor.js` (Abschnitte «Allgemein» bis «Entnahme»), `editor-optimize.js` (Optimierung, Dauer, Fortschritt), `editor-taxes.js` (Steuern: Grundstückgewinnsteuer, Wohnort, Steuerrechnung), `editor-deductions-realestate-scenarios.js` (Steuern: Abzüge, Annahmen, Zeichnen; Immobilien, Szenarien), `render.js` (berechnete Anzeigen, Zeichnen des Editors), `commands.js` (Ereignisse, Rückgängig, Tastenkürzel, Links, Videos, KI verbinden, Menü), `actions.js` (Aktionen der Knöpfe und des Menüs, Dateien, Dialoge), `settings.js` (Einstellungen), `results.js` (Ergebnisansicht, Grafiken, Monte Carlo), `results-render.js` (Variationen, Beurteilung, Zeichnen der Ergebnisse), `compare.js` (gespeicherte Ergebnisse, Vergleich), `small.js` (#499: Fenster unter 1100 px, Bedienung mit dem Finger, Bildschirmtastatur; Stile in `small.css`, gleiche Grenzen 1099.98 und 699.98 px), `start.js` (Willkommen, erste Schritte, Start der Seite; letztes Skript der Oberfläche), `help.js` (Hilfe, danach). Was beim Laden läuft, darf nur Namen aus derselben oder einer früheren Datei brauchen. Gemeinsame Muster (#395): Jedes Skript meldet seine Aktionen mit `Object.assign(ACTIONS, …)` an; Zahlen und Daten formatieren nur die Hilfsfunktionen in `util.js` (`fmtInt`, `fmtNum`, `fmtPct`, `pctTxt`, `fmtDateTime`; `e2e/unit/ui-scripts.test.js` meldet `toLocaleString` anderswo); Dialoge mit Antwort öffnet `dialogClosed`; die Registerkarte der Ergebnisse setzt nur `setResultTab`; `crates/engine/src/labels.rs` liest die Eingaben aus denselben Dateien in derselben Reihenfolge |
| `e2e/` | Oberflächentests (Playwright) |
| `fuzz/` | Fuzzing (cargo-fuzz, eigener Workspace) |
| `tools/` | Skripte: Git-Hooks, Build und Installation, App-Icons `make-icons.sh`, Rauchtest `ui-smoke.sh`, Testqualität, Übersichtsseite, Issues, Steuerdatei `steuerdaten/` (#63) |
| `docs/` | Beschreibung, Glossar der Fachbegriffe ([`docs/GLOSSAR.md`](GLOSSAR.md)), Teststrategie ([`docs/TESTS.md`](TESTS.md)), QA-Bericht, Spezifikationen (Pflichteingaben, Weltindex JST, MCP-Konzept) |
| `local/` | Nur lokal (von Git ausgeschlossen): Mutationsläufe, Berichte der Testqualität, eigene Planungen und alte Konfigurationen (`local/eigene/`), Notizen |

## Sprache im Code

Code, Kommentare, Bezeichner und Testnamen sind englisch; Oberflächentexte, Hilfe, Doku, Issues und Commits sind
deutsch (#165). Die Oberflächentexte stehen seit #170 in Texttabellen (siehe «Mehrsprachigkeit»); sie sprechen die
Nutzer mit «Sie» an. Die englischen Namen für Schweizer Fachbegriffe legt [`GLOSSAR.md`](GLOSSAR.md) fest; Schweizer
Kürzel (AHV, PK, 3a, SARON …) bleiben als Bezeichner erlaubt. Serialisierte Namen (Schlüssel der Projektdatei,
Ergebnisfelder, IPC-Befehle, `data-*`-Attribute, CSS-Klassen) bleiben unverändert, auch wenn sie deutsch sind.

Neuer und geänderter Code ist sofort englisch. Der bestehende Code ist je Paket umgestellt (#169, #166, #167, #168); die
Übergangsliste ist leer, die Prüfung läuft deshalb auch in `make test-quiet` und im Workflow (`--gate`).
Die Prüfung `make english` (`tools/check-english.sh`, Regeln in `tools/check_english.py`) meldet deutsche Kommentare
(auch Doku-Kommentare und Python-Docstrings) und deutsche Testnamen in `crates/`, `e2e/`, `fuzz/` und `tools/` mit Datei
und Zeile (Rust, JavaScript, Python, Shell):

- Deutsch ist ein Text mit Umlaut oder ß, mit einem Wort aus der Wortliste oder mit einer typisch deutschen Endung
  (`-ung`, `-keit`, `-iert` …). Die Erkennung ist eine Heuristik; fehlt ein Wort, wird es in der Liste ergänzt.
- Nicht geprüft: Zeichenketten (Oberflächentexte), andere Bezeichner als Testnamen, `crates/engine/tests/golden/`.
  In Kommentaren zählen Code in Backticks, Beschriftungen in «…», URLs und Wörter in Grossbuchstaben nicht.
- Fehlalarm: Zeile mit `check-english: allow` markieren (im Kommentar derselben Zeile).
- Übergang: `PENDING` in `tools/check_english.py` listet die noch nicht umgestellten Pfade; sie werden übersprungen.
  Jede Paket-Umstellung entfernt ihren Pfad. Den Stand eines Pakets zeigt `tools/check-english.sh --all crates/cli`.
  Ist die Liste leer, läuft die Prüfung in `make test-quiet` und im Workflow (Job `english`) mit (Option `--gate`);
  bis dahin laufen dort nur die Tests des Skripts.

## Mehrsprachigkeit (#62, #170)

Alle Texte der Oberfläche, der Tastenkürzel-Übersicht, der Grafiken, der Zeitleiste, der nativen Menüs und der
Dateidialoge stehen in Texttabellen je Sprache: `crates/app/ui/i18n/<sprache>.json`, flache Schlüssel nach Bereich
(`menu.file.open`, `results.overview` …), Platzhalter `{name}`, Werte dürfen einfaches HTML enthalten (`<b>`, `<br>`).
`crates/app/ui/i18n/languages.json` nennt die vorhandenen Sprachen, jede in ihrer eigenen Sprache: `de.json`,
`en.json` (#172), `fr.json` (#174) und `it.json` (#175); Begriffe nach den Abschnitten Englisch, Französisch und
Italienisch in `docs/GLOSSAR.md`. Neue Texte kommen sofort als Schlüssel in
alle Tabellen, nie als Zeichenkette in den Code; der englische Text darf vorläufig sein, der Vollständigkeitstest
verlangt ihn aber.

- **Oberfläche:** `i18n.js` lädt die Tabellen ohne Build-Schritt (`fetch`) und danach die übrigen Skripte der Seite
  (Attribut `data-load` in `index.html`). `tr("results.runsN", { runs })` liefert den Text, `I18n.format` ersetzt
  Platzhalter. Statische Texte in `index.html` tragen `data-i18n="…"` (Inhalt) bzw. `data-i18n-title`, `-aria-label`,
  `-placeholder`. Konstanten mit Texten werden mit `onLanguage(() => X = …)` definiert und nach einem Wechsel neu
  gesetzt; danach zeichnet `redrawTexts` (`actions.js`) alles neu, Planung, ungespeicherte Änderungen und Ansicht bleiben.
  Ein unbekannter Schlüssel erscheint als Schlüssel und zählt als Fehler der Oberfläche (`window.__errors`).
- **Desktop-App:** `crates/app/src/i18n.rs` bindet die Tabellen mit `include_str!` ein (native Menüs, Dateidialoge;
  eine neue Sprache braucht dort eine Zeile in `TABLES`). Das Menü «Ansicht → Sprache» zeigt «wie System» und die
  vorhandenen Sprachen mit Häkchen; ein Klick meldet `language-<wahl>` an die Oberfläche. Nach jedem Wechsel meldet die
  Oberfläche Sprache und Wahl mit `set_menu_language`, die App baut die Menüs neu. Die Startmeldung kommt als Schlüssel
  mit Dateiname (`startup.notFound`, `startup.unreadable`).
- **Sprachwahl:** Einstellung `language` (`settings_get`/`settings_set`, im Browser `localStorage` `rp.settings`), nie in
  der Planungsdatei: `system` (Vorgabe) oder ein Sprachcode. Beim allerersten Start (noch keine Einstellungsdatei, #70)
  liefert die App die Systemsprache (`first_start_language`, Crate `sys-locale`), sonst gilt bei «wie System»
  `navigator.languages`. Nur die Sprache zählt, nicht die Region (fr_FR → fr); ohne Tabelle gilt Deutsch.
- **Zahlen und Daten** bleiben in jeder Sprache im Schweizer Format: `fmtInt`, `fmtMoney`, `fmtPct`, `ymShow` in
  `util.js` formatieren mit `toLocaleString("de-CH")` (1'234'567.50, 2.5 %, 03.2040), `parseAmount`/`parseNum` lesen
  Eingaben unabhängig von der Sprache. Neue Zahlen immer über diese Funktionen formatieren.
- **Feste Meilensteine** (`start`, `end`, `retire`, `ahv`, `retire2`, `ahv2`) speichern keinen Namen; die Oberfläche zeigt
  `milestone.<id>` aus der Tabelle (`msLabel`). `upgrade.rs` entfernt die deutschen Standardnamen älterer Dateien, ein
  eigener Name von Start oder Ende bleibt (`model::stored_milestone_name`). Der Rechenkern setzt für Meldungen und
  Ereignisse den englischen Namen anhand der `id` ein (`Milestone::label`, `model::fixed_milestone_name`, #176); als Parameter einer Meldung ist ein fester Meilenstein die Meldung
  `milestone_<id>` (`Milestone::name_arg`, `model::fixed_milestone_message`), die Oberfläche übersetzt sie.
- **Prüfungen:** `tools/check_ui_texts.py` (in `make test-quiet`, `make ui-texts`, Job `english`) meldet deutsche Texte
  in `crates/app/ui/*.js`, `index.html` und `crates/app/src/*.rs` ausserhalb der Tabelle; Ausnahme mit
  `i18n: allow (Grund)` auf der Zeile. Der Rust-Test `issue_170_ak4_tables_are_complete` vergleicht die Schlüssel
  aller Tabellen mit `de.json` (vorhanden, nicht leer, gleiche Platzhalter). `e2e/ui-sprache.spec.js` prüft Wechsel,
  Rückfall und Formate mit einer Pseudo-Sprache.
- **Prüftabelle für die Übersetzer** (#182): `make i18n-table` schreibt `local/i18n-review/tabelle.csv` (Strichpunkt,
  UTF-8 mit BOM für Excel): je Schlüssel der Texttabellen und je Block der Hilfe (Überschrift, Zeile «Stichworte:»,
  Absatz) eine Zeile mit Ort, Kennzeichnung «kritisch», DE, EN, FR, IT und leeren Korrekturspalten je Sprache. Die
  Hilfedateien müssen in allen Sprachen gleich viele Blöcke in derselben Reihenfolge haben (auch das Glossar in
  `60-referenz.md` folgt in allen Sprachen der deutschen Reihenfolge); bei abweichender Anzahl bricht das Skript
  mit der Datei ab. Dieselben Zeilen stehen in Teilen für ein Sprachmodell unter `local/i18n-review/teile/teil-NN.txt`
  (kritische zuerst, `--part-chars`), dazu der Abschnitt «Übersetzungen» aus `docs/GLOSSAR.md` als
  `local/i18n-review/glossar.md`.

### Meldungscodes des Rechenkerns (#171)

Jede Meldung, die der Rechenkern an die Oberfläche gibt, ist eine `message::Message`: ein stabiler Code (englisch,
snake_case, z. B. `pillar3a_over_max`), Parameter als Werte (Zahlen, Namen, Monate `JJJJ-MM`, Listen und verschachtelte
Meldungen, nie formatierter Text) und der daraus gebildete englische Text (seit #176). Dazu gehören Prüfmeldungen (`Issue`:
`message`, `code`, `params`), Ereignistexte der Simulation (`Event`: `text`, `code`, `params`), Gründe und Hinweise in
den Ergebnissen (`PropertyEvent.reason`/`note`, `Renewal.emergencySale`, `BucketRefill.reason`/`returnBasis`,
`NeedBasis.source`), die Bezeichnung des Laufs (`label`, z. B. `path_bootstrap`), die Basis der Vorschau (`basis`),
Hinweise von `upgrade_plan`, `import_legacy`, `import_shiller`/`import_snb` (`notes`) und alle Fehler
(`Error::Invalid`/`Io` tragen eine Meldung, `Error::message()`; `error` in den Antworten). Als eigenes Objekt
erscheint eine Meldung als `{ "code", "params", "text" }`.

- **Tabelle:** `crates/engine/src/message/table.rs` (#402), Makro `codes!`: Code ⇒ englische Vorlage, dieselbe wie
  `engine.<code>` in `en.json` (Enum `Code`, ein
  Tippfehler im Code ist ein Übersetzungsfehler). Aufbau mit `msg!(code, name = wert, …)`. Platzhalter `{name}` oder
  `{name:format}`: ohne Format Text, Zahl, Liste (", ") oder verschachtelte Meldung; `int` gerundet mit `'`
  (12'500), `fix0`–`fix2` feste Nachkommastellen, `pct0`–`pct2` Anteil × 100, `ym` Monat als MM.JJJJ, `lines` Liste
  zeilenweise. Geldbeträge der Ereignisse sind Zahlen mit `{x:int} {currency}` (Parameter `currency`; Tausendertrennung `'`, #442). Parameter
  sind `message::Arg` (Zahl, Text, Liste, Meldung), keine JSON-Maps: Läufe mit vielen Pfaden erzeugen viele
  Ereignisse; der Text entsteht erst bei Gebrauch, und `batch::run_all`/`run_paths`/`run_with_bands` behalten nur
  Zusammenfassung und Bezeichnung (`summary_only`), damit die Ereignislisten parallel freigegeben werden.
- **Oberfläche:** dieselben Vorlagen stehen als `engine.<code>` in `crates/app/ui/i18n/<sprache>.json`. `engineText` in
  `util.js` (Aufruf `msgText(m)`) formatiert genau wie der Rechenkern (auch Rundung bei Gleichstand auf die gerade
  Ziffer wie `format!`); fehlt der Code in der Tabelle, erscheint der mitgelieferte `text`. Fehler der Befehle kommen
  in der Desktop-App als Meldung (`CmdError`), vom Entwicklungsserver als `{error, code, params}`; `api.js` macht daraus
  einen `Error` mit `code` und `params`, `errText` übersetzt ihn. Die Oberfläche wertet keine Texte des Rechenkerns
  mehr aus, nur Codes (`isCancelled`: `cancelled`, `randomPath`: `path_bootstrap`/`path_random`).
- **Kommandozeile und Golden-Dateien** verwenden den englischen Text (#176). Die Kommandozeile gibt auch ihre eigenen
  Texte (Hilfe, Überschriften, Fehler) englisch aus, Zahlen im Schweizer Format, auch die Namen aus dem Katalog der
  Optimierung und der Zeitreihen (#177). Der
  Golden-Vergleich (`crates/engine/tests/golden.rs`, `without_codes`) entfernt `code` und `params` und vergleicht eine
  alleinstehende Meldung mit ihrem Text. Die Golden-Dateien wurden mit #176 einmal neu erzeugt; `make golden-numbers
  BASE=<rev>` (`tools/golden_numbers.py`) vergleicht zwei Stände ohne Textfelder (Zahlen, Schlüssel, Listenlängen,
  Monate); bei jedem Push prüft der Job `golden` dasselbe gegen den Stand vor dem Push (#195, `docs/TESTS.md`).
- **Englische Texte:** Eine Korrektur einer englischen Vorlage gilt für `en.json` und `codes!` gemeinsam (Test AK1);
  danach Beispieldatei neu schreiben und Golden-Dateien neu erzeugen.
- **Tests (AK3):** `issue_171_ak3_examples_file_is_current` (Rechenkern) schreibt je Code ein Beispiel
  (`message::example`: Werte nach Format der Platzhalter) nach `e2e/unit/engine-messages.json`; ein neuer Code macht
  die Datei veraltet (neu schreiben mit `MESSAGES_UPDATE=1 cargo nextest run -p vivaplan-engine -E
  'test(issue_171_ak3)'`). `e2e/unit/engine-messages.test.js` rendert jedes Beispiel mit `engineText` und der Tabelle
  `en` und verlangt genau den Text des Rechenkerns (#176/AK1);
  `issue_171_ak3_engine_codes_render_the_engine_text` (App, in `make test-quiet`) prüft dasselbe mit `message::render`
  gegen `en.json` und meldet Schlüssel `engine.*` ohne Code. `e2e/ui-sprache.spec.js` (#176/AK4) prüft, dass die
  deutsche Oberfläche keinen englischen Text des Rechenkerns zeigt.
- **Neue Meldung:** Code und englische Vorlage in `codes!`, gleicher Schlüssel `engine.<code>` in `en.json` (gleiche
  Vorlage), `de.json` und den übrigen Tabellen, Beispieldatei neu schreiben.
- **Namen als Meldungen (#177):** Auch Namen sind Meldungen mit Code, damit die Oberfläche sie übersetzt: Strategien
  und Parameter der Optimierung (`opt_strategy_<key>`, `opt_param_<key>`, Einheiten `unit_*`; `CatalogStrategy.name`,
  `CatalogParam.label`/`unit`, `Outcome.strategy`/`params`, `Reference.strategy`), Indizes und Anlagestrategie
  (`index_*`, `investment_*`; `strategy::label`, `stock_name`, `bond_name`, `SeriesPart.label`) und die Texte der
  mitgelieferten Zeitreihen (`series_title_*`, `series_info_*`, `series_note_*`, `series_source_*`; `market::Meta`
  und `SeriesInfo`: `title`, `source`, `info`, `notes`). Freie Texte eigener Reihen haben den Code `plain_text`.
  `series_text::recognize` ordnet die Kommentarzeilen einer CSV-Datei beim Lesen ihrem Code zu, englisch oder deutsch
  (`STORED_DE`: Texte von Dateien früherer Versionen in der Datenbibliothek = `engine.<code>` in `de.json`, Test
  `issue_177_ak1_stored_german_series_texts_are_the_table_de`). Die Schlüssel in der Datei (`optimization.ranges`,
  Kennungen der Strategien und Indizes) bleiben unverändert; gespeicherte Ergebnisse mit Namen als Text zeigt
  `msgText` unverändert an.

### Release Notes (#188)

`CHANGELOG.md` (deutsch) ist massgebend; `CHANGELOG.en.md`, `CHANGELOG.fr.md` und `CHANGELOG.it.md` übersetzen jede
Version ab 1.0.0-beta.1, ältere Versionen stehen nur deutsch. Jeder Eintrag gliedert sich in höchstens drei Abschnitte in
fester Reihenfolge: «Kann Ergebnisse ändern» (nur wenn es solche Änderungen gibt), «Neu, geändert, behoben» und «Tests und
Entwicklung»; die Überschriften je Sprache stehen in `tools/changelog.py` (`SECTIONS`).

Ablauf pro Release:

1. Den deutschen Eintrag in `CHANGELOG.md` schreiben, mit Issue-Nummern.
2. Ihn in die drei Übersetzungen übertragen: dieselben Abschnitte und Issue-Nummern, Begriffe nach dem Glossar
   (`docs/GLOSSAR.md`).
3. `README.md` (deutsch, massgebend) und die Übersetzungen `README.en.md`, `README.fr.md` und `README.it.md`
   nachführen, wenn sich Funktionen, Installation oder Videos geändert haben (#245): dieselbe Sprachleiste,
   dieselben Abschnitte in derselben Reihenfolge, Begriffe nach dem Glossar. Jede Fassung zeigt den Teaser ihrer
   Sprache (`user-attachments`), verlinkt die Videos ihres archive.org-Items (`vivaplan-video-<de|en|fr|it>`) und das
   Bildschirmfoto `docs/bilder/uebersicht.png` bzw. `uebersicht-<en|fr|it>.png` (Planung der Videos, Namen je
   Sprache).
4. Prüfen: `make changelog` bzw. `python3 tools/changelog.py check` (läuft auch in `make test-quiet` und im Job
   `english`). Gemeldet werden abweichende Versionen, Abschnitte oder Issue-Nummern und verbotene Varianten aus dem
   Glossar.
5. Versionsnummern nachführen, auch in `crates/web/container/compose.yaml` (#501, geprüft in `make test-quiet`), dazu die Direktlinks auf die Pakete in der Tabelle «Installation» der vier README
   (Version im Pfad und im Dateinamen), committen und pushen (noch kein Tag).
6. Pakete vorab prüfen (#262): `gh workflow run pakete.yml -f plattformen=macos,windows,linux,web` (ohne `tag`: Stand des
   Zweigs, nur Artefakte), mit `gh run watch` abwarten. Erst nach grünem Lauf taggen; ein Paketfehler fällt sonst erst
   nach dem Tag auf (v1.0.0-beta.4/5, #261).
7. Das Tag `v…` setzen und pushen. `pakete.yml` bricht ab, wenn die Version in
   einer Sprache fehlt, und setzt den Text aus `python3 tools/changelog.py notes v…` als Beschreibung des
   Release-Entwurfs: Englisch offen, Deutsch, Französisch und Italienisch aufklappbar.
   Der Titel ist sprachneutral, nur Produkt und Version (`python3 tools/changelog.py title v…`, z. B. v1.0.0-beta.2 →
   «VivaPlan 1.0.0 Beta 2»).

## Desktop-App

```sh
cd crates/app && npm install   # einmalig: Tauri-Kommandozeile
npx tauri build --config tauri.cli.conf.json   # erzeugt target/release/bundle/macos/VivaPlan.app und .dmg
npx tauri dev                  # App im Entwicklungsmodus
```

Für Windows bzw. Linux wird `npx tauri build` auf dem jeweiligen System ausgeführt.

**Kommandozeile im Paket (#206):** `tauri.cli.conf.json` ergänzt die Konfiguration um die Kommandozeile als Sidecar
(`bundle.externalBin`). Vor dem Bau ruft sie `tools/cli-sidecar.mjs` auf: baut `vivaplan` (release) und legt es als
`crates/app/binaries/vivaplan-<target-triple>` ab (nicht eingecheckt). Das Paket enthält dann `vivaplan` neben
`vivaplan-app` (macOS `VivaPlan.app/Contents/MacOS/`, Windows im Installationsordner, Linux `/usr/bin`). Die Angabe steht
nicht in `tauri.conf.json`, weil `tauri-build` die Datei sonst bei jedem `cargo build`/`cargo test` der App verlangt.
Ohne `--config` entsteht das Paket wie bisher ohne Kommandozeile. Die Kommandozeile bestimmt den Datenordner der App wie
Tauri (`engine::appdata`, Test in der App) und übernimmt die Einstellungen (Grenzen, Tragbarkeit) wie `api.js`.

**Agent Skill im Paket (#208):** `vivaplan-skill/SKILL.md` (offenes Format, englisch; `name` = Ordnername) erklärt KIs die
Kommandozeile. `tauri.cli.conf.json` legt sie als `bundle.resources` ins Paket (macOS `VivaPlan.app/Contents/Resources/`,
Windows im Installationsordner, Linux `/usr/lib/VivaPlan/`). `crates/cli/tests/skill.rs` prüft, dass alle Befehle und
Optionen der Skill in `vivaplan --help` stehen, die genannten `describe`-Abschnitte existieren und die Beispiel-Kennzahlen
rechnen. Neue oder umbenannte Befehle und Optionen deshalb in der Skill nachführen.

**MCP-Server (#210):** `vivaplan mcp` (`crates/cli/src/mcp/`) spricht JSON-RPC 2.0 über stdio, eine Meldung pro Zeile,
von Hand geschrieben ohne SDK und ohne Netzwerkbibliothek (Entscheid E4 in #77). `mod.rs`: Protokoll (`initialize` mit
Aushandlung der Fassung, `ping`, `tools/list`, `tools/call`, Fehler nach JSON-RPC), Obergrenze 20'000 Zeichen je
Werkzeugergebnis (`fit.rs` kürzt die längste Liste und sagt, wie der Rest abzurufen ist), Haftungsausschluss nach
Ergebnissen; die Optionen des Befehls (Paket, nur lesen, Planordner) in `options.rs`. `session.rs`: geöffnete Planungen (`p1`, …) und Ergebnisse (`r1`, …) im Speicher; jede Rechnung über
`Session::call` → `engine::dispatch::call` (wie die App), die Einstellungen über `engine::appdata::apply`, Datenordner
über `app_data()` wie die übrige Kommandozeile. `tools.rs`: Werkzeugliste, Prüfung der Argumente und Verteilung der
lesenden Werkzeuge; seit #397 die Werkzeuge für Planungen in `tools/plan.rs` (`plan_open`, `plan_get`, `plan_schema`,
`plan_validate`) und für Ergebnisse in `tools/result.rs` (`result_list`, `result_get`, `library_list`), `describe` in
`tools.rs`; alle mit Schemas und Kennzeichen `readOnlyHint`; Fehler der Eingaben kommen als Werkzeugergebnis mit `isError`, damit die KI sie beheben
kann. Die Daten stehen als kompaktes JSON im Text, ohne `structuredContent` (viele Hosts geben beides ans Modell).
`privacy.rs`: Namen und freie Bezeichnungen (`name`, `label`) werden durch neutrale ersetzt, ausser mit `--names`;
der Rechenkern bekommt die neutrale Planung (`privacy::shown`, #405), damit jeder Eintrag den Namen seines Orts trägt;
Ordner fallen weg. Die Werkzeugliste ist in `crates/cli/tests/mcp-tools.json` festgehalten; eine Änderung der
Schnittstelle lässt `crates/cli/tests/mcp.rs` fehlschlagen, die neue Liste steht in der Meldung. Ändern und Speichern:
#212.

**Fassung 2026-07-28 und Skill (#427):** Nennt eine Anfrage in `_meta` die Fassung
(`io.modelcontextprotocol/protocolVersion`), beantwortet sie `modern.rs` ohne Anmeldung: Fassung 2026-07-28 und
`clientCapabilities` sind Pflicht (sonst -32022 mit `supported`/`requested` bzw. -32602), `server/discover` statt
`initialize`, kein `ping`, `resultType` in jedem Ergebnis (`Era::complete`), `ttlMs`/`cacheScope` in Listen und
Lesungen. Ohne diese Angabe gilt das alte Protokoll unverändert (Test `issue_427_ak7_…`). Die Rückfrage von
`plan_save` steht in `ask.rs`: alt `elicitation/create` vom Server, neu `input_required` mit `inputRequests.replace`
und `requestState` (Schlüssel einer serverseitigen Warteliste, höchstens 16; die Wiederholung muss dieselben Argumente
tragen). `skills.rs` liefert die Skill (`skills/vivaplan/SKILL.md`, per `include_str!` eingebaut; `name` = letzter
Teil des Pfads) mit Frontmatter und Manifest (`digest` = `sha256:` + Hex, von Hand in `sha256.rs`, keine neue Crate).
Neue oder umbenannte Werkzeuge in dieser Skill nachführen: `skills::tests::issue_427_ak5_…` verlangt, dass sie jedes
Werkzeug nennt und nur solche; die Regeln zu Datenschutz, Plantexten und Beratung müssen gleich lauten wie in
`INSTRUCTIONS` (`issue_427_ak6_…`). Prozesstests der neuen Fassung: `crates/cli/tests/mcp_modern.rs`.

**Rechnende Werkzeuge im MCP-Server (#211):** `compute.rs`: `simulation_run` (Schätzung wie die App: `bench_plan` ×
Pfade × Kombinationen der Variationen, dann `run_simulation` über `dispatch::call`; das Ergebnis liegt als `RunOut` in
der Sitzung) und `evaluate` (`experiment::evaluate_as` mit Kennung, Schätzung und `confirm` aus #216; Ergebnis in der
Sitzung, `result_get` nur Sicht `summary`). Ab `experiment::CONFIRM_SECONDS` ohne `"confirm": true` Antwort
`needsConfirmation` mit Schätzung. `mod.rs`: Der Hauptthread liest weiter, ein Thread pro Rechnung (`work`) rechnet in
einem weiteren Thread und schickt etwa jede Sekunde `notifications/progress` (nur mit `_meta.progressToken`, aus
`progress_get`); `notifications/cancelled` mit der Kennung der Anfrage ruft `cancel_job` (bei jedem Takt erneut, falls
die Rechnung noch nicht gestartet war) und unterdrückt die Antwort. Eine Rechnung aufs Mal (Slot `Running`); ein
zweiter Rechenaufruf ist ein Werkzeugfehler. Ende der Eingabe bricht ab und wartet auf den Thread. Ausgaben beider
Threads gehen zeilenweise über `Output` (Mutex). Die Kennungen der Rechnungen beginnen bei 2^40.

**Ändern und Speichern im MCP-Server (#212):** `edit.rs`: `plan_set`, `plan_apply` über `api::set_fields` (Feldpfade
aus #207, alles oder nichts), `plan_changes`/`plan_undo` über `api::diff_plans`. Jede `OpenPlan` führt `original`
(Stand der Datei, nach `upgrade_plan`), `history` (Arbeitskopie vor jedem Schritt) und `stamp` (Änderungszeit und
Inhalt der Datei beim Öffnen bzw. letzten Schreiben, Regel 4). `evaluate`-Ergebnisse behalten das `set` des
Experiments für `plan_apply`. `plan_save` (seit #397 in `edit/save.rs`) prüft die Regeln 1–6 (Konzept, Abschnitt 7)
in `prepare_save`; ersetzt es
eine vorhandene Datei, schickt `mod.rs` statt der Antwort eine Anfrage `elicitation/create` (nur wenn das Programm in
`initialize` die Fähigkeit `elicitation` meldet) und merkt sich den Schreibauftrag mit dem Stand der Arbeitskopie;
die Antwort des Programms (`accept` mit `replace: true`) löst `edit::write` aus (Regel 4 erneut, `.bak`, dann
`api::write_plan` über eine Zwischendatei), danach geht die Antwort auf den ursprünglichen Aufruf hinaus.

**Ein-Klick-Paket und «Mit KI verbinden» (#213):** `tools/mcpb.py build --starter <vivaplan-mcpb> --binary <vivaplan>
--out <ordner>` schreibt `VivaPlan_<Version>_<Architektur>.mcpb`, ein ZIP mit `manifest.json` (MCPB, `manifest_version`
0.2, `server.type` `binary`, `mcp_config` `${__dirname}/server/vivaplan-mcpb --app-dir=${user_config.app_folder} mcp
--allow-dir ${user_config.plan_folder} --read-only=${user_config.read_only} --mcpb-api=<n>
--mcpb-version=<Version>`, `user_config` Planordner, «nur lesen» und Ordner der App,
`compatibility.platforms` `darwin`), dem Starter unter `server/vivaplan-mcpb` (Unix-Rechte 755 im ZIP) und `icon.png`.
#321: `--platform win32` (Vorgabe: das System des Laufs) baut `VivaPlan_<Version>_x64.mcpb` mit
`server/vivaplan-mcpb.exe` und `compatibility.platforms` `win32`; `check --platform` weist ein Paket einer anderen
Plattform oder ohne deren Starter ab. Der Starter sucht unter Windows `vivaplan.exe` in `%LOCALAPPDATA%\VivaPlan`
und `%ProgramFiles%\VivaPlan`. Kein Linux-Paket, solange es Claude Desktop nicht offiziell für Linux gibt.
Die Werkzeugliste des Manifests fragt das Skript beim Server `--binary` ab (`tools/list`, erster Satz der
Beschreibung). `tools/mcpb.py check <paket> --app <VivaPlan.app oder Ordner mit vivaplan>` prüft das Manifest, packt
aus und startet den Starter wie Claude Desktop gegen diese App; `pakete.yml` baut und prüft das Paket unter macOS und Windows, Tests in
`tools/test_mcpb.py` (in `make test-quiet`). Nur Python-Standardbibliothek. Der Dialog (`showConnectAi` in `commands.js`)
nimmt den Pfad des Programms aus `app_info.cliPath` (`cli_next_to`: das Programm neben `current_exe`, nicht bei
AppImage und App Translocation), sonst den Standardpfad des Systems; kopiert wird mit `navigator.clipboard`.
`notifications/cancelled` verwirft den Auftrag. `--read-only` nimmt `plan_save` aus `tools/list` (`tools::listed`);
`--allow-dir` (mehrfach) gibt Ordner kanonisch frei. Verknüpfungen (Symlinks) als Ziel werden abgelehnt. #263: Mit
mindestens einem `--allow-dir` liest `plan_open` nur Dateien, deren kanonischer Pfad in einem freigegebenen Ordner liegt
(`Session::readable`), und `plan_save` schreibt auch in Unterordner; `~/` am Anfang steht für den Benutzerordner. Das
Paket übergibt den Schalter «nur lesen» als `--read-only=true|false`, weil das Format ein Argument nicht weglassen kann
(`${user_config.read_only}` wird ersetzt). `tools/mcpb.py check` startet den Server mit einem temporären Planordner:
speichert und öffnet dort eine Planung, erwartet die Ablehnung einer Planung ausserhalb und mit «nur lesen» kein
`plan_save`. Der Dialog nimmt den Planordner aus `app_info.planDir` (`plan_dir`) und wählt ihn mit
`pick_plan_folder`.

**Starter des KI-Pakets (#383):** `crates/mcpb` (Programm `vivaplan-mcpb`) hängt nur von `serde_json` ab, nicht vom
Rechenkern, und steht in `tools/check-network-free.sh`. Er nimmt `--app-dir=<ordner>` heraus (leer oder nicht ersetzter
Platzhalter = nicht angegeben), sucht `vivaplan` im angegebenen Ordner (ohne Rückfall auf die Suche), sonst unter
`/Applications/VivaPlan.app` und `~/Applications/VivaPlan.app`, und ersetzt sich mit `exec` durch diese `vivaplan`
mit den übrigen Argumenten. Ohne App antwortet er selbst nach MCP (`serve.rs`: `initialize`, `ping`, `tools/list` mit
den Werkzeugen aus `manifest.json` neben `server/`, jeder `tools/call` mit dem Hinweis). Die Umgebungsvariable
`VIVAPLAN_MCPB_SEARCH` ersetzt die Suchorte (`:`-getrennt, leer = keine); sie dient nur den Prüfungen, damit eine
installierte App nicht gefunden wird. `tools/mcpb.py check` prüft damit: App gefunden (Planordner, «Nur lesen»,
`serverInfo.version` = Version der App, `mcpb.json` im Datenordner), App fehlt, falscher Ordner,
Paket zu alt (`--mcpb-api=0`) und App zu alt (`--mcpb-api=9999`). Windows und Linux: #321.

**Vertrag zwischen KI-Paket und App (#383):** Vertrag ist alles, was das Paket an `vivaplan mcp` schickt: die
Argumente (`--allow-dir`, `--read-only=…`, `--mcpb-api=…`, `--mcpb-version=…`, dazu `--app-dir=…` für
den Starter; Vertrag 1 schickte zusätzlich `--beta-token=…`, das `vivaplan mcp` seit #426 annimmt und übergeht) und die Felder bei der Installation (`user_config`) mit Typ und Form der Werte (z. B. `true`/`false`). Die
Werkzeugliste gehört nicht dazu, die KI fragt sie bei jedem Start ab. Zwei Nummern:

- `mcpb_api` des Pakets (`MCPB_API` in `tools/mcpb.py`, `MCPB_API` in `crates/engine/src/mcpb.rs`, gemeinsam für Kommandozeile und App, #384) steigt, sobald
  das Paket etwas Neues schickt (neues Feld, neues Argument, neue Bedeutung). Dann eine neue Datei
  `tools/mcpb-contract/<n>.json` anlegen (die alten bleiben unverändert) und `vivaplan mcp` das Neue annehmen lassen.
- Die kleinste angenommene Nummer der App (`MCPB_API_MIN` in `crates/engine/src/mcpb.rs`; die App weist beim Start auf ein Paket darunter hin, #384) steigt nur, wenn die App etwas nicht mehr
  annimmt, das ältere Pakete schicken. Regelfall ist, das alte Argument weiter anzunehmen.

Zwei Tests halten das fest: `tools/test_mcpb.py` (`check_contract`, auch in `tools/mcpb.py build`) vergleicht
`STARTER_ARGS`, `ARGS` und die Typen von `USER_CONFIG` mit `tools/mcpb-contract/<MCPB_API>.json` und meldet sonst
«contract changed: raise mcpb_api and create a new file». `crates/cli/tests/mcpb.rs` übergibt die Argumente jeder
festgehaltenen Nummer an `vivaplan mcp` und prüft, dass ab der kleinsten angenommenen alle fehlerfrei gelesen werden und
dasselbe bewirken (Planordner gilt, «Nur lesen» verhindert `plan_save`, ein Beta-Token aus Vertrag 1 aktiviert nichts, `mcpb.json`
geschrieben);
darunter muss die Antwort «outdated» lauten. Wird ein Argument umbenannt oder entfernt, schlägt er fehl. Ob ein Bruch in
Kauf genommen wird, entscheidet der Mensch; er ist im Commit sichtbar (neue Vertragsdatei oder angehobene Nummer).

**App-Icon (#185):** Quellen sind `crates/app/icons/icon.svg` (Variante «Gipfelweg – Abendrot», ab 48 px),
`icon-web.svg` (dasselbe Motiv als volles Quadrat für den Startbildschirm der Webversion, #502) und die
vereinfachte Fassung `crates/app/icons/icon-small.svg` (ohne Weg, grössere Sonne; 16, 24 und 32 px). Nach einer Änderung
an einer dieser Dateien alle Rasterdateien neu erzeugen (macOS):

```sh
make icons                     # = tools/make-icons.sh --preview
```

Das Skript rendert mit `npx tauri icon` (`@tauri-apps/cli`), setzt `icon.ico` (Python) und `icon.icns` (`iconutil`) aus
beiden Fassungen zusammen, kopiert `icon-small.svg` als Favicon nach `crates/app/ui/favicon.svg` und schreibt die
Vorschau `docs/bilder/icon-vorschau.png` (16/32/128/512 px auf hellem und dunklem Grund; braucht ImageMagick).
Das Ergebnis ist reproduzierbar: zweimal erzeugt, gleiche Dateien. `tools/test_icons.py` (in `make test-quiet`) prüft
Farben, Grössen der Rasterdateien, die Einträge von `icon.ico` und das Favicon.

**Laufwerkssymbol der DMG:** Tauri nimmt für das Laufwerk der macOS-DMG immer das App-Symbol und lässt sich darin nicht
einstellen. VivaPlan zeigt stattdessen die App-Kachel auf einem silbernen Laufwerk: Quelle
`crates/app/icons/dmg-volume.svg`, daraus erzeugt `make icons` die Datei `dmg-volume.icns`. Der Workflow `pakete.yml`
setzt sie nach `npx tauri build` mit `tools/dmg-volume-icon.sh <datei.dmg>` in die fertige DMG (beschreibbare Kopie,
`.VolumeIcon.icns` ersetzen, wieder komprimieren; App und Fensteranordnung bleiben) und prüft sie im Schritt «Signatur
des macOS-Bundles». Lokal geht dasselbe von Hand nach `npx tauri build`.

Unter macOS baut der Git-Hook `tools/git-hooks/post-commit` nach jedem Commit, der Rechenkern,
Oberfläche oder Cargo-Dateien ändert, die App im Hintergrund und ersetzt `/Applications/VivaPlan.app`
(Skript `tools/build-install.sh`, Protokoll in `target/build-install.log`; wie der Lauf «Installationspakete» mit dem
KI-Paket für Claude Desktop in `Contents/Resources/VivaPlan.mcpb`, #384). Reine Test- und Dokumentationscommits
lösen keinen Build aus. Für einen einzelnen Commit abschalten: `BUILD_INSTALL=0 git commit …`.
Nach jedem Push auf `main` holt `tools/git-hooks/pre-push` im Hintergrund die Übersichtsseite «Testqualität» des
GitHub-Laufs nach `local/test-quality/report/` (`tools/fetch-report.sh`, docs/TESTS.md; abschalten mit `FETCH_REPORT=0 git push`).
Die Hooks gelten nach `git config core.hooksPath tools/git-hooks`.
Beide Hooks starten ihr Skript mit dem Helfer `tools/git-hooks/background.sh` (`run_detached`, #403) statt mit
`nohup`: eine Unterschale ignoriert SIGHUP, liest nichts, schreibt ins Protokoll und wird mit `disown` gelöst. Das geht
mit und ohne Terminal (z. B. Commits aus Claude Code; `nohup` bricht dort mit «can't detach from console» ab), und der
Hook wartet nicht. `tools/test_git_hooks.py` (in `make test-quiet`) prüft das ohne Terminal mit einer Attrappe (`BUILD_INSTALL_SCRIPT`,
`FETCH_REPORT_SCRIPT` ersetzen das gestartete Skript).
Zum Testen der Oberfläche im Browser (ohne Dateidialoge): `vivaplan ui-dev` aus dem Projektordner starten
und <http://127.0.0.1:8787/> öffnen; der Server lauscht nur lokal.

**Bedienung:** Menüs Datei, Bearbeiten, Ansicht (Sprache) und Hilfe; Tastenkürzel (macOS ⌘, sonst Ctrl): ⌘N neu, ⌘O öffnen, ⌘S speichern, ⇧⌘S speichern unter,
⌘I alte config.json importieren, ⌘↩ Simulation starten, Esc zurück zum Editor, ⌘Z / ⇧⌘Z rückgängig / wiederholen
(ganze Planung), ⌘1 … ⌘0 Abschnitt bzw. Registerkarte, ⌘↑ / ⌘↓ voriger / nächster Abschnitt, ⌘/ Übersicht.

**Externe Links (#237):** Die feste Adressliste steht an einer Stelle, `crates/app/ui/links.json` (Kennung → Adresse,
nur `https://`). Die App bindet sie mit `include_str!` ein (`crates/app/src/links.rs`); der Befehl `open_link` nimmt
nur eine Kennung der Liste entgegen und öffnet die Adresse mit `tauri_plugin_opener::open_url` im Standardbrowser.
Das Plugin wird nicht registriert, die Oberfläche hat also keinen Zugriff auf seine JavaScript-Schnittstelle und die
Berechtigungen (`capabilities/default.json`) bleiben bei `core:default`. Die Oberfläche ruft `openLink(kennung)` auf;
im Browser (`ui-dev`) öffnet sie die Adresse aus derselben Liste in einem neuen Tab. Eine neue Adresse ist eine Zeile
in `links.json`. Einführungsvideos (#240): je Länge und Sprache eine Kennung `video-<2min|10min>-<de|en|fr|it>`;
die Oberfläche wählt die Sprache der Einstellung (`data-action="video"`, in der Hilfe ein Link mit dem Ziel `video:2min`).

**Ergebnisse:** Registerkarten Übersicht, Grafiken, Einzelne Läufe (5./50./95. Perzentil), Szenarien, Jahreswerte;
alle Beträge wahlweise nominal oder in heutiger Kaufkraft (Preise des Simulationsstarts); beim Öffnen heutige
Kaufkraft (#265). Die Läufe der Perzentile folgen der Darstellung: `batch::summarize` liefert `percentiles` (nach dem
nominalen Endvermögen geordnet) und `percentilesReal` (nach dem realen), `BatchOut` dazu `details` und `detailsReal`
mit den Detailläufen je Ordnung (ein Lauf in beiden Ordnungen wird einmal gerechnet). Die Oberfläche wählt die Ordnung
nach dem Umschalter (`pctsOf`, `batchDetails`); Ergebnisse vor #265 ohne reale Ordnung zeigen in heutiger Kaufkraft das
reale Endvermögen der nominal geordneten Läufe mit einem Hinweis. Grafiken eines Laufs:
Vermögensverlauf, liquides Vermögen nach Anlage (Beträge oder Anteile), Einnahmen und Ausgaben pro Jahr,
Entnahmerate, Immobilien (Wert, Hypothek, Eigenkapital), Vorsorge. Bei mehreren Läufen zusätzlich: Bandbreite,
Wahrscheinlichkeit, dass das Geld reicht (über die Zeit), Verteilung von Endvermögen und Vermögen bei Pensionierung,
Alter bei Erschöpfung. Szenarien: Erfolgsquote und Endvermögen je Variante (eine Variation) bzw. Heatmaps (zwei).

## Rechenkern im Browser (WebAssembly, #496)

`crates/web` übersetzt den Rechenkern für `wasm32-unknown-unknown`. `make wasm` baut das Modul
(`target/wasm32-unknown-unknown/release/vivaplan_web.wasm`) und prüft es in Node; einmalig nötig:
`rustup target add wasm32-unknown-unknown`. Erfolgreiches Übersetzen allein genügt nicht: `std::time` und Dateizugriffe
übersetzen, brechen oder scheitern aber erst beim Rechnen.

- **Schnittstelle** ohne `wasm-bindgen`: Die Seite holt mit `alloc(n)` Speicher, schreibt `{"cmd", "args"}` (UTF-8)
  hinein und ruft `call(zeiger, n)`. Die Antwort ist `[Länge: u32, little endian][JSON]` mit `{"ok": …}` oder
  `{"error": {code, params, text}}`. Beide Blöcke gibt sie mit `release` zurück (Antwort: Länge + 4). Befehle wie in
  `engine::dispatch`. Beispiel einer Seite: `crates/engine/tests/wasm/host.mjs`.
- **Importe** aus dem Modul `host`: `now_ms` (`performance.now()`), `epoch_ms` (`Date.now()`), `progress(erledigt, total)`
  (Läufe während einer Rechnung mit `jobId`, #498), `preparing(erledigt, total)` (Pfade, die vor den Läufen entstehen) und
  `log(zeiger, n)` (Text eines Absturzes; danach die Instanz verwerfen). Weitere Importe lässt der Test nicht zu.
- **Uhr:** Der Rechenkern nimmt Zeit nur aus `engine::clock` (`Instant`, `epoch_secs`), nie direkt aus `std::time`.
- **Ohne Datenordner:** `crates/web` gibt als Datenbibliothek `library::NO_FOLDER` an. `library::load` liest dann die mitgelieferten Reihen aus
  dem Programm, `library_list` zeigt sie mit leerem `dir`. Eigene Reihen kommen mit der Anfrage (nächster Punkt); ohne sie
  lautet die Meldung `library_unknown` oder `series_unreadable`.
- **Eigene Reihen (#503):** Die Anfrage hat dafür das Feld `series`: `{Verweis: Text der CSV-Datei}`, oder `null`, wenn die
  Seite die Reihe nicht hat (Meldung `library_unknown` mit dem Dateinamen). Der Verweis ist der Text aus der Planung, auch
  ein Pfad. `library::with_own` gibt sie `library::load` für die Dauer des Aufrufs. Das Modul merkt sich nichts; in Teilen
  (#497) haben darum alle Instanzen dieselbe Reihe. `upgrade_plan` lässt eigene Reihen im Web in der Planung
  (`upgrade::upgrade_with`), die Desktop-App ersetzt sie weiterhin durch «Welt (JST)».
- **Feature `spreadsheet`** des Rechenkerns (Vorgabe: an): Import aus Tabellen mit `calamine`. Das Modul schaltet es ab,
  weil `calamine` für WebAssembly `wasm-bindgen` nachzieht.
- `rayon` rechnet dort auf einem Kern. Mehrere Kerne nutzt die Seite über mehrere Instanzen (nächster Abschnitt).

### In Teilen rechnen (#497)

`engine::parts` rechnet `run_simulation`, `rerun_paths` und `optimize` in Teilen, die nichts voneinander wissen, und
führt sie zur Antwort des ungeteilten Laufs zusammen, auf das Bit gleich (ausser `elapsedMs`: nur das Zusammenführen).

- **Ablauf der Seite:** Dieselbe Anfrage geht mit `part(zeiger, n, index, anzahl)` an mehrere Instanzen. Die Antwort
  (`[Länge][Bytes]` wie bei `call`) beginnt mit 1, danach folgt der Teil; oder mit 0, danach folgt `{"error": …}`. Alle
  Teile, ohne ihr erstes Byte und in beliebiger Reihenfolge, gehen an `merge(zeiger, n, tabelle, anzahl)` einer Instanz;
  `tabelle` enthält je Teil Zeiger und Länge (`u32`). Die Antwort ist wie bei `call`. Beispiel: `divided` in `host.mjs`.
- **Dieselbe Anfrage:** `cmd` und `args` müssen überall gleich sein (auch `jobId`). Teile einer anderen Anfrage, fehlende
  und beschädigte Teile weist `merge` ab. Die Bytes gelten nur für dieselbe Version des Moduls, nicht zum Speichern.
- **Gleicher Code:** Teil und Zusammenführen durchlaufen `dispatch::call_with` wie der ungeteilte Lauf. Nur die Herkunft
  der teuren Ergebnisse wechselt (`parts::Runs`: ganz, Teil, zusammengeführt). Eine neue Auswertung über alle Pfade
  braucht deshalb keine Anpassung, solange sie nur `Summary` und die Bänder verwendet.
- **Simulation und Variationen:** Jeder Teil rechnet einen Bereich der Pfade. Er liefert Endwerte und Monatsvermögen
  jedes Pfads, nie Perzentile: Perzentile von Teilen lassen sich nicht zusammenführen. Grösse: rund 8 Byte je Pfad und
  Monat. Mehr Teile als Kerne sind erlaubt (höchstens `MAX_PARTS`) und ergeben einen Fortschritt.
- **Optimierung:** Jeder Teil rechnet ganze Suchen (Strategie × «wie geplant»/«nie verkaufen», dazu die Referenz),
  reihum verteilt. Weitere Teile bringen nichts; eine einzelne Strategie rechnet auf einem Kern.
- **Fehler** der Rechnung stehen nicht im Teil; beim Zusammenführen treten sie erneut auf und lauten wie ungeteilt.
- Ein einzelner Pfad (feste Renditen, historischer Verlauf) entsteht erst beim Zusammenführen.

Desktop-App, Kommandozeile und `vivaplan mcp` rechnen ungeteilt mit `rayon`.

### Webversion (#498)

`make web` (`tools/build-web.sh [Ordner]`, Vorgabe `target/web`) baut die Webseite als Ordner mit statischen Dateien:
`crates/app/ui`, `crates/web/www` und `vivaplan.wasm`. In `index.html` setzt das Skript die Content-Security-Policy und
lädt `web.js` vor `api.js`. Ein beliebiger Webserver genügt, zum Beispiel lokal
`node e2e/static-server.js target/web 8813`. Entscheide: [ADR 0012](adr/0012-webversion.md).

- **Weiche:** `Engine.web` in `api.js` ist der Vermittler `window.VivaPlanWeb`, sonst `null`. Was im Web fehlt, hängt nur
  daran.
- **Vermittler `web.js`:** Kurze Befehle gehen nacheinander an einen dauerhaften Worker. Lange (`HEAVY`) bekommen eigene
  Worker, rechnen in Teilen (#497) und enden mit der Rechnung; Abbrechen beendet sie sofort. `elapsedMs` misst die Seite.
  `progress_get` und `cancel_job` beantwortet der Vermittler selbst.
- **Fortschritt:** Die Worker melden ihn aus der laufenden Rechnung, höchstens alle 100 ms. Das Zusammenführen meldet
  nichts; dort kriecht die Anzeige nach der Uhr weiter. Ein Teil hat höchstens `MAX_PATHS_PER_PART` Pfade.
- **Zahl der Worker:** Kerne des Geräts, höchstens `MAX_WORKERS`. Eine Optimierung mit einer Strategie nutzt nur einen
  Kern; die Schätzung der Dauer rechnet das ein (`searchFactor`).
- **Kleine Geräte** erkennt `matchMedia("(pointer: coarse)")`. `SMALL_DEVICE_PATHS` ist ihre Pfadzahl für neue Planungen:
  **vorläufig**, bis #493/AK2 auf echten Geräten gemessen ist. Zu ändern ist nur diese Konstante.
- **Ausfall:** Stürzt ein Worker ab, endet die ganze Rechnung mit `webEngine.crashed`. Lädt der Rechenkern länger als
  `LOAD_NOTICE_MS`, erscheint ein Hinweis; lädt er nicht, `web.boot.engineUnreachable`.
- **Dateien und Browser-Speicher (#500):** `crates/web/www/files.js`, in der Oberfläche `Engine.web.files`; `build-web.sh`
  fügt das Skript vor `start.js` in `data-load` ein. Speichern über die File System Access API, sonst als Download. Der
  ungespeicherte Stand liegt im `localStorage` unter `rp.recovery.<Kennung>`, je geladene Seite ein Eintrag; ein Web Lock
  gleichen Namens zeigt, dass die Seite noch offen ist (ohne https fehlt er, dann wird auch der Stand offener Tabs
  angeboten; der offene Tab sichert seinen gelöschten Eintrag sofort neu).
- **Eigene Zeitreihen (#503):** `crates/web/www/series.js`, in der Oberfläche `Engine.web.series`. Die Dateien liegen in der
  IndexedDB `vivaplan-series` (Schlüssel: Dateiname klein geschrieben, Umlaute zusammengesetzt), ohne Speicher nur in der
  geöffneten Seite. `web.js` holt den Text vor jeder Anfrage mit einer Planung (`forRequest`). Eine eigene Reihe steht als
  `returns.series` in der Planung, `returns.strategy` fehlt dann. Pfade findet die Seite über den Dateinamen.
- **Alles löschen (#500/AK6):** `STORAGES` in `files.js` leert jede Speicherart der ganzen Herkunft (Ursprung), auch was
  andere Seiten derselben Adresse ablegen: VivaPlan braucht eine eigene Domain. Neue Speicher in einer dieser Arten sind
  ohne Änderung dabei. Wer IndexedDB offen hält, muss bei `versionchange` schliessen (wie `runs.js`).
- **Ohne Netz und neue Versionen (#502):** `sw.js` (Service Worker), `offline.js` (Seite, `Engine.web.offline`),
  `manifest.json`. `tools/web_offline.py` gibt dem Bau als letzten Schritt seine Version (Prüfsumme über alle Dateien) und
  schreibt die Liste der Dateien mit Prüfsummen in `sw.js`; neue Dateien im Ordner sind damit von selbst dabei.
  - Je Version ein Cache `vivaplan-<Version>`; er gilt nur, wenn alle Dateien da sind und stimmen. `vivaplan-state` nennt die
    Version in Gebrauch. Ein neuer Service Worker wird sofort aktiv, liefert aber weiter die alte Version, bis die Seite
    `use` sendet. Die Befehle `status`, `fill`, `claim`, `use` versteht darum auch jede spätere Fassung.
  - Beim Wechsel übergibt jeder offene Tab seine Planung über `sessionStorage` (`rp.update`) an sich selbst
    (`files.handOver`). Der Zugriff auf die Datei geht dabei verloren: «Speichern» fragt einmal nach.
  - Beim Entwickeln: Nach `make web` zeigt der Browser zuerst die alte Seite und den Hinweis «Neue Version laden». Ohne
    Service Worker geht es über einen Namen, der nicht `localhost` ist, oder in den Entwicklerwerkzeugen mit «Bypass for
    network».
- **Texte:** Ein Schlüssel `web.<Schlüssel>` ersetzt im Web den Text `<Schlüssel>`, in allen vier Sprachen.
- **Container (#501):** siehe «Container der Webversion».
- **Hilfe:** Zeilen nach `<!-- app -->` gelten nur für die Desktop-App, nach `<!-- web -->` nur für das Web, nach
  `<!-- all -->` wieder für beide. Die Markierung steht allein auf der Zeile, auch mitten in Absatz, Liste oder Tabelle.

### Container der Webversion (#501)

nginx ohne Root mit den Dateien von `make web`, nichts weiter. Die Dateien liegen in `crates/web/container/` (`Dockerfile`,
`nginx.conf`, `compose.yaml`), die Anleitung für Betreiber ist [`WEBVERSION-BETRIEB.md`](WEBVERSION-BETRIEB.md).

```sh
make web-image         # Seite, Release-Dateien (target/web-image) und Image mit dem Namen aus compose.yaml
make web-image-test    # Container aus diesem Image starten und prüfen (docs/TESTS.md)
make web-image-oci     # Image für amd64 als OCI-Archiv mit Prüfsumme nach local/web-image (PLATFORM=…, OCI=…)
```

- **Dieselben Dateien:** Archiv und Image entstehen aus demselben Ordner; im Image wird nichts übersetzt.
- **Update beim Nutzer:** Mit HTTPS über den Service Worker (#502), sonst so: Alle Antworten tragen `Cache-Control: no-cache`; der Browser fragt nach, ob sich die Datei geändert
  hat. nginx bildet den ETag aus Zeit und Grösse, darum setzt `tools/web_image.py pack` als Zeit jene des Commits (mit
  offenen Änderungen die aktuelle).
- **Content-Security-Policy:** Sie steht in `tools/build-web.sh` (für jeden Webserver) und in `nginx.conf` (dort dazu
  `frame-ancestors`). Beide gelten gleichzeitig; ein Test hält sie gleich.
- **Basis-Image erneuern:** Version und Digest in der Zeile `FROM` zusammen ändern
  (`docker buildx imagetools inspect nginx/nginx-unprivileged:<Version>-alpine-slim`), dann `make web-image web-image-test`.
  `apk upgrade` im Bau holt Korrekturen von Alpine, die neuer sind; zwei Bauten können sich darin unterscheiden.
- **Bekannte Lücken:** Job `web-image` in `deps.yml`. Rot heisst: Es gibt eine Korrektur, die auch ein neuer Bau nicht enthält,
  also das Basis-Image erneuern. Ein Hinweis meldet Lücken im veröffentlichten Image: neue Version veröffentlichen.
- **Workflows:** `web-image.yml` baut und prüft auf amd64 und arm64, veröffentlicht aber nichts. Bei einem Versions-Tag ruft
  `pakete.yml` ihn auf; danach veröffentlicht der Job `web-publish` das Image mit SBOM und Herkunftsnachweis. Archiv,
  `compose.yaml`, SBOM und Prüfsummen kommen in den Release-Entwurf. Das Image ist schon mit dem Tag da, nicht erst mit dem
  veröffentlichten Release; `latest` folgt nur stabilen Versionen.
- **Einmalig nach der ersten Veröffentlichung:** Das Paket `vivaplan-web` auf GitHub öffentlich schalten (Package settings →
  Change visibility), sonst kann niemand das Image laden.

## Beta-Token (#270, ausgebaut #426)

Bis 1.0.0-rc.1 brauchten Desktop-App und `vivaplan mcp` eine einmalige Aktivierung mit einem signierten Beta-Token;
seit 1.0.0-rc.2 war sie abgeschaltet (#425), mit #426 ist der Code entfernt: kein Modul `beta.rs`, kein Cargo-Feature
`beta-token`, keine Befehle `beta_status`/`beta_activate`, kein Dialog `#beta`, kein Werkzeug `beta-token`. Was bleibt:

- **Alte KI-Pakete:** Vertrag 1 (`tools/mcpb-contract/1.json`) übergibt `--beta-token=${user_config.beta_token}`.
  `vivaplan mcp` nimmt das Argument an und übergeht es (`is_package_flag` in `options.rs`); Vertrag 2 hat weder Feld
  noch Argument. Test `issue_383_ak9_…` in `crates/cli/tests/mcpb.rs` startet beide Verträge.
- **Datenordner:** Eine vorhandene `beta-aktivierung.json` wird weder gelesen noch gelöscht.
- **`.gitignore`:** Die Muster für private Schlüssel (`*.key`, `*.pem`, `*private*key*`) bleiben.

## Updates (#309)

Einzige Ausnahme von der Netzwerkfreiheit (#157, #213): die Desktop-App sucht beim Start nach neuen Versionen, nur
mit Zustimmung. Rechenkern, Kommandozeile und `vivaplan mcp` haben keinen Updater.

- **App:** Plugin `tauri-plugin-updater`, nur in `main()` registriert (nicht in den Tests mit der Mock-Laufzeit).
  `src/update.rs`: Befehle `update_check` und `update_install` (nur Desktop-App, `ipc-commands.json`). Beide lesen die
  Zustimmung selbst aus `einstellungen.json` (Schlüssel `updateCheck`, nur `true` zählt); ohne sie wird die Suche
  (`update::Search`) gar nicht aufgerufen. Fehler der Suche (kein Internet, Server) gehen nach stderr und zählen als
  «keine neue Version». Ohne öffentlichen Schlüssel in `tauri.conf.json` fragt die App den Server nicht ab.
- **Grenzen:** Die Oberfläche hat keine Rechte des Updater-Plugins (`capabilities/default.json`) und keine externen
  Quellen in `connect-src`; der Endpunkt ist `https://github.com/ingen63/VivaPlan/releases/latest/download/latest.json`
  (Test `issue_309_ak4_update_search_is_limited` in `tests/csp.rs`). `tools/check-network-free.sh` erlaubt
  `tauri-plugin-updater` und die Netzwerkbibliotheken darunter nur als direkte Abhängigkeit von `vivaplan-app`;
  Rechenkern und Kommandozeile prüft es weiter streng.
- **Oberfläche** (`app.js`, `updateConsentGate`, `updateSearch`, `showUpdateOffer`): Frage `#updateAsk` einmal nach
  dem Haftungsausschluss (Esc zählt als «Nein»); Einstellung im Reiter «Allgemein»
  (`set-updateCheck`). Testzugänge im Browser: `#updateask` (Frage), `#updateoffer` (gefundene Version 9.9.9).
- **Release** (`pakete.yml`): Mit dem Secret `TAURI_SIGNING_PRIVATE_KEY` baut Tauri zusätzlich die signierten
  Update-Dateien (`--config '{"bundle":{"createUpdaterArtifacts":true}}'`); ein Tag-Lauf ohne Secret bricht ab.
  `tools/update_manifest.py` schreibt daraus `latest.json` (Version, Änderungen je Sprache als JSON-Text,
  `darwin-aarch64`, `windows-x86_64`, `linux-x86_64` mit Adresse und Signatur) in den Release-Entwurf. Die App findet
  es erst, wenn der Release veröffentlicht ist (GitHub `latest` zählt keine Entwürfe und keine Vorabversionen).

**Schlüssel erzeugen und hinterlegen (einmal, von Hand, nicht durch Claude):**

1. Auf dem eigenen Rechner, ausserhalb des Repositorys:
   `cd crates/app && npx tauri signer generate -w ~/.tauri/vivaplan-updater.key` (mit Passwort).
   Der private Schlüssel kommt **nie** ins Repository; eine Sicherung gehört in den Passwortmanager. Geht er verloren,
   lassen sich installierte Versionen nicht mehr aktualisieren (nur mit neuer Installation von Hand).
2. Den Inhalt von `~/.tauri/vivaplan-updater.key.pub` in `crates/app/tauri.conf.json` unter
   `plugins.updater.pubkey` eintragen und committen (öffentlich, gehört ins Repository).
3. Auf GitHub unter *Settings → Secrets and variables → Actions* zwei Repository-Secrets anlegen:
   `TAURI_SIGNING_PRIVATE_KEY` (Inhalt der Datei `vivaplan-updater.key`) und `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
4. Erstes Release mit Schlüssel bauen und veröffentlichen; danach die Prüfliste in `docs/QA.md` («Updates») mit dem
   nächsten Release durchgehen.

Zieht das Repository um (Entscheid «Repo öffentlich»), ändern sich Endpunkt in `tauri.conf.json` und der Test in
`tests/csp.rs`; installierte Versionen suchen am alten Ort, bis sie von Hand aktualisiert sind.

## Befehle

```sh
cargo build --release
B=target/release/vivaplan

$B run crates/engine/assets/example.vplan --events          # Jahresübersicht, Kennzahlen, Ereignisse
$B run crates/engine/assets/example.vplan --csv monate.csv  # alle Monatswerte
$B validate crates/engine/assets/example.vplan              # Fehler und Hinweise
$B import-legacy local/eigene/config.json --start-year 2026 --base local/eigene -o meine.vplan
$B bench crates/engine/assets/example.vplan --paths 50000   # Rechenleistung
$B optimize crates/engine/assets/example.vplan --max-ruin 5 --ruin-age 95   # beste Entnahmestrategie suchen
$B optimize crates/engine/assets/example.vplan --compare --property both    # Strategien ohne Suche vergleichen (#197)
$B run crates/engine/assets/example.vplan --metric '{"quantity": "total", "real": true, "reduce": "atEnd", "aggregate": {"kind": "quantile", "q": 0.05}}'   # eigene Kennzahl (#214)
$B evaluate crates/engine/assets/example.vplan experiment.json --json   # Experiment (#216), ab 60 s nur mit --yes
$B describe [fields|series|state|metrics|experiment|examples|performance|limits|choices|rules|recipes|results] [--json]   # Katalog für KIs (#219)
$B schema > planung.schema.json                  # JSON-Schema der Projektdatei
$B library                                       # Zeitreihen der Datenbibliothek (Ordner crates/engine/data/)
$B import-shiller ie_data.xls                    # Shiller-Daten neu einlesen (.xls, .xlsx, .ods)
$B import-snb devkum.csv rendoblim.csv           # SNB-Daten aktualisieren, CHF-Reihen neu berechnen

make test                                        # alle Tests (nextest, Grund in docs/TESTS.md)
make ui-unit                                     # Hilfsfunktionen der Oberfläche (node --test)
make clippy                                      # clippy ohne Warnungen (läuft bei jedem Push)
make test-blocks                                 # eingebettete Testblöcke über 100 Zeilen (#316)
make reference-run                               # Referenzrechnung: Laufzeit und Speicher (#316)
make english                                     # Code intern englisch: deutsche Kommentare und Testnamen (#165)
tools/ui-smoke.sh                                # Oberflächentest
cargo llvm-cov --workspace --exclude vivaplan-app --summary-only   # Testabdeckung
```

`returns.strategy` (#69) wählt die Indizes: `{"stocks": "worldJst" | "worldCustom" | "chJst" | "chPictet" | "sp500",
"bonds": "ch" | "usa" | "chShort" | "chPictet", "weights": {"ch", "usa", "eu", "apac"}}` (Gewichte nur für `worldCustom`, zusammen 1).
Daraus entsteht die Zeitreihe (`crates/engine/src/strategy.rs`); ein gesetztes `returns.series` (ältere Planungen,
Kommandozeile) hat Vorrang und wird beim Öffnen in der App zur Strategie.

`returns.source` steuert die Läufe: `fixed` (ein Lauf), `historical` (ab `startDate`), `rolling`
(jeder historische Startzeitpunkt, der den ganzen Zeitraum abdeckt), `bootstrap` und `parametric` (Monte Carlo).
Alle Läufe werden parallel auf allen Kernen gerechnet; Monte-Carlo-Pfade entstehen erst im Lauf (wenig Speicher).
Die Bandbreiten halten aber je Pfad und Monat das Vermögen (nominal und real, `f32`); die Ergebnisse je Lauf behalten nur
die Zusammenfassung, keine Monatswerte (auch keine 3a-Salden, #376). Die Prüfung begrenzt deshalb Pfade × Monate auf
50 Mio. (`validate::MAX_PATH_MONTHS`, #139). An der Grenze braucht die schwerste Testplanung (Ehepaar, vier Liegenschaften,
100 Jahre) rund 430 MB, ein Paar über 30 Jahre mit 138'888 Pfaden rund 550 MB (gemessen 1.12.2026, #376).

**Pfade für mehrere Varianten (#215):** Variationen und Optimierung rechnen viele Varianten auf denselben Pfaden; das
Erzeugen eines parametrischen Pfades kostet mehr als eine Simulation. Deshalb entstehen die Monte-Carlo-Pfade dort nur
einmal und werden für alle Varianten verwendet:

- Variationen (`api::run_scenarios`): `batch::PathCache` hält die Pfade der letzten Kombination. Hat die nächste
  Kombination dieselben Pfad-Eingaben (`PathKey`: Modell und Parameter samt `seed`, Reihe, fixe Kurven, Start, Monate),
  rechnet sie auf diesen Pfaden; sonst entstehen neue. Der Hauptlauf der Planung verwendet sie danach ebenfalls. Ohne
  Variationen bleibt es beim Erzeugen im Lauf.
- Optimierung (`optimize::run_request`): `batch::prepare` erzeugt Such- und Prüfpfade (bzw. beim Vergleich die Pfade der
  Planung) einmal für alle Bewertungen einer Suche.
- Obergrenze: `batch::PATH_CACHE_BYTES` = **512 MB** für gehaltene Pfade (je Pfad `(4 × Monate + 12) × 8` Bytes plus
  Verwaltung, `batch::path_bytes`; bei 40 Jahren rund 15 KB, also gut 30'000 Pfade). Bei der Optimierung teilen sich Such-
  und Prüfpfade die Grenze (Suchpfade zuerst). Darüber werden die Pfade wie vor #215 im Lauf erzeugt: langsamer, aber ohne
  zusätzlichen Speicher.
- Die Ergebnisse sind bitgleich, weil Pfad *i* nur von seinen Eingaben abhängt (Tests `issue_215_*`).
- Messprogramm: `cargo run --release -p vivaplan-engine --example variants_bench [-- <Pfade> <Wiederholungen>]` rechnet
  auf einem Kern 8 Varianten der Musterplanung auf parametrischen Pfaden (Variation des Ausgabenfaktors in 8 Schritten
  und Strategievergleich mit 8 Bewertungen) und gibt Zeit und einen Fingerabdruck der Ergebnisse aus. Gemessen (Apple
  M1 Pro, 1000 Pfade, Release, bestes von 5, vorher/nachher abwechselnd): Variationen 2143 → 1038 ms (48 %),
  Strategievergleich 2036 → 1082 ms (53 %; dort rechnet jede Bewertung die Monatswerte mit, die Simulation wiegt mehr);
  Fingerabdrücke unverändert.

## Monte Carlo

- **`bootstrap`** (`{"paths": 50000, "block": 12, "seed": 42}`): stationärer Bootstrap aus der gewählten Zeitreihe.
  Pro Monat endet ein Block mit Wahrscheinlichkeit 1/`block`, dann folgt ein zufälliger neuer Startmonat; am Ende
  der Reihe geht es am Anfang weiter. Aktien, Obligationen, Inflation und SARON stammen immer aus demselben
  historischen Monat. Bei Jahresreihen gilt die Blocklänge in Jahren (`block` / 12).
- **`parametric`** (`{"paths", "mu", "sigma", "df", "jumpLambda", "jumpMu", "jumpSigma", "seed", "auto", "sampler"}`): Aktienmodell
  des bisherigen Programms in Tagesschritten (21 pro Monat): Log-Rendite (μ − σ²/2)·dt + σ·√dt·Z mit Student-t-Schocks Z
  (auf Varianz 1 skaliert, `df` = 0 → Normalverteilung) plus Poisson-Sprünge (Rate `jumpLambda` pro Jahr, Höhe
  log-normal mit `jumpMu`, `jumpSigma`). Die Zeitreihe der Planung (Anlagestrategie)
  wird auch für `parametric` geladen (`batch::load_series`); ohne Reihe folgen Obligationen, Inflation und SARON den
  fixen Werten. Mit Reihe (#307/AK2) gilt pro Kalenderjahr SARON = max(0, Inflation + `realShortRate`) und Rendite der
  Bundesobligationen 10 J. = max(0, Inflation + `realShortRate` + Zinsabstand). `realShortRate` fehlt → Vorgabe
  `Joint::real_short` = Mittel von SARON − Inflation über die Jahre der Inflation (ab `limits.inflationFrom`); Zinsabstand
  `Joint::term_spread` = Mittel von Rendite 10 J. − SARON über alle Jahre (Welt (JST) ab 1950: 0.08 %, 0.87 %).
- **Zinsumfeld (#307, `rates.rs`):** `batch::returns_series` und `api::series_info` ergänzen jede Reihe mit
  `RateHistory::complete`: fehlende SARON-Werte (`NaN` oder ohne Spalte) erhalten den kurzfristigen Zins desselben Monats
  oder Jahres, dazu kommt `DataSet::yield10` (Rendite der Bundesobligationen 10 J.). Quellen: SARON SNB `zimoma`
  monatlich ab 06.1999, davor JST `bill_rate` (CHE); Rendite SNB `rendoblim` monatlich ab 01.1988, davor JST `bond_rate`.
  JST hat einen Wert pro Kalenderjahr; er gilt für alle Monate des Jahres. Jahresreihen nehmen den JST-Wert, nach dem
  letzten JST-Jahr das Mittel der zwölf SNB-Monate. Werte ausserhalb der Quellen bleiben `NaN`; dort gelten der fixe
  SARON bzw. die fixe Obligationenrendite. `MarketPath::yield10` läuft wie der SARON durch historische Pfade,
  Fortschreibung und Bootstrap (gleicher Index wie Inflation); fixe Pfade nehmen die fixe Obligationenrendite.
- **Zufallsziehung des Aktienmodells (#132, `montecarlo::SAMPLER` = 1):** Student-t nach der Polar-Methode von Bailey:
  (u, v) gleichverteilt im Einheitskreis, beide aus einer 64-Bit-Zufallszahl (je 32 Bit), w = u² + v², dann ist
  u·√(df·(w^(−2/df) − 1)/w) exakt t-verteilt; bei `df` = 6 mit ∛w statt der allgemeinen Potenz. Ob ein Punkt angenommen
  wird, entscheidet reine Arithmetik (w < 1), keine Funktion der Mathematikbibliothek. Kurssprünge: Statt jeden Tag eine
  Poisson-Zahl zu ziehen, wird der Abstand zum nächsten Tag mit Sprung gezogen (geometrisch, ⌊−ln U / λ⌋) und an diesem
  Tag die Anzahl unter der Bedingung «mindestens einer». Die Verteilung ist dieselbe wie vorher, die Pfade sind andere.
  Gemessen (Apple M1 Pro, Musterplanung, 50'000 Pfade, Release): vorher 2,85 s, nachher 1,32 s; je Pfad auf einem Kern
  Pfaderzeugung 373 → 139 µs, die Simulation bleibt bei rund 56 µs. `returns.parametric.sampler` hält das
  Verfahren, mit dem die Planung gespeichert wurde; fehlt es, nennt `upgrade` beim Öffnen die anderen Pfade
  (`SAMPLER_NOTE`, nur wenn die Planung parametrisch rechnet).
- **Vorschlagswerte (#100, `calibrate.rs`):** aus der ganzen Aktienreihe des Index (`DataSet::stock_series`, nicht
  nur die gemeinsamen Jahre mit den Obligationen). Ziel sind die Jahresrenditen, wie der Bootstrap sie zieht: bei
  Jahresreihen die Jahre selbst, bei Monatsreihen (S&P 500 mit US- oder 10-jährigen Eidgenossen) eine feste
  Stichprobe von 100'000 Jahren aus Blöcken mit mittlerer Länge 12 Monate. `df` = 6 und `jumpSigma` = 0.15 sind fest.
  Für jede Kombination aus `jumpLambda` (0 bis 0.30, Schritt 0.01) und `jumpMu` (−0.05 bis −0.50, Schritt 0.05) folgen
  μ und σ geschlossen aus Mittelwert und Streuung (die Jahresrendite ist eine Poisson-Mischung von
  Lognormalverteilungen); gewählt wird die Kombination mit dem kleinsten Fehler bei 5 %-Quantil und geometrischem
  Mittel. Gerundet auf 0.05 Prozentpunkte. Mit `auto` = wahr rechnet der Rechenkern mit den Vorschlagswerten
  (`calibrate::resolve`), sonst mit den gespeicherten Werten; fehlt `auto` (ältere Planung), gilt falsch.
  `upgrade_plan` setzt `auto` = falsch bei Planungen, die parametrisch rechnen (mit Hinweis), sonst wahr.
- **Obligationen und Inflation (#101):** Mittelwert, Streuung (Nenner n) und Korrelation (Aktien, Obligationen,
  Inflation) der Jahreswerte der Reihe der Anlagestrategie (Monatsreihen zu Kalenderjahren verknüpft, Inflation des
  Dezembers). Je Kalenderjahr der Simulation: z = (L − E[L]·f) / (sd(L)·√f) aus der Log-Rendite L der Aktien in den
  f·12 Monaten dieses Jahres; Obligationen = μB + σB·(aB·z + l11·e1), Inflation = μI + σI·(aI·z + l21·e1 + l22·e2) mit
  unabhängigen Standardnormalen e1, e2 aus einem eigenen Zufallsstrom (die Aktienpfade bleiben gleich). a = Korrelation
  der Reihe / corr(exp(L) − 1, L), damit die Korrelation mit der einfachen Aktienrendite stimmt; l aus der Zerlegung der
  Restkovarianz (begrenzt, falls die Matrix nicht positiv definit wäre). Werte unter −95 % werden auf −95 % gesetzt. Die
  Jahre sind unabhängig, wie im Bootstrap.
- **Startjahr der Teuerung (#279, `limits.inflationFrom`, Standard 1950):** Mittelwert und Streuung der Inflation sowie
  ihre Korrelationen mit Aktien und Obligationen nur aus den Jahren ab dem Startjahr (`calibrate::joint`,
  `Joint.inflationFirst`/`inflationLast`); Aktienparameter, Mittelwert und Streuung der Obligationen und die Korrelation
  Aktien/Obligationen weiter aus der ganzen Reihe. Ein Startjahr vor der Reihe nutzt die ganze Reihe. Bleiben weniger als
  `MIN_YEARS` (10) Jahre, gibt `joint` nichts zurück; `api::run` bricht dann mit dem Fehler `inflation_from_too_few`
  (Feld `limits.inflationFrom`) ab, sofern die ganze Reihe genug Jahre hätte. Gültig sind ganze Jahre 1000–3000
  (`limits_inflation_from`). Die Vorschau zeigt die Inflation ebenfalls ab dem Startjahr. «Welt (JST)»: 1900–2020
  Mittel 2.26 %, Streuung 5.02 %; 1950–2020 Mittel 2.22 %, Streuung 2.34 %. `series_info` nimmt `inflationFrom`
  als Argument (App: aus den Einstellungen); Kommandozeile und `vivaplan mcp` über `einstellungen.json` (#206).
- **Vorlauf (#103, `MarketPath::pre_stocks`):** Jeder Pfad trägt die Aktien-Monatsrenditen der 12 Monate vor dem
  Start mit, nur für das Renditekriterium der 3-Topf-Strategie (kein Vermögen, kein Topf). Historisch: die echten Monate
  vor dem historischen Start (Jahresreihen nach Kalenderjahr, wie der Pfad), am Anfang der Reihe entsprechend weniger.
  Bootstrap: die echten Monate vor dem ersten Block, zirkulär (Jahresreihen: Monate des Startjahres aus dem ersten
  gezogenen Jahr, die übrigen aus dem Jahr davor). Parametrisch: 12 Monate aus demselben Zufallsstrom, vor dem Pfad
  gezogen. Fixe Renditen: der Satz des Startmonats.
- Pfad *i* entsteht immer aus (`seed`, *i*): gleiche Einstellungen ⇒ gleiche Ergebnisse; alle Szenarien verwenden
  dieselben Pfade. Die Detailansichten (5./50./95. Perzentil) rechnen den betreffenden Pfad exakt nach (in heutiger
  Kaufkraft den Pfad der realen Ordnung, #265).
- «Alle historischen Startzeitpunkte» unterschätzt die Streuung: 864 Startmonate aus 104 Jahren überlappen stark
  (nur gut drei unabhängige 32-Jahres-Abschnitte). Der Bootstrap zeigt deshalb breitere Bandbreiten.

## Szenarien

`scenarios.sweeps` = Liste von `{"param", "from", "to", "step"}`. Parameter: `wealth.stockShare`, `pension.pk.lumpsum`,
`returns.startDate` (Monat, Schritt in Monaten), `milestone.retire` (Monat; setzt die Pensionierung als Datum),
`flows.spendingFactor` (Faktor auf die Lebenshaltungskosten ohne Wohnanteil; bei Strategien mit Entnahmerate nur auf Unter- und
Obergrenze, wie `plan_apply` ihn übersetzt, #362). Jede Kombination (technisch höchstens 1'000'000) wird mit allen Pfaden
gerechnet: Erfolgsquote, Vermögen bei Pensionierung (Median), Endvermögen 5./50./95. Perzentil, früheste Erschöpfung.
Der reale Median `p50Real` ist das reale Endvermögen des 50. Perzentils der realen Ordnung; `percentilesReal` nennt
die Läufe dieser Ordnung mit Pfadnummer, damit «Stufe wählen» in heutiger Kaufkraft die Läufe der realen Ordnung
nachrechnet (#265).

## Messebene: Kennzahlen aus Bausteinen (#214)

`engine::measure`: Eine Kennzahl (`Metric`, JSON) ist Grösse (`Quantity`: Feld des `MonthRecord` oder abgeleitet:
`consumption`, `plannedConsumption`, `depleted`, `atFloor`, Zähler aus `Summary`) × `real` × Zeitfenster (`Window`:
`from`/`to` als `start`, `retirement`, `end`, Meilenstein oder Monat, `fromAge`/`toAge`, `years`) × Reduktion je Pfad
(`Reduce`) × Aggregation über Pfade (`Aggregate`, mit `kind`). Kein Ausdrucksparser; das JSON-Schema (`measure::schema`)
beschreibt alle Bausteine samt Doku-Kommentaren (für `describe`, #219).

Das Schema der Projektdatei (`engine::schema_json()`, Quelle von `vivaplan schema` und `plan_schema`) bereinigt die
Texte aus den Doku-Kommentaren (`engine::schema_text`, #443): ohne Issue-Nummern, `crate::`-Pfade und Verweise in
eckigen Klammern; `title` ist der erste Satz, der Rest steht in `description`. Die Doku-Kommentare selbst behalten
Nummern und Verweise.

- **Im Strom:** `Simulator::run_observed` übergibt jeden Monat einem `MonthObserver` (Datensatz und `Summary` nach dem
  Monat), auch ohne `record`. `Measurement` legt gleiche Teile je Pfad (Grösse, Einheit, Fenster, Reduktion,
  Bedingung) zu einem Sammler zusammen und aggregiert danach. `annualSums` sind Blöcke zu 12 Monaten ab Fensterbeginn,
  ein unvollständiges letztes Jahr fällt weg; die Aggregation nimmt alle Jahreswerte aller Pfade zusammen.
- **Quantil:** Wert an Rang round((n − 1) · q) der sortierten Werte, wie `run` und die Optimierung; dazu der Pfad.
- **Statistik:** Wahrscheinlichkeiten mit Standardfehler √(p(1 − p)/n), Mittel je Pfad mit s/√n.
- **Fehler:** `Measurement::new` und `measure::parse` geben alle Fehler als Liste zurück (`metric_invalid` mit dem
  Problem als verschachtelter Meldung); ein leeres Zeitfenster ist ein Fehler, ausser in
  `Measurement::allowing_empty` (feste Kennzahlen der Optimierung).
- **Bestehende Kennzahlen:** `optimize::evaluate` rechnet mit `optimize::evaluate_metrics` über die Messebene (vorher
  Monatsaufzeichnung und `path_stats`); `batch::summarize` lässt sich ausdrücken (Test `measure::issue_214_ak3_…`). Beide
  ergeben bitgleich dieselben Werte wie vorher.
- **Kommandozeile:** `run --metric <json>` (mehrfach, auch Liste) über `api::measure`, im JSON unter `metrics`.

## Experiment (#216)

`engine::experiment`: Ein `Experiment` (JSON, Schema unter `definitions.Experiment` in `schema_json()`) hat `set`,
`vary` (`Variation`: `values`, `range` [von, bis, Schritt], `follows`/`offset`, `group` aus `GroupMember` oder
`simplex` mit `total`/`step`, #326), `metrics` (Messebene), `constraints`, `objective` (`maximize`, `minimize`,
`weighted`, `score`), `search` (`grid`, `pattern`, `cma`; `samples`, `seed`, `generations`), `budget` (`paths` 1'000,
`margin` 2, `top` 5, `confirmPaths` 10'000, `maxRuns`, `holdout`) und `confirm`.
Code in `crates/engine/src/experiment.rs` (Grenzen, Schätzung der Dauer, Bewertung einer Variante, `evaluate`) und je
Abschnitt ein Modul in `experiment/` (#401): `format.rs` (Format: `Experiment` und Teile, `schema`), `result.rs`
(Ergebnis: `Status`, `EvaluateOut`, `ExperimentResult` und Teile), `check.rs` (Prüfung gegen das Schema mit `parse`
und Prüfung des Inhalts), `space.rs` (Variationsraum: `Branch`, `expand`, `count`, `settings_of`, Simplex),
`stages.rs` (Pfade der beiden Stufen, Holdout), `evaluate.rs` (Ablauf von `evaluate_as`) mit `evaluate/cma.rs`
(CMA-ES).

- **Prüfung:** `experiment::parse` prüft erst gegen das eigene Schema (unbekannte Schlüssel, Typen, feste Werte, mit
  Pfad wie `vary[0].values[1]` und gültigen Werten), dann den Inhalt: jeder Wert per `fieldpath::set` gegen die Planung,
  Bereiche, Kopplungen, Namen der Kennzahlen, genau eine Zielform, Budget; zuletzt jede Variante des Rasters (bei der
  Mustersuche die Ecken der Bereiche) als Planung und Simulator. Fehler → `status: invalid`, nichts gerechnet.
- **Raum:** `expand` bildet Zweige (feste Werte, Bereiche, Kopplungen); Variationen werden kartesisch kombiniert,
  Gruppenmitglieder als Alternativen. Beim Raster werden Bereiche zu Werten (auf 12 Stellen gerundet), höchstens
  `MAX_VARIANTS` = 10'000. Gekoppelte Werte folgen nach den übrigen Werten der Variante.
- **Zwei Stufen:** Suche auf `optimize::with_paths(base, paths, 0)`, Bestätigung der besten `top` auf
  `with_paths(base, confirmPaths, CHECK_SEED_OFFSET)` (anderer Startwert, wie die Optimierung). Alle Varianten nutzen
  dieselben, einmal erzeugten Pfade (`batch::prepare`, #215); ändert eine Variante, wovon die Pfade abhängen
  (`PathKey`, Renditequelle), bekommt sie eigene. Nebenbedingungen in der Suche mit Marge `margin` × Standardfehler (bei
  Wahrscheinlichkeiten an der Grenze √(p(1 − p)/n), wie `optimize::fit_objective`), in der Bestätigung ohne.
  Die Marge verschiebt die Grenze einer Wahrscheinlichkeit nie aus 0..1 hinaus (`bound_violation`, #434): `le`/`lt`
  nicht unter 0, `ge`/`gt` nicht über 1. `lt`/`gt` sind streng gegen die erfasste Grenze: Gleichheit gilt als verletzt
  (`STRICT_VIOLATION`), ausser die Marge wurde am Rand abgeschnitten.
- **Mustersuche:** `optimize::search` mit denselben Startpunkten wie die Optimierung (Wert der Planung, Mitte,
  `samples` Zufallspunkte mit `Rng(seed ^ START_SALT)`), je Zweig. Mit `score` rechnet jede Variante zusätzlich
  `optimize::evaluate` und nutzt `Metrics::fitness`; so ergibt sie dieselben Zahlen wie die Optimierung (Test
  `experiment::issue_216_ak8_…`).
- **Simplex (#326):** Im Raster alle Punkte aus Vielfachen von `step` mit der Summe `total` (C(n + k − 1, k − 1));
  in den Suchen eine Koordinate in [0, 1] je Gewicht, geteilt durch ihre Summe mal `total` (Summe 0: gleiche Teile).
  Die Koordinaten folgen in `Branch::bounds` auf die Bereiche.
- **cma (#326):** CMA-ES nach Hansens Anleitung in den auf [0, 1] skalierten Dimensionen (höchstens
  `CMA_MAX_DIMENSIONS` = 30 je Zweig), Population 4 + ⌊3 ln n⌋, Start beim Wert der Planung (sonst Mitte), Schrittweite
  0.3, Eigenzerlegung der Kovarianz mit dem Jacobi-Verfahren. Proben ausserhalb werden auf den Rand gesetzt und zählen
  dort, auch für die Anpassung der Verteilung. Abbruch nach `generations` (Standard `CMA_GENERATIONS` = 40) oder wenn
  die grösste Schrittweite unter 1e-4 fällt. Die Proben kommen aus `Rng(seed ^ SAMPLE_SALT)`; die Varianten einer
  Generation rechnen nacheinander auf den Pfaden der Stufe, gleicher `seed` ergibt dasselbe Ergebnis.
- **Holdout (#326):** `budget.holdout.splitYear`: Monte Carlo · historisch zieht die Blöcke der Suche aus den Werten der
  Zeitreihe vor dem 1. Januar des Jahres, die der Bestätigung aus den Werten ab dann (`stages::side_data`); rollierend
  und historisch nehmen alle Startzeitpunkte der Zeitreihe, die Suche die Startjahre davor, die Bestätigung die ab dem
  Jahr. Andere Renditequellen oder eine leere Seite: Meldung. `paths.holdout` nennt das Jahr, `independent` ist wahr.
- **Dauer:** Läufe = Varianten × Suchpfade + `top` × Bestätigungspfade (× Durchgänge: Kennzahlen, `score`); Sekunden aus
  `api::bench` (ohne Pfaderzeugung, die einmal je Pfad gezählt wird; ein Lauf zählt mindestens die Hälfte der
  gemessenen Zeit, weil die kurze Messung der Erzeugung unter Last fast den ganzen Lauf ausmachen kann, #311). Ab
  `CONFIRM_SECONDS` = 60 ohne `confirm`:
  `status: needsConfirmation` mit `estimate`. Höchstens `budget.maxRuns`, sonst und als Obergrenze
  `optimize::MAX_RUNS`; bei `cma` zählt je Zweig Startpunkt plus Population × Generationen, und die Generationen werden
  so gekürzt, dass die Läufe in `maxRuns` passen. Fortschritt und Abbruch über `progress`.
- **Ergebnis:** `ranking` (je `settings`, `search`, `confirm`), ohne Ziel `listed` (höchstens 50), `hints`
  (`experiment_edge_low/high`, nicht in der Richtung, in der der Wert zugleich an der Grenze des Feldes nach
  `describe::field_bounds` liegt, #439; `experiment_confirm_same_paths`), `paths` (Anzahl, Startwerte, `independent`), das
  vollständige `experiment` und `version`. `api::evaluate` und `vivaplan evaluate` (`--json`, `--yes`); der MCP-Server
  (#210–#212) soll `evaluate` als Hauptwerkzeug nutzen.

## Katalog für KIs (#219)

`engine::describe` erzeugt den Katalog (`api::describe(section, plan, base_dir, library)` → `Catalog`, Format
`vivaplan-describe/1`); `vivaplan describe` (`crates/cli/src/describe.rs`) gibt ihn als Text oder JSON aus. Die
Ausgabe ist vom Rechenkern getrennt, damit der MCP-Server (#210) denselben `Catalog` als Werkzeug liefern kann.
Code in `crates/engine/src/describe.rs` (Funktion `describe`) und je Abschnitt ein Modul in `describe/` (#399):
`answer.rs` (Antwort: `Section`, `Catalog` und Teile), `units.rs` (`UNITS`, `UNIT_LEGEND`, `MEANINGS`), `schema.rs`
(Gang durch das Schema: `schema_leaves`, `fields`, `short`), `sections.rs` (Abschnitte aus Metrik, Experiment und
Zustand), `examples.rs` (Beispiele, Leistung, `LIMITS`), `rules.rs` (#327: eigene Regel; die Vorlagen
`assets/rules/*.json` als `TEMPLATES` eingebunden), `recipes.rs` (#327: Rezepte, laufen im Test auf der
Beispielplanung), `results.rs` (#445: Bedeutung der Jahreszeilen, reale Werte, Auslöser ohne Steuern, Vereinfachungen;
`NOMINAL_IN_REAL` nutzt auch `result_get`). `Section::purpose` gibt den Satz der Übersicht (`sections` als Objekt
Name → Zweck); `choices`, `rules`, `recipes` und `results` kommen nur einzeln (Grösse). Platz (#445): der ganze
Katalog lag danach bei rund 19'900 Zeichen, `fields` bei rund 19'930; Neues gehört in einen eigenen, nur einzeln
abgefragten Abschnitt.
- **Hinweise `next` (#327):** `experiment/next.rs` prüft nach jedem `evaluate`, das sich lesen lässt (auch bei `invalid`):
  Raster über `MAX_VARIANTS` → `experiment_next_search`; Mustersuche mit mehr als `NEXT_DIMENSIONS` (4) stetigen
  Dimensionen (Bereiche, Gewichte eines Simplex) → `experiment_next_cma`; ohne `budget.holdout` eine eigene Regel
  (Strategie `custom` im Plan, in `set`, in einer Gruppe, als Wert oder ein Pfad unter `withdrawal.custom`) oder mehr als
  4 numerische Dimensionen → `experiment_next_holdout`.

- **Felder:** `schema_leaves()` läuft über `schema_for!(Plan)`: Objekte werden aufgelöst, Listen von Datensätzen als `*`,
  ein zeitabhängiger Wert (`Series`) bzw. eine Kennlinie (`StateSeries`) und Tabellen (Listen von Listen) sind je ein
  Blatt. Typ, erlaubte Werte und Bedeutung kommen aus dem Schema (Titel + Beschreibung, gekürzt mit `short`: erster
  Satz, ohne Issue-Nummern, höchstens `MEANING_CHARS`). Einheit und Bereich stehen in der Tabelle `UNITS`, fehlende
  oder unklare Bedeutungen in `MEANINGS`. Test `describe::issue_219_ak2_…`: beide Tabellen nennen nur Felder des
  Schemas, jedes Feld vom Typ number, integer oder series hat eine Einheit, jedes Feld eine Bedeutung; zusätzlich liegen
  alle Werte der Beispielplanung auf Feldern des Katalogs. **Neues Feld im Modell → Eintrag in `UNITS` (Zahlen) bzw.
  Doc-Kommentar oder `MEANINGS`.**
- **Übrige Abschnitte** aus den Schemas von `measure::Metric` (Grössen, Zeitfenster, Reduktion, Aggregation),
  `experiment::Experiment` (Schlüssel, Ziel, Suchverfahren, Standardwerte) und `StateInput` (Zustandsgrössen); die
  Beispiele (`describe::examples`) laufen im Test auf der Beispielplanung; `performance` misst mit `api::bench` beim
  Aufruf (Beispielplanung mit parametrischen Renditen, sonst `--plan`); `LIMITS` nach Analyse Abschnitt 9.
- **Grösse:** ganzer Katalog und jeder Abschnitt, Text und JSON, unter 20'000 Zeichen (`issue_219_ak4_…`). Die Felder
  stehen in der Übersicht ohne Bedeutung, mit Bedeutung nur in `describe fields`; Zeilen als `name: type, unit, range
  – meaning`, Namenslisten als JSON-Objekt.

## Jahreswerte, Kurzfassung und Vergleich (#209)

`engine::digest` wertet Ergebnisse aus, wie die Oberfläche sie hält und speichert (JSON von `RunOut` und `SimResult`;
Felder, die in Ergebnissen älterer Versionen fehlen, gelten als fehlend oder 0). `MonthRecord`, `Summary`, `TaxBasis` und
`WealthBasis` sind dafür lesbar (`Deserialize`, `serde(default)`). Die Beträge kommen aus den Bausteinen der Messebene:
`Quantity::value` (Grösse, nominal oder real) und `measure::in_prices`.

- **`api::yearly(run)`** (Befehl `yearly`): eine Zeile je Kalenderjahr, nominal und real: Bestände am Jahresende,
  Ausgaben, Entnahme und Einnahmen als Monatsmittel, Entnahme des Jahres und Entnahmequote (gegenüber dem
  Gesamtvermögen zu Jahresbeginn; `null` ohne Entnahme oder ohne Vermögen), Inflation, Steuern als Summe mit
  Veranlagung und Wohnort, dazu `flows` (Jahressummen für die Balkengrafiken und die Entnahmequote am liquiden Vermögen).
  Die Reihenfolge der Additionen ist die der früheren Rechnung in `app.js`, damit die Anzeige bis zur letzten Stelle
  gleich bleibt; einzige Ausnahme ist «-0», das als «0» erscheint (JSON kennt keine negative Null).
- **`api::digest(result)`** (Befehl `digest`): Kennzahlen und Befund. Der Befund ist eine Kategorie, kein Satz:
  `verdict` `lasts`/`depleted` (ein Lauf) oder `high`/`medium`/`low` (Erfolgsquote, gerundet auf 0,1 %: ab 95,0 % hoch,
  ab 80,0 % mittel, #72), `next` `scenarios` oder `optimize`, dazu Erfolgsquote, (früheste) Erschöpfung und Endvermögen je
  Perzentil: `nominal` aus der nominalen, `real` aus der realen Ordnung (#265; `realOrder` sagt, welche gilt: bei
  Ergebnissen vor #265 `false`, real dann vom nominal geordneten Lauf, vor #126 aus den Detailläufen). Die Oberfläche formuliert den Satz in
  ihrer Sprache (`verdictHtml`), Kommandozeile und MCP-Server (#210) englisch.
- **`api::compare(items)`** (Befehl `compare_results`, `[{result, plan}]`): je Ergebnis Art, Kurzfassung, Erschöpfung
  (Monat, `null` = in keinem Lauf, fehlt ohne Lauf) und Anteil der Läufe je Alter bei Erschöpfung; dazu die Perzentile
  und Alter aller Ergebnisse und die Unterschiede der Planungen gegenüber der ersten (`fieldpath::diff`).
- **Oberfläche:** `derive` holt Jahreswerte und Kurzfassung einmal je Lauf und Ergebnis (WeakMap `DERIVED`), bevor
  gezeichnet wird; gezeichnet wird weiter synchron. Ein Ergebnis, das noch keine hat, zeichnet `renderResults` nach dem
  Eintreffen neu. Der Vergleich schickt die Ergebnisse ohne Monatswerte (`slimResult`) und behält die Antwort, bis sich
  die Auswahl oder die Liste ändert (`Runs.version`). `api::run` bleibt unverändert; die Golden-Dateien ändern nicht.

## Datenbibliothek

Planungen verweisen mit `"series": "library:Shiller CHF.csv"` auf eine Reihe der Bibliothek, sonst mit einem
Pfad (absolut oder relativ zur Projektdatei). Die Desktop-App führt die Bibliothek im App-Datenordner
(macOS: `~/Library/Application Support/ch.vivaplan-app.desktop/Zeitreihen`) und legt dort fehlende
ausgelieferte Reihen an; Kommandozeile und Entwicklungsserver verwenden `crates/engine/data/` (oder `--library <ordner>`).

| Reihe | Inhalt |
|---|---|
| `Shiller USD.csv` | Monatlich ab 01.1872: S&P Composite inkl. Dividenden, 10-jährige US-Staatsanleihen (Gesamtrendite), US-CPI |
| `Shiller CHF.csv` | Monatlich ab 01.1922: dieselben Anlagen in CHF (Monatsmittel USD/CHF der SNB, ohne Absicherung), Schweizer Landesindex der Konsumentenpreise, SARON ab 06.1999 |
| `Shiller CHF + CH-Obligationen.csv` | Monatlich 02.1988 – 07.2025: Aktien und Inflation wie `Shiller CHF`, Obligationen = 10-jährige Obligationen der Eidgenossenschaft |
| `Welt (JST).csv` | Jährlich 1900 – 2020: Welt-Aktienindex aus den JST-Daten (11 Länder, nach realem BIP gewichtet) in CHF, Obligationen der Eidgenossenschaft (JST bis 1988, danach SNB), Schweizer Teuerung; Lizenz CC BY-NC-SA 4.0 |
| `Pictet CH.csv` | Jährlich 1926 – 2024 (#424): Schweizer Aktien und Obligationen aus Tabelle 3 der Studie von Pictet Wealth Management, unverändert und mit Erlaubnis; Teuerung BFS. Die Strategie «Schweiz (Pictet)» (`chPictet`) rechnet immer mit der eingebauten Tabelle, nicht mit der Kopie im Datenordner |

- **Shiller-Import:** Monatsrendite = Veränderung von realem Gesamtrendite-Index × CPI gegenüber dem Vormonat
  (Aktien entsprechen (P + D/12) / P₋₁ − 1, Obligationen Shillers «Monthly Total Bond Returns», dort um einen Monat
  früher eingetragen). Shillers Kurse sind Monatsdurchschnitte; Einbrüche erscheinen dadurch geglättet.
  Inflation = CPI gegenüber Vorjahresmonat, damit der Dezemberwert der Jahresteuerung entspricht.
- **Schweizer Obligationen:** Gesamtrendite einer 10-jährigen Obligation zu pari aus der Monatsrendite (SNB
  `rendoblim`, 10 Jahre): Coupon = Rendite des Vormonats, Bewertung zur neuen Rendite mit 9 11/12 Jahren Restlaufzeit,
  plus ein Monatscoupon. Die SNB führt diese Reihe seit 07.2025 nicht mehr nach.
- **SNB-Würfel** von data.snb.ch (CSV): `devkum` (Reihe M0/USD1), `plkopr` (LD2010100), `zimoma` (SARON), `rendoblim` (10J).
  Ein Auszug ist eingebaut; neuere Downloads ersetzen ihn (`crates/engine/data/quellen/snb-<würfel>.csv`).
- **CSV-Format:** Kommentarzeilen `# Titel: …`, `# Währung: CHF`, `# Quelle: …`, `# Hinweis: …` vor der Kopfzeile.
  Leere SARON-Werte sind erlaubt; dort gilt der kurzfristige Zins aus dem Zinsumfeld (#307), ausserhalb der Daten der
  fixe SARON-Wert der Planung. Die mitgelieferten Reihen haben seit
  #177 englische Texte; ältere deutsche Texte in der Datenbibliothek werden erkannt und übersetzt (`series_text.rs`).
- Ist die Reihe in einer anderen Währung als die Planung, meldet die Prüfung einen Hinweis.
- **Rechte:** Die Zeitreihen fallen nicht unter die GPL; Quellen, Bedingungen und Haftungsausschluss in
  `crates/engine/data/QUELLEN.md`.

## Projektdatei (`.vplan`, JSON)

Kennung `"format": "vivaplan/1"`. Ältere Dateien (`.rplan`, Kennung `pensionsplaner/1`) bleiben lesbar und werden
beim Speichern als neue `.vplan`-Datei geschrieben. Eine Datei ohne Kennung gilt als `vivaplan/1` (Desktop-App,
Kommandozeile; im Browser des Entwicklungsservers wird sie abgelehnt). Jede andere Kennung (z. B. `vivaplan/2`) stammt
aus einer neueren Version: Öffnen, `vivaplan run` und `vivaplan validate` lehnen sie mit der Meldung «Die Datei hat das
Format «…». Sie braucht eine neuere Version von VivaPlan und wird nicht geöffnet.» ab (`model::check_format`, #144).
Gespeichert wird atomar (`api::write_plan`, #136): zuerst in eine temporäre Datei im selben Ordner, dann ersetzt sie
die Zieldatei; bei einem Fehler bleibt die bisherige Datei unverändert. Ein symbolischer Link bleibt, ersetzt wird sein Ziel.

Alle Zeitpunkte sind Kalendermonate (`"2027-05"`) oder Verweise auf Meilensteine (`"retire"`), `"never"` = nie.
Meilensteine sind ein Datum oder das Alter einer Person (`{"kind": "age", "person": "A", "years": 65}`).
`start` und `end` sind Pflicht. Die festen Meilensteine (`start`, `end`, `retire`, `ahv`, `retire2`, `ahv2`) haben
keinen `name`; die Oberfläche zeigt ihren Namen in der gewählten Sprache (#170). Die Datei enthält keine Texte der
Oberfläche, eine Planung ist in jeder Sprache dieselbe Datei. Zeitabhängige Werte sind eine Zahl oder
`{"mode": "timed", "rows": [{"from": "start", "value": 9500}, {"from": "retire", "value": 8500}]}`, dazu (#217)
`linear` (`start`, `end`), `table` (`points`, `interpolation` `linear` oder `step`) und `factor` (`base` mal Verlauf
`factor`). Ein Stützpunkt (`SeriesPoint`) hat `at` (Datum oder Meilenstein, nicht `never`/`afterSale`) oder `age` (mit
`person`, sonst die erste Person). `Curve::compile` übersetzt alle Formen vor der Simulation in eine Treppe über
Kalendermonate (eine Gerade Monat für Monat, höchstens 2400 Stufen); zur Laufzeit kostet keine Form mehr als eine Treppe.
`wealth.stockShare` ist ein `StateSeries` (#218): ein Verlauf oder eine Kennlinie
`{"mode": "curve", "input": <Zustandsgrösse>, "points": [[x, y], …], "eval": "yearly"|"monthly"}`. Die Kennlinie
(`state::StateLine`) wertet `Run::stock_share` beim Umschichten aus; den Zustand (Entnahmen der letzten 12 Monate,
Höchststand des Aktienindex, Wert bis zur nächsten Auswertung) hält `state::Tracker`, nur wenn die Planung eine
Kennlinie hat. Für `fundedRatio` summiert `Simulator::need_rest` Lebenshaltung minus Erwerbseinkommen vorab von hinten;
die Renten kommen bei der Auswertung abschnittsweise (Bezug PK, Bezug AHV, Referenzalter) dazu. Ohne Kennlinie bleiben
Ergebnisse und Rechenzeit gleich (Messung mit `variants_bench`).
Beträge gelten pro Monat, Sätze pro Jahr als Dezimalzahl (0.05 = 5 %). Das vollständige Format liefert `vivaplan schema`.

## Rechenregeln

Reihenfolge pro Monat:

1. **Teuerung:** jeden Monat Teuerungsindex × (1 + Inflation des Vormonats)^(1/12). Welche Beträge damit
   fortgeschrieben werden, entscheidet `indexation::Indexation::of(plan)` (#306, eine Stelle für Rechenkern, Prüfung,
   Steuerrechnung und Übernahme): Mit der Markierung `indexedByDefault` (neue Planungen, nach dem Öffnen auch ältere)
   heisst ein fehlendes Kennzeichen «mit der Teuerung», `false` ist die Ausnahme «nominal»; ohne Markierung (Golden-
   Dateien, Tests, Import) gelten die Vorgaben vor #306 (Lebenshaltung und Heim ja, Erwerbseinkommen, AHV, Tarife,
   einmalige Beträge und Abzüge, PK- und 3a-Beiträge nein, 3a-Höchstbetrag wie die Tarife, Wert und Nebenkosten nach
   `inflation`, Miete immer). Kennzeichen: `flows.spendingIndexed`, `flows.incomeIndexed`, `partner.incomeIndexed`,
   `flows.extrasIndexed`, `household.persons[i].careHome.indexed`, `pension.pk.contributionIndexed`,
   `partner.pk.contributionIndexed`, `pension.ahv.indexed`, `partner.ahv.indexed`, `pillar3a[j].contributionIndexed`,
   `taxes.indexed`, `taxes.pillar3aMaxIndexed`, `taxes.oneOffIndexed`, `taxes.oneOffWealthIndexed`,
   `realestate.properties[i].inflationValue`, `.inflationFixCosts`, `.inflationRent`. Die Miete kennt drei Fälle
   (`RentIndexation`): fehlend mit Markierung = bis zum Einzug mit dem Index, beim ersten Monat mit Miete festgehalten
   (`PropState::rent_fixed`), danach nominal; `true` = immer mit dem Index; `false` = nominal. Einmalige Beträge
   × Index ihres Monats, einmalige Abzüge × Index im Dezember des Steuerjahres, PK-Beiträge × Index des Monats.
   3a-Einzahlung (#306/AK7): Beitrag/12 × Index, höchstens Höchstbetrag × Index vom Januar / 12 (`account_contribution`);
   der Abzug der Säule 3a deckelt mit dem Index des 3a-Höchstbetrags (`YearDeductions::pillar3a_index`). Die Übernahme
   (`upgrade::indexation`) schreibt für ältere Planungen die bisherigen Regeln als Kennzeichen (nur für Beträge, die
   die Planung hat), setzt die Markierung und meldet `note_indexation`; das Ergebnis bleibt gleich (Test
   `issue_306_ak5_…` über die Golden-Planungen). **AHV nach Mischindex (#284):** `ahv::Calc::index` führt ab dem
   Simulationsstart den Preisindex (× Teuerungsfaktor seit dem letzten Januar), den Lohnindex = Preisindex × (1 +
   Reallohnsteigerung)^Jahre (`returns.realWageGrowth`, Vorgabe 0,5 % = `ahv::REAL_WAGE_GROWTH_DEFAULT`; Jahre = Monate
   seit Start / 12) und den Mischindex = Mittel aus beiden (Art. 33ter AHVG). Angepasst wird im Januar ungerader Jahre,
   in geraden Jahren nur, wenn der Preisindex seit dem letzten Januar um mehr als 4 % gestiegen ist
   (`ahv::REVIEW_PRICE_RISE`), jeweils um Mischindex / Mischindex der letzten Anpassung. Die eingegebenen Renten (falls
   indexiert) und der Plafond (falls mindestens eine Rente indexiert ist) gelten in Werten des Simulationsstarts und
   folgen der Anpassung schon vor dem Anspruch; Kürzung und Zuschlag folgen ab ihrer Festlegung. Nominal nie nach
   unten (#280): `ahv::Floor` führt den Mischindex und seinen Höchststand ab dem Start; alle angepassten Beträge wachsen
   mit max(1, Index / bisheriger Höchststand). Nach einem Rückgang zählt also nur der Teil über dem Höchststand
   (−8,4 %, dann +15,7 % → × 1 und × 0,916 × 1,157). Renten ohne Teuerungsanpassung bleiben vor und nach dem Bezug
   beim eingegebenen Wert. Die Prüfung warnt bei einer Reallohnsteigerung ausserhalb von −2 % bis +3 %
   (`real_wage_growth_unusual`).
2. **Ereignisse:** einmalige Beträge; Pensionierung (Kapitalbezug mit Kapitalsteuer, Rente = Restkapital ×
   Umwandlungssatz / 12; ohne Altersguthaben nennt das Ereignis nur die Pensionierung, #444); AHV-Beginn (**Vorbezug, Aufschub und Plafond, #191:** `monthly` ist die Rente mit 65. Die
   Rechnung steht in `crates/engine/src/ahv.rs` (`Calc`, Sätze mit Gültigkeit und Quelle, Merkblatt 3.04, Stand
   1.1.2026, Ziffern 4, 11–14, 24–26): Anspruch hat eine Person ab Bezug (auch Vorbezug) oder Referenzalter (auch
   Aufschub). Bei Ehepaaren mit Anspruch beider werden die Renten mit 65 anteilig auf den Plafond gekürzt. Im Vorbezug
   wird die (plafonierte) Rente jeden Monat um den Satz gekürzt; ab dem Referenzalter gilt ein fester Kürzungsbetrag =
   Satz × Durchschnitt der (plafonierten) Renten im Vorbezug. Ein Aufschub ab 12 Monaten gibt ab Bezug einen festen
   Zuschlag = Satz × Durchschnitt der (plafonierten) aufgeschobenen Rente. Beträge auf ganze Franken; Kürzung und
   Zuschlag liegen ausserhalb des Plafonds und steigen im Januar mit der Rente. Vorbezug über 24 Monate wie 24, Aufschub
   über 5 Jahre wie 5, unter 12 Monaten ohne Zuschlag; die Prüfung warnt bei Bezug vor 63, nach 70 und bei einem
   Aufschub unter einem Jahr. Monate eines Vorbezugs oder Aufschubs vor dem Simulationsstart zählen mit den Beträgen
   beim Start. Die Vorschau gibt je Person `ahv` = Eingabe, Satz, effektive Rente ohne Plafond und bei Ehepaaren die
   Rente nach Plafond und Kürzung/Zuschlag ab dem Monat, in dem beide Anspruch haben. Ältere Planungen ohne Marke
   `pension.ahv.referenceAge` hielten die bereits angepasste Rente: `upgrade.rs` rechnet sie auf die Rente mit 65 zurück
   (Betrag / (1 + Satz), auf Rappen) und meldet es je Person einmalig); Immobilien (Notverkauf aus dem Vormonat, Kauf, Verkauf mit
   Grundstückgewinnsteuer, Hypothekarperioden); Säule 3a (Verzinsung, Auszahlung).
3. **Geldflüsse** in das Cash: Einkommen + Renten + Zuflüsse − Lebenshaltung − Wohnkosten.
   **Ende des Erwerbseinkommens (#236):** `flows.incomeEndsAtRetirement` bzw. `partner.incomeEndsAtRetirement`
   (fehlt: `false`, ältere Planungen und Golden-Dateien unverändert; `api::blank_plan` und eine neue zweite Person: `true`).
   Eingeschaltet ist das Erwerbseinkommen der Person ab dem Monat ihres Meilensteins `retire` bzw. `retire2` 0
   (`PersonCfg::income_end`, `Simulator::person_earned`), unabhängig von `pension.pk.at`. Alles, was das Erwerbseinkommen
   nutzt (Geldflüsse, Tragbarkeit, Berufskosten, Variante `working`, Zweitverdienerabzug, grosse Säule 3a, Netto-Bedarf),
   geht über `person_earned`. Die Warnung `income_after_pk` entfällt dann für diese Person.
   **Wohnanteil (#53, #264):** Mit `flows.spendingIncludesHousing` zieht `Simulator::planned_living` von jedem Wert
   der Lebenshaltung den Wohnanteil des Startmonats ab (`housing::start_housing`): Miete, Nebenkosten und Hypothekarzins
   (Schuld × Satz / 12, SARON aus dem festen Wert zum Start), **ohne Amortisation** (direkt und indirekt); diese bildet
   Vermögen und fliesst weiter als Schuldabbau bzw. Einzahlung in die Säule 3a in die Wohnkosten der Simulation. Die
   Prüfung `spending_below_housing` verwendet denselben Wert. Planungen ohne die Marke `flows.amortExcluded` zogen die
   Amortisation (Quartalsbetrag / 3, `housing::start_amortization`) mit ab: `upgrade.rs` senkt bei ihnen jeden Wert der
   Lebenshaltung um diesen Betrag (Hinweis `note_amort_excluded`), für alle Verlaufsformen (`map_series`: Werte
   `x − a`; beim Faktorverlauf Basis `b − a` und Faktoren `(b·f − a) / (b − a)`), sodass das Ergebnis gleich bleibt;
   die 0 vor der ersten Zeile eines Stufenverlaufs bleibt. Ohne `spendingIncludesHousing` setzt es nur die Marke.
   **13. AHV-Rente (#190):** ab 2026 im Dezember zusätzlich zur AHV des Monats; Höhe 1/12 der von Januar bis Dezember
   ausbezahlten AHV des Haushalts (nach dem Plafond für Ehepaare, keine zweite Deckelung), je Monat auf Rappen (Rente erst
   auf ganze Rappen, dann ganzzahlig durch 12, halbe Rappen aufgerundet, #379), die Summe
   kaufmännisch auf ganze Franken gerundet (KS 13. AR Rz 4001–4005). Monate des Startjahrs vor dem Simulationsstart zählen
   mit den dann fälligen Renten; Monate vor 2026 zählen nicht. Ohne AHV im Dezember (auch: Simulation endet vorher)
   keine 13. Rente. Sie zählt zum AHV-Einkommen der Jahreswerte und zum steuerbaren Einkommen; kein Schalter. Tragbarkeit und
   Notverkaufskriterium rechnen mit den Monatsrenten ohne 13. Rente; der Netto-Bedarf der 3-Topf-Strategie zählt sie (#198). Ältere
   Planungen (ohne die Marke `pension.ahv.thirteenthNoted`) bekommen beim Öffnen einmalig einen Hinweis (`upgrade.rs`,
   nur mit AHV-Rente); sonst bleibt die Datei unverändert.
4. **Rendite** auf Aktien und Obligationen (Jahresrendite geometrisch auf Monate umgerechnet), sofern das Portfolio positiv ist.
5. **Pensionskasse** bis zum Bezug: Beiträge monatlich, Verzinsung im Dezember.
6. **Steuern:** Im Dezember werden die Einkommenssteuer auf das Jahreseinkommen (inkl. Renten) und die
   Vermögenssteuer auf Portfolio + Immobilien netto veranlagt; bezahlt wird sie im Mai des Folgejahres. Eine bei
   Planende noch offene Steuer wird im letzten Monat abgezogen. **Teiljahre (#430):** Ein Steuerjahr mit m < 12
   Planmonaten (Start unter dem Jahr, Ende vor Dezember) rechnet satzbestimmend hochgerechnet:
   `Simulator::income_tax_of_year` ruft `income_tax_scaled` mit dem Faktor 12/m auf (Einkommen, Erwerb je Person für
   den Vorschlag des Kantons und die Abzüge nach tatsächlichen Beträgen: Anteil am Einkommen, einmalige Abzüge, Säule
   3a bis zum ungekürzten Maximum, Heimkosten), die Jahresbeträge (eigener Wert, Zusatzbetrag, Vorschlag) bleiben
   Jahresbeträge; Steuer und `TaxBasis` (ausser `partsCanton`/`partsFederal`) sind m/12 davon
   (`taxes::part_year_share`). Die Vermögenssteuer ist m/12 der Steuer auf dem Vermögen am Ende des Teiljahres.
   Endet die Planung vor Dezember, veranlagt der letzte Monat das Teiljahr und bezahlt es zusammen mit der offenen
   Steuer des Vorjahres. Kapitalbezüge (eigene Steuer) und die Schätzung des Netto-Bedarfs bleiben unverändert;
   Planungen von Januar bis Dezember rechnen wie vorher (Faktor 1). **Steuerwert (#229):** Für die Vermögenssteuer zählt
   je Immobilie (Besitz, Kauf geplant) der Steuerwert minus Hypothek statt Marktwert minus Hypothek. Feld
   `taxValue: {"kind": "amount"|"rate", "value": …}`: ein Betrag bezogen auf den Marktwert `worth` (geplant: `price`)
   oder ein Anteil (0.65 = 65 %); daraus wird beim Übersetzen ein fester Anteil am Marktwert, der Steuerwert folgt
   also dem Marktwert mit der Teuerung. Ohne `taxValue` ist der Anteil 1 (bisheriges Verhalten, Golden unverändert);
   bei Mieten wird das Feld ignoriert. Prüfung: Betrag < 0 oder Anteil ausserhalb 0–1 ist ein Fehler am Feld
   `taxValue.value`. Hat eine Immobilie einen Steuerwert, wird die Steuerzerlegung (`taxBasis`) aufgezeichnet, mit
   `propertyTaxValue` (Summe der Steuerwerte am 31. Dezember). Vermögen, Ergebnisse, Grundstückgewinnsteuer,
   Tragbarkeit und Notverkauf rechnen mit dem Marktwert. **Steuerwert-Vorgabe (#273):** Mit
   `realestate.defaultTaxValue: true` gilt für Immobilien (Besitz, Kauf geplant) ohne `taxValue` der Anteil
   `model::DEFAULT_TAX_VALUE_RATE` = 0.5 des Marktwerts, einheitlich für alle Kantone (Quelle: Annahme von VivaPlan,
   gekennzeichnet in Hilfe und Karte; Richtwerte je Kanton wären ein eigenes Issue). Gespeichert wird nur das
   Kennzeichen; der Anteil kommt zur Laufzeit aus dem Rechenkern und über `tax_locations` (`taxValueDefault`) an die
   Oberfläche. `blank_plan` setzt das Kennzeichen (neue Planungen, auch MCP `plan_open` mit `new`); ohne das Feld
   (bestehende Planungen, Beispiel #44) bleibt der Anteil 1, Golden-Dateien unverändert. Das Feld wird nur geschrieben,
   wenn es gesetzt ist. Ein Hinweis in der Karte der Liegenschaft setzt es in einer bestehenden Planung.
7. **Notverkauf prüfen:** wenn liquides Vermögen < Schwelle × (Ausgaben − Einkommen); ausgeführt im Folgemonat.
   Ist danach (oder nach einem geplanten Verkauf) keine Immobilie mehr im Besitz, wird im Folgemonat die nächste
   Immobilie mit Kauf `"afterSale"` gekauft, sofern tragbar (Tragbarkeit wie bei den Banken, Hypothek allenfalls
   gekürzt) und die Eigenmittel reichen; sonst beginnen die Mieten mit `"from": "afterSale"`.
   Mit `"buy": "afterSale:<id>"` wird im Monat nach dem Verkauf einer bestimmten Immobilie gekauft (Verweis über
   deren `id`); klappt der Kauf nicht und ist keine Immobilie mehr im Besitz, beginnen die Mieten.
   Die Tragbarkeit rechnet mit dem Einkommen (Erwerb, Renten): (`sustainability` × Jahreseinkommen − Nebenkosten) /
   `imputedRate`; `wealthContribution` wird nicht mehr verwendet. #266: Mit `wealthDrawdown` (Standard aus) zählt
   `wealthDrawdownRate` (Standard 3 %) × freies Vermögen (Bargeld, Aktien, Obligationen im Monat der Prüfung, negativ = 0)
   zum Jahreseinkommen. Beim Kauf ist das freie Vermögen `liquid − Preis + M` und hängt von der Hypothek M ab; die höchste
   Hypothek löst `imputedRate × M + Nebenkosten = sustainability × (Einkommen + Satz × (liquid − Preis + M))`
   (`purchase_max_mortgage`). Sobald alle Personen pensioniert sind (letzter Bezug der Pensionskasse, `retire_at`), ist die
   Hypothek beim Kauf höchstens `min(maxLoanToValue, maxLoanToValueRetired)` × Preis und bei der Erneuerung höchstens
   `maxLoanToValueRetired` (Standard 65 %) × Marktwert; der Rest wird wie fehlende Tragbarkeit behandelt. Die Werte `realestate.affordability` sind seit #233
   eine Einstellung der App (`affordability` in `einstellungen.json`) und stehen nicht mehr in der Planungsdatei: Die
   Oberfläche setzt sie vor jeder Rechnung in die Planung ein (`Engine.call`, nur wenn die Planung keine eigenen hat, etwa
   die Planung eines gespeicherten Ergebnisses), entfernt sie beim Speichern und übernimmt beim Öffnen die abweichenden Werte
   einer älteren Datei in die Einstellungen (Hinweis im Dialog der Änderungen). Der Rechenkern und die Kommandozeile
   lesen sie unverändert aus der Planung; fehlen sie, gelten die Standardwerte (1/3, 5 %, 1 %, 80 %; #266: aus, 3 %, 65 %). Sie wird auch bei **jeder Erneuerung** einer Hypothekarperiode
   geprüft (Einkommen im Erneuerungsmonat, Nebenkosten wie erfasst, kalkulatorischer Zins `imputedRate`): Der nicht tragbare
   Teil ist die minimale Einmalzahlung. Sie wird aus dem Vermögen anteilig auf alle Tranchen bezahlt, wenn das Vermögen
   danach >= 0 ist und das Notverkaufskriterium nach der Zahlung nicht auslöst (Schätzung: geplante Ausgaben + Zins,
   Amortisation und Nebenkosten nach der Zahlung + Mieten + Heimkosten + 3a-Beitrag des Monats − Einkommen; #365: dieselbe
   Funktion `emergency_shortfall` wie die Prüfung im Monat, nur mit den geplanten Ausgaben statt der Ausgaben nach der
   Ausgabenregel und dem Vermögen vor den Flüssen des Monats); die Hypothek wird dann reduziert erneuert. Sonst keine
   Zahlung, keine Erneuerung, Notverkauf im Folgemonat. Jede Erneuerung steht in `renewals` des Laufs
   (`affordable`, `lumpSum`, `debtBefore`, `debtAfter`, `emergencySale` = Auslöser mit Werten,
   `reason_renewal_wealth` oder `reason_renewal_reserve`, #407); die
   Zusammenfassung zählt `lumpSums` und `affordabilitySales`, die Stapelauswertung `lumpSumRuns` und `affordabilitySaleRuns`.
   Mit `"amountMode": "maxLoan"` beträgt die Hypothek beim Kauf die höchste Belehnung (`maxLoanToValue`, Standard 80 %, also Minimum
   Eigenmittel), gekürzt falls nicht tragbar; die Beträge der Tranchen gelten dann als Anteile.
   **«Immobilien nie verkaufen»** (`"realestate": {"neverSell": true}`, #196; fehlt das Feld: aus, «aus» wird nicht
   geschrieben): kein geplanter Verkauf (`sell` wird beim Übersetzen ignoriert, die Tranchen laufen bis zum Planende),
   kein Notverkauf (weder Kriterium noch 3-Topf «Töpfe reichen nicht»), und bei einer nicht tragbaren Erneuerung, die
   sonst einen Notverkauf auslösen würde, wird die Hypothek voll erneuert (Ereignis `event_mortgage_unaffordable_kept`,
   `emergencySale` leer, `affordabilitySales` unverändert; die Zusammenfassung zählt sie in `unaffordableRenewals`, die
   Stapelauswertung die Läufe in `unaffordableRenewalRuns`, beide fehlen im JSON bei 0, #199); eine Einmalzahlung, die
   die Bedingungen oben erfüllt, bleibt und zählt in `lumpSums`.
   Käufe mit Datum oder Meilenstein finden statt, Käufe und Mieten «nach Verkauf» nicht (die Prüfung warnt:
   `property_never_sell_sale`, `property_never_sell_after_sale`). «Aufgebraucht» gilt dann auch mit Immobilie im Besitz.
   Für einen Lauf setzt man das Feld in einer Kopie der Planung (`plan.realestate.never_sell = true`) vor `Simulator::new`.
8. **Entnahmestrategie «Standard»:** Cash = Reserve (Monate × ungedeckte Ausgaben), Rest nach Aktienanteil.
   **«3-Topf»** (`"strategy": "three_buckets"`, `"buckets": {"cashYears", "bondYears", "refillThreshold", "reserveMonths"}`)
   ab dem Start der Entnahmephase (die erste Pensionierung), davor «Standard». Topf 1 = Cash (alle Ausgaben werden
   daraus bezahlt), Topf 2 = Obligationen, Topf 3 = Aktien; ein für einen Kauf im Folgemonat reservierter Verkaufserlös
   gehört zu keinem Topf. **Kein Topf fällt je unter 0** (einzige Ausnahme: alle Töpfe leer und keine Immobilie mehr).
   **Netto-Bedarf** = Lebenshaltung + Wohnen (ohne Amortisation) + Einkommenssteuer − AHV − PK-Rente − Erwerbseinkommen,
   aus den geplanten Werten des laufenden Jahres (Beginn mit einem Auslöser A: Monate ab dem Auslöser, auf 12 Monate
   hochgerechnet, auch die Einkommenssteuer); einmalige Ausgaben, Käufe, Amortisationen und Sondersteuern zählen nicht.
   Bedarf ≤ 0 → Ziele 0. **AHV mit 13. Rente (#198):** ab 2026 AHV-Summe der geplanten Monate (hochgerechnet) × 13/12,
   im vollen Jahr also 13 Monatsrenten, vor 2026 12; Basis ist die plafonierte AHV des Haushalts ohne zweite Deckelung.
   Die Einkommenssteuer im Netto-Bedarf rechnet mit diesem Jahreseinkommen inklusive 13. Rente und mit denselben
   Abzügen wie die Veranlagung, beim 3a-Abzug also auch mit der indirekten Amortisation (#364). Mit Guardrails bekommt
   die Lebenshaltung im Dezember die 13. Rente wie in der Simulation (#364): ohne Grenze und ohne Wohnkosten ist der
   Netto-Bedarf dann die Guardrails-Entnahme plus Einkommenssteuer.
   Der Netto-Bedarf wird im Januar und bei **jedem** Auslöser A neu bestimmt, also auch bei einem PK-Kapitalbezug mitten im
   Jahr (Monate ab dem Bezug, hochgerechnet), und gilt bis zum nächsten Januar oder Auslöser A (#99, abweichend von der
   früheren Spezifikation, die nur beim Start und Neustart neu hochrechnete).
   Ziel Topf 1/2 = Jahre × Netto-Bedarf, nie aus dem Topfstand. **Renditekriterium:** Aktienrendite der letzten 12 Monate
   einschliesslich des laufenden (Indexstand Ende Monat im Verhältnis zum Stand 12 Monate davor, nicht annualisiert); in
   den ersten 12 Monaten liefert der Vorlauf des Renditepfads die Monate vor dem Start (#103). Fehlen Vorlaufmonate
   (Reihe beginnt später), gilt die Rendite seit dem frühesten bekannten Stand («seit Start»). Rendite ≥ `refillThreshold`,
   sonst sind nur Verkäufe aus Topf 3 gesperrt.
   **Januar-Auffüllung:** Topf 1 aus Topf 2, der Rest aus Topf 3, danach Topf 2 aus Topf 3 (bei nicht erfülltem Kriterium: nur
   Topf 1 aus Topf 2, Topf 2 wird nicht nachgefüllt); Überschuss in Topf 1 oder 2 → Topf 3.
   **A** (Start der Entnahmephase, PK-Kapitalbezug, Neustart nach «alle Töpfe leer»; einmal pro Monat): Kapitalbezug bzw. das
   gesamte liquide Vermögen zuerst in Topf 3, dann wie im Januar ohne Renditekriterium, Ziele um die vergangenen Monate des
   Jahres gekürzt ((Jahre × 12 − Monate) / 12 × Netto-Bedarf). **B** (externe Zuflüsse, 3a, Verkauf ohne Folgekauf, Notverkäufe):
   nur Topf 3, keine Auffüllung. **C** (Vorausschau, jeden Monat; deckt Topf 1 die Ausgaben des Monats (laufende und einmalige) nicht):
   **C1** bei erfülltem Renditekriterium: Ablauf wie die Januar-Auffüllung, Ziele um die seit Januar vergangenen Monate
   gekürzt ((Jahre × 12 − Monate) / 12 × Netto-Bedarf), Ziel Topf 1 plus die einmaligen Ausgaben des Monats, keine
   Überschussbuchung; reicht Topf 1 danach nicht, folgt C2. **C2** bei nicht erfülltem Kriterium: Topf 1 aus Topf 2, dann
   Topf 3 so, dass er die Ausgaben deckt und danach (Min(`reserveMonths`, Monate bis Januar) − 1) Monatsbedarfe enthält;
   Topf 2 wird nicht aufgefüllt. Das Ziel von Topf 1 enthält auch in der Januar-Auffüllung und bei A die einmaligen Ausgaben
   des Monats; Überschussbuchungen in Topf 3 gibt es nur in der Januar-Auffüllung. Reichen die Töpfe nicht: Notverkauf einer Immobilie
   (Erlös in Topf 3, dann C erneut); ohne Immobilie darf Topf 1 negativ werden, Topf 2 und 3 sind stillgelegt, alle Zuflüsse
   fliessen in Topf 1, und sobald das Vermögen wieder positiv ist, läuft A. Reihenfolge im Monat: Einnahmen in Topf 1, Zuflüsse
   direkt an ihr Ziel (Topf 3 oder Reservierung; Protokoll «extern → Topf 3», «extern → Reservierung», «Reservierung → Topf 3»),
   Käufe (Eigenmittel aus der Reservierung, Rest als einmalige Ausgabe des Monats vorgemerkt), Januar-Auffüllung bzw. A, C mit
   allen Ausgaben des Monats, dann die Zahlung aus Topf 1. Die Umbuchungen werden nach dem Renditeschritt gebucht; die
   Entscheidungen gelten für den Stand vor den Ausgaben des Monats. Protokoll `bucketRefills` (`trigger` Januar/A/B/C1/C2,
   Bezug, Ausgaben, AHV, PK-Rente, Erwerb, Bedarf, Ziele, `passedMonths`, Aktienrendite, Kriterium/`conditionIgnored`,
   Umbuchungen `moves` (Topf 0 = extern), Stände vor und nach, `payment`).
   **Sofortige Anwendung bei Zuflüssen** gilt für die dynamischen Strategien (Budget neu berechnen); 3-Topf behandelt Zuflüsse
   nach Fall B. Für die dynamischen Strategien wirken sie zusätzlich zum Januar im Monat eines Zuflusses: einmaliger Betrag
   > 0, PK-Kapitalbezug, Verkaufserlös. Reihenfolge im Monat: Zuflüsse und Verkäufe, Käufe, dann die Strategie (einmal pro
   Monat, auch wenn der Monat ein Januar ist). Ist im Folgemonat der Kauf einer anderen Immobilie geplant (fester Monat M+1
   oder «nach Verkauf»), wird der Verkaufserlös reserviert (bleibt liquide, «Standard» legt ihn nicht an) und die Strategie
   erst im Kaufmonat nach dem Kauf angewendet.
   Die neue Jahresentnahme gilt ab dem Zuflussmonat, nicht rückwirkend. Protokoll: Ereignis «Entnahmestrategie angewendet
   nach …» (nur ausserhalb des Januars und nicht beim Start der Strategie) und `propertyEvents[].note` beim Verkauf.

**Hypotheken:** Tranchen mit einer Abfolge von Perioden (fest, `market` oder SARON + Marge, SARON mit Untergrenze 0).
`market` (#307/AK3, «Fest (Markt)»): Beginnt die Periode nach dem Simulationsstart (k > 0, Erneuerung oder Kauf), gilt
max(0, `yield10` im ersten Monat der Periode) + `realestate.affordability.fixedMargin` (Standard 1.2 %) für die ganze
Laufzeit; eine beim Start laufende Periode behält `rate`. Die Marge SARON (`saronMargin`, Standard 1.0 %) ist nur der
Vorschlag der Oberfläche für neue SARON-Perioden. Ereignis der Erneuerung: Satz und Herkunft (`rate_origin_*`). Die
Tragbarkeit rechnet unverändert mit dem kalkulatorischen Zins (#307/AK5).
Die erste Periode beginnt am Startdatum der Tranche (bzw. beim Kauf), jede weitere am Ende der vorherigen;
danach Verlängerung zu gleichen Konditionen (bei `market` zum Satz des Erneuerungsmonats) oder Rückzahlung. Vor der ersten Periode (Tranche einer bestehenden Liegenschaft mit Beginn nach dem Start, nur Warnung `tranche_start_after_start`) läuft der Saldo schon; es gilt der Satz der ersten Periode, bei `market` deren erfasster `rate` (kein Vorgriff auf `yield10`), ohne Amortisation; gleich im Monatslauf, im Satz der Erneuerung und in der Schätzung der laufenden Wohnkosten (#369). Zins = Schuld × Satz / 12 pro Monat, aufgelaufen und zusammen mit der Amortisation am Quartalsende (März, Juni, September, Dezember) bezahlt; beginnt die Hypothek im April, ist die erste Zahlung im Juni fällig (April bis Juni). Bei einem Verkauf werden die aufgelaufenen Zinsen sofort, am Planende im letzten Monat bezahlt. Die Lebenshaltung enthält keine Miete und keine Hypothekarzinsen; diese kommen als Wohnkosten hinzu.
Amortisation als fixer Betrag pro Quartal, fällig Ende März/Juni/September/Dezember; direkt (reduziert die Schuld)
oder indirekt (Einzahlung in die Säule 3a). Die 3a-Auszahlung zahlt zuerst Tranchen mit indirekter Amortisation zurück.
#396: Den Tilgungsplan der Karte «Hypothek» rechnet der Rechenkern (`sim::mortgage_views`, Datei `sim/schedule_view.rs`):
die Vorschau liefert `PreviewOut.mortgages` je Liegenschaft mit den Perioden je Tranche (aus `sim::schedule` wie in der
Simulation; Beginn, Ende, Zins mit SARON des Startmonats, Amortisation, Schuld vor und nach der Periode, abgelaufen,
Verlängerung, Wechsel auf direkt am Ende der Säule 3a) und Zins pro Monat sowie direkte und indirekte Amortisation pro
Quartal der laufenden (ersten) Perioden. Ende der Säule 3a aus der Vorschau, ohne Lauf der AHV-Bezug der Person. Ebenso
`PreviewOut.housingShare` (Wohnanteil der erfassten Lebenshaltung, `housing::spending_housing_share`). Die Oberfläche
rechnet Werte von Verläufen nur für die Anzeige (`seriesValueAt` in `util.js`: Mini-Diagramme, Startwerte beim Wechsel
der Verlaufsform); gemeinsame Fälle `crates/engine/tests/fixtures/series-cases.json` prüfen sie gegen `resolve::Curve`.
Die Standardwerte der Einstellungen und der Spalten der Optimierung liefert der Befehl `defaults` (`settings::defaults`),
den die Oberfläche beim Start lädt.

**Pflegeheim (#271):** `household.persons[i].careHome` = `{ age | at, monthly, sell }` (Eintritt als Alter der Person
oder `TimeRef` mit Datum oder Meilenstein; Kosten pro Monat in Preisen des Starts, mit dem Teuerungsindex fortgeschrieben;
`sell` Standard nein). Nur Personen, die im Rechenkern zählen (zweite Person nur mit `partner`). `Simulator::new`
sammelt je Person Eintritt und Kosten (`care`; ein Eintritt vor dem Start gilt ab dem Start), `all_in_care` = Monat, ab
dem alle Personen im Heim sind (spätester Eintritt), `care_sale` = derselbe Monat, wenn eine Person `sell` gewählt hat
und `realestate.neverSell` aus ist. Im Monat:
- Heimkosten = Summe der Personen ab ihrem Eintritt × Teuerungsindex; sie zählen wie die Wohnkosten zu den Ausgaben
  (`MonthRecord.care`, in `spending` und `withdrawal`), zur Ausgaben-Seite der Entnahmeregeln (Fixkosten der
  Ausgabenregel, Notverkaufskriterium, Netto-Bedarf der 3-Topf-Strategie `NeedBasis.care`, `need_rest`) und im
  Kassenbuch zu `Ledger.care`. Ereignis `careHome` im Eintrittsmonat.
- Ab `all_in_care`: keine Miete (auch nicht mit festem Beginn), `after_sales` bricht ab (keine Käufe und Mieten «nach
  Verkauf», auch nach einem Notverkauf), kein reservierter Verkaufserlös für einen Folgekauf. Im Monat `care_sale`
  werden alle aktiven Liegenschaften am Ende der Monatsrechnung verkauft wie ein geplanter Verkauf (Grundstückgewinnsteuer,
  Hypothek abgelöst). Bei Paaren laufen Miete und Liegenschaft weiter, bis beide im Heim sind; ein Todesfall wird nicht
  abgebildet.
- **Steuern (vereinfachte Regel für Bund und alle Kantone):** Die Heimkosten des Steuerjahres (`YearDeductions.care`,
  nominal) sind Krankheits- und Behinderungskosten. Abzug = max(0, Heimkosten − 5 % × Nettoeinkommen), Nettoeinkommen
  = Einkommen minus die übrigen Abzüge (je Kanton und Bund, mindestens 0; `sim::care_deduction`, `CARE_SELF_SHARE`).
  Steuerbares Einkommen = max(0, Nettoeinkommen − Abzug). Beispiel: Nettoeinkommen 60 000, Heimkosten 108 000 → Abzug
  105 000, steuerbar 0. `TaxBasis` (und die Jahreswerte) führen `care`, `careCanton`, `careFederal`; ein Plan mit
  Pflegeheim schreibt die Basis immer.
- **Prüfung:** Eintritt fehlt (`care_home_entry_missing`), Alter ausserhalb 0..150 (`care_home_age_invalid`), Kosten
  negativ (`care_home_costs_invalid`) sind Fehler; `sell` mit «Immobilien nie verkaufen» ist eine Warnung
  (`care_home_never_sell`). `housing_missing_after_sale` (Warnung, Abschnitt Immobilien): Alle Liegenschaften im
  Besitz oder mit Kauf haben einen geplanten Verkauf innerhalb der Planung, und danach folgt weder eine Miete (mit
  «nach Verkauf» oder über den Verkaufsmonat hinaus) noch der Heimeintritt aller Personen (spätestens im Monat nach dem
  Verkauf). Ein Verkauf wegen des Pflegeheims setzt voraus, dass alle im Heim sind; nach ihm gibt es deshalb nie einen
  Hinweis. Notverkäufe kennt die Prüfung nicht.
- Ohne `careHome` rechnet alles wie bisher; `care` erscheint in Ergebnissen, Jahreswerten (`YearRow.care`,
  `YearFlows.care`) und Bericht (`years.columns` + `care`) nur, wenn es Heimkosten gibt (Golden-Dateien unverändert).

**Steuern:** Satz aus der Tabelle linear interpoliert × Steuerfuss, auf Rappen gerundet. Kapitalbezüge im selben
Kalenderjahr (PK, 3a) werden für den Satz zusammengerechnet: für den Haushalt (eine Person, Verheiratete) oder je
Person (unverheiratetes Paar, #150). Die Oberfläche zeigt Steuerbeträge als «geschätzt» und auf 100 Franken gerundet
(#143, nur Anzeige: `roundTax`/`fmtTax` und `taxRounded` für Ereignistexte in `util.js`); Rechenkern, Kommandozeile und
CSV-Export (Spalte `taxes_estimated`) bleiben genau. Die Zeile unter Jahreswerten und Vergleich (`taxLine` in
`editor-taxes.js`) nimmt Steuerjahr und Quelle aus der Steuerdatei (`year`, `source` ohne Verweise auf Issues). Im Modus
«Wohnort» warnt die Prüfung, wenn das Kalenderjahr grösser ist als das Steuerjahr der Daten + 1 (`tax_data_outdated`);
`validate::validate` liest das Jahr von der Uhr, `validate::validate_in(plan, year)` nimmt es als Argument (Tests).

**Tarife mit der Teuerung** (`taxes.indexed`, #66): Die Beträge der Tabellen für Einkommen, Vermögen und Kapitalbezug
(auch `taxes.couple`) wachsen mit dem Preisindex des Pfades seit Simulationsstart (`Run::infl_idx`, derselbe wie für
Lebenshaltung und Einkommen); die Sätze bleiben gleich. `tax::tax_indexed(table, x, multiplier, index)` nimmt den Satz
für `x / index` (Betrag in Preisen des Starts), Steuer = `x × Satz × Steuerfuss`, auf Rappen gerundet; bei Index ≤ 0
gilt die Tabelle ohne Anpassung. Massgebend ist der Index im Monat der Veranlagung (Dezember für Einkommen und
Vermögen, Monat des Bezugs für Kapitalbezüge, Januar bzw. Neuberechnung für die geschätzte Einkommenssteuer im Bedarf
der 3-Topf-Strategie). Fehlt das Feld, gilt nach #306 «ja» mit `indexedByDefault`, sonst «nein»; der Import alter
`config.json` schreibt nichts (also «nein»), `new.vplan` und «Neu» haben die Markierung (also «ja»). Die Grundstückgewinnsteuer bleibt unverändert.
Im Modus «Wohnort» wachsen ebenso die Beträge der Tarife (Satz für `x / index`) und der Abzüge (`base`, `min`, `max`
× Index; der Satz `rate` bleibt).

### Steuer nach Wohnort (#63)

Modell: `taxes.mode` ist `"own"` (Standard, wird nicht geschrieben) oder `"location"`; `taxes.location` =
`{ canton: "ZH", municipality: 261, church: "none" | "reformed" | "catholic" | "christCatholic" }`, `municipality` ist
die BFS-Nummer. #272: `api::blank_plan` setzt `mode: "location"` mit `location: { canton: "", church: "none" }` (ohne
Gemeinde), die Abzugszeilen «Vorschlag des Kantons» ab `start` und ab `retire` und `deductPillar3a: true`; fehlen Kanton
und Gemeinde, meldet die Prüfung die fehlende Gemeinde (`tax_municipality_missing` am Feld `municipality`, bei weiteren
Wohnorten `relocation_municipality_missing`), denn in der Oberfläche ergibt sich der Kanton aus der Gemeinde. Die
Vorschau liefert `PreviewOut.taxEstimates` (`digest::tax_estimates`): je `{kind, year, amount}` die Einkommens- und
Vermögenssteuer des Steuerjahres (Jahreswerte real, ohne Kapitalbezug und Grundstückgewinn), auf 100 gerundet, für das
erste volle Kalenderjahr (`first`) und das erste volle Kalenderjahr, dessen Januar nicht vor `Simulator::retire_at`
liegt (`retired`); `retired` fehlt, wenn die Pensionierung nicht nach dem Start liegt oder das Jahr dasselbe ist. Die
Steuerdatei `crates/engine/data/steuern-2026.json` erzeugt `tools/steuerdaten/build.py` aus den
Quelldateien nach den Gesetzen (`tools/steuerdaten/quellen/<Jahr>/`, #286–#292, #296) und den Steuerfüssen aus den
Veröffentlichungen der Kantone (#285; Nachweis der Herkunft `tools/steuerdaten/nachweis.py`,
[STEUERDATEN-HERKUNFT.md](STEUERDATEN-HERKUNFT.md)) (Aufbau und Ablauf für ein neues Steuerjahr:
`tools/steuerdaten/README.md`); `taxdata.rs` bettet sie
ein (`BUILTIN`).

- **Tarif und Abzüge getrennt:** Die Einkommenskurven `[steuerbares Einkommen, Satz]` sind der Tarif der einfachen
  Steuer (Steuerfuss 100 %, Verheiratete mit dem Splitting des Kantons); die Standardabzüge stehen als Regeln
  `{base, rate, min, max}` je Kanton und Bund, Zivilstand und Variante (`retired`: ohne, `working`: mit Beiträgen an
  die 2. und 3. Säule) und `earned` (Berufskostenpauschale). Abzug = `base × Index + rate × Bezug`, mindestens
  `min × Index`, höchstens `max × Index` (0 = ohne); Bezug ist das Einkommen, bei `earned` der Erwerb der Person
  (höchstens der Erwerb, ohne Erwerb 0). Abweichung von VivaPlan-Private: dort sind die Abzüge (Variante «ohne») in
  die Kurven eingerechnet; für Rentner ergibt sich dieselbe Steuer (Abweichung unter 1.5 %).
- **Zweitverdienerabzug** (`secondEarner`, nur Verheiratete, nur wenn beide Erwerbseinkommen haben): Regel wie oben,
  Bezug `lower` = das tiefere Erwerbseinkommen nach der Berufskostenpauschale (Bund, fast alle Kantone) oder `total` =
  Summe der Erwerbseinkommen (Bern); höchstens das tiefere Erwerbseinkommen nach der Berufskostenpauschale. Thurgau hat
  keinen. Bezug und Obergrenze folgen den Gesetzen von Bund und Kantonen (Quelldateien, #287–#291, #296).
- **Steuerbares Einkommen** je Kanton und Bund = Jahreseinkommen (Erwerb netto + PK-Rente + AHV) − Abzüge, nie
  negativ. Variante `working`, sobald im Kalenderjahr eine Person Erwerbseinkommen hat, sonst `retired`; die
  Berufskostenpauschale gilt je Person (`Run::year_earned`).
- **Steuer:** `TaxData::resolve(location, married)` fasst Kantonskurve × (Steuerfuss Kanton + Kirche) und
  Gemeindekurve (Schwyz, Wallis: eigene, sonst die des Kantons; Wallis gestreckt mit dem Faktor der Gemeinde aus
  `municipalIndex`, `taxdata::stretch`, #296) × Steuerfuss Gemeinde mit `combine` exakt auf den
  vereinigten Stützpunkten zusammen; Einkommenssteuer = diese Tabelle auf das steuerbare Einkommen Kanton + Bundeskurve
  auf das steuerbare Einkommen Bund (`Resolved::income_tax`), abzüglich der Ermässigungen in `Resolved::rebates`
  (#297, Wallis, nur Verheiratete: je für Kanton und Gemeinde `TaxRebate::amount` auf die Steuer nach dem
  Steuerfuss ohne Kirche, Mindest- und Höchstbetrag mit dem Preisindex; #356, Waadt, mit `everyone` für alle
  Haushalte: 5 % der Kantonssteuer 2026, nicht auf die Gemeindesteuer; Vermögen und Kapitalbezüge ohne Ermässigung). Vermögenssteuer = Vermögenskurve (Sozialabzüge
  eingerechnet, Satz auf das Vermögen vor Abzügen) × (Kanton + Gemeinde + Kirche), ohne Bund. Verheiratet heisst wie
  bei `taxes.couple`: `household.married` und entweder eine zweite Person oder die Markierung
  `household.marriedNoted` (#250: dann auch eine Person allein; ältere Planungen mit einer Person übernimmt
  `upgrade` als unverheiratet); unverheiratete Paare rechnen mit den Kurven und Abzügen für Alleinstehende auf dem
  Haushaltseinkommen. Die Plafonierung der AHV braucht immer zwei Personen.
- **Abzüge vom Einkommen (#131):** `taxes.deductions` = zeitabhängige Zeilen `{ from, kind: "canton" | "own", amount,
  rate }` (`CDeduction`, sortiert wie eine Kurve), `taxes.deductPillar3a` (Standard nein). Fehlt `deductions`, gilt
  wie vor #131 im Modus «Wohnort» der Vorschlag über die ganze Zeit, mit eigenen Tabellen nichts. `Run::year_ded`
  (`YearDeductions`) sammelt je Monat: Monate mit Vorschlag (nur im Modus «Wohnort»), eigener Betrag und `rate` ×
  Monatseinkommen, Einzahlungen in die Säule 3a je Person (Beitrag und indirekte Amortisation). Im Dezember
  (`Simulator::income_tax`): Anteil = Vorschlagsmonate / Monate des Jahres; Vorschlag = Anteil × `Resolved::proposal`
  (Kanton, Bund); eigener Wert = Summe der Beträge / Monate × Index + Summe `rate` × Einkommen; Säule 3a = Σ je Person
  min(Einzahlung, `pillar3a_cap`) (einzige Stelle der Begrenzung: `limits.pillar3aMax` × Index; #152 je Person, siehe
  unten). Steuerbar Kanton/Bund = Einkommen − (Vorschlag + eigener Wert + 3a), nie negativ; mit eigenen Tabellen
  ohne Abzüge exakt das Einkommen (Golden-Dateien unverändert). Die Schätzung des Netto-Bedarfs (3-Topf, `plan_basis`)
  rechnet mit denselben Zeilen (Anteil am Einkommen mit der 13. AHV-Rente) und den geplanten 3a-Beiträgen, auf 12
  Monate hochgerechnet. `MonthRecord.tax_basis`
  (`TaxBasis`: Einkommen, Vorschlag Kanton/Bund mit Anteil und Bestandteilen je Art, eigener Wert, 3a, steuerbar
  Kanton/Bund) nur im Dezember und nur bei Planungen mit Abzügen (Modus «Wohnort», `deductions` oder
  `deductPillar3a`). Prüfung: Betrag ≥ 0, `rate` 0 bis 1 (Fehler am Feld), Zeitpunkt auflösbar; Zeilen «canton» mit
  eigenen Tabellen ungeprüft und ohne Wirkung.
- **Zusätzliche und einmalige Abzüge (#230):** Zeilen «canton» haben `extra` (Betrag pro Jahr in Preisen des Starts,
  nur gespeichert, wenn ≠ 0; `amount` wird dort nicht umgedeutet, alte Planungen können Werte enthalten).
  `YearDeductions.extra` summiert `extra` über die Vorschlagsmonate (nur Modus «Wohnort»); im Dezember zusätzlich =
  Summe / Monate × Index. `taxes.oneOffDeductions` = Liste `{ year, label, amount }` (nominal, mehrere im selben Jahr
  addiert); `Run` setzt `year_ded.one_off` erst bei der Veranlagung im Dezember, die Schätzung des Netto-Bedarfs
  (`plan_basis`) rechnet deshalb nur mit den laufenden Abzügen. Steuerbar = Einkommen − (Vorschlag + zusätzlich +
  eigener Wert + einmalig + 3a), nie negativ, in beiden Modi. `TaxBasis` hat `extra` und `oneOff`; einmalige Abzüge
  allein schalten die Aufzeichnung ein. Prüfung: `extra` ≥ 0, einmaliger Betrag ≥ 0 und Steuerjahr zwischen dem Jahr
  des Starts und dem Jahr des Endes (Fehler am Feld).
- **Abzüge vom Vermögen (#231):** `taxes.wealthDeductions` = Liste `{ from, amount }` (Betrag in Preisen des Starts,
  × Index bei «Tarife mit der Teuerung»), `taxes.oneOffWealthDeductions` = Liste `{ year, label, amount }` wie
  `oneOffDeductions` (nominal, mehrere im selben Jahr addiert); beide nur gespeichert, wenn nicht leer.
  `Simulator::taxable_wealth` rechnet im Dezember: Vermögen (mit `tax_equity`, #229) − Zeile, die im Dezember gilt, −
  einmalige Abzüge des Jahres, nie negativ; ohne beide Listen genau das Vermögen wie bisher. Im Modus «Wohnort» geht der
  Rest in die Vermögenskurve des Wohnorts (die Sozialabzüge des Kantons stecken darin, #63), mit eigenen Tabellen in die
  Tabelle. `TaxBasis.wealth` = `WealthBasis { wealth, ongoing, oneOff, taxable }`, nur mit Abzügen vom Vermögen; diese
  schalten die Aufzeichnung ein. Prüfung: Zeitpunkt auflösbar, Beträge ≥ 0, Steuerjahr zwischen Start und Ende (Fehler am
  Feld).
- **Abzüge aus der Steuerrechnung (#274):** Befehl `tax_bill` (`taxbill::tax_bill(plan, bill)`, Tauri und
  Entwicklungsserver, Vertrag in `crates/app/ipc-commands.json`) mit `bill = { year, totalIncome, taxableIncome,
  taxableWealth, totalTax? }`; Antwort `{ issues, error, result }`. `issues`: Fehler am Feld des Dialogs (`field` =
  Name im Dialog): fehlender Wert (`tax_bill_missing`, `totalTax` freiwillig), Betrag < 0 (`tax_bill_negative`),
  Steuerjahr nach dem Jahr des Starts (`tax_bill_year_after_start`). `error`: nicht im Modus «Wohnort»
  (`tax_bill_mode`) oder Planung nicht rechenbar. Rechnung: ein Lauf der Planung mit festen Renditen und dem Vorschlag
  des Kantons über die ganze Zeit; Vorschlag = Summe `TaxBasis.parts_canton` des Dezembers ÷ Preisindex (bei «Tarife mit
  der Teuerung»), also Preise des Starts. Abzug = `totalIncome − taxableIncome`, eigener Wert = Abzug − Säule 3a der
  Planung im Jahr mit Erwerb (`TaxBasis.pillar3a`, separat abgezogen), Rest = eigener Wert − Vorschlag mit Erwerb, alle
  nie negativ (`taxbill::amounts`). Vorschlag mit Erwerb: erstes volles Jahr mit Erwerbseinkommen im Haushalt (sonst
  das erste Jahr); ohne Erwerb (nur Anzeige): erstes volles Jahr ab `retire_at` ohne Erwerb.
  Zeilen: `{ from: "start", kind: "own", amount: eigener Wert, taxBill }` und, wenn `retire_at` nach dem Start liegt,
  `{ from, kind: "canton", extra: Rest, taxBill }` mit `from` = Meilenstein «Bezug Pensionskasse» der Person mit dem
  letzten Bezug (`Simulator::last_retiree`, `retire`/`retire2`), sonst deren Monat. Vermögen: erstes `WealthTaxYear`
  (31.12. des Startjahres), `taxable` − Sozialabzüge (`Resolved::wealth_allowance`: Vermögen ohne Steuer aus der
  Vermögenskurve, von der ersten Stützstelle mit Satz mit dem Grenzsatz bis zur nächsten zurückgerechnet, zwischen der
  letzten Stützstelle ohne Satz und dieser); Differenz = Steuerrechnung − Planung; ab 1 000 Franken Vorschlag
  `taxValueRate` (Liegenschaften: (Σ Steuerwert + Differenz) ÷ Σ Marktwert, 0 bis 1, auf Prozent gerundet) oder
  `wealthDeduction` (ohne Liegenschaften, nur wenn tiefer: laufende Zeile + Differenz, auf 100 gerundet). Kontrolle
  (nur mit `totalTax` > 0): `income_tax_on(taxableIncome, taxableIncome, 1)` + `wealth_tax(taxableWealth +
  Sozialabzüge, 1)` des Wohnorts am 31.12. des Startjahres, Abweichung = Schätzung ÷ Total − 1, Hinweis ab 15 %
  (`DEVIATION_HINT`). `IncomeDeduction.taxBill` (Steuerjahr, nur gespeichert, wenn gesetzt) geht über `CDeduction` und
  `YearDeductions` in `TaxBasis.taxBill` und `YearTaxBasis.taxBill` (Tooltip der Abzüge); die Oberfläche entfernt
  es, wenn eine Zeile von Hand geändert wird.
- **Abzüge im Einzelnen unter «Experte» (#275):** nur Darstellung (`editor-deductions-realestate-scenarios.js`, `R.taxes`), Rechnung und Dateiformat
  unverändert. `<details id="tax-expert">` enthält `#tax-deductions`, `#tax-wealth-deductions`, `#tax-indexed` und mit
  eigenen Tabellen deren Karten; offen, wenn `expertValues(state)` gilt (eigene Tabellen, Zeile `kind ≠ canton`,
  `extra ≠ 0` oder `taxBill`, Abzug vom Vermögen ≠ 0, einmalige Abzüge vom Vermögen, `indexed: false`) oder ein Fehler
  darin steht; der Zustand des Aufklappens (`taxOpen.expert`) gilt nur bis zum Öffnen einer anderen Planung.
  `#tax-oneoff` (einmalige Abzüge vom Einkommen) steht ausserhalb, `#tax-p3a` unter den Annahmen. Aktion `pk-buyin`
  (Link `#pk-buyin<n>` der PK-Karte): `taxes.oneOffDeductions` += `{ year: Startjahr + 1, label: «PK-Einkauf» [Name],
  amount: 0 }`, dann Abschnitt Steuern mit Fokus auf dem Steuerjahr.
- **Steuerbarer Ertrag des Vermögens (#149):** `taxes.investmentYield` = `{ stocks, bonds }` (Satz pro Jahr, Anteil 0
  bis 1; nur gespeichert, wenn ein Satz ≠ 0; fehlt er, 0 % – bestehende Planungen und die Golden-Dateien rechnen
  unverändert). Neue Planungen (`api::blank_plan`) haben 2 % / 1 % (Dividendenrendite eines globalen Aktienindex,
  Rendite des Swiss Bond Index); das Beispiel bleibt bei 0 %, weil es der eingefrorenen Altformat-Datei gleichen muss
  (#44). Kein Satz für Cash: Cash und reservierter Verkaufserlös haben keinen Zins. `Run::year_yield` sammelt jeden
  Monat vor der Rendite (nur wenn diese angewendet wird) (Aktien × Satz + Obligationen × Satz) / 12; bei einem ganzen
  Jahr ist das der Durchschnitt des Bestands × Satz, Start- und Endjahr gelten anteilig. Im Dezember kommt er zum
  Einkommen für `Simulator::income_tax`, in beiden Modi vor den Abzügen und damit auch ins Nettoeinkommen des
  Selbstbehalts der Heimkosten (#271); die Variante der Abzüge (`working`/`retired`) und die Berufskostenpauschale
  hängen weiter nur vom Erwerb ab, `rate` der Abzugszeilen nur vom Monatseinkommen ohne Ertrag. Der Ertrag fliesst
  nirgends dem Vermögen zu (Teil der Rendite) und wächst nicht mit dem Index (#66). `MonthRecord.assessed_yield`
  (nur im Dezember, ohne Ertrag nicht geschrieben), `YearRow.tax_yield` (Spalte «Steuerbarer Ertrag» der
  Steuer-Spaltengruppe, nur mit Ertrag), Bericht der Kommandozeile: Spalte `taxableYield`. `TaxBasis.income` enthält
  den Ertrag. Netto-Bedarf (`plan_basis`): `NeedBasis.investment_yield` = aktuelle Bestände × Sätze, nur in der
  Einkommenssteuer, nicht in den Einnahmen. Prüfung: Satz 0 bis 1, sonst Fehler am Feld
  `taxes.investmentYield.stocks|bonds` (`investment_yield_stocks_range`, `investment_yield_bonds_range`).
- **Steuerbares Einkommen in den Jahreswerten (#281):** `MonthRecord.assessed_taxable` = `TaxBasis.taxable_canton` der
  Veranlagung im Dezember (#430: oder im letzten Monat eines Teiljahres), immer (auch ohne `tax_basis`), 0 nicht
  geschrieben. `YearRow.taxable_income` = Summe der
  Monate des Jahres (nominal oder real wie die übrigen Beträge), immer geschrieben, 0 ohne Veranlagung; Ergebnisse vor
  #281 ohne `assessedTaxable` nehmen `basis.taxable_canton`, sonst 0. Der Bund steht in `basis.taxable_federal`
  (Tooltip der Zelle). Oberfläche: Spalte «Steuerbares Einkommen» (`th.txb`) direkt vor den Steuern in der
  Steuer-Spaltengruppe; die Zerlegung (#131) zeigt nur noch Einkommen und Abzüge. Bericht der Kommandozeile: Spalte
  `taxableIncome` vor `taxes`; `result_get` yearly: Feld `taxableIncome`.
- **Zusammenstellung des steuerbaren Vermögens (#249):** Mit `record` legt der Lauf im Dezember je Steuerjahr ein
  `WealthTaxYear { year, liquid, properties: [PropertyTax { index, name, worth, taxValue, hasTaxValue,
  defaultTaxValue, mortgage }], ongoing, oneOff, taxable }` ab (`liquid` = bar + Obligationen + Aktien; `taxValue`
  ohne Steuerwert = Vorgabe (`defaultTaxValue`, #273, zählt als `hasTaxValue`) oder Marktwert;
  `taxable` = derselbe Wert wie für die Vermögenssteuer, nie negativ, auch ohne Abzüge vom Vermögen (#379)). Es steht in `SimResult.wealth_tax` (`serde(skip)`, nicht in
  den gespeicherten Ergebnissen und Golden-Dateien) und geht wie `pillar3a` über `PreviewOut.wealthTax` an die
  Oberfläche (Hinweis und Details der Karte «Abzüge vom Vermögen»).
- **Säule 3a in Tranchen (#300):** `pillar3a[j].tranches = { enabled, fromAge, count }` (fehlt: aus, nicht
  gespeichert; `fromAge` fehlt: 60, `count` fehlt: 5; ausgeschaltet bleiben die Werte stehen). Eingeschaltet
  (`Pillar3aAccount::tranches_on`) ersetzt die Simulation den Auszahlungsplan (`CAccount.payouts` leer) durch die Monate
  `Geburt + (fromAge + n) × 12`, n = 0 … count − 1 (`CAccount.tranches`). In einem Tranchenmonat bis und mit AHV-Bezug:
  nach Zins und Einzahlung Tranche = Guthaben / (count − n), die letzte ist das ganze Guthaben; Auszahlung über
  `pay_out_3a` mit der Verwendung des Kontos (`use`), Kapitalbezugssteuer wie jede 3a-Auszahlung, Ereignistext
  `payout_tranche` («Tranche n von count»). Tranchen vor dem Simulationsstart sind vorbei, die verbleibenden teilen durch
  ihre eigene Restzahl. Prüfung (`validate/pillar3a.rs`): `fromAge` 60–65 und `count` 1–6 (Fehler am Feld), erste Tranche nicht
  vor AHV-Bezug − 60 Monate (`pillar3a_payout_too_early`), letzte nicht nach dem AHV-Bezug
  (`pillar3a_tranches_after_ahv` mit Alter und Monat, am Feld `count`); die Zeilen des gesperrten Auszahlungsplans
  werden nicht geprüft (ausser Vorbezügen, #301). Oberfläche: Schalter in der Karte Säule 3a, beim Einschalten Vorschlag ab
  `max(60, ⌈(AHV − 60 Monate − Geburt) / 12⌉)` bis zum vollen Alter im AHV-Bezug (höchstens 6); Auszahlungsplan als
  `fieldset.locked-area` gesperrt.
- **Vorbezug für Wohneigentum (#301):** `PayoutUse::Home` (`use: "home"`) neben `repay` und `wealth`;
  `PayoutUse::allows_early` = `home` oder `repay` (BVV 3 Art. 3 Abs. 3). Simulation: `home` wie `wealth` (ins freie
  Vermögen über `pay_out_3a`, Kapitalbezugssteuer wie jede 3a-Auszahlung, Einzahlungen laufen weiter). Mit Tranchen
  bleiben im `CAccount.payouts` die Zeilen mit `allows_early` vor AHV-Bezug − 60 Monate (Vorbezüge), alle anderen
  fallen weg. Prüfung (`validate/pillar3a.rs`): Eine Zeile vor AHV-Bezug − 60 Monate ist nur ohne `allows_early` ein Fehler
  (`pillar3a_payout_too_early`). Vorbezug = `allows_early` und vor dieser Grenze; ein Vorbezug oder jede Zeile mit `home`
  braucht im Auszahlungsmonat eine Immobilie im Besitz bzw. gekauft bis und mit diesem Monat, nicht verkauft bis und
  mit diesem Monat (`owns_home_in`; ein Kauf «nach Verkauf» gilt als erfüllt), sonst `pillar3a_early_without_home` am
  Zeitpunkt der Zeile. Zwei Vorbezüge (sortiert) brauchen mindestens `EARLY_WITHDRAWAL_GAP_MONTHS` = 60 Monate Abstand
  (BVV 3 Art. 3 Abs. 4), sonst `pillar3a_early_too_close` mit beiden Monaten am späteren. Mit Tranchen werden nur die
  Vorbezüge geprüft. `use: "home"` beim Konto (Rest, Tranchen) ist ein Fehler (`pillar3a_home_not_for_rest`).
  Mindestbetrag 20 000 und Grenze ab Alter 50 der WEFV gelten für die Säule 3a nicht (BVV 3 Art. 3 Abs. 5 verweist nur
  auf WEFV Art. 2–4). Oberfläche: Option «Wohneigentum (Vorbezug)» nur in den Zeilen des Auszahlungsplans.
- **Grosse Säule 3a (#152):** `household.persons[i].noPensionFund` (Standard nein, nur gespeichert, wenn gesetzt) =
  erwerbstätig ohne Pensionskasse. Für diese Person ist `pillar3a_cap` = min(20 % (`LARGE_PILLAR3A_SHARE`) × ihr
  Erwerbseinkommen des Kalenderjahres, `limits.pillar3aMaxLarge` × Index); Index = Teuerung, wenn der 3a-Höchstbetrag
  mit der Teuerung wächst (#306, `taxes.pillar3aMaxIndexed`; ohne Markierung wie «Tarife mit der Teuerung», #66), sonst 1. Das Erwerbseinkommen je Person (`Run::year_earned`) wird dafür immer gesammelt, auch mit
  eigenen Tabellen. Alle anderen Personen: `limits.pillar3aMax` × Index wie bisher.
  `limits.pillar3aMaxLarge` Standard 36 288 (BSV, FAQ «Welche Beiträge kann ich in die Säule 3a einzahlen?», Stand
  2025/26; Fachmitteilung admin.ch vom 5.10.2026 «Höchstabzüge Säule 3a im Steuerjahr 2027»: bis Ende 2026 36 288).
  Einzahlungsgrenze der Planung (`validate/pillar3a.rs`, dieselbe Regel): Einzahlung 0 bis `pillar3a_max_of` (grosse oder
  kleine Säule 3a, Fehler am Feld); Einzahlung + indirekte Amortisation über diesem Betrag: Warnung
  `pillar3a_over_max`; sonst ohne Pensionskasse Warnung `pillar3a_over_income` für den ersten Monat vom Start bis vor
  dem AHV-Bezug, in dem 20 % × 12 × Monatseinkommen darunter liegt. Ohne das Feld rechnen bestehende
  Planungen unverändert (Golden-Dateien unverändert).
- **Einzahlungen enden mit dem Erwerbseinkommen (#478):** Einzahlung setzt Erwerbseinkommen voraus.
  `model::pillar3a_contribution_end(from, end, earning)` liefert den ersten Monat ohne Erwerbseinkommen nach einem Monat
  mit Erwerbseinkommen (Einkommenskurve der Person, bei «endet mit der Pensionierung» bis vor dem Meilenstein); der letzte
  Monat mit Einkommen ist die letzte Einzahlung, der Monat des Endes bekommt keine (ganze Monate, keine Teilbeträge).
  Der erste Unterbruch beendet die Einzahlungen; eine spätere Wiederaufnahme zählt nicht. Ohne Erwerbseinkommen im ganzen
  Zeitraum bleiben die Einzahlungen wie bisher (nichts zum Vergleichen). `CAccount::contribution_end` wirkt in
  `Simulator::pillar3a_contribution_of` (Bedarf, Steuerabzug) und in `p3a_contribution` (Konto), je Person. Das Ende
  der Säule 3a und die indirekte Amortisation bleiben unverändert. Die Prüfung meldet die Kürzung als Warnung
  `pillar3a_contribution_ends` (Monat und Ende der Säule 3a); gleicher Rechenkern in CLI und KI-Server.
- **Ohne Pensionskasse rechnet die Pensionskasse mit 0 (#253):** Ist `noPensionFund` gesetzt, setzt `Simulator::new`
  (`person_cfg`) für diese Person Guthaben, Beiträge (Kurve 0), Kapitalbezugsanteil und Umwandlungssatz auf 0: kein
  Guthaben, keine Beiträge, keine Rente, kein Kapitalbezug und keine Kapitalbezugssteuer. Der Bezugszeitpunkt bleibt
  (Meilenstein «Bezug Pensionskasse», Beginn der Pensionierung). Die Werte unter `pension.pk` bzw. `partner.pk` bleiben
  unverändert in der Datei und werden weiter geprüft; die Warnung `pillar3a_large_with_pk` (#152) gibt es nicht mehr.
  Oberfläche: Schalter zuoberst in der Karte «Pensionskasse» (`PensionCards`), die Felder darunter stehen in einem
  `fieldset.locked-area` (`#pkBody0`/`#pkBody1`), das bei gesetztem Schalter `disabled` ist (wie #196).
- **Kapitalbezüge (#64):** je Kanton `capital` (Satz der einfachen Steuer auf den ganzen Bezug, Steuerfuss 100 %,
  Alleinstehende und Verheiratete), wo nötig `capitalMunicipal` (eigene Regel der Gemeindesteuer: Schwyz, Wallis,
  Genf; Freiburg wegen `cantonMultiplier`), `capitalRule` (Text) und `capitalApprox` (Näherung: Wallis); dazu
  `federalCapital` (ein Fünftel des Bundestarifs, ohne Abzüge). `resolve` liefert `capital` = Kantonskurve × (Steuerfuss
  Kanton + Kirche) + Gemeindekurve × Steuerfuss Gemeinde + Bundeskurve, mit den Steuerfüssen der Einkommenssteuer.
  `Run::capital_tax` nimmt im Modus «Wohnort» diese Tabelle mit Steuerfuss 1 statt `taxes.capital` × `taxes.multiplier`;
  Bezüge eines Kalenderjahres zusammen, bei Verheirateten für den Haushalt (Kurve für Verheiratete), bei unverheirateten
  Paaren je Person (Kurve für Alleinstehende, #150). «Tarife mit der Teuerung» gilt (Satz für `x / index`). Herkunft
  der Regeln: `tools/steuerdaten/kapitalregeln.json` und README dort. `tax_locations` liefert je Kanton `capitalRule`
  und `capitalApprox`; die Oberfläche zeigt die Regel aus den Texten `capitalRule.<Kanton>` (deutsch = `capitalRule`
  der Steuerdatei, e2e prüft das).
- **Grundstückgewinnsteuer (#65):** je Kanton `propertyGain` (Regelsatz im Format von `PropertyGainTax`),
  `propertyGainRule` (Text), `propertyGainApprox` (Näherung: BS, BL, SG, VD, VS) und `gainMultiplier` (Median von
  Steuerfuss Kanton + Gemeinde der Einkommenssteuer über die Gemeinden des Kantons); dazu `propertyGainSource`.
  `TaxData::property_gain(location, canton)` liefert Regelsatz und Steuerfuss für eine Immobilie im Kanton `canton`
  (fehlt oder leer: Wohnkanton): im Wohnkanton den Steuerfuss der Wohngemeinde, sonst `gainMultiplier`. Der Simulator
  legt beim Aufbau je Immobilie die Regeln fest (`GainRule`): im Modus «Wohnort» ohne `taxes.propertyGainOwn` die des
  Kantons, Besitzdauer in Monaten; sonst `taxes.propertyGain` mit `taxes.multiplier`, Besitzdauer in vollen Jahren wie
  bisher. Mietobjekte brauchen keine Regel. Herkunft der Regeln: `tools/steuerdaten/grundstueckgewinn.py` und README
  dort; `tax_locations` liefert `propertyGainRule` und `propertyGainApprox`, die Oberfläche zeigt die Texte
  `propertyGainRule.<Kanton>` und `propertyGainApprox.<Kanton>` (deutsch = Steuerdatei, e2e prüft das).
- **Wohnort zeitabhängig (#151):** `taxes.location` ist die erste Zeile (ab Start, Form von #63 unverändert),
  `taxes.relocations` = weitere Zeilen `{ from, canton, municipality, church }` (`model::Relocation`, Feld fehlt bei
  einem einzigen Wohnort und wird dann nicht geschrieben). `Simulator::locations` (`CLocation { from, place, resolved }`)
  hält je Zeile den aufgelösten Wohnort, stabil nach Monat sortiert (gleicher Monat: die spätere Zeile gilt; Zeitpunkt
  «nie» oder dynamisch: ohne Wirkung); `location_at(m)` liefert die Zeile im Monat `m`. Stichtage nach dem
  Steuerharmonisierungsgesetz (StHG, SR 642.14, Stand 1. Januar 2025, auf fedlex.admin.ch geprüft am 23.11.2026):
  - Einkommen und Vermögen: `location_of_year(m)` = Wohnort im Dezember des Steuerjahres, für das ganze Jahr
    (`income_tax`, `wealth_tax`, auch die Schätzung des Netto-Bedarfs). Art. 4b Abs. 1 Satz 1: bei Wechsel des
    Wohnsitzes innerhalb der Schweiz besteht die Steuerpflicht für die laufende Steuerperiode im Kanton, in dem die
    Person am Ende der Periode Wohnsitz hat; Art. 17 Abs. 1: das Vermögen bemisst sich nach dem Stand am Ende der
    Steuerperiode. Der Wechsel der Gemeinde im selben Kanton folgt derselben Regel (kantonales Recht, Vereinfachung).
  - Kapitalleistungen aus Vorsorge (Art. 11 Abs. 3): `capital_tax` mit dem Wohnort im Monat des Bezugs, Art. 4b Abs. 1
    Satz 2 (Kanton des Wohnsitzes im Zeitpunkt der Fälligkeit). Bezüge eines Kalenderjahres werden weiter
    zusammengerechnet, auch über einen Wechsel hinweg (Vereinfachung: der Zuschlag rechnet mit der Tabelle des neuen
    Orts).
  - Grundstückgewinnsteuer (#65): `gain_rules` je Immobilie und Wohnort (`GainRule` je Zeile von `locations`, mit
    eigenen Regeln ein Eintrag); beim Verkauf gilt der Eintrag des Wohnorts im Monat des Verkaufs: ohne `canton` der
    Wohnkanton, im Wohnkanton der Steuerfuss der Wohngemeinde, sonst der Median.
  - Abzüge «Vorschlag des Kantons» (#131) mit dem `Resolved` des Steuerjahres; ein eigener Wert bleibt.
  - Ergebnis: `TaxBasis.residence` (Wohnort am 31. Dezember) nur, wenn die Planung mehr als einen Wohnort hat (sonst
    nicht geschrieben); die Jahreswerte zeigen ihn mit den Steuerspalten, die Parameter je Zeile «Wohnort ab …».
  - Prüfung je Zeile am Feld `taxes.relocations.N.*` (`relocation_canton_missing`, `relocation_canton_unknown`,
    `relocation_municipality_missing`, `relocation_municipality_not_in_canton`, Zeilennummer wie in der Oberfläche:
    `taxes.location` ist Zeile 1) und `relocation_before_previous` am Feld `from`, wenn eine Zeile vor der vorherigen
    (oder vor dem Start) beginnt. Mit eigenen Tabellen werden die Zeilen weder geprüft noch angewendet.
  - Nicht enthalten: Wegzug ins Ausland, Umzugskosten, Steuerpflicht für einen Teil des Jahres (pro rata).
  - Tests: `crates/engine/tests/relocation.rs` (`issue_151_…`), e2e `ui-steuern.spec.js` («(#151)»).
- Die eigenen Tabellen für Einkommen, Vermögen und Kapitalbezug (auch `taxes.couple`) und die nicht geltenden eigenen
  Regeln der Grundstückgewinnsteuer bleiben in der Datei, die Prüfung übergeht sie.
- **Prüfung:** Kanton fehlt oder unbekannt (`taxes.location.canton`), Gemeinde fehlt oder liegt nicht im Kanton
  (`taxes.location.municipality`): Fehler im Abschnitt Steuern; `Simulator::new` lehnt die Planung ebenso ab.
- **Befehl `tax_locations`** (App und Entwicklungsserver): Steuerjahr, Quelle, Hinweis, Abzugsregeln von Bund und
  Kantonen und je Kanton die Gemeinden mit den Steuerfüssen für Einkommen und Vermögen. Die Oberfläche lädt ihn beim
  Start, damit Übersicht und Reiter «Parameter» den Gemeindenamen ohne geöffneten Abschnitt Steuern kennen.
- Tests: `crates/engine/tests/tax_location.rs` (`issue_63_ak…`, Referenzfälle ESTV 2026; `issue_287_ak6_…`
  Zürcher Steuerrechner),
  `crates/engine/tests/tax_capital_location.rs` (`issue_64_…`, 48 Referenzfälle Kapitalbezug; `issue_288_ak4_…`
  Zuger Steuerrechner),
  `tools/steuerdaten/test_build.py`, e2e `ui-steuern.spec.js`.

## Import alter Konfigurationen

`import-legacy` übernimmt eine `config.json` des früheren Programms als Ausgangspunkt. Das frühere Programm gilt
nicht als Referenz; die Rechenregeln sind in diesem Dokument beschrieben und mit eigenen Referenzfällen getestet.
Immobilien werden nur näherungsweise übernommen (Hypotheken zu gleichen Konditionen verlängert, Amortisation pro
Quartal); der Import meldet das. Mehrere Kapitalbezüge (`LumpsumRatio`) werden zu einem Bezug zusammengefasst.

## Zweite Person, weitere Entnahmestrategien, Pakete

- **Double Income:** `household.persons` mit zwei Personen und `partner` (`income`, `pk`, `ahv`, wie bei der
  Hauptperson). Pensionskasse und AHV laufen pro Person; Steuern, Vermögen und Ausgaben gelten für den Haushalt.
  Als pensioniert gilt der Haushalt (Entnahmestrategien), sobald alle Personen mit Bezugsdatum pensioniert sind.
  Ehepaar-Regeln (`household.married`): beide AHV-Renten zusammen höchstens `ahvCoupleCap` (Standard 3 780 pro
  Monat = 150 % der Maximalrente 2025); die Grenze steigt jeden Januar einmal mit der Teuerung, sobald mindestens
  eine Rente mit Teuerungsanpassung läuft (#145). Optional eigene Steuertabellen `taxes.couple`. Hinterlassenenrenten
  und Todesfälle werden nicht berechnet.
- **Fixe Entnahmerate** (`"strategy": "fixed_rate"`, `"fixedRate": {"rate"}`) und **Guardrails** (`"guardrails":
  {"initialRate", "upper", "lower", "adjust"}`, nach Guyton-Klinger): ab Pensionierung bestimmt die Strategie die
  Lebenshaltung. Entnahme = Lebenshaltung + Wohnkosten − Einkommen und Renten (vor Steuern). Fixe Rate: im Januar
  `rate` × liquides Vermögen. Guardrails: Startentnahme bei Pensionierung, danach im Januar mit der Teuerung
  seit der letzten Festlegung (das erste Mal seit dem Monat der Pensionierung, #361; ebenso Endowment)
  (nicht nach einem Aktien-Verlustjahr, solange die Rate über der Startrate liegt); Rate über Startrate × (1 +
  `upper`) ⇒ Kürzung um `adjust`, unter Startrate × (1 − `lower`) ⇒ Erhöhung. `withdrawal.floor` / `ceiling`
  begrenzen die Lebenshaltung (Anteil der geplanten Ausgaben, 0 = keine Grenze). Variation `withdrawal.rate`.
- **VPW** (`"strategy": "vpw"`, `"vpw": {"horizonAge", "realReturn"}`) und **Endowment** (`"endowment": {"rate",
  "smoothing"}`): wie fixe Rate bestimmt die Strategie die Lebenshaltung. VPW entnimmt im Januar den Anteil des
  liquiden Vermögens, der es bis `horizonAge` (Alter der Hauptperson) mit der Realrendite gleichmässig aufbraucht
  (Annuitätenfaktor). Endowment (Yale/Tobin): Entnahme = (1 − `smoothing`) × Vorjahr mit Teuerung + `smoothing` ×
  `rate` × Vermögen. Beide kennen `floor` / `ceiling`.
- **Eigene Regel** (#323, `"strategy": "custom"`, `"custom": {"params", "budget", "memory"}`): die jährliche
  Lebenshaltung (Budget, nominal pro Jahr) als Ausdrucksbaum. Knoten: Zahl, Variable (Name als Zeichenkette),
  Parameter (`"$name"`, aus `params`) oder Objekt mit genau einem Operator und der Liste der Argumente, z. B.
  `{"mul": ["$rate", "liquid"]}`. Operatoren in `crates/engine/src/expr.rs` (`Op`): add, sub, mul, div, pow, min, max,
  clamp, neg, abs, gt, ge, lt, le, and, or, not, if (Wahrheit = ≠ 0, Vergleiche liefern 1/0, NaN geht durch, `if`
  rechnet nur den gewählten Zweig). Der Baum wird in `sim::compile` einmal übersetzt (Parameter als Zahlen eingesetzt)
  und beim Start der Entnahme und jeden Januar ausgewertet (`sim/withdrawal.rs`: `start_custom`, `custom_step`,
  `custom_vars`). Variablen in `crates/engine/src/custom.rs` (`VARS`, Reihenfolge = Index): die sechs Zustandsgrössen
  von #218 (`age`, `liquidReal`, `withdrawalRate`, `fundedRatio`, `stockReturn12m`, `drawdown`; nur berechnet, wenn der
  Baum sie liest) sowie `liquid`, `planned` (geplante Lebenshaltung im Jahr), `prevBudget`, `initialBudget`,
  `initialRate`, `inflation` (seit der letzten Festlegung), `yearsLeft`, `yearsSinceStart`, `memory`. `memory`
  übernimmt jedes Mal den Wert des Baums `memory` (ohne Baum bleibt er). Negatives Budget zählt als 0; ein nicht
  endliches Ergebnis behält das Vorjahr und meldet `event_custom_not_finite`. Grenzen: Tiefe 32, 500 Knoten über
  beide Bäume, 20 Parameter (`expr::MAX_*`). `validate/withdrawal.rs` meldet Fehler mit dem Pfad des Knotens
  (`withdrawal.custom.budget.max[1].mul[0]`), dem Grund und den gültigen Werten, bei Tippfehlern den ähnlichsten Namen
  (`expr::similar`). Schema: Definitionen `WithdrawalExpr` und `WithdrawalVariable` (`custom::schema`). `floor` /
  `ceiling` gelten wie bei den anderen Strategien; die Optimierung kennt die Strategie nicht (`OptStrategy::Custom`
  nur für `evaluate`). Vorlagen der vier Strategien als Bäume: `crates/engine/assets/rules/`. `expr` ist
  allgemein gehalten (Variablen und Parameter über `Scope`), damit #324 es wiederverwenden kann.
- **Optimieren:** In der App unter «Optimierung» (Ergebnis lässt sich mit einem Klick in die Planung übernehmen; die Einstellungen werden in der Planung unter `optimization` gespeichert und gelten auch für `optimize`, Optionen überschreiben sie), im Terminal mit `optimize <planung>`: sucht für jede Strategie die Parameter, die den Konsum (Median und P10,
  real) maximieren, solange die Ruinwahrscheinlichkeit unter der Grenze bleibt, und prüft sie auf unabhängigen Pfaden.
  Vergleich ohne Suche (#197): `Request.compare` (Knopf «Strategien vergleichen (ohne Optimierung)», CLI `--compare`)
  rechnet jede Strategie mit den Werten der Planung (`optimize::compare_strategy`, `with_params` ohne Parameter) auf den
  Pfaden der Planung wie `run`; Bandbreiten und Pfade der Optimierung gelten dann nicht. `Request.property`
  (`optimization.property`, CLI `--property planned|never-sell|both`) rechnet wie geplant, mit `realestate.neverSell`
  oder beides (`Outcome.neverSell`, `patch.neverSell`); ohne eigene Immobilie nur «wie geplant». `Metrics.endTotal`:
  nominales Endvermögen bei 1, 5, 50, 95 und 99 % (`END_PERCENTS`), gewählt wie in `batch::summarize`.
  Code in `crates/engine/src/optimize.rs` (Ziel `Objective`, Kennzahlen `Metrics`, Parameter `ParamDef`, Strategien,
  Bandbreiten, `catalog`) und je Abschnitt ein Modul in `optimize/` (#400): `adjust.rs` (Planung anpassen:
  `with_params`, aktuelle Werte und Standardwerte), `metrics.rs` (Kennzahlen: `evaluate_metrics`, `evaluate`),
  `search.rs` (Suche: Startpunkte, Mustersuche, `optimize_strategy`, `compare_strategy`), `request.rs` (Anfrage aus
  Kommandozeile und Oberfläche: `Request`, `Report`, Prüfungen, Fortschritt, `run_request`).
  `Metrics.floorShare` (#205): Anteil der Monate ab Pensionierung mit `MonthRecord.at_floor` (die Untergrenze hebt die
  Lebenshaltung der Ausgaberegel an, `rule_living_bound`), gemittelt über die Pfade; fehlt ohne Untergrenze
  (`Simulator::has_floor`) und in Berichten vor #205. Ab `FLOOR_HINT_SHARE` (50 %) zeigen App und CLI einen Hinweis.
- **Ergebnisse:** Bandbreite mit 1. und 99. Perzentil und dem monatlich schlechtesten Wert; unter «Einzelne Läufe»
  zusätzlich 1., 99. Perzentil und der Lauf mit dem tiefsten Endvermögen. Einzelläufe zeigen den Verlauf von
  Aktien und Obligationen als Index.
- **Installationspakete:** `.github/workflows/pakete.yml` baut auf GitHub Windows (.msi, .exe), Linux (.deb, .AppImage;
  .rpm nur ohne Vorabversion) und macOS (.dmg). Ein Tag `v…` baut alle drei und legt einen Entwurf unter «Releases» an.
  Von Hand gestartet (Eingaben `tag` und `plattformen`, Vorgabe nur macOS, #202/#203) baut er die gewählten Plattformen;
  mit `tag` den Stand dieses Tags und lädt die Pakete in dessen Release (auch Entwurf), z. B.
  `gh workflow run pakete.yml -f tag=v1.0.0-beta.3 -f plattformen=windows,linux`.
  Lokal geht jeweils nur das eigene System (`npx tauri build`). Die Pakete sind nicht signiert. Der Tag baut auch die
  Webversion (#501, von Hand mit `plattformen=web`), siehe «Container der Webversion».

### Grundstückgewinnsteuer

Unter «Steuern» sind die Regeln der Grundstückgewinnsteuer vollständig editierbar (`taxes.propertyGain`): Stufen (Breite und
Satz), Zu- und Abschläge nach Besitzdauer (`duration`: ab vollen Jahren, Änderung der Steuer), Freigrenze (`exemptBelow`) und
eine feste Ermässigung (`reduction`). Die Besitzdauer folgt aus dem Kaufdatum der Immobilie (`bought`, bei geplanten Käufen
der Kaufmonat). Die Schaltfläche «Vorlage Kanton Zürich» setzt den Tarif § 225 StG (StA eForm. 225.1, Stand 09/2025): Stufen
10 % bis 40 %, Zuschlag 50 % unter 1 Jahr und 25 % unter 2 Jahren, Abzug 5 % ab 5 Jahren plus 3 Prozentpunkte pro Jahr bis
50 % ab 20 Jahren, Gewinne unter 5 000 steuerfrei. Tests (`crates/engine/tests/reference.rs`) vergleichen mit der amtlichen Tabelle.
Für andere Kantone die Tabellen anpassen; ohne Kaufdatum gilt kein Zu- oder Abschlag.

`taxes.propertyGain.model` wählt das Modell: `zurich` (Standard, wie oben) oder `aargau`. Das Modell Aargau kennt keine Stufen:
`durationRates` (ab vollen Jahren, Steuersatz) gibt den **direkten Satz auf den ganzen Gewinn** nach Besitzdauer an (Vorlage
§ 109 StG: 40 % im 1. Besitzjahr, 2 Prozentpunkte weniger je Jahr bis 20 % im 11. Jahr, danach 1 Punkt weniger bis 6 % im
25. Jahr, 5 % ab 25 vollen Jahren); ohne Kaufdatum gilt der höchste Satz. Freigrenze und feste Ermässigung gelten in
beiden Modellen. `useMultiplier` multipliziert die Steuer zusätzlich mit dem Steuerfuss (`taxes.multiplier`, Standard
aus). «Eigene Regeln erfassen» beginnt mit einer Zeile im Modell Aargau.

**Regelsätze der Kantone (#65).** Im Modus «Wohnort» gilt ohne `taxes.propertyGainOwn` für jede Immobilie der Regelsatz
ihres Kantons (`realestate.properties[].canton`, fehlt oder leer: Wohnkanton) aus der Steuerdatei. Dafür kennt
`PropertyGainTax` zwei weitere Modelle und Ergänzungen:

- `curve`: Satz nach Gewinn (`rateCurve`, linear interpoliert, für den ganzen Gewinn; Basel-Landschaft);
- `return`: Satz = Rendite pro Jahr (Gewinn / Anlagekosten / Besitzjahre; bis 5 Jahre in angefangenen Monaten,
  darüber in angefangenen Jahren) zwischen `returnBounds`, Höchstsatz nach Besitzdauer `returnMaxDuration` (Zug);
  Anlagekosten = bezahlter Kaufpreis;
- `allowance` (Freibetrag), `uniformAbove` (ab einem Gewinn ein Satz für den ganzen Gewinn), `longBrackets` (andere
  Stufen ab einer Besitzdauer, Wallis), `gainDuration` (Veränderung des Gewinns nach Besitzdauer, Bern),
  `shortSurcharge` (Zuschlag auf dem Gewinnanteil über einer Schwelle bei kurzer Besitzdauer, Freiburg),
  `durationAbove` (eigene Zu- und Abschläge für den Gewinnanteil über einer Schwelle, Steuer im Verhältnis der
  Gewinnanteile aufgeteilt, St. Gallen), `maxShare` (Höchstbelastung als Anteil des Gewinns).

Ablauf (`tax::property_gain_tax_full`): Freigrenze, Freibetrag, Veränderung des Gewinns, Steuer nach dem Modell,
Zuschlag über der Schwelle, Zu- oder Abschlag nach Besitzdauer (nicht im Modell `aargau`), Steuerfuss (falls
`useMultiplier`), feste Ermässigung, Höchstbelastung, nie negativ. Die Jahre der Tabellen werden mit Monate / 12
verglichen. Eigene Regeln rechnen weiter mit vollen Jahren; damit rechnen bestehende Planungen unverändert.

### Bandbreiten der Optimierung

Für jede Strategie lässt sich pro Parameter festlegen, ob er fix auf dem Wert der Planung bleibt oder in einer Bandbreite
variiert wird (Einheit des Parameters: Jahre, Monate, Prozent, Alter). Beispiel 3-Topf: Topf 1 fix, Topf 2 von 0 bis 2 Jahre,
«Aus Topf 3 nur verkaufen, wenn Aktienrendite (12 Monate) ≥» −30 % bis +10 %. Gespeichert wird das in der Planung:

```json
"optimization": { "ranges": { "three_buckets": {
  "cashYears": { "fixed": true },
  "bondYears": { "lo": 0, "hi": 2 },
  "refillThreshold": { "lo": -0.3, "hi": 0.1 } } } }
```

Ohne Eintrag gelten die Standard-Bandbreiten (`engine::optimize::param_defs`); Untergrenze und Obergrenze der Lebenshaltung
(Fixe Rate, Guardrails, VPW, Endowment, 3-Topf + Guardrails) sind ohne Eintrag fix (#204). Der Befehl `opt_params` liefert der Oberfläche die Parameter mit Einheit,
Standard-Bandbreite und aktuellem Wert; `optimize` auf der Kommandozeile liest die Bandbreiten aus der Planung und führt
die fixen Parameter mit dem Wert der Planung auf (Zeile `fixed:`, beim Vergleich als Parameter).

### Dauerschätzung

Unter «Optimierung» und «Szenarien & Simulation» steht eine grobe Schätzung der Rechendauer. Der Befehl `bench_plan` misst
die Zeit eines Laufs (einige tausend Läufe, meist unter einer Sekunde) und trennt das Erzeugen der Renditepfade vom Rechnen;
die Oberfläche rechnet damit die Läufe hoch (bei der Optimierung mit den gemessenen Suchschritten je Strategie). Gegenprobe mit
echten Läufen: Abweichungen von 0.8 bis 1.4, deshalb zeigt die Anzeige eine Spanne. Die Dauer der Simulation steht
ausserdem links neben «Simulation starten».

### Fortschritt und Abbruch

Simulation, Szenarien und Optimierung zeigen einen Fortschrittsbalken mit vergangener und geschätzter Restzeit und einen
Knopf «Abbrechen». Jede Berechnung ist ein Job mit eigener Kennung (`jobId`, von der Oberfläche beim Start mitgegeben), eigenem
Zähler und eigenem Abbruch (`engine::progress`, #107). Die Befehle `progress_get` und `cancel_job` nehmen die Kennung; ohne Kennung
liefert `progress_get` die zuletzt gestartete Berechnung und `cancel_job` bricht alle laufenden ab. Der Job hängt am Thread der
Berechnung; ohne Job (zum Beispiel bei der Messung der Rechenzeit) gibt es weder Abbruch noch Zähler (#104). Die Läufe werden in
Blöcken gerechnet, nach jedem Block wird der Abbruch geprüft. Zwei Berechnungen beeinflussen sich nicht.

### Liste der Simulationen

Jede Simulation wird nach dem Start automatisch abgelegt, mit der Planung von damals und dem vollständigen Ergebnis.
Die Schaltfläche «Simulationen» öffnet die Liste: Name und Notiz sind direkt in der Zeile editierbar, «Öffnen» zeigt das
gespeicherte Ergebnis (mit der Planung von damals; «Planung in den Editor übernehmen» lädt sie zurück), «Löschen» und
«Markierte löschen» entfernen Einträge. Zwei bis sechs markierte Einträge lassen sich vergleichen: Kennzahlen nebeneinander,
Verlauf des Gesamtvermögens (Median und 5. Perzentil) und eine Tabelle der geänderten Eingaben. Die Liste liegt lokal im
Speicher der App (IndexedDB) und nicht in der Planungsdatei.

Arten der Einträge (`kind` in den Kopfdaten): `single`, `batch`, `scenarios` (Simulation, Inhalt `{plan, result}`) und
`optimization` (#201, Optimierung oder mit `compare: true` Strategievergleich, Inhalt `{plan, opt: {report, req,
planJson}}`). `planJson` ist `optKey()` beim Start (Planung ohne `optimization` und `limits`, mit der Tragbarkeit der Einstellungen, Schlüssel sortiert), die
Kopfdaten tragen davon einen Hash (`planHash`). Damit findet die App beim Öffnen einer Planung das neueste passende
Ergebnis, ohne alle Inhalte zu laden. Optimierungen lassen sich markieren und löschen, aber nicht vergleichen.

### Hilfe

Die Hilfe öffnet als Panel rechts und ist kontextabhängig: **F1** zeigt das Thema des Felds mit dem Fokus, sonst des
aktuellen Abschnitts bzw. der Ergebnisansicht; der Knopf «? Hilfe», die Zeichen ⓘ neben Feldern, Kartenüberschriften und
Grafiken sowie das Menü *Hilfe* (Handbuch, ⌘⇧?) führen ebenfalls hin. Die Texte liegen als Markdown je Sprache in
`crates/app/ui/hilfe/<sprache>/` (#173, #174, #175; `de/`, `en/`, `fr/`, `it/`) mit denselben Dateinamen und Themenkennungen in jeder Sprache
(ein Thema beginnt mit `## @kennung Titel`, Verweise als `[Text](#kennung)`, die erste Zeile `Stichworte:` bzw.
`Keywords:` enthält Suchbegriffe); neue Felder ordnet man in `crates/app/ui/help.js` zu (`FIELD_TOPICS`,
`HEADING_TOPICS`). Die Hilfe lädt die Kapitel der gewählten Sprache, ein fehlendes Kapitel deutsch; nach einem
Sprachwechsel zeigt eine offene Hilfe dasselbe Thema in der neuen Sprache. `tools/ui-smoke.sh` (`#helpcheck`) prüft,
dass alle Verweise und Zuordnungen auf ein Thema zeigen und jede Sprache dieselben Themen hat. Der Rust-Test
`crates/app/tests/help.rs` prüft je Datei gleiche Themen, Unterüberschriften, Verweise und Stichwortzeilen wie im
Deutschen (`COMPLETE`: Sprachen mit allen Dateien) und dass die in der Hilfe zitierten Bildschirmbegriffe (Englisch:
in “…”, Französisch und Italienisch: in «…») in der Texttabelle der Sprache stehen; andere Zitate (Beispiele, Eingaben) stehen in ‘…’
bzw. ‹…›.

## Grenzen für Funktionen und Dateien (#316)

Ziel für neuen Code: **Funktionen höchstens 60 Zeilen und Komplexität 15**, Dateien höchstens rund 500 Zeilen Code
(ohne Tests). Gemessen wird mit clippy: `too_many_lines` zählt die Zeilen einer Funktion ohne Leer- und
Kommentarzeilen, `cognitive_complexity` die Verschachtelung von Verzweigungen und Schleifen.

- **Grenzen in clippy:** `clippy.toml` setzt seit #320 `too-many-lines-threshold = 60` und
  `cognitive-complexity-threshold = 15` (bis dahin 100 und 25); beide Lints sind in `[workspace.lints.clippy]`
  (`Cargo.toml`) Warnungen, und `make clippy` sowie der Job `clippy` machen jede Warnung zum Fehler. Neuer Code kann
  die Grenzen also nicht unbemerkt überschreiten.
- **Bestehende Ausnahmen:** Die Funktionen über 100 Zeilen oder Komplexität 25 sind in #317, #319 und #320 aufgeteilt.
  Was beim Senken der Grenzen (#320) zwischen 60/15 und 100/25 lag, trägt
  `#[allow(clippy::too_many_lines, …, reason = "…")]`; seit #397 nennt der `reason` den inhaltlichen Grund (Tabelle,
  Dispatcher mit einem Zweig je Befehl, Buchungsregel Schritt für Schritt, Testszenario) statt eines Sammelgrunds.
  Wer eine solche Funktion ändert, teilt sie besser gleich auf und entfernt das `#[allow]`. `legacy.rs::import` (Lesen
  alter Formate, eingefroren) bleibt eine begründete Ausnahme. Eine neue Ausnahme braucht eine Begründung im Issue.
- **Grosse Dateien des Rechenkerns** (Entscheid in #397): `model.rs`, `describe.rs`, `optimize.rs`, `experiment.rs`
  und `message.rs` werden geteilt (#398–#402). **Ausnahme:** `engine/src/api.rs` bleibt eine
  Datei über der Grenze. Sie ist die Fassade der JSON-Schnittstelle mit einer dünnen Funktion je Befehl der Oberfläche
  und des KI-Servers und damit das Verzeichnis der Schnittstelle; Teilen brächte nur Weiterleitungen. Neue Logik gehört
  nicht in `api.rs`, sondern in das Fachmodul, das `api.rs` aufruft.
- **Unit-Tests in eigener Datei:** Ein Modul bindet seine Unit-Tests mit `#[cfg(test)] mod tests;` ein, der Inhalt
  steht in `<modul>/tests.rs` (bei `foo.rs` also `foo/tests.rs`). Die Tests sehen weiter die privaten Funktionen
  (`use super::*;`) und werden nur für `cargo test` übersetzt; die Quelldatei bleibt kurz. Kurze eingebettete Blöcke
  (bis 100 Zeilen) sind erlaubt. `make test-blocks` (`tools/check_test_blocks.py`, auch in `make test-quiet` und im
  Job `clippy`) meldet jeden eingebetteten Testblock über 100 Zeilen in `crates/*/src`. Ausnahmen stünden in
  `EXCEPTIONS` mit dem Issue, das sie verschiebt; seit #320 ist die Liste leer. Eine Ausnahme, die nicht mehr nötig ist,
  meldet die Prüfung ebenfalls, damit die Liste nur schrumpft. Der Einstieg einer eigenen Binärdatei (`src/<name>.rs`
  neben `main.rs`) braucht `#[path = "<name>/tests.rs"]`, sonst sucht `mod tests;` neben der Datei.
- **Vorgehen beim Umbau** (#317–#320): zuerst die Baseline (Kommentar in #315) und, wo Tests fehlen,
  Charakterisierungstests; dann in kleinen Commits umbauen, jeder einzeln grün (`make test-quiet`, e2e, Golden
  bitgleich, kein `Golden:`-Vermerk). Kein neues Verhalten, keine neue Abhängigkeit; gefundene Fehler werden eigene
  Issues. Mit dem Abbau einer Überschreitung fällt ihr `#[allow]` bzw. ihr Eintrag in `EXCEPTIONS` weg. Laufzeit und
  Speicher prüft die Referenzrechnung (`make reference-run`, `docs/TESTS.md`): höchstens 5 % schlechter als die Baseline.
- **Messen:** Die Funktionen über der Grenze zeigt `make clippy`; die Ausnahmen listet
  `grep -rn "clippy::too_many_lines\|clippy::cognitive_complexity" crates`. Die Zeilen je Paket nach Code und Tests getrennt
  `python3 tools/check_test_blocks.py --lines` (`tests.rs` und `*_tests.rs` zählen als Tests).

## Test quality

Die Testqualität wird auf mehreren Ebenen gemessen (Details und Schichten: `docs/TESTS.md`):

| Ebene | Werkzeug | Lokal | Report |
|---|---|---|---|
| Ausführung | cargo-nextest (Profil `ci`, Wiederholungen, flaky = Fehler) | `make test` | `junit.xml` |
| Statische Prüfung | clippy mit `-D warnings` (Workspace und `fuzz/`, Job `clippy`), Grenzen für lange und komplexe Funktionen (`clippy.toml`, #316) und für eingebettete Testblöcke (`tools/check_test_blocks.py`) | `make clippy`, `make test-blocks` | Log des Laufs |
| Sprache im Code | `tools/check-english.sh` (Job `english` und `make test-quiet`, Übergangsliste leer seit #168) | `make english` | Datei:Zeile im Log |
| Abdeckung | cargo-llvm-cov (Gate: Zeilen ≥ 80 % je Paket, `tools/coverage-min`) | `make coverage` | HTML, LCOV, Cobertura |
| Wirksamkeit | cargo-mutants (PR: geänderte Zeilen gegenüber dem Basis-Zweig; wöchentlich, #202: geänderte Zeilen des Rechenkerns seit dem letzten erfolgreichen wöchentlichen Lauf; voll: lokal oder manuell in Actions) | `make mutants`, `make mutants-diff` | `local/mutants.out/` (`missed.txt`) |
| Eingabebreite | proptest (`crates/engine/tests/proptest_parsers.rs`, zufällige Planungen in `proptest_plans.rs`), cargo-fuzz (`fuzz/`, ganze Rechnung im Ziel `run_plan`) | `make proptest`, `make fuzz` | Fehlerfälle, Korpora |

Miri und loom sind nicht eingerichtet: der Code enthält kein `unsafe` und nur einfache Atomic-Flags (`progress.rs`).

Workflows: `.github/workflows/test-quality.yml` (Push auf `main`, Pull Requests, nächtlich und von Hand) und `mutation-full.yml` (nur manuell gestartet; ein voller Lauf dauert viele Stunden und passt nicht ins Free-Kontingent privater Repos). `codeql.yml` ist das Code Scanning von GitHub (CodeQL für Rust, JavaScript, Python und die Workflows, ohne Build; Push auf `main` ausser reiner Doku, wöchentlich und von Hand); die Funde stehen unter «Security → Code scanning». Ein eigener Workflow statt des «Default Setup», weil dieses auch das Swift-Hilfsskript auf einem macOS-Runner analysieren würde.
Reports liegen als Actions-Artefakte und in der Job-Summary. Geplante Läufe werden **übersprungen**, wenn es seit dem
letzten erfolgreichen Lauf keinen neuen Commit gibt. Lokal ohne CI: `make quality` (`FORCE=1 make quality` erzwingt
einen Lauf; Reports unter `local/test-quality/reports/`). Nötig: `cargo install cargo-nextest cargo-llvm-cov cargo-mutants`.

## Offen für spätere Etappen

weitere Datenquellen (z. B. Schweizer Aktien und Obligationen), Export der Ergebnisse.
