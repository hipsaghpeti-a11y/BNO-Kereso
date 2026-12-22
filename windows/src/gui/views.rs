use crate::engine::SearchEngine;
use crate::gui::icons::{draw_icon, icon_only_button, pill_button, Icon, PillButtonStyle};
use crate::gui::persistence::{UiState, WindowMode};
use crate::gui::theme::{ThemePalette, ThemePreset};
use crate::models::{AlgorithmKind, SearchHit, SearchResponse};
use crate::text::normalize::{normalize_text, tokenize};
use eframe::egui::{self, Color32, CursorIcon, Margin, RichText, Rounding, Stroke, Vec2};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Breakpoint {
    Mini,    // < 480 px
    Compact, // 480..=860 px
    Wide,    // > 860 px
}

impl Breakpoint {
    pub fn from_width(width: f32) -> Self {
        if width < 480.0 {
            Self::Mini
        } else if width <= 860.0 {
            Self::Compact
        } else {
            Self::Wide
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeTab {
    Favorites,
    Chapters,
    History,
}

#[derive(Default)]
pub struct FrameActions {
    pub copy_text: Option<(String, String)>, // (text_to_copy, display_name_for_recent)
    pub toggle_favorite: Option<String>,
    pub select_chapter: Option<String>,
    pub set_query: Option<String>,
    pub remove_recent_search: Option<String>,
    pub clear_history: bool,
    pub clear_search: bool,
    pub toggle_pin: bool,
    pub toggle_window_mode: bool,
    pub toggle_theme: bool,
    pub set_theme_preset: Option<ThemePreset>,
    pub dev_mode_changed: bool,
    pub select_hit_index: Option<usize>,
}

fn toggle_style(pal: &ThemePalette, active: bool, height: f32) -> PillButtonStyle {
    if active {
        PillButtonStyle {
            bg: pal.toggle_active_bg,
            bg_hover: pal.toggle_active_hover,
            border: pal.toggle_active_border,
            border_hover: pal.toggle_active_border,
            fg: pal.toggle_active_fg,
            fg_hover: pal.toggle_active_fg,
            rounding: 8.0,
            height,
            font_size: 12.2,
            icon_size: 13.5,
            pad_x: 10.0,
            strong: true,
            min_width: 0.0,
        }
    } else {
        PillButtonStyle {
            bg: pal.btn_sec_bg,
            bg_hover: pal.btn_sec_hover,
            border: pal.border,
            border_hover: pal.border_focus,
            fg: pal.text_secondary,
            fg_hover: pal.text_primary,
            rounding: 8.0,
            height,
            font_size: 12.2,
            icon_size: 13.5,
            pad_x: 10.0,
            strong: false,
            min_width: 0.0,
        }
    }
}

fn primary_cta_style(pal: &ThemePalette, copied: bool, height: f32) -> PillButtonStyle {
    PillButtonStyle {
        bg: if copied { pal.success } else { pal.action_primary },
        bg_hover: if copied {
            pal.success_hover
        } else {
            pal.action_primary_hover
        },
        border: Color32::TRANSPARENT,
        border_hover: Color32::TRANSPARENT,
        fg: Color32::WHITE,
        fg_hover: Color32::WHITE,
        rounding: 8.0,
        height,
        font_size: 12.5,
        icon_size: 14.0,
        pad_x: 12.0,
        strong: true,
        min_width: 0.0,
    }
}

fn secondary_copy_style(
    pal: &ThemePalette,
    selected: bool,
    copied: bool,
    height: f32,
) -> PillButtonStyle {
    if copied {
        return primary_cta_style(pal, true, height);
    }
    if selected {
        PillButtonStyle {
            bg: pal.badge_bg,
            bg_hover: pal.action_primary,
            border: pal.badge_border,
            border_hover: pal.action_primary,
            fg: pal.action_text,
            fg_hover: Color32::WHITE,
            rounding: 7.0,
            height,
            font_size: 12.0,
            icon_size: 13.0,
            pad_x: 10.0,
            strong: true,
            min_width: 0.0,
        }
    } else {
        PillButtonStyle {
            bg: pal.btn_sec_bg,
            bg_hover: pal.btn_sec_hover,
            border: pal.border,
            border_hover: pal.border_focus,
            fg: pal.text_secondary,
            fg_hover: pal.action_text,
            rounding: 7.0,
            height,
            font_size: 12.0,
            icon_size: 13.0,
            pad_x: 10.0,
            strong: false,
            min_width: 0.0,
        }
    }
}

fn tab_style(pal: &ThemePalette, active: bool) -> PillButtonStyle {
    if active {
        PillButtonStyle {
            bg: pal.toggle_active_bg,
            bg_hover: pal.toggle_active_hover,
            border: pal.toggle_active_border,
            border_hover: pal.toggle_active_border,
            fg: pal.toggle_active_fg,
            fg_hover: pal.toggle_active_fg,
            rounding: 8.0,
            height: 30.0,
            font_size: 12.5,
            icon_size: 13.5,
            pad_x: 12.0,
            strong: true,
            min_width: 0.0,
        }
    } else {
        PillButtonStyle {
            bg: Color32::TRANSPARENT,
            bg_hover: pal.bg_surface,
            border: Color32::TRANSPARENT,
            border_hover: pal.border,
            fg: pal.text_secondary,
            fg_hover: pal.text_primary,
            rounding: 8.0,
            height: 30.0,
            font_size: 12.5,
            icon_size: 13.5,
            pad_x: 11.0,
            strong: false,
            min_width: 0.0,
        }
    }
}

pub fn render_code_badge(ui: &mut egui::Ui, code: &str, pal: &ThemePalette, large: bool) {
    let font_size = if large { 14.5 } else { 12.5 };
    let pad = if large {
        Margin::symmetric(10.0, 4.0)
    } else {
        Margin::symmetric(7.0, 2.5)
    };
    egui::Frame::none()
        .fill(pal.badge_bg)
        .rounding(Rounding::same(6.0))
        .stroke(Stroke::new(1.0_f32, pal.badge_border))
        .inner_margin(pad)
        .show(ui, |ui| {
            ui.label(
                RichText::new(code)
                    .monospace()
                    .strong()
                    .size(font_size)
                    .color(pal.badge_text),
            );
        });
}

fn is_recently_copied(copied_code: &Option<(String, Instant)>, code: &str) -> bool {
    copied_code
        .as_ref()
        .is_some_and(|(c, t)| c == code && t.elapsed().as_secs_f32() < 1.8)
}

fn synonym_matches_query(syn: &str, norm_query: &str, query_tokens: &[String]) -> bool {
    if norm_query.len() < 2 {
        return false;
    }
    let norm_syn = normalize_text(syn);
    if norm_syn.is_empty() {
        return false;
    }
    if norm_syn == norm_query || norm_syn.contains(norm_query) {
        return true;
    }
    if query_tokens.is_empty() {
        return false;
    }
    let syn_tokens = tokenize(&norm_syn);
    query_tokens.iter().any(|qt| {
        if qt.len() < 2 {
            return false;
        }
        syn_tokens
            .iter()
            .any(|st| st == qt || (qt.len() >= 3 && (st.contains(qt.as_str()) || qt.contains(st.as_str()))))
    })
}

pub fn render_top_toolbar(
    ui: &mut egui::Ui,
    bp: Breakpoint,
    logo_texture: Option<&egui::TextureHandle>,
    ui_state: &UiState,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    let is_mini = bp == Breakpoint::Mini;
    ui.horizontal(|ui| {
        // Új app logó (logo.png)
        if let Some(tex) = logo_texture {
            ui.add(egui::Image::new((tex.id(), Vec2::splat(24.0))).rounding(Rounding::same(5.0)));
        } else {
            egui::Frame::none()
                .fill(pal.action_primary)
                .rounding(Rounding::same(6.0))
                .inner_margin(Margin::symmetric(6.0, 2.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("B").strong().size(12.0).color(Color32::WHITE));
                });
        }

        ui.label(
            RichText::new("BNO-10 Kereső")
                .strong()
                .size(14.0)
                .color(pal.text_primary),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Világos / Sötét téma váltó
            let theme_icon = if ui_state.dark_mode {
                Icon::Sun
            } else {
                Icon::Moon
            };
            let theme_style = toggle_style(pal, false, 28.0).with_min_width(32.0);
            if pill_button(ui, Some(theme_icon), "", theme_style)
                .on_hover_text(if ui_state.dark_mode {
                    "Váltás világos módra"
                } else {
                    "Váltás sötét módra"
                })
                .clicked()
            {
                actions.toggle_theme = true;
            }

            // Téma-előbeállítás választó (Med / Lotus / EyeCare / Rubin)
            render_theme_preset_picker(ui, is_mini, ui_state, pal, actions);

            // Mini / Normál ablak váltó
            let is_mini_mode = ui_state.window_mode == WindowMode::MiniPortrait;
            let mode_icon = if is_mini_mode {
                Icon::NormalMode
            } else {
                Icon::MiniMode
            };
            let mode_text = if is_mini {
                ""
            } else if is_mini_mode {
                "Normál"
            } else {
                "Mini mód"
            };
            let mut mode_style = toggle_style(pal, is_mini_mode, 28.0);
            if is_mini {
                mode_style = mode_style.with_min_width(32.0);
                mode_style.pad_x = 6.0;
            }
            if pill_button(ui, Some(mode_icon), mode_text, mode_style)
                .on_hover_text("Álló Mini / Normál ablak váltása (Ctrl+M)")
                .clicked()
            {
                actions.toggle_window_mode = true;
            }

            // Felülre rögzítés (Always on Top) — egyértelmű, kontrasztos aktív állapot
            let pin_icon = if ui_state.always_on_top {
                Icon::PinFilled
            } else {
                Icon::Pin
            };
            let pin_text = if is_mini {
                ""
            } else if ui_state.always_on_top {
                "Rögzítve"
            } else {
                "Rögzítés"
            };
            let mut pin_style = toggle_style(pal, ui_state.always_on_top, 28.0);
            if is_mini {
                pin_style = pin_style.with_min_width(32.0);
                pin_style.pad_x = 6.0;
            }
            if pill_button(ui, Some(pin_icon), pin_text, pin_style)
                .on_hover_text("Ablak rögzítése felülre (Always on Top — Ctrl+T)")
                .clicked()
            {
                actions.toggle_pin = true;
            }
        });
    });
}

fn render_theme_preset_picker(
    ui: &mut egui::Ui,
    is_mini: bool,
    ui_state: &UiState,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    let popup_id = ui.make_persistent_id("theme_preset_popup_open");
    let mut is_open = ui.memory(|m| m.data.get_temp::<bool>(popup_id).unwrap_or(false));

    let active_preset = ui_state.theme_preset;
    let active_swatch = active_preset.swatch_color(ui_state.dark_mode);
    let label = if is_mini {
        ""
    } else {
        active_preset.display_name()
    };

    let height = 28.0_f32;
    let font_id = egui::FontId::proportional(12.2);
    let galley = if !label.is_empty() {
        Some(
            egui::WidgetText::RichText(RichText::new(label).strong().size(12.2))
                .into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, font_id),
        )
    } else {
        None
    };

