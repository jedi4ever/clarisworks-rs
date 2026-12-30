//! chromedriver plumbing: the session's capabilities, a free port, and JavaScript
//! truthiness of script results.

use crate::gate::Setup;
use serde_json::{json, Value};
use std::net::TcpListener;
use std::path::Path;

/// The session's capabilities: headless Chrome, the test site's self-signed certificate
/// accepted, the console log kept for [`crate::Browser::console_errors`], downloads saved
/// into `downloads` without asking.
#[must_use]
pub fn capabilities(setup: &Setup, downloads: &Path) -> serde_json::Map<String, Value> {
    let mut chrome = json!({
        "args": ["--headless=new", "--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage",
                 "--window-size=1280,900", "--no-first-run", "--disable-extensions"],
    });
    chrome["prefs"] = json!({
        "download.default_directory": downloads.display().to_string(),
        "download.prompt_for_download": false,
    });
    if let Some(binary) = &setup.chrome {
        chrome["binary"] = json!(binary.display().to_string());
    }
    let caps = json!({
        "browserName": "chrome",
        "acceptInsecureCerts": true,
        "goog:chromeOptions": chrome,
        "goog:loggingPrefs": {"browser": "ALL"},
    });
    caps.as_object().cloned().unwrap_or_default()
}

pub(crate) fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map_or(9515, |a| a.port())
}

/// JavaScript truthiness of a returned value.
#[must_use]
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truthiness_follows_javascript() {
        assert!(!truthy(&json!(null)) && !truthy(&json!(false)) && !truthy(&json!("")) && !truthy(&json!(0)));
        assert!(truthy(&json!("x")) && truthy(&json!(2)) && truthy(&json!([])) && truthy(&json!({})));
    }

    #[test]
    fn capabilities_accept_the_test_certificate_and_name_chrome() {
        let setup = Setup {
            chromedriver: "cd".into(),
            chrome: Some("/opt/chrome".into()),
            dist: "d".into(),
        };
        let caps = capabilities(&setup, Path::new("/tmp/d"));
        assert_eq!(
            caps["goog:chromeOptions"]["prefs"]["download.default_directory"],
            json!("/tmp/d")
        );
        assert_eq!(caps["acceptInsecureCerts"], json!(true));
        assert_eq!(caps["goog:chromeOptions"]["binary"], json!("/opt/chrome"));
        assert_eq!(caps["goog:loggingPrefs"]["browser"], json!("ALL"));
    }
}
