# Windows (preparado — aguardando runner/validação)

## Requisitos
- Windows 10/11 x86_64 (ARM64 conforme suporte da toolchain MSVC).
- WebView2 Runtime.

## Build
```powershell
npm install
npm run tauri build
```
Gera instaladores em `src-tauri\target\release\bundle\` (`.msi` e `.exe` NSIS).

## Dados
`%APPDATA%\com.korvetlia.prospect\korvetlia-prospect.db`.

## Instalação/desinstalação
Use o instalador gerado; a desinstalação não remove automaticamente os dados do usuário.

## Status
Compilado em CI pelo workflow Release (runner `windows-latest`) e publicado na v1.0.0: instalador NSIS `.exe` e `.msi`. Instalação, execução, atualização e desinstalação ainda não foram validadas em dispositivo Windows.
