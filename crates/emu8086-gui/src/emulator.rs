//! 8086 Microprocessor Emulator window + Auxiliary Debugger windows
//! (Screen 80x25, Flags, Win95 Stack table, Vars, 1MB RAM Memory + Poke Byte,
//! interactive Original Source Code with synced red breakpoints, Symbols, Listing,
//! Debug.exe CLI, Stop on Condition).

use crate::eval::{parse_hex_u16, parse_seg_off};
use crate::theme::{
    icon_button, Win95Icon, WIN95_BLACK, WIN95_FACE, WIN95_NAVY, WIN95_SHADOW, WIN95_WHITE,
};
use crate::tools::cp437_unicode;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, Vec2};
use emu8086_core::cpu::debug_cli::execute_debug_command_with_symbols;
use emu8086_core::cpu::disassembler::disassemble_range;
use emu8086_core::cpu::Cpu8086;
use emu8086_core::types::{flag_masks, phys_addr, AssemblerResult, CpuStatus};

pub enum EmuAction {
    None,
    StepBack,
    Step,
    RunToggle,
    Reset,
}

pub struct EmuWindowsState {
    pub show_emulator: bool,
    pub show_screen: bool,
    pub show_flags: bool,
    pub show_stack: bool,
    pub show_vars: bool,
    pub show_memory: bool,
    pub show_source: bool,
    pub show_symbols: bool,
    pub show_listing: bool,
    pub show_debug_log: bool,
    pub show_condition: bool,

    pub disasm_addr: String,
    pub mem_seg: String,
    pub mem_off: String,
    pub poke_addr: String,
    pub poke_val: String,

    pub var_addr: String,
    pub var_val: String,

    pub debug_cmd: String,
    pub debug_history: String,

    pub cond_enabled: bool,
    pub cond_expr: String,

    pub delay_ms: u32,
}

impl Default for EmuWindowsState {
    fn default() -> Self {
        Self {
            show_emulator: false,
            show_screen: false,
            show_flags: false,
            show_stack: false,
            show_vars: false,
            show_memory: false,
            show_source: false,
            show_symbols: false,
            show_listing: false,
            show_debug_log: false,
            show_condition: false,
            disasm_addr: "0700:0100".into(),
            mem_seg: "0700".into(),
            mem_off: "0100".into(),
            poke_addr: "0700:0100".into(),
            poke_val: "00".into(),
            var_addr: "0700:0100".into(),
            var_val: "00".into(),
            debug_cmd: "r".into(),
            debug_history: "DOS debug.exe emulation ready. Type 'r', 'd', 'u', 't', 'g', '?'.\n".into(),
            cond_enabled: false,
            cond_expr: "AX=1234h".into(),
            delay_ms: 0,
        }
    }
}

const FLAG_DEFS: [(&str, u16); 9] = [
    ("CF (Carry)", flag_masks::CF),
    ("ZF (Zero)", flag_masks::ZF),
    ("SF (Sign)", flag_masks::SF),
    ("OF (Overflow)", flag_masks::OF),
    ("PF (Parity)", flag_masks::PF),
    ("AF (Aux Carry)", flag_masks::AF),
    ("IF (Interrupt)", flag_masks::IF),
    ("DF (Direction)", flag_masks::DF),
    ("TF (Trap)", flag_masks::TF),
];

fn first_addr_for_line(asm: &AssemblerResult, line_1based: usize) -> Option<usize> {
    asm.addr_to_line
        .iter()
        .filter(|(_, &ln)| ln == line_1based)
        .map(|(&addr, _)| addr as usize)
        .min()
}

