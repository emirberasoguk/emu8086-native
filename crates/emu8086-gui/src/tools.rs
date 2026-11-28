//! Tools (Calculator, Base Convertor, ASCII Table, Help & 8086 Reference, About)
//! and Virtual Hardware Device windows (LED, Traffic, Stepper, Thermometer, Robot, Printer).

use crate::editor::render_help_doc_rich;
use crate::eval::{eval_expr, format_bin16_grouped, parse_number};
use crate::help_data::{filter_help_topics, HelpCategory, HELP_TOPICS};
use crate::theme::{
    win95_status_bar, win95_sunken_frame, WIN95_BLACK, WIN95_FACE, WIN95_NAVY, WIN95_SHADOW,
    WIN95_WHITE,
};
use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, Vec2};
use emu8086_core::devices::DeviceManager;

pub struct ToolsState {
    pub show_calc: bool,
    pub calc_expr: String,

    pub show_conv: bool,
    pub conv_input: String,

    pub show_ascii: bool,
    pub ascii_selected: u8,

    pub show_help: bool,
    pub help_query: String,
    pub help_cat: HelpCategory,
    pub help_sel: usize,

    pub show_about: bool,

    // Virtual device windows
    pub show_led: bool,
    pub show_traffic: bool,
    pub show_stepper: bool,
    pub show_thermo: bool,
    pub show_robot: bool,
    pub show_printer: bool,
}

impl Default for ToolsState {
    fn default() -> Self {
        Self {
            show_calc: false,
            calc_expr: "(0x10 + 4) << 1".into(),
            show_conv: false,
            conv_input: "255".into(),
            show_ascii: false,
            ascii_selected: b'A',
            show_help: false,
            help_query: String::new(),
            help_cat: HelpCategory::All,
            help_sel: 0,
            show_about: false,
            show_led: false,
            show_traffic: false,
            show_stepper: false,
            show_thermo: false,
            show_robot: false,
            show_printer: false,
        }
    }
}

impl ToolsState {
    pub fn open_help_with_query(&mut self, q: &str) {
        self.help_cat = HelpCategory::All;
        self.help_query = q.to_string();
        self.help_sel = 0;
        self.show_help = true;
    }
}

