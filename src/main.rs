// Temporarily enable console for debugging
// #![windows_subsystem = "windows"]
// main.rs - Native Windows hotkey implementation
mod css_manager;
mod plugins;
mod settings;
mod settings_ui;
mod themes;
mod windows_hotkey;

use gdk;
use glib::Propagation;
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label, ListBox,
    Orientation, ScrolledWindow, WindowPosition,
};
use std::cell::RefCell;
use std::fs;
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use css_manager::CssManager;
use once_cell::sync::Lazy;
use plugins::PluginManager;
use settings::Settings;
use settings_ui::open_settings_window;
use themes::ThemeManager;
use windows_hotkey::WindowsHotkeyManager;

// Force console output on Windows
#[cfg(target_os = "windows")]
use std::io::Write;

static HOTKEY_MANAGER: Lazy<WindowsHotkeyManager> = Lazy::new(|| {
    if std::env::var("RUST_LOG").is_ok() {
        println!("[INFO] Initializing Native Windows Hotkey Manager...");
    }
    WindowsHotkeyManager::new()
});

#[derive(Clone, Debug)]
struct AppInfo {
    name: String,
    path: String,
}

struct AppCache {
    apps: Vec<AppInfo>,
    last_updated: SystemTime,
}

impl AppCache {
    fn new() -> Self {
        Self {
            apps: get_installed_apps(),
            last_updated: SystemTime::now(),
        }
    }

    fn should_refresh(&self) -> bool {
        SystemTime::now()
            .duration_since(self.last_updated)
            .unwrap_or(Duration::from_secs(0))
            > Duration::from_secs(300) // 5 dakikada bir yenile
    }

    fn refresh(&mut self) {
        if self.should_refresh() {
            if std::env::var("RUST_LOG").is_ok() {
                println!("[INFO] Refreshing app cache...");
            }
            self.apps = get_installed_apps();
            self.last_updated = SystemTime::now();
        }
    }

    fn get_apps(&mut self) -> &Vec<AppInfo> {
        self.refresh();
        &self.apps
    }
}

