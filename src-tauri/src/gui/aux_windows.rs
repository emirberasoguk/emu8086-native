//! Separate Native Win95 Auxiliary Debugger Windows:
//! - `frmFLAGS` ("flags")
//! - `frmFlagAnalyzer` ("lexical flag analyser")
//! - `ALU` ("ALU - arithmetic & logic unit")
//! - `frmFPU` ("FPU - 8087 math coprocessor")
//! - `frmStack` ("stack")
//! - `frmVars` ("variables")
//! - `frmMemory` ("Random Access Memory")
//! - `frmExtendedViewer` ("extended value viewer")
//! - `frmOrigCode` ("original source code")
//! - `frmSymbolTableViewer` ("symbol table")
//! - `frmListing` ("assembler listing")
//! - `frmDebugLog` ("debug log - debug.exe emulation")
//! - `frmStopOnCondition` ("stop on condition")

use crate::cpu::debug_cli::execute_debug_command_with_symbols;
use crate::cpu::Cpu8086;
use crate::gui::gtk_ffi::*;
use crate::gui::win95_theme::Win95Window;
use crate::gui::{with_app, with_app_mut};
use crate::types::{flag_masks, phys_addr, AssemblerResult};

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

pub struct AuxWindows {
    pub flags_win: Win95Window,
    pub flag_checks: [*mut GtkWidget; 9],
    pub flag_updating: bool,

    pub flag_analyzer_win: Win95Window,
    pub flag_analyzer_tv: *mut GtkWidget,

    pub alu_win: Win95Window,
    pub alu_canvas: *mut GtkWidget,

    pub fpu_win: Win95Window,
    pub fpu_tv: *mut GtkWidget,

    pub stack_win: Win95Window,
    pub stack_canvas: *mut GtkWidget,
    pub stack_status_lbl: *mut GtkWidget,

    pub vars_win: Win95Window,
    pub vars_tv: *mut GtkWidget,
    pub vars_addr_entry: *mut GtkWidget,
    pub vars_val_entry: *mut GtkWidget,

    pub mem_win: Win95Window,
    pub mem_seg_entry: *mut GtkWidget,
    pub mem_off_entry: *mut GtkWidget,
    pub mem_tv: *mut GtkWidget,
    pub mem_poke_addr: *mut GtkWidget,
    pub mem_poke_val: *mut GtkWidget,

    pub ext_win: Win95Window,
    pub ext_title: *mut GtkWidget,
    pub ext_hex: *mut GtkWidget,
    pub ext_dec: *mut GtkWidget,
    pub ext_sdec: *mut GtkWidget,
    pub ext_oct: *mut GtkWidget,
    pub ext_bin: *mut GtkWidget,
    pub ext_ascii: *mut GtkWidget,
    pub ext_reg_name: String,

    pub orig_win: Win95Window,
    pub orig_canvas: *mut GtkWidget,

    pub sym_win: Win95Window,
    pub sym_tv: *mut GtkWidget,

    pub list_win: Win95Window,
    pub list_tv: *mut GtkWidget,

    pub debug_win: Win95Window,
    pub debug_log_tv: *mut GtkWidget,
    pub debug_cmd_entry: *mut GtkWidget,
    pub debug_history: String,

    pub cond_win: Win95Window,
    pub cond_entry: *mut GtkWidget,
    pub cond_enabled_cb: *mut GtkWidget,
    pub cond_status_lbl: *mut GtkWidget,

    pub dta_win: Win95Window,
    pub dta_tv: *mut GtkWidget,
}

unsafe fn make_scrolled_tv(editable: bool) -> (*mut GtkWidget, *mut GtkWidget) {
    let sw = gtk_scrolled_window_new(std::ptr::null_mut(), std::ptr::null_mut());
    gtk_scrolled_window_set_policy(sw, GTK_POLICY_AUTOMATIC, GTK_POLICY_AUTOMATIC);
    add_class(sw, "win95-sunken");
    let tv = gtk_text_view_new();
    gtk_text_view_set_monospace(tv, GTRUE);
    gtk_text_view_set_editable(tv, if editable { GTRUE } else { GFALSE });
    gtk_text_view_set_wrap_mode(tv, GTK_WRAP_NONE);
    gtk_container_add(sw, tv);
    (sw, tv)
}

