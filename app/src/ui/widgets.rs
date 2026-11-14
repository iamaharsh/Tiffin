//! Drawing helpers for the Recipe Box look (see DESIGN.md): clove rail, tin shelves, label
//! colours per category, teal for action, condensed caps, line icons and painted food placeholders.
#![allow(non_snake_case)] // the palette functions keep their old constant-style names

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
};
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};

static DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn dark() -> bool { DARK.load(std::sync::atomic::Ordering::Relaxed) }
pub fn set_dark(on: bool) { DARK.store(on, std::sync::atomic::Ordering::Relaxed) }
/// Pick the light or dark version of a colour for the current theme.
pub fn tone(light: Color32, dark_c: Color32) -> Color32 { if dark() { dark_c } else { light } }
/// A light-theme grey that flips to the matching shade on the dark theme.
pub fn gray(n: u8) -> Color32 { if dark() { Color32::from_gray(280u16.saturating_sub(n as u16).min(255) as u8) } else { Color32::from_gray(n) } }
/// Page background (white on light).
pub fn BG() -> Color32 { tone(Color32::WHITE, Color32::from_rgb(30, 28, 26)) }

// Recipe Box palette: a spice rack. Clove-black rail, tin-grey shelves, white work area,
// one action colour (cardamom teal) and eight label colours that follow a category everywhere.
pub const ACCENT: Color32 = Color32::from_rgb(31, 111, 102);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(24, 90, 83);
pub const ACCENT_RING: Color32 = Color32::from_rgb(95, 184, 172);
pub fn ACCENT_SOFT() -> Color32 { tone(Color32::from_rgb(226, 240, 237), Color32::from_rgb(28, 58, 54)) }
// rail (main menu): stays clove-black on both themes
pub const RAIL_BG: Color32 = Color32::from_rgb(35, 31, 28);
pub const RAIL_HOVER: Color32 = Color32::from_rgb(52, 47, 43);
pub const RAIL_FOOT: Color32 = Color32::from_rgb(45, 40, 36);
pub const RAIL_TEXT: Color32 = Color32::from_rgb(237, 232, 227);
pub const RAIL_MUTED: Color32 = Color32::from_rgb(160, 151, 142);
pub fn SIDEBAR_BG() -> Color32 { tone(Color32::from_rgb(238, 237, 234), Color32::from_rgb(36, 34, 32)) }
pub fn SIDEBAR_SEL() -> Color32 { tone(Color32::from_rgb(222, 220, 215), Color32::from_rgb(56, 52, 48)) }
pub fn SIDEBAR_BOTTOM() -> Color32 { tone(Color32::from_rgb(228, 226, 222), Color32::from_rgb(44, 41, 38)) }
pub fn MENU_BG() -> Color32 { tone(Color32::from_rgb(247, 246, 244), Color32::from_rgb(33, 31, 29)) }
pub fn TEXT() -> Color32 { tone(Color32::from_rgb(31, 27, 24), Color32::from_rgb(236, 231, 226)) }
pub fn MUTED() -> Color32 { tone(Color32::from_rgb(111, 104, 98), Color32::from_rgb(166, 157, 148)) }
pub fn ICON() -> Color32 { tone(Color32::from_rgb(90, 83, 77), Color32::from_rgb(184, 176, 168)) }
pub fn BAND() -> Color32 { tone(Color32::from_rgb(232, 230, 225), Color32::from_rgb(46, 43, 40)) }
pub fn BAND_TEXT() -> Color32 { tone(Color32::from_rgb(74, 67, 61), Color32::from_rgb(201, 193, 184)) }
pub fn DIVIDER() -> Color32 { tone(Color32::from_rgb(226, 223, 218), Color32::from_rgb(58, 54, 51)) }
// danger: a crimson kept apart from every label colour
// lighter on the dark theme so red text clears 4.5:1 there too
pub fn RED() -> Color32 { tone(Color32::from_rgb(186, 24, 64), Color32::from_rgb(232, 80, 110)) }
pub fn LINK() -> Color32 { tone(ACCENT, ACCENT_RING) }
pub const STAR: Color32 = Color32::from_rgb(222, 150, 14);
pub fn STAR_OFF() -> Color32 { tone(Color32::from_rgb(214, 210, 204), Color32::from_rgb(82, 77, 72)) }
pub const ORANGE: Color32 = Color32::from_rgb(196, 112, 10);
// darker than the old (168,106,18) so small warning text clears 4.5:1 on both themes
pub fn WARN() -> Color32 { tone(Color32::from_rgb(140, 88, 10), Color32::from_rgb(222, 160, 70)) }
pub fn WARN_BG() -> Color32 { tone(Color32::from_rgb(253, 243, 220), Color32::from_rgb(61, 47, 20)) }
pub const OK_GREEN: Color32 = Color32::from_rgb(34, 128, 74);

