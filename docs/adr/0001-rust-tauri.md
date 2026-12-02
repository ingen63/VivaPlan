# ADR 0001: Rechenkern in Rust, Desktop-App mit Tauri 2

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** `README.md`, `docs/BESCHREIBUNG.md` (Technik), `docs/ENTWICKLUNG.md` (Aufbau)

## Kontext

VivaPlan rechnet Pensionsplanungen lokal und bietet App, Kommandozeile und KI-Server.

## Entscheid

Ein Rust-Workspace: Rechenkern `crates/engine`, Kommandozeile `crates/cli`, Desktop-App `crates/app` mit Tauri 2, Starter des KI-Pakets `crates/mcpb`. **Begründung der Wahl von Tauri ist in den Quellen nicht festgehalten, bitte ergänzen.**

## Folgen

Ein Rechenkern für alle Zugänge; die App bringt keinen eigenen Browser mit. Releases brauchen Tauri-CLI aus npm (`npx tauri`).

## Prüfung

Struktur des Workspace (`Cargo.toml`). Keine eigene Prüfung nötig.
