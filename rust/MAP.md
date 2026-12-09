# MAP - Clawd Desktop Pet: full port to Rust

Goal: a pure Rust desktop pet that does everything the original app did, plus more
animations and a better Om Nom body. The original app is kept locally only and is no longer tracked in this repo.

## Status
- Phase: parity + second change set complete (animations + Om Nom look)
- Fallback rate: n/a (GUI app: no app-replay surface; see ADR-003)
- Build: `cargo build` / `cargo test` (50 tests) / `cargo clippy` clean

## Units (state: open | claimed | done)
| Unit | Rust module | State |
|---|---|---|
| i18n | rust/app/src/i18n.rs | done |
| phrases | rust/app/src/phrases.rs | done |
| config | rust/app/src/config.rs | done |
| sprite | rust/app/src/sprite.rs | done |
| ai_client | rust/app/src/ai_client.rs | done |
| bubble | rust/app/src/bubble.rs | done |
| dialogs | rust/app/src/dialogs.rs | done |
| pet_window | rust/app/src/pet.rs | done |
| main | rust/app/src/main.rs + tray.rs | done |

## Verified manually
- pet renders in a transparent always-on-top overlay, tray menu works
- drag moves the pet and persists position on release
- triple click opens the chat viewport
- no rim/border around the overlay (DWM border color/rounding disabled, no
  shadow, window clamped to the screen); click-through toggles by sprite alpha
- second change set: Om Nom horns/rounder body/eye highlights verified by
  screenshot; drag still exact (-90px synthetic) after all animation changes;
  eat/dance/yawn/sneeze/love logic pinned by unit tests (45 total)
- Om Nom redrawn from user-supplied SVG (single-contour antenna+body, hind
  paws, merged eyes, wide mouth with 4 side teeth): verified by screenshot at
  sizes 1 and 0 against the SVG; overlay rim (DWM border+shadow from
  egui-winit undecorated-shadow) fixed and pixel-verified flat (255) across
  window edges over a white backdrop

## Open questions
- (none)
