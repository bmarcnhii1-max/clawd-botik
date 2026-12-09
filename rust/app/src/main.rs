mod ai_client;
mod bubble;
mod config;
mod dialogs;
mod i18n;
mod pet;
mod phrases;
mod platform;
mod sprite;
mod tray;

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui;
use raw_window_handle::HasWindowHandle;
use egui::{Color32, FontFamily, FontId, Pos2, Rect, TextureHandle, TextureOptions, Vec2};

use ai_client::AiReply;
use bubble::Bubble;
use config::Config;
use i18n::ui;
use pet::{Pet, PetEvent, Screen};
use sprite::{FrameKey, apply_accessory, body_shape, palette, particle_pixmap, render_frame, to_color_image};
use tray::{Tray, TrayAction};

const BUBBLE_AREA: f32 = 320.0;
const TICK_MS: u64 = 16;
const SINGLE_INSTANCE_NAME: &str = "ClawdDesktopPet";

#[derive(Clone, PartialEq, Eq, Hash)]
struct FrameCacheKey {
    key: FrameKey,
    unit: u32,
    color: usize,
    shape: u8,
    accessory: String,
}

struct CurrentFrame {
    cache_key: FrameCacheKey,
    pixmap: tiny_skia::Pixmap,
    texture: TextureHandle,
}

struct ClawdApp {
    pet: Pet,
    bubble: Bubble,
    started: Instant,
    frame_textures: HashMap<FrameCacheKey, TextureHandle>,
    particle_textures: HashMap<(&'static str, u32), TextureHandle>,
    current: Option<CurrentFrame>,
    ai_tx: Sender<AiReply>,
    ai_rx: Receiver<AiReply>,
    greeted: bool,
    last_window_pos: Option<Pos2>,
    last_inner_size: Option<Vec2>,
    last_passthrough: Option<bool>,
    ppp: f32,
    cursor_global: Option<(f64, f64)>,
    hwnd: Option<isize>,
    tray: Option<Tray>,
    chat: dialogs::Chat,
    pet_settings: dialogs::PetSettings,
    ai_settings: dialogs::AiSettings,
    pet_visible: bool,
    update_rx: Option<Receiver<String>>,
    instance_rx: Option<Receiver<()>>,
}

impl ClawdApp {
    fn new(cc: &eframe::CreationContext<'_>, instance_rx: Option<Receiver<()>>) -> Self {
        let config_path = config::get_config_path();
        let cfg: Config = config::load_config(&config_path);
        let pet = Pet::new(cfg, config_path);
        let (ai_tx, ai_rx) = channel();
        let started = Instant::now();
        let ppp = cc.egui_ctx.pixels_per_point();
        let hwnd = cc
            .window_handle()
            .ok()
            .and_then(|h| match h.as_raw() {
                raw_window_handle::RawWindowHandle::Win32(w) => Some(w.hwnd.get()),
                _ => None,
            });
        if let Some(hwnd) = hwnd
            && std::env::var("CLAWD_NO_DWM").is_err() {
                platform::setup_overlay_window(hwnd);
            }
        let tray = Tray::new(&pet.cfg, pet.language());
        let mut app = Self {
            pet,
            bubble: Bubble::new(),
            started,
            frame_textures: HashMap::new(),
            particle_textures: HashMap::new(),
            current: None,
            ai_tx,
            ai_rx,
            greeted: false,
            last_window_pos: None,
            last_inner_size: None,
            last_passthrough: None,
            ppp,
            cursor_global: None,
            hwnd,
            tray,
            chat: dialogs::Chat::new(),
            pet_settings: dialogs::PetSettings::new(),
            ai_settings: dialogs::AiSettings::new(),
            pet_visible: true,
            update_rx: None,
            instance_rx,
        };
        app.pet.start(0.0);
        app.pet.restore_position(0.0, 0.0, 1920.0 / ppp as f64, (1080.0 - 48.0) / ppp as f64);
        app
    }

    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    fn work_area(&self, ctx: &egui::Context) -> Screen {
        let center_x = (self.pet.x + self.pet.sw as f64 / 2.0) * self.ppp as f64;
        let center_y = (self.pet.y + self.pet.sh as f64 / 2.0) * self.ppp as f64;
        if let Some((x, y, w, h)) = platform::monitor_work_area_at(center_x as i32, center_y as i32) {
            let ppp = self.ppp as f64;
            return Screen { x: x / ppp, y: y / ppp, w: w / ppp, h: h / ppp };
        }
        let size = ctx.input(|i| i.viewport().monitor_size).unwrap_or(Vec2::new(1920.0, 1080.0));
        let ppp = self.ppp as f64;
        Screen { x: 0.0, y: 0.0, w: size.x as f64 / ppp, h: size.y as f64 / ppp }
    }

