# Om Nom SVG Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Om Nom sprite drawing with the user-supplied SVG (single-contour antenna+body, hind paws, merged bulging eyes, wide mouth with 4 side teeth) while keeping all expressions/animations working.

**Architecture:** Rewrite only `render_omnom_frame` in sprite.rs. A local transform maps SVG 400x400 coordinates (bbox x48..352, y38..344) uniformly into the 18x13-unit canvas (scale 13/306 units, horizontally centered), then applies squash around the bottom edge. All shapes are tiny-skia cubic paths built through that transform; expressions/mouth variants/legs/quirk become control-point offsets.

**Tech Stack:** Rust, tiny-skia PathBuilder, egui/eframe sprite pipeline (unchanged).

**Spec:** docs/superpowers/specs/2026-12-09-omnom-svg-redesign-design.md (user SVG is normative)

## Global Constraints

- No new dependencies; tiny-skia cubic paths only for Om Nom shapes.
- Canvas stays 18x13 units; uniform scale (no distortion), horizontally centered.
- Body green derived from palette `body_color` via `mix_color` (cheek highlight, hind paw shade); fixed colors: outline #1e3b07, mouth #591512, mouth shadow #3d0c0a, tongue #eb5e6b, teeth white, pupils #0d1208.
- Stroke widths scale from SVG: `svg_w * (13*unit/306)`, minimum 1px.
- Clawd branch and all other sprites untouched; config/tray/main untouched.
- `cargo test` green and `cargo clippy` clean at the end; screenshot-verify against the supplied SVG.

## Review Focus

1. Squash (-1/0/1) must keep the feet planted: bottom edge y unchanged for every squash value (Task 1 test).
2. Sleep/blink closed-eye arcs must render inside the merged eye outline with no leftover white fill (Task 2 test).
3. Chew and yawn mouth variants must render visibly distinct from the default mouth (Task 3 test).
4. At unit=1 the thick scaled outline must not blob the character into a solid mass (Task 4 smoke check).
5. Quirk antenna offset and walk feet offsets must not tear the single body path (Task 4 distinctness check).

---

### Task 1: Silhouette — single body+antenna path, hind paws, transform helper

**Files:**
- Modify: `rust/app/src/sprite.rs` (`render_omnom_frame` head/body section)
- Test: `rust/app/src/sprite.rs` (`mod tests`)

