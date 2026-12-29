//! Accepts connections and hands them to a fixed pool of worker threads.

use super::request::{read_request, Method, Request, RequestError};
use super::response::Response;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{sync_channel, Receiver, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// What a route table looks like to the server.
pub type Handler = dyn Fn(&Request) -> Response + Send + Sync;

/// Thread count, socket timeouts and logging.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Worker threads; also the number of requests handled at once.
    pub workers: usize,
    /// Connections waiting for a worker before new ones get 503.
    pub queue: usize,
    /// Time allowed to send the request head.
    pub read_timeout: Duration,
    /// Time allowed to take the response.
    pub write_timeout: Duration,
    /// Log one line per request (method, route, status, time; never the query).
    pub log: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig {
            workers: 4,
            queue: 32,
            read_timeout: Duration::from_secs(10),
            write_timeout: Duration::from_secs(60),
            log: true,
        }
    }
}

/// Serves `listener` forever (returns only if accepting fails for good).
pub fn serve(listener: &TcpListener, config: &ServerConfig, handler: &Arc<Handler>) {
    let (sender, receiver) = sync_channel::<TcpStream>(config.queue.max(1));
    let receiver = Arc::new(Mutex::new(receiver));
    for _ in 0..config.workers.max(1) {
        let receiver = Arc::clone(&receiver);
        let handler = Arc::clone(handler);
        let config = config.clone();
        std::thread::spawn(move || work(&receiver, &config, &*handler));
    }
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        match sender.try_send(stream) {
            Ok(()) => {}
            Err(TrySendError::Full(mut stream)) => {
                let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
                let _ = Response::status(503).write_to(&mut stream, false);
            }
            Err(TrySendError::Disconnected(_)) => return,
        }
    }
}

fn work(receiver: &Mutex<Receiver<TcpStream>>, config: &ServerConfig, handler: &Handler) {
    loop {
        // A poisoned lock only means another worker panicked while waiting; keep going.
        let next = receiver
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .recv();
        let Ok(stream) = next else { return };
        handle_connection(stream, config, handler);
    }
}

/// Reads one request, answers it, closes the connection.
pub fn handle_connection(mut stream: TcpStream, config: &ServerConfig, handler: &Handler) {
    let started = Instant::now();
    let _ = stream.set_read_timeout(Some(config.read_timeout));
    let _ = stream.set_write_timeout(Some(config.write_timeout));
    let (response, method, path) = match read_request(&mut stream) {
        Ok(request) => {
            let response = answer(&request, handler);
            let path = if response.status == 404 {
                "-".to_string()
            } else {
                request.path
            };
            (response, Some(request.method), path)
        }
        Err(RequestError::Incomplete) => return,
        Err(RequestError::MethodNotAllowed) => (
            Response::status(405).with_header("Allow", "GET, HEAD"),
            None,
            "-".into(),
        ),
        Err(RequestError::TooLarge) => (Response::status(431), None, "-".into()),
        Err(RequestError::Malformed) => (Response::status(400), None, "-".into()),
    };
    let _ = response.write_to(&mut stream, method == Some(Method::Head));
    finish(&mut stream);
    if config.log {
        let name = match method {
            Some(Method::Get) => "GET",
            Some(Method::Head) => "HEAD",
            None => "-",
        };
        let millis = started.elapsed().as_millis();
        eprintln!("cwk serve: {name} {path} {} {millis} ms", response.status);
    }
}

/// Closes our side, then discards a little unread input so the close is not a reset that
/// would destroy the response before the client reads it.
fn finish(stream: &mut TcpStream) {
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let mut sink = [0u8; 4096];
    let mut drained = 0;
    while drained < 64 * 1024 {
        match stream.read(&mut sink) {
            Ok(0) | Err(_) => break,
            Ok(read) => drained += read,
        }
    }
}

/// The handler's response, or a 500 page if it panicked.
fn answer(request: &Request, handler: &Handler) -> Response {
    catch_unwind(AssertUnwindSafe(|| handler(request))).unwrap_or_else(|_| {
        Response::text(
            500,
            "500 Internal Server Error: the request failed (panic caught)\n",
        )
    })
}
