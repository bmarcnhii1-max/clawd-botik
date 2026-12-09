//! Port of pet_window.py - the pet's state machine, physics, particles and AI
//! pipeline, without any Qt. The app forwards input events and draws what the
//! pet reports; everything else lives here so it can be tested headless.

use std::path::PathBuf;

use rand::RngExt;
use serde_json::Value;

use crate::config::{Config, save_config};
use crate::i18n::ui;
use crate::phrases::{get_default_persona, get_phrases};
use crate::sprite::{FrameKey, PALETTES, SIZE_UNITS, sprite_size};

pub const HOP_GRAVITY: f64 = 3200.0;
pub const FLY_GRAVITY: f64 = 2600.0;
pub const WALK_SPEED: f64 = 8.0;
pub const EDGE_STEP: f64 = 10.0;

pub fn clamp(value: f64, low: f64, high: f64) -> f64 {
    if high < low {
        return low;
    }
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Screen {
    fn left(&self) -> f64 { self.x }
    fn top(&self) -> f64 { self.y }
    fn right(&self) -> f64 { self.x + self.w }
    fn bottom(&self) -> f64 { self.y + self.h }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetState {
    Idle,
    Walk,
    Sleep,
    Press,
    Drag,
    Fly,
    Pet,
    Eat,
    Dance,
    Yawn,
    Sneeze,
}

pub struct Touch {
    pub x0: f64,
    pub y0: f64,
    pub ox: f64,
    pub oy: f64,
    pub t0: f64,
    pub hist: Vec<(f64, f64, f64)>,
    pub anchor: f64,
    pub dir: i32,
    pub drag_vx: f64,
    pub sample_x: f64,
    pub shake_dir: i32,
    pub shake_hits: Vec<f64>,
}

pub struct Particle {
    pub kind: &'static str,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub life: f64,
    pub ttl: f64,
    pub alpha: f64,
}

/// Effects the pet asks the app to perform.
pub enum PetEvent {
    Say(String, f64),
    HideBubble,
    OpenChat,
    LanguageChanged,
    Notify(String),
    AiAsk(Vec<Value>, i64),
}

pub struct Pet {
    pub cfg: Config,
    pub config_path: PathBuf,

    pub x: f64,
    pub y: f64,
    pub unit: u32,
    pub sw: u32,
    pub sh: u32,
    pub margin: i32,
    pub color_index: usize,
    pub size_index: usize,

    pub state: PetState,
    pub hop_active: bool,
    pub hop_off: f64,
    hop_vy: f64,
    pub vx: f64,
    pub vy: f64,

    now: f64,
    last_tick: f64,
    pub last_interaction: f64,
    next_action: f64,
    next_blink: f64,
    blink_until: f64,
    next_z: f64,
    next_dream: f64,
    next_thought: f64,
    thought_out: bool,
    last_ai_reply: f64,
    pub look: i32,
    expr: Option<&'static str>,
    expr_until: f64,
    transient_start: f64,
    transient_until: f64,
    woke_at: Option<f64>,
    pet_started: f64,
    squash_until: f64,
    pub wave_until: f64,
    walk_target: f64,
    walk_in: bool,
    next_heart: f64,
    pub touch: Option<Touch>,
    last_tap: f64,
    tap_streak: Vec<f64>,
    lang_cooldown: f64,
    recent_taps: Vec<f64>,

    pub ai_history: Vec<Value>,
    pending_user: String,
    pub ai_inflight: bool,
    ai_queue: Vec<String>,
    ai_generation: u64,
    pending_generation: u64,
    process_queue_at: Option<f64>,

    pub particles: Vec<Particle>,
    pub visible: bool,
    pub frames_dirty: bool,
}

impl Pet {
    pub fn new(cfg: Config, config_path: PathBuf) -> Self {
        let ai_history = load_history(&cfg);
        let mut pet = Self {
            cfg,
            config_path,
            x: 0.0,
            y: 0.0,
            unit: 6,
            sw: 1,
            sh: 1,
            margin: 10,
            color_index: 0,
            size_index: 0,
            state: PetState::Idle,
            hop_active: false,
            hop_off: 0.0,
            hop_vy: 0.0,
            vx: 0.0,
            vy: 0.0,
            now: 0.0,
            last_tick: 0.0,
            last_interaction: 0.0,
            next_action: 4.0,
            next_blink: 2.0,
            blink_until: 0.0,
            next_z: 0.0,
            next_dream: 0.0,
            next_thought: 0.0,
            thought_out: false,
            last_ai_reply: 0.0,
            look: 0,
            expr: None,
            expr_until: 0.0,
            transient_start: 0.0,
            transient_until: 0.0,
            woke_at: None,
            pet_started: 0.0,
            squash_until: 0.0,
            wave_until: 0.0,
            walk_target: 0.0,
            walk_in: false,
            next_heart: 0.0,
            touch: None,
            last_tap: 0.0,
            tap_streak: Vec::new(),
            lang_cooldown: 0.0,
            recent_taps: Vec::new(),
            ai_history,
            pending_user: String::new(),
            ai_inflight: false,
            ai_queue: Vec::new(),
            ai_generation: 0,
            pending_generation: 0,
            process_queue_at: None,
            particles: Vec::new(),
            visible: false,
            frames_dirty: true,
        };
        pet.apply_metrics();
        pet.restore_position(0.0, 0.0, 1920.0, 1080.0);
        pet
    }

    pub fn apply_metrics(&mut self) {
        let size_val = self.cfg.get_i64("size");
        self.size_index = clamp(size_val as f64, 0.0, (SIZE_UNITS.len() - 1) as f64) as usize;
        let color_val = self.cfg.get_i64("color");
        self.color_index = clamp(color_val as f64, 0.0, (PALETTES.len() - 1) as f64) as usize;
        self.unit = SIZE_UNITS[self.size_index];
        let (sw, sh) = sprite_size(self.unit);
        self.sw = sw;
        self.sh = sh;
        self.margin = (sw.max(sh) as f64 * 0.25) as i32 + 4;
        self.frames_dirty = true;
    }

    pub fn bounds(&self, screen: Screen) -> (f64, f64, f64, f64) {
        (
            screen.left(),
            screen.right() - self.sw as f64 + 1.0,
            screen.top(),
            screen.bottom() - self.sh as f64 + 1.0,
        )
    }

    pub fn restore_position(&mut self, sx: f64, sy: f64, sw: f64, sh: f64) {
        let screen = Screen { x: sx, y: sy, w: sw, h: sh };
        let (min_x, max_x, min_y, max_y) = self.bounds(screen);
        let px = self.cfg.get("pos_x").and_then(Value::as_i64);
        let py = self.cfg.get("pos_y").and_then(Value::as_i64);
        match (px, py) {
            (Some(px), Some(py)) => {
                self.x = clamp(px as f64, min_x, max_x);
                self.y = clamp(py as f64, min_y, max_y);
            }
            _ => {
                self.x = max_x - self.unit as f64 * 3.0;
                self.y = max_y;
            }
        }
    }

    pub fn save_position(&mut self) {
        self.cfg.set("pos_x", Value::from(self.x as i64));
        self.cfg.set("pos_y", Value::from(self.y as i64));
        save_config(&self.cfg, &mut self.config_path);
    }

    fn adjust_affection(&mut self, delta: i64) -> i64 {
        let cur = self.cfg.get_i64("affection").clamp(0, 100);
        let nxt = (cur + delta).clamp(0, 100);
        if nxt != cur {
            self.cfg.set("affection", Value::from(nxt));
            save_config(&self.cfg, &mut self.config_path);
        }
        nxt
    }

    pub fn sleep_timeout(&self) -> i64 {
        self.cfg.get_i64("sleep_seconds").max(0)
    }

    pub fn start(&mut self, now: f64) {
        self.last_tick = now;
        self.now = now;
        self.visible = true;
    }

    pub fn tick(&mut self, now: f64, screen: Screen) -> Vec<PetEvent> {
        let dt = clamp(now - self.last_tick, 0.0, 0.05);
        self.last_tick = now;
        self.now = now;
        let mut events = Vec::new();
        if self.is_transient() {
            if now < self.transient_until {
                self.step_transient(now);
                self.step_particles(dt);
                self.clamp_to_screen(screen);
                if let Some(at) = self.process_queue_at
                    && now >= at {
                        self.process_queue_at = None;
                        self.process_ai_queue(&mut events);
                    }
                return events;
            }
            self.finish_transient(now);
        }
        if self.state == PetState::Press
            && let Some(touch) = &self.touch
                && now - touch.t0 >= 0.4 {
                    self.start_pet(now);
                }
        if self.state == PetState::Pet {
            if now >= self.next_heart {
                self.next_heart = now + 0.45;
                self.spawn_particle("heart");
            }
        } else if self.state == PetState::Fly {
            self.step_fly(dt, now, screen);
        } else if matches!(self.state, PetState::Idle | PetState::Walk | PetState::Sleep) {
            self.step_ground(dt, now, screen, &mut events);
        }
        self.step_hop(dt, now);
        self.step_particles(dt);
        if let Some(at) = self.process_queue_at
            && now >= at {
                self.process_queue_at = None;
                self.process_ai_queue(&mut events);
            }
        events
    }

    fn step_hop(&mut self, dt: f64, now: f64) {
        if !self.hop_active {
            return;
        }
        self.hop_off += self.hop_vy * dt;
        self.hop_vy += HOP_GRAVITY * dt;
        if self.hop_off >= 0.0 {
            self.hop_off = 0.0;
            self.hop_vy = 0.0;
            self.hop_active = false;
            self.squash_until = now + 0.1;
        }
    }

    fn start_fall(&mut self) {
        self.state = PetState::Fly;
        self.vx = 0.0;
        self.vy = 0.0;
    }

    fn step_ground(&mut self, dt: f64, now: f64, screen: Screen, events: &mut Vec<PetEvent>) {
        let (min_x, max_x, min_y, max_y) = self.bounds(screen);
        self.walk_in = false;
        if self.state != PetState::Walk {
            if self.x < min_x || self.x > max_x {
                let step = self.unit as f64 * EDGE_STEP * dt;
                if self.x < min_x {
                    self.x = min_x.min(self.x + step);
                    self.look = 1;
                } else {
                    self.x = max_x.max(self.x - step);
                    self.look = -1;
                }
                self.walk_in = true;
            } else {
                self.x = clamp(self.x, min_x, max_x);
            }
        }

        if self.cfg.get_bool("gravity") {
            if self.y < max_y - 0.5 && !self.hop_active {
                self.start_fall();
                return;
            }
            self.y = self.y.min(max_y);
        } else {
            self.y = clamp(self.y, min_y, max_y);
        }

        if self.state == PetState::Walk {
            let direction = if self.walk_target > self.x { 1.0 } else { -1.0 };
            self.look = direction as i32;
            self.x += direction * self.unit as f64 * WALK_SPEED * dt;
            let reached = (direction > 0.0 && self.x >= self.walk_target) || (direction < 0.0 && self.x <= self.walk_target);
            let hit_edge = (direction < 0.0 && self.x <= min_x) || (direction > 0.0 && self.x >= max_x);
            if reached || hit_edge {
                self.x = clamp(self.x, min_x, max_x);
                self.state = PetState::Idle;
                self.next_action = now + rand::rng().random_range(2.5..6.0);
                self.save_position();
            }
            return;
        }

        if self.state == PetState::Sleep {
            if now >= self.next_z {
                self.next_z = now + 1.6;
                self.spawn_particle("zzz");
            }
            if now >= self.next_dream {
                self.next_dream = now + rand::rng().random_range(24.0..42.0);
                self.dream(events);
            }
            return;
        }

        if now >= self.next_blink {
            self.blink_until = now + 0.13;
            self.next_blink = now + if rand::rng().random::<f64>() < 0.15 { 0.35 } else { rand::rng().random_range(2.0..5.5) };
        }

        let timeout = self.sleep_timeout();
        if timeout > 0
            && now - self.last_interaction > timeout as f64
            && !self.hop_active
            && !self.walk_in
            && !self.ai_inflight
        {
            self.state = PetState::Sleep;
            self.look = 0;
            self.next_z = now + 0.6;
            self.next_dream = now + rand::rng().random_range(10.0..18.0);
            events.push(PetEvent::HideBubble);
            return;
        }

        if now < self.next_action || self.hop_active || self.walk_in {
            return;
        }
        self.next_action = now + rand::rng().random_range(3.5..9.0);
        self.maybe_think_aloud(now, events);
        if self.maybe_playful(now, events) {
            return;
        }

        if !self.cfg.get_bool("wander") {
            self.look = *[-1, 0, 1].get(rand::rng().random_range(0..3)).unwrap_or(&0);
            return;
        }

        let roll = rand::rng().random::<f64>();
        if roll < 0.45 {
            let distance = rand::rng().random_range(10.0..35.0) * self.unit as f64 * if rand::rng().random::<bool>() { -1.0 } else { 1.0 };
            let target = clamp(self.x + distance, min_x, max_x);
            if (target - self.x).abs() > self.unit as f64 * 2.0 {
                self.walk_target = target;
                self.state = PetState::Walk;
            }
        } else if roll < 0.65 {
            self.look = *[-1, 0, 1].get(rand::rng().random_range(0..3)).unwrap_or(&0);
        } else if roll < 0.8 {
            self.say("idle", events);
        } else if roll < 0.92 {
            self.hop(self.unit as f64 * 50.0);
        } else {
            self.wave_until = now + 1.6;
        }
    }

    fn step_fly(&mut self, dt: f64, now: f64, screen: Screen) {
        let (min_x, max_x, min_y, max_y) = self.bounds(screen);
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        let gravity = self.cfg.get_bool("gravity");
        if gravity {
            self.vy += FLY_GRAVITY * dt;
            self.vx *= (-0.4 * dt).exp();
        } else {
            let friction = (-2.0 * dt).exp();
            self.vx *= friction;
            self.vy *= friction;
        }
        if self.x < min_x {
            self.x = min_x;
            self.vx = self.vx.abs() * 0.55;
            self.squash_until = now + 0.08;
        } else if self.x > max_x {
            self.x = max_x;
            self.vx = -self.vx.abs() * 0.55;
            self.squash_until = now + 0.08;
        }
        if self.y < min_y {
            self.y = min_y;
            self.vy = self.vy.abs() * 0.55;
        } else if self.y > max_y {
            self.y = max_y;
            if gravity && self.vy < 700.0 {
                self.land(now);
            } else {
                self.vy = -self.vy.abs() * 0.45;
                self.vx *= 0.8;
                self.squash_until = now + 0.1;
            }
        }
        if self.state == PetState::Fly && !gravity && self.vx.hypot(self.vy) < 60.0 {
            self.land(now);
        }
    }

    fn land(&mut self, now: f64) {
        self.state = PetState::Idle;
        self.vx = 0.0;
        self.vy = 0.0;
        self.squash_until = now + 0.14;
        self.next_action = now + rand::rng().random_range(2.0..5.0);
        self.save_position();
    }

    pub fn hop(&mut self, strength: f64) {
        if !matches!(self.state, PetState::Idle | PetState::Walk) {
            return;
        }
        self.hop_active = true;
        self.hop_vy = -strength;
        if self.hop_off > 0.0 {
            self.hop_off = 0.0;
        }
    }

    pub fn is_transient(&self) -> bool {
        matches!(self.state, PetState::Eat | PetState::Dance | PetState::Yawn | PetState::Sneeze)
    }

    /// Start a transient animation. Refuses while another one runs or during
    /// interactive states (press/drag/fly).
    pub fn start_transient(&mut self, state: PetState, seconds: f64) -> bool {
        if self.is_transient() || matches!(self.state, PetState::Press | PetState::Drag | PetState::Fly) {
            return false;
        }
        self.state = state;
        self.transient_start = self.now;
        self.transient_until = self.now + seconds.max(0.05);
        self.hop_active = false;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
        true
    }

    fn cancel_transient(&mut self) {
        if self.is_transient() {
            self.state = PetState::Idle;
        }
        self.transient_start = 0.0;
        self.transient_until = 0.0;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
    }

    fn finish_transient(&mut self, now: f64) {
        match self.state {
            PetState::Eat => {
                self.set_expr("happy", 2.0);
                self.spawn_particle("heart");
            }
            PetState::Dance => self.squash_until = now + 0.12,
            PetState::Yawn => self.set_expr("happy", 1.2),
            _ => {}
        }
        self.state = PetState::Idle;
        self.transient_start = 0.0;
        self.transient_until = 0.0;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
        self.next_action = now + rand::rng().random_range(2.5..5.0);
    }

    fn step_transient(&mut self, now: f64) {
        match self.state {
            PetState::Dance => {
                let phase = (now - self.transient_start) * std::f64::consts::TAU * 1.5;
                self.hop_off = phase.sin() * self.unit as f64 * 18.0;
                if now >= self.squash_until {
                    self.squash_until = now + 1.0 / 3.0;
                    self.spawn_particle("spark");
                }
            }
            PetState::Sneeze => {
                let half = self.transient_start + 0.3;
                if now >= half && self.squash_until < half {
                    self.squash_until = half;
                    self.spawn_particle("spark");
                }
            }
            PetState::Eat if now >= self.squash_until => {
                self.squash_until = now + 0.09;
                if self.particles.len() < 10 {
                    self.spawn_particle("crumb");
                }
            }
            PetState::Eat => {}
            _ => {}
        }
    }

    fn set_expr(&mut self, expr: &'static str, duration: f64) {
        self.expr = Some(expr);
        self.expr_until = self.now + duration;
    }

    fn start_pet(&mut self, now: f64) {
        self.state = PetState::Pet;
        self.pet_started = now;
        self.next_heart = now + 0.1;
    }

    fn stroke(&mut self, events: &mut Vec<PetEvent>) {
        self.spawn_particle("heart");
        self.adjust_affection(1);
        if rand::rng().random::<f64>() < 0.25 {
            self.say("pet", events);
        }
    }

    fn end_pet(&mut self, now: f64, events: &mut Vec<PetEvent>) {
        self.state = PetState::Idle;
        self.set_expr("happy", 2.2);
        self.next_action = now + rand::rng().random_range(3.0..6.0);
        self.adjust_affection(3);
        if now - self.pet_started > 8.0 {
            for _ in 0..3 {
                self.spawn_particle("heart");
            }
            self.say("love", events);
        } else if rand::rng().random::<f64>() < 0.6 {
            self.say("pet", events);
        }
    }

    fn tap(&mut self, now: f64, events: &mut Vec<PetEvent>) {
        self.tap_streak.retain(|t| now - t < 0.9);
        self.tap_streak.push(now);
        if self.tap_streak.len() >= 3 {
            self.tap_streak.clear();
            self.last_tap = 0.0;
            self.recent_taps.clear();
            events.push(PetEvent::OpenChat);
            return;
        }
        if now - self.last_tap < 0.32 {
            self.last_tap = 0.0;
            self.hop(self.unit as f64 * 80.0);
            self.set_expr("happy", 1.3);
            for _ in 0..3 {
                self.spawn_particle("spark");
            }
            if rand::rng().random::<f64>() < 0.4 {
                self.say("jump", events);
            }
            return;
        }
        self.last_tap = now;
        self.recent_taps.retain(|t| now - t < 2.5);
        self.recent_taps.push(now);
        if self.recent_taps.len() >= 6 {
            self.recent_taps.clear();
            self.set_expr("angry", 2.5);
            self.adjust_affection(-3);
            self.say("annoyed", events);
            return;
        }
        self.squash_until = now + 0.12;
        self.set_expr("surprised", 0.45);
        self.hop(self.unit as f64 * 40.0);
        if rand::rng().random::<f64>() < 0.35 {
            self.say("tap", events);
        }
    }

    pub fn language(&self) -> &'static str {
        match self.cfg.get_str("lang").as_str() {
            "en" => "en",
            "uk" => "uk",
            _ => "ru",
        }
    }

    pub fn set_language(&mut self, code: &str, announce: bool, events: &mut Vec<PetEvent>) {
        let code = match code {
            "ru" | "uk" | "en" => code,
            _ => "ru",
        };
        if code == self.language() {
            return;
        }
        self.cfg.set("lang", Value::from(code));
        save_config(&self.cfg, &mut self.config_path);
        let now = self.now;
        self.expr = Some("dizzy");
        self.expr_until = now + 1.4;
        for _ in 0..3 {
            self.spawn_particle("spark");
        }
        if announce {
            let text = ui(code).get("language_switched").to_string();
            events.push(PetEvent::Say(text, 2.6));
        }
        events.push(PetEvent::LanguageChanged);
    }

    fn toggle_language(&mut self, now: f64, events: &mut Vec<PetEvent>) {
        if now < self.lang_cooldown {
            return;
        }
        self.lang_cooldown = now + 1.5;
        self.last_interaction = now;
        let order = ["ru", "uk", "en"];
        let cur = order.iter().position(|c| *c == self.language()).unwrap_or(0);
        let next = order[(cur + 1) % order.len()];
        self.set_language(next, true, events);
    }

    fn note_shake(&mut self, dx: f64, now: f64, events: &mut Vec<PetEvent>) {
        if dx.abs() < 5.0 {
            return;
        }
        let direction = if dx > 0.0 { 1 } else { -1 };
        let trigger = {
            let Some(touch) = &mut self.touch else { return };
            let last = touch.shake_dir;
            let mut trigger = false;
            if last != 0 && direction != last {
                touch.shake_hits.retain(|t| now - t < 0.8);
                touch.shake_hits.push(now);
                if touch.shake_hits.len() >= 4 {
                    touch.shake_hits.clear();
                    trigger = true;
                }
            }
            touch.shake_dir = direction;
            trigger
        };
        if trigger {
            self.toggle_language(now, events);
        }
    }

    pub fn ask_ai(&mut self, text: &str, events: &mut Vec<PetEvent>) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let text: String = text.chars().take(1000).collect();
        if !crate::ai_client::ready(&self.cfg) {
            let phrases = get_phrases(self.language()).ai_off;
            let message = phrases[rand::rng().random_range(0..phrases.len())];
            if self.visible {
                events.push(PetEvent::Say(message.to_string(), 4.0));
            } else {
                events.push(PetEvent::Notify(message.to_string()));
            }
            return;
        }
        if self.state == PetState::Sleep {
            self.state = PetState::Idle;
            events.push(PetEvent::HideBubble);
        }
        self.last_interaction = self.now;
        if self.ai_inflight {
            if self.ai_queue.len() < 4 {
                self.ai_queue.push(text);
            }
            return;
        }
        self.dispatch_ai(&text, events);
    }

    fn maybe_think_aloud(&mut self, now: f64, events: &mut Vec<PetEvent>) {
        let interval = (self.cfg.get_f64("ai_thought_interval").max(40.0)).max(300.0);
        let interval = interval.max(300.0);
        if self.next_thought <= 0.0 {
            self.next_thought = now + rand::rng().random_range(interval * 0.5..interval * 0.75);
            return;
        }
        if now < self.next_thought {
            return;
        }
        self.next_thought = now + rand::rng().random_range(interval * 0.7..interval * 1.35);
        if self.state != PetState::Idle
            || !self.cfg.get_bool("ai_thoughts")
            || !self.visible
            || !crate::ai_client::ready(&self.cfg)
            || self.ai_inflight
            || !self.ai_queue.is_empty()
            || now - self.last_ai_reply < 600.0
        {
            return;
        }
        self.think_aloud(events);
    }

    fn think_aloud(&mut self, events: &mut Vec<PetEvent>) {
        let t = ui(self.language());
        self.ai_inflight = true;
        self.thought_out = true;
        self.pending_generation = self.ai_generation;
        self.pending_user.clear();
        self.last_interaction = self.now;
        let mut messages = vec![serde_json::json!({"role": "system", "content": self.persona()})];
        messages.extend(self.ai_history.iter().rev().take(6).rev().cloned());
        messages.push(serde_json::json!({"role": "user", "content": t.get("thought_prompt")}));
        events.push(PetEvent::AiAsk(messages, 90));
    }

    fn dispatch_ai(&mut self, text: &str, events: &mut Vec<PetEvent>) {
        self.ai_inflight = true;
        self.pending_generation = self.ai_generation;
        self.pending_user = text.to_string();
        self.set_expr("happy", 1.5);
        let thinking = ui(self.language()).get("thinking").to_string();
        let timeout = self.cfg.get_f64("ai_timeout");
        events.push(PetEvent::Say(thinking, timeout + 5.0));
        let mut messages = vec![serde_json::json!({"role": "system", "content": self.persona()})];
        messages.extend(self.ai_history.iter().rev().take(8).rev().cloned());
        messages.push(serde_json::json!({"role": "user", "content": text}));
        events.push(PetEvent::AiAsk(messages, self.cfg.get_i64("ai_max_tokens")));
    }

    fn process_ai_queue(&mut self, events: &mut Vec<PetEvent>) {
        if self.ai_inflight || self.ai_queue.is_empty() {
            return;
        }
        if !crate::ai_client::ready(&self.cfg) {
            self.ai_queue.clear();
            return;
        }
        let text = self.ai_queue.remove(0);
        self.dispatch_ai(&text, events);
    }

    pub fn persona(&self) -> String {
        let override_ = self.cfg.get_str("ai_persona_override");
        let override_ = override_.trim();
        if !override_.is_empty() {
            return override_.to_string();
        }
        let text = self.cfg.get_str("ai_persona");
        let text = text.trim();
        if text.is_empty() {
            get_default_persona(self.language()).to_string()
        } else {
            text.to_string()
        }
    }

    pub fn on_ai_finished(&mut self, reply: &str, error: &str, events: &mut Vec<PetEvent>) {
        self.ai_inflight = false;
        let thought = self.thought_out;
        self.thought_out = false;
        let stale = self.pending_generation != self.ai_generation;
        let t = ui(self.language());
        let visible = self.visible;
        if stale {
            self.pending_user.clear();
            if !self.ai_queue.is_empty() {
                self.process_queue_at = Some(self.now + 2.5);
            }
            return;
        }
        if reply.is_empty() {
            if thought {
                self.pending_user.clear();
                if !self.ai_queue.is_empty() {
                    self.process_queue_at = Some(self.now + 2.5);
                }
                return;
            }
            let err: String = if error.is_empty() { t.get("no_reply").to_string() } else { error.chars().take(140).collect() };
            let message = format!("{}{}", t.get("ai_prefix"), err);
            if visible {
                events.push(PetEvent::Say(message, 6.0));
            } else {
                events.push(PetEvent::Notify(message));
            }
        } else {
            self.last_ai_reply = self.now;
            let reply_short: String = reply.chars().take(400).collect();
            if thought {
                self.ai_history.push(serde_json::json!({"role": "assistant", "content": reply}));
                if self.ai_history.len() > 12 {
                    let excess = self.ai_history.len() - 12;
                    self.ai_history.drain(0..excess);
                }
                self.save_history();
            } else if !self.pending_user.is_empty() {
                let user = self.pending_user.clone();
                self.ai_history.push(serde_json::json!({"role": "user", "content": user}));
                self.ai_history.push(serde_json::json!({"role": "assistant", "content": reply}));
                if self.ai_history.len() > 12 {
                    let excess = self.ai_history.len() - 12;
                    self.ai_history.drain(0..excess);
                }
                self.save_history();
            }
            self.set_expr("happy", 2.0);
            self.spawn_particle("spark");
            if visible {
                let seconds = clamp(3.0 + reply.len() as f64 * 0.05, 3.0, 12.0);
                events.push(PetEvent::Say(reply_short, seconds));
            } else {
                events.push(PetEvent::Notify(reply_short));
            }
        }
        self.pending_user.clear();
        if !self.ai_queue.is_empty() {
            let delay = if reply.is_empty() { 2.5 } else { clamp(3.0 + reply.len() as f64 * 0.05, 2.5, 8.0) };
            self.process_queue_at = Some(self.now + delay);
        }
    }

    fn save_history(&mut self) {
        self.cfg.set("ai_history", Value::Array(self.ai_history.clone()));
        save_config(&self.cfg, &mut self.config_path);
    }

    pub fn clear_history(&mut self, events: &mut Vec<PetEvent>) {
        self.ai_generation += 1;
        self.ai_history.clear();
        self.pending_user.clear();
        self.ai_queue.clear();
        self.process_queue_at = None;
        self.cfg.set("ai_history", Value::Array(Vec::new()));
        save_config(&self.cfg, &mut self.config_path);
        self.set_expr("happy", 1.2);
        self.spawn_particle("spark");
        let text = ui(self.language()).get("history_cleared").to_string();
        events.push(PetEvent::Say(text, 2.5));
    }

    fn say(&mut self, category: &str, events: &mut Vec<PetEvent>) {
        if !self.cfg.get_bool("phrases") || self.ai_inflight {
            return;
        }
        let p = get_phrases(self.language());
        let options: &[&str] = match category {
            "hello" => p.hello,
            "idle" => p.idle,
            "tap" => p.tap,
            "annoyed" => p.annoyed,
            "pet" => p.pet,
            "drag" => p.drag,
            "throw" => p.throw,
            "dizzy" => p.dizzy,
            "wake" => p.wake,
            "jump" => p.jump,
            "ai_off" => p.ai_off,
            "eat" => p.eat,
            "dance" => p.dance,
            "yawn" => p.yawn,
            "sneeze" => p.sneeze,
            "love" => p.love,
            _ => &[],
        };
        if options.is_empty() {
            return;
        }
        let text = options[rand::rng().random_range(0..options.len())].to_string();
        let seconds = 2.0 + text.len() as f64 * 0.05;
        events.push(PetEvent::Say(text, seconds));
    }

    fn dream(&mut self, events: &mut Vec<PetEvent>) {
        if !self.cfg.get_bool("phrases") || self.ai_inflight {
            return;
        }
        let options = get_phrases(self.language()).dream;
        if options.is_empty() {
            return;
        }
        let text = options[rand::rng().random_range(0..options.len())].to_string();
        let seconds = clamp(4.0 + text.len() as f64 * 0.06, 4.5, 9.0);
        events.push(PetEvent::Say(text, seconds));
    }

    fn spawn_particle(&mut self, kind: &'static str) {
        if self.particles.len() >= 18 {
            return;
        }
        let mut rng = rand::rng();
        let unit = self.unit as f64;
        let (sx, sy, drift) = if kind == "zzz" {
            (self.x + self.sw as f64 * 0.72, self.y + self.hop_off + unit * 2.0, unit * 3.0)
        } else {
            (
                self.x + self.sw as f64 / 2.0 + rng.random_range(-(self.sw as f64) * 0.25..self.sw as f64 * 0.25),
                self.y + self.hop_off + unit * 2.0,
                rng.random_range(-16.0..16.0),
            )
        };
        let ttl = if kind == "zzz" { 1.6 } else { 1.1 };
        self.particles.push(Particle {
            kind,
            x: sx,
            y: sy,
            vx: drift / 1.1,
            vy: -rng.random_range(40.0..60.0),
            life: 0.0,
            ttl,
            alpha: 1.0,
        });
    }

    fn step_particles(&mut self, dt: f64) {
        for part in &mut self.particles {
            part.life += dt;
            part.x += part.vx * dt;
            part.y += part.vy * dt;
            part.vy *= (-1.5 * dt).exp();
            part.alpha = (1.0 - part.life / part.ttl).max(0.0);
        }
        self.particles.retain(|p| p.life < p.ttl);
    }

    pub fn compose(&self) -> FrameKey {
        let now = self.now;
        let mut eyes: &'static str = "open";
        let mut look = self.look;
        let mut arms: &'static str = "normal";
        let mut legs: &'static str = "stand";
        let mut squash = 0;
        let mut blush = false;
        let mut mouth: Option<&'static str> = None;
        let state = self.state;

        if matches!(state, PetState::Drag | PetState::Fly) {
            eyes = "surprised";
            arms = "up";
            legs = "dangle";
        } else if state == PetState::Pet {
            eyes = "happy";
            blush = true;
            squash = if ((now * 3.0) as i64) % 2 != 0 { 1 } else { 0 };
            look = 0;
        } else if state == PetState::Sleep {
            eyes = "sleep";
            arms = "tuck";
            legs = "tuck";
            look = 0;
        } else if state == PetState::Walk {
            legs = if ((now * 7.0) as i64) % 2 != 0 { "walk1" } else { "walk2" };
        } else if state == PetState::Press {
            squash = 1;
        }

        if self.is_transient() {
            let beat = ((now * 6.0) as i64) % 2 != 0;
            match state {
                PetState::Eat => {
                    mouth = Some("chew");
                    squash = if beat { 1 } else { 0 };
                }
                PetState::Dance => {
                    arms = if beat { "wave1" } else { "wave2" };
                    legs = if beat { "walk1" } else { "walk2" };
                }
                PetState::Yawn => {
                    mouth = Some("yawn");
                    squash = -1;
                    eyes = if now - self.transient_start < 0.6 { "sleep" } else { "open" };
                }
                PetState::Sneeze => {
                    if now - self.transient_start < 0.3 {
                        squash = -1;
                    } else {
                        eyes = "blink";
                    }
                }
                _ => {}
            }
        }

        if self.walk_in && state == PetState::Idle {
            legs = if ((now * 7.0) as i64) % 2 != 0 { "walk1" } else { "walk2" };
        }

        if matches!(state, PetState::Idle | PetState::Walk) && now < self.wave_until {
            arms = if ((now * 5.0) as i64) % 2 != 0 { "wave1" } else { "wave2" };
        }

        if self.hop_active && matches!(state, PetState::Idle | PetState::Walk) {
            legs = "dangle";
            if self.hop_vy < 0.0 {
                squash = -1;
                arms = "up";
            }
        }

        if now < self.expr_until
            && let Some(expr) = self.expr
                && state != PetState::Sleep {
                    eyes = expr;
                    if expr == "happy" {
                        blush = true;
                    }
                }
        if now < self.squash_until && squash == 0 {
            squash = 1;
        }
        if eyes == "open" && matches!(state, PetState::Idle | PetState::Walk) && now < self.blink_until {
            eyes = "blink";
        }
        if legs == "tuck" && squash != 0 {
            squash = 0;
        }
        if state == PetState::Idle && !self.hop_active && squash == 0 && now >= self.squash_until {
            squash = ((now * 1.2) as i64 % 2) as i32;
        }
        let quirk = if state == PetState::Idle && now % 4.0 < 0.15 { 1 } else { 0 };
        FrameKey::new(eyes, look, arms, legs, squash, blush, mouth).with_quirk(quirk)
    }

    pub fn rotation_value(&self) -> f64 {
        let now = self.now;
        if self.state == PetState::Fly {
            return clamp(self.vx / 45.0, -25.0, 25.0);
        }
        if self.expr == Some("dizzy") && now < self.expr_until {
            return (now * 10.0).sin() * 7.0;
        }
        if self.state == PetState::Drag
            && let Some(touch) = &self.touch
                && let Some(last) = touch.hist.last()
                    && now - last.0 < 0.08 {
                        return clamp(touch.drag_vx / 45.0, -18.0, 18.0);
                    }
        0.0
    }

    fn clamp_to_screen(&mut self, screen: Screen) {
        let (min_x, max_x, min_y, max_y) = self.bounds(screen);
        self.x = clamp(self.x, min_x, max_x);
        self.y = clamp(self.y, min_y, max_y);
    }

    pub fn apply_config(&mut self, screen: Screen) {
        let center_x = self.x + self.sw as f64 / 2.0;
        let center_y = self.y + self.sh as f64 / 2.0;
        self.apply_metrics();
        self.x = center_x - self.sw as f64 / 2.0;
        self.y = center_y - self.sh as f64 / 2.0;
        self.clamp_to_screen(screen);
    }

    // ---- input ----

    pub fn begin_press(&mut self, gx: f64, gy: f64, now: f64, events: &mut Vec<PetEvent>) {
        if self.is_transient() {
            self.cancel_transient();
        }
        let was_sleeping = self.state == PetState::Sleep;
        self.last_interaction = now;
        self.touch = Some(Touch {
            x0: gx,
            y0: gy,
            ox: gx - self.x,
            oy: gy - self.y,
            t0: now,
            hist: vec![(now, gx, gy)],
            anchor: gx,
            dir: 0,
            drag_vx: 0.0,
            sample_x: gx,
            shake_dir: 0,
            shake_hits: Vec::new(),
        });
        self.hop_active = false;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.state = PetState::Press;
        if was_sleeping {
            self.woke_at = Some(now);
            events.push(PetEvent::HideBubble);
            self.set_expr("surprised", 0.9);
            self.say("wake", events);
        }
    }

    pub fn pointer_move(&mut self, gx: f64, gy: f64, now: f64, screen: Screen, events: &mut Vec<PetEvent>) {
        let Some(touch) = &mut self.touch else { return };
        touch.hist.push((now, gx, gy));
        while touch.hist.len() > 2 && now - touch.hist[0].0 > 0.1 {
            touch.hist.remove(0);
        }
        let distance = (gx - touch.x0).hypot(gy - touch.y0);
        let dx_sample = gx - touch.sample_x;
        touch.sample_x = gx;
        if self.state == PetState::Press && distance > 8.0 {
            self.state = PetState::Drag;
            if rand::rng().random::<f64>() < 0.25 {
                self.say("drag", events);
            }
        }
        if self.state == PetState::Drag {
            if let Some(touch) = &self.touch {
                self.x = gx - touch.ox;
                self.y = gy - touch.oy;
            }
            self.clamp_to_screen(screen);
            if let Some(touch) = &mut self.touch {
                let (t0, x0, _) = touch.hist[0];
                if now - t0 > 0.005 {
                    touch.drag_vx = (gx - x0) / (now - t0);
                }
            }
            self.note_shake(dx_sample, now, events);
        } else if self.state == PetState::Pet {
            let mut stroked = false;
            if let Some(touch) = &mut self.touch {
                let dx = gx - touch.anchor;
                if dx.abs() > 12.0 {
                    let direction = if dx > 0.0 { 1 } else { -1 };
                    if touch.dir != 0 && direction != touch.dir {
                        stroked = true;
                    }
                    touch.dir = direction;
                    touch.anchor = gx;
                }
            }
            if stroked {
                self.stroke(events);
            }
        }
    }

    pub fn release(&mut self, now: f64, screen: Screen, events: &mut Vec<PetEvent>) {
        let woke_at = if self.state == PetState::Press {
            self.woke_at.take()
        } else {
            self.woke_at = None;
            None
        };
        let touch = self.touch.take();
        self.last_interaction = now;
        let Some(touch) = touch else { return };
        match self.state {
            PetState::Drag => self.release_drag(touch, now, screen, events),
            PetState::Pet => self.end_pet(now, events),
            PetState::Press => {
                self.state = PetState::Idle;
                if let Some(t) = woke_at
                    && now - t < 1.0 {
                        if self.start_transient(PetState::Yawn, 1.2) {
                            self.say("yawn", events);
                        }
                    } else {
                        self.tap(now, events);
                    }
            }
            _ => {}
        }
    }

    fn release_drag(&mut self, touch: Touch, now: f64, screen: Screen, events: &mut Vec<PetEvent>) {
        let mut vx = 0.0;
        let mut vy = 0.0;
        if touch.hist.len() >= 2 {
            let (t1, x1, y1) = *touch.hist.last().unwrap();
            let recent: Vec<_> = touch.hist.iter().filter(|h| t1 - h.0 <= 0.12).cloned().collect();
            if recent.len() >= 2 {
                let (t0, x0, y0) = recent[0];
                if t1 - t0 > 0.005 && now - t1 < 0.12 {
                    vx = (x1 - x0) / (t1 - t0);
                    vy = (y1 - y0) / (t1 - t0);
                }
            }
        }
        let limit = 6000.0;
        vx = clamp(vx, -limit, limit);
        vy = clamp(vy, -limit, limit);
        let speed = vx.hypot(vy);
        let (_min_x, _max_x, _min_y, max_y) = self.bounds(screen);
        if speed > 700.0 {
            self.state = PetState::Fly;
            self.vx = vx;
            self.vy = vy;
            if speed > 2500.0 {
                self.say("throw", events);
            }
        } else if self.cfg.get_bool("gravity") && self.y < max_y - 1.0 {
            self.state = PetState::Fly;
            self.vx = vx;
            self.vy = vy;
        } else {
            self.state = PetState::Idle;
            self.squash_until = now + 0.12;
            self.next_action = now + rand::rng().random_range(2.0..5.0);
            self.save_position();
        }
    }

    pub fn feed(&mut self, events: &mut Vec<PetEvent>) {
        if self.start_transient(PetState::Eat, 2.2) {
            self.spawn_particle("candy");
            if let Some(p) = self.particles.last_mut()
                && p.kind == "candy" {
                    let unit = self.unit as f64;
                    p.x = self.x + self.sw as f64 / 2.0;
                    p.y = self.y + self.hop_off - unit * 2.0;
                    p.vx = 0.0;
                    p.vy = 120.0;
                    p.ttl = 0.9;
                }
            self.say("eat", events);
        }
    }

    pub fn dance(&mut self, events: &mut Vec<PetEvent>) {
        if self.start_transient(PetState::Dance, 3.0) {
            self.say("dance", events);
        }
    }

    fn maybe_playful(&mut self, now: f64, events: &mut Vec<PetEvent>) -> bool {
        let _ = now;
        if !self.cfg.get_bool("playful") {
            return false;
        }
        let roll = rand::rng().random::<f64>();
        if roll < 0.072 {
            self.dance(events);
            self.state == PetState::Dance
        } else if roll < 0.12 {
            let started = self.start_transient(PetState::Sneeze, 0.6);
            if started {
                self.say("sneeze", events);
            }
            started
        } else {
            false
        }
    }

    pub fn greet(&mut self, events: &mut Vec<PetEvent>) {
        self.hop(self.unit as f64 * 55.0);
        self.say("hello", events);
    }

    pub fn sleep_now(&mut self, events: &mut Vec<PetEvent>) {
        self.state = PetState::Sleep;
        self.transient_start = 0.0;
        self.transient_until = 0.0;
        self.hop_active = false;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
        self.last_interaction = 0.0;
        self.next_z = self.now + 0.6;
        self.next_dream = self.now + rand::rng().random_range(10.0..18.0);
        self.dream(events);
    }

    pub fn is_dragging(&self) -> bool {
        matches!(self.state, PetState::Drag | PetState::Press)
    }
}

fn load_history(cfg: &Config) -> Vec<Value> {
    let Some(Value::Array(items)) = cfg.get("ai_history") else {
        return Vec::new();
    };
    let start = items.len().saturating_sub(12);
    let mut history = Vec::new();
    for item in &items[start..] {
        let Value::Object(obj) = item else { continue };
        let role = obj.get("role").and_then(Value::as_str).unwrap_or("");
        let content = obj.get("content").and_then(Value::as_str).unwrap_or("");
        if (role == "user" || role == "assistant") && !content.trim().is_empty() {
            let mut m = serde_json::Map::new();
            m.insert("role".into(), Value::from(role));
            m.insert("content".into(), Value::from(content.chars().take(1000).collect::<String>()));
            history.push(Value::Object(m));
        }
    }
    history
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_handles_inverted_bounds() {
        assert_eq!(clamp(5.0, 10.0, 2.0), 10.0);
        assert_eq!(clamp(1.0, 2.0, 10.0), 2.0);
        assert_eq!(clamp(20.0, 2.0, 10.0), 10.0);
        assert_eq!(clamp(5.0, 2.0, 10.0), 5.0);
    }

    #[test]
    fn bounds_follow_sprite_size() {
        let mut cfg = Config::default();
        cfg.set("size", Value::from(1));
        let pet = Pet::new(cfg, PathBuf::from("cfg.json"));
        let screen = Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };
        let (min_x, max_x, min_y, max_y) = pet.bounds(screen);
        assert_eq!(min_x, 0.0);
        assert_eq!(max_x, 1920.0 - pet.sw as f64 + 1.0);
        assert_eq!(min_y, 0.0);
        assert_eq!(max_y, 1080.0 - pet.sh as f64 + 1.0);
    }

    #[test]
    fn compose_has_expected_shapes() {
        let mut cfg = Config::default();
        cfg.set("size", Value::from(0));
        let mut pet = Pet::new(cfg, PathBuf::from("cfg.json"));
        pet.start(0.0);
        let key = pet.compose();
        assert_eq!(key.eyes, "open");
        pet.state = PetState::Sleep;
        let key = pet.compose();
        assert_eq!(key.eyes, "sleep");
        assert_eq!(key.legs, "tuck");
    }

    fn test_pet() -> Pet {
        let cfg = Config::default();
        let mut pet = Pet::new(cfg, PathBuf::from("cfg.json"));
        pet.start(0.0);
        pet
    }

    fn test_screen() -> Screen {
        Screen { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 }
    }

    #[test]
    fn transient_times_out_to_idle() {
        let mut pet = test_pet();
        pet.now = 10.0;
        assert!(pet.start_transient(PetState::Eat, 0.5));
        assert!(pet.is_transient());
        pet.tick(10.2, test_screen());
        assert_eq!(pet.state, PetState::Eat);
        pet.tick(10.7, test_screen());
        assert_eq!(pet.state, PetState::Idle);
        assert!(!pet.is_transient());
    }

    #[test]
    fn press_cancels_transient() {
        let mut pet = test_pet();
        pet.now = 10.0;
        pet.start_transient(PetState::Eat, 5.0);
        let mut ev = Vec::new();
        pet.begin_press(500.0, 400.0, 10.1, &mut ev);
        assert_eq!(pet.state, PetState::Press);
        assert!(!pet.is_transient());
    }

    #[test]
    fn wander_paused_during_transient() {
        let mut pet = test_pet();
        pet.cfg.set("wander", Value::from(true));
        pet.now = 10.0;
        pet.next_action = 0.0;
        pet.start_transient(PetState::Dance, 5.0);
        for t in 1..30 {
            pet.tick(10.0 + t as f64 * 0.1, test_screen());
        }
        assert_eq!(pet.state, PetState::Dance);
    }

    #[test]
    fn feed_starts_eat_with_candy_and_heart() {
        let mut pet = test_pet();
        pet.cfg.set("phrases", Value::from(true));
        pet.now = 10.0;
        let mut ev = Vec::new();
        pet.feed(&mut ev);
        assert_eq!(pet.state, PetState::Eat);
        assert!(ev.iter().any(|e| matches!(e, PetEvent::Say(..))), "eat phrase expected");
        pet.tick(10.05, test_screen());
        assert!(pet.particles.iter().any(|p| p.kind == "candy"), "candy expected");
        // Eat runs 2.2 s; heart spawns in finish_transient, check right after it ends.
        let mut done = false;
        for t in 1..60 {
            pet.tick(10.0 + t as f64 * 0.1, test_screen());
            if pet.state == PetState::Idle {
                done = true;
                break;
            }
        }
        assert!(done, "eat should finish to idle");
        assert!(pet.particles.iter().any(|p| p.kind == "heart"), "heart at the end");
    }

    #[test]
    fn feed_ignored_while_eating_or_dragging() {
        let mut pet = test_pet();
        pet.now = 10.0;
        let mut ev = Vec::new();
        pet.feed(&mut ev);
        let end = pet.transient_until;
        pet.feed(&mut ev);
        assert_eq!(pet.transient_until, end, "second feed must not extend the state");
        pet.cancel_transient();
        pet.state = PetState::Drag;
        pet.feed(&mut ev);
        assert_eq!(pet.state, PetState::Drag);
    }

    #[test]
    fn dance_bounces_hop_off() {
        let mut pet = test_pet();
        pet.now = 10.0;
        let mut ev = Vec::new();
        pet.dance(&mut ev);
        assert_eq!(pet.state, PetState::Dance);
        pet.tick(10.1, test_screen());
        let h1 = pet.hop_off;
        pet.tick(10.4, test_screen());
        assert_ne!(h1, pet.hop_off, "hop offset must follow the dance sine");
        assert!(!pet.hop_active, "dance owns hop_off, hop physics stays off");
    }

    #[test]
    fn dance_finish_resets_hop_off() {
        let mut pet = test_pet();
        pet.now = 10.0;
        let mut ev = Vec::new();
        pet.dance(&mut ev);
        for t in 1..70 {
            pet.tick(10.0 + t as f64 * 0.05, test_screen());
        }
        assert!(!pet.is_transient());
        assert_eq!(pet.hop_off, 0.0, "dance sine residue must not leak into idle");
    }

    #[test]
    fn sleep_now_mid_dance_resets_hop_off() {
        let mut pet = test_pet();
        pet.now = 10.0;
        let mut ev = Vec::new();
        pet.dance(&mut ev);
        pet.tick(10.2, test_screen());
        assert_ne!(pet.hop_off, 0.0, "mid-dance offset expected");
        pet.sleep_now(&mut ev);
        assert_eq!(pet.state, PetState::Sleep);
        assert_eq!(pet.hop_off, 0.0);
    }

    #[test]
    fn playful_off_never_triggers_dance() {
        let mut pet = test_pet();
        pet.cfg.set("playful", Value::from(false));
        pet.cfg.set("wander", Value::from(false));
        pet.now = 10.0;
        for t in 1..200 {
            pet.next_action = 0.0;
            pet.tick(10.0 + t as f64 * 0.05, test_screen());
            assert!(!matches!(pet.state, PetState::Dance | PetState::Sneeze));
        }
    }

    #[test]
    fn wake_tap_yawns_once() {
        let mut pet = test_pet();
        pet.now = 10.0;
        pet.state = PetState::Sleep;
        let mut ev = Vec::new();
        pet.begin_press(500.0, 400.0, 10.0, &mut ev);
        pet.release(10.1, test_screen(), &mut ev);
        assert_eq!(pet.state, PetState::Yawn);
        pet.tick(11.5, test_screen());
        assert_eq!(pet.state, PetState::Idle);
        pet.begin_press(500.0, 400.0, 11.6, &mut ev);
        pet.release(11.65, test_screen(), &mut ev);
        assert_ne!(pet.state, PetState::Yawn);
    }

    #[test]
    fn drag_cancels_yawn() {
        let mut pet = test_pet();
        pet.now = 10.0;
        pet.state = PetState::Sleep;
        let mut ev = Vec::new();
        pet.begin_press(500.0, 400.0, 10.0, &mut ev);
        pet.release(10.1, test_screen(), &mut ev);
        assert_eq!(pet.state, PetState::Yawn);
        pet.begin_press(510.0, 400.0, 10.2, &mut ev);
        assert_eq!(pet.state, PetState::Press);
    }

    #[test]
    fn long_petting_says_love() {
        let mut pet = test_pet();
        pet.cfg.set("phrases", Value::from(true));
        pet.now = 100.0;
        pet.state = PetState::Pet;
        pet.pet_started = 91.0;
        let mut ev = Vec::new();
        pet.end_pet(100.0, &mut ev);
        let love = get_phrases("ru").love;
        assert!(ev.iter().any(|e| matches!(e, PetEvent::Say(t, _) if love.contains(&t.as_str()))));
        assert!(pet.particles.iter().filter(|p| p.kind == "heart").count() >= 3);
    }

    #[test]
    fn idle_breathing_alternates_squash() {
        let mut pet = test_pet();
        pet.state = PetState::Idle;
        pet.hop_active = false;
        pet.squash_until = 0.0;
        pet.now = 10.0 / 1.2;
        let a = pet.compose().squash;
        pet.now = 11.0 / 1.2;
        let b = pet.compose().squash;
        assert_eq!(a, 0);
        assert_eq!(b, 1);
        pet.state = PetState::Press;
        pet.now = 10.0 / 1.2;
        assert_eq!(pet.compose().squash, 1);
    }

    #[test]
    fn idle_quirk_twitches_periodically() {
        let mut pet = test_pet();
        pet.state = PetState::Idle;
        pet.hop_active = false;
        pet.squash_until = 0.0;
        pet.now = 1.0;
        assert_eq!(pet.compose().quirk, 0);
        pet.now = 4.1;
        assert_eq!(pet.compose().quirk, 1);
    }

    #[test]
    fn sneeze_is_brief() {
        let mut pet = test_pet();
        pet.now = 10.0;
        assert!(pet.start_transient(PetState::Sneeze, 0.6));
        pet.tick(10.7, test_screen());
        assert_eq!(pet.state, PetState::Idle);
    }
}
