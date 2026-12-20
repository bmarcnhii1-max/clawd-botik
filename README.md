<p align="center">
  <a href="README.md"><strong>English</strong></a> | 
  <a href="README.uk.md"><strong>Українська</strong></a> | 
  <a href="README.ru.md"><strong>Русский</strong></a>
</p>

# Clawd — Desktop AI Pet

A delightful pixel pet for your Windows desktop. Watch it walk, sleep, yawn, sneeze, and dream. Interact with it through clicks and drags. Chat with it using any OpenAI-compatible AI API or a local Ollama model.

Starting with v1.1.0, Clawd is written in Rust (egui) and ships as a single portable `Clawd.exe` with no runtime dependencies. Your existing `config.json` keeps working.

## Features

- Transparent always-on-top pixel pet with smooth animations: breathing, paw waves, random dance, sneeze, yawn, sleep dreams
- Full interaction support: drag, throw, pet, and tap
- Physics simulation: gravity, autonomous walking, sleeping, and dream bubbles
- Nine color palettes and four size options, including the round Om Nom body shape (closed-mouth smile by default; open mouth only while yawning or eating)
- Multi-language UI: English, Russian, Ukrainian
- AI-powered chat with conversation history
- Cloud AI mode: works with any OpenAI-compatible API endpoint
- Local AI mode: run privately with Ollama (fast replies, no extended thinking)
- System tray integration with single-instance protection
- Optional autostart, click-through mode, and update checker

## Requirements

- **OS**: Windows 10/11 (primary platform, fully tested). Linux builds from source with the Rust toolchain (egui/winit, X11/Wayland) are less tested.
- **Rust**: only needed to build from source (stable toolchain via [rustup](https://rustup.rs))
- **Ollama**: optional, only needed for local AI models

## Quick Start (Windows)

**Option A — download and run** (no build needed):

Download `Clawd.exe` from the [latest release](https://github.com/bmarcnhii1-max/clawd-botik/releases/latest) and run it.

**Option B — build from source:**

```powershell
git clone https://github.com/bmarcnhii1-max/clawd-botik.git
cd clawd-botik\rust\app
cargo build --release
.\target\release\app.exe
```

## Quick Start (Linux)

Build from source (needs a Rust toolchain plus the usual winit/egui system libraries for X11/Wayland):

```bash
git clone https://github.com/bmarcnhii1-max/clawd-botik.git
cd clawd-botik/rust/app
cargo build --release
./target/release/app
```

Update later with `git pull` and rebuild. Windows-only helper scripts (`setup_local_model.ps1`) are skipped on Linux; install Ollama from its official installer instead. `config.json` and `.env` work the same on all platforms.

Pet tiny/wrong shape? Right-click → **Size** (Large) + **Color** → **Om Nom**.

## AI Configuration

Clawd works perfectly fine without AI (it will walk, sleep, and dream). Chat requires either a cloud API or a local Ollama model.

### Option 1: Cloud API (OpenAI-compatible)

**Via UI:**
1. Right-click the pet → **AI settings…**
2. Enter your API URL, API key, and model name
3. Save and start chatting

**Via config file:**
1. Copy `config.example.json` to `config.json`
2. Edit the AI settings
3. Restart Clawd

(`config.json` is git-ignored)

### Option 2: Environment variables

Create or edit `.env`:

```dotenv
CLAWD_AI_BASE_URL=https://api.example.com/v1
CLAWD_AI_MODEL=model-name
CLAWD_AI_KEY=your-api-key
```

Environment variables override `config.json` values. (`.env` is git-ignored)

### Option 3: Local Ollama model

**Automated setup (Windows):**
```powershell
powershell -ExecutionPolicy Bypass -File .\setup_local_model.ps1
```
This downloads Gemma 4 E2B (~3.1 GB) and configures it automatically.

**Manual setup (all platforms):**
```bash
ollama pull gemma4:e2b
```
Then set `ai_local_model` to `gemma4:e2b` in `config.json`, and select **AI model → Local — Gemma 4 E2B** in the tray menu.

## Controls

| Action | Effect |
|--------|--------|
| **Left click** | Tap or pet the pet |
| **Triple left click** | Open the AI chat |
| **Drag** | Move the pet around the screen |
| **Drag + throw** | Flick the pet to make it fly |
| **Drag + shake** | Cycle through languages: English → Russian → Ukrainian |
| **Right click** | Open context menu |
| **Double-click tray icon** | Toggle pet visibility |

**Behavior:** The pet automatically falls asleep after 3 minutes of inactivity and may show dream bubbles while sleeping.

## Building a Windows Executable

```powershell
cd rust\app
cargo build --release
```

Output: `rust\app\target\release\app.exe` (~12 MB single file, no runtime dependencies). Rename it to `Clawd.exe` for distribution.

**Note:** Models, `config.json`, `.env`, and build artifacts are *not* bundled—keep them in the same directory as the executable.

## Project Structure

| Path | Purpose |
|------|---------|
| `rust/app/src/main.rs` | Entry point, tray menu wiring, single-instance protection |
| `rust/app/src/pet.rs` | Pet behavior, animations, physics, drag/shake handling |
| `rust/app/src/sprite.rs` | Sprite frames, palettes, Om Nom SVG paths |
| `rust/app/src/bubble.rs` | Speech bubbles and dream visualizations |
| `rust/app/src/dialogs.rs` | Chat window and settings UI |
| `rust/app/src/ai_client.rs` | HTTP client for OpenAI-compatible APIs |
| `rust/app/src/config.rs` | Configuration management and `.env` loading |
| `rust/app/src/i18n.rs` | Internationalization (language support) |
| `rust/app/src/phrases.rs` | Pet dialogue, dreams, and AI system prompts |
| `rust/app/src/tray.rs` | System tray icon and menu |
| `rust/app/src/platform.rs` | Windows integration (cursor, work area, DWM, autostart) |
| `setup_local_model.ps1` | Helper script for local Ollama model setup (Windows) |

## Code Signing

Clawd is applying to the SignPath Foundation for free code signing of Windows release binaries. After approval, GitHub Actions releases will be signed via SignPath.io. See [CODE_SIGNING.md](CODE_SIGNING.md) for details.

## Privacy

**Clawd collects zero telemetry or analytics.** See [PRIVACY.md](PRIVACY.md) for the full privacy policy.

## Security

- **Never commit** `config.json`, `.env`, API keys, downloaded models, or build artifacts
- **Revoke credentials** if they are ever committed or shared (even accidentally)
- `.env.bait` is a decoy file for scanner detection—the app never reads it
- **Network activity** is limited to your configured API endpoint or local Ollama server only
- **No tracking, no telemetry, no analytics**

## Testing

```powershell
cd rust\app
cargo test
cargo clippy
```

Config is stored in `%APPDATA%/Clawd` (Windows) or `~/.config/clawd` (Linux); a legacy `config.json` next to the exe is still honoured for portability. Override with `--config <path>` or `CLAWD_CONFIG=<path>`.

## Contributing

This is a solo hobby project. Feel free to fork and modify for personal use! See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

Special thanks to [@itskotovski](https://t.me/itskotovski) for the original idea that inspired this project.

## License

Licensed under the ApacheNC License, Version 1.0 (Apache-2.0 + No Anthropic).
See [LICENSE](LICENSE).