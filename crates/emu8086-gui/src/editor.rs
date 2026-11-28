//! Win95 8086 source code editor with left line-number gutter, syntax highlighting,
//! deferred live diagnostics (suppressed on the active cursor line), and New Template chooser.

use crate::theme::{
    win95_sunken_frame, WIN95_BLACK, WIN95_FACE, WIN95_NAVY, WIN95_SHADOW, WIN95_WHITE,
};
use eframe::egui::{self, text::LayoutJob, Color32, FontId, Pos2, Stroke, TextFormat};
use std::collections::HashSet;

pub const DEFAULT_SOURCE: &str = r#"name "hello"
org 100h

mov ah, 09h
mov dx, offset msg
int 21h

mov ax, 1234h
mov bx, 0056h
add ax, bx

mov ah, 4Ch
mov al, 0
int 21h

msg db 'Hello from Cross-Platform Rust emu8086 v4.08!$'
"#;

pub const EXAMPLES: [(&str, &str); 8] = [
    ("Hello World (INT 21h)", DEFAULT_SOURCE),
    (
        "LED Display Counter",
        "#start=led_display.exe#\nname \"led\"\norg 100h\nmov ax, 408\nout 199, ax\nmov ax, -123\nout 199, ax\nhlt\n",
    ),
    (
        "Traffic Lights",
        "#start=traffic_lights.exe#\nname \"traffic\"\norg 100h\nmov ax, 0249h\nout 4, ax\nhlt\n",
    ),
    (
        "Stepper Motor",
        "#start=stepper_motor.exe#\nname \"stepper\"\norg 100h\nmov al, 01h\nout 7, al\nmov al, 03h\nout 7, al\nmov al, 02h\nout 7, al\nhlt\n",
    ),
    (
        "Thermometer Heater",
        "#start=thermometer.exe#\nname \"thermo\"\norg 100h\nmov al, 1\nout 127, al\nin al, 125\nhlt\n",
    ),
    (
        "Robot Maze",
        "#start=robot.exe#\nname \"robot\"\norg 100h\nmov al, 1\nout 9, al\nhlt\n",
    ),
    (
        "Printer Output",
        "#start=printer.exe#\nname \"printer\"\norg 100h\nmov al, 'O'\nout 130, al\nmov al, 'K'\nout 130, al\nhlt\n",
    ),
    (
        "VGA Mode 13h Pixel",
        "#start=vga_state.exe#\nname \"vga\"\norg 100h\nmov ax, 0013h\nint 10h\nmov ax, 0A000h\nmov es, ax\nmov di, 32100\nmov byte ptr es:[di], 14\nhlt\n",
    ),
];

pub const TEMPLATES: [(&str, &str, &str); 5] = [
    (
        "COM template  (org 100h - simple .com)",
        "New: COM template (org 100h)",
        "org 100h\n\nmov ax, 1\nret\n",
    ),
    (
        "EXE template  (data/code segments - .exe)",
        "New: EXE template",
        "data segment\n    msg db 'Hello EXE!$'\nends\n\ncode segment\nstart:\n    mov ax, data\n    mov ds, ax\n\n    mov ah, 4Ch\n    int 21h\nends\nend start\n",
    ),
    (
        "BIN template  (#make_bin# - raw binary)",
        "New: BIN template",
        "#make_bin#\norg 0\n\nmov ax, 1234h\nhlt\n",
    ),
    (
        "BOOT template (#make_boot# - org 7C00h)",
        "New: BOOT template (org 7C00h)",
        "#make_boot#\norg 7C00h\n\nmov ax, 0E41h\nint 10h\nhlt\n",
    ),
    ("Empty workspace  (blank file)", "New: Empty workspace", ""),
];

const REGISTERS_8086: &[&str] = &[
    "AX", "BX", "CX", "DX", "AL", "AH", "BL", "BH", "CL", "CH", "DL", "DH",
    "SI", "DI", "BP", "SP", "IP", "CS", "DS", "ES", "SS", "FLAGS",
];

