//! Main Native Win95 IDE Window: `frmMain`
//! Title: "emu8086 - assembler and microprocessor emulator 4.08"
//! Includes: Win95 MenuBar, Cairo-icon Toolbar, Monospace Code Editor,
//! Compiler Output pane, Status Bar, and Win95 Open/Minimized Windows Taskbar Strip.

use crate::gui::gtk_ffi::*;
use crate::gui::win95_theme::Win95Window;
use crate::gui::{with_app, with_app_mut};

pub const DEFAULT_SOURCE: &str = r#"name "hello"
org 100h

mov ah, 09h
mov dx, offset msg
int 21h

mov ax, 1234h
mov bx, 0056h
add ax, bx

mov ah, 4Ch
mov al, 0
int 21h

msg db 'Hello from Native Rust Win95 emu8086 v4.08!$'
"#;

pub const EXAMPLES: [(&str, &str); 8] = [
    ("Hello World (INT 21h)", DEFAULT_SOURCE),
    (
        "LED Display Counter",
        "#start=led_display.exe#\nname \"led\"\norg 100h\nmov ax, 408\nout 199, ax\nmov ax, -123\nout 199, ax\nhlt\n",
    ),
    (
        "Traffic Lights",
        "#start=traffic_lights.exe#\nname \"traffic\"\norg 100h\nmov ax, 0249h\nout 4, ax\nhlt\n",
    ),
    (
        "Stepper Motor",
        "#start=stepper_motor.exe#\nname \"stepper\"\norg 100h\nmov al, 01h\nout 7, al\nmov al, 03h\nout 7, al\nmov al, 02h\nout 7, al\nhlt\n",
    ),
    (
        "Thermometer Heater",
        "#start=thermometer.exe#\nname \"thermo\"\norg 100h\nmov al, 1\nout 127, al\nin al, 125\nhlt\n",
    ),
    (
        "Robot Maze",
        "#start=robot.exe#\nname \"robot\"\norg 100h\nmov al, 1\nout 9, al\nhlt\n",
    ),
    (
        "Printer Output",
        "#start=printer.exe#\nname \"printer\"\norg 100h\nmov al, 'O'\nout 130, al\nmov al, 'K'\nout 130, al\nhlt\n",
    ),
    (
        "VGA Mode 13h Pixel",
        "#start=vga_state.exe#\nname \"vga\"\norg 100h\nmov ax, 0013h\nint 10h\nmov ax, 0A000h\nmov es, ax\nmov di, 32100\nmov byte ptr es:[di], 14\nhlt\n",
    ),
];

pub struct MainWindow {
    pub win: Win95Window,
    pub new_tmpl_win: Win95Window,
    pub find_win: Win95Window,
    pub find_entry: *mut GtkWidget,
    pub replace_entry: *mut GtkWidget,
    pub find_case_cb: *mut GtkWidget,
    pub goto_entry: *mut GtkWidget,
    pub find_status_lbl: *mut GtkWidget,
    pub recent_menu: *mut GtkWidget,
    pub editor_tv: *mut GtkWidget,
    pub line_num_tv: *mut GtkWidget,
    pub output_tv: *mut GtkWidget,
    pub status_lbl: *mut GtkWidget,
    pub taskbar_box: *mut GtkWidget,
}

