# emu8086-replica

Bit-for-bit `emu8086 v4.08` uyumlu 8086/80186/8087 assembler, disassembler, CPU emülatörü, sanal donanım aygıtları ve MCP araç takımının tek çatı altında toplanmış deposu.

## Depo Yapısı

| Dizin / Dosya | İçerik | Durum |
| :--- | :--- | :--- |
| `src-tauri/` | Native Rust (`emu8086-core` + `emu8086-native` GTK3/Cairo Win95 çoklu pencere uygulaması ve CLI) | Aktif çekirdek. Şimdilik kod değişikliği yapılmadan korunuyor; çapraz platform hedefleri aşağıda. |
| `src/`, `tests/`, `package.json` | TypeScript + React web IDE ve `emu8086-cli` | **Donduruldu.** Referans ve parite karşılaştırması için depoda tutuluyor. Özel olarak talep edilmedikçe üzerinde yeni geliştirme yapılmayacak. |
| `emu8086-mcp/` | Python tabanlı MCP sunucusu, ders/ödev denetim motoru ve `emu8086.exe` oracle araçları | Aktif araç takımı (`/home/emir/.local/bin/emu8086-mcp` üzerinden çalışır). |
| `specs/` | `emu8086.exe`, `diasm.dll`, `MicroAsm.dll`, `BIOS_ROM`, `INT_VECT` ve VB6 formları için tersine mühendislik teknik şartnameleri | Referans dokümantasyon. |
| `screenshots/` | Web arayüzü ve native GTK3/Win95 pencere doğrulama görüntüleri | Görsel referans. |
| `assets/` | Linux masaüstü başlatıcısı (`emu8086-native.desktop`) ve uygulama ikonu (`emu8086-native.png`) | Masaüstü entegrasyonu. |

## Geliştirme Politikası ve Yol Haritası

### TypeScript / React Sürümü (Donduruldu)
Kök dizindeki TypeScript ve React projesi çalışır durumdadır ve `npm test` parite testleriyle doğrulanmaktadır. Ancak özel olarak istenmediği sürece bu katmanda yeni özellik veya arayüz geliştirmesi yapılmayacaktır; depo içindeki varlığı referans ve geriye dönük parite testi içindir.

### Native Rust Sürümü ve Çapraz Platform Planı
`src-tauri/` altındaki Native Rust motoru şu an Linux üzerinde saf GTK3/Cairo FFI ile çalışır. Bu aşamada mevcut kod tabanında yeni bir mimari değişikliğe gidilmemektedir.

Sonraki adımlar için planlanan hedefler:
1. **Tam Native Platform Desteği:** Windows, macOS ve tüm Linux dağıtımları (GTK/sistem kütüphanesi sürüm farklarından bağımsız olacak şekilde) için doğrudan native düzeyde derleme ve çalıştırma desteği sağlamak.
2. **Rune Dalı (`rune` branch) Seçeneği:** Arayüz ve pencere katmanını Linux'a özgü GTK3 FFI yerine GPU hızlandırmalı saf Rust UI (`rune`) ile yeniden kurgulamak için ayrı bir Git dalı açılıp geliştirmenin o dal üzerinden sürdürülmesi planlanmaktadır.

## Doğrulanmış Parite ve Kalite Durumu

- **Resmi `emu8086 v4.08` Örnekleri (`examples/*.asm`):** Hem Rust (`emu8086-native`) hem TypeScript derleyicisinde **83 / 84** örnek hatasız derlenir (kalan tek dosya FASM sözdizimine özel `fasm_compatibility.asm` olup orijinal `emu8086.exe` entegre derleyicisinde de hata verir).
- **Bit-for-Bit Oracle Doğrulaması:** `bin2dec.asm`, `writebin.asm`, `datefile.asm`, `double_word.asm`, `int21.asm`, `float.asm`, `calc.asm`, `hello.asm`, `sort.asm`, `hi-world.com` ve `test_seg.exe` gerçek `emu8086.exe v4.08` çıktılarıyla baytı baytına eşleşir.
- **Testler:** Rust tarafında `15/15` (`cargo test`), TypeScript tarafında `19/19` (`npm test`) geçmektedir.

## Kurulum, Çalıştırma ve Testler

### Native Rust Uygulaması ve CLI
```bash
cd src-tauri
cargo test
cargo build --release
./target/release/emu8086-native
```

### Linux Masaüstü Uygulaması (`.desktop`)
`assets/emu8086-native.desktop` ve `assets/emu8086-native.png` dosyaları yerel masaüstü ortamına kurulur:
```bash
install -Dm644 assets/emu8086-native.png ~/.local/share/icons/hicolor/128x128/apps/emu8086-native.png
install -Dm644 assets/emu8086-native.desktop ~/.local/share/applications/emu8086-native.desktop
update-desktop-database ~/.local/share/applications
```

### TypeScript / Web Referans Sürümü (Sadece Doğrulama İçin)
```bash
npm test
npm run build
```

### `emu8086-mcp` Testleri
```bash
python3 emu8086-mcp/tests/test_engine.py
```
