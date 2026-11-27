#![forbid(unsafe_code)]

use std::collections::HashSet;

use emu8086_core::cpu::Cpu8086;
use emu8086_core::types::{phys_addr, AluLastOp, EffectiveAddrPreview, StackTag};
use emu8086_smart::i18n::{t, Locale};
use rune::{col, el, row, text, Color, El, ScrollSpec, TextStyle};

fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color { r, g, b, a }
}

fn styled_text(s: impl Into<String>, size: f32, color: Color) -> El {
    text(s).font(TextStyle::new(size, 400.0)).color(color)
}

fn panel_card(title: &str, card_bg: Color, text_col: Color, body: El) -> El {
    col()
        .fill(card_bg)
        .radius(8.0)
        .padding(10.0)
        .gap(6.0)
        .min_h(0.0)
        .child(styled_text(title, 13.0, text_col))
        .child(body)
}

fn badge(label: &str, bg: Color, fg: Color) -> El {
    el().fill(bg)
        .radius(4.0)
        .padding(3.0)
        .child(styled_text(label, 10.0, fg))
}

/// Renders the live Effective Address (EA) breakdown for the current instruction.
pub fn render_effective_addr(
    preview: Option<&EffectiveAddrPreview>,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
    muted: Color,
) -> El {
    let body = match preview {
        Some(ea) => col()
            .gap(4.0)
            .child(styled_text(format!("Expr: {}", ea.expr), 12.0, text_col))
            .child(styled_text(
                format!(
                    "Addr: {:04X}:{:04X} -> 0x{:05X}",
                    ea.seg, ea.off, ea.phys
                ),
                11.0,
                muted,
            ))
            .child(styled_text(
                format!(
                    "Byte: 0x{:02X} ({})  Word: 0x{:04X} ({})",
                    ea.byte_val, ea.byte_val, ea.word_val, ea.word_val
                ),
                11.0,
                text_col,
            )),
        None => styled_text(
            match locale {
                Locale::Tr => "Etkin bellek adresi yok",
                Locale::En => "No effective memory address",
            },
            11.0,
            muted,
        ),
    };

    panel_card(t(locale, "effective_addr"), card_bg, text_col, body)
}

/// Renders the last ALU operation with operand values and flag transitions.
pub fn render_alu_explainer(
    op: &AluLastOp,
    flags: u16,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
) -> El {
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);
    let changed_bg = rgba(0.24, 0.56, 0.96, 0.25);
    let normal_bg = rgba(0.18, 0.20, 0.25, 0.8);
    let accent = rgba(0.45, 0.78, 1.0, 1.0);

    let flag_defs: [(&str, u16); 6] = [
        ("CF", 0x0001),
        ("PF", 0x0004),
        ("AF", 0x0010),
        ("ZF", 0x0040),
        ("SF", 0x0080),
        ("OF", 0x0800),
    ];

    let mut flags_row = row().gap(4.0);
    for (name, mask) in flag_defs {
        let now_set = (flags & mask) != 0;
        let before_set = (op.flags_before & mask) != 0;
        let changed = now_set != before_set;
        flags_row = flags_row.child(badge(
            &format!("{name}:{}", if now_set { 1 } else { 0 }),
            if changed { changed_bg } else { normal_bg },
            if changed { accent } else { muted },
        ));
    }

    let title = match locale {
        Locale::Tr => "ALU Açıklayıcı",
        Locale::En => "ALU Explainer",
    };

    let body = if op.mnemonic.is_empty() {
        col()
            .gap(4.0)
            .child(styled_text(
                match locale {
                    Locale::Tr => "Henüz ALU işlemi çalışmadı",
                    Locale::En => "No ALU operation recorded yet",
                },
                11.0,
                muted,
            ))
            .child(flags_row)
    } else {
        let width_fmt = |v: u16| {
            if op.is_word {
                format!("0x{v:04X}")
            } else {
                format!("0x{:02X}", v & 0xFF)
            }
        };

        col()
            .gap(5.0)
            .child(styled_text(
                format!(
                    "{}: {} ({}) , {} ({}) -> {}",
                    op.mnemonic,
                    op.op_a_name,
                    width_fmt(op.op_a_val),
                    op.op_b_name,
                    width_fmt(op.op_b_val),
                    width_fmt(op.result_val)
                ),
                11.0,
                text_col,
            ))
            .child(styled_text(&op.description, 10.0, muted))
            .child(flags_row)
    };

    panel_card(title, card_bg, text_col, body)
}

