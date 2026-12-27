# ADR 0001 — Tauri 2 + Rust + SQLite

## Contexto
Necessidade de app nativo offline-first, multiplataforma, com banco local robusto.

## Decisão
Usar Tauri 2 com backend Rust e `rusqlite` (SQLite bundled). Frontend React + TypeScript + Vite.

## Consequências
- Binários pequenos, sem servidor, dados locais.
- Lógica sensível e SQL centralizados no Rust.
- `rusqlite` escolhido em vez de SQLx por simplicidade de build offline e API de backup nativa.
