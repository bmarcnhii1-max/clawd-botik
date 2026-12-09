# Clawd Desktop Pet - second change set: more animations + Om Nom look

Date: 2026-12-09
Status: awaiting approval
Repo: D:\clawd-desktop-public (Python reference in root, Rust app in rust/app)

## Intent and why

The Rust port reached parity with the Python app. The user asked for two things on top
of parity ("и то и то"): more animations and a closer Om Nom look. The goal is a pet
that feels alive and looks like Om Nom, without regressing the ported behavior.

## Goals

- New playful behaviors: feed/eat, dance, sneeze, yawn, love (hearts).
- Cosmetic idle effects: breathing, rare idle quirks (ear/horn twitch, tail sway).
- Om Nom body closer to the original: rounder body, two horns, bigger eyes with
  highlights, stubby limbs, candy in mouth while eating.
- Keep Clawd (default skin) unchanged.

## Non-goals

- No sound, no AI pipeline changes, no new platform integrations, no dialogs redesign.
- No changes to the Python app.

## Anti-goals (failure even if it "works")

- Breaking click-through/hit-test, drag, or config compatibility.
- A noisy pet: random animations must be rare, brief and interruptible.
- Frame cost regressions: no per-frame allocation storms; reuse the frame cache.

## Constraints

- Rust/egui app in rust/app; sprite drawn with tiny-skia (sprite.rs).
- FrameKey components (eyes, look, arms, legs, squash, blush, mouth) stay optional per
  body shape; Clawd ignores Om Nom-only parts.
- Config stays backward compatible: new keys get defaults, unknown keys preserved
  (config.rs behavior).
- No new dependencies.
- Unit-level recorded cases for pure logic (state machine timers/transitions), GUI
  verified manually (ADR-003 equivalence bar).

## Approaches considered

- A. Cosmetic only: idle micro-effects without new states. Cheap, but nothing to
  interact with.
- B. Full states: new triggers and behaviors (eat, dance, reactions). More work, much
  more alive, needs state machine care.
- C. A + B on a short list. Recommended and chosen by the user ("А+B").

User picked A + B.

## Design

### New state machine states (pet.rs)

PetState additions: Eat, Dance, Yawn, Sneeze. They are transient states with a timer
end_at; on timeout they fall back to Idle (and Eat/Dance also set a short cooldown so
random triggers do not loop).

- Eat (about 2.2 s):
  - Trigger: tray/context menu item "Feed" and chat command (local phrase, no AI).
  - Candy particle spawns above the pet, falls, pet opens mouth (mouth = "open"),
    chews (squash alternates 1/-1 at ~6 Hz), crumb particles pop out, then eyes
    happy + blush + heart particle.
- Dance (about 3 s):
  - Trigger: rare random idle roll (config "playful", default true) or menu item.
  - Bounce: hop_off follows a sine, squash alternates, rotation wiggle via existing
    rotation_value, "spark" particles on beats.
- Sneeze (about 0.6 s):
  - Trigger: rare random roll; squash = -1, then 1, eyes blink, one "spark" particle.
- Yawn (about 1.2 s):
  - Trigger: on waking from Sleep; mouth = "open", eyes sleep then open, squash = -1.

All transient states: dragging or pressing cancels them (priority of interactive input
over randomness).

### Cosmetic idle effects (compose() only, no state)

- Breathing: in Idle, squash alternates 0/1 at about 1.2 Hz with lower amplitude than
  Pet.
- Horn twitch: in Om Nom shape only, a 1-frame horn offset every few seconds.
- Tail sway: Clawd shape only, arm offset alternates.

These are pure functions of time, so they need no state machine changes and no config.

### Sprite changes (sprite.rs)

- Om Nom: rounder body ellipse, two small horns on top, larger eyes with a white
  highlight pixel, stubby rounded limbs when body_shape is Om Nom.
- New mouth variants: "chew" (closed with candy bulge), "yawn" (big open).
- Candy pixmap (green candy with wrapper) and crumb particle pixmap.
- New particle kinds: "candy", "crumb" in particle_pixmap.

### Wiring (main.rs, tray.rs)

- Tray/context menu: "Feed" item (i18n key "feed") next to other actions.
- i18n: new keys for the menu item and a few phrases (eat, dance, yawn, sneeze, love)
  in ru/uk/en.
- Chat window: typing "/feed" or clicking a small button is optional; the menu item is
  the primary trigger.

### Config

- New key "playful" (bool, default true): enables random dance/sneeze triggers.
  Existing unknown keys are preserved; defaults() gains the new key.

## Parts decided by the user

- Scope direction: both new animations and Om Nom look ("и то и то").
- Approach: A + B.
- Legal risk of Om Nom resemblance: user accepted it.

## Left to the builder

- Exact sprite geometry constants (body ellipse radii, horn size, eye size) tuned by
  visual inspection.
- Exact durations/frequencies within the ranges above.
- Whether "/feed" chat command is wired now or later (menu item is the primary path).
- Frame-cache details for new mouths/particles.

## Builder check resolutions (my calls, check these)

A fresh builder reviewed the document and asked six questions. I settled them myself;
the user can override any of them.

1. "Keep Clawd unchanged" means its body geometry and existing-state rendering stay
   pixel-identical. New animations are behavioral and run on every skin (they use the
   components each shape supports); Om Nom-only details (horn twitch) are gated by
   body shape. No new branches in render_claw_frame beyond the shared mouths.
2. Yawn does not replace the wake reaction. Waking by press keeps Press + surprised.
   If the press ends as a plain tap right after waking, Yawn plays for 1.2 s instead of
   the normal tap phrase. Dragging cancels it. AI-initiated wake can also yawn.
3. Love needs no new state: petting already emits hearts/blush/happy eyes. The change
   is a "love" phrase after long petting plus a heart burst when Eat finishes.
4. A transient state owns the animation slot: gravity and screen clamping keep
   running, blink/auto-sleep/wander roll are paused, any pointer input cancels the
   state immediately. Dance drives hop_off itself and suppresses step_hop while active.
5. The two horns replace Om Nom's current sprout/leaf (more faithful to Om Nom); the
   horn twitch animates the horns.
6. Breathing reuses the existing integer squash (-1/0/1) at about 1.2 Hz; FrameKey and
   the frame cache keep their types. If it reads too strong on screen, only the
   frequency changes.

## Acceptance checks

- cargo test: existing 27 tests pass; new unit tests for transient state timeouts,
  input cancellation, and sprite rendering of new components.
- cargo clippy: clean.
- Manual: feed via menu shows candy, chewing and hearts; dance looks bouncy; drag still
  works during and after a transient state; Clawd skin unchanged; Om Nom visibly
  rounder with horns; no rim around the overlay.
