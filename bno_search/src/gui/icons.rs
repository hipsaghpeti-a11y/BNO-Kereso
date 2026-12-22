use eframe::egui::{self, Color32, CursorIcon, FontId, Pos2, Rect, Rounding, Sense, Shape, Stroke, Vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Vektoros ikonok (Lucide-stílusú, DPI-független egui Painter rajzolás).
/// Teljesen kiváltja a hiányzó Unicode/emoji karaktereket (nincs több □ doboz).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Search,
    Close,
    Sliders,
    Pin,
    PinFilled,
    MiniMode,
    NormalMode,
    Sun,
    Moon,
    StarOutline,
    StarFilled,
    Copy,
    FileText,
    Check,
    Folder,
    History,
    ArrowUp,
    ArrowDown,
    ArrowRight,
    Sparkle,
    Trash,
    Terminal,
}

#[derive(Debug, Clone, Copy)]
pub struct PillButtonStyle {
    pub bg: Color32,
    pub bg_hover: Color32,
    pub border: Color32,
    pub border_hover: Color32,
    pub fg: Color32,
    pub fg_hover: Color32,
    pub rounding: f32,
    pub height: f32,
    pub font_size: f32,
    pub icon_size: f32,
    pub pad_x: f32,
    pub strong: bool,
    pub min_width: f32,
}

impl PillButtonStyle {
    pub fn with_min_width(mut self, w: f32) -> Self {
        self.min_width = w;
        self
    }
}