    let dot_d = 10.0_f32;
    let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
    let gap = if galley.is_some() { 6.0 } else { 0.0 };
    let pad_x = if is_mini { 8.0 } else { 10.0 };
    let btn_w = (dot_d + gap + text_w + pad_x * 2.0).max(if is_mini { 32.0 } else { 0.0 });

    let (btn_rect, btn_resp) =
        ui.allocate_exact_size(Vec2::new(btn_w, height), egui::Sense::click());
    let btn_resp = btn_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Színtéma választása (Med, Lotus, EyeCare, Rubin)");

    if ui.is_rect_visible(btn_rect) {
        let hovered = btn_resp.hovered() || is_open;
        let bg = if hovered {
            pal.btn_sec_hover
        } else {
            pal.btn_sec_bg
        };
        let border = if is_open || btn_resp.hovered() {
            pal.border_focus
        } else {
            pal.border
        };
        let fg = if hovered {
            pal.text_primary
        } else {
            pal.text_secondary
        };

        ui.painter()
            .rect(btn_rect, Rounding::same(8.0), bg, Stroke::new(1.2_f32, border));

        let content_w = dot_d + gap + text_w;
        let mut x = btn_rect.center().x - content_w * 0.5;
        let dot_center = egui::pos2(x + dot_d * 0.5, btn_rect.center().y);
        ui.painter()
            .circle_filled(dot_center, dot_d * 0.5, active_swatch);
        ui.painter().circle_stroke(
            dot_center,
            dot_d * 0.5,
            Stroke::new(1.0_f32, Color32::from_white_alpha(80)),
        );
        x += dot_d + gap;

        if let Some(g) = galley {
            let text_pos = egui::pos2(x, btn_rect.center().y - g.size().y * 0.5);
            ui.painter()
                .galley_with_override_text_color(text_pos, g, fg);
        }
    }

    if btn_resp.clicked() {
        is_open = !is_open;
    }

