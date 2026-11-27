//! 100% Pure Native Rust Win32/Win95 Multi-Window GUI Engine (GTK3 + GDK3 + Cairo FFI)
//! ZERO WebKit, ZERO HTML/CSS/JS, ZERO HTTP server.

pub mod aux_windows;
pub mod cp437_font;
pub mod device_windows;
pub mod frm_emulation;
pub mod frm_main;
pub mod frm_screen;
pub mod gtk_ffi;
pub mod tool_windows;
pub mod win95_theme;

use crate::assembler::assemble;
use crate::cpu::Cpu8086;
use crate::devices::{parse_start_directives, DeviceManager, VirtualDeviceId};
use crate::gui::aux_windows::AuxWindows;
use crate::gui::device_windows::DeviceWindows;
use crate::gui::frm_emulation::EmulationWindow;
use crate::gui::frm_main::MainWindow;
use crate::gui::frm_screen::ScreenWindow;
use crate::gui::gtk_ffi::*;
use crate::gui::tool_windows::ToolWindows;
use crate::gui::win95_theme::{install_win95_theme, Win95Window};
use crate::types::{AssemblerResult, CpuStatus};
use std::cell::RefCell;
use std::path::Path;

thread_local! {
    static APP: RefCell<Option<NativeGuiApp>> = RefCell::new(None);
}

pub fn with_app<F: FnOnce(&NativeGuiApp)>(f: F) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        APP.with(|cell| {
            if let Ok(borrow) = cell.try_borrow() {
                if let Some(app) = borrow.as_ref() {
                    f(app);
                }
            }
        });
    }));
}

pub fn with_app_mut<F: FnOnce(&mut NativeGuiApp)>(f: F) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        APP.with(|cell| {
            if let Ok(mut borrow) = cell.try_borrow_mut() {
                if let Some(app) = borrow.as_mut() {
                    f(app);
                }
            }
        });
    }));
}

pub struct NativeGuiApp {
    pub cpu: Cpu8086,
    pub devices: DeviceManager,
    pub last_asm: Option<AssemblerResult>,
    pub last_source: String,
    pub running: bool,
    pub step_delay_ms: u32,
    pub run_timer_id: Option<u32>,

    pub main_win: MainWindow,
    pub emu_win: EmulationWindow,
    pub screen_win: ScreenWindow,
    pub aux: AuxWindows,
    pub tools: ToolWindows,
    pub dev_wins: DeviceWindows,
}

impl NativeGuiApp {
    pub unsafe fn new() -> Self {
        let main_win = MainWindow::new(on_window_state_changed);
        let emu_win = EmulationWindow::new(on_window_state_changed);
        let screen_win = ScreenWindow::new(on_window_state_changed);
        let aux = AuxWindows::new(on_window_state_changed);
        let tools = ToolWindows::new(on_window_state_changed);
        let dev_wins = DeviceWindows::new(on_window_state_changed);

        Self {
            cpu: Cpu8086::new(),
            devices: DeviceManager::new(),
            last_asm: None,
            last_source: String::new(),
            running: false,
            step_delay_ms: 50,
            run_timer_id: None,
            main_win,
            emu_win,
            screen_win,
            aux,
            tools,
            dev_wins,
        }
    }

    pub unsafe fn all_windows(&self) -> Vec<&Win95Window> {
        vec![
            &self.main_win.win,
            &self.emu_win.win,
            &self.screen_win.win,
            &self.aux.flags_win,
            &self.aux.flag_analyzer_win,
            &self.aux.alu_win,
            &self.aux.fpu_win,
            &self.aux.stack_win,
            &self.aux.vars_win,
            &self.aux.mem_win,
            &self.aux.ext_win,
            &self.aux.orig_win,
            &self.aux.sym_win,
            &self.aux.list_win,
            &self.aux.debug_win,
            &self.aux.cond_win,
            &self.tools.evaluator,
            &self.tools.convertor,
            &self.tools.ascii_win,
            &self.tools.options_win,
            &self.tools.about_win,
            &self.dev_wins.led_win,
            &self.dev_wins.traffic_win,
            &self.dev_wins.stepper_win,
            &self.dev_wins.thermo_win,
            &self.dev_wins.robot_win,
            &self.dev_wins.printer_win,
            &self.dev_wins.simple_win,
            &self.dev_wins.vga_win,
        ]
    }

