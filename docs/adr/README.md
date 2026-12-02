# Architekturentscheide (ADR)

Kurze Entscheide mit Kontext, Folgen und **Prüfung**. Ein Entscheid ohne maschinelle Prüfung nennt eine vorgeschlagene. Die Skill `drift-pruefung` vergleicht diese Entscheide mit `CLAUDE.md`, den übrigen Dokumenten und dem Code.

- **Status:** «Vorgeschlagen» = aus Doku und Issues gesammelt, noch nicht freigegeben; «Angenommen» = vom Menschen freigegeben; «Ersetzt durch NNNN».
- Neuer Entscheid: nächste Nummer, gleiche Gliederung. Bestehende ADRs nicht umschreiben, sondern durch einen neuen ersetzen.
- Fehlt eine Begründung in den Quellen, steht das so da. Sie wird nicht erfunden.

| Nr | Entscheid | Status | Prüfung |
|---|---|---|---|
| [0001](0001-rust-tauri.md) | Rechenkern in Rust, Desktop-App mit Tauri 2 | Vorgeschlagen | – |
| [0002](0002-berechnung-im-rechenkern.md) | Berechnung im Rechenkern, Darstellung in der Oberfläche | Vorgeschlagen | teilweise (#142) |
| [0003](0003-oberflaeche-ohne-bibliotheken.md) | Oberfläche ohne Bibliotheken und ohne Build-Schritt | Vorgeschlagen | vorgeschlagen |
| [0004](0004-kein-netzwerk.md) | Kein Netzwerk in App, Rechenkern und KI-Server | Vorgeschlagen | `make network-free` |
| [0005](0005-mcp-ohne-sdk.md) | KI-Server von Hand ohne SDK | Vorgeschlagen | `make network-free` |
| [0006](0006-golden-dateien.md) | Golden-Dateien nur mit Begründung ändern | Vorgeschlagen | Job `golden` |
| [0007](0007-tests-nicht-abschwaechen.md) | Bestehende Tests nur mit Begründung abschwächen | Vorgeschlagen | Hook `test_weakening.py` |
| [0008](0008-code-englisch.md) | Code englisch, Fachbegriffe nach Glossar | Vorgeschlagen | `make english` |
| [0009](0009-texte-als-schluessel.md) | Oberflächentexte als Schlüssel in vier Sprachen | Vorgeschlagen | `make ui-texts`, `make i18n-check` |
| [0010](0010-grenzen-funktionen-dateien.md) | Grenzen für Funktionen und Dateien | Vorgeschlagen | clippy, `make test-blocks` |
| [0011](0011-ablauf-ein-mensch.md) | Arbeit direkt auf main, ein Issue je Änderung, Abnahme durch den Menschen | Vorgeschlagen | vorgeschlagen |
