# emu8086-native — javascript Dalı

Bit-for-bit `emu8086 v4.08` uyumlu 8086 assembler, disassembler, CPU emülatörü, sanal donanım aygıtları ve Node CLI'dan oluşan bağımsız React 19 + Vite 6 + TypeScript web IDE sürümü. Yalnızca Node.js gerektirir; Rust veya GTK kurulumu gerekmez.

## Dallar

| Dal | Arayüz / Teknoloji | İçerik |
| :--- | :--- | :--- |
| `main` | Native Rust + GTK3/Cairo | Ana sürüm: `emu8086-native` Win95 masaüstü uygulaması, `emu8086_core`, `emu8086-lsp`, `emu8086-mcp` |
| `egui` | Saf Rust (`eframe`/`egui`) | GTK bağımlılığı olmayan çapraz platform arayüz (`crates/emu8086-gui`), `emu8086_core`, `emu8086-lsp` |
| `rune` | Saf Rust (`anomalyco/rune` GPU) | GPU hızlandırmalı arayüz (`crates/emu8086-rune`), `crates/emu8086-smart`, `emu8086_core` |
| **`javascript`** *(bu dal)* | React 19 + Vite + TypeScript | Bağımsız web IDE, sanal aygıtlar ve CLI (`src/`, `tests/`) |

## Dizin Yapısı

| Dizin / Dosya | İçerik |
| :--- | :--- |
| `src/core/` | 8086 assembler, preprocessor, encoder, disassembler, CPU yürütücü ve BIOS/DOS kesmeleri |
| `src/devices/` | Sanal aygıtlar: LED ekran, trafik ışıkları, step motor, robot, termometre, yazıcı, basit I/O ve VGA |
| `src/ui/` | React tabanlı Win95 web IDE, yazmaç, bellek, bayrak ve ekran panelleri |
| `src/cli/` | Komut satırından `.asm` derleme ve çalıştırma aracı (`src/cli/index.ts`) |
| `tests/` | Vitest doğruluk, sanal aygıt ve gerçek `emu8086.exe` oracle parite testleri (`25/25` test geçer) |
| `specs/` | `emu8086 v4.08` tersine mühendislik teknik şartnameleri |

## Kurulum, Çalıştırma ve Testler

```bash
# Bağımlılıkları kur
npm ci

# Geliştirme sunucusunu başlat (varsayılan port: 4086)
npm run dev

# Vitest test paketini çalıştır (3 dosya, 25 test)
npm test

# TypeScript tip denetimi ve üretim derlemesi
npm run build

# CLI üzerinden bir assembly dosyasını çalıştır
npm run cli -- <dosya.asm>
```
