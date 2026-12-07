# emu8086-native — rune Dalı

`anomalyco/rune` üzerinde GPU hızlandırmalı arayüzle çalışan saf Rust 8086 IDE, akıllı analiz katmanı ve emülatör sürümü. `crates/emu8086-rune` uygulamasını, `crates/emu8086-smart` yardımcısını ve GTK3 içermeyen `emu8086_core` kütüphanesini (`src-tauri`) içerir.

## Dallar

| Dal | Arayüz / Teknoloji | İçerik |
| :--- | :--- | :--- |
| `main` | Native Rust + GTK3/Cairo | Ana sürüm: `emu8086-native` Win95 masaüstü uygulaması, `emu8086_core`, `emu8086-lsp`, `emu8086-mcp` |
| `egui` | Saf Rust (`eframe`/`egui`) | GTK bağımlılığı olmayan çapraz platform arayüz (`crates/emu8086-gui`), `emu8086_core`, `emu8086-lsp` |
| **`rune`** *(bu dal)* | Saf Rust (`anomalyco/rune` GPU) | GPU hızlandırmalı arayüz (`crates/emu8086-rune`), `crates/emu8086-smart`, `emu8086_core` |
| `javascript` | React 19 + Vite + TypeScript | Bağımsız web IDE, sanal aygıtlar ve CLI (`src/`, `tests/`) |

## Dizin Yapısı

| Dizin | İçerik |
| :--- | :--- |
| `crates/emu8086-rune/` | `anomalyco/rune` tabanlı GPU render'lı 8086 IDE (`emu8086-rune` ikili dosyası) |
| `crates/emu8086-smart/` | Akıllı kod analizi ve yardımcı IDE özellikleri |
| `src-tauri/` | GTK3 GUI içermeyen çekirdek `emu8086_core` kütüphanesi (assembler, CPU, kesmeler, aygıtlar) |
| `spikes/` | Rune arayüz prototipleri ve demo çalışmaları |
| `emu8086-mcp/` | Python tabanlı MCP sunucusu ve ders/oracle araçları |
| `specs/` | `emu8086 v4.08` tersine mühendislik teknik şartnameleri |

## Gereksinimler ve Derleme

Kök `Cargo.toml` dosyasındaki `rune` bağımlılığı ve `[patch.crates-io]` yolları şu an yerel `/home/emir/.local/share/rune` kurulumuna işaret eder. `anomalyco/rune` başka bir dizine klonlandıysa `Cargo.toml` içindeki yolları kendi sisteminize göre güncelleyin.

```bash
# Tüm workspace'i kontrol et
cargo check --workspace

# rune GPU uygulamasını derle ve başlat
cargo run --release -p emu8086-rune
```
