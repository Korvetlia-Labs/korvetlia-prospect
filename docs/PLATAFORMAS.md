# Guia de plataformas

## Linux

- Instalação: AppImage (`chmod +x` e execute), `.deb` (`sudo dpkg -i`), `.rpm` (`sudo rpm -i`) ou `tar.gz`.
- Dados: `~/.local/share/com.korvetlia.prospect/korvetlia-prospect.db`.
- Dependências: WebKitGTK 4.1, GTK 3.
- Desinstalação: remova o pacote; os dados do usuário permanecem.
- Validado neste ambiente: build, execução, criação do banco, testes Rust.

## Windows

- Formatos previstos: `.exe` (NSIS) e `.msi`.
- Dados: `%APPDATA%\com.korvetlia.prospect\`.
- Requer WebView2 (instalador do Tauri instala se ausente).
- **Status**: **compilado em CI** (workflow Release, runner windows-latest): `Korvetlia.Prospect_1.0.0_x64-setup.exe` e `Korvetlia.Prospect_1.0.0_x64_en-US.msi` publicados na v1.0.0. Não instalado/testado em dispositivo Windows.

## macOS

- Formatos previstos: `.dmg`/`.app` (arm64 e x86_64).
- Dados: `~/Library/Application Support/com.korvetlia.prospect/`.
- Assinatura/notarização exigem certificados Apple.
- **Status**: **compilado em CI** (runner macos-latest, arm64): `Korvetlia.Prospect_1.0.0_aarch64.dmg` publicado na v1.0.0. Sem assinatura/notarização e sem teste em dispositivo. Build Intel x86_64 não gerado.

## Android

- Formatos: APK/AAB via `tauri android`.
- Dados: diretório privado do aplicativo.
- Requer Android SDK/NDK, JDK 17 e `tauri android init`.
- **Status**: projeto preparado para toolchain Tauri 2 mobile; build depende de runner com SDK Android; não validado em dispositivo neste ambiente.

## iOS

- Requer macOS + Xcode, conta Apple e certificados/provisionamento.
- **Status**: preparado para toolchain Tauri 2 mobile; não compilado nem assinado neste ambiente.
