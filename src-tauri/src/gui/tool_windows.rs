//! Separate Native Win95 Math & Utility Windows:
//! - `frmEvaluator` ("multi base calculator - expression evaluator")
//! - `frmBaseConvertor` ("base convertor")
//! - `frmASCII_CHARS` ("ascii codes - 256 CP437 chars")
//! - `frmOptions` ("options")
//! - `frmAbout` ("about emu8086 v4.08 - Pure Rust Native Win95 Edition")

use crate::gui::cp437_font::{cp437_unicode, draw_cp437_char};
use crate::gui::gtk_ffi::*;
use crate::gui::win95_theme::Win95Window;
use crate::gui::with_app_mut;

pub struct ToolWindows {
    pub evaluator: Win95Window,
    pub eval_input: *mut GtkWidget,
    pub eval_hex: *mut GtkWidget,
    pub eval_dec: *mut GtkWidget,
    pub eval_oct: *mut GtkWidget,
    pub eval_bin: *mut GtkWidget,

    pub convertor: Win95Window,
    pub conv_hex: *mut GtkWidget,
    pub conv_dec: *mut GtkWidget,
    pub conv_sdec: *mut GtkWidget,
    pub conv_oct: *mut GtkWidget,
    pub conv_ascii: *mut GtkWidget,
    pub conv_bits: [*mut GtkWidget; 16],
    pub conv_updating: bool,

    pub ascii_win: Win95Window,
    pub ascii_canvas: *mut GtkWidget,
    pub ascii_info: *mut GtkWidget,

    pub options_win: Win95Window,
    pub about_win: Win95Window,
}

