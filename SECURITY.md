# Segurança — Korvetlia Prospect

- Dados armazenados localmente em SQLite (app_data_dir).
- Queries parametrizadas (sem SQL injection).
- CSP definida no tauri.conf.json.
- Sem telemetria, analytics ou rede obrigatória.
- Para reportar vulnerabilidades, abra issue privada ou entre em contato com os mantenedores.

## Limitações
- Sem criptografia do banco por padrão (proteção por senha opcional não implementada nesta versão).
- Backups em texto/SQLite não criptografados; proteja o diretório de backups.
EOF