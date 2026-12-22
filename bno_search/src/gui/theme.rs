use eframe::egui::{self, Color32, Rounding, Stroke, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub bg_main: Color32,
    pub bg_surface: Color32,
    pub bg_subtle: Color32,
    pub card_hover: Color32,
    pub border: Color32,
    pub border_focus: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub badge_bg: Color32,
    pub badge_border: Color32,
    pub badge_text: Color32,
    pub action_primary: Color32,
    pub action_primary_hover: Color32,
    pub action_text: Color32,
    pub toggle_active_bg: Color32,
    pub toggle_active_hover: Color32,
    pub toggle_active_border: Color32,
    pub toggle_active_fg: Color32,
    pub btn_sec_bg: Color32,
    pub btn_sec_hover: Color32,
    pub pill_bg: Color32,
    pub pill_border: Color32,
    pub pill_text: Color32,
    pub syn_bg: Color32,
    pub syn_border: Color32,
    pub syn_text: Color32,
    pub success: Color32,
    pub success_hover: Color32,
    pub warn_bg: Color32,
    pub warn_text: Color32,
    pub star_active: Color32,
    pub star_inactive: Color32,
    pub danger_text: Color32,
}

impl ThemePalette {
    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg_main: Color32::from_rgb(0xE8, 0xF2, 0xFC),          // #E8F2FC tiszta orvosi világoskék
            bg_surface: Color32::WHITE,                             // #FFFFFF fehér kártyák és fejléc
            bg_subtle: Color32::from_rgb(0xF3, 0xF8, 0xFD),        // #F3F8FD keresőmező és inaktív gomb
            card_hover: Color32::from_rgb(0xF7, 0xFB, 0xFF),       // #F7FBFF enyhe kártya hover
            border: Color32::from_rgb(0xC8, 0xDC, 0xF0),           // #C8DCF0 világoskék szegély
            border_focus: Color32::from_rgb(0x03, 0x69, 0xA1),     // #0369A1 aktív kijelölés
            text_primary: Color32::from_rgb(0x0F, 0x17, 0x2A),     // #0F172A mély éjkék főszöveg
            text_secondary: Color32::from_rgb(0x33, 0x41, 0x55),   // #334155 olvasható másodlagos szöveg
            text_muted: Color32::from_rgb(0x64, 0x74, 0x8B),       // #64748B lágy meta szöveg
            badge_bg: Color32::from_rgb(0xDB, 0xEA, 0xFE),         // #DBEAFE világoskék BNO kód pill
            badge_border: Color32::from_rgb(0x93, 0xC5, 0xFD),     // #93C5FD pill keret
            badge_text: Color32::from_rgb(0x07, 0x26, 0x4A),       // #07264A kontrasztos kód szöveg
            action_primary: Color32::from_rgb(0x03, 0x69, 0xA1),   // #0369A1 fő orvosi kék CTA
            action_primary_hover: Color32::from_rgb(0x07, 0x59, 0x85),
            action_text: Color32::from_rgb(0x03, 0x69, 0xA1),      // #0369A1 link / műveleti szín
            toggle_active_bg: Color32::from_rgb(0x03, 0x69, 0xA1), // #0369A1 egyértelmű bekapcsolt gomb
            toggle_active_hover: Color32::from_rgb(0x07, 0x59, 0x85),
            toggle_active_border: Color32::from_rgb(0x07, 0x59, 0x85),
            toggle_active_fg: Color32::WHITE,
            btn_sec_bg: Color32::from_rgb(0xF8, 0xFA, 0xFC),       // #F8FAFC visszafogott másodlagos gomb
            btn_sec_hover: Color32::from_rgb(0xE0, 0xF2, 0xFE),    // #E0F2FE kék hover
            pill_bg: Color32::from_rgb(0xF1, 0xF5, 0xF9),          // #F1F5F9 semleges szinonima pill
            pill_border: Color32::from_rgb(0xE2, 0xE8, 0xF0),      // #E2E8F0 finom pill keret
            pill_text: Color32::from_rgb(0x47, 0x55, 0x69),        // #475569 semleges pill szöveg
            syn_bg: Color32::from_rgb(0xD1, 0xFA, 0xE5),           // #D1FAE5 kiemelt találati szinonima
            syn_border: Color32::from_rgb(0x6E, 0xE7, 0xB7),       // #6EE7B7 találati pill keret
            syn_text: Color32::from_rgb(0x06, 0x5F, 0x46),         // #065F46 mély smaragdzöld
            success: Color32::from_rgb(0x04, 0x78, 0x57),          // #047857 másolva zöld
            success_hover: Color32::from_rgb(0x06, 0x5F, 0x46),
            warn_bg: Color32::from_rgb(0xFE, 0xF3, 0xC7),          // #FEF3C7 elírásjavítás háttér
            warn_text: Color32::from_rgb(0x78, 0x35, 0x0F),        // #78350F elírásjavítás szöveg
            star_active: Color32::from_rgb(0xD9, 0x77, 0x06),      // #D97706 arany kedvenc csillag
            star_inactive: Color32::from_rgb(0x94, 0xA3, 0xB8),    // #94A3B8 halvány üres csillag
            danger_text: Color32::from_rgb(0xB9, 0x1C, 0x1C),
        }
    }

    pub fn dark() -> Self {
        Self {
            is_dark: true,
            bg_main: Color32::from_rgb(0x0B, 0x13, 0x24),
            bg_surface: Color32::from_rgb(0x13, 0x1E, 0x33),
            bg_subtle: Color32::from_rgb(0x1B, 0x29, 0x42),
            card_hover: Color32::from_rgb(0x18, 0x27, 0x40),
            border: Color32::from_rgb(0x28, 0x3A, 0x5A),
            border_focus: Color32::from_rgb(0x38, 0xBD, 0xF8),
            text_primary: Color32::from_rgb(0xF8, 0xFA, 0xFC),
            text_secondary: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            text_muted: Color32::from_rgb(0x88, 0x99, 0xB0),
            badge_bg: Color32::from_rgb(0x1E, 0x3A, 0x5F),
            badge_border: Color32::from_rgb(0x38, 0xBD, 0xF8),
            badge_text: Color32::from_rgb(0xF0, 0xF9, 0xFF),
            action_primary: Color32::from_rgb(0x02, 0x84, 0xC7),
            action_primary_hover: Color32::from_rgb(0x03, 0x69, 0xA1),
            action_text: Color32::from_rgb(0x38, 0xBD, 0xF8),
            toggle_active_bg: Color32::from_rgb(0x02, 0x84, 0xC7),
            toggle_active_hover: Color32::from_rgb(0x0E, 0xA5, 0xE9),
            toggle_active_border: Color32::from_rgb(0x38, 0xBD, 0xF8),
            toggle_active_fg: Color32::WHITE,
            btn_sec_bg: Color32::from_rgb(0x1B, 0x29, 0x42),
            btn_sec_hover: Color32::from_rgb(0x24, 0x38, 0x5B),
            pill_bg: Color32::from_rgb(0x1B, 0x29, 0x42),
            pill_border: Color32::from_rgb(0x2D, 0x3F, 0x61),
            pill_text: Color32::from_rgb(0x94, 0xA3, 0xB8),
            syn_bg: Color32::from_rgb(0x13, 0x4E, 0x3A),
            syn_border: Color32::from_rgb(0x34, 0xD3, 0x99),
            syn_text: Color32::from_rgb(0xA7, 0xF3, 0xD0),
            success: Color32::from_rgb(0x10, 0xB9, 0x81),
            success_hover: Color32::from_rgb(0x05, 0x96, 0x69),
            warn_bg: Color32::from_rgb(0x45, 0x2B, 0x0D),
            warn_text: Color32::from_rgb(0xFC, 0xD3, 0x4D),
            star_active: Color32::from_rgb(0xFB, 0xBF, 0x24),
            star_inactive: Color32::from_rgb(0x64, 0x74, 0x8B),
            danger_text: Color32::from_rgb(0xF8, 0x71, 0x71),
        }
    }

    pub fn for_mode(dark_mode: bool) -> Self {
        if dark_mode {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, pal: &ThemePalette) {
    let mut visuals = if pal.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = pal.bg_main;
    visuals.window_fill = pal.bg_surface;
    visuals.extreme_bg_color = pal.bg_subtle;
    visuals.faint_bg_color = pal.bg_subtle;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.badge_bg;
    visuals.selection.stroke = Stroke::new(1.0_f32, pal.border_focus);

    let rounding = Rounding::same(8.0);
    visuals.widgets.noninteractive.rounding = rounding;
    visuals.widgets.noninteractive.bg_fill = pal.bg_surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);

    visuals.widgets.inactive.rounding = rounding;
    visuals.widgets.inactive.bg_fill = pal.bg_subtle;
    visuals.widgets.inactive.weak_bg_fill = pal.bg_subtle;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);

    visuals.widgets.hovered.rounding = rounding;
    visuals.widgets.hovered.bg_fill = pal.badge_bg;
    visuals.widgets.hovered.weak_bg_fill = pal.badge_bg;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, pal.border_focus);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.badge_text);

    visuals.widgets.active.rounding = rounding;
    visuals.widgets.active.bg_fill = pal.action_primary;
    visuals.widgets.active.bg_stroke = Stroke::new(1.2_f32, pal.border_focus);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.scroll.bar_width = 7.0;
    ctx.set_style(style);
}
