#![forbid(unsafe_code)]

use emu8086_core::assembler::assemble;
use emu8086_core::cpu::Cpu8086;
use emu8086_core::types::{flag_masks, hex4, phys_addr, CpuStatus, RegisterState};
use emu8086_smart::context::{analyze_source, AutoPanel};
use emu8086_smart::cp437::{render_ascii_table_rgba, render_screen_rgba, CP437_UNICODE};
use emu8086_smart::delta::{diff_regs, StepDelta};
use emu8086_smart::i18n::{t, Locale};
use emu8086_smart::lsp::{analyze_diagnostics, completions, hover_doc, tokenize_line, TokenKind};
use rune::tok::{self, type_};
use rune::{
    col, el, row, text, text_input, AppSpec, Color, Cx, El, ImageFilter, LineFill, Pixels,
    ScrollSpec, Span, TextEdit, TextStyle,
};
use std::collections::HashMap;

const fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color { r, g, b, a: 1.0 }
}

const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color { r, g, b, a }
}

const DEMO_LED_SCREEN_ASM: &str = r#"ORG 100h
; Hello World + LED Display + Stack
MOV AX, 0B800h
MOV DS, AX
MOV BX, 0000h
MOV AL, 'H'
MOV AH, 0Eh
MOV [BX], AX
PUSH AX
MOV AL, 42
OUT 199, AL
POP BX
HLT
"#;

