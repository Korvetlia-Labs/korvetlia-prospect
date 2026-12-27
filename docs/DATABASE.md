# Banco de dados — modelo relacional completo

Arquivo: `korvetlia-prospect.db` em `app_data_dir` do Tauri (Linux: `~/.local/share/com.korvetlia.prospect/`; Windows: `%APPDATA%\com.korvetlia.prospect\`; macOS: `~/Library/Application Support/com.korvetlia.prospect/`; Android/iOS: diretório privado do app).

## Configuração

- Motor: SQLite embutido via crate `rusqlite` (feature `bundled`).
- `PRAGMA foreign_keys = ON` (sempre).
- `PRAGMA journal_mode = WAL`.
- `PRAGMA busy_timeout = 5000`.
- Migração: `src-tauri/migrations/0001_initial.sql` (versão 1 registrada em `schema_metadata`).

## Diagrama ER (simplificado)

```mermaid
erDiagram
  WORKSPACES ||--o{ CONTACTS : contem
  WORKSPACES ||--o{ COMPANIES : contem
  WORKSPACES ||--o{ LEADS : contem
  WORKSPACES ||--o{ PIPELINES : contem
  WORKSPACES ||--o{ OPPORTUNITIES : contem
  WORKSPACES ||--o{ ACTIVITIES : contem
  WORKSPACES ||--o{ TASKS : contem
  WORKSPACES ||--o{ PRODUCTS : contem
  WORKSPACES ||--o{ PROPOSALS : contem
  WORKSPACES ||--o{ TAGS : contem
  WORKSPACES ||--o{ CUSTOM_FIELDS : contem
  COMPANIES ||--o{ CONTACTS : vincula
  CONTACTS ||--o{ CONTACT_METHODS : possui
  PIPELINES ||--o{ PIPELINE_STAGES : etapas
  PIPELINES ||--o{ OPPORTUNITIES : agrupa
  PIPELINE_STAGES ||--o{ OPPORTUNITIES : classifica
  CONTACTS ||--o{ OPPORTUNITIES : relaciona
  COMPANIES ||--o{ OPPORTUNITIES : relaciona
  OPPORTUNITIES ||--o{ OPPORTUNITY_PRODUCTS : inclui
  PRODUCTS ||--o{ OPPORTUNITY_PRODUCTS : referencia
  PROPOSALS ||--o{ PROPOSAL_ITEMS : itens
  TAGS ||--o{ ENTITY_TAGS : marca
  CUSTOM_FIELDS ||--o{ CUSTOM_FIELD_VALUES : valores
```

## Tabelas e campos

### schema_metadata
`key TEXT PK`, `value TEXT`.

### app_settings
`key TEXT PK`, `value TEXT`, `updated_at TEXT`.

### workspaces
`id TEXT PK`, `name TEXT`, `created_at TEXT`, `updated_at TEXT`. Workspace padrão `default` criado na inicialização.

### companies
`id PK`, `workspace_id FK→workspaces CASCADE`, `legal_name`, `trade_name`, `cnpj`, `state_registration`, `segment`, `size`, `sector`, `address`, `city`, `state`, `country`, `zip`, `website`, `phone`, `email`, `owner`, `origin`, `status` (default `active`), `notes`, `created_at`, `updated_at`.

### contacts
`id PK`, `workspace_id FK CASCADE`, `full_name`, `preferred_name`, `cpf`, `job_title`, `company_id FK→companies SET NULL`, `origin`, `segment`, `status` (default `active`), `interest_level`, `potential`, `notes`, `last_interaction_at`, `next_contact_at`, `created_at`, `updated_at`. Índices: `workspace_id`, `company_id`, `status`.

### contact_methods
`id PK`, `contact_id FK→contacts CASCADE`, `kind` (`email`/`phone`/`whatsapp`/...), `value`, `is_primary INTEGER`, `created_at`.

### leads
`id PK`, `workspace_id FK CASCADE`, `contact_id FK SET NULL`, `company_id FK SET NULL`, `title`, `origin`, `campaign`, `owner`, `status` (default `new`), `temperature`, `estimated_value REAL`, `probability REAL`, `next_step`, `first_contact_at`, `last_contact_at`, `expected_conversion_at`, `disqualification_reason`, `notes`, `created_at`, `updated_at`.

### pipelines / pipeline_stages
`pipelines`: `id PK`, `workspace_id FK CASCADE`, `name`, `description`, `color`, `is_active`, `created_at`, `updated_at`.
`pipeline_stages`: `id PK`, `pipeline_id FK CASCADE`, `name`, `sort_order`, `color`, `probability REAL`. Funil padrão criado por `pipeline_ensure_default` com 10 etapas (Prospecção 10%, Primeiro contato 15%, Qualificação 25%, Necessidade identificada 35%, Apresentação comercial 45%, Proposta enviada 60%, Negociação 75%, Fechamento 90%, Ganho 100%, Perdido 0%).

### opportunities
`id PK`, `workspace_id FK CASCADE`, `title`, `contact_id FK SET NULL`, `company_id FK SET NULL`, `pipeline_id FK CASCADE`, `stage_id FK CASCADE`, `estimated_value REAL`, `currency`, `probability REAL`, `weighted_value REAL` (= `estimated_value * probability / 100`), `owner`, `origin`, `open_date`, `expected_close_date`, `close_date`, `status` (default `open`; `won`/`lost` via `opportunities_move`), `competitors`, `next_action`, `loss_reason`, `notes`, `created_at`, `updated_at`.

### products / opportunity_products
`products`: `id PK`, `workspace_id`, `name`, `code`, `sku`, `description`, `category`, `unit`, `price`, `currency`, `is_active`, `notes`, timestamps.
`opportunity_products`: `id PK`, `opportunity_id FK CASCADE`, `product_id FK SET NULL`, `name`, `quantity`, `unit_price`, `discount`, `total`.

### activities
`id PK`, `workspace_id`, `type`, `title`, `description`, `contact_id`, `company_id`, `lead_id`, `opportunity_id` (todos FK SET NULL), `owner`, `scheduled_at`, `duration_minutes`, `result`, `status` (default `pending`), `next_action`, timestamps.

### tasks
`id PK`, `workspace_id`, `title`, `description`, `priority` (default `medium`), `due_at`, `status` (default `pending`), `recurrence`, `contact_id`, `company_id`, `opportunity_id`, `owner`, timestamps.

### proposals / proposal_items
`proposals`: `id PK`, `workspace_id`, `number`, `opportunity_id`, `contact_id`, `company_id`, `issue_date`, `validity_date`, `status` (default `draft`), `currency`, `subtotal`, `discount`, `total`, `terms`, `notes`, timestamps.
`proposal_items`: `id PK`, `proposal_id FK CASCADE`, `product_id`, `name`, `quantity`, `unit_price`, `discount`, `total`.

### tags / entity_tags
`tags`: `id PK`, `workspace_id`, `name`, `color`, `created_at`; `UNIQUE(workspace_id, name)`.
`entity_tags`: `tag_id FK CASCADE`, `entity_type`, `entity_id`, PK composta.

### custom_fields / custom_field_values
`custom_fields`: `id PK`, `workspace_id`, `entity_type`, `name`, `field_type`, `options`, `required`, `created_at`.
`custom_field_values`: `id PK`, `field_id FK CASCADE`, `entity_id`, `value`.

### notes, attachments, audit_events
- `notes`: `id`, `workspace_id`, `entity_type`, `entity_id`, `content`, timestamps.
- `audit_events`: `id`, `workspace_id`, `entity_type`, `entity_id`, `action`, `actor`, `details`, `created_at`.
- `attachments` ainda não possui tabela na v1.0.0 (não implementado).

### saved_reports, saved_filters
`id`, `workspace_id`, nome, tipo/configuração, `created_at`. Tabelas criadas; UI de salvar relatórios/filtros é roadmap.

### import_jobs, export_jobs
Registro de importações (`source_format`, `file_name`, `status`, contadores, detalhes) e exportações.

### busca FTS5
`search_index` (virtual table FTS5: `entity_type`, `entity_id`, `title`, `content`, tokenizer `unicode61`). Populada em `contacts_create`/`contacts_update`/`contacts_delete`; consultada por `global_search` com prefixo `*`.

## Transações e integridade

- Criação/edição/exclusão de contatos com métodos, tags e índice FTS ocorre em transação.
- Importações rodam em uma única transação; qualquer falha faz rollback total.
- Exclusões respeitam `ON DELETE CASCADE/SET NULL`.
- `db_integrity_check` executa `PRAGMA integrity_check` e `pragma_foreign_key_check`.

## Backup e restauração

- Criação: `VACUUM INTO '<destino>/korvetlia-prospect-backup-<timestamp>.db'` (`backup_create`).
- Restauração: valida `PRAGMA integrity_check` do arquivo e usa `rusqlite::backup::Backup` para copiar para o banco ativo (`backup_restore_current`).
- Retenção: `backup_prune(dir, keep)` remove backups mais antigos mantendo os N mais recentes.

## Evolução do esquema

Novas migrações devem ser adicionadas como `0002_....sql` e aplicadas em `db.rs` com verificação de versão em `schema_metadata`, sempre com backup prévio e preservação de dados.
