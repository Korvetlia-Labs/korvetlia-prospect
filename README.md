# Korvetlia Prospect

<p align="center">
  <img src="assets/brand/original/logo-full.png" alt="Korvetlia Prospect" width="420">
</p>

CRM comercial **offline-first**, nativo, instalável e executável em desktop e mobile (Tauri 2). Gerencia o ciclo comercial completo — contatos, empresas, leads, funis, oportunidades, carteira de clientes, atividades, tarefas, agenda, produtos, propostas, etiquetas, campos personalizados, relatórios e exportação/importação de dados — sem internet, sem servidor, sem conta e sem assinatura.

- Licença: **MIT** (ver `LICENSE`)
- Versão: **1.0.0** — artefatos publicados: Linux x86_64 (AppImage, DEB, RPM, tar.gz — validado), Windows x86_64 (EXE, MSI — compilado em CI), macOS arm64 (DMG — compilado em CI). Ver [PLATFORM_SUPPORT.md](PLATFORM_SUPPORT.md).
- Website: https://korvetlia-labs.github.io/korvetlia-prospect-website/
- Release: https://github.com/Korvetlia-Labs/korvetlia-prospect/releases/tag/v1.0.0

## Funcionalidades

| Módulo | O que faz |
|---|---|
| Painel | Indicadores reais (contatos, leads, clientes, empresas, oportunidades, pipeline, valor ponderado, ganhos, atividades, tarefas) e gráficos (etapas, origem, evolução mensal, motivos de perda) |
| Contatos | CRUD, múltiplos e-mails/telefones, etiquetas, status, busca, detecção de duplicidades por CPF/e-mail/telefone |
| Empresas | CRUD independente com dados cadastrais e vínculo a contatos |
| Leads | Prospecção com status, origem, campanha, temperatura, valor, probabilidade, tabela e Kanban, conversão |
| Funis | Pipelines configuráveis, etapas com ordem e probabilidade, funil padrão com 10 etapas |
| Oportunidades | Valor estimado, probabilidade, valor ponderado (`estimado × probabilidade / 100`), Kanban com arrastar e soltar + seletor acessível, ganho/perdido/duplicar |
| Carteira | Visão separada de clientes potenciais, ativos, inativos, perdidos e arquivados |
| Atividades | Tipos variados, vínculos com contato/empresa/lead/oportunidade, status e resultado |
| Tarefas e Agenda | Prioridades, prazos, visões diária/semanal/mensal, conclusão rápida |
| Produtos e Propostas | Catálogo comercial e registro de propostas |
| Etiquetas e Campos personalizados | Tags e definições de campos por entidade (texto, número, data, moeda, booleano, lista) |
| Relatórios | 18 relatórios agregados + painel; exportação CSV (com opções), TSV, XLSX, ODS, JSON, PDF e ZIP do workspace (manifesto + SHA-256) |
| Importação | CSV, TSV, XLSX, XLS e ODS com pré-visualização, mapeamento automático, duplicidades e transação atômica |
| Backup | Backup via `VACUUM INTO`, retenção, restauração validada (`integrity_check` + API de backup SQLite), verificação de integridade |
| Pesquisa | Pesquisa global com SQLite FTS5 |
| Interface | Temas escuro (padrão) e claro, layout responsivo com navegação inferior no mobile, acessibilidade por teclado |

## Documentação

- **Manual do usuário**: [docs/MANUAL_USUARIO.md](docs/MANUAL_USUARIO.md)
- **Arquitetura**: [ARCHITECTURE.md](ARCHITECTURE.md) e [docs/ARQUITETURA.md](docs/ARQUITETURA.md)
- **Banco de dados**: [DATABASE.md](DATABASE.md) e [docs/DATABASE.md](docs/DATABASE.md) (diagrama ER e campos)
- **Exportação e importação**: [docs/EXPORTACAO_IMPORTACAO.md](docs/EXPORTACAO_IMPORTACAO.md)
- **Relatórios e metodologia**: [docs/RELATORIOS.md](docs/RELATORIOS.md)
- **Backup e restauração**: [docs/BACKUP_RESTAURACAO.md](docs/BACKUP_RESTAURACAO.md)
- **Offline-first**: [OFFLINE_FIRST.md](OFFLINE_FIRST.md)
- **Plataformas e matriz de suporte**: [PLATFORM_SUPPORT.md](PLATFORM_SUPPORT.md) e [docs/plataformas/](docs/plataformas/)
- **Instalação**: [docs/INSTALACAO.md](docs/INSTALACAO.md) e [docs/INSTALLATION.md](docs/INSTALATION.md)
- **Compilação**: [BUILDING.md](BUILDING.md)
- **Testes**: [TESTING.md](TESTING.md)
- **Desenvolvimento e manutenção**: [docs/DESENVOLVIMENTO.md](docs/DESENVOLVIMENTO.md)
- **Publicação de releases**: [RELEASING.md](RELEASING.md)
- **Segurança e privacidade**: [SECURITY.md](SECURITY.md), [PRIVACY.md](PRIVACY.md) e [docs/SEGURANCA_PRIVACIDADE.md](docs/SEGURANCA_PRIVACIDADE.md)
- **Solução de problemas**: [docs/SOLUCAO_PROBLEMAS.md](docs/SOLUCAO_PROBLEMAS.md)
- **Limitações conhecidas**: [docs/LIMITACOES.md](docs/LIMITACOES.md)
- **ADRs**: [docs/adr/](docs/adr/)
- **Avisos de terceiros**: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
- **Contribuição / conduta / suporte**: [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SUPPORT.md](SUPPORT.md)
- **Changelog**: [CHANGELOG.md](CHANGELOG.md)

## Desenvolvimento

```bash
npm install
npm run tauri dev     # aplicativo em desenvolvimento
npm run build         # TypeScript + Vite
npm run tauri build   # instaladores
cd src-tauri && cargo test && cargo clippy
```

## Licenciamento

Este projeto é distribuído sob a licença MIT. Consulte o arquivo `LICENSE`.

### ☕ Apoie meus projetos

Gostou do meu trabalho? Sua contribuição ajuda a manter e desenvolver softwares, aplicativos, ferramentas digitais e projetos open source.

<a href="https://www.buymeacoffee.com/jonathandebrito" target="_blank"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" style="height: 60px !important;width: 217px !important;" ></a>

<a href="https://botapix.com/s/jonathandebrito" target="_blank"><img src="./assets/support/pix.png" alt="Apoie com um Pix" style="height: 60px !important; width: 217px !important;" ></a>
