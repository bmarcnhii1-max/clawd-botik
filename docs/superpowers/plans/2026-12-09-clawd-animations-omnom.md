# Clawd animations + Om Nom look Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add playful animations (eat, dance, sneeze, yawn, idle breathing) and a closer Om Nom look to the Rust Clawd desktop pet without regressing the ported behavior.

**Architecture:** New transient states in the pet state machine (`PetState::Eat | Dance | Yawn | Sneeze`) with a shared timer (`transient_until`) that owns the animation slot: gravity/clamping keep running, blink/auto-sleep/wander pause, pointer input cancels. Sprite changes are component-level additions to `FrameKey` (new mouths) and to the Om Nom shape branch; no `FrameKey` type changes.

**Tech Stack:** Rust, eframe/egui 0.38, tiny-skia, muda/tray-icon, serde_json.

**Spec:** docs/superpowers/specs/2026-12-09-clawd-animations-omnom-design.md

## Global Constraints

- No new dependencies; Cargo.toml unchanged.
- Config stays backward compatible: new key `playful` (bool, default true); unknown keys preserved.
- Clawd body geometry and existing-state rendering stay pixel-identical; Om Nom-only details are gated by `BodyShape::OmNom`.
- `FrameKey` changes stay additive: existing fields keep their types; new fields get defaults through constructors (`FrameKey::new` keeps its 7 arguments, Task 9 adds `with_quirk`).
- Clawd (the Python reference app) is not modified.
- Shell is PowerShell on Windows; run commands from `D:\clawd-desktop-public\rust\app` unless stated.
- Commit only the files a task touched; keep commits focused.

## Review Focus

These are the failure modes most likely to bite a real user; each is pinned by a test in the task noted.

1. Press/drag during an Eat/Dance/Yawn/Sneeze animation must cancel it cleanly and never stick (Task 5).
2. An old `config.json` without `playful` must load and default to true (Task 1).
3. Gravity on while dancing: Dance owns `hop_off`; no double hop physics (Task 7).
4. Clicking Feed repeatedly must not stack states or extend animations forever (Task 6).
5. Sleeping pet: press then release yields exactly one Yawn; dragging cancels it (Task 8).

---

### Task 1: `playful` config key

**Files:**
- Modify: `rust/app/src/config.rs` (defaults, near other bool keys)
- Test: `rust/app/src/config.rs` (existing `mod tests`)

**Interfaces:**
- Produces: `cfg.get_bool("playful")` defaults to `true` for any config, including old files without the key.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn playful_defaults_true() {
    let d = defaults();
    assert_eq!(d.get("playful"), Some(&serde_json::json!(true)));
    // old config files without the key still read true
    let old: Map<String, Value> = Map::new();
    let cfg = Config::from_map(old, std::path::PathBuf::from("test.json"));
    assert!(cfg.get_bool("playful"));
}
```

(Adapt constructor names to the existing test helpers in config.rs; if tests build a `Config` differently, reuse that helper.)

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test playful_defaults_true`
Expected: FAIL (key missing)

- [ ] **Step 3: Add the default**

In `defaults()` add `m.insert("playful".into(), json!(true));`. Do not touch coercion code: `get_bool` already handles missing keys and bool coercion; verify that old configs get the default through the existing `coerce` path.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test playful_defaults_true`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/config.rs
git commit -m "feat(config): playful key defaulting to true"
```

---

### Task 2: Phrases and menu labels

**Files:**
- Modify: `rust/app/src/phrases.rs` (`Phrases` struct + RU/UK/EN data + `say` categories later)
- Modify: `rust/app/src/i18n.rs` (menu labels)
- Test: `rust/app/src/phrases.rs`, `rust/app/src/i18n.rs`

**Interfaces:**
- Consumes: existing `Phrases` static data and `get_phrases(lang)`.
- Produces: new `Phrases` fields `eat`, `dance`, `yawn`, `sneeze`, `love` (each `&'static [&'static str]`); i18n keys `"feed"` and `"dance"` present in ru/uk/en.

- [ ] **Step 1: Write the failing test**

Extend the existing `phrases_present_in_every_language` test (or add):

