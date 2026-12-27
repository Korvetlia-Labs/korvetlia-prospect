# Instalação — visão detalhada

## Linux
- AppImage: `chmod +x korvetlia-prospect_1.0.0_amd64.AppImage && ./korvetlia-prospect_1.0.0_amd64.AppImage`
- deb: `sudo dpkg -i korvetlia-prospect_1.0.0_amd64.deb`
- rpm: `sudo rpm -i korvetlia-prospect-1.0.0-1.x86_64.rpm`
- Dependências de runtime: WebKitGTK 4.1, GTK 3.
- Dados em `~/.local/share/com.korvetlia.prospect/` (preservados ao desinstalar).
- Desinstalação: `sudo apt remove korvetlia-prospect` (deb) ou remova o arquivo AppImage.

## Windows / macOS / Android / iOS
Consulte `docs/plataformas/*.md` e `PLATFORM_SUPPORT.md` para o status real de cada alvo.
