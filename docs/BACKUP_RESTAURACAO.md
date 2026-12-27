# Backup e restauração

## Onde ficam os dados

`app_data_dir/korvetlia-prospect.db` (veja DATABASE.md para cada sistema). Nunca dentro do diretório de instalação.

## Backup

- Manual: Configurações → escolher diretório (padrão: `<app_data_dir>/backups`) → **Criar backup**.
- Mecanismo: `VACUUM INTO` gera cópia consistente mesmo com o banco em uso (WAL).
- Nome: `korvetlia-prospect-backup-<timestamp ISO>.db`.
- Retenção: informe "manter últimos N" e clique **Aplicar retenção** (`backup_prune`).

## Restauração

1. Escolha o backup na lista e clique **Restaurar**.
2. O backend valida `PRAGMA integrity_check` no arquivo.
3. A cópia é feita via `rusqlite::backup::Backup` para o banco ativo (substitui os dados atuais).
4. Os dados passam a valer imediatamente; recomenda-se fechar e reabrir o aplicativo.

## Verificação de integridade

Configurações → **Verificar integridade** executa `PRAGMA integrity_check` + `pragma_foreign_key_check`.

## Backup automático

A v1.0.0 oferece backup manual e retenção; backup automático agendado é roadmap (pode ser automatizado por script chamando o diretório de backups periodicamente).
