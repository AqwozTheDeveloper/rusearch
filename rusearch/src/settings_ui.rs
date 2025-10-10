// settings_ui.rs
use glib::Propagation;
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, ComboBoxText, Entry, Label, ListBox, Notebook, Orientation,
    ScrolledWindow, Switch, Window, WindowPosition, WindowType,
};

use crate::{apply_css, plugins::PluginManager, settings::Settings, themes::ThemeManager};

pub fn open_settings_window(settings: &Settings) {
    let settings_win = Window::new(WindowType::Toplevel);
    settings_win.set_title("Rusearch Settings");
    settings_win.set_default_size(700, 550);
    settings_win.set_position(WindowPosition::Center);
    settings_win.set_resizable(true);

    let main_vbox = GtkBox::new(Orientation::Vertical, 0);

    // Header
    let header = create_header();
    main_vbox.pack_start(&header, false, false, 0);

    // Notebook (Tabs)
    let notebook = Notebook::new();
    notebook.set_margin_top(10);
    notebook.set_margin_bottom(10);
    notebook.set_margin_start(10);
    notebook.set_margin_end(10);

    // Plugins Tab
    let plugins_section = create_plugins_section(settings);
    let plugins_label = Label::new(Some("📦 Plugins"));
    notebook.append_page(&plugins_section, Some(&plugins_label));

    // Themes Tab
    let themes_section = create_themes_section(settings);
    let themes_label = Label::new(Some("🎨 Themes"));
    notebook.append_page(&themes_section, Some(&themes_label));

    // About Tab
    let about_section = create_about_section();
    let about_label = Label::new(Some("ℹ️ About"));
    notebook.append_page(&about_section, Some(&about_label));

    main_vbox.pack_start(&notebook, true, true, 0);

    settings_win.add(&main_vbox);
    settings_win.show_all();
}

fn create_header() -> GtkBox {
    let header = GtkBox::new(Orientation::Horizontal, 10);
    header.set_margin_top(15);
    header.set_margin_bottom(15);
    header.set_margin_start(20);
    header.set_margin_end(20);

    let title = Label::new(None);
    title.set_markup("<span size='xx-large' weight='bold'>⚙️ Settings</span>");
    title.set_halign(Align::Start);
    header.pack_start(&title, true, true, 0);

    header
}

fn create_plugins_section(settings: &Settings) -> GtkBox {
    let section = GtkBox::new(Orientation::Vertical, 15);
    section.set_margin_top(20);
    section.set_margin_bottom(20);
    section.set_margin_start(20);
    section.set_margin_end(20);

    // Section Title
    let title = Label::new(None);
    title.set_markup("<span size='large' weight='bold'>Plugin Management</span>");
    title.set_halign(Align::Start);
    section.pack_start(&title, false, false, 0);

    let desc = Label::new(Some(
        "Enable/disable plugins or install new ones from GitHub",
    ));
    desc.set_halign(Align::Start);
    desc.set_opacity(0.7);
    section.pack_start(&desc, false, false, 0);

    // Plugin List
    let scroll = ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .min_content_height(250)
        .build();

    let plugin_list = ListBox::new();
    plugin_list.set_selection_mode(gtk::SelectionMode::None);

    let plugin_manager = PluginManager::new(&settings.plugins_dir);
    let plugins = plugin_manager.list_plugins();

    if plugins.is_empty() {
        let empty_label = Label::new(Some("No plugins found. Install some from GitHub!"));
        empty_label.set_margin_top(40);
        empty_label.set_margin_bottom(40);
        empty_label.set_opacity(0.5);
        plugin_list.add(&empty_label);
    } else {
        for plugin in plugins {
            let row = create_plugin_row(&plugin, settings);
            plugin_list.add(&row);
        }
    }

    scroll.add(&plugin_list);
    section.pack_start(&scroll, true, true, 0);

    // Add Plugin Section
    let add_section = GtkBox::new(Orientation::Vertical, 10);

    let add_label = Label::new(None);
    add_label.set_markup("<span weight='bold'>Install Plugin from GitHub</span>");
    add_label.set_halign(Align::Start);
    add_section.pack_start(&add_label, false, false, 0);

    let add_box = GtkBox::new(Orientation::Horizontal, 10);

    let github_entry = Entry::new();
    github_entry.set_placeholder_text(Some("username/repository"));
    github_entry.set_tooltip_text(Some(
        "Enter GitHub repository (e.g., user/rusearch-plugin-calc)",
    ));
    add_box.pack_start(&github_entry, true, true, 0);

    let install_btn = Button::with_label("➕ Install");
    let github_clone = github_entry.clone();
    let settings_clone = settings.clone();
    install_btn.connect_clicked(move |btn| {
        let url = github_clone.text().to_string();
        if !url.is_empty() {
            btn.set_label("Installing...");
            btn.set_sensitive(false);

            let mut pm = PluginManager::new(&settings_clone.plugins_dir);
            match pm.install_from_github(&url) {
                Ok(_) => {
                    btn.set_label("✅ Installed!");
                    github_clone.set_text("");
                }
                Err(e) => {
                    btn.set_label("❌ Failed");
                    eprintln!("[ERROR] {}", e);
                }
            }

            // Reset button after 2 seconds
            glib::timeout_add_seconds_local(2, {
                let btn = btn.clone();
                move || {
                    btn.set_label("➕ Install");
                    btn.set_sensitive(true);
                    glib::ControlFlow::Break
                }
            });
        }
    });
    add_box.pack_start(&install_btn, false, false, 0);

    add_section.pack_start(&add_box, false, false, 0);
    section.pack_start(&add_section, false, false, 0);

    section
}

