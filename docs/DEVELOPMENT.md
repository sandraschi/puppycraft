# PuppyCraft -- Development & Quality Gates

**Last reviewed:** 2026-12-28

## Architecture

- `crates/puppycraft-core` (L1): Domain models, 30-breed encyclopedia, matcher, legal/travel/medical/senior/media/cuddly-trap knowledge, SQLite store, LLM discovery & chat client, bundled skills. Zero UI dependencies.
- `crates/puppycraft-mcp` (L2): CLI + JSON-RPC 2.0 stdio MCP server exposing 16 tools and `skill://` resources. Zero UI dependencies.
- `crates/puppycraft-app` (L3): `eframe`/`egui` 0.37 desktop application with resizable breed detail split, aspect-preserving breed photos throughout, Light/Dark themes, `Ctrl+wheel` zoom, `Ctrl+J` advisor chat, `Ctrl+,` LLM Settings, and Help Center.

## Verification

```powershell
just check
just gates
just smoke
```
