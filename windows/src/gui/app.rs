use crate::dataset::load_records;
use crate::engine::SearchEngine;
use crate::gui::persistence::{UiState, WindowMode};
use crate::gui::theme::{apply_theme, ThemePalette, ThemePreset};
use crate::gui::views::{
    render_home_view, render_results_view, render_search_bar, render_status_bar,
    render_top_toolbar, Breakpoint, FrameActions, HomeTab,
};
use crate::models::{AlgorithmKind, SearchOptions, SearchResponse};
use arboard::Clipboard;
use eframe::egui::{self, Margin, Stroke, SystemTheme, ViewportCommand, WindowLevel};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Instant;

const NORMAL_SIZE: [f32; 2] = [1040.0, 680.0];
const MINI_SIZE: [f32; 2] = [360.0, 560.0];

const APP_ICON_DIM: u32 = 64;
const APP_ICON_RGBA: &[u8] = include_bytes!("../../assets/icon_64.rgba");

fn load_window_icon() -> egui::IconData {
    egui::IconData {
        rgba: APP_ICON_RGBA.to_vec(),
        width: APP_ICON_DIM,
        height: APP_ICON_DIM,
    }
}

#[cfg(windows)]
fn monitor_work_area_logical(ctx: &egui::Context, outer_rect: egui::Rect) -> Option<egui::Rect> {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct WinRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: WinRect,
        rc_work: WinRect,
        dw_flags: u32,
    }

    extern "system" {
        fn MonitorFromPoint(pt: Point, dw_flags: u32) -> isize;
        fn GetMonitorInfoW(h_monitor: isize, lpmi: *mut MonitorInfo) -> i32;
    }

    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    let ppp = ctx.pixels_per_point().max(0.5);
    let center = outer_rect.center();
    let pt = Point {
        x: (center.x * ppp).round() as i32,
        y: (center.y * ppp).round() as i32,
    };

    unsafe {
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        if hmon == 0 {
            return None;
        }
        let mut info = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            rc_monitor: WinRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            rc_work: WinRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            dw_flags: 0,
        };
        if GetMonitorInfoW(hmon, &mut info) == 0 {
            return None;
        }
        Some(egui::Rect::from_min_max(
            egui::pos2(
                info.rc_work.left as f32 / ppp,
                info.rc_work.top as f32 / ppp,
            ),
            egui::pos2(
                info.rc_work.right as f32 / ppp,
                info.rc_work.bottom as f32 / ppp,
            ),
        ))
    }
}

#[cfg(not(windows))]
fn monitor_work_area_logical(ctx: &egui::Context, _outer_rect: egui::Rect) -> Option<egui::Rect> {
    let mon = ctx.input(|i| i.viewport().monitor_size)?;
    if mon.x > 100.0 && mon.y > 100.0 {
        Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(mon.x, (mon.y - 48.0).max(400.0)),
        ))
    } else {
        None
    }
}

enum EngineState {
    Loading(Receiver<Result<Arc<SearchEngine>, String>>),
    Ready(Arc<SearchEngine>),
    Error(String),
}

pub struct BnoGuiApp {
    engine_state: EngineState,
    ui_state: UiState,
    palette: ThemePalette,
    logo_texture: Option<egui::TextureHandle>,
    query: String,
    algorithm: AlgorithmKind,
    selected_chapter: String,
    limit: usize,
    last_query_key: Option<(String, AlgorithmKind, String, usize)>,
    last_response: Option<SearchResponse>,
    clipboard: Option<Clipboard>,
    copied_code: Option<(String, Instant)>,
    filters_open: bool,
    home_tab: HomeTab,
    selected_hit_index: usize,
    focus_requested: bool,
    viewport_synced: bool,
}

