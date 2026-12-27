# ADR 0005 — Multiplataforma e adaptação mobile

## Contexto
Produto deve rodar em Linux, Windows, macOS, Android e iOS com experiência adequada ao dispositivo.

## Decisão
Base única Tauri 2 + React. Layout responsivo: sidebar recolhível no desktop, navegação inferior no mobile, tabelas com rolagem horizontal, formulários empilhados. Workflows de CI por plataforma.

## Consequências
- Código compartilhado.
- Builds por plataforma exigem runners e toolchains específicos (documentado em PLATFORM_SUPPORT.md).
