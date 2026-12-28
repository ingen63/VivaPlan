# ADR 0004: Kein Netzwerk in App, Rechenkern und KI-Server

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `CLAUDE.md`, #157, #213, #238, #309, #383

## Kontext

Pensionsplanungen sind private Daten.

## Entscheid

App, Rechenkern, Kommandozeile und `vivaplan mcp` laden und senden nichts. Ausnahmen: Links öffnen auf Klick den Browser (#238); Suche nach Updates nur mit Zustimmung (#309). Daten gehen nur über die vom Menschen angebundene KI hinaus.

**Webversion (#498, [ADR 0012](0012-webversion.md)):** Dort heisst «kein Netzwerk»: Der Browser lädt nur die statischen Dateien der Seite von derselben Herkunft (GET, ohne Parameter); Planung, Eingaben und Ergebnisse verlassen das Gerät nie.

## Folgen

Keine Netzwerk-Crates ausser dem Updater in der App.

## Prüfung

`make network-free` (`tools/check-network-free.sh`, mit Tests); für die Webversion `e2e/ui-web.spec.js` (alle Anfragen der Seite).
