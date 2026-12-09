//! Chat, pet settings and AI settings as egui windows
//! shown in their own viewports.

use std::sync::mpsc::{Receiver, channel};

use egui::{Color32, RichText, Slider, TextEdit};

use crate::config::{ACCESSORIES, Config, LANGUAGES, MAX_COLOR_INDEX, MAX_SIZE_INDEX, save_config};
use crate::i18n::Lang;
use crate::phrases::{get_persona_preset, list_persona_presets};

pub const BG: Color32 = Color32::from_rgb(0x20, 0x22, 0x25);
pub const ACCENT: Color32 = Color32::from_rgb(0xD9, 0x77, 0x57);
pub const TEXT: Color32 = Color32::from_rgb(0xCF, 0xCF, 0xCF);

fn caption(text: &str) -> RichText {
    RichText::new(text).color(TEXT).size(12.0)
}

fn style(ui: &mut egui::Ui) {
    ui.painter().rect_filled(ui.max_rect(), 0, BG);
    let visuals = ui.visuals_mut();
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.extreme_bg_color = Color32::from_rgb(0x2B, 0x2D, 0x31);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x3A, 0x3D, 0x42);
    visuals.selection.bg_fill = ACCENT;
}

pub struct Chat {
    pub open: bool,
    pub input: String,
    pub history: Vec<String>,
    pub pending_send: Option<String>,
    clear_requested: bool,
}

impl Chat {
    pub fn new() -> Self {
        Self { open: false, input: String::new(), history: Vec::new(), pending_send: None, clear_requested: false }
    }

    pub fn load_history(&mut self, history: &[serde_json::Value]) {
        self.history = history
            .iter()
            .rev()
            .take(50)
            .rev()
            .filter_map(|item| {
                let obj = item.as_object()?;
                let content = obj.get("content")?.as_str()?;
                if content.is_empty() {
                    return None;
                }
                let role = obj.get("role").and_then(|r| r.as_str()).unwrap_or("");
                Some(format!("{role}: {}", content.chars().take(400).collect::<String>()))
            })
            .collect();
    }

    pub fn show(&mut self, ui: &mut egui::Ui, t: &'static Lang, pet_name: &str) {
        style(ui);
        let mut close = false;
        let mut clear = false;
        ui.heading(t.get("chat_title").to_string() + pet_name);
        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            for line in &self.history {
                ui.label(caption(line));
            }
        });
        ui.add_space(4.0);
        let input = ui.add(
            TextEdit::multiline(&mut self.input)
                .desired_rows(3)
                .hint_text(t.get("chat_placeholder")),
        );
        let enter = input.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
        ui.horizontal(|ui| {
            if ui.button(t.get("chat_clear")).clicked() {
                clear = true;
            }
            if ui.button(t.get("copy")).clicked() {
                ui.ctx().copy_text(self.history.join("\n"));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(RichText::new(t.get("chat_send")).color(Color32::WHITE)).clicked() || enter {
                    let value = self.input.trim().to_string();
                    if !value.is_empty() {
                        self.pending_send = Some(value);
                        self.input.clear();
                        close = true;
                    }
                }
                if ui.button(t.get("cancel")).clicked() {
                    close = true;
                }
            });
        });
        if clear {
            self.history.clear();
            self.input.clear();
            self.clear_requested = true;
        }
        if close || ui.ctx().input(|i| i.viewport().close_requested()) {
            self.open = false;
        }
    }

    pub fn clear_requested_flag(&mut self) -> bool {
        let v = self.clear_requested;
        self.clear_requested = false;
        v
    }
}

fn combo(ui: &mut egui::Ui, label: &str, current: &mut usize, options: &[String]) {
    ui.horizontal(|ui| {
        ui.label(caption(label));
        egui::ComboBox::from_id_salt(label)
            .selected_text(options.get(*current).cloned().unwrap_or_default())
            .show_ui(ui, |ui| {
                for (i, opt) in options.iter().enumerate() {
                    ui.selectable_value(current, i, opt);
                }
            });
    });
}

pub struct PetSettings {
    pub open: bool,
    size: usize,
    color: usize,
    lang: usize,
    sleep: i64,
    gravity: bool,
    wander: bool,
    phrases: bool,
    hop: bool,
    autostart: bool,
    click_through: bool,
    mute: bool,
    opacity: f32,
    accessory: usize,
}

impl PetSettings {
    pub fn new() -> Self {
        Self {
            open: false,
            size: 1,
            color: 0,
            lang: 0,
            sleep: 180,
            gravity: false,
            wander: true,
            phrases: true,
            hop: true,
            autostart: false,
            click_through: false,
            mute: false,
            opacity: 1.0,
            accessory: 0,
        }
    }

