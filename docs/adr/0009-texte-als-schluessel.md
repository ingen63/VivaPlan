# ADR 0009: Oberflächentexte als Schlüssel in vier Sprachen

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `CLAUDE.md`, #62, #170

## Kontext

Die App soll de, en, fr und it sprechen.

## Entscheid

Texte stehen als Schlüssel in `crates/app/ui/i18n/<sprache>.json`, nie als Zeichenkette im Code. Zahlen im Schweizer Format.

## Folgen

Neue Texte brauchen Schlüssel in allen Sprachen. Zur Laufzeit gebildete Schlüssel entgehen der statischen Prüfung (#241).

## Prüfung

`make ui-texts`, `make i18n-check`; für zusammengesetzte Schlüssel je ein Test wie in #241/AK2.
