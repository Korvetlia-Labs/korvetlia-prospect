# ADR 0003 — Exportação real em formatos abertos

## Contexto
Exportar dados é requisito crítico; arquivos renomeados não servem.

## Decisão
Gerar XLSX real (`rust_xlsxwriter`), ODS real (ZIP ODF mínimo), CSV/TSV com opções de delimitador/BOM, JSON, PDF (`printpdf`) e pacote de workspace ZIP com manifesto e SHA-256.

## Consequências
- Arquivos abrem em Excel/LibreOffice.
- ODS atual é mínimo (sem estilos); evolução pode adicionar `styles.xml` e metadados.
