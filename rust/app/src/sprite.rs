//! Port of sprite.py - palettes, frame keys and procedural pixel rendering.
//! QPainter is replaced by tiny-skia (same primitives: ellipse, rounded rect,
//! stroked arcs and lines, clip masks, rotation).

use tiny_skia::{
    FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Stroke, Transform,
};

pub const GRID_W: i32 = 18;
pub const GRID_H: i32 = 13;
pub const SIZE_UNITS: [u32; 4] = [6, 8, 10, 12];
pub const OMNOM_INDEX: usize = 6;

pub struct Palette {
    pub name: &'static str,
    pub body: u32,
    pub eye: u32,
}

pub static PALETTES: [Palette; 9] = [
    Palette { name: "Claude", body: 0xFFD97757, eye: 0xFF1A1A1A },
    Palette { name: "Мятный", body: 0xFF4FBF98, eye: 0xFF12241D },
    Palette { name: "Лавандовый", body: 0xFF9B8AEE, eye: 0xFF1B1631 },
    Palette { name: "Небесный", body: 0xFF4FA8E8, eye: 0xFF0E1C29 },
    Palette { name: "Розовый", body: 0xFFEE85AE, eye: 0xFF2A1220 },
    Palette { name: "Графит", body: 0xFF5E6670, eye: 0xFFF2F2F2 },
    Palette { name: "Om Nom", body: 0xFF58B368, eye: 0xFF2B1B12 },
    Palette { name: "Зимний", body: 0xFF7FB3D5, eye: 0xFF1A2E3B },
    Palette { name: "Лунный", body: 0xFF3A445E, eye: 0xFFE8ECF5 },
];

pub const HEART_COLOR: u32 = 0xFFFF5C7A;
pub const ZZZ_COLOR: u32 = 0xFF8FA3BF;
pub const SPARK_COLOR: u32 = 0xFFFFC94D;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FrameKey {
    pub eyes: &'static str,
    pub look: i32,
    pub arms: &'static str,
    pub legs: &'static str,
    pub squash: i32,
    pub blush: bool,
    pub mouth: Option<&'static str>,
    pub quirk: i32,
}

impl FrameKey {
    pub fn new(eyes: &'static str, look: i32, arms: &'static str, legs: &'static str, squash: i32, blush: bool, mouth: Option<&'static str>) -> Self {
        Self { eyes, look, arms, legs, squash, blush, mouth, quirk: 0 }
    }

    pub fn with_quirk(mut self, quirk: i32) -> Self {
        self.quirk = quirk;
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BodyShape {
    Claw,
    OmNom,
}

pub fn mix_color(a: u32, b: u32, t: f32) -> u32 {
    let mut out: u32 = 0xFF00_0000;
    for shift in [16u32, 8, 0] {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        let v = (ca + (cb - ca) * t) as u32 & 0xFF;
        out |= v << shift;
    }
    out
}

pub fn palette(index: usize) -> &'static Palette {
    &PALETTES[index % PALETTES.len()]
}

pub fn body_shape(index: usize) -> BodyShape {
    if index % PALETTES.len() == OMNOM_INDEX { BodyShape::OmNom } else { BodyShape::Claw }
}

pub fn sprite_size(unit: u32) -> (u32, u32) {
    (GRID_W as u32 * unit, GRID_H as u32 * unit)
}

fn color(argb: u32) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(
        ((argb >> 16) & 0xFF) as u8,
        ((argb >> 8) & 0xFF) as u8,
        (argb & 0xFF) as u8,
        ((argb >> 24) & 0xFF) as u8,
    )
}

fn solid(argb: u32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color(argb));
    paint.anti_alias = true;
    paint
}

fn round_stroke(width: f32) -> Stroke {
    Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() }
}