impl MainWindow {
    pub unsafe fn new(on_state_change: fn()) -> Self {
        let win = Win95Window::new(
            "main",
            "emu8086 - assembler and microprocessor emulator",
            960,
            660,
            true,
            Some(on_state_change),
        );

        // 1. Menu Bar
        let menubar = gtk_menu_bar_new();
        let recent_menu = Self::build_menus(menubar);
        gtk_box_pack_start(win.content_box, menubar, GFALSE, GFALSE, 0);

        // 2. Clean Win95 Toolbar (core actions only; secondary tools live in Tools menu)
        let tb = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 3);
        add_class(tb, "win95-toolbar");
        let btns = [
            ("New", 0usize, "Create a new 8086 source file (choose template)"),
            ("Open", 1, "Open an existing .asm source file"),
            ("Save", 2, "Save current source code to disk"),
            ("Compile", 3, "Assemble source code without opening emulator"),
            ("Emulate", 5, "Assemble and launch the 8086 emulator"),
            ("ASCII Table", 8, "Open IBM PC CP437 / ASCII character table"),
        ];
        for (lbl, id, tip) in btns {
            let b = Self::icon_button(lbl, id);
            gtk_widget_set_tooltip_text(b, cstr(tip).as_ptr());
            gtk_box_pack_start(tb, b, GFALSE, GFALSE, 1);
            connect_signal(
                b,
                "clicked",
                std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                    on_main_toolbar,
                ),
                id as gpointer,
            );
        }
        gtk_box_pack_start(win.content_box, tb, GFALSE, GFALSE, 0);

        // 3. Monospace Source Code Editor + Right-side Line Number Gutter
        let editor_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
        add_class(editor_row, "win95-sunken");

        let sw_ed = gtk_scrolled_window_new(std::ptr::null_mut(), std::ptr::null_mut());
        gtk_scrolled_window_set_policy(sw_ed, GTK_POLICY_AUTOMATIC, GTK_POLICY_AUTOMATIC);
        let editor_tv = gtk_text_view_new();
        gtk_text_view_set_monospace(editor_tv, GTRUE);
        gtk_text_view_set_editable(editor_tv, GTRUE);
        gtk_text_view_set_wrap_mode(editor_tv, GTK_WRAP_NONE);
        gtk_text_view_set_left_margin(editor_tv, 4);
        gtk_text_view_set_right_margin(editor_tv, 4);
        let editor_buf = gtk_text_view_get_buffer(editor_tv);
        init_syntax_tags(editor_buf);
        set_text_view_text(editor_tv, DEFAULT_SOURCE);
        apply_syntax_highlighting(editor_buf);
        let vadj = gtk_scrolled_window_get_vadjustment(sw_ed);
        let sw_ln = gtk_scrolled_window_new(std::ptr::null_mut(), vadj);
        gtk_scrolled_window_set_policy(sw_ln, GTK_POLICY_NEVER, GTK_POLICY_EXTERNAL);
        gtk_widget_set_size_request(sw_ln, 44, -1);
        add_class(sw_ln, "win95-gutter-wrap");
        let line_num_tv = gtk_text_view_new();
        add_class(line_num_tv, "win95-gutter");
        gtk_text_view_set_monospace(line_num_tv, GTRUE);
        gtk_text_view_set_editable(line_num_tv, GFALSE);
        gtk_text_view_set_cursor_visible(line_num_tv, GFALSE);
        gtk_widget_set_can_focus(line_num_tv, GFALSE);
        gtk_text_view_set_wrap_mode(line_num_tv, GTK_WRAP_NONE);
        gtk_text_view_set_justification(line_num_tv, GTK_JUSTIFY_RIGHT);
        gtk_text_view_set_left_margin(line_num_tv, 4);
        gtk_text_view_set_right_margin(line_num_tv, 6);
        init_gutter_tags(gtk_text_view_get_buffer(line_num_tv));
        update_line_numbers(line_num_tv, DEFAULT_SOURCE, &[]);
        gtk_container_add(sw_ln, line_num_tv);

        // Left: line numbers gutter, Right: source code editor
        gtk_box_pack_start(editor_row, sw_ln, GFALSE, GFALSE, 0);
        gtk_container_add(sw_ed, editor_tv);
        gtk_box_pack_start(editor_row, sw_ed, GTRUE, GTRUE, 0);

        connect_signal(
            editor_buf,
            "changed",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkTextBuffer, gpointer), GCallback>(
                on_editor_buffer_changed,
            ),
            std::ptr::null_mut(),
        );
        connect_signal(
            editor_buf,
            "mark-set",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkTextBuffer, *const GtkTextIter, *mut libc::c_void, gpointer),
                GCallback,
            >(on_editor_mark_set),
            std::ptr::null_mut(),
        );
        connect_signal(
            editor_tv,
            "key-press-event",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkWidget, *mut GdkEventKey, gpointer) -> gboolean,
                GCallback,
            >(on_editor_key_press),
            std::ptr::null_mut(),
        );
        gtk_box_pack_start(win.content_box, editor_row, GTRUE, GTRUE, 2);

        // 4. Compiler Output Pane
        let sw_out = gtk_scrolled_window_new(std::ptr::null_mut(), std::ptr::null_mut());
        gtk_scrolled_window_set_policy(sw_out, GTK_POLICY_AUTOMATIC, GTK_POLICY_AUTOMATIC);
        add_class(sw_out, "win95-sunken");
        gtk_widget_set_size_request(sw_out, 400, 100);
        let output_tv = gtk_text_view_new();
        gtk_text_view_set_monospace(output_tv, GTRUE);
        gtk_text_view_set_editable(output_tv, GFALSE);
        let ready_msg = format!(
            "emu8086-native v{} (v4.08 parity) Win95 IDE ready.\n",
            env!("CARGO_PKG_VERSION")
        );
        set_text_view_text(output_tv, &ready_msg);
        gtk_container_add(sw_out, output_tv);
        gtk_box_pack_start(win.content_box, sw_out, GFALSE, GFALSE, 2);

        // 5. Status Bar
        let status_lbl = new_label("Ready | Pure Rust Native Win95 GUI (Zero WebKit)");
        add_class(status_lbl, "win95-status");
        gtk_label_set_xalign(status_lbl, 0.0);
        gtk_box_pack_start(win.content_box, status_lbl, GFALSE, GFALSE, 1);

        // 6. Win95 Open/Minimized Windows Taskbar Strip
        let taskbar_box = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 3);
        add_class(taskbar_box, "win95-taskbar");
        gtk_box_pack_start(win.content_box, taskbar_box, GFALSE, GFALSE, 1);

        // 7. Win95 "New - Choose Template" chooser window
        let new_tmpl_win = Win95Window::new(
            "new_template",
            "New - Choose Template",
            360,
            250,
            false,
            None,
        );
        let tmpl_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 5);
        gtk_container_set_border_width(tmpl_box, 10);
        let tmpl_hdr = new_label("Select a template for the new 8086 source file:");
        gtk_label_set_xalign(tmpl_hdr, 0.0);
        gtk_box_pack_start(tmpl_box, tmpl_hdr, GFALSE, GFALSE, 2);

        let templates = [
            ("COM template  (org 100h - simple .com)", 100usize),
            ("EXE template  (data/code segments - .exe)", 101),
            ("BIN template  (#make_bin# - raw binary)", 102),
            ("BOOT template (#make_boot# - org 7C00h)", 103),
            ("Empty workspace  (blank file)", 104),
        ];
        for (lbl, cmd_id) in templates {
            let b = new_button(lbl);
            gtk_box_pack_start(tmpl_box, b, GFALSE, GFALSE, 1);
            connect_signal(
                b,
                "clicked",
                std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                    on_new_template_pick,
                ),
                cmd_id as gpointer,
            );
        }
        let btn_cancel = new_button("Cancel");
        gtk_box_pack_start(tmpl_box, btn_cancel, GFALSE, GFALSE, 6);
        connect_signal(
            btn_cancel,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_new_template_pick,
            ),
            0 as gpointer,
        );
        gtk_box_pack_start(new_tmpl_win.content_box, tmpl_box, GTRUE, GTRUE, 0);

        // 8. Find / Replace / Go to Line dialog
        let find_win = Win95Window::new(
            "find_replace",
            "Find / Replace / Go to Line",
            400,
            210,
            false,
            Some(on_state_change),
        );
        let fg = gtk_grid_new();
        gtk_grid_set_row_spacing(fg, 5);
        gtk_grid_set_column_spacing(fg, 6);
        gtk_container_set_border_width(fg, 8);
        let find_entry = gtk_entry_new();
        gtk_widget_set_hexpand(find_entry, GTRUE);
        let replace_entry = gtk_entry_new();
        gtk_widget_set_hexpand(replace_entry, GTRUE);
        let find_case_cb = gtk_check_button_new_with_label(cstr("Match case").as_ptr());
        let goto_entry = gtk_entry_new();
        gtk_entry_set_width_chars(goto_entry, 8);
        let btn_find_next = new_button("Find Next (F3)");
        let btn_replace_all = new_button("Replace All");
        let btn_goto = new_button("Go to Line");
        let find_status_lbl = new_label("Ready");
        add_class(find_status_lbl, "win95-status");
        gtk_label_set_xalign(find_status_lbl, 0.0);

        gtk_grid_attach(fg, new_label("Find:"), 0, 0, 1, 1);
        gtk_grid_attach(fg, find_entry, 1, 0, 2, 1);
        gtk_grid_attach(fg, btn_find_next, 3, 0, 1, 1);
        gtk_grid_attach(fg, new_label("Replace:"), 0, 1, 1, 1);
        gtk_grid_attach(fg, replace_entry, 1, 1, 2, 1);
        gtk_grid_attach(fg, btn_replace_all, 3, 1, 1, 1);
        gtk_grid_attach(fg, find_case_cb, 1, 2, 2, 1);
        gtk_grid_attach(fg, new_label("Line #:"), 0, 3, 1, 1);
        gtk_grid_attach(fg, goto_entry, 1, 3, 2, 1);
        gtk_grid_attach(fg, btn_goto, 3, 3, 1, 1);
        gtk_box_pack_start(find_win.content_box, fg, GTRUE, GTRUE, 2);
        gtk_box_pack_start(find_win.content_box, find_status_lbl, GFALSE, GFALSE, 2);

        connect_signal(
            btn_find_next,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_find_next_clicked,
            ),
            std::ptr::null_mut(),
        );
        connect_signal(
            find_entry,
            "activate",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_find_next_clicked,
            ),
            std::ptr::null_mut(),
        );
        connect_signal(
            btn_replace_all,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_replace_all_clicked,
            ),
            std::ptr::null_mut(),
        );
        connect_signal(
            btn_goto,
            "clicked",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_goto_line_clicked,
            ),
            std::ptr::null_mut(),
        );

        let mw = Self {
            win,
            new_tmpl_win,
            find_win,
            find_entry,
            replace_entry,
            find_case_cb,
            goto_entry,
            find_status_lbl,
            recent_menu,
            editor_tv,
            line_num_tv,
            output_tv,
            status_lbl,
            taskbar_box,
        };
        mw.rebuild_recent_menu(&crate::platform::AppConfig::load().recent_files);
        mw
    }

    unsafe fn icon_button(label: &str, icon_id: usize) -> *mut GtkWidget {
        let b = gtk_button_new();
        let hbox = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
        gtk_widget_set_halign(hbox, 3); // GTK_ALIGN_CENTER
        gtk_widget_set_valign(hbox, 3);
        let da = gtk_drawing_area_new();
        gtk_widget_set_size_request(da, 14, 14);
        gtk_widget_set_valign(da, 3);
        connect_signal(
            da,
            "draw",
            std::mem::transmute::<
                unsafe extern "C" fn(*mut GtkWidget, *mut cairo_t, gpointer) -> gboolean,
                GCallback,
            >(draw_toolbar_icon),
            icon_id as gpointer,
        );
        let lbl = new_label(label);
        gtk_widget_set_valign(lbl, 3);
        gtk_box_pack_start(hbox, da, GFALSE, GFALSE, 1);
        gtk_box_pack_start(hbox, lbl, GFALSE, GFALSE, 1);
        gtk_container_add(b, hbox);
        b
    }

    unsafe fn build_menus(menubar: *mut GtkWidget) -> *mut GtkWidget {
        // File menu
        let m_file = new_menu_item("File");
        let sub_file = gtk_menu_new();
        let f_items = [
            ("New COM (.com)", 100usize),
            ("New EXE (.exe)", 101),
            ("New BIN (.bin)", 102),
            ("New Boot Sector", 103),
            ("Open .asm... (Ctrl+O)", 1),
            ("Save .asm... (Ctrl+S)", 2),
            ("Export to HTML...", 30),
            ("Print...", 31),
            ("Set Output Directory...", 32),
        ];
        for (lbl, cmd) in f_items {
            let it = new_menu_item(lbl);
            gtk_menu_shell_append(sub_file, it);
            connect_signal(
                it,
                "activate",
                std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                    on_main_menu_cmd,
                ),
                cmd as gpointer,
            );
        }
        // Recent Files submenu
        let recent_root = new_menu_item("Recent Files");
        let recent_sub = gtk_menu_new();
        gtk_menu_item_set_submenu(recent_root, recent_sub);
        gtk_menu_shell_append(sub_file, recent_root);

        // Examples submenu (external discovered files + built-in fallback)
        let ex_root = new_menu_item("Examples");
        let ex_sub = gtk_menu_new();
        let disk_examples = crate::platform::discover_example_files();
        if disk_examples.is_empty() {
            for (idx, (name, _)) in EXAMPLES.iter().enumerate() {
                let it = new_menu_item(name);
                gtk_menu_shell_append(ex_sub, it);
                connect_signal(
                    it,
                    "activate",
                    std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                        on_load_example,
                    ),
                    idx as gpointer,
                );
            }
        } else {
            for (idx, (name, _)) in disk_examples.iter().enumerate() {
                let it = new_menu_item(name);
                gtk_menu_shell_append(ex_sub, it);
                connect_signal(
                    it,
                    "activate",
                    std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                        on_load_disk_example,
                    ),
                    idx as gpointer,
                );
            }
        }
        gtk_menu_item_set_submenu(ex_root, ex_sub);
        gtk_menu_shell_append(sub_file, ex_root);

        let it_exit = new_menu_item("Exit");
        gtk_menu_shell_append(sub_file, it_exit);
        connect_signal(
            it_exit,
            "activate",
            std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                on_main_menu_cmd,
            ),
            99 as gpointer,
        );

        gtk_menu_item_set_submenu(m_file, sub_file);
        gtk_menu_shell_append(menubar, m_file);

        // Edit / Run / Tools / Help menus
        let other = [
            (
                "Edit",
                vec![
                    ("Find... (Ctrl+F)", 40usize),
                    ("Find Next (F3)", 41),
                    ("Replace... (Ctrl+H)", 40),
                    ("Go to Line... (Ctrl+G)", 42),
                    ("Comment Block (Ctrl+/)", 43),
                    ("Uncomment Block (Ctrl+W)", 44),
                ],
            ),
            (
                "Run",
                vec![
                    ("Compile Only", 3usize),
                    ("Compile & Emulate (F5)", 5),
                    ("Compile with FASM", 50),
                    ("Assemble All in Directory...", 51),
                    ("Open Emulator Window", 4),
                    ("Open Screen (80x25)", 20),
                ],
            ),
            (
                "Tools",
                vec![
                    ("ASCII Table (CP437)", 8),
                    ("Calculator", 6),
                    ("Base Convertor", 7),
                    ("Options", 9),
                ],
            ),
            (
                "Help",
                vec![
                    ("Documentation & 8086 Reference (F1)", 11),
                    ("About emu8086", 10),
                ],
            ),
        ];
        for (title, items) in other {
            let root = new_menu_item(title);
            let sub = gtk_menu_new();
            for (lbl, cmd) in items {
                let it = new_menu_item(lbl);
                gtk_menu_shell_append(sub, it);
                connect_signal(
                    it,
                    "activate",
                    std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                        on_main_menu_cmd,
                    ),
                    cmd as gpointer,
                );
            }
            gtk_menu_item_set_submenu(root, sub);
            gtk_menu_shell_append(menubar, root);
        }
        recent_sub
    }

    pub unsafe fn rebuild_recent_menu(&self, recent: &[String]) {
        let children = gtk_container_get_children(self.recent_menu);
        let mut cur = children;
        while !cur.is_null() {
            let w = (*cur).data as *mut GtkWidget;
            gtk_container_remove(self.recent_menu, w);
            cur = (*cur).next;
        }
        if !children.is_null() {
            g_list_free(children);
        }
        if recent.is_empty() {
            let it = new_menu_item("(empty)");
            gtk_widget_set_sensitive(it, GFALSE);
            gtk_menu_shell_append(self.recent_menu, it);
        } else {
            for (idx, path) in recent.iter().enumerate() {
                let it = new_menu_item(path);
                gtk_menu_shell_append(self.recent_menu, it);
                connect_signal(
                    it,
                    "activate",
                    std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                        on_open_recent,
                    ),
                    idx as gpointer,
                );
            }
        }
        gtk_widget_show_all(self.recent_menu);
    }

    pub unsafe fn rebuild_taskbar(&self, windows: &[&Win95Window]) {
        let children = gtk_container_get_children(self.taskbar_box);
        let mut cur = children;
        while !cur.is_null() {
            let w = (*cur).data as *mut GtkWidget;
            gtk_container_remove(self.taskbar_box, w);
            cur = (*cur).next;
        }
        if !children.is_null() {
            g_list_free(children);
        }

        let lbl = new_label("Windows:");
        gtk_box_pack_start(self.taskbar_box, lbl, GFALSE, GFALSE, 2);

        for (idx, w) in windows.iter().enumerate() {
            if w.is_visible() || w.is_minimized() {
                let tag = if w.is_minimized() {
                    format!("[min] {}", w.id)
                } else {
                    w.id.clone()
                };
                let b = new_button(&tag);
                gtk_box_pack_start(self.taskbar_box, b, GFALSE, GFALSE, 1);
                connect_signal(
                    b,
                    "clicked",
                    std::mem::transmute::<unsafe extern "C" fn(*mut GtkWidget, gpointer), GCallback>(
                        on_taskbar_restore,
                    ),
                    idx as gpointer,
                );
            }
        }
        gtk_widget_show_all(self.taskbar_box);
    }
}

