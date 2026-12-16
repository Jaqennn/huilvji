use crate::currencies::{builtin_fallback_rates, DEFAULT_CURRENCIES};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::System
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub currencies: Vec<String>,
    pub active_currency: String,
    pub last_amount: f64,
    pub always_on_top: bool,
    pub theme: ThemeMode,
    pub window_pos: Option<[f32; 2]>,
    pub window_size: Option<[f32; 2]>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            currencies: DEFAULT_CURRENCIES.iter().map(|s| (*s).to_owned()).collect(),
            active_currency: "CNY".to_owned(),
            last_amount: 100.0,
            always_on_top: false,
            theme: ThemeMode::System,
            window_pos: None,
            window_size: None,
        }
    }
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        // Deduplicate & normalize uppercase codes
        let mut seen = Vec::new();
        for code in &self.currencies {
            let upper = code.trim().to_ascii_uppercase();
            if !upper.is_empty() && !seen.contains(&upper) {
                seen.push(upper);
            }
        }
        if seen.is_empty() {
            seen = DEFAULT_CURRENCIES.iter().map(|s| (*s).to_owned()).collect();
        }
        self.currencies = seen;

        let active_upper = self.active_currency.trim().to_ascii_uppercase();
        if self.currencies.contains(&active_upper) {
            self.active_currency = active_upper;
        } else {
            self.active_currency = self.currencies[0].clone();
        }

        if !self.last_amount.is_finite() {
            self.last_amount = 100.0;
        }

        // Guard against Windows minimized sentinel coordinates (-32000, -32000)
        if let Some([x, y]) = self.window_pos {
            if !x.is_finite() || !y.is_finite() || x < -4000.0 || y < -4000.0 || x > 10000.0 || y > 10000.0 {
                self.window_pos = None;
            }
        }

        if let Some([w, h]) = self.window_size {
            if !w.is_finite() || !h.is_finite() || w < 300.0 || h < 340.0 || w > 1200.0 || h > 1600.0 {
                self.window_size = None;
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RatesCache {
    pub rates: HashMap<String, f64>,
    /// Date in `YYYY-MM-DD` (local time when synced)
    pub updated_date: String,
    /// Time in `HH:MM` (local time when synced)
    pub updated_time: String,
    /// Display timestamp in `MM-DD HH:MM`
    pub updated_month_day_time: String,
    pub source: String,
}

impl Default for RatesCache {
    fn default() -> Self {
        Self {
            rates: builtin_fallback_rates(),
            updated_date: String::new(),
            updated_time: String::new(),
            updated_month_day_time: String::new(),
            source: "builtin".to_owned(),
        }
    }
}

impl RatesCache {
    pub fn has_live_sync(&self) -> bool {
        self.source != "builtin" && !self.updated_month_day_time.is_empty()
    }
}

pub struct DataStore {
    dir: PathBuf,
}

impl DataStore {
    /// Prefer the executable's own directory for portable mode.
    /// If not writable (e.g., `C:\Program Files`), automatically fall back to `%LOCALAPPDATA%\Huilvji`.
    pub fn resolve() -> Self {
        if let Some(exe_dir) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        {
            if is_dir_writable(&exe_dir) {
                return Self { dir: exe_dir };
            }
        }

        let fallback = local_appdata_dir();
        let _ = std::fs::create_dir_all(&fallback);
        Self { dir: fallback }
    }

    pub fn config_path(&self) -> PathBuf {
        self.dir.join("config.json")
    }

    pub fn rates_path(&self) -> PathBuf {
        self.dir.join("rates_cache.json")
    }

    pub fn load_config(&self) -> AppConfig {
        let mut cfg = std::fs::read_to_string(self.config_path())
            .ok()
            .and_then(|s| serde_json::from_str::<AppConfig>(&s).ok())
            .unwrap_or_default();
        cfg.sanitize();
        cfg
    }

    pub fn save_config(&self, cfg: &AppConfig) {
        if let Ok(json) = serde_json::to_string_pretty(cfg) {
            let _ = std::fs::write(self.config_path(), json);
        }
    }

    pub fn load_rates(&self) -> RatesCache {
        let mut cache = std::fs::read_to_string(self.rates_path())
            .ok()
            .and_then(|s| serde_json::from_str::<RatesCache>(&s).ok())
            .unwrap_or_default();

        // Ensure built-in currencies always have at least a fallback entry
        let fallback = builtin_fallback_rates();
        for (k, v) in fallback {
            cache.rates.entry(k).or_insert(v);
        }
        cache.rates.insert("USD".to_owned(), 1.0);
        cache
    }

    pub fn save_rates(&self, cache: &RatesCache) {
        if let Ok(json) = serde_json::to_string_pretty(cache) {
            let _ = std::fs::write(self.rates_path(), json);
        }
    }
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".huilvji_write_test.tmp");
    match std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn local_appdata_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("Huilvji");
    }
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        return PathBuf::from(home).join(".huilvji");
    }
    std::env::temp_dir().join("Huilvji")
}
