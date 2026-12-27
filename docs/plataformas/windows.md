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
Workflow de release preparado com runner `windows-latest`; ainda não compilado/validado nesta execução.