impl AuxWindows {
    pub unsafe fn new(on_state_change: fn()) -> Self {
        // 1. frmFLAGS
        let flags_win = Win95Window::new("flags", "flags", 250, 310, false, Some(on_state_change));
        let fb = gtk_box_new(GTK_ORIENTATION_VERTICAL, 3);
        gtk_container_set_border_width(fb, 8);
        let mut flag_checks = [std::ptr::null_mut(); 9];
        for (i, (label, _)) in FLAG_DEFS.iter().enumerate() {
            let cb = gtk_check_button_new_with_label(cstr(label).as_ptr());
            flag_checks[i] = cb;
            gtk_box_pack_start(fb, cb, GFALSE, GFALSE, 1);
            connect_signal(
                cb,
                "toggled",
                std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                    on_flag_toggled,
                ),
                i as gpointer,
            );
        }
        let btn_lex = new_button("Lexical Flag Analyser...");
        gtk_box_pack_end(fb, btn_lex, GFALSE, GFALSE, 4);
        gtk_box_pack_start(flags_win.content_box, fb, GTRUE, GTRUE, 2);
        connect_signal(
            btn_lex,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_open_flag_analyzer,
            ),
            std::ptr::null_mut(),
        );

        // 2. frmFlagAnalyzer
        let flag_analyzer_win = Win95Window::new(
            "flag_analyzer",
            "lexical flag analyser",
            420,
            340,
            false,
            Some(on_state_change),
        );
        let (fa_sw, flag_analyzer_tv) = make_scrolled_tv(false);
        gtk_box_pack_start(flag_analyzer_win.content_box, fa_sw, GTRUE, GTRUE, 4);

        // 3. ALU
        let alu_win = Win95Window::new(
            "alu",
            "ALU - arithmetic & logic unit",
            420,
            260,
            false,
            Some(on_state_change),
        );
        let alu_canvas = gtk_drawing_area_new();
        gtk_widget_set_size_request(alu_canvas, 400, 220);
        gtk_box_pack_start(alu_win.content_box, alu_canvas, GTRUE, GTRUE, 4);
        connect_signal(
            alu_canvas,
            "draw",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkWidget, *mut cairo_t, gpointer) -> gboolean,
                GCallback,
            >(on_alu_draw),
            std::ptr::null_mut(),
        );

        // 4. frmFPU
        let fpu_win = Win95Window::new(
            "fpu",
            "FPU - 8087 math coprocessor",
            380,
            260,
            false,
            Some(on_state_change),
        );
        let (fpu_sw, fpu_tv) = make_scrolled_tv(false);
        gtk_box_pack_start(fpu_win.content_box, fpu_sw, GTRUE, GTRUE, 4);

        // 5. frmStack (Win95 themed table with highlighted SS:SP and BP rows)
        let stack_win = Win95Window::new("stack", "stack", 350, 380, false, Some(on_state_change));
        let st_frame = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
        add_class(st_frame, "win95-sunken");
        let stack_canvas = gtk_drawing_area_new();
        gtk_widget_set_size_request(stack_canvas, 330, 316);
        gtk_box_pack_start(st_frame, stack_canvas, GTRUE, GTRUE, 0);
        gtk_box_pack_start(stack_win.content_box, st_frame, GTRUE, GTRUE, 4);
        let stack_status_lbl = new_label("SS:SP = 0700:FFFE  |  BP = 0000");
        add_class(stack_status_lbl, "win95-status");
        gtk_label_set_xalign(stack_status_lbl, 0.0);
        gtk_box_pack_start(stack_win.content_box, stack_status_lbl, GFALSE, GFALSE, 2);
        connect_signal(
            stack_canvas,
            "draw",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkWidget, *mut cairo_t, gpointer) -> gboolean,
                GCallback,
            >(on_stack_draw),
            std::ptr::null_mut(),
        );

        // 6. frmVars
        let vars_win =
            Win95Window::new("vars", "variables", 460, 340, false, Some(on_state_change));
        let (v_sw, vars_tv) = make_scrolled_tv(false);
        gtk_box_pack_start(vars_win.content_box, v_sw, GTRUE, GTRUE, 2);
        let vbar = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
        let vars_addr_entry = gtk_entry_new();
        gtk_entry_set_width_chars(vars_addr_entry, 10);
        set_entry_text(vars_addr_entry, "0700:0100");
        let vars_val_entry = gtk_entry_new();
        gtk_entry_set_width_chars(vars_val_entry, 6);
        set_entry_text(vars_val_entry, "00");
        let btn_var_poke = new_button("Write Byte");
        gtk_box_pack_start(vbar, new_label("SEG:OFF"), GFALSE, GFALSE, 2);
        gtk_box_pack_start(vbar, vars_addr_entry, GFALSE, GFALSE, 2);
        gtk_box_pack_start(vbar, new_label("Hex:"), GFALSE, GFALSE, 2);
        gtk_box_pack_start(vbar, vars_val_entry, GFALSE, GFALSE, 2);
        gtk_box_pack_start(vbar, btn_var_poke, GFALSE, GFALSE, 2);
        gtk_box_pack_start(vars_win.content_box, vbar, GFALSE, GFALSE, 4);
        connect_signal(
            btn_var_poke,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_var_poke,
            ),
            std::ptr::null_mut(),
        );

        // 7. frmMemory
        let mem_win = Win95Window::new(
            "memory",
            "Random Access Memory",
            620,
            400,
            false,
            Some(on_state_change),
        );
        let mbar = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 3);
        let mem_seg_entry = gtk_entry_new();
        gtk_entry_set_width_chars(mem_seg_entry, 5);
        set_entry_text(mem_seg_entry, "0700");
        let mem_off_entry = gtk_entry_new();
        gtk_entry_set_width_chars(mem_off_entry, 5);
        set_entry_text(mem_off_entry, "0100");
        let btn_mem_go = new_button("Go");
        let btn_ivt = new_button("IVT");
        let btn_bda = new_button("BDA");
        let btn_com = new_button("COM");
        let btn_vga = new_button("VGA");
        let btn_cga = new_button("CGA");
        let btn_bios = new_button("BIOS");
        for w in [
            new_label("Seg:"),
            mem_seg_entry,
            new_label("Off:"),
            mem_off_entry,
            btn_mem_go,
            btn_ivt,
            btn_bda,
            btn_com,
            btn_vga,
            btn_cga,
            btn_bios,
        ] {
            gtk_box_pack_start(mbar, w, GFALSE, GFALSE, 1);
        }
        gtk_box_pack_start(mem_win.content_box, mbar, GFALSE, GFALSE, 2);
        let (m_sw, mem_tv) = make_scrolled_tv(false);
        gtk_box_pack_start(mem_win.content_box, m_sw, GTRUE, GTRUE, 2);

        let mpoke = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
        let mem_poke_addr = gtk_entry_new();
        gtk_entry_set_width_chars(mem_poke_addr, 10);
        set_entry_text(mem_poke_addr, "0700:0100");
        let mem_poke_val = gtk_entry_new();
        gtk_entry_set_width_chars(mem_poke_val, 6);
        set_entry_text(mem_poke_val, "00");
        let btn_mpoke = new_button("Poke Byte");
        gtk_box_pack_start(mpoke, new_label("Poke SEG:OFF"), GFALSE, GFALSE, 2);
        gtk_box_pack_start(mpoke, mem_poke_addr, GFALSE, GFALSE, 2);
        gtk_box_pack_start(mpoke, new_label("Hex:"), GFALSE, GFALSE, 2);
        gtk_box_pack_start(mpoke, mem_poke_val, GFALSE, GFALSE, 2);
        gtk_box_pack_start(mpoke, btn_mpoke, GFALSE, GFALSE, 2);
        gtk_box_pack_start(mem_win.content_box, mpoke, GFALSE, GFALSE, 2);

        connect_signal(
            btn_mem_go,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_mem_refresh,
            ),
            std::ptr::null_mut(),
        );
        connect_signal(
            btn_mpoke,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_mem_poke,
            ),
            std::ptr::null_mut(),
        );
        for (btn, seg_idx) in [
            (btn_ivt, 0usize),
            (btn_bda, 1),
            (btn_com, 2),
            (btn_vga, 3),
            (btn_cga, 4),
            (btn_bios, 5),
        ] {
            connect_signal(
                btn,
                "clicked",
                std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                    on_mem_preset,
                ),
                seg_idx as gpointer,
            );
        }

        // 8. frmExtendedViewer
        let ext_win = Win95Window::new(
            "ext_viewer",
            "extended value viewer",
            360,
            240,
            false,
            Some(on_state_change),
        );
        let eg = gtk_grid_new();
        gtk_grid_set_row_spacing(eg, 4);
        gtk_grid_set_column_spacing(eg, 6);
        gtk_container_set_border_width(eg, 8);
        let ext_title = new_label("Register: AX");
        let ext_hex = gtk_entry_new();
        let ext_dec = gtk_entry_new();
        let ext_sdec = gtk_entry_new();
        let ext_oct = gtk_entry_new();
        let ext_bin = gtk_entry_new();
        let ext_ascii = gtk_entry_new();
        gtk_grid_attach(eg, ext_title, 0, 0, 2, 1);
        gtk_grid_attach(eg, new_label("Hex:"), 0, 1, 1, 1);
        gtk_grid_attach(eg, ext_hex, 1, 1, 1, 1);
        gtk_grid_attach(eg, new_label("Unsigned:"), 0, 2, 1, 1);
        gtk_grid_attach(eg, ext_dec, 1, 2, 1, 1);
        gtk_grid_attach(eg, new_label("Signed:"), 0, 3, 1, 1);
        gtk_grid_attach(eg, ext_sdec, 1, 3, 1, 1);
        gtk_grid_attach(eg, new_label("Octal:"), 0, 4, 1, 1);
        gtk_grid_attach(eg, ext_oct, 1, 4, 1, 1);
        gtk_grid_attach(eg, new_label("Binary:"), 0, 5, 1, 1);
        gtk_grid_attach(eg, ext_bin, 1, 5, 1, 1);
        gtk_grid_attach(eg, new_label("ASCII:"), 0, 6, 1, 1);
        gtk_grid_attach(eg, ext_ascii, 1, 6, 1, 1);
        gtk_box_pack_start(ext_win.content_box, eg, GTRUE, GTRUE, 4);

        // 9. frmOrigCode (interactive Win95 source view with active line highlight & synced red breakpoints)
        let orig_win = Win95Window::new(
            "orig_code",
            "original source code",
            520,
            400,
            false,
            Some(on_state_change),
        );
        let orig_hint = new_label("Click a source line to toggle red breakpoint (synced with Disassembly)");
        add_class(orig_hint, "win95-status");
        gtk_label_set_xalign(orig_hint, 0.0);
        gtk_box_pack_start(orig_win.content_box, orig_hint, GFALSE, GFALSE, 2);
        let o_sw = gtk_scrolled_window_new(std::ptr::null_mut(), std::ptr::null_mut());
        gtk_scrolled_window_set_policy(o_sw, GTK_POLICY_AUTOMATIC, GTK_POLICY_AUTOMATIC);
        add_class(o_sw, "win95-sunken");
        let orig_canvas = gtk_drawing_area_new();
        gtk_widget_set_size_request(orig_canvas, 480, 340);
        gtk_widget_add_events(orig_canvas, GDK_BUTTON_PRESS_MASK);
        gtk_container_add(o_sw, orig_canvas);
        gtk_box_pack_start(orig_win.content_box, o_sw, GTRUE, GTRUE, 2);
        connect_signal(
            orig_canvas,
            "draw",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkWidget, *mut cairo_t, gpointer) -> gboolean,
                GCallback,
            >(on_orig_draw),
            std::ptr::null_mut(),
        );
        connect_signal(
            orig_canvas,
            "button-press-event",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkWidget, *mut GdkEventButton, gpointer) -> gboolean,
                GCallback,
            >(on_orig_click),
            std::ptr::null_mut(),
        );

        // 10. frmSymbolTableViewer
        let sym_win = Win95Window::new(
            "symbols",
            "symbol table",
            480,
            320,
            false,
            Some(on_state_change),
        );
        let (sy_sw, sym_tv) = make_scrolled_tv(false);
        gtk_box_pack_start(sym_win.content_box, sy_sw, GTRUE, GTRUE, 4);

        // 11. frmListing
        let list_win = Win95Window::new(
            "listing",
            "assembler listing",
            560,
            360,
            false,
            Some(on_state_change),
        );
        let (l_sw, list_tv) = make_scrolled_tv(false);
        gtk_box_pack_start(list_win.content_box, l_sw, GTRUE, GTRUE, 4);

        // 12. frmDebugLog
        let debug_win = Win95Window::new(
            "debug_log",
            "debug log - debug.exe emulation",
            540,
            360,
            false,
            Some(on_state_change),
        );
        let (d_sw, debug_log_tv) = make_scrolled_tv(false);
        gtk_box_pack_start(debug_win.content_box, d_sw, GTRUE, GTRUE, 2);
        let dbar = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
        let debug_cmd_entry = gtk_entry_new();
        gtk_widget_set_hexpand(debug_cmd_entry, GTRUE);
        set_entry_text(debug_cmd_entry, "r");
        let btn_dbg_run = new_button("Execute");
        gtk_box_pack_start(dbar, new_label("-"), GFALSE, GFALSE, 4);
        gtk_box_pack_start(dbar, debug_cmd_entry, GTRUE, GTRUE, 2);
        gtk_box_pack_start(dbar, btn_dbg_run, GFALSE, GFALSE, 2);
        gtk_box_pack_start(debug_win.content_box, dbar, GFALSE, GFALSE, 4);
        connect_signal(
            btn_dbg_run,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_debug_cmd,
            ),
            std::ptr::null_mut(),
        );
        connect_signal(
            debug_cmd_entry,
            "activate",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_debug_cmd,
            ),
            std::ptr::null_mut(),
        );

        // 13. frmStopOnCondition
        let cond_win = Win95Window::new(
            "condition",
            "stop on condition",
            380,
            170,
            false,
            Some(on_state_change),
        );
        // 14. frmDOS_FILE (DTA & Open DOS Handles Inspector)
        let dta_win = Win95Window::new(
            "dos_dta",
            "DOS File System & DTA",
            500,
            320,
            false,
            Some(on_state_change),
        );
        let (sw_dta, dta_tv) = make_scrolled_tv(false);
        gtk_box_pack_start(dta_win.content_box, sw_dta, GTRUE, GTRUE, 4);
        let cb_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
        gtk_container_set_border_width(cb_box, 8);
        let cond_enabled_cb =
            gtk_check_button_new_with_label(cstr("Enable Stop Condition").as_ptr());
        let cond_entry = gtk_entry_new();
        set_entry_text(cond_entry, "AX=1234h");
        let btn_cond_apply = new_button("Apply Condition");
        let cond_status_lbl = new_label("Condition: Disabled");
        gtk_box_pack_start(cb_box, cond_enabled_cb, GFALSE, GFALSE, 2);
        gtk_box_pack_start(
            cb_box,
            new_label("Expression (e.g., AX=1234h, ZF=1, [0700:0100]=FFh):"),
            GFALSE,
            GFALSE,
            2,
        );
        gtk_box_pack_start(cb_box, cond_entry, GFALSE, GFALSE, 2);
        gtk_box_pack_start(cb_box, btn_cond_apply, GFALSE, GFALSE, 2);
        gtk_box_pack_start(cb_box, cond_status_lbl, GFALSE, GFALSE, 2);
        gtk_box_pack_start(cond_win.content_box, cb_box, GTRUE, GTRUE, 2);
        connect_signal(
            btn_cond_apply,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_cond_apply,
            ),
            std::ptr::null_mut(),
        );

        Self {
            flags_win,
            flag_checks,
            flag_updating: false,
            flag_analyzer_win,
            flag_analyzer_tv,
            alu_win,
            alu_canvas,
            fpu_win,
            fpu_tv,
            stack_win,
            stack_canvas,
            stack_status_lbl,
            vars_win,
            vars_tv,
            vars_addr_entry,
            vars_val_entry,
            mem_win,
            mem_seg_entry,
            mem_off_entry,
            mem_tv,
            mem_poke_addr,
            mem_poke_val,
            ext_win,
            ext_title,
            ext_hex,
            ext_dec,
            ext_sdec,
            ext_oct,
            ext_bin,
            ext_ascii,
            ext_reg_name: "AX".into(),
            orig_win,
            orig_canvas,
            sym_win,
            sym_tv,
            list_win,
            list_tv,
            debug_win,
            debug_log_tv,
            debug_cmd_entry,
            debug_history: "MS-DOS debug.exe emulation ready. Commands: r, d, e, u, t, g, h\n"
                .into(),
            cond_win,
            cond_entry,
            cond_enabled_cb,
            cond_status_lbl,
            dta_win,
            dta_tv,
        }
    }

    pub unsafe fn show_ext_register(&mut self, name: &str, val: u16) {
        self.ext_reg_name = name.to_string();
        set_label_text(self.ext_title, &format!("Register: {}", name));
        set_entry_text(self.ext_hex, &format!("{:04X}h", val));
        set_entry_text(self.ext_dec, &format!("{}", val));
        set_entry_text(self.ext_sdec, &format!("{}", val as i16));
        set_entry_text(self.ext_oct, &format!("{:o}o", val));
        set_entry_text(self.ext_bin, &format!("{:016b}b", val));
        let lo = (val & 0xFF) as u8;
        let hi = (val >> 8) as u8;
        let c1 = if (0x20..=0x7E).contains(&hi) {
            hi as char
        } else {
            '.'
        };
        let c2 = if (0x20..=0x7E).contains(&lo) {
            lo as char
        } else {
            '.'
        };
        set_entry_text(self.ext_ascii, &format!("'{}' '{}'", c1, c2));
        self.ext_win.present();
    }

    pub unsafe fn refresh(&mut self, cpu: &Cpu8086, asm: Option<&AssemblerResult>, source: &str) {
        // Flags
        self.flag_updating = true;
        for (i, (_, mask)) in FLAG_DEFS.iter().enumerate() {
            gtk_toggle_button_set_active(
                self.flag_checks[i],
                if (cpu.regs.flags & mask) != 0 {
                    GTRUE
                } else {
                    GFALSE
                },
            );
        }
        self.flag_updating = false;

        // Lexical Flag Analyzer
        let f = cpu.regs.flags;
        let cf = (f & flag_masks::CF) != 0;
        let zf = (f & flag_masks::ZF) != 0;
        let sf = (f & flag_masks::SF) != 0;
        let of = (f & flag_masks::OF) != 0;
        let pf = (f & flag_masks::PF) != 0;
        let conds = [
            ("JE / JZ", "ZF == 1", zf),
            ("JNE / JNZ", "ZF == 0", !zf),
            ("JC / JB / JNAE", "CF == 1", cf),
            ("JNC / JAE / JNB", "CF == 0", !cf),
            ("JA / JNBE", "CF == 0 && ZF == 0", !cf && !zf),
            ("JBE / JNA", "CF == 1 || ZF == 1", cf || zf),
            ("JG / JNLE", "ZF == 0 && SF == OF", !zf && (sf == of)),
            ("JGE / JNL", "SF == OF", sf == of),
            ("JL / JNGE", "SF != OF", sf != of),
            ("JLE / JNG", "ZF == 1 || SF != OF", zf || (sf != of)),
            ("JS", "SF == 1", sf),
            ("JNS", "SF == 0", !sf),
            ("JO", "OF == 1", of),
            ("JNO", "OF == 0", !of),
            ("JP / JPE", "PF == 1", pf),
            ("JNP / JPO", "PF == 0", !pf),
        ];
        let mut fa_txt = format!(
            "FLAGS = {:04X}h  [CF={} ZF={} SF={} OF={} PF={}]\n\n",
            f, cf as u8, zf as u8, sf as u8, of as u8, pf as u8
        );
        for (ins, rule, will_jump) in conds {
            fa_txt.push_str(&format!(
                "{:<16} {:<24} => {}\n",
                ins,
                rule,
                if will_jump { "WILL JUMP" } else { "no jump" }
            ));
        }
        set_text_view_text(self.flag_analyzer_tv, &fa_txt);

        // ALU redraw
        gtk_widget_queue_draw(self.alu_canvas);

        // FPU (live 8087 FPU state from Cpu8086)
        let fpu = &cpu.fpu;
        let st = |i: u8| fpu.st[((fpu.top.wrapping_add(i)) & 7) as usize];
        let fpu_txt = format!(
            "8087 FPU Coprocessor State  (Last Op: {})\n\
            Control Word: {:04X}h   Status Word: {:04X}h   Tag Word: {:04X}h   TOP: {}\n\n\
            ST(0): {:14.6}    ST(4): {:14.6}\n\
            ST(1): {:14.6}    ST(5): {:14.6}\n\
            ST(2): {:14.6}    ST(6): {:14.6}\n\
            ST(3): {:14.6}    ST(7): {:14.6}\n",
            if fpu.last_op.is_empty() { "FINIT" } else { &fpu.last_op },
            fpu.control_word,
            fpu.status_word,
            fpu.tag_word,
            fpu.top,
            st(0),
            st(4),
            st(1),
            st(5),
            st(2),
            st(6),
            st(3),
            st(7),
        );
        set_text_view_text(self.fpu_tv, &fpu_txt);

        // Stack redraw
        set_label_text(
            self.stack_status_lbl,
            &format!(
                "SS:SP = {:04X}:{:04X}  |  BP = {:04X}",
                cpu.regs.ss, cpu.regs.sp, cpu.regs.bp
            ),
        );
        gtk_widget_queue_draw(self.stack_canvas);

        // Vars
        let mut vtxt = String::from("Name             Addr       Size  Hex    Dec\n");
        vtxt.push_str("------------------------------------------------\n");
        if let Some(res) = asm {
            for sym in &res.symbols {
                if sym.kind == "var" || sym.kind == "equ" {
                    let b = cpu.read_mem8(sym.segment, sym.offset);
                    let w = cpu.read_mem16(sym.segment, sym.offset);
                    if sym.size >= 2 {
                        vtxt.push_str(&format!(
                            "{:<16} {:04X}:{:04X}  WORD  {:04X}h  {}\n",
                            sym.name, sym.segment, sym.offset, w, w
                        ));
                    } else {
                        vtxt.push_str(&format!(
                            "{:<16} {:04X}:{:04X}  BYTE  {:02X}h    {}\n",
                            sym.name, sym.segment, sym.offset, b, b
                        ));
                    }
                }
            }
        }
        set_text_view_text(self.vars_tv, &vtxt);

        // Memory
        let seg = parse_hex_u16(&get_entry_text(self.mem_seg_entry)).unwrap_or(0x0700);
        let off = parse_hex_u16(&get_entry_text(self.mem_off_entry)).unwrap_or(0x0100);
        let mut mtxt = String::new();
        for row in 0..16u16 {
            let roff = off.wrapping_add(row * 16);
            mtxt.push_str(&format!("{:04X}:{:04X}  ", seg, roff));
            let mut ascii = String::new();
            for col in 0..16u16 {
                let b = cpu.read_mem8(seg, roff.wrapping_add(col));
                mtxt.push_str(&format!("{:02X} ", b));
                ascii.push(if (0x20..=0x7E).contains(&b) {
                    b as char
                } else {
                    '.'
                });
            }
            mtxt.push_str(&format!(" |{}|\n", ascii));
        }
        set_text_view_text(self.mem_tv, &mtxt);

        // Original source code redraw (resize height to fit all lines cleanly)
        let line_count = source.lines().count().max(1);
        let req_h = ((line_count * 18) + 24).max(320) as libc::c_int;
        gtk_widget_set_size_request(self.orig_canvas, 480, req_h);
        gtk_widget_queue_draw(self.orig_canvas);

        // Symbols & Listing
        if let Some(res) = asm {
            set_text_view_text(self.sym_tv, &res.symbol_text);
            set_text_view_text(self.list_tv, &res.listing_text);
        }

        // DTA & Open DOS Handles
        let drv_ch = (b'A' + (cpu.vdrive.current_drive as u8).min(5)) as char;
        let cwd = &cpu.vdrive.cwds[cpu.vdrive.current_drive.min(5)];
        let mut dta_txt = format!(
            "Current DOS Drive: {}:\\{}\nDTA Address:       {:04X}:{:04X}\n\nOpen DOS Handles:\n",
            drv_ch, cwd, cpu.dta_segment, cpu.dta_offset
        );
        let handles = cpu.vdrive.open_handles_summary();
        if handles.is_empty() {
            dta_txt.push_str("  (none)\n");
        } else {
            for (h, path, pos, mode) in handles {
                dta_txt.push_str(&format!(
                    "  Handle {:04X}h  mode={}  pos={}  {}\n",
                    h, mode, pos, path
                ));
            }
        }
        dta_txt.push_str("\nDTA Buffer (64 bytes):\n");
        for row in 0..4u16 {
            let roff = cpu.dta_offset.wrapping_add(row * 16);
            dta_txt.push_str(&format!("{:04X}:{:04X}  ", cpu.dta_segment, roff));
            let mut asc = String::new();
            for col in 0..16u16 {
                let b = cpu.read_mem8(cpu.dta_segment, roff.wrapping_add(col));
                dta_txt.push_str(&format!("{:02X} ", b));
                asc.push(if (0x20..=0x7E).contains(&b) { b as char } else { '.' });
            }
            dta_txt.push_str(&format!(" |{}|\n", asc));
        }
        set_text_view_text(self.dta_tv, &dta_txt);
    }
}

