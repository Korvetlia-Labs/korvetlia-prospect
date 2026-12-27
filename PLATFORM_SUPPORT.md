# Matriz de suporte de plataformas — v1.0.0

Legenda de status:
1. **Suportado e validado** — compilado, executado e testado neste ambiente.
2. **Compilado, não validado integralmente** — artefato gerado, faltam testes reais.
3. **Aguardando ambiente/credenciais** — workflow preparado; depende de runner, SDK ou certificado.
4. **Não suportado** — incompatibilidade técnica.

| Sistema | Versão mínima | Arquitetura | Toolchain | Distribuição | Build | Testes | Instalação/Execução | Persistência | Status |
|---|---|---|---|---|---|---|---|---|---|
| Linux (Mint/Ubuntu/Debian) | WebKitGTK 4.1 | x86_64 | Rust stable + Node 22 + Tauri 2 | AppImage, deb, rpm, tar.gz | Compilado localmente | Testes Rust (9) + execução + banco criado | AppImage executado localmente | SQLite criado em `~/.local/share/com.korvetlia.prospect` | **1 — Suportado e validado (x86_64)** |
| Linux ARM64 | — | aarch64 | Cross-compile/runner ARM | deb/rpm/AppImage | Não compilado | Não executado | — | — | **3 — Aguardando runner ARM** |
| Windows | Windows 10/11 | x86_64 | Rust stable + MSVC + Node 22 | NSIS `.exe`, `.msi` | **Compilado em CI (Release v1.0.0)** | Pendente teste real em Windows | Não testado em dispositivo | Não testado | **2 — Compilado, não validado integralmente** |
| Windows ARM64 | Windows 11 | arm64 | Rust stable + MSVC ARM | `.exe`/`.msi` | Workflow preparado | Pendente | Pendente | Pendente | **3 — Aguardando runner/validação** |
| macOS (Apple Silicon) | versões suportadas pela toolchain | arm64 | Xcode + Rust + Node | `.dmg` | **Compilado em CI (Release v1.0.0)** | Pendente teste real | Não testado em dispositivo | Não testado | **2 — Compilado, não validado integralmente** |
| macOS (Intel) | — | x86_64 | Xcode + Rust + Node | `.dmg` | Não compilado | Pendente | — | — | **3 — Aguardando build x86_64** |
| Android | Android 7+ (alvo Tauri 2) | arm64-v8a, armeabi-v7a, x86_64 | Android SDK/NDK + JDK 17 + Rust targets | APK/AAB | Projeto preparado para `tauri android`; workflow preparado | Pendente SDK/emulador | Pendente | Pendente | **3 — Aguardando SDK Android/runner** |
| iOS | iOS suportado pelo Xcode atual | arm64 | macOS + Xcode + conta Apple | IPA/App Store | Projeto preparado para `tauri ios`; workflow preparado | Pendente | Pendente | Pendente | **3 — Aguardando macOS/Xcode/credenciais** |

## Observações honestas

- **Linux x86_64** foi compilado, executado e validado neste ambiente (testes Rust + execução + banco).
- **Windows x86_64** (EXE e MSI) e **macOS arm64** (DMG) foram compilados pelo workflow Release no GitHub Actions e publicados na release v1.0.0; não foram instalados nem executados em máquina/dispositivo real, e o DMG não é assinado/notarizado.
- O layout é responsivo (navegação inferior no mobile, tabelas com rolagem, formulários empilhados), mas builds Android/iOS não foram executados aqui, portanto a experiência mobile real não está validada em dispositivo.
- Nenhuma loja de aplicativos foi publicada.
- Os workflows em `.github/workflows/` automatizam builds multiplataforma quando runners/credenciais estiverem disponíveis.
