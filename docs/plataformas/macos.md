# macOS (preparado — aguardando runner Apple)

## Requisitos
- macOS com Xcode e Command Line Tools, Rust, Node.
- Certificados Apple + notarização para distribuição pública sem avisos do Gatekeeper.

## Build
```bash
npm install
npm run tauri build -- --target universal-apple-darwin
```
Gera `.app` e `.dmg` em `src-tauri/target/universal-apple-darwin/release/bundle/`.

## Dados
`~/Library/Application Support/com.korvetlia.prospect/korvetlia-prospect.db`.

## Status
Workflow preparado (runner `macos-latest`); não executado neste ambiente Linux. Assinatura/notarização dependem de credenciais indisponíveis.