    if is_open {
        let anchor = egui::pos2(btn_rect.right(), btn_rect.bottom() + 5.0);
        let mut close_menu = false;
        let area_resp = egui::Area::new(ui.make_persistent_id("theme_preset_popup_area"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::RIGHT_TOP)
            .fixed_pos(anchor)
            .show(ui.ctx(), |ui| {
                egui::Frame::none()
                    .fill(pal.bg_surface)
                    .rounding(Rounding::same(10.0))
                    .stroke(Stroke::new(1.2_f32, pal.border))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 6.0),
                        blur: 16.0,
                        spread: 0.0,
                        color: Color32::from_black_alpha(if pal.is_dark { 110 } else { 32 }),
                    })
                    .inner_margin(Margin::same(6.0))
                    .show(ui, |ui| {
                        ui.set_width(222.0);
                        ui.label(
                            RichText::new(if ui_state.dark_mode {
                                "SZÍNTÉMA (SÖTÉT MÓD)"
                            } else {
                                "SZÍNTÉMA (VILÁGOS MÓD)"
                            })
                            .small()
                            .strong()
                            .color(pal.text_muted),
                        );
                        ui.add_space(4.0);

                        for &preset in ThemePreset::ALL {
                            let is_sel = preset == active_preset;
                            let preview_pal =
                                ThemePalette::for_preset(preset, ui_state.dark_mode);
                            let row_h = 38.0_f32;
                            let (row_rect, row_resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), row_h),
                                egui::Sense::click(),
                            );
                            let row_resp = row_resp.on_hover_cursor(CursorIcon::PointingHand);

                            if ui.is_rect_visible(row_rect) {
                                let bg = if is_sel {
                                    pal.badge_bg
                                } else if row_resp.hovered() {
                                    pal.card_hover
                                } else {
                                    Color32::TRANSPARENT
                                };
                                let border = if is_sel {
                                    Stroke::new(1.0_f32, pal.badge_border)
                                } else {
                                    Stroke::NONE
                                };
                                ui.painter()
                                    .rect(row_rect, Rounding::same(8.0), bg, border);

                                // Két apró előnézeti színkör (főszín + sikerszín)
                                let cy = row_rect.center().y;
                                let p1 = egui::pos2(row_rect.left() + 14.0, cy);
                                ui.painter()
                                    .circle_filled(p1, 6.0, preview_pal.action_primary);
                                let p2 = egui::pos2(row_rect.left() + 24.0, cy + 3.0);
                                ui.painter().circle_filled(p2, 4.0, preview_pal.success);
                                ui.painter().circle_stroke(
                                    p2,
                                    4.0,
                                    Stroke::new(1.0_f32, pal.bg_surface),
                                );

                                // Cím + rövid leírás
                                let title_galley = egui::WidgetText::RichText(
                                    RichText::new(preset.display_name()).strong().size(12.8),
                                )
                                .into_galley(
                                    ui,
                                    Some(egui::TextWrapMode::Extend),
                                    f32::INFINITY,
                                    egui::FontId::proportional(12.8),
                                );
                                let desc_galley = egui::WidgetText::RichText(
                                    RichText::new(preset.description()).size(11.0),
                                )
                                .into_galley(
                                    ui,
                                    Some(egui::TextWrapMode::Extend),
                                    f32::INFINITY,
                                    egui::FontId::proportional(11.0),
                                );
                                let tx = row_rect.left() + 36.0;
                                ui.painter().galley_with_override_text_color(
                                    egui::pos2(tx, row_rect.top() + 4.5),
                                    title_galley,
                                    if is_sel {
                                        pal.badge_text
                                    } else {
                                        pal.text_primary
                                    },
                                );
                                ui.painter().galley_with_override_text_color(
                                    egui::pos2(tx, row_rect.top() + 20.5),
                                    desc_galley,
                                    pal.text_muted,
                                );

                                // Aktív pipa ikon
                                if is_sel {
                                    let check_rect = egui::Rect::from_center_size(
                                        egui::pos2(row_rect.right() - 15.0, cy),
                                        Vec2::splat(13.0),
                                    );
                                    crate::gui::icons::paint_icon(
                                        ui.painter(),
                                        check_rect,
                                        Icon::Check,
                                        pal.badge_text,
                                    );
                                }
                            }

                            if row_resp.clicked() {
                                actions.set_theme_preset = Some(preset);
                                close_menu = true;
                            }
                            ui.add_space(2.0);
                        }
                    });
            });

        // Bezárás Escape-re vagy külső kattintásra
        let esc_pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let clicked_outside = ui.input(|i| {
            if !i.pointer.any_click() {
                return false;
            }
            if let Some(pos) = i.pointer.interact_pos() {
                !area_resp.response.rect.contains(pos) && !btn_rect.contains(pos)
            } else {
                false
            }
        });
        if close_menu || esc_pressed || clicked_outside {
            is_open = false;
        }
    }

    ui.memory_mut(|m| m.data.insert_temp(popup_id, is_open));
}