impl ToolWindows {
    pub unsafe fn new(on_state_change: fn()) -> Self {
        // 1. Multi Base Calculator / Expression Evaluator
        let evaluator = Win95Window::new(
            "evaluator",
            "multi base calculator - expression evaluator",
            440,
            240,
            false,
            Some(on_state_change),
        );
        let eg = gtk_grid_new();
        gtk_grid_set_row_spacing(eg, 4);
        gtk_grid_set_column_spacing(eg, 6);
        gtk_container_set_border_width(eg, 8);
        let eval_input = gtk_entry_new();
        set_entry_text(eval_input, "0x1234 + 100");
        gtk_widget_set_hexpand(eval_input, GTRUE);
        let btn_eval = new_button("Evaluate");
        let eval_hex = gtk_entry_new();
        let eval_dec = gtk_entry_new();
        let eval_oct = gtk_entry_new();
        let eval_bin = gtk_entry_new();
        gtk_grid_attach(eg, new_label("Expression:"), 0, 0, 1, 1);
        gtk_grid_attach(eg, eval_input, 1, 0, 1, 1);
        gtk_grid_attach(eg, btn_eval, 2, 0, 1, 1);
        gtk_grid_attach(eg, new_label("Hex:"), 0, 1, 1, 1);
        gtk_grid_attach(eg, eval_hex, 1, 1, 2, 1);
        gtk_grid_attach(eg, new_label("Decimal:"), 0, 2, 1, 1);
        gtk_grid_attach(eg, eval_dec, 1, 2, 2, 1);
        gtk_grid_attach(eg, new_label("Octal:"), 0, 3, 1, 1);
        gtk_grid_attach(eg, eval_oct, 1, 3, 2, 1);
        gtk_grid_attach(eg, new_label("Binary:"), 0, 4, 1, 1);
        gtk_grid_attach(eg, eval_bin, 1, 4, 2, 1);
        gtk_box_pack_start(evaluator.content_box, eg, GTRUE, GTRUE, 4);

        connect_signal(
            btn_eval,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_eval_clicked,
            ),
            std::ptr::null_mut(),
        );
        connect_signal(
            eval_input,
            "activate",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_eval_clicked,
            ),
            std::ptr::null_mut(),
        );

        // 2. Base Convertor
        let convertor = Win95Window::new(
            "convertor",
            "base convertor",
            480,
            260,
            false,
            Some(on_state_change),
        );
        let cg = gtk_grid_new();
        gtk_grid_set_row_spacing(cg, 4);
        gtk_grid_set_column_spacing(cg, 6);
        gtk_container_set_border_width(cg, 8);
        let conv_hex = gtk_entry_new();
        let conv_dec = gtk_entry_new();
        let conv_sdec = gtk_entry_new();
        let conv_oct = gtk_entry_new();
        let conv_ascii = gtk_entry_new();
        set_entry_text(conv_hex, "0041");
        set_entry_text(conv_dec, "65");
        set_entry_text(conv_sdec, "65");
        set_entry_text(conv_oct, "101");
        set_entry_text(conv_ascii, "A");
        let btn_sync_hex = new_button("Apply Hex");
        let btn_sync_dec = new_button("Apply Dec");
        gtk_grid_attach(cg, new_label("Hex (16-bit):"), 0, 0, 1, 1);
        gtk_grid_attach(cg, conv_hex, 1, 0, 1, 1);
        gtk_grid_attach(cg, btn_sync_hex, 2, 0, 1, 1);
        gtk_grid_attach(cg, new_label("Unsigned Dec:"), 0, 1, 1, 1);
        gtk_grid_attach(cg, conv_dec, 1, 1, 1, 1);
        gtk_grid_attach(cg, btn_sync_dec, 2, 1, 1, 1);
        gtk_grid_attach(cg, new_label("Signed Dec:"), 0, 2, 1, 1);
        gtk_grid_attach(cg, conv_sdec, 1, 2, 2, 1);
        gtk_grid_attach(cg, new_label("Octal:"), 0, 3, 1, 1);
        gtk_grid_attach(cg, conv_oct, 1, 3, 2, 1);
        gtk_grid_attach(cg, new_label("ASCII:"), 0, 4, 1, 1);
        gtk_grid_attach(cg, conv_ascii, 1, 4, 2, 1);
        gtk_box_pack_start(convertor.content_box, cg, GFALSE, GFALSE, 2);

        let bits_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 1);
        let mut conv_bits = [std::ptr::null_mut(); 16];
        for b in (0..16).rev() {
            let cb = gtk_check_button_new_with_label(cstr(&format!("{}", b)).as_ptr());
            conv_bits[b] = cb;
            gtk_box_pack_start(bits_row, cb, GFALSE, GFALSE, 0);
            connect_signal(
                cb,
                "toggled",
                std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                    on_conv_bit_toggled,
                ),
                std::ptr::null_mut(),
            );
        }
        gtk_box_pack_start(convertor.content_box, bits_row, GFALSE, GFALSE, 4);

        connect_signal(
            btn_sync_hex,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_conv_hex_apply,
            ),
            std::ptr::null_mut(),
        );
        connect_signal(
            btn_sync_dec,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_conv_dec_apply,
            ),
            std::ptr::null_mut(),
        );

        // 3. ASCII Codes (256 CP437 chars)
        let ascii_win = Win95Window::new(
            "ascii",
            "ascii codes - 256 CP437 chars",
            520,
            460,
            false,
            Some(on_state_change),
        );
        let ascii_info = new_label("Click any cell to inspect CP437 code (Hex / Dec / Char)");
        add_class(ascii_info, "win95-status");
        let ascii_canvas = gtk_drawing_area_new();
        gtk_widget_set_size_request(ascii_canvas, 480, 384);
        gtk_widget_add_events(ascii_canvas, GDK_BUTTON_PRESS_MASK);
        gtk_box_pack_start(ascii_win.content_box, ascii_canvas, GTRUE, GTRUE, 4);
        gtk_box_pack_start(ascii_win.content_box, ascii_info, GFALSE, GFALSE, 2);

        connect_signal(
            ascii_canvas,
            "draw",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkWidget, *mut cairo_t, gpointer) -> gboolean,
                GCallback,
            >(on_ascii_draw),
            std::ptr::null_mut(),
        );
        connect_signal(
            ascii_canvas,
            "button-press-event",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkWidget, *mut GdkEventButton, gpointer) -> gboolean,
                GCallback,
            >(on_ascii_click),
            std::ptr::null_mut(),
        );

        // 4. Options Window
        let options_win = Win95Window::new(
            "options",
            "options",
            360,
            200,
            false,
            Some(on_state_change),
        );
        let opt_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
        gtk_container_set_border_width(opt_box, 10);
        gtk_box_pack_start(
            opt_box,
            new_label("emu8086 v4.08 Native Rust Win95 Engine Options"),
            GFALSE,
            GFALSE,
            2,
        );
        gtk_box_pack_start(
            opt_box,
            gtk_check_button_new_with_label(cstr("Syntax Highlighting & Monospace Editor").as_ptr()),
            GFALSE,
            GFALSE,
            2,
        );
        gtk_box_pack_start(
            opt_box,
            gtk_check_button_new_with_label(cstr("Auto-open #start=...# Virtual Devices").as_ptr()),
            GFALSE,
            GFALSE,
            2,
        );
        gtk_box_pack_start(options_win.content_box, opt_box, GTRUE, GTRUE, 4);

        // 5. About Window
        let about_win = Win95Window::new(
            "about",
            "about emu8086 v4.08 - Pure Rust Native Win95 Edition",
            420,
            210,
            false,
            Some(on_state_change),
        );
        let ab = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
        gtk_container_set_border_width(ab, 12);
        gtk_box_pack_start(
            ab,
            new_label("emu8086 v4.08 - Pure Rust Native Linux Edition"),
            GFALSE,
            GFALSE,
            2,
        );
        gtk_box_pack_start(
            ab,
            new_label("100% Native GTK3 + Cairo Win95 Multi-Window GUI (ZERO WebKit/HTML/JS)"),
            GFALSE,
            GFALSE,
            2,
        );
        gtk_box_pack_start(
            ab,
            new_label("Full 8086 Assembler, CPU, BIOS/DOS INTs, Disassembler & 8 Virtual Devices"),
            GFALSE,
            GFALSE,
            2,
        );
        gtk_box_pack_start(about_win.content_box, ab, GTRUE, GTRUE, 4);

        Self {
            evaluator,
            eval_input,
            eval_hex,
            eval_dec,
            eval_oct,
            eval_bin,
            convertor,
            conv_hex,
            conv_dec,
            conv_sdec,
            conv_oct,
            conv_ascii,
            conv_bits,
            conv_updating: false,
            ascii_win,
            ascii_canvas,
            ascii_info,
            options_win,
            about_win,
        }
    }

    pub unsafe fn set_convertor_value(&mut self, val: u16) {
        self.conv_updating = true;
        set_entry_text(self.conv_hex, &format!("{:04X}", val));
        set_entry_text(self.conv_dec, &format!("{}", val));
        set_entry_text(self.conv_sdec, &format!("{}", val as i16));
        set_entry_text(self.conv_oct, &format!("{:o}", val));
        let lo = (val & 0xFF) as u8;
        let ch = if (0x20..=0x7E).contains(&lo) {
            format!("{}", lo as char)
        } else {
            format!("0x{:02X}", lo)
        };
        set_entry_text(self.conv_ascii, &ch);
        for b in 0..16 {
            gtk_toggle_button_set_active(
                self.conv_bits[b],
                if (val & (1 << b)) != 0 { GTRUE } else { GFALSE },
            );
        }
        self.conv_updating = false;
    }
}

