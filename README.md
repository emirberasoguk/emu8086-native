# emu8086-native — rune

[English](#english) | [Türkçe](#türkçe)

---

## English

GPU-rendered pure-Rust 8086 IDE, smart analysis layer, and emulator built on `anomalyco/rune`. Includes `crates/emu8086-rune`, `crates/emu8086-smart`, and the `emu8086_core` library (`src-tauri` without GTK3).

### Branches

| Branch | UI / Stack | Contents |
| :--- | :--- | :--- |
| `main` | Native Rust + GTK3/Cairo | Primary release: `emu8086-native` Win95 desktop app, `emu8086_core`, `emu8086-lsp`, `emu8086-mcp` |
| `egui` | Pure Rust (`eframe`/`egui`) | Cross-platform desktop IDE without GTK dependencies (`crates/emu8086-gui`), `emu8086_core`, `emu8086-lsp` |
| **`rune`** *(this branch)* | Pure Rust (`anomalyco/rune` GPU) | GPU-rendered IDE (`crates/emu8086-rune`), `crates/emu8086-smart`, `emu8086_core` |
| `javascript` | React 19 + Vite + TypeScript | Standalone web IDE, virtual devices, and CLI (`src/`, `tests/`) |

### Directory Structure

| Path | Contents |
| :--- | :--- |
| `crates/emu8086-rune/` | GPU-rendered 8086 IDE on `anomalyco/rune` (`emu8086-rune` binary) |
| `crates/emu8086-smart/` | Smart code analysis and helper IDE features |
| `src-tauri/` | Core `emu8086_core` library without GTK3 GUI (assembler, CPU, interrupts, devices) |
| `spikes/` | Early Rune UI prototypes and demo experiments |
| `emu8086-mcp/` | Python MCP server and course/oracle tools |
| `screenshots/` | GPU-rendered Rune UI screenshots (`screenshots/rune/`, `screenshots/rune_classic/`) |
| `specs/` | Reverse-engineering specifications for `emu8086 v4.08` |

### Screenshots

![Rune IDE](screenshots/rune/ide-tr.png)
![LED Display & Screen](screenshots/rune/run-led-screen.png)
![Win95 Theme](screenshots/rune/win95-theme.png)
![VGA Mode 13h](screenshots/rune/vga-13h.png)

### Requirements & Build

The `rune` dependency and `[patch.crates-io]` paths in the root `Cargo.toml` currently point to a local `/home/emir/.local/share/rune` checkout. If `anomalyco/rune` lives elsewhere on your machine, update those paths in `Cargo.toml` before building.

```bash
# Check the workspace
cargo check --workspace

# Build and launch the rune GPU app
cargo run --release -p emu8086-rune
```

---

## Türkçe

`anomalyco/rune` üzerinde GPU hızlandırmalı arayüzle çalışan saf Rust 8086 IDE, akıllı analiz katmanı ve emülatör sürümü. `crates/emu8086-rune` uygulamasını, `crates/emu8086-smart` yardımcısını ve GTK3 içermeyen `emu8086_core` kütüphanesini (`src-tauri`) içerir.

### Dallar

| Dal | Arayüz / Teknoloji | İçerik |
| :--- | :--- | :--- |
| `main` | Native Rust + GTK3/Cairo | Ana sürüm: `emu8086-native` Win95 masaüstü uygulaması, `emu8086_core`, `emu8086-lsp`, `emu8086-mcp` |
| `egui` | Saf Rust (`eframe`/`egui`) | GTK bağımlılığı olmayan çapraz platform arayüz (`crates/emu8086-gui`), `emu8086_core`, `emu8086-lsp` |
| **`rune`** *(bu dal)* | Saf Rust (`anomalyco/rune` GPU) | GPU hızlandırmalı arayüz (`crates/emu8086-rune`), `crates/emu8086-smart`, `emu8086_core` |
| `javascript` | React 19 + Vite + TypeScript | Bağımsız web IDE, sanal aygıtlar ve CLI (`src/`, `tests/`) |

### Dizin Yapısı

| Dizin | İçerik |
| :--- | :--- |
| `crates/emu8086-rune/` | `anomalyco/rune` tabanlı GPU render'lı 8086 IDE (`emu8086-rune` ikili dosyası) |
| `crates/emu8086-smart/` | Akıllı kod analizi ve yardımcı IDE özellikleri |
| `src-tauri/` | GTK3 GUI içermeyen çekirdek `emu8086_core` kütüphanesi (assembler, CPU, kesmeler, aygıtlar) |
| `spikes/` | Rune arayüz prototipleri ve demo çalışmaları |
| `emu8086-mcp/` | Python tabanlı MCP sunucusu ve ders/oracle araçları |
| `screenshots/` | GPU ile çizilmiş Rune arayüzü ekran görüntüleri (`screenshots/rune/`, `screenshots/rune_classic/`) |
| `specs/` | `emu8086 v4.08` tersine mühendislik teknik şartnameleri |

### Ekran Görüntüleri

![Rune IDE](screenshots/rune/ide-tr.png)
![LED Ekran ve Çıktı](screenshots/rune/run-led-screen.png)
![Win95 Teması](screenshots/rune/win95-theme.png)
![VGA Mod 13h](screenshots/rune/vga-13h.png)

### Gereksinimler ve Derleme

Kök `Cargo.toml` dosyasındaki `rune` bağımlılığı ve `[patch.crates-io]` yolları şu an yerel `/home/emir/.local/share/rune` kurulumuna işaret eder. `anomalyco/rune` başka bir dizine klonlandıysa `Cargo.toml` içindeki yolları kendi sisteminize göre güncelleyin.

```bash
# Tüm workspace'i kontrol et
cargo check --workspace

# rune GPU uygulamasını derle ve başlat
cargo run --release -p emu8086-rune
```
