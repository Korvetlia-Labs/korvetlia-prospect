# Arquitetura técnica (detalhada)

## Camadas

```mermaid
flowchart TB
  A[Application Shell: Tauri 2 + React Router + Layout] --> B[Features / Páginas]
  B --> C[Contratos tipados: src/lib/tauri.ts]
  C --> D[Tauri Commands: commands/mod.rs, commands/advanced.rs]
  D --> E[Persistência: rusqlite + SQLite WAL]
  E --> F[(korvetlia-prospect.db)]
  D --> G[Busca: FTS5 search_index]
  D --> H[Exportação: csv, rust_xlsxwriter, zip/ODS, printpdf, JSON]
  D --> I[Importação: csv, calamine]
  D --> J[Backup: VACUUM INTO / rusqlite::backup]
```

## Módulos do frontend

| Página | Rota | Backend utilizado |
|---|---|---|
| Painel | `/` | `dashboard_stats`, `report_query` |
| Contatos | `/contacts` | `contacts_*`, `contacts_duplicates` |
| Empresas | `/companies` | `companies_*` |
| Leads | `/leads` | `leads_*` |
| Oportunidades | `/opportunities` | `opportunities_*`, `pipelines_*`, `stages_*`, `pipeline_ensure_default` |
| Funis | `/pipelines` | `pipelines_*`, `stages_*` |
| Carteira | `/clients` | `contacts_list` |
| Atividades | `/activities` | `activities_*` |
| Tarefas | `/tasks` | `tasks_*` |
| Agenda | `/agenda` | `activities_list`, `tasks_list`, `activities_update`, `tasks_update` |
| Produtos | `/products` | `products_*` |
| Propostas | `/proposals` | `proposals_*` |
| Relatórios | `/reports` | `report_query`, `export_*`, `export_workspace` |
| Etiquetas | `/tags` | `tags_*` |
| Campos personalizados | `/custom-fields` | `custom_fields_*` |
| Configurações | `/settings` | `backup_*`, `db_integrity_check`, `import_preview`, `import_data` |
| Pesquisa | `/search` | `global_search` |

## Fluxo de inicialização

1. `tauri::Builder` registra plugins (log, dialog, fs, notification, opener).
2. `setup` resolve `app_data_dir`, cria o diretório e abre `korvetlia-prospect.db`.
3. `db::init_db` aplica PRAGMAs (`foreign_keys=ON`, `journal_mode=WAL`, `busy_timeout=5000`), executa a migração `0001_initial.sql` (idempotente por `CREATE TABLE IF NOT EXISTS`) e garante o workspace `default`.
4. O caminho do banco fica em `DbState.db_path`; a conexão em `DbState.conn` (Mutex).
5. A janela carrega o bundle `dist/` (CSP restritiva em `tauri.conf.json`).

## Gerenciamento de estado

- **Backend**: conexão única protegida por `Mutex`; leituras usam `with_conn`, escritas transacionais usam `with_conn_mut`.
- **Frontend**: `useState`/`useEffect` por página; tema persistido em `localStorage`. Sem cache global de dados.

## Decisões arquiteturais (ADRs)

- [ADR 0001 — Tauri 2 + Rust + SQLite](adr/0001-tauri-rust-sqlite.md)
- [ADR 0002 — Offline-first sem rede](adr/0002-offline-first.md)
- [ADR 0003 — Exportação real em formatos abertos](adr/0003-exportacao.md)
- [ADR 0004 — Backup via mecanismo SQLite](adr/0004-backup.md)
- [ADR 0005 — Multiplataforma e adaptação mobile](adr/0005-multiplataforma.md)
- [ADR 0006 — Licença MIT e apoio aos projetos](adr/0006-licenca.md)