fn ellipse_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    const K: f32 = 0.552_284_8;
    let mut pb = PathBuilder::new();
    pb.move_to(cx, cy - ry);
    pb.cubic_to(cx + rx * K, cy - ry, cx + rx, cy - ry * K, cx + rx, cy);
    pb.cubic_to(cx + rx, cy + ry * K, cx + rx * K, cy + ry, cx, cy + ry);
    pb.cubic_to(cx - rx * K, cy + ry, cx - rx, cy + ry * K, cx - rx, cy);
    pb.cubic_to(cx - rx, cy - ry * K, cx - rx * K, cy - ry, cx, cy - ry);
    pb.close();
    pb.finish()
}

fn round_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    const K: f32 = 0.552_284_8;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + r * K, y, x + w, y + r - r * K, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + r * K, x + w - r + r * K, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - r * K, y + h, x, y + h - r + r * K, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - r * K, x + r - r * K, y, x + r, y);
    pb.close();
    pb.finish()
}

fn arc_points(cx: f32, cy: f32, rx: f32, ry: f32, start_deg: f32, span_deg: f32) -> Vec<(f32, f32)> {
    let steps = 24;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = (start_deg + span_deg * i as f32 / steps as f32).to_radians();
        pts.push((cx + rx * a.cos(), cy - ry * a.sin()));
    }
    pts
}

fn polyline_path(points: &[(f32, f32)]) -> Option<Path> {
    let mut pb = PathBuilder::new();
    let (x0, y0) = *points.first()?;
    pb.move_to(x0, y0);
    for (x, y) in &points[1..] {
        pb.line_to(*x, *y);
    }
    pb.finish()
}

struct Canvas {
    pixmap: Pixmap,
}

impl Canvas {
    fn new(w: u32, h: u32) -> Self {
        Self { pixmap: Pixmap::new(w.max(1), h.max(1)).expect("pixmap") }
    }

    fn fill(&mut self, path: &Path, paint: &Paint, transform: Transform, mask: Option<&Mask>) {
        self.pixmap.fill_path(path, paint, FillRule::Winding, transform, mask);
    }

    fn stroke(&mut self, path: &Path, argb: u32, width: f32) {
        self.pixmap.stroke_path(path, &solid(argb), &round_stroke(width), Transform::identity(), None);
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, argb: u32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let path = PathBuilder::from_rect(tiny_skia::Rect::from_xywh(x, y, w, h).expect("rect"));
        self.fill(&path, &solid(argb), Transform::identity(), None);
    }
}

pub fn render_frame(key: FrameKey, unit: u32, body_color: u32, eye_color: u32, shape: BodyShape) -> Pixmap {
    match shape {
        BodyShape::OmNom => render_omnom_frame(key, unit, body_color),
        BodyShape::Claw => render_claw_frame(key, unit, body_color, eye_color),
    }
}