unsafe extern "C" fn draw_toolbar_icon(
    widget: *mut GtkWidget,
    cr: *mut cairo_t,
    data: gpointer,
) -> gboolean {
    let w = gtk_widget_get_allocated_width(widget).max(14) as f64;
    let h = gtk_widget_get_allocated_height(widget).max(14) as f64;
    cairo_save(cr);
    cairo_translate(cr, ((w - 14.0) / 2.0).max(0.0), ((h - 14.0) / 2.0).max(0.0));

    let id = data as usize;
    cairo_set_line_width(cr, 1.0);
    match id {
        // 0: New (Win95 blank page with folded corner)
        0 => {
            cairo_set_source_rgb(cr, 1.0, 1.0, 1.0);
            cairo_move_to(cr, 2.5, 1.5);
            cairo_line_to(cr, 8.5, 1.5);
            cairo_line_to(cr, 11.5, 4.5);
            cairo_line_to(cr, 11.5, 12.5);
            cairo_line_to(cr, 2.5, 12.5);
            cairo_line_to(cr, 2.5, 1.5);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.78, 0.78, 0.82);
            cairo_move_to(cr, 8.5, 1.5);
            cairo_line_to(cr, 8.5, 4.5);
            cairo_line_to(cr, 11.5, 4.5);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.2, 0.2, 0.25);
            cairo_move_to(cr, 2.5, 1.5);
            cairo_line_to(cr, 8.5, 1.5);
            cairo_line_to(cr, 11.5, 4.5);
            cairo_line_to(cr, 11.5, 12.5);
            cairo_line_to(cr, 2.5, 12.5);
            cairo_line_to(cr, 2.5, 1.5);
            cairo_stroke(cr);
        }
        // 1: Open (Win95 golden folder)
        1 => {
            cairo_set_source_rgb(cr, 0.86, 0.68, 0.18);
            cairo_rectangle(cr, 1.5, 2.5, 4.8, 2.2);
            cairo_rectangle(cr, 1.5, 4.2, 11.0, 7.8);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.98, 0.84, 0.35);
            cairo_rectangle(cr, 2.5, 5.5, 9.0, 5.5);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.45, 0.34, 0.08);
            cairo_rectangle(cr, 1.5, 4.2, 11.0, 7.8);
            cairo_stroke(cr);
        }
        // 2: Save (Win95 3.5" navy floppy disk)
        2 => {
            cairo_set_source_rgb(cr, 0.08, 0.22, 0.62);
            cairo_rectangle(cr, 1.5, 1.5, 11.0, 11.0);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.78, 0.8, 0.84);
            cairo_rectangle(cr, 3.8, 1.8, 6.2, 4.0);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.08, 0.22, 0.62);
            cairo_rectangle(cr, 7.6, 2.4, 1.4, 2.6);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 1.0, 1.0, 1.0);
            cairo_rectangle(cr, 3.2, 7.2, 7.6, 4.6);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.1, 0.1, 0.15);
            cairo_rectangle(cr, 1.5, 1.5, 11.0, 11.0);
            cairo_stroke(cr);
        }
        // 3: Compile (green build gear)
        3 => {
            cairo_set_source_rgb(cr, 0.12, 0.56, 0.18);
            cairo_arc(cr, 7.0, 7.0, 4.2, 0.0, 6.2832);
            cairo_fill(cr);
            for (tx, ty) in [
                (6.0, 1.2), (6.0, 10.8), (1.2, 6.0), (10.8, 6.0),
                (2.4, 2.4), (9.6, 2.4), (2.4, 9.6), (9.6, 9.6),
            ] {
                cairo_rectangle(cr, tx, ty, 2.0, 2.0);
            }
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.88, 0.88, 0.88);
            cairo_arc(cr, 7.0, 7.0, 2.0, 0.0, 6.2832);
            cairo_fill(cr);
        }
        // 4 | 5: Emulate (8086 CPU chip + green run arrow)
        4 | 5 => {
            cairo_set_source_rgb(cr, 0.18, 0.22, 0.35);
            cairo_rectangle(cr, 2.5, 2.5, 9.0, 9.0);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.45, 0.45, 0.5);
            for p in [3.8, 6.4, 9.0] {
                cairo_rectangle(cr, 0.8, p, 1.7, 1.1);
                cairo_rectangle(cr, 11.5, p, 1.7, 1.1);
            }
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.25, 0.85, 0.35);
            cairo_move_to(cr, 5.2, 4.3);
            cairo_line_to(cr, 9.8, 7.0);
            cairo_line_to(cr, 5.2, 9.7);
            cairo_fill(cr);
        }
        // 8: ASCII Table (Win95 character grid)
        8 => {
            cairo_set_source_rgb(cr, 1.0, 1.0, 1.0);
            cairo_rectangle(cr, 1.5, 1.5, 11.0, 11.0);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.0, 0.0, 0.55);
            cairo_rectangle(cr, 1.5, 1.5, 11.0, 3.0);
            cairo_fill(cr);
            cairo_set_source_rgb(cr, 0.25, 0.25, 0.3);
            cairo_rectangle(cr, 1.5, 1.5, 11.0, 11.0);
            cairo_stroke(cr);
            cairo_move_to(cr, 5.2, 4.5);
            cairo_line_to(cr, 5.2, 12.5);
            cairo_move_to(cr, 8.8, 4.5);
            cairo_line_to(cr, 8.8, 12.5);
            cairo_move_to(cr, 1.5, 7.2);
            cairo_line_to(cr, 12.5, 7.2);
            cairo_move_to(cr, 1.5, 9.8);
            cairo_line_to(cr, 12.5, 9.8);
            cairo_stroke(cr);
        }
        _ => {
            cairo_set_source_rgb(cr, 0.35, 0.35, 0.45);
            cairo_rectangle(cr, 2.5, 2.5, 9.0, 9.0);
            cairo_fill(cr);
        }
    }
    cairo_restore(cr);
    GFALSE
}