/// Label colours, deep enough for white condensed caps on top: saffron, paprika, sage, indigo,
/// cinnamon, sumac, plum, pepper, ocean, olive.
pub const LABELS: [Color32; 10] = [
    Color32::from_rgb(148, 99, 0),
    Color32::from_rgb(176, 64, 20),
    Color32::from_rgb(76, 112, 34),
    Color32::from_rgb(46, 79, 138),
    Color32::from_rgb(118, 72, 44),
    Color32::from_rgb(138, 42, 96),
    Color32::from_rgb(94, 58, 130),
    Color32::from_rgb(74, 85, 96),
    Color32::from_rgb(20, 104, 150),
    Color32::from_rgb(102, 98, 14),
];
pub const UNLABELLED: Color32 = Color32::from_rgb(111, 104, 98);

/// The label colour of a category ("Desserts/Cakes" uses its top level, "Desserts").
pub fn label_color(colors: &[(String, u8)], category: &str) -> Color32 {
    crate::model::label_index(colors, category).map(|i| LABELS[i]).unwrap_or(UNLABELLED)
}

pub use crate::model::assign_label_colors;

/// A recipe's label text and colour (rule in model::recipe_label).
pub fn recipe_label(colors: &[(String, u8)], categories: &[String]) -> (String, Color32) {
    let (text, i) = crate::model::recipe_label(colors, categories);
    (text, i.map(|i| LABELS[i]).unwrap_or(UNLABELLED))
}

/// A small square in a label colour, centred at `c`.
pub fn swatch(p: &Painter, c: Pos2, size: f32, col: Color32) {
    p.rect_filled(Rect::from_center_size(c, vec2(size, size)), 2.0, col);
}

/// A label chip (white condensed caps on the label colour); returns its response.
pub fn label_chip(ui: &mut Ui, text: &str, col: Color32) -> Response {
    let g = ui.fonts(|f| f.layout_job(caps(text, 14.0, Color32::WHITE)));
    let (r, resp) = ui.allocate_exact_size(g.size() + vec2(16.0, 6.0), Sense::hover());
    ui.painter().rect_filled(r, 3.0, col);
    ui.painter().galley(r.min + vec2(8.0, 3.0), g, Color32::WHITE);
    resp
}

/// A small drawn icon button (replaces glyph buttons such as a text cross).
pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, 4.0, gray(232));
    }
    draw_icon(p, icon, rect.center(), if resp.hovered() { TEXT() } else { ICON() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
    resp.on_hover_text(tip)
}

/// A blocking yes/no question over a dimmed window. Some(true) = go ahead; Some(false) = Cancel,
/// Esc or a click outside; None = still asking.
pub fn confirm_modal(ctx: &egui::Context, id: &str, title: &str, body: &str, note: &str, action: &str) -> Option<bool> {
    let mut out = None;
    let m = egui::Modal::new(egui::Id::new(id)).show(ctx, |ui| {
        ui.set_width(380.0);
        section_head(ui, title, TEXT());
        ui.label(body);
        if !note.is_empty() {
            ui.label(egui::RichText::new(note).color(MUTED()).size(13.0));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if primary_button(ui, action).clicked() {
                out = Some(true);
            }
            if secondary_button(ui, "Cancel").clicked() {
                out = Some(false);
            }
        });
    });
    if out.is_none() && m.should_close() {
        out = Some(false);
    }
    out
}

/// A blocking "type a name" question (new list, rename). Enter or the button confirms a
/// non-empty name; Some(false) = Cancel, Esc or a click outside.
pub fn name_modal(ctx: &egui::Context, id: &str, title: &str, name: &mut String, action: &str) -> Option<bool> {
    let mut out = None;
    let m = egui::Modal::new(egui::Id::new(id)).show(ctx, |ui| {
        ui.set_width(340.0);
        section_head(ui, title, TEXT());
        let r = ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY));
        if !r.has_focus() && !r.lost_focus() {
            r.request_focus();
        }
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let ok = !name.trim().is_empty();
            if (ui.add_enabled_ui(ok, |ui| primary_button(ui, action)).inner.clicked() || enter) && ok {
                out = Some(true);
            }
            if secondary_button(ui, "Cancel").clicked() {
                out = Some(false);
            }
        });
    });
    if out.is_none() && m.should_close() {
        out = Some(false);
    }
    out
}