```rust
#[test]
fn new_phrase_categories_present() {
    for lang in ["ru", "uk", "en"] {
        let p = get_phrases(lang);
        assert!(!p.eat.is_empty(), "eat missing for {lang}");
        assert!(!p.dance.is_empty(), "dance missing for {lang}");
        assert!(!p.yawn.is_empty(), "yawn missing for {lang}");
        assert!(!p.sneeze.is_empty(), "sneeze missing for {lang}");
        assert!(!p.love.is_empty(), "love missing for {lang}");
    }
}
```

The existing `i18n_keys_match` test automatically fails if `"feed"`/`"dance"` exist in one language only, so add them to RU first.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test new_phrase_categories_present i18n_keys_match`
Expected: FAIL (fields/keys missing)

- [ ] **Step 3: Add fields and data**

Add the five fields to `struct Phrases` and fill short, in-character lines for RU/UK/EN (2-4 each; eat mentions candy, dance a beat, yawn sleepiness, sneeze `апчхи/achoo/апчхі`, love affection). Add i18n entries `("feed", ...)` and `("dance", ...)` to all three languages (`Покормить` / `Танец`, `Годувати` / `Танець`, `Feed` / `Dance`).

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/phrases.rs rust/app/src/i18n.rs
git commit -m "feat(i18n): phrases and labels for new animations"
```

---

### Task 3: Sprite mouths and particles

**Files:**
- Modify: `rust/app/src/sprite.rs` (`render_frame` mouth match; `particle_pixmap`)
- Test: `rust/app/src/sprite.rs` (`mod tests`)

**Interfaces:**
- Consumes: `FrameKey::new(eyes, look, arms, legs, squash, blush, mouth)`, `render_frame(key, unit, body_color, eye_color, shape)`, `particle_pixmap(kind, unit)`.
- Produces: mouth values `"chew"` and `"yawn"` render on both shapes; particle kinds `"candy"` and `"crumb"` in `particle_pixmap`.

- [ ] **Step 1: Write the failing test**

```rust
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
```

(Use the existing `Palette` field names from the file; adjust `pal.body`/`pal.eye` to the real ones.)

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test new_mouths_and_particles_render`
Expected: FAIL (unknown mouth falls through / empty pixmap)

- [ ] **Step 3: Implement**

In the mouth drawing block add `"chew"` (small closed mouth with a candy bulge) and `"yawn"` (large open ellipse, dark fill, no teeth). In `particle_pixmap` add `"candy"` (small green rounded candy with a wrapper) and `"crumb"` (tiny brown square cluster). Exact pixel geometry is yours to tune visually.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/sprite.rs
git commit -m "feat(sprite): chew/yawn mouths and candy/crumb particles"
```

---

### Task 4: Om Nom look

**Files:**
- Modify: `rust/app/src/sprite.rs` (Om Nom shape branch inside `render_frame`)
- Test: `rust/app/src/sprite.rs` (`mod tests`)

**Interfaces:**
- Consumes: the Om Nom branch that currently draws a stem + leaf.
- Produces: horns instead of the sprout, rounder body, eye highlight, stubby limbs. Appearance is a GUI surface (ADR-003): verified by screenshot, tests stay smoke-level.

- [ ] **Step 1: Write the failing test**

```rust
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
```

- [ ] **Step 2: Run test to verify it fails or passes**

Run: `cargo test omnom_look_renders_at_all_sizes`
Expected: PASS already (smoke test) - keep it as the regression net for the redesign.

- [ ] **Step 3: Redesign the Om Nom branch**

Replace the stem + leaf with two small horns (triangles/rounded nubs at the top), use a rounder body ellipse, add a 1-pixel white highlight in the upper-left of each eye, and draw stubby rounded limbs instead of claw arms when `shape == BodyShape::OmNom`. Keep Clawd's branch untouched.

- [ ] **Step 4: Verify**

Run: `cargo test` (all PASS), then build and screenshot the pet to compare visually:

```powershell
$env:CLAWD_INSTANCE_NAME = "ClawdDesktopPet-dev"
Start-Process "D:\clawd-desktop-public\rust\app\target\debug\app.exe"
# take a screenshot of the pet region and inspect it
```

