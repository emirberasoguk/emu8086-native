#![forbid(unsafe_code)]

mod devices;
mod panels;

use emu8086_core::assembler::assemble;
use emu8086_core::cpu::disassembler::disassemble_range;
use emu8086_core::cpu::Cpu8086;
use emu8086_core::types::{flag_masks, hex4, phys_addr, CpuStatus, RegisterState, SymbolEntry};
use emu8086_smart::context::{analyze_source, detect_runtime_panel, AutoPanel};
use emu8086_smart::cp437::{
    render_ascii_table_rgba, render_screen_rgba, render_vga_13h_rgba, CP437_UNICODE,
};
use emu8086_smart::delta::{diff_regs, StepDelta};
use emu8086_smart::help::{find_doc_for_token, help_index, search_docs};
use emu8086_smart::i18n::{t, Locale};
use emu8086_smart::lsp::{analyze_diagnostics, tokenize_line, TokenKind};
use emu8086_smart::templates::{
    export_trace_csv, templates_for_category, TemplateCategory, BUILTIN_TEMPLATES,
};
use rune::tok;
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

const DEMO_VGA_13H_ASM: &str = r#"ORG 100h
; VGA Mode 13h (320x200 256-color)
MOV AX, 0013h
INT 10h
MOV AX, 0A000h
MOV ES, AX
XOR DI, DI
MOV CX, 3200
MOV AL, 0Ch
FILL_LOOP:
MOV ES:[DI], AL
INC DI
INC AL
LOOP FILL_LOOP
HLT
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThemeMode {
    Win95,
    Dark,
    Light,
}