/// Mix a colour toward white by `t` (0..1).
pub fn lighten(c: Color32, t: f32) -> Color32 {
    let m = |v: u8| (v as f32 + (255.0 - v as f32) * t) as u8;
    Color32::from_rgb(m(c.r()), m(c.g()), m(c.b()))
}

/// Section heading inside a page ("Ingredients", "Directions"): condensed caps.
pub fn section_head(ui: &mut Ui, text: &str, color: Color32) {
    let g = ui.fonts(|f| f.layout_job(caps(text, 18.0, color)));
    let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
    ui.painter().galley(r.min, g, color);
    ui.add_space(6.0);
}

pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
/// Barlow Condensed: labels, headings and numbers.
pub fn label(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("label".into()))
}
/// Main-menu item text.
pub fn label_font_nav() -> FontId {
    label(18.0)
}
/// Upper-case label text with a little tracking, as on a tin label.
pub fn caps(text: &str, size: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.append(&text.to_uppercase(), 0.0, TextFormat { font_id: label(size), color, extra_letter_spacing: size * 0.06, ..Default::default() });
    job
}
pub fn semilight(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("light".into()))
}

pub fn fmt(font_id: FontId, color: Color32) -> TextFormat {
    TextFormat { font_id, color, ..Default::default() }
}
pub fn fmt_italic(font_id: FontId, color: Color32) -> TextFormat {
    TextFormat { font_id, color, italics: true, ..Default::default() }
}

/// Paint single-line text elided with "…" to fit `max_w`.
pub fn text_elided(painter: &Painter, pos: Pos2, align: Align2, text: &str, f: TextFormat, max_w: f32) -> Rect {
    let mut job = LayoutJob::single_section(text.to_string(), f);
    job.wrap = TextWrapping { max_width: max_w, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let galley = painter.ctx().fonts(|fo| fo.layout_job(job));
    let rect = align.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, TEXT());
    rect
}

/// Paint wrapped text limited to `rows` lines.
pub fn text_wrapped(painter: &Painter, pos: Pos2, text: &str, f: TextFormat, max_w: f32, rows: usize) -> Rect {
    let mut job = LayoutJob::single_section(text.to_string(), f);
    job.wrap = TextWrapping { max_width: max_w, max_rows: rows, break_anywhere: false, overflow_character: Some('…') };
    let galley = painter.ctx().fonts(|fo| fo.layout_job(job));
    let rect = Rect::from_min_size(pos, galley.size());
    painter.galley(pos, galley, TEXT());
    rect
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Inbox,
    Compass,
    Cart,
    Apple,
    Calendar,
    Book,
    Pin,
    PlusCircle,
    Sync,
    Plus,
    ListDetail,
    ListLines,
    Grid,
    Sliders,
    More,
    Home,
    Clock,
    Star,
    Heart,
    HeartOutline,
    Archive,
    Trash,
    Folder,
    ChevronRight,
    ChevronDown,
    ChevronLeft,
    Back,
    Basket,
    CalendarAdd,
    Pencil,
    Play,
    Warning,
    Check,
    Download,
    Steps,
    Close,
    JoinUp,
}

fn line(p: &Painter, a: Pos2, b: Pos2, w: f32, c: Color32) {
    p.line_segment([a, b], Stroke::new(w, c));
}