fn render_claw_frame(key: FrameKey, unit: u32, body_color: u32, eye_color: u32) -> Pixmap {
    let FrameKey { eyes, look, arms, legs, squash, blush, mouth, quirk } = key;
    let blush_color = mix_color(body_color, 0xFFFF4F79, 0.5);
    let (width, height) = sprite_size(unit);
    let mut canvas = Canvas::new(width, height);
    let u = unit as f32;

    let px = |canvas: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, c: u32| {
        canvas.rect(x0 * u, y0 * u, (x1 - x0) * u, (y1 - y0) * u, c);
    };

    let (mut left, mut right, mut top) = (3, 15, 3);
    let mut bottom = 10;
    if squash > 0 {
        left = 2;
        right = 16;
        top = 5;
    } else if squash < 0 {
        left = 4;
        right = 14;
        top = 2;
    }
    if legs == "tuck" {
        top += 1;
        bottom += 1;
    }

    let heights: [i32; 4] = match legs {
        "walk1" => [1, 2, 1, 2],
        "walk2" => [2, 1, 2, 1],
        "dangle" => [3, 3, 3, 3],
        "tuck" => [1, 1, 1, 1],
        _ => [2, 2, 2, 2],
    };
    for (col, leg_height) in [left + 1, left + 3, right - 4, right - 2].into_iter().zip(heights) {
        px(&mut canvas, col as f32, bottom as f32, (col + 1) as f32, (bottom + leg_height) as f32, body_color);
    }

    let arm = |canvas: &mut Canvas, side: i32, style: &str| {
        if style == "up" {
            if side < 0 {
                px(canvas, (left - 2) as f32, (top - 1) as f32, (left - 1) as f32, (top + 3) as f32, body_color);
                px(canvas, (left - 1) as f32, (top + 2) as f32, left as f32, (top + 3) as f32, body_color);
            } else {
                px(canvas, (right + 1) as f32, (top - 1) as f32, (right + 2) as f32, (top + 3) as f32, body_color);
                px(canvas, right as f32, (top + 2) as f32, (right + 1) as f32, (top + 3) as f32, body_color);
            }
        } else if style == "tuck" {
            if side < 0 {
                px(canvas, (left - 1) as f32, (top + 3) as f32, left as f32, (top + 5) as f32, body_color);
            } else {
                px(canvas, right as f32, (top + 3) as f32, (right + 1) as f32, (top + 5) as f32, body_color);
            }
        } else if side < 0 {
            px(canvas, (left - 2) as f32, (top + 3 - quirk) as f32, left as f32, (top + 5 - quirk) as f32, body_color);
        } else {
            px(canvas, right as f32, (top + 3 - quirk) as f32, (right + 2) as f32, (top + 5 - quirk) as f32, body_color);
        }
    };

    let (mut left_arm, mut right_arm) = (arms, arms);
    if arms == "wave1" {
        left_arm = "up";
        right_arm = "normal";
    } else if arms == "wave2" {
        left_arm = "normal";
        right_arm = "up";
    }
    arm(&mut canvas, -1, left_arm);
    arm(&mut canvas, 1, right_arm);

    px(&mut canvas, left as f32, top as f32, right as f32, bottom as f32, body_color);

    let ey = top + 2;
    for (side, cx) in [(-1, left + 3 + look), (1, right - 4 + look)] {
        match eyes {
            "blink" => px(&mut canvas, cx as f32, (ey + 1) as f32, (cx + 1) as f32, (ey + 2) as f32, eye_color),
            "happy" => {
                px(&mut canvas, (cx - 1) as f32, (ey + 1) as f32, cx as f32, (ey + 2) as f32, eye_color);
                px(&mut canvas, cx as f32, ey as f32, (cx + 1) as f32, (ey + 1) as f32, eye_color);
                px(&mut canvas, (cx + 1) as f32, (ey + 1) as f32, (cx + 2) as f32, (ey + 2) as f32, eye_color);
            }
            "surprised" => px(&mut canvas, cx as f32, (ey - 1) as f32, (cx + 1) as f32, (ey + 2) as f32, eye_color),
            "dizzy" => {
                for (dx, dy) in [(-1, -1), (1, -1), (0, 0), (-1, 1), (1, 1)] {
                    px(&mut canvas, (cx + dx) as f32, (ey + dy) as f32, (cx + dx + 1) as f32, (ey + dy + 1) as f32, eye_color);
                }
            }
            "sleep" => px(&mut canvas, (cx - 1) as f32, (ey + 1) as f32, (cx + 2) as f32, (ey + 2) as f32, eye_color),
            "angry" => {
                px(&mut canvas, cx as f32, ey as f32, (cx + 1) as f32, (ey + 2) as f32, eye_color);
                let brow = if side < 0 { cx - 1 } else { cx + 1 };
                px(&mut canvas, brow as f32, (ey - 1) as f32, (brow + 1) as f32, ey as f32, eye_color);
            }
            _ => px(&mut canvas, cx as f32, ey as f32, (cx + 1) as f32, (ey + 2) as f32, eye_color),
        }
        if blush {
            if side < 0 {
                px(&mut canvas, (cx - 2) as f32, (ey + 2) as f32, cx as f32, (ey + 3) as f32, blush_color);
            } else {
                px(&mut canvas, (cx + 1) as f32, (ey + 2) as f32, (cx + 3) as f32, (ey + 3) as f32, blush_color);
            }
        }
    }

    if let Some(mouth) = mouth {
        let mx = (left + right) / 2;
        let my = ey + 2;
        if mouth == "yawn" {
            px(&mut canvas, (mx - 2) as f32, my as f32, (mx + 2) as f32, (my + 2).min(bottom) as f32, eye_color);
        } else if mouth == "chew" {
            px(&mut canvas, (mx - 1) as f32, my as f32, (mx + 1) as f32, (my + 1) as f32, eye_color);
            px(&mut canvas, (mx - 1) as f32, (my + 1) as f32, (mx + 1) as f32, (my + 2) as f32, 0xFF6FD08C);
        } else if mouth == "open" {
            px(&mut canvas, (mx - 1) as f32, my as f32, (mx + 1) as f32, (my + 1).max((my + 2).min(bottom)) as f32, eye_color);
        } else {
            px(&mut canvas, (mx - 1) as f32, my as f32, (mx + 1) as f32, (my + 1) as f32, eye_color);
        }
    }

    canvas.pixmap
}

