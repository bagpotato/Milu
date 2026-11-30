# Milu — Windows Taskbar Virtual Cat Pet (Rust)

A lightweight, native Windows desktop virtual pet written entirely in **Rust** using the Win32 API (`windows-sys`), rendered at **60 FPS** with true per-pixel transparency on top of the taskbar and open windows.

![Milu Demo](assets/demo.gif)

---

## Features

- **Switchable Black & White Cats:** Toggle anytime between the **Black Cat** and **White Cat** skins, both designed with high-contrast pixel art for light and dark Windows themes and matching System Tray icons.
- **Smooth 60 FPS Engine (`16 ms` tick):**
  - Expanded pixel-art cycles (`Walk`, `Idle` with progressive blink, `Groom`, `Eat`, `Scratch`, `Sleep`, `Drag`, and `Fall`).
  - Smooth walking acceleration, elastic squash & stretch on jumps/landings, velocity-based sway when dragged, and floating alpha-faded `♥` / `zZz` particles.
- **Interactive Taskbar Props:**
  - **Bed:** The cat walks over and curls up on the cushion to sleep.
  - **Food & Water Bowls:** 4 visual kibble levels that decrease as the cat eats and refill on click.
  - **Scratching Post:** Sisal rope post with a dangling pom-pom toy that swings while scratching or when clicked.
- **Window Climbing & Placement:**
  - Real-time detection of open window top edges via DWM (`DwmGetWindowAttribute` + Z-order occlusion handling).
  - Autonomously jumps onto reachable windows or lands wherever you drop it; rides along if you move the window and falls gently if you close or minimize it.
- **Persistent Settings:** Automatically saves skin, scale (`40px` / `60px` / `80px`), toggles, and prop positions in `config.json`.

---

## Controls

| Action | Result |
| :--- | :--- |
| **Left-click** (cat) | Pet the cat (shows a floating `♥` and does a happy hop) |
| **Drag & drop** (cat) | Move it anywhere on screen or place it onto a window |
| **Double-click / Middle-click** (cat) | Instantly switch between **Black Cat** and **White Cat** |
| **Left-click** (bed / bowls / scratcher) | Call the cat to sleep, refill & eat, or scratch |
| **Drag & drop** (bed / bowls / scratcher) | Reposition any prop along the taskbar |
| **Right-click** (cat, props, or tray icon) | Open the context menu with all options |

---

## Requirements & Build

- **OS:** Windows 10 / 11 (`x86_64-pc-windows-msvc`)
- **Toolchain:** [Rust & Cargo](https://www.rust-lang.org/)

```powershell
# Run unit tests
cargo test

# Build and run directly
cargo run --release

# Build an optimized windowless executable
cargo build --release
.\target\release\milu.exe

# Quick headless self-check (sprites, physics, taskbar & DWM)
cargo run --release -- --check
```

### Windows Installer (`.msi`)

You can install Milu using `Milu-0.1.0-x64.msi` (per-user installation in `%LocalAppData%\Programs\Milu`, no admin rights required, creates Start Menu & Desktop shortcuts), or build the `.msi` directly from source on Windows:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\installer\build_msi.ps1
```

---

## Project Structure

```text
.
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── README.md
├── assets/
│   └── demo.gif        # Animated preview
├── installer/
│   └── build_msi.ps1   # Native Windows Installer (.msi) builder script
└── src/
    ├── main.rs         # Entry point, per-monitor DPI awareness, and --check mode
    ├── config.rs       # Persistence in config.json
    ├── sprites.rs      # 60 FPS pixel-art renderer, Black/White skins, and props
    ├── taskbar.rs      # Taskbar bounds and DWM window ledge detection
    ├── pet_state.rs    # State machine, jump physics, and autonomous behavior
    └── win_app.rs      # Layered Win32 windows, drag handling, menu, and System Tray
```
