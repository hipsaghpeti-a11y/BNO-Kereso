use eframe::egui::{self, Color32, Rounding, Stroke, Visuals};
use serde::{Deserialize, Serialize};

/// Választható vizuális témák — mindegyik saját világos és sötét palettával rendelkezik.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemePreset {
    #[default]
    Med,
    Lotus,
    EyeCare,
    Rubin,
}

impl ThemePreset {
    pub const ALL: &'static [ThemePreset] = &[
        ThemePreset::Med,
        ThemePreset::Lotus,
        ThemePreset::EyeCare,
        ThemePreset::Rubin,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Med => "Med",
            Self::Lotus => "Lotus",
            Self::EyeCare => "EyeCare",
            Self::Rubin => "Rubin",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Med => "Orvosi kék (klasszikus)",
            Self::Lotus => "Magenta & olíva",
            Self::EyeCare => "Szépia / szemkímélő pergamen",
            Self::Rubin => "Rubinvörös & arany",
        }
    }

    /// A téma fő előnézeti pötty-színe a témaválasztóban.
    pub fn swatch_color(self, dark_mode: bool) -> Color32 {
        ThemePalette::for_preset(self, dark_mode).action_primary
    }
}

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
    pub fn med_light() -> Self {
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
            action_primary: Color32::from_rgb(0x03, 0x69, 0xA1),   // #0369A1 fő orvosi kék CTA (5.93:1 AA)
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

    pub fn med_dark() -> Self {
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
            action_primary: Color32::from_rgb(0x03, 0x69, 0xA1),   // #0369A1 (5.93:1 AA fehér szöveggel)
            action_primary_hover: Color32::from_rgb(0x07, 0x59, 0x85),
            action_text: Color32::from_rgb(0x38, 0xBD, 0xF8),
            toggle_active_bg: Color32::from_rgb(0x03, 0x69, 0xA1),
            toggle_active_hover: Color32::from_rgb(0x07, 0x59, 0x85),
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

    /// Lotus Therme – Nappali (#A0147A magenta + #8CBF30 olíva-lime).
    pub fn lotus_light() -> Self {
        Self {
            is_dark: false,
            bg_main: Color32::from_rgb(0xF6, 0xF1, 0xF5),          // #F6F1F5 lágy orchidea-alabástrom
            bg_surface: Color32::WHITE,                             // #FFFFFF fehér kártyák
            bg_subtle: Color32::from_rgb(0xFB, 0xF8, 0xFA),        // #FBF8FA keresőmező és másodlagos gombok
            card_hover: Color32::from_rgb(0xFD, 0xF5, 0xFB),       // #FDF5FB finom hover
            border: Color32::from_rgb(0xE4, 0xD6, 0xE1),           // #E4D6E1 meleg lila-szürke szegély
            border_focus: Color32::from_rgb(0xA0, 0x14, 0x7A),     // #A0147A lotus magenta
            text_primary: Color32::from_rgb(0x24, 0x19, 0x22),     // #241922 mély padlizsán-fekete (16.97:1)
            text_secondary: Color32::from_rgb(0x59, 0x46, 0x55),   // #594655 (8.63:1)
            text_muted: Color32::from_rgb(0x7A, 0x66, 0x76),       // #7A6676 (5.26:1)
            badge_bg: Color32::from_rgb(0xFC, 0xE8, 0xF6),         // #FCE8F6 lótusz-púder pill
            badge_border: Color32::from_rgb(0xE6, 0xB3, 0xD8),     // #E6B3D8
            badge_text: Color32::from_rgb(0x6D, 0x0E, 0x54),       // #6D0E54 (9.78:1)
            action_primary: Color32::from_rgb(0xA0, 0x14, 0x7A),   // #A0147A (7.30:1 AAA fehérrel)
            action_primary_hover: Color32::from_rgb(0x86, 0x10, 0x66),
            action_text: Color32::from_rgb(0xA0, 0x14, 0x7A),      // #A0147A
            toggle_active_bg: Color32::from_rgb(0xA0, 0x14, 0x7A),
            toggle_active_hover: Color32::from_rgb(0x86, 0x10, 0x66),
            toggle_active_border: Color32::from_rgb(0x86, 0x10, 0x66),
            toggle_active_fg: Color32::WHITE,
            btn_sec_bg: Color32::from_rgb(0xFB, 0xF8, 0xFA),
            btn_sec_hover: Color32::from_rgb(0xFC, 0xE8, 0xF6),
            pill_bg: Color32::from_rgb(0xF4, 0xEF, 0xF3),          // #F4EFF3
            pill_border: Color32::from_rgb(0xE4, 0xD6, 0xE1),      // #E4D6E1
            pill_text: Color32::from_rgb(0x59, 0x46, 0x55),        // #594655
            syn_bg: Color32::from_rgb(0xEF, 0xF7, 0xE1),           // #EFF7E1 logó zöldjéből
            syn_border: Color32::from_rgb(0xB8, 0xDB, 0x75),       // #B8DB75
            syn_text: Color32::from_rgb(0x3D, 0x5A, 0x12),         // #3D5A12 (7.14:1)
            success: Color32::from_rgb(0x4A, 0x6B, 0x16),          // #4A6B16 (6.17:1)
            success_hover: Color32::from_rgb(0x3D, 0x5A, 0x12),
            warn_bg: Color32::from_rgb(0xFE, 0xF3, 0xC7),
            warn_text: Color32::from_rgb(0x78, 0x35, 0x0F),
            star_active: Color32::from_rgb(0xC8, 0x8A, 0x14),      // #C88A14 arany-borostyán
            star_inactive: Color32::from_rgb(0xA8, 0x94, 0xA4),
            danger_text: Color32::from_rgb(0xB9, 0x1C, 0x1C),
        }
    }

    /// Lotus Therme – Éjszakai Spa.
    pub fn lotus_dark() -> Self {
        Self {
            is_dark: true,
            bg_main: Color32::from_rgb(0x16, 0x10, 0x15),          // #161015 mély padlizsán
            bg_surface: Color32::from_rgb(0x21, 0x17, 0x20),       // #211720
            bg_subtle: Color32::from_rgb(0x2B, 0x1E, 0x29),        // #2B1E29
            card_hover: Color32::from_rgb(0x33, 0x23, 0x30),       // #332330
            border: Color32::from_rgb(0x42, 0x2E, 0x3E),           // #422E3E
            border_focus: Color32::from_rgb(0xD4, 0x4A, 0xB0),     // #D44AB0
            text_primary: Color32::from_rgb(0xF7, 0xF2, 0xF6),     // #F7F2F6
            text_secondary: Color32::from_rgb(0xD6, 0xC7, 0xD3),   // #D6C7D3
            text_muted: Color32::from_rgb(0x9E, 0x8B, 0x9A),       // #9E8B9A
            badge_bg: Color32::from_rgb(0x38, 0x18, 0x30),         // #381830
            badge_border: Color32::from_rgb(0xC9, 0x3F, 0xA3),     // #C93FA3
            badge_text: Color32::from_rgb(0xF5, 0xB8, 0xE4),       // #F5B8E4 (9.59:1)
            action_primary: Color32::from_rgb(0xB5, 0x1B, 0x8B),   // #B51B8B (6.01:1 AA)
            action_primary_hover: Color32::from_rgb(0xCC, 0x29, 0x9F), // #CC299F (4.79:1 AA)
            action_text: Color32::from_rgb(0xE8, 0x79, 0xC9),      // #E879C9 (6.63:1 AA)
            toggle_active_bg: Color32::from_rgb(0xB5, 0x1B, 0x8B),
            toggle_active_hover: Color32::from_rgb(0xCC, 0x29, 0x9F),
            toggle_active_border: Color32::from_rgb(0xD4, 0x4A, 0xB0),
            toggle_active_fg: Color32::WHITE,
            btn_sec_bg: Color32::from_rgb(0x2B, 0x1E, 0x29),
            btn_sec_hover: Color32::from_rgb(0x3A, 0x26, 0x37),
            pill_bg: Color32::from_rgb(0x2B, 0x1E, 0x29),
            pill_border: Color32::from_rgb(0x42, 0x2E, 0x3E),
            pill_text: Color32::from_rgb(0xB8, 0xA6, 0xB4),
            syn_bg: Color32::from_rgb(0x22, 0x30, 0x12),           // #223012
            syn_border: Color32::from_rgb(0x74, 0xA3, 0x22),       // #74A322
            syn_text: Color32::from_rgb(0xC9, 0xEB, 0x8B),         // #C9EB8B (10.50:1)
            success: Color32::from_rgb(0x8C, 0xBF, 0x30),          // #8CBF30 eredeti logó zöld!
            success_hover: Color32::from_rgb(0x74, 0xA3, 0x22),
            warn_bg: Color32::from_rgb(0x42, 0x2B, 0x10),
            warn_text: Color32::from_rgb(0xFC, 0xD3, 0x4D),
            star_active: Color32::from_rgb(0xEA, 0xB3, 0x08),      // #EAB308
            star_inactive: Color32::from_rgb(0x7A, 0x66, 0x76),
            danger_text: Color32::from_rgb(0xF8, 0x71, 0x71),
        }
    }

    /// EyeCare – Pergamen (meleg szépia, csökkentett kék fény).
    pub fn eyecare_light() -> Self {
        Self {
            is_dark: false,
            bg_main: Color32::from_rgb(0xF2, 0xE8, 0xD2),          // #F2E8D2 meleg szépia háttér
            bg_surface: Color32::from_rgb(0xFB, 0xF5, 0xE6),       // #FBF5E6 lágy pergamen kártyák
            bg_subtle: Color32::from_rgb(0xEF, 0xE4, 0xCC),        // #EFE4CC keresőmező
            card_hover: Color32::from_rgb(0xF6, 0xED, 0xDA),       // #F6EDDA
            border: Color32::from_rgb(0xD8, 0xC7, 0xA4),           // #D8C7A4
            border_focus: Color32::from_rgb(0x8F, 0x5B, 0x12),     // #8F5B12 mély borostyán
            text_primary: Color32::from_rgb(0x3B, 0x2F, 0x1E),     // #3B2F1E (11.98:1 AAA)
            text_secondary: Color32::from_rgb(0x5C, 0x4B, 0x32),   // #5C4B32 (7.70:1 AAA)
            text_muted: Color32::from_rgb(0x78, 0x65, 0x4A),       // #78654A (5.14:1 AA)
            badge_bg: Color32::from_rgb(0xEB, 0xD9, 0xB4),         // #EBD9B4
            badge_border: Color32::from_rgb(0xCC, 0xA9, 0x6E),     // #CCA96E
            badge_text: Color32::from_rgb(0x4A, 0x35, 0x16),       // #4A3516 (8.34:1 AAA)
            action_primary: Color32::from_rgb(0x8F, 0x5B, 0x12),   // #8F5B12 (5.72:1 AA)
            action_primary_hover: Color32::from_rgb(0x74, 0x48, 0x0D),
            action_text: Color32::from_rgb(0x7A, 0x4C, 0x0E),      // #7A4C0E (6.73:1 AA)
            toggle_active_bg: Color32::from_rgb(0x8F, 0x5B, 0x12),
            toggle_active_hover: Color32::from_rgb(0x74, 0x48, 0x0D),
            toggle_active_border: Color32::from_rgb(0x74, 0x48, 0x0D),
            toggle_active_fg: Color32::WHITE,
            btn_sec_bg: Color32::from_rgb(0xEF, 0xE4, 0xCC),
            btn_sec_hover: Color32::from_rgb(0xE6, 0xD4, 0xAE),
            pill_bg: Color32::from_rgb(0xEC, 0xE1, 0xC8),
            pill_border: Color32::from_rgb(0xD8, 0xC7, 0xA4),
            pill_text: Color32::from_rgb(0x5C, 0x4B, 0x32),
            syn_bg: Color32::from_rgb(0xF5, 0xDD, 0xD0),           // #F5DDD0 meleg terrakotta
            syn_border: Color32::from_rgb(0xD4, 0x95, 0x7A),       // #D4957A
            syn_text: Color32::from_rgb(0x7C, 0x2D, 0x12),         // #7C2D12 (7.20:1 AAA)
            success: Color32::from_rgb(0x9A, 0x34, 0x12),          // #9A3412 (6.72:1 AA)
            success_hover: Color32::from_rgb(0x7C, 0x2D, 0x12),
            warn_bg: Color32::from_rgb(0xF8, 0xE3, 0xB4),
            warn_text: Color32::from_rgb(0x6B, 0x34, 0x08),
            star_active: Color32::from_rgb(0xB4, 0x69, 0x0E),
            star_inactive: Color32::from_rgb(0x9E, 0x8B, 0x6E),
            danger_text: Color32::from_rgb(0x9B, 0x2C, 0x2C),
        }
    }

    /// EyeCare – Éjszakai Borostyán.
    pub fn eyecare_dark() -> Self {
        Self {
            is_dark: true,
            bg_main: Color32::from_rgb(0x1B, 0x16, 0x10),          // #1B1610
            bg_surface: Color32::from_rgb(0x26, 0x1F, 0x16),       // #261F16
            bg_subtle: Color32::from_rgb(0x31, 0x28, 0x1D),        // #31281D
            card_hover: Color32::from_rgb(0x3A, 0x2F, 0x22),       // #3A2F22
            border: Color32::from_rgb(0x4A, 0x3D, 0x2C),           // #4A3D2C
            border_focus: Color32::from_rgb(0xE0, 0xA4, 0x4A),     // #E0A44A
            text_primary: Color32::from_rgb(0xEF, 0xE3, 0xCC),     // #EFE3CC (12.81:1 AAA)
            text_secondary: Color32::from_rgb(0xD1, 0xC0, 0xA1),   // #D1C0A1 (9.12:1 AAA)
            text_muted: Color32::from_rgb(0xA3, 0x90, 0x72),       // #A39072 (5.26:1 AA)
            badge_bg: Color32::from_rgb(0x3D, 0x30, 0x1D),         // #3D301D
            badge_border: Color32::from_rgb(0xC8, 0x92, 0x3E),     // #C8923E
            badge_text: Color32::from_rgb(0xF2, 0xD2, 0x9B),       // #F2D29B (8.83:1 AAA)
            action_primary: Color32::from_rgb(0x9A, 0x60, 0x12),   // #9A6012 (5.18:1 AA)
            action_primary_hover: Color32::from_rgb(0x80, 0x4D, 0x0B),
            action_text: Color32::from_rgb(0xE8, 0xB0, 0x58),      // #E8B058 (8.36:1 AAA)
            toggle_active_bg: Color32::from_rgb(0x9A, 0x60, 0x12),
            toggle_active_hover: Color32::from_rgb(0x80, 0x4D, 0x0B),
            toggle_active_border: Color32::from_rgb(0xE0, 0xA4, 0x4A),
            toggle_active_fg: Color32::WHITE,
            btn_sec_bg: Color32::from_rgb(0x31, 0x28, 0x1D),
            btn_sec_hover: Color32::from_rgb(0x42, 0x35, 0x25),
            pill_bg: Color32::from_rgb(0x31, 0x28, 0x1D),
            pill_border: Color32::from_rgb(0x4A, 0x3D, 0x2C),
            pill_text: Color32::from_rgb(0xBB, 0xA8, 0x8A),
            syn_bg: Color32::from_rgb(0x3E, 0x22, 0x1A),           // #3E221A mély terrakotta
            syn_border: Color32::from_rgb(0xB8, 0x5D, 0x43),       // #B85D43
            syn_text: Color32::from_rgb(0xF5, 0xC2, 0xB3),         // #F5C2B3 (9.15:1 AAA)
            success: Color32::from_rgb(0xE0, 0x7A, 0x5F),          // #E07A5F (5.52:1 AA)
            success_hover: Color32::from_rgb(0xC8, 0x61, 0x46),
            warn_bg: Color32::from_rgb(0x43, 0x2D, 0x10),
            warn_text: Color32::from_rgb(0xF7, 0xD0, 0x80),
            star_active: Color32::from_rgb(0xE5, 0xA9, 0x3B),
            star_inactive: Color32::from_rgb(0x7C, 0x6B, 0x54),
            danger_text: Color32::from_rgb(0xF2, 0x8B, 0x82),
        }
    }

    /// Rubin – Világos (domináns piros / rubinvörös).
    pub fn rubin_light() -> Self {
        Self {
            is_dark: false,
            bg_main: Color32::from_rgb(0xF8, 0xF0, 0xF0),          // #F8F0F0 lágy meleg-rózsa fehér
            bg_surface: Color32::WHITE,                             // #FFFFFF tiszta fehér kártyák
            bg_subtle: Color32::from_rgb(0xFB, 0xF6, 0xF6),        // #FBF6F6
            card_hover: Color32::from_rgb(0xFE, 0xF6, 0xF6),       // #FEF6F6
            border: Color32::from_rgb(0xE6, 0xD2, 0xD4),           // #E6D2D4
            border_focus: Color32::from_rgb(0xB9, 0x1C, 0x1C),     // #B91C1C
            text_primary: Color32::from_rgb(0x23, 0x14, 0x16),     // #231416 (17.75:1 AAA)
            text_secondary: Color32::from_rgb(0x59, 0x3C, 0x40),   // #593C40 (9.79:1 AAA)
            text_muted: Color32::from_rgb(0x7A, 0x5B, 0x5F),       // #7A5B5F (6.02:1 AA)
            badge_bg: Color32::from_rgb(0xFE, 0xE2, 0xE2),         // #FEE2E2
            badge_border: Color32::from_rgb(0xFC, 0xA5, 0xA5),     // #FCA5A5
            badge_text: Color32::from_rgb(0x7F, 0x1D, 0x1D),       // #7F1D1D (8.20:1 AAA)
            action_primary: Color32::from_rgb(0xB9, 0x1C, 0x1C),   // #B91C1C (6.47:1 AA)
            action_primary_hover: Color32::from_rgb(0x99, 0x1B, 0x1B),
            action_text: Color32::from_rgb(0xB9, 0x1C, 0x1C),      // #B91C1C
            toggle_active_bg: Color32::from_rgb(0xB9, 0x1C, 0x1C),
            toggle_active_hover: Color32::from_rgb(0x99, 0x1B, 0x1B),
            toggle_active_border: Color32::from_rgb(0x99, 0x1B, 0x1B),
            toggle_active_fg: Color32::WHITE,
            btn_sec_bg: Color32::from_rgb(0xFB, 0xF6, 0xF6),
            btn_sec_hover: Color32::from_rgb(0xFE, 0xE2, 0xE2),
            pill_bg: Color32::from_rgb(0xF4, 0xEC, 0xEC),
            pill_border: Color32::from_rgb(0xE6, 0xD2, 0xD4),
            pill_text: Color32::from_rgb(0x59, 0x3C, 0x40),
            syn_bg: Color32::from_rgb(0xFE, 0xF9, 0xC3),           // #FEF9C3 meleg sárga kiemelés
            syn_border: Color32::from_rgb(0xFA, 0xCC, 0x15),       // #FACC15
            syn_text: Color32::from_rgb(0x71, 0x3F, 0x12),         // #713F12 (8.07:1 AAA)
            success: Color32::from_rgb(0xA1, 0x62, 0x07),          // #A16207 (4.92:1 AA)
            success_hover: Color32::from_rgb(0x85, 0x4D, 0x0E),
            warn_bg: Color32::from_rgb(0xFE, 0xF3, 0xC7),
            warn_text: Color32::from_rgb(0x78, 0x35, 0x0F),
            star_active: Color32::from_rgb(0xC2, 0x78, 0x03),
            star_inactive: Color32::from_rgb(0xA8, 0x8D, 0x90),
            danger_text: Color32::from_rgb(0x99, 0x1B, 0x1B),
        }
    }

    /// Rubin – Sötét (mély bordó-szén rubinvörös kiemeléssel).
    pub fn rubin_dark() -> Self {
        Self {
            is_dark: true,
            bg_main: Color32::from_rgb(0x17, 0x0F, 0x10),          // #170F10
            bg_surface: Color32::from_rgb(0x22, 0x16, 0x18),       // #221618
            bg_subtle: Color32::from_rgb(0x2D, 0x1D, 0x20),        // #2D1D20
            card_hover: Color32::from_rgb(0x38, 0x24, 0x28),       // #382428
            border: Color32::from_rgb(0x4A, 0x2F, 0x34),           // #4A2F34
            border_focus: Color32::from_rgb(0xF8, 0x71, 0x71),     // #F87171
            text_primary: Color32::from_rgb(0xFA, 0xF2, 0xF2),     // #FAF2F2 (15.93:1 AAA)
            text_secondary: Color32::from_rgb(0xDC, 0xC6, 0xC8),   // #DCC6C8 (10.83:1 AAA)
            text_muted: Color32::from_rgb(0xA6, 0x89, 0x8D),       // #A6898D (5.51:1 AA)
            badge_bg: Color32::from_rgb(0x3F, 0x19, 0x1E),         // #3F191E
            badge_border: Color32::from_rgb(0xDC, 0x26, 0x26),     // #DC2626
            badge_text: Color32::from_rgb(0xFE, 0xCA, 0xCA),       // #FECACA (10.60:1 AAA)
            action_primary: Color32::from_rgb(0xC8, 0x23, 0x33),   // #C82333 (5.61:1 AA)
            action_primary_hover: Color32::from_rgb(0xB9, 0x1C, 0x1C),
            action_text: Color32::from_rgb(0xF8, 0x71, 0x71),      // #F87171 (6.35:1 AA)
            toggle_active_bg: Color32::from_rgb(0xC8, 0x23, 0x33),
            toggle_active_hover: Color32::from_rgb(0xB9, 0x1C, 0x1C),
            toggle_active_border: Color32::from_rgb(0xF8, 0x71, 0x71),
            toggle_active_fg: Color32::WHITE,
            btn_sec_bg: Color32::from_rgb(0x2D, 0x1D, 0x20),
            btn_sec_hover: Color32::from_rgb(0x3E, 0x28, 0x2C),
            pill_bg: Color32::from_rgb(0x2D, 0x1D, 0x20),
            pill_border: Color32::from_rgb(0x4A, 0x2F, 0x34),
            pill_text: Color32::from_rgb(0xBF, 0xA3, 0xA7),
            syn_bg: Color32::from_rgb(0x3B, 0x2F, 0x10),           // #3B2F10 sötét arany-borostyán
            syn_border: Color32::from_rgb(0xCA, 0x8A, 0x04),       // #CA8A04
            syn_text: Color32::from_rgb(0xFD, 0xE0, 0x47),         // #FDE047 (9.96:1 AAA)
            success: Color32::from_rgb(0xFA, 0xCC, 0x15),          // #FACC15 (11.47:1 AAA)
            success_hover: Color32::from_rgb(0xEA, 0xB3, 0x08),
            warn_bg: Color32::from_rgb(0x45, 0x25, 0x12),
            warn_text: Color32::from_rgb(0xFD, 0xE6, 0x8A),
            star_active: Color32::from_rgb(0xFB, 0xBF, 0x24),
            star_inactive: Color32::from_rgb(0x7F, 0x64, 0x68),
            danger_text: Color32::from_rgb(0xFC, 0xA5, 0xA5),
        }
    }

    pub fn light() -> Self {
        Self::med_light()
    }

    pub fn dark() -> Self {
        Self::med_dark()
    }

    pub fn for_mode(dark_mode: bool) -> Self {
        Self::for_preset(ThemePreset::Med, dark_mode)
    }

    pub fn for_preset(preset: ThemePreset, dark_mode: bool) -> Self {
        match (preset, dark_mode) {
            (ThemePreset::Med, false) => Self::med_light(),
            (ThemePreset::Med, true) => Self::med_dark(),
            (ThemePreset::Lotus, false) => Self::lotus_light(),
            (ThemePreset::Lotus, true) => Self::lotus_dark(),
            (ThemePreset::EyeCare, false) => Self::eyecare_light(),
            (ThemePreset::EyeCare, true) => Self::eyecare_dark(),
            (ThemePreset::Rubin, false) => Self::rubin_light(),
            (ThemePreset::Rubin, true) => Self::rubin_dark(),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn relative_luminance(c: Color32) -> f64 {
        fn lin(ch: u8) -> f64 {
            let v = ch as f64 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }

    fn contrast_ratio(fg: Color32, bg: Color32) -> f64 {
        let l1 = relative_luminance(fg);
        let l2 = relative_luminance(bg);
        (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
    }

    #[test]
    fn all_theme_palettes_meet_wcag_aa() {
        for &preset in ThemePreset::ALL {
            for &dark in &[false, true] {
                let p = ThemePalette::for_preset(preset, dark);
                let label = format!("{:?} ({})", preset, if dark { "dark" } else { "light" });
                let checks = [
                    ("text_primary/bg_surface", p.text_primary, p.bg_surface),
                    ("text_primary/bg_main", p.text_primary, p.bg_main),
                    ("text_secondary/bg_surface", p.text_secondary, p.bg_surface),
                    ("text_muted/bg_surface", p.text_muted, p.bg_surface),
                    ("badge_text/badge_bg", p.badge_text, p.badge_bg),
                    ("cta_white/action_primary", Color32::WHITE, p.action_primary),
                    (
                        "cta_white/action_primary_hover",
                        Color32::WHITE,
                        p.action_primary_hover,
                    ),
                    ("action_text/bg_surface", p.action_text, p.bg_surface),
                    ("syn_text/syn_bg", p.syn_text, p.syn_bg),
                    ("pill_text/pill_bg", p.pill_text, p.pill_bg),
                    ("success/bg_surface", p.success, p.bg_surface),
                ];
                for (pair, fg, bg) in checks {
                    let cr = contrast_ratio(fg, bg);
                    assert!(
                        cr >= 4.5,
                        "WCAG AA fail in {} for {}: {:.2}:1 (< 4.5:1)",
                        label,
                        pair,
                        cr
                    );
                }
            }
        }
    }
}
