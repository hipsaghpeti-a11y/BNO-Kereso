use crate::gui::theme::ThemePreset;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowMode {
    Normal,
    MiniPortrait,
}

impl Default for WindowMode {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiState {
    pub favorites: Vec<String>,
    pub recent_copied: Vec<(String, String)>,
    pub recent_searches: Vec<String>,
    pub theme_preset: ThemePreset,
    pub dark_mode: bool,
    pub window_mode: WindowMode,
    pub always_on_top: bool,
    pub dev_mode: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            favorites: vec![
                "I10H0".to_string(),
                "J06.90".to_string(),
                "E11.90".to_string(),
                "K35.90".to_string(),
            ],
            recent_copied: Vec::new(),
            recent_searches: Vec::new(),
            theme_preset: ThemePreset::Med,
            dark_mode: false,
            window_mode: WindowMode::Normal,
            always_on_top: false,
            dev_mode: false,
        }
    }
}

impl UiState {
    fn config_path() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        let base = std::env::var_os("APPDATA").map(PathBuf::from);
        #[cfg(not(target_os = "windows"))]
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));

        base.map(|dir| dir.join("bno_search").join("ui_state.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(&path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn record_copied(&mut self, code: &str, name: &str) {
        self.recent_copied.retain(|(c, _)| c != code);
        self.recent_copied
            .insert(0, (code.to_string(), name.to_string()));
        self.recent_copied.truncate(15);
        self.save();
    }

    pub fn record_search(&mut self, query: &str) {
        let trimmed = query.trim();
        if trimmed.chars().count() < 2 {
            return;
        }
        let lower = trimmed.to_lowercase();
        self.recent_searches.retain(|q| q.to_lowercase() != lower);
        self.recent_searches.insert(0, trimmed.to_string());
        self.recent_searches.truncate(15);
        self.save();
    }

    pub fn remove_recent_search(&mut self, query: &str) {
        self.recent_searches.retain(|q| q != query);
        self.save();
    }

    pub fn clear_history(&mut self) {
        self.recent_copied.clear();
        self.recent_searches.clear();
        self.save();
    }

    pub fn toggle_favorite(&mut self, code: &str) {
        if let Some(pos) = self.favorites.iter().position(|c| c == code) {
            self.favorites.remove(pos);
        } else {
            self.favorites.push(code.to_string());
        }
        self.save();
    }

    pub fn is_favorite(&self, code: &str) -> bool {
        self.favorites.iter().any(|c| c.eq_ignore_ascii_case(code))
    }

    /// Régi, pont nélküli / rövidített mentett kedvenc kódok (pl. `I10.H`, `J06.9`, `K35.8`)
    /// automatikus átírása a hivatalos NEAK `display_code` formátumra.
    pub fn migrate_legacy_favorites(&mut self, resolve: impl Fn(&str) -> Option<String>) -> bool {
        let mut changed = false;
        let mut migrated = Vec::with_capacity(self.favorites.len());
        for code in &self.favorites {
            let canonical = resolve(code).unwrap_or_else(|| code.clone());
            if canonical != *code {
                changed = true;
            }
            if !migrated.iter().any(|c: &String| c.eq_ignore_ascii_case(&canonical)) {
                migrated.push(canonical);
            } else {
                changed = true;
            }
        }
        if changed {
            self.favorites = migrated;
            self.save();
        }
        changed
    }

    pub fn history_count(&self) -> usize {
        self.recent_copied.len() + self.recent_searches.len()
    }
}
