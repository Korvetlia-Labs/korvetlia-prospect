# Manual do usuário — Korvetlia Prospect

## 1. Instalação e primeiro início

1. Baixe o pacote da sua plataforma em https://github.com/Korvetlia-Labs/korvetlia-prospect/releases (na v1.0.0: Linux x86_64 AppImage/deb/rpm/tar.gz).
2. Instale/execute conforme `INSTALLATION.md`.
3. Ao abrir pela primeira vez, o aplicativo cria automaticamente o banco SQLite no diretório de dados do usuário e o workspace "default".
4. O tema inicia escuro; o botão de sol/lua no cabeçalho alterna para claro.

## 2. Navegação

- **Desktop**: barra lateral recolhível; botão "« Recolher". Cabeçalho com pesquisa global e alternador de tema.
- **Mobile**: menu hambúrguer e barra inferior com Painel, Contatos, Negócios, Tarefas e Mais.
- **Pesquisa global**: digite no topo e pressione Enter; resultados via FTS5 (contatos indexados).

## 3. Painel

Exibe indicadores calculados do banco: contatos, leads (total/novos/qualificados), clientes ativos, empresas, oportunidades (abertas/ganhas/perdidas), atividades e tarefas (pendentes/atrasadas), valor do pipeline, valor ponderado (`estimado × probabilidade / 100`), negócios ganhos e taxa de conversão. Gráficos: oportunidades por etapa, leads por origem, evolução mensal e motivos de perda. Sem dados, mostra estado vazio informativo.

## 4. Contatos

- **Novo**: botão "Novo"; campos: nome completo (obrigatório), nome preferencial, CPF opcional, cargo, e-mail, telefone/WhatsApp, origem, segmento, status (ativo, inativo, potencial, perdido, arquivado), etiquetas (separadas por vírgula), próximo contato, observações.
- **Pesquisa e filtro**: campo de busca (nome, CPF, e-mail, telefone, origem) e filtro de status.
- **Editar/Excluir**: ícones na linha; exclusão pede confirmação.
- **Duplicidades**: botão "Duplicidades" agrupa contatos por CPF, e-mail e telefone iguais; a decisão de mesclar/corrigir é do usuário.
- Etiquetas são criadas automaticamente se não existirem.

## 5. Empresas

Cadastro independente com razão social (obrigatória), nome fantasia, CNPJ, segmento, cidade, estado, telefone, e-mail, status e observações. Permite vincular contatos pelo campo `company_id` (comando de backend) e visualizar histórico via timeline.

## 6. Leads e prospecção

- Campos: título (obrigatório), origem, campanha, responsável, status (Novo, Contatado, Qualificado, Nutrição, Convertido, Desqualificado), temperatura, valor estimado, probabilidade, próximo passo, motivo de desqualificação, observações.
- Visualizações **Tabela** e **Kanban** (colunas por status; mover pelo seletor acessível no cartão).
- Ação **Converter** altera o status para `converted`.

## 7. Funis (pipelines)

- O funil padrão "Funil Comercial" é criado automaticamente com 10 etapas.
- Criar novos funis, adicionar/editar/excluir etapas com ordem e probabilidade padrão.
- Excluir um funil remove também suas oportunidades (cascade) — confirme com cuidado.

## 8. Oportunidades

- Campos: título, funil, etapa, valor estimado, probabilidade, previsão de fechamento, responsável, origem, concorrentes, próxima ação, observações, motivo de perda.
- **Valor ponderado** é calculado no backend: `estimado × probabilidade / 100`.
- Visualizações Tabela e **Kanban** com arrastar e soltar (desktop) e seletor de etapa (teclado/mobile).
- Ações: marcar como **ganho** ou **perdido** (move para a etapa "Ganho"/"Perdido" quando existir e grava `close_date`), duplicar, editar, excluir com confirmação.
- Seletor de etapa gera histórico via data de atualização/auditoria.

## 9. Carteira de clientes

Tela "Carteira" agrupa contatos por classificação (potenciais, ativos, inativos, perdidos, arquivados), com contadores e filtros.

## 10. Atividades, tarefas e agenda

- **Atividades**: tipo (ligação, e-mail, mensagem, WhatsApp, reunião, visita, apresentação, demonstração, proposta, follow-up, anotação, tarefa, outro), título, status (pendente, concluída, cancelada), data agendada, duração, resultado, próxima ação, observações.
- **Tarefas**: título, prioridade (baixa, média, alta, urgente), status, prazo, recorrência (campo), observações.
- **Agenda**: visões diária, semanal e mensal com navegação anterior/hoje/próximo; concluir/reabrir tarefas e atividades com um clique. Atrasos são calculados comparando data agendada/prazo com o momento atual (UTC).
- Notificações locais: plugin Tauri de notificação está registrado; o agendamento de lembretes automáticos é roadmap.

## 11. Produtos e propostas

- **Produtos/serviços**: nome, código, SKU, categoria, unidade, preço, moeda, ativo, observações.
- **Propostas**: número, status, total, emissão, validade, condições, observações.

## 12. Etiquetas e campos personalizados

- **Etiquetas**: criar/excluir; vinculáveis a entidades via comando `entity_tags_set`.
- **Campos personalizados**: definir por entidade (contato, empresa, lead, oportunidade, atividade, tarefa, produto, proposta) com tipo (texto, número, data, moeda, booleano, lista) e opções. Valores podem ser lidos/gravados via comandos `custom_field_values_get/set`.

## 13. Relatórios e exportação

- Selecione o relatório e o intervalo de datas (De/Até) e clique Atualizar. Veja a metodologia em `docs/RELATORIOS.md`.
- Exportação por módulo em CSV (com opções de delimitador, BOM e cabeçalho), TSV, XLSX, ODS, JSON e PDF.
- **Exportar workspace completo (ZIP)**: gera pacote com `manifest.json` (hashes SHA-256), `schema.sql` e `data/<tabela>.json`.

## 14. Importação

Em Configurações → Importação: escolha entidade, selecione CSV/TSV/XLSX/XLS/ODS, confira a pré-visualização e os cabeçalhos reconhecidos, marque ou não "atualizar existentes" e confirme. O resultado mostra importados, ignorados e rejeitados com motivos.

## 15. Backup e restauração

Em Configurações: o diretório padrão de backups é sugerido automaticamente. Crie backup, liste, aplique retenção (manter últimos N) e restaure. Também há "Verificar integridade" do banco.

## 16. Segurança e privacidade

Dados 100% locais, sem nuvem, sem telemetria. Não há criptografia de banco na v1.0.0 — proteja o dispositivo e o diretório de backups.

## 17. Configurações e temas

Tema escuro (padrão) e claro, persistido localmente. Não há tela de autenticação na v1.0.0.

## 18. Solução de problemas

Consulte `docs/SOLUCAO_PROBLEMAS.md`.
