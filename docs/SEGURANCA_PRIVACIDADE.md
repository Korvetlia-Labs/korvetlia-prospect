# Segurança e privacidade

- **Armazenamento local**: dados no dispositivo do usuário, sem servidor, sem conta, sem telemetria.
- **SQL injection**: todas as consultas usam placeholders; não há execução de SQL vindo da interface.
- **CSP**: definida em `src-tauri/tauri.conf.json`.
- **Permissões Tauri**: capabilities em `src-tauri/capabilities/default.json` (apenas plugins necessários: dialog, fs, notification, opener).
- **Anexos**: não implementados na v1.0.0.
- **Criptografia**: não há criptografia do banco por padrão. Não há senha local na v1.0.0. A ausência de criptografia é declarada abertamente.
- **LGPD**: exportação integral (`export_workspace`), exclusão, registro de operações (`audit_events`), transparência e controle de backups.
- **Backup**: arquivos `.db` não criptografados; proteja o diretório escolhido.
