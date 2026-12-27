# Desenvolvimento, manutenção e contribuição

## Ambiente
- Node 20+ e npm; Rust stable com `rustfmt`, `clippy`; dependências Tauri por sistema (ver BUILDING.md).

## Comandos
```bash
npm install
npm run tauri dev      # app em desenvolvimento
npm run build          # checagem TypeScript + bundle Vite
cd src-tauri && cargo fmt --check && cargo clippy -- -D warnings && cargo test
npm run tauri build    # pacotes de distribuição
```

## Como adicionar um comando Tauri
1. Implemente a função em `src-tauri/src/commands/mod.rs` (ou `commands/advanced.rs`) retornando `Result<T, String>`.
2. Registre em `tauri::generate_handler![]` em `src-tauri/src/lib.rs`.
3. Exponha em `src/lib/tauri.ts`.
4. Use na página correspondente e adicione teste em `src-tauri/src/tests.rs` quando tocar regras de dados.

## Como criar uma migração
1. Crie `src-tauri/migrations/000N_descricao.sql` idempotente quando possível.
2. Aplique em `db.rs` com verificação de versão em `schema_metadata`.
3. Faça backup antes de migrações destrutivas e teste com banco de exemplo.

## Qualidade e CI
Workflows em `.github/workflows/ci.yml` (build frontend, fmt, clippy, testes) e `release.yml` (matriz Linux/Windows/macOS/Android preparada).