fn main() {
    // Load settings first to check debug terminal setting
    let settings = Settings::load();
    let debug_mode = settings.debug_terminal;

    // Set RUST_LOG environment variable if debug mode is enabled
    if debug_mode {
        std::env::set_var("RUST_LOG", "1");
    }

    // Initialize hotkey manager BEFORE any console operations
    if debug_mode {
        eprintln!("[INFO] Initializing Native Windows Hotkey Manager...");
    }
    let _ = &*HOTKEY_MANAGER;
    std::thread::sleep(std::time::Duration::from_millis(100));
    if debug_mode {
        eprintln!("[INFO] Hotkey manager initialized");
        std::io::stdout().flush().ok();
    }

    // Force console output on Windows only if debug terminal is enabled
    #[cfg(target_os = "windows")]
    if !debug_mode {
        // Hide console window if debug terminal is disabled
        unsafe {
            use winapi::um::wincon::FreeConsole;
            FreeConsole();
        }
    }

    // Force stdout flush on Windows
    #[cfg(target_os = "windows")]
    if debug_mode {
        let _ = std::io::stdout().flush();
    }

    // Initialize GTK
    if gtk::init().is_err() {
        if debug_mode {
            eprintln!("[ERROR] Failed to initialize GTK");
        }
        return;
    }

    if debug_mode {
        eprintln!("===================================================");
        eprintln!("rusearch - Fast Application Launcher");
        eprintln!("===================================================");
        eprintln!("[INFO] Starting rusearch...");
    }

    let app = Application::new(Some("com.rusearch.main"), Default::default());

    app.connect_activate(move |app| {
        if debug_mode {
            eprintln!("[DEBUG] Application activated!");
            std::io::stdout().flush().ok();
        }

        // Load settings
        let settings = Settings::load();
        if debug_mode {
            eprintln!("[DEBUG] Loaded settings - hotkey: {}", settings.hotkey);
            std::io::stdout().flush().ok();
        }

        let plugin_manager = Rc::new(RefCell::new(PluginManager::new(&settings.plugins_dir)));

        let window = ApplicationWindow::new(app);
        let width = 800;
        let height = 400;

        window.set_title("rusearch");
        window.set_default_size(width, height);
        window.set_decorated(false);
        window.set_position(WindowPosition::Center);
        window.set_skip_taskbar_hint(true); // Hide from taskbar
        window.set_skip_pager_hint(true); // Hide from pager

        // Hide on focus lost (if enabled in settings)
        // Use a flag to track if settings window is open
        let settings_window_open = Rc::new(RefCell::new(false));

        let settings_open_flag = settings_window_open.clone();
        window.connect_focus_out_event(move |_win, _event| {
            if debug_mode {
                println!("[FOCUS] Window lost focus!");
            }

            // Don't hide if settings window is open
            if *settings_open_flag.borrow() {
                if debug_mode {
                    println!("[FOCUS] Settings window is open, keeping main window visible");
                }
                return Propagation::Proceed;
            }

            // Reload settings to get latest hide_on_focus_lost value
            let current_settings = Settings::load();

            // Don't hide if debug terminal is enabled (for debugging purposes)
            if current_settings.debug_terminal {
                if debug_mode {
                    println!(
                        "[FOCUS] Debug terminal is enabled, keeping window visible for debugging"
                    );
                }
                return Propagation::Proceed;
            }

            if current_settings.hide_on_focus_lost {
                if debug_mode {
                    println!("[FOCUS] Hiding window due to focus lost...");
                }
                _win.hide();
            } else {
                if debug_mode {
                    println!("[FOCUS] Hide on focus lost is disabled, keeping window visible");
                }
            }
            Propagation::Proceed
        });

        // Apply CSS
        let css_manager = CssManager::new();
        let themes_dir = settings.get_themes_dir();
        let theme_manager = ThemeManager::new(&themes_dir);
        if let Some(theme) = theme_manager.get_theme(&settings.theme) {
            css_manager.load_css(&theme.css);
        }

        // Main vertical box
        let vbox = GtkBox::new(Orientation::Vertical, 10);
        vbox.set_margin_top(10);
        vbox.set_margin_bottom(10);
        vbox.set_margin_start(10);
        vbox.set_margin_end(10);
        vbox.set_halign(Align::Fill);
        vbox.set_valign(Align::Fill);

        // Top bar with settings button
        let top_bar = GtkBox::new(Orientation::Horizontal, 5);

        let settings_btn = Button::with_label("⚙️");
        settings_btn.set_widget_name("settings-btn");
        let settings_clone = settings.clone();
        let main_win_clone = window.clone();
        let css_manager_clone = css_manager.clone();
        let plugin_manager_clone = plugin_manager.clone();
        let settings_open_flag_btn = settings_window_open.clone();
        settings_btn.connect_clicked(move |_| {
            // Set flag to indicate settings window is opening
            *settings_open_flag_btn.borrow_mut() = true;
            if debug_mode {
                println!("[SETTINGS] Opening settings window, flag set to true");
            }

            open_settings_window(
                &settings_clone,
                &main_win_clone,
                &css_manager_clone,
                &plugin_manager_clone,
                settings_open_flag_btn.clone(),
            );
        });

        top_bar.pack_end(&settings_btn, false, false, 0);

        // Entry (text input)
        let entry = Entry::new();
        entry.set_placeholder_text(Some("🔍 Search apps or web..."));
        entry.set_has_frame(false);

        // ScrolledWindow for results
        let scrolled = ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .vexpand(true)
            .build();

        // ListBox for results
        let listbox = ListBox::new();
        listbox.set_selection_mode(gtk::SelectionMode::Single);
        scrolled.add(&listbox);

        // App cache with auto-refresh
        let app_cache = Rc::new(RefCell::new(AppCache::new()));
        let apps = Rc::new(app_cache.borrow().apps.clone());

        // Populate initial list
        for app in apps.iter() {
            let label = Label::new(Some(&format!("📦 {}", app.name)));
            label.set_halign(Align::Start);
            listbox.add(&label);
        }

        // Entry text changed - search with smart matching
        let listbox_clone = listbox.clone();
        let apps_filter = apps.clone();
        let plugin_manager_clone = plugin_manager.clone();
        let app_cache_clone = app_cache.clone();

        entry.connect_changed(move |e| {
            let search_text = e.text().to_string();

            // Clear listbox
            for child in listbox_clone.children() {
                listbox_clone.remove(&child);
            }

            if search_text.is_empty() {
                // Refresh cache and show all apps
                let mut cache = app_cache_clone.borrow_mut();
                let current_apps = cache.get_apps().clone();
                drop(cache); // Release borrow before using

                for app in &current_apps {
                    let label = Label::new(Some(&format!("📦 {}", app.name)));
                    label.set_halign(Align::Start);
                    listbox_clone.add(&label);
                }
            } else {
                let mut results: Vec<(String, String)> = Vec::new();

                // Simple substring search (case-insensitive)
                let search_lower = search_text.to_lowercase();
                for app in apps_filter.iter() {
                    if app.name.to_lowercase().contains(&search_lower) {
                        results.push((format!("📦 {}", app.name), app.path.clone()));
                    }
                }

                // Search with plugins
                if let Ok(mut pm) = plugin_manager_clone.try_borrow_mut() {
                    if let Ok(plugin_results) = pm.search(&search_text) {
                        for result in plugin_results {
                            // Special handling for calculator results
                            if result.action.starts_with("result:") {
                                let calc_result = &result.action[7..]; // Remove "result:" prefix
                                results.push((
                                    format!("{} = {}", result.title, calc_result),
                                    format!("copy:{}", calc_result),
                                ));
                            } else if result.action.starts_with("error:") {
                                let error_msg = &result.action[6..]; // Remove "error:" prefix
                                results.push((
                                    format!("{} ❌ {}", result.title, error_msg),
                                    "noop".to_string(),
                                ));
                            } else {
                                results.push((
                                    format!("{} {}", result.icon, result.title),
                                    result.action,
                                ));
                            }
                        }
                    }
                }

                if results.is_empty() {
                    // No results - show web search option
                    let label = Label::new(Some(&format!("🌐 Search '{}' on Google", search_text)));
                    label.set_halign(Align::Start);
                    listbox_clone.add(&label);
                } else {
                    // Show results
                    for (display, _) in results {
                        let label = Label::new(Some(&display));
                        label.set_halign(Align::Start);
                        listbox_clone.add(&label);
                    }
                }
            }

            listbox_clone.show_all();
        });

        // Handle row activation
        let window_weak = window.downgrade();
        let entry_clone = entry.clone();
        let apps_enter = apps.clone();
        let plugin_manager_enter = plugin_manager.clone();
        let entry_clear = entry.clone();

        listbox.connect_row_activated(move |_, row| {
            let index = row.index() as usize;
            let search_text = entry_clone.text().to_string();

            if search_text.is_empty() {
                // Launch app from full list
                if index < apps_enter.len() {
                    launch_app(&apps_enter[index].path);
                    if let Some(win) = window_weak.upgrade() {
                        entry_clear.set_text(""); // Clear entry
                        win.hide();
                    }
                }
            } else {
                let mut results: Vec<(String, String)> = Vec::new();

                // Collect app results
                let search_lower = search_text.to_lowercase();
                for app in apps_enter.iter() {
                    if app.name.to_lowercase().contains(&search_lower) {
                        results.push((app.name.clone(), app.path.clone()));
                    }
                }

                // Collect plugin results
                if let Ok(mut pm) = plugin_manager_enter.try_borrow_mut() {
                    if let Ok(plugin_results) = pm.search(&search_text) {
                        for result in plugin_results {
                            results.push((result.title, result.action));
                        }
                    }
                }

                if results.is_empty() {
                    // Web search
                    if debug_mode {
                        println!(
                            "[DEBUG] No results found, searching Google for: {}",
                            search_text
                        );
                    }
                    let search_url = format!(
                        "https://www.google.com/search?q={}",
                        urlencoding::encode(&search_text)
                    );
                    if debug_mode {
                        println!("[DEBUG] Opening URL: {}", search_url);
                    }
                    let _ = open_browser(&search_url);
                    if let Some(_win) = window_weak.upgrade() {
                        entry_clear.set_text("");
                        // Don't hide window for web search - let focus_out_event handle it
                    }
                } else if index < results.len() {
                    // Execute action
                    execute_action(&results[index].1);
                    if let Some(win) = window_weak.upgrade() {
                        entry_clear.set_text("");
                        win.hide();
                    }
                }
            }
        });

        // Handle Enter key
        let listbox_enter = listbox.clone();
        entry.connect_activate(move |e| {
            let text = e.text();
            if !text.is_empty() {
                if let Some(row) = listbox_enter.row_at_index(0) {
                    listbox_enter.select_row(Some(&row));
                    listbox_enter.emit_by_name::<()>("row-activated", &[&row]);
                }
            }
        });

        // Close on Escape key
        let entry_esc = entry.clone();
        window.connect_key_press_event(move |win, event| {
            if event.keyval() == gdk::keys::constants::Escape {
                entry_esc.set_text(""); // Clear on escape
                win.hide();
            }
            Propagation::Proceed
        });

        // Hide window on close request (don't destroy, just hide)
        let entry_close = entry.clone();
        window.connect_delete_event(move |win, _| {
            entry_close.set_text(""); // Clear on close
            win.hide();
            Propagation::Stop // Prevent window destruction
        });

        // Add widgets to vbox
        vbox.pack_start(&top_bar, false, false, 0);
        vbox.pack_start(&entry, false, false, 0);
        vbox.pack_start(&scrolled, true, true, 0);

        window.add(&vbox);

        // Show window initially to build it, then hide it
        window.show_all();
        window.present();

        // Start hidden after a brief moment
        glib::timeout_add_local(Duration::from_millis(50), {
            let window = window.clone();
            move || {
                window.hide();
                glib::ControlFlow::Break
            }
        });

        // Native Windows hotkey setup
        if debug_mode {
            eprintln!("[INFO] Setting up hotkey polling...");
        }
        std::io::stdout().flush().ok();

        let window_weak = window.downgrade();
        let entry_hotkey = entry.clone();

        // Poll for hotkey events - fast polling
        glib::timeout_add_local(Duration::from_millis(16), move || {
            // Check for hotkey events
            while let Ok(_) = HOTKEY_MANAGER.try_recv() {
                if debug_mode {
                    eprintln!("[HOTKEY] *** HOTKEY EVENT DETECTED ***");
                    std::io::stdout().flush().ok();
                }

                if let Some(window) = window_weak.upgrade() {
                    let was_visible = window.is_visible();

                    if was_visible {
                        if debug_mode {
                            eprintln!("[HOTKEY] Hiding window...");
                            std::io::stdout().flush().ok();
                        }
                        window.hide();
                    } else {
                        if debug_mode {
                            eprintln!("[HOTKEY] Showing window...");
                            std::io::stdout().flush().ok();
                        }
                        window.show_all();
                        window.present();

                        // Give window time to appear before grabbing focus
                        let entry_clone = entry_hotkey.clone();
                        glib::timeout_add_local(Duration::from_millis(10), move || {
                            entry_clone.grab_focus();
                            glib::ControlFlow::Break
                        });
                    }
                }
            }

            glib::ControlFlow::Continue
        });

        if debug_mode {
            eprintln!("[INFO] Window initialized and ready!");
            eprintln!("[INFO] Hotkey listener is active!");
            eprintln!("[INFO] Try pressing: Ctrl+Alt+K, Alt+Q, Ctrl+Shift+P, or Alt+Space");
            std::io::stdout().flush().ok();
        }
    });

    if debug_mode {
        eprintln!("[INFO] Running GTK application...");
    }
    app.run();
}