const DEMO_STEPPER_ASM: &str = r#"ORG 100h
; Stepper Motor + Traffic Lights
MOV AL, 00000011b
OUT 7, AL
MOV AL, 04h
OUT 4, AL
HLT
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveTab {
    Ide,
    AsciiTable,
    Help,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NumFormat {
    Hex,
    Dec,
    Bin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScreenMode {
    Text80x25,
    Numeric,
}

struct AppState {
    locale: Locale,
    dark: bool,
    tab: ActiveTab,
    num_format: NumFormat,
    screen_mode: ScreenMode,
    editor: TextEdit,
    cpu: Cpu8086,
    prev_regs: RegisterState,
    delta: StepDelta,
    auto_panels: Vec<AutoPanel>,
    addr_to_line: HashMap<u32, usize>,
    active_line: Option<usize>,
    screen_px: Pixels,
    ascii_px: Pixels,
    selected_ascii: u8,
    help_query: String,
    status_msg: String,
}

impl AppState {
    fn new(locale: Locale, tab: ActiveTab, source: &str) -> Self {
        let mut s = Self {
            locale,
            dark: true,
            tab,
            num_format: NumFormat::Hex,
            screen_mode: ScreenMode::Text80x25,
            editor: TextEdit::new(source),
            cpu: Cpu8086::new(),
            prev_regs: RegisterState::default(),
            delta: StepDelta { changed_regs: Vec::new(), changed_flags: Vec::new() },
            auto_panels: Vec::new(),
            addr_to_line: HashMap::new(),
            active_line: None,
            screen_px: Pixels::new(),
            ascii_px: Pixels::new(),
            selected_ascii: 0xDB,
            help_query: "MOV".to_string(),
            status_msg: String::new(),
        };
        s.assemble_and_load();
        s.refresh_ascii_pixels();
        s
    }

    fn current_source_line(&self) -> Option<usize> {
        let pc = phys_addr(self.cpu.regs.cs, self.cpu.regs.ip) as u32;
        self.addr_to_line.get(&pc).copied()
    }

    fn assemble_and_load(&mut self) {
        let src = self.editor.text.clone();
        let analysis = analyze_source(&src);
        self.auto_panels = analysis.panels;
        let res = assemble(&src);
        if res.errors.is_empty() {
            self.addr_to_line = res.addr_to_line.clone();
            self.cpu.load_program(&res);
            self.prev_regs = self.cpu.regs.clone();
            self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
            self.active_line = self.current_source_line();
            self.status_msg = format!("OK ({} bytes)", res.binary.len());
        } else {
            self.status_msg = res.errors[0].message.clone();
        }
        self.refresh_screen_pixels();
    }

    fn step_forward(&mut self) {
        self.prev_regs = self.cpu.regs.clone();
        let _step = self.cpu.step();
        self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
        self.active_line = self.current_source_line();
        self.refresh_screen_pixels();
    }

    fn step_back(&mut self) {
        self.prev_regs = self.cpu.regs.clone();
        let _ = self.cpu.step_back();
        self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
        self.active_line = self.current_source_line();
        self.refresh_screen_pixels();
    }

    fn run_all(&mut self) {
        self.prev_regs = self.cpu.regs.clone();
        for _ in 0..256 {
            let r = self.cpu.step();
            if r.status == CpuStatus::Halted || r.status == CpuStatus::Error || r.error.is_some() {
                break;
            }
        }
        self.active_line = self.current_source_line();
        self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
        self.refresh_screen_pixels();
    }

    fn refresh_screen_pixels(&self) {
        let (w, h, rgba) = render_screen_rgba(&self.cpu.ram, 40, 12, 2);
        self.screen_px.set(w, h, rgba);
    }

    fn refresh_ascii_pixels(&self) {
        let (w, h, rgba) = render_ascii_table_rgba(Some(self.selected_ascii));
        self.ascii_px.set(w, h, rgba);
    }

    fn fmt_u16(&self, v: u16) -> String {
        match self.num_format {
            NumFormat::Hex => format!("0x{}", hex4(v)),
            NumFormat::Dec => format!("{v}"),
            NumFormat::Bin => format!("{v:016b}"),
        }
    }
}

fn chip(label: &str, active: bool, accent: Color, surface: Color, fg: Color) -> El {
    el().px(10.0)
        .py(5.0)
        .radius(6.0)
        .fill(if active { accent } else { surface })
        .child(text(label).font(type_::LABEL).color(if active { Color::WHITE } else { fg }))
}

fn syntax_spans(src: &str, dark: bool) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut offset = 0usize;
    for line in src.split('\n') {
        for (start, end, kind) in tokenize_line(line) {
            let color = match kind {
                TokenKind::Instruction => Some(rgb(0.45, 0.72, 1.0)),
                TokenKind::Register => Some(rgb(0.95, 0.65, 0.32)),
                TokenKind::Directive => Some(rgb(0.78, 0.55, 0.98)),
                TokenKind::Number => Some(rgb(0.55, 0.88, 0.62)),
                TokenKind::String => Some(rgb(0.95, 0.82, 0.45)),
                TokenKind::Comment => Some(if dark {
                    rgba(1.0, 1.0, 1.0, 0.42)
                } else {
                    rgba(0.0, 0.0, 0.0, 0.45)
                }),
                TokenKind::Label | TokenKind::Macro => Some(rgb(0.38, 0.85, 0.85)),
                TokenKind::Plain => None,
            };
            if let Some(c) = color {
                spans.push(Span::new(offset + start, offset + end).color(c));
            }
        }
        offset += line.len() + 1;
    }
    spans
}

fn active_line_fill(src: &str, line_1based: Option<usize>) -> Vec<LineFill> {
    let Some(target) = line_1based else { return Vec::new() };
    let mut offset = 0usize;
    for (idx, line) in src.split('\n').enumerate() {
        let len = line.len();
        if idx + 1 == target {
            return vec![LineFill::new(offset, offset + len.max(1))
                .bg(rgba(0.25, 0.55, 1.0, 0.18))
                .left_bar(3.0, rgb(0.35, 0.68, 1.0))];
        }
        offset += len + 1;
    }
    Vec::new()
}

fn view(s: &AppState, _: &mut Cx<AppState>) -> El {
    let t_tok = tok::theme(s.dark);
    let accent = tok::accent(0, s.dark);
    let l = s.locale;
    let card_bg = if s.dark {
        rgba(1.0, 1.0, 1.0, 0.05)
    } else {
        rgba(0.0, 0.0, 0.0, 0.04)
    };
    let border = rgba(0.5, 0.5, 0.6, 0.22);

    // Top bar
    let topbar = row()
        .w_full()
        .px(12.0)
        .py(8.0)
        .gap(8.0)
        .items_center()
        .border(1.0, border)
        .child(text("emu8086 · Rune").font(type_::TITLE).color(t_tok.text))
        .child(
            chip(t(l, "editor"), s.tab == ActiveTab::Ide, accent, card_bg, t_tok.text)
                .key("tab_ide")
                .on_press(|s: &mut AppState| s.tab = ActiveTab::Ide),
        )
        .child(
            chip(t(l, "ascii_table"), s.tab == ActiveTab::AsciiTable, accent, card_bg, t_tok.text)
                .key("tab_ascii")
                .on_press(|s: &mut AppState| s.tab = ActiveTab::AsciiTable),
        )
        .child(
            chip(t(l, "help"), s.tab == ActiveTab::Help, accent, card_bg, t_tok.text)
                .key("tab_help")
                .on_press(|s: &mut AppState| s.tab = ActiveTab::Help),
        )
        .child(el().grow(1.0))
        .child(
            chip(t(l, "run_all"), false, accent, rgb(0.16, 0.58, 0.36), Color::WHITE)
                .key("btn_run")
                .on_press(|s: &mut AppState| s.run_all()),
        )
        .child(
            chip(t(l, "step_back"), false, accent, card_bg, t_tok.text)
                .key("btn_back")
                .on_press(|s: &mut AppState| s.step_back()),
        )
        .child(
            chip(t(l, "step_forward"), false, accent, card_bg, t_tok.text)
                .key("btn_step")
                .on_press(|s: &mut AppState| s.step_forward()),
        )
        .child(
            chip(t(l, "reset"), false, accent, card_bg, t_tok.text)
                .key("btn_reset")
                .on_press(|s: &mut AppState| s.assemble_and_load()),
        )
        .child(
            chip(if l == Locale::Tr { "TR" } else { "EN" }, true, accent, card_bg, t_tok.text)
                .key("btn_locale")
                .on_press(|s: &mut AppState| {
                    s.locale = if s.locale == Locale::Tr { Locale::En } else { Locale::Tr };
                }),
        );

    let body = match s.tab {
        ActiveTab::Ide => {
            let src = s.editor.text.clone();
            let diags = analyze_diagnostics(&src);
            let comps = completions(&src, "MO", l);
            let hover = hover_doc("MOV", l).unwrap_or_default();

            let editor_panel = col()
                .grow(1.0)
                .h_full()
                .min_h(0.0)
                .gap(8.0)
                .padding(10.0)
                .radius(8.0)
                .fill(card_bg)
                .border(1.0, border)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(8.0)
                        .child(text(t(l, "source_code")).font(type_::LABEL).color(t_tok.text))
                        .child(el().grow(1.0))
                        .child(text(format!("LSP: {} diag · {} comp", diags.len(), comps.len())).font(TextStyle::new(11.0, 400.0)).color(t_tok.text_secondary)),
                )
                .child(
                    el().grow(1.0)
                        .w_full()
                        .min_h(0.0)
                        .scroll(ScrollSpec::default())
                        .child(
                            text_input(&s.editor, TextStyle::new(13.0, 400.0).mono())
                                .spans(syntax_spans(&src, s.dark))
                                .line_fills(active_line_fill(&src, s.active_line))
                                .on_edit(|s: &mut AppState| &mut s.editor),
                        ),
                )
                .child(
                    col()
                        .w_full()
                        .padding(8.0)
                        .radius(6.0)
                        .fill(rgba(0.2, 0.4, 0.8, 0.14))
                        .child(text(format!("LSP Hover (MOV): {hover}")).font(TextStyle::new(11.0, 400.0)).color(t_tok.text)),
                );

            // Registers + Flags + Delta
            let reg_rows = [
                ("AX", s.cpu.regs.ax),
                ("BX", s.cpu.regs.bx),
                ("CX", s.cpu.regs.cx),
                ("DX", s.cpu.regs.dx),
                ("SP", s.cpu.regs.sp),
                ("IP", s.cpu.regs.ip),
            ];
            let mut reg_grid = col().w_full().gap(4.0);
            for (name, val) in reg_rows {
                let changed = s.delta.changed_regs.iter().any(|(r, _, _)| *r == name);
                reg_grid = reg_grid.child(
                    row()
                        .w_full()
                        .px(8.0)
                        .py(4.0)
                        .radius(4.0)
                        .fill(if changed { rgba(0.95, 0.55, 0.15, 0.24) } else { Color::TRANSPARENT })
                        .child(text(name).font(TextStyle::new(12.0, 600.0).mono()).color(t_tok.text))
                        .child(el().grow(1.0))
                        .child(text(s.fmt_u16(val)).font(TextStyle::new(12.0, 400.0).mono()).color(if changed { rgb(1.0, 0.78, 0.35) } else { t_tok.text_secondary })),
                );
            }

            let flags = s.cpu.regs.flags;
            let flag_line = format!(
                "CF={} ZF={} SF={} OF={}",
                usize::from((flags & flag_masks::CF) != 0),
                usize::from((flags & flag_masks::ZF) != 0),
                usize::from((flags & flag_masks::SF) != 0),
                usize::from((flags & flag_masks::OF) != 0),
            );

            // Auto-detected badges
            let mut auto_row = row().w_full().gap(6.0).scroll_x();
            for p in &s.auto_panels {
                auto_row = auto_row.child(chip(&format!("{p:?}"), true, rgb(0.22, 0.52, 0.72), card_bg, t_tok.text));
            }

            let screen_box = col()
                .w_full()
                .gap(6.0)
                .padding(8.0)
                .radius(8.0)
                .fill(card_bg)
                .border(1.0, border)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(6.0)
                        .child(text(t(l, "screen")).font(type_::LABEL).color(t_tok.text))
                        .child(el().grow(1.0))
                        .child(
                            chip(
                                if s.screen_mode == ScreenMode::Text80x25 { "80x25" } else { "Numeric" },
                                false,
                                accent,
                                card_bg,
                                t_tok.text,
                            )
                            .key("btn_screen_mode")
                            .on_press(|s: &mut AppState| {
                                s.screen_mode = if s.screen_mode == ScreenMode::Text80x25 {
                                    ScreenMode::Numeric
                                } else {
                                    ScreenMode::Text80x25
                                };
                            }),
                        ),
                )
                .child(if s.screen_mode == ScreenMode::Text80x25 {
                    el().w(320.0).h(144.0).pixels(&s.screen_px).image_filter(ImageFilter::Nearest)
                } else {
                    let b0 = s.cpu.ram[0xB8000];
                    let b1 = s.cpu.ram[0xB8001];
                    text(format!("B800:0000 -> byte=0x{b0:02X} ({b0}) attr=0x{b1:02X}"))
                        .font(TextStyle::new(12.0, 400.0).mono())
                        .color(t_tok.text)
                });

            // LED Device preview if auto-opened
            let led_val = s.cpu.port_bus.read_byte(199);
            let led_box = col()
                .w_full()
                .padding(8.0)
                .radius(8.0)
                .fill(card_bg)
                .border(1.0, border)
                .child(text(format!("{} (Port 199): {led_val}", t(l, "led_display"))).font(type_::LABEL).color(rgb(0.95, 0.35, 0.35)));

            let right_panel = col()
                .w(360.0)
                .h_full()
                .min_h(0.0)
                .gap(8.0)
                .child(
                    col()
                        .w_full()
                        .padding(8.0)
                        .radius(8.0)
                        .fill(card_bg)
                        .border(1.0, border)
                        .gap(6.0)
                        .child(text(t(l, "auto_opened")).font(TextStyle::new(11.0, 400.0)).color(t_tok.text_secondary))
                        .child(auto_row),
                )
                .child(
                    col()
                        .w_full()
                        .padding(8.0)
                        .radius(8.0)
                        .fill(card_bg)
                        .border(1.0, border)
                        .gap(4.0)
                        .child(
                            row()
                                .w_full()
                                .child(text(t(l, "registers")).font(type_::LABEL).color(t_tok.text))
                                .child(el().grow(1.0))
                                .child(
                                    chip(
                                        match s.num_format {
                                            NumFormat::Hex => "HEX",
                                            NumFormat::Dec => "DEC",
                                            NumFormat::Bin => "BIN",
                                        },
                                        false,
                                        accent,
                                        card_bg,
                                        t_tok.text,
                                    )
                                    .key("btn_fmt")
                                    .on_press(|s: &mut AppState| {
                                        s.num_format = match s.num_format {
                                            NumFormat::Hex => NumFormat::Dec,
                                            NumFormat::Dec => NumFormat::Bin,
                                            NumFormat::Bin => NumFormat::Hex,
                                        };
                                    }),
                                ),
                        )
                        .child(reg_grid)
                        .child(text(flag_line).font(TextStyle::new(11.0, 500.0).mono()).color(t_tok.text_secondary)),
                )
                .child(screen_box)
                .child(led_box);

            row().w_full().grow(1.0).min_h(0.0).gap(10.0).child(editor_panel).child(right_panel)
        }
        ActiveTab::AsciiTable => {
            let ch = CP437_UNICODE[s.selected_ascii as usize];
            col()
                .w_full()
                .grow(1.0)
                .gap(12.0)
                .center()
                .child(text(t(l, "ascii_table")).font(type_::TITLE).color(t_tok.text))
                .child(el().w(320.0).h(320.0).pixels(&s.ascii_px).image_filter(ImageFilter::Nearest))
                .child(
                    text(format!(
                        "CP437 0x{:02X} ({}) | Bin {:08b} | Unicode '{}'",
                        s.selected_ascii, s.selected_ascii, s.selected_ascii, ch
                    ))
                    .font(TextStyle::new(13.0, 500.0).mono())
                    .color(t_tok.text),
                )
        }
        ActiveTab::Help => {
            let doc = hover_doc(&s.help_query, l).unwrap_or_default();
            col()
                .w_full()
                .grow(1.0)
                .gap(12.0)
                .padding(12.0)
                .child(text(t(l, "help")).font(type_::TITLE).color(t_tok.text))
                .child(text(format!("Topic: {}", s.help_query)).font(type_::LABEL).color(accent))
                .child(text(doc).font(type_::BODY).color(t_tok.text))
                .child(
                    chip(t(l, "try_in_editor"), true, accent, card_bg, Color::WHITE)
                        .key("btn_try_help")
                        .on_press(|s: &mut AppState| {
                            s.editor = TextEdit::new(DEMO_STEPPER_ASM);
                            s.tab = ActiveTab::Ide;
                            s.assemble_and_load();
                        }),
                )
        }
    };

    col()
        .w_full()
        .h_full()
        .fill(t_tok.bg)
        .gap(10.0)
        .padding(10.0)
        .child(topbar)
        .child(body)
}

