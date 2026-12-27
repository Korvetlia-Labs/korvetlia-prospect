# Arquitetura — Korvetlia Prospect

- Frontend: React + TypeScript + Vite + Tailwind CSS.
- Backend: Rust + Tauri 2 commands.
- Persistência: SQLite (rusqlite, bundled), WAL, foreign keys.
- Camadas: comandos Tauri -> repos (SQL) -> SQLite. Frontend invoca comandos tipados via @tauri-apps/api.

Módulos: contatos, empresas, leads, pipelines/etapas, oportunidades, atividades, tarefas, tags, produtos, propostas, dashboard, pesquisa global, exportação/importação, backup.