/// Simple line/solid icons drawn in a ~18 px box centred on `c`.
pub fn draw_icon(p: &Painter, icon: Icon, c: Pos2, col: Color32) {
    let r = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pos2(c.x + x, c.y + y), vec2(w, h));
    match icon {
        Icon::Inbox => {
            // a recipe card: outline with two ruled lines
            p.rect_stroke(r(-8.0, -7.0, 16.0, 14.0), 2.0, Stroke::new(1.8, col), StrokeKind::Inside);
            line(p, pos2(c.x - 4.5, c.y - 1.5), pos2(c.x + 4.5, c.y - 1.5), 1.6, col);
            line(p, pos2(c.x - 4.5, c.y + 2.5), pos2(c.x + 2.0, c.y + 2.5), 1.6, col);
        }
        Icon::Compass => {
            p.circle_stroke(c, 7.8, Stroke::new(1.8, col));
            let pts = vec![pos2(c.x + 4.0, c.y - 4.0), pos2(c.x + 1.2, c.y + 1.2), pos2(c.x - 4.0, c.y + 4.0), pos2(c.x - 1.2, c.y - 1.2)];
            p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
        }
        Icon::Close => {
            line(p, pos2(c.x - 4.5, c.y - 4.5), pos2(c.x + 4.5, c.y + 4.5), 1.8, col);
            line(p, pos2(c.x - 4.5, c.y + 4.5), pos2(c.x + 4.5, c.y - 4.5), 1.8, col);
        }
        Icon::JoinUp => {
            line(p, pos2(c.x - 5.0, c.y - 6.0), pos2(c.x + 5.0, c.y - 6.0), 1.8, col);
            line(p, pos2(c.x, c.y - 3.0), pos2(c.x, c.y + 6.0), 1.8, col);
            line(p, pos2(c.x - 4.0, c.y + 1.0), pos2(c.x, c.y - 3.0), 1.8, col);
            line(p, pos2(c.x + 4.0, c.y + 1.0), pos2(c.x, c.y - 3.0), 1.8, col);
        }
        Icon::Cart => {
            line(p, pos2(c.x - 9.0, c.y - 7.0), pos2(c.x - 6.0, c.y - 7.0), 2.0, col);
            p.add(Shape::closed_line(
                vec![pos2(c.x - 6.0, c.y - 5.0), pos2(c.x + 8.0, c.y - 5.0), pos2(c.x + 6.0, c.y + 2.0), pos2(c.x - 4.5, c.y + 2.0)],
                Stroke::new(1.8, col),
            ));
            p.circle_filled(pos2(c.x - 3.5, c.y + 6.5), 1.8, col);
            p.circle_filled(pos2(c.x + 5.0, c.y + 6.5), 1.8, col);
        }
        Icon::Apple => {
            p.circle_stroke(pos2(c.x, c.y + 2.0), 6.6, Stroke::new(1.8, col));
            line(p, pos2(c.x, c.y - 4.5), pos2(c.x + 3.5, c.y - 8.5), 1.8, col);
        }
        Icon::Calendar | Icon::CalendarAdd => {
            p.rect_stroke(r(-8.0, -6.0, 16.0, 14.0), 1.5, Stroke::new(1.8, col), StrokeKind::Inside);
            line(p, pos2(c.x - 7.0, c.y - 2.0), pos2(c.x + 7.0, c.y - 2.0), 1.6, col);
            if icon == Icon::Calendar {
                p.rect_filled(r(1.0, 0.5, 3.5, 3.5), 0.0, col);
            } else {
                line(p, pos2(c.x - 3.0, c.y + 1.5), pos2(c.x + 3.0, c.y + 1.5), 1.5, col);
                line(p, pos2(c.x, c.y - 1.5), pos2(c.x, c.y + 4.5), 1.5, col);
            }
            line(p, pos2(c.x - 4.0, c.y - 9.0), pos2(c.x - 4.0, c.y - 6.0), 2.0, col);
            line(p, pos2(c.x + 4.0, c.y - 9.0), pos2(c.x + 4.0, c.y - 6.0), 2.0, col);
        }
        Icon::Book => {
            p.rect_stroke(r(-7.0, -8.5, 14.0, 17.0), 1.5, Stroke::new(1.8, col), StrokeKind::Inside);
            line(p, pos2(c.x - 3.5, c.y - 8.0), pos2(c.x - 3.5, c.y + 8.0), 1.6, col);
        }
        Icon::Pin => {
            let k = Stroke::new(1.3, col);
            p.rect_stroke(r(-3.0, -8.0, 6.0, 8.0), 0.0, k, StrokeKind::Inside);
            line(p, pos2(c.x - 5.5, c.y), pos2(c.x + 5.5, c.y), 1.3, col);
            line(p, pos2(c.x, c.y), pos2(c.x, c.y + 8.0), 1.3, col);
        }
        Icon::PlusCircle => {
            p.circle_filled(c, 7.0, col);
            line(p, pos2(c.x - 3.5, c.y), pos2(c.x + 3.5, c.y), 1.6, Color32::WHITE);
            line(p, pos2(c.x, c.y - 3.5), pos2(c.x, c.y + 3.5), 1.6, Color32::WHITE);
        }
        Icon::Sync => {
            let st = Stroke::new(1.8, col);
            let arc = |a0: f32, a1: f32| -> Vec<Pos2> {
                (0..=12).map(|i| {
                    let a = a0 + (a1 - a0) * i as f32 / 12.0;
                    pos2(c.x + 7.0 * a.cos(), c.y + 7.0 * a.sin())
                }).collect()
            };
            p.add(Shape::line(arc(3.6, 5.9), st));
            p.add(Shape::line(arc(0.5, 2.8), st));
            p.add(Shape::convex_polygon(vec![pos2(c.x + 7.5, c.y - 7.0), pos2(c.x + 7.8, c.y - 1.5), pos2(c.x + 3.0, c.y - 3.5)], col, Stroke::NONE));
            p.add(Shape::convex_polygon(vec![pos2(c.x - 7.5, c.y + 7.0), pos2(c.x - 7.8, c.y + 1.5), pos2(c.x - 3.0, c.y + 3.5)], col, Stroke::NONE));
        }
        Icon::Plus => {
            line(p, pos2(c.x - 8.0, c.y), pos2(c.x + 8.0, c.y), 1.6, col);
            line(p, pos2(c.x, c.y - 8.0), pos2(c.x, c.y + 8.0), 1.6, col);
        }
        Icon::ListDetail => {
            for i in 0..3 {
                let y = c.y - 6.0 + i as f32 * 5.5;
                p.rect_filled(r(-8.0, y - c.y - 1.8, 4.0, 3.6), 0.0, col);
                p.rect_filled(r(-2.5, y - c.y - 1.8, 10.5, 3.6), 0.0, col);
            }
        }
        Icon::ListLines => {
            for i in 0..5 {
                let y = c.y - 7.0 + i as f32 * 3.5;
                line(p, pos2(c.x - 8.0, y), pos2(c.x + 8.0, y), 1.3, col);
            }
        }
        Icon::Grid => {
            for (x, y) in [(-8.0, -8.0), (1.0, -8.0), (-8.0, 1.0), (1.0, 1.0)] {
                p.rect_filled(r(x, y, 7.0, 7.0), 0.0, col);
            }
        }
        Icon::Sliders => {
            for (i, kx) in [3.0f32, -3.0, 1.0].iter().enumerate() {
                let y = c.y - 6.0 + i as f32 * 6.0;
                line(p, pos2(c.x - 9.0, y), pos2(c.x + 9.0, y), 1.3, col);
                p.rect_filled(r(*kx - 1.5, y - c.y - 3.0, 3.0, 6.0), 0.0, col);
            }
        }
        Icon::More => {
            for dx in [-7.0, 0.0, 7.0] {
                p.circle_filled(pos2(c.x + dx, c.y), 2.0, col);
            }
        }
        Icon::Home => {
            p.add(Shape::convex_polygon(vec![pos2(c.x, c.y - 9.0), pos2(c.x + 9.0, c.y), pos2(c.x - 9.0, c.y)], col, Stroke::NONE));
            p.rect_filled(r(-6.0, -1.0, 12.0, 9.0), 0.0, col);
            p.rect_filled(r(-1.8, 3.0, 3.6, 5.0), 0.0, Color32::WHITE);
        }
        Icon::Clock => {
            p.circle_stroke(c, 7.5, Stroke::new(1.4, col));
            line(p, c, pos2(c.x, c.y - 5.0), 1.4, col);
            line(p, c, pos2(c.x + 3.5, c.y + 1.5), 1.4, col);
        }
        Icon::Star => star(p, c, 8.5, col),
        Icon::Heart | Icon::HeartOutline => {
            let pts: Vec<Pos2> = (0..40)
                .map(|i| {
                    let t = i as f32 / 40.0 * std::f32::consts::TAU;
                    let x = 16.0 * t.sin().powi(3);
                    let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
                    pos2(c.x + x * 0.5, c.y + y * 0.5 - 0.5)
                })
                .collect();
            if icon == Icon::Heart {
                // heart isn't convex: fill as fan of triangles from centre
                let mut mesh = egui::Mesh::default();
                mesh.colored_vertex(c, col);
                for pt in &pts {
                    mesh.colored_vertex(*pt, col);
                }
                let n = pts.len() as u32;
                for i in 0..n {
                    mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
                }
                p.add(Shape::mesh(mesh));
            } else {
                p.add(Shape::closed_line(pts, Stroke::new(1.4, col)));
            }
        }
        Icon::Archive => {
            p.rect_filled(r(-8.0, -7.0, 16.0, 4.0), 1.0, col);
            p.rect_filled(r(-7.0, -2.0, 14.0, 9.0), 1.0, col);
            p.rect_filled(r(-2.5, 0.0, 5.0, 1.6), 0.0, Color32::WHITE);
        }
        Icon::Trash => {
            p.rect_filled(r(-6.0, -4.5, 12.0, 12.5), 1.0, col);
            p.rect_filled(r(-7.5, -7.0, 15.0, 2.0), 0.0, col);
            p.rect_filled(r(-2.5, -9.0, 5.0, 2.0), 0.0, col);
        }
        Icon::Folder => {
            let st = Stroke::new(1.2, col);
            p.add(Shape::closed_line(
                vec![
                    pos2(c.x - 8.5, c.y - 6.0), pos2(c.x - 3.0, c.y - 6.0), pos2(c.x - 1.5, c.y - 4.0), pos2(c.x + 8.5, c.y - 4.0),
                    pos2(c.x + 8.5, c.y + 6.5), pos2(c.x - 8.5, c.y + 6.5),
                ],
                st,
            ));
            line(p, pos2(c.x - 8.5, c.y - 2.0), pos2(c.x + 8.5, c.y - 2.0), 1.2, col);
        }
        Icon::ChevronRight => { p.add(Shape::line(vec![pos2(c.x - 2.5, c.y - 5.0), pos2(c.x + 2.5, c.y), pos2(c.x - 2.5, c.y + 5.0)], Stroke::new(1.4, col))); }
        Icon::ChevronLeft => { p.add(Shape::line(vec![pos2(c.x + 3.0, c.y - 7.0), pos2(c.x - 3.0, c.y), pos2(c.x + 3.0, c.y + 7.0)], Stroke::new(1.8, col))); }
        Icon::ChevronDown => { p.add(Shape::line(vec![pos2(c.x - 5.0, c.y - 2.5), pos2(c.x, c.y + 2.5), pos2(c.x + 5.0, c.y - 2.5)], Stroke::new(1.5, col))); }
        Icon::Back => {
            line(p, pos2(c.x - 8.0, c.y), pos2(c.x + 8.0, c.y), 1.6, col);
            p.add(Shape::line(vec![pos2(c.x - 1.0, c.y - 7.0), pos2(c.x - 8.0, c.y), pos2(c.x - 1.0, c.y + 7.0)], Stroke::new(1.6, col)));
        }
        Icon::Basket => {
            p.add(Shape::convex_polygon(
                vec![pos2(c.x - 9.0, c.y - 2.0), pos2(c.x + 9.0, c.y - 2.0), pos2(c.x + 6.5, c.y + 7.0), pos2(c.x - 6.5, c.y + 7.0)],
                col,
                Stroke::NONE,
            ));
            p.add(Shape::line(vec![pos2(c.x - 5.0, c.y - 2.0), pos2(c.x, c.y - 8.0), pos2(c.x + 5.0, c.y - 2.0)], Stroke::new(1.5, col)));
        }
        Icon::Pencil => {
            p.add(Shape::convex_polygon(
                vec![pos2(c.x + 5.0, c.y - 9.0), pos2(c.x + 9.0, c.y - 5.0), pos2(c.x - 4.0, c.y + 8.0), pos2(c.x - 8.0, c.y + 4.0)],
                col,
                Stroke::NONE,
            ));
            p.add(Shape::convex_polygon(vec![pos2(c.x - 8.0, c.y + 4.0), pos2(c.x - 4.0, c.y + 8.0), pos2(c.x - 9.5, c.y + 9.5)], col, Stroke::NONE));
        }
        Icon::Play => {
            p.add(Shape::convex_polygon(vec![pos2(c.x - 5.0, c.y - 7.0), pos2(c.x + 7.0, c.y), pos2(c.x - 5.0, c.y + 7.0)], col, Stroke::NONE));
        }
        Icon::Warning => {
            p.add(Shape::convex_polygon(vec![pos2(c.x, c.y - 8.0), pos2(c.x + 8.5, c.y + 7.0), pos2(c.x - 8.5, c.y + 7.0)], col, Stroke::NONE));
            line(p, pos2(c.x, c.y - 3.0), pos2(c.x, c.y + 2.0), 1.8, Color32::WHITE);
            p.circle_filled(pos2(c.x, c.y + 4.6), 1.0, Color32::WHITE);
        }
        Icon::Check => {
            p.add(Shape::line(vec![pos2(c.x - 6.0, c.y), pos2(c.x - 2.0, c.y + 4.5), pos2(c.x + 6.5, c.y - 5.0)], Stroke::new(2.2, col)));
        }
        Icon::Download => {
            line(p, pos2(c.x, c.y - 8.0), pos2(c.x, c.y + 3.0), 1.6, col);
            p.add(Shape::line(vec![pos2(c.x - 5.0, c.y - 2.0), pos2(c.x, c.y + 3.0), pos2(c.x + 5.0, c.y - 2.0)], Stroke::new(1.6, col)));
            line(p, pos2(c.x - 8.0, c.y + 8.0), pos2(c.x + 8.0, c.y + 8.0), 1.6, col);
        }
        Icon::Steps => {
            for i in 0..3 {
                let y = c.y - 6.0 + i as f32 * 6.0;
                p.text(pos2(c.x - 6.0, y), Align2::CENTER_CENTER, format!("{}", i + 1), font(8.0), col);
                line(p, pos2(c.x - 2.0, y), pos2(c.x + 8.0, y), 1.4, col);
            }
        }
    }
}