pub fn parse_hex_u16(s: &str) -> Option<u16> {
    let t = s
        .trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .trim_end_matches('h')
        .trim_end_matches('H');
    u16::from_str_radix(t, 16).ok()
}

pub fn parse_seg_off(s: &str) -> Option<(u16, u16)> {
    let mut parts = s.trim().split(':');
    let seg = parse_hex_u16(parts.next()?)?;
    let off = parse_hex_u16(parts.next()?)?;
    Some((seg, off))
}

unsafe extern "C" fn on_flag_toggled(_btn: *mut GtkWidget, data: gpointer) {
    let idx = data as usize;
    with_app_mut(|app| {
        if app.aux.flag_updating || idx >= FLAG_DEFS.len() {
            return;
        }
        let mask = FLAG_DEFS[idx].1;
        let active = gtk_toggle_button_get_active(app.aux.flag_checks[idx]) != 0;
        if active {
            app.cpu.regs.flags |= mask;
        } else {
            app.cpu.regs.flags &= !mask;
        }
        app.refresh_all();
    });
}

unsafe extern "C" fn on_open_flag_analyzer(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| app.aux.flag_analyzer_win.present());
}

unsafe extern "C" fn on_alu_draw(
    widget: *mut GtkWidget,
    cr: *mut cairo_t,
    _data: gpointer,
) -> gboolean {
    let w = gtk_widget_get_allocated_width(widget).max(360) as f64;
    let h = gtk_widget_get_allocated_height(widget).max(200) as f64;
    cairo_set_source_rgb(cr, 0.75, 0.75, 0.75);
    cairo_rectangle(cr, 0.0, 0.0, w, h);
    cairo_fill(cr);

    with_app(|app| {
        let ax = app.cpu.regs.ax;
        let bx = app.cpu.regs.bx;
        let cx = app.cpu.regs.cx;
        let dx = app.cpu.regs.dx;
        let f = app.cpu.regs.flags;

        let alu = &app.cpu.last_alu_op;
        let op_a_lbl = if alu.op_a_name.is_empty() { "AX" } else { &alu.op_a_name };
        let op_b_lbl = if alu.op_b_name.is_empty() { "BX" } else { &alu.op_b_name };
        let op_a_v = if alu.mnemonic.is_empty() { ax } else { alu.op_a_val };
        let op_b_v = if alu.mnemonic.is_empty() { bx } else { alu.op_b_val };
        let res_v = if alu.mnemonic.is_empty() { ax } else { alu.result_val };
        let mnem = if alu.mnemonic.is_empty() { "READY" } else { &alu.mnemonic };

        // Draw classic ALU trapezoid / boxes
        cairo_set_source_rgb(cr, 1.0, 1.0, 1.0);
        cairo_rectangle(cr, 14.0, 16.0, 178.0, 56.0);
        cairo_rectangle(cr, w - 192.0, 16.0, 178.0, 56.0);
        cairo_rectangle(cr, 24.0, 96.0, w - 48.0, 74.0);
        cairo_fill(cr);

        cairo_set_source_rgb(cr, 0.0, 0.0, 0.5);
        cairo_set_line_width(cr, 2.0);
        cairo_rectangle(cr, 14.0, 16.0, 178.0, 56.0);
        cairo_rectangle(cr, w - 192.0, 16.0, 178.0, 56.0);
        cairo_rectangle(cr, 24.0, 96.0, w - 48.0, 74.0);
        cairo_stroke(cr);

        cairo_set_source_rgb(cr, 0.0, 0.0, 0.0);
        cairo_set_font(cr, crate::platform::mono_font_family(), 11.0, true);
        cairo_text(cr, 20.0, 36.0, &format!("OP A ({}): {:04X}h", op_a_lbl, op_a_v));
        cairo_text(cr, 20.0, 56.0, &format!("Bin: {:016b}", op_a_v));
        cairo_text(cr, w - 186.0, 36.0, &format!("OP B ({}): {:04X}h", op_b_lbl, op_b_v));
        cairo_text(cr, w - 186.0, 56.0, &format!("CX:{:04X} DX:{:04X}", cx, dx));

        cairo_text(
            cr,
            36.0,
            118.0,
            &format!(
                "ALU [{}] => {:04X}h ({}) | IP:{:04X}h",
                mnem, res_v, res_v as i16, app.cpu.regs.ip
            ),
        );
        cairo_text(
            cr,
            36.0,
            140.0,
            &format!("Result Bin: {:016b}", res_v),
        );
        cairo_text(
            cr,
            36.0,
            160.0,
            &format!(
                "FLAGS: {:04X}h  CF={} ZF={} SF={} OF={} PF={} AF={}",
                f,
                ((f & flag_masks::CF) != 0) as u8,
                ((f & flag_masks::ZF) != 0) as u8,
                ((f & flag_masks::SF) != 0) as u8,
                ((f & flag_masks::OF) != 0) as u8,
                ((f & flag_masks::PF) != 0) as u8,
                ((f & flag_masks::AF) != 0) as u8
            ),
        );
    });
    GFALSE
}

