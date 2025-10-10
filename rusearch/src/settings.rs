// settings.rs
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub plugins_dir: String,
    pub enabled_plugins: HashMap<String, bool>,
    pub theme: String,
    pub search_providers: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_else(|_| ".".to_string());

        // User plugins directory for downloaded plugins
        let plugins_dir = format!("{}/.rusearch/plugins", home);

        Self {
            plugins_dir,
            enabled_plugins: HashMap::new(),
            theme: "default".to_string(),
            search_providers: vec!["google".to_string(), "duckduckgo".to_string()],
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let config_path = Self::config_path();

        if let Ok(content) = fs::read_to_string(&config_path) {
            if let Ok(settings) = serde_json::from_str(&content) {
                return settings;
            }
        }

        let settings = Self::default();
        settings.save();
        settings
    }

    pub fn save(&self) {
        let config_path = Self::config_path();

        if let Some(parent) = config_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&config_path, json);
            println!("[INFO] Settings saved to: {:?}", config_path);
        }
    }

    fn config_path() -> PathBuf {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_else(|_| ".".to_string());

        PathBuf::from(format!("{}/.rusearch/config.json", home))
    }

    pub fn toggle_plugin(&mut self, plugin_id: &str, enabled: bool) {
        self.enabled_plugins.insert(plugin_id.to_string(), enabled);
        println!(
            "[INFO] Plugin '{}' is now {}",
            plugin_id,
            if enabled { "enabled" } else { "disabled" }
        );
    }

    #[allow(dead_code)]
    pub fn is_plugin_enabled(&self, plugin_id: &str) -> bool {
        self.enabled_plugins
            .get(plugin_id)
            .copied()
            .unwrap_or(false)
    }

    pub fn set_theme(&mut self, theme_id: &str) {
        self.theme = theme_id.to_string();
        println!("[INFO] Theme set to: {}", theme_id);
        self.save();
    }

    pub fn get_themes_dir(&self) -> String {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_else(|_| ".".to_string());

        format!("{}/.rusearch/themes", home)
    }
}
