# ADR 0011: Arbeit direkt auf main, ein Issue je Änderung, Abnahme durch den Menschen

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `CLAUDE.md` (Ablauf pro Issue), Skill `issues-abarbeiten`

## Kontext

Ein Mensch entwickelt mit Claude Code, ohne Review durch andere.

## Entscheid

Kein Branch, kein PR. Jede Änderung hat ein Issue mit prüfbaren Abnahmekriterien; Commit `Titel (#Nr)`; abgenommen und geschlossen wird durch den Menschen oder auf sein Wort («Prüfe #Nr»). Push und Version nur auf Wort.

## Folgen

Qualität hängt an Hooks und Tests statt an Reviews.

## Prüfung

**Vorgeschlagen:** Commit-Format im Hook prüfen wie in Woodshed.