#[allow(clippy::too_many_arguments)]
pub fn render_search_bar(
    ui: &mut egui::Ui,
    bp: Breakpoint,
    query: &mut String,
    focus_requested: &mut bool,
    filters_open: &mut bool,
    algorithm: &mut AlgorithmKind,
    selected_chapter: &mut String,
    dev_mode: &mut bool,
    chapters: &[String],
    last_response: Option<&SearchResponse>,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    let is_mini = bp == Breakpoint::Mini;
    let bar_h = 34.0;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let filter_btn_w = if is_mini { 36.0 } else { 98.0 };
        let total_w = ui.available_width();
        let search_box_w = (total_w - filter_btn_w - 8.0).max(120.0);

        // Keresőmező keret, amelyen BELÜL van a nagyító ikon és a törlés (X) gomb — így sosem csúszik ki a Szűrők gomb!
        let search_id = ui.make_persistent_id("main_search_input");
        let is_focused = ui.memory(|m| m.has_focus(search_id));

        let box_stroke = if is_focused {
            Stroke::new(1.5_f32, pal.border_focus)
        } else {
            Stroke::new(1.0_f32, pal.border)
        };

        egui::Frame::none()
            .fill(pal.bg_subtle)
            .rounding(Rounding::same(8.0))
            .stroke(box_stroke)
            .inner_margin(Margin::symmetric(8.0, 0.0))
            .show(ui, |ui| {
                ui.set_width((search_box_w - 18.0).max(100.0));
                ui.set_height(bar_h);
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    draw_icon(
                        ui,
                        Icon::Search,
                        15.0,
                        if is_focused {
                            pal.action_text
                        } else {
                            pal.text_muted
                        },
                    );

                    let clear_reserve = if query.is_empty() { 0.0 } else { 28.0 };
                    let edit_w = (ui.available_width() - clear_reserve).max(60.0);
                    let hint = if is_mini {
                        "BNO kód vagy diagnózis…"
                    } else {
                        "Keresés BNO kódra, diagnózisra, tünetre vagy latin névre…"
                    };

                    let edit = egui::TextEdit::singleline(query)
                        .id(search_id)
                        .frame(false)
                        .hint_text(RichText::new(hint).color(pal.text_muted))
                        .desired_width(edit_w)
                        .font(egui::TextStyle::Body);

                    let resp = ui.add(edit);
                    if *focus_requested {
                        resp.request_focus();
                        *focus_requested = false;
                    }

                    if !query.is_empty() {
                        if icon_only_button(
                            ui,
                            Icon::Close,
                            12.0,
                            Vec2::splat(22.0),
                            pal.text_muted,
                            pal.text_primary,
                            pal.badge_bg,
                        )
                        .on_hover_text("Keresés törlése (Esc)")
                        .clicked()
                        {
                            actions.clear_search = true;
                        }
                    }
                });
            });

        let has_active_filter =
            !selected_chapter.is_empty() || *algorithm != AlgorithmKind::HybridEnsemble || *dev_mode;
        let filter_active = *filters_open || has_active_filter;
        let filter_label = if is_mini { "" } else { "Szűrők" };
        let mut f_style = toggle_style(pal, filter_active, bar_h).with_min_width(filter_btn_w);
        if is_mini {
            f_style.pad_x = 0.0;
        }
        if pill_button(ui, Some(Icon::Sliders), filter_label, f_style)
            .on_hover_text("Szűrők és keresési beállítások")
            .clicked()
        {
            *filters_open = !*filters_open;
        }
    });

    if *filters_open {
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let combo_w = if is_mini { 200.0 } else { 240.0 };
            let chap_label = if selected_chapter.is_empty() {
                "Minden BNO főcsoport"
            } else {
                selected_chapter.as_str()
            };
            egui::ComboBox::from_id_salt("chapter_combo")
                .selected_text(chap_label)
                .width(combo_w)
                .show_ui(ui, |ui| {
                    ui.selectable_value(selected_chapter, String::new(), "Minden BNO főcsoport");
                    for ch in chapters {
                        ui.selectable_value(selected_chapter, ch.clone(), ch);
                    }
                });

            egui::ComboBox::from_id_salt("algo_combo")
                .selected_text(algorithm.display_name())
                .width(combo_w)
                .show_ui(ui, |ui| {
                    for &algo in AlgorithmKind::ALL {
                        ui.selectable_value(algorithm, algo, algo.display_name());
                    }
                });

            let dev_resp = ui
                .checkbox(dev_mode, "Fejlesztői mód (relevancia és időmérés)")
                .on_hover_text(
                    "Bekapcsolva megjeleníti a keresőmotor pontszámait és a futásidő-metrikákat.",
                );
            if dev_resp.changed() {
                actions.dev_mode_changed = true;
            }
        });
    }

    // Automatikus elírásjavítás jelzés (vektoros ArrowRight ikonnal, nincs több □ doboz)
    if let Some(resp) = last_response {
        if !resp.corrections.is_empty() {
            ui.add_space(5.0);
            egui::Frame::none()
                .fill(pal.warn_bg)
                .rounding(Rounding::same(6.0))
                .inner_margin(Margin::symmetric(10.0, 4.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        draw_icon(ui, Icon::Sparkle, 13.0, pal.warn_text);
                        ui.label(
                            RichText::new("Automatikus elírásjavítás:")
                                .small()
                                .strong()
                                .color(pal.warn_text),
                        );
                        for (idx, (from, to)) in resp.corrections.iter().enumerate() {
                            if idx > 0 {
                                ui.label(
                                    RichText::new(",")
                                        .small()
                                        .strong()
                                        .color(pal.warn_text),
                                );
                            }
                            ui.label(
                                RichText::new(from)
                                    .small()
                                    .strong()
                                    .color(pal.warn_text),
                            );
                            draw_icon(ui, Icon::ArrowRight, 11.5, pal.warn_text);
                            ui.label(
                                RichText::new(to)
                                    .small()
                                    .strong()
                                    .color(pal.warn_text),
                            );
                        }
                    });
                });
        }
    }

    // Aktív fejezetszűrő sáv
    if !selected_chapter.is_empty() {
        ui.add_space(5.0);
        egui::Frame::none()
            .fill(pal.badge_bg)
            .rounding(Rounding::same(6.0))
            .stroke(Stroke::new(1.0_f32, pal.badge_border))
            .inner_margin(Margin::symmetric(10.0, 4.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    draw_icon(ui, Icon::Folder, 13.0, pal.badge_text);
                    ui.label(
                        RichText::new(format!("Szűrve: {}", selected_chapter))
                            .small()
                            .strong()
                            .color(pal.badge_text),
                    );
                    if icon_only_button(
                        ui,
                        Icon::Close,
                        11.0,
                        Vec2::splat(20.0),
                        pal.badge_text,
                        pal.action_text,
                        pal.bg_surface,
                    )
                    .on_hover_text("Főcsoport-szűrő törlése")
                    .clicked()
                    {
                        selected_chapter.clear();
                    }
                });
            });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_home_view(
    ui: &mut egui::Ui,
    bp: Breakpoint,
    engine: &SearchEngine,
    ui_state: &UiState,
    home_tab: &mut HomeTab,
    copied_code: &Option<(String, Instant)>,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    let is_mini = bp == Breakpoint::Mini;

    // 3 füles kezdőlap: Gyorselérés | BNO Főcsoportok | Előzmények
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);

        let fav_lbl = if is_mini {
            format!("Gyors ({})", ui_state.favorites.len())
        } else {
            format!("Gyorselérés ({})", ui_state.favorites.len())
        };
        if pill_button(
            ui,
            Some(Icon::StarFilled),
            &fav_lbl,
            tab_style(pal, *home_tab == HomeTab::Favorites),
        )
        .clicked()
        {
            *home_tab = HomeTab::Favorites;
        }

        let chap_lbl = if is_mini {
            "Főcsoportok"
        } else {
            "BNO Főcsoportok"
        };
        if pill_button(
            ui,
            Some(Icon::Folder),
            chap_lbl,
            tab_style(pal, *home_tab == HomeTab::Chapters),
        )
        .clicked()
        {
            *home_tab = HomeTab::Chapters;
        }

        let hist_count = ui_state.history_count();
        let hist_lbl = if hist_count > 0 {
            format!("Előzmények ({})", hist_count)
        } else {
            "Előzmények".to_string()
        };
        if pill_button(
            ui,
            Some(Icon::History),
            &hist_lbl,
            tab_style(pal, *home_tab == HomeTab::History),
        )
        .clicked()
        {
            *home_tab = HomeTab::History;
        }

        if bp == Breakpoint::Wide {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let hint = match *home_tab {
                    HomeTab::Favorites => "Kattints egy kódra az azonnali vágólapra másoláshoz",
                    HomeTab::Chapters => "Válassz egy BNO-10 főcsoportot a böngészéshez",
                    HomeTab::History => "Korábbi keresések és legutóbb másolt kódok",
                };
                ui.label(RichText::new(hint).small().color(pal.text_muted));
            });
        }
    });

    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);

    egui::ScrollArea::vertical().show(ui, |ui| match *home_tab {
        HomeTab::Favorites => {
            ui.label(
                RichText::new("KITŰZÖTT GYAKORI DIAGNÓZISOK")
                    .small()
                    .strong()
                    .color(pal.text_muted),
            );
            ui.add_space(6.0);

            if ui_state.favorites.is_empty() {
                egui::Frame::none()
                    .fill(pal.bg_surface)
                    .rounding(Rounding::same(10.0))
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(Margin::same(16.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            draw_icon(ui, Icon::StarOutline, 16.0, pal.star_inactive);
                            ui.label(
                                RichText::new(
                                    "Még nincs kitűzött kedvenc BNO kód. Keresés után a csillag ikonnal tűzhetsz ki tételeket.",
                                )
                                .small()
                                .color(pal.text_secondary),
                            );
                        });
                    });
            } else {
                let cols = if bp == Breakpoint::Wide { 2 } else { 1 };
                let col_w = ((ui.available_width() - 10.0 * (cols as f32 - 1.0)) / cols as f32)
                    .max(180.0);
                egui::Grid::new("fav_grid")
                    .num_columns(cols)
                    .spacing([10.0, 8.0])
                    .min_col_width(col_w)
                    .max_col_width(col_w)
                    .show(ui, |ui| {
                        for (i, code) in ui_state.favorites.iter().enumerate() {
                            let rec_opt = engine.find_by_display_code(code);
                            let display_code = rec_opt
                                .map(|r| r.display_code.as_str())
                                .unwrap_or(code.as_str());
                            let title = rec_opt
                                .map(|r| r.official_name.as_str())
                                .unwrap_or("Ismeretlen BNO kód");
                            let latin = rec_opt.map(|r| r.latin_name.as_str()).unwrap_or("");
                            render_quick_card(
                                ui,
                                col_w,
                                code,
                                display_code,
                                title,
                                latin,
                                copied_code,
                                pal,
                                actions,
                            );
                            if (i + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    });
            }
        }
        HomeTab::Chapters => {
            let cols = match bp {
                Breakpoint::Wide | Breakpoint::Compact => 2,
                Breakpoint::Mini => 1,
            };
            let col_w = ((ui.available_width() - 10.0 * (cols as f32 - 1.0)) / cols as f32)
                .max(160.0);
            let chapters = engine.chapters();
            egui::Grid::new("chapters_grid")
                .num_columns(cols)
                .spacing([10.0, 8.0])
                .min_col_width(col_w)
                .max_col_width(col_w)
                .show(ui, |ui| {
                    for (i, ch) in chapters.iter().enumerate() {
                        let card_id = ui.make_persistent_id(("chapter_card", i));
                        let hovered = ui.memory(|m| {
                            m.data.get_temp::<bool>(card_id).unwrap_or(false)
                        });
                        let card_resp = egui::Frame::none()
                            .fill(if hovered {
                                pal.card_hover
                            } else {
                                pal.bg_surface
                            })
                            .rounding(Rounding::same(10.0))
                            .stroke(Stroke::new(
                                1.0_f32,
                                if hovered { pal.border_focus } else { pal.border },
                            ))
                            .inner_margin(Margin::symmetric(12.0, 10.0))
                            .show(ui, |ui| {
                                ui.set_width((col_w - 26.0).max(120.0));
                                ui.horizontal(|ui| {
                                    draw_icon(
                                        ui,
                                        Icon::Folder,
                                        14.0,
                                        if hovered {
                                            pal.action_text
                                        } else {
                                            pal.text_muted
                                        },
                                    );
                                    ui.label(
                                        RichText::new(ch)
                                            .strong()
                                            .size(if is_mini { 12.0 } else { 12.8 })
                                            .color(pal.text_primary),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand);

                        ui.memory_mut(|m| m.data.insert_temp(card_id, card_resp.hovered()));
                        if card_resp.clicked() {
                            actions.select_chapter = Some(ch.clone());
                        }
                        if (i + 1) % cols == 0 {
                            ui.end_row();
                        }
                    }
                });
        }
        HomeTab::History => {
            render_history_tab(ui, ui_state, copied_code, pal, actions);
        }
    });
}

fn render_history_tab(
    ui: &mut egui::Ui,
    ui_state: &UiState,
    copied_code: &Option<(String, Instant)>,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    let has_any = !ui_state.recent_copied.is_empty() || !ui_state.recent_searches.is_empty();

    if !has_any {
        egui::Frame::none()
            .fill(pal.bg_surface)
            .rounding(Rounding::same(10.0))
            .stroke(Stroke::new(1.0_f32, pal.border))
            .inner_margin(Margin::same(18.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    draw_icon(ui, Icon::History, 24.0, pal.text_muted);
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Még nincsenek előzmények")
                            .strong()
                            .size(13.5)
                            .color(pal.text_primary),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(
                            "A legutóbb másolt BNO kódok és a korábbi kereséseid automatikusan itt jelennek meg.",
                        )
                        .small()
                        .color(pal.text_secondary),
                    );
                });
            });
        return;
    }

    // Fejléc + Törlés gomb
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("ELŐZMÉNYEK")
                .small()
                .strong()
                .color(pal.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let clear_style = PillButtonStyle {
                bg: Color32::TRANSPARENT,
                bg_hover: pal.bg_surface,
                border: pal.border,
                border_hover: pal.danger_text,
                fg: pal.text_secondary,
                fg_hover: pal.danger_text,
                rounding: 7.0,
                height: 26.0,
                font_size: 11.5,
                icon_size: 12.5,
                pad_x: 9.0,
                strong: false,
                min_width: 0.0,
            };
            if pill_button(ui, Some(Icon::Trash), "Előzmények törlése", clear_style).clicked() {
                actions.clear_history = true;
            }
        });
    });

    ui.add_space(6.0);

    if !ui_state.recent_copied.is_empty() {
        ui.label(
            RichText::new("LEGUTÓBB MÁSOLT KÓDOK")
                .small()
                .strong()
                .color(pal.text_secondary),
        );
        ui.add_space(4.0);

        for (code, name) in &ui_state.recent_copied {
            let is_copied = is_recently_copied(copied_code, code);
            let resp = egui::Frame::none()
                .fill(pal.bg_surface)
                .rounding(Rounding::same(10.0))
                .stroke(Stroke::new(
                    1.0_f32,
                    if is_copied { pal.success } else { pal.border },
                ))
                .inner_margin(Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        render_code_badge(ui, code, pal, false);
                        ui.add_space(4.0);
                        let name_w = (ui.available_width() - 95.0).max(80.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(name_w, 20.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(name)
                                            .strong()
                                            .size(12.5)
                                            .color(pal.text_primary),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if is_copied {
                                ui.label(
                                    RichText::new("Másolva")
                                        .small()
                                        .strong()
                                        .color(pal.success),
                                );
                                draw_icon(ui, Icon::Check, 13.0, pal.success);
                            } else {
                                ui.label(
                                    RichText::new("Másolás")
                                        .small()
                                        .color(pal.action_text),
                                );
                                draw_icon(ui, Icon::Copy, 13.0, pal.action_text);
                            }
                        });
                    });
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);

            if resp.clicked() {
                actions.copy_text = Some((code.clone(), name.clone()));
            }
            ui.add_space(4.0);
        }
    }

    if !ui_state.recent_searches.is_empty() {
        if !ui_state.recent_copied.is_empty() {
            ui.add_space(10.0);
        }
        ui.label(
            RichText::new("KERESÉSI ELŐZMÉNYEK")
                .small()
                .strong()
                .color(pal.text_secondary),
        );
        ui.add_space(4.0);

        for q in &ui_state.recent_searches {
            let mut remove_clicked = false;
            let resp = egui::Frame::none()
                .fill(pal.bg_surface)
                .rounding(Rounding::same(9.0))
                .stroke(Stroke::new(1.0_f32, pal.border))
                .inner_margin(Margin::symmetric(12.0, 7.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        draw_icon(ui, Icon::Search, 13.5, pal.text_muted);
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(q)
                                .size(12.8)
                                .color(pal.text_primary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_only_button(
                                ui,
                                Icon::Close,
                                11.0,
                                Vec2::splat(20.0),
                                pal.text_muted,
                                pal.danger_text,
                                pal.bg_subtle,
                            )
                            .on_hover_text("Eltávolítás az előzményekből")
                            .clicked()
                            {
                                remove_clicked = true;
                            }
                        });
                    });
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);

            if remove_clicked {
                actions.remove_recent_search = Some(q.clone());
            } else if resp.clicked() {
                actions.set_query = Some(q.clone());
            }
            ui.add_space(4.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_quick_card(
    ui: &mut egui::Ui,
    col_w: f32,
    raw_fav_key: &str,
    display_code: &str,
    title: &str,
    latin: &str,
    copied_code: &Option<(String, Instant)>,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    let is_copied = is_recently_copied(copied_code, display_code);
    let mut unpin_clicked = false;
    let card_id = ui.make_persistent_id(("quick_card", display_code));
    let hovered = ui.memory(|m| m.data.get_temp::<bool>(card_id).unwrap_or(false));

    let resp = egui::Frame::none()
        .fill(if hovered {
            pal.card_hover
        } else {
            pal.bg_surface
        })
        .rounding(Rounding::same(10.0))
        .stroke(Stroke::new(
            1.0_f32,
            if is_copied {
                pal.success
            } else if hovered {
                pal.border_focus
            } else {
                pal.border
            },
        ))
        .inner_margin(Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.set_width((col_w - 26.0).max(150.0));
            ui.horizontal(|ui| {
                render_code_badge(ui, display_code, pal, false);
                ui.add_space(4.0);

                let text_w = (ui.available_width() - 56.0).max(70.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_w, 20.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(title)
                                    .strong()
                                    .size(12.8)
                                    .color(pal.text_primary),
                            )
                            .truncate(),
                        );
                    },
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_only_button(
                        ui,
                        Icon::StarFilled,
                        13.0,
                        Vec2::splat(22.0),
                        pal.star_active,
                        pal.text_muted,
                        pal.bg_subtle,
                    )
                    .on_hover_text("Eltávolítás a gyorselérésből")
                    .clicked()
                    {
                        unpin_clicked = true;
                    }

                    if is_copied {
                        draw_icon(ui, Icon::Check, 14.0, pal.success);
                    } else {
                        draw_icon(
                            ui,
                            Icon::Copy,
                            14.0,
                            if hovered {
                                pal.action_text
                            } else {
                                pal.text_muted
                            },
                        );
                    }
                });
            });

            if !latin.is_empty() {
                ui.add_space(3.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(latin)
                            .italics()
                            .small()
                            .color(pal.text_muted),
                    )
                    .truncate(),
                );
            }
        })
        .response
        .interact(egui::Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);

    ui.memory_mut(|m| m.data.insert_temp(card_id, resp.hovered()));

    if unpin_clicked {
        actions.toggle_favorite = Some(raw_fav_key.to_string());
    } else if resp.clicked() {
        actions.copy_text = Some((display_code.to_string(), title.to_string()));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_results_view(
    ui: &mut egui::Ui,
    bp: Breakpoint,
    engine: &SearchEngine,
    hits: &[SearchHit],
    norm_query: &str,
    selected_index: usize,
    ui_state: &UiState,
    copied_code: &Option<(String, Instant)>,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    if hits.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("Nincs találat a megadott keresésre.")
                        .strong()
                        .size(15.0)
                        .color(pal.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Próbálj rövidebb szótövet vagy kapcsold ki a főcsoport-szűrőt.")
                        .small()
                        .color(pal.text_secondary),
                );
            });
        });
        return;
    }

    let safe_idx = selected_index.min(hits.len().saturating_sub(1));
    let query_tokens = tokenize(norm_query);

    if bp == Breakpoint::Wide {
        // Master-Detail kétoszlopos elrendezés
        let total_w = ui.available_width();
        let detail_w = 330.0_f32.min((total_w * 0.36).max(270.0));
        let list_w = (total_w - detail_w - 14.0).max(320.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(list_w, ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    render_hit_list(
                        ui,
                        bp,
                        hits,
                        norm_query,
                        &query_tokens,
                        safe_idx,
                        ui_state,
                        copied_code,
                        pal,
                        actions,
                    );
                },
            );

            ui.add_space(6.0);

            ui.allocate_ui_with_layout(
                Vec2::new(detail_w, ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    render_detail_sidebar(
                        ui,
                        engine,
                        &hits[safe_idx],
                        ui_state,
                        copied_code,
                        pal,
                        actions,
                    );
                },
            );
        });
    } else {
        render_hit_list(
            ui,
            bp,
            hits,
            norm_query,
            &query_tokens,
            safe_idx,
            ui_state,
            copied_code,
            pal,
            actions,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_hit_list(
    ui: &mut egui::Ui,
    bp: Breakpoint,
    hits: &[SearchHit],
    norm_query: &str,
    query_tokens: &[String],
    selected_index: usize,
    ui_state: &UiState,
    copied_code: &Option<(String, Instant)>,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    let is_mini = bp == Breakpoint::Mini;

    egui::ScrollArea::vertical()
        .id_salt("results_scroll")
        .show(ui, |ui| {
            for (idx, hit) in hits.iter().enumerate() {
                let rec = &hit.record;
                let is_sel = idx == selected_index;
                let is_copied = is_recently_copied(copied_code, &rec.display_code);
                let is_fav = ui_state.is_favorite(&rec.display_code);
                let mut inner_action_taken = false;

                let stroke = if is_sel {
                    Stroke::new(1.8_f32, pal.border_focus)
                } else {
                    Stroke::new(1.0_f32, pal.border)
                };

                let frame_resp = egui::Frame::none()
                    .fill(pal.bg_surface)
                    .rounding(Rounding::same(10.0))
                    .stroke(stroke)
                    .inner_margin(if is_mini {
                        Margin::symmetric(10.0, 8.0)
                    } else {
                        Margin::symmetric(13.0, 10.0)
                    })
                    .show(ui, |ui| {
                        if is_mini {
                            // Álló Mini mód: tömör kártya, kattintásra azonnali másolás
                            ui.horizontal(|ui| {
                                render_code_badge(ui, &rec.display_code, pal, false);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if icon_only_button(
                                            ui,
                                            if is_fav {
                                                Icon::StarFilled
                                            } else {
                                                Icon::StarOutline
                                            },
                                            13.0,
                                            Vec2::splat(22.0),
                                            if is_fav {
                                                pal.star_active
                                            } else {
                                                pal.star_inactive
                                            },
                                            pal.star_active,
                                            pal.bg_subtle,
                                        )
                                        .on_hover_text(if is_fav {
                                            "Eltávolítás a gyorselérésből"
                                        } else {
                                            "Kitűzés a gyorselérésbe"
                                        })
                                        .clicked()
                                        {
                                            actions.toggle_favorite =
                                                Some(rec.display_code.clone());
                                            inner_action_taken = true;
                                        }

                                        if is_copied {
                                            ui.label(
                                                RichText::new("Másolva!")
                                                    .small()
                                                    .strong()
                                                    .color(pal.success),
                                            );
                                            draw_icon(ui, Icon::Check, 13.0, pal.success);
                                        } else {
                                            ui.label(
                                                RichText::new("Másol")
                                                    .small()
                                                    .color(pal.action_text),
                                            );
                                            draw_icon(ui, Icon::Copy, 12.5, pal.action_text);
                                        }
                                    },
                                );
                            });
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new(&rec.official_name)
                                    .strong()
                                    .size(12.5)
                                    .color(pal.text_primary),
                            );
                            if !rec.latin_name.is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&rec.latin_name)
                                            .italics()
                                            .small()
                                            .color(pal.text_muted),
                                    )
                                    .truncate(),
                                );
                            }
                        } else {
                            // Normál / Közepes kártya
                            ui.horizontal(|ui| {
                                render_code_badge(ui, &rec.display_code, pal, true);
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.set_max_width((ui.available_width() - 140.0).max(120.0));
                                    ui.label(
                                        RichText::new(&rec.official_name)
                                            .strong()
                                            .size(14.0)
                                            .color(pal.text_primary),
                                    );
                                    if !rec.latin_name.is_empty() {
                                        ui.label(
                                            RichText::new(&rec.latin_name)
                                                .italics()
                                                .small()
                                                .color(pal.text_muted),
                                        );
                                    }
                                });

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Min),
                                    |ui| {
                                        // Másodlagos / visszafogott Másolás gomb a listában (CTA-hierarchia!)
                                        let copy_icon = if is_copied {
                                            Icon::Check
                                        } else {
                                            Icon::Copy
                                        };
                                        let copy_lbl = if is_copied {
                                            "Másolva"
                                        } else {
                                            "Másolás"
                                        };
                                        let btn_style =
                                            secondary_copy_style(pal, is_sel, is_copied, 28.0);
                                        if pill_button(ui, Some(copy_icon), copy_lbl, btn_style)
                                            .clicked()
                                        {
                                            actions.copy_text = Some((
                                                rec.display_code.clone(),
                                                rec.official_name.clone(),
                                            ));
                                            inner_action_taken = true;
                                        }

                                        // Üres (outline) vs teli arany kedvenc csillag
                                        if icon_only_button(
                                            ui,
                                            if is_fav {
                                                Icon::StarFilled
                                            } else {
                                                Icon::StarOutline
                                            },
                                            15.0,
                                            Vec2::splat(28.0),
                                            if is_fav {
                                                pal.star_active
                                            } else {
                                                pal.star_inactive
                                            },
                                            pal.star_active,
                                            pal.bg_subtle,
                                        )
                                        .on_hover_text(if is_fav {
                                            "Eltávolítás a gyorselérésből"
                                        } else {
                                            "Kitűzés a gyorselérésbe"
                                        })
                                        .clicked()
                                        {
                                            actions.toggle_favorite =
                                                Some(rec.display_code.clone());
                                            inner_action_taken = true;
                                        }
                                    },
                                );
                            });

                            // Szinonima pillek: alapból semleges világosszürke, CSAK a keresésre illeszkedő kiemelt!
                            if !rec.synonyms.is_empty() {
                                ui.add_space(6.0);
                                let mut ordered: Vec<(&str, bool)> = rec
                                    .synonyms
                                    .iter()
                                    .map(|s| {
                                        (
                                            s.as_str(),
                                            synonym_matches_query(s, norm_query, query_tokens),
                                        )
                                    })
                                    .collect();
                                ordered.sort_by_key(|(_, matched)| !matched);

                                let max_pills = 6;
                                let extra = ordered.len().saturating_sub(max_pills);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                                    for (syn, matched) in ordered.into_iter().take(max_pills) {
                                        let (bg, border, fg) = if matched {
                                            (pal.syn_bg, pal.syn_border, pal.syn_text)
                                        } else {
                                            (pal.pill_bg, pal.pill_border, pal.pill_text)
                                        };
                                        egui::Frame::none()
                                            .fill(bg)
                                            .rounding(Rounding::same(5.0))
                                            .stroke(Stroke::new(1.0_f32, border))
                                            .inner_margin(Margin::symmetric(7.0, 2.0))
                                            .show(ui, |ui| {
                                                let mut rt = RichText::new(syn).small().color(fg);
                                                if matched {
                                                    rt = rt.strong();
                                                }
                                                ui.label(rt);
                                            });
                                    }
                                    if extra > 0 {
                                        ui.label(
                                            RichText::new(format!("+{}", extra))
                                                .small()
                                                .color(pal.text_muted),
                                        );
                                    }
                                });
                            }

                            // Fejlesztői mód: részletes algoritmus-pontszámok
                            if ui_state.dev_mode && !hit.reasons.is_empty() {
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    for r in hit.reasons.iter().take(4) {
                                        ui.label(
                                            RichText::new(format!(
                                                "[{} +{:0.1}: {}]",
                                                r.signal, r.contribution, r.detail
                                            ))
                                            .small()
                                            .color(pal.action_text),
                                        );
                                    }
                                });
                            }
                        }
                    })
                    .response
                    .interact(egui::Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);

                if frame_resp.clicked() && !inner_action_taken {
                    actions.select_hit_index = Some(idx);
                    if is_mini {
                        actions.copy_text =
                            Some((rec.display_code.clone(), rec.official_name.clone()));
                    }
                }

                ui.add_space(6.0);
            }
        });
}