impl ThemeMode {
    fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Win95 => t(locale, "theme_win95"),
            Self::Dark => t(locale, "theme_dark"),
            Self::Light => t(locale, "theme_light"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ViewMode {
    Editor,
    Emulator,
    Split,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveModal {
    None,
    Ascii,
    Help,
    Templates,
    Calculator,
    Convertor,
    Options,
    About,
    Stack,
    Vars,
    Alu,
    Fpu,
    Devices,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScreenMode {
    Text80x25,
    Text40x25,
    Vga320x200,
    Numeric,
}

impl ScreenMode {
    fn next(self) -> Self {
        match self {
            Self::Text80x25 => Self::Text40x25,
            Self::Text40x25 => Self::Vga320x200,
            Self::Vga320x200 => Self::Numeric,
            Self::Numeric => Self::Text80x25,
        }
    }

    fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Text80x25 => t(locale, "screen_80x25"),
            Self::Text40x25 => t(locale, "screen_40x25"),
            Self::Vga320x200 => t(locale, "screen_vga"),
            Self::Numeric => t(locale, "screen_numeric"),
        }
    }
}

struct PaletteTheme {
    bg: Color,
    face: Color,
    panel_bg: Color,
    titlebar_bg: Color,
    titlebar_text: Color,
    border: Color,
    text: Color,
    muted: Color,
    accent: Color,
    changed_bg: Color,
    changed_fg: Color,
    ip_bg: Color,
    active_line_bg: Color,
    active_line_fg: Color,
    radius: f32,
}

fn resolve_theme(mode: ThemeMode) -> PaletteTheme {
    match mode {
        ThemeMode::Win95 => PaletteTheme {
            bg: rgb(0.753, 0.753, 0.753),           // #C0C0C0
            face: rgb(0.82, 0.82, 0.82),            // Win32 button face
            panel_bg: Color::WHITE,                 // #FFFFFF list/editor bg
            titlebar_bg: rgb(0.0, 0.0, 0.502),      // #000080
            titlebar_text: Color::WHITE,
            border: rgb(0.502, 0.502, 0.502),       // #808080
            text: Color::BLACK,
            muted: rgb(0.32, 0.32, 0.32),
            accent: rgb(0.063, 0.518, 0.816),       // #1084D0
            changed_bg: rgb(1.0, 1.0, 0.80),        // #FFFFCC
            changed_fg: rgb(0.0, 0.0, 1.0),         // #0000FF
            ip_bg: rgb(1.0, 0.96, 0.55),            // yellow highlight
            active_line_bg: rgb(0.0, 0.0, 0.502),   // #000080
            active_line_fg: Color::WHITE,
            radius: 0.0,
        },
        ThemeMode::Dark => {
            let t_tok = tok::theme(true);
            PaletteTheme {
                bg: t_tok.bg,
                face: rgb(0.16, 0.18, 0.23),
                panel_bg: rgb(0.10, 0.12, 0.15),
                titlebar_bg: rgb(0.11, 0.13, 0.17),
                titlebar_text: t_tok.text,
                border: rgba(1.0, 1.0, 1.0, 0.14),
                text: t_tok.text,
                muted: t_tok.text_secondary,
                accent: rgb(0.32, 0.62, 0.98),
                changed_bg: rgba(0.95, 0.82, 0.25, 0.20),
                changed_fg: rgb(0.45, 0.78, 1.0),
                ip_bg: rgba(0.95, 0.82, 0.25, 0.28),
                active_line_bg: rgb(0.16, 0.36, 0.68),
                active_line_fg: Color::WHITE,
                radius: 4.0,
            }
        }
        ThemeMode::Light => {
            let t_tok = tok::theme(false);
            PaletteTheme {
                bg: rgb(0.93, 0.94, 0.96),
                face: rgb(0.97, 0.98, 0.99),
                panel_bg: Color::WHITE,
                titlebar_bg: rgb(0.16, 0.44, 0.86),
                titlebar_text: Color::WHITE,
                border: rgba(0.0, 0.0, 0.0, 0.18),
                text: t_tok.text,
                muted: t_tok.text_secondary,
                accent: rgb(0.16, 0.44, 0.86),
                changed_bg: rgb(1.0, 0.98, 0.78),
                changed_fg: rgb(0.08, 0.28, 0.82),
                ip_bg: rgb(1.0, 0.95, 0.58),
                active_line_bg: rgb(0.12, 0.34, 0.72),
                active_line_fg: Color::WHITE,
                radius: 4.0,
            }
        }
    }
}

struct TraceRow {
    step: u64,
    cs: u16,
    ip: u16,
    mnemonic: String,
    ax: u16,
    bx: u16,
    cx: u16,
    dx: u16,
}

struct AppState {
    locale: Locale,
    theme: ThemeMode,
    mode: ViewMode,
    modal: ActiveModal,
    screen_mode: ScreenMode,
    editor: TextEdit,
    cpu: Cpu8086,
    prev_regs: RegisterState,
    delta: StepDelta,
    auto_panels: Vec<AutoPanel>,
    symbols: Vec<SymbolEntry>,
    addr_to_line: HashMap<u32, usize>,
    active_line: Option<usize>,
    last_watchpoint_hit: Option<usize>,
    trace_log: Vec<TraceRow>,
    last_trace_csv: String,
    screen_px: Pixels,
    ascii_px: Pixels,
    selected_ascii: u8,
    help_search: TextEdit,
    help_category: Option<String>,
    selected_help_id: String,
    template_category: Option<TemplateCategory>,
    calc_a: TextEdit,
    calc_b: TextEdit,
    conv_input: TextEdit,
    mem_seg: u16,
    mem_off: u16,
    status_msg: String,
    compile_ok: bool,
    show_source_pane: bool,
    show_screen_pane: bool,
}

impl AppState {
    fn new(locale: Locale, mode: ViewMode, source: &str) -> Self {
        let first_doc_id = help_index()
            .documents
            .first()
            .map(|d| d.id.clone())
            .unwrap_or_default();
        let mut s = Self {
            locale,
            theme: ThemeMode::Win95,
            mode,
            modal: ActiveModal::None,
            screen_mode: ScreenMode::Text80x25,
            editor: TextEdit::new(source),
            cpu: Cpu8086::new(),
            prev_regs: RegisterState::default(),
            delta: StepDelta {
                changed_regs: Vec::new(),
                changed_flags: Vec::new(),
            },
            auto_panels: Vec::new(),
            symbols: Vec::new(),
            addr_to_line: HashMap::new(),
            active_line: None,
            last_watchpoint_hit: None,
            trace_log: Vec::new(),
            last_trace_csv: String::new(),
            screen_px: Pixels::new(),
            ascii_px: Pixels::new(),
            selected_ascii: 0xDB,
            help_search: TextEdit::new(""),
            help_category: None,
            selected_help_id: first_doc_id,
            template_category: None,
            calc_a: TextEdit::new("100"),
            calc_b: TextEdit::new("2A"),
            conv_input: TextEdit::new("255"),
            mem_seg: 0x0700,
            mem_off: 0x0100,
            status_msg: String::new(),
            compile_ok: true,
            show_source_pane: true,
            show_screen_pane: true,
        };
        s.assemble_and_load();
        s.refresh_ascii_pixels();
        s
    }

    fn current_source_line(&self) -> Option<usize> {
        let pc = phys_addr(self.cpu.regs.cs, self.cpu.regs.ip) as u32;
        self.addr_to_line.get(&pc).copied()
    }

    fn current_token(&self) -> String {
        let line_text = self
            .active_line
            .and_then(|ln| self.editor.text.lines().nth(ln.saturating_sub(1)))
            .or_else(|| self.editor.text.lines().next())
            .unwrap_or("");
        for (s, e, kind) in tokenize_line(line_text) {
            if matches!(
                kind,
                TokenKind::Instruction | TokenKind::Register | TokenKind::Directive
            ) {
                return line_text[s..e].to_string();
            }
        }
        "MOV".to_string()
    }

    fn record_runtime_ports(&mut self) {
        for &port in &self.cpu.last_step_ports {
            if let Some(panel) = detect_runtime_panel(port) {
                if !self.auto_panels.contains(&panel) {
                    self.auto_panels.push(panel);
                }
            }
        }
        if self.cpu.screen.mode == 0x13 && self.screen_mode != ScreenMode::Vga320x200 {
            self.screen_mode = ScreenMode::Vga320x200;
            if !self.auto_panels.contains(&AutoPanel::Screen) {
                self.auto_panels.push(AutoPanel::Screen);
            }
        }
    }

    fn push_trace_row(&mut self, mnemonic: String) {
        if self.trace_log.len() >= 512 {
            self.trace_log.remove(0);
        }
        self.trace_log.push(TraceRow {
            step: self.cpu.step_count,
            cs: self.cpu.regs.cs,
            ip: self.cpu.regs.ip,
            mnemonic,
            ax: self.cpu.regs.ax,
            bx: self.cpu.regs.bx,
            cx: self.cpu.regs.cx,
            dx: self.cpu.regs.dx,
        });
    }

    fn assemble_and_load(&mut self) {
        let src = self.editor.text.clone();
        let analysis = analyze_source(&src);
        self.auto_panels = analysis.panels;
        self.trace_log.clear();
        self.last_watchpoint_hit = None;
        let res = assemble(&src);
        if res.errors.is_empty() {
            self.addr_to_line = res.addr_to_line.clone();
            self.symbols = res.symbols.clone();
            self.cpu.load_program(&res);
            self.prev_regs = self.cpu.regs;
            self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
            self.active_line = self.current_source_line();
            self.mem_seg = self.cpu.regs.cs;
            self.mem_off = self.cpu.regs.ip;
            self.compile_ok = true;
            self.status_msg = format!("Compiled OK ({} bytes)", res.binary.len());
        } else {
            self.compile_ok = false;
            self.status_msg = format!(
                "Line {}: {}",
                res.errors[0].line, res.errors[0].message
            );
        }
        self.refresh_screen_pixels();
    }

    fn step_forward(&mut self) {
        self.prev_regs = self.cpu.regs;
        let step = self.cpu.step();
        self.last_watchpoint_hit = step.watchpoint_hit;
        self.record_runtime_ports();
        self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
        self.active_line = self.current_source_line();
        if let Some(inst) = step.executed {
            self.push_trace_row(inst.mnemonic);
        }
        self.refresh_screen_pixels();
    }

    fn step_over(&mut self) {
        self.prev_regs = self.cpu.regs;
        let step = self.cpu.step_over();
        self.last_watchpoint_hit = step.watchpoint_hit;
        self.record_runtime_ports();
        self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
        self.active_line = self.current_source_line();
        if let Some(inst) = step.executed {
            self.push_trace_row(inst.mnemonic);
        }
        self.refresh_screen_pixels();
    }

    fn step_back(&mut self) {
        self.prev_regs = self.cpu.regs;
        let _ = self.cpu.step_back();
        self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
        self.active_line = self.current_source_line();
        self.refresh_screen_pixels();
    }

    fn run_all(&mut self) {
        self.prev_regs = self.cpu.regs;
        for _ in 0..10_000 {
            let step = self.cpu.step();
            self.last_watchpoint_hit = step.watchpoint_hit;
            self.record_runtime_ports();
            if let Some(inst) = step.executed {
                self.push_trace_row(inst.mnemonic);
            }
            if matches!(self.cpu.status, CpuStatus::Halted | CpuStatus::Error)
                || step.watchpoint_hit.is_some()
            {
                break;
            }
            let pc = phys_addr(self.cpu.regs.cs, self.cpu.regs.ip);
            if self.cpu.breakpoints.contains(&pc) {
                break;
            }
        }
        self.delta = diff_regs(&self.prev_regs, &self.cpu.regs, self.locale);
        self.active_line = self.current_source_line();
        self.refresh_screen_pixels();
    }

    fn clear_screen(&mut self) {
        for addr in 0xB8000..(0xB8000 + 80 * 25 * 2) {
            if addr < self.cpu.ram.len() {
                self.cpu.ram[addr] = 0;
            }
        }
        self.refresh_screen_pixels();
    }

    fn load_code_into_editor(&mut self, code: &str) {
        self.editor = TextEdit::new(code);
        self.modal = ActiveModal::None;
        self.mode = ViewMode::Editor;
        self.assemble_and_load();
    }

    fn jump_help_for_current_token(&mut self) {
        let tok = self.current_token();
        if let Some(doc) = find_doc_for_token(&tok) {
            self.selected_help_id = doc.id.clone();
        }
        self.help_search = TextEdit::new(&tok);
        self.modal = ActiveModal::Help;
    }

    fn export_trace(&mut self) {
        let rows: Vec<emu8086_smart::templates::TraceCsvRow<'_>> = self
            .trace_log
            .iter()
            .map(|r| (r.step, r.cs, r.ip, r.mnemonic.as_str(), r.ax, r.bx, r.cx, r.dx))
            .collect();
        self.last_trace_csv = export_trace_csv(&rows);
        self.status_msg = format!("CSV exported ({} rows)", rows.len());
    }

    fn port_bus_snapshot(&self, panel: AutoPanel) -> devices::PopoutSnapshot {
        devices::PopoutSnapshot {
            panel,
            bus: self.cpu.port_bus.clone(),
            fpu: self.cpu.fpu.clone(),
        }
    }

    fn refresh_screen_pixels(&mut self) {
        let (w, h, rgba_buf) = match self.screen_mode {
            ScreenMode::Text80x25 => render_screen_rgba(&self.cpu.ram, 80, 25, 1),
            ScreenMode::Text40x25 => render_screen_rgba(&self.cpu.ram, 40, 25, 1),
            ScreenMode::Vga320x200 => render_vga_13h_rgba(&self.cpu.ram),
            ScreenMode::Numeric => render_screen_rgba(&self.cpu.ram, 80, 25, 1),
        };
        self.screen_px.set(w, h, rgba_buf);
    }

    fn refresh_ascii_pixels(&mut self) {
        let (w, h, rgba_buf) = render_ascii_table_rgba(Some(self.selected_ascii));
        self.ascii_px.set(w, h, rgba_buf);
    }

    fn is_reg_changed(&self, name: &str) -> bool {
        self.delta.changed_regs.iter().any(|(r, _, _)| *r == name)
    }
}

fn win_btn(label: impl Into<String>, active: bool, pt: &PaletteTheme) -> El {
    el().px(7.0)
        .py(3.0)
        .radius(pt.radius)
        .fill(if active { pt.titlebar_bg } else { pt.face })
        .border(1.0, if active { pt.accent } else { pt.border })
        .child(
            text(label)
                .font(TextStyle::new(11.0, if active { 700.0 } else { 500.0 }))
                .color(if active { pt.titlebar_text } else { pt.text }),
        )
}

fn menu_item(label: impl Into<String>, pt: &PaletteTheme) -> El {
    el().px(7.0)
        .py(2.0)
        .radius(pt.radius)
        .child(
            text(label)
                .font(TextStyle::new(11.5, 500.0))
                .color(pt.text),
        )
}

fn classic_box(title: impl Into<String>, pt: &PaletteTheme, body: El) -> El {
    col()
        .w_full()
        .fill(pt.bg)
        .radius(pt.radius)
        .border(1.0, pt.border)
        .child(
            row()
                .w_full()
                .px(6.0)
                .py(3.0)
                .fill(pt.titlebar_bg)
                .items_center()
                .child(
                    text(title)
                        .font(TextStyle::new(11.0, 700.0))
                        .color(pt.titlebar_text),
                ),
        )
        .child(body)
}

fn syntax_spans_for_source(source: &str, dark: bool) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut offset = 0usize;
    let kw = if dark { rgb(0.45, 0.72, 1.0) } else { rgb(0.0, 0.0, 0.80) };
    let reg = if dark { rgb(0.95, 0.65, 0.35) } else { rgb(0.65, 0.16, 0.16) };
    let num = if dark { rgb(0.65, 0.90, 0.55) } else { rgb(0.0, 0.45, 0.15) };
    let cmt = if dark { rgb(0.52, 0.56, 0.64) } else { rgb(0.0, 0.50, 0.0) };
    let dir = if dark { rgb(0.82, 0.55, 0.95) } else { rgb(0.50, 0.0, 0.50) };

    for line in source.split('\n') {
        for (s, e, kind) in tokenize_line(line) {
            let color = match kind {
                TokenKind::Instruction => kw,
                TokenKind::Register => reg,
                TokenKind::Number | TokenKind::String => num,
                TokenKind::Comment => cmt,
                TokenKind::Directive | TokenKind::Label | TokenKind::Macro => dir,
                TokenKind::Plain => continue,
            };
            spans.push(Span::new(offset + s, offset + e).color(color));
        }
        offset += line.len() + 1;
    }
    spans
}

fn active_line_fills(src: &str, line_1based: Option<usize>) -> Vec<LineFill> {
    let Some(target) = line_1based else {
        return Vec::new();
    };
    let mut offset = 0usize;
    for (idx, line) in src.split('\n').enumerate() {
        let len = line.len();
        if idx + 1 == target {
            return vec![LineFill::new(offset, offset + len.max(1))
                .bg(rgba(0.06, 0.52, 0.82, 0.22))
                .left_bar(3.0, rgb(0.0, 0.0, 0.502))];
        }
        offset += len + 1;
    }
    Vec::new()
}

fn parse_hex_or_dec(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).ok()
    } else if let Some(hex) = s.strip_suffix('h').or_else(|| s.strip_suffix('H')) {
        i64::from_str_radix(hex, 16).ok()
    } else if let Some(bin) = s.strip_prefix("0b").or_else(|| s.strip_prefix("0B")) {
        i64::from_str_radix(bin, 2).ok()
    } else {
        s.parse::<i64>().ok()
    }
}

