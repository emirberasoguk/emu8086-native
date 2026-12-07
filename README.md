# emu8086-native — egui Dalı

Bit-for-bit `emu8086 v4.08` uyumlu 8086/80186/8087 assembler, disassembler, CPU emülatörü ve Win95 masaüstü arayüzünün GTK bağımlılığı olmayan saf Rust (`eframe`/`egui`) sürümü. `crates/emu8086-gui` uygulamasını ve GTK3 içermeyen `emu8086_core` kütüphanesini (`src-tauri`) kullanır.

## Dallar

| Dal | Arayüz / Teknoloji | İçerik |
| :--- | :--- | :--- |
| `main` | Native Rust + GTK3/Cairo | Ana sürüm: `emu8086-native` Win95 masaüstü uygulaması, `emu8086_core`, `emu8086-lsp`, `emu8086-mcp` |
| **`egui`** *(bu dal)* | Saf Rust (`eframe`/`egui`) | GTK bağımlılığı olmayan çapraz platform arayüz (`crates/emu8086-gui`), `emu8086_core`, `emu8086-lsp` |
| `rune` | Saf Rust (`anomalyco/rune` GPU) | GPU hızlandırmalı arayüz (`crates/emu8086-rune`), `crates/emu8086-smart`, `emu8086_core` |
| `javascript` | React 19 + Vite + TypeScript | Bağımsız web IDE, sanal aygıtlar ve CLI (`src/`, `tests/`) |

## Dizin Yapısı

| Dizin | İçerik |
| :--- | :--- |
| `crates/emu8086-gui/` | Saf Rust `eframe`/`egui` Win95 masaüstü IDE ve emülatör (`emu8086` ikili dosyası) |
| `src-tauri/` | GTK3 GUI içermeyen çekirdek `emu8086_core` kütüphanesi (assembler, CPU, kesmeler, aygıtlar) |
| `crates/emu8086-lsp/` | Saf Rust 8086 dil sunucusu (LSP 3.17) |
| `emu8086-mcp/` | Python tabanlı MCP sunucusu ve ders/oracle araçları |
| `packaging/emu8086-gui/` | `emu8086` uygulaması için Linux/macOS/Windows paketleme dosyaları |
| `packaging/emu8086-lsp/` | `emu8086-lsp` paketleme betikleri ve editör yapılandırmaları |
| `specs/` | `emu8086 v4.08` tersine mühendislik teknik şartnameleri |

## Derleme ve Çalıştırma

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
