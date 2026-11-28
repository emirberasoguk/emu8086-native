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
            // Close stale virtual device windows from previous program before opening new ones
            self.dev_wins.hide_all();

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
                if ctx.open_fpu {
                    self.aux.fpu_win.present();
                }
                self.arrange_smart_windows();
            } else {
                self.arrange_smart_windows();
            }
        } else {
            set_label_text(self.main_win.status_lbl, "Compilation failed (see output)");
            self.last_asm = Some(res);
        }

        set_text_view_text(self.main_win.output_tv, &out);
        self.refresh_all();
    }

    pub unsafe fn arrange_smart_windows(&self) {
        let (screen_w, screen_h) = screen_work_area();
        let primary_win = if self.emu_win.win.is_visible() {
            &self.emu_win.win
        } else {
            &self.main_win.win
        };
        let primary_size = primary_win.default_size();

        let mut satellites: Vec<(&win95_theme::Win95Window, (i32, i32))> = Vec::new();
        if self.screen_win.win.is_visible() {
            satellites.push((&self.screen_win.win, self.screen_win.win.default_size()));
        }
        for dev in [
            VirtualDeviceId::LedDisplay,
            VirtualDeviceId::TrafficLights,
            VirtualDeviceId::StepperMotor,
            VirtualDeviceId::Thermometer,
            VirtualDeviceId::Robot,
            VirtualDeviceId::Printer,
            VirtualDeviceId::Simple,
            VirtualDeviceId::VgaState,
        ] {
            if self.dev_wins.is_device_visible(dev) {
                let w = self.dev_wins.window_for(dev);
                satellites.push((w, w.default_size()));
            }
        }
        if self.aux.stack_win.is_visible() {
            satellites.push((&self.aux.stack_win, self.aux.stack_win.default_size()));
        }
        if self.aux.fpu_win.is_visible() {
            satellites.push((&self.aux.fpu_win, self.aux.fpu_win.default_size()));
        }

        let sizes: Vec<(i32, i32)> = satellites.iter().map(|(_, s)| *s).collect();
        let layout = compute_smart_layout(screen_w, screen_h, primary_size, &sizes);
        primary_win.move_to(layout.primary.0, layout.primary.1);
        for ((win, _), (x, y)) in satellites.iter().zip(layout.satellites.iter()) {
            win.move_to(*x, *y);
        }
        // Re-apply once after WM maps newly shown windows (overrides GNOME/Mutter initial centering)
        g_timeout_add(45, on_reapply_smart_layout, std::ptr::null_mut());
    }

    pub unsafe fn auto_open_port_devices(&mut self) {
        let ports = self.cpu.last_step_ports.clone();
        let mut opened_any = false;
        for port in ports {
            if let Some(dev) = device_for_port(port) {
                if !self.dev_wins.is_device_visible(dev) {
                    self.devices.activate(dev, &mut self.cpu.port_bus);
                    self.dev_wins.open_device(dev);
                    opened_any = true;
                }
            }
        }
        if opened_any {
            self.arrange_smart_windows();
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
        if res.status == CpuStatus::Error {
            if let Some(ref err) = res.error {
                set_text_view_text(self.main_win.output_tv, err);
                set_label_text(self.main_win.status_lbl, "Runtime Error (see dialog/output)");
                g_timeout_add(1, on_show_runtime_error_dialog, std::ptr::null_mut());
            }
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
    let mut runtime_err: Option<(*mut GtkWindow, String)> = None;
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
        if res.status == CpuStatus::Error {
            if let Some(err) = res.error.clone() {
                set_text_view_text(app.main_win.output_tv, &err);
                set_label_text(app.main_win.status_lbl, "Runtime Error (see dialog/output)");
                runtime_err = Some((app.emu_win.win.window, err));
            }
        }
        app.refresh_all();
    });
    if let Some((parent, err)) = runtime_err {
        show_error_dialog(parent, "emu8086 Runtime Error", &err);
    }
    if keep {
        GTRUE
    } else {
        GFALSE
    }
}