fn render_top_menubar(s: &AppState, pt: &PaletteTheme) -> El {
    let l = s.locale;
    row()
        .w_full()
        .items_center()
        .gap(2.0)
        .px(6.0)
        .py(3.0)
        .fill(pt.bg)
        .border(1.0, pt.border)
        .child(
            menu_item("file", pt)
                .key("menu_file")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Templates),
        )
        .child(
            menu_item("assembler", pt)
                .key("menu_assembler")
                .on_press(|s: &mut AppState| s.assemble_and_load()),
        )
        .child(
            menu_item("emulator", pt)
                .key("menu_emulator")
                .on_press(|s: &mut AppState| {
                    s.assemble_and_load();
                    s.mode = ViewMode::Emulator;
                }),
        )
        .child(
            menu_item("math", pt)
                .key("menu_math")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Calculator),
        )
        .child(
            menu_item("ascii codes", pt)
                .key("menu_ascii")
                .on_press(|s: &mut AppState| {
                    s.refresh_ascii_pixels();
                    s.modal = ActiveModal::Ascii;
                }),
        )
        .child(
            menu_item("help", pt)
                .key("menu_help")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Help),
        )
        .child(el().grow(1.0))
        .child(
            win_btn("editor", s.mode == ViewMode::Editor, pt)
                .key("mode_editor")
                .on_press(|s: &mut AppState| s.mode = ViewMode::Editor),
        )
        .child(
            win_btn("emulator", s.mode == ViewMode::Emulator, pt)
                .key("mode_emulator")
                .on_press(|s: &mut AppState| s.mode = ViewMode::Emulator),
        )
        .child(
            win_btn("split", s.mode == ViewMode::Split, pt)
                .key("mode_split")
                .on_press(|s: &mut AppState| s.mode = ViewMode::Split),
        )
        .child(el().w(6.0))
        .child(
            win_btn(if l == Locale::Tr { "TR" } else { "EN" }, true, pt)
                .key("btn_locale")
                .on_press(|s: &mut AppState| {
                    s.locale = if s.locale == Locale::Tr {
                        Locale::En
                    } else {
                        Locale::Tr
                    };
                }),
        )
}

fn render_editor_pane(s: &AppState, pt: &PaletteTheme) -> El {
    let is_dark = s.theme == ThemeMode::Dark;
    let spans = syntax_spans_for_source(&s.editor.text, is_dark);
    let fills = active_line_fills(&s.editor.text, s.active_line);
    let diags = analyze_diagnostics(&s.editor.text);

    let toolbar = row()
        .w_full()
        .items_center()
        .gap(4.0)
        .px(6.0)
        .py(4.0)
        .fill(pt.bg)
        .border(1.0, pt.border)
        .child(
            win_btn("new", false, pt)
                .key("btn_new")
                .on_press(|s: &mut AppState| {
                    s.load_code_into_editor("ORG 100h\n\nHLT\n");
                }),
        )
        .child(
            win_btn("open", false, pt)
                .key("btn_open")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Templates),
        )
        .child(
            win_btn("compile", false, pt)
                .key("btn_compile")
                .on_press(|s: &mut AppState| s.assemble_and_load()),
        )
        .child(
            win_btn("emulate", true, pt)
                .key("btn_emulate")
                .on_press(|s: &mut AppState| {
                    s.assemble_and_load();
                    s.mode = ViewMode::Emulator;
                }),
        )
        .child(
            win_btn("calculator", false, pt)
                .key("btn_calc")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Calculator),
        )
        .child(
            win_btn("convertor", false, pt)
                .key("btn_conv")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Convertor),
        )
        .child(
            win_btn("ascii", false, pt)
                .key("btn_ascii")
                .on_press(|s: &mut AppState| {
                    s.refresh_ascii_pixels();
                    s.modal = ActiveModal::Ascii;
                }),
        )
        .child(
            win_btn("options", false, pt)
                .key("btn_options")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Options),
        )
        .child(
            win_btn("help", false, pt)
                .key("btn_help")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Help),
        )
        .child(
            win_btn("about", false, pt)
                .key("btn_about")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::About),
        )
        .child(el().grow(1.0))
        .child(
            win_btn("F1", false, pt)
                .key("btn_f1")
                .on_press(|s: &mut AppState| s.jump_help_for_current_token()),
        );

    let editor_box = el()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(pt.panel_bg)
        .border(1.0, pt.border)
        .padding(6.0)
        .scroll(ScrollSpec::default())
        .child(
            text_input(&s.editor, TextStyle::new(13.0, 400.0).mono())
                .key("asm_editor")
                .label("8086 Assembly Editor")
                .spans(spans)
                .line_fills(fills)
                .w_full()
                .on_edit(|s: &mut AppState| &mut s.editor),
        );

    let diag_text = if let Some(d) = diags.first() {
        format!("Line {}: {}", d.line, d.message)
    } else {
        s.status_msg.clone()
    };

    let output_strip = row()
        .w_full()
        .items_center()
        .px(8.0)
        .py(4.0)
        .fill(pt.panel_bg)
        .border(1.0, pt.border)
        .child(
            text(diag_text)
                .font(TextStyle::new(11.0, 500.0).mono())
                .color(if s.compile_ok && diags.is_empty() {
                    rgb(0.0, 0.45, 0.15)
                } else {
                    rgb(0.75, 0.08, 0.08)
                }),
        );

    let status_label = match s.cpu.status {
        CpuStatus::Ready => "READY",
        CpuStatus::Running => "RUNNING",
        CpuStatus::Paused => "PAUSED",
        CpuStatus::WaitingKey => "WAIT KEY",
        CpuStatus::Halted => "HALTED",
        CpuStatus::Error => "ERROR",
    };

    let statusbar = row()
        .w_full()
        .items_center()
        .gap(12.0)
        .px(8.0)
        .py(3.0)
        .fill(pt.bg)
        .border(1.0, pt.border)
        .child(
            text(format!(
                "CS:IP {:04X}:{:04X}",
                s.cpu.regs.cs, s.cpu.regs.ip
            ))
            .font(TextStyle::new(11.0, 600.0).mono())
            .color(pt.text),
        )
        .child(
            text(format!("steps: {}", s.cpu.step_count))
                .font(TextStyle::new(11.0, 500.0).mono())
                .color(pt.muted),
        )
        .child(el().grow(1.0))
        .child(
            text(status_label)
                .font(TextStyle::new(11.0, 700.0).mono())
                .color(pt.titlebar_bg),
        );

    col()
        .w_full()
        .h_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(4.0)
        .child(toolbar)
        .child(editor_box)
        .child(output_strip)
        .child(statusbar)
}

