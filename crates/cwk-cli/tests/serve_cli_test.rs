//! Runs the real `cwk serve` on 127.0.0.1:0 and fetches pages over TCP.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use support::{document, text_frame, TextFrameSpec};

struct Server {
    child: Child,
    address: String,
    dir: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn letter(text: &[u8]) -> Vec<u8> {
    let mut chunk = text.to_vec();
    chunk.push(0);
    document(6, &[text_frame(&TextFrameSpec::main(6, vec![&chunk]))])
}

fn start(name: &str) -> Server {
    let dir = std::env::temp_dir().join(format!("cwk-serve-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("root/folder")).unwrap();
    std::fs::write(dir.join("root/folder/Letter"), letter(b"Dear <reader>")).unwrap();
    std::fs::write(dir.join("secret.cwk"), letter(b"private")).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["serve", "--host", "127.0.0.1", "--port", "0", "--root"])
        .arg(dir.join("root"))
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stderr = BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    stderr.read_line(&mut line).unwrap();
    let address = line
        .trim()
        .strip_prefix("cwk serve: serving on http://")
        .and_then(|rest| rest.strip_suffix('/'))
        .unwrap_or_else(|| panic!("unexpected first line {line:?}"))
        .to_string();
    // Keep draining the log so the server never blocks on a full pipe.
    std::thread::spawn(move || std::io::copy(&mut stderr, &mut std::io::sink()));
    Server { child, address, dir }
}

fn fetch(server: &Server, raw: &str) -> String {
    let mut stream = TcpStream::connect(&server.address).unwrap();
    stream.write_all(raw.as_bytes()).unwrap();
    let mut out = Vec::new();
    stream.read_to_end(&mut out).unwrap();
    String::from_utf8_lossy(&out).into_owned()
}

fn get(server: &Server, target: &str) -> String {
    fetch(server, &format!("GET {target} HTTP/1.1\r\nHost: test\r\n\r\n"))
}

#[test]
fn serves_index_file_pages_and_refuses_the_rest() {
    let server = start("pages");
    let index = get(&server, "/");
    assert!(index.starts_with("HTTP/1.1 200 OK\r\n"), "{index}");
    assert!(index.contains("X-Content-Type-Options: nosniff"));
    assert!(
        index.contains(">Letter</a>"),
        "files without an extension are listed"
    );
    let text = get(&server, "/file?p=folder%2FLetter&tab=text");
    assert!(text.contains("Dear &lt;reader&gt;"), "{text}");
    let pdf = get(&server, "/pdf?p=folder%2FLetter");
    assert!(pdf.contains("Content-Type: application/pdf\r\n") && pdf.contains("%PDF"));
    assert!(get(&server, "/file?p=..%2Fsecret.cwk").starts_with("HTTP/1.1 404 "));
    let post = fetch(&server, "POST / HTTP/1.1\r\nContent-Length: 0\r\n\r\n");
    assert!(post.starts_with("HTTP/1.1 405 "), "{post}");
    let head = fetch(&server, "HEAD / HTTP/1.1\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 200 OK") && head.ends_with("\r\n\r\n"));
}

#[test]
fn refuses_to_bind_every_interface_without_the_flag() {
    let output = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(["serve", "--host", "0.0.0.0", "--port", "0", "--root", "."])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--allow-any-host"), "{stderr}");
}
