#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Pure-Rust Cross-Platform Win95 emu8086 v4.08 IDE & Microprocessor Emulator
//! Runs natively on Linux (Wayland & X11), Windows, and macOS with zero C/GTK dependencies.

mod editor;
mod emulator;
mod eval;
mod help_data;
mod theme;
mod tools;

use editor::{
    filter_inactive_line_errors, show_new_template_window, show_source_editor, DEFAULT_SOURCE,
    EXAMPLES,
};
use eframe::egui::{self, FontId};
use emulator::{show_emulator_windows, EmuAction, EmuWindowsState};
use emu8086_core::assembler::assemble;
use emu8086_core::cpu::Cpu8086;
use emu8086_core::devices::{parse_start_directives, DeviceManager, VirtualDeviceId};
use emu8086_core::types::{AssemblerResult, CpuStatus};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use theme::{apply_win95_theme, icon_button, win95_status_bar, win95_sunken_frame, Win95Icon};
use tools::{show_tools_and_devices, ToolsState};

struct Emu8086App {
    source: String,
    last_compiled_source: String,
    output_log: String,
    status_line: String,
    current_file: Option<std::path::PathBuf>,

    cursor_line: usize,
    cursor_word: String,
    live_res: AssemblerResult,

    show_new_template: bool,
    runtime_error_dialog: Option<String>,

    cpu: Cpu8086,
    devices: DeviceManager,
    last_asm: Option<AssemblerResult>,
    pub running: bool,
    pub resume_after_key: bool,
    last_step_time: Instant,

    emu_state: EmuWindowsState,
    tools: ToolsState,
}

