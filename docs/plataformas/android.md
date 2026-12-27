# Android (preparado — aguardando SDK/runners)

## Requisitos
- Android Studio/SDK, NDK, JDK 17.
- Rust targets Android e `npm run tauri android init`.

## Build
```bash
npm run tauri android init
npm run tauri android build -- --apk
```
Saída em `src-tauri/gen/android/app/build/outputs/apk/` (APK) e `.aab`.

## Dados
Armazenamento privado do aplicativo (SQLite gerenciado pelo backend Rust; sem permissões extras de armazenamento).

## Interface
Mesma base React com layout responsivo: navegação inferior, formulários empilhados, Kanban com rolagem horizontal e seletor acessível de etapa.

## Status
Projeto apto à toolchain Tauri 2 mobile; não inicializado/compilado/testado nesta execução (sem SDK Android no ambiente). Workflow preparado.