    pub unsafe fn present_window_by_index(&self, idx: usize) {
        let wins = self.all_windows();
        if let Some(w) = wins.get(idx) {
            w.present();
        }
    }

    pub unsafe fn refresh_taskbar(&self) {
        let wins = self.all_windows();
        self.main_win.rebuild_taskbar(&wins);
    }

    pub unsafe fn compile_current(&mut self, open_emulator: bool) {
        self.stop_running();
        let src = get_text_view_text(self.main_win.editor_tv);
        self.last_source = src.clone();
        let res = assemble(&src);

        let mut out = String::new();
        for err in &res.errors {
            out.push_str(&format!(
                "Line {}: [{}] {}\n",
                err.line, err.severity, err.message
            ));
        }

        if res.ok {
            out.push_str(&format!(
                "Compiled OK ({} bytes, format: {}, load: {:04X}:{:04X})\n",
                res.binary.len(),
                res.format.as_str().to_uppercase(),
                res.load_segment,
                res.load_offset
            ));
            self.cpu.load_program(&res);
            self.devices.reset(&mut self.cpu.port_bus, true);

            // Auto-open #start=...# virtual devices
            let start_devs = parse_start_directives(&src);
            for dev in start_devs {
                self.devices.activate(dev, &mut self.cpu.port_bus);
                self.dev_wins.open_device(dev);
            }

            set_entry_text(
                self.emu_win.disasm_addr_entry,
                &format!("{:04X}:{:04X}", self.cpu.regs.cs, self.cpu.regs.ip),
            );
            set_label_text(
                self.main_win.status_lbl,
                &format!("Compiled OK ({} bytes)", res.binary.len()),
            );
            self.last_asm = Some(res);
            if open_emulator {
                self.emu_win.win.present();
                // Smart context-aware auto-windows from source
                let ctx = detect_context_windows(&src);
                for dev in ctx.devices {
                    self.devices.activate(dev, &mut self.cpu.port_bus);
                    self.dev_wins.open_device(dev);
                }
                if ctx.open_screen {
                    self.screen_win.win.present();
                }
                if ctx.open_stack {
                    self.aux.stack_win.present();
                }
            }
        } else {
            set_label_text(self.main_win.status_lbl, "Compilation failed (see output)");
            self.last_asm = Some(res);
        }

        set_text_view_text(self.main_win.output_tv, &out);
        self.refresh_all();
    }

    pub unsafe fn auto_open_port_devices(&mut self) {
        let ports = self.cpu.last_step_ports.clone();
        for port in ports {
            if let Some(dev) = device_for_port(port) {
                if !self.dev_wins.is_device_visible(dev) {
                    self.devices.activate(dev, &mut self.cpu.port_bus);
                    self.dev_wins.open_device(dev);
                }
            }
        }
    }

    pub unsafe fn step_once_and_tick(&mut self) {
        let res = self.cpu.step();
        self.devices.tick_all_once(&mut self.cpu.port_bus);
        self.auto_open_port_devices();
        if res.status == CpuStatus::WaitingKey {
            self.screen_win.win.present();
        }
        if matches!(
            res.status,
            CpuStatus::Halted | CpuStatus::Error | CpuStatus::WaitingKey
        ) || res.stop_condition_matched.is_some()
        {
            self.stop_running();
        }
        self.refresh_all();
    }