/// Renders the main Emulator window and all open Auxiliary Debugger windows.
pub fn show_emulator_windows(
    ctx: &egui::Context,
    st: &mut EmuWindowsState,
    cpu: &mut Cpu8086,
    asm: Option<&AssemblerResult>,
    source: &str,
    running: bool,
) -> EmuAction {
    let mut action = EmuAction::None;

    if st.show_emulator {
        egui::Window::new("8086 Microprocessor Emulator")
            .open(&mut st.show_emulator)
            .default_width(740.0)
            .default_height(560.0)
            .show(ctx, |ui| {
                // 1. Execution Toolbar (4 clean controls + Delay slider)
                ui.horizontal(|ui| {
                    if icon_button(ui, Win95Icon::StepBack, "Step Back", "Step backward one instruction").clicked() {
                        action = EmuAction::StepBack;
                    }
                    if icon_button(ui, Win95Icon::Step, "Step", "Execute one instruction (single step)").clicked() {
                        action = EmuAction::Step;
                    }
                    let run_lbl = if running { "Stop" } else { "Run" };
                    if icon_button(ui, Win95Icon::Run, run_lbl, "Run program continuously (or Stop if running)").clicked() {
                        action = EmuAction::RunToggle;
                    }
                    if icon_button(ui, Win95Icon::Reset, "Reset", "Reload program and reset CPU to start").clicked() {
                        action = EmuAction::Reset;
                    }
                    ui.separator();
                    ui.label(format!("Delay: {}ms", st.delay_ms));
                    ui.add(egui::Slider::new(&mut st.delay_ms, 0..=500).show_value(false))
                        .on_hover_text("Delay between steps during Run (0ms = full speed)");
                });
                ui.separator();

                // 2. Two-Column Body: Left Registers + Right Disassembly
                ui.columns(2, |cols| {
                    // Left: Registers
                    cols[0].group(|ui| {
                        ui.strong("Registers (Hex)");
                        ui.add_space(4.0);
                        egui::Grid::new("regs_grid").spacing([6.0, 4.0]).show(ui, |ui| {
                            show_reg_hl(ui, "AX", &mut cpu.regs.ax);
                            show_reg_hl(ui, "BX", &mut cpu.regs.bx);
                            show_reg_hl(ui, "CX", &mut cpu.regs.cx);
                            show_reg_hl(ui, "DX", &mut cpu.regs.dx);
                            show_reg16(ui, "CS", &mut cpu.regs.cs);
                            show_reg16(ui, "IP", &mut cpu.regs.ip);
                            show_reg16(ui, "SS", &mut cpu.regs.ss);
                            show_reg16(ui, "SP", &mut cpu.regs.sp);
                            show_reg16(ui, "BP", &mut cpu.regs.bp);
                            show_reg16(ui, "SI", &mut cpu.regs.si);
                            show_reg16(ui, "DI", &mut cpu.regs.di);
                            show_reg16(ui, "DS", &mut cpu.regs.ds);
                            show_reg16(ui, "ES", &mut cpu.regs.es);
                        });
                    });

                    // Right: Disassembly with red breakpoints
                    cols[1].group(|ui| {
                        ui.horizontal(|ui| {
                            ui.strong("Disassembly");
                            ui.label("Addr:");
                            ui.add(
                                egui::TextEdit::singleline(&mut st.disasm_addr)
                                    .font(FontId::monospace(12.0))
                                    .desired_width(82.0),
                            );
                            if ui
                                .button("CS:IP")
                                .on_hover_text("Jump disassembly view to current CS:IP")
                                .clicked()
                            {
                                st.disasm_addr = format!("{:04X}:{:04X}", cpu.regs.cs, cpu.regs.ip);
                            }
                        });
                        ui.add_space(2.0);
                        let (seg, off) =
                            parse_seg_off(&st.disasm_addr).unwrap_or((cpu.regs.cs, cpu.regs.ip));
                        let rows = disassemble_range(&cpu.ram, seg, off, 20);
                        let cur_phys = phys_addr(cpu.regs.cs, cpu.regs.ip);

                        egui::Frame::NONE
                            .fill(WIN95_WHITE)
                            .stroke(Stroke::new(1.0, WIN95_SHADOW))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .id_salt("disasm_scroll")
                                    .max_height(355.0)
                                    .show(ui, |ui| {
                                        for ins in rows {
                                            let p = phys_addr(ins.segment, ins.offset);
                                            let is_cur = p == cur_phys;
                                            let is_bp = cpu.breakpoints.contains(&p);
                                            let bytes_str: String = ins
                                                .bytes
                                                .iter()
                                                .map(|b| format!("{:02X}", b))
                                                .collect::<Vec<_>>()
                                                .join(" ");
                                            let line = format!(
                                                "{:04X}:{:04X}  {:<12} {}",
                                                ins.segment, ins.offset, bytes_str, ins.text
                                            );
                                            let row_h = 18.0;
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(ui.available_width().max(320.0), row_h),
                                                egui::Sense::click(),
                                            );
                                            if resp.clicked() {
                                                if is_bp {
                                                    cpu.breakpoints.remove(&p);
                                                } else {
                                                    cpu.breakpoints.insert(p);
                                                }
                                            }
                                            let painter = ui.painter();
                                            if is_cur {
                                                painter.rect_filled(rect, 0.0, Color32::from_rgb(0xFF, 0xFF, 0x94));
                                                painter.rect_stroke(
                                                    rect,
                                                    0.0,
                                                    Stroke::new(1.0, WIN95_NAVY),
                                                    egui::StrokeKind::Inside,
                                                );
                                            } else if is_bp {
                                                painter.rect_filled(rect, 0.0, Color32::from_rgb(0xFF, 0xE2, 0xE2));
                                            }
                                            if is_bp {
                                                painter.circle_filled(
                                                    Pos2::new(rect.min.x + 8.0, rect.center().y),
                                                    4.5,
                                                    Color32::from_rgb(0xD0, 0x14, 0x14),
                                                );
                                            }
                                            painter.text(
                                                Pos2::new(rect.min.x + 18.0, rect.center().y),
                                                egui::Align2::LEFT_CENTER,
                                                line,
                                                FontId::monospace(12.0),
                                                WIN95_BLACK,
                                            );
                                        }
                                    });
                            });
                    });
                });

                ui.separator();

                // 3. Bottom Quick View Bar
                ui.horizontal(|ui| {
                    ui.label("Quick View:");
                    if icon_button(ui, Win95Icon::Screen, "Screen", "Open 80x25 VGA/BIOS text screen").clicked() {
                        st.show_screen = true;
                    }
                    if icon_button(ui, Win95Icon::Flags, "Flags", "View and toggle CPU flags").clicked() {
                        st.show_flags = true;
                    }
                    if icon_button(ui, Win95Icon::Stack, "Stack", "Inspect SS:SP stack words").clicked() {
                        st.show_stack = true;
                    }
                    if icon_button(ui, Win95Icon::Vars, "Vars", "Inspect and edit program variables").clicked() {
                        st.show_vars = true;
                    }
                    if icon_button(ui, Win95Icon::Memory, "Memory", "Open full 1MB RAM viewer & Poke Byte editor").clicked() {
                        st.show_memory = true;
                    }
                    if icon_button(ui, Win95Icon::Source, "Source", "View original source with active line & breakpoints").clicked() {
                        st.show_source = true;
                    }
                });

                // 4. Status Bar
                let st_str = match cpu.status {
                    CpuStatus::Ready => "Ready",
                    CpuStatus::Running => "Running",
                    CpuStatus::Paused => "Paused",
                    CpuStatus::WaitingKey => "Waiting for Key",
                    CpuStatus::Halted => "Halted",
                    CpuStatus::Error => "Error",
                };
                let err_suffix = cpu
                    .error_message
                    .as_deref()
                    .filter(|_| cpu.status == CpuStatus::Error)
                    .map(|m| format!(" | {}", m))
                    .unwrap_or_default();
                ui.horizontal(|ui| {
                    ui.monospace(format!(
                        "Status: {} | Steps: {} | CS:IP = {:04X}:{:04X}{}",
                        st_str, cpu.step_count, cpu.regs.cs, cpu.regs.ip, err_suffix
                    ));
                });
            });
    }

    // ==================== AUXILIARY DEBUGGER WINDOWS ====================

    // Screen (80x25 CP437 + interactive keyboard)
    if st.show_screen {
        egui::Window::new("Emulator Screen (80x25 CP437)")
            .open(&mut st.show_screen)
            .default_width(660.0)
            .show(ctx, |ui| {
            // Capture keyboard only when not typing in a text field (e.g. code editor)
            if !ctx.wants_keyboard_input() {
                ctx.input(|inp| {
                    for ev in &inp.events {
                        if let egui::Event::Text(t) = ev {
                            for b in t.bytes() {
                                cpu.push_key(b, 0);
                            }
                        } else if let egui::Event::Key {
                            key: egui::Key::Enter,
                            pressed: true,
                            ..
                        } = ev
                        {
                            cpu.push_key(0x0D, 0x1C);
                        } else if let egui::Event::Key {
                            key: egui::Key::Backspace,
                            pressed: true,
                            ..
                        } = ev
                        {
                            cpu.push_key(0x08, 0x0E);
                        } else if let egui::Event::Key {
                            key: egui::Key::Escape,
                            pressed: true,
                            ..
                        } = ev
                        {
                            cpu.push_key(0x1B, 0x01);
                        }
                    }
                });
            }
            if cpu.status == CpuStatus::WaitingKey {
                ui.colored_label(
                    Color32::from_rgb(0x00, 0x55, 0x00),
                    "WAITING FOR INPUT — click here and type on your keyboard",
                );
            }
                egui::Frame::NONE
                    .fill(Color32::BLACK)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        let mut lines = String::with_capacity(81 * 25);
                        for row in 0..25usize {
                            for col in 0..80usize {
                                let cell_off = (row * 80 + col) * 2;
                                let ch = cpu.read_mem8(0xB800, cell_off as u16);
                                lines.push(cp437_unicode(if ch == 0 { b' ' } else { ch }));
                            }
                            if row < 24 {
                                lines.push('\n');
                            }
                        }
                        ui.label(
                            egui::RichText::new(lines)
                                .monospace()
                                .size(13.0)
                                .color(Color32::from_rgb(0xD8, 0xD8, 0xD8)),
                        );
                    });
            });
    }

    // Flags + Lexical Flag Analyzer
    if st.show_flags {
        egui::Window::new("Flags & Lexical Flag Analyzer")
            .open(&mut st.show_flags)
            .default_width(420.0)
            .show(ctx, |ui| {
                ui.monospace(format!("FLAGS = {:04X}h", cpu.regs.flags));
                ui.separator();
                egui::Grid::new("flags_grid").num_columns(3).show(ui, |ui| {
                    for (i, (name, mask)) in FLAG_DEFS.iter().enumerate() {
                        let mut on = (cpu.regs.flags & mask) != 0;
                        if ui.checkbox(&mut on, *name).changed() {
                            if on {
                                cpu.regs.flags |= mask;
                            } else {
                                cpu.regs.flags &= !mask;
                            }
                        }
                        if i % 3 == 2 {
                            ui.end_row();
                        }
                    }
                });
                ui.separator();
                let f = cpu.regs.flags;
                let cf = (f & flag_masks::CF) != 0;
                let zf = (f & flag_masks::ZF) != 0;
                let sf = (f & flag_masks::SF) != 0;
                let of = (f & flag_masks::OF) != 0;
                ui.monospace(format!(
                    "JE/JZ: {}  |  JNE: {}  |  JA: {}  |  JB: {}  |  JG: {}  |  JL: {}",
                    if zf { "JUMP" } else { "-" },
                    if !zf { "JUMP" } else { "-" },
                    if !cf && !zf { "JUMP" } else { "-" },
                    if cf { "JUMP" } else { "-" },
                    if !zf && sf == of { "JUMP" } else { "-" },
                    if sf != of { "JUMP" } else { "-" },
                ));
            });
    }

    // Win95 Stack Table
    if st.show_stack {
        egui::Window::new("Stack")
            .open(&mut st.show_stack)
            .default_width(350.0)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(WIN95_WHITE)
                    .stroke(Stroke::new(1.0, WIN95_SHADOW))
                    .show(ui, |ui| {
                        let ss = cpu.regs.ss;
                        let sp = cpu.regs.sp;
                        let bp = cpu.regs.bp;
                        let row_h = 18.0;
                        let total_h = 22.0 + 16.0 * row_h;
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width().max(320.0), total_h),
                            egui::Sense::hover(),
                        );
                        let p = ui.painter();
                        let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 22.0));
                        p.rect_filled(hdr, 0.0, WIN95_FACE);
                        p.text(
                            Pos2::new(hdr.min.x + 8.0, hdr.center().y),
                            egui::Align2::LEFT_CENTER,
                            "SS:OFF     HEX     DEC     ASCII",
                            FontId::monospace(11.5),
                            WIN95_BLACK,
                        );
                        for i in 0..16u16 {
                            let y = rect.min.y + 22.0 + (i as f32) * row_h;
                            let r = Rect::from_min_size(
                                Pos2::new(rect.min.x, y),
                                Vec2::new(rect.width(), row_h),
                            );
                            let off = sp.wrapping_add(i * 2);
                            let val = cpu.read_mem16(ss, off);
                            let is_sp = i == 0;
                            let is_bp = !is_sp && off == bp;
                            if is_sp {
                                p.rect_filled(r, 0.0, WIN95_NAVY);
                            } else if is_bp {
                                p.rect_filled(r, 0.0, Color32::from_rgb(0xDC, 0xE8, 0xFF));
                            } else if i % 2 == 1 {
                                p.rect_filled(r, 0.0, Color32::from_rgb(0xF6, 0xF6, 0xF2));
                            }
                            let hi = (val >> 8) as u8;
                            let lo = (val & 0xFF) as u8;
                            let c1 = if (0x20..=0x7E).contains(&hi) { hi as char } else { '.' };
                            let c2 = if (0x20..=0x7E).contains(&lo) { lo as char } else { '.' };
                            let tag = if is_sp { " <SP" } else if is_bp { " <BP" } else { "" };
                            p.text(
                                Pos2::new(r.min.x + 8.0, r.center().y),
                                egui::Align2::LEFT_CENTER,
                                format!("{:04X}:{:04X}  {:04X}h  {:5}   '{}{}'{}", ss, off, val, val, c1, c2, tag),
                                FontId::monospace(11.5),
                                if is_sp { WIN95_WHITE } else { WIN95_BLACK },
                            );
                        }
                    });
                ui.monospace(format!("SS:SP = {:04X}:{:04X}  |  BP = {:04X}", cpu.regs.ss, cpu.regs.sp, cpu.regs.bp));
            });
    }

    // Variables Viewer & Live Byte Writer
    if st.show_vars {
        egui::Window::new("Variables")
            .open(&mut st.show_vars)
            .default_width(460.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    let mut vtxt = String::from("Name             Addr       Size  Hex    Dec\n");
                    vtxt.push_str("------------------------------------------------\n");
                    if let Some(res) = asm {
                        for sym in &res.symbols {
                            if sym.kind == "var" || sym.kind == "equ" {
                                let b = cpu.read_mem8(sym.segment, sym.offset);
                                vtxt.push_str(&format!(
                                    "{:<16} {:04X}:{:04X}  {:4}  {:02X}h    {}\n",
                                    sym.name, sym.segment, sym.offset, sym.size, b, b
                                ));
                            }
                        }
                    }
                    ui.monospace(vtxt);
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("SEG:OFF");
                    ui.add(egui::TextEdit::singleline(&mut st.var_addr).desired_width(82.0));
                    ui.label("Hex:");
                    ui.add(egui::TextEdit::singleline(&mut st.var_val).desired_width(42.0));
                    if ui.button("Write Byte").clicked() {
                        if let (Some((s, o)), Some(v)) =
                            (parse_seg_off(&st.var_addr), parse_hex_u16(&st.var_val))
                        {
                            cpu.write_mem8(s, o, (v & 0xFF) as u8);
                        }
                    }
                });
            });
    }

    // Full 1MB RAM Viewer & Poke Byte Editor
    if st.show_memory {
        egui::Window::new("Random Access Memory (1 MB)")
            .open(&mut st.show_memory)
            .default_width(640.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Seg:");
                    ui.add(egui::TextEdit::singleline(&mut st.mem_seg).desired_width(48.0));
                    ui.label("Off:");
                    ui.add(egui::TextEdit::singleline(&mut st.mem_off).desired_width(48.0));
                    for (lbl, s, o) in [
                        ("IVT", "0000", "0000"),
                        ("BDA", "0040", "0000"),
                        ("COM", "0700", "0100"),
                        ("VGA", "A000", "0000"),
                        ("CGA", "B800", "0000"),
                        ("BIOS", "F000", "0000"),
                    ] {
                        if ui.button(lbl).clicked() {
                            st.mem_seg = s.into();
                            st.mem_off = o.into();
                        }
                    }
                });
                let seg = parse_hex_u16(&st.mem_seg).unwrap_or(0x0700);
                let off = parse_hex_u16(&st.mem_off).unwrap_or(0x0100);
                let mut mtxt = String::new();
                for row in 0..16u16 {
                    let roff = off.wrapping_add(row * 16);
                    mtxt.push_str(&format!("{:04X}:{:04X}  ", seg, roff));
                    let mut asc = String::new();
                    for col in 0..16u16 {
                        let b = cpu.read_mem8(seg, roff.wrapping_add(col));
                        mtxt.push_str(&format!("{:02X} ", b));
                        asc.push(if (0x20..=0x7E).contains(&b) { b as char } else { '.' });
                    }
                    mtxt.push_str(&format!(" |{}|\n", asc));
                }
                egui::Frame::NONE
                    .fill(WIN95_WHITE)
                    .stroke(Stroke::new(1.0, WIN95_SHADOW))
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.monospace(mtxt);
                    });
                ui.horizontal(|ui| {
                    ui.label("Poke SEG:OFF");
                    ui.add(egui::TextEdit::singleline(&mut st.poke_addr).desired_width(85.0));
                    ui.label("Hex:");
                    ui.add(egui::TextEdit::singleline(&mut st.poke_val).desired_width(40.0));
                    if ui.button("Poke Byte").clicked() {
                        if let (Some((s, o)), Some(v)) =
                            (parse_seg_off(&st.poke_addr), parse_hex_u16(&st.poke_val))
                        {
                            cpu.write_mem8(s, o, (v & 0xFF) as u8);
                        }
                    }
                });
            });
    }

    // Interactive Original Source Code (active line highlight + synced red breakpoints)
    if st.show_source {
        egui::Window::new("Original Source Code")
            .open(&mut st.show_source)
            .default_width(520.0)
            .default_height(400.0)
            .show(ctx, |ui| {
                ui.label("Click a source line to toggle red breakpoint (synced with Disassembly)");
                let cur_phys = phys_addr(cpu.regs.cs, cpu.regs.ip) as u32;
                let active_line = asm.and_then(|r| r.addr_to_line.get(&cur_phys).copied());

                egui::Frame::NONE
                    .fill(WIN95_WHITE)
                    .stroke(Stroke::new(1.0, WIN95_SHADOW))
                    .show(ui, |ui| {
                        egui::ScrollArea::both()
                            .id_salt("orig_src_scroll")
                            .max_height(340.0)
                            .show(ui, |ui| {
                                let gutter_w = 50.0;
                                let row_h = 18.0;
                                for (idx, line) in source.lines().enumerate() {
                                    let ln = idx + 1;
                                    let line_addr = asm.and_then(|r| first_addr_for_line(r, ln));
                                    let is_bp = line_addr.map_or(false, |a| cpu.breakpoints.contains(&a));
                                    let is_active = active_line == Some(ln);

                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width().max(460.0), row_h),
                                        egui::Sense::click(),
                                    );
                                    if resp.clicked() {
                                        if let Some(addr) = line_addr {
                                            if is_bp {
                                                cpu.breakpoints.remove(&addr);
                                            } else {
                                                cpu.breakpoints.insert(addr);
                                            }
                                        }
                                    }
                                    let p = ui.painter();
                                    let g_rect = Rect::from_min_size(rect.min, Vec2::new(gutter_w, row_h));
                                    let c_rect = Rect::from_min_max(
                                        Pos2::new(rect.min.x + gutter_w, rect.min.y),
                                        rect.max,
                                    );
                                    p.rect_filled(g_rect, 0.0, WIN95_FACE);
                                    if is_active {
                                        p.rect_filled(c_rect, 0.0, Color32::from_rgb(0xFF, 0xFF, 0x94));
                                        p.rect_stroke(c_rect, 0.0, Stroke::new(1.0, WIN95_NAVY), egui::StrokeKind::Inside);
                                    } else if is_bp {
                                        p.rect_filled(c_rect, 0.0, Color32::from_rgb(0xFF, 0xE2, 0xE2));
                                    }
                                    if is_bp {
                                        p.circle_filled(
                                            Pos2::new(rect.min.x + 10.0, rect.center().y),
                                            4.5,
                                            Color32::from_rgb(0xD0, 0x14, 0x14),
                                        );
                                    }
                                    p.text(
                                        Pos2::new(rect.min.x + 22.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        format!("{:3}", ln),
                                        FontId::monospace(12.0),
                                        if is_bp { Color32::from_rgb(0xCC, 0x00, 0x00) } else { Color32::from_rgb(0x40, 0x40, 0x40) },
                                    );
                                    p.text(
                                        Pos2::new(c_rect.min.x + 6.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        line,
                                        FontId::monospace(12.0),
                                        WIN95_BLACK,
                                    );
                                }
                            });
                    });
            });
    }

    // Symbol Table & Assembler Listing
    if st.show_symbols {
        egui::Window::new("Symbol Table")
            .open(&mut st.show_symbols)
            .default_width(480.0)
            .show(ctx, |ui| {
                egui::ScrollArea::both().max_height(300.0).show(ui, |ui| {
                    ui.monospace(asm.map(|r| r.symbol_text.as_str()).unwrap_or("(Compile first)"));
                });
            });
    }
    if st.show_listing {
        egui::Window::new("Assembler Listing")
            .open(&mut st.show_listing)
            .default_width(560.0)
            .show(ctx, |ui| {
                egui::ScrollArea::both().max_height(340.0).show(ui, |ui| {
                    ui.monospace(asm.map(|r| r.listing_text.as_str()).unwrap_or("(Compile first)"));
                });
            });
    }

    // Debug.exe CLI Log
    if st.show_debug_log {
        egui::Window::new("Debug Log (debug.exe)")
            .open(&mut st.show_debug_log)
            .default_width(520.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    ui.monospace(&st.debug_history);
                });
                ui.horizontal(|ui| {
                    ui.label("-");
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut st.debug_cmd)
                            .font(FontId::monospace(12.0))
                            .desired_width(360.0),
                    );
                    let run = ui.button("Execute").clicked()
                        || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    if run {
                        let cmd = st.debug_cmd.trim().to_string();
                        if !cmd.is_empty() {
                            let out = execute_debug_command_with_symbols(
                                cpu,
                                &cmd,
                                asm.map(|r| r.symbols.as_slice()),
                            );
                            st.debug_history.push_str(&format!("-{}\n{}\n", cmd, out));
                            st.debug_cmd.clear();
                        }
                    }
                });
            });
    }

    // Stop on Condition
    if st.show_condition {
        egui::Window::new("Stop on Condition")
            .open(&mut st.show_condition)
            .resizable(false)
            .show(ctx, |ui| {
                ui.checkbox(&mut st.cond_enabled, "Enable Stop Condition");
                ui.label("Expression (e.g., AX=1234h, ZF=1, [0700:0100]=FFh):");
                ui.text_edit_singleline(&mut st.cond_expr);
                if ui.button("Apply Condition").clicked() {
                    cpu.stop_condition.enabled = st.cond_enabled;
                    cpu.stop_condition.expression = st.cond_expr.clone();
                }
            });
    }

    action
}

