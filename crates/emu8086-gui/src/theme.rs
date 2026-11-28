//! Authentic Windows 95 theme, 3D bevel primitives, and crisp vector icons for egui.

use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, TextStyle, Vec2, Visuals};

pub const WIN95_BG: Color32 = Color32::from_rgb(0xC0, 0xC0, 0xC0);
pub const WIN95_FACE: Color32 = Color32::from_rgb(0xD4, 0xD0, 0xC8);
pub const WIN95_PRESSED: Color32 = Color32::from_rgb(0xB8, 0xB8, 0xB8);
pub const WIN95_WHITE: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const WIN95_SHADOW: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
pub const WIN95_DARK: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
pub const WIN95_NAVY: Color32 = Color32::from_rgb(0x00, 0x00, 0x80);
#[allow(dead_code)]
pub const WIN95_TITLE_END: Color32 = Color32::from_rgb(0x10, 0x84, 0xD0);
pub const WIN95_BLACK: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);

pub fn apply_win95_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::light();
    visuals.window_fill = WIN95_BG;
    visuals.panel_fill = WIN95_BG;
    visuals.faint_bg_color = Color32::from_rgb(0xF5, 0xF5, 0xFA);
    visuals.extreme_bg_color = WIN95_WHITE;
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;
    visuals.window_stroke = Stroke::new(1.0_f32, WIN95_DARK);
    visuals.selection.bg_fill = WIN95_NAVY;
    visuals.selection.stroke = Stroke::new(1.0_f32, WIN95_WHITE);
    visuals.text_cursor.stroke = Stroke::new(1.5_f32, WIN95_BLACK);

    visuals.widgets.noninteractive.bg_fill = WIN95_BG;
    visuals.widgets.noninteractive.weak_bg_fill = WIN95_BG;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, WIN95_BLACK);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, WIN95_SHADOW);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::ZERO;

    visuals.widgets.inactive.bg_fill = WIN95_BG;
    visuals.widgets.inactive.weak_bg_fill = WIN95_BG;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, WIN95_BLACK);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, WIN95_DARK);
    visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;

    visuals.widgets.hovered.bg_fill = WIN95_FACE;
    visuals.widgets.hovered.weak_bg_fill = WIN95_FACE;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, WIN95_BLACK);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, WIN95_NAVY);
    visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;

    visuals.widgets.active.bg_fill = WIN95_PRESSED;
    visuals.widgets.active.weak_bg_fill = WIN95_PRESSED;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, WIN95_BLACK);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, WIN95_DARK);
    visuals.widgets.active.corner_radius = CornerRadius::ZERO;

    visuals.widgets.open.bg_fill = WIN95_FACE;
    visuals.widgets.open.weak_bg_fill = WIN95_FACE;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, WIN95_BLACK);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, WIN95_DARK);
    visuals.widgets.open.corner_radius = CornerRadius::ZERO;

    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.text_styles.insert(TextStyle::Body, FontId::proportional(12.0));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(12.0));
        style.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.0));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(10.5));
        style.text_styles.insert(TextStyle::Heading, FontId::proportional(13.5));

        style.spacing.item_spacing = Vec2::new(5.0, 4.0);
        style.spacing.button_padding = Vec2::new(6.0, 2.5);
        style.spacing.window_margin = egui::Margin::same(6);
        style.spacing.scroll = egui::style::ScrollStyle::solid();
    });
}