fn render_omnom_frame(key: FrameKey, unit: u32, body_color: u32) -> Pixmap {
    let FrameKey { eyes, look, arms, legs, squash, blush: _, mouth, quirk } = key;
    let u = unit as f32;
    let w = (18.0 * u) as u32;
    let h = (13.0 * u) as u32;
    let mut canvas = Canvas::new(w, h);

    let outline_col = 0xFF2A4223;
    let outline_soft = 0xFF23331F;
    let body_col = body_color;
    let shade_col = mix_color(body_color, 0xFF1E3A1A, 0.22);
    let white_col = 0xFFFFFFFF;
    let pupil_col = 0xFF1A1A1A;
    let mouth_col = 0xFF3E2A1A;
    let look = look.clamp(-1, 1);

    let sq = |vx: f32, vy: f32, vw: f32, vh: f32| (vx * u, vy * u, vw * u, vh * u);

    let (bw, bh, by) = if squash > 0 {
        (15.2, 8.6, 2.6)
    } else if squash < 0 {
        (13.4, 10.6, 1.4)
    } else {
        (14.4, 9.8, 1.9)
    };
    let bx = (18.0 - bw) / 2.0;
    let foot_dy = match legs {
        "tuck" => 0.5,
        "dangle" => -0.5,
        _ => 0.0,
    };

    // feet (behind body, small ovals)
    for fx in [5.0, 10.6] {
        let (x, y, w_, h_) = sq(fx, 11.0 + foot_dy, 2.8, 1.6);
        if let Some(p) = ellipse_path(x + w_ / 2.0, y + h_ / 2.0, w_ / 2.0, h_ / 2.0) {
            canvas.fill(&p, &solid(body_col), Transform::identity(), None);
        }
    }

    // stubby arms peeking from the sides
    let arm_dy = match arms {
        "up" => -1.4,
        "wave1" | "wave2" => -0.9,
        "tuck" => 0.9,
        _ => 0.0,
    };
    for ax in [bx + 0.1, bx + bw - 1.3] {
        let (x, y, w_, h_) = sq(ax, by + bh * 0.52 + arm_dy, 1.2, 1.9);
        if let Some(p) = ellipse_path(x + w_ / 2.0, y + h_ / 2.0, w_ / 2.0, h_ / 2.0) {
            canvas.fill(&p, &solid(body_col), Transform::identity(), None);
        }
    }

    // two little horns
    let horn_dy = if quirk == 1 { 0.5 } else { 0.0 };
    for hx in [6.1f32, 10.4] {
        let (x, y, w_, h_) = sq(hx, 0.2 - horn_dy, 1.5, 2.2);
        if let Some(p) = ellipse_path(x + w_ / 2.0, y + h_ / 2.0, w_ / 2.0, h_ / 2.0) {
            canvas.fill(&p, &solid(body_col), Transform::identity(), None);
            canvas.stroke(&p, outline_soft, (0.4 * u).max(1.0));
        }
    }

    // body
    let body_path = ellipse_path(bx * u + bw * u / 2.0, by * u + bh * u / 2.0, bw * u / 2.0, bh * u / 2.0).expect("body");
    canvas.fill(&body_path, &solid(body_col), Transform::identity(), None);

    // bottom shade under mouth, clipped to the body ellipse
    let mut mask = Mask::new(w.max(1), h.max(1)).expect("mask");
    mask.fill_path(&body_path, FillRule::Winding, true, Transform::identity());
    let (shx, shy, shw, shh) = sq(bx, by + bh * 0.55, bw, bh);
    if let Some(shade) = ellipse_path(shx + shw / 2.0, shy + shh / 2.0, shw / 2.0, shh / 2.0) {
        canvas.fill(&shade, &solid(shade_col), Transform::identity(), Some(&mask));
    }

    // outline
    canvas.stroke(&body_path, outline_soft, (0.55 * u).max(1.0));

    // eyes
    let (mut ew, mut eh) = (4.9f32, 3.9f32);
    if eyes == "surprised" {
        ew = 5.4;
        eh = 4.4;
    }
    for (cx, cy) in [(6.4f32, 5.2f32), (11.6, 5.2)] {
        let (ex, ey) = (cx - ew / 2.0, cy - eh / 2.0);
        match eyes {
            "sleep" | "blink" => {
                let (x, y, w_, h_) = sq(cx - 2.2, cy - 0.28, 4.4, 0.56);
                if let Some(p) = ellipse_path(x + w_ / 2.0, y + h_ / 2.0, w_ / 2.0, h_ / 2.0) {
                    canvas.fill(&p, &solid(pupil_col), Transform::identity(), None);
                }
            }
            "happy" => {
                let (x, y, w_, h_) = sq(cx - 2.2, cy - 0.9, 4.4, 2.6);
                let pts = arc_points(x + w_ / 2.0, y + h_ / 2.0, w_ / 2.0, h_ / 2.0, 200.0, 140.0);
                if let Some(p) = polyline_path(&pts) {
                    canvas.stroke(&p, outline_col, (0.5 * u).max(1.0));
                }
            }
            "dizzy" => {
                let (x, y, w_, h_) = sq(ex, ey, ew, eh);
                if let Some(p) = ellipse_path(x + w_ / 2.0, y + h_ / 2.0, w_ / 2.0, h_ / 2.0) {
                    canvas.fill(&p, &solid(white_col), Transform::identity(), None);
                }
                let s = 1.5 * u;
                let (ccx, ccy) = (cx * u, cy * u);
                let mut pb = PathBuilder::new();
                pb.move_to(ccx - s, ccy - s);
                pb.line_to(ccx + s, ccy + s);
                pb.move_to(ccx + s, ccy - s);
                pb.line_to(ccx - s, ccy + s);
                if let Some(p) = pb.finish() {
                    canvas.stroke(&p, pupil_col, (0.55 * u).max(1.0));
                }
            }
            _ => {
                let (x, y, w_, h_) = sq(ex, ey, ew, eh);
                if let Some(p) = ellipse_path(x + w_ / 2.0, y + h_ / 2.0, w_ / 2.0, h_ / 2.0) {
                    canvas.fill(&p, &solid(white_col), Transform::identity(), None);
                }
                let px = cx + look as f32 * 0.65;
                let py = cy - 0.35;
                let pr = 1.18;
                let (ppx, ppy, ppw, pph) = sq(px - pr, py - pr, pr * 2.0, pr * 2.0);
                if let Some(p) = ellipse_path(ppx + ppw / 2.0, ppy + pph / 2.0, ppw / 2.0, pph / 2.0) {
                    canvas.fill(&p, &solid(pupil_col), Transform::identity(), None);
                }
                let (hx, hy, hw, hh) = sq(px - 0.62, py - 0.62, 0.45, 0.45);
                canvas.rect(hx, hy, hw, hh, white_col);
                if eyes == "angry" {
                    let mut pb = PathBuilder::new();
                    if cx < 9.0 {
                        pb.move_to((cx - 2.4) * u, (cy - 2.6) * u);
                        pb.line_to((cx + 2.2) * u, (cy - 1.6) * u);
                    } else {
                        pb.move_to((cx - 2.2) * u, (cy - 1.6) * u);
                        pb.line_to((cx + 2.4) * u, (cy - 2.6) * u);
                    }
                    if let Some(p) = pb.finish() {
                        canvas.stroke(&p, outline_col, (0.7 * u).max(1.0));
                    }
                }
            }
        }
    }

    // mouth with teeth (closed when sleeping)
    if eyes != "sleep" {
        let (mx, my, mw, mh) = (5.0f32, 8.2f32, 8.0f32, 2.6f32);
        let (x, y, w_, h_) = sq(mx, my, mw, mh);
        if let Some(p) = round_rect_path(x, y, w_, h_, 1.2 * u) {
            canvas.fill(&p, &solid(mouth_col), Transform::identity(), None);
        }
        for (tx, ty, tw, th) in [(5.7f32, 8.5f32, 1.6f32, 1.0f32), (7.5, 8.5, 1.6, 1.0), (9.3, 8.5, 1.6, 1.0), (11.1, 8.5, 1.5, 1.0)] {
            let (x, y, w_, h_) = sq(tx, ty, tw, th);
            if let Some(p) = round_rect_path(x, y, w_, h_, 0.25 * u) {
                canvas.fill(&p, &solid(white_col), Transform::identity(), None);
            }
        }
        for (tx, ty, tw, th) in [(7.2f32, 10.0f32, 1.6f32, 0.55f32), (9.2, 10.0, 1.6, 0.55)] {
            let (x, y, w_, h_) = sq(tx, ty, tw, th);
            if let Some(p) = round_rect_path(x, y, w_, h_, 0.2 * u) {
                canvas.fill(&p, &solid(white_col), Transform::identity(), None);
            }
        }
        if let Some(p) = round_rect_path(x, y, w_, h_, 1.2 * u) {
            canvas.stroke(&p, outline_soft, (0.5 * u).max(1.0));
        }
    }

    match mouth {
        Some("yawn") => {
            if let Some(p) = ellipse_path(9.0 * u, 9.8 * u, 3.4 * u, 2.4 * u) {
                canvas.fill(&p, &solid(mouth_col), Transform::identity(), None);
            }
        }
        Some("chew") => {
            if let Some(p) = ellipse_path(9.0 * u, 9.4 * u, 1.5 * u, 1.1 * u) {
                canvas.fill(&p, &solid(0xFF6FD08C), Transform::identity(), None);
            }
        }
        _ => {}
    }

    let _ = arms;
    canvas.pixmap
}