    pub unsafe fn start_running(&mut self) {
        if self.running {
            return;
        }
        self.running = true;
        let interval = self.step_delay_ms.max(10);
        let id = g_timeout_add(interval, on_run_tick, std::ptr::null_mut());
        self.run_timer_id = Some(id);
    }

    pub unsafe fn stop_running(&mut self) {
        self.running = false;
        if let Some(id) = self.run_timer_id.take() {
            g_source_remove(id);
        }
    }

    pub unsafe fn refresh_all(&mut self) {
        self.emu_win.refresh(&self.cpu, self.running);
        self.screen_win.refresh(self.cpu.screen.mode, self.cpu.status);
        self.aux
            .refresh(&self.cpu, self.last_asm.as_ref(), &self.last_source);
        self.dev_wins.refresh_all();
        self.refresh_taskbar();
    }
}

fn on_window_state_changed() {
    unsafe {
        APP.with(|cell| {
            if let Ok(borrow) = cell.try_borrow() {
                if let Some(app) = borrow.as_ref() {
                    app.refresh_taskbar();
                }
            }
        });
    }
}

unsafe extern "C" fn on_run_tick(_data: gpointer) -> gboolean {
    let mut keep = true;
    with_app_mut(|app| {
        if !app.running {
            keep = false;
            return;
        }
        let batch = if app.step_delay_ms <= 10 { 25 } else { 1 };
        let cond_opt = if app.cpu.stop_condition.enabled {
            Some(app.cpu.stop_condition.expression.clone())
        } else {
            None
        };
        let res = app.cpu.run_batch_with_condition(batch, cond_opt.as_deref());
        app.devices.tick_all_once(&mut app.cpu.port_bus);
        app.auto_open_port_devices();
        if res.status == CpuStatus::WaitingKey {
            app.screen_win.win.present();
        }
        if matches!(
            res.status,
            CpuStatus::Halted | CpuStatus::Error | CpuStatus::WaitingKey | CpuStatus::Paused
        ) || res.stop_condition_matched.is_some()
        {
            app.running = false;
            app.run_timer_id = None;
            keep = false;
        }
        app.refresh_all();
    });
    if keep {
        GTRUE
    } else {
        GFALSE
    }
}

pub fn run_native_gui() {
    unsafe {
        let mut argc = 0;
        let mut argv: *mut *mut libc::c_char = std::ptr::null_mut();
        if gtk_init_check(&mut argc, &mut argv) == GFALSE {
            eprintln!("Failed to initialize GTK3 display.");
            std::process::exit(1);
        }
        install_win95_theme();
        let app = NativeGuiApp::new();
        app.main_win.win.present();
        app.refresh_taskbar();
        APP.with(|cell| {
            *cell.borrow_mut() = Some(app);
        });
        gtk_main();
    }
}

