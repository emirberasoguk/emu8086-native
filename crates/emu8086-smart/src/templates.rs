use crate::i18n::Locale;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateCategory {
    Basics,
    ScreenVga,
    StackProc,
    Devices,
    DosIo,
}

impl TemplateCategory {
    pub fn label(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Basics, Locale::En) => "Basics",
            (Self::Basics, Locale::Tr) => "Temeller",
            (Self::ScreenVga, Locale::En) => "Screen & VGA",
            (Self::ScreenVga, Locale::Tr) => "Ekran & VGA",
            (Self::StackProc, Locale::En) => "Stack & Procedures",
            (Self::StackProc, Locale::Tr) => "Yığın & Alt Programlar",
            (Self::Devices, Locale::En) => "Virtual Devices",
            (Self::Devices, Locale::Tr) => "Sanal Aygıtlar",
            (Self::DosIo, Locale::En) => "DOS I/O",
            (Self::DosIo, Locale::Tr) => "DOS G/Ç",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AsmTemplate {
    pub id: &'static str,
    pub category: TemplateCategory,
    pub title_en: &'static str,
    pub title_tr: &'static str,
    pub code: &'static str,
}

impl AsmTemplate {
    pub fn title(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.title_en,
            Locale::Tr => self.title_tr,
        }
    }
}

pub const BUILTIN_TEMPLATES: &[AsmTemplate] = &[
    AsmTemplate {
        id: "hello_dos",
        category: TemplateCategory::DosIo,
        title_en: "Hello World (INT 21h)",
        title_tr: "Merhaba Dünya (INT 21h)",
        code: r#"ORG 100h

MOV DX, OFFSET msg
MOV AH, 09h
INT 21h

MOV AH, 4Ch
INT 21h

msg DB 'Hello, 8086 World!$'
END
"#,
    },
    AsmTemplate {
        id: "cga_b800",
        category: TemplateCategory::ScreenVga,
        title_en: "CGA Text Screen (B800h)",
        title_tr: "CGA Metin Ekranı (B800h)",
        code: r#"ORG 100h

MOV AX, 0B800h
MOV ES, AX
XOR DI, DI

MOV AL, '8'
MOV AH, 1Eh
MOV ES:[DI], AX
ADD DI, 2

MOV AL, '0'
MOV ES:[DI], AX
ADD DI, 2

MOV AL, '8'
MOV ES:[DI], AX
ADD DI, 2

MOV AL, '6'
MOV ES:[DI], AX

HLT
END
"#,
    },
    AsmTemplate {
        id: "vga_13h_rainbow",
        category: TemplateCategory::ScreenVga,
        title_en: "VGA Mode 13h Rainbow",
        title_tr: "VGA Mod 13h Gökkuşağı",
        code: r#"ORG 100h

MOV AX, 0013h
INT 10h

MOV AX, 0A000h
MOV ES, AX
XOR DI, DI
MOV CX, 64000
XOR AL, AL

draw_loop:
MOV ES:[DI], AL
INC DI
INC AL
LOOP draw_loop

HLT
END
"#,
    },
    AsmTemplate {
        id: "stack_proc",
        category: TemplateCategory::StackProc,
        title_en: "Stack & Procedure (CALL/RET)",
        title_tr: "Yığın & Alt Program (CALL/RET)",
        code: r#"ORG 100h

MOV AX, 0005h
MOV BX, 0003h
PUSH AX
PUSH BX
CALL add_two
POP BX
POP AX
HLT

add_two PROC
    PUSH BP
    MOV BP, SP
    MOV AX, [BP+4]
    ADD AX, [BP+6]
    POP BP
    RET
add_two ENDP

END
"#,
    },
    AsmTemplate {
        id: "led_display",
        category: TemplateCategory::Devices,
        title_en: "LED Display (OUT 199)",
        title_tr: "LED Ekran (OUT 199)",
        code: r#"ORG 100h

MOV AX, 1234
OUT 199, AX

HLT
END
"#,
    },
    AsmTemplate {
        id: "traffic_lights",
        category: TemplateCategory::Devices,
        title_en: "Traffic Lights (OUT 4)",
        title_tr: "Trafik Işıkları (OUT 4)",
        code: r#"ORG 100h

MOV AL, 04h
OUT 4, AL
MOV AL, 02h
OUT 4, AL
MOV AL, 01h
OUT 4, AL

HLT
END
"#,
    },
    AsmTemplate {
        id: "stepper_motor",
        category: TemplateCategory::Devices,
        title_en: "Stepper Motor (OUT 7)",
        title_tr: "Step Motor (OUT 7)",
        code: r#"ORG 100h

MOV CX, 4
MOV AL, 01h
step_loop:
OUT 7, AL
SHL AL, 1
LOOP step_loop

HLT
END
"#,
    },
    AsmTemplate {
        id: "robot_control",
        category: TemplateCategory::Devices,
        title_en: "Robot Control (OUT 9)",
        title_tr: "Robot Kontrolü (OUT 9)",
        code: r#"ORG 100h

MOV AL, 1
OUT 9, AL
MOV AL, 2
OUT 9, AL

HLT
END
"#,
    },
    AsmTemplate {
        id: "thermometer",
        category: TemplateCategory::Devices,
        title_en: "Thermometer (IN 125 / OUT 127)",
        title_tr: "Termometre (IN 125 / OUT 127)",
        code: r#"ORG 100h

IN AL, 125
CMP AL, 60
JL turn_on
MOV AL, 0
OUT 127, AL
JMP done

turn_on:
MOV AL, 1
OUT 127, AL

done:
HLT
END
"#,
    },
    AsmTemplate {
        id: "loop_flags",
        category: TemplateCategory::Basics,
        title_en: "Loop & Flags Arithmetic",
        title_tr: "Döngü & Bayrak Aritmetiği",
        code: r#"ORG 100h

MOV CX, 5
XOR AX, AX

sum_loop:
ADD AX, CX
DEC CX
CMP CX, 0
JNZ sum_loop

SUB AX, 15
HLT
END
"#,
    },
];

