# Testes

## Frontend
```bash
npm run build      # TypeScript (tsc) + build Vite
```

## Backend Rust
```bash
cd src-tauri
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build
```
Testes atuais (`src-tauri/src/tests.rs`, 9 testes):
- migração cria tabelas nucleares;
- foreign keys aplicadas;
- cascade de métodos ao excluir contato;
- fórmula do valor ponderado (`estimado × probabilidade / 100`);
- cascade de pipeline/etapa e `SET NULL` em empresa;
- busca FTS5;
- unicidade de etiqueta por workspace;
- coleta de linhas para exportação de contatos;
- status padrão de oportunidade.

## Resultados no GitHub Actions

- Workflow **CI** (run 52139501979, commit 9f40edc): `frontend` sucesso; `rust` sucesso (fmt, clippy `-D warnings`, 9 testes, build release); `build-matrix` sucesso em Ubuntu, Windows e macOS.
- Workflow **Release** (run 52138046156, tag v1.0.0): sucesso em Linux x86_64, Windows x86_64 e macOS arm64, com publicação dos artefatos e checksums na release.
- Workflow **Mobile builds (prepared)**: disparado via `workflow_dispatch`; depende de runner/SDK Android e Xcode/credenciais Apple; resultado registrado no GitHub Actions.

## Testes manuais realizados neste ambiente
- Build release (frontend + Rust + bundles Linux).
- Execução do binário e criação do SQLite com todas as tabelas (verificado via consulta a `sqlite_master`).
- Persistência do arquivo de banco em `~/.local/share/com.korvetlia.prospect`.
- `cargo test` — 9/9 aprovados.

## Roteiro de testes de UI ponta a ponta (pendente de automação Playwright/WebDriver)
1. Abrir app → workspace default criado.
2. Configurações → criar backup; restaurar; verificar integridade.
3. Contatos → novo contato com e-mail/telefone/etiquetas → salvar → aparece na lista; duplicidades.
4. Empresas → nova empresa.
5. Funis → funil padrão com 10 etapas; criar etapa.
6. Oportunidades → nova; mover no Kanban e por select (acessível); marcar ganho/perdido; duplicar.
7. Leads → novo; converter; Kanban.
8. Atividades e Tarefas → criar; concluir na Agenda.
9. Produtos e Propostas → criar.
10. Relatórios → cada tipo; exportar CSV/TSV/XLSX/ODS/JSON/PDF; workspace ZIP.
11. Configurações → importar CSV/XLSX/ODS com pré-visualização.
12. Reiniciar app → dados preservados.
