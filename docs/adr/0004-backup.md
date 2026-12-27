# ADR 0004 — Backup via mecanismo SQLite

## Contexto
Copiar arquivo de banco WAL aberto pode corromper o backup.

## Decisão
Usar `VACUUM INTO` para backup e `rusqlite::backup::Backup` para restauração, com `PRAGMA integrity_check` prévio.

## Consequências
- Backups consistentes mesmo com o app aberto.
- Restauração substitui o banco ativo de forma atômica.
