use emu8086_core::devices::{parse_start_directives, VirtualDeviceId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AutoPanel {
    SourceCode,
    Registers,
    Screen,
    Stack,
    Vars,
    Fpu,
    LedDisplay,
    TrafficLights,
    StepperMotor,
    Robot,
    Thermometer,
    Printer,
    SimpleIo,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextAnalysis {
    pub panels: Vec<AutoPanel>,
    pub reasons: Vec<(AutoPanel, String)>,
}

impl ContextAnalysis {
    fn push_unique(&mut self, panel: AutoPanel, reason: impl Into<String>) {
        if !self.panels.contains(&panel) {
            self.panels.push(panel);
            self.reasons.push((panel, reason.into()));
        }
    }
}

pub fn detect_runtime_panel(port: u16) -> Option<AutoPanel> {
    match port {
        4 | 5 => Some(AutoPanel::TrafficLights),
        7 => Some(AutoPanel::StepperMotor),
        9..=11 => Some(AutoPanel::Robot),
        110..=112 => Some(AutoPanel::SimpleIo),
        125..=127 => Some(AutoPanel::Thermometer),
        130..=131 => Some(AutoPanel::Printer),
        199 | 200 => Some(AutoPanel::LedDisplay),
        _ => None,
    }
}

fn parse_asm_int(tok: &str) -> Option<u32> {
    let s = tok.trim().trim_end_matches(',').trim();
    if s.is_empty() {
        return None;
    }
    let upper = s.to_ascii_uppercase();
    if let Some(hex) = upper.strip_prefix("0X") {
        return u32::from_str_radix(hex, 16).ok();
    }
    if let Some(hex) = upper.strip_suffix('H') {
        if hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return u32::from_str_radix(hex, 16).ok();
        }
    }
    if let Some(bin) = upper.strip_suffix('B') {
        if bin.chars().all(|c| c == '0' || c == '1') {
            return u32::from_str_radix(bin, 2).ok();
        }
    }
    upper.parse::<u32>().ok()
}

fn strip_comments_and_strings(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_single = false;
    let mut in_double = false;
    for ch in line.chars() {
        if in_single {
            if ch == '\'' {
                in_single = false;
                out.push(' ');
            }
        } else if in_double {
            if ch == '"' {
                in_double = false;
                out.push(' ');
            }
        } else {
            match ch {
                '\'' => {
                    in_single = true;
                    out.push(' ');
                }
                '"' => {
                    in_double = true;
                    out.push(' ');
                }
                ';' => break,
                _ => out.push(ch),
            }
        }
    }
    out
}

fn is_fpu_opcode(upper: &str) -> bool {
    matches!(
        upper,
        "FINIT"
            | "FNINIT"
            | "FLD"
            | "FILD"
            | "FBLD"
            | "FST"
            | "FSTP"
            | "FIST"
            | "FISTP"
            | "FBSTP"
            | "FADD"
            | "FADDP"
            | "FIADD"
            | "FSUB"
            | "FSUBP"
            | "FSUBR"
            | "FSUBRP"
            | "FISUB"
            | "FMUL"
            | "FMULP"
            | "FIMUL"
            | "FDIV"
            | "FDIVP"
            | "FDIVR"
            | "FDIVRP"
            | "FIDIV"
            | "FCOM"
            | "FCOMP"
            | "FCOMPP"
            | "FICOM"
            | "FICOMP"
            | "FTST"
            | "FXAM"
            | "FXCH"
            | "FSQRT"
            | "FSIN"
            | "FCOS"
            | "FSINCOS"
            | "FPTAN"
            | "FPATAN"
            | "FABS"
            | "FCHS"
            | "FRNDINT"
            | "FSCALE"
            | "FLDZ"
            | "FLD1"
            | "FLDPI"
            | "FLDL2T"
            | "FLDL2E"
            | "FLDLG2"
            | "FLDLN2"
            | "FWAIT"
            | "WAIT"
            | "FSTSW"
            | "FNSTSW"
            | "FLDCW"
            | "FSTCW"
            | "FNSTCW"
    )
}

pub fn analyze_source(source: &str) -> ContextAnalysis {
    let mut out = ContextAnalysis {
        panels: Vec::new(),
        reasons: Vec::new(),
    };

    out.push_unique(AutoPanel::SourceCode, "Active source view");
    out.push_unique(AutoPanel::Registers, "CPU register state");

    for dev in parse_start_directives(source) {
        match dev {
            VirtualDeviceId::LedDisplay => {
                out.push_unique(AutoPanel::LedDisplay, "#start=led_display#")
            }
            VirtualDeviceId::TrafficLights => {
                out.push_unique(AutoPanel::TrafficLights, "#start=traffic_lights#")
            }
            VirtualDeviceId::StepperMotor => {
                out.push_unique(AutoPanel::StepperMotor, "#start=stepper_motor#")
            }
            VirtualDeviceId::Thermometer => {
                out.push_unique(AutoPanel::Thermometer, "#start=thermometer#")
            }
            VirtualDeviceId::Robot => out.push_unique(AutoPanel::Robot, "#start=robot#"),
            VirtualDeviceId::Printer => out.push_unique(AutoPanel::Printer, "#start=printer#"),
            VirtualDeviceId::Simple => out.push_unique(AutoPanel::SimpleIo, "#start=simple#"),
            VirtualDeviceId::VgaState => out.push_unique(AutoPanel::Screen, "#start=vga_state#"),
        }
    }

    for raw_line in source.lines() {
        let stripped = strip_comments_and_strings(raw_line);
        let code = stripped.trim();
        if code.is_empty() {
            continue;
        }
        let upper = code.to_ascii_uppercase();
        let tokens: Vec<&str> = upper
            .split(|c: char| c.is_ascii_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .collect();

        if tokens.is_empty() {
            continue;
        }

        // Video memory segment references
        if upper.contains("B800H")
            || upper.contains("0B800H")
            || upper.contains("0XB800")
            || upper.contains("A000H")
            || upper.contains("0A000H")
            || upper.contains("0XA000")
        {
            out.push_unique(AutoPanel::Screen, "Direct video memory segment (B800h/A000h)");
        }

        let mut i = 0;
        if tokens[0].ends_with(':') && tokens.len() > 1 {
            i = 1;
        }
        let op = tokens[i];

        match op {
            "INT" => {
                if let Some(arg) = tokens.get(i + 1) {
                    if let Some(int_no) = parse_asm_int(arg) {
                        if matches!(int_no, 0x10 | 0x16 | 0x21) {
                            out.push_unique(
                                AutoPanel::Screen,
                                format!("Console/video interrupt INT {:02X}h", int_no),
                            );
                        }
                    }
                }
            }
            "PRINT" | "PRINTN" | "PUTC" | "PTHIS" => {
                out.push_unique(AutoPanel::Screen, format!("Text output macro {op}"));
            }
            "PUSH" | "POP" | "PUSHA" | "POPA" | "PUSHF" | "POPF" | "CALL" | "RET" | "RETF"
            | "IRET" => {
                out.push_unique(AutoPanel::Stack, format!("Stack/call instruction {op}"));
            }
            "IN" => {
                if let Some(port_tok) = tokens.get(i + 2) {
                    if let Some(port) = parse_asm_int(port_tok).and_then(|p| u16::try_from(p).ok()) {
                        if let Some(panel) = detect_runtime_panel(port) {
                            out.push_unique(panel, format!("IN from port {port}"));
                        }
                    }
                }
            }
            "OUT" => {
                if let Some(port_tok) = tokens.get(i + 1) {
                    if let Some(port) = parse_asm_int(port_tok).and_then(|p| u16::try_from(p).ok()) {
                        if let Some(panel) = detect_runtime_panel(port) {
                            out.push_unique(panel, format!("OUT to port {port}"));
                        }
                    }
                }
            }
            _ => {
                if is_fpu_opcode(op) {
                    out.push_unique(AutoPanel::Fpu, format!("8087 FPU instruction {op}"));
                }
            }
        }

        // Data variables: `DB` / `DW` / `DD`
        if tokens.iter().any(|&t| matches!(t, "DB" | "DW" | "DD")) {
            out.push_unique(AutoPanel::Vars, "Data variable definition (DB/DW/DD)");
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_screen_stack_vars_fpu_and_devices() {
        let src = r#"
            ORG 100h
            msg DB 'Hi$', 0
            MOV AX, 0B800h
            MOV DX, OFFSET msg
            MOV AH, 09h
            INT 21h
            CALL helper
            FINIT
            OUT 199, AL
            IN AL, 125
            RET
        helper:
            PUSH AX
            OUT 4, AL
            POP AX
            RET
        "#;

        let analysis = analyze_source(src);
        assert!(analysis.panels.contains(&AutoPanel::SourceCode));
        assert!(analysis.panels.contains(&AutoPanel::Registers));
        assert!(analysis.panels.contains(&AutoPanel::Screen));
        assert!(analysis.panels.contains(&AutoPanel::Vars));
        assert!(analysis.panels.contains(&AutoPanel::Stack));
        assert!(analysis.panels.contains(&AutoPanel::Fpu));
        assert!(analysis.panels.contains(&AutoPanel::LedDisplay));
        assert!(analysis.panels.contains(&AutoPanel::Thermometer));
        assert!(analysis.panels.contains(&AutoPanel::TrafficLights));
    }

    #[test]
    fn runtime_port_mapping_covers_all_devices() {
        assert_eq!(detect_runtime_panel(4), Some(AutoPanel::TrafficLights));
        assert_eq!(detect_runtime_panel(7), Some(AutoPanel::StepperMotor));
        assert_eq!(detect_runtime_panel(9), Some(AutoPanel::Robot));
        assert_eq!(detect_runtime_panel(110), Some(AutoPanel::SimpleIo));
        assert_eq!(detect_runtime_panel(112), Some(AutoPanel::SimpleIo));
        assert_eq!(detect_runtime_panel(125), Some(AutoPanel::Thermometer));
        assert_eq!(detect_runtime_panel(127), Some(AutoPanel::Thermometer));
        assert_eq!(detect_runtime_panel(130), Some(AutoPanel::Printer));
        assert_eq!(detect_runtime_panel(199), Some(AutoPanel::LedDisplay));
        assert_eq!(detect_runtime_panel(42), None);
    }
}