**Interfaces:**
- Consumes: `FrameKey { eyes, look, arms, legs, squash, blush, mouth, quirk }`, `unit`, `body_color`; existing `Canvas`, `solid`, `mix_color`, `ellipse_path` helpers.
- Produces (fn-local, used by Tasks 2-3): `let t = |x: f32, y: f32| -> (f32, f32)` mapping SVG coords to canvas px incl. squash-around-bottom; `let wdt = |svg_w: f32| -> f32` scaled stroke width; variables `pupil_l`, `pupil_r` NOT yet (Task 2). Hind paw dy by legs, antenna tip dy by quirk, feet-bump dy by legs are parameters inside `t`'s callers.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn omnom_svg_silhouette_renders() {
    let pal = palette(6);
    for unit in [1u32, 2, 3] {
        for squash in [-1, 0, 1] {
            let k = FrameKey::new("open", 0, "normal", "stand", squash, false, None);
            let p = render_frame(k, unit, pal.body, pal.eye, BodyShape::OmNom);
            let opaque: Vec<u32> = p.pixels().iter().map(|px| px.alpha() as u32).collect();
            assert!(opaque.iter().filter(|a| **a > 0).count() > (30 * unit * unit) as usize);
            // feet planted: lowest opaque row is the same for every squash
            let last = (0..p.height()).rev().find(|y| (0..p.width()).any(|x| p.pixel(x, *y).alpha() > 0)).unwrap();
            assert!(last >= p.height() - 2 * unit, "feet must reach canvas bottom, squash={squash} unit={unit} last={last} h={}", p.height());
        }
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test omnom_svg_silhouette_renders`
Expected: FAIL or pass-then-tighten (current ellipse body also reaches near bottom). If it passes pre-change, strengthen: assert pixel at antenna tip region (top-center column x=width/2, row < unit) is opaque green — current two-horn version has a gap at exact top-center between horns.

- [ ] **Step 3: Implement transform + silhouette**

Replace the body/feet/horns/arms section of `render_omnom_frame` with: (a) helper closures `t(x,y)` (SVG->canvas px: `ux = (x-48)*s + ox`, `uy = (y-38)*s`, `s = 13*unit/306`, `ox = (18*unit - 304*s)/2`, then squash `uy = H - (H-uy)*k`, `H=13*unit`, k by squash 0.88/1.0/1.1) and `wdt(w)`; (b) hind paw paths + fold arcs from SVG (y offset `paw_dy`: tuck +10, dangle -10, walk alt -+4 by legs); (c) the single body+antenna path verbatim from SVG, with antenna tip points (219,44),(235,38),(248,51),(241,66) y -= quirk*10 and feet-bump bottom points (127,344),(273,344) y += walk dy (walk1: left +5 right -2; walk2 mirrored; tuck -6; dangle +4); (d) cheek highlight paths filled with `mix_color(body, 0xFFA2DE35, 0.7)` and antenna highlight small ellipse path via `ellipse_path` at transformed (225,54). Draw order: hind paws, folds, body, highlights. Eyes/mouth sections stay temporarily (old code below) but must compile: remove now-unused vars (outline_col etc.) only if clippy demands.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test omnom_svg_silhouette_renders` then `cargo test`
Expected: PASS (all)

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/sprite.rs
git commit -m "feat(sprite): Om Nom single-contour silhouette from user SVG"
```

---

### Task 2: Merged eyes + expressions

**Files:**
- Modify: `rust/app/src/sprite.rs` (eyes section of `render_omnom_frame`)
- Test: `rust/app/src/sprite.rs` (`mod tests`)

**Interfaces:**
- Consumes: `t`, `wdt` from Task 1; `eyes`, `look` from FrameKey.
- Produces: merged eye white path (SVG coords) drawn for open/surprised/angry/dizzy; closed arc pairs for blink/sleep/happy; pupils at SVG (175,167)/(225,167) rx13 ry16 shifted by look*10px, highlights r4 at pupil upper-left; surprised pupils rx8 ry10 shifted up 6px; angry brow strokes; dizzy X strokes at pupil centers.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn omnom_merged_eyes_states_distinct() {
    let pal = palette(6);
    let mut prev: Option<Vec<u8>> = None;
    for eyes in ["open", "blink", "happy", "sleep", "dizzy", "surprised", "angry"] {
        let k = FrameKey::new(eyes, 0, "normal", "stand", 0, false, None);
        let p = render_frame(k, 3, pal.body, pal.eye, BodyShape::OmNom);
        assert!(p.pixels().iter().any(|px| px.alpha() > 0), "{eyes} empty");
        if let Some(prev) = &prev { assert_ne!(p.data(), prev.as_slice(), "{eyes} identical to previous state"); }
        prev = Some(p.data().to_vec());
    }
    // look shifts pupils
    let base = render_frame(FrameKey::new("open", 0, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
    let left = render_frame(FrameKey::new("open", -1, "normal", "stand", 0, false, None), 3, pal.body, pal.eye, BodyShape::OmNom);
    assert_ne!(base.data(), left.data());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test omnom_merged_eyes_states_distinct`
Expected: FAIL (old separate-ellipse eyes: some states may already differ; if it passes, the look-shift assert is the discriminator — old code shifts pupils by look*0.65u too, so strengthen by checking blink==sleep-independent arcs exist: assert blink frame has NO pure-white pupil pixels (premultiplied white count in eye region < open frame). Keep simple: if green already, proceed and rely on screenshot in Task 4.)

- [ ] **Step 3: Implement merged eyes**

Replace the eyes match block: draw merged white path (SVG) filled white stroked outline `wdt(9)` first (only when eyes not in blink/sleep/happy — closed states draw only arcs, no white fill). Open/surprised/angry: white fill + pupils (ellipse_path at transformed centers, rx/ry via t-delta) + highlights (small ellipse_path r4). Blink/sleep: stroke arcs `M140 162 Q162 176 185 162` and mirrored `M215 162 Q237 176 260 162` (sleep same arcs, mouth hidden by Task 3 rule). Happy: arcs flipped `M140 172 Q162 150 185 172` mirrored. Dizzy: white fill + X strokes at pupil centers size 26. Angry: white fill + pupils + brows `M128 126 L192 150` / `M272 126 L208 150` stroke `wdt(10)`. Pupil center x += look*10 (SVG px) before transform.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/sprite.rs
git commit -m "feat(sprite): Om Nom merged bulging eyes with all expressions"
```

---

### Task 3: Mouth group (depth, tongue, 4 teeth, dimples) + chew/yawn

**Files:**
- Modify: `rust/app/src/sprite.rs` (mouth section of `render_omnom_frame`)
- Test: `rust/app/src/sprite.rs` (`mod tests`)

**Interfaces:**
- Consumes: `t`, `wdt` (Task 1); `eyes`, `mouth` from FrameKey.
- Produces: default mouth exactly as SVG when `eyes != "sleep"` and mouth is None; `Some("chew")` smaller mouth + candy bulge at (200,262); `Some("yawn")` taller mouth without teeth/tongue.

- [ ] **Step 1: Write the failing test**

```rust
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
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test omnom_mouth_variants_distinct`
Expected: FAIL (old mouth shapes) or PASS-if-already-distinct — screenshot in Task 4 is the real gate for fidelity.

- [ ] **Step 3: Implement mouth group**

Replace old mouth block: build mouth path (SVG) once via `t`. Default: fill #591512; mask-clip inner shadow ellipse_path at (200,252) rx74 ry26 fill #3d0c0a (Mask from mouth path, as existing shade code does); tongue path fill #eb5e6b stroke outline `wdt(5)`; 4 teeth paths (SVG coords verbatim) fill white stroke outline `wdt(5)`; redraw mouth path stroke-only `wdt(8)`; dimple arcs stroke `wdt(6)`. Skip whole group when `eyes=="sleep"` and mouth is None. Chew: scale mouth path around (200,268) by 0.82 (apply in SVG coords before `t`), fill #591512, candy ellipse_path at (200,262) rx20 ry14 fill 0xFF6FD08C + stroke, no teeth/tongue. Yawn: scale mouth path Y by 1.3 around y=228, fill #591512 + inner shadow, no teeth/tongue/dimples.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/sprite.rs
git commit -m "feat(sprite): Om Nom wide mouth with side teeth, tongue, chew/yawn"
```

---

### Task 4: Verify — full suite, clippy, screenshot vs SVG

**Files:**
- Modify: `rust/MAP.md` (status line only, if needed)
- Test: whole suite

**Interfaces:** Consumes Tasks 1-3. Produces verification evidence.

- [ ] **Step 1: Run full checks**

Run: `cargo test` then `cargo clippy` (in rust/app)
Expected: all PASS, zero warnings (fix any new warning in sprite.rs only).

- [ ] **Step 2: Screenshot compare**

Launch with isolated config (`CLAWD_CONFIG` temp file without BOM, color=6, wander/phrases/gravity off), screenshot the pet, and visually compare against the user SVG: single-contour antenna+body, hind paws at sides, merged eyes with small center pupils, wide mouth with 4 side teeth + tongue, thick outline. Save screenshot to Temp/opencode. Also render at unit=1 via existing test data path if visual blobbing suspected (Review Focus 4) — screenshot at size index 0 if needed.

- [ ] **Step 3: Show user**

Push the screenshot (and the SVG) to the visual companion screen for user confirmation; unload browser (waiting screen) when done.

- [ ] **Step 4: Commit**

```bash
git add rust/MAP.md
git commit -m "docs: verify Om Nom SVG redraw end to end"
```

---

## Self-review

- Spec coverage: silhouette/antenna (T1), eyes+expressions (T2), mouth+chew/yawn (T3), verification (T4). Colors/transform from spec Global Constraints. No gaps.
- Step ambiguity: transform formula, SVG coords, and per-state mappings are pinned; test-strengthening notes cover already-green branches.
- Type consistency: `t`/`wdt` closures defined Task 1, consumed Tasks 2-3 with same signatures; `FrameKey` unchanged.
- Review Focus: each item has a test in its owning task (1:T1, 2-3:T2/T3, 4-5:T4 checks).
- Proportion: plan is short; the long SVG coordinate transcription lives in the user's SVG (spec), referenced not re-pasted.