    fn handle_pet_events(&mut self, events: Vec<PetEvent>, now: f64) {
        for event in events {
            match event {
                PetEvent::Say(text, seconds) => {
                    if self.pet_visible {
                        self.bubble.show(&text, seconds, now);
                    }
                }
                PetEvent::HideBubble => self.bubble.hide(),
                PetEvent::OpenChat => self.open_chat(),
                    PetEvent::LanguageChanged => {
                    if let Some(tray) = &self.tray {
                        tray.sync(&self.pet.cfg, self.pet.language());
                    }
                }
                PetEvent::Notify(text) => {
                    if self.pet_visible {
                        self.bubble.show(&text, 4.0, now);
                    }
                }
                PetEvent::AiAsk(messages, max_tokens) => {
                    ai_client::ask(self.pet.cfg.clone(), messages, max_tokens, self.ai_tx.clone());
                }
            }
        }
    }

    fn open_chat(&mut self) {
        self.chat.open = true;
        self.chat.load_history(&self.pet.ai_history);
    }

    fn start_update_check(&mut self) {
        if self.update_rx.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(check_for_updates());
        });
    }

    fn handle_tray_actions(&mut self, ctx: &egui::Context, now: f64) {
        let Some(tray) = &self.tray else { return };
        let actions = tray.drain();
        if actions.is_empty() {
            return;
        }
        let mut events: Vec<PetEvent> = Vec::new();
        let screen = self.work_area(ctx);
        for action in actions {
            match action {
                TrayAction::Show(checked) => self.pet_visible = checked,
                TrayAction::Ask => self.open_chat(),
                TrayAction::Size(index) => {
                    self.pet.cfg.set("size", serde_json::Value::from(index as i64));
                    config::save_config(&self.pet.cfg, &mut self.pet.config_path);
                    self.pet.apply_config(screen);
                }
                TrayAction::Color(index) => {
                    self.pet.cfg.set("color", serde_json::Value::from(index as i64));
                    config::save_config(&self.pet.cfg, &mut self.pet.config_path);
                    self.pet.apply_config(screen);
                    if let Some(tray) = &self.tray {
                        tray.update_icon(&self.pet.cfg);
                    }
                    let t = ui(self.pet.language());
                    let label = t.colors.get(index).copied().unwrap_or("");
                    events.push(PetEvent::Say(format!("{}{}", t.get("color_prefix"), label), 2.2));
                }
                TrayAction::Lang(code) => self.pet.set_language(code, true, &mut events),
                TrayAction::AiMode(mode) => {
                    if self.pet.cfg.get_str("ai_mode") != mode {
                        self.pet.cfg.set("ai_mode", serde_json::Value::from(mode));
                        config::save_config(&self.pet.cfg, &mut self.pet.config_path);
                        let t = ui(self.pet.language());
                        let text = if mode == "local" { t.get("ai_local_on") } else { t.get("ai_cloud_on") };
                        events.push(PetEvent::Say(text.to_string(), 3.0));
                    }
                }
                TrayAction::Gravity(checked) => {
                    self.pet.cfg.set("gravity", serde_json::Value::from(checked));
                    config::save_config(&self.pet.cfg, &mut self.pet.config_path);
                }
                TrayAction::Wander(checked) => {
                    self.pet.cfg.set("wander", serde_json::Value::from(checked));
                    config::save_config(&self.pet.cfg, &mut self.pet.config_path);
                }
                TrayAction::Phrases(checked) => {
                    self.pet.cfg.set("phrases", serde_json::Value::from(checked));
                    config::save_config(&self.pet.cfg, &mut self.pet.config_path);
                }
                TrayAction::Settings => self.pet_settings.open(&self.pet.cfg),
                TrayAction::ClearHistory => self.pet.clear_history(&mut events),
                TrayAction::AiSettings => self.ai_settings.open(&self.pet.cfg),
                TrayAction::SleepNow => self.pet.sleep_now(&mut events),
            TrayAction::Feed => self.pet.feed(&mut events),
            TrayAction::Dance => self.pet.dance(&mut events),
                TrayAction::Autostart(checked) => {
                    self.pet.cfg.set("autostart", serde_json::Value::from(checked));
                    config::save_config(&self.pet.cfg, &mut self.pet.config_path);
                    platform::set_autostart(checked);
                }
                TrayAction::Updates => self.start_update_check(),
                TrayAction::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
        self.handle_pet_events(events, now);
        if let Some(tray) = &self.tray {
            tray.sync(&self.pet.cfg, self.pet.language());
        }
    }

    fn current_frame(&mut self, ctx: &egui::Context) -> &tiny_skia::Pixmap {
        let key = self.pet.compose();
        let unit = self.pet.unit;
        let color = self.pet.color_index;
        let shape = body_shape(color);
        let accessory = self.pet.cfg.get_str("accessory");
        let cache_key = FrameCacheKey {
            key,
            unit,
            color,
            shape: if shape == sprite::BodyShape::OmNom { 1 } else { 0 },
            accessory: accessory.clone(),
        };
        let needs_update = self.current.as_ref().map(|c| c.cache_key != cache_key).unwrap_or(true);
        if needs_update {
            let texture = if let Some(tex) = self.frame_textures.get(&cache_key) {
                tex.clone()
            } else {
                let pal = palette(color);
                let pix = render_frame(key, unit, pal.body, pal.eye, shape);
                let pix = apply_accessory(&pix, &accessory, unit);
                let tex = ctx.load_texture(format!("frame-{:?}-{unit}-{color}", key), to_color_image(&pix), TextureOptions::NEAREST);
                if self.frame_textures.len() > 96 {
                    self.frame_textures.clear();
                }
                self.frame_textures.insert(cache_key.clone(), tex.clone());
                tex
            };
            let pal = palette(color);
            let pixmap = render_frame(key, unit, pal.body, pal.eye, shape);
            self.current = Some(CurrentFrame { cache_key, pixmap, texture });
        }
        &self.current.as_ref().expect("current frame").pixmap
    }

    fn particle_texture(&mut self, ctx: &egui::Context, kind: &'static str, unit: u32) -> TextureHandle {
        if let Some(tex) = self.particle_textures.get(&(kind, unit)) {
            return tex.clone();
        }
        let pix = particle_pixmap(kind, unit);
        let tex = ctx.load_texture(format!("particle-{kind}-{unit}"), to_color_image(&pix), TextureOptions::NEAREST);
        self.particle_textures.insert((kind, unit), tex.clone());
        tex
    }

    fn cursor_window_pos(&self) -> Option<Pos2> {
        let (gx, gy) = self.cursor_global?;
        let win = self.last_window_pos?;
        Some(Pos2::new((gx / self.ppp as f64) as f32 - win.x, (gy / self.ppp as f64) as f32 - win.y))
    }

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        if self.chat.open {
            let id = egui::ViewportId::from_hash_of("chat-viewport");
            let t = ui(self.pet.language());
            let builder = egui::ViewportBuilder::default()
                .with_title(t.get("chat_title").to_string() + "Clawd")
                .with_inner_size([460.0, 520.0])
                .with_min_inner_size([360.0, 320.0])
                .with_always_on_top();
            ctx.show_viewport_immediate(id, builder, |ui, _class| {
                self.chat.show(ui, t, "Clawd");
            });
            if let Some(text) = self.chat.pending_send.take() {
                let mut events = Vec::new();
                self.pet.ask_ai(&text, &mut events);
                let now = self.now();
                self.handle_pet_events(events, now);
            }
            if self.chat.clear_requested_flag() {
                let mut events = Vec::new();
                self.pet.clear_history(&mut events);
                let now = self.now();
                self.handle_pet_events(events, now);
            }
        }
        if self.pet_settings.open {
            let id = egui::ViewportId::from_hash_of("pet-settings-viewport");
            let t = ui(self.pet.language());
            let builder = egui::ViewportBuilder::default()
                .with_title(t.get("pet_settings"))
                .with_inner_size([420.0, 600.0])
                .with_min_inner_size([360.0, 420.0])
                .with_always_on_top();
            let mut saved = false;
            ctx.show_viewport_immediate(id, builder, |ui, _class| {
                saved = self.pet_settings.show(ui, &self.pet.cfg);
            });
            if saved {
                self.pet_settings.apply(&mut self.pet.cfg, &mut self.pet.config_path);
                let screen = self.work_area(ctx);
                self.pet.apply_config(screen);
                platform::set_autostart(self.pet.cfg.get_bool("autostart"));
                if let Some(tray) = &self.tray {
                    tray.update_icon(&self.pet.cfg);
                    tray.sync(&self.pet.cfg, self.pet.language());
                }
                let text = ui(self.pet.language()).get("settings_saved").to_string();
                self.bubble.show(&text, 2.5, self.now());
            }
        }
        if self.ai_settings.open {
            let id = egui::ViewportId::from_hash_of("ai-settings-viewport");
            let t = ui(self.pet.language());
            let builder = egui::ViewportBuilder::default()
                .with_title(t.get("ai_settings_title"))
                .with_inner_size([520.0, 640.0])
                .with_min_inner_size([420.0, 420.0])
                .with_always_on_top();
            let mut saved = false;
            ctx.show_viewport_immediate(id, builder, |ui, _class| {
                saved = self.ai_settings.show(ui, &self.pet.cfg);
            });
            if saved {
                self.ai_settings.apply(&mut self.pet.cfg, &mut self.pet.config_path);
                let text = ui(self.pet.language()).get("ai_settings_saved").to_string();
                self.bubble.show(&text, 3.0, self.now());
            }
        }
    }
}