pub fn apply_accessory(pixmap: &Pixmap, accessory: &str, unit: u32) -> Pixmap {
    if accessory == "none" || pixmap.width() == 0 {
        return pixmap.clone();
    }
    let u = unit as f32;
    let mut out = Pixmap::new(pixmap.width(), pixmap.height()).expect("accessory canvas");
    let paint_opts = tiny_skia::PixmapPaint { opacity: 1.0, ..Default::default() };
    out.draw_pixmap(0, 0, pixmap.as_ref(), &paint_opts, Transform::identity(), None);
    let mut canvas = Canvas { pixmap: out };
    match accessory {
        "hat" => {
            if let Some(p) = round_rect_path(6.2 * u, 0.4 * u, 5.6 * u, 1.6 * u, 0.4 * u) {
                canvas.fill(&p, &solid(0xFFE0B341), Transform::identity(), None);
            }
            if let Some(p) = round_rect_path(5.4 * u, 1.7 * u, 7.2 * u, 0.7 * u, 0.3 * u) {
                canvas.fill(&p, &solid(0xFFE0B341), Transform::identity(), None);
            }
        }
        "bow" => {
            for (x, y, w, h) in [(7.2f32, 0.8f32, 1.8f32, 1.4f32), (9.0, 0.8, 1.8, 1.4)] {
                if let Some(p) = ellipse_path((x + w / 2.0) * u, (y + h / 2.0) * u, w / 2.0 * u, h / 2.0 * u) {
                    canvas.fill(&p, &solid(0xFFFF5C7A), Transform::identity(), None);
                }
            }
            if let Some(p) = ellipse_path(9.0 * u, 1.5 * u, 0.6 * u, 0.5 * u) {
                canvas.fill(&p, &solid(0xFFE0B341), Transform::identity(), None);
            }
        }
        _ => {}
    }
    canvas.pixmap
}

