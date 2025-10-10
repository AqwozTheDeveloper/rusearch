// main.rs
mod plugins;
mod settings;
mod settings_ui;
mod themes;

use gdk;
use glib::Propagation;
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Entry, Label,
    ListBox, Orientation, STYLE_PROVIDER_PRIORITY_APPLICATION, ScrolledWindow, WindowPosition,
};
use std::fs;
use std::process::Command;

use plugins::PluginManager;
use settings::Settings;
use settings_ui::open_settings_window;

#[derive(Clone, Debug)]
struct AppInfo {
    name: String,
    path: String,
    icon: Option<String>,
}

fn main() {
    let app = Application::new(Some("com.rusearch.main"), Default::default());

    app.connect_activate(|app| {
        // Load settings
        let settings = Settings::load();
        let plugin_manager = PluginManager::new(&settings.plugins_dir);

        let window = ApplicationWindow::new(app);
        let width = 800;
        let height = 400;

        window.set_title("rusearch");
        window.set_default_size(width, height);
        window.set_decorated(false);
        window.set_position(WindowPosition::Center);

        // Close on Escape key
        window.connect_key_press_event(|win, event| {
            if event.keyval() == gdk::keys::constants::Escape {
                win.close();
            }
            Propagation::Proceed
        });

        // Apply CSS
        apply_theme(&window);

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

        let settings_btn = Button::with_label("⚙️ Settings");
        let settings_clone = settings.clone();
        settings_btn.connect_clicked(move |_| {
            open_settings_window(&settings_clone);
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

        // Get all apps
        let apps = get_installed_apps();
        let apps_clone = apps.clone();

        // Populate initial list
        for app in &apps {
            let label = Label::new(Some(&format!("📦 {}", app.name)));
            label.set_halign(Align::Start);
            listbox.add(&label);
        }

        // Entry text changed - search with plugins
        let listbox_clone = listbox.clone();
        let apps_filter = apps_clone.clone();
        let plugin_manager_clone = plugin_manager.clone();

        entry.connect_changed(move |e| {
            let search_text = e.text().to_string();

            // Clear listbox
            for child in listbox_clone.children() {
                listbox_clone.remove(&child);
            }

            if search_text.is_empty() {
                // Show all apps
                for app in &apps_filter {
                    let label = Label::new(Some(&format!("📦 {}", app.name)));
                    label.set_halign(Align::Start);
                    listbox_clone.add(&label);
                }
            } else {
                let mut results = Vec::new();

                // Search apps
                let filtered: Vec<_> = apps_filter
                    .iter()
                    .filter(|app| {
                        app.name
                            .to_lowercase()
                            .contains(&search_text.to_lowercase())
                    })
                    .collect();

                for app in filtered {
                    results.push((format!("📦 {}", app.name), app.path.clone()));
                }

                // Search with plugins (clone to avoid borrow issues)
                let mut pm = plugin_manager_clone.clone();
                if let Ok(plugin_results) = pm.search(&search_text) {
                    for result in plugin_results {
                        results.push((format!("{} {}", result.icon, result.title), result.action));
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
        let window_clone2 = window.clone();
        let entry_clone = entry.clone();
        let apps_enter = apps_clone.clone();
        let plugin_manager_enter = plugin_manager.clone();

        listbox.connect_row_activated(move |_, row| {
            let index = row.index() as usize;
            let search_text = entry_clone.text().to_string();

            if search_text.is_empty() {
                // Launch app from full list
                if index < apps_enter.len() {
                    launch_app(&apps_enter[index].path);
                    window_clone2.close();
                }
            } else {
                let mut results = Vec::new();

                // Collect app results
                let filtered: Vec<_> = apps_enter
                    .iter()
                    .filter(|app| {
                        app.name
                            .to_lowercase()
                            .contains(&search_text.to_lowercase())
                    })
                    .collect();

                for app in filtered {
                    results.push(app.path.clone());
                }

                // Collect plugin results (clone to avoid borrow issues)
                let mut pm = plugin_manager_enter.clone();
                if let Ok(plugin_results) = pm.search(&search_text) {
                    for result in plugin_results {
                        results.push(result.action);
                    }
                }

                if results.is_empty() {
                    // Web search
                    let search_url = format!(
                        "https://www.google.com/search?q={}",
                        urlencoding::encode(&search_text)
                    );
                    let _ = open_browser(&search_url);
                    window_clone2.close();
                } else if index < results.len() {
                    // Execute action
                    execute_action(&results[index]);
                    window_clone2.close();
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

        // Focus the entry
        entry.grab_focus();

        // Add widgets to vbox
        vbox.pack_start(&top_bar, false, false, 0);
        vbox.pack_start(&entry, false, false, 0);
        vbox.pack_start(&scrolled, true, true, 0);

        window.add(&vbox);
        window.show_all();
    });

    println!("[INFO] Starting rusearch...");
    app.run();
}

fn apply_theme(_window: &ApplicationWindow) {
    let provider = CssProvider::new();
    provider
        .load_from_data(
            b"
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
        ",
        )
        .expect("Failed to load CSS");

    if let Some(screen) = gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn get_installed_apps() -> Vec<AppInfo> {
    let mut apps = Vec::new();

    #[cfg(target_os = "windows")]
    {
        let paths = vec![r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs"];

        for base_path in paths {
            if let Ok(entries) = fs::read_dir(base_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("lnk") {
                        let name = entry.file_name().to_string_lossy().replace(".lnk", "");
                        apps.push(AppInfo {
                            name,
                            path: path.to_string_lossy().to_string(),
                            icon: None,
                        });
                    }
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let paths = vec![
            "/usr/share/applications",
            &format!(
                "{}/.local/share/applications",
                std::env::var("HOME").unwrap_or_default()
            ),
        ];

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
                                    icon: None,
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
                        icon: None,
                    });
                }
            }
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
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
    println!("[LAUNCH] Opening: {}", path);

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
        let _ = Command::new("sh").arg("-c").arg(&cmd).spawn();
    } else {
        launch_app(action);
    }
}

fn open_browser(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd").args(&["/C", "start", url]).spawn()?;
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