/// Headless/Display screenshot verification harness:
/// Opens key Win95 windows, compiles & runs a multi-device sample,
/// flushes GTK3 layout/draw events, and renders PNG screenshots into `out_dir`.
pub fn run_screenshot_verification(out_dir: &Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    unsafe {
        let mut argc = 0;
        let mut argv: *mut *mut libc::c_char = std::ptr::null_mut();
        if gtk_init_check(&mut argc, &mut argv) == GFALSE {
            return Err("gtk_init_check failed (no DISPLAY)".into());
        }
        install_win95_theme();
        let app = NativeGuiApp::new();

        // Showcase program testing Screen (INT 21h) + LED + Traffic + Stepper + Thermometer + Robot
        let demo = r#"#start=led_display.exe#
#start=traffic_lights.exe#
#start=stepper_motor.exe#
#start=thermometer.exe#
#start=robot.exe#
name "win95_verify"
org 100h

mov ah, 09h
mov dx, offset msg
int 21h

mov ax, 408
out 199, ax

mov ax, 0249h
out 4, ax

mov al, 03h
out 7, al

mov al, 1
out 127, al

mov al, 1
out 9, al

mov ax, 1234h
mov bx, 0056h
add ax, bx
hlt

msg db 'Pure Rust Native Win95 emu8086 v4.08 - Screen OK!$'
"#;
        set_text_view_text(app.main_win.editor_tv, demo);
        APP.with(|cell| {
            *cell.borrow_mut() = Some(app);
        });

        with_app_mut(|a| {
            a.compile_current(true);
            // Reset and step only 4 instructions so CS:IP is in the middle of the program for Disassembly highlight,
            // or run to completion and reset disasm_addr_entry to 0700:0100 so the whole program disassembly is visible!
            let _ = a.cpu.run_batch(100);
            a.devices.tick_all_once(&mut a.cpu.port_bus);
            set_entry_text(a.emu_win.disasm_addr_entry, "0700:0100");
            a.screen_win.win.present();
            a.aux.flags_win.present();
            a.aux.alu_win.present();
            a.aux.fpu_win.present();
            a.aux.mem_win.present();
            a.tools.evaluator.present();
            a.tools.ascii_win.present();
            a.main_win.win.present();
            a.refresh_all();
        });

        flush_gtk_events();

        let mut targets: Vec<(&'static str, *mut GtkWidget)> = Vec::new();
        with_app(|a| {
            targets.extend_from_slice(&[
                ("01_frmMain.png", a.main_win.win.window),
                ("02_frmEmulation.png", a.emu_win.win.window),
                ("03_frmScreen.png", a.screen_win.win.window),
                ("04_frmFLAGS.png", a.aux.flags_win.window),
                ("05_ALU.png", a.aux.alu_win.window),
                ("06_LED_Display.png", a.dev_wins.led_win.window),
                ("07_Traffic_Lights.png", a.dev_wins.traffic_win.window),
                ("08_Stepper_Motor.png", a.dev_wins.stepper_win.window),
                ("09_Robot.png", a.dev_wins.robot_win.window),
                ("10_Thermometer.png", a.dev_wins.thermo_win.window),
                ("11_frmFPU.png", a.aux.fpu_win.window),
                ("12_frmMemory_RAM.png", a.aux.mem_win.window),
            ]);
        });

        let mut saved = Vec::new();
        for (name, widget) in targets {
            gtk_widget_queue_draw(widget);
            flush_gtk_events();
            let p = out_dir.join(name);
            let p_str = p.to_string_lossy().into_owned();
            if capture_widget_png(widget, &p_str).is_ok() {
                saved.push(p_str);
            }
        }
        Ok(saved)
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ContextWindows {
    pub devices: Vec<VirtualDeviceId>,
    pub open_screen: bool,
    pub open_stack: bool,
}

pub fn device_for_port(port: u16) -> Option<VirtualDeviceId> {
    match port {
        199 => Some(VirtualDeviceId::LedDisplay),
        4 => Some(VirtualDeviceId::TrafficLights),
        7 => Some(VirtualDeviceId::StepperMotor),
        9 | 10 | 11 => Some(VirtualDeviceId::Robot),
        125 | 127 => Some(VirtualDeviceId::Thermometer),
        130 => Some(VirtualDeviceId::Printer),
        110 | 112 => Some(VirtualDeviceId::Simple),
        _ => None,
    }
}

fn push_unique_dev(devs: &mut Vec<VirtualDeviceId>, dev: VirtualDeviceId) {
    if !devs.contains(&dev) {
        devs.push(dev);
    }
}

fn parse_port_token(tok: &str) -> Option<u16> {
    let t = tok.trim();
    if let Some(hex) = t.strip_prefix("0X") {
        u16::from_str_radix(hex, 16).ok()
    } else if let Some(hex) = t.strip_suffix('H') {
        u16::from_str_radix(hex, 16).ok()
    } else {
        t.parse::<u16>().ok()
    }
}

pub fn detect_context_windows(src: &str) -> ContextWindows {
    let mut ctx = ContextWindows::default();

    for raw_line in src.lines() {
        let code = raw_line.split(';').next().unwrap_or("").trim();
        if code.is_empty() {
            continue;
        }
        let upper = code.to_ascii_uppercase();
        let tokens: Vec<&str> = upper
            .split(|c: char| c.is_ascii_whitespace() || c == ',' || c == ':')
            .filter(|s| !s.is_empty())
            .collect();
        if tokens.is_empty() {
            continue;
        }

        if upper.contains("B800") {
            ctx.open_screen = true;
        }

        for (i, &tok) in tokens.iter().enumerate() {
            match tok {
                "OUT" => {
                    if let Some(&port_tok) = tokens.get(i + 1) {
                        if let Some(port) = parse_port_token(port_tok) {
                            if let Some(dev) = device_for_port(port) {
                                push_unique_dev(&mut ctx.devices, dev);
                            }
                        }
                    }
                }
                "IN" => {
                    // `IN AL, 125` or `IN 125`
                    for offset in [1usize, 2usize] {
                        if let Some(&port_tok) = tokens.get(i + offset) {
                            if let Some(port) = parse_port_token(port_tok) {
                                if let Some(dev) = device_for_port(port) {
                                    push_unique_dev(&mut ctx.devices, dev);
                                }
                            }
                        }
                    }
                }
                "INT" => {
                    if let Some(&vec_tok) = tokens.get(i + 1) {
                        if vec_tok == "10H" || vec_tok == "10" || vec_tok == "21H" || vec_tok == "21"
                        {
                            ctx.open_screen = true;
                        }
                    }
                }
                "PUSH" | "CALL" => {
                    ctx.open_stack = true;
                }
                _ => {}
            }
        }
    }

    ctx
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::frm_main::tokenize_8086_for_highlight;

    #[test]
    fn test_syntax_tokenizer_tags() {
        let src = "mov ax, 1234h ; comment\nmsg db 'hi'\n";
        let spans = tokenize_8086_for_highlight(src);
        assert!(spans.iter().any(|&(_, _, t)| t == "inst"));
        assert!(spans.iter().any(|&(_, _, t)| t == "reg"));
        assert!(spans.iter().any(|&(_, _, t)| t == "num"));
        assert!(spans.iter().any(|&(_, _, t)| t == "comment"));
        assert!(spans.iter().any(|&(_, _, t)| t == "str"));
    }

    #[test]
    fn test_detect_context_windows_ignores_comments() {
        let src = "; out 199, ax\nmov ax, 1\nout 4, ax\nin al, 125\nint 21h\npush ax\n";
        let ctx = detect_context_windows(src);
        assert!(!ctx.devices.contains(&VirtualDeviceId::LedDisplay));
        assert!(ctx.devices.contains(&VirtualDeviceId::TrafficLights));
        assert!(ctx.devices.contains(&VirtualDeviceId::Thermometer));
        assert!(ctx.open_screen);
        assert!(ctx.open_stack);
    }

    #[test]
    fn test_device_for_port_mapping() {
        assert_eq!(device_for_port(199), Some(VirtualDeviceId::LedDisplay));
        assert_eq!(device_for_port(4), Some(VirtualDeviceId::TrafficLights));
        assert_eq!(device_for_port(7), Some(VirtualDeviceId::StepperMotor));
        assert_eq!(device_for_port(9), Some(VirtualDeviceId::Robot));
        assert_eq!(device_for_port(125), Some(VirtualDeviceId::Thermometer));
        assert_eq!(device_for_port(127), Some(VirtualDeviceId::Thermometer));
        assert_eq!(device_for_port(130), Some(VirtualDeviceId::Printer));
        assert_eq!(device_for_port(110), Some(VirtualDeviceId::Simple));
        assert_eq!(device_for_port(112), Some(VirtualDeviceId::Simple));
        assert_eq!(device_for_port(999), None);
    }
}
