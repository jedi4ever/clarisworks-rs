//! Downloads as the browser saves them (into [`Browser::downloads`]): the page's CSP lets
//! it fetch no `blob:` URL, and a saved file is what a reader gets anyway.

use crate::browser::{Browser, WAIT};
use std::time::{Duration, Instant};

impl Browser {
    /// Clicks the link `css` names and returns the bytes of the file it saves as `name`.
    ///
    /// # Panics
    ///
    /// When the link is missing or no complete `name` arrives within [`WAIT`].
    pub async fn download(&self, css: &str, name: &str) -> Vec<u8> {
        self.click(css).await;
        let path = self.downloads.join(name);
        let deadline = Instant::now() + WAIT;
        loop {
            if path.is_file() && !in_progress(&self.downloads) {
                return std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
            }
            assert!(
                Instant::now() < deadline,
                "no download {name} in {}",
                self.downloads.display()
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

/// True while Chrome is still writing a download (`*.crdownload`).
fn in_progress(dir: &std::path::Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.path().extension().is_some_and(|x| x == "crdownload"))
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_partial_download_is_in_progress() {
        let dir = crate::paths::scratch_dir("in-progress");
        assert!(!super::in_progress(&dir));
        std::fs::write(dir.join("a.pdf.crdownload"), b"x").unwrap();
        assert!(super::in_progress(&dir));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