/// Renders SP, BP, and the top 8 stack words with `StackTag` badges (`CALL RET`, `INT RET`, `PUSH`).
pub fn render_stack_frames(
    cpu: &Cpu8086,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
    muted: Color,
) -> El {
    let ss = cpu.regs.ss;
    let sp = cpu.regs.sp;
    let bp = cpu.regs.bp;

    let mut list = col().gap(3.0).min_h(0.0).scroll(ScrollSpec::default());

    for i in 0..8u16 {
        let off = sp.wrapping_add(i.wrapping_mul(2));
        let lo_addr = phys_addr(ss, off);
        let hi_addr = phys_addr(ss, off.wrapping_add(1));
        let lo = cpu.ram.get(lo_addr).copied().unwrap_or(0) as u16;
        let hi = cpu.ram.get(hi_addr).copied().unwrap_or(0) as u16;
        let word = lo | (hi << 8);

        let mut item = row()
            .justify_between()
            .items_center()
            .gap(6.0)
            .child(styled_text(
                format!(
                    "{}{:04X}:{:04X}  0x{:04X}",
                    if i == 0 { ">" } else { " " },
                    ss,
                    off,
                    word
                ),
                11.0,
                if i == 0 { text_col } else { muted },
            ));

        if let Some(ann) = cpu.stack_annotations.get(&off) {
            let (tag_str, bg, fg) = match ann.tag {
                StackTag::CallReturn => (
                    "CALL RET",
                    rgba(0.24, 0.56, 0.96, 0.25),
                    rgba(0.55, 0.82, 1.0, 1.0),
                ),
                StackTag::IntReturn => (
                    "INT RET",
                    rgba(0.95, 0.35, 0.35, 0.25),
                    rgba(1.0, 0.62, 0.62, 1.0),
                ),
                StackTag::Push => (
                    "PUSH",
                    rgba(0.24, 0.78, 0.45, 0.25),
                    rgba(0.55, 0.95, 0.68, 1.0),
                ),
            };
            item = item.child(badge(tag_str, bg, fg));
        }

        list = list.child(item);
    }

    let body = col()
        .gap(5.0)
        .min_h(0.0)
        .child(styled_text(
            format!("SS:{ss:04X}  SP:{sp:04X}  BP:{bp:04X}"),
            11.0,
            muted,
        ))
        .child(list);

    panel_card(t(locale, "stack_frames"), card_bg, text_col, body)
}

/// Renders active memory watchpoints and highlights any triggered watchpoint address.
pub fn render_watchpoints(
    watchpoints: &HashSet<usize>,
    hit: Option<usize>,
    locale: Locale,
    card_bg: Color,
    text_col: Color,
) -> El {
    let muted = rgba(text_col.r, text_col.g, text_col.b, 0.65);
    let hit_bg = rgba(0.95, 0.30, 0.25, 0.28);
    let hit_fg = rgba(1.0, 0.65, 0.60, 1.0);

    let mut sorted: Vec<usize> = watchpoints.iter().copied().collect();
    sorted.sort_unstable();

    let body = if sorted.is_empty() {
        styled_text(
            match locale {
                Locale::Tr => "Aktif izleme noktası yok",
                Locale::En => "No active watchpoints",
            },
            11.0,
            muted,
        )
    } else {
        let mut list = col().gap(3.0).min_h(0.0).scroll(ScrollSpec::default());
        for addr in sorted {
            let is_hit = hit == Some(addr);
            let mut r = row().justify_between().items_center().child(styled_text(
                format!("0x{addr:05X}"),
                11.0,
                if is_hit { hit_fg } else { text_col },
            ));
            if is_hit {
                r = r.child(badge("HIT", hit_bg, hit_fg));
            }
            list = list.child(r);
        }
        list
    };

    panel_card(t(locale, "watchpoints"), card_bg, text_col, body)
}
