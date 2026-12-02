# ADR 0010: Grenzen für Funktionen und Dateien

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `CLAUDE.md`, #316, `docs/ENTWICKLUNG.md` (Grenzen)

## Kontext

Kleine Einheiten sind für Menschen und Agenten leichter zu lesen.

## Entscheid

Funktionen höchstens 60 Zeilen und Komplexität 15, Dateien rund 500 Zeilen Code, Unit-Tests in eigener Datei `<modul>/tests.rs`.

## Folgen

Ältere Überschreitungen sind mit `#[allow]` markiert (Liste #315).

## Prüfung

clippy mit `clippy.toml`, `make test-blocks`. Dateigrösse: **vorgeschlagen** als Prüfskript.
