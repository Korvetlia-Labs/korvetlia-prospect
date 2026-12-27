# Relatórios e metodologia de cálculo

Todos os relatórios usam dados reais do banco local (`report_query`, `dashboard_stats`). O filtro de período (`date_from`, `date_to`) é aplicado sobre `created_at` (ISO UTC), exceto onde indicado.

| Relatório | Tipo (`report_query`) | Campos | Metodologia |
|---|---|---|---|
| Painel | `dashboard_stats` | contadores, valores, taxa | Contagens diretas e somas; taxa de conversão = ganhos / (ganhos + perdidos) × 100 |
| Leads por origem | `leads_by_origin` | label, value | Agrupamento por `origin`, contagem |
| Leads por status | `leads_by_status` | label, value | Agrupamento por `status`, contagem |
| Conversão de leads | `leads_conversion` | total, converted, conversion_rate | `converted` = status `converted`; taxa = converted/total × 100 |
| Oportunidades por etapa | `opportunities_by_stage` | label, count, value, weighted | Soma de `estimated_value` e `weighted_value` por etapa |
| Oportunidades por responsável | `opportunities_by_owner` | label, count, value, won | Agrupamento por `owner`; `won` = soma das ganhas |
| Oportunidades ganhas | `won_opportunities` | title, owner, value, close_date | `status='won'` |
| Oportunidades perdidas | `lost_opportunities` | title, loss_reason, value, close_date | `status='lost'` |
| Motivos de perda | `loss_reasons` | label, value | Agrupamento de `loss_reason` em perdidas |
| Atividades por período | `activities_by_period` | label, value | Agrupamento por dia de `COALESCE(scheduled_at, created_at)` |
| Atividades por responsável | `activities_by_owner` | label, value | Agrupamento por `owner` |
| Follow-ups pendentes | `followups_pending` | title, owner, scheduled_at | `status='pending'` e tipos `followup/call/email/meeting/whatsapp/visit` |
| Follow-ups atrasados | `followups_overdue` | title, owner, scheduled_at | Pendentes com `scheduled_at < agora` (não usa filtro de período) |
| Clientes ativos | `clients_active` | name, city, origin, updated_at | `contacts.status='active'` |
| Clientes inativos | `clients_inactive` | name, city, updated_at | `contacts.status='inactive'` |
| Carteira / clientes | `customers` | name, city, status, owner, created_at | Todos os contatos no período |
| Evolução mensal | `monthly_evolution` | month, count, won_value | Agrupa por `substr(created_at,1,7)`; `won_value` = soma ganha |
| Produtos associados | `products_associated` | name, count, total | `opportunity_products` agrupados por produto |
| Propostas emitidas | `proposals_issued` | number, status, total, issue_date | Filtro por `issue_date` |

## Explicação na interface

A tela de Relatórios exibe nota metodológica sobre o filtro de data. O painel distingue **valor do pipeline** (estimado das oportunidades abertas), **valor ponderado** (`estimado × probabilidade / 100`) e **negócios ganhos** (valor fechado), sem confundir previsão com receita recebida.

## Limitações

- Filtros combinados adicionais (vendedor, segmento, origem) por consulta são roadmap; hoje existem via filtros de tela nas listagens.
- Salvamento de relatórios (`saved_reports`) e filtros salvos (`saved_filters`) possuem tabela, sem UI na v1.0.0.
