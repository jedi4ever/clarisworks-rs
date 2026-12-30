//! Smoke runs (`CWK_DESKTOP_SMOKE=1 cwk-desktop [FILE]`): the app quits by itself once the
//! page has loaded the wasm module (and opened FILE), so CI and `scripts/desktop-docker.sh`
//! can check a real start under Xvfb. Exit 0 = loaded (and opened), 1 = the page reported
//! an error, 2 = nothing reported within the timeout.

use std::time::Duration;

/// Whether this run is a smoke run.
#[derive(Debug, Default, Clone, Copy)]
pub struct Smoke {
    enabled: bool,
}

impl Smoke {
    /// From the environment: `CWK_DESKTOP_SMOKE` set to anything but empty or `0`.
    #[must_use]
    pub fn from_env() -> Self {
        let value = std::env::var("CWK_DESKTOP_SMOKE").unwrap_or_default();
        Smoke {
            enabled: !value.is_empty() && value != "0",
        }
    }

    /// Exits with 2 after `timeout` unless the page reported before.
    pub fn arm(self, timeout: Duration) {
        if self.enabled {
            std::thread::spawn(move || {
                std::thread::sleep(timeout);
                eprintln!("cwk-desktop: smoke run timed out after {timeout:?}");
                std::process::exit(2);
            });
        }
    }

    /// The exit code a page report ends the run with: `ready` ends it when no granted file
    /// waits to be opened, `opened` ends it, `error` fails it.
    #[must_use]
    pub fn exit_code(self, kind: &str, files_waiting: bool) -> Option<i32> {
        if !self.enabled {
            return None;
        }
        match kind {
            "ready" if !files_waiting => Some(0),
            "opened" => Some(0),
            "error" => Some(1),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_smoke_runs_exit() {
        assert_eq!(Smoke::default().exit_code("opened", false), None);
        let smoke = Smoke { enabled: true };
        assert_eq!(smoke.exit_code("ready", false), Some(0));
        assert_eq!(smoke.exit_code("ready", true), None);
        assert_eq!(smoke.exit_code("opened", false), Some(0));
        assert_eq!(smoke.exit_code("error", true), Some(1));
        assert_eq!(smoke.exit_code("other", false), None);
    }
}
