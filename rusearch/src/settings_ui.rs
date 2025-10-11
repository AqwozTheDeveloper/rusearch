// settings_ui.rs
use glib::Propagation;
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, ComboBoxText, Entry, EventBox, Label, ListBox, Notebook,
    Orientation, ScrolledWindow, Switch, Window, WindowPosition, WindowType,
};

use crate::{
    css_manager::CssManager, plugins::PluginManager, settings::Settings, themes::ThemeManager,
};

use gtk::ApplicationWindow;
use std::cell::RefCell;
use std::rc::Rc;

// Hotkey capture widget
#[derive(Clone)]
struct HotkeyCapture {
    entry: Entry,
    event_box: EventBox,
    is_capturing: Rc<RefCell<bool>>,
    captured_keys: Rc<RefCell<Vec<String>>>,
}

impl HotkeyCapture {
    fn new() -> Self {
        let entry = Entry::new();
        entry.set_placeholder_text(Some("Click and press keys to register..."));
        entry.set_editable(false);

        let event_box = EventBox::new();
        event_box.add(&entry);

        Self {
            entry,
            event_box,
            is_capturing: Rc::new(RefCell::new(false)),
            captured_keys: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn start_capture(&self) {
        *self.is_capturing.borrow_mut() = true;
        self.captured_keys.borrow_mut().clear();
        self.entry.set_text("Press keys now...");
        self.entry.grab_focus();
    }

    fn stop_capture(&self) -> String {
        *self.is_capturing.borrow_mut() = false;
        let result = self.captured_keys.borrow().join("+");
        self.entry.set_text(&result);
        result
    }

    #[allow(dead_code)]
    fn add_key(&self, key: String) {
        if *self.is_capturing.borrow() && !self.captured_keys.borrow().contains(&key) {
            self.captured_keys.borrow_mut().push(key);
            let current = self.captured_keys.borrow().join("+");
            self.entry.set_text(&current);
        }
    }

    fn get_widget(&self) -> &EventBox {
        &self.event_box
    }

    fn setup_key_events(&self) {
        let is_capturing = self.is_capturing.clone();
        let captured_keys = self.captured_keys.clone();
        let entry = self.entry.clone();

        self.event_box.connect_key_press_event(move |_, event| {
            if *is_capturing.borrow() {
                let key_name = match event.keyval() {
                    key if key == gtk::gdk::keys::constants::Shift_L
                        || key == gtk::gdk::keys::constants::Shift_R =>
                    {
                        "Shift"
                    }
                    key if key == gtk::gdk::keys::constants::Control_L
                        || key == gtk::gdk::keys::constants::Control_R =>
                    {
                        "Ctrl"
                    }
                    key if key == gtk::gdk::keys::constants::Alt_L
                        || key == gtk::gdk::keys::constants::Alt_R =>
                    {
                        "Alt"
                    }
                    key if key == gtk::gdk::keys::constants::Super_L
                        || key == gtk::gdk::keys::constants::Super_R =>
                    {
                        "Win"
                    }
                    key if key == gtk::gdk::keys::constants::space => "Space",
                    key if key == gtk::gdk::keys::constants::Return => "Enter",
                    key if key == gtk::gdk::keys::constants::BackSpace => "BackSpace",
                    key if key == gtk::gdk::keys::constants::a => "A",
                    key if key == gtk::gdk::keys::constants::b => "B",
                    key if key == gtk::gdk::keys::constants::c => "C",
                    key if key == gtk::gdk::keys::constants::d => "D",
                    key if key == gtk::gdk::keys::constants::e => "E",
                    key if key == gtk::gdk::keys::constants::f => "F",
                    key if key == gtk::gdk::keys::constants::g => "G",
                    key if key == gtk::gdk::keys::constants::h => "H",
                    key if key == gtk::gdk::keys::constants::i => "I",
                    key if key == gtk::gdk::keys::constants::j => "J",
                    key if key == gtk::gdk::keys::constants::k => "K",
                    key if key == gtk::gdk::keys::constants::l => "L",
                    key if key == gtk::gdk::keys::constants::m => "M",
                    key if key == gtk::gdk::keys::constants::n => "N",
                    key if key == gtk::gdk::keys::constants::o => "O",
                    key if key == gtk::gdk::keys::constants::p => "P",
                    key if key == gtk::gdk::keys::constants::q => "Q",
                    key if key == gtk::gdk::keys::constants::r => "R",
                    key if key == gtk::gdk::keys::constants::s => "S",
                    key if key == gtk::gdk::keys::constants::t => "T",
                    key if key == gtk::gdk::keys::constants::u => "U",
                    key if key == gtk::gdk::keys::constants::v => "V",
                    key if key == gtk::gdk::keys::constants::w => "W",
                    key if key == gtk::gdk::keys::constants::x => "X",
                    key if key == gtk::gdk::keys::constants::y => "Y",
                    key if key == gtk::gdk::keys::constants::z => "Z",
                    key if key == gtk::gdk::keys::constants::_0 => "0",
                    key if key == gtk::gdk::keys::constants::_1 => "1",
                    key if key == gtk::gdk::keys::constants::_2 => "2",
                    key if key == gtk::gdk::keys::constants::_3 => "3",
                    key if key == gtk::gdk::keys::constants::_4 => "4",
                    key if key == gtk::gdk::keys::constants::_5 => "5",
                    key if key == gtk::gdk::keys::constants::_6 => "6",
                    key if key == gtk::gdk::keys::constants::_7 => "7",
                    key if key == gtk::gdk::keys::constants::_8 => "8",
                    key if key == gtk::gdk::keys::constants::_9 => "9",
                    _ => "Unknown",
                };

                if !captured_keys.borrow().contains(&key_name.to_string()) {
                    captured_keys.borrow_mut().push(key_name.to_string());
                    let current = captured_keys.borrow().join("+");
                    entry.set_text(&current);
                }

                return Propagation::Stop;
            }
            Propagation::Proceed
        });
    }
}

pub fn open_settings_window(
    settings: &Settings,
    main_win: &ApplicationWindow,
    css_manager: &CssManager,
    plugin_manager: &Rc<RefCell<PluginManager>>,
    settings_open_flag: Rc<RefCell<bool>>,
) {
    let settings_win = Window::new(WindowType::Toplevel);
    settings_win.set_transient_for(Some(main_win));
    settings_win.set_modal(true); // Make it modal so main window doesn't lose focus
    settings_win.set_title("Rusearch Settings");
    settings_win.set_default_size(800, 600);
    settings_win.set_position(WindowPosition::Center);
    settings_win.set_resizable(true);
    settings_win.set_widget_name("settings-window");
    settings_win.set_decorated(true);

    // Apply current theme CSS to settings window
    let themes_dir = settings.get_themes_dir();
    let theme_manager = ThemeManager::new(&themes_dir);
    if let Some(theme) = theme_manager.get_theme(&settings.theme) {
        css_manager.load_css(&theme.css);
        println!(
            "[INFO] Applied theme '{}' to settings window",
            settings.theme
        );
    }

    // When settings window is destroyed, reset the flag
    let flag_clone_destroy = settings_open_flag.clone();
    settings_win.connect_destroy(move |_| {
        *flag_clone_destroy.borrow_mut() = false;
        println!("[SETTINGS] Settings window destroyed, flag set to false");
    });

    // Also handle window close event
    let flag_clone_delete = settings_open_flag.clone();
    settings_win.connect_delete_event(move |_, _| {
        *flag_clone_delete.borrow_mut() = false;
        println!("[SETTINGS] Settings window delete event, flag set to false");
        Propagation::Proceed
    });

    let main_vbox = GtkBox::new(Orientation::Vertical, 0);

    // Header
    let header = create_header();
    main_vbox.pack_start(&header, false, false, 0);

    // ScrolledWindow for content
    let scrolled_window = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scrolled_window.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    scrolled_window.set_margin_top(5);
    scrolled_window.set_margin_bottom(5);
    scrolled_window.set_margin_start(5);
    scrolled_window.set_margin_end(5);

    // Notebook (Tabs)
    let notebook = Notebook::new();
    notebook.set_margin_top(10);
    notebook.set_margin_bottom(10);
    notebook.set_margin_start(10);
    notebook.set_margin_end(10);

    // General Tab
    let general_section = create_general_section(settings);
    let general_label = Label::new(Some("⚙️ General"));
    notebook.append_page(&general_section, Some(&general_label));

    // Hotkeys Tab
    let hotkeys_section = create_hotkeys_section(settings);
    let hotkeys_label = Label::new(Some("⌨️ Hotkeys"));
    notebook.append_page(&hotkeys_section, Some(&hotkeys_label));

    // Plugins Tab
    let plugins_section = create_plugins_section(settings, plugin_manager);
    let plugins_label = Label::new(Some("📦 Plugins"));
    notebook.append_page(&plugins_section, Some(&plugins_label));

    // Themes Tab
    let themes_section = create_themes_section(settings, main_win, css_manager);
    let themes_label = Label::new(Some("🎨 Themes"));
    notebook.append_page(&themes_section, Some(&themes_label));

    // About Tab
    let about_section = create_about_section();
    let about_label = Label::new(Some("ℹ️ About"));
    notebook.append_page(&about_section, Some(&about_label));

    scrolled_window.add(&notebook);
    main_vbox.pack_start(&scrolled_window, true, true, 0);

    settings_win.add(&main_vbox);
    settings_win.show_all();
}

fn create_header() -> GtkBox {
    let header = GtkBox::new(Orientation::Horizontal, 15);
    header.set_margin_top(20);
    header.set_margin_bottom(20);
    header.set_margin_start(25);
    header.set_margin_end(25);
    header.set_widget_name("settings-header");

    let title_box = GtkBox::new(Orientation::Vertical, 5);

    let title = Label::new(None);
    title.set_markup("<span size='xx-large' weight='bold' color='#667eea'>⚙️ Settings</span>");
    title.set_halign(Align::Start);
    title_box.pack_start(&title, false, false, 0);

    let subtitle = Label::new(Some("Configure your Rusearch experience"));
    subtitle.set_halign(Align::Start);
    subtitle.set_opacity(0.7);
    subtitle.set_margin_start(5);
    title_box.pack_start(&subtitle, false, false, 0);

    header.pack_start(&title_box, true, true, 0);

    header
}

fn create_general_section(settings: &Settings) -> GtkBox {
    let section = GtkBox::new(Orientation::Vertical, 20);
    section.set_margin_top(25);
    section.set_margin_bottom(25);
    section.set_margin_start(25);
    section.set_margin_end(25);
    section.set_widget_name("settings-section");

    // Section Title
    let title_box = GtkBox::new(Orientation::Vertical, 8);
    let title = Label::new(None);
    title.set_markup(
        "<span size='x-large' weight='bold' color='#2d3748'>⚙️ General Settings</span>",
    );
    title.set_halign(Align::Start);
    title_box.pack_start(&title, false, false, 0);

    let desc = Label::new(Some(
        "Configure general application behavior and preferences",
    ));
    desc.set_halign(Align::Start);
    desc.set_opacity(0.7);
    desc.set_margin_start(5);
    title_box.pack_start(&desc, false, false, 0);
    section.pack_start(&title_box, false, false, 0);

    // Settings Cards Container
    let cards_container = GtkBox::new(Orientation::Vertical, 15);
    cards_container.set_margin_top(20);

    // Debug Terminal Card
    let debug_card = create_setting_card(
        "🐛 Debug Terminal",
        "Show debug output in terminal window",
        "Enables console output for debugging purposes. ⚠️ Requires application restart to take effect!",
        settings.debug_terminal,
        {
            let settings_clone = settings.clone();
            move |state| {
                let mut s = settings_clone.clone();
                s.set_debug_terminal(state);
                s.save();
                println!("[INFO] Debug terminal: {} - Restart required!", if state { "enabled" } else { "disabled" });
            }
        }
    );
    cards_container.pack_start(&debug_card, false, false, 0);

    // Tray Icon Card
    let tray_card = create_setting_card(
        "🔔 System Tray Icon",
        "Show icon in system tray",
        "Displays Rusearch icon in the system tray for quick access.",
        settings.show_tray_icon,
        {
            let settings_clone = settings.clone();
            move |state| {
                let mut s = settings_clone.clone();
                s.set_tray_icon(state);
                s.save();
                println!(
                    "[INFO] Tray icon: {}",
                    if state { "enabled" } else { "disabled" }
                );
            }
        },
    );
    cards_container.pack_start(&tray_card, false, false, 0);

    // Auto Startup Card
    let auto_startup_card = create_setting_card(
        "🚀 Auto Startup",
        "Start Rusearch when Windows boots",
        "Automatically launches Rusearch when your computer starts up. Uses Windows Registry to enable startup.",
        settings.auto_startup,
        {
            let settings_clone = settings.clone();
            move |state| {
                let mut s = settings_clone.clone();
                s.set_auto_startup(state);
                s.save();
                println!(
                    "[INFO] Auto-startup: {}",
                    if state { "enabled" } else { "disabled" }
                );
            }
        },
    );
    cards_container.pack_start(&auto_startup_card, false, false, 0);

    // Hide on Focus Lost Card
    let focus_lost_card = create_setting_card(
        "🎯 Hide on Focus Lost",
        "Hide window when clicking outside",
        "Automatically hides the window when you click outside of it. Disable this to keep the window visible until manually closed.",
        settings.hide_on_focus_lost,
        {
            let settings_clone = settings.clone();
            move |state| {
                let mut s = settings_clone.clone();
                s.hide_on_focus_lost = state;
                s.save();
                println!(
                    "[INFO] Hide on focus lost: {}",
                    if state { "enabled" } else { "disabled" }
                );
            }
        },
    );
    cards_container.pack_start(&focus_lost_card, false, false, 0);

    section.pack_start(&cards_container, false, false, 0);
    section
}

fn create_setting_card(
    title: &str,
    subtitle: &str,
    description: &str,
    initial_state: bool,
    on_toggle: impl Fn(bool) + 'static,
) -> GtkBox {
    let card = GtkBox::new(Orientation::Horizontal, 15);
    card.set_widget_name("setting-card");
    card.set_margin_top(8);
    card.set_margin_bottom(8);
    card.set_margin_start(10);
    card.set_margin_end(10);

    // Icon and content
    let content_box = GtkBox::new(Orientation::Vertical, 5);

    let title_label = Label::new(None);
    title_label.set_markup(&format!(
        "<span weight='bold' size='large'>{}</span>",
        title
    ));
    title_label.set_halign(Align::Start);
    content_box.pack_start(&title_label, false, false, 0);

    let subtitle_label = Label::new(Some(subtitle));
    subtitle_label.set_halign(Align::Start);
    subtitle_label.set_opacity(0.8);
    subtitle_label.set_margin_start(5);
    content_box.pack_start(&subtitle_label, false, false, 0);

    let desc_label = Label::new(Some(description));
    desc_label.set_halign(Align::Start);
    desc_label.set_opacity(0.6);
    desc_label.set_line_wrap(true);
    desc_label.set_margin_start(5);
    desc_label.set_margin_top(3);
    content_box.pack_start(&desc_label, false, false, 0);

    card.pack_start(&content_box, true, true, 0);

    // Switch
    let switch = Switch::new();
    switch.set_active(initial_state);
    switch.set_valign(Align::Center);
    switch.set_widget_name("setting-switch");

    let on_toggle_clone = std::rc::Rc::new(on_toggle);
    switch.connect_state_set(move |_, state| {
        on_toggle_clone(state);
        Propagation::Proceed
    });

    card.pack_end(&switch, false, false, 0);
    card
}

fn create_hotkeys_section(settings: &Settings) -> GtkBox {
    let section = GtkBox::new(Orientation::Vertical, 15);
    section.set_margin_top(20);
    section.set_margin_bottom(20);
    section.set_margin_start(20);
    section.set_margin_end(20);

    // Section Title
    let title = Label::new(None);
    title.set_markup("<span size='large' weight='bold'>Hotkey Configuration</span>");
    title.set_halign(Align::Start);
    section.pack_start(&title, false, false, 0);

    let desc = Label::new(Some("Configure global hotkeys for launching Rusearch"));
    desc.set_halign(Align::Start);
    desc.set_opacity(0.7);
    section.pack_start(&desc, false, false, 0);

    // Current Hotkey
    let current_box = GtkBox::new(Orientation::Horizontal, 10);
    current_box.set_margin_top(15);

    let current_label = Label::new(Some("Current Hotkey:"));
    current_label.set_halign(Align::Start);
    current_box.pack_start(&current_label, false, false, 0);

    let hotkey_combo = ComboBoxText::new();
    hotkey_combo.append(Some("Ctrl+Alt+K"), "Ctrl + Alt + K");
    hotkey_combo.append(Some("Alt+Q"), "Alt + Q");
    hotkey_combo.append(Some("Ctrl+Shift+P"), "Ctrl + Shift + P");
    hotkey_combo.append(Some("Alt+Space"), "Alt + Space");
    hotkey_combo.append(Some("Ctrl+Space"), "Ctrl + Space");

    hotkey_combo.set_active_id(Some(&settings.hotkey));

    let settings_clone = settings.clone();
    hotkey_combo.connect_changed(move |combo| {
        if let Some(hotkey_id) = combo.active_id() {
            let mut s = settings_clone.clone();
            s.set_hotkey(&hotkey_id);
            s.save();
            println!("[INFO] Hotkey changed to: {}", hotkey_id);
        }
    });

    current_box.pack_start(&hotkey_combo, true, true, 0);
    section.pack_start(&current_box, false, false, 0);

    // Available Hotkeys Info
    let info_box = GtkBox::new(Orientation::Vertical, 10);
    info_box.set_margin_top(20);

    let info_title = Label::new(None);
    info_title.set_markup("<span weight='bold'>Available Hotkeys</span>");
    info_title.set_halign(Align::Start);
    info_box.pack_start(&info_title, false, false, 0);

    let hotkeys_list = vec![
        ("Ctrl + Alt + K", "Default hotkey combination"),
        ("Alt + Q", "Quick access hotkey"),
        ("Ctrl + Shift + P", "Power user hotkey"),
        ("Alt + Space", "Space-based hotkey"),
        ("Ctrl + Space", "Alternative space hotkey"),
    ];

    for (hotkey, description) in hotkeys_list {
        let hotkey_box = GtkBox::new(Orientation::Horizontal, 10);
        hotkey_box.set_margin_top(5);

        let hotkey_label = Label::new(None);
        hotkey_label.set_markup(&format!("<span weight='bold'>{}</span>", hotkey));
        hotkey_label.set_halign(Align::Start);
        hotkey_box.pack_start(&hotkey_label, false, false, 0);

        let desc_label = Label::new(Some(description));
        desc_label.set_halign(Align::Start);
        desc_label.set_opacity(0.7);
        hotkey_box.pack_start(&desc_label, true, true, 0);

        info_box.pack_start(&hotkey_box, false, false, 0);
    }

    section.pack_start(&info_box, false, false, 0);

    // Note
    let note_box = GtkBox::new(Orientation::Vertical, 5);
    note_box.set_margin_top(20);

    let note_label = Label::new(None);
    note_label.set_markup("<span size='small'><b>Note:</b> Administrator rights are required for global hotkeys to work properly.</span>");
    note_label.set_halign(Align::Start);
    note_label.set_line_wrap(true);
    note_label.set_opacity(0.6);
    note_box.pack_start(&note_label, false, false, 0);

    section.pack_start(&note_box, false, false, 0);

    // Register Custom Hotkey Section
    let register_box = GtkBox::new(Orientation::Vertical, 10);
    register_box.set_margin_top(20);

    let register_title = Label::new(None);
    register_title.set_markup("<span weight='bold'>Register Custom Hotkey</span>");
    register_title.set_halign(Align::Start);
    register_box.pack_start(&register_title, false, false, 0);

    let register_desc = Label::new(Some(
        "Click 'Start Capture' and press your desired key combination",
    ));
    register_desc.set_halign(Align::Start);
    register_desc.set_opacity(0.7);
    register_box.pack_start(&register_desc, false, false, 0);

    let register_input_box = GtkBox::new(Orientation::Horizontal, 10);
    register_input_box.set_margin_top(10);

    // Create hotkey capture widget
    let hotkey_capture = HotkeyCapture::new();
    hotkey_capture.setup_key_events();
    register_input_box.pack_start(hotkey_capture.get_widget(), true, true, 0);

    let start_btn = Button::with_label("🎯 Start Capture");
    let stop_btn = Button::with_label("⏹️ Stop Capture");
    let save_custom_btn = Button::with_label("💾 Save Custom");
    stop_btn.set_sensitive(false);
    save_custom_btn.set_sensitive(false);

    register_input_box.pack_start(&start_btn, false, false, 0);
    register_input_box.pack_start(&stop_btn, false, false, 0);
    register_input_box.pack_start(&save_custom_btn, false, false, 0);

    register_box.pack_start(&register_input_box, false, false, 0);

    // Hotkey registration logic with real key capture
    let hotkey_capture_clone = hotkey_capture.clone();
    let stop_btn_clone = stop_btn.clone();
    let start_btn_clone = start_btn.clone();
    let save_custom_btn_clone = save_custom_btn.clone();

    start_btn.connect_clicked(move |_| {
        hotkey_capture_clone.start_capture();
        start_btn_clone.set_sensitive(false);
        stop_btn_clone.set_sensitive(true);
        save_custom_btn_clone.set_sensitive(false);
    });

    let hotkey_capture_clone2 = hotkey_capture.clone();
    let start_btn_clone2 = start_btn.clone();
    let stop_btn_clone2 = stop_btn.clone();
    let save_custom_btn_clone2 = save_custom_btn.clone();

    stop_btn.connect_clicked(move |_| {
        let keys = hotkey_capture_clone2.stop_capture();
        if !keys.is_empty() {
            save_custom_btn_clone2.set_sensitive(true);
        }
        start_btn_clone2.set_sensitive(true);
        stop_btn_clone2.set_sensitive(false);
    });

    // Custom hotkey save button logic
    let settings_clone4 = settings.clone();
    let hotkey_capture_clone3 = hotkey_capture.clone();

    save_custom_btn.connect_clicked(move |btn| {
        let keys = hotkey_capture_clone3.stop_capture();
        if !keys.is_empty() && keys != "Press keys now..." {
            let mut s = settings_clone4.clone();
            s.set_hotkey(&keys);
            s.save();
            println!("[INFO] Custom hotkey saved: {}", keys);

            // Visual feedback
            btn.set_label("✅ Saved!");
            btn.set_sensitive(false);
            glib::timeout_add_seconds_local(2, {
                let btn = btn.clone();
                move || {
                    btn.set_label("💾 Save Custom");
                    btn.set_sensitive(true);
                    glib::ControlFlow::Break
                }
            });
        }
    });

    section.pack_start(&register_box, false, false, 0);

    section
}

fn create_plugins_section(
    settings: &Settings,
    plugin_manager: &Rc<RefCell<PluginManager>>,
) -> GtkBox {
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

    // Refresh Button
    let refresh_btn = Button::with_label("🔄 Refresh Plugins");
    refresh_btn.set_tooltip_text(Some("Reload all plugins from disk"));
    refresh_btn.set_margin_top(10);
    refresh_btn.set_margin_bottom(10);
    let plugin_manager_clone = plugin_manager.clone();
    refresh_btn.connect_clicked(move |btn| {
        btn.set_label("🔄 Refreshing...");
        btn.set_sensitive(false);

        if let Ok(mut pm) = plugin_manager_clone.try_borrow_mut() {
            pm.refresh_plugins();
            println!("[INFO] Plugins refreshed successfully!");
        }

        // Reset button after 1 second
        glib::timeout_add_seconds_local(1, {
            let btn = btn.clone();
            move || {
                btn.set_label("🔄 Refresh Plugins");
                btn.set_sensitive(true);
                glib::ControlFlow::Break
            }
        });
    });
    section.pack_start(&refresh_btn, false, false, 0);

    // Plugin List
    let scroll = ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .min_content_height(250)
        .build();

    let plugin_list = ListBox::new();
    plugin_list.set_selection_mode(gtk::SelectionMode::None);

    // Use the plugin_manager parameter that was passed in
    let plugins = if let Ok(pm) = plugin_manager.try_borrow() {
        pm.list_plugins()
    } else {
        Vec::new()
    };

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

fn create_themes_section(
    settings: &Settings,
    _main_win: &ApplicationWindow,
    css_manager: &CssManager,
) -> GtkBox {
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

    let available_themes = theme_manager.list_themes();
    println!(
        "[DEBUG] Available themes in combo: {} themes",
        available_themes.len()
    );

    for theme in &available_themes {
        println!(
            "[DEBUG] Adding theme to combo: {} (id: {})",
            theme.name, theme.id
        );
        theme_combo.append(Some(&theme.id), &theme.name);
    }

    theme_combo.set_active_id(Some(&settings.theme));

    let settings_clone = settings.clone();
    let theme_manager_clone = theme_manager.clone();
    let css_manager_clone = css_manager.clone();
    let main_win_clone = _main_win.clone();
    theme_combo.connect_changed(move |combo| {
        if let Some(theme_id) = combo.active_id() {
            let theme_id_str = theme_id.to_string();
            println!("[DEBUG] Theme combo changed to: {}", theme_id_str);

            let mut s = settings_clone.clone();
            s.set_theme(&theme_id_str);
            s.save();
            println!("[INFO] Theme saved to settings: {}", theme_id_str);

            if let Some(theme) = theme_manager_clone.get_theme(&theme_id_str) {
                css_manager_clone.load_css(&theme.css);
                println!("[INFO] Theme CSS applied to all windows: {}", theme_id_str);

                // Force redraw the main window
                main_win_clone.queue_draw();
                println!("[INFO] Main window redraw queued");
            } else {
                println!("[WARN] Could not find theme CSS for: {}", theme_id_str);
            }
        } else {
            println!("[WARN] No theme_id selected in combo box");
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