pub fn star(p: &Painter, c: Pos2, r: f32, col: Color32) {
    let mut pts = vec![];
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push(pos2(c.x + rr * a.cos(), c.y + rr * a.sin()));
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(c, col);
    for pt in &pts {
        mesh.colored_vertex(*pt, col);
    }
    for i in 0..10u32 {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 10);
    }
    p.add(Shape::mesh(mesh));
}

/// Five stars starting at `left` (centre y), `size` = star diameter, spacing = size + 3.
pub fn stars(p: &Painter, left: Pos2, rating: u8, size: f32) {
    for i in 0..5 {
        let c = pos2(left.x + size / 2.0 + i as f32 * (size + 3.0), left.y);
        star(p, c, size / 2.0, if (i as u8) < rating { STAR } else { STAR_OFF() });
    }
}

/// Clickable stars; returns new rating if clicked.
pub fn stars_edit(ui: &mut Ui, rating: u8, size: f32) -> Option<u8> {
    let (rect, resp) = ui.allocate_exact_size(vec2(5.0 * (size + 3.0), size + 4.0), Sense::click());
    let hover = resp.hover_pos().map(|p| (((p.x - rect.left()) / (size + 3.0)).floor() as u8 + 1).min(5));
    let shown = hover.unwrap_or(rating);
    stars(ui.painter(), pos2(rect.left(), rect.center().y), shown, size);
    if resp.clicked() {
        let v = hover.unwrap_or(rating);
        return Some(if v == rating { 0 } else { v });
    }
    None
}

