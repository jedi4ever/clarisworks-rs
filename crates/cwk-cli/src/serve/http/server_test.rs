use super::request::{Request, MAX_REQUEST_BYTES};
use super::response::Response;
use super::server::{self, serve, ServerConfig};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

fn start(handler: Arc<server::Handler>) -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let config = ServerConfig {
        workers: 2,
        log: false,
        ..ServerConfig::default()
    };
    std::thread::spawn(move || serve(&listener, &config, &handler));
    address
}

fn send(address: std::net::SocketAddr, raw: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(raw.as_bytes()).unwrap();
    let mut out = String::new();
    stream.read_to_string(&mut out).unwrap();
    out
}

fn echo_or_panic() -> Arc<server::Handler> {
    Arc::new(|request: &Request| {
        assert!(request.path != "/panic", "handler panicked on purpose");
        Response::html(format!("<p>{}</p>", request.path))
    })
}

#[test]
fn a_panicking_request_gets_500_and_the_server_keeps_serving() {
    let address = start(echo_or_panic());
    let failed = send(address, "GET /panic HTTP/1.1\r\n\r\n");
    assert!(failed.starts_with("HTTP/1.1 500 "), "{failed}");
    for _ in 0..4 {
        let ok = send(address, "GET /fine HTTP/1.1\r\n\r\n");
        assert!(ok.starts_with("HTTP/1.1 200 OK"), "{ok}");
        assert!(ok.ends_with("<p>/fine</p>"));
    }
}

#[test]
fn every_response_carries_the_security_headers() {
    let address = start(echo_or_panic());
    let page = send(address, "GET / HTTP/1.1\r\n\r\n");
    assert!(page.contains("Content-Security-Policy: default-src 'none'; img-src 'self' data:;"));
    assert!(page.contains("style-src 'unsafe-inline'"));
    assert!(page.contains("frame-src 'self'"));
    assert!(page.contains("object-src 'self'"));
    assert!(page.contains("X-Content-Type-Options: nosniff\r\n"));
    assert!(page.contains("Referrer-Policy: no-referrer\r\n"));
    let refused = send(address, "POST / HTTP/1.1\r\nContent-Length: 0\r\n\r\n");
    assert!(
        refused.starts_with("HTTP/1.1 405 Method Not Allowed"),
        "{refused}"
    );
    assert!(refused.contains("Allow: GET, HEAD\r\n"));
    assert!(refused.contains("X-Content-Type-Options: nosniff\r\n"));
}

#[test]
fn head_sends_headers_only_and_bad_requests_get_400() {
    let address = start(echo_or_panic());
    let head = send(address, "HEAD /x HTTP/1.1\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 200 OK"));
    assert!(head.contains("Content-Length: 9\r\n"));
    assert!(head.ends_with("\r\n\r\n"), "{head}");
    let bad = send(address, "GET nothing\r\n\r\n");
    assert!(bad.starts_with("HTTP/1.1 400 "), "{bad}");
    let huge = format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(MAX_REQUEST_BYTES));
    assert!(send(address, &huge).starts_with("HTTP/1.1 431 "));
}
