# Linux

## Instalação (x86_64, validado)
- AppImage, `.deb`, `.rpm` ou `.tar.gz` da release v1.0.0.
- Dependências de runtime: `libwebkit2gtk-4.1-0`, GTK 3 (presentes em Mint/Ubuntu/Debian atuais).

## Dados
`~/.local/share/com.korvetlia.prospect/korvetlia-prospect.db` e backups em `.../backups/` (se usar o padrão).

## Atualização
Instale o novo pacote por cima; o banco no diretório do usuário é preservado.

## Desinstalação
Remova o pacote/aplicativo. Os dados do usuário não são apagados automaticamente.

## Problemas
- AppImage não executa: verifique permissão de execução e instale WebKitGTK 4.1.
- ARM64: aguardando runner ARM para build/validação.
