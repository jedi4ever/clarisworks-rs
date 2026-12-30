//! The one viewer window: the bundled page only. Navigation away from the app's own origin
//! (a link in a document, a redirect) is refused, so no remote page ever gets the IPC.

use tauri::{App, Url, WebviewUrl, WebviewWindowBuilder};

/// Opens the viewer window on the bundled `index.html`.
///
/// # Errors
/// The window or webview cannot be created.
pub fn create(app: &App) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("ClarisWorks Viewer")
        .inner_size(1200.0, 820.0)
        .min_inner_size(640.0, 420.0)
        // The page's own HTML drag and drop handles files and folders, as in a browser.
        .disable_drag_drop_handler()
        .on_navigation(|url| {
            let ok = allowed(url);
            if !ok {
                eprintln!("cwk-desktop: refused navigation to {}", url.scheme());
            }
            ok
        })
        .build()?;
    Ok(())
}

/// Whether the webview may show `url`: the app's assets (`tauri://localhost`, or
/// `http(s)://tauri.localhost` on Windows), `blob:` URLs the page made, and `about:blank`.
#[must_use]
pub fn allowed(url: &Url) -> bool {
    match url.scheme() {
        "tauri" => url.host_str() == Some("localhost"),
        "http" | "https" => url.host_str() == Some("tauri.localhost"),
        "blob" => Url::parse(url.path()).is_ok_and(|inner| allowed(&inner)),
        "about" => url.path() == "blank" || url.path() == "srcdoc",
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(url: &str) -> bool {
        allowed(&Url::parse(url).unwrap())
    }

    #[test]
    fn only_the_app_origin_and_its_blobs() {
        assert!(ok("tauri://localhost/index.html"));
        assert!(ok("http://tauri.localhost/index.html"));
        assert!(ok("blob:tauri://localhost/6f1c-42"));
        assert!(ok("blob:http://tauri.localhost/6f1c-42"));
        assert!(ok("about:blank"));
        assert!(!ok("https://example.com/"));
        assert!(!ok("blob:https://example.com/1"));
        assert!(!ok("tauri://evil/index.html"));
        assert!(!ok("file:///etc/passwd"));
        assert!(!ok("javascript:alert(1)"));
        assert!(!ok("data:text/html,hi"));
        assert!(!ok("mailto:someone@example.com"));
    }
}
