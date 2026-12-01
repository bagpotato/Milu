#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod menu;
mod pet_state;
mod sound;
mod sprites;
mod taskbar;
mod win_app;

use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

fn enable_per_monitor_dpi() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

fn main() {
    enable_per_monitor_dpi();

    if std::env::args().any(|arg| arg == "--check") {
        if let Err(err) = win_app::run_self_check() {
            eprintln!("CHECK FAILED: {err}");
            std::process::exit(1);
        }
        return;
    }

    if let Err(err) = win_app::run_app() {
        eprintln!("Error al iniciar Milu: {err}");
        std::process::exit(1);
    }
}
