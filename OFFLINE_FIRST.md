# Offline-first

O Korvetlia Prospect funciona integralmente sem internet:
- Sem APIs remotas, CDN, fontes remotas, analytics ou telemetria.
- Todos os recursos (ícones, estilos, logos) são empacotados localmente.
- Abertura, CRUD, pesquisa (FTS5 local), relatórios, importação/exportação, backup e restauração operam offline.
- CSP restritiva em `src-tauri/tauri.conf.json`.
- Sem sincronização obrigatória entre dispositivos na v1.0.0; camadas de dados isoladas para evolução futura.
