// themes.rs
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub css: String,
}

#[derive(Clone)]
pub struct ThemeManager {
    themes_dir: PathBuf,
    themes: Vec<Theme>,
}

impl ThemeManager {
    pub fn new(themes_dir: &str) -> Self {
        let themes_dir = PathBuf::from(themes_dir);

        if !themes_dir.exists() {
            let _ = fs::create_dir_all(&themes_dir);
            println!("[INFO] Created themes directory: {:?}", themes_dir);
        }

        let mut themes = vec![
            Self::default_theme(),
            Self::dark_theme(),
            Self::modern_dark_theme(),
        ];

        // Load built-in custom themes from source directory (during development)
        // Try current directory first (for development), then try relative to executable
        let possible_builtin_dirs = vec![
            // Development paths
            PathBuf::from("src/themes"),
            PathBuf::from("rusearch/src/themes"),
            std::env::current_dir()
                .unwrap_or_default()
                .join("src")
                .join("themes"),
            std::env::current_dir()
                .unwrap_or_default()
                .join("rusearch")
                .join("src")
                .join("themes"),
            // Production paths (next to executable)
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_default()
                .join("themes"),
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_default()
                .join("src")
                .join("themes"),
        ];

        for builtin_themes_dir in possible_builtin_dirs {
            if builtin_themes_dir.exists() {
                let builtin_themes = Self::load_custom_themes(&builtin_themes_dir);
                if !builtin_themes.is_empty() {
                    println!(
                        "[INFO] Loaded {} built-in custom themes from: {:?}",
                        builtin_themes.len(),
                        builtin_themes_dir
                    );
                    themes.extend(builtin_themes);
                    break; // Found themes, no need to check other paths
                }
            }
        }

        // Load user-installed themes
        themes.extend(Self::load_custom_themes(&themes_dir));

        Self { themes_dir, themes }
    }