unsafe extern "C" fn on_main_toolbar(_w: *mut GtkWidget, data: gpointer) {
    handle_main_cmd(data as usize);
}

unsafe extern "C" fn on_main_menu_cmd(_w: *mut GtkWidget, data: gpointer) {
    handle_main_cmd(data as usize);
}

unsafe extern "C" fn on_load_example(_w: *mut GtkWidget, data: gpointer) {
    let idx = data as usize;
    if let Some((_, src)) = EXAMPLES.get(idx) {
        with_app_mut(|app| {
            set_text_view_text(app.main_win.editor_tv, src);
            set_label_text(app.main_win.status_lbl, &format!("Loaded example #{}", idx + 1));
        });
    }
}

unsafe extern "C" fn on_load_disk_example(_w: *mut GtkWidget, data: gpointer) {
    let idx = data as usize;
    let files = crate::platform::discover_example_files();
    if let Some((name, path)) = files.get(idx) {
        if let Ok(content) = std::fs::read_to_string(path) {
            with_app_mut(|app| {
                app.current_file = Some(path.to_string_lossy().into_owned());
                set_text_view_text(app.main_win.editor_tv, &content);
                set_label_text(app.main_win.status_lbl, &format!("Loaded example: {}", name));
            });
        }
    }
}

unsafe extern "C" fn on_open_recent(_w: *mut GtkWidget, data: gpointer) {
    let idx = data as usize;
    with_app_mut(|app| {
        if let Some(path) = app.config.recent_files.get(idx).cloned() {
            match std::fs::read_to_string(&path) {
                Ok(content) => {
                    app.current_file = Some(path.clone());
                    app.config.push_recent(&path);
                    let _ = app.config.save();
                    app.main_win.rebuild_recent_menu(&app.config.recent_files);
                    set_text_view_text(app.main_win.editor_tv, &content);
                    set_label_text(app.main_win.status_lbl, &format!("Opened: {}", path));
                }
                Err(e) => show_error_dialog(
                    app.main_win.win.window,
                    "Open Recent Error",
                    &format!("{}: {}", path, e),
                ),
            }
        }
    });
}

unsafe extern "C" fn on_taskbar_restore(_w: *mut GtkWidget, data: gpointer) {
    let idx = data as usize;
    with_app_mut(|app| {
        app.present_window_by_index(idx);
    });
}

unsafe extern "C" fn on_new_template_pick(_w: *mut GtkWidget, data: gpointer) {
    let cmd = data as usize;
    with_app_mut(|app| {
        app.main_win.new_tmpl_win.hide();
    });
    if cmd != 0 {
        handle_main_cmd(cmd);
    }
}