unsafe extern "C" fn on_var_poke(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| {
        if let (Some((seg, off)), Some(val)) = (
            parse_seg_off(&get_entry_text(app.aux.vars_addr_entry)),
            parse_hex_u16(&get_entry_text(app.aux.vars_val_entry)),
        ) {
            app.cpu.write_mem8(seg, off, val as u8);
            app.refresh_all();
        }
    });
}

unsafe extern "C" fn on_mem_refresh(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| app.refresh_all());
}

unsafe extern "C" fn on_mem_poke(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| {
        if let (Some((seg, off)), Some(val)) = (
            parse_seg_off(&get_entry_text(app.aux.mem_poke_addr)),
            parse_hex_u16(&get_entry_text(app.aux.mem_poke_val)),
        ) {
            app.cpu.write_mem8(seg, off, val as u8);
            app.refresh_all();
        }
    });
}

unsafe extern "C" fn on_mem_preset(_w: *mut GtkWidget, data: gpointer) {
    let idx = data as usize;
    let (seg, off) = match idx {
        0 => ("0000", "0000"), // IVT
        1 => ("0040", "0000"), // BDA
        2 => ("0700", "0100"), // COM
        3 => ("A000", "0000"), // VGA
        4 => ("B800", "0000"), // CGA
        _ => ("F000", "0000"), // BIOS
    };
    with_app_mut(|app| {
        set_entry_text(app.aux.mem_seg_entry, seg);
        set_entry_text(app.aux.mem_off_entry, off);
        app.refresh_all();
    });
}

