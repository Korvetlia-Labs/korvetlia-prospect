# Compilação — Korvetlia Prospect

## Requisitos comuns
- Node.js 20+ (testado com 22.12) e npm
- Rust stable (testado com 1.101) com `rustfmt` e `clippy`
- Tauri CLI 2 (`@tauri-apps/cli`)

## Linux (Debian/Ubuntu/Mint)
```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
npm install
npm run tauri build
```
Artefatos em `src-tauri/target/release/bundle/` (deb, rpm, appimage, pacman).

## Windows
Instale Visual Studio Build Tools (C++), WebView2, Rust MSVC e Node. Depois:
```powershell
npm install
npm run tauri build
```
Gera `.msi`/`.exe` (NSIS).

## macOS
Instale Xcode Command Line Tools, Rust e Node:
```bash
npm install
npm run tauri build -- --target universal-apple-darwin
```

## Android
```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
npm install
npm run tauri android init
npm run tauri android build
```
Requer Android Studio/SDK, NDK e JDK 17.

## iOS
```bash
npm run tauri ios init
npm run tauri ios build
```
Requer macOS com Xcode, certificados e provisioning profiles.

## Desenvolvimento
```bash
npm run tauri dev
```
Frontend apenas: `npm run dev` (Vite na porta 1420).
