# DECISIONS - Clawd Desktop Pet

## ADR-001: Rewrite the GUI in egui/eframe
Status: accepted (2026-12-08)
Context: The original is PySide6 (Qt). The final app must be pure Rust; no Rust Qt
binding is a drop-in for PySide6. The pet is custom-painted; dialogs are simple forms.
Decision: egui/eframe for every window (pet, bubble, dialogs, chat).
Alternatives: slint (weaker custom painting and tray story), tauri (web UI, not pure
Rust logic), iced (more ceremony for free-form painting and modal dialogs).
Consequences: visual output differs pixel-wise from Qt; behavior and layout are ported
by hand and verified by running the app.

## ADR-002: Final state is a pure Rust binary; unit bridges are scaffold only
Status: accepted (2026-12-08)
Context: rust-anything unit flow proves Python behavior through PyO3 bridges.
Decision: unit crates (if any) get --end-state scaffold, are deleted at lift; the app
in rust/app never imports Python.
Consequences: no PyO3 in the shipped app.

## ADR-003: Equivalence bar for a GUI app
Status: accepted (2026-12-08)
Context: The app has no CLI/HTTP surface to replay: it is a Qt event loop with a tray icon.
Decision: pure-logic units are held to recorded unit cases where bridging is practical;
GUI units are held to manual run checks (window behavior, interactions). app record /
replay / front-door / lift machinery for process-based apps does not apply; MAP.md tracks units.
Consequences: the proof for the GUI layer is manual, documented in HANDOFF notes.

## ADR-004: Config file stays compatible with config.json
Status: accepted (2026-12-08)
Context: Users have existing config.json files; the Python app also preserves unknown keys.
Decision: same keys, defaults and coercion rules as config.py; unknown keys preserved on save.
Consequences: a user can switch between Python and Rust builds with one config.

## ADR-005: Crate choices
Status: accepted (2026-12-08)
Decision: eframe/egui (GUI), tiny-skia (sprite rasterization), ureq + serde_json (AI client),
tray-icon + muda (tray), serde/serde_json (config), rand (wander/blink), interprocess
(single instance), winreg (autostart on Windows).
Consequences: all pure-Rust crates; no C toolchain required.

## ADR-006: New features after parity
Status: accepted (2026-12-08)
Context: The user asked for more animations and a closer Om Nom at the same time as the port.
Decision: port existing behavior first; add animations and improve Om Nom only after the
Rust app reaches feature parity (a port that changes behavior cannot be told from a regression).
Consequences: new features are a second change set on top of the port.
