# Solução de problemas

| Sintoma | Causa provável | Solução |
|---|---|---|
| Aplicativo não abre no Linux | Falta WebKitGTK 4.1 | Instale `libwebkit2gtk-4.1-0` (Debian/Ubuntu/Mint) ou equivalente |
| Erro ao restaurar backup | Arquivo inválido/corrompido | Use backup gerado pelo próprio app; verifique integridade em Configurações |
| Importação rejeitou linhas | Campo obrigatório vazio ou cabeçalho diferente | Confira cabeçalhos esperados em EXPORTACAO_IMPORTACAO.md |
| XML/ODS não abre no LibreOffice | Arquivo incompleto | Reexporte; o ODS gerado é mínimo (apenas `content.xml` e manifesto) |
| PDF com poucas linhas | Limite de 60 linhas | Use XLSX/ODS/CSV para volumes maiores |
| Dados não aparecem após reinstalar | Diretório de dados preservado? | O banco fica em `app_data_dir`; reinstalações que preservam dados mantêm o arquivo |
| Pesquisa não encontra registro antigo | Índice FTS só é populado para contatos criados/editados pelo app | Reabra o contato e salve para indexar |
