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

## Kurulum (İşletim Sistemi ve Dağıtıma Göre)

Tüm hazır kurulum paketleri [GitHub Releases](https://github.com/emirberasoguk/emu8086-native/releases/latest) sayfasında yayınlanır. Paketlerin tamamı hem **`emu8086-native`** (GTK3/Cairo Win95 arayüzü + CLI) hem de **`emu8086-lsp`** (8086 dil sunucusu) içerir.

### Windows 10 / 11 (x86_64)

Ekstra hiçbir kütüphane (GTK, MSYS2 vb.) kurmanız gerekmez; tüm DLL, tema ve şema dosyaları paketin içindedir.

**Seçenek 1: Kurulum Sihirbazı (Önerilen)**
1. Releases sayfasından **`emu8086-native-windows-x86_64-setup.exe`** dosyasını indirin.
2. Dosyayı çalıştırın (Windows SmartScreen uyarısı çıkarsa *Ek bilgi → Yine de çalıştır* seçin).
3. Kurulum bittiğinde Başlat Menüsü veya Masaüstü kısayolundan **emu8086 Native** uygulamasını açın.

**Seçenek 2: Kurulumsuz Taşınabilir Sürüm (Portable)**
1. **`emu8086-native-windows-x86_64-portable.zip`** dosyasını indirip bir klasöre çıkarın.
2. `bin\emu8086-native.exe` dosyasını doğrudan çalıştırın.

---

### macOS (Apple Silicon — M1 / M2 / M3 / M4)

Tüm GTK3/Cairo `.dylib` dosyaları `.app` paketinin içine gömülüdür; Homebrew kurmanız gerekmez.

1. Releases sayfasından **`emu8086-native-macos-arm64.dmg`** dosyasını indirip açın.
2. **`emu8086-native.app`** uygulamasını **Applications (Uygulamalar)** klasörüne sürükleyin.
3. Uygulama Apple Developer sertifikasıyla imzalanmadığı için ilk açılışta Gatekeeper engellerse Terminal'de şu komutu bir kez çalıştırın:
   ```bash
   xattr -cr /Applications/emu8086-native.app
   ```
4. Uygulamalar klasöründen **emu8086 Native**'i açın.

---

### Ubuntu / Debian / Linux Mint / Pop!_OS (`.deb`)

1. Releases sayfasından **`emu8086-native-linux-x86_64.deb`** dosyasını indirin.
2. Terminalde kurun (`apt` eksik GTK3 bağımlılıklarını otomatik yükler):
   ```bash
   sudo apt update
   sudo apt install ./emu8086-native-linux-x86_64.deb
   ```
3. Uygulama menüsünden **emu8086 Native**'i açın veya terminalden `emu8086-native` yazın.

---

### Fedora / RHEL / Rocky / AlmaLinux (`.rpm`)

1. Releases sayfasından **`emu8086-native-linux-x86_64.rpm`** dosyasını indirin.
2. Terminalde kurun (`dnf` gereken `gtk3` ve `cairo` paketlerini otomatik kurar):
   ```bash
   sudo dnf install ./emu8086-native-linux-x86_64.rpm
   ```
3. Uygulama menüsünden veya `emu8086-native` komutuyla başlatın.

---

### openSUSE Tumbleweed / Leap (`.rpm`)

1. **`emu8086-native-linux-x86_64.rpm`** dosyasını indirin.
2. Terminalde kurun:
   ```bash
   sudo zypper install --allow-unsigned-rpm ./emu8086-native-linux-x86_64.rpm
   ```

---

### Arch Linux / CachyOS / Manjaro / EndeavourOS (`PKGBUILD`)

Depo içindeki `packaging/emu8086-native/PKGBUILD` ile doğrudan paket oluşturup kurabilirsiniz:

```bash
git clone https://github.com/emirberasoguk/emu8086-native.git
cd emu8086-native
makepkg -si -p packaging/emu8086-native/PKGBUILD
```

Ya da derlemeden kurmak isterseniz aşağıdaki genel `.tar.gz` yöntemini kullanıp `sudo pacman -S gtk3 cairo` kurmanız yeterlidir.

---

### Diğer Tüm Linux Dağıtımları (`.tar.gz`)

1. Sisteminizde GTK3 ve Cairo kütüphanelerinin kurulu olduğundan emin olun (`gtk3`/`libgtk-3-0`).
2. **`emu8086-native-linux-x86_64.tar.gz`** dosyasını indirip kurun:
   ```bash
   tar -xzf emu8086-native-linux-x86_64.tar.gz
   install -Dm755 emu8086-native ~/.local/bin/emu8086-native
   install -Dm755 emu8086-lsp ~/.local/bin/emu8086-lsp
   ```
3. İsteğe bağlı olarak uygulama menüsü kısayolunu ekleyin:
   ```bash
   install -Dm644 packaging/emu8086-native/emu8086-native.svg ~/.local/share/icons/hicolor/scalable/apps/emu8086-native.svg
   install -Dm644 packaging/emu8086-native/emu8086-native.desktop ~/.local/share/applications/emu8086-native.desktop
   update-desktop-database ~/.local/share/applications
   ```

---

### Yalnızca 8086 Dil Sunucusu (`emu8086-lsp`)

VS Code, Neovim, Helix veya Zed içinde 8086 sözdizimi/hata denetimi için masaüstü uygulaması olmadan tek başına `emu8086-lsp` indirilebilir:
- **Linux (`x86_64` / `aarch64`):** `emu8086-lsp-*-unknown-linux-musl.tar.gz` (statik derleme, bağımlılık yok)
- **Windows (`x86_64` / `aarch64`):** `emu8086-lsp-*-pc-windows-msvc.zip`
- **macOS (`x86_64` / `aarch64`):** `emu8086-lsp-*-apple-darwin.tar.gz`

### İndirme Bütünlüğü Doğrulama (SHA256)

```bash
sha256sum -c SHA256SUMS-native.txt --ignore-missing
```

---

## Kaynaktan Derleme ve Testler

### Linux
```bash
# Debian/Ubuntu: sudo apt install libgtk-3-dev libcairo2-dev pkg-config
# Fedora:        sudo dnf install gtk3-devel cairo-devel pkgconf
# Arch/CachyOS:  sudo pacman -S gtk3 cairo pkgconf

cargo test -p emu8086-native -p emu8086-lsp
cargo build --release -p emu8086-native -p emu8086-lsp
./target/release/emu8086-native
```

### Windows (MSYS2 UCRT64)
MSYS2 UCRT64 terminalinde:
```bash
pacman -S mingw-w64-ucrt-x86_64-gtk3 mingw-w64-ucrt-x86_64-pkgconf mingw-w64-ucrt-x86_64-rust mingw-w64-ucrt-x86_64-gcc
cargo build --release -p emu8086-native -p emu8086-lsp
./target/release/emu8086-native.exe
```

### macOS (Homebrew)
```bash
brew install gtk+3 pkg-config
export PKG_CONFIG_PATH="$(brew --prefix)/lib/pkgconfig:$(brew --prefix)/share/pkgconfig"
cargo build --release -p emu8086-native -p emu8086-lsp
./target/release/emu8086-native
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
