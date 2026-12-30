//! The ClarisWorks viewer as a desktop app: Tauri v2 around the static web viewer
//! (`web/dist`, ADR 0032), which still parses in the webview with the wasm module. This crate
//! adds what a browser cannot do: open files from the OS (file associations, the command
//! line, File > Open, macOS "open with") and save through the native save panel. Decisions
//! and threat model: ADR 0043; use and builds: docs/desktop.md.

pub mod commands;
pub mod documents;
pub mod file_type;
pub mod menu;
pub mod save;
pub mod smoke;
pub mod window;

use std::time::Duration;

use documents::OpenedDocuments;
use smoke::Smoke;

/// Starts the app; returns when the last window closes.
///
/// # Panics
/// When the webview cannot start (no `webkit2gtk` / `WebView2` runtime).
pub fn run() {
    let documents = OpenedDocuments::default();
    for path in file_type::paths_from_args(std::env::args_os().skip(1)) {
        if !documents.grant(&path) {
            eprintln!("cwk-desktop: not a readable file: {}", path.display());
        }
    }
    let smoke = Smoke::from_env();
    smoke.arm(Duration::from_secs(90));
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(documents)
        .manage(smoke)
        .menu(menu::build)
        .on_menu_event(|app, event| menu::handle(app, &event))
        .invoke_handler(tauri::generate_handler![
            commands::take_opened,
            commands::read_opened,
            commands::save_as,
            commands::report
        ])
        .setup(|app| {
            window::create(app)?;
            Ok(())
        })
        .on_page_load(|webview, payload| {
            eprintln!(
                "cwk-desktop: page {:?}: {}",
                payload.event(),
                payload.url().path()
            );
            let _ = webview;
        })
        .build(tauri::generate_context!())
        .expect("cannot start the webview");
    app.run(on_event);
}

#[allow(clippy::needless_pass_by_value)] // the signature Tauri's run loop calls
fn on_event(app: &tauri::AppHandle, event: tauri::RunEvent) {
    // macOS: double-click, "open with" and drops on the Dock icon arrive as file URLs.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    if let tauri::RunEvent::Opened { urls } = &event {
        menu::grant_and_notify(app, urls.iter().filter_map(|u| u.to_file_path().ok()));
    }
    let _ = (app, event);
}

#[cfg(test)]
#[path = "config_test.rs"]
mod config_test;