fn get_installed_apps() -> Vec<AppInfo> {
    let mut apps = Vec::new();

    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var("APPDATA").unwrap_or_default();
        let user_programs = format!(r"{}\Microsoft\Windows\Start Menu\Programs", appdata);

        let paths = vec![
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs",
            &user_programs,
        ];

        for base_path in paths {
            scan_directory_recursive(base_path, &mut apps);
        }
    }

    #[cfg(target_os = "linux")]
    {
        let home_dir = std::env::var("HOME").unwrap_or_default();
        let local_apps_path = format!("{}/.local/share/applications", home_dir);
        let paths = vec!["/usr/share/applications", &local_apps_path];

        for base_path in paths {
            if let Ok(entries) = fs::read_dir(base_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("desktop") {
                        if let Ok(content) = fs::read_to_string(&path) {
                            if let Some(name) = parse_desktop_name(&content) {
                                apps.push(AppInfo {
                                    name,
                                    path: path.to_string_lossy().to_string(),
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(entries) = fs::read_dir("/Applications") {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("app") {
                    let name = entry.file_name().to_string_lossy().replace(".app", "");
                    apps.push(AppInfo {
                        name,
                        path: path.to_string_lossy().to_string(),
                    });
                }
            }
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    if std::env::var("RUST_LOG").is_ok() {
        println!("[INFO] Found {} applications", apps.len());
    }
    apps
}

#[cfg(target_os = "windows")]
fn scan_directory_recursive(path: &str, apps: &mut Vec<AppInfo>) {
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_dir() {
                // Recursively scan subdirectories
                if let Some(path_str) = entry_path.to_str() {
                    scan_directory_recursive(path_str, apps);
                }
            } else if entry_path.extension().and_then(|s| s.to_str()) == Some("lnk") {
                let name = entry.file_name().to_string_lossy().replace(".lnk", "");
                apps.push(AppInfo {
                    name,
                    path: entry_path.to_string_lossy().to_string(),
                });
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn parse_desktop_name(content: &str) -> Option<String> {
    for line in content.lines() {
        if line.starts_with("Name=") {
            return Some(line.replace("Name=", "").trim().to_string());
        }
    }
    None
}

fn launch_app(path: &str) {
    if std::env::var("RUST_LOG").is_ok() {
        println!("[LAUNCH] Opening: {}", path);
    }

    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(&["/C", "start", "", path]).spawn();
    }

    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(path).spawn();
    }

    #[cfg(target_os = "linux")]
    {
        let path_str = std::path::Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        let _ = Command::new("gtk-launch")
            .arg(path_str)
            .spawn()
            .or_else(|_| Command::new("xdg-open").arg(path).spawn());
    }
}

fn execute_action(action: &str) {
    if action.starts_with("http://") || action.starts_with("https://") {
        let _ = open_browser(action);
    } else if action.starts_with("cmd:") {
        let cmd = action.replace("cmd:", "");

        #[cfg(target_os = "windows")]
        {
            let _ = Command::new("cmd").args(&["/C", &cmd]).spawn();
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = Command::new("sh").arg("-c").arg(&cmd).spawn();
        }
    } else if action.starts_with("copy:") {
        let text = action.replace("copy:", "");

        #[cfg(target_os = "windows")]
        {
            // Copy to clipboard using PowerShell
            let _ = Command::new("powershell")
                .args(&["-Command", &format!("Set-Clipboard -Value '{}'", text)])
                .spawn();
        }

        #[cfg(not(target_os = "windows"))]
        {
            // Copy to clipboard using xclip or xsel
            let _ = Command::new("xclip")
                .args(&["-selection", "clipboard"])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .or_else(|_| {
                    Command::new("xsel")
                        .args(&["--clipboard", "--input"])
                        .stdin(std::process::Stdio::piped())
                        .spawn()
                });
        }

        if std::env::var("RUST_LOG").is_ok() {
            println!("[INFO] Copied to clipboard: {}", text);
        }
    } else if action == "noop" {
        // Do nothing for error cases
        if std::env::var("RUST_LOG").is_ok() {
            println!("[INFO] No action taken");
        }
    } else {
        launch_app(action);
    }
}

fn open_browser(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    {
        if std::env::var("RUST_LOG").is_ok() {
            println!("[DEBUG] Attempting to open browser with URL: {}", url);
        }
        let result = Command::new("cmd").args(&["/C", "start", "", url]).spawn();
        if std::env::var("RUST_LOG").is_ok() {
            match result {
                Ok(_) => println!("[DEBUG] Browser command executed successfully"),
                Err(e) => println!("[DEBUG] Browser command failed: {}", e),
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(url).spawn()?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(url).spawn()?;
    }

    Ok(())
}