unsafe extern "C" fn on_debug_cmd(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| {
        let cmd = get_entry_text(app.aux.debug_cmd_entry);
        let syms = app
            .last_asm
            .as_ref()
            .map(|r| r.symbols.as_slice())
            .unwrap_or(&[]);
        let out = execute_debug_command_with_symbols(&mut app.cpu, &cmd, Some(syms));
        app.aux.debug_history.push_str(&format!("-{}\n{}\n", cmd, out));
        set_text_view_text(app.aux.debug_log_tv, &app.aux.debug_history);
        set_entry_text(app.aux.debug_cmd_entry, "");
        app.refresh_all();
    });
}

unsafe extern "C" fn on_cond_apply(_w: *mut GtkWidget, _data: gpointer) {
    with_app_mut(|app| {
        let enabled = gtk_toggle_button_get_active(app.aux.cond_enabled_cb) != 0;
        let expr = get_entry_text(app.aux.cond_entry);
        app.cpu.stop_condition.enabled = enabled;
        app.cpu.stop_condition.expression = expr.clone();
        set_label_text(
            app.aux.cond_status_lbl,
            &if enabled {
                format!("Condition Active: {}", expr)
            } else {
                "Condition: Disabled".into()
            },
        );
    });
}

fn first_addr_for_line(asm: &AssemblerResult, line_1based: usize) -> Option<usize> {
    asm.addr_to_line
        .iter()
        .filter(|(_, &ln)| ln == line_1based)
        .map(|(&addr, _)| addr as usize)
        .min()
}