    fn apply_config(&mut self, cfg: &Config) {
        self.size = cfg.get_i64("size").clamp(0, MAX_SIZE_INDEX) as usize;
        self.color = cfg.get_i64("color").clamp(0, MAX_COLOR_INDEX) as usize;
        self.lang = LANGUAGES.iter().position(|c| *c == cfg.get_str("lang")).unwrap_or(0);
        self.sleep = cfg.get_i64("sleep_seconds");
        self.gravity = cfg.get_bool("gravity");
        self.wander = cfg.get_bool("wander");
        self.phrases = cfg.get_bool("phrases");
        self.hop = cfg.get_bool("hop");
        self.autostart = cfg.get_bool("autostart");
        self.click_through = cfg.get_bool("click_through");
        self.mute = cfg.get_bool("mute");
        self.opacity = cfg.get_f64("opacity").clamp(0.2, 1.0) as f32;
        self.accessory = ACCESSORIES.iter().position(|a| *a == cfg.get_str("accessory")).unwrap_or(0);
    }

    pub fn open(&mut self, cfg: &Config) {
        self.apply_config(cfg);
        self.open = true;
    }

    /// Returns true when the user saved.
    pub fn show(&mut self, ui: &mut egui::Ui, cfg: &Config) -> bool {
        style(ui);
        let lang_now = *LANGUAGES.get(self.lang).unwrap_or(&"ru");
        let t = crate::i18n::ui(lang_now);
        let mut saved = false;
        ui.heading(t.get("pet_settings"));
        let sizes: Vec<String> = t.sizes.iter().map(|s| s.to_string()).collect();
        let colors: Vec<String> = t.colors.iter().map(|s| s.to_string()).collect();
        let langs: Vec<String> = vec![t.get("language_ru").into(), t.get("language_uk").into(), t.get("language_en").into()];
        combo(ui, t.get("size"), &mut self.size, &sizes);
        combo(ui, t.get("color"), &mut self.color, &colors);
        combo(ui, t.get("language"), &mut self.lang, &langs);
        let sleep_label = match self.sleep {
            60 => t.get("sleep_1m"),
            180 => t.get("sleep_3m"),
            600 => t.get("sleep_10m"),
            0 => t.get("sleep_never"),
            _ => "",
        };
        ui.horizontal(|ui| {
            ui.label(caption(t.get("sleep")));
            egui::ComboBox::from_id_salt("sleep")
                .selected_text(if sleep_label.is_empty() { format!("{} с", self.sleep) } else { sleep_label.to_string() })
                .show_ui(ui, |ui| {
                    for (key, secs) in [("sleep_1m", 60), ("sleep_3m", 180), ("sleep_10m", 600), ("sleep_never", 0)] {
                        ui.selectable_value(&mut self.sleep, secs, t.get(key));
                    }
                });
        });
        ui.checkbox(&mut self.gravity, t.get("gravity"));
        ui.checkbox(&mut self.wander, t.get("wander"));
        ui.checkbox(&mut self.phrases, t.get("phrases"));
        ui.checkbox(&mut self.hop, t.get("hop"));
        ui.checkbox(&mut self.autostart, t.get("autostart"));
        ui.checkbox(&mut self.click_through, t.get("click_through"));
        ui.checkbox(&mut self.mute, t.get("mute"));
        ui.horizontal(|ui| {
            ui.label(caption(t.get("opacity")));
            ui.add(Slider::new(&mut self.opacity, 0.2..=1.0));
        });
        let accessories: Vec<String> = vec![
            t.get("accessory_none").into(),
            t.get("accessory_hat").into(),
            t.get("accessory_bow").into(),
        ];
        combo(ui, t.get("accessory"), &mut self.accessory, &accessories);
        ui.label(RichText::new(t.get("settings_hint")).color(TEXT).size(11.0));
        ui.add_space(6.0);
        let mut close = false;
        ui.horizontal(|ui| {
            if ui.button(t.get("cancel")).clicked() {
                close = true;
            }
            if ui.button(RichText::new(t.get("save")).color(Color32::WHITE)).clicked() {
                saved = true;
                close = true;
            }
        });
        if close || ui.ctx().input(|i| i.viewport().close_requested()) {
            self.open = false;
        }
        let _ = cfg;
        saved
    }