fn eval_simple_expr(s: &str) -> Result<i64, String> {
    let clean = s.trim();
    if clean.is_empty() {
        return Ok(0);
    }
    // Support basic binary operators: +, -, *, /, %, &, |, ^, <<, >>
    for op in ["<<", ">>", "+", "-", "*", "/", "%", "&", "|", "^"] {
        if let Some(pos) = clean.rfind(op) {
            if pos > 0 {
                let lhs = eval_simple_expr(&clean[..pos])?;
                let rhs = eval_simple_expr(&clean[pos + op.len()..])?;
                return Ok(match op {
                    "+" => lhs.wrapping_add(rhs),
                    "-" => lhs.wrapping_sub(rhs),
                    "*" => lhs.wrapping_mul(rhs),
                    "/" => if rhs != 0 { lhs / rhs } else { 0 },
                    "%" => if rhs != 0 { lhs % rhs } else { 0 },
                    "&" => lhs & rhs,
                    "|" => lhs | rhs,
                    "^" => lhs ^ rhs,
                    "<<" => lhs.wrapping_shl(rhs as u32),
                    ">>" => lhs.wrapping_shr(rhs as u32),
                    _ => 0,
                });
            }
        }
    }
    let t = clean.trim_start_matches('~');
    let neg_bit = clean.starts_with('~');
    let val = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        i64::from_str_radix(h, 16)
    } else if let Some(h) = t.strip_suffix('h').or_else(|| t.strip_suffix('H')) {
        i64::from_str_radix(h, 16)
    } else if let Some(b) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        i64::from_str_radix(b, 2)
    } else if let Some(b) = t.strip_suffix('b').or_else(|| t.strip_suffix('B')) {
        i64::from_str_radix(b, 2)
    } else if let Some(o) = t.strip_suffix('o').or_else(|| t.strip_suffix('O')) {
        i64::from_str_radix(o, 8)
    } else {
        t.parse::<i64>()
    }
    .map_err(|_| format!("Invalid token: {}", t))?;
    Ok(if neg_bit { !val } else { val })
}