#[allow(dead_code)] // parity: defined in Python sprite.py as well, not called anywhere yet
pub fn list_custom_skins(skins_dir: &str) -> Vec<String> {
    let mut names = Vec::new();
    let Ok(entries) = std::fs::read_dir(skins_dir) else { return names };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && (path.join("frame.png").exists() || path.join("skin.json").exists())
            && let Some(name) = entry.file_name().to_str() {
                names.push(name.to_string());
            }
    }
    names.sort();
    names
}

fn pattern_rows(kind: &str) -> Option<&'static [&'static str]> {
    match kind {
        "heart" => Some(&[".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X..."]),
        "zzz" => Some(&["XXXXX", "...X.", "..X..", ".X...", "XXXXX"]),
        "spark" => Some(&["..X..", "..X..", "XX.XX", "..X..", "..X.."]),
        "candy" => Some(&[".XX.", "XXXX", "XXXX", ".XX."]),
        "crumb" => Some(&["X.X", ".X."]),
        _ => None,
    }
}

pub fn particle_color(kind: &str) -> u32 {
    match kind {
        "heart" => HEART_COLOR,
        "zzz" => ZZZ_COLOR,
        "candy" => 0xFF6FD08C,
        "crumb" => 0xFFB08968,
        _ => SPARK_COLOR,
    }
}

