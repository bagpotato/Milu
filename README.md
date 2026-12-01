# Milu — Windows Taskbar Virtual Cat Pet (Rust)

A lightweight, native Windows desktop virtual pet written entirely in **Rust** using the Win32 API (`windows-sys`), rendered at **60 FPS** with true per-pixel transparency on top of the taskbar and open windows.

![Milu Demo](assets/demo.gif)

---

## Features

- **Pixel-Art Customization Panel** (two tabs, *Aspecto* and *Cuidados*, with a live preview of Milu):
  - **7 Coat Colors & Patterns:** Black, White, Orange Tabby, Blue-Gray, Calico (Tricolor), Siamese, and Tuxedo.
  - **5 Eye Colors:** Coat Default, Golden Amber, Sky Blue, Emerald Green, and Heterochromia (Blue / Amber).
  - **4 Physical Builds (*Forma Física*):** Slim & Agile, Normal, Chubby (*Chonky*), and Fluffy (with extra fur tufts).
  - **8 Hats & Seasonal Outfits:** None, **Propeller Hat (*Gorro Cóptero* with a spinning 60 FPS top blade)**, Spring Flower Crown, Summer Sun Hat & Sunglasses, Autumn Beret & Scarf, Winter Santa Hat & Scarf, Halloween Witch Hat, and Royal Crown & Collar.
- **Synthesized Purring & Meow Sounds:**
  - Procedural 16-bit PCM WAV audio synthesized directly in memory and played asynchronously via `PlaySoundW` (gentle purring when petted or sleeping, pleading meows when bowls are empty, annoyed meows when dizzy or angry, and a toggle to mute/unmute).
- **Lively Emotions & Reactions:**
  - **Food & Water Depletion + Begging:** Both the kibble bowl (`0..=3`) and the water bowl (`0..=3`) deplete as Milu eats and drinks. When a bowl runs dry, Milu sits up waving its front paws with a speech bubble and meows until you refill it.
  - **High-Fall Dizziness (*Mareado*):** Dropping Milu from high up makes it land squashed with spinning stars orbiting its head.
  - **Annoyance & Anger (*Enojado*):** Spam-clicking or vigorously shaking Milu while dragging makes it arch its back, bristle its fur, hiss, and display a pulsing anger mark (`💢`).
- **Interactive Taskbar Props & Scratching Post Perch Hitbox:**
  - **Bed:** Milu walks over and curls up on the cushion to sleep and purr.
  - **Food & Water Bowls:** Visual kibble and water levels that decrease as Milu eats/drinks and refill on click.
  - **Scratching Post with Top Hitbox:** Sisal rope post with a swinging pom-pom toy **plus an upper platform hitbox** so Milu can jump onto or be placed right on top of the scratching post.
- **Window Climbing & Placement:**
  - Real-time detection of open window top edges via DWM (`DwmGetWindowAttribute` + Z-order occlusion handling).
  - Autonomously jumps onto reachable windows or lands wherever you drop it; rides along if you move the window and falls gently if you close or minimize it.
- **Persistent Settings:** Automatically saves coat, eyes, body build, hat/outfit, scale (`40px` / `60px` / `80px`), sound preference, toggles, and prop positions in `config.json`.

---

## Controls

| Action | Result |
| :--- | :--- |
| **Left-click** (cat) | Pet the cat (shows a floating `♥` and does a happy hop) |
| **Drag & drop** (cat) | Move it anywhere on screen or place it onto a window |
| **Double-click / Middle-click** (cat) | Instantly switch between **Black Cat** and **White Cat** |
| **Left-click** (bed / bowls / scratcher) | Call the cat to sleep, refill & eat, or scratch |
| **Drag & drop** (bed / bowls / scratcher) | Reposition any prop along the taskbar |
| **Right-click** (cat, props, or tray icon) | Open Milu's panel: look, care actions and behaviour toggles (arrow keys + Enter also work, Esc closes) |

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
    ├── menu.rs         # Pixel-art customization panel (custom layered window)
    ├── sound.rs        # Synthesized purr and meow sounds
    └── win_app.rs      # Layered Win32 windows, drag handling, and System Tray
```