impl BnoGuiApp {
    pub fn new(
        ctx: &egui::Context,
        explicit_data: Option<PathBuf>,
        ui_state: UiState,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = load_records(explicit_data.as_deref())
                .map(|(records, _source)| Arc::new(SearchEngine::build(records)));
            let _ = tx.send(res);
        });

        let palette = ThemePalette::for_preset(ui_state.theme_preset, ui_state.dark_mode);
        let logo_image = egui::ColorImage::from_rgba_unmultiplied(
            [APP_ICON_DIM as usize, APP_ICON_DIM as usize],
            APP_ICON_RGBA,
        );
        let logo_texture = Some(ctx.load_texture(
            "bno_app_logo",
            logo_image,
            egui::TextureOptions::LINEAR,
        ));

        Self {
            engine_state: EngineState::Loading(rx),
            ui_state,
            palette,
            logo_texture,
            query: String::new(),
            algorithm: AlgorithmKind::HybridEnsemble,
            selected_chapter: String::new(),
            limit: 40,
            last_query_key: None,
            last_response: None,
            clipboard: Clipboard::new().ok(),
            copied_code: None,
            filters_open: false,
            home_tab: HomeTab::Favorites,
            selected_hit_index: 0,
            focus_requested: true,
            viewport_synced: false,
        }
    }

    fn run_search_if_needed(&mut self) {
        let EngineState::Ready(ref engine) = self.engine_state else {
            return;
        };

        let key = (
            self.query.clone(),
            self.algorithm,
            self.selected_chapter.clone(),
            self.limit,
        );
        if self.last_query_key.as_ref() == Some(&key) {
            return;
        }

        let trimmed = self.query.trim();
        if trimmed.is_empty() && !self.selected_chapter.is_empty() {
            let hits = engine.records_in_chapter(&self.selected_chapter, self.limit);
            let evaluated = hits.len();
            self.last_response = Some(SearchResponse {
                query: String::new(),
                normalized_query: String::new(),
                algorithm: self.algorithm,
                elapsed_us: 0,
                candidates_evaluated: evaluated,
                corrections: Vec::new(),
                hits,
            });
        } else {
            let opts = SearchOptions {
                algorithm: self.algorithm,
                limit: self.limit,
                chapter_filter: if self.selected_chapter.is_empty() {
                    None
                } else {
                    Some(self.selected_chapter.clone())
                },
            };
            self.last_response = Some(engine.search(&self.query, &opts));
        }

        self.selected_hit_index = 0;
        self.last_query_key = Some(key);
    }

    fn copy_to_clipboard(&mut self, text: &str, display_name: &str) {
        if let Some(ref mut cb) = self.clipboard {
            let _ = cb.set_text(text.to_string());
        }
        self.copied_code = Some((text.to_string(), Instant::now()));

        // Keresési előzmény mentése, ha aktív keresés közben másolt a felhasználó
        if !self.query.trim().is_empty() {
            self.ui_state.record_search(&self.query);
        }

        let short_code = text.split(" - ").next().unwrap_or(text);
        self.ui_state.record_copied(short_code, display_name);
    }

    fn apply_pin_state(&self, ctx: &egui::Context) {
        let level = if self.ui_state.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        };
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
    }

    fn apply_native_titlebar_theme(&self, ctx: &egui::Context) {
        let sys_theme = if self.ui_state.dark_mode {
            SystemTheme::Dark
        } else {
            SystemTheme::Light
        };
        ctx.send_viewport_cmd(ViewportCommand::SetTheme(sys_theme));
    }

    fn toggle_pin(&mut self, ctx: &egui::Context) {
        self.ui_state.always_on_top = !self.ui_state.always_on_top;
        self.ui_state.save();
        self.apply_pin_state(ctx);
    }

    fn resize_and_clamp_window(&self, ctx: &egui::Context, target_inner: [f32; 2]) {
        let (outer_opt, inner_opt) =
            ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));

        let mut target_w = target_inner[0];
        let mut target_h = target_inner[1];

        if let Some(outer) = outer_opt {
            let (chrome_w, chrome_h) = if let Some(inner) = inner_opt {
                (
                    (outer.width() - inner.width()).clamp(0.0, 48.0),
                    (outer.height() - inner.height()).clamp(0.0, 96.0),
                )
            } else {
                (16.0, 42.0)
            };

            if let Some(work) = monitor_work_area_logical(ctx, outer) {
                let margin = 8.0;
                let max_inner_w = (work.width() - chrome_w - margin * 2.0).max(320.0);
                let max_inner_h = (work.height() - chrome_h - margin * 2.0).max(420.0);
                target_w = target_w.min(max_inner_w);
                target_h = target_h.min(max_inner_h);

                let new_outer_w = target_w + chrome_w;
                let new_outer_h = target_h + chrome_h;

                let min_x = work.left();
                let min_y = work.top();
                let max_x = (work.right() - new_outer_w).max(min_x);
                let max_y = (work.bottom() - new_outer_h).max(min_y);

                let clamped_x = outer.left().clamp(min_x, max_x);
                let clamped_y = outer.top().clamp(min_y, max_y);

                if (clamped_x - outer.left()).abs() > 0.5 || (clamped_y - outer.top()).abs() > 0.5 {
                    ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(
                        clamped_x, clamped_y,
                    )));
                }
            }
        }

        ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(target_w, target_h)));
    }

    fn toggle_window_mode(&mut self, ctx: &egui::Context) {
        self.ui_state.window_mode = match self.ui_state.window_mode {
            WindowMode::Normal => {
                self.resize_and_clamp_window(ctx, MINI_SIZE);
                WindowMode::MiniPortrait
            }
            WindowMode::MiniPortrait => {
                self.resize_and_clamp_window(ctx, NORMAL_SIZE);
                WindowMode::Normal
            }
        };
        self.ui_state.save();
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.ui_state.dark_mode = !self.ui_state.dark_mode;
        self.palette = ThemePalette::for_preset(self.ui_state.theme_preset, self.ui_state.dark_mode);
        apply_theme(ctx, &self.palette);
        self.apply_native_titlebar_theme(ctx);
        self.ui_state.save();
    }

    fn set_theme_preset(&mut self, ctx: &egui::Context, preset: ThemePreset) {
        if self.ui_state.theme_preset == preset {
            return;
        }
        self.ui_state.theme_preset = preset;
        self.palette = ThemePalette::for_preset(preset, self.ui_state.dark_mode);
        apply_theme(ctx, &self.palette);
        self.ui_state.save();
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, actions: &mut FrameActions) {
        ctx.input(|i| {
            // Ctrl+T: Always-on-Top
            if i.modifiers.ctrl && i.key_pressed(egui::Key::T) {
                actions.toggle_pin = true;
            }
            // Ctrl+M: Mini / Normál ablakváltás
            if i.modifiers.ctrl && i.key_pressed(egui::Key::M) {
                actions.toggle_window_mode = true;
            }
            // Ctrl+F: Fókusz a keresőre
            if i.modifiers.ctrl && i.key_pressed(egui::Key::F) {
                self.focus_requested = true;
            }
            // Esc: Keresés törlése
            if i.key_pressed(egui::Key::Escape)
                && (!self.query.is_empty() || !self.selected_chapter.is_empty())
            {
                actions.clear_search = true;
            }
            // Fel / Le nyilak és Enter a találati listában
            if let Some(ref resp) = self.last_response {
                if !resp.hits.is_empty() {
                    if i.key_pressed(egui::Key::ArrowDown) {
                        self.selected_hit_index =
                            (self.selected_hit_index + 1).min(resp.hits.len() - 1);
                    }
                    if i.key_pressed(egui::Key::ArrowUp) {
                        self.selected_hit_index = self.selected_hit_index.saturating_sub(1);
                    }
                    if i.key_pressed(egui::Key::Enter) {
                        if let Some(hit) = resp.hits.get(self.selected_hit_index) {
                            actions.copy_text = Some((
                                hit.record.display_code.clone(),
                                hit.record.official_name.clone(),
                            ));
                        }
                    }
                }
            }
        });
    }
}