fn create_plugin_row(plugin: &crate::plugins::PluginManifest, settings: &Settings) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 15);
    row.set_margin_top(10);
    row.set_margin_bottom(10);
    row.set_margin_start(15);
    row.set_margin_end(15);

    let info_box = GtkBox::new(Orientation::Vertical, 5);

    let name_label = Label::new(None);
    name_label.set_markup(&format!(
        "<span weight='bold' size='large'>{}</span>",
        plugin.name
    ));
    name_label.set_halign(Align::Start);
    info_box.pack_start(&name_label, false, false, 0);

    let desc_label = Label::new(Some(&plugin.description));
    desc_label.set_halign(Align::Start);
    desc_label.set_opacity(0.7);
    desc_label.set_line_wrap(true);
    desc_label.set_max_width_chars(50);
    info_box.pack_start(&desc_label, false, false, 0);

    let meta_label = Label::new(Some(&format!("v{} • by {}", plugin.version, plugin.author)));
    meta_label.set_halign(Align::Start);
    meta_label.set_opacity(0.5);
    info_box.pack_start(&meta_label, false, false, 0);

    row.pack_start(&info_box, true, true, 0);

    let toggle = Switch::new();
    toggle.set_active(plugin.enabled);
    toggle.set_valign(Align::Center);

    let plugin_id = plugin.id.clone();
    let settings_clone = settings.clone();
    toggle.connect_state_set(move |_, state| {
        let mut s = settings_clone.clone();
        s.toggle_plugin(&plugin_id, state);
        s.save();
        println!(
            "[INFO] Plugin '{}' {}",
            plugin_id,
            if state { "enabled" } else { "disabled" }
        );
        Propagation::Proceed
    });

    row.pack_end(&toggle, false, false, 0);

    row
}