unsafe fn handle_main_cmd(cmd: usize) {
    with_app_mut(|app| match cmd {
        0 => app.main_win.new_tmpl_win.present(),
        100 => {
            set_text_view_text(app.main_win.editor_tv, "org 100h\n\nmov ax, 1\nret\n");
            set_label_text(app.main_win.status_lbl, "New: COM template (org 100h)");
        }
        101 => {
            set_text_view_text(
                app.main_win.editor_tv,
                "data segment\n    msg db 'Hello EXE!$'\nends\n\ncode segment\nstart:\n    mov ax, data\n    mov ds, ax\n\n    mov ah, 4Ch\n    int 21h\nends\nend start\n",
            );
            set_label_text(app.main_win.status_lbl, "New: EXE template");
        }
        102 => {
            set_text_view_text(app.main_win.editor_tv, "#make_bin#\norg 0\n\nmov ax, 1234h\nhlt\n");
            set_label_text(app.main_win.status_lbl, "New: BIN template");
        }
        103 => {
            set_text_view_text(
                app.main_win.editor_tv,
                "#make_boot#\norg 7C00h\n\nmov ax, 0E41h\nint 10h\nhlt\n",
            );
            set_label_text(app.main_win.status_lbl, "New: BOOT template (org 7C00h)");
        }
        104 => {
            set_text_view_text(app.main_win.editor_tv, "");
            set_label_text(app.main_win.status_lbl, "New: Empty workspace");
        }
        1 => {
            let dlg = gtk_file_chooser_dialog_new(
                cstr("Open Assembly File").as_ptr(),
                app.main_win.win.window,
                GTK_FILE_CHOOSER_ACTION_OPEN,
                cstr("Cancel").as_ptr(),
                GTK_RESPONSE_CANCEL,
                cstr("Open").as_ptr(),
                GTK_RESPONSE_ACCEPT,
                std::ptr::null::<libc::c_char>(),
            );
            if gtk_dialog_run(dlg) == GTK_RESPONSE_ACCEPT {
                let p = gtk_file_chooser_get_filename(dlg);
                if !p.is_null() {
                    let path = std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned();
                    g_free(p as gpointer);
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        app.current_file = Some(path.clone());
                        app.config.push_recent(&path);
                        let _ = app.config.save();
                        app.main_win.rebuild_recent_menu(&app.config.recent_files);
                        set_text_view_text(app.main_win.editor_tv, &content);
                        set_label_text(app.main_win.status_lbl, &format!("Opened: {}", path));
                    }
                }
            }
            gtk_widget_destroy(dlg);
        }
        2 => {
            let dlg = gtk_file_chooser_dialog_new(
                cstr("Save Assembly File").as_ptr(),
                app.main_win.win.window,
                GTK_FILE_CHOOSER_ACTION_SAVE,
                cstr("Cancel").as_ptr(),
                GTK_RESPONSE_CANCEL,
                cstr("Save").as_ptr(),
                GTK_RESPONSE_ACCEPT,
                std::ptr::null::<libc::c_char>(),
            );
            if gtk_dialog_run(dlg) == GTK_RESPONSE_ACCEPT {
                let p = gtk_file_chooser_get_filename(dlg);
                if !p.is_null() {
                    let path = std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned();
                    g_free(p as gpointer);
                    let src = get_text_view_text(app.main_win.editor_tv);
                    if std::fs::write(&path, src).is_ok() {
                        app.current_file = Some(path.clone());
                        app.config.push_recent(&path);
                        let _ = app.config.save();
                        app.main_win.rebuild_recent_menu(&app.config.recent_files);
                        set_label_text(app.main_win.status_lbl, &format!("Saved: {}", path));
                    }
                }
            }
            gtk_widget_destroy(dlg);
        }
        30 => {
            let dlg = gtk_file_chooser_dialog_new(
                cstr("Export Syntax-Highlighted HTML").as_ptr(),
                app.main_win.win.window,
                GTK_FILE_CHOOSER_ACTION_SAVE,
                cstr("Cancel").as_ptr(),
                GTK_RESPONSE_CANCEL,
                cstr("Export").as_ptr(),
                GTK_RESPONSE_ACCEPT,
                std::ptr::null::<libc::c_char>(),
            );
            if gtk_dialog_run(dlg) == GTK_RESPONSE_ACCEPT {
                let p = gtk_file_chooser_get_filename(dlg);
                if !p.is_null() {
                    let mut path = std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned();
                    g_free(p as gpointer);
                    if !path.ends_with(".html") && !path.ends_with(".htm") {
                        path.push_str(".html");
                    }
                    let src = get_text_view_text(app.main_win.editor_tv);
                    let title = app.current_file.as_deref().unwrap_or("emu8086_source.asm");
                    let html = crate::gui::editor_ops::export_source_to_html(&src, title);
                    match std::fs::write(&path, html) {
                        Ok(()) => set_label_text(
                            app.main_win.status_lbl,
                            &format!("Exported HTML: {}", path),
                        ),
                        Err(e) => show_error_dialog(
                            app.main_win.win.window,
                            "HTML Export Error",
                            &e.to_string(),
                        ),
                    }
                }
            }
            gtk_widget_destroy(dlg);
        }
        31 => run_print_source(app.main_win.win.window, app.main_win.editor_tv),
        32 => {
            let dlg = gtk_file_chooser_dialog_new(
                cstr("Select Output Directory").as_ptr(),
                app.main_win.win.window,
                GTK_FILE_CHOOSER_ACTION_SELECT_FOLDER,
                cstr("Cancel").as_ptr(),
                GTK_RESPONSE_CANCEL,
                cstr("Select").as_ptr(),
                GTK_RESPONSE_ACCEPT,
                std::ptr::null::<libc::c_char>(),
            );
            if gtk_dialog_run(dlg) == GTK_RESPONSE_ACCEPT {
                let p = gtk_file_chooser_get_filename(dlg);
                if !p.is_null() {
                    let path = std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned();
                    g_free(p as gpointer);
                    app.config.output_dir = path.clone();
                    let _ = app.config.save();
                    set_entry_text(app.tools.opt_output_entry, &path);
                    set_label_text(
                        app.main_win.status_lbl,
                        &format!("Output Dir set: {}", path),
                    );
                }
            }
            gtk_widget_destroy(dlg);
        }
        40 => {
            app.main_win.find_win.present();
            gtk_widget_grab_focus(app.main_win.find_entry);
        }
        41 => perform_find_next(app),
        42 => {
            app.main_win.find_win.present();
            gtk_widget_grab_focus(app.main_win.goto_entry);
        }
        43 => apply_comment_block(app, true),
        44 => apply_comment_block(app, false),
        50 => app.compile_with_fasm(true),
        51 => {
            let dlg = gtk_file_chooser_dialog_new(
                cstr("Assemble All .asm Files in Directory").as_ptr(),
                app.main_win.win.window,
                GTK_FILE_CHOOSER_ACTION_SELECT_FOLDER,
                cstr("Cancel").as_ptr(),
                GTK_RESPONSE_CANCEL,
                cstr("Assemble All").as_ptr(),
                GTK_RESPONSE_ACCEPT,
                std::ptr::null::<libc::c_char>(),
            );
            if gtk_dialog_run(dlg) == GTK_RESPONSE_ACCEPT {
                let p = gtk_file_chooser_get_filename(dlg);
                if !p.is_null() {
                    let dir = std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned();
                    g_free(p as gpointer);
                    match crate::gui::editor_ops::batch_assemble_dir(std::path::Path::new(&dir)) {
                        Ok(report) => {
                            let ok_cnt = report.iter().filter(|r| r.1).count();
                            let mut txt = format!(
                                "Batch Assemble [{}]: {}/{} OK\n",
                                dir,
                                ok_cnt,
                                report.len()
                            );
                            for (name, ok, bytes, detail) in &report {
                                txt.push_str(&format!(
                                    "  [{}] {:<28} {:>6} B  {}\n",
                                    if *ok { "OK" } else { "ERR" },
                                    name,
                                    bytes,
                                    detail
                                ));
                            }
                            set_text_view_text(app.main_win.output_tv, &txt);
                            set_label_text(
                                app.main_win.status_lbl,
                                &format!("Batch: {}/{} compiled", ok_cnt, report.len()),
                            );
                        }
                        Err(e) => show_error_dialog(app.main_win.win.window, "Batch Error", &e),
                    }
                }
            }
            gtk_widget_destroy(dlg);
        }
        3 => {
            app.compile_current(false);
        }
        4 => {
            app.emu_win.win.present();
            app.refresh_all();
        }
        5 => {
            app.compile_current(true);
        }
        6 => app.tools.evaluator.present(),
        7 => app.tools.convertor.present(),
        8 => app.tools.ascii_win.present(),
        9 => app.tools.options_win.present(),
        10 => app.tools.about_win.present(),
        11 => app.help_win.win.present(),
        20 => app.screen_win.win.present(),
        99 => gtk_main_quit(),
        _ => {}
    });
}