impl eframe::App for BnoGuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.viewport_synced {
            apply_theme(ctx, &self.palette);
            self.apply_pin_state(ctx);
            self.apply_native_titlebar_theme(ctx);
            self.viewport_synced = true;
        }

        // Háttérszálon történő indexbetöltés ellenőrzése
        if let EngineState::Loading(ref rx) = self.engine_state {
            if let Ok(result) = rx.try_recv() {
                match result {
                    Ok(engine) => {
                        // Régi kedvenc kódok (pl. I10.H, J06.9, K35.8) automatikus átírása hivatalos kódra
                        self.ui_state.migrate_legacy_favorites(|code| {
                            engine
                                .find_by_display_code(code)
                                .map(|r| r.display_code.clone())
                        });
                        self.engine_state = EngineState::Ready(engine);
                        self.last_query_key = None;
                    }
                    Err(e) => {
                        self.engine_state = EngineState::Error(e);
                    }
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(30));
            }
        }

        if let Some((_, t)) = &self.copied_code {
            if t.elapsed().as_secs_f32() < 1.9 {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }

        self.run_search_if_needed();

        let mut actions = FrameActions::default();
        self.handle_shortcuts(ctx, &mut actions);

        let screen_w = ctx.screen_rect().width();
        let bp = Breakpoint::from_width(screen_w);
        let pal = self.palette;

        let chapters: Vec<String> = match self.engine_state {
            EngineState::Ready(ref eng) => eng.chapters().to_vec(),
            _ => Vec::new(),
        };

        // Felső fehér fejléc + keresősáv
        egui::TopBottomPanel::top("header_panel")
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_surface)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(Margin::symmetric(
                        if bp == Breakpoint::Mini { 10.0 } else { 16.0 },
                        10.0,
                    )),
            )
            .show(ctx, |ui| {
                render_top_toolbar(
                    ui,
                    bp,
                    self.logo_texture.as_ref(),
                    &self.ui_state,
                    &pal,
                    &mut actions,
                );
                ui.add_space(8.0);
                render_search_bar(
                    ui,
                    bp,
                    &mut self.query,
                    &mut self.focus_requested,
                    &mut self.filters_open,
                    &mut self.algorithm,
                    &mut self.selected_chapter,
                    &mut self.ui_state.dev_mode,
                    &chapters,
                    self.last_response.as_ref(),
                    &pal,
                    &mut actions,
                );
            });

        // Alsó státuszsáv
        let engine_ref = match self.engine_state {
            EngineState::Ready(ref eng) => Some(eng.as_ref()),
            _ => None,
        };
        egui::TopBottomPanel::bottom("status_panel")
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_surface)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(Margin::symmetric(
                        if bp == Breakpoint::Mini { 10.0 } else { 16.0 },
                        6.0,
                    )),
            )
            .show(ctx, |ui| {
                render_status_bar(
                    ui,
                    bp,
                    engine_ref,
                    self.last_response.as_ref(),
                    self.query.trim().is_empty(),
                    self.ui_state.dev_mode,
                    &pal,
                );
            });

        // Fő világoskék munkaterület fehér kártyákkal
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_main)
                    .inner_margin(Margin::symmetric(
                        if bp == Breakpoint::Mini { 10.0 } else { 16.0 },
                        12.0,
                    )),
            )
            .show(ctx, |ui| match self.engine_state {
                EngineState::Loading(_) => {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.spinner();
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(
                                    "BNO-10 indexek építése (11 680 diagnózis)…",
                                )
                                .strong()
                                .color(pal.text_primary),
                            );
                        });
                    });
                }
                EngineState::Error(ref err) => {
                    ui.colored_label(egui::Color32::RED, format!("Betöltési hiba: {}", err));
                }
                EngineState::Ready(ref engine) => {
                    let is_home =
                        self.query.trim().is_empty() && self.selected_chapter.trim().is_empty();
                    if is_home {
                        render_home_view(
                            ui,
                            bp,
                            engine,
                            &self.ui_state,
                            &mut self.home_tab,
                            &self.copied_code,
                            &pal,
                            &mut actions,
                        );
                    } else if let Some(ref resp) = self.last_response {
                        render_results_view(
                            ui,
                            bp,
                            engine,
                            &resp.hits,
                            &resp.normalized_query,
                            self.selected_hit_index,
                            &self.ui_state,
                            &self.copied_code,
                            &pal,
                            &mut actions,
                        );
                    }
                }
            });

        // Interakciók feldolgozása
        if actions.dev_mode_changed {
            self.ui_state.save();
        }
        if actions.clear_search {
            if !self.query.trim().is_empty() {
                self.ui_state.record_search(&self.query);
            }
            self.query.clear();
            self.selected_chapter.clear();
            self.focus_requested = true;
        }
        if let Some(q) = actions.set_query {
            self.query = q;
            self.selected_chapter.clear();
            self.last_query_key = None;
            self.focus_requested = true;
        }
        if let Some(ch) = actions.select_chapter {
            self.selected_chapter = ch;
            self.last_query_key = None;
        }
        if let Some(idx) = actions.select_hit_index {
            self.selected_hit_index = idx;
            if !self.query.trim().is_empty() {
                self.ui_state.record_search(&self.query);
            }
        }
        if let Some(code) = actions.toggle_favorite {
            self.ui_state.toggle_favorite(&code);
        }
        if let Some((text, name)) = actions.copy_text {
            self.copy_to_clipboard(&text, &name);
        }
        if let Some(q) = actions.remove_recent_search {
            self.ui_state.remove_recent_search(&q);
        }
        if actions.clear_history {
            self.ui_state.clear_history();
        }
        if actions.toggle_pin {
            self.toggle_pin(ctx);
        }
        if actions.toggle_window_mode {
            self.toggle_window_mode(ctx);
        }
        if actions.toggle_theme {
            self.toggle_theme(ctx);
        }
        if let Some(preset) = actions.set_theme_preset {
            self.set_theme_preset(ctx, preset);
        }
    }
}

pub fn run_gui(explicit_data: Option<PathBuf>) -> Result<(), String> {
    let ui_state = UiState::load();
    let initial_size = match ui_state.window_mode {
        WindowMode::Normal => NORMAL_SIZE,
        WindowMode::MiniPortrait => MINI_SIZE,
    };
    let initial_level = if ui_state.always_on_top {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BNO-10 Kereső")
            .with_icon(Arc::new(load_window_icon()))
            .with_inner_size(initial_size)
            .with_min_inner_size([320.0, 420.0])
            .with_clamp_size_to_monitor_size(true)
            .with_window_level(initial_level),
        ..Default::default()
    };

    eframe::run_native(
        "BNO-10 Kereső",
        options,
        Box::new(move |cc| {
            let pal = ThemePalette::for_preset(ui_state.theme_preset, ui_state.dark_mode);
            apply_theme(&cc.egui_ctx, &pal);
            Ok(Box::new(BnoGuiApp::new(
                &cc.egui_ctx,
                explicit_data,
                ui_state,
            )))
        }),
    )
    .map_err(|e| format!("GUI indítási hiba: {}", e))
}
