use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Locale {
    Tr,
    En,
}

impl Default for Locale {
    fn default() -> Self {
        Self::En
    }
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