unsafe extern "C" fn on_show_runtime_error_dialog(_data: gpointer) -> gboolean {
    let mut err_info: Option<(*mut GtkWindow, String)> = None;
    with_app(|app| {
        if let Some(ref err) = app.cpu.error_message {
            err_info = Some((app.emu_win.win.window, err.clone()));
        }
    });
    if let Some((parent, err)) = err_info {
        show_error_dialog(parent, "emu8086 Runtime Error", &err);
    }
    GFALSE
}

unsafe extern "C" fn on_reapply_smart_layout(_data: gpointer) -> gboolean {
    with_app(|app| {
        let (screen_w, screen_h) = screen_work_area();
        let primary_win = if app.emu_win.win.is_visible() {
            &app.emu_win.win
        } else {
            &app.main_win.win
        };
        let primary_size = primary_win.default_size();

        let mut satellites: Vec<(&win95_theme::Win95Window, (i32, i32))> = Vec::new();
        if app.screen_win.win.is_visible() {
            satellites.push((&app.screen_win.win, app.screen_win.win.default_size()));
        }
        for dev in [
            VirtualDeviceId::LedDisplay,
            VirtualDeviceId::TrafficLights,
            VirtualDeviceId::StepperMotor,
            VirtualDeviceId::Thermometer,
            VirtualDeviceId::Robot,
            VirtualDeviceId::Printer,
            VirtualDeviceId::Simple,
            VirtualDeviceId::VgaState,
        ] {
            if app.dev_wins.is_device_visible(dev) {
                let w = app.dev_wins.window_for(dev);
                satellites.push((w, w.default_size()));
            }
        }
        if app.aux.stack_win.is_visible() {
            satellites.push((&app.aux.stack_win, app.aux.stack_win.default_size()));
        }
        if app.aux.fpu_win.is_visible() {
            satellites.push((&app.aux.fpu_win, app.aux.fpu_win.default_size()));
        }

        let sizes: Vec<(i32, i32)> = satellites.iter().map(|(_, s)| *s).collect();
        let layout = compute_smart_layout(screen_w, screen_h, primary_size, &sizes);
        primary_win.move_to(layout.primary.0, layout.primary.1);
        for ((win, _), (x, y)) in satellites.iter().zip(layout.satellites.iter()) {
            win.move_to(*x, *y);
        }
    });
    GFALSE
}