/// Kirajzol egy vektoros ikont a megadott négyzet közepére.
pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let sw = (s * 0.115).clamp(1.2, 2.0);
    let stroke = Stroke::new(sw, color);
    let pt = |nx: f32, ny: f32| Pos2::new(c.x + nx * s * 0.5, c.y + ny * s * 0.5);

    match icon {
        Icon::Search => {
            let lens_c = pt(-0.14, -0.14);
            let r = s * 0.30;
            painter.circle_stroke(lens_c, r, stroke);
            let d = r * 0.72;
            painter.line_segment(
                [Pos2::new(lens_c.x + d, lens_c.y + d), pt(0.76, 0.76)],
                Stroke::new((sw * 1.15).min(2.2), color),
            );
        }
        Icon::Close => {
            painter.line_segment([pt(-0.56, -0.56), pt(0.56, 0.56)], stroke);
            painter.line_segment([pt(0.56, -0.56), pt(-0.56, 0.56)], stroke);
        }
        Icon::Sliders => {
            // 3 vízszintes csúszka sáv ponttal
            let rows = [(-0.54, -0.25), (0.0, 0.30), (0.54, -0.10)];
            for (y, knob_x) in rows {
                painter.line_segment([pt(-0.78, y), pt(0.78, y)], stroke);
                painter.circle_filled(pt(knob_x, y), s * 0.125, color);
            }
        }
        Icon::Pin | Icon::PinFilled => {
            let filled = icon == Icon::PinFilled;
            // Függőleges/enyhén döntött (45°) rajzszög
            let head_a = pt(0.10, -0.78);
            let head_b = pt(0.78, -0.10);
            let body_a = pt(-0.22, -0.22);
            let body_b = pt(0.22, 0.22);
            let flange_a = pt(-0.56, -0.04);
            let flange_b = pt(0.04, 0.56);

            if filled {
                let head_poly = vec![head_a, head_b, body_b, body_a];
                painter.add(Shape::convex_polygon(head_poly, color, Stroke::NONE));
                painter.line_segment([flange_a, flange_b], Stroke::new(sw * 1.35, color));
            } else {
                painter.line_segment([head_a, head_b], stroke);
                painter.line_segment([head_a, body_a], stroke);
                painter.line_segment([head_b, body_b], stroke);
                painter.line_segment([flange_a, flange_b], stroke);
            }
            // Tű
            painter.line_segment([pt(-0.24, 0.24), pt(-0.76, 0.76)], stroke);
        }
        Icon::MiniMode => {
            // Keskeny álló ablak ikon
            let outer = Rect::from_min_max(pt(-0.48, -0.76), pt(0.48, 0.76));
            painter.rect_stroke(outer, Rounding::same(s * 0.14), stroke);
            painter.line_segment([pt(-0.46, -0.34), pt(0.46, -0.34)], stroke);
            painter.line_segment([pt(-0.20, 0.48), pt(0.20, 0.48)], stroke);
        }
        Icon::NormalMode => {
            // Széles kétoszlopos ablak ikon
            let outer = Rect::from_min_max(pt(-0.78, -0.60), pt(0.78, 0.60));
            painter.rect_stroke(outer, Rounding::same(s * 0.14), stroke);
            painter.line_segment([pt(-0.76, -0.22), pt(0.76, -0.22)], stroke);
            painter.line_segment([pt(0.14, -0.22), pt(0.14, 0.58)], stroke);
        }
        Icon::Sun => {
            // Teli kis napkorong + jól elváló vékony sugarak (nem fogaskerék-hatású)
            painter.circle_filled(c, s * 0.19, color);
            let ray_stroke = Stroke::new((sw * 0.82).clamp(1.0, 1.5), color);
            for i in 0..8 {
                let a = (i as f32) * (TAU / 8.0);
                let (sin, cos) = a.sin_cos();
                let r1 = s * 0.33;
                let r2 = s * 0.49;
                painter.line_segment(
                    [
                        Pos2::new(c.x + cos * r1, c.y + sin * r1),
                        Pos2::new(c.x + cos * r2, c.y + sin * r2),
                    ],
                    ray_stroke,
                );
            }
        }
        Icon::Moon => {
            // Matematikailag pontos félhold két kör metszéspontjaiból
            let r1 = s * 0.42;
            let r2 = s * 0.35;
            let d = s * 0.25;
            let theta = -0.22 * PI; // jobb-felső bemetszés iránya
            let c2 = Pos2::new(c.x + theta.cos() * d, c.y + theta.sin() * d);

            let cos_phi1 = ((r1 * r1 + d * d - r2 * r2) / (2.0 * r1 * d)).clamp(-1.0, 1.0);
            let cos_phi2 = ((r2 * r2 + d * d - r1 * r1) / (2.0 * r2 * d)).clamp(-1.0, 1.0);
            let phi1 = cos_phi1.acos();
            let phi2 = cos_phi2.acos();

            let mut pts = Vec::with_capacity(30);
            // Külső körív: (theta + phi1) -> (theta + TAU - phi1)
            let outer_start = theta + phi1;
            let outer_end = theta + TAU - phi1;
            let outer_steps = 18;
            for i in 0..=outer_steps {
                let t = i as f32 / outer_steps as f32;
                let a = outer_start + (outer_end - outer_start) * t;
                pts.push(Pos2::new(c.x + a.cos() * r1, c.y + a.sin() * r1));
            }
            // Belső bemetsző ív vissza az első metszéspontig: (theta + PI + phi2) -> (theta + PI - phi2)
            let inner_start = theta + PI + phi2;
            let inner_end = theta + PI - phi2;
            let inner_steps = 12;
            for i in 1..inner_steps {
                let t = i as f32 / inner_steps as f32;
                let a = inner_start + (inner_end - inner_start) * t;
                pts.push(Pos2::new(c2.x + a.cos() * r2, c2.y + a.sin() * r2));
            }
            painter.add(Shape::closed_line(pts, stroke));
        }
        Icon::StarOutline => {
            let pts = star_points(c, s * 0.45, s * 0.195);
            painter.add(Shape::closed_line(pts, stroke));
        }
        Icon::StarFilled => {
            let pts = star_points(c, s * 0.46, s * 0.205);
            // 10 konvex háromszög a középpontból -> hibátlan kitöltés
            for i in 0..10 {
                let a = pts[i];
                let b = pts[(i + 1) % 10];
                painter.add(Shape::convex_polygon(vec![c, a, b], color, Stroke::NONE));
            }
        }
        Icon::Copy => {
            // Univerzális másolás ikon: két egymást fedő lap
            let front = Rect::from_min_max(pt(-0.22, -0.22), pt(0.74, 0.74));
            painter.rect_stroke(front, Rounding::same(s * 0.13), stroke);
            // Hátsó lap kilátszó bal-felső L-szegélye
            let back_pts = vec![
                pt(-0.22, 0.28),
                pt(-0.62, 0.28),
                pt(-0.74, 0.16),
                pt(-0.74, -0.62),
                pt(-0.62, -0.74),
                pt(0.16, -0.74),
                pt(0.28, -0.62),
                pt(0.28, -0.22),
            ];
            painter.add(Shape::line(back_pts, stroke));
        }
        Icon::FileText => {
            let doc = Rect::from_min_max(pt(-0.58, -0.76), pt(0.58, 0.76));
            painter.rect_stroke(doc, Rounding::same(s * 0.13), stroke);
            painter.line_segment([pt(-0.28, -0.26), pt(0.28, -0.26)], stroke);
            painter.line_segment([pt(-0.28, 0.06), pt(0.28, 0.06)], stroke);
            painter.line_segment([pt(-0.28, 0.38), pt(0.10, 0.38)], stroke);
        }
        Icon::Check => {
            let pts = vec![pt(-0.66, 0.04), pt(-0.18, 0.52), pt(0.70, -0.46)];
            painter.add(Shape::line(pts, Stroke::new((sw * 1.25).min(2.3), color)));
        }
        Icon::Folder => {
            let pts = vec![
                pt(-0.76, -0.58),
                pt(-0.18, -0.58),
                pt(0.02, -0.34),
                pt(0.76, -0.34),
                pt(0.76, 0.62),
                pt(-0.76, 0.62),
            ];
            painter.add(Shape::closed_line(pts, stroke));
        }
        Icon::History => {
            // Óra + visszaíves nyíl
            let r = s * 0.38;
            let steps = 16;
            let start = -0.68 * PI;
            let end = 0.92 * PI;
            let mut arc = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let a = start + (end - start) * t;
                arc.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
            }
            painter.add(Shape::line(arc, stroke));
            // Nyílhegy a bal-felső végen
            let tip = Pos2::new(c.x + start.cos() * r, c.y + start.sin() * r);
            painter.line_segment([tip, Pos2::new(tip.x, tip.y - s * 0.22)], stroke);
            painter.line_segment([tip, Pos2::new(tip.x + s * 0.22, tip.y)], stroke);
            // Óramutatók
            painter.line_segment([c, pt(0.0, -0.40)], stroke);
            painter.line_segment([c, pt(0.32, 0.16)], stroke);
        }
        Icon::ArrowUp => {
            painter.line_segment([pt(0.0, 0.68), pt(0.0, -0.62)], stroke);
            painter.add(Shape::line(
                vec![pt(-0.44, -0.18), pt(0.0, -0.64), pt(0.44, -0.18)],
                stroke,
            ));
        }
        Icon::ArrowDown => {
            painter.line_segment([pt(0.0, -0.68), pt(0.0, 0.62)], stroke);
            painter.add(Shape::line(
                vec![pt(-0.44, 0.18), pt(0.0, 0.64), pt(0.44, 0.18)],
                stroke,
            ));
        }
        Icon::ArrowRight => {
            painter.line_segment([pt(-0.68, 0.0), pt(0.62, 0.0)], stroke);
            painter.add(Shape::line(
                vec![pt(0.18, -0.44), pt(0.64, 0.0), pt(0.18, 0.44)],
                stroke,
            ));
        }
        Icon::Sparkle => {
            // 4-ágú csillag
            let pts = vec![
                pt(0.0, -0.78),
                pt(0.20, -0.20),
                pt(0.78, 0.0),
                pt(0.20, 0.20),
                pt(0.0, 0.78),
                pt(-0.20, 0.20),
                pt(-0.78, 0.0),
                pt(-0.20, -0.20),
            ];
            for i in 0..8 {
                let a = pts[i];
                let b = pts[(i + 1) % 8];
                painter.add(Shape::convex_polygon(vec![c, a, b], color, Stroke::NONE));
            }
        }
        Icon::Trash => {
            painter.line_segment([pt(-0.68, -0.42), pt(0.68, -0.42)], stroke);
            painter.line_segment([pt(-0.26, -0.72), pt(0.26, -0.72)], stroke);
            painter.line_segment([pt(-0.26, -0.72), pt(-0.26, -0.42)], stroke);
            painter.line_segment([pt(0.26, -0.72), pt(0.26, -0.42)], stroke);
            let body = vec![
                pt(-0.52, -0.42),
                pt(-0.42, 0.72),
                pt(0.42, 0.72),
                pt(0.52, -0.42),
            ];
            painter.add(Shape::line(body, stroke));
            painter.line_segment([pt(-0.14, -0.14), pt(-0.14, 0.44)], stroke);
            painter.line_segment([pt(0.14, -0.14), pt(0.14, 0.44)], stroke);
        }
        Icon::Terminal => {
            painter.add(Shape::line(
                vec![pt(-0.66, -0.44), pt(-0.18, 0.0), pt(-0.66, 0.44)],
                stroke,
            ));
            painter.line_segment([pt(0.04, 0.44), pt(0.68, 0.44)], stroke);
        }
    }
}

