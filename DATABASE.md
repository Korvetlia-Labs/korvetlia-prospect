# Banco de dados — visão geral

Korvetlia Prospect usa SQLite local (rusqlite bundled) com WAL, foreign keys ativas e migrações versionadas.

- Local do arquivo: `app_data_dir/korvetlia-prospect.db` (nunca no diretório de instalação).
- Migração: `src-tauri/migrations/0001_initial.sql` (versão 1).
- Documentação completa de tabelas, campos, relacionamentos, diagrama ER, transações e backup: `docs/DATABASE.md`.
- Verificação de integridade: comando `db_integrity_check` (Configurações → Verificar integridade).