fn show_reg_hl(ui: &mut egui::Ui, name: &str, reg: &mut u16) {
    ui.strong(name);
    let mut hi = format!("{:02X}", (*reg >> 8) as u8);
    let mut lo = format!("{:02X}", (*reg & 0xFF) as u8);
    if ui
        .add(egui::TextEdit::singleline(&mut hi).font(FontId::monospace(12.0)).desired_width(28.0))
        .changed()
    {
        if let Some(v) = parse_hex_u16(&hi) {
            *reg = ((*reg) & 0x00FF) | ((v & 0xFF) << 8);
        }
    }
    if ui
        .add(egui::TextEdit::singleline(&mut lo).font(FontId::monospace(12.0)).desired_width(28.0))
        .changed()
    {
        if let Some(v) = parse_hex_u16(&lo) {
            *reg = ((*reg) & 0xFF00) | (v & 0xFF);
        }
    }
    ui.end_row();
}

fn show_reg16(ui: &mut egui::Ui, name: &str, reg: &mut u16) {
    ui.strong(name);
    let mut txt = format!("{:04X}", *reg);
    if ui
        .add(egui::TextEdit::singleline(&mut txt).font(FontId::monospace(12.0)).desired_width(62.0))
        .changed()
    {
        if let Some(v) = parse_hex_u16(&txt) {
            *reg = v;
        }
    }
    ui.end_row();
}