unsafe extern "C" fn on_stack_draw(
    widget: *mut GtkWidget,
    cr: *mut cairo_t,
    _data: gpointer,
) -> gboolean {
    let w = gtk_widget_get_allocated_width(widget).max(320) as f64;
    let h = gtk_widget_get_allocated_height(widget).max(300) as f64;

    // White sunken interior
    cairo_set_source_rgb(cr, 1.0, 1.0, 1.0);
    cairo_rectangle(cr, 0.0, 0.0, w, h);
    cairo_fill(cr);

    // Win95 column header bar
    let hdr_h = 22.0;
    cairo_set_source_rgb(cr, 0.83, 0.82, 0.78);
    cairo_rectangle(cr, 0.0, 0.0, w, hdr_h);
    cairo_fill(cr);
    cairo_set_source_rgb(cr, 0.5, 0.5, 0.5);
    cairo_set_line_width(cr, 1.0);
    cairo_move_to(cr, 0.0, hdr_h - 0.5);
    cairo_line_to(cr, w, hdr_h - 0.5);
    cairo_stroke(cr);

    cairo_select_font_face(cr, cstr(crate::platform::mono_font_family()).as_ptr(), 0, 1);
    cairo_set_font_size(cr, 11.0);
    cairo_set_source_rgb(cr, 0.0, 0.0, 0.0);
    cairo_move_to(cr, 8.0, 15.0);
    cairo_show_text(cr, cstr("SS:OFF     HEX     DEC     ASCII").as_ptr());

    cairo_select_font_face(cr, cstr(crate::platform::mono_font_family()).as_ptr(), 0, 0);
    cairo_set_font_size(cr, 11.5);

    with_app(|app| {
        let ss = app.cpu.regs.ss;
        let sp = app.cpu.regs.sp;
        let bp = app.cpu.regs.bp;
        let row_h = 18.0;

        for i in 0..16u16 {
            let y = hdr_h + (i as f64) * row_h;
            let off = sp.wrapping_add(i * 2);
            let val = app.cpu.read_mem16(ss, off);
            let is_sp = i == 0;
            let is_bp = !is_sp && off == bp;

            if is_sp {
                // Classic Win95 active highlight (navy + white text)
                cairo_set_source_rgb(cr, 0.0, 0.0, 0.5);
                cairo_rectangle(cr, 0.0, y, w, row_h);
                cairo_fill(cr);
            } else if is_bp {
                cairo_set_source_rgb(cr, 0.86, 0.91, 1.0);
                cairo_rectangle(cr, 0.0, y, w, row_h);
                cairo_fill(cr);
            } else if i % 2 == 1 {
                cairo_set_source_rgb(cr, 0.965, 0.965, 0.95);
                cairo_rectangle(cr, 0.0, y, w, row_h);
                cairo_fill(cr);
            }

            // Subtle row divider
            cairo_set_source_rgb(cr, 0.88, 0.88, 0.86);
            cairo_move_to(cr, 0.0, y + row_h - 0.5);
            cairo_line_to(cr, w, y + row_h - 0.5);
            cairo_stroke(cr);

            let hi = (val >> 8) as u8;
            let lo = (val & 0xFF) as u8;
            let c1 = if (0x20..=0x7E).contains(&hi) { hi as char } else { '.' };
            let c2 = if (0x20..=0x7E).contains(&lo) { lo as char } else { '.' };
            let tag = if is_sp {
                " <SP"
            } else if is_bp {
                " <BP"
            } else {
                ""
            };
            let line = format!(
                "{:04X}:{:04X}  {:04X}h  {:5}   '{}{}'{}",
                ss, off, val, val, c1, c2, tag
            );

            if is_sp {
                cairo_set_source_rgb(cr, 1.0, 1.0, 1.0);
            } else {
                cairo_set_source_rgb(cr, 0.0, 0.0, 0.0);
            }
            cairo_move_to(cr, 8.0, y + 13.5);
            cairo_show_text(cr, cstr(&line).as_ptr());
        }
    });
    GFALSE
}

