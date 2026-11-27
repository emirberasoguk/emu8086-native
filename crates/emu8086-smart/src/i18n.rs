use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Locale {
    Tr,
    #[default]
    En,
}

pub fn t(locale: Locale, key: &str) -> &'static str {
    match (locale, key) {
        (Locale::Tr, "run_all" | "Run All") => "Tümünü Çalıştır",
        (Locale::En, "run_all" | "Run All") => "Run All",

        (Locale::Tr, "step_forward" | "Step Forward") => "İleri Adım",
        (Locale::En, "step_forward" | "Step Forward") => "Step Forward",

        (Locale::Tr, "step_back" | "Step Back") => "Geri Adım",
        (Locale::En, "step_back" | "Step Back") => "Step Back",

        (Locale::Tr, "reset" | "Reset") => "Sıfırla",
        (Locale::En, "reset" | "Reset") => "Reset",

        (Locale::Tr, "emulate" | "Emulate") => "Öykün",
        (Locale::En, "emulate" | "Emulate") => "Emulate",

        (Locale::Tr, "editor" | "Editor") => "Düzenleyici",
        (Locale::En, "editor" | "Editor") => "Editor",

        (Locale::Tr, "source_code" | "Source Code") => "Kaynak Kod",
        (Locale::En, "source_code" | "Source Code") => "Source Code",

        (Locale::Tr, "screen" | "Screen") => "Ekran",
        (Locale::En, "screen" | "Screen") => "Screen",

        (Locale::Tr, "stack" | "Stack") => "Yığın",
        (Locale::En, "stack" | "Stack") => "Stack",

        (Locale::Tr, "registers" | "Registers") => "Yazmaçlar",
        (Locale::En, "registers" | "Registers") => "Registers",

        (Locale::Tr, "flags" | "Flags") => "Bayraklar",
        (Locale::En, "flags" | "Flags") => "Flags",

        (Locale::Tr, "ascii_table" | "ASCII Table") => "ASCII Tablosu",
        (Locale::En, "ascii_table" | "ASCII Table") => "ASCII Table",

        (Locale::Tr, "help" | "Help") => "Yardım",
        (Locale::En, "help" | "Help") => "Help",

        (Locale::Tr, "about" | "About") => "Hakkında",
        (Locale::En, "about" | "About") => "About",

        (Locale::Tr, "virtual_devices" | "Virtual Devices") => "Sanal Aygıtlar",
        (Locale::En, "virtual_devices" | "Virtual Devices") => "Virtual Devices",

        (Locale::Tr, "auto_opened" | "Auto-Opened") => "Otomatik Açıldı",
        (Locale::En, "auto_opened" | "Auto-Opened") => "Auto-Opened",

        (Locale::Tr, "try_in_editor" | "Try in Editor") => "Düzenleyicide Dene",
        (Locale::En, "try_in_editor" | "Try in Editor") => "Try in Editor",

        (Locale::Tr, "format" | "Format") => "Biçim",
        (Locale::En, "format" | "Format") => "Format",

        (Locale::Tr, "format_hex" | "Format: Hex" | "Hex") => "Biçim: Hex",
        (Locale::En, "format_hex" | "Format: Hex" | "Hex") => "Format: Hex",

        (Locale::Tr, "format_dec" | "Format: Dec" | "Dec") => "Biçim: Onluk",
        (Locale::En, "format_dec" | "Format: Dec" | "Dec") => "Format: Dec",

        (Locale::Tr, "format_bin" | "Format: Bin" | "Bin") => "Biçim: İkilik",
        (Locale::En, "format_bin" | "Format: Bin" | "Bin") => "Format: Bin",

        (Locale::Tr, "format_ascii" | "Format: ASCII" | "ASCII") => "Biçim: ASCII",
        (Locale::En, "format_ascii" | "Format: ASCII" | "ASCII") => "Format: ASCII",

        (Locale::Tr, "screen_mode" | "Screen Mode") => "Ekran Modu",
        (Locale::En, "screen_mode" | "Screen Mode") => "Screen Mode",

        (Locale::Tr, "screen_mode_80x25" | "Screen Mode: 80x25" | "80x25") => "Ekran Modu: 80x25",
        (Locale::En, "screen_mode_80x25" | "Screen Mode: 80x25" | "80x25") => "Screen Mode: 80x25",

        (Locale::Tr, "screen_mode_vga" | "Screen Mode: VGA" | "VGA") => "Ekran Modu: VGA",
        (Locale::En, "screen_mode_vga" | "Screen Mode: VGA" | "VGA") => "Screen Mode: VGA",

        (Locale::Tr, "screen_mode_numeric" | "Screen Mode: Numeric" | "Numeric") => {
            "Ekran Modu: Sayısal"
        }
        (Locale::En, "screen_mode_numeric" | "Screen Mode: Numeric" | "Numeric") => {
            "Screen Mode: Numeric"
        }

        (Locale::Tr, "vars" | "Vars" | "Variables") => "Değişkenler",
        (Locale::En, "vars" | "Vars" | "Variables") => "Variables",

        (Locale::Tr, "fpu" | "FPU") => "FPU (8087)",
        (Locale::En, "fpu" | "FPU") => "FPU (8087)",

        (Locale::Tr, "step_over") => "Adım Atla (Over)",
        (Locale::En, "step_over") => "Step Over",

        (Locale::Tr, "run_to_cursor") => "İmlece Kadar Çalıştır",
        (Locale::En, "run_to_cursor") => "Run to Cursor",

        (Locale::Tr, "run_to_int") => "Kesmeye Kadar Çalıştır",
        (Locale::En, "run_to_int") => "Run to INT",

        (Locale::Tr, "watchpoints") => "İzleme Noktaları",
        (Locale::En, "watchpoints") => "Watchpoints",

        (Locale::Tr, "effective_addr") => "Etkin Adres (EA)",
        (Locale::En, "effective_addr") => "Effective Address (EA)",

        (Locale::Tr, "stack_frames") => "Yığın Çerçeveleri",
        (Locale::En, "stack_frames") => "Stack Frames",

        (Locale::Tr, "templates") => "Şablonlar",
        (Locale::En, "templates") => "Templates",

        (Locale::Tr, "command_palette") => "Komut Paleti",
        (Locale::En, "command_palette") => "Command Palette",

        (Locale::Tr, "theme_dark") => "Koyu Tema",
        (Locale::En, "theme_dark") => "Dark Theme",

        (Locale::Tr, "theme_light") => "Açık Tema",
        (Locale::En, "theme_light") => "Light Theme",

        (Locale::Tr, "theme_win95") => "Win95 Klasik",
        (Locale::En, "theme_win95") => "Win95 Classic",

        (Locale::Tr, "pop_out") => "Ayrı Pencerede Aç",
        (Locale::En, "pop_out") => "Pop Out",

        (Locale::Tr, "export_trace") => "İzi Dışa Aktar (CSV)",
        (Locale::En, "export_trace") => "Export Trace (CSV)",

        (Locale::Tr, "screen_80x25") => "Metin 80x25",
        (Locale::En, "screen_80x25") => "Text 80x25",

        (Locale::Tr, "screen_40x25") => "Metin 40x25",
        (Locale::En, "screen_40x25") => "Text 40x25",

        (Locale::Tr, "screen_vga") => "VGA 320x200 (13h)",
        (Locale::En, "screen_vga") => "VGA 320x200 (13h)",

        (Locale::Tr, "screen_numeric") => "Sayısal Ekran",
        (Locale::En, "screen_numeric") => "Numeric Screen",

        (Locale::Tr, "all_categories") => "Tüm Kategoriler",
        (Locale::En, "all_categories") => "All Categories",

        (Locale::Tr, "search_help") => "Yardım Ara...",
        (Locale::En, "search_help") => "Search Help...",

        (Locale::Tr, "snippets") => "Kod Parçacıkları",
        (Locale::En, "snippets") => "Snippets",

        (Locale::Tr, "no_diagnostics") => "Sorun bulunamadı",
        (Locale::En, "no_diagnostics") => "No diagnostics",

        (Locale::Tr, "about_body") => "8086 Mikroişlemci Emülatörü ve Tümleşik Geliştirme Ortamı",
        (Locale::En, "about_body") => "8086 Microprocessor Emulator & Integrated Development Environment",

        (Locale::Tr, "led_display") => "LED Ekran",
        (Locale::En, "led_display") => "LED Display",

        (Locale::Tr, "traffic_lights") => "Trafik Işıkları",
        (Locale::En, "traffic_lights") => "Traffic Lights",

        (Locale::Tr, "stepper_motor") => "Step Motor",
        (Locale::En, "stepper_motor") => "Stepper Motor",

        (Locale::Tr, "robot") => "Robot",
        (Locale::En, "robot") => "Robot",

        (Locale::Tr, "thermometer") => "Termometre",
        (Locale::En, "thermometer") => "Thermometer",

        (Locale::Tr, "printer") => "Yazıcı",
        (Locale::En, "printer") => "Printer",

        (Locale::Tr, "simple_io") => "Basit G/Ç",
        (Locale::En, "simple_io") => "Simple I/O",

        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_all_core_ui_keys() {
        let keys = [
            "Run All",
            "Step Forward",
            "Step Back",
            "Reset",
            "Emulate",
            "Editor",
            "Source Code",
            "Screen",
            "Stack",
            "Registers",
            "Flags",
            "ASCII Table",
            "Help",
            "About",
            "Virtual Devices",
            "Auto-Opened",
            "Try in Editor",
            "Format: Hex",
            "Format: Dec",
            "Format: Bin",
            "Format: ASCII",
            "Screen Mode: 80x25",
            "Screen Mode: VGA",
            "Screen Mode: Numeric",
        ];

        for key in keys {
            let tr = t(Locale::Tr, key);
            let en = t(Locale::En, key);
            assert!(!tr.is_empty(), "missing TR translation for {key}");
            assert!(!en.is_empty(), "missing EN translation for {key}");
        }
        assert_eq!(t(Locale::Tr, "Run All"), "Tümünü Çalıştır");
        assert_eq!(t(Locale::En, "run_all"), "Run All");
    }
}