Expected: Om Nom has two horns (no sprout), rounder body, eye highlights; Clawd looks the same as before.

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/sprite.rs
git commit -m "feat(sprite): Om Nom horns, rounder body, eye highlights, stubby limbs"
```

---

### Task 5: Transient state infrastructure

**Files:**
- Modify: `rust/app/src/pet.rs` (`PetState`, `Pet` fields, `tick`, `begin_press`, `compose`)
- Test: `rust/app/src/pet.rs` (`mod tests`)

**Interfaces:**
- Consumes: `PetState`, `tick(now, screen) -> Vec<PetEvent>`, `begin_press(gx, gy, now, events)`.
- Produces:
  - `PetState::Eat | Dance | Yawn | Sneeze`
  - fields `transient_until: f64`, `transient_start: f64`
  - `pub fn is_transient(&self) -> bool`
  - `pub fn start_transient(&mut self, state: PetState, seconds: f64) -> bool` (false if refused)
  - `fn cancel_transient(&mut self)`
  - `fn finish_transient(&mut self, now: f64, events: &mut Vec<PetEvent>)`
  - `fn step_transient(&mut self, now: f64, events: &mut Vec<PetEvent>)`

- [ ] **Step 1: Write the failing tests**

```rust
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
```

(Helpers are new in this task and reused by Tasks 6-9. Field access is fine because tests live in the same module.)

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test transient`
Expected: FAIL (variants/methods missing)

- [ ] **Step 3: Implement**

- Add the four variants and the two fields (initialized `0.0`).
- `start_transient`: refuse when `self.is_transient()`, or state is `Press | Drag | Fly`; otherwise set state, `transient_start = self.now`, `transient_until = self.now + seconds`, clear `hop_active/hop_off/hop_vy`, return true.
- `is_transient`: matches the four variants.
- `cancel_transient`: set state Idle, zero the timer fields.
- In `begin_press`, first line: if transient, `cancel_transient()` (the rest of the function then sets Press as today).
- In `tick`, right after `let mut events = Vec::new();`: if `is_transient()` and `now >= transient_until` -> `finish_transient(now, &mut events)` and continue normal logic; else if transient -> `step_transient`, `step_particles(dt)`, `clamp_to_screen(screen)`, run the existing `process_queue_at` block, return events.
- `finish_transient`: match state -> Eat: `set_expr("happy", 2.0)` + `spawn_particle("heart")`; Dance: `squash_until = now + 0.12`; Yawn: `set_expr("happy", 1.2)`; Sneeze: nothing. Then state Idle, `next_action = now + rand::rng().random_range(2.5..5.0)`.
- `step_transient`: Eat -> chew squash via `squash_until`/mouth; Dance -> `hop_off = ((now - transient_start) * std::f64::consts::TAU * 1.5).sin() * self.unit as f64 * 18.0` and spark on beats; Yawn/Sneeze -> expressions only. (Full per-state behavior lands in Tasks 6-8; this task only needs the timeout/cancel/pause behavior.)
- `compose`: add early branches for the four states (chew mouth for Eat, wave arms for Dance, `mouth = Some("yawn")` + squash -1 for Yawn, blink for Sneeze). Breathing is Task 9.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/pet.rs
git commit -m "feat(pet): transient animation states with timeout, cancel and pause"
```

---

### Task 6: Eat animation + Feed menu item

**Files:**
- Modify: `rust/app/src/pet.rs` (`feed`, `step_transient` Eat branch, `say` mapping)
- Modify: `rust/app/src/tray.rs` (`TrayAction::Feed`, `TrayItems::feed`, menu id `"feed"`)
- Modify: `rust/app/src/main.rs` (`handle_tray_actions` arm)
- Test: `rust/app/src/pet.rs`

**Interfaces:**
- Consumes: `start_transient`, `spawn_particle`, `say`, `TrayAction`.
- Produces: `pub fn feed(&mut self, events: &mut Vec<PetEvent>)`; `TrayAction::Feed`.

- [ ] **Step 1: Write the failing tests**

```rust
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
    // run to the end
    for t in 1..40 { pet.tick(10.0 + t as f64 * 0.1, test_screen()); }
    assert_eq!(pet.state, PetState::Idle);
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
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test feed_`
Expected: FAIL (`feed` missing)

- [ ] **Step 3: Implement**

- `feed`: `if self.start_transient(PetState::Eat, 2.2) { self.say("eat", events); }`.
- `say`: add `"eat" => p.eat, "dance" => p.dance, "yawn" => p.yawn, "sneeze" => p.sneeze, "love" => p.love`.
- `step_transient` Eat: at start spawn a `"candy"` particle above the pet (falling: positive `vy`, ttl 0.9); alternate chew squash at ~6 Hz via `squash_until`; every other chew spawn a `"crumb"` particle.
- tray.rs: add `TrayAction::Feed`, a `feed` MenuItem with id `"feed"` after `sleep_now`, text `t.get("feed")`, mapping `"feed" => TrayAction::Feed` in the id match, and `items.feed.set_text(t.get("feed"))` in `sync`.
- main.rs `handle_tray_actions`: `TrayAction::Feed => self.pet.feed(&mut events)`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/pet.rs rust/app/src/tray.rs rust/app/src/main.rs
git commit -m "feat(pet): eat animation with candy and feed menu item"
```