    fn default_theme() -> Theme {
        Theme {
            id: "default".to_string(),
            name: "Default (Purple Gradient)".to_string(),
            version: "1.0.0".to_string(),
            author: "Rusearch Team".to_string(),
            css: r#"
                window {
                    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
                    border-radius: 20px;
                }
                box {
                    background-color: rgba(255, 255, 255, 0.95);
                    border-radius: 15px;
                    padding: 8px;
                }
                entry {
                    color: #2d3748;
                    background: linear-gradient(to bottom, #ffffff, #f7fafc);
                    border: 2px solid #e2e8f0;
                    border-radius: 12px;
                    padding: 14px 18px;
                    font-size: 18px;
                    font-weight: 500;
                    min-height: 50px;
                }
                entry:focus {
                    border: 2px solid #667eea;
                    background: #ffffff;
                }
                button {
                    background: #667eea;
                    color: white;
                    border: none;
                    border-radius: 8px;
                    padding: 8px 16px;
                    font-weight: 500;
                }
                button:hover {
                    background: #764ba2;
                }
                list {
                    background: transparent;
                    border: none;
                }
                row {
                    background: #ffffff;
                    border-radius: 8px;
                    padding: 12px;
                    margin: 4px 8px;
                    border: 1px solid #e2e8f0;
                }
                row:hover {
                    background: #f7fafc;
                    border: 1px solid #667eea;
                }
                row:selected {
                    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
                }
                row:selected label {
                    color: white;
                }
                notebook {
                    background-color: transparent;
                }
                notebook header {
                    background-color: transparent;
                }
                notebook tab {
                    background-color: rgba(255, 255, 255, 0.8);
                    color: #2d3748;
                    border-radius: 8px 8px 0 0;
                    padding: 8px 16px;
                }
                notebook tab:checked {
                    background-color: rgba(255, 255, 255, 0.95);
                }
                /* Settings Window Styles - Default Theme */
                window#settings-window {
                    background: #f8f9fa;
                }
                window#settings-window box {
                    background: transparent;
                    border-radius: 0;
                }
                window#settings-window label {
                    color: #2d3748;
                }
                window#settings-window entry {
                    background: #ffffff;
                    border: 1px solid #e2e8f0;
                    border-radius: 8px;
                    padding: 10px;
                    color: #2d3748;
                }
                window#settings-window button {
                    background: #667eea;
                    color: white;
                    border: none;
                    border-radius: 8px;
                    padding: 10px 20px;
                    font-weight: 500;
                }
                window#settings-window button:hover {
                    background: #764ba2;
                }
                window#settings-window list {
                    background: transparent;
                }
                window#settings-window row {
                    background: #f7fafc;
                    border-radius: 8px;
                    padding: 15px;
                    margin: 5px 0;
                    border: 1px solid #e2e8f0;
                }
                window#settings-window row:hover {
                    background: #edf2f7;
                    border: 1px solid #667eea;
                }
                window#settings-window switch {
                    background-color: #e2e8f0;
                    border-radius: 12px;
                }
                window#settings-window switch slider {
                    background-color: #667eea;
                    border-radius: 10px;
                }
                window#settings-window combobox {
                    background: #ffffff;
                    border: 1px solid #e2e8f0;
                    border-radius: 8px;
                    padding: 8px;
                    color: #2d3748;
                }
                /* Setting Cards */
                window#settings-window #setting-card {
                    background: linear-gradient(135deg, #f7fafc 0%, #edf2f7 100%);
                    border-radius: 12px;
                    padding: 20px;
                    margin: 8px 0;
                    border: 1px solid #e2e8f0;
                    min-height: 80px;
                }
                window#settings-window #setting-card:hover {
                    background: linear-gradient(135deg, #edf2f7 0%, #e2e8f0 100%);
                    border: 1px solid #cbd5e0;
                }
                window#settings-window #settings-section {
                    background: transparent;
                }
                window#settings-window #settings-header {
                    background: transparent;
                }
                window#settings-window notebook {
                    background: transparent;
                    min-height: 500px;
                }
                window#settings-window notebook tab {
                    min-height: 40px;
                    padding: 12px 20px;
                }
                switch {
                    background-color: #e2e8f0;
                    border-radius: 12px;
                }
                switch slider {
                    background-color: #667eea;
                    border-radius: 10px;
                }
                #settings-btn {
                    background: transparent;
                    border: none;
                }
                combobox#entry {
                    border-radius: 12px;
                    padding: 14px 18px;
                    font-size: 18px;
                    font-weight: 500;
                    min-height: 50px;
                }
            "#
            .to_string(),
        }
    }

    fn modern_dark_theme() -> Theme {
        Theme {
            id: "modern-dark".to_string(),
            name: "Modern Dark".to_string(),
            version: "1.0.0".to_string(),
            author: "Rusearch Team".to_string(),
            css: r#"
                window {
                    background: #1e1e1e;
                    border-radius: 12px;
                    border: 1px solid #333;
                }
                box {
                    background: #1e1e1e;
                    padding: 8px;
                }
                entry {
                    color: #e0e0e0;
                    background: #2d2d2d;
                    border: 1px solid #444;
                    border-radius: 8px;
                    padding: 12px;
                    font-size: 16px;
                }
                entry:focus {
                    border: 1px solid #007acc;
                }
                button {
                    background: #007acc;
                    color: white;
                    border: none;
                    border-radius: 8px;
                    padding: 8px 16px;
                }
                button:hover {
                    background: #005f9e;
                }
                list {
                    background: #1e1e1e;
                }
                row {
                    background: #2d2d2d;
                    border-radius: 8px;
                    padding: 12px;
                    margin: 4px 0;
                    border: 1px solid transparent;
                }
                row:hover {
                    background: #3a3a3a;
                }
                row:selected {
                    background: #007acc;
                }
                row:selected label {
                    color: white;
                }
                label {
                    color: #e0e0e0;
                }
                /* Settings Window - Modern Dark */
                window#settings-window {
                    background: #1e1e1e;
                }
                window#settings-window box {
                    background: transparent;
                    border-radius: 0;
                }
                window#settings-window #setting-card {
                    background: linear-gradient(135deg, #2d2d2d 0%, #3a3a3a 100%);
                    border-radius: 12px;
                    padding: 20px;
                    margin: 8px 0;
                    border: 1px solid #444;
                    min-height: 80px;
                }
                window#settings-window #setting-card:hover {
                    background: linear-gradient(135deg, #3a3a3a 0%, #454545 100%);
                    border: 1px solid #555;
                }
                window#settings-window #settings-section {
                    background: transparent;
                }
                window#settings-window #settings-header {
                    background: transparent;
                }
                window#settings-window notebook {
                    background: transparent;
                    min-height: 500px;
                }
                window#settings-window notebook tab {
                    min-height: 40px;
                    padding: 12px 20px;
                }
                switch {
                    background-color: #3a3a3a;
                }
                switch:checked {
                    background-color: #007acc;
                }
            "#
            .to_string(),
        }
    }

    fn dark_theme() -> Theme {
        Theme {
            id: "dark".to_string(),
            name: "Dark Mode".to_string(),
            version: "1.0.0".to_string(),
            author: "Rusearch Team".to_string(),
            css: r#"
                window {
                    background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
                    border-radius: 20px;
                }
                box {
                    background-color: rgba(30, 30, 46, 0.95);
                    border-radius: 15px;
                    padding: 8px;
                }
                entry {
                    color: #e0e0e0;
                    background: #2d2d44;
                    border: 2px solid #3d3d5c;
                    border-radius: 12px;
                    padding: 14px 18px;
                    font-size: 18px;
                    font-weight: 500;
                    min-height: 50px;
                }
                entry:focus {
                    border: 2px solid #5865f2;
                    background: #353549;
                }
                entry placeholder {
                    color: #808080;
                }
                button {
                    background: #5865f2;
                    color: white;
                    border: none;
                    border-radius: 8px;
                    padding: 8px 16px;
                    font-weight: 500;
                }
                button:hover {
                    background: #4752c4;
                }
                list {
                    background: transparent;
                    border: none;
                }
                row {
                    background: #2d2d44;
                    border-radius: 8px;
                    padding: 12px;
                    margin: 4px 8px;
                    border: 1px solid #3d3d5c;
                }
                row:hover {
                    background: #353549;
                    border: 1px solid #5865f2;
                }
                row:selected {
                    background: linear-gradient(135deg, #5865f2 0%, #4752c4 100%);
                }
                row:selected label {
                    color: white;
                }
                label {
                    color: #e0e0e0;
                }
                scrolledwindow {
                    background: transparent;
                    border: none;
                }
                notebook {
                    background-color: transparent;
                }
                notebook header {
                    background-color: transparent;
                }
                notebook tab {
                    background-color: #2d2d44;
                    color: #e0e0e0;
                    border-radius: 8px 8px 0 0;
                    padding: 8px 16px;
                }
                notebook tab:checked {
                    background-color: #353549;
                }
                switch {
                    background-color: #3d3d5c;
                    border-radius: 12px;
                }
                switch slider {
                    background-color: #5865f2;
                    border-radius: 10px;
                }
                #settings-btn {
                    background: transparent;
                    border: none;
                }
                combobox#entry {
                    color: #e0e0e0;
                    background: #2d2d44;
                    border: 2px solid #3d3d5c;
                    border-radius: 12px;
                    padding: 14px 18px;
                    font-size: 18px;
                    font-weight: 500;
                    min-height: 50px;
                }
                /* Settings Window Styles - Dark Theme */
                window#settings-window {
                    background: #1a1a2e;
                }
                window#settings-window box {
                    background: transparent;
                    border-radius: 0;
                }
                window#settings-window label {
                    color: #e0e0e0;
                }
                window#settings-window entry {
                    background: #353549;
                    border: 1px solid #3d3d5c;
                    border-radius: 8px;
                    padding: 10px;
                    color: #e0e0e0;
                }
                window#settings-window button {
                    background: #5865f2;
                    color: white;
                    border: none;
                    border-radius: 8px;
                    padding: 10px 20px;
                    font-weight: 500;
                }
                window#settings-window button:hover {
                    background: #4752c4;
                }
                window#settings-window list {
                    background: transparent;
                }
                window#settings-window row {
                    background: #353549;
                    border-radius: 8px;
                    padding: 15px;
                    margin: 5px 0;
                    border: 1px solid #3d3d5c;
                }
                window#settings-window row:hover {
                    background: #3d3d5c;
                    border: 1px solid #5865f2;
                }
                window#settings-window switch {
                    background-color: #3d3d5c;
                    border-radius: 12px;
                }
                window#settings-window switch slider {
                    background-color: #5865f2;
                    border-radius: 10px;
                }
                window#settings-window combobox {
                    background: #353549;
                    border: 1px solid #3d3d5c;
                    border-radius: 8px;
                    padding: 8px;
                    color: #e0e0e0;
                }
                /* Setting Cards - Dark Theme */
                window#settings-window #setting-card {
                    background: linear-gradient(135deg, #2d2d44 0%, #353549 100%);
                    border-radius: 12px;
                    padding: 20px;
                    margin: 8px 0;
                    border: 1px solid #3d3d5c;
                    min-height: 80px;
                }
                window#settings-window #setting-card:hover {
                    background: linear-gradient(135deg, #353549 0%, #3d3d5c 100%);
                    border: 1px solid #5865f2;
                }
                window#settings-window #settings-section {
                    background: transparent;
                }
                window#settings-window #settings-header {
                    background: transparent;
                }
                window#settings-window notebook {
                    background: transparent;
                    min-height: 500px;
                }
                window#settings-window notebook tab {
                    min-height: 40px;
                    padding: 12px 20px;
                }
                window#settings-window scrolledwindow {
                    background: transparent;
                    border: none;
                }
                window#settings-window textview {
                    background: #353549;
                    color: #e0e0e0;
                }
                window#settings-window textview text {
                    background: #353549;
                    color: #e0e0e0;
                }
                window#settings-window frame {
                    background: transparent;
                    border: none;
                }
                window#settings-window .view {
                    background: transparent;
                }
                window#settings-window viewport {
                    background: transparent;
                }
                window#settings-window grid {
                    background: transparent;
                }
                window#settings-window revealer {
                    background: transparent;
                }
                window#settings-window actionbar {
                    background: #2d2d44;
                }
                window#settings-window headerbar {
                    background: #2d2d44;
                    color: #e0e0e0;
                }
                window#settings-window menubar {
                    background: #2d2d44;
                    color: #e0e0e0;
                }
                window#settings-window toolbar {
                    background: #2d2d44;
                    color: #e0e0e0;
                }
                window#settings-window separator {
                    background: #3d3d5c;
                }
                window#settings-window paned {
                    background: transparent;
                }
                window#settings-window * {
                    color: #e0e0e0;
                }
            "#
            .to_string(),
        }
    }

    fn load_custom_themes(dir: &Path) -> Vec<Theme> {
        let mut themes = Vec::new();

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("json") {
                    if let Ok(content) = fs::read_to_string(&path) {
                        if let Ok(theme) = serde_json::from_str::<Theme>(&content) {
                            println!(
                                "[INFO] Loaded custom theme: {} v{}",
                                theme.name, theme.version
                            );
                            themes.push(theme);
                        }
                    }
                }
            }
        }

        themes
    }

    pub fn list_themes(&self) -> Vec<Theme> {
        self.themes.clone()
    }

    pub fn get_theme(&self, id: &str) -> Option<Theme> {
        self.themes.iter().find(|t| t.id == id).cloned()
    }

    pub fn install_from_url(&mut self, url: &str) -> Result<(), String> {
        // Download theme JSON from URL
        let output = Command::new("powershell")
            .arg("-Command")
            .arg(format!(
                "Invoke-WebRequest -Uri '{}' -OutFile temp_theme.json",
                url
            ))
            .output()
            .map_err(|e| format!("Failed to download theme: {}", e))?;

        if !output.status.success() {
            return Err("Failed to download theme".to_string());
        }

        // Read and parse theme
        let content = fs::read_to_string("temp_theme.json")
            .map_err(|e| format!("Failed to read theme file: {}", e))?;

        let theme: Theme =
            serde_json::from_str(&content).map_err(|e| format!("Invalid theme format: {}", e))?;

        // Save theme to themes directory
        let theme_path = self.themes_dir.join(format!("{}.json", theme.id));
        fs::write(&theme_path, content).map_err(|e| format!("Failed to save theme: {}", e))?;

        // Clean up temp file
        let _ = fs::remove_file("temp_theme.json");

        // Add to themes list
        self.themes.push(theme.clone());
        println!("[INFO] Installed theme: {} v{}", theme.name, theme.version);

        Ok(())
    }
}
