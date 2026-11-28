// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Must run first, while the process is still single-threaded.
    #[cfg(target_os = "linux")]
    pos_tauri_lib::linux_webview::apply_defaults();
    pos_tauri_lib::maintenance::run_process_if_requested();
    pos_tauri_lib::run()
}
