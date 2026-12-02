# ADR 0005: KI-Server von Hand ohne SDK

- **Status:** Angenommen (gesammelt und freigegeben am 02.12.2026, #391)
- **Quelle:** #77 (Entscheid E4), `docs/ENTWICKLUNG.md` (MCP-Server)

## Kontext

Claude Desktop spricht MCP über stdio.

## Entscheid

`vivaplan mcp` spricht JSON-RPC 2.0 über stdio, von Hand geschrieben, ohne SDK und ohne Netzwerkbibliothek.

## Folgen

Neue MCP-Fassungen müssen selbst nachgeführt werden; dafür keine Abhängigkeit mit Netzwerkcode.

## Prüfung

`make network-free` deckt die Kommandozeile mit ab.