fn star_points(center: Pos2, r_outer: f32, r_inner: f32) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let a = -FRAC_PI_2 + (i as f32) * (PI / 5.0);
        let r = if i % 2 == 0 { r_outer } else { r_inner };
        pts.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
    }
    pts
}

/// Nem-kattintható ikon elem a layoutban.
pub fn draw_icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_icon(ui.painter(), rect, icon, color);
    }
    resp
}

/// Kattintható, ikon-alapú kompakt gomb (pl. csillag vagy keresés törlése X).
pub fn icon_only_button(
    ui: &mut egui::Ui,
    icon: Icon,
    icon_size: f32,
    box_size: Vec2,
    fg: Color32,
    fg_hover: Color32,
    bg_hover: Color32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(box_size, Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered() || resp.has_focus();
        if hovered && bg_hover != Color32::TRANSPARENT {
            ui.painter()
                .rect_filled(rect, Rounding::same(6.0), bg_hover);
        }
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(icon_size));
        paint_icon(
            ui.painter(),
            icon_rect,
            icon,
            if hovered { fg_hover } else { fg },
        );
    }
    resp
}

/// Egységes, modern gomb vektoros ikonnal és opcionális szöveggel.
pub fn pill_button(
    ui: &mut egui::Ui,
    icon: Option<Icon>,
    label: &str,
    style: PillButtonStyle,
) -> egui::Response {
    let has_text = !label.is_empty();
    let font_id = FontId::proportional(style.font_size);
    let galley = if has_text {
        let text = if style.strong {
            egui::WidgetText::RichText(egui::RichText::new(label).strong().size(style.font_size))
        } else {
            egui::WidgetText::RichText(egui::RichText::new(label).size(style.font_size))
        };
        Some(text.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, font_id))
    } else {
        None
    };

    let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
    let icon_w = if icon.is_some() { style.icon_size } else { 0.0 };
    let gap = if icon.is_some() && has_text { 6.0 } else { 0.0 };
    let content_w = icon_w + gap + text_w;
    let total_w = (content_w + style.pad_x * 2.0).max(style.min_width);

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, style.height), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let bg = if hovered { style.bg_hover } else { style.bg };
        let border = if hovered {
            style.border_hover
        } else {
            style.border
        };
        let fg = if hovered { style.fg_hover } else { style.fg };

        let stroke = if border == Color32::TRANSPARENT {
            Stroke::NONE
        } else {
            Stroke::new(1.2_f32, border)
        };
        ui.painter()
            .rect(rect, Rounding::same(style.rounding), bg, stroke);

        let mut x = rect.center().x - content_w * 0.5;
        if let Some(ic) = icon {
            let icon_rect = Rect::from_center_size(
                Pos2::new(x + style.icon_size * 0.5, rect.center().y),
                Vec2::splat(style.icon_size),
            );
            paint_icon(ui.painter(), icon_rect, ic, fg);
            x += style.icon_size + gap;
        }
        if let Some(g) = galley {
            let text_pos = Pos2::new(x, rect.center().y - g.size().y * 0.5);
            ui.painter().galley_with_override_text_color(text_pos, g, fg);
        }
    }

    resp
}