const REGISTERS_8086: &[&str] = &[
    "AX", "BX", "CX", "DX", "AL", "AH", "BL", "BH", "CL", "CH", "DL", "DH",
    "SI", "DI", "BP", "SP", "IP", "CS", "DS", "ES", "SS", "FLAGS",
];

const INSTRUCTIONS_8086: &[&str] = &[
    "MOV", "XCHG", "PUSH", "POP", "PUSHF", "POPF", "PUSHA", "POPA", "LEA", "LDS", "LES",
    "IN", "OUT", "XLAT", "LAHF", "SAHF",
    "ADD", "ADC", "SUB", "SBB", "INC", "DEC", "NEG", "CMP", "MUL", "IMUL", "DIV", "IDIV",
    "CBW", "CWD", "DAA", "DAS", "AAA", "AAS", "AAM", "AAD",
    "AND", "OR", "XOR", "NOT", "TEST", "SHL", "SAL", "SHR", "SAR", "ROL", "ROR", "RCL", "RCR",
    "JMP", "CALL", "RET", "RETF", "IRET", "INT", "INTO", "HLT", "NOP", "WAIT", "LOCK",
    "JE", "JZ", "JNE", "JNZ", "JL", "JNGE", "JLE", "JNG", "JG", "JNLE", "JGE", "JNL",
    "JB", "JNAE", "JC", "JBE", "JNA", "JA", "JNBE", "JAE", "JNB", "JNC",
    "JS", "JNS", "JO", "JNO", "JP", "JPE", "JNP", "JPO", "JCXZ",
    "LOOP", "LOOPE", "LOOPZ", "LOOPNE", "LOOPNZ",
    "REP", "REPE", "REPZ", "REPNE", "REPNZ",
    "MOVSB", "MOVSW", "CMPSB", "CMPSW", "SCASB", "SCASW", "LODSB", "LODSW", "STOSB", "STOSW",
    "CLC", "STC", "CMC", "CLD", "STD", "CLI", "STI",
    "ORG", "DB", "DW", "DD", "DUP", "EQU", "PROC", "ENDP", "MACRO", "ENDM",
    "SEGMENT", "ENDS", "END", "OFFSET", "BYTE", "WORD", "PTR", "NAME", "INCLUDE",
];

pub fn tokenize_8086_for_highlight(src: &str) -> Vec<(usize, usize, &'static str)> {
    let chars: Vec<char> = src.chars().collect();
    let n = chars.len();
    let mut out = Vec::new();
    let mut i = 0;

    while i < n {
        let ch = chars[i];

        // Comment: ';' to end of line
        if ch == ';' {
            let start = i;
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            out.push((start, i, "comment"));
            continue;
        }

        // String literal: '...' or "..."
        if ch == '\'' || ch == '"' {
            let quote = ch;
            let start = i;
            i += 1;
            while i < n && chars[i] != quote && chars[i] != '\n' {
                i += 1;
            }
            if i < n && chars[i] == quote {
                i += 1;
            }
            out.push((start, i, "str"));
            continue;
        }

        // Number / hex literal
        if ch.is_ascii_digit() {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push((start, i, "num"));
            continue;
        }

        // Identifier: instruction, directive, or register
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().map(|c| c.to_ascii_uppercase()).collect();
            if REGISTERS_8086.contains(&word.as_str()) {
                out.push((start, i, "reg"));
            } else if INSTRUCTIONS_8086.contains(&word.as_str()) {
                out.push((start, i, "inst"));
            }
            continue;
        }

        i += 1;
    }

    out
}

unsafe fn init_syntax_tags(buf: *mut GtkTextBuffer) {
    let fg = cstr("foreground");
    for (name, color) in [
        ("inst", "#0000CC"),
        ("reg", "#880000"),
        ("num", "#007755"),
        ("str", "#AA5500"),
        ("comment", "#666666"),
    ] {
        let cname = cstr(name);
        let ccol = cstr(color);
        gtk_text_buffer_create_tag(
            buf,
            cname.as_ptr(),
            fg.as_ptr(),
            ccol.as_ptr(),
            std::ptr::null::<libc::c_char>(),
        );
    }
    let cname = cstr("err");
    let c_ul = cstr("underline");
    let c_bg = cstr("background");
    let c_bg_val = cstr("#FFE4E4");
    gtk_text_buffer_create_tag(
        buf,
        cname.as_ptr(),
        c_ul.as_ptr(),
        PANGO_UNDERLINE_ERROR,
        c_bg.as_ptr(),
        c_bg_val.as_ptr(),
        std::ptr::null::<libc::c_char>(),
    );
}

unsafe fn init_gutter_tags(buf: *mut GtkTextBuffer) {
    let cname = cstr("err_line");
    let c_fg = cstr("foreground");
    let c_fg_val = cstr("#CC0000");
    let c_bg = cstr("background");
    let c_bg_val = cstr("#FFE4E4");
    gtk_text_buffer_create_tag(
        buf,
        cname.as_ptr(),
        c_fg.as_ptr(),
        c_fg_val.as_ptr(),
        c_bg.as_ptr(),
        c_bg_val.as_ptr(),
        std::ptr::null::<libc::c_char>(),
    );
}

pub fn line_char_range(src: &str, line_1based: usize) -> Option<(usize, usize)> {
    if line_1based == 0 {
        return None;
    }
    let mut cur_line = 1usize;
    let mut line_start = 0usize;
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    while i < chars.len() && cur_line < line_1based {
        if chars[i] == '\n' {
            cur_line += 1;
            line_start = i + 1;
        }
        i += 1;
    }
    if cur_line != line_1based {
        return None;
    }
    let mut line_end = line_start;
    while line_end < chars.len() && chars[line_end] != '\n' {
        line_end += 1;
    }
    let mut trim_start = line_start;
    while trim_start < line_end && chars[trim_start].is_ascii_whitespace() {
        trim_start += 1;
    }
    if trim_start < line_end {
        Some((trim_start, line_end))
    } else if line_start < line_end {
        Some((line_start, line_end))
    } else {
        None
    }
}

unsafe fn apply_error_highlights(
    buf: *mut GtkTextBuffer,
    src: &str,
    error_lines: &[usize],
) {
    let mut s_iter = GtkTextIter::default();
    let mut e_iter = GtkTextIter::default();
    let ctag = cstr("err");
    for &ln in error_lines {
        if let Some((s, e)) = line_char_range(src, ln) {
            gtk_text_buffer_get_iter_at_offset(buf, &mut s_iter, s as libc::c_int);
            gtk_text_buffer_get_iter_at_offset(buf, &mut e_iter, e as libc::c_int);
            gtk_text_buffer_apply_tag_by_name(buf, ctag.as_ptr(), &s_iter, &e_iter);
        }
    }
}

unsafe fn update_line_numbers(tv: *mut GtkWidget, src: &str, error_lines: &[usize]) {
    let line_count = src.bytes().filter(|&b| b == b'\n').count() + 1;
    let mut text = String::with_capacity(line_count * 5);
    for n in 1..=line_count {
        if n > 1 {
            text.push('\n');
        }
        text.push_str(&n.to_string());
    }
    set_text_view_text(tv, &text);
    if !error_lines.is_empty() {
        let buf = gtk_text_view_get_buffer(tv);
        let ctag = cstr("err_line");
        let mut s_iter = GtkTextIter::default();
        let mut e_iter = GtkTextIter::default();
        for &ln in error_lines {
            if let Some((s, e)) = line_char_range(&text, ln) {
                gtk_text_buffer_get_iter_at_offset(buf, &mut s_iter, s as libc::c_int);
                gtk_text_buffer_get_iter_at_offset(buf, &mut e_iter, e as libc::c_int);
                gtk_text_buffer_apply_tag_by_name(buf, ctag.as_ptr(), &s_iter, &e_iter);
            }
        }
    }
}

