# emu8086-native — egui

[English](#english) | [Türkçe](#türkçe)

---

## English

Pure-Rust (`eframe`/`egui`) cross-platform desktop IDE and emulator compatible bit-for-bit with `emu8086 v4.08`, without GTK dependencies. Uses `crates/emu8086-gui` on top of the `emu8086_core` library (`src-tauri` without GTK3).

### Branches

| Branch | UI / Stack | Contents |
| :--- | :--- | :--- |
| `main` | Native Rust + GTK3/Cairo | Primary release: `emu8086-native` Win95 desktop app, `emu8086_core`, `emu8086-lsp`, `emu8086-mcp` |
| **`egui`** *(this branch)* | Pure Rust (`eframe`/`egui`) | Cross-platform desktop IDE without GTK dependencies (`crates/emu8086-gui`), `emu8086_core`, `emu8086-lsp` |
| `rune` | Pure Rust (`anomalyco/rune` GPU) | GPU-rendered IDE (`crates/emu8086-rune`), `crates/emu8086-smart`, `emu8086_core` |
| `javascript` | React 19 + Vite + TypeScript | Standalone web IDE, virtual devices, and CLI (`src/`, `tests/`) |

### Directory Structure

| Path | Contents |
| :--- | :--- |
| `crates/emu8086-gui/` | Pure-Rust `eframe`/`egui` Win95 desktop IDE and emulator (`emu8086` binary) |
| `src-tauri/` | Core `emu8086_core` library without GTK3 GUI (assembler, CPU, interrupts, devices) |
| `crates/emu8086-lsp/` | Pure-Rust 8086 language server (LSP 3.17) |
| `emu8086-mcp/` | Python MCP server and course/oracle tools |
| `packaging/emu8086-gui/` | Linux/macOS/Windows packaging files for `emu8086` |
| `packaging/emu8086-lsp/` | Packaging scripts and editor configs for `emu8086-lsp` |
| `screenshots/` | `egui` IDE screenshot (`screenshots/egui/`) |
| `specs/` | Reverse-engineering specifications for `emu8086 v4.08` |

### Screenshots

![egui IDE](screenshots/egui/01_egui_ide.png)

### Build & Run

```bash
# Check the workspace
cargo check --workspace

# Run tests
cargo test --workspace

# Build and launch the egui desktop app
cargo run --release -p emu8086-gui

# Build the 8086 LSP server separately
cargo build --release -p emu8086-lsp
```

---

## Türkçe

Bit-for-bit `emu8086 v4.08` uyumlu 8086/80186/8087 assembler, disassembler, CPU emülatörü ve Win95 masaüstü arayüzünün GTK bağımlılığı olmayan saf Rust (`eframe`/`egui`) sürümü. `crates/emu8086-gui` uygulamasını ve GTK3 içermeyen `emu8086_core` kütüphanesini (`src-tauri`) kullanır.

### Dallar

| Dal | Arayüz / Teknoloji | İçerik |
| :--- | :--- | :--- |
| `main` | Native Rust + GTK3/Cairo | Ana sürüm: `emu8086-native` Win95 masaüstü uygulaması, `emu8086_core`, `emu8086-lsp`, `emu8086-mcp` |
| **`egui`** *(bu dal)* | Saf Rust (`eframe`/`egui`) | GTK bağımlılığı olmayan çapraz platform arayüz (`crates/emu8086-gui`), `emu8086_core`, `emu8086-lsp` |
| `rune` | Saf Rust (`anomalyco/rune` GPU) | GPU hızlandırmalı arayüz (`crates/emu8086-rune`), `crates/emu8086-smart`, `emu8086_core` |
| `javascript` | React 19 + Vite + TypeScript | Bağımsız web IDE, sanal aygıtlar ve CLI (`src/`, `tests/`) |

### Dizin Yapısı

| Dizin | İçerik |
| :--- | :--- |
| `crates/emu8086-gui/` | Saf Rust `eframe`/`egui` Win95 masaüstü IDE ve emülatör (`emu8086` ikili dosyası) |
| `src-tauri/` | GTK3 GUI içermeyen çekirdek `emu8086_core` kütüphanesi (assembler, CPU, kesmeler, aygıtlar) |
| `crates/emu8086-lsp/` | Saf Rust 8086 dil sunucusu (LSP 3.17) |
| `emu8086-mcp/` | Python tabanlı MCP sunucusu ve ders/oracle araçları |
| `packaging/emu8086-gui/` | `emu8086` uygulaması için Linux/macOS/Windows paketleme dosyaları |
| `packaging/emu8086-lsp/` | `emu8086-lsp` paketleme betikleri ve editör yapılandırmaları |
| `screenshots/` | `egui` IDE ekran görüntüsü (`screenshots/egui/`) |
| `specs/` | `emu8086 v4.08` tersine mühendislik teknik şartnameleri |

### Ekran Görüntüleri

![egui IDE](screenshots/egui/01_egui_ide.png)

### Derleme ve Çalıştırma

```bash
# Tüm workspace'i kontrol et
cargo check --workspace

# Testleri çalıştır
cargo test --workspace

# egui masaüstü uygulamasını derle ve başlat
cargo run --release -p emu8086-gui

# 8086 LSP sunucusunu ayrıca derle
cargo build --release -p emu8086-lsp
```
