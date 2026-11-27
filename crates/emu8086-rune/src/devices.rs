#![forbid(unsafe_code)]

use emu8086_core::devices::PortBus;
use emu8086_core::types::FpuState;
use emu8086_smart::context::AutoPanel;
use emu8086_smart::i18n::{t, Locale};
use rune::{col, el, row, text, AppSpec, Color, El, ScrollSpec, TextStyle, WindowSpec};

fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color { r, g, b, a }
}

fn styled_text(s: impl Into<String>, size: f32, color: Color) -> El {
    text(s).font(TextStyle::new(size, 400.0)).color(color)
}

fn card_shell(title: &str, subtitle: &str, card_bg: Color, text_col: Color, body: El) -> El {
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);
    col()
        .fill(card_bg)
        .radius(8.0)
        .padding(10.0)
        .gap(6.0)
        .min_h(0.0)
        .child(
            row()
                .justify_between()
                .items_center()
                .child(styled_text(title, 13.0, text_col))
                .child(styled_text(subtitle, 10.0, muted)),
        )
        .child(body)
}

fn lamp(active: bool, on_color: Color, off_color: Color, size: f32) -> El {
    el().w(size)
        .h(size)
        .fill(if active { on_color } else { off_color })
        .radius(size * 0.5)
}

fn device_title(panel: AutoPanel, locale: Locale) -> &'static str {
    match panel {
        AutoPanel::LedDisplay => t(locale, "led_display"),
        AutoPanel::TrafficLights => t(locale, "traffic_lights"),
        AutoPanel::StepperMotor => t(locale, "stepper_motor"),
        AutoPanel::Robot => t(locale, "robot"),
        AutoPanel::Thermometer => t(locale, "thermometer"),
        AutoPanel::Printer => t(locale, "printer"),
        AutoPanel::SimpleIo => t(locale, "simple_io"),
        AutoPanel::Fpu => t(locale, "fpu"),
        _ => t(locale, "virtual_devices"),
    }
}

/// 1) 4-digit 7-segment style LED display readout from port 199 (16-bit signed word 199..200).
pub fn render_led_display(
    port_bus: &PortBus,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
) -> El {
    let raw = port_bus.read_word(199);
    let signed = raw as i16;
    let abs_val = signed.unsigned_abs();
    let sign_str = if signed < 0 { "-" } else { " " };
    let d3 = (abs_val / 1000) % 10;
    let d2 = (abs_val / 100) % 10;
    let d1 = (abs_val / 10) % 10;
    let d0 = abs_val % 10;

    let seg_bg = rgba(0.06, 0.07, 0.09, 1.0);
    let seg_fg = rgba(0.98, 0.25, 0.25, 1.0);
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);

    let mut digits_row = row().gap(6.0).items_center().child(
        el().w(18.0)
            .h(38.0)
            .fill(seg_bg)
            .radius(4.0)
            .items_center()
            .justify_center()
            .child(styled_text(sign_str, 20.0, seg_fg)),
    );

    for d in [d3, d2, d1, d0] {
        digits_row = digits_row.child(
            el().w(28.0)
                .h(38.0)
                .fill(seg_bg)
                .radius(4.0)
                .items_center()
                .justify_center()
                .child(styled_text(format!("{d}"), 22.0, seg_fg)),
        );
    }

    let body = col()
        .gap(6.0)
        .child(digits_row)
        .child(styled_text(
            format!("Port 199: 0x{raw:04X} ({signed})"),
            11.0,
            muted,
        ));

    card_shell(
        t(locale, "led_display"),
        "PORT 199",
        card_bg,
        text_col,
        body,
    )
}

