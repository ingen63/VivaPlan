# ADR 0003: Oberfläche ohne Bibliotheken und ohne Build-Schritt

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `docs/ENTWICKLUNG.md` (Aufbau), `docs/BESCHREIBUNG.md`, #318

## Kontext

Die Oberfläche ist HTML/CSS/JS in `crates/app/ui/`.

## Entscheid

Keine externen JS-Bibliotheken, kein Bundler; normale `<script>`-Dateien mit fester Ladereihenfolge. **Begründung ist nicht festgehalten, bitte ergänzen** (vermutlich: keine Lieferkette, kein Netzwerk, lesbar ohne Werkzeuge).

## Folgen

Diagramme und Formulare sind selbst geschrieben; `labels.rs` liest die Skripte in derselben Reihenfolge.

## Prüfung

**Vorgeschlagen:** Test, dass `crates/app/ui/` kein `package.json` enthält und `index.html` nur lokale `<script src>` lädt.