const INSTRUCTIONS_8086: &[&str] = &[
    "MOV", "XCHG", "PUSH", "POP", "PUSHF", "POPF", "PUSHA", "POPA", "LEA", "LDS", "LES",
    "IN", "OUT", "XLAT", "LAHF", "SAHF",
    "ADD", "ADC", "SUB", "SBB", "INC", "DEC", "NEG", "CMP", "MUL", "IMUL", "DIV", "IDIV",
    "CBW", "CWD", "DAA", "DAS", "AAA", "AAS", "AAM", "AAD",
    "AND", "OR", "XOR", "NOT", "TEST", "SHL", "SAL", "SHR", "SAR", "ROL", "ROR", "RCL", "RCR",
    "JMP", "CALL", "RET", "RETF", "IRET", "INT", "INTO", "HLT", "NOP", "WAIT", "LOCK",
    "JE", "JZ", "JNE", "JNZ", "JL", "JNGE", "JLE", "JNG", "JG", "JNLE", "JGE", "JNL",
    "JB", "JNAE", "JC", "JBE", "JNA", "JA", "JNBE", "JAE", "JNB", "JNC",
    "JS", "JNS", "JO", "JNO", "JP", "JPE", "JNP", "JPO", "JCXZ",
    "LOOP", "LOOPE", "LOOPZ", "LOOPNE", "LOOPNZ",
    "REP", "REPE", "REPZ", "REPNE", "REPNZ",
    "MOVSB", "MOVSW", "CMPSB", "CMPSW", "SCASB", "SCASW", "LODSB", "LODSW", "STOSB", "STOSW",
    "CLC", "STC", "CMC", "CLD", "STD", "CLI", "STI",
    "ORG", "DB", "DW", "DD", "DUP", "EQU", "PROC", "ENDP", "MACRO", "ENDM",
    "SEGMENT", "ENDS", "END", "OFFSET", "BYTE", "WORD", "PTR", "NAME", "INCLUDE",
];

pub fn build_syntax_layout_job(src: &str, error_lines: &HashSet<usize>) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font = FontId::monospace(12.5);
    let total_lines = src.split('\n').count();

    for (line_idx, raw_line) in src.split('\n').enumerate() {
        let ln = line_idx + 1;
        let is_err = error_lines.contains(&ln);
        let bg = if is_err {
            Color32::from_rgb(0xFF, 0xE4, 0xE4)
        } else {
            Color32::TRANSPARENT
        };
        let underline = if is_err {
            Stroke::new(1.4_f32, Color32::from_rgb(0xCC, 0x00, 0x00))
        } else {
            Stroke::NONE
        };

        let make_fmt = |color: Color32| TextFormat {
            font_id: font.clone(),
            color,
            background: bg,
            underline,
            ..Default::default()
        };

        let chars: Vec<(usize, char)> = raw_line.char_indices().collect();
        let n = chars.len();
        let mut i = 0;

        while i < n {
            let (byte_start, ch) = chars[i];
            if ch == ';' {
                job.append(&raw_line[byte_start..], 0.0, make_fmt(Color32::from_rgb(0x66, 0x66, 0x66)));
                break;
            }
            if ch == '\'' || ch == '"' {
                let q = ch;
                i += 1;
                while i < n && chars[i].1 != q {
                    i += 1;
                }
                if i < n && chars[i].1 == q {
                    i += 1;
                }
                let byte_end = if i < n { chars[i].0 } else { raw_line.len() };
                job.append(
                    &raw_line[byte_start..byte_end],
                    0.0,
                    make_fmt(Color32::from_rgb(0xAA, 0x55, 0x00)),
                );
                continue;
            }
            if ch.is_ascii_digit() {
                while i < n && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '_') {
                    i += 1;
                }
                let byte_end = if i < n { chars[i].0 } else { raw_line.len() };
                job.append(
                    &raw_line[byte_start..byte_end],
                    0.0,
                    make_fmt(Color32::from_rgb(0x00, 0x77, 0x55)),
                );
                continue;
            }
            if ch.is_ascii_alphabetic() || ch == '_' {
                while i < n && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '_') {
                    i += 1;
                }
                let byte_end = if i < n { chars[i].0 } else { raw_line.len() };
                let tok = &raw_line[byte_start..byte_end];
                let up = tok.to_ascii_uppercase();
                let color = if REGISTERS_8086.contains(&up.as_str()) {
                    Color32::from_rgb(0x88, 0x00, 0x00)
                } else if INSTRUCTIONS_8086.contains(&up.as_str()) {
                    Color32::from_rgb(0x00, 0x00, 0xCC)
                } else {
                    WIN95_BLACK
                };
                job.append(tok, 0.0, make_fmt(color));
                continue;
            }
            i += 1;
            let byte_end = if i < n { chars[i].0 } else { raw_line.len() };
            job.append(&raw_line[byte_start..byte_end], 0.0, make_fmt(WIN95_BLACK));
        }

        if line_idx + 1 < total_lines {
            job.append(
                "\n",
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color: WIN95_BLACK,
                    ..Default::default()
                },
            );
        }
    }

    job
}