/// Returns `Some((title, example_code))` if the user clicked "Load Example in Editor".
pub fn show_tools_and_devices(
    ctx: &egui::Context,
    tools: &mut ToolsState,
    devices: &DeviceManager,
) -> Option<(&'static str, &'static str)> {
    let mut loaded_example = None;

    // 1. Calculator (Expression Evaluator)
    if tools.show_calc {
        egui::Window::new("Calculator (8086 Expression Evaluator)")
            .open(&mut tools.show_calc)
            .default_width(430.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Expr:");
                    ui.add(
                        egui::TextEdit::singleline(&mut tools.calc_expr)
                            .font(FontId::monospace(13.0))
                            .desired_width(290.0),
                    );
                    if ui.button("Clear").clicked() {
                        tools.calc_expr.clear();
                    }
                });
                ui.label("Ops: ( )  * / %  + -  << >>  & ^ |  ~   |   0x / h / 0b / b / o / 'A'");
                ui.separator();
                match eval_expr(&tools.calc_expr) {
                    Ok(val) => {
                        let u16v = (val & 0xFFFF) as u16;
                        let i16v = u16v as i16;
                        let b = (val & 0xFF) as u8;
                        let asc = if (0x20..=0x7E).contains(&b) {
                            format!("'{}' (0x{:02X})", b as char, b)
                        } else {
                            format!("0x{:02X} (non-printable)", b)
                        };
                        win95_sunken_frame(ui, WIN95_WHITE, |ui| {
                            egui::Grid::new("calc_grid")
                                .num_columns(2)
                                .striped(true)
                                .spacing([12.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label("Decimal (64-bit):");
                                    ui.monospace(val.to_string());
                                    ui.end_row();
                                    ui.label("Signed / Unsigned 16-bit:");
                                    ui.monospace(format!("{}  /  {}", i16v, u16v));
                                    ui.end_row();
                                    ui.label("Hexadecimal:");
                                    ui.monospace(format!("0x{:04X}  ({:04X}h)", u16v, u16v));
                                    ui.end_row();
                                    ui.label("Binary (16-bit):");
                                    ui.monospace(format!("{}b", format_bin16_grouped(u16v)));
                                    ui.end_row();
                                    ui.label("Octal:");
                                    ui.monospace(format!("{:06o}o", u16v));
                                    ui.end_row();
                                    ui.label("Low Byte ASCII:");
                                    ui.monospace(asc);
                                    ui.end_row();
                                });
                        });
                    }
                    Err(e) => {
                        ui.colored_label(Color32::from_rgb(0xB0, 0x00, 0x00), format!("Error: {}", e));
                    }
                }
            });
    }

    // 2. Base Convertor
    if tools.show_conv {
        egui::Window::new("Base Convertor")
            .open(&mut tools.show_conv)
            .default_width(360.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Input (Dec / 0x / h / b / o / 'A'):");
                    ui.add(
                        egui::TextEdit::singleline(&mut tools.conv_input)
                            .font(FontId::monospace(13.0))
                            .desired_width(140.0),
                    );
                });
                ui.separator();
                if let Some(val) = parse_number(&tools.conv_input) {
                    let u16v = (val & 0xFFFF) as u16;
                    win95_sunken_frame(ui, WIN95_WHITE, |ui| {
                        egui::Grid::new("conv_grid")
                            .num_columns(2)
                            .striped(true)
                            .spacing([12.0, 4.0])
                            .show(ui, |ui| {
                                ui.label("Decimal:"); ui.monospace(format!("{}", val)); ui.end_row();
                                ui.label("Signed 16-bit:"); ui.monospace(format!("{}", u16v as i16)); ui.end_row();
                                ui.label("Hex:"); ui.monospace(format!("{:04X}h  (0x{:04X})", u16v, u16v)); ui.end_row();
                                ui.label("Binary:"); ui.monospace(format!("{}b", format_bin16_grouped(u16v))); ui.end_row();
                                ui.label("Octal:"); ui.monospace(format!("{:o}o", u16v)); ui.end_row();
                            });
                    });
                } else {
                    ui.colored_label(Color32::from_rgb(0xB0, 0x00, 0x00), "Invalid number");
                }
            });
    }

    // 3. ASCII Table (CP437 0..255)
    if tools.show_ascii {
        egui::Window::new("ASCII Codes (IBM PC CP437)")
            .open(&mut tools.show_ascii)
            .default_size([550.0, 470.0])
            .show(ctx, |ui| {
                let b = tools.ascii_selected;
                let ch_disp = cp437_unicode(b);
                win95_status_bar(
                    ui,
                    &format!(
                        "Selected: '{}'  |  Dec: {}  |  Hex: {:02X}h  |  Bin: {:08b}b  |  Oct: {:03o}o",
                        ch_disp, b, b, b, b
                    ),
                );
                ui.add_space(4.0);
                win95_sunken_frame(ui, WIN95_WHITE, |ui| {
                    egui::ScrollArea::both()
                        .id_salt("ascii_table_scroll")
                        .max_height(390.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            egui::Grid::new("ascii_grid").spacing([2.0, 2.0]).show(ui, |ui| {
                                for row in 0..16u8 {
                                    for col in 0..16u8 {
                                        let code = row * 16 + col;
                                        let selected = tools.ascii_selected == code;
                                        let lbl = format!("{:02X} {}", code, cp437_unicode(code));
                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::new(30.0, 22.0),
                                            egui::Sense::click(),
                                        );
                                        if resp.clicked() {
                                            tools.ascii_selected = code;
                                        }
                                        let p = ui.painter().with_clip_rect(rect);
                                        p.rect_filled(
                                            rect,
                                            CornerRadius::ZERO,
                                            if selected {
                                                WIN95_NAVY
                                            } else if resp.hovered() {
                                                WIN95_FACE
                                            } else {
                                                WIN95_WHITE
                                            },
                                        );
                                        p.rect_stroke(
                                            rect,
                                            CornerRadius::ZERO,
                                            Stroke::new(1.0_f32, WIN95_SHADOW),
                                            egui::StrokeKind::Inside,
                                        );
                                        p.text(
                                            rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            lbl,
                                            FontId::monospace(10.5),
                                            if selected { WIN95_WHITE } else { WIN95_BLACK },
                                        );
                                    }
                                    ui.end_row();
                                }
                            });
                        });
                });
            });
    }

    // 4. Native Win95 Help & 8086 Reference Browser
    if tools.show_help {
        egui::Window::new("emu8086 Help & 8086 Reference")
            .open(&mut tools.show_help)
            .default_size([840.0, 560.0])
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Search:");
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut tools.help_query)
                                .desired_width(190.0),
                        )
                        .changed()
                    {
                        tools.help_sel = 0;
                    }
                    if ui.button("Clear").clicked() {
                        tools.help_query.clear();
                        tools.help_cat = HelpCategory::All;
                        tools.help_sel = 0;
                    }
                    ui.separator();
                    for (lbl, cat) in [
                        ("All", HelpCategory::All),
                        ("Instructions", HelpCategory::Instructions),
                        ("Interrupts", HelpCategory::Interrupts),
                        ("Tutorials", HelpCategory::Tutorials),
                        ("Directives", HelpCategory::Directives),
                        ("Memory & I/O", HelpCategory::MemoryIo),
                    ] {
                        let active = tools.help_cat == cat;
                        let btn = egui::Button::new(
                            egui::RichText::new(lbl)
                                .color(if active { WIN95_WHITE } else { WIN95_BLACK }),
                        )
                        .fill(if active { WIN95_NAVY } else { WIN95_FACE });
                        if ui.add(btn).clicked() {
                            tools.help_cat = cat;
                            tools.help_sel = 0;
                        }
                    }
                });
                ui.separator();

                let filtered = filter_help_topics(tools.help_cat, &tools.help_query);
                if tools.help_sel >= filtered.len() {
                    tools.help_sel = 0;
                }

                let body_h = 440.0;
                ui.horizontal_top(|ui| {
                    // Left: Fixed 255px Topic List
                    ui.allocate_ui(Vec2::new(255.0, body_h), |ui| {
                        ui.set_width(255.0);
                        win95_sunken_frame(ui, WIN95_WHITE, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("help_list_scroll")
                                .max_height(body_h - 6.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let row_w = ui.available_width().max(230.0);
                                    for (row, &idx) in filtered.iter().enumerate() {
                                        let t = &HELP_TOPICS[idx];
                                        let sel = row == tools.help_sel;
                                        let txt = format!("[{}] {}", t.category.tag(), t.title);
                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::new(row_w, 20.0),
                                            egui::Sense::click(),
                                        );
                                        if resp.clicked() {
                                            tools.help_sel = row;
                                        }
                                        let p = ui.painter().with_clip_rect(rect);
                                        if sel {
                                            p.rect_filled(rect, CornerRadius::ZERO, WIN95_NAVY);
                                        } else if resp.hovered() {
                                            p.rect_filled(rect, CornerRadius::ZERO, WIN95_FACE);
                                        }
                                        p.text(
                                            Pos2::new(rect.min.x + 5.0, rect.center().y),
                                            egui::Align2::LEFT_CENTER,
                                            txt,
                                            FontId::proportional(11.5),
                                            if sel { WIN95_WHITE } else { WIN95_BLACK },
                                        );
                                    }
                                });
                        });
                    });

                    // Right: Remaining Width Document Pane
                    let doc_w = ui.available_width().max(320.0);
                    ui.allocate_ui(Vec2::new(doc_w, body_h), |ui| {
                        win95_sunken_frame(ui, WIN95_WHITE, |ui| {
                            if let Some(&idx) = filtered.get(tools.help_sel) {
                                let t = &HELP_TOPICS[idx];
                                egui::ScrollArea::vertical()
                                    .id_salt("help_doc_scroll")
                                    .max_height(body_h - 56.0)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        egui::Frame::NONE
                                            .inner_margin(egui::Margin::same(6))
                                            .show(ui, |ui| {
                                                let mut full = String::from(t.body);
                                                if let Some(ex) = t.example {
                                                    full.push_str("\n\n## Runnable Example\n");
                                                    for line in ex.lines() {
                                                        full.push_str("  ");
                                                        full.push_str(line);
                                                        full.push('\n');
                                                    }
                                                }
                                                render_help_doc_rich(ui, &full);
                                            });
                                    });
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    if let Some(ex) = t.example {
                                        if ui
                                            .button("Load Example in Editor")
                                            .on_hover_text(
                                                "Copy this topic's runnable 8086 example into the editor",
                                            )
                                            .clicked()
                                        {
                                            loaded_example = Some((t.title, ex));
                                        }
                                    }
                                });
                                ui.add_space(2.0);
                                win95_status_bar(
                                    ui,
                                    &format!(
                                        "Topic: {} ({} matches)",
                                        t.title,
                                        filtered.len()
                                    ),
                                );
                            } else {
                                ui.label("No matching help topics found.");
                            }
                        });
                    });
                });
            });
    }

    // 5. About
    if tools.show_about {
        egui::Window::new("About emu8086")
            .open(&mut tools.show_about)
            .resizable(false)
            .default_width(360.0)
            .show(ctx, |ui| {
                ui.heading("emu8086 v4.08 Cross-Platform Native");
                ui.label("Pure-Rust 8086 Microprocessor Emulator, Assembler & Debugger");
                ui.label("Zero unsafe GUI (eframe/egui) — Linux, Windows & macOS");
                ui.separator();
                ui.label("Bit-for-bit parity with original emu8086 v4.08.");
            });
    }

    // 6. Virtual Devices
    show_virtual_devices(ctx, tools, devices);

    loaded_example
}

fn show_virtual_devices(ctx: &egui::Context, tools: &mut ToolsState, devices: &DeviceManager) {
    if tools.show_led {
        egui::Window::new("LED Display (Port 199)")
            .open(&mut tools.show_led)
            .resizable(false)
            .show(ctx, |ui| {
                let val = devices.led_display.value;
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x10, 0x10, 0x10))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!("{:>6}", val))
                                .monospace()
                                .size(34.0)
                                .color(Color32::from_rgb(0xFF, 0x28, 0x28)),
                        );
                    });
                ui.label(format!("Hex: {:04X}h   Unsigned: {}", val as u16, val as u16));
            });
    }

    if tools.show_traffic {
        egui::Window::new("Traffic Lights (Port 4)")
            .open(&mut tools.show_traffic)
            .resizable(false)
            .show(ctx, |ui| {
                let mask = devices.traffic_lights.word_value;
                ui.monospace(format!("Port 4 = {:04X}h ({:012b}b)", mask, mask & 0x0FFF));
                let (rect, _) = ui.allocate_exact_size(Vec2::new(260.0, 120.0), egui::Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(0x30, 0x30, 0x30));
                let dirs = ["N", "E", "S", "W"];
                for (d, name) in dirs.iter().enumerate() {
                    let x = rect.min.x + 37.0 + (d as f32) * 62.0;
                    p.text(
                        Pos2::new(x, rect.min.y + 12.0),
                        egui::Align2::CENTER_CENTER,
                        *name,
                        FontId::monospace(12.0),
                        WIN95_WHITE,
                    );
                    let colors = [
                        (Color32::from_rgb(0xEE, 0x20, 0x20), Color32::from_rgb(0x45, 0x10, 0x10)),
                        (Color32::from_rgb(0xEE, 0xCC, 0x10), Color32::from_rgb(0x45, 0x3D, 0x0A)),
                        (Color32::from_rgb(0x20, 0xDD, 0x30), Color32::from_rgb(0x10, 0x3A, 0x14)),
                    ];
                    for (lamp, (on, off)) in colors.iter().enumerate() {
                        let bit = d * 3 + lamp;
                        let is_on = ((mask >> bit) & 1) != 0;
                        p.circle_filled(
                            Pos2::new(x, rect.min.y + 36.0 + (lamp as f32) * 28.0),
                            10.0,
                            if is_on { *on } else { *off },
                        );
                    }
                }
            });
    }

    if tools.show_stepper {
        egui::Window::new("Stepper Motor (Port 7)")
            .open(&mut tools.show_stepper)
            .resizable(false)
            .show(ctx, |ui| {
                let angle_deg = (devices.stepper_motor.rotor_state as f32) * 45.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::new(160.0, 160.0), egui::Sense::hover());
                let p = ui.painter();
                let c = rect.center();
                p.circle_filled(c, 64.0, WIN95_FACE);
                p.circle_stroke(c, 64.0_f32, Stroke::new(2.0_f32, WIN95_BLACK));
                let rad = angle_deg.to_radians();
                let tip = Pos2::new(c.x + rad.cos() * 52.0, c.y + rad.sin() * 52.0);
                p.line_segment([c, tip], Stroke::new(3.0_f32, Color32::from_rgb(0xCC, 0x10, 0x10)));
                p.circle_filled(c, 5.0, WIN95_BLACK);
                ui.monospace(format!(
                    "Angle: {:.1} deg  |  Coils: {:04b}b  |  Steps: {}",
                    angle_deg, devices.stepper_motor.coil_bits & 0x0F, devices.stepper_motor.step_count
                ));
            });
    }

    if tools.show_thermo {
        egui::Window::new("Thermometer (Ports 125 / 127)")
            .open(&mut tools.show_thermo)
            .resizable(false)
            .show(ctx, |ui| {
                let temp = devices.thermometer.temperature;
                let heater = devices.thermometer.is_flame;
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(64.0, 150.0), egui::Sense::hover());
                    let p = ui.painter().with_clip_rect(rect);
                    let tube = Rect::from_min_max(
                        Pos2::new(rect.center().x - 7.0, rect.min.y + 8.0),
                        Pos2::new(rect.center().x + 7.0, rect.max.y - 24.0),
                    );
                    p.rect_filled(tube, CornerRadius::same(4), WIN95_WHITE);
                    p.rect_stroke(tube, CornerRadius::same(4), Stroke::new(1.0_f32, WIN95_BLACK), egui::StrokeKind::Inside);
                    let frac = ((temp as f32).clamp(0.0, 150.0)) / 150.0;
                    let fill_h = tube.height() * frac;
                    let merc = Rect::from_min_max(
                        Pos2::new(tube.min.x + 2.0, tube.max.y - fill_h),
                        Pos2::new(tube.max.x - 2.0, tube.max.y),
                    );
                    p.rect_filled(merc, CornerRadius::ZERO, Color32::from_rgb(0xD8, 0x18, 0x18));
                    let bulb = Pos2::new(rect.center().x, rect.max.y - 16.0);
                    p.circle_filled(bulb, 13.0, Color32::from_rgb(0xD8, 0x18, 0x18));
                    p.circle_stroke(bulb, 13.0_f32, Stroke::new(1.0_f32, WIN95_BLACK));
                    ui.vertical(|ui| {
                        ui.add_space(16.0);
                        ui.heading(format!("{} °C", temp));
                        ui.add_space(8.0);
                        ui.colored_label(
                            if heater { Color32::from_rgb(0xCC, 0x18, 0x18) } else { Color32::DARK_GRAY },
                            if heater { "Heater: ON (Flame)" } else { "Heater: OFF" },
                        );
                        ui.label("Port 125: Read °C");
                        ui.label("Port 127: 1=On, 0=Off");
                    });
                });
            });
    }

    if tools.show_robot {
        egui::Window::new("Robot Maze (Ports 9 / 10 / 11)")
            .open(&mut tools.show_robot)
            .resizable(false)
            .show(ctx, |ui| {
                ui.monospace(format!(
                    "Pos: ({}, {})  |  Heading: {}°",
                    devices.robot.robot_x,
                    devices.robot.robot_y,
                    devices.robot.direction
                ));
                let cols = emu8086_core::devices::ROBOT_GRID_WIDTH;
                let rows = emu8086_core::devices::ROBOT_GRID_HEIGHT;
                let cell = 26.0;
                win95_sunken_frame(ui, WIN95_WHITE, |ui| {
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(cols as f32 * cell, rows as f32 * cell),
                        egui::Sense::hover(),
                    );
                    let p = ui.painter().with_clip_rect(rect);
                    p.rect_filled(rect, CornerRadius::ZERO, WIN95_WHITE);
                    for y in 0..rows {
                        for x in 0..cols {
                            let r = Rect::from_min_size(
                                Pos2::new(rect.min.x + x as f32 * cell, rect.min.y + y as f32 * cell),
                                Vec2::splat(cell),
                            );
                            let obj = devices.robot.grid.get(y * cols + x).copied().unwrap_or(0);
                            if obj == 7 {
                                // Wall brick
                                p.rect_filled(r.shrink(1.0), CornerRadius::ZERO, Color32::from_rgb(0x7A, 0x3E, 0x26));
                            } else if obj == 10 {
                                // Lamp ON
                                p.circle_filled(r.center(), 8.0, Color32::from_rgb(0xFF, 0xDD, 0x22));
                                p.circle_stroke(r.center(), 8.0_f32, Stroke::new(1.0_f32, Color32::from_rgb(0xAA, 0x80, 0x00)));
                            } else if obj == 11 {
                                // Lamp OFF
                                p.circle_filled(r.center(), 7.0, Color32::from_rgb(0x90, 0x90, 0x90));
                            }
                            p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(0.5_f32, WIN95_SHADOW), egui::StrokeKind::Inside);
                            if x == devices.robot.robot_x as usize && y == devices.robot.robot_y as usize {
                                p.circle_filled(r.center(), 9.0, WIN95_NAVY);
                                let rad = (devices.robot.direction as f32 - 90.0).to_radians();
                                let tip = Pos2::new(r.center().x + rad.cos() * 8.0, r.center().y + rad.sin() * 8.0);
                                p.line_segment([r.center(), tip], Stroke::new(2.0_f32, WIN95_WHITE));
                            }
                        }
                    }
                });
            });
    }

    if tools.show_printer {
        egui::Window::new("Printer (Port 130)")
            .open(&mut tools.show_printer)
            .default_width(360.0)
            .show(ctx, |ui| {
                let txt = devices.printer.lines.join("\n");
                win95_sunken_frame(ui, WIN95_WHITE, |ui| {
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut txt.as_str())
                                .font(FontId::monospace(12.0))
                                .desired_width(f32::INFINITY)
                                .frame(false),
                        );
                    });
                });
            });
    }
}

