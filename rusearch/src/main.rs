#![windows_subsystem = "windows"]
// main.rs
mod css_manager;
mod plugins;
mod settings;
mod settings_ui;
mod themes;

use gdk;
use glib::Propagation;
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label,
    ListBox, Orientation, ScrolledWindow, WindowPosition,
};
use std::fs;
use std::process::Command;
use std::thread;

use crossbeam_channel::unbounded;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager, GlobalHotKeyEvent,
};
use css_manager::CssManager;
use plugins::PluginManager;
use settings::Settings;
use settings_ui::open_settings_window;
use themes::ThemeManager;

#[derive(Clone, Debug)]
struct AppInfo {
    name: String,
    path: String,
}

fn main() {
    let app = Application::new(Some("com.rusearch.main"), Default::default());
    let (s, r) = unbounded();

    // Spawn a thread to listen for hotkeys
    thread::spawn(move || {
        let manager = GlobalHotKeyManager::new().unwrap();
        let mut modifiers = Modifiers::empty();
        modifiers.insert(Modifiers::META);

        let hotkey = HotKey::new(Some(modifiers), Code::Enter);
        manager.register(hotkey).unwrap();

        let receiver = GlobalHotKeyEvent::receiver();
        loop {
            if let Ok(event) = receiver.try_recv() {
                if event.id == hotkey.id() {
                    s.send(true).unwrap();
                }
            }
        }
    });

    app.connect_activate(move |app| {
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
                win.hide();
            }
            Propagation::Proceed
        });

        // Hide window on close request
        window.connect_delete_event(|win, _| {
            win.hide();
            Propagation::Stop
        });

        // Listen for hotkey events
        let window_clone = window.clone();
        let r_clone = r.clone();
        glib::source::idle_add_local(move || {
            if let Ok(should_toggle) = r_clone.try_recv() {
                if should_toggle {
                    if window_clone.is_visible() {
                        window_clone.hide();
                    } else {
                        window_clone.show_all();
                    }
                }
            }
            glib::ControlFlow::Continue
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
        settings_btn.connect_clicked(move |_| {
            open_settings_window(&settings_clone, &main_win_clone, &css_manager_clone);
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
                        });
                    }
                }
            }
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