---

### Task 7: Dance animation + playful random trigger

**Files:**
- Modify: `rust/app/src/pet.rs` (`dance`, `step_transient` Dance branch, `maybe_playful` call in `step_ground`)
- Modify: `rust/app/src/tray.rs` (`TrayAction::Dance`, menu id `"dance"`)
- Modify: `rust/app/src/main.rs` (`handle_tray_actions` arm)
- Test: `rust/app/src/pet.rs`

**Interfaces:**
- Consumes: `start_transient`, `cfg.get_bool("playful")`.
- Produces: `pub fn dance(&mut self, events: &mut Vec<PetEvent>)`; `fn maybe_playful(&mut self, now: f64, events: &mut Vec<PetEvent>)`; `TrayAction::Dance`.

- [ ] **Step 1: Write the failing tests**

```rust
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
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test dance_`
Expected: FAIL (`dance` missing)

- [ ] **Step 3: Implement**

- `dance`: `if self.start_transient(PetState::Dance, 3.0) { self.say("dance", events); }`.
- `step_transient` Dance: `hop_off` follows the sine from Task 5; on each beat (phase crosses 0.5) spawn a `"spark"` particle.
- `maybe_playful`: return unless `cfg.get_bool("playful")`; with probability 0.12 start Dance (0.6) or Sneeze (0.4). Call it in `step_ground` right after `self.next_action = now + ...` and before the wander roll (only when state is Idle).
- tray.rs / main.rs: same pattern as Task 6 with id `"dance"`, label `t.get("dance")`, `TrayAction::Dance => self.pet.dance(&mut events)`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/pet.rs rust/app/src/tray.rs rust/app/src/main.rs
git commit -m "feat(pet): dance animation and playful random triggers"
```

---

### Task 8: Sneeze, Yawn and love reaction

**Files:**
- Modify: `rust/app/src/pet.rs` (`woke_at` field, `begin_press`, `release`, `step_transient`)
- Test: `rust/app/src/pet.rs`

**Interfaces:**
- Consumes: `start_transient`, `release(now, screen, events)`.
- Produces: `woke_at: Option<f64>`; `pet_started: f64`; yawn on wake-tap; drag cancels it; love phrase after long petting.

- [ ] **Step 1: Write the failing tests**

```rust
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
    // a following normal tap does not yawn again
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
    pet.now = 100.0;
    pet.state = PetState::Pet;
    pet.pet_started = 91.0; // petted for 9 s
    let mut ev = Vec::new();
    pet.end_pet(100.0, &mut ev);
    let love = get_phrases("ru").love;
    assert!(ev.iter().any(|e| matches!(e, PetEvent::Say(t, _) if love.contains(&t.as_str()))));
    assert!(pet.particles.iter().any(|p| p.kind == "heart"));
}