/// 2) 4-way Red/Yellow/Green traffic lights from port 4 (16-bit word, 3 bits per direction).
pub fn render_traffic_lights(
    port_bus: &PortBus,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
) -> El {
    let bits = port_bus.read_word(4);
    let off = rgba(0.18, 0.20, 0.24, 1.0);
    let red = rgba(0.95, 0.24, 0.24, 1.0);
    let yellow = rgba(0.98, 0.80, 0.18, 1.0);
    let green = rgba(0.22, 0.86, 0.42, 1.0);
    let housing = rgba(0.08, 0.09, 0.11, 1.0);
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);

    let dirs = [("N", 0u16), ("E", 3), ("S", 6), ("W", 9)];
    let mut lights_row = row().gap(8.0);

    for (label, shift) in dirs {
        let r_on = ((bits >> shift) & 1) != 0;
        let y_on = ((bits >> (shift + 1)) & 1) != 0;
        let g_on = ((bits >> (shift + 2)) & 1) != 0;

        lights_row = lights_row.child(
            col()
                .items_center()
                .gap(4.0)
                .fill(housing)
                .radius(6.0)
                .padding(6.0)
                .child(styled_text(label, 10.0, muted))
                .child(lamp(r_on, red, off, 12.0))
                .child(lamp(y_on, yellow, off, 12.0))
                .child(lamp(g_on, green, off, 12.0)),
        );
    }

    let body = col()
        .gap(6.0)
        .child(lights_row)
        .child(styled_text(format!("Port 4: 0x{bits:04X}"), 11.0, muted));

    card_shell(
        t(locale, "traffic_lights"),
        "PORT 4",
        card_bg,
        text_col,
        body,
    )
}

/// 3) 4-coil stepper motor indicator + estimated phase angle from port 7.
pub fn render_stepper_motor(
    port_bus: &PortBus,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
) -> El {
    let val = port_bus.read_byte(7);
    let coils = val & 0x0F;
    let angle = match coils {
        0b0001 => 0,
        0b0011 => 45,
        0b0010 => 90,
        0b0110 => 135,
        0b0100 => 180,
        0b1100 => 225,
        0b1000 => 270,
        0b1001 => 315,
        _ => (coils as u16) * 22,
    };

    let active_col = rgba(0.24, 0.72, 0.98, 1.0);
    let off_col = rgba(0.18, 0.20, 0.24, 1.0);
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);

    let mut coil_row = row().gap(8.0).items_center();
    for i in 0..4u8 {
        let on = ((coils >> i) & 1) != 0;
        coil_row = coil_row.child(
            col()
                .items_center()
                .gap(3.0)
                .child(lamp(on, active_col, off_col, 14.0))
                .child(styled_text(format!("C{i}"), 10.0, muted)),
        );
    }

    let body = col()
        .gap(6.0)
        .child(coil_row)
        .child(styled_text(
            format!("Phase: {angle}°  Coils: {:04b}  (0x{val:02X})", coils),
            11.0,
            text_col,
        ));

    card_shell(
        t(locale, "stepper_motor"),
        "PORT 7",
        card_bg,
        text_col,
        body,
    )
}

/// 4) Robot status, command, and sensor readout from ports 9, 10, 11.
pub fn render_robot(port_bus: &PortBus, locale: Locale, card_bg: Color, text_col: Color) -> El {
    let cmd = port_bus.read_byte(9);
    let sensor = port_bus.read_byte(10);
    let status = port_bus.read_byte(11);
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);

    let cmd_name = match cmd {
        0 => "NOP",
        1 => "FORWARD",
        2 => "TURN LEFT",
        3 => "TURN RIGHT",
        4 => "EXAMINE",
        5 => "SWITCH ON",
        6 => "SWITCH OFF",
        _ => "CUSTOM",
    };

    let busy = (status & 0x02) != 0;
    let has_data = (status & 0x01) != 0;
    let status_dot = if busy {
        rgba(0.98, 0.72, 0.20, 1.0)
    } else if has_data {
        rgba(0.24, 0.86, 0.44, 1.0)
    } else {
        rgba(0.45, 0.50, 0.58, 1.0)
    };

    let body = col()
        .gap(4.0)
        .child(
            row()
                .gap(6.0)
                .items_center()
                .child(lamp(true, status_dot, status_dot, 10.0))
                .child(styled_text(
                    format!("CMD (P9): {cmd_name} (0x{cmd:02X})"),
                    11.0,
                    text_col,
                )),
        )
        .child(styled_text(
            format!("DATA (P10): 0x{sensor:02X} ({sensor})"),
            11.0,
            muted,
        ))
        .child(styled_text(
            format!(
                "STATUS (P11): 0x{status:02X} [{}]",
                if busy {
                    "BUSY"
                } else if has_data {
                    "READY"
                } else {
                    "IDLE"
                }
            ),
            11.0,
            muted,
        ));

    card_shell(t(locale, "robot"), "PORTS 9-11", card_bg, text_col, body)
}

