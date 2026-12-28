# ADR 0012: Webversion aus statischen Dateien, gerechnet wird im Browser

- **Status:** Vorgeschlagen (umgesetzt mit #498, noch nicht freigegeben)
- **Quelle:** #496, #497, #498, #500, #501, #502, #503

## Kontext

VivaPlan soll ohne Installation im Browser laufen. Pensionsplanungen sind private Daten und dürfen dafür nicht auf einen Server ([ADR 0004](0004-kein-netzwerk.md)).

## Entscheid

- Die Webversion ist ein Ordner mit statischen Dateien (`make web`): dieselbe Oberfläche wie in der Desktop-App und derselbe Rechenkern als WebAssembly. Es gibt keinen eigenen Server, kein Benutzerkonto, keine Cookies und keine Auswertungen.
- **«Keine Netzwerkzugriffe» heisst im Web:** Der Browser lädt die Dateien der Seite, von derselben Herkunft, mit GET und ohne Parameter. Planung, Eingaben und Ergebnisse verlassen das Gerät nie. Eine Content-Security-Policy in der Seite verbietet Verbindungen zu anderen Adressen. Der Betreiber des Webservers sieht wie bei jeder Webseite IP-Adresse und Angaben des Browsers; die Hilfe sagt das.
- Gerechnet wird in Web Workern: ein dauerhafter für kurze Befehle, eigene für jede lange Rechnung. Abbrechen beendet diese Worker.
- Die Anbindung ist von Hand geschrieben, ohne `wasm-bindgen` und ohne Build-Schritt für die Oberfläche ([ADR 0003](0003-oberflaeche-ohne-bibliotheken.md)).
- Sicher gespeichert ist nur die `.vplan`-Datei (#500). Der Speicher des Browsers dient der Wiederherstellung, der
  Ergebnisliste und den Einstellungen; der Nutzer kann ihn ganz löschen.
- Eigene Zeitreihen (CSV) liegen im Browser, die Planung verweist nur auf den Dateinamen (#503). Fehlt die Reihe, rechnet die
  Seite nicht und ersetzt sie nie von selbst. Jede Anfrage an den Rechenkern bringt die Reihe mit; die Worker merken sich
  nichts und können darum nicht verschiedene Fassungen haben.
- Für den eigenen Server gibt es ein Container-Image (#501): nginx ohne Root und mit schreibgeschütztem Dateisystem, dazu die
  statischen Dateien. Es ist für das Heimnetz gedacht; ohne Anmeldung, ohne Volume, ohne Zugriffsprotokoll.
- Ein Service Worker hält alle Dateien einer Version auf dem Gerät (#502), damit die Seite ohne Netz läuft. Eine neue Version
  gilt erst, wenn sie vollständig da ist und der Nutzer sie lädt. Massgebend ist die gemerkte Version, nicht der Zustand
  des Service Workers: Browser starten einen wartenden von selbst, sobald alle Tabs zu sind.
- Was der Browser nicht kann oder die Seite nicht soll, fehlt ganz statt gesperrt zu sein: KI einrichten, Suche nach Updates, zuletzt geöffnete Dateien, Beenden, Import alter Planungen, Aktualisieren der Zeitreihen.

## Verworfen

- **Rechnen auf einem Server:** Planungen verliessen das Gerät.
- **Ein WebAssembly-Modul mit gemeinsamem Speicher (Threads):** braucht besondere Kopfzeilen des Webservers; statische Dateien auf einem beliebigen Server genügten nicht mehr. Stattdessen rechnen mehrere Instanzen je einen Teil (#497).

## Folgen

- Jeder Worker hält eine eigene Kopie der Daten im Speicher. Kleine Geräte bekommen weniger Worker, neue Planungen dort weniger Pfade.
- Texte und Hilfe, die nur in der Desktop-App stimmen, brauchen eine Fassung für das Web (`web.<Schlüssel>`, `<!-- web -->`).
- «Alle Daten löschen» leert den Speicher der ganzen Herkunft; VivaPlan braucht darum eine eigene Domain.
- Der Browser fragt den Server bei jedem Laden der Seite und danach höchstens stündlich nach einer neuen Version.
- Der Inhalt der Seite ist so vertrauenswürdig wie der Server, der sie ausliefert.

## Prüfung

`e2e/ui-web-offline.spec.js` (ohne Netz, zwei Versionen), `e2e/ui-web-dateien.spec.js` (Dateien, Speicher), `e2e/ui-web-reihen.spec.js` (eigene Zeitreihen), `e2e/ui-web.spec.js` (Anfragen, Content-Security-Policy, gleiche Zahlen wie nativ, Texte), `make wasm`, `make network-free`, `make web-image-test` (Container).