pub fn particle_pixmap(kind: &str, unit: u32) -> Pixmap {
    let rows = pattern_rows(kind).unwrap_or(&[]);
    let color = particle_color(kind);
    let scale = ((unit as f32 * 0.75) as i32).max(2) as u32;
    let width = rows.first().map(|r| r.len()).unwrap_or(1) as u32 * scale;
    let height = rows.len().max(1) as u32 * scale;
    let mut canvas = Canvas::new(width, height);
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == 'X' {
                canvas.rect((x as u32 * scale) as f32, (y as u32 * scale) as f32, scale as f32, scale as f32, color);
            }
        }
    }
    canvas.pixmap
}

/// Straight-alpha RGBA bytes (for tray/window icons).
pub fn to_rgba_unmultiplied(pixmap: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixmap.data().len());
    for px in pixmap.pixels() {
        let c = px.demultiply();
        out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    out
}

/// Convert a tiny-skia pixmap (premultiplied RGBA) into an egui image.
pub fn to_color_image(pixmap: &Pixmap) -> egui::ColorImage {
    egui::ColorImage::from_rgba_premultiplied(
        [pixmap.width() as usize, pixmap.height() as usize],
        pixmap.data(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(eyes: &'static str) -> FrameKey {
        FrameKey::new(eyes, 0, "normal", "stand", 0, false, None)
    }

    #[test]
    fn all_palettes_render() {
        for idx in 0..PALETTES.len() {
            let p = palette(idx);
            let pix = render_frame(key("open"), 6, p.body, p.eye, body_shape(idx));
            assert_eq!(pix.width(), 18 * 6);
            assert!(pix.data().iter().any(|b| *b != 0));
        }
    }

    #[test]
    fn quirk_changes_the_rendered_frame() {
        let pal = palette(6);
        let base = FrameKey::new("open", 0, "normal", "stand", 0, false, None);
        let a = render_frame(base, 3, pal.body, pal.eye, BodyShape::OmNom);
        let b = render_frame(base.with_quirk(1), 3, pal.body, pal.eye, BodyShape::OmNom);
        assert_ne!(a.data(), b.data());
        let c = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::Claw);
        let d = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None).with_quirk(1), 3, pal.body, pal.eye, BodyShape::Claw);
        assert_ne!(c.data(), d.data());
    }

    #[test]
    fn omnom_look_renders_at_all_sizes() {
        let pal = palette(6);
        for unit in [1, 2, 3] {
            for eyes in ["open", "blink", "happy", "sleep", "dizzy", "surprised", "angry"] {
                let p = render_frame(FrameKey::new(eyes, 0, "normal", "stand", 0, false, None), unit, pal.body, pal.eye, BodyShape::OmNom);
                assert!(p.width() > 0 && p.height() > 0);
                let opaque = p.pixels().iter().filter(|px| px.alpha() > 0).count();
                assert!(opaque > (20 * unit * unit) as usize, "Om Nom too empty at unit {unit} eyes {eyes}");
            }
        }
    }

    #[test]
    fn new_mouths_and_particles_render() {
        let pal = palette(0);
        for shape in [BodyShape::Claw, BodyShape::OmNom] {
            let base = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None), 2, pal.body, pal.eye, shape);
            for mouth in ["chew", "yawn"] {
                let k = FrameKey::new("open", 0, "normal", "stand", 0, false, Some(mouth));
                let p = render_frame(k, 2, pal.body, pal.eye, shape);
                assert!(p.width() > 0 && p.height() > 0, "{mouth} empty");
                assert_ne!(p.data(), base.data(), "{mouth} must differ from no mouth");
            }
        }
        let spark = particle_pixmap("spark", 2);
        for kind in ["candy", "crumb"] {
            let p = particle_pixmap(kind, 2);
            assert!(p.width() > 0, "{kind} empty");
            assert_ne!(p.data(), spark.data(), "{kind} must differ from spark");
        }
    }

    #[test]
    fn omnom_expressions() {
        let p = palette(OMNOM_INDEX);
        for eyes in ["open", "blink", "happy", "sleep", "dizzy", "surprised", "angry"] {
            let pix = render_frame(key(eyes), 6, p.body, p.eye, BodyShape::OmNom);
            assert_eq!(pix.width(), 18 * 6);
            assert!(pix.data().iter().any(|b| *b != 0), "eyes {eyes} rendered empty");
        }
    }

    #[test]
    fn sprite_size_value() {
        assert_eq!(sprite_size(6), (108, 78));
    }

    #[test]
    fn new_palettes() {
        assert_eq!(PALETTES.len(), 9);
        assert_eq!(palette(7).name, "Зимний");
        assert_eq!(palette(8).name, "Лунный");
        assert_eq!(OMNOM_INDEX, 6);
        assert!(matches!(body_shape(6), BodyShape::OmNom));
        assert!(matches!(body_shape(0), BodyShape::Claw));
    }

    #[test]
    fn accessory_renders() {
        let p = palette(0);
        let pix = render_frame(key("open"), 6, p.body, p.eye, BodyShape::Claw);
        assert_eq!(apply_accessory(&pix, "hat", 6).width(), pix.width());
        assert_eq!(apply_accessory(&pix, "bow", 6).width(), pix.width());
        assert_eq!(apply_accessory(&pix, "none", 6).width(), pix.width());
    }

    #[test]
    fn color_mix() {
        assert_eq!(mix_color(0xFF000000, 0xFFFFFFFF, 0.5), 0xFF7F7F7F);
    }
}
