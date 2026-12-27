# Exportação e importação de dados

## Formatos de exportação

| Formato | Comando | Observações |
|---|---|---|
| CSV | `export_csv`, `export_csv_opts` | Delimitador configurável (`,` `;` `|` tab), UTF-8 com BOM opcional, cabeçalho opcional, RFC 4180 |
| TSV | `export_tsv` | Tabulação como separador |
| XLSX | `export_xlsx` | Arquivo XLSX real gerado com `rust_xlsxwriter` |
| ODS | `export_ods` | Pacote ZIP ODF real (`mimetype`, `content.xml`, `META-INF/manifest.xml`) |
| JSON | `export_json` | Array de objetos com nomes de campos |
| PDF | `export_pdf` | Relatório tabular simples (até 60 linhas) com `printpdf` |
| Pacote de workspace | `export_workspace` | ZIP com `manifest.json` (versão do esquema, data, contagem e SHA-256 por tabela), `schema.sql` e `data/<tabela>.json` |

Módulos exportáveis: `contacts`, `companies`, `leads`, `opportunities`, `activities`, `tasks`, `products`.

### Exportação cirúrgica

A interface de Relatórios permite escolher o módulo e o formato. A seleção de campos e filtros por coluna está exposta nos comandos de relatório (`report_query` com intervalo de datas) e nos relatórios agregados; a seleção livre de colunas por planilha é roadmap (ver LIMITACOES.md).

## Importação

Formatos: CSV, TSV, XLSX, XLS, ODS (via `calamine`).

Fluxo na tela Configurações:

1. Escolher entidade de destino (contatos, empresas, leads).
2. Selecionar arquivo → `import_preview` lê cabeçalhos e até 10 linhas para pré-visualização; exibe total de linhas.
3. Confirmação explícita → `import_data` executa em transação única.
4. Mapeamento automático por nome de cabeçalho:
   - Contatos: `full_name`, `preferred_name`, `cpf`, `job_title`, `origin`, `segment`, `status`, `notes`, `email`, `phone`
   - Empresas: `legal_name`, `trade_name`, `cnpj`, `segment`, `city`, `state`, `status`, `notes`
   - Leads: `title`, `origin`, `owner`, `status`, `estimated_value`
5. Duplicidades: contatos por CPF e empresas por CNPJ. Sem atualização: registro ignorado. Com "Atualizar existentes": atualiza campos preenchidos.
6. Resultado: `importados`, `ignorados`, `rejeitados` + motivos por linha (ex.: nome obrigatório ausente). Registro em `import_jobs`.

Validações: linhas sem campo obrigatório são rejeitadas com motivo; números aceitam vírgula ou ponto decimal; o restante é gravado como texto.