fn render_detail_sidebar(
    ui: &mut egui::Ui,
    engine: &SearchEngine,
    hit: &SearchHit,
    ui_state: &UiState,
    copied_code: &Option<(String, Instant)>,
    pal: &ThemePalette,
    actions: &mut FrameActions,
) {
    let rec = &hit.record;
    let is_copied = is_recently_copied(copied_code, &rec.display_code);
    let code_and_name = format!("{} - {}", rec.display_code, rec.official_name);
    let is_both_copied = is_recently_copied(copied_code, &code_and_name);
    let is_fav = ui_state.is_favorite(&rec.display_code);

    egui::Frame::none()
        .fill(pal.bg_surface)
        .rounding(Rounding::same(12.0))
        .stroke(Stroke::new(1.0_f32, pal.border))
        .inner_margin(Margin::same(14.0))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("detail_scroll")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        render_code_badge(ui, &rec.display_code, pal, true);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_only_button(
                                ui,
                                if is_fav {
                                    Icon::StarFilled
                                } else {
                                    Icon::StarOutline
                                },
                                15.0,
                                Vec2::splat(26.0),
                                if is_fav {
                                    pal.star_active
                                } else {
                                    pal.star_inactive
                                },
                                pal.star_active,
                                pal.bg_subtle,
                            )
                            .on_hover_text(if is_fav {
                                "Eltávolítás a gyorselérésből"
                            } else {
                                "Kitűzés a gyorselérésbe"
                            })
                            .clicked()
                            {
                                actions.toggle_favorite = Some(rec.display_code.clone());
                            }

                            ui.label(
                                RichText::new(format!("NEAK: {}", rec.code))
                                    .monospace()
                                    .small()
                                    .color(pal.text_muted),
                            );
                        });
                    });

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&rec.official_name)
                            .strong()
                            .size(14.8)
                            .color(pal.text_primary),
                    );

                    if !rec.latin_name.is_empty() {
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(&rec.latin_name)
                                .italics()
                                .size(12.5)
                                .color(pal.text_muted),
                        );
                    }

                    ui.add_space(12.0);
                    // Fő CTA gomb (egyetlen teli kék gomb a képernyőn!) + másodlagos Kód + Név gomb
                    ui.columns(2, |cols| {
                        let w0 = cols[0].available_width();
                        let style1 = primary_cta_style(pal, is_copied, 32.0).with_min_width(w0);
                        if pill_button(
                            &mut cols[0],
                            Some(if is_copied { Icon::Check } else { Icon::Copy }),
                            if is_copied {
                                "Másolva"
                            } else {
                                "Kód másolása"
                            },
                            style1,
                        )
                        .clicked()
                        {
                            actions.copy_text =
                                Some((rec.display_code.clone(), rec.official_name.clone()));
                        }

                        let w1 = cols[1].available_width();
                        let style2 = if is_both_copied {
                            primary_cta_style(pal, true, 32.0).with_min_width(w1)
                        } else {
                            PillButtonStyle {
                                bg: pal.btn_sec_bg,
                                bg_hover: pal.btn_sec_hover,
                                border: pal.border,
                                border_hover: pal.border_focus,
                                fg: pal.text_primary,
                                fg_hover: pal.action_text,
                                rounding: 8.0,
                                height: 32.0,
                                font_size: 12.2,
                                icon_size: 13.5,
                                pad_x: 10.0,
                                strong: true,
                                min_width: w1,
                            }
                        };
                        if pill_button(
                            &mut cols[1],
                            Some(if is_both_copied {
                                Icon::Check
                            } else {
                                Icon::FileText
                            }),
                            if is_both_copied {
                                "Másolva"
                            } else {
                                "Kód + Név"
                            },
                            style2,
                        )
                        .clicked()
                        {
                            actions.copy_text =
                                Some((code_and_name.clone(), rec.official_name.clone()));
                        }
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);

                    if !rec.desc3.is_empty() {
                        ui.label(
                            RichText::new(format!("3-JEGYŰ CSOPORT ({})", rec.code3))
                                .small()
                                .strong()
                                .color(pal.text_muted),
                        );
                        ui.label(
                            RichText::new(&rec.desc3)
                                .size(12.5)
                                .color(pal.text_primary),
                        );
                        ui.add_space(8.0);
                    }

                    if !rec.chapter.is_empty() || !rec.block.is_empty() {
                        ui.label(
                            RichText::new("BNO BLOKK ÉS FŐCSOPORT")
                                .small()
                                .strong()
                                .color(pal.text_muted),
                        );
                        if !rec.block.is_empty() {
                            ui.label(
                                RichText::new(&rec.block)
                                    .size(12.5)
                                    .color(pal.text_primary),
                            );
                        }
                        if !rec.chapter.is_empty() {
                            ui.label(
                                RichText::new(&rec.chapter)
                                    .small()
                                    .color(pal.text_secondary),
                            );
                        }
                    }

                    // Hasznos klinikai tartalom a debug helyett: azonos 3-jegyű csoport kapcsolódó kódjai
                    let related = engine.related_in_group(&rec.code3, &rec.display_code, 6);
                    if !related.is_empty() {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!("KAPCSOLÓDÓ KÓDOK ({})", rec.code3))
                                .small()
                                .strong()
                                .color(pal.text_muted),
                        );
                        ui.add_space(4.0);
                        for rel in related {
                            let rel_copied = is_recently_copied(copied_code, &rel.display_code);
                            let mut copy_rel = false;
                            let row_resp = egui::Frame::none()
                                .fill(pal.bg_subtle)
                                .rounding(Rounding::same(7.0))
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if rel_copied { pal.success } else { pal.border },
                                ))
                                .inner_margin(Margin::symmetric(8.0, 5.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(&rel.display_code)
                                                .monospace()
                                                .strong()
                                                .small()
                                                .color(pal.badge_text),
                                        );
                                        let w = (ui.available_width() - 26.0).max(50.0);
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(w, 16.0),
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&rel.official_name)
                                                            .small()
                                                            .color(pal.text_primary),
                                                    )
                                                    .truncate(),
                                                );
                                            },
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if icon_only_button(
                                                    ui,
                                                    if rel_copied {
                                                        Icon::Check
                                                    } else {
                                                        Icon::Copy
                                                    },
                                                    12.0,
                                                    Vec2::splat(20.0),
                                                    if rel_copied {
                                                        pal.success
                                                    } else {
                                                        pal.text_muted
                                                    },
                                                    pal.action_text,
                                                    pal.badge_bg,
                                                )
                                                .on_hover_text("Kód másolása")
                                                .clicked()
                                                {
                                                    copy_rel = true;
                                                }
                                            },
                                        );
                                    });
                                })
                                .response
                                .interact(egui::Sense::click())
                                .on_hover_cursor(CursorIcon::PointingHand);

                            if copy_rel {
                                actions.copy_text = Some((
                                    rel.display_code.clone(),
                                    rel.official_name.clone(),
                                ));
                            } else if row_resp.clicked() {
                                actions.set_query = Some(rel.display_code.clone());
                            }
                            ui.add_space(4.0);
                        }
                    }

                    // Relevancia / debug blokk KIZÁRÓLAG Fejlesztői módban!
                    if ui_state.dev_mode && !hit.reasons.is_empty() {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            draw_icon(ui, Icon::Terminal, 12.5, pal.text_muted);
                            ui.label(
                                RichText::new(format!("RELEVANCIA ({:.1} pt)", hit.score))
                                    .small()
                                    .strong()
                                    .color(pal.text_muted),
                            );
                        });
                        for r in hit.reasons.iter().take(4) {
                            ui.label(
                                RichText::new(format!(
                                    "• {} (+{:.1}): {}",
                                    r.signal, r.contribution, r.detail
                                ))
                                .small()
                                .color(pal.action_text),
                            );
                        }
                    }
                });
        });
}