pub fn checkbox_paint(p: &Painter, rect: Rect, checked: bool) {
    if checked {
        p.rect_filled(rect, 1.0, ACCENT);
        draw_icon(p, Icon::Check, rect.center(), Color32::WHITE);
    } else {
        p.rect_stroke(rect, 1.0, Stroke::new(1.2, gray(150)), StrokeKind::Inside);
    }
}

pub fn band(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, BAND());
    let g = ui.fonts(|f| f.layout_job(caps(text, 15.0, BAND_TEXT())));
    ui.painter().galley(pos2(rect.left() + 12.0, rect.center().y - g.size().y / 2.0), g, BAND_TEXT());
}

pub fn hline(ui: &Ui, rect: Rect) {
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, DIVIDER()));
}

/// 40×40 toolbar icon button; `selected` paints the teal chip.
pub fn tool_button(ui: &mut Ui, icon: Icon, selected: bool, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
    let p = ui.painter();
    let chip = rect.shrink(2.0);
    if selected {
        p.rect_filled(chip, 4.0, ACCENT);
        draw_icon(p, icon, rect.center(), Color32::WHITE);
    } else {
        if resp.hovered() {
            p.rect_filled(chip, 4.0, gray(236));
        }
        draw_icon(p, icon, rect.center(), ICON());
    }
    resp.on_hover_text(tip)
}

