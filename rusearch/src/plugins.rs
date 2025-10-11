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

        // Load built-in plugins from source directory
        // Try multiple possible paths
        let possible_builtin_dirs = vec![
            // Development paths
            PathBuf::from("src/plugins"),
            PathBuf::from("rusearch/src/plugins"),
            std::env::current_dir()
                .unwrap_or_default()
                .join("src")
                .join("plugins"),
            std::env::current_dir()
                .unwrap_or_default()
                .join("rusearch")
                .join("src")
                .join("plugins"),
            // Production paths (next to executable)
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_default()
                .join("plugins"),
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_default()
                .join("src")
                .join("plugins"),
        ];

        let mut found_builtin = false;
        for builtin_dir in possible_builtin_dirs {
            if builtin_dir.exists() {
                let builtin_plugins = Self::load_plugins(&builtin_dir);
                if !builtin_plugins.is_empty() {
                    println!(
                        "[INFO] Loaded {} built-in plugins from: {:?}",
                        builtin_plugins.len(),
                        builtin_dir
                    );
                    plugins.extend(builtin_plugins);
                    found_builtin = true;
                    break;
                }
            }
        }

        if !found_builtin {
            println!("[WARN] Built-in plugins directory not found in any location");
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

    pub fn refresh_plugins(&mut self) {
        println!("[INFO] Refreshing plugins...");

        let mut plugins = Vec::new();

        // Load built-in plugins from source directory - try multiple paths
        let possible_builtin_dirs = vec![
            // Development paths
            PathBuf::from("src/plugins"),
            PathBuf::from("rusearch/src/plugins"),
            std::env::current_dir()
                .unwrap_or_default()
                .join("src")
                .join("plugins"),
            std::env::current_dir()
                .unwrap_or_default()
                .join("rusearch")
                .join("src")
                .join("plugins"),
            // Production paths (next to executable)
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_default()
                .join("plugins"),
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_default()
                .join("src")
                .join("plugins"),
        ];

        let mut found_builtin = false;
        for builtin_dir in possible_builtin_dirs {
            if builtin_dir.exists() {
                let builtin_plugins = Self::load_plugins(&builtin_dir);
                if !builtin_plugins.is_empty() {
                    println!(
                        "[INFO] Reloaded {} built-in plugins from: {:?}",
                        builtin_plugins.len(),
                        builtin_dir
                    );
                    plugins.extend(builtin_plugins);
                    found_builtin = true;
                    break;
                }
            }
        }

        if !found_builtin {
            println!("[WARN] Built-in plugins directory not found in any location during refresh");
        }

        // Load user-installed plugins
        let user_plugins = Self::load_plugins(&self.plugins_dir);
        println!("[INFO] Reloaded {} user plugins", user_plugins.len());
        plugins.extend(user_plugins);

        self.plugins = plugins;
        println!("[INFO] Plugin refresh completed!");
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
                        "calculate" => {
                            // Special handling for calculator plugin
                            if plugin.id == "calculator" && !clean_query.is_empty() {
                                match evaluate_math_expression(clean_query) {
                                    Ok(result) => format!("result:{}", result),
                                    Err(e) => format!("error:{}", e),
                                }
                            } else {
                                action.action_value.clone()
                            }
                        }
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
        let _extract_path = self.plugins_dir.join(plugin_name);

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

// Simple math expression evaluator
fn evaluate_math_expression(expr: &str) -> Result<f64, String> {
    let expr = expr.trim();

    // Basic safety check - only allow numbers, operators, parentheses, and spaces
    if !expr
        .chars()
        .all(|c| c.is_ascii_digit() || "+-*/(). ".contains(c))
    {
        return Err("Invalid characters in expression".to_string());
    }

    // Simple evaluation using a basic parser
    match evaluate_expression(expr) {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Math error: {}", e)),
    }
}

fn evaluate_expression(expr: &str) -> Result<f64, String> {
    let expr = expr.replace(" ", "");

    // Handle parentheses first
    if expr.contains('(') {
        return evaluate_with_parentheses(&expr);
    }

    // Handle multiplication and division
    if expr.contains('*') || expr.contains('/') {
        return evaluate_mult_div(&expr);
    }

    // Handle addition and subtraction
    if expr.contains('+') || expr.contains('-') {
        return evaluate_add_sub(&expr);
    }

    // Just a number
    expr.parse::<f64>()
        .map_err(|_| "Invalid number".to_string())
}

fn evaluate_with_parentheses(expr: &str) -> Result<f64, String> {
    let mut result = expr.to_string();

    while result.contains('(') {
        let start = result.rfind('(').ok_or("Mismatched parentheses")?;
        let end = result[start..].find(')').ok_or("Mismatched parentheses")? + start;

        let inner = &result[start + 1..end];
        let inner_result = evaluate_expression(inner)?;

        result = format!("{}{}{}", &result[..start], inner_result, &result[end + 1..]);
    }

    evaluate_expression(&result)
}

fn evaluate_mult_div(expr: &str) -> Result<f64, String> {
    let mut result = expr.to_string();

    while result.contains('*') || result.contains('/') {
        let mult_pos = result.find('*');
        let div_pos = result.find('/');

        let pos = match (mult_pos, div_pos) {
            (Some(m), Some(d)) => Some(m.min(d)),
            (Some(m), None) => Some(m),
            (None, Some(d)) => Some(d),
            (None, None) => None,
        };

        if let Some(pos) = pos {
            let left = extract_number_left(&result, pos)?;
            let right = extract_number_right(&result, pos)?;
            let op = result.chars().nth(pos).unwrap();

            let calc_result = match op {
                '*' => left * right,
                '/' => {
                    if right == 0.0 {
                        return Err("Division by zero".to_string());
                    }
                    left / right
                }
                _ => return Err("Invalid operator".to_string()),
            };

            let start = pos - left.to_string().len();
            let end = pos + right.to_string().len() + 1;
            result = format!("{}{}{}", &result[..start], calc_result, &result[end..]);
        }
    }

    evaluate_add_sub(&result)
}

fn evaluate_add_sub(expr: &str) -> Result<f64, String> {
    let mut result = expr.to_string();

    // Handle negative numbers at the start
    if result.starts_with('-') {
        result = format!("0{}", result);
    }

    while result.contains('+') || (result.contains('-') && result.len() > 1) {
        let add_pos = result.find('+');
        let sub_pos = result[1..].find('-').map(|p| p + 1);

        let pos = match (add_pos, sub_pos) {
            (Some(a), Some(s)) => Some(a.min(s)),
            (Some(a), None) => Some(a),
            (None, Some(s)) => Some(s),
            (None, None) => None,
        };

        if let Some(pos) = pos {
            let left = extract_number_left(&result, pos)?;
            let right = extract_number_right(&result, pos)?;
            let op = result.chars().nth(pos).unwrap();

            let calc_result = match op {
                '+' => left + right,
                '-' => left - right,
                _ => return Err("Invalid operator".to_string()),
            };

            let start = pos - left.to_string().len();
            let end = pos + right.to_string().len() + 1;
            result = format!("{}{}{}", &result[..start], calc_result, &result[end..]);
        }
    }

    result
        .parse::<f64>()
        .map_err(|_| "Invalid expression".to_string())
}

fn extract_number_left(expr: &str, pos: usize) -> Result<f64, String> {
    let mut start = pos;
    while start > 0
        && (expr.chars().nth(start - 1).unwrap().is_ascii_digit()
            || expr.chars().nth(start - 1).unwrap() == '.')
    {
        start -= 1;
    }

    expr[start..pos]
        .parse::<f64>()
        .map_err(|_| "Invalid number".to_string())
}

fn extract_number_right(expr: &str, pos: usize) -> Result<f64, String> {
    let mut end = pos + 1;
    while end < expr.len()
        && (expr.chars().nth(end).unwrap().is_ascii_digit()
            || expr.chars().nth(end).unwrap() == '.')
    {
        end += 1;
    }

    expr[pos + 1..end]
        .parse::<f64>()
        .map_err(|_| "Invalid number".to_string())
}