pub fn render_status_bar(
    ui: &mut egui::Ui,
    bp: Breakpoint,
    engine: Option<&SearchEngine>,
    last_response: Option<&SearchResponse>,
    query_empty: bool,
    dev_mode: bool,
    pal: &ThemePalette,
) {
    let is_mini = bp == Breakpoint::Mini;
    ui.horizontal(|ui| {
        if let Some(resp) = last_response {
            if !query_empty || !resp.hits.is_empty() {
                let msg = if dev_mode {
                    let ms = resp.elapsed_us as f64 / 1000.0;
                    if is_mini {
                        format!("{} találat • {:.2} ms", resp.hits.len(), ms)
                    } else {
                        format!(
                            "{} találat • {} µs ({:.2} ms) • {} értékelt jelölt",
                            resp.hits.len(),
                            resp.elapsed_us,
                            ms,
                            resp.candidates_evaluated
                        )
                    }
                } else {
                    format!("{} találat", resp.hits.len())
                };
                ui.label(RichText::new(msg).small().strong().color(pal.action_text));
            } else if let Some(eng) = engine {
                let msg = if is_mini {
                    format!("{} BNO • Kész", eng.record_count())
                } else {
                    format!(
                        "{} hivatalos BNO-10 diagnózis • Készen áll az azonnali keresésre",
                        eng.record_count()
                    )
                };
                ui.label(RichText::new(msg).small().color(pal.text_muted));
            }
        } else if let Some(eng) = engine {
            ui.label(
                RichText::new(format!("{} BNO-10 tétel • Kész", eng.record_count()))
                    .small()
                    .color(pal.text_muted),
            );
        }

        // Vektoros ↑ ↓ nyilak a láblécben (nincs több □ □ tofu doboz!)
        if !is_mini {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(
                    RichText::new("Navigáció  •  Enter Másolás  •  Ctrl+T Felülre  •  Ctrl+M Mini")
                        .small()
                        .color(pal.text_muted),
                );
                draw_icon(ui, Icon::ArrowDown, 11.5, pal.text_muted);
                draw_icon(ui, Icon::ArrowUp, 11.5, pal.text_muted);
            });
        }
    });
}