fn reg_split_row(
    name: &str,
    val: u16,
    changed: bool,
    pt: &PaletteTheme,
) -> El {
    let hi = (val >> 8) as u8;
    let lo = (val & 0xFF) as u8;
    let bg = if changed { pt.changed_bg } else { pt.panel_bg };
    let fg = if changed { pt.changed_fg } else { pt.text };
    row()
        .w_full()
        .items_center()
        .gap(4.0)
        .px(4.0)
        .py(2.0)
        .child(
            el().w(24.0).child(
                text(name)
                    .font(TextStyle::new(11.0, 700.0).mono())
                    .color(pt.text),
            ),
        )
        .child(
            el().w(30.0)
                .px(4.0)
                .py(1.0)
                .fill(bg)
                .border(1.0, pt.border)
                .child(
                    text(format!("{hi:02X}"))
                        .font(TextStyle::new(11.0, 600.0).mono())
                        .color(fg),
                ),
        )
        .child(
            el().w(30.0)
                .px(4.0)
                .py(1.0)
                .fill(bg)
                .border(1.0, pt.border)
                .child(
                    text(format!("{lo:02X}"))
                        .font(TextStyle::new(11.0, 600.0).mono())
                        .color(fg),
                ),
        )
        .child(el().grow(1.0))
        .child(
            text(format!("{val:5}"))
                .font(TextStyle::new(10.5, 500.0).mono())
                .color(pt.muted),
        )
}

fn reg_single_row(name: &str, val: u16, changed: bool, pt: &PaletteTheme) -> El {
    let bg = if changed { pt.changed_bg } else { pt.panel_bg };
    let fg = if changed { pt.changed_fg } else { pt.text };
    row()
        .w_full()
        .items_center()
        .gap(4.0)
        .px(4.0)
        .py(2.0)
        .child(
            el().w(24.0).child(
                text(name)
                    .font(TextStyle::new(11.0, 700.0).mono())
                    .color(pt.text),
            ),
        )
        .child(
            el().w(64.0)
                .px(4.0)
                .py(1.0)
                .fill(bg)
                .border(1.0, pt.border)
                .child(
                    text(hex4(val))
                        .font(TextStyle::new(11.0, 600.0).mono())
                        .color(fg),
                ),
        )
        .child(el().grow(1.0))
        .child(
            text(format!("{val:5}"))
                .font(TextStyle::new(10.5, 500.0).mono())
                .color(pt.muted),
        )
}