/// 5) Thermometer temperature bar and heater status from ports 125 (temp) and 127 (heater).
pub fn render_thermometer(
    port_bus: &PortBus,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
) -> El {
    let temp = port_bus.read_byte(125) as i8;
    let heater = port_bus.read_byte(127) != 0;
    let ratio = ((temp as f32).clamp(0.0, 100.0)) / 100.0;
    let bar_w = (ratio * 140.0).max(4.0);

    let bar_color = if temp >= 80 {
        rgba(0.95, 0.28, 0.24, 1.0)
    } else if temp >= 45 {
        rgba(0.98, 0.72, 0.20, 1.0)
    } else {
        rgba(0.24, 0.72, 0.98, 1.0)
    };
    let track_bg = rgba(0.14, 0.16, 0.20, 1.0);
    let heater_on = rgba(0.98, 0.40, 0.20, 1.0);
    let heater_off = rgba(0.24, 0.26, 0.30, 1.0);
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);

    let body = col()
        .gap(6.0)
        .child(
            row()
                .justify_between()
                .items_center()
                .child(styled_text(format!("{temp}°C"), 16.0, text_col))
                .child(
                    row()
                        .gap(5.0)
                        .items_center()
                        .child(lamp(heater, heater_on, heater_off, 10.0))
                        .child(styled_text(
                            if heater { "HEATER ON" } else { "HEATER OFF" },
                            10.0,
                            muted,
                        )),
                ),
        )
        .child(
            el().w(140.0)
                .h(10.0)
                .fill(track_bg)
                .radius(5.0)
                .child(el().w(bar_w).h(10.0).fill(bar_color).radius(5.0)),
        )
        .child(styled_text(
            format!(
                "P125: {}  P127: {}",
                port_bus.read_byte(125),
                port_bus.read_byte(127)
            ),
            10.0,
            muted,
        ));

    card_shell(
        t(locale, "thermometer"),
        "PORTS 125/127",
        card_bg,
        text_col,
        body,
    )
}

/// 6) Printer character buffer / status from port 130.
pub fn render_printer(port_bus: &PortBus, locale: Locale, card_bg: Color, text_col: Color) -> El {
    let ch_byte = port_bus.read_byte(130);
    let status = port_bus.read_byte(131);
    let printable = if ch_byte.is_ascii_graphic() || ch_byte == b' ' {
        (ch_byte as char).to_string()
    } else {
        format!("0x{ch_byte:02X}")
    };
    let paper_bg = rgba(0.95, 0.94, 0.90, 1.0);
    let ink_col = rgba(0.12, 0.14, 0.18, 1.0);
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);

    let body = col()
        .gap(5.0)
        .child(
            el().fill(paper_bg)
                .radius(4.0)
                .padding(6.0)
                .child(styled_text(format!("Last char: {printable}"), 12.0, ink_col)),
        )
        .child(styled_text(
            format!("P130: 0x{ch_byte:02X}  Status (P131): 0x{status:02X}"),
            10.0,
            muted,
        ));

    card_shell(t(locale, "printer"), "PORT 130", card_bg, text_col, body)
}

/// 7) Simple I/O input/output port 110 / 112 readout.
pub fn render_simple_io(
    port_bus: &PortBus,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
) -> El {
    let p110 = port_bus.read_byte(110);
    let p112 = port_bus.read_byte(112);
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);

    let body = col()
        .gap(4.0)
        .child(styled_text(
            format!("IN  P110: 0x{p110:02X} ({p110:3})  {:08b}", p110),
            11.0,
            text_col,
        ))
        .child(styled_text(
            format!("OUT P112: 0x{p112:02X} ({p112:3})  {:08b}", p112),
            11.0,
            muted,
        ));

    card_shell(
        t(locale, "simple_io"),
        "PORTS 110/112",
        card_bg,
        text_col,
        body,
    )
}