fn create_themes_section(settings: &Settings) -> GtkBox {
    let section = GtkBox::new(Orientation::Vertical, 15);
    section.set_margin_top(20);
    section.set_margin_bottom(20);
    section.set_margin_start(20);
    section.set_margin_end(20);

    // Section Title
    let title = Label::new(None);
    title.set_markup("<span size='large' weight='bold'>Theme Management</span>");
    title.set_halign(Align::Start);
    section.pack_start(&title, false, false, 0);

    let desc = Label::new(Some("Customize the look of Rusearch"));
    desc.set_halign(Align::Start);
    desc.set_opacity(0.7);
    section.pack_start(&desc, false, false, 0);

    // Current Theme
    let current_box = GtkBox::new(Orientation::Horizontal, 10);
    current_box.set_margin_top(15);

    let current_label = Label::new(Some("Current Theme:"));
    current_label.set_halign(Align::Start);
    current_box.pack_start(&current_label, false, false, 0);

    let theme_combo = ComboBoxText::new();
    let theme_manager = ThemeManager::new(&settings.get_themes_dir());

    for theme in theme_manager.list_themes() {
        theme_combo.append(Some(&theme.id), &theme.name);
    }

    theme_combo.set_active_id(Some(&settings.theme));

    let settings_clone = settings.clone();
    let theme_manager_clone = theme_manager.clone();
    theme_combo.connect_changed(move |combo| {
        if let Some(theme_id) = combo.active_id() {
            let mut s = settings_clone.clone();
            s.set_theme(&theme_id);
            s.save();

            if let Some(theme) = theme_manager_clone.get_theme(&theme_id) {
                apply_css(&theme.css);
                println!("[INFO] Theme changed to: {}", theme_id);
            }
        }
    });

    current_box.pack_start(&theme_combo, true, true, 0);
    section.pack_start(&current_box, false, false, 0);

    // Install Theme Section
    let install_box = GtkBox::new(Orientation::Vertical, 10);
    install_box.set_margin_top(20);

    let install_label = Label::new(None);
    install_label.set_markup("<span weight='bold'>Install Theme from URL</span>");
    install_label.set_halign(Align::Start);
    install_box.pack_start(&install_label, false, false, 0);

    let url_box = GtkBox::new(Orientation::Horizontal, 10);

    let theme_entry = Entry::new();
    theme_entry.set_placeholder_text(Some("https://example.com/theme.json"));
    theme_entry.set_tooltip_text(Some("Enter direct URL to theme.json file"));
    url_box.pack_start(&theme_entry, true, true, 0);

    let install_theme_btn = Button::with_label("⬇️ Download");
    let theme_entry_clone = theme_entry.clone();
    let settings_clone2 = settings.clone();
    install_theme_btn.connect_clicked(move |btn| {
        let url = theme_entry_clone.text().to_string();
        if !url.is_empty() {
            btn.set_label("Downloading...");
            btn.set_sensitive(false);

            let mut tm = ThemeManager::new(&settings_clone2.get_themes_dir());
            match tm.install_from_url(&url) {
                Ok(_) => {
                    btn.set_label("✅ Downloaded!");
                    theme_entry_clone.set_text("");
                }
                Err(e) => {
                    btn.set_label("❌ Failed");
                    eprintln!("[ERROR] {}", e);
                }
            }

            glib::timeout_add_seconds_local(2, {
                let btn = btn.clone();
                move || {
                    btn.set_label("⬇️ Download");
                    btn.set_sensitive(true);
                    glib::ControlFlow::Break
                }
            });
        }
    });
    url_box.pack_start(&install_theme_btn, false, false, 0);

    install_box.pack_start(&url_box, false, false, 0);
    section.pack_start(&install_box, false, false, 0);

    section
}

fn create_about_section() -> GtkBox {
    let section = GtkBox::new(Orientation::Vertical, 20);
    section.set_margin_top(20);
    section.set_margin_bottom(20);
    section.set_margin_start(20);
    section.set_margin_end(20);
    section.set_halign(Align::Center);
    section.set_valign(Align::Center);

    // App Icon/Title
    let title = Label::new(None);
    title.set_markup("<span size='xx-large' weight='bold'>🔍 Rusearch</span>");
    section.pack_start(&title, false, false, 0);

    // Version
    let version = Label::new(None);
    version.set_markup("<span size='large'>Version 1.0.0</span>");
    version.set_opacity(0.7);
    section.pack_start(&version, false, false, 0);

    // Description
    let desc = Label::new(Some(
        "A powerful desktop search application built with Rust and GTK",
    ));
    desc.set_line_wrap(true);
    desc.set_max_width_chars(50);
    desc.set_justify(gtk::Justification::Center);
    desc.set_opacity(0.6);
    desc.set_margin_top(10);
    section.pack_start(&desc, false, false, 0);

    // Credits
    let credits = Label::new(None);
    credits.set_markup("<span size='small'>Made with ❤️ using Rust</span>");
    credits.set_opacity(0.5);
    credits.set_margin_top(20);
    section.pack_start(&credits, false, false, 0);

    section
}