impl Emu8086App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_win95_theme(&cc.egui_ctx);
        let source = DEFAULT_SOURCE.to_string();
        let live_res = assemble(&source);
        Self {
            source,
            last_compiled_source: String::new(),
            output_log: "emu8086 v4.08 Pure-Rust Cross-Platform IDE ready.\n".into(),
            status_line: "Ready | Pure-Rust Win95 GUI (Linux / Windows / macOS)".into(),
            current_file: None,
            cursor_line: 1,
            cursor_word: String::new(),
            live_res,
            show_new_template: false,
            runtime_error_dialog: None,
            cpu: Cpu8086::new(),
            devices: DeviceManager::new(),
            last_asm: None,
            running: false,
            resume_after_key: false,
            last_step_time: Instant::now(),
            emu_state: EmuWindowsState::default(),
            tools: ToolsState::default(),
        }
    }

    fn refresh_live_check(&mut self) {
        self.live_res = assemble(&self.source);
        let visible = filter_inactive_line_errors(&self.live_res.errors, self.cursor_line, |e| e.line);
        if visible.is_empty() {
            if self.live_res.ok {
                self.status_line = format!("Live Check: OK ({} bytes) | Ready", self.live_res.binary.len());
                self.output_log = format!(
                    "Live Check: OK ({} bytes). Ready to compile/emulate.\n",
                    self.live_res.binary.len()
                );
            } else {
                self.status_line = format!(
                    "Editing line {}... | Move to another line to validate",
                    self.cursor_line
                );
            }
        } else if let Some(first) = visible.first() {
            self.status_line = format!(
                "Live Diagnostic [{} err]: Line {}: {}",
                visible.len(),
                first.line,
                first.message
            );
            let mut diag = String::new();
            for e in &visible {
                diag.push_str(&format!("Line {}: [{}] {}\n", e.line, e.severity, e.message));
            }
            self.output_log = diag;
        }
    }

    fn compile_current(&mut self, open_emu: bool) {
        self.running = false;
        self.resume_after_key = false;
        let res = assemble(&self.source);
        let mut out = String::new();
        for e in &res.errors {
            out.push_str(&format!("Line {}: [{}] {}\n", e.line, e.severity, e.message));
        }
        if res.ok {
            out.push_str(&format!(
                "Assembled OK ({:?}): {} bytes, load {:04X}:{:04X}\n",
                res.format,
                res.binary.len(),
                res.load_segment,
                res.load_offset,
            ));
            self.cpu.load_program(&res);
            self.devices.reset(&mut self.cpu.port_bus, true);
            for dev in parse_start_directives(&self.source) {
                self.devices.activate(dev, &mut self.cpu.port_bus);
            }
            self.emu_state.disasm_addr = format!("{:04X}:{:04X}", self.cpu.regs.cs, self.cpu.regs.ip);
            self.last_compiled_source = self.source.clone();
            self.last_asm = Some(res);
            self.status_line = "Compiled OK".into();
            if open_emu {
                self.emu_state.show_emulator = true;
            }
        } else {
            self.status_line = "Compilation failed (see output)".into();
            self.last_asm = Some(res);
        }
        self.output_log = out;
    }

    fn activate_port_devices(&mut self) {
        let ports = self.cpu.last_step_ports.clone();
        for port in ports {
            let dev = match port {
                199 => Some(VirtualDeviceId::LedDisplay),
                4 => Some(VirtualDeviceId::TrafficLights),
                7 => Some(VirtualDeviceId::StepperMotor),
                125 | 127 => Some(VirtualDeviceId::Thermometer),
                9..=11 => Some(VirtualDeviceId::Robot),
                130 => Some(VirtualDeviceId::Printer),
                _ => None,
            };
            if let Some(d) = dev {
                self.devices.activate(d, &mut self.cpu.port_bus);
            }
        }
    }

    fn step_once(&mut self) {
        let res = self.cpu.step();
        self.devices.tick_all_once(&mut self.cpu.port_bus);
        self.activate_port_devices();
        self.emu_state.disasm_addr = format!("{:04X}:{:04X}", self.cpu.regs.cs, self.cpu.regs.ip);
        if res.status == CpuStatus::WaitingKey {
            self.resume_after_key = self.running;
        }
        if matches!(
            res.status,
            CpuStatus::Halted | CpuStatus::Error | CpuStatus::WaitingKey
        ) || res.stop_condition_matched.is_some()
        {
            self.running = false;
        }
        if res.status == CpuStatus::Error {
            if let Some(err) = res.error {
                self.output_log = err.clone();
                self.status_line = "Runtime Error".into();
                self.runtime_error_dialog = Some(err);
            }
        }
    }

    fn start_or_stop_run(&mut self) {
        if self.running {
            self.running = false;
            return;
        }
        if matches!(self.cpu.status, CpuStatus::Halted | CpuStatus::Error) {
            self.cpu.reload();
            self.devices.reset(&mut self.cpu.port_bus, true);
        }
        if self.emu_state.delay_ms == 0 {
            let cond = if self.cpu.stop_condition.enabled {
                Some(self.cpu.stop_condition.expression.clone())
            } else {
                None
            };
            let res = self.cpu.run_batch_with_condition(100_000, cond.as_deref());
            self.devices.tick_all_once(&mut self.cpu.port_bus);
            self.activate_port_devices();
            self.resume_after_key = res.status == CpuStatus::WaitingKey;
            self.emu_state.disasm_addr = format!("{:04X}:{:04X}", self.cpu.regs.cs, self.cpu.regs.ip);
            if res.status == CpuStatus::Error {
                if let Some(err) = res.error {
                    self.output_log = err.clone();
                    self.status_line = "Runtime Error".into();
                    self.runtime_error_dialog = Some(err);
                }
            }
        } else {
            self.running = true;
            self.last_step_time = Instant::now();
        }
    }
}