pub fn run_native_gui() {
    // Prefer X11/XWayland when DISPLAY is present so GTK3 gtk_window_move works reliably
    // for multi-window non-overlapping placement (native Wayland ignores window positioning).
    if std::env::var_os("GDK_BACKEND").is_none() && std::env::var_os("DISPLAY").is_some() {
        std::env::set_var("GDK_BACKEND", "x11,wayland");
    }
    unsafe {
        let mut argc = 0;
        let mut argv: *mut *mut libc::c_char = std::ptr::null_mut();
        if gtk_init_check(&mut argc, &mut argv) == GFALSE {
            eprintln!("Failed to initialize GTK3 display.");
            std::process::exit(1);
        }
        install_win95_theme();
        let app = NativeGuiApp::new();
        app.main_win.win.present_at(24, 36);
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
    pub open_fpu: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmartLayout {
    pub primary: (i32, i32),
    pub satellites: Vec<(i32, i32)>,
}

/// Computes non-overlapping desktop coordinates for the primary window (left) and
/// satellite hardware/auxiliary windows (packed into right-side shelves, wrapping to
/// bottom shelf below the primary window when vertical space fills up).
pub fn compute_smart_layout(
    screen_w: i32,
    screen_h: i32,
    primary_size: (i32, i32),
    satellites: &[(i32, i32)],
) -> SmartLayout {
    const MARGIN_X: i32 = 24;
    const MARGIN_Y: i32 = 36;
    const GAP: i32 = 14;
    const TITLEBAR_PAD: i32 = 32;

    let sw = screen_w.max(800);
    let sh = screen_h.max(600);
    let primary = (MARGIN_X, MARGIN_Y);

    let right_zone_x = MARGIN_X + primary_size.0 + GAP;
    let right_zone_avail = sw - right_zone_x - MARGIN_X;
    let bottom_zone_y = MARGIN_Y + primary_size.1 + TITLEBAR_PAD + GAP;

    let mut placed = Vec::with_capacity(satellites.len());
    let mut cur_x = if right_zone_avail >= 260 {
        right_zone_x
    } else {
        MARGIN_X
    };
    let mut zone_left = cur_x;
    let mut cur_y = if right_zone_avail >= 260 {
        MARGIN_Y
    } else {
        bottom_zone_y
    };
    let mut row_max_h = 0i32;

    for &(w, h) in satellites {
        let eff_h = h + TITLEBAR_PAD;
        // Wrap to next row if this window exceeds the right screen edge
        if cur_x > zone_left && cur_x + w + MARGIN_X > sw {
            cur_x = zone_left;
            cur_y += row_max_h + GAP;
            row_max_h = 0;
        }
        // If right column overflows vertically, spill into the bottom strip under primary
        if zone_left == right_zone_x && cur_y + eff_h + MARGIN_Y > sh && bottom_zone_y < sh {
            zone_left = MARGIN_X;
            cur_x = MARGIN_X;
            cur_y = bottom_zone_y.max(cur_y);
            row_max_h = 0;
        }

        let clamped_x = cur_x.clamp(MARGIN_X, (sw - w - MARGIN_X).max(MARGIN_X));
        let clamped_y = cur_y.clamp(MARGIN_Y, (sh - eff_h - MARGIN_Y).max(MARGIN_Y));
        placed.push((clamped_x, clamped_y));

        cur_x += w + GAP;
        row_max_h = row_max_h.max(eff_h);
    }

    SmartLayout {
        primary,
        satellites: placed,
    }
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

fn strip_comments_and_strings(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut quote: Option<char> = None;
    for ch in line.chars() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            out.push(' ');
        } else if ch == ';' {
            break;
        } else if ch == '\'' || ch == '"' {
            quote = Some(ch);
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn detect_context_windows(src: &str) -> ContextWindows {
    let mut ctx = ContextWindows::default();
    let mut last_dx_port: Option<u16> = None;
    let mut saw_mode_13h = false;

    for raw_line in src.lines() {
        let cleaned = strip_comments_and_strings(raw_line);
        let code = cleaned.trim();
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
        if upper.contains("A000") {
            ctx.open_screen = true;
            push_unique_dev(&mut ctx.devices, VirtualDeviceId::VgaState);
        }

        for (i, &tok) in tokens.iter().enumerate() {
            match tok {
                "MOV" => {
                    if let (Some(&dst), Some(&val)) = (tokens.get(i + 1), tokens.get(i + 2)) {
                        if dst == "DX" {
                            last_dx_port = parse_port_token(val);
                        }
                        if (dst == "AL" || dst == "AX")
                            && (val == "13H" || val == "0013H" || val == "0X13")
                        {
                            saw_mode_13h = true;
                        }
                    }
                }
                "OUT" => {
                    if let Some(&port_tok) = tokens.get(i + 1) {
                        let port_opt = if port_tok == "DX" {
                            last_dx_port
                        } else {
                            parse_port_token(port_tok)
                        };
                        if let Some(port) = port_opt {
                            if let Some(dev) = device_for_port(port) {
                                push_unique_dev(&mut ctx.devices, dev);
                            }
                        }
                    }
                }
                "IN" => {
                    // `IN AL, 125` or `IN AL, DX` or `IN 125`
                    for offset in [1usize, 2usize] {
                        if let Some(&port_tok) = tokens.get(i + offset) {
                            let port_opt = if port_tok == "DX" {
                                last_dx_port
                            } else {
                                parse_port_token(port_tok)
                            };
                            if let Some(port) = port_opt {
                                if let Some(dev) = device_for_port(port) {
                                    push_unique_dev(&mut ctx.devices, dev);
                                }
                            }
                        }
                    }
                }
                "INT" => {
                    if let Some(&vec_tok) = tokens.get(i + 1) {
                        if matches!(vec_tok, "10H" | "10" | "16H" | "16" | "21H" | "21") {
                            ctx.open_screen = true;
                        }
                        if matches!(vec_tok, "10H" | "10") && saw_mode_13h {
                            push_unique_dev(&mut ctx.devices, VirtualDeviceId::VgaState);
                        }
                    }
                }
                "PRINT" | "PRINTN" | "PUTC" | "PTHIS" | "CLEAR_SCREEN" | "GET_STRING"
                | "PRINT_STRING" | "SCAN_NUM" | "PRINT_NUM" | "PRINT_NUM_UNS" => {
                    ctx.open_screen = true;
                }
                "PUSH" | "CALL" => {
                    ctx.open_stack = true;
                }
                "FINIT" | "FNINIT" | "FLD" | "FILD" | "FST" | "FSTP" | "FADD" | "FSUB"
                | "FMUL" | "FDIV" | "FSQRT" | "FSIN" | "FCOS" => {
                    ctx.open_fpu = true;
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

    fn rects_overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
        a.0 < b.0 + b.2 && a.0 + a.2 > b.0 && a.1 < b.1 + b.3 && a.1 + a.3 > b.1
    }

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
    fn test_detect_context_windows_ignores_comments_and_strings() {
        let src = "; out 199, ax\nmsg db 'out 7, al'\nmov ax, 1\nout 4, ax\nin al, 125\nint 21h\npush ax\n";
        let ctx = detect_context_windows(src);
        assert!(!ctx.devices.contains(&VirtualDeviceId::LedDisplay));
        assert!(!ctx.devices.contains(&VirtualDeviceId::StepperMotor));
        assert!(ctx.devices.contains(&VirtualDeviceId::TrafficLights));
        assert!(ctx.devices.contains(&VirtualDeviceId::Thermometer));
        assert!(ctx.open_screen);
        assert!(ctx.open_stack);
        assert!(!ctx.open_fpu);
    }

    #[test]
    fn test_detect_context_windows_vga_dx_port_fpu_and_macros() {
        let src = "mov dx, 199\nout dx, ax\nmov al, 13h\nint 10h\nfinit\nfld1\nprint 'hi'\n";
        let ctx = detect_context_windows(src);
        assert!(ctx.devices.contains(&VirtualDeviceId::LedDisplay));
        assert!(ctx.devices.contains(&VirtualDeviceId::VgaState));
        assert!(ctx.open_screen);
        assert!(ctx.open_fpu);
    }

    #[test]
    fn test_smart_layout_zero_overlap_multi_device() {
        let primary = (760, 560);
        let sats = vec![(540, 320), (340, 150), (300, 290), (300, 300)];
        let layout = compute_smart_layout(1920, 1080, primary, &sats);
        let mut all_rects = vec![(layout.primary.0, layout.primary.1, primary.0, primary.1)];
        for ((x, y), (w, h)) in layout.satellites.iter().zip(sats.iter()) {
            all_rects.push((*x, *y, *w, *h));
        }
        for i in 0..all_rects.len() {
            for j in (i + 1)..all_rects.len() {
                assert!(
                    !rects_overlap(all_rects[i], all_rects[j]),
                    "windows {i} {:?} and {j} {:?} overlap",
                    all_rects[i],
                    all_rects[j]
                );
            }
        }
    }

    #[test]
    fn test_int21_ah09_missing_dollar_terminator_errors_like_emu8086() {
        let src = r#"org 100h
mov cx, 5
lea si, sayilar
dongu:
  lea bx, genis
  mov ax, 0
  mov al, [si]
  CBW
  add bx, cx
  mov [bx], ax
  mov ah, 09h
  mov dx, ax
  int 21h
  inc si
  inc bx
  mov toplam, ax
loop dongu
ret
sayilar db 100, 90, -120, 110, -70
genis dw 0, 0, 0, 0, 0
toplam dw 0
"#;
        let asm = assemble(src);
        assert!(asm.ok, "assembly failed: {:?}", asm.errors);
        let mut cpu = Cpu8086::new();
        cpu.load_program(&asm);
        let res = cpu.run_batch(200);
        assert_eq!(res.status, CpuStatus::Error);
        let msg = res.error.unwrap_or_default();
        assert!(
            msg.contains("INT 21h, AH=09h") && msg.contains("byte 24h not found after 2000 bytes."),
            "unexpected error: {msg}"
        );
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
