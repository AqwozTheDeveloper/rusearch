// css_manager.rs
use gtk::prelude::*;
use gtk::{CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION};

#[derive(Clone)]
pub struct CssManager {
    provider: CssProvider,
}

impl CssManager {
    pub fn new() -> Self {
        let provider = CssProvider::new();
        if let Some(screen) = gdk::Screen::default() {
            gtk::StyleContext::add_provider_for_screen(
                &screen,
                &provider,
                STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
        Self { provider }
    }

    pub fn load_css(&self, css: &str) {
        self.provider
            .load_from_data(css.as_bytes())
            .expect("Failed to load CSS");
    }
}