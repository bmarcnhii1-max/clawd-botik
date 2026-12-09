//! Port of bubble.py - speech bubble drawn with egui (same constants and clamping).

pub const PADDING_X: f32 = 12.0;
pub const PADDING_Y: f32 = 8.0;
pub const MAX_TEXT_WIDTH: f32 = 260.0;
pub const MAX_TEXT_HEIGHT: f32 = 300.0;

pub struct Bubble {
    pub text: String,
    pub until: f64,
}

impl Bubble {
    pub fn new() -> Self {
        Self { text: String::new(), until: 0.0 }
    }

    pub fn show(&mut self, text: &str, seconds: f64, now: f64) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        self.text = text.chars().take(2000).collect();
        let delay = if seconds.is_finite() { seconds } else { 3.5 };
        self.until = now + delay.max(0.8);
    }

    pub fn hide(&mut self) {
        self.text.clear();
        self.until = 0.0;
    }

    pub fn visible(&self, now: f64) -> bool {
        !self.text.is_empty() && now < self.until
    }
}

impl Default for Bubble {
    fn default() -> Self {
        Self::new()
    }
}

pub fn clamp(value: f32, low: f32, high: f32) -> f32 {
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

/// Place the bubble near the pet inside the window, preferring above.
#[allow(clippy::too_many_arguments)] // mirrors place_near(pet_rect, screen_rect) geometry inputs
pub fn place(
    pet_x: f32,
    pet_y: f32,
    pet_w: f32,
    pet_h: f32,
    bubble_w: f32,
    bubble_h: f32,
    win_w: f32,
    win_h: f32,
) -> (f32, f32) {
    let mut x = pet_x + pet_w / 2.0 - bubble_w / 2.0;
    let mut y = pet_y - bubble_h - 6.0;
    if y < 4.0 {
        y = pet_y + pet_h + 6.0;
    }
    x = clamp(x, 4.0, win_w - bubble_w - 4.0);
    y = clamp(y, 4.0, win_h - bubble_h - 4.0);
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_ports_python() {
        assert_eq!(clamp(5.0, 10.0, 2.0), 10.0);
        assert_eq!(clamp(-1.0, 0.0, 10.0), 0.0);
        assert_eq!(clamp(11.0, 0.0, 10.0), 10.0);
    }

    #[test]
    fn bubble_lifecycle() {
        let mut b = Bubble::new();
        assert!(!b.visible(0.0));
        b.show("hello", 3.5, 10.0);
        assert!(b.visible(10.0));
        assert!(!b.visible(14.0));
        b.hide();
        assert!(!b.visible(10.5));
    }
}
