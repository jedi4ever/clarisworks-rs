//! A fake GitHub release server on 127.0.0.1 for the self-update tests (no real network).

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// Path -> (status, body). Shared with the server thread, so tests can change it.
pub type Routes = Arc<Mutex<HashMap<String, (u16, Vec<u8>)>>>;

/// Starts the server; returns its base URL and its routes.
pub fn start() -> (String, Routes) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let routes: Routes = Arc::default();
    let shared = Arc::clone(&routes);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let routes = Arc::clone(&shared);
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    return;
                }
                let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
                loop {
                    let mut header = String::new();
                    if reader.read_line(&mut header).unwrap_or(0) == 0 || header == "\r\n" {
                        break;
                    }
                }
                let (status, body) = routes
                    .lock()
                    .unwrap()
                    .get(&path)
                    .cloned()
                    .unwrap_or((404, b"{\"message\":\"Not Found\"}".to_vec()));
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            });
        }
    });
    (base, routes)
}

/// Serves release `tag` whose archives (one per platform) hold `binary` as `cwk`; `sums`
/// overrides the SHA256SUMS text.
pub fn publish(base: &str, routes: &Routes, tag: &str, binary: &[u8], sums: Option<String>) {
    let archive = crate::test_archive::tar_gz(&[
        (&format!("cwk-{tag}-x/README.md"), b"readme", 0o644),
        (&format!("cwk-{tag}-x/cwk"), binary, 0o755),
    ]);
    let digest = sha256_hex(&archive);
    let mut assets = Vec::new();
    let mut lines = String::new();
    let mut map = routes.lock().unwrap();
    for platform in ["linux-x86_64", "linux-aarch64", "macos-universal"] {
        let name = format!("cwk-{tag}-{platform}.tar.gz");
        let path = format!("/download/{tag}/{name}");
        assets.push(format!(
            r#"{{"name":"{name}","browser_download_url":"{base}{path}"}}"#
        ));
        let _ = writeln!(lines, "{digest}  ./{name}");
        map.insert(path, (200, archive.clone()));
    }
    let sums_path = format!("/download/{tag}/SHA256SUMS");
    assets.push(format!(
        r#"{{"name":"SHA256SUMS","browser_download_url":"{base}{sums_path}"}}"#
    ));
    map.insert(sums_path, (200, sums.unwrap_or(lines).into_bytes()));
    let json = format!(
        r#"{{"tag_name":"{tag}","html_url":"{base}/release/{tag}","assets":[{}]}}"#,
        assets.join(",")
    );
    map.insert(
        "/repos/jedi4ever/clarisworks-rs/releases/latest".into(),
        (200, json.into_bytes()),
    );
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        })
}
