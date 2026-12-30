//! `cwk serve` as a child process on a free port, for the server viewer's e2e tests.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// A running `cwk serve`; dropped, it is killed.
pub struct CwkServe {
    child: Child,
    /// `http://127.0.0.1:<port>/`.
    pub url: String,
}

/// The address in `cwk serve`'s start line (`cwk serve: serving on http://ADDR/`).
#[must_use]
pub fn served_url(line: &str) -> Option<String> {
    line.trim()
        .strip_prefix("cwk serve: serving on ")
        .map(str::to_string)
}

impl CwkServe {
    /// Starts `cwk serve --root <root> --port 0` and waits for its address.
    ///
    /// # Panics
    ///
    /// When the binary does not start or prints no address within 15 s.
    #[must_use]
    pub fn start(cwk: &Path, root: &Path) -> Self {
        let mut child = Command::new(cwk)
            .args(["serve", "--host", "127.0.0.1", "--port", "0", "--root"])
            .arg(root)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("start {}: {e}", cwk.display()));
        let stderr = child.stderr.take().expect("piped stderr");
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            let mut done = false;
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if let (false, Some(url)) = (done, served_url(&line)) {
                    done = send.send(url).is_ok();
                }
            }
        });
        let url = receive
            .recv_timeout(Duration::from_secs(15))
            .unwrap_or_else(|_| panic!("cwk serve printed no address"));
        Self { child, url }
    }
}

impl Drop for CwkServe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_address_from_the_start_line() {
        let line = "cwk serve: serving on http://127.0.0.1:40123/\n";
        assert_eq!(
            super::served_url(line).as_deref(),
            Some("http://127.0.0.1:40123/")
        );
        assert!(super::served_url("cwk serve: GET / 200 1 ms").is_none());
    }
}
