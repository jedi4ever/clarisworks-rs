//! `cwk serve`: browse a folder of ClarisWorks documents in a browser (docs/viewer.md,
//! ADR 0019). Every conversion runs in this process; nothing outside `--root` is reachable.

pub mod args;
mod assets;
mod cache;
mod conversions;
mod convert;
mod csv_table;
mod document_html;
mod download_menu;
mod file_nav;
mod file_page;
mod file_view;
mod html;
mod http;
mod index_page;
mod layouts;
mod listing;
mod markdown_bundle;
mod markdown_preview;
mod office_route;
mod paths;
mod routes;
mod routes_markdown;
mod routes_pages;
mod style;
mod tab_facts;
mod tabs;
#[cfg(test)]
mod test_root;
mod text_route;
mod viewer_frame;
mod zip;

use conversions::Conversions;
use listing::Catalogue;
use routes::App;
use std::net::{TcpListener, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

/// How long a request waits for its conversion before the page says "still converting".
const CONVERSION_BUDGET: Duration = Duration::from_secs(30);
/// Laid-out documents kept for the page grid and info pane (each holds its decoded pictures).
const LAYOUTS_KEPT: usize = 4;

/// The options after `serve`, checked.
///
/// # Errors
///
/// Bad options or a refused host (a usage error).
pub fn options(raw: &[String]) -> Result<args::ServeOptions, String> {
    let options = args::parse_options(raw)?;
    args::check(&options)?;
    Ok(options)
}

/// Runs `cwk serve`; returns only on an error.
///
/// # Errors
///
/// A failure to resolve the root or the host, or to bind.
pub fn run(options: &args::ServeOptions) -> Result<String, String> {
    let root = std::fs::canonicalize(&options.root).map_err(|e| format!("--root: {e}"))?;
    let host = options.host.trim_start_matches('[').trim_end_matches(']');
    let address = (host, options.port)
        .to_socket_addrs()
        .map_err(|e| format!("--host {}: {e}", options.host))?
        .next()
        .ok_or(format!("--host {}: no address", options.host))?;
    if address.ip().is_unspecified() && !options.allow_any_host {
        return Err(format!("refusing to bind {address} without --allow-any-host"));
    }
    let listener = TcpListener::bind(address).map_err(|e| format!("cannot bind {address}: {e}"))?;
    let bound = listener.local_addr().map_err(|e| e.to_string())?;
    let app = App {
        catalogue: Catalogue::new(root),
        conversions: Conversions::new(
            Arc::new(convert::convert),
            options.cache_mb.saturating_mul(1024 * 1024),
            CONVERSION_BUDGET,
            options.workers * 2,
        ),
        layouts: layouts::Layouts::new(LAYOUTS_KEPT),
        encoding: options.encoding,
    };
    let config = http::ServerConfig {
        workers: options.workers,
        ..http::ServerConfig::default()
    };
    eprintln!("cwk serve: serving on http://{bound}/");
    let app = Arc::new(app);
    let handler: Arc<http::Handler> = Arc::new(move |request| app.handle(request));
    http::serve(&listener, &config, &handler);
    Err("the listener stopped".into())
}