#[test]
fn sneeze_is_brief() {
    let mut pet = test_pet();
    pet.now = 10.0;
    assert!(pet.start_transient(PetState::Sneeze, 0.6));
    pet.tick(10.7, test_screen());
    assert_eq!(pet.state, PetState::Idle);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test yawn sneeze`
Expected: FAIL (no yawn on release)

- [ ] **Step 3: Implement**

- Add `woke_at: Option<f64>` (init None). In `begin_press`'s `if was_sleeping` block: `self.woke_at = Some(now);`.
- In `release`'s `PetState::Press` arm: take `woke_at`; if `now - t < 1.0` set state Idle and `start_transient(PetState::Yawn, 1.2)`; else call `tap` as today.
- Add `pet_started: f64` (init 0.0), set in `start_pet(now)`. In `end_pet`: if `now - pet_started > 8.0`, spawn 3 hearts and `say("love")` instead of the random pet phrase.
- `step_transient` Sneeze: squash -1 for the first half, blink eyes for the second half, spawn one "spark" at the transition. Sneeze also `say("sneeze")` at start when triggered by `maybe_playful`.
- `step_transient` Yawn: mouth `"yawn"`, squash -1, eyes sleep for the first half then open.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 5: Commit**

```bash
git add rust/app/src/pet.rs
git commit -m "feat(pet): yawn after waking and sneeze reaction"
```

---

### Task 9: Idle breathing, horn twitch, tail sway + full verification

**Files:**
- Modify: `rust/app/src/pet.rs` (`compose` Idle branch)
- Modify: `rust/app/src/sprite.rs` (`FrameKey.quirk`, `with_quirk`, render offsets)
- Modify: `rust/MAP.md` (status line)
- Test: `rust/app/src/pet.rs`, `rust/app/src/sprite.rs`

**Interfaces:**
- Consumes: `compose() -> FrameKey`.
- Produces: idle breathing squash (lowest priority); `FrameKey::with_quirk(i32)` and a `quirk` render offset.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn idle_quirk_twitches_periodically() {
    let mut pet = test_pet();
    pet.state = PetState::Idle;
    pet.hop_active = false;
    pet.now = 1.0; // outside the twitch window
    assert_eq!(pet.compose().quirk, 0);
    pet.now = 4.1; // inside the 0.15 s twitch window every 4 s
    assert_eq!(pet.compose().quirk, 1);
}

#[test]
fn quirk_changes_the_rendered_frame() {
    let pal = palette(6);
    let base = FrameKey::new("open", 0, "normal", "stand", 0, false, None);
    let a = render_frame(base, 3, pal.body, pal.eye, BodyShape::OmNom);
    let b = render_frame(base.with_quirk(1), 3, pal.body, pal.eye, BodyShape::OmNom);
    assert_ne!(a.data(), b.data());
}

#[test]
fn idle_breathing_alternates_squash() {
    let mut pet = test_pet();
    pet.state = PetState::Idle;
    pet.hop_active = false;
    pet.now = 10.0 / 1.2; // (now*1.2) = 10 -> even
    let a = pet.compose().squash;
    pet.now = 11.0 / 1.2; // odd
    let b = pet.compose().squash;
    assert_eq!(a, 0);
    assert_eq!(b, 1);
    // Press overrides breathing
    pet.state = PetState::Press;
    pet.now = 10.0 / 1.2;
    assert_eq!(pet.compose().squash, 1);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test idle_breathing_alternates_squash`
Expected: FAIL

- [ ] **Step 3: Implement**

In `sprite.rs` add `pub quirk: i32` to `FrameKey` (set 0 in `new`, add `pub fn with_quirk(mut self, quirk: i32) -> Self`), destructure it in `render_frame`, and offset the Om Nom horns (or Clawd arms) by 1 px when `quirk == 1`.

At the end of `compose`, before returning: if state Idle, no hop, `squash == 0`, and `now >= squash_until`, set `squash = ((now * 1.2) as i64 % 2) as i32`. Also in Idle: `quirk = if (now % 4.0) < 0.15 { 1 } else { 0 }`.

- [ ] **Step 4: Run all checks**

Run: `cargo test` then `cargo clippy`
Expected: all tests PASS, zero warnings

- [ ] **Step 5: Manual GUI pass**

Build and run with `CLAWD_INSTANCE_NAME=ClawdDesktopPet-dev`, verify: feed shows candy/chewing/hearts; dance bounces; yawn after wake; drag still works during and after animations; Clawd skin unchanged; Om Nom has horns; no rim around the overlay. Update `rust/MAP.md` status line with what was verified.

- [ ] **Step 6: Commit**

```bash
git add rust/app/src/pet.rs rust/app/src/sprite.rs rust/MAP.md
git commit -m "feat(pet): idle breathing, horn twitch, tail sway; verify end to end"
```