/// Complete IBM PC CP437 byte -> Unicode glyph mapping for crisp native rendering.
pub fn cp437_unicode(b: u8) -> char {
    const LOW: [char; 32] = [
        ' ', '☺', '☻', '♥', '♦', '♣', '♠', '•', '◘', '○', '◙', '♂', '♀', '♪', '♫', '☼',
        '►', '◄', '↕', '‼', '¶', '§', '▬', '↨', '↑', '↓', '→', '←', '∟', '↔', '▲', '▼',
    ];
    const HIGH: [char; 128] = [
        'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å',
        'É', 'æ', 'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢', '£', '¥', '₧', 'ƒ',
        'á', 'í', 'ó', 'ú', 'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»',
        '░', '▒', '▓', '│', '┤', '╡', '╢', '╖', '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐',
        '└', '┴', '┬', '├', '─', '┼', '╞', '╟', '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧',
        '╨', '╤', '╥', '╙', '╘', '╒', '╓', '╫', '╪', '┘', '┌', '█', '▄', '▌', '▐', '▀',
        'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ', '∞', 'φ', 'ε', '∩',
        '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²', '■', ' ',
    ];
    match b {
        0..=31 => LOW[b as usize],
        32..=126 => b as char,
        127 => '⌂',
        128..=255 => HIGH[(b - 128) as usize],
    }
}
