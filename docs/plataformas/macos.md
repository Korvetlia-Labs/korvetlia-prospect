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
Compilado em CI (runner `macos-latest`, arm64) e publicado na v1.0.0 como `.dmg`. Não testado em dispositivo macOS; sem assinatura Developer ID/notarização (credenciais indisponíveis). Build Intel x86_64 não gerado.