/// Paints a true 2px Win95 sunken bevel (`#808080` top/left, `#FFFFFF` bottom/right)
/// around `add_contents`.
pub fn win95_sunken_frame<R>(
    ui: &mut egui::Ui,
    fill: Color32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let resp = egui::Frame::NONE
        .fill(fill)
        .inner_margin(egui::Margin::same(2))
        .show(ui, add_contents);

    let r = resp.response.rect;
    if ui.is_rect_visible(r) {
        let p = ui.painter();
        let outer_tl = Stroke::new(1.0_f32, WIN95_SHADOW);
        let inner_tl = Stroke::new(1.0_f32, WIN95_DARK);
        let outer_br = Stroke::new(1.0_f32, WIN95_WHITE);
        let inner_br = Stroke::new(1.0_f32, WIN95_FACE);

        p.line_segment([Pos2::new(r.min.x, r.min.y), Pos2::new(r.max.x, r.min.y)], outer_tl);
        p.line_segment([Pos2::new(r.min.x, r.min.y), Pos2::new(r.min.x, r.max.y)], outer_tl);
        p.line_segment([Pos2::new(r.min.x, r.max.y), Pos2::new(r.max.x, r.max.y)], outer_br);
        p.line_segment([Pos2::new(r.max.x, r.min.y), Pos2::new(r.max.x, r.max.y)], outer_br);

        let ri = r.shrink(1.0);
        p.line_segment([Pos2::new(ri.min.x, ri.min.y), Pos2::new(ri.max.x, ri.min.y)], inner_tl);
        p.line_segment([Pos2::new(ri.min.x, ri.min.y), Pos2::new(ri.min.x, ri.max.y)], inner_tl);
        p.line_segment([Pos2::new(ri.min.x, ri.max.y), Pos2::new(ri.max.x, ri.max.y)], inner_br);
        p.line_segment([Pos2::new(ri.max.x, ri.min.y), Pos2::new(ri.max.x, ri.max.y)], inner_br);
    }

    resp.inner
}

/// Etched Win95 group box (`#808080` / `#FFFFFF`) with a crisp bold title label
/// breaking the top border and clean inner padding.
pub fn win95_group_box<R>(
    ui: &mut egui::Ui,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let font_id = FontId::proportional(11.5);
    let galley = ui
        .painter()
        .layout_no_wrap(title.to_string(), font_id, WIN95_BLACK);
    let title_w = galley.size().x;
    let title_h = galley.size().y;

    let resp = egui::Frame::NONE
        .inner_margin(egui::Margin {
            left: 8,
            right: 8,
            top: (title_h.ceil() as i8).max(12),
            bottom: 8,
        })
        .show(ui, add_contents);

    let r = resp.response.rect;
    if ui.is_rect_visible(r) {
        let p = ui.painter();
        let top_y = r.min.y + title_h * 0.5;
        let box_rect = Rect::from_min_max(Pos2::new(r.min.x, top_y), r.max);

        // White highlight shifted +1,+1 underneath shadow
        let highlight_rect = box_rect.translate(Vec2::new(1.0, 1.0));
        p.rect_stroke(
            highlight_rect,
            CornerRadius::ZERO,
            Stroke::new(1.0_f32, WIN95_WHITE),
            egui::StrokeKind::Inside,
        );
        p.rect_stroke(
            box_rect,
            CornerRadius::ZERO,
            Stroke::new(1.0_f32, WIN95_SHADOW),
            egui::StrokeKind::Inside,
        );

        // Clear border behind title and paint title text
        let label_pad = 4.0;
        let label_rect = Rect::from_min_size(
            Pos2::new(r.min.x + 8.0, r.min.y),
            Vec2::new(title_w + label_pad * 2.0, title_h + 2.0),
        );
        p.rect_filled(label_rect, CornerRadius::ZERO, WIN95_BG);
        p.galley(Pos2::new(r.min.x + 8.0 + label_pad, r.min.y), galley, WIN95_BLACK);
    }

    resp.inner
}

/// 1px sunken Win95 `#C0C0C0` status strip with clipped text.
pub fn win95_status_bar(ui: &mut egui::Ui, text: &str) {
    let desired = Vec2::new(ui.available_width().max(80.0), 20.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::ZERO, WIN95_BG);
        p.line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(1.0_f32, WIN95_SHADOW),
        );
        p.line_segment(
            [rect.left_top(), rect.left_bottom()],
            Stroke::new(1.0_f32, WIN95_SHADOW),
        );
        p.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, WIN95_WHITE),
        );
        p.line_segment(
            [rect.right_top(), rect.right_bottom()],
            Stroke::new(1.0_f32, WIN95_WHITE),
        );

        let clipped = p.with_clip_rect(rect.shrink(2.0));
        clipped.text(
            Pos2::new(rect.min.x + 6.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            text,
            FontId::proportional(11.5),
            WIN95_BLACK,
        );
    }
}

