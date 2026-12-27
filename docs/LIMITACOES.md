# Limitações conhecidas da v1.0.0

- Linux x86_64 foi compilado, executado e validado localmente. Windows x86_64 e macOS arm64 foram compilados no CI e publicados, mas não testados em dispositivo. Android, iOS, Linux ARM64, Windows ARM64 e macOS Intel não têm artefatos nesta release.
- Sem criptografia de banco e sem senha local.
- Sem anexos.
- Sem backup automático agendado (manual + retenção).
- Exportação cirúrgica por coluna/filtro arbitrário na UI é parcial: relatórios agregados + filtro de data + escolha de módulo e formato.
- Sem UI de campos personalizados nos formulários de entidades (CRUD de definições existe; valores via comandos).
- Sem UI de tags por entidade (comandos existem).
- Relatórios salvos/filtros salvos sem UI.
- PDF de propostas com identidade corporativa é roadmap.
- Sem sincronização entre dispositivos.