fn debug_log(line: String) {
    if std::env::var("CLAWD_DEBUG").is_ok() {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("clawd-debug.log")) {
            let _ = writeln!(f, "{line}");
        }
    }
}

fn draw_image_rotated(painter: &egui::Painter, texture: egui::TextureId, rect: Rect, angle_deg: f32, tint: Color32) {
    if angle_deg.abs() < 0.01 {
        painter.image(texture, rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
        return;
    }
    let center = rect.center();
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    let rotate = |p: Pos2| {
        let d = p - center;
        center + Vec2::new(d.x * cos - d.y * sin, d.x * sin + d.y * cos)
    };
    let mut mesh = egui::Mesh::with_texture(texture);
    mesh.add_rect_with_uv(rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
    for vertex in &mut mesh.vertices {
        vertex.pos = rotate(vertex.pos);
    }
    painter.add(egui::Shape::mesh(mesh));
}

impl eframe::App for ClawdApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        let now = self.now();
        if let Some(hwnd) = self.hwnd {
            platform::strip_outer_frame(hwnd);
        }
        self.ppp = ctx.pixels_per_point();
        self.cursor_global = platform::global_cursor();
        let screen = self.work_area(ctx);

        if let Some(rx) = &self.instance_rx
            && rx.try_recv().is_ok() {
                self.pet_visible = true;
                if let Some(tray) = &self.tray {
                    tray.set_show_checked(true);
                }
            }

        if let Some(rx) = &self.update_rx
            && let Ok(msg) = rx.try_recv() {
                self.bubble.show(&msg, 4.0, now);
                self.update_rx = None;
            }

        self.handle_tray_actions(ctx, now);

        // ---- input ----
        let mut events: Vec<PetEvent> = Vec::new();
        if self.pet_visible {
            let global_pos: Option<(f64, f64)> = self
                .cursor_global
                .map(|(x, y)| (x / self.ppp as f64, y / self.ppp as f64))
                .or_else(|| {
                    let pos = ctx.input(|i| i.pointer.interact_pos())?;
                    let win = self.last_window_pos?;
                    Some(((pos.x + win.x) as f64, (pos.y + win.y) as f64))
                });
            let primary_pressed = ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary));
            let primary_released = ctx.input(|i| i.pointer.button_released(egui::PointerButton::Primary));
            let double_clicked = ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary));
            let secondary_clicked = ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Secondary));
            if secondary_clicked {
                if let (Some(tray), Some(hwnd)) = (&self.tray, self.hwnd) {
                    tray.show_context(hwnd);
                }
            } else if double_clicked {
                self.open_chat();
            } else if primary_pressed {
                if let Some((gx, gy)) = global_pos {
                    self.pet.begin_press(gx, gy, now, &mut events);
                    debug_log(format!("press gx={gx:.0} gy={gy:.0} pet=({:.0},{:.0}) state={:?}", self.pet.x, self.pet.y, self.pet.state));
                }
            } else if primary_released {
                self.pet.release(now, screen, &mut events);
                debug_log(format!("release pet=({:.0},{:.0}) state={:?}", self.pet.x, self.pet.y, self.pet.state));
            } else if ctx.input(|i| i.pointer.primary_down()) && self.pet.is_dragging()
                && let Some((gx, gy)) = global_pos {
                    self.pet.pointer_move(gx, gy, now, screen, &mut events);
                    debug_log(format!("move gx={gx:.0} pet=({:.0},{:.0}) state={:?}", self.pet.x, self.pet.y, self.pet.state));
                }

            let tick_events = self.pet.tick(now, screen);
            events.extend(tick_events);

            while let Ok(reply) = self.ai_rx.try_recv() {
                self.pet.on_ai_finished(&reply.reply, &reply.error, &mut events);
            }

            if !self.greeted && now > 0.7 {
                self.greeted = true;
                self.pet.greet(&mut events);
            }
        }
        self.handle_pet_events(events, now);

        // ---- layout ----
        let win_w = (self.pet.sw as f32 + self.pet.margin as f32 * 2.0).max(280.0);
        let win_h = BUBBLE_AREA + self.pet.sh as f32 + self.pet.margin as f32 * 2.0;
        // Keep the whole window on screen: near an edge the pet sits off-center
        // inside it instead of the window hanging over the edge.
        let ideal_x = self.pet.x as f32 - (win_w - self.pet.sw as f32) / 2.0;
        let ideal_y = self.pet.y as f32 - (BUBBLE_AREA + self.pet.margin as f32);
        let left = screen.x as f32;
        let top = screen.y as f32;
        let max_x = (left + screen.w as f32 - screen.w.min(win_w as f64) as f32).max(left);
        let max_y = (top + screen.h as f32 - screen.h.min(win_h as f64) as f32).max(top);
        let window_x = ideal_x.clamp(left, max_x.max(left));
        let window_y = ideal_y.clamp(top, max_y.max(top));
        let pet_draw_x = self.pet.x as f32 - window_x;
        let pet_draw_y = self.pet.y as f32 - window_y;
        let window_pos = Pos2::new(window_x, window_y);
        let inner = Vec2::new(win_w, win_h);
        if self.last_inner_size != Some(inner) {
            self.last_inner_size = Some(inner);
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(inner));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(window_pos));
            self.last_window_pos = Some(window_pos);
        } else if self.last_window_pos.map(|p| (p - window_pos).length() > 0.25).unwrap_or(true) {
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(window_pos));
            self.last_window_pos = Some(window_pos);
        }

        // ---- click-through by pixel mask ----
        let passthrough = if !self.pet_visible || self.pet.cfg.get_bool("click_through") {
            true
        } else if self.pet.is_dragging() {
            false
        } else {
            match (self.cursor_window_pos(), &self.current) {
                (Some(pos), Some(frame)) => {
                    let ix = pos.x - pet_draw_x;
                    let iy = pos.y - (pet_draw_y + self.pet.hop_off as f32);
                    let over = ix >= 0.0
                        && iy >= 0.0
                        && (ix as u32) < frame.pixmap.width()
                        && (iy as u32) < frame.pixmap.height()
                        && frame.pixmap.pixel(ix as u32, iy as u32).map(|p| p.alpha() > 8).unwrap_or(false);
                    !over
                }
                _ => true,
            }
        };
        if self.last_passthrough != Some(passthrough) {
            self.last_passthrough = Some(passthrough);
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(passthrough));
            debug_log(format!(
                "passthrough={passthrough} cursor={:?} win={:?} pet=({:.0},{:.0}) hop={:.1}",
                self.cursor_window_pos(), self.last_window_pos, self.pet.x, self.pet.y, self.pet.hop_off
            ));
        }

        // ---- draw ----
        let painter = ui.painter().clone();
        if self.pet_visible {
            self.current_frame(ctx);
            let opacity = self.pet.cfg.get_f64("opacity").clamp(0.2, 1.0) as f32;
            let alpha = (255.0 * opacity) as u8;
            let pet_draw_y = pet_draw_y + self.pet.hop_off as f32;
            let pet_rect = Rect::from_min_size(Pos2::new(pet_draw_x, pet_draw_y), Vec2::new(self.pet.sw as f32, self.pet.sh as f32));
            let angle = self.pet.rotation_value() as f32;
            if let Some(current) = &self.current {
                draw_image_rotated(&painter, current.texture.id(), pet_rect, angle, Color32::from_white_alpha(alpha));
            }
            let offset = Vec2::new(pet_draw_x - self.pet.x as f32, pet_draw_y - self.pet.y as f32);
            let particles: Vec<_> = self.pet.particles.iter().map(|p| (p.kind, p.x as f32, p.y as f32, p.alpha)).collect();
            for (kind, px, py, pa) in particles {
                let tex = self.particle_texture(ctx, kind, self.pet.unit);
                let [tw, th] = tex.resolution();
                let size = Vec2::new(tw as f32, th as f32);
                let rect = Rect::from_min_size(Pos2::new(px, py - size.y) + offset, size);
                painter.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::from_white_alpha((pa as f32 * alpha as f32) as u8));
            }
            if self.bubble.visible(now) {
                let color = Color32::from_rgb(245, 245, 245);
                let galley = painter.layout(self.bubble.text.clone(), FontId::new(10.0, FontFamily::Proportional), color, bubble::MAX_TEXT_WIDTH);
                let text_w = galley.size().x.min(bubble::MAX_TEXT_WIDTH);
                let text_h = galley.size().y.min(bubble::MAX_TEXT_HEIGHT);
                // Same min/max clamping as BubbleWindow._resize_to_text in Python.
                let w = (text_w + bubble::PADDING_X * 2.0 + 6.0)
                    .clamp(70.0, bubble::MAX_TEXT_WIDTH + bubble::PADDING_X * 2.0 + 6.0);
                let h = (text_h + bubble::PADDING_Y * 2.0 + 4.0)
                    .clamp(36.0, bubble::MAX_TEXT_HEIGHT + bubble::PADDING_Y * 2.0 + 4.0);
                let (bx, by) = bubble::place(pet_draw_x, pet_draw_y, self.pet.sw as f32, self.pet.sh as f32, w, h, win_w, win_h);
                let rect = Rect::from_min_size(Pos2::new(bx, by), Vec2::new(w, h));
                painter.rect(
                    rect,
                    12,
                    Color32::from_rgba_unmultiplied(28, 28, 30, 235),
                    egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 45)),
                    egui::StrokeKind::Inside,
                );
                let text_rect = Rect::from_min_size(
                    Pos2::new(bx + bubble::PADDING_X, by + bubble::PADDING_Y + 2.0),
                    Vec2::new(w - bubble::PADDING_X * 2.0, h - bubble::PADDING_Y * 2.0 - 4.0),
                );
                painter.with_clip_rect(text_rect).galley(text_rect.min, galley, color);
            }
        }

        self.show_dialogs(ctx);
        ctx.request_repaint_after(Duration::from_millis(TICK_MS));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.pet.save_position();
    }
}