#[derive(Clone, Copy)]
pub enum Win95Icon {
    New,
    Open,
    Save,
    Compile,
    Emulate,
    Ascii,
    StepBack,
    Step,
    Run,
    Reset,
    Screen,
    Flags,
    Stack,
    Vars,
    Memory,
    Source,
}

/// Toolbar button with crisp centered 14x14 Win95 vector icon + label + optional tooltip.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Win95Icon,
    label: &str,
    tooltip: &str,
) -> egui::Response {
    let font_id = TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id, WIN95_BLACK);
    let desired = Vec2::new(14.0 + 6.0 + galley.size().x + 12.0, 24.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let pressed = resp.is_pointer_button_down_on();
        let bg = if pressed {
            WIN95_PRESSED
        } else if resp.hovered() {
            WIN95_FACE
        } else {
            WIN95_BG
        };
        painter.rect_filled(rect, CornerRadius::ZERO, bg);

        // True 2px raised / pressed Win95 bevel
        let outer_tl = if pressed { WIN95_DARK } else { WIN95_WHITE };
        let inner_tl = if pressed { WIN95_SHADOW } else { WIN95_FACE };
        let outer_br = if pressed { WIN95_WHITE } else { WIN95_DARK };
        let inner_br = if pressed { WIN95_FACE } else { WIN95_SHADOW };

        painter.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, outer_tl));
        painter.line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1.0_f32, outer_tl));
        painter.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, outer_br));
        painter.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0_f32, outer_br));

        let ri = rect.shrink(1.0);
        painter.line_segment([ri.left_top(), ri.right_top()], Stroke::new(1.0_f32, inner_tl));
        painter.line_segment([ri.left_top(), ri.left_bottom()], Stroke::new(1.0_f32, inner_tl));
        painter.line_segment([ri.left_bottom(), ri.right_bottom()], Stroke::new(1.0_f32, inner_br));
        painter.line_segment([ri.right_top(), ri.right_bottom()], Stroke::new(1.0_f32, inner_br));

        let shift = if pressed { Vec2::new(1.0, 1.0) } else { Vec2::ZERO };
        let content_w = 14.0 + 5.0 + galley.size().x;
        let start_x = rect.center().x - content_w * 0.5 + shift.x;
        let icon_origin = Pos2::new(start_x, rect.center().y - 7.0 + shift.y);
        draw_win95_icon(painter, icon_origin, icon);

        let text_pos = Pos2::new(
            start_x + 14.0 + 5.0,
            rect.center().y - galley.size().y * 0.5 + shift.y,
        );
        painter.galley(text_pos, galley, WIN95_BLACK);
    }

    if tooltip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tooltip)
    }
}

