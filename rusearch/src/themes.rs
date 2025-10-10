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
            Self::nord_theme(),
            Self::dracula_theme(),
            Self::monokai_theme(),
        ];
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
            "#
            .to_string(),
        }
    }

    fn nord_theme() -> Theme {
        Theme {
            id: "nord".to_string(),
            name: "Nord Theme".to_string(),
            version: "1.0.0".to_string(),
            author: "Rusearch Team".to_string(),
            css: r#"
                window {
                    background: linear-gradient(135deg, #2e3440 0%, #3b4252 100%);
                    border-radius: 20px;
                }
                box {
                    background-color: rgba(46, 52, 64, 0.95);
                    border-radius: 15px;
                    padding: 8px;
                }
                entry {
                    color: #eceff4;
                    background: #3b4252;
                    border: 2px solid #4c566a;
                    border-radius: 12px;
                    padding: 14px 18px;
                    font-size: 18px;
                    font-weight: 500;
                    min-height: 50px;
                }
                entry:focus {
                    border: 2px solid #88c0d0;
                    background: #434c5e;
                }
                entry placeholder {
                    color: #7d8794;
                }
                button {
                    background: #88c0d0;
                    color: #2e3440;
                    border: none;
                    border-radius: 8px;
                    padding: 8px 16px;
                    font-weight: 600;
                }
                button:hover {
                    background: #8fbcbb;
                }
                list {
                    background: transparent;
                    border: none;
                }
                row {
                    background: #3b4252;
                    border-radius: 8px;
                    padding: 12px;
                    margin: 4px 8px;
                    border: 1px solid #4c566a;
                }
                row:hover {
                    background: #434c5e;
                    border: 1px solid #88c0d0;
                }
                row:selected {
                    background: linear-gradient(135deg, #88c0d0 0%, #8fbcbb 100%);
                }
                row:selected label {
                    color: #2e3440;
                    font-weight: 600;
                }
                label {
                    color: #eceff4;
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
                    background-color: #3b4252;
                    color: #eceff4;
                    border-radius: 8px 8px 0 0;
                    padding: 8px 16px;
                }
                notebook tab:checked {
                    background-color: #434c5e;
                }
                switch {
                    background-color: #4c566a;
                    border-radius: 12px;
                }
                switch slider {
                    background-color: #88c0d0;
                    border-radius: 10px;
                }
                #settings-btn {
                    background: transparent;
                    border: none;
                }
                combobox#entry {
                    color: #eceff4;
                    background: #3b4252;
                    border: 2px solid #4c566a;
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

    fn dracula_theme() -> Theme {
        Theme {
            id: "dracula".to_string(),
            name: "Dracula Theme".to_string(),
            version: "1.0.0".to_string(),
            author: "Rusearch Team".to_string(),
            css: r#"
                window {
                    background: linear-gradient(135deg, #282a36 0%, #1e1f29 100%);
                    border-radius: 20px;
                }
                box {
                    background-color: rgba(40, 42, 54, 0.95);
                    border-radius: 15px;
                    padding: 8px;
                }
                entry {
                    color: #f8f8f2;
                    background: #44475a;
                    border: 2px solid #6272a4;
                    border-radius: 12px;
                    padding: 14px 18px;
                    font-size: 18px;
                    font-weight: 500;
                    min-height: 50px;
                }
                entry:focus {
                    border: 2px solid #bd93f9;
                    background: #4d5066;
                }
                entry placeholder {
                    color: #9090a0;
                }
                button {
                    background: #bd93f9;
                    color: #282a36;
                    border: none;
                    border-radius: 8px;
                    padding: 8px 16px;
                    font-weight: 600;
                }
                button:hover {
                    background: #ff79c6;
                }
                list {
                    background: transparent;
                    border: none;
                }
                row {
                    background: #44475a;
                    border-radius: 8px;
                    padding: 12px;
                    margin: 4px 8px;
                    border: 1px solid #6272a4;
                }
                row:hover {
                    background: #4d5066;
                    border: 1px solid #bd93f9;
                }
                row:selected {
                    background: linear-gradient(135deg, #bd93f9 0%, #ff79c6 100%);
                }
                row:selected label {
                    color: #282a36;
                    font-weight: 600;
                }
                label {
                    color: #f8f8f2;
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
                    background-color: #44475a;
                    color: #f8f8f2;
                    border-radius: 8px 8px 0 0;
                    padding: 8px 16px;
                }
                notebook tab:checked {
                    background-color: #4d5066;
                }
                switch {
                    background-color: #6272a4;
                    border-radius: 12px;
                }
                switch slider {
                    background-color: #bd93f9;
                    border-radius: 10px;
                }
                #settings-btn {
                    background: transparent;
                    border: none;
                }
                combobox#entry {
                    color: #f8f8f2;
                    background: #44475a;
                    border: 2px solid #6272a4;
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

    fn monokai_theme() -> Theme {
        Theme {
            id: "monokai".to_string(),
            name: "Monokai Theme".to_string(),
            version: "1.0.0".to_string(),
            author: "Rusearch Team".to_string(),
            css: r#"
                window {
                    background: linear-gradient(135deg, #272822 0%, #1e1f1c 100%);
                    border-radius: 20px;
                }
                box {
                    background-color: rgba(39, 40, 34, 0.95);
                    border-radius: 15px;
                    padding: 8px;
                }
                entry {
                    color: #f8f8f2;
                    background: #3e3d32;
                    border: 2px solid #49483e;
                    border-radius: 12px;
                    padding: 14px 18px;
                    font-size: 18px;
                    font-weight: 500;
                    min-height: 50px;
                }
                entry:focus {
                    border: 2px solid #a6e22e;
                    background: #49483e;
                }
                entry placeholder {
                    color: #75715e;
                }
                button {
                    background: #a6e22e;
                    color: #272822;
                    border: none;
                    border-radius: 8px;
                    padding: 8px 16px;
                    font-weight: 600;
                }
                button:hover {
                    background: #f92672;
                }
                list {
                    background: transparent;
                    border: none;
                }
                row {
                    background: #3e3d32;
                    border-radius: 8px;
                    padding: 12px;
                    margin: 4px 8px;
                    border: 1px solid #49483e;
                }
                row:hover {
                    background: #49483e;
                    border: 1px solid #a6e22e;
                }
                row:selected {
                    background: linear-gradient(135deg, #a6e22e 0%, #66d9ef 100%);
                }
                row:selected label {
                    color: #272822;
                    font-weight: 600;
                }
                label {
                    color: #f8f8f2;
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
                    background-color: #3e3d32;
                    color: #f8f8f2;
                    border-radius: 8px 8px 0 0;
                    padding: 8px 16px;
                }
                notebook tab:checked {
                    background-color: #49483e;
                }
                switch {
                    background-color: #49483e;
                    border-radius: 12px;
                }
                switch slider {
                    background-color: #a6e22e;
                    border-radius: 10px;
                }
                #settings-btn {
                    background: transparent;
                    border: none;
                }
                combobox#entry {
                    color: #f8f8f2;
                    background: #3e3d32;
                    border: 2px solid #49483e;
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

    fn load_custom_themes(dir: &Path) -> Vec<Theme> {
        let mut themes = Vec::new();

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("json") {
                    if let Ok(content) = fs::read_to_string(&path) {
                        if let Ok(theme) = serde_json::from_str::<Theme>(&content) {
                            println!("[INFO] Loaded theme: {} v{}", theme.name, theme.version);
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

    #[allow(dead_code)]
    pub fn get_theme(&self, id: &str) -> Option<Theme> {
        self.themes.iter().find(|t| t.id == id).cloned()
    }

    pub fn install_from_url(&mut self, url: &str) -> Result<(), String> {
        println!("[INFO] Downloading theme from: {}", url);

        let filename = url.split('/').last().unwrap_or("theme.json");
        let download_path = self.themes_dir.join(filename);

        // Download using curl/wget
        #[cfg(target_os = "windows")]
        let download_cmd = Command::new("powershell")
            .args(&[
                "-Command",
                &format!(
                    "Invoke-WebRequest -Uri '{}' -OutFile '{}'",
                    url,
                    download_path.display()
                ),
            ])
            .output();

        #[cfg(not(target_os = "windows"))]
        let download_cmd = Command::new("curl")
            .args(&["-L", url, "-o", &download_path.to_string_lossy()])
            .output();

        match download_cmd {
            Ok(output) if output.status.success() => {
                // Validate theme file
                if let Ok(content) = fs::read_to_string(&download_path) {
                    if let Ok(theme) = serde_json::from_str::<Theme>(&content) {
                        println!("[INFO] Theme '{}' installed successfully!", theme.name);
                        self.themes.push(theme);
                        return Ok(());
                    } else {
                        let _ = fs::remove_file(&download_path);
                        return Err("Invalid theme file format".to_string());
                    }
                }
                Err("Failed to read downloaded file".to_string())
            }
            Ok(output) => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                Err(format!("Failed to download theme: {}", stderr))
            }
            Err(e) => Err(format!("Download error: {}", e)),
        }
    }
}