//! The menu bar: File > Open... and Save As..., the platform's Edit and Window items, and on
//! macOS the application menu.

use tauri::menu::{Menu, MenuEvent, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_dialog::DialogExt;

use crate::documents::OpenedDocuments;
use crate::file_type::DOCUMENT_EXTENSIONS;

const OPEN: &str = "open";
const SAVE_AS: &str = "save-as";

/// Builds the menu bar.
///
/// # Errors
/// A menu item cannot be created.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let open = MenuItemBuilder::with_id(OPEN, "Open…")
        .accelerator("CmdOrCtrl+O")
        .build(app)?;
    let save = MenuItemBuilder::with_id(SAVE_AS, "Save As…")
        .accelerator("CmdOrCtrl+Shift+S")
        .build(app)?;
    let mut file = SubmenuBuilder::new(app, "File")
        .item(&open)
        .separator()
        .item(&save)
        .separator();
    file = if cfg!(target_os = "macos") {
        file.close_window()
    } else {
        file.quit()
    };
    let edit = SubmenuBuilder::new(app, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;
    let window = SubmenuBuilder::new(app, "Window")
        .minimize()
        .maximize()
        .fullscreen()
        .build()?;
    let menu = Menu::new(app)?;
    if cfg!(target_os = "macos") {
        let name = app.package_info().name.clone();
        let about = PredefinedMenuItem::about(app, None, None)?;
        let app_menu = SubmenuBuilder::new(app, name)
            .item(&about)
            .separator()
            .services()
            .separator()
            .hide()
            .hide_others()
            .show_all()
            .separator()
            .quit()
            .build()?;
        menu.append(&app_menu)?;
    }
    menu.append(&file.build()?)?;
    menu.append(&edit)?;
    menu.append(&window)?;
    Ok(menu)
}

/// Handles a click on one of our items.
pub fn handle<R: Runtime>(app: &AppHandle<R>, event: &MenuEvent) {
    match event.id().as_ref() {
        OPEN => pick_and_open(app),
        SAVE_AS => {
            if let Err(e) = app.emit("cwk-save", ()) {
                eprintln!("cwk-desktop: save as: {e}");
            }
        }
        _ => {}
    }
}

/// The native open panel (on the main thread, so the non-blocking call), then the picked
/// files are granted and the page is told.
fn pick_and_open<R: Runtime>(app: &AppHandle<R>) {
    let handle = app.clone();
    app.dialog()
        .file()
        .set_title("Open ClarisWorks or AppleWorks files")
        .add_filter("ClarisWorks and AppleWorks", &DOCUMENT_EXTENSIONS)
        .add_filter("All files", &["*"])
        .pick_files(move |picked| {
            let paths = picked
                .unwrap_or_default()
                .into_iter()
                .filter_map(|p| p.into_path().ok());
            grant_and_notify(&handle, paths);
        });
}

/// Grants the page `paths` and tells it to fetch them (`cwk-opened`).
pub fn grant_and_notify<R: Runtime>(app: &AppHandle<R>, paths: impl IntoIterator<Item = std::path::PathBuf>) {
    let documents = app.state::<OpenedDocuments>();
    let mut any = false;
    for path in paths {
        any |= documents.grant(&path);
    }
    if any {
        if let Err(e) = app.emit("cwk-opened", ()) {
            eprintln!("cwk-desktop: open: {e}");
        }
    }
}