fn main() {
    rune::run(AppSpec::<AppState> {
        scenes: &[
            ("ide-tr", |s| {
                s.locale = Locale::Tr;
                s.step_forward();
                s.step_forward();
            }),
            ("run-led-screen", |s| {
                s.locale = Locale::En;
                s.run_all();
            }),
            ("ascii-cp437", |s| {
                s.tab = ActiveTab::AsciiTable;
            }),
            ("help-tr", |s| {
                s.locale = Locale::Tr;
                s.tab = ActiveTab::Help;
            }),
        ],
        ..AppSpec::new("emu8086 Rune Demo", (1120.0, 720.0), || AppState::new(Locale::Tr, ActiveTab::Ide, DEMO_LED_SCREEN_ASM), view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn runtime_step_updates_delta_and_toggles_locale() {
        let env = Env { system_dark: true, scale: 1.0 };
        let mut rt = Runtime::new(
            AppState::new(Locale::Tr, ActiveTab::Ide, DEMO_LED_SCREEN_ASM),
            view,
            (1120.0, 720.0),
            env,
        );
        rt.frame(0.0);
        assert!(rt.state.auto_panels.contains(&AutoPanel::Screen));
        assert!(rt.state.auto_panels.contains(&AutoPanel::LedDisplay));
        assert!(rt.state.auto_panels.contains(&AutoPanel::Stack));

        let (x, y) = rt.find("btn_run").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.cpu.port_bus.read_byte(199), 42);
        assert_eq!(rt.state.cpu.ram[0xB8000], b'H');

        let (lx, ly) = rt.find("btn_locale").unwrap();
        rt.pointer_down(lx, ly);
        rt.pointer_up(lx, ly);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.locale, Locale::En);
    }
}