unsafe fn apply_syntax_highlighting(buf: *mut GtkTextBuffer) {
    let mut start = GtkTextIter::default();
    let mut end = GtkTextIter::default();
    gtk_text_buffer_get_start_iter(buf, &mut start);
    gtk_text_buffer_get_end_iter(buf, &mut end);
    gtk_text_buffer_remove_all_tags(buf, &start, &end);

    let p = gtk_text_buffer_get_text(buf, &start, &end, GFALSE);
    if p.is_null() {
        return;
    }
    let src = std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned();
    g_free(p as gpointer);

    let spans = tokenize_8086_for_highlight(&src);
    let mut s_iter = GtkTextIter::default();
    let mut e_iter = GtkTextIter::default();
    for (s, e, tag) in spans {
        gtk_text_buffer_get_iter_at_offset(buf, &mut s_iter, s as libc::c_int);
        gtk_text_buffer_get_iter_at_offset(buf, &mut e_iter, e as libc::c_int);
        let ctag = cstr(tag);
        gtk_text_buffer_apply_tag_by_name(buf, ctag.as_ptr(), &s_iter, &e_iter);
    }
}

thread_local! {
    static LAST_CURSOR_LINE: std::cell::Cell<usize> = const { std::cell::Cell::new(1) };
}

unsafe fn current_cursor_line(buf: *mut GtkTextBuffer) -> usize {
    let mark = gtk_text_buffer_get_insert(buf);
    if mark.is_null() {
        return 0;
    }
    let mut iter = GtkTextIter::default();
    gtk_text_buffer_get_iter_at_mark(buf, &mut iter, mark);
    (gtk_text_iter_get_line(&iter).max(0) as usize) + 1
}

/// Filter out errors on the line currently being edited so diagnostics only
/// appear once the user finishes the line and moves to another line.
pub fn filter_inactive_line_errors<T>(items: &[T], cursor_line: usize, line_of: impl Fn(&T) -> usize) -> Vec<&T> {
    items.iter().filter(|e| line_of(e) != cursor_line).collect()
}

unsafe fn run_live_editor_check(buf: *mut GtkTextBuffer) {
    let cursor_line = current_cursor_line(buf);
    LAST_CURSOR_LINE.with(|c| c.set(cursor_line));

    with_app_mut(|app| {
        if app.config.syntax_highlighting {
            apply_syntax_highlighting(buf);
        } else {
            let mut s = GtkTextIter::default();
            let mut e = GtkTextIter::default();
            gtk_text_buffer_get_start_iter(buf, &mut s);
            gtk_text_buffer_get_end_iter(buf, &mut e);
            gtk_text_buffer_remove_all_tags(buf, &s, &e);
        }
        let src = get_text_view_text(app.main_win.editor_tv);
        let res = crate::assembler::assemble(&src);
        let visible_errors = filter_inactive_line_errors(&res.errors, cursor_line, |e| e.line);
        let err_lines: Vec<usize> = visible_errors.iter().map(|e| e.line).collect();
        update_line_numbers(app.main_win.line_num_tv, &src, &err_lines);

        if visible_errors.is_empty() {
            if res.ok {
                set_label_text(
                    app.main_win.status_lbl,
                    &format!("Live Check: OK ({} bytes) | Ready", res.binary.len()),
                );
                set_text_view_text(
                    app.main_win.output_tv,
                    &format!(
                        "Live Check: OK ({} bytes). Ready to compile/emulate.\n",
                        res.binary.len()
                    ),
                );
            } else {
                set_label_text(
                    app.main_win.status_lbl,
                    &format!("Editing line {}... | Press Enter or move line to validate", cursor_line),
                );
            }
        } else if let Some(first) = visible_errors.first() {
            apply_error_highlights(buf, &src, &err_lines);
            set_label_text(
                app.main_win.status_lbl,
                &format!(
                    "Live Diagnostic [{} err]: Line {}: {}",
                    visible_errors.len(),
                    first.line,
                    first.message
                ),
            );
            let mut diag = String::new();
            for err in &visible_errors {
                diag.push_str(&format!(
                    "Line {}: [{}] {}\n",
                    err.line, err.severity, err.message
                ));
            }
            set_text_view_text(app.main_win.output_tv, &diag);
        }
    });
}

unsafe extern "C" fn on_editor_buffer_changed(buf: *mut GtkTextBuffer, _data: gpointer) {
    run_live_editor_check(buf);
}

unsafe fn perform_find_next(app: &crate::gui::NativeGuiApp) {
    let needle = get_entry_text(app.main_win.find_entry);
    if needle.is_empty() {
        app.main_win.find_win.present();
        gtk_widget_grab_focus(app.main_win.find_entry);
        return;
    }
    let case_sensitive = gtk_toggle_button_get_active(app.main_win.find_case_cb) != 0;
    let src = get_text_view_text(app.main_win.editor_tv);
    let buf = gtk_text_view_get_buffer(app.main_win.editor_tv);
    let mut from_char = 0usize;
    let mark = gtk_text_buffer_get_insert(buf);
    if !mark.is_null() {
        let mut iter = GtkTextIter::default();
        gtk_text_buffer_get_iter_at_mark(buf, &mut iter, mark);
        from_char = (gtk_text_iter_get_offset(&iter).max(0) as usize).saturating_add(1);
    }
    if let Some((start_c, end_c)) =
        crate::gui::editor_ops::find_next_char_range(&src, &needle, from_char, case_sensitive)
    {
        let mut s_it = GtkTextIter::default();
        let mut e_it = GtkTextIter::default();
        gtk_text_buffer_get_iter_at_offset(buf, &mut s_it, start_c as libc::c_int);
        gtk_text_buffer_get_iter_at_offset(buf, &mut e_it, end_c as libc::c_int);
        gtk_text_buffer_select_range(buf, &e_it, &s_it);
        gtk_text_view_scroll_to_iter(app.main_win.editor_tv, &mut s_it, 0.1, GFALSE, 0.0, 0.0);
        set_label_text(app.main_win.find_status_lbl, &format!("Found at char {}", start_c));
    } else {
        set_label_text(app.main_win.find_status_lbl, "Not found");
    }
}

unsafe fn apply_comment_block(app: &crate::gui::NativeGuiApp, add_comment: bool) {
    let buf = gtk_text_view_get_buffer(app.main_win.editor_tv);
    let mut s_it = GtkTextIter::default();
    let mut e_it = GtkTextIter::default();
    let (l0, l1) = if gtk_text_buffer_get_selection_bounds(buf, &mut s_it, &mut e_it) != 0 {
        (
            gtk_text_iter_get_line(&s_it).max(0) as usize,
            gtk_text_iter_get_line(&e_it).max(0) as usize,
        )
    } else {
        let cur = current_cursor_line(buf).saturating_sub(1);
        (cur, cur)
    };
    let src = get_text_view_text(app.main_win.editor_tv);
    let updated = crate::gui::editor_ops::comment_lines(&src, l0, l1, add_comment);
    set_text_view_text(app.main_win.editor_tv, &updated);
}

unsafe extern "C" fn on_find_next_clicked(_w: *mut GtkWidget, _data: gpointer) {
    with_app(|app| perform_find_next(app));
}

unsafe extern "C" fn on_replace_all_clicked(_w: *mut GtkWidget, _data: gpointer) {
    with_app(|app| {
        let needle = get_entry_text(app.main_win.find_entry);
        let repl = get_entry_text(app.main_win.replace_entry);
        let case_sensitive = gtk_toggle_button_get_active(app.main_win.find_case_cb) != 0;
        let src = get_text_view_text(app.main_win.editor_tv);
        let (updated, count) =
            crate::gui::editor_ops::replace_all_text(&src, &needle, &repl, case_sensitive);
        if count > 0 {
            set_text_view_text(app.main_win.editor_tv, &updated);
        }
        set_label_text(
            app.main_win.find_status_lbl,
            &format!("Replaced {} occurrence(s)", count),
        );
    });
}

