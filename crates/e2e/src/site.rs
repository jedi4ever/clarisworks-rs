//! The test site: an in-process HTTPS server on 127.0.0.1 (also reachable as `localhost`,
//! a second origin for host pages). Routes:
//!
//! - `/clarisworks-rs/…`: `web/dist`, as GitHub Pages serves it;
//! - `/files/<name>`: a file the test added, with `Access-Control-Allow-Origin: *`;
//! - `/nocors/<name>`: the same file without that header;
//! - `/pages/<name>`: an HTML page the test added (an embedding host page).

use crate::http::{content_type, read_request, write_response, Request, Response};
use crate::tls::server_config;
use rustls::{ServerConnection, StreamOwned};
use std::collections::HashMap;
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

/// The base path the viewer is served under (the Pages project path).
pub const BASE: &str = "/clarisworks-rs/";

/// What the site serves besides `web/dist`.
#[derive(Debug, Clone)]
pub struct SiteBuilder {
    dist: PathBuf,
    files: HashMap<String, Vec<u8>>,
    pages: HashMap<String, String>,
}

impl SiteBuilder {
    /// Adds `/files/<name>` (CORS allowed) and `/nocors/<name>`.
    #[must_use]
    pub fn file(mut self, name: &str, bytes: Vec<u8>) -> Self {
        self.files.insert(name.to_string(), bytes);
        self
    }

    /// Adds the HTML page `/pages/<name>`.
    #[must_use]
    pub fn page(mut self, name: &str, html: &str) -> Self {
        self.pages.insert(name.to_string(), html.to_string());
        self
    }

    /// Starts serving on a free port; the server lives until the test process ends.
    ///
    /// # Panics
    ///
    /// When no port can be bound.
    #[must_use]
    pub fn start(self) -> Site {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the test site");
        let port = listener.local_addr().expect("local address").port();
        let routes = Arc::new(self);
        let config = server_config();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (routes, config) = (Arc::clone(&routes), Arc::clone(&config));
                std::thread::spawn(move || serve(stream, &routes, config));
            }
        });
        Site { port }
    }

    /// The response for `request`.
    #[must_use]
    pub fn route(&self, request: &Request) -> Response {
        let path = request.path.as_str();
        if path == "/favicon.ico" {
            return Response::status(204);
        }
        if let Some(name) = path.strip_prefix("/files/") {
            return self.files.get(name).map_or(Response::status(404), |bytes| {
                Response::ok("application/octet-stream", bytes.clone())
                    .header("Access-Control-Allow-Origin: *")
            });
        }
        if let Some(name) = path.strip_prefix("/nocors/") {
            return self.files.get(name).map_or(Response::status(404), |bytes| {
                Response::ok("application/octet-stream", bytes.clone())
            });
        }
        if let Some(name) = path.strip_prefix("/pages/") {
            return self.pages.get(name).map_or(Response::status(404), |html| {
                Response::ok("text/html; charset=utf-8", html.clone().into_bytes())
            });
        }
        let Some(relative) = path.strip_prefix(BASE) else {
            return Response::status(404);
        };
        let relative = if relative.is_empty() || relative.ends_with('/') {
            format!("{relative}index.html")
        } else {
            relative.to_string()
        };
        match safe_join(&self.dist, &relative).and_then(|file| std::fs::read(file).ok()) {
            Some(bytes) => {
                Response::ok(content_type(&relative), bytes).header("Access-Control-Allow-Origin: *")
            }
            None => Response::status(404),
        }
    }
}

/// `root/relative` when `relative` has only plain parts (no `..`, no root).
fn safe_join(root: &Path, relative: &str) -> Option<PathBuf> {
    let relative = Path::new(relative);
    relative
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
        .then(|| root.join(relative))
}

fn serve(stream: TcpStream, routes: &SiteBuilder, config: Arc<rustls::ServerConfig>) {
    let Ok(connection) = ServerConnection::new(config) else {
        return;
    };
    let mut tls = StreamOwned::new(connection, stream);
    let Some(request) = read_request(&mut tls) else {
        return;
    };
    let response = match request.method.as_str() {
        "GET" | "HEAD" => routes.route(&request),
        _ => Response::status(405),
    };
    let _ = write_response(&mut tls, &response, request.method == "HEAD");
    tls.conn.send_close_notify();
    let _ = std::io::Write::flush(&mut tls);
}

/// A running test site.
#[derive(Debug, Clone, Copy)]
pub struct Site {
    port: u16,
}

impl Site {
    /// A builder serving `dist` (normally `web/dist`).
    #[must_use]
    pub fn builder(dist: PathBuf) -> SiteBuilder {
        SiteBuilder {
            dist,
            files: HashMap::new(),
            pages: HashMap::new(),
        }
    }

    /// The viewer: `https://127.0.0.1:<port>/clarisworks-rs/`.
    #[must_use]
    pub fn viewer_url(&self) -> String {
        format!("https://127.0.0.1:{}{BASE}", self.port)
    }

    /// `path` on the viewer's origin.
    #[must_use]
    pub fn url(&self, path: &str) -> String {
        format!("https://127.0.0.1:{}{path}", self.port)
    }

    /// `path` on the second origin (`https://localhost:<port>`), for host pages.
    #[must_use]
    pub fn other_origin_url(&self, path: &str) -> String {
        format!("https://localhost:{}{path}", self.port)
    }
}

#[cfg(test)]
#[path = "site_test.rs"]
mod tests;
