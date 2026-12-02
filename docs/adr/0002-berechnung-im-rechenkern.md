# ADR 0002: Berechnung im Rechenkern, Darstellung in der Oberfläche

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `CLAUDE.md` (Regeln), `docs/ENTWICKLUNG.md`

## Kontext

Dieselben Zahlen erscheinen in App, Kommandozeile und KI-Server.

## Entscheid

Alles, was rechnet, liegt in `crates/engine/`. Die Oberfläche (`crates/app/ui/`) zeigt nur an und rechnet nichts Fachliches.

## Folgen

Kommandozeile und KI-Server zeigen dieselben Ergebnisse wie die App.

## Prüfung

**Vorgeschlagen:** Prüfskript, das in `crates/app/ui/*.js` Fachformeln findet, ist schwer abzugrenzen; stattdessen Vertragstest App ↔ Kommandozeile (#142) als Prüfung führen.