unsafe extern "C" fn on_goto_line_clicked(_w: *mut GtkWidget, _data: gpointer) {
    with_app(|app| {
        let raw = get_entry_text(app.main_win.goto_entry);
        if let Ok(line1) = raw.trim().parse::<usize>() {
            let line0 = line1.saturating_sub(1) as libc::c_int;
            let buf = gtk_text_view_get_buffer(app.main_win.editor_tv);
            let mut it = GtkTextIter::default();
            gtk_text_buffer_get_iter_at_line(buf, &mut it, line0);
            gtk_text_buffer_select_range(buf, &it, &it);
            gtk_text_view_scroll_to_iter(app.main_win.editor_tv, &mut it, 0.1, GFALSE, 0.0, 0.0);
            gtk_widget_grab_focus(app.main_win.editor_tv);
            set_label_text(app.main_win.find_status_lbl, &format!("Moved to line {}", line1));
        } else {
            set_label_text(app.main_win.find_status_lbl, "Enter a valid line number");
        }
    });
}

unsafe extern "C" fn on_print_draw_page(
    _op: *mut libc::c_void,
    ctx: *mut libc::c_void,
    page_nr: libc::c_int,
    data: gpointer,
) {
    let lines = &*(data as *const Vec<String>);
    let cr = gtk_print_context_get_cairo_context(ctx);
    let page_h = gtk_print_context_get_height(ctx).max(400.0);
    let line_h = 13.0;
    let lines_per_page = ((page_h - 36.0) / line_h).max(1.0) as usize;
    let start = (page_nr as usize) * lines_per_page;
    let end = (start + lines_per_page).min(lines.len());

    cairo_set_source_rgb(cr, 0.0, 0.0, 0.0);
    cairo_set_font(cr, crate::platform::mono_font_family(), 10.0, false);
    for (idx, line) in lines[start..end].iter().enumerate() {
        let y = 24.0 + (idx as f64) * line_h;
        cairo_text(cr, 24.0, y, &format!("{:>4}  {}", start + idx + 1, line));
    }
}

unsafe fn run_print_source(parent: *mut GtkWindow, editor_tv: *mut GtkWidget) {
    let src = get_text_view_text(editor_tv);
    let lines: Box<Vec<String>> = Box::new(src.lines().map(|l| l.to_string()).collect());
    let op = gtk_print_operation_new();
    if op.is_null() {
        return;
    }
    gtk_print_operation_set_job_name(op, cstr("emu8086 Assembly Source").as_ptr());
    let pages = ((lines.len().max(1) + 54) / 55) as libc::c_int;
    gtk_print_operation_set_n_pages(op, pages);
    let raw = Box::into_raw(lines);
    connect_signal(
        op,
        "draw-page",
        std::mem::transmute::<
            unsafe extern "C" fn(*mut libc::c_void, *mut libc::c_void, libc::c_int, gpointer),
            GCallback,
        >(on_print_draw_page),
        raw as gpointer,
    );
    let _ = gtk_print_operation_run(
        op,
        GTK_PRINT_OPERATION_ACTION_PRINT_DIALOG,
        parent,
        std::ptr::null_mut(),
    );
    drop(Box::from_raw(raw));
}

unsafe extern "C" fn on_editor_key_press(
    _widget: *mut GtkWidget,
    ev: *mut GdkEventKey,
    _data: gpointer,
) -> gboolean {
    let kv = (*ev).keyval;
    let st = (*ev).state;
    // GDK_KEY_F1 = 0xFFBE -> open context-sensitive 8086 Help for word under cursor
    if kv == 0xFFBE {
        with_app(|app| {
            let buf = gtk_text_view_get_buffer(app.main_win.editor_tv);
            let src = get_text_view_text(app.main_win.editor_tv);
            let mark = gtk_text_buffer_get_insert(buf);
            let mut word = String::new();
            if !mark.is_null() {
                let mut iter = GtkTextIter::default();
                gtk_text_buffer_get_iter_at_mark(buf, &mut iter, mark);
                let off = gtk_text_iter_get_offset(&iter).max(0) as usize;
                let chars: Vec<char> = src.chars().collect();
                let mut s = off.min(chars.len());
                while s > 0 && (chars[s - 1].is_ascii_alphanumeric() || chars[s - 1] == '_') {
                    s -= 1;
                }
                let mut e = off.min(chars.len());
                while e < chars.len() && (chars[e].is_ascii_alphanumeric() || chars[e] == '_') {
                    e += 1;
                }
                if s < e {
                    word = chars[s..e].iter().collect();
                }
            }
            app.help_win.open_with_query(&word);
        });
        return GTRUE;
    }
    // GDK_KEY_F3 = 0xFFC0 -> Find Next
    if kv == 0xFFC0 {
        with_app(|app| perform_find_next(app));
        return GTRUE;
    }
    // GDK_KEY_F5 = 0xFFC2 -> Compile & Emulate
    if kv == 0xFFC2 {
        handle_main_cmd(5);
        return GTRUE;
    }
    if crate::platform::is_primary_mod(st) {
        let lower = if (b'A' as u32..=b'Z' as u32).contains(&kv) {
            kv + 32
        } else {
            kv
        };
        match lower {
            0x66 | 0x68 => {
                // Ctrl/Cmd+F or H -> Find/Replace
                handle_main_cmd(40);
                return GTRUE;
            }
            0x67 => {
                // Ctrl/Cmd+G -> Go to Line
                handle_main_cmd(42);
                return GTRUE;
            }
            0x2F => {
                // Ctrl/Cmd+/ -> Comment Block
                handle_main_cmd(43);
                return GTRUE;
            }
            0x71 if (st & (1 << 2)) != 0 => {
                // Ctrl+Q (Control only, preserve Cmd+Q on macOS) -> Comment Block
                handle_main_cmd(43);
                return GTRUE;
            }
            0x77 => {
                // Ctrl/Cmd+W -> Uncomment Block
                handle_main_cmd(44);
                return GTRUE;
            }
            0x73 => {
                // Ctrl/Cmd+S -> Save
                handle_main_cmd(2);
                return GTRUE;
            }
            0x6F => {
                // Ctrl/Cmd+O -> Open
                handle_main_cmd(1);
                return GTRUE;
            }
            _ => {}
        }
    }
    GFALSE
}

unsafe extern "C" fn on_editor_mark_set(
    buf: *mut GtkTextBuffer,
    _loc: *const GtkTextIter,
    mark: *mut libc::c_void,
    _data: gpointer,
) {
    if mark != gtk_text_buffer_get_insert(buf) {
        return;
    }
    let cur_line = current_cursor_line(buf);
    let prev_line = LAST_CURSOR_LINE.with(|c| c.get());
    if cur_line != prev_line {
        run_live_editor_check(buf);
    }
}

#[cfg(test)]
mod tests {
    use super::{filter_inactive_line_errors, line_char_range};

    #[test]
    fn line_char_range_finds_trimmed_span() {
        let src = "org 100h\n  mov ax, bad_sym\nhlt\n";
        assert_eq!(line_char_range(src, 1), Some((0, 8)));
        assert_eq!(line_char_range(src, 2), Some((11, 26)));
        assert_eq!(line_char_range(src, 3), Some((27, 30)));
        assert_eq!(line_char_range(src, 0), None);
        assert_eq!(line_char_range(src, 9), None);
    }

    #[test]
    fn suppresses_error_on_active_cursor_line() {
        let errs = vec![(2usize, "err2"), (5usize, "err5")];
        // While typing on line 2, line 2 error is hidden; line 5 remains visible.
        let active2 = filter_inactive_line_errors(&errs, 2, |e| e.0);
        assert_eq!(active2, vec![&(5, "err5")]);
        // After moving down to line 3, line 2 error becomes visible.
        let active3 = filter_inactive_line_errors(&errs, 3, |e| e.0);
        assert_eq!(active3, vec![&(2, "err2"), &(5, "err5")]);
    }
}