impl eframe::App for Emu8086App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle continuous delayed execution
        if self.running {
            let interval = Duration::from_millis(self.emu_state.delay_ms.max(10) as u64);
            if self.last_step_time.elapsed() >= interval {
                self.last_step_time = Instant::now();
                self.step_once();
            }
            ctx.request_repaint_after(interval);
        }

        // Global IDE shortcuts (F1 Help, F5 Compile & Emulate, Ctrl+N/O/S)
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            let q = self.cursor_word.clone();
            self.tools.open_help_with_query(&q);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) {
            self.compile_current(true);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) {
            self.show_new_template = true;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            let target = self.current_file.clone().or_else(|| {
                rfd::FileDialog::new().set_file_name("program.asm").save_file()
            });
            if let Some(path) = target {
                if std::fs::write(&path, &self.source).is_ok() {
                    self.status_line = format!("Saved: {}", path.display());
                    self.current_file = Some(path);
                }
            }
        }

        // Top Menu Bar + Win95 Toolbar
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New (Choose Template)...").clicked() {
                        self.show_new_template = true;
                        ui.close_menu();
                    }
                    if ui.button("Open...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("8086 Assembly", &["asm", "inc", "txt"])
                            .pick_file()
                        {
                            if let Ok(txt) = std::fs::read_to_string(&path) {
                                self.source = txt;
                                self.status_line = format!("Opened: {}", path.display());
                                self.current_file = Some(path);
                                self.refresh_live_check();
                            }
                        }
                        ui.close_menu();
                    }
                    if ui.button("Save As...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("program.asm")
                            .save_file()
                        {
                            if std::fs::write(&path, &self.source).is_ok() {
                                self.status_line = format!("Saved: {}", path.display());
                                self.current_file = Some(path);
                            }
                        }
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.menu_button("Examples", |ui| {
                        for (name, src) in EXAMPLES {
                            if ui.button(name).clicked() {
                                self.source = src.to_string();
                                self.status_line = format!("Loaded example: {}", name);
                                self.refresh_live_check();
                                ui.close_menu();
                            }
                        }
                    });
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("Run", |ui| {
                    if ui.button("Compile Only").clicked() {
                        self.compile_current(false);
                        ui.close_menu();
                    }
                    if ui.button("Compile & Emulate").clicked() {
                        self.compile_current(true);
                        ui.close_menu();
                    }
                    if ui.button("Open Emulator Window").clicked() {
                        self.emu_state.show_emulator = true;
                        ui.close_menu();
                    }
                    if ui.button("Open Screen (80x25)").clicked() {
                        self.emu_state.show_screen = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Inspect", |ui| {
                    for (lbl, flag) in [
                        ("Flags & Analyzer", &mut self.emu_state.show_flags),
                        ("Stack", &mut self.emu_state.show_stack),
                        ("Variables", &mut self.emu_state.show_vars),
                        ("Memory (1MB RAM)", &mut self.emu_state.show_memory),
                        ("Original Source Code", &mut self.emu_state.show_source),
                        ("Symbol Table", &mut self.emu_state.show_symbols),
                        ("Assembler Listing", &mut self.emu_state.show_listing),
                        ("Debug Log (debug.exe)", &mut self.emu_state.show_debug_log),
                        ("Stop on Condition", &mut self.emu_state.show_condition),
                    ] {
                        if ui.button(lbl).clicked() {
                            *flag = true;
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("Devices", |ui| {
                    for (lbl, flag) in [
                        ("LED Display (Port 199)", &mut self.tools.show_led),
                        ("Traffic Lights (Port 4)", &mut self.tools.show_traffic),
                        ("Stepper Motor (Port 7)", &mut self.tools.show_stepper),
                        ("Thermometer (Ports 125/127)", &mut self.tools.show_thermo),
                        ("Robot Maze (Ports 9-11)", &mut self.tools.show_robot),
                        ("Printer (Port 130)", &mut self.tools.show_printer),
                    ] {
                        if ui.button(lbl).clicked() {
                            *flag = true;
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("Tools", |ui| {
                    if ui.button("ASCII Table (CP437)").clicked() {
                        self.tools.show_ascii = true;
                        ui.close_menu();
                    }
                    if ui.button("Calculator").clicked() {
                        self.tools.show_calc = true;
                        ui.close_menu();
                    }
                    if ui.button("Base Convertor").clicked() {
                        self.tools.show_conv = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("Documentation & 8086 Reference (F1)").clicked() {
                        self.tools.show_help = true;
                        ui.close_menu();
                    }
                    if ui.button("About emu8086").clicked() {
                        self.tools.show_about = true;
                        ui.close_menu();
                    }
                });
            });

            ui.separator();

            // Clean Win95 Icon Toolbar with hover tooltips
            ui.horizontal(|ui| {
                if icon_button(ui, Win95Icon::New, "New", "Create a new 8086 source file (choose template)").clicked() {
                    self.show_new_template = true;
                }
                if icon_button(ui, Win95Icon::Open, "Open", "Open an existing .asm source file").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("8086 Assembly", &["asm", "inc", "txt"])
                        .pick_file()
                    {
                        if let Ok(txt) = std::fs::read_to_string(&path) {
                            self.source = txt;
                            self.status_line = format!("Opened: {}", path.display());
                            self.current_file = Some(path);
                            self.refresh_live_check();
                        }
                    }
                }
                if icon_button(ui, Win95Icon::Save, "Save", "Save current source code to disk").clicked() {
                    let target = self.current_file.clone().or_else(|| {
                        rfd::FileDialog::new().set_file_name("program.asm").save_file()
                    });
                    if let Some(path) = target {
                        if std::fs::write(&path, &self.source).is_ok() {
                            self.status_line = format!("Saved: {}", path.display());
                            self.current_file = Some(path);
                        }
                    }
                }
                if icon_button(ui, Win95Icon::Compile, "Compile", "Assemble source code without opening emulator").clicked() {
                    self.compile_current(false);
                }
                if icon_button(ui, Win95Icon::Emulate, "Emulate", "Assemble and launch the 8086 emulator").clicked() {
                    self.compile_current(true);
                }
                if icon_button(ui, Win95Icon::Ascii, "ASCII Table", "Open IBM PC CP437 / ASCII character table").clicked() {
                    self.tools.show_ascii = true;
                }
            });
        });

        // Bottom Compiler Output + Status Bar
        egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
            win95_sunken_frame(ui, theme::WIN95_WHITE, |ui| {
                ui.set_height(92.0);
                egui::ScrollArea::vertical()
                    .id_salt("compiler_output_scroll")
                    .max_height(92.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.output_log.as_str())
                                .font(FontId::monospace(12.0))
                                .desired_width(f32::INFINITY)
                                .frame(false),
                        );
                    });
            });
            ui.add_space(2.0);
            win95_status_bar(ui, &self.status_line);
        });

        // Center: Source Code Editor (left line numbers + syntax highlight + deferred error underlines)
        egui::CentralPanel::default().show(ctx, |ui| {
            let visible_err_lines: HashSet<usize> =
                filter_inactive_line_errors(&self.live_res.errors, self.cursor_line, |e| e.line)
                    .into_iter()
                    .map(|e| e.line)
                    .collect();

            let prev_line = self.cursor_line;
            let (changed, new_line, word) =
                show_source_editor(ui, &mut self.source, &visible_err_lines);
            self.cursor_word = word;
            if new_line != 0 {
                self.cursor_line = new_line;
            }
            if changed || (new_line != 0 && new_line != prev_line) {
                self.refresh_live_check();
            }
        });

        // Floating Win95 Windows
        if self.show_new_template {
            if show_new_template_window(
                ctx,
                &mut self.show_new_template,
                &mut self.source,
                &mut self.status_line,
            ) {
                self.refresh_live_check();
            }
        }

        let was_waiting = self.cpu.status == CpuStatus::WaitingKey;
        let emu_act = show_emulator_windows(
            ctx,
            &mut self.emu_state,
            &mut self.cpu,
            self.last_asm.as_ref(),
            &self.last_compiled_source,
            self.running,
        );
        if was_waiting && self.cpu.status != CpuStatus::WaitingKey {
            if self.resume_after_key {
                self.resume_after_key = false;
                self.start_or_stop_run();
            } else {
                self.step_once();
            }
        }
        match emu_act {
            EmuAction::StepBack => {
                self.running = false;
                self.cpu.step_back();
                self.emu_state.disasm_addr =
                    format!("{:04X}:{:04X}", self.cpu.regs.cs, self.cpu.regs.ip);
            }
            EmuAction::Step => {
                self.running = false;
                self.step_once();
            }
            EmuAction::RunToggle => self.start_or_stop_run(),
            EmuAction::Reset => {
                self.running = false;
                self.resume_after_key = false;
                self.cpu.reload();
                self.devices.reset(&mut self.cpu.port_bus, true);
                self.emu_state.disasm_addr =
                    format!("{:04X}:{:04X}", self.cpu.regs.cs, self.cpu.regs.ip);
            }
            EmuAction::None => {}
        }

        if let Some((title, ex_code)) = show_tools_and_devices(ctx, &mut self.tools, &self.devices) {
            self.source = ex_code.to_string();
            self.status_line = format!("Loaded Help example: {}", title);
            self.refresh_live_check();
        }

        // Runtime error modal (matches emu8086 v4.08 dialog)
        if let Some(err_msg) = self.runtime_error_dialog.clone() {
            let mut open = true;
            egui::Window::new("emu8086 Runtime Error")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.monospace(&err_msg);
                    ui.add_space(6.0);
                    if ui.button("OK").clicked() {
                        self.runtime_error_dialog = None;
                    }
                });
            if !open {
                self.runtime_error_dialog = None;
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("emu8086 - assembler and microprocessor emulator 4.08")
            .with_inner_size([1020.0, 680.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "emu8086",
        options,
        Box::new(|cc| Ok(Box::new(Emu8086App::new(cc)))),
    )
}