unsafe extern "C" fn on_eval_clicked(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| {
        let expr = get_entry_text(app.tools.eval_input);
        match eval_simple_expr(&expr) {
            Ok(v) => {
                set_entry_text(app.tools.eval_hex, &format!("0x{:X}", v));
                set_entry_text(app.tools.eval_dec, &format!("{}", v));
                set_entry_text(app.tools.eval_oct, &format!("{:o}", v));
                set_entry_text(app.tools.eval_bin, &format!("{:016b}", v as u16));
            }
            Err(e) => {
                set_entry_text(app.tools.eval_hex, &e);
            }
        }
    });
}

unsafe extern "C" fn on_conv_hex_apply(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| {
        let s = get_entry_text(app.tools.conv_hex);
        let t = s.trim().trim_start_matches("0x").trim_end_matches('h');
        if let Ok(v) = u16::from_str_radix(t, 16) {
            app.tools.set_convertor_value(v);
        }
    });
}

unsafe extern "C" fn on_conv_dec_apply(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| {
        let s = get_entry_text(app.tools.conv_dec);
        if let Ok(v) = s.trim().parse::<u16>() {
            app.tools.set_convertor_value(v);
        }
    });
}

unsafe extern "C" fn on_conv_bit_toggled(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| {
        if app.tools.conv_updating {
            return;
        }
        let mut val: u16 = 0;
        for b in 0..16 {
            if gtk_toggle_button_get_active(app.tools.conv_bits[b]) != 0 {
                val |= 1 << b;
            }
        }
        app.tools.set_convertor_value(val);
    });
}

unsafe extern "C" fn on_ascii_draw(
    widget: *mut GtkWidget,
    cr: *mut cairo_t,
    _data: gpointer,
) -> gboolean {
    let w = gtk_widget_get_allocated_width(widget).max(320) as f64;
    let h = gtk_widget_get_allocated_height(widget).max(256) as f64;
    let cw = w / 16.0;
    let ch = h / 16.0;

    for row in 0..16 {
        for col in 0..16 {
            let code = (row * 16 + col) as u8;
            let x = col as f64 * cw;
            let y = row as f64 * ch;
            draw_cp437_char(
                cr,
                code,
                x + 2.0,
                y + 2.0,
                cw - 4.0,
                ch - 4.0,
                (0.0, 0.0, 0.0),
                (1.0, 1.0, 1.0),
            );
            cairo_set_source_rgb(cr, 0.5, 0.5, 0.5);
            cairo_set_line_width(cr, 1.0);
            cairo_rectangle(cr, x, y, cw, ch);
            cairo_stroke(cr);
        }
    }
    GFALSE
}

unsafe extern "C" fn on_ascii_click(
    widget: *mut GtkWidget,
    ev: *mut GdkEventButton,
    _data: gpointer,
) -> gboolean {
    let w = gtk_widget_get_allocated_width(widget).max(320) as f64;
    let h = gtk_widget_get_allocated_height(widget).max(256) as f64;
    let col = (((*ev).x / (w / 16.0)) as usize).min(15);
    let row = (((*ev).y / (h / 16.0)) as usize).min(15);
    let code = (row * 16 + col) as u8;
    let ch_str = match code {
        0x00 => "NUL".to_string(),
        0x07 => format!("'{}' (BEL)", cp437_unicode(code)),
        0x08 => format!("'{}' (BS)", cp437_unicode(code)),
        0x09 => format!("'{}' (TAB)", cp437_unicode(code)),
        0x0A => format!("'{}' (LF)", cp437_unicode(code)),
        0x0D => format!("'{}' (CR)", cp437_unicode(code)),
        0x1B => format!("'{}' (ESC)", cp437_unicode(code)),
        0x20 => "' ' (SPACE)".to_string(),
        0x7F => format!("'{}' (DEL)", cp437_unicode(code)),
        0xFF => "NBSP".to_string(),
        _ => format!("'{}'", cp437_unicode(code)),
    };
    with_app_mut(|app| {
        set_label_text(
            app.tools.ascii_info,
            &format!(
                "CP437 Code: Dec {} | Hex 0x{:02X} | Bin {:08b} | {}",
                code, code, code, ch_str
            ),
        );
    });
    GTRUE
}