fn render_emulator_pane(s: &AppState, pt: &PaletteTheme) -> El {
    let l = s.locale;
    let r = &s.cpu.regs;

    // Emulator Toolbar
    let emu_toolbar = row()
        .w_full()
        .items_center()
        .gap(4.0)
        .px(6.0)
        .py(4.0)
        .fill(pt.bg)
        .border(1.0, pt.border)
        .child(
            win_btn("reload", false, pt)
                .key("btn_reload")
                .on_press(|s: &mut AppState| s.assemble_and_load()),
        )
        .child(
            win_btn("single step", false, pt)
                .key("btn_step")
                .on_press(|s: &mut AppState| s.step_forward()),
        )
        .child(
            win_btn("step back", false, pt)
                .key("btn_back")
                .on_press(|s: &mut AppState| s.step_back()),
        )
        .child(
            win_btn("step over", false, pt)
                .key("btn_step_over")
                .on_press(|s: &mut AppState| s.step_over()),
        )
        .child(
            win_btn("run", true, pt)
                .key("btn_run")
                .on_press(|s: &mut AppState| s.run_all()),
        )
        .child(
            win_btn("reset", false, pt)
                .key("btn_reset")
                .on_press(|s: &mut AppState| s.assemble_and_load()),
        )
        .child(el().w(8.0))
        .child(
            win_btn("screen", s.show_screen_pane, pt)
                .key("btn_toggle_screen")
                .on_press(|s: &mut AppState| s.show_screen_pane = !s.show_screen_pane),
        )
        .child(
            win_btn("source", s.show_source_pane, pt)
                .key("btn_toggle_source")
                .on_press(|s: &mut AppState| s.show_source_pane = !s.show_source_pane),
        )
        .child(
            win_btn("flags", false, pt)
                .key("btn_flags")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Alu),
        )
        .child(
            win_btn("stack", s.modal == ActiveModal::Stack, pt)
                .key("btn_stack")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Stack),
        )
        .child(
            win_btn("vars", s.modal == ActiveModal::Vars, pt)
                .key("btn_vars")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Vars),
        )
        .child(
            win_btn("ALU", s.modal == ActiveModal::Alu, pt)
                .key("btn_alu")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Alu),
        )
        .child(
            win_btn("FPU", s.modal == ActiveModal::Fpu, pt)
                .key("btn_fpu")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Fpu),
        )
        .child(el().grow(1.0))
        .child(
            win_btn("Devices (+)", s.modal == ActiveModal::Devices, pt)
                .key("btn_devices")
                .on_press(|s: &mut AppState| s.modal = ActiveModal::Devices),
        );

    // Column 1: Registers + Flags (~240px)
    let regs_body = col()
        .w_full()
        .padding(4.0)
        .gap(1.0)
        .child(
            row()
                .w_full()
                .px(4.0)
                .gap(4.0)
                .child(el().w(24.0))
                .child(
                    el().w(30.0).child(
                        text("H")
                            .font(TextStyle::new(10.0, 700.0).mono())
                            .color(pt.muted),
                    ),
                )
                .child(
                    el().w(30.0).child(
                        text("L")
                            .font(TextStyle::new(10.0, 700.0).mono())
                            .color(pt.muted),
                    ),
                )
                .child(el().grow(1.0))
                .child(
                    text("DEC")
                        .font(TextStyle::new(10.0, 700.0).mono())
                        .color(pt.muted),
                ),
        )
        .child(reg_split_row("AX", r.ax, s.is_reg_changed("AX"), pt))
        .child(reg_split_row("BX", r.bx, s.is_reg_changed("BX"), pt))
        .child(reg_split_row("CX", r.cx, s.is_reg_changed("CX"), pt))
        .child(reg_split_row("DX", r.dx, s.is_reg_changed("DX"), pt))
        .child(el().h(4.0))
        .child(reg_single_row("CS", r.cs, s.is_reg_changed("CS"), pt))
        .child(reg_single_row("IP", r.ip, s.is_reg_changed("IP"), pt))
        .child(reg_single_row("SS", r.ss, s.is_reg_changed("SS"), pt))
        .child(reg_single_row("SP", r.sp, s.is_reg_changed("SP"), pt))
        .child(reg_single_row("BP", r.bp, s.is_reg_changed("BP"), pt))
        .child(reg_single_row("SI", r.si, s.is_reg_changed("SI"), pt))
        .child(reg_single_row("DI", r.di, s.is_reg_changed("DI"), pt))
        .child(reg_single_row("DS", r.ds, s.is_reg_changed("DS"), pt))
        .child(reg_single_row("ES", r.es, s.is_reg_changed("ES"), pt));

    let flag_defs = [
        ("C", flag_masks::CF),
        ("Z", flag_masks::ZF),
        ("S", flag_masks::SF),
        ("O", flag_masks::OF),
        ("P", flag_masks::PF),
        ("A", flag_masks::AF),
        ("I", flag_masks::IF),
        ("D", flag_masks::DF),
    ];
    let mut flags_row = row().w_full().gap(2.0).justify_between();
    for (fname, mask) in flag_defs {
        let on = (r.flags & mask) != 0;
        flags_row = flags_row.child(
            col()
                .items_center()
                .gap(1.0)
                .child(
                    text(fname)
                        .font(TextStyle::new(10.0, 700.0).mono())
                        .color(pt.muted),
                )
                .child(
                    el().w(22.0)
                        .py(2.0)
                        .items_center()
                        .justify_center()
                        .fill(if on { pt.changed_bg } else { pt.panel_bg })
                        .border(1.0, pt.border)
                        .child(
                            text(if on { "1" } else { "0" })
                                .font(TextStyle::new(10.5, 700.0).mono())
                                .color(if on { pt.changed_fg } else { pt.text }),
                        ),
                ),
        );
    }

    let flags_body = col()
        .w_full()
        .padding(6.0)
        .gap(6.0)
        .child(flags_row)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    text(format!("F={:04X}h", r.flags))
                        .font(TextStyle::new(11.0, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    win_btn("Analyse", false, pt)
                        .key("btn_analyse_alu")
                        .on_press(|s: &mut AppState| s.modal = ActiveModal::Alu),
                ),
        );

    let left_col = col()
        .w(240.0)
        .h_full()
        .min_h(0.0)
        .gap(6.0)
        .child(classic_box("Registers", pt, regs_body))
        .child(classic_box("Flags", pt, flags_body));

    // Column 2: Memory (~220px) + Disassembly (~320px)
    let cur_pc = phys_addr(r.cs, r.ip);
    let mut mem_rows = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(pt.panel_bg)
        .padding(4.0)
        .gap(1.0)
        .scroll(ScrollSpec::default());
    for i in 0..24u16 {
        let off = s.mem_off.wrapping_add(i);
        let paddr = phys_addr(s.mem_seg, off);
        let byte = s.cpu.ram.get(paddr).copied().unwrap_or(0);
        let ch = if (0x20..=0x7E).contains(&byte) {
            byte as char
        } else {
            '.'
        };
        let is_ip = paddr == cur_pc;
        mem_rows = mem_rows.child(
            row()
                .w_full()
                .px(4.0)
                .py(1.0)
                .fill(if is_ip { pt.ip_bg } else { pt.panel_bg })
                .justify_between()
                .child(
                    text(format!("{:04X}:{:04X}", s.mem_seg, off))
                        .font(TextStyle::new(10.5, 500.0).mono())
                        .color(pt.muted),
                )
                .child(
                    text(format!("{byte:02X}  {byte:3}  {ch}"))
                        .font(TextStyle::new(10.5, 600.0).mono())
                        .color(pt.text),
                ),
        );
    }

    let mem_body = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(
            row()
                .w_full()
                .px(4.0)
                .py(3.0)
                .items_center()
                .justify_between()
                .child(
                    text(format!("{:04X}:{:04X}", s.mem_seg, s.mem_off))
                        .font(TextStyle::new(10.5, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    win_btn("IP", false, pt)
                        .key("btn_mem_ip")
                        .on_press(|s: &mut AppState| {
                            s.mem_seg = s.cpu.regs.cs;
                            s.mem_off = s.cpu.regs.ip;
                        }),
                ),
        )
        .child(mem_rows);

    let mem_strip = col()
        .w(220.0)
        .h_full()
        .min_h(0.0)
        .child(classic_box("Memory", pt, mem_body).grow(1.0).min_h(0.0));

    let disasm_list = disassemble_range(&s.cpu.ram, r.cs, r.ip, 22);
    let mut disasm_rows = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(pt.panel_bg)
        .padding(4.0)
        .gap(1.0)
        .scroll(ScrollSpec::default());
    for (idx, ins) in disasm_list.iter().enumerate() {
        let paddr = ins.phys_addr as usize;
        let is_cur = paddr == cur_pc;
        let is_bp = s.cpu.breakpoints.contains(&paddr);
        let marker = if is_cur {
            "►"
        } else if is_bp {
            "●"
        } else {
            " "
        };
        let marker_col = if is_bp {
            rgb(0.85, 0.12, 0.12)
        } else {
            pt.titlebar_bg
        };
        let row_bg = if is_cur { pt.ip_bg } else { pt.panel_bg };
        disasm_rows = disasm_rows.child(
            row()
                .w_full()
                .px(4.0)
                .py(2.0)
                .gap(6.0)
                .fill(row_bg)
                .key(format!("disasm_row_{idx}"))
                .on_press(move |s: &mut AppState| {
                    if !s.cpu.breakpoints.remove(&paddr) {
                        s.cpu.breakpoints.insert(paddr);
                    }
                })
                .child(
                    text(marker)
                        .font(TextStyle::new(11.0, 700.0).mono())
                        .color(marker_col),
                )
                .child(
                    text(format!("{:04X}:{:04X}", ins.segment, ins.offset))
                        .font(TextStyle::new(10.5, 500.0).mono())
                        .color(pt.muted),
                )
                .child(
                    text(&ins.text)
                        .font(TextStyle::new(11.0, 600.0).mono())
                        .color(pt.text),
                ),
        );
    }

    let disasm_body = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(
            row()
                .w_full()
                .px(4.0)
                .py(3.0)
                .items_center()
                .justify_between()
                .child(
                    text(format!("{:04X}:{:04X}  CS:IP", r.cs, r.ip))
                        .font(TextStyle::new(10.5, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    text("click = BP")
                        .font(TextStyle::new(10.0, 500.0))
                        .color(pt.muted),
                ),
        )
        .child(disasm_rows);

    let disasm_col = col()
        .w(320.0)
        .h_full()
        .min_h(0.0)
        .child(classic_box("Disassembly", pt, disasm_body).grow(1.0).min_h(0.0));

    // Column 3: original source code (top) + original screen (bottom)
    let mut right_col = col().grow(1.0).h_full().min_h(0.0).gap(6.0);

    if s.show_source_pane {
        let mut src_rows = col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .fill(pt.panel_bg)
            .padding(4.0)
            .gap(1.0)
            .scroll(ScrollSpec::default());
        for (idx, line) in s.editor.text.lines().enumerate() {
            let line_no = idx + 1;
            let is_active = s.active_line == Some(line_no);
            src_rows = src_rows.child(
                row()
                    .w_full()
                    .px(6.0)
                    .py(1.5)
                    .gap(8.0)
                    .fill(if is_active {
                        pt.active_line_bg
                    } else {
                        pt.panel_bg
                    })
                    .child(
                        text(format!("{line_no:3}"))
                            .font(TextStyle::new(11.0, 500.0).mono())
                            .color(if is_active {
                                pt.active_line_fg
                            } else {
                                pt.muted
                            }),
                    )
                    .child(
                        text(line)
                            .font(TextStyle::new(11.0, 500.0).mono())
                            .color(if is_active {
                                pt.active_line_fg
                            } else {
                                pt.text
                            }),
                    ),
            );
        }
        right_col = right_col.child(
            classic_box("original source code", pt, src_rows)
                .grow(1.0)
                .min_h(0.0),
        );
    }

    if s.show_screen_pane {
        let screen_controls = row()
            .w_full()
            .px(4.0)
            .py(3.0)
            .gap(6.0)
            .items_center()
            .child(
                win_btn("clear", false, pt)
                    .key("btn_screen_clear")
                    .on_press(|s: &mut AppState| s.clear_screen()),
            )
            .child(
                win_btn(s.screen_mode.label(l), false, pt)
                    .key("btn_screen_mode")
                    .on_press(|s: &mut AppState| {
                        s.screen_mode = s.screen_mode.next();
                        s.refresh_screen_pixels();
                    }),
            )
            .child(el().grow(1.0))
            .child(
                text(format!("steps: {}", s.cpu.step_count))
                    .font(TextStyle::new(10.0, 500.0).mono())
                    .color(pt.muted),
            );

        let screen_view = if s.screen_mode == ScreenMode::Numeric {
            let mut rows_col = col().w_full().padding(4.0).gap(2.0).fill(Color::BLACK);
            for r_idx in 0..8usize {
                let mut line = format!("B800:{:04X} ", r_idx * 16);
                for c_idx in 0..8usize {
                    let off = 0xB8000 + r_idx * 16 + c_idx * 2;
                    let ch = s.cpu.ram.get(off).copied().unwrap_or(0);
                    let attr = s.cpu.ram.get(off + 1).copied().unwrap_or(0);
                    line.push_str(&format!("{ch:02X}:{attr:02X} "));
                }
                rows_col = rows_col.child(
                    text(line)
                        .font(TextStyle::new(10.0, 500.0).mono())
                        .color(rgb(0.4, 0.95, 0.4)),
                );
            }
            rows_col
        } else {
            let (w, h) = match s.screen_mode {
                ScreenMode::Text80x25 => (320.0, 140.0),
                ScreenMode::Text40x25 => (320.0, 180.0),
                ScreenMode::Vga320x200 => (320.0, 200.0),
                ScreenMode::Numeric => (320.0, 140.0),
            };
            el().w_full()
                .center()
                .fill(Color::BLACK)
                .padding(4.0)
                .child(
                    el().w(w)
                        .h(h)
                        .pixels(&s.screen_px)
                        .image_filter(ImageFilter::Nearest),
                )
        };

        let screen_footer = row()
            .w_full()
            .px(6.0)
            .py(2.0)
            .fill(pt.bg)
            .border(1.0, pt.border)
            .child(
                text("keyboard input ready")
                    .font(TextStyle::new(10.0, 500.0))
                    .color(pt.muted),
            );

        let screen_body = col()
            .w_full()
            .child(screen_controls)
            .child(screen_view)
            .child(screen_footer);

        right_col = right_col.child(classic_box(
            "original screen (80x25 chars)",
            pt,
            screen_body,
        ));
    }

    let three_cols = row()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(6.0)
        .child(left_col)
        .child(mem_strip)
        .child(disasm_col)
        .child(right_col);

    col()
        .w_full()
        .h_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(6.0)
        .child(emu_toolbar)
        .child(three_cols)
}

fn modal_shell(title: impl Into<String>, width: f32, height: f32, pt: &PaletteTheme, body: El) -> El {
    el().w_full()
        .h_full()
        .center()
        .fill(rgba(0.0, 0.0, 0.0, 0.45))
        .child(
            col()
                .w(width)
                .h(height)
                .fill(pt.bg)
                .radius(pt.radius)
                .border(2.0, pt.border)
                .child(
                    row()
                        .w_full()
                        .px(8.0)
                        .py(4.0)
                        .fill(pt.titlebar_bg)
                        .items_center()
                        .justify_between()
                        .child(
                            text(title)
                                .font(TextStyle::new(12.0, 700.0))
                                .color(pt.titlebar_text),
                        )
                        .child(
                            win_btn("×", false, pt)
                                .key("btn_modal_close")
                                .on_press(|s: &mut AppState| s.modal = ActiveModal::None),
                        ),
                )
                .child(
                    col()
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .padding(10.0)
                        .gap(8.0)
                        .child(body),
                ),
        )
}

fn render_modal(s: &AppState, pt: &PaletteTheme) -> Option<El> {
    let l = s.locale;
    match s.modal {
        ActiveModal::None => None,
        ActiveModal::Ascii => {
            let sel = s.selected_ascii;
            let ch = CP437_UNICODE[sel as usize];
            let body = col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(8.0)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(8.0)
                        .child(
                            text(format!(
                                "Selected: 0x{sel:02X} ({sel})  '{ch}'  0b{sel:08b}"
                            ))
                            .font(TextStyle::new(12.0, 600.0).mono())
                            .color(pt.text),
                        )
                        .child(el().grow(1.0))
                        .child(
                            win_btn("-1", false, pt)
                                .key("ascii_prev")
                                .on_press(|s: &mut AppState| {
                                    s.selected_ascii = s.selected_ascii.wrapping_sub(1);
                                    s.refresh_ascii_pixels();
                                }),
                        )
                        .child(
                            win_btn("+1", false, pt)
                                .key("ascii_next")
                                .on_press(|s: &mut AppState| {
                                    s.selected_ascii = s.selected_ascii.wrapping_add(1);
                                    s.refresh_ascii_pixels();
                                }),
                        ),
                )
                .child(
                    el().w_full()
                        .grow(1.0)
                        .center()
                        .fill(Color::BLACK)
                        .child(
                            el().w(512.0)
                                .h(384.0)
                                .pixels(&s.ascii_px)
                                .image_filter(ImageFilter::Nearest),
                        ),
                );
            Some(modal_shell(
                "ASCII Codes (CP437 256-Glyph)",
                620.0,
                480.0,
                pt,
                body,
            ))
        }
        ActiveModal::Help => {
            let idx = help_index();
            let docs = search_docs(&s.help_search.text, s.help_category.as_deref(), l);
            let mut doc_list = col()
                .w(240.0)
                .h_full()
                .min_h(0.0)
                .fill(pt.panel_bg)
                .border(1.0, pt.border)
                .padding(4.0)
                .gap(2.0)
                .scroll(ScrollSpec::default());
            for d in &docs {
                let id_owned = d.id.clone();
                let active = s.selected_help_id == d.id;
                doc_list = doc_list.child(
                    win_btn(d.title(l), active, pt)
                        .key(format!("help_doc_{}", d.id))
                        .on_press(move |s: &mut AppState| s.selected_help_id = id_owned.clone()),
                );
            }

            let selected_doc = docs
                .iter()
                .find(|d| d.id == s.selected_help_id)
                .or_else(|| docs.first())
                .copied();

            let mut detail = col()
                .grow(1.0)
                .h_full()
                .min_h(0.0)
                .fill(pt.panel_bg)
                .border(1.0, pt.border)
                .padding(8.0)
                .gap(6.0)
                .scroll(ScrollSpec::default());

            if let Some(doc) = selected_doc {
                detail = detail
                    .child(
                        text(doc.title(l))
                            .font(TextStyle::new(14.0, 700.0))
                            .color(pt.text),
                    )
                    .child(
                        text(doc.summary(l))
                            .font(TextStyle::new(11.5, 400.0))
                            .color(pt.muted),
                    )
                    .child(
                        text(format!("{} ({})", t(l, "snippets"), doc.snippets.len()))
                            .font(TextStyle::new(11.5, 700.0))
                            .color(pt.titlebar_bg),
                    );
                for (i, snip) in doc.snippets.iter().enumerate() {
                    let code_owned = snip.code.clone();
                    detail = detail.child(
                        col()
                            .w_full()
                            .padding(6.0)
                            .gap(4.0)
                            .fill(pt.bg)
                            .border(1.0, pt.border)
                            .child(
                                row()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        text(&snip.title)
                                            .font(TextStyle::new(11.0, 600.0))
                                            .color(pt.text),
                                    )
                                    .child(
                                        win_btn(t(l, "try_in_editor"), true, pt)
                                            .key(format!("btn_try_snip_{i}"))
                                            .on_press(move |s: &mut AppState| {
                                                s.load_code_into_editor(&code_owned);
                                            }),
                                    ),
                            )
                            .child(
                                text(&snip.code)
                                    .font(TextStyle::new(10.5, 400.0).mono())
                                    .color(pt.text),
                            ),
                    );
                }
            }

            let body = col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(8.0)
                        .child(
                            text(format!(
                                "{} docs / {} snippets",
                                idx.total_documents, idx.total_snippets
                            ))
                            .font(TextStyle::new(11.5, 700.0))
                            .color(pt.text),
                        )
                        .child(
                            el().w(240.0)
                                .fill(pt.panel_bg)
                                .border(1.0, pt.border)
                                .padding(3.0)
                                .child(
                                    text_input(&s.help_search, TextStyle::new(11.5, 400.0))
                                        .key("help_search_input")
                                        .label("Search Help")
                                        .w_full()
                                        .on_edit(|s: &mut AppState| &mut s.help_search),
                                ),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .gap(8.0)
                        .child(doc_list)
                        .child(detail),
                );

            Some(modal_shell("emu8086 Help & Documentation", 820.0, 560.0, pt, body))
        }
        ActiveModal::Templates => {
            let list = templates_for_category(s.template_category);
            let mut grid = col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(6.0)
                .scroll(ScrollSpec::default());
            for tpl in list {
                let code_str = tpl.code;
                grid = grid.child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .padding(6.0)
                        .fill(pt.panel_bg)
                        .border(1.0, pt.border)
                        .child(
                            col()
                                .gap(2.0)
                                .child(
                                    text(tpl.title(l))
                                        .font(TextStyle::new(12.0, 700.0))
                                        .color(pt.text),
                                )
                                .child(
                                    text(tpl.category.label(l))
                                        .font(TextStyle::new(10.5, 400.0))
                                        .color(pt.muted),
                                ),
                        )
                        .child(
                            win_btn(t(l, "try_in_editor"), true, pt)
                                .key(format!("btn_tpl_{}", tpl.id))
                                .on_press(move |s: &mut AppState| {
                                    s.load_code_into_editor(code_str);
                                }),
                        ),
                );
            }
            let body = col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(6.0)
                .child(
                    text(format!("{} Built-in Templates", BUILTIN_TEMPLATES.len()))
                        .font(TextStyle::new(12.0, 700.0))
                        .color(pt.text),
                )
                .child(grid);
            Some(modal_shell("Open Template", 560.0, 460.0, pt, body))
        }
        ActiveModal::Calculator => {
            let a = parse_hex_or_dec(&s.calc_a.text).unwrap_or(0);
            let b = parse_hex_or_dec(&s.calc_b.text).unwrap_or(0);
            let body = col()
                .w_full()
                .gap(8.0)
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(text("A:").font(TextStyle::new(11.5, 700.0)).color(pt.text))
                        .child(
                            el().w(140.0)
                                .fill(pt.panel_bg)
                                .border(1.0, pt.border)
                                .padding(3.0)
                                .child(
                                    text_input(&s.calc_a, TextStyle::new(12.0, 400.0).mono())
                                        .key("calc_a_input")
                                        .w_full()
                                        .on_edit(|s: &mut AppState| &mut s.calc_a),
                                ),
                        )
                        .child(text("B:").font(TextStyle::new(11.5, 700.0)).color(pt.text))
                        .child(
                            el().w(140.0)
                                .fill(pt.panel_bg)
                                .border(1.0, pt.border)
                                .padding(3.0)
                                .child(
                                    text_input(&s.calc_b, TextStyle::new(12.0, 400.0).mono())
                                        .key("calc_b_input")
                                        .w_full()
                                        .on_edit(|s: &mut AppState| &mut s.calc_b),
                                ),
                        ),
                )
                .child(
                    text(format!("A + B = {} (0x{:X})", a.wrapping_add(b), a.wrapping_add(b)))
                        .font(TextStyle::new(12.0, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    text(format!("A - B = {} (0x{:X})", a.wrapping_sub(b), a.wrapping_sub(b)))
                        .font(TextStyle::new(12.0, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    text(format!("A * B = {} (0x{:X})", a.wrapping_mul(b), a.wrapping_mul(b)))
                        .font(TextStyle::new(12.0, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    text(format!("A XOR B = {} (0x{:X})", a ^ b, a ^ b))
                        .font(TextStyle::new(12.0, 600.0).mono())
                        .color(pt.text),
                );
            Some(modal_shell("Base Calculator", 420.0, 260.0, pt, body))
        }
        ActiveModal::Convertor => {
            let v = parse_hex_or_dec(&s.conv_input.text).unwrap_or(0);
            let u = v as u16;
            let body = col()
                .w_full()
                .gap(8.0)
                .child(
                    el().w_full()
                        .fill(pt.panel_bg)
                        .border(1.0, pt.border)
                        .padding(4.0)
                        .child(
                            text_input(&s.conv_input, TextStyle::new(12.0, 400.0).mono())
                                .key("conv_input")
                                .w_full()
                                .on_edit(|s: &mut AppState| &mut s.conv_input),
                        ),
                )
                .child(
                    text(format!("DEC: {v}"))
                        .font(TextStyle::new(12.0, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    text(format!("HEX: 0x{u:04X} ({u:04X}h)"))
                        .font(TextStyle::new(12.0, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    text(format!("BIN: {u:016b}"))
                        .font(TextStyle::new(12.0, 600.0).mono())
                        .color(pt.text),
                )
                .child(
                    text(format!("OCT: {u:06o}"))
                        .font(TextStyle::new(12.0, 600.0).mono())
                        .color(pt.text),
                );
            Some(modal_shell("Base Convertor", 400.0, 240.0, pt, body))
        }
        ActiveModal::Options => {
            let body = col()
                .w_full()
                .gap(10.0)
                .child(
                    text("Theme")
                        .font(TextStyle::new(12.0, 700.0))
                        .color(pt.text),
                )
                .child(
                    row()
                        .gap(6.0)
                        .child(
                            win_btn(
                                ThemeMode::Win95.label(l),
                                s.theme == ThemeMode::Win95,
                                pt,
                            )
                            .key("opt_theme_win95")
                            .on_press(|s: &mut AppState| s.theme = ThemeMode::Win95),
                        )
                        .child(
                            win_btn(
                                ThemeMode::Dark.label(l),
                                s.theme == ThemeMode::Dark,
                                pt,
                            )
                            .key("opt_theme_dark")
                            .on_press(|s: &mut AppState| s.theme = ThemeMode::Dark),
                        )
                        .child(
                            win_btn(
                                ThemeMode::Light.label(l),
                                s.theme == ThemeMode::Light,
                                pt,
                            )
                            .key("opt_theme_light")
                            .on_press(|s: &mut AppState| s.theme = ThemeMode::Light),
                        ),
                )
                .child(
                    win_btn(t(l, "export_trace"), false, pt)
                        .key("opt_export_csv")
                        .on_press(|s: &mut AppState| s.export_trace()),
                );
            Some(modal_shell("Options", 380.0, 220.0, pt, body))
        }
        ActiveModal::About => {
            let body = col()
                .w_full()
                .grow(1.0)
                .center()
                .gap(8.0)
                .child(
                    text("emu8086-rune v4.08 Classic")
                        .font(TextStyle::new(15.0, 700.0))
                        .color(pt.text),
                )
                .child(
                    text(t(l, "about_body"))
                        .font(TextStyle::new(11.5, 400.0))
                        .color(pt.muted),
                )
                .child(
                    text("Rust + anomalyco/rune GPU UI | 8086 + 8087 FPU | 8 Virtual Devices | 35 Help Docs")
                        .font(TextStyle::new(11.0, 600.0))
                        .color(pt.titlebar_bg),
                );
            Some(modal_shell("About emu8086-rune", 460.0, 220.0, pt, body))
        }
        ActiveModal::Stack => Some(modal_shell(
            "Stack Frames",
            420.0,
            340.0,
            pt,
            panels::render_stack_frames(&s.cpu, l, pt.panel_bg, pt.text, pt.muted),
        )),
        ActiveModal::Vars => {
            let mut vcol = col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .fill(pt.panel_bg)
                .border(1.0, pt.border)
                .padding(6.0)
                .gap(3.0)
                .scroll(ScrollSpec::default());
            if s.symbols.is_empty() {
                vcol = vcol.child(
                    text("No symbols")
                        .font(TextStyle::new(11.5, 400.0))
                        .color(pt.muted),
                );
            } else {
                for sym in &s.symbols {
                    let addr = phys_addr(s.cpu.regs.ds, sym.offset);
                    let b = s.cpu.read_phys8(addr);
                    let w = s.cpu.read_phys16(addr);
                    vcol = vcol.child(
                        text(format!(
                            "{} @ {:04X} = 0x{:02X} ({:04X}h)",
                            sym.name, sym.offset, b, w
                        ))
                        .font(TextStyle::new(11.5, 500.0).mono())
                        .color(pt.text),
                    );
                }
            }
            Some(modal_shell("Variables & Symbols", 420.0, 320.0, pt, vcol))
        }
        ActiveModal::Alu => {
            let ea_preview = s.cpu.preview_effective_address();
            let body = col()
                .w_full()
                .gap(8.0)
                .child(panels::render_alu_explainer(
                    &s.cpu.last_alu_op,
                    s.cpu.regs.flags,
                    l,
                    pt.panel_bg,
                    pt.text,
                ))
                .child(panels::render_effective_addr(
                    ea_preview.as_ref(),
                    l,
                    pt.panel_bg,
                    pt.text,
                    pt.muted,
                ))
                .child(panels::render_watchpoints(
                    &s.cpu.watchpoints,
                    s.last_watchpoint_hit,
                    l,
                    pt.panel_bg,
                    pt.text,
                ));
            Some(modal_shell("ALU & Effective Address", 480.0, 420.0, pt, body))
        }
        ActiveModal::Fpu => Some(modal_shell(
            "8087 FPU",
            400.0,
            320.0,
            pt,
            devices::render_fpu(&s.cpu.fpu, l, pt.panel_bg, pt.text),
        )),
        ActiveModal::Devices => {
            let devs = [
                (AutoPanel::LedDisplay, "LED Display (Port 199)"),
                (AutoPanel::TrafficLights, "Traffic Lights (Port 4)"),
                (AutoPanel::StepperMotor, "Stepper Motor (Port 7)"),
                (AutoPanel::Robot, "Robot (Ports 9-11)"),
                (AutoPanel::Thermometer, "Thermometer (Ports 125/127)"),
                (AutoPanel::Printer, "Printer (Port 130)"),
                (AutoPanel::SimpleIo, "Simple I/O (Ports 110/112)"),
                (AutoPanel::Fpu, "8087 FPU"),
            ];
            let mut list = col().w_full().gap(6.0);
            for (panel, label) in devs {
                let snap = s.port_bus_snapshot(panel);
                let title_str = label.to_string();
                let is_auto = s.auto_panels.contains(&panel);
                list = list.child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .padding(6.0)
                        .fill(pt.panel_bg)
                        .border(1.0, pt.border)
                        .child(
                            text(if is_auto {
                                format!("{label}  [AUTO]")
                            } else {
                                label.to_string()
                            })
                            .font(TextStyle::new(11.5, 600.0))
                            .color(pt.text),
                        )
                        .child(
                            win_btn(t(l, "pop_out"), true, pt)
                                .key(format!("btn_popout_{panel:?}"))
                                .on_press(move |_s: &mut AppState| {
                                    devices::pop_out_device_window(
                                        panel,
                                        title_str.clone(),
                                        snap.clone(),
                                    );
                                }),
                        ),
                );
            }
            Some(modal_shell("Virtual Devices", 460.0, 420.0, pt, list))
        }
    }
}

fn view(s: &AppState, _cx: &mut Cx<AppState>) -> El {
    let pt = resolve_theme(s.theme);

    let menubar = render_top_menubar(s, &pt);

    let workspace = match s.mode {
        ViewMode::Editor => render_editor_pane(s, &pt),
        ViewMode::Emulator => render_emulator_pane(s, &pt),
        ViewMode::Split => row()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .gap(6.0)
            .child(el().w(440.0).h_full().min_h(0.0).child(render_editor_pane(s, &pt)))
            .child(el().grow(1.0).h_full().min_h(0.0).child(render_emulator_pane(s, &pt))),
    };

    if let Some(modal) = render_modal(s, &pt) {
        return col()
            .w_full()
            .h_full()
            .fill(pt.bg)
            .padding(4.0)
            .gap(4.0)
            .child(menubar)
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .items_center()
                    .justify_center()
                    .child(modal),
            );
    }

    col()
        .w_full()
        .h_full()
        .fill(pt.bg)
        .padding(4.0)
        .gap(4.0)
        .child(menubar)
        .child(workspace)
}

fn main() {
    rune::run(AppSpec::<AppState> {
        scenes: &[
            ("ide-tr", |s| {
                s.locale = Locale::Tr;
                s.mode = ViewMode::Editor;
                s.modal = ActiveModal::None;
                s.step_forward();
                s.step_forward();
            }),
            ("run-led-screen", |s| {
                s.locale = Locale::En;
                s.mode = ViewMode::Emulator;
                s.modal = ActiveModal::None;
                s.run_all();
            }),
            ("vga-13h", |s| {
                s.load_code_into_editor(DEMO_VGA_13H_ASM);
                s.mode = ViewMode::Emulator;
                s.run_all();
                s.screen_mode = ScreenMode::Vga320x200;
                s.refresh_screen_pixels();
            }),
            ("ascii-cp437", |s| {
                s.mode = ViewMode::Editor;
                s.modal = ActiveModal::Ascii;
                s.refresh_ascii_pixels();
            }),
            ("help-35", |s| {
                s.locale = Locale::Tr;
                s.mode = ViewMode::Editor;
                s.modal = ActiveModal::Help;
            }),
            ("win95-theme", |s| {
                s.theme = ThemeMode::Win95;
                s.mode = ViewMode::Emulator;
                s.modal = ActiveModal::None;
                s.run_all();
            }),
        ],
        ..AppSpec::new(
            "emu8086-rune IDE",
            (1280.0, 780.0),
            || AppState::new(Locale::Tr, ViewMode::Editor, DEMO_LED_SCREEN_ASM),
            view,
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn runtime_stepping_auto_panels_and_locale_toggle() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut rt = Runtime::new(
            AppState::new(Locale::Tr, ViewMode::Editor, DEMO_LED_SCREEN_ASM),
            view,
            (1280.0, 780.0),
            env,
        );
        rt.frame(0.0);
        assert_eq!(rt.state.theme, ThemeMode::Win95);
        assert!(rt.state.auto_panels.contains(&AutoPanel::Screen));
        assert!(rt.state.auto_panels.contains(&AutoPanel::LedDisplay));
        assert!(rt.state.auto_panels.contains(&AutoPanel::Stack));

        // Click emulate to switch to emulator mode
        let (ex, ey) = rt.find("btn_emulate").unwrap();
        rt.pointer_down(ex, ey);
        rt.pointer_up(ex, ey);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.mode, ViewMode::Emulator);

        // Click run in emulator mode
        let (x, y) = rt.find("btn_run").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.cpu.port_bus.read_byte(199), 42);
        assert_eq!(rt.state.cpu.ram[0xB8000], b'H');

        // Toggle locale TR -> EN
        let (lx, ly) = rt.find("btn_locale").unwrap();
        rt.pointer_down(lx, ly);
        rt.pointer_up(lx, ly);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.locale, Locale::En);
    }

    #[test]
    fn runtime_port_detection_opens_device_dynamically() {
        let asm = "ORG 100h\nMOV DX, 7\nMOV AL, 3\nOUT DX, AL\nHLT\n";
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut rt = Runtime::new(
            AppState::new(Locale::En, ViewMode::Emulator, asm),
            view,
            (1280.0, 780.0),
            env,
        );
        rt.frame(0.0);
        rt.state.run_all();
        assert!(rt.state.auto_panels.contains(&AutoPanel::StepperMotor));
    }

    #[test]
    fn vga_mode_and_help_snippet_load() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut rt = Runtime::new(
            AppState::new(Locale::En, ViewMode::Editor, DEMO_VGA_13H_ASM),
            view,
            (1280.0, 780.0),
            env,
        );
        rt.frame(0.0);
        rt.state.run_all();
        assert_eq!(rt.state.screen_mode, ScreenMode::Vga320x200);
        assert_eq!(rt.state.cpu.ram[0xA0000], 0x0C);

        let (hx, hy) = rt.find("btn_help").unwrap();
        rt.pointer_down(hx, hy);
        rt.pointer_up(hx, hy);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.modal, ActiveModal::Help);

        if let Some((tx, ty)) = rt.find("btn_try_snip_0") {
            rt.pointer_down(tx, ty);
            rt.pointer_up(tx, ty);
            rt.frame(1.0 / 60.0);
            assert_eq!(rt.state.modal, ActiveModal::None);
            assert_eq!(rt.state.mode, ViewMode::Editor);
        }
    }
}
