# Changelog — Korvetlia Prospect

## [1.0.0] — 2026-12-27

### Adicionado
- Aplicativo Tauri 2 (Rust + React/TypeScript) com SQLite local (WAL, foreign keys, FTS5).
- Módulos: painel com gráficos (ECharts), contatos (múltiplos métodos, etiquetas, duplicidades), empresas, leads (tabela + Kanban), funis e etapas configuráveis, oportunidades (valor ponderado, Kanban com arrastar e soltar + seletor acessível, ganho/perdido/duplicar), carteira de clientes, atividades, tarefas, agenda diária/semanal/mensal, produtos, propostas, etiquetas e campos personalizados.
- 18 relatórios agregados com metodologia documentada.
- Exportação CSV (delimitador, BOM e cabeçalho opcionais), TSV, XLSX real, ODS real, JSON, PDF e pacote ZIP do workspace com manifesto e hashes SHA-256.
- Importação CSV/TSV/XLSX/XLS/ODS com pré-visualização, mapeamento automático, detecção de duplicidades e transação atômica.
- Backup via `VACUUM INTO`, retenção, restauração validada e verificação de integridade.
- Pesquisa global com FTS5.
- Interface responsiva com temas escuro/claro e navegação inferior mobile.
- Licença MIT, documentação técnica/funcional completa, ADRs e website institucional Astro.
- CI (frontend, Rust, fmt, clippy, testes, matriz de build) e workflow de release.
- 9 testes Rust de integridade e regras de dados.

### Plataformas
- Linux x86_64: AppImage, DEB, RPM e tar.gz — compilado e validado localmente (execução, banco SQLite, testes Rust).
- Windows x86_64: EXE (NSIS) e MSI — compilados no CI (Release v1.0.0); não testados em dispositivo.
- macOS arm64: DMG — compilado no CI (Release v1.0.0); não testado em dispositivo; sem assinatura/notarização.
- Android e iOS: preparados em toolchain/workflow `mobile.yml`; aguardando SDK/runners/credenciais (ver PLATFORM_SUPPORT.md).