/// 8) 8087 FPU ST(0)..ST(7) register stack and control/status words.
pub fn render_fpu(fpu: &FpuState, locale: Locale, card_bg: Color, text_col: Color) -> El {
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);
    let mut stack_col = col().gap(2.0).min_h(0.0).scroll(ScrollSpec::default());

    for i in 0..8usize {
        let idx = ((fpu.top as usize) + i) & 7;
        let val = fpu.st[idx];
        stack_col = stack_col.child(
            row()
                .justify_between()
                .child(styled_text(format!("ST({i})"), 11.0, muted))
                .child(styled_text(format!("{val:.6}"), 11.0, text_col)),
        );
    }

    let body = col()
        .gap(5.0)
        .min_h(0.0)
        .child(styled_text(
            format!(
                "TOP: {}  CW: 0x{:04X}  SW: 0x{:04X}",
                fpu.top, fpu.control_word, fpu.status_word
            ),
            10.0,
            muted,
        ))
        .child(stack_col);

    card_shell(t(locale, "fpu"), "8087 FPU", card_bg, text_col, body)
}

#[derive(Clone)]
pub struct PopoutSnapshot {
    pub panel: AutoPanel,
    pub bus: PortBus,
    pub fpu: FpuState,
}

impl Default for PopoutSnapshot {
    fn default() -> Self {
        Self {
            panel: AutoPanel::LedDisplay,
            bus: PortBus::new(),
            fpu: FpuState::default(),
        }
    }
}

static PENDING_POPOUT: std::sync::Mutex<Option<PopoutSnapshot>> = std::sync::Mutex::new(None);

fn init_popout() -> PopoutSnapshot {
    PENDING_POPOUT
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_default()
}

fn view_popout(state: &PopoutSnapshot, _ctx: &mut rune::Cx<PopoutSnapshot>) -> El {
    let bg = rgba(0.09, 0.10, 0.13, 1.0);
    let card_bg = rgba(0.13, 0.15, 0.19, 1.0);
    let text_col = rgba(0.92, 0.94, 0.98, 1.0);
    let content = match state.panel {
        AutoPanel::LedDisplay => render_led_display(&state.bus, Locale::En, card_bg, text_col),
        AutoPanel::TrafficLights => {
            render_traffic_lights(&state.bus, Locale::En, card_bg, text_col)
        }
        AutoPanel::StepperMotor => render_stepper_motor(&state.bus, Locale::En, card_bg, text_col),
        AutoPanel::Robot => render_robot(&state.bus, Locale::En, card_bg, text_col),
        AutoPanel::Thermometer => render_thermometer(&state.bus, Locale::En, card_bg, text_col),
        AutoPanel::Printer => render_printer(&state.bus, Locale::En, card_bg, text_col),
        AutoPanel::SimpleIo => render_simple_io(&state.bus, Locale::En, card_bg, text_col),
        AutoPanel::Fpu => render_fpu(&state.fpu, Locale::En, card_bg, text_col),
        _ => render_led_display(&state.bus, Locale::En, card_bg, text_col),
    };
    col().fill(bg).padding(12.0).min_h(0.0).child(content)
}

/// Pop out any virtual device into a standalone native OS window using `rune::open_window`.
pub fn pop_out_device_window(panel: AutoPanel, _title: String, snapshot: PopoutSnapshot) {
    let key = format!("emu8086-device-{panel:?}");
    let window_title = device_title(panel, Locale::En);
    if let Ok(mut guard) = PENDING_POPOUT.lock() {
        *guard = Some(PopoutSnapshot { panel, ..snapshot });
    }
    let app = AppSpec::new(window_title, (360.0, 260.0), init_popout, view_popout);
    let _handle = rune::open_window(WindowSpec::new(key, app));
}
