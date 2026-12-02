# ADR 0007: Bestehende Tests nur mit Begründung abschwächen

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `CLAUDE.md` (Tests), Analyse vom 01.12.2026 (Baustein B), #391

## Kontext

Agenten arbeiten teils ohne Menschen (`issues-abarbeiten`). Die bekannteste Schwäche: Tests werden passend gemacht.

## Entscheid

Neue Tests sind frei. Gelöschte oder auskommentierte Assertions, weniger Testfälle, neue `#[ignore]`/`skip`/`only` und grössere Toleranzen brauchen die Commit-Zeile `Test: #Nr Begründung`.

## Folgen

Ein Commit ohne Zeile wird vom Hook gestoppt; der Agent hält an und meldet.

## Prüfung

Hook `.claude/hooks/test_weakening.py` mit Tests `tools/test_test_weakening.py` (in `make test-quiet`).
