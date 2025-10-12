// settings.rs - Fixed version
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[cfg(target_os = "windows")]
use std::ptr::null_mut;
#[cfg(target_os = "windows")]
use winapi::shared::minwindef::HKEY;
#[cfg(target_os = "windows")]
use winapi::shared::winerror::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
#[cfg(target_os = "windows")]
use winapi::um::winnt::{KEY_READ, KEY_WRITE, REG_SZ};
#[cfg(target_os = "windows")]
use winapi::um::winreg::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub plugins_dir: String,
    pub enabled_plugins: HashMap<String, bool>,
    pub theme: String,
    pub search_providers: Vec<String>,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    #[serde(default = "default_show_tray")]
    pub show_tray_icon: bool,
    #[serde(default = "default_debug_terminal")]
    pub debug_terminal: bool,
    #[serde(default = "default_auto_startup")]
    pub auto_startup: bool,
    #[serde(default = "default_hide_on_focus_lost")]
    pub hide_on_focus_lost: bool,
}

fn default_hotkey() -> String {
    "Ctrl+Space".to_string()
}

fn default_show_tray() -> bool {
    true
}

fn default_debug_terminal() -> bool {
    true
}

fn default_auto_startup() -> bool {
    false
}

fn default_hide_on_focus_lost() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        #[cfg(target_os = "windows")]
        let plugins_dir = {
            let appdata = std::env::var("APPDATA").unwrap_or_default();
            format!("{}/rusearch/plugins", appdata)
        };
        #[cfg(not(target_os = "windows"))]
        let plugins_dir = {
            let home = std::env::var("HOME")
                .or_else(|_| std::env::var("USERPROFILE"))
                .unwrap_or_else(|_| ".".to_string());
            format!("{}/.rusearch/plugins", home)
        };

        Self {
            plugins_dir,
            enabled_plugins: HashMap::new(),
            theme: "default".to_string(),
            search_providers: vec!["google".to_string(), "duckduckgo".to_string()],
            hotkey: default_hotkey(),
            show_tray_icon: default_show_tray(),
            debug_terminal: default_debug_terminal(),
            auto_startup: default_auto_startup(),
            hide_on_focus_lost: default_hide_on_focus_lost(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let config_path = Self::config_path();

        let mut settings = if let Ok(content) = fs::read_to_string(&config_path) {
            if let Ok(s) = serde_json::from_str(&content) {
                s
            } else {
                Self::default()
            }
        } else {
            Self::default()
        };

        // Sync auto_startup with actual registry status on Windows
        #[cfg(target_os = "windows")]
        {
            let actual_startup = settings.is_auto_startup_enabled();
            if settings.auto_startup != actual_startup {
                settings.auto_startup = actual_startup;
                settings.save();
            }
        }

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
        #[cfg(target_os = "windows")]
        {
            let appdata = std::env::var("APPDATA").unwrap_or_default();
            PathBuf::from(format!("{}/rusearch/settings.json", appdata))
        }
        #[cfg(not(target_os = "windows"))]
        {
            let home = std::env::var("HOME")
                .or_else(|_| std::env::var("USERPROFILE"))
                .unwrap_or_else(|_| ".".to_string());
            PathBuf::from(format!("{}/.rusearch/config.json", home))
        }
    }

    pub fn toggle_plugin(&mut self, plugin_id: &str, enabled: bool) {
        self.enabled_plugins.insert(plugin_id.to_string(), enabled);
        println!(
            "[INFO] Plugin '{}' is now {}",
            plugin_id,
            if enabled { "enabled" } else { "disabled" }
        );
    }

    pub fn set_theme(&mut self, theme_id: &str) {
        self.theme = theme_id.to_string();
        println!("[INFO] Theme set to: {}", theme_id);
    }

    pub fn set_hotkey(&mut self, hotkey: &str) {
        self.hotkey = hotkey.to_string();
        println!("[INFO] Hotkey set to: {}", hotkey);
    }

    pub fn set_tray_icon(&mut self, enabled: bool) {
        self.show_tray_icon = enabled;
        println!(
            "[INFO] Tray icon: {}",
            if enabled { "enabled" } else { "disabled" }
        );
    }

    pub fn set_debug_terminal(&mut self, enabled: bool) {
        self.debug_terminal = enabled;
        println!(
            "[INFO] Debug terminal: {}",
            if enabled { "enabled" } else { "disabled" }
        );
    }

    pub fn get_themes_dir(&self) -> String {
        #[cfg(target_os = "windows")]
        {
            let appdata = std::env::var("APPDATA").unwrap_or_default();
            format!("{}/rusearch/themes", appdata)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let home = std::env::var("HOME")
                .or_else(|_| std::env::var("USERPROFILE"))
                .unwrap_or_else(|_| ".".to_string());
            format!("{}/.rusearch/themes", home)
        }
    }

    pub fn set_auto_startup(&mut self, enabled: bool) {
        self.auto_startup = enabled;

        #[cfg(target_os = "windows")]
        {
            if enabled {
                self.enable_windows_startup();
            } else {
                self.disable_windows_startup();
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            println!("[INFO] Auto-startup is only supported on Windows");
        }

        println!(
            "[INFO] Auto-startup: {}",
            if enabled { "enabled" } else { "disabled" }
        );
    }

    #[cfg(target_os = "windows")]
    fn enable_windows_startup(&self) {
        unsafe {
            let hkey = HKEY_CURRENT_USER;
            let subkey =
                b"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\0".as_ptr() as *const i8;
            let value_name = b"rusearch\0".as_ptr() as *const i8;

            // First open the registry key
            let mut opened_key: HKEY = std::ptr::null_mut();
            let open_result = RegOpenKeyExA(hkey, subkey, 0, KEY_WRITE, &mut opened_key);

            if open_result != ERROR_SUCCESS as i32 {
                eprintln!("[ERROR] Failed to open registry key: {}", open_result);
                return;
            }

            let exe_path = std::env::current_exe()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            // Add quotes around path to handle spaces
            let value_data = format!("\"{}\"", exe_path).as_bytes().to_vec();

            let result = RegSetValueExA(
                opened_key,
                value_name,
                0,
                REG_SZ,
                value_data.as_ptr() as *const u8,
                value_data.len() as u32,
            );

            // Close the opened key
            RegCloseKey(opened_key);

            if result == ERROR_SUCCESS as i32 {
                println!("[SUCCESS] Auto-startup enabled in Windows Registry");
                println!("[INFO] Registry path: {}", exe_path);
            } else {
                eprintln!("[ERROR] Failed to enable auto-startup: {}", result);
            }
        }
    }

    #[cfg(target_os = "windows")]
    fn disable_windows_startup(&self) {
        unsafe {
            let hkey = HKEY_CURRENT_USER;
            let subkey =
                b"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\0".as_ptr() as *const i8;
            let value_name = b"rusearch\0".as_ptr() as *const i8;

            // First open the registry key
            let mut opened_key: HKEY = std::ptr::null_mut();
            let open_result = RegOpenKeyExA(hkey, subkey, 0, KEY_WRITE, &mut opened_key);

            if open_result != ERROR_SUCCESS as i32 {
                eprintln!("[ERROR] Failed to open registry key: {}", open_result);
                return;
            }

            let result = RegDeleteValueA(opened_key, value_name);

            // Close the opened key
            RegCloseKey(opened_key);

            if result == ERROR_SUCCESS as i32 {
                println!("[SUCCESS] Auto-startup disabled in Windows Registry");
            } else if result == ERROR_FILE_NOT_FOUND as i32 {
                println!("[INFO] Auto-startup was not enabled");
            } else {
                eprintln!("[ERROR] Failed to disable auto-startup: {}", result);
            }
        }
    }

    #[cfg(target_os = "windows")]
    pub fn is_auto_startup_enabled(&self) -> bool {
        unsafe {
            let hkey = HKEY_CURRENT_USER;
            let subkey =
                b"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\0".as_ptr() as *const i8;
            let value_name = b"rusearch\0".as_ptr() as *const i8;

            // First open the registry key
            let mut opened_key: HKEY = std::ptr::null_mut();
            let open_result = RegOpenKeyExA(hkey, subkey, 0, KEY_READ, &mut opened_key);

            if open_result != ERROR_SUCCESS as i32 {
                return false;
            }

            let mut data_type: u32 = 0;
            let mut data_size: u32 = 0;

            let result = RegQueryValueExA(
                opened_key,
                value_name,
                null_mut(),
                &mut data_type,
                null_mut(),
                &mut data_size,
            );

            // Close the opened key
            RegCloseKey(opened_key);

            result == ERROR_SUCCESS as i32
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn is_auto_startup_enabled(&self) -> bool {
        false
    }
}