pub fn word_at_char_index(src: &str, char_idx: usize) -> String {
    let chars: Vec<char> = src.chars().collect();
    let idx = char_idx.min(chars.len());
    let mut s = idx;
    while s > 0 && (chars[s - 1].is_ascii_alphanumeric() || chars[s - 1] == '_') {
        s -= 1;
    }
    let mut e = idx;
    while e < chars.len() && (chars[e].is_ascii_alphanumeric() || chars[e] == '_') {
        e += 1;
    }
    chars[s..e].iter().collect()
}

pub fn line_for_char_index(src: &str, char_idx: usize) -> usize {
    src.chars().take(char_idx).filter(|&c| c == '\n').count() + 1
}

/// Renders the Win95 source editor with a synchronized left line-number gutter.
/// Returns `(text_changed, cursor_line_1based, word_under_cursor)`.
pub fn show_source_editor(
    ui: &mut egui::Ui,
    source: &mut String,
    visible_error_lines: &HashSet<usize>,
) -> (bool, usize, String) {
    let mut changed = false;
    let mut cursor_line = 1usize;
    let mut cursor_word = String::new();

    win95_sunken_frame(ui, WIN95_WHITE, |ui| {
        egui::ScrollArea::both()
            .id_salt("main_editor_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    // Left Win95 line-number gutter
                    let line_count = source.bytes().filter(|&b| b == b'\n').count() + 1;
                    let mut gutter_job = LayoutJob::default();
                    let font = FontId::monospace(12.5);
                    for ln in 1..=line_count {
                        let is_err = visible_error_lines.contains(&ln);
                        let fmt = TextFormat {
                            font_id: font.clone(),
                            color: if is_err {
                                Color32::from_rgb(0xCC, 0x00, 0x00)
                            } else {
                                Color32::from_rgb(0x40, 0x40, 0x40)
                            },
                            background: if is_err {
                                Color32::from_rgb(0xFF, 0xE4, 0xE4)
                            } else {
                                WIN95_FACE
                            },
                            ..Default::default()
                        };
                        if ln < line_count {
                            gutter_job.append(&format!("{:>3} \n", ln), 0.0, fmt);
                        } else {
                            gutter_job.append(&format!("{:>3} ", ln), 0.0, fmt);
                        }
                    }
                    let gutter_resp = egui::Frame::NONE
                        .fill(WIN95_FACE)
                        .inner_margin(egui::Margin {
                            left: 4,
                            right: 4,
                            top: 2,
                            bottom: 2,
                        })
                        .show(ui, |ui| {
                            ui.add(egui::Label::new(gutter_job).selectable(false));
                        });

                    // Crisp 1px #808080 vertical divider between gutter and code
                    let gr = gutter_resp.response.rect;
                    ui.painter().line_segment(
                        [Pos2::new(gr.max.x, gr.min.y), Pos2::new(gr.max.x, gr.max.y)],
                        Stroke::new(1.0_f32, WIN95_SHADOW),
                    );

                    // Right: Syntax-highlighted TextEdit (exact same FontId & vertical margin)
                    let err_clone = visible_error_lines.clone();
                    let mut layouter = move |ui: &egui::Ui, text: &str, _wrap_width: f32| {
                        let job = build_syntax_layout_job(text, &err_clone);
                        ui.fonts(|f| f.layout_job(job))
                    };

                    let output = egui::Frame::NONE
                        .inner_margin(egui::Margin {
                            left: 4,
                            right: 2,
                            top: 2,
                            bottom: 2,
                        })
                        .show(ui, |ui| {
                            egui::TextEdit::multiline(source)
                                .id_salt("main_code_textedit")
                                .font(FontId::monospace(12.5))
                                .code_editor()
                                .frame(false)
                                .margin(egui::Margin::ZERO)
                                .desired_width(f32::INFINITY)
                                .desired_rows(26)
                                .layouter(&mut layouter)
                                .show(ui)
                        })
                        .inner;

                    changed = output.response.changed();
                    if let Some(range) = output.cursor_range {
                        let cidx = range.primary.ccursor.index;
                        cursor_line = line_for_char_index(source, cidx);
                        cursor_word = word_at_char_index(source, cidx);
                    } else {
                        cursor_line = 0;
                    }
                });
            });
    });

    (changed, cursor_line, cursor_word)
}

/// Modal Win95 "New - Choose Template" window.
pub fn show_new_template_window(
    ctx: &egui::Context,
    open: &mut bool,
    source: &mut String,
    status: &mut String,
) -> bool {
    let mut picked = false;
    let mut keep_open = *open;
    egui::Window::new("New - Choose Template")
        .open(&mut keep_open)
        .collapsible(false)
        .resizable(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            ui.label("Select a template for the new 8086 source file:");
            ui.add_space(6.0);
            for (lbl, st, tmpl) in TEMPLATES {
                if ui
                    .add_sized([340.0, 24.0], egui::Button::new(lbl))
                    .clicked()
                {
                    *source = tmpl.to_string();
                    *status = st.to_string();
                    picked = true;
                }
            }
            ui.add_space(6.0);
            if ui.button("Cancel").clicked() {
                picked = true;
            }
        });
    if picked {
        *open = false;
    } else {
        *open = keep_open;
    }
    picked
}

/// Filter out errors on the currently edited cursor line so diagnostics appear
/// only when moving to another line.
pub fn filter_inactive_line_errors<T>(
    items: &[T],
    cursor_line: usize,
    line_of: impl Fn(&T) -> usize,
) -> Vec<&T> {
    items.iter().filter(|e| line_of(e) != cursor_line).collect()
}

pub fn render_help_doc_rich(ui: &mut egui::Ui, text: &str) {
    let mut job = LayoutJob::default();
    let font = FontId::monospace(12.5);
    for (i, line) in text.split('\n').enumerate() {
        let (display_line, fmt) = if let Some(h1) = line.strip_prefix("# ") {
            (
                h1,
                TextFormat {
                    font_id: FontId::proportional(15.0),
                    color: WIN95_NAVY,
                    ..Default::default()
                },
            )
        } else if let Some(h2) = line.strip_prefix("## ") {
            (
                h2,
                TextFormat {
                    font_id: FontId::proportional(13.0),
                    color: Color32::from_rgb(0x80, 0x00, 0x00),
                    ..Default::default()
                },
            )
        } else if line.starts_with("  ") && !line.trim().is_empty() {
            (
                line,
                TextFormat {
                    font_id: font.clone(),
                    color: Color32::from_rgb(0x00, 0x00, 0xAA),
                    background: Color32::from_rgb(0xF2, 0xF2, 0xEC),
                    ..Default::default()
                },
            )
        } else {
            (
                line,
                TextFormat {
                    font_id: font.clone(),
                    color: WIN95_BLACK,
                    ..Default::default()
                },
            )
        };
        if i > 0 {
            job.append("\n", 0.0, TextFormat { font_id: font.clone(), ..Default::default() });
        }
        job.append(display_line, 0.0, fmt);
    }
    ui.add(egui::Label::new(job).selectable(true).wrap());
}

#[cfg(test)]
mod tests {
    use super::{filter_inactive_line_errors, line_for_char_index, word_at_char_index};

    #[test]
    fn cursor_helpers_and_deferred_error_filter_work() {
        let s = "org 100h\nmov ax, bx\nhlt\n";
        assert_eq!(line_for_char_index(s, 0), 1);
        assert_eq!(line_for_char_index(s, 10), 2);
        assert_eq!(word_at_char_index(s, 10), "mov");
        let errs = vec![(2usize, "e2"), (3usize, "e3")];
        assert_eq!(filter_inactive_line_errors(&errs, 2, |e| e.0), vec![&(3, "e3")]);
    }
}
