# ADR 0006: Golden-Dateien nur mit Begründung ändern

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `CLAUDE.md` (Tests), #195

## Kontext

Rechenänderungen sollen nie unbemerkt Zahlen verschieben.

## Entscheid

Referenzergebnisse in `crates/engine/tests/golden/`. Ändern sich Zahlen, braucht der Commit die Zeile `Golden: #Nr Begründung`.

## Folgen

Jede Zahlenänderung ist im Log begründet.

## Prüfung

Job `golden` im Push-Lauf (#195).