pub fn templates_for_category(cat: Option<TemplateCategory>) -> Vec<&'static AsmTemplate> {
    BUILTIN_TEMPLATES
        .iter()
        .filter(|t| cat.is_none_or(|c| t.category == c))
        .collect()
}

pub type TraceCsvRow<'a> = (u64, u16, u16, &'a str, u16, u16, u16, u16);

pub fn export_trace_csv(rows: &[TraceCsvRow<'_>]) -> String {
    let mut out = String::from("step,cs,ip,disasm,ax,bx,cx,dx\n");
    for &(step, cs, ip, disasm, ax, bx, cx, dx) in rows {
        let safe = if matches!(
            disasm.as_bytes().first(),
            Some(b'=' | b'+' | b'-' | b'@' | b'\t' | b'\r')
        ) {
            format!("'{disasm}")
        } else {
            disasm.to_string()
        };
        let escaped = safe.replace('"', "\"\"");
        out.push_str(&format!(
            "{step},{cs:04X},{ip:04X},\"{escaped}\",{ax:04X},{bx:04X},{cx:04X},{dx:04X}\n"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_at_least_10_templates_covering_all_categories() {
        assert!(BUILTIN_TEMPLATES.len() >= 10);
        assert!(!templates_for_category(Some(TemplateCategory::Basics)).is_empty());
        assert!(!templates_for_category(Some(TemplateCategory::ScreenVga)).is_empty());
        assert!(!templates_for_category(Some(TemplateCategory::StackProc)).is_empty());
        assert!(!templates_for_category(Some(TemplateCategory::Devices)).is_empty());
        assert!(!templates_for_category(Some(TemplateCategory::DosIo)).is_empty());
    }

    #[test]
    fn export_trace_csv_formats_rows() {
        let csv = export_trace_csv(&[
            (1, 0x0100, 0x0000, "MOV AX, 0005", 0x0005, 0, 0, 0),
            (2, 0x0100, 0x0003, "ADD AX, \"BX\"", 0x0005, 0, 0, 0),
        ]);
        assert!(csv.starts_with("step,cs,ip,disasm,ax,bx,cx,dx\n"));
        assert!(csv.contains("1,0100,0000,\"MOV AX, 0005\",0005,0000,0000,0000"));
        assert!(csv.contains("\"ADD AX, \"\"BX\"\"\""));
    }
}
