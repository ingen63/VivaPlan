---
name: Funktion vorschlagen
about: Eine neue Funktion oder eine Änderung
labels: enhancement
---

**Anforderung** (was soll möglich sein, ohne die Lösung vorzuschreiben)

**Abnahmekriterien**
- [ ] Eindeutig: jedes Kriterium hat nur eine Lesart
- [ ] Prüfbar: es gibt ein konkretes Beispiel mit erwartetem Ergebnis
- [ ] Vollständig: Sonderfälle und Fehlerfälle sind benannt

Die Kriterien zählen der Reihe nach als AK1, AK2, …; Tests nennen sie mit `#Nr/AKn` (Rust `issue_<Nr>_ak<n>_…`, in
`e2e/` `AKn` im Testnamen innerhalb von `test.describe("… (#Nr)")`).

**Betrifft** (Abschnitt der App, Rechenkern, Hilfe)

**Hinweis zur Umsetzung** (optional, nicht Teil der Anforderung)
