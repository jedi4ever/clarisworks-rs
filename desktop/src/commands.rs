//! The four commands the page may call (each needs its permission in `capabilities/`):
//! list and read the files the user opened, save bytes through the native save panel, and
//! report the page's state (logged; ends a smoke run). There is no general file access.
// Tauri hands managed state to commands as `State` by value.
#![allow(clippy::needless_pass_by_value)]

use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::documents::{OpenedDocument, OpenedDocuments};
use crate::save;
use crate::smoke::Smoke;

/// The files granted since the last call.
#[must_use]
#[tauri::command]
pub fn take_opened(documents: State<'_, OpenedDocuments>) -> Vec<OpenedDocument> {
    documents.take()
}

/// The bytes of granted file `id`, once, as a binary IPC response (no JSON copy).
///
/// # Errors
/// See [`OpenedDocuments::read`].
#[tauri::command]
pub fn read_opened(id: u32, documents: State<'_, OpenedDocuments>) -> Result<Response, String> {
    documents.read(id).map(Response::new)
}

/// Shows the save panel for the request's body (raw bytes) with the suggested name from the
/// `x-cwk-name` header; writes the file the user picks. Resolves to the saved file's name,
/// or `null` when the user cancels.
///
/// # Errors
/// A JSON instead of a binary body, or the write fails.
#[tauri::command]
pub async fn save_as(app: AppHandle, request: Request<'_>) -> Result<Option<String>, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("save_as takes the file's bytes as the request body".into());
    };
    let suggested = request
        .headers()
        .get("x-cwk-name")
        .and_then(|v| v.to_str().ok())
        .and_then(save::decode_component)
        .unwrap_or_default();
    let name = save::safe_file_name(&suggested);
    let mut panel = app.dialog().file().set_title("Save As").set_file_name(&name);
    if let Some((label, ext)) = save::filter_for(&name) {
        panel = panel.add_filter(label, &[ext]);
    }
    // Async commands run off the main thread, where the blocking panel call is allowed.
    let Some(chosen) = panel.blocking_save_file() else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|e| e.to_string())?;
    save::write_chosen(&path, bytes)?;
    eprintln!("cwk-desktop: saved {} bytes to {}", bytes.len(), path.display());
    Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
}

/// What the page reports: `ready` (the wasm module compiled), `opened` (a document parsed)
/// or `error`. Logged to stderr; in a smoke run (`CWK_DESKTOP_SMOKE=1`) it ends the app.
#[tauri::command]
pub fn report(
    app: AppHandle,
    kind: &str,
    detail: &str,
    smoke: State<'_, Smoke>,
    documents: State<'_, OpenedDocuments>,
) {
    let detail: String = detail.chars().filter(|c| !c.is_control()).take(300).collect();
    eprintln!("cwk-desktop: page {kind}: {detail}");
    if let Some(code) = smoke.exit_code(kind, documents.has_unread()) {
        eprintln!("cwk-desktop: smoke run done, exit {code}");
        app.exit(code);
    }
}
