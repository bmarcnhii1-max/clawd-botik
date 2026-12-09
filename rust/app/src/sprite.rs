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

    let outline = 0xFF1E3B07;
    let paw_col = mix_color(body_color, 0xFF76B516, 0.55);
    let cheek_col = mix_color(body_color, 0xFFA2DE35, 0.7);
    let body_col = body_color;
    let shade_col = mix_color(body_color, 0xFF1E3A1A, 0.22);
    let white_col = 0xFFFFFFFF;
    let pupil_col = 0xFF0D1208;
    let look = look.clamp(-1, 1);


    // User SVG (400x400, bbox x48..352 y38..344) -> canvas px, uniform scale,
    // horizontally centered; squash scales Y around the bottom edge (feet planted).
    let s = 13.0 * u / 306.0;
    let ox = (18.0 * u - 304.0 * s) / 2.0;
    let hpx = 13.0 * u;
    let k = if squash > 0 { 0.88 } else if squash < 0 { 1.10 } else { 1.0 };
    let t = |x: f32, y: f32| -> (f32, f32) {
        let uy = (y - 38.0) * s;
        ((x - 48.0) * s + ox, hpx - (hpx - uy) * k)
    };
    let wdt = |w: f32| -> f32 { (w * s).max(1.0) };
    let (paw_dy_l, paw_dy_r) = match legs {
        "walk1" => (-5.0, 4.0),
        "walk2" => (4.0, -5.0),
        "tuck" => (10.0, 10.0),
        "dangle" => (-10.0, -10.0),
        _ => (0.0, 0.0),
    };
    // Om Nom has no arms in the SVG design: wave/up gestures lift the hind paws instead.
    let (paw_dy_l, paw_dy_r) = match arms {
        "up" => (paw_dy_l - 12.0, paw_dy_r - 12.0),
        "wave1" => (paw_dy_l - 14.0, paw_dy_r),
        "wave2" => (paw_dy_l, paw_dy_r - 14.0),
        _ => (paw_dy_l, paw_dy_r),
    };
    let (bump_dy_l, bump_dy_r) = match legs {
        "walk1" => (-4.0, 2.0),
        "walk2" => (2.0, -4.0),
        "tuck" => (-6.0, -6.0),
        "dangle" => (5.0, 5.0),
        _ => (0.0, 0.0),
    };
    let tip_dy = if quirk == 1 { -10.0 } else { 0.0 };

    // hind bent paws at the lower sides (behind body), fold arcs on top
    for (dy, flip) in [(paw_dy_l, false), (paw_dy_r, true)] {
        let mx = |x: f32| if flip { 400.0 - x } else { x };
        let mut pb = PathBuilder::new();
        let (x0, y0) = t(mx(96.0), 276.0 + dy);
        pb.move_to(x0, y0);
        for pts in [(64.0, 282.0, 48.0, 302.0, 56.0, 322.0), (64.0, 338.0, 92.0, 336.0, 114.0, 326.0)] {
            let (a, b) = t(mx(pts.0), pts.1 + dy);
            let (c, d) = t(mx(pts.2), pts.3 + dy);
            let (e, f) = t(mx(pts.4), pts.5 + dy);
            pb.cubic_to(a, b, c, d, e, f);
        }
        pb.close();
        if let Some(p) = pb.finish() {
            canvas.fill(&p, &solid(paw_col), Transform::identity(), None);
            canvas.stroke(&p, outline, wdt(9.0));
        }
        let mut fb = PathBuilder::new();
        let (x0, y0) = t(mx(70.0), 318.0 + dy);
        fb.move_to(x0, y0);
        let (a, b) = t(mx(70.0), 303.0 + dy);
        let (c, d) = t(mx(82.0), 295.0 + dy);
        let (e, f) = t(mx(95.0), 299.0 + dy);
        fb.cubic_to(a, b, c, d, e, f);
        if let Some(p) = fb.finish() {
            canvas.stroke(&p, outline, wdt(6.0));
        }
    }

    // single closed path: antenna bean + squat body + front feet bumps (user SVG)
    let body_path = {
        let mut pb = PathBuilder::new();
        let (x0, y0) = t(191.0, 106.0);
        pb.move_to(x0, y0);
        let segs: [(f32, f32, f32, f32, f32, f32); 13] = [
            (189.0, 80.0, 198.0, 52.0, 219.0, 44.0 + tip_dy),
            (235.0, 38.0 + tip_dy, 248.0, 51.0 + tip_dy, 241.0, 66.0 + tip_dy),
            (235.0, 78.0, 216.0, 76.0, 208.0, 89.0),
            (205.0, 95.0, 206.0, 102.0, 208.0, 106.0),
            (266.0, 112.0, 314.0, 154.0, 327.0, 208.0),
            (336.0, 245.0, 328.0, 286.0, 304.0, 308.0),
            (302.0, 327.0 + bump_dy_r, 297.0, 344.0 + bump_dy_r, 273.0, 344.0 + bump_dy_r),
            (249.0, 344.0 + bump_dy_r, 247.0, 326.0 + bump_dy_r, 245.0, 314.0),
            (218.0, 322.0, 182.0, 322.0, 155.0, 314.0),
            (153.0, 326.0 + bump_dy_l, 151.0, 344.0 + bump_dy_l, 127.0, 344.0 + bump_dy_l),
            (103.0, 344.0 + bump_dy_l, 98.0, 327.0 + bump_dy_l, 96.0, 308.0),
            (72.0, 286.0, 64.0, 245.0, 73.0, 208.0),
            (86.0, 154.0, 134.0, 112.0, 191.0, 106.0),
        ];
        for seg in segs {
            let (a, b) = t(seg.0, seg.1);
            let (c, d) = t(seg.2, seg.3);
            let (e, f) = t(seg.4, seg.5);
            pb.cubic_to(a, b, c, d, e, f);
        }
        pb.close();
        pb.finish().expect("body path")
    };
    canvas.fill(&body_path, &solid(body_col), Transform::identity(), None);

    // light cheek highlights (inside body)
    for seg in [
        [(86.0, 206.0), (92.0, 178.0), (102.0, 162.0), (114.0, 152.0), (106.0, 172.0), (102.0, 192.0), (102.0, 212.0)],
        [(314.0, 206.0), (308.0, 178.0), (298.0, 162.0), (286.0, 152.0), (294.0, 172.0), (298.0, 192.0), (298.0, 212.0)],
    ] {
        let mut pb = PathBuilder::new();
        let (x0, y0) = t(seg[0].0, seg[0].1);
        pb.move_to(x0, y0);
        let (a, b) = t(seg[1].0, seg[1].1);
        let (c, d) = t(seg[2].0, seg[2].1);
        let (e, f) = t(seg[3].0, seg[3].1);
        pb.cubic_to(a, b, c, d, e, f);
        let (a, b) = t(seg[4].0, seg[4].1);
        let (c, d) = t(seg[5].0, seg[5].1);
        let (e, f) = t(seg[6].0, seg[6].1);
        pb.cubic_to(a, b, c, d, e, f);
        pb.close();
        if let Some(p) = pb.finish() {
            canvas.fill(&p, &solid(cheek_col), Transform::identity(), None);
        }
    }
    let (ahx, ahy) = t(225.0, 54.0 + tip_dy);
    if let Some(p) = ellipse_path(ahx, ahy, 8.0 * s, 5.0 * s) {
        canvas.fill(&p, &solid(mix_color(body_color, 0xFFB2EB4B, 0.8)), Transform::identity(), None);
    }

    // bottom shade clipped to the body silhouette
    let mut mask = Mask::new(w.max(1), h.max(1)).expect("mask");
    mask.fill_path(&body_path, FillRule::Winding, true, Transform::identity());
    if let Some(shade) = ellipse_path(9.0 * u, 11.4 * u, 7.5 * u, 3.0 * u) {
        canvas.fill(&shade, &solid(shade_col), Transform::identity(), Some(&mask));
    }

    // thick cartoon outline
    canvas.stroke(&body_path, outline, wdt(10.0));

    // merged bulging eyes: one white contour, no double stroke at the bridge
    let eye_path = {
        let mut pb = PathBuilder::new();
        let (x0, y0) = t(200.0, 132.0);
        pb.move_to(x0, y0);
        let segs: [(f32, f32, f32, f32, f32, f32); 8] = [
            (186.0, 115.0, 168.0, 110.0, 149.0, 110.0),
            (116.0, 110.0, 96.0, 134.0, 96.0, 165.0),
            (96.0, 196.0, 116.0, 220.0, 149.0, 220.0),
            (169.0, 220.0, 187.0, 212.0, 200.0, 198.0),
            (213.0, 212.0, 231.0, 220.0, 251.0, 220.0),
            (284.0, 220.0, 304.0, 196.0, 304.0, 165.0),
            (304.0, 134.0, 284.0, 110.0, 251.0, 110.0),
            (232.0, 110.0, 214.0, 115.0, 200.0, 132.0),
        ];
        for seg in segs {
            let (a, b) = t(seg.0, seg.1);
            let (c, d) = t(seg.2, seg.3);
            let (e, f) = t(seg.4, seg.5);
            pb.cubic_to(a, b, c, d, e, f);
        }
        pb.close();
        pb.finish().expect("eye path")
    };
    let pupil_at = |cx: f32, cy: f32, rx: f32, ry: f32| -> Option<Path> {
        let (px, py) = t(cx, cy);
        ellipse_path(px, py, rx * s, ry * s)
    };
    match eyes {
        "sleep" | "blink" => {
            for (x1, x2) in [(140.0f32, 185.0f32), (215.0, 260.0)] {
                let mut pb = PathBuilder::new();
                let (a, b) = t(x1, 162.0);
                let (c, d) = t((x1 + x2) / 2.0, 176.0);
                let (e, f) = t(x2, 162.0);
                pb.move_to(a, b);
                pb.quad_to(c, d, e, f);
                if let Some(p) = pb.finish() {
                    canvas.stroke(&p, outline, wdt(8.0));
                }
            }
        }
        "happy" => {
            for (x1, x2) in [(140.0f32, 185.0f32), (215.0, 260.0)] {
                let mut pb = PathBuilder::new();
                let (a, b) = t(x1, 174.0);
                let (c, d) = t((x1 + x2) / 2.0, 150.0);
                let (e, f) = t(x2, 174.0);
                pb.move_to(a, b);
                pb.quad_to(c, d, e, f);
                if let Some(p) = pb.finish() {
                    canvas.stroke(&p, outline, wdt(8.0));
                }
            }
        }
        _ => {
            canvas.fill(&eye_path, &solid(white_col), Transform::identity(), None);
            canvas.stroke(&eye_path, outline, wdt(9.0));
            let (prx, pry, pdy) = if eyes == "surprised" { (8.0, 10.0, -6.0) } else { (13.0, 16.0, 0.0) };
            for base_cx in [175.0f32, 225.0] {
                let pcx = base_cx + look as f32 * 10.0;
                let pcy = 167.0 + pdy;
                if eyes == "dizzy" {
                    let (cxp, cyp) = t(pcx, pcy);
                    let hs = 13.0 * s;
                    let mut pb = PathBuilder::new();
                    pb.move_to(cxp - hs, cyp - hs);
                    pb.line_to(cxp + hs, cyp + hs);
                    pb.move_to(cxp + hs, cyp - hs);
                    pb.line_to(cxp - hs, cyp + hs);
                    if let Some(p) = pb.finish() {
                        canvas.stroke(&p, pupil_col, wdt(7.0));
                    }
                } else if let Some(p) = pupil_at(pcx, pcy, prx, pry) {
                    canvas.fill(&p, &solid(pupil_col), Transform::identity(), None);
                    if let Some(hp) = pupil_at(pcx - 5.0, pcy - 7.0, 4.0, 4.0) {
                        canvas.fill(&hp, &solid(white_col), Transform::identity(), None);
                    }
                }
            }
            if eyes == "angry" {
                for (x1, y1, x2, y2) in [(128.0f32, 126.0f32, 192.0f32, 150.0f32), (272.0, 126.0, 208.0, 150.0)] {
                    let mut pb = PathBuilder::new();
                    let (a, b) = t(x1, y1);
                    let (c, d) = t(x2, y2);
                    pb.move_to(a, b);
                    pb.line_to(c, d);
                    if let Some(p) = pb.finish() {
                        canvas.stroke(&p, outline, wdt(10.0));
                    }
                }
            }
        }
    }
    // wide mouth from user SVG: dark depth, tongue, 4 side teeth, dimples
    let mouth_fill = 0xFF591512;
    let build_mouth = |sx: f32, sy: f32, ox: f32, oy: f32| -> Option<Path> {
        let m = |x: f32, y: f32| (ox + (x - ox) * sx, oy + (y - oy) * sy);
        let mut pb = PathBuilder::new();
        let p0 = m(96.0, 228.0);
        let (a, b) = t(p0.0, p0.1);
        pb.move_to(a, b);
        for seg in [(148.0f32, 248.0f32, 252.0f32, 248.0f32, 304.0f32, 228.0f32), (284.0, 308.0, 116.0, 308.0, 96.0, 228.0)] {
            let c1 = m(seg.0, seg.1);
            let c2 = m(seg.2, seg.3);
            let e = m(seg.4, seg.5);
            let (a, b) = t(c1.0, c1.1);
            let (c, d) = t(c2.0, c2.1);
            let (e2, f) = t(e.0, e.1);
            pb.cubic_to(a, b, c, d, e2, f);
        }
        pb.close();
        pb.finish()
    };
    match mouth {
        Some("chew") => {
            if let Some(p) = build_mouth(0.82, 0.82, 200.0, 268.0) {
                canvas.fill(&p, &solid(mouth_fill), Transform::identity(), None);
                canvas.stroke(&p, outline, wdt(8.0));
            }
            let (cxp, cyp) = t(200.0, 262.0);
            if let Some(p) = ellipse_path(cxp, cyp, 20.0 * s, 14.0 * s) {
                canvas.fill(&p, &solid(0xFF6FD08C), Transform::identity(), None);
                canvas.stroke(&p, outline, wdt(5.0));
            }
        }
        Some("yawn") => {
            if let Some(p) = build_mouth(1.0, 1.3, 200.0, 228.0) {
                canvas.fill(&p, &solid(mouth_fill), Transform::identity(), None);
                canvas.stroke(&p, outline, wdt(8.0));
            }
        }
        _ => {
            if eyes != "sleep"
                && let Some(mp) = build_mouth(1.0, 1.0, 200.0, 228.0) {
                    canvas.fill(&mp, &solid(mouth_fill), Transform::identity(), None);
                    let mut mmask = Mask::new(w.max(1), h.max(1)).expect("mouth mask");
                    mmask.fill_path(&mp, FillRule::Winding, true, Transform::identity());
                    let (ecx, ecy) = t(200.0, 252.0);
                    if let Some(sh) = ellipse_path(ecx, ecy, 74.0 * s, 26.0 * s) {
                        canvas.fill(&sh, &solid(0xFF3D0C0A), Transform::identity(), Some(&mmask));
                    }
                    // tongue along the bottom
                    {
                        let mut pb = PathBuilder::new();
                        let (x0, y0) = t(154.0, 298.0);
                        pb.move_to(x0, y0);
                        let (a, b) = t(165.0, 273.0);
                        let (c, d) = t(191.0, 273.0);
                        let (e, f) = t(200.0, 282.0);
                        pb.cubic_to(a, b, c, d, e, f);
                        let (a, b) = t(209.0, 273.0);
                        let (c, d) = t(235.0, 273.0);
                        let (e, f) = t(246.0, 298.0);
                        pb.cubic_to(a, b, c, d, e, f);
                        pb.close();
                        if let Some(p) = pb.finish() {
                            canvas.fill(&p, &solid(0xFFEB5E6B), Transform::identity(), Some(&mmask));
                            canvas.stroke(&p, outline, wdt(5.0));
                        }
                    }
                    // four short rounded triangular teeth at the sides
                    for tooth in [
                        [(118.0f32, 232.0f32), (134.0, 259.0), (140.0, 264.0), (146.0, 258.0), (157.0, 237.0)],
                        [(282.0, 232.0), (266.0, 259.0), (260.0, 264.0), (254.0, 258.0), (243.0, 237.0)],
                        [(134.0, 288.0), (146.0, 266.0), (151.0, 262.0), (156.0, 267.0), (166.0, 294.0)],
                        [(266.0, 288.0), (254.0, 266.0), (249.0, 262.0), (244.0, 267.0), (234.0, 294.0)],
                    ] {
                        let mut pb = PathBuilder::new();
                        let (x0, y0) = t(tooth[0].0, tooth[0].1);
                        pb.move_to(x0, y0);
                        let (a, b) = t(tooth[1].0, tooth[1].1);
                        pb.line_to(a, b);
                        let (c, d) = t(tooth[2].0, tooth[2].1);
                        let (e, f) = t(tooth[3].0, tooth[3].1);
                        pb.quad_to(c, d, e, f);
                        let (a, b) = t(tooth[4].0, tooth[4].1);
                        pb.line_to(a, b);
                        pb.close();
                        if let Some(p) = pb.finish() {
                            canvas.fill(&p, &solid(white_col), Transform::identity(), Some(&mmask));
                            canvas.stroke(&p, outline, wdt(5.0));
                        }
                    }
                    canvas.stroke(&mp, outline, wdt(8.0));
                    for (x1, y1, x2, y2, x3, y3, x4, y4) in [(86.0f32, 234.0f32, 91.0f32, 222.0f32, 99.0f32, 218.0f32, 105.0f32, 220.0f32), (314.0, 234.0, 309.0, 222.0, 301.0, 218.0, 295.0, 220.0)] {
                        let mut pb = PathBuilder::new();
                        let (a, b) = t(x1, y1);
                        let (c, d) = t(x2, y2);
                        let (e, f) = t(x3, y3);
                        let (g, h) = t(x4, y4);
                        pb.move_to(a, b);
                        pb.cubic_to(c, d, e, f, g, h);
                        if let Some(p) = pb.finish() {
                            canvas.stroke(&p, outline, wdt(6.0));
                        }
                    }
                }
        }
    }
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
    fn omnom_arms_wave_lifts_paw() {
        let pal = palette(6);
        let base = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        let w1 = render_frame(FrameKey::new("open", 0, "wave1", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        let w2 = render_frame(FrameKey::new("open", 0, "wave2", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        let up = render_frame(FrameKey::new("open", 0, "up", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        assert_ne!(w1.data(), base.data(), "wave1 must differ");
        assert_ne!(w2.data(), base.data(), "wave2 must differ");
        assert_ne!(w1.data(), w2.data(), "wave1 vs wave2 must differ");
        assert_ne!(up.data(), base.data(), "up arms must differ");
    }

    #[test]
    fn omnom_svg_invariants_pinned() {
        let pal = palette(6);
        // squash keeps feet planted: last opaque row identical across squash values
        let mut lasts = Vec::new();
        for squash in [-1, 0, 1] {
            let p = render_frame(FrameKey::new("open", 0, "normal", "stand", squash, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
            let wdt = p.width();
            lasts.push((0..p.height()).rev().find(|y| (0..p.width()).any(|x| p.pixels()[(y * wdt + x) as usize].alpha() > 0)).unwrap());
        }
        assert!(lasts.iter().all(|l| *l == lasts[0]), "feet row must not depend on squash: {lasts:?}");
        // closed-eye states carry no white fill in the top half
        let count_white_top = |eyes: &'static str| -> usize {
            let p = render_frame(FrameKey::new(eyes, 0, "normal", "stand", 0, false, None), 6, pal.body, pal.eye, BodyShape::OmNom);
            let wdt = p.width();
            (0..p.height() / 2).flat_map(|y| (0..p.width()).map(move |x| (x, y))).filter(|(x, y)| { let px = p.pixels()[(y * wdt + x) as usize]; px.red() > 240 && px.green() > 240 && px.blue() > 240 }).count()
        };
        assert!(count_white_top("open") > 100, "open eyes sanity");
        for eyes in ["blink", "sleep", "happy"] {
            assert_eq!(count_white_top(eyes), 0, "{eyes} must not fill eye whites");
        }
        // sleeping pet draws no mouth: no mouth-dark pixels in the lower face
        let count_mouth_dark = |eyes: &'static str| -> usize {
            let p = render_frame(FrameKey::new(eyes, 0, "normal", "stand", 0, false, None), 6, pal.body, pal.eye, BodyShape::OmNom);
            let wdt = p.width();
            (p.height() * 55 / 100..p.height()).flat_map(|y| (0..p.width()).map(move |x| (x, y))).filter(|(x, y)| { let px = p.pixels()[(y * wdt + x) as usize]; let (r, g, b) = (px.red() as i32, px.green() as i32, px.blue() as i32); px.alpha() > 150 && (60..=130).contains(&r) && g < 50 && b < 45 }).count()
        };
        assert!(count_mouth_dark("open") > 200, "open mouth sanity");
        assert_eq!(count_mouth_dark("sleep"), 0, "sleeping pet must not draw a mouth");
        // legs states move paws/feet visibly
        let stand = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        for legs in ["walk1", "walk2", "dangle"] {
            let p = render_frame(FrameKey::new("open", 0, "normal", legs, 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
            assert_ne!(p.data(), stand.data(), "legs={legs} must differ from stand");
        }
    }

    #[test]
    fn omnom_mouth_variants_distinct() {
        let pal = palette(6);
        let base = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        for m in ["chew", "yawn"] {
            let p = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, Some(m)), 3, pal.body, pal.eye, BodyShape::OmNom);
            assert_ne!(p.data(), base.data(), "{m} must differ from default mouth");
        }
        let sleep = render_frame(FrameKey::new("sleep", 0, "tuck", "tuck", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        assert_ne!(sleep.data(), base.data());
    }

    #[test]
    fn omnom_merged_eyes_states_distinct() {
        let pal = palette(6);
        let mut prev: Option<Vec<u8>> = None;
        for eyes in ["open", "blink", "happy", "sleep", "dizzy", "surprised", "angry"] {
            let k = FrameKey::new(eyes, 0, "normal", "stand", 0, false, None);
            let p = render_frame(k, 3, pal.body, pal.eye, BodyShape::OmNom);
            assert!(p.pixels().iter().any(|px| px.alpha() > 0), "{eyes} empty");
            if let Some(prev) = &prev {
                assert_ne!(p.data(), prev.as_slice(), "{eyes} identical to previous state");
            }
            prev = Some(p.data().to_vec());
        }
        let base = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        let left = render_frame(FrameKey::new("open", -1, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        assert_ne!(base.data(), left.data(), "look must shift pupils");
        // bridge between eyes is white in the merged-eye design (unit=3, canvas 54x39)
        let px = base.pixel(27, 14).expect("pixel");
        assert!(px.red() > 240, "merged eye bridge must be white, got r={}", px.red());
    }

    #[test]
    fn omnom_svg_silhouette_renders() {
        let pal = palette(6);
        for unit in [1u32, 2, 3] {
            for squash in [-1, 0, 1] {
                let k = FrameKey::new("open", 0, "normal", "stand", squash, false, None);
                let p = render_frame(k, unit, pal.body, pal.eye, BodyShape::OmNom);
                let opaque = p.pixels().iter().filter(|px| px.alpha() > 0).count();
                assert!(opaque > (30 * unit * unit) as usize, "too empty unit={unit} squash={squash}");
                let wdt = p.width();
                let last = (0..p.height()).rev().find(|y| (0..p.width()).any(|x| p.pixels()[(y * wdt + x) as usize].alpha() > 0)).unwrap();
                assert!(last >= p.height() - 2 * unit, "feet must reach bottom squash={squash} unit={unit} last={last} h={}", p.height());
            }
        }
        // antenna covers top-center (old two-horn version had a gap there)
        let p = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
        let wdt = p.width();
        let hit = (26..30).any(|x| (0..3).any(|y| p.pixels()[(y * wdt + x) as usize].alpha() > 0));
        assert!(hit, "antenna must cover top-center");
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
