// plugins.rs
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub enabled: bool,
    pub triggers: Vec<String>,
    pub actions: Vec<PluginAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginAction {
    pub pattern: String,
    pub icon: String,
    pub title_template: String,
    pub action_type: String, // "url", "command", "script"
    pub action_value: String,
}

#[derive(Debug, Clone)]
pub struct PluginResult {
    pub title: String,
    pub icon: String,
    pub action: String,
}

#[derive(Clone)]
pub struct PluginManager {
    plugins_dir: PathBuf,
    plugins: Vec<PluginManifest>,
}

impl PluginManager {
    pub fn new(plugins_dir: &str) -> Self {
        let plugins_dir = PathBuf::from(plugins_dir);

        // Create user plugins directory if it doesn't exist
        if !plugins_dir.exists() {
            let _ = fs::create_dir_all(&plugins_dir);
            println!("[INFO] Created plugins directory: {:?}", plugins_dir);
        }

        let mut plugins = Vec::new();

        // Load built-in plugins from src/plugins
        let builtin_dir = PathBuf::from("src/plugins");
        if builtin_dir.exists() {
            let builtin_plugins = Self::load_plugins(&builtin_dir);
            println!("[INFO] Loaded {} built-in plugins", builtin_plugins.len());
            plugins.extend(builtin_plugins);
        } else {
            println!(
                "[WARN] Built-in plugins directory not found: {:?}",
                builtin_dir
            );
        }

        // Load user-installed plugins
        let user_plugins = Self::load_plugins(&plugins_dir);
        println!("[INFO] Loaded {} user plugins", user_plugins.len());
        plugins.extend(user_plugins);

        Self {
            plugins_dir,
            plugins,
        }
    }

    fn load_plugins(dir: &Path) -> Vec<PluginManifest> {
        let mut plugins = Vec::new();

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let manifest_path = path.join("manifest.json");
                    if manifest_path.exists() {
                        if let Ok(content) = fs::read_to_string(&manifest_path) {
                            match serde_json::from_str::<PluginManifest>(&content) {
                                Ok(manifest) => {
                                    println!(
                                        "[INFO] Loaded plugin: {} v{}",
                                        manifest.name, manifest.version
                                    );
                                    plugins.push(manifest);
                                }
                                Err(e) => {
                                    eprintln!(
                                        "[ERROR] Failed to parse manifest {:?}: {}",
                                        manifest_path, e
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        plugins
    }

    pub fn list_plugins(&self) -> Vec<PluginManifest> {
        self.plugins.clone()
    }

    pub fn search(&mut self, query: &str) -> Result<Vec<PluginResult>, String> {
        let mut results = Vec::new();
        let query_lower = query.to_lowercase();

        for plugin in &self.plugins {
            if !plugin.enabled {
                continue;
            }

            // Check if query starts with any trigger
            let has_trigger = plugin.triggers.iter().any(|trigger| {
                query_lower.starts_with(&format!("{} ", trigger.to_lowercase()))
                    || query_lower == trigger.to_lowercase()
            });

            if has_trigger {
                for action in &plugin.actions {
                    // Remove trigger from query
                    let clean_query = plugin
                        .triggers
                        .iter()
                        .find(|t| query_lower.starts_with(&format!("{} ", t.to_lowercase())))
                        .map(|t| query[t.len()..].trim())
                        .unwrap_or(query);

                    let title = action.title_template.replace("{query}", clean_query);

                    let action_str = match action.action_type.as_str() {
                        "url" => action
                            .action_value
                            .replace("{query}", &urlencoding::encode(clean_query)),
                        "command" => format!(
                            "cmd:{}",
                            action.action_value.replace("{query}", clean_query)
                        ),
                        _ => action.action_value.clone(),
                    };

                    results.push(PluginResult {
                        title,
                        icon: action.icon.clone(),
                        action: action_str,
                    });
                }
            }
        }

        Ok(results)
    }

    pub fn install_from_github(&mut self, github_url: &str) -> Result<(), String> {
        println!("[INFO] Installing plugin from: {}", github_url);

        // Parse GitHub URL (e.g., "user/repo" or full URL)
        let repo = if github_url.starts_with("http") {
            github_url
                .trim_end_matches('/')
                .split('/')
                .rev()
                .take(2)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("/")
        } else {
            github_url.to_string()
        };

        // Create download URL
        let download_url = format!("https://github.com/{}/archive/refs/heads/main.zip", repo);
        let plugin_name = repo.split('/').last().unwrap_or("plugin");
        let download_path = self.plugins_dir.join(format!("{}.zip", plugin_name));
        let extract_path = self.plugins_dir.join(plugin_name);

        println!("[INFO] Downloading from: {}", download_url);

        // Download using curl/wget
        #[cfg(target_os = "windows")]
        let download_cmd = Command::new("powershell")
            .args(&[
                "-Command",
                &format!(
                    "Invoke-WebRequest -Uri '{}' -OutFile '{}'",
                    download_url,
                    download_path.display()
                ),
            ])
            .output();

        #[cfg(not(target_os = "windows"))]
        let download_cmd = Command::new("curl")
            .args(&["-L", &download_url, "-o", &download_path.to_string_lossy()])
            .output();

        match download_cmd {
            Ok(output) if output.status.success() => {
                println!("[INFO] Downloaded plugin successfully");

                // Extract zip
                #[cfg(target_os = "windows")]
                let extract_cmd = Command::new("powershell")
                    .args(&[
                        "-Command",
                        &format!(
                            "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                            download_path.display(),
                            self.plugins_dir.display()
                        ),
                    ])
                    .output();

                #[cfg(not(target_os = "windows"))]
                let extract_cmd = Command::new("unzip")
                    .args(&[
                        "-o",
                        &download_path.to_string_lossy(),
                        "-d",
                        &self.plugins_dir.to_string_lossy(),
                    ])
                    .output();

                match extract_cmd {
                    Ok(_) => {
                        // Clean up zip file
                        let _ = fs::remove_file(&download_path);

                        // Reload plugins
                        self.plugins = Self::load_plugins(&self.plugins_dir);

                        println!("[INFO] Plugin installed and loaded successfully!");
                        Ok(())
                    }
                    Err(e) => Err(format!("Failed to extract plugin: {}", e)),
                }
            }
            Ok(output) => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                Err(format!("Failed to download plugin: {}", stderr))
            }
            Err(e) => Err(format!("Download error: {}", e)),
        }
    }
}
