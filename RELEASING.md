# Publicação de releases — Korvetlia Prospect

1. Atualizar versão em `package.json`, `src-tauri/Cargo.toml`, `tauri.conf.json`.
2. Atualizar `CHANGELOG.md`.
3. Commit e push.
4. Criar tag `vX.Y.Z` e push.
5. Workflow `release.yml` compila Linux e anexa artefatos.
6. Para outros alvos, usar runners apropriados.
7. Publicar notas de versão com checksums.
EOF