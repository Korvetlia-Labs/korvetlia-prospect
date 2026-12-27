# Arquitetura — Korvetlia Prospect

## Visão geral

Korvetlia Prospect é um CRM comercial offline-first com aplicação nativa construída em **Tauri 2**, frontend **React + TypeScript + Vite + Tailwind CSS** e backend **Rust** com persistência **SQLite** local.

```mermaid
flowchart LR
  subgraph UI["Frontend (React + TypeScript)"]
    Pages["Páginas / Features"]
    Api["src/lib/tauri.ts (contratos tipados)"]
    State["Estado de UI (tema, filtros locais)"]
    Charts["Apache ECharts"]
  end
  subgraph Core["Backend (Rust / Tauri Commands)"]
    Cmd["commands/mod.rs"]
    Adv["commands/advanced.rs"]
    Util["util.rs (UUID, timestamps UTC)"]
    Models["models.rs (DTOs serde)"]
  end
  subgraph Data["Persistência"]
    DB["SQLite (rusqlite bundled)"]
    Mig["migrations/0001_initial.sql"]
    FTS["FTS5 search_index"]
  end
  Pages --> Api --> Cmd
  Pages --> Api --> Adv
  Cmd --> DB
  Adv --> DB
  Cmd --> Models
  DB --> FTS
  Mig --> DB
```

## Princípios

1. **Offline-first real**: nenhuma funcionalidade depende de rede, CDN, telemetria ou conta online.
2. **Acesso a dados centralizado no Rust**: o frontend nunca executa SQL; invoca comandos tipados.
3. **Integridade acima de conveniência**: `PRAGMA foreign_keys = ON`, WAL, transações explícitas, backup consistente.
4. **Separação por módulos**: domínio comercial (contatos, empresas, leads, pipelines, oportunidades, atividades, tarefas, produtos, propostas), dados (exportação/importação/backup) e apresentação.
5. **Portabilidade**: mesma base de código para desktop e mobile via Tauri 2.

## Estrutura de diretórios

```text
korvetlia-prospect/
├── src/                       Frontend React
│   ├── components/            Layout, design system (ui.tsx)
│   ├── lib/tauri.ts           Camada de contratos com o backend
│   ├── pages/                 Telas por módulo
│   ├── App.tsx                Rotas
│   └── main.tsx               Bootstrap
├── src-tauri/
│   ├── migrations/            SQL versionado
│   ├── src/
│   │   ├── db.rs              Inicialização, PRAGMAs, estado da conexão
│   │   ├── models.rs          DTOs
│   │   ├── commands/mod.rs    Comandos CRUD e exportações básicas
│   │   ├── commands/advanced.rs  Relatórios, pipeline padrão, duplicidades, campos personalizados, importação, pacote de workspace, backup
│   │   ├── tests.rs           Testes Rust
│   │   └── lib.rs             Registro de plugins, estado e comandos
│   ├── capabilities/          Permissões Tauri
│   ├── icons/                 Ícones por plataforma
│   ├── tauri.conf.json        Configuração do app, CSP, janela
│   └── Cargo.toml
├── public/                    Recursos estáticos (monograma, logotipo)
├── assets/brand/original/     Ativos oficiais originais preservados
├── assets/support/pix.png     Imagem de apoio (Pix)
├── docs/                      Documentação técnica e manual
└── .github/workflows/         CI e release
```

## Comunicação frontend ↔ backend

`src/lib/tauri.ts` expõe funções tipadas sobre `invoke()` do `@tauri-apps/api/core`. Todos os comandos retornam `Result<T, String>`; erros chegam ao frontend como rejeição de Promise com mensagem legível.

### Comandos Tauri

| Grupo | Comandos | Responsabilidade |
|---|---|---|
| App | `app_info`, `db_status`, `workspace_ensure` | Metadados, versão do esquema, workspace padrão |
| Contatos | `contacts_list/get/create/update/delete/search`, `contacts_duplicates` | CRUD, métodos múltiplos, tags, índice FTS, detecção de duplicidades |
| Empresas | `companies_list/create/update/delete` | CRUD de empresas |
| Leads | `leads_list/create/update/delete` | CRUD e qualificação de leads |
| Funis | `pipelines_*`, `stages_*`, `pipeline_ensure_default` | CRUD de pipelines/etapas e funil padrão com 10 etapas |
| Oportunidades | `opportunities_list/create/update/move/delete` | CRUD, movimentação de etapa e status, cálculo de valor ponderado |
| Atividades | `activities_list/create/update/delete` | CRUD de atividades |
| Tarefas | `tasks_list/create/update/delete` | CRUD de tarefas |
| Produtos | `products_list/create/update/delete` | Catálogo comercial |
| Propostas | `proposals_list/create` | Cadastro de propostas |
| Etiquetas | `tags_list/create/delete`, `entity_tags_list/set` | Etiquetas e vínculo polimórfico |
| Campos personalizados | `custom_fields_list/create/delete`, `custom_field_values_get/set` | Definições e valores por entidade |
| Relatórios | `dashboard_stats`, `report_query` | Indicadores reais e 18 consultas agregadas |
| Pesquisa | `global_search` | FTS5 sobre índice unificado |
| Exportação | `export_csv`, `export_csv_opts`, `export_tsv`, `export_xlsx`, `export_ods`, `export_json`, `export_pdf`, `export_workspace` | Arquivos válidos e pacote ZIP com manifesto/hashes |
| Importação | `import_preview`, `import_data`, `import_csv` | Pré-visualização, mapeamento automático, transação atômica |
| Backup | `backup_create`, `backup_list`, `backup_restore`, `backup_restore_current`, `backup_prune`, `backup_default_dir`, `db_integrity_check` | Backup via `VACUUM INTO`, restauração via API de backup SQLite, retenção e verificação |
| Timeline | `timeline` | Atividades + eventos de auditoria de uma entidade |

## Validação e erros

- Regras obrigatórias (ex.: nome do contato, título do lead) são validadas no frontend antes do envio e reforçadas no backend.
- Todos os parâmetros usam *placeholders* `?N` (sem concatenação de entrada do usuário em SQL).
- Erros de banco são convertidos em `String` e exibidos via `alert`/estado de UI.
- Operações compostas (criação de contato com métodos/tags, importações, exclusão) usam transações.

## Estado no frontend

- Tema (`dark`/`light`) em `localStorage` (`kp-theme`), com preferência inicial escura.
- Filtros e formulários vivem no estado local de cada página.
- Não há store global pesada; o estado compartilhado é apenas tema e layout.

## Desempenho

- Listagens carregam por módulo; a pesquisa usa índice FTS5.
- Exportações PDF limitam a 60 linhas por página única (limitação documentada).
- Índices em `workspace_id`, `status`, `company_id`, `scheduled_at`, `due_at`, `entity_id`.
- Recomenda-se paginação adicional em bases muito grandes (ver `docs/LIMITACOES.md`).

## Limitações conhecidas

- Sem criptografia do banco (ver `SECURITY.md`).
- Importação automática mapeia colunas por nome de cabeçalho; mapeamento manual campo a campo ainda não tem UI.
- Relatórios salvos e filtros salvos possuem tabelas no esquema, mas ainda sem UI dedicada.
- PDF de propostas com identidade visual completa é roadmap; a exportação PDF atual gera listagens tabulares.
- Sincronização entre dispositivos não faz parte da v1.0.0 (camadas já separadas para evolução).