unsafe extern "C" fn on_orig_draw(
    widget: *mut GtkWidget,
    cr: *mut cairo_t,
    _data: gpointer,
) -> gboolean {
    let w = gtk_widget_get_allocated_width(widget).max(460) as f64;
    let h = gtk_widget_get_allocated_height(widget).max(320) as f64;
    let gutter_w = 50.0;
    let row_h = 18.0;

    // White editor surface + Win95 left gutter
    cairo_set_source_rgb(cr, 1.0, 1.0, 1.0);
    cairo_rectangle(cr, 0.0, 0.0, w, h);
    cairo_fill(cr);

    cairo_set_source_rgb(cr, 0.83, 0.82, 0.78);
    cairo_rectangle(cr, 0.0, 0.0, gutter_w, h);
    cairo_fill(cr);

    cairo_set_source_rgb(cr, 0.5, 0.5, 0.5);
    cairo_set_line_width(cr, 1.0);
    cairo_move_to(cr, gutter_w - 0.5, 0.0);
    cairo_line_to(cr, gutter_w - 0.5, h);
    cairo_stroke(cr);

    cairo_select_font_face(cr, cstr(crate::platform::mono_font_family()).as_ptr(), 0, 0);
    cairo_set_font_size(cr, 12.0);

    with_app(|app| {
        let cur_phys = phys_addr(app.cpu.regs.cs, app.cpu.regs.ip) as u32;
        let active_line = app
            .last_asm
            .as_ref()
            .and_then(|r| r.addr_to_line.get(&cur_phys).copied());

        for (idx, line) in app.last_source.lines().enumerate() {
            let ln = idx + 1;
            let y = (idx as f64) * row_h;
            let line_addr = app
                .last_asm
                .as_ref()
                .and_then(|r| first_addr_for_line(r, ln));
            let is_bp = line_addr.map_or(false, |a| app.cpu.breakpoints.contains(&a));
            let is_active = active_line == Some(ln);

            if is_active {
                // Classic emu8086 active instruction highlight (yellow + navy outline)
                cairo_set_source_rgb(cr, 1.0, 1.0, 0.58);
                cairo_rectangle(cr, gutter_w, y, w - gutter_w, row_h);
                cairo_fill(cr);
                cairo_set_source_rgb(cr, 0.0, 0.0, 0.55);
                cairo_set_line_width(cr, 1.0);
                cairo_rectangle(cr, gutter_w + 0.5, y + 0.5, w - gutter_w - 1.0, row_h - 1.0);
                cairo_stroke(cr);
            } else if is_bp {
                // Soft red highlight for breakpointed source line
                cairo_set_source_rgb(cr, 1.0, 0.89, 0.89);
                cairo_rectangle(cr, gutter_w, y, w - gutter_w, row_h);
                cairo_fill(cr);
            }

            // Red breakpoint dot in left gutter
            if is_bp {
                cairo_set_source_rgb(cr, 0.82, 0.08, 0.08);
                cairo_arc(cr, 10.0, y + row_h * 0.5, 4.5, 0.0, 6.2832);
                cairo_fill(cr);
            }

            // Active execution arrow in gutter
            if is_active {
                cairo_set_source_rgb(cr, 0.0, 0.0, 0.6);
                cairo_move_to(cr, 16.0, y + 4.5);
                cairo_line_to(cr, 22.0, y + 9.0);
                cairo_line_to(cr, 16.0, y + 13.5);
                cairo_fill(cr);
            }

            // Right-aligned line number in gutter
            let ln_txt = format!("{:3}", ln);
            if is_bp {
                cairo_set_source_rgb(cr, 0.75, 0.0, 0.0);
            } else if is_active {
                cairo_set_source_rgb(cr, 0.0, 0.0, 0.55);
            } else {
                cairo_set_source_rgb(cr, 0.28, 0.28, 0.28);
            }
            cairo_move_to(cr, 23.0, y + 13.5);
            cairo_show_text(cr, cstr(&ln_txt).as_ptr());

            // Source text
            cairo_set_source_rgb(cr, 0.0, 0.0, 0.0);
            cairo_move_to(cr, gutter_w + 8.0, y + 13.5);
            cairo_show_text(cr, cstr(line).as_ptr());
        }
    });
    GFALSE
}

unsafe extern "C" fn on_orig_click(
    _widget: *mut GtkWidget,
    ev: *mut GdkEventButton,
    _data: gpointer,
) -> gboolean {
    let ln = (((*ev).y / 18.0) as usize) + 1;
    with_app_mut(|app| {
        if let Some(addr) = app.last_asm.as_ref().and_then(|r| first_addr_for_line(r, ln)) {
            if app.cpu.breakpoints.contains(&addr) {
                app.cpu.breakpoints.remove(&addr);
            } else {
                app.cpu.breakpoints.insert(addr);
            }
            gtk_widget_queue_draw(app.aux.orig_canvas);
            gtk_widget_queue_draw(app.emu_win.disasm_canvas);
        }
    });
    GTRUE
}
