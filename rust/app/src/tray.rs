//! Tray icon and the native popup menu shared with the pet's right click.

use muda::{
    CheckMenuItem, ContextMenu, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::config::Config;
use crate::i18n::ui;
use crate::sprite::{PALETTES, SIZE_UNITS, body_shape, palette, render_frame, FrameKey};

pub enum TrayAction {
    Show(bool),
    Ask,
    Size(usize),
    Color(usize),
    Lang(&'static str),
    AiMode(&'static str),
    Gravity(bool),
    Wander(bool),
    Phrases(bool),
    Settings,
    ClearHistory,
    AiSettings,
    SleepNow,
    Feed,
    Dance,
    Autostart(bool),
    Updates,
    Quit,
}

pub struct TrayItems {
    pub show: CheckMenuItem,
    pub ask: MenuItem,
    pub size_menu: Submenu,
    pub size_items: Vec<CheckMenuItem>,
    pub color_menu: Submenu,
    pub color_items: Vec<CheckMenuItem>,
    pub lang_menu: Submenu,
    pub lang_items: Vec<(&'static str, CheckMenuItem)>,
    pub ai_menu: Submenu,
    pub cloud: CheckMenuItem,
    pub local: CheckMenuItem,
    pub gravity: CheckMenuItem,
    pub wander: CheckMenuItem,
    pub phrases: CheckMenuItem,
    pub settings: MenuItem,
    pub clear_history: MenuItem,
    pub ai_settings: MenuItem,
    pub sleep_now: MenuItem,
    pub feed: MenuItem,
    pub dance: MenuItem,
    pub autostart: CheckMenuItem,
    pub updates: MenuItem,
    pub quit: MenuItem,
}

pub struct Tray {
    pub tray: TrayIcon,
    pub menu: Menu,
    pub items: TrayItems,
}

impl Tray {
    pub fn new(cfg: &Config, lang: &'static str) -> Option<Self> {
        let menu = Menu::new();
        let t = ui(lang);

        let show = CheckMenuItem::with_id("show", t.get("show"), true, true, None);
        let ask = MenuItem::with_id("ask", t.get("ask"), true, None);
        let size_menu = Submenu::new(t.get("size"), true);
        let mut size_items = Vec::new();
        for (i, label) in t.sizes.iter().enumerate() {
            let item = CheckMenuItem::with_id(format!("size{i}"), *label, true, i as i64 == cfg.get_i64("size"), None);
            let _ = size_menu.append(&item);
            size_items.push(item);
        }
        let color_menu = Submenu::new(t.get("color"), true);
        let mut color_items = Vec::new();
        for (i, p) in PALETTES.iter().enumerate() {
            let item = CheckMenuItem::with_id(format!("color{i}"), p.name, true, i as i64 == cfg.get_i64("color"), None);
            let _ = color_menu.append(&item);
            color_items.push(item);
        }
        let lang_menu = Submenu::new(t.get("language"), true);
        let mut lang_items = Vec::new();
        for (code, key) in [("ru", "language_ru"), ("uk", "language_uk"), ("en", "language_en")] {
            let item = CheckMenuItem::with_id(format!("lang-{code}"), t.get(key), true, lang == code, None);
            let _ = lang_menu.append(&item);
            lang_items.push((code, item));
        }
        let ai_menu = Submenu::new(t.get("ai_model"), true);
        let mode = cfg.get_str("ai_mode");
        let cloud = CheckMenuItem::with_id("ai-cloud", t.get("ai_cloud"), true, mode == "cloud", None);
        let local = CheckMenuItem::with_id("ai-local", t.get("ai_local"), true, mode == "local", None);
        let _ = ai_menu.append_items(&[&cloud, &local]);

        let gravity = CheckMenuItem::with_id("gravity", t.get("gravity"), true, cfg.get_bool("gravity"), None);
        let wander = CheckMenuItem::with_id("wander", t.get("wander"), true, cfg.get_bool("wander"), None);
        let phrases = CheckMenuItem::with_id("phrases", t.get("phrases"), true, cfg.get_bool("phrases"), None);
        let settings = MenuItem::with_id("settings", t.get("settings"), true, None);
        let clear_history = MenuItem::with_id("clear_history", t.get("clear_history"), true, None);
        let ai_settings = MenuItem::with_id("ai_settings", t.get("ai_settings"), true, None);
        let sleep_now = MenuItem::with_id("sleep_now", t.get("sleep_now"), true, None);
        let feed = MenuItem::with_id("feed", t.get("feed"), true, None);
        let dance = MenuItem::with_id("dance", t.get("dance"), true, None);
        let autostart = CheckMenuItem::with_id("autostart", t.get("autostart"), true, cfg.get_bool("autostart"), None);
        let updates = MenuItem::with_id("updates", t.get("check_updates"), true, None);
        let quit = MenuItem::with_id("quit", t.get("quit"), true, None);

        let _ = menu.append_items(&[
            &show,
            &ask,
            &PredefinedMenuItem::separator(),
            &size_menu,
            &color_menu,
            &lang_menu,
            &ai_menu,
            &PredefinedMenuItem::separator(),
            &gravity,
            &wander,
            &phrases,
            &PredefinedMenuItem::separator(),
            &settings,
            &clear_history,
            &ai_settings,
            &sleep_now,
            &feed,
            &dance,
            &autostart,
            &updates,
            &quit,
        ]);

        let icon = build_tray_icon(cfg);
        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Clawd")
            .with_menu(Box::new(menu.clone()))
            .build()
            .ok()?;

        Some(Self {
            tray,
            menu,
            items: TrayItems {
                show,
                ask,
                size_menu,
                size_items,
                color_menu,
                color_items,
                lang_menu,
                lang_items,
                ai_menu,
                cloud,
                local,
                gravity,
                wander,
                phrases,
                settings,
                clear_history,
                ai_settings,
                sleep_now,
                feed,
                dance,
                autostart,
                updates,
                quit,
            },
        })
    }

    pub fn sync(&self, cfg: &Config, lang: &'static str) {
        let t = ui(lang);
        let items = &self.items;
        items.show.set_text(t.get("show"));
        items.ask.set_text(t.get("ask"));
        items.size_menu.set_text(t.get("size"));
        for (item, label) in items.size_items.iter().zip(t.sizes) {
            item.set_text(*label);
            item.set_checked(false);
        }
        if let Some(item) = items.size_items.get(cfg.get_i64("size").clamp(0, SIZE_UNITS.len() as i64 - 1) as usize) {
            item.set_checked(true);
        }
        items.color_menu.set_text(t.get("color"));
        for (i, item) in items.color_items.iter().enumerate() {
            item.set_text(PALETTES[i].name);
            item.set_checked(false);
        }
        if let Some(item) = items.color_items.get(cfg.get_i64("color").clamp(0, PALETTES.len() as i64 - 1) as usize) {
            item.set_checked(true);
        }
        items.lang_menu.set_text(t.get("language"));
        for (code, item) in &items.lang_items {
            item.set_checked(*code == lang);
        }
        items.ai_menu.set_text(t.get("ai_model"));
        let mode = cfg.get_str("ai_mode");
        items.cloud.set_text(t.get("ai_cloud"));
        items.cloud.set_checked(mode == "cloud");
        items.local.set_text(t.get("ai_local"));
        items.local.set_checked(mode == "local");
        items.gravity.set_text(t.get("gravity"));
        items.gravity.set_checked(cfg.get_bool("gravity"));
        items.wander.set_text(t.get("wander"));
        items.wander.set_checked(cfg.get_bool("wander"));
        items.phrases.set_text(t.get("phrases"));
        items.phrases.set_checked(cfg.get_bool("phrases"));
        items.settings.set_text(t.get("settings"));
        items.clear_history.set_text(t.get("clear_history"));
        items.ai_settings.set_text(t.get("ai_settings"));
        items.sleep_now.set_text(t.get("sleep_now"));
        items.feed.set_text(t.get("feed"));
        items.dance.set_text(t.get("dance"));
        items.autostart.set_text(t.get("autostart"));
        items.autostart.set_checked(cfg.get_bool("autostart"));
        items.updates.set_text(t.get("check_updates"));
        items.quit.set_text(t.get("quit"));
    }

    pub fn set_show_checked(&self, checked: bool) {
        self.items.show.set_checked(checked);
    }

    pub fn update_icon(&self, cfg: &Config) {
        let _ = self.tray.set_icon(Some(build_tray_icon(cfg)));
    }

    /// Show the same menu as a native context menu at the cursor.
    pub fn show_context(&self, hwnd: isize) {
        // SAFETY: hwnd comes from eframe's window handle and is valid while the window lives.
        unsafe {
            self.menu.show_context_menu_for_hwnd(hwnd, None);
        }
    }

    pub fn drain(&self) -> Vec<TrayAction> {
        let mut actions = Vec::new();
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            let id = event.id.0.as_str();
            let action = match id {
                "show" => TrayAction::Show(self.items.show.is_checked()),
                "ask" => TrayAction::Ask,
                "gravity" => TrayAction::Gravity(self.items.gravity.is_checked()),
                "wander" => TrayAction::Wander(self.items.wander.is_checked()),
                "phrases" => TrayAction::Phrases(self.items.phrases.is_checked()),
                "settings" => TrayAction::Settings,
                "clear_history" => TrayAction::ClearHistory,
                "ai_settings" => TrayAction::AiSettings,
                "sleep_now" => TrayAction::SleepNow,
                "feed" => TrayAction::Feed,
                "dance" => TrayAction::Dance,
                "autostart" => TrayAction::Autostart(self.items.autostart.is_checked()),
                "updates" => TrayAction::Updates,
                "quit" => TrayAction::Quit,
                "ai-cloud" => TrayAction::AiMode("cloud"),
                "ai-local" => TrayAction::AiMode("local"),
                _ => {
                    if let Some(n) = id.strip_prefix("size") {
                        if let Ok(i) = n.parse() { actions.push(TrayAction::Size(i)); }
                    } else if let Some(n) = id.strip_prefix("color") {
                        if let Ok(i) = n.parse() { actions.push(TrayAction::Color(i)); }
                    } else if let Some(code) = id.strip_prefix("lang-") {
                        let code: &'static str = match code { "ru" => "ru", "uk" => "uk", "en" => "en", _ => continue };
                        actions.push(TrayAction::Lang(code));
                    }
                    continue;
                }
            };
            actions.push(action);
        }
        actions
    }
}

pub fn build_tray_icon(cfg: &Config) -> Icon {
    let color_index = cfg.get_i64("color").clamp(0, PALETTES.len() as i64 - 1) as usize;
    let pal = palette(color_index);
    let key = FrameKey::new("open", 0, "normal", "stand", 0, false, None);
    let pixmap = render_frame(key, 8, pal.body, pal.eye, body_shape(color_index));
    let rgba = crate::sprite::to_rgba_unmultiplied(&pixmap);
    let img = image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), rgba).expect("icon image");
    let resized = image::imageops::resize(&img, 32, 32, image::imageops::FilterType::Nearest);
    Icon::from_rgba(resized.into_raw(), 32, 32).expect("tray icon")
}