    pub fn apply(&self, cfg: &mut Config, config_path: &mut std::path::PathBuf) {
        cfg.set("size", serde_json::Value::from(self.size as i64));
        cfg.set("color", serde_json::Value::from(self.color as i64));
        cfg.set("lang", serde_json::Value::from(*LANGUAGES.get(self.lang).unwrap_or(&"ru")));
        cfg.set("sleep_seconds", serde_json::Value::from(self.sleep));
        cfg.set("gravity", serde_json::Value::from(self.gravity));
        cfg.set("wander", serde_json::Value::from(self.wander));
        cfg.set("phrases", serde_json::Value::from(self.phrases));
        cfg.set("hop", serde_json::Value::from(self.hop));
        cfg.set("autostart", serde_json::Value::from(self.autostart));
        cfg.set("click_through", serde_json::Value::from(self.click_through));
        cfg.set("mute", serde_json::Value::from(self.mute));
        cfg.set("opacity", serde_json::Value::from(self.opacity as f64));
        cfg.set("accessory", serde_json::Value::from(*ACCESSORIES.get(self.accessory).unwrap_or(&"none")));
        save_config(cfg, config_path);
    }
}

pub struct AiSettings {
    pub open: bool,
    enabled: bool,
    thoughts: bool,
    url: String,
    key: String,
    model: String,
    timeout: i64,
    max_tokens: i64,
    temperature: f64,
    interval: i64,
    persona: String,
    preset: usize,
    env_key: bool,
    test_rx: Option<Receiver<String>>,
    test_label: String,
}

impl AiSettings {
    pub fn new() -> Self {
        Self {
            open: false,
            enabled: true,
            thoughts: true,
            url: String::new(),
            key: String::new(),
            model: String::new(),
            timeout: 120,
            max_tokens: 220,
            temperature: 0.9,
            interval: 40,
            persona: String::new(),
            preset: 0,
            env_key: false,
            test_rx: None,
            test_label: String::new(),
        }
    }

