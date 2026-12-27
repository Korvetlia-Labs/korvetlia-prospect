# ADR 0002 — Offline-first sem rede

## Contexto
Requisito inegociável: operar sem internet, sem telemetria, sem CDN.

## Decisão
Todos os recursos empacotados; nenhuma chamada de rede no código do app; CSP restritiva; fontes do sistema.

## Consequências
- Funciona em ambientes isolados.
- Atualizações são responsabilidade do instalador.
- Sincronização futura exigirá camada explícita e opcional.