fn draw_win95_icon(p: &egui::Painter, o: Pos2, icon: Win95Icon) {
    let pt = |x: f32, y: f32| Pos2::new(o.x + x, o.y + y);
    let r = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pt(x, y), Vec2::new(w, h));
    match icon {
        Win95Icon::New => {
            p.rect_filled(r(2.0, 1.0, 9.5, 12.0), 0.0_f32, WIN95_WHITE);
            p.rect_stroke(
                r(2.0, 1.0, 9.5, 12.0),
                0.0_f32,
                Stroke::new(1.0_f32, WIN95_DARK),
                egui::StrokeKind::Inside,
            );
            p.rect_filled(r(8.5, 1.0, 3.0, 3.0), 0.0_f32, WIN95_FACE);
        }
        Win95Icon::Open => {
            p.rect_filled(r(1.0, 2.5, 5.0, 2.5), 0.0_f32, Color32::from_rgb(0xDC, 0xAE, 0x2E));
            p.rect_filled(r(1.0, 4.5, 12.0, 7.5), 0.0_f32, Color32::from_rgb(0xFA, 0xD6, 0x5A));
            p.rect_stroke(
                r(1.0, 4.5, 12.0, 7.5),
                0.0_f32,
                Stroke::new(1.0_f32, Color32::from_rgb(0x73, 0x57, 0x14)),
                egui::StrokeKind::Inside,
            );
        }
        Win95Icon::Save => {
            p.rect_filled(r(1.5, 1.5, 11.0, 11.0), 0.0_f32, Color32::from_rgb(0x14, 0x38, 0x9E));
            p.rect_filled(r(4.0, 2.0, 6.0, 3.8), 0.0_f32, Color32::from_rgb(0xC8, 0xCC, 0xD4));
            p.rect_filled(r(3.2, 7.2, 7.6, 4.5), 0.0_f32, WIN95_WHITE);
            p.rect_stroke(
                r(1.5, 1.5, 11.0, 11.0),
                0.0_f32,
                Stroke::new(1.0_f32, WIN95_DARK),
                egui::StrokeKind::Inside,
            );
        }
        Win95Icon::Compile => {
            let green = Color32::from_rgb(0x1E, 0x8F, 0x2E);
            p.circle_filled(pt(7.0, 7.0), 5.0_f32, green);
            p.circle_filled(pt(7.0, 7.0), 2.0_f32, WIN95_FACE);
        }
        Win95Icon::Emulate => {
            p.rect_filled(r(2.5, 2.5, 9.0, 9.0), 0.0_f32, Color32::from_rgb(0x2E, 0x38, 0x59));
            for y in [3.8, 6.5, 9.2] {
                p.rect_filled(r(0.5, y, 2.0, 1.2), 0.0_f32, WIN95_SHADOW);
                p.rect_filled(r(11.5, y, 2.0, 1.2), 0.0_f32, WIN95_SHADOW);
            }
            p.add(egui::Shape::convex_polygon(
                vec![pt(5.2, 4.2), pt(9.8, 7.0), pt(5.2, 9.8)],
                Color32::from_rgb(0x40, 0xD9, 0x59),
                Stroke::NONE,
            ));
        }
        Win95Icon::Ascii => {
            p.rect_filled(r(1.5, 1.5, 11.0, 11.0), 0.0_f32, WIN95_WHITE);
            p.rect_filled(r(1.5, 1.5, 11.0, 3.0), 0.0_f32, WIN95_NAVY);
            p.rect_stroke(
                r(1.5, 1.5, 11.0, 11.0),
                0.0_f32,
                Stroke::new(1.0_f32, WIN95_DARK),
                egui::StrokeKind::Inside,
            );
            p.line_segment([pt(5.2, 4.5), pt(5.2, 12.5)], Stroke::new(1.0_f32, WIN95_SHADOW));
            p.line_segment([pt(8.8, 4.5), pt(8.8, 12.5)], Stroke::new(1.0_f32, WIN95_SHADOW));
            p.line_segment([pt(1.5, 8.2), pt(12.5, 8.2)], Stroke::new(1.0_f32, WIN95_SHADOW));
        }
        Win95Icon::StepBack => {
            p.rect_filled(r(2.0, 3.0, 2.0, 8.0), 0.0_f32, WIN95_NAVY);
            p.add(egui::Shape::convex_polygon(
                vec![pt(11.5, 2.5), pt(5.0, 7.0), pt(11.5, 11.5)],
                WIN95_NAVY,
                Stroke::NONE,
            ));
        }
        Win95Icon::Step => {
            p.add(egui::Shape::convex_polygon(
                vec![pt(2.5, 2.5), pt(9.0, 7.0), pt(2.5, 11.5)],
                WIN95_NAVY,
                Stroke::NONE,
            ));
            p.rect_filled(r(10.0, 3.0, 2.0, 8.0), 0.0_f32, WIN95_NAVY);
        }
        Win95Icon::Run => {
            p.add(egui::Shape::convex_polygon(
                vec![pt(3.2, 2.0), pt(11.8, 7.0), pt(3.2, 12.0)],
                Color32::from_rgb(0x18, 0x8C, 0x26),
                Stroke::NONE,
            ));
        }
        Win95Icon::Reset => {
            let blue = Color32::from_rgb(0x1A, 0x54, 0x9E);
            p.circle_stroke(pt(7.0, 7.0), 4.2_f32, Stroke::new(1.6_f32, blue));
            p.add(egui::Shape::convex_polygon(
                vec![pt(7.5, 1.2), pt(11.5, 3.2), pt(7.5, 5.2)],
                blue,
                Stroke::NONE,
            ));
        }
        Win95Icon::Screen => {
            p.rect_filled(r(1.5, 1.5, 11.0, 8.5), 0.0_f32, Color32::from_rgb(0x38, 0x38, 0x42));
            p.rect_filled(r(2.8, 2.8, 8.4, 5.8), 0.0_f32, Color32::from_rgb(0x0A, 0x24, 0x10));
            p.rect_filled(r(4.5, 11.0, 5.0, 1.6), 0.0_f32, WIN95_SHADOW);
        }
        Win95Icon::Flags => {
            p.line_segment([pt(3.0, 1.5), pt(3.0, 12.5)], Stroke::new(1.5_f32, WIN95_DARK));
            p.add(egui::Shape::convex_polygon(
                vec![pt(3.5, 2.0), pt(11.5, 4.5), pt(3.5, 7.5)],
                Color32::from_rgb(0xCC, 0x20, 0x20),
                Stroke::NONE,
            ));
        }
        Win95Icon::Stack => {
            p.line_segment([pt(2.5, 6.0), pt(2.5, 12.0)], Stroke::new(1.5_f32, WIN95_SHADOW));
            p.line_segment([pt(2.5, 12.0), pt(11.5, 12.0)], Stroke::new(1.5_f32, WIN95_SHADOW));
            p.line_segment([pt(11.5, 12.0), pt(11.5, 6.0)], Stroke::new(1.5_f32, WIN95_SHADOW));
            let org = Color32::from_rgb(0xD8, 0x6E, 0x10);
            for y in [9.5, 7.0, 4.5] {
                p.rect_filled(r(4.2, y, 5.6, 1.6), 0.0_f32, org);
            }
        }
        Win95Icon::Vars => {
            p.rect_filled(r(1.5, 2.0, 11.0, 10.0), 0.0_f32, WIN95_WHITE);
            p.rect_filled(r(1.5, 2.0, 11.0, 3.0), 0.0_f32, Color32::from_rgb(0x18, 0x5C, 0x8A));
            p.rect_stroke(
                r(1.5, 2.0, 11.0, 10.0),
                0.0_f32,
                Stroke::new(1.0_f32, WIN95_DARK),
                egui::StrokeKind::Inside,
            );
            p.line_segment([pt(6.5, 5.0), pt(6.5, 12.0)], Stroke::new(1.0_f32, WIN95_SHADOW));
            p.line_segment([pt(1.5, 8.5), pt(12.5, 8.5)], Stroke::new(1.0_f32, WIN95_SHADOW));
        }
        Win95Icon::Memory => {
            p.rect_filled(r(3.0, 2.5, 8.0, 9.0), 0.0_f32, Color32::from_rgb(0x28, 0x52, 0x36));
            for y in [3.8, 6.5, 9.2] {
                p.rect_filled(r(1.0, y, 2.0, 1.2), 0.0_f32, WIN95_SHADOW);
                p.rect_filled(r(11.0, y, 2.0, 1.2), 0.0_f32, WIN95_SHADOW);
            }
        }
        Win95Icon::Source => {
            p.rect_filled(r(2.0, 1.0, 10.0, 12.0), 0.0_f32, WIN95_WHITE);
            p.rect_stroke(
                r(2.0, 1.0, 10.0, 12.0),
                0.0_f32,
                Stroke::new(1.0_f32, WIN95_DARK),
                egui::StrokeKind::Inside,
            );
            p.line_segment([pt(4.0, 4.0), pt(10.0, 4.0)], Stroke::new(1.2_f32, WIN95_NAVY));
            p.line_segment([pt(4.0, 7.0), pt(9.0, 7.0)], Stroke::new(1.2_f32, WIN95_DARK));
            p.line_segment([pt(4.0, 10.0), pt(8.0, 10.0)], Stroke::new(1.2_f32, WIN95_SHADOW));
        }
    }
}