    pub fn open(&mut self, cfg: &Config) {
        self.enabled = cfg.get_bool("ai_enabled");
        self.thoughts = cfg.get_bool("ai_thoughts");
        self.url = cfg.get_str("ai_base_url");
        self.env_key = cfg.env_overrides.contains("ai_key");
        self.key = if self.env_key { String::new() } else { cfg.get_str("ai_key") };
        self.model = cfg.get_str("ai_model");
        self.timeout = cfg.get_i64("ai_timeout").clamp(10, 600);
        self.max_tokens = cfg.get_i64("ai_max_tokens").clamp(16, 4096);
        self.temperature = cfg.get_f64("ai_temperature").clamp(0.0, 2.0);
        self.interval = cfg.get_i64("ai_thought_interval").clamp(5, 720);
        self.persona = cfg.get_str("ai_persona");
        self.preset = 0;
        self.test_label.clear();
        self.test_rx = None;
        self.open = true;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, cfg: &Config) -> bool {
        style(ui);
        let lang = cfg.get_str("lang");
        let lang: &'static str = match lang.as_str() { "uk" => "uk", "en" => "en", _ => "ru" };
        let t = crate::i18n::ui(lang);
        let mut saved = false;
        ui.heading(t.get("ai_settings_title"));
        ui.label(RichText::new(t.get("ai_mode_hint")).color(TEXT).size(11.0));
        ui.checkbox(&mut self.enabled, t.get("ai_enabled"));
        ui.checkbox(&mut self.thoughts, t.get("ai_thoughts"));
        egui::Grid::new("ai-grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label(caption(t.get("api_url")));
            ui.add(TextEdit::singleline(&mut self.url).hint_text("https://api.example.com/v1").desired_width(320.0));
            ui.end_row();
            ui.label(caption(t.get("api_key")));
            let hint = if self.env_key { t.get("key_from_env") } else { "sk-…" };
            ui.add(TextEdit::singleline(&mut self.key).password(true).hint_text(hint).desired_width(320.0));
            ui.end_row();
            ui.label(caption(t.get("model")));
            ui.add(TextEdit::singleline(&mut self.model).hint_text("model-name").desired_width(320.0));
            ui.end_row();
            ui.label(caption(t.get("timeout")));
            ui.add(egui::DragValue::new(&mut self.timeout).range(10..=600).suffix(" s"));
            ui.end_row();
            ui.label(caption(t.get("max_tokens")));
            ui.add(egui::DragValue::new(&mut self.max_tokens).range(16..=4096));
            ui.end_row();
            ui.label(caption(t.get("temperature")));
            ui.add(Slider::new(&mut self.temperature, 0.0..=2.0));
            ui.end_row();
            ui.label(caption(t.get("thought_interval")));
            ui.add(egui::DragValue::new(&mut self.interval).range(5..=720));
            ui.end_row();
            ui.label(caption("Persona preset"));
            let presets = list_persona_presets(lang);
            egui::ComboBox::from_id_salt("persona-preset")
                .selected_text(if self.preset == 0 { String::new() } else { presets.get(self.preset - 1).unwrap_or(&"").to_string() })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.preset, 0, "");
                    for (i, name) in presets.iter().enumerate() {
                        ui.selectable_value(&mut self.preset, i + 1, *name);
                    }
                });
            ui.end_row();
            ui.label(caption(t.get("persona")));
            ui.add(TextEdit::multiline(&mut self.persona).desired_rows(4).hint_text(t.get("persona_hint")).desired_width(320.0));
            ui.end_row();
        });
        if self.preset > 0 {
            let presets = list_persona_presets(lang);
            if let Some(name) = presets.get(self.preset - 1) {
                let text = get_persona_preset(name, lang);
                if !text.is_empty() && self.persona != text {
                    self.persona = text.to_string();
                }
            }
        }
        if let Some(rx) = &self.test_rx
            && let Ok(msg) = rx.try_recv() {
                self.test_label = msg;
                self.test_rx = None;
            }
        ui.horizontal(|ui| {
            if ui.button(t.get("test_connection")).clicked() && self.test_rx.is_none() {
                let base = self.url.trim().trim_end_matches('/').to_string();
                let key = if !self.key.trim().is_empty() { self.key.trim().to_string() } else { cfg.get_str("ai_key") };
                let model = if !self.model.trim().is_empty() { self.model.trim().to_string() } else { cfg.get_str("ai_model") };
                let (tx, rx) = channel();
                self.test_rx = Some(rx);
                self.test_label = "…".into();
                std::thread::spawn(move || {
                    let result = if base.is_empty() || model.is_empty() {
                        "✗ not configured".to_string()
                    } else {
                        let request = ureq::get(&format!("{base}/models"));
                        let request = if key.is_empty() { request } else { request.header("Authorization", &format!("Bearer {key}")) };
                        let response = request.config().timeout_global(Some(std::time::Duration::from_secs(10))).build().call();
                        match response {
                            Ok(r) => format!("✓ HTTP {} — OK", r.status().as_u16()),
                            Err(ureq::Error::StatusCode(code)) => format!("✓ HTTP {code}"),
                            Err(ureq::Error::Timeout(_)) => "✗ Timeout".to_string(),
                            Err(ureq::Error::ConnectionFailed) => "✗ ConnectionFailed".to_string(),
                            Err(e) => format!("✗ {e}"),
                        }
                    };
                    let _ = tx.send(result);
                });
            }
            ui.label(caption(&self.test_label));
        });
        let insecure = url_insecure(&self.url);
        if insecure {
            ui.label(RichText::new(t.get("insecure_url")).color(Color32::from_rgb(0xE0, 0xB3, 0x5A)).size(11.0));
        }
        ui.add_space(6.0);
        let mut close = false;
        ui.horizontal(|ui| {
            if ui.button(t.get("cancel")).clicked() {
                close = true;
            }
            if ui.button(RichText::new(t.get("save")).color(Color32::WHITE)).clicked() {
                saved = true;
                close = true;
            }
        });
        if close || ui.ctx().input(|i| i.viewport().close_requested()) {
            self.open = false;
        }
        saved
    }

    pub fn apply(&self, cfg: &mut Config, config_path: &mut std::path::PathBuf) {
        cfg.set_user_value("ai_enabled", serde_json::Value::from(self.enabled));
        cfg.set_user_value("ai_thoughts", serde_json::Value::from(self.thoughts));
        cfg.set_user_value("ai_base_url", serde_json::Value::from(self.url.trim()));
        let key = self.key.trim();
        if !key.is_empty() {
            cfg.set_user_value("ai_key", serde_json::Value::from(key));
        } else if !self.env_key && !cfg.get_str("ai_key").is_empty() {
            cfg.set_user_value("ai_key", serde_json::Value::from(""));
        }
        cfg.set_user_value("ai_model", serde_json::Value::from(self.model.trim()));
        cfg.set_user_value("ai_timeout", serde_json::Value::from(self.timeout));
        cfg.set_user_value("ai_max_tokens", serde_json::Value::from(self.max_tokens));
        cfg.set_user_value("ai_temperature", serde_json::Value::from(self.temperature));
        cfg.set_user_value("ai_thought_interval", serde_json::Value::from(self.interval));
        cfg.set_user_value("ai_persona", serde_json::Value::from(self.persona.trim()));
        save_config(cfg, config_path);
    }
}

pub fn url_insecure(url: &str) -> bool {
    let Some((scheme, rest)) = url.trim().split_once("://") else {
        return false;
    };
    if scheme != "http" {
        return false;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").split(':').next().unwrap_or("").to_lowercase();
    !(host == "localhost" || host == "127.0.0.1" || host == "::1" || host.starts_with("127."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insecure_url_detection() {
        assert!(!url_insecure("http://localhost:11434/v1"));
        assert!(!url_insecure("https://api.example.com"));
        assert!(url_insecure("http://api.example.com/v1"));
        assert!(!url_insecure("http://127.0.0.1:8080"));
    }
}