fn check_for_updates() -> String {
    let url = "https://api.github.com/repos/bmarcnhii1-max/clawd-botik/releases/latest";
    let result = ureq::get(url)
        .header("User-Agent", "clawd")
        .header("Accept", "application/vnd.github+json")
        .config()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .call();
    match result {
        Ok(mut response) => {
            let data: serde_json::Value = response.body_mut().read_json().unwrap_or_default();
            let tag = data.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").trim_start_matches('v').to_string();
            let current = current_version();
            if !tag.is_empty() && !current.is_empty() && tag != current {
                format!("Update available: {current} -> {tag}")
            } else {
                format!("Up to date: {}", if current.is_empty() { tag } else { current })
            }
        }
        Err(error) => format!("Update check failed: {error}"),
    }
}

fn current_version() -> String {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent() {
            candidates.push(dir.join("version.txt"));
        }
    candidates.push(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("version.txt"));
    for candidate in candidates {
        if let Ok(text) = std::fs::read_to_string(candidate) {
            return text.trim().trim_start_matches('v').to_string();
        }
    }
    String::new()
}

/// Claim the single-instance name. Returns None when another instance is
/// already running (after asking it to show itself), or a receiver of
/// "show" requests when this instance owns the name.
fn claim_instance() -> Option<Receiver<()>> {
    use interprocess::local_socket::{ConnectOptions, GenericNamespaced, ListenerOptions};
    use interprocess::local_socket::traits::Listener;
    use interprocess::local_socket::ToNsName;
    use std::io::Write;

    let instance_name = std::env::var("CLAWD_INSTANCE_NAME").unwrap_or_else(|_| SINGLE_INSTANCE_NAME.to_string());
    let name = instance_name.to_ns_name::<GenericNamespaced>().ok()?;
    if let Ok(mut stream) = ConnectOptions::new().name(name.clone()).connect_sync() {
        let _ = stream.write_all(b"show");
        return None;
    }
    let listener = ListenerOptions::new().name(name).create_sync().ok()?;
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        while let Ok(mut conn) = listener.accept() {
            let mut buf = [0u8; 8];
            use std::io::Read;
            let _ = conn.read(&mut buf);
            let _ = tx.send(());
        }
    });
    Some(rx)
}

fn install_panic_log() {
    let log_path = config::get_error_log_path(&config::get_config_path());
    std::panic::set_hook(Box::new(move |info| {
        use std::io::Write;
        if let Some(dir) = log_path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log_path) {
            let _ = writeln!(f, "panic: {info}");
        }
    }));
}

fn main() -> eframe::Result {
    install_panic_log();
    let instance_rx = claim_instance();
    if instance_rx.is_none() && std::env::args().len() <= 1 {
        // Another instance is running and was asked to show itself.
        return Ok(());
    }
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([300.0, 500.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_taskbar(false)
        .with_resizable(false)
        .with_has_shadow(false);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Clawd", options, Box::new(move |cc| Ok(Box::new(ClawdApp::new(cc, instance_rx)))))
}
