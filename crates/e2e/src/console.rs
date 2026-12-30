//! The page's console log, from chromedriver's log endpoint (enabled by the
//! `goog:loggingPrefs` capability): errors, CSP violations, failed loads.

use crate::browser::Browser;
use thirtyfour::BrowserLogEntry;

/// The `SEVERE` entries of a log, as `source: message` lines.
#[must_use]
pub fn severe(entries: &[BrowserLogEntry]) -> Vec<String> {
    entries
        .iter()
        .filter(|e| e.level == "SEVERE")
        .map(|e| format!("{}: {}", e.source.as_deref().unwrap_or("?"), e.message))
        .collect()
}

impl Browser {
    /// The console errors logged since the last call (the endpoint drains the log).
    ///
    /// # Panics
    ///
    /// When chromedriver does not answer the log command.
    pub async fn console_errors(&self) -> Vec<String> {
        let entries = self
            .client()
            .browser_log()
            .await
            .unwrap_or_else(|e| panic!("browser log: {e}"));
        severe(&entries)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use thirtyfour::BrowserLogEntry;

    #[test]
    fn keeps_only_severe_entries() {
        let log: Vec<BrowserLogEntry> = serde_json::from_value(json!([
            {"level": "INFO", "source": "console-api", "message": "hello", "timestamp": 1},
            {"level": "SEVERE", "source": "network", "message": "x 404", "timestamp": 2},
        ]))
        .unwrap();
        assert_eq!(super::severe(&log), vec!["network: x 404".to_string()]);
        assert_eq!(super::severe(&[]).len(), 0);
    }
}