/// Text+icon toolbar button (recipe detail: "Grocery List", "Add Meal", ...).
pub fn tool_text_button(ui: &mut Ui, icon: Icon, label: &str, col: Color32) -> Response {
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font(15.5), TEXT()));
    let w = 26.0 + galley.size().x + 12.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect.shrink2(vec2(0.0, 2.0)), 4.0, gray(238));
    }
    draw_icon(p, icon, pos2(rect.left() + 12.0, rect.center().y), col);
    p.galley(pos2(rect.left() + 26.0, rect.center().y - galley.size().y / 2.0), galley, TEXT());
    resp
}

/// Drop-down menu under a button; opens on click, closes on a click elsewhere or on an item.
pub fn dropdown(ui: &Ui, resp: &Response, id: &str, add: impl FnOnce(&mut Ui)) {
    let pid = ui.make_persistent_id(id);
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(pid));
    }
    egui::popup::popup_below_widget(ui, pid, resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(200.0);
        add(ui);
    });
}

pub fn link_button(ui: &mut Ui, text: &str, size: f32) -> Response {
    let r = ui.add(egui::Label::new(egui::RichText::new(text).color(LINK()).size(size)).sense(Sense::click()));
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r
}

pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Button::new(egui::RichText::new(text).color(Color32::WHITE).size(14.5)).fill(ACCENT).min_size(vec2(0.0, 32.0)))
}

pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Button::new(egui::RichText::new(text).size(14.5)).min_size(vec2(0.0, 32.0)))
}

// ---------------- painted food placeholders ----------------

fn rnd(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed % 10000) as f32 / 10000.0
}

fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i as i32 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

fn gradient_rect(p: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(Shape::mesh(mesh));
}

/// A plated-dish illustration: table surface, plate, food and garnish, varied by seed.
pub fn food_image(p: &Painter, rect: Rect, seed: u32) {
    let mut s = seed.max(1);
    let p = p.with_clip_rect(rect.intersect(p.clip_rect()));
    // table: warm wood, slate, linen or marble
    let kind = (rnd(&mut s) * 4.0) as i32;
    let (t1, t2) = match kind {
        0 => (Color32::from_rgb(176, 124, 84), Color32::from_rgb(122, 80, 50)),
        1 => (Color32::from_rgb(92, 98, 108), Color32::from_rgb(54, 58, 66)),
        2 => (Color32::from_rgb(236, 230, 220), Color32::from_rgb(206, 198, 186)),
        _ => (Color32::from_rgb(232, 232, 236), Color32::from_rgb(196, 198, 206)),
    };
    gradient_rect(&p, rect, t1, t2);
    if kind == 0 {
        for i in 0..5 {
            let y = rect.top() + rect.height() * (0.12 + i as f32 * 0.2);
            p.line_segment([pos2(rect.left(), y), pos2(rect.right(), y + 3.0)], Stroke::new(1.0, Color32::from_black_alpha(28)));
        }
    }
    let w = rect.width();
    let c = pos2(rect.center().x + (rnd(&mut s) - 0.5) * w * 0.12, rect.center().y + (rnd(&mut s) - 0.5) * w * 0.1);
    let pr = w * (0.36 + rnd(&mut s) * 0.08);
    p.circle_filled(pos2(c.x + w * 0.02, c.y + w * 0.035), pr * 1.02, Color32::from_black_alpha(55));
    p.circle_filled(c, pr, Color32::from_rgb(250, 250, 250));
    p.circle_stroke(c, pr * 0.8, Stroke::new(1.0, gray(228)));
    // food
    let hue = rnd(&mut s) * 0.14 - 0.02; // reds → yellows
    let food = hsv(hue, 0.55 + rnd(&mut s) * 0.3, 0.75 + rnd(&mut s) * 0.2);
    let food_dark = hsv(hue, 0.7, 0.55);
    let fr = pr * (0.62 + rnd(&mut s) * 0.1);
    p.circle_filled(c, fr, food_dark);
    p.circle_filled(pos2(c.x - fr * 0.06, c.y - fr * 0.07), fr * 0.9, food);
    for _ in 0..6 {
        let a = rnd(&mut s) * std::f32::consts::TAU;
        let d = rnd(&mut s) * fr * 0.7;
        p.circle_filled(pos2(c.x + d * a.cos(), c.y + d * a.sin()), fr * (0.08 + rnd(&mut s) * 0.08), hsv(hue + 0.03, 0.4, 0.98).gamma_multiply(0.9));
    }
    // garnish: berries / herbs
    let gh = if rnd(&mut s) > 0.5 { 0.33 } else { 0.95 };
    for _ in 0..(3 + (rnd(&mut s) * 4.0) as i32) {
        let a = rnd(&mut s) * std::f32::consts::TAU;
        let d = fr * (0.2 + rnd(&mut s) * 0.5);
        p.circle_filled(pos2(c.x + d * a.cos(), c.y + d * a.sin()), fr * 0.1, hsv(gh, 0.75, 0.6 + rnd(&mut s) * 0.2));
    }
    // side props: a napkin or small bowl
    if rnd(&mut s) > 0.4 {
        let bc = pos2(rect.right() - w * 0.08, rect.top() + w * 0.1);
        p.circle_filled(bc, w * 0.12, Color32::from_rgb(244, 244, 244));
        p.circle_filled(bc, w * 0.08, hsv(rnd(&mut s), 0.5, 0.8));
    }
}

/// Image with a 1-px light border (grid cards & detail header).
pub fn framed_food_image(p: &Painter, rect: Rect, seed: u32) {
    food_image(p, rect, seed);
    p.rect_stroke(rect, 0.0, Stroke::new(1.0, gray(222)), StrokeKind::Inside);
}
