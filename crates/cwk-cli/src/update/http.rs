//! HTTPS downloads for self-update: ureq on rustls (ring) with the operating system's root
//! certificates. Plain `http://` is refused except on the loopback address, which the tests'
//! fake release server uses. Every body is size-capped.

use std::sync::Arc;
use std::time::Duration;

/// A response we act on: its status and body.
pub struct Fetched {
    pub status: u16,
    pub body: Vec<u8>,
}

/// `https://...`, or `http://` to 127.0.0.1, `[::1]` or localhost only.
pub fn allowed(url: &str) -> Result<(), String> {
    if url.starts_with("https://") {
        return Ok(());
    }
    let rest = url.strip_prefix("http://").unwrap_or_default();
    let host = rest.split('/').next().unwrap_or_default();
    let host = host.rsplit_once(':').map_or(host, |(h, port)| {
        if port.bytes().all(|b| b.is_ascii_digit()) {
            h
        } else {
            host
        }
    });
    if matches!(host, "127.0.0.1" | "[::1]" | "localhost") {
        Ok(())
    } else {
        Err(format!("refusing a non-HTTPS address: {url}"))
    }
}

/// The client: system roots, a 30 s connect and a 300 s overall timeout.
pub struct Client {
    agent: ureq::Agent,
}

impl Client {
    /// Loads the system's root certificates. With `https_only` no request or redirect may
    /// use plain HTTP (the default; only a loopback test server turns it off).
    pub fn new(https_only: bool) -> Result<Client, String> {
        let found = rustls_native_certs::load_native_certs();
        let roots: Vec<ureq::tls::Certificate<'static>> = found
            .certs
            .iter()
            .map(|der| ureq::tls::Certificate::from_der(der.as_ref()).to_owned())
            .collect();
        if roots.is_empty() {
            return Err("no root certificates found on this system (install ca-certificates)".into());
        }
        // ring rather than aws-lc-rs: pure cargo builds for musl and macOS cross-compiles (no
        // cmake). rustls deprecates it for lacking post-quantum key exchange, which does not
        // matter for a public, checksum-verified download (ADR 0055).
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls = ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::Rustls)
            .root_certs(ureq::tls::RootCerts::Specific(Arc::new(roots)))
            .unversioned_rustls_crypto_provider(provider)
            .build();
        let agent = ureq::Agent::config_builder()
            .tls_config(tls)
            .https_only(https_only)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(300)))
            .timeout_connect(Some(Duration::from_secs(30)))
            .user_agent(concat!("cwk/", env!("CARGO_PKG_VERSION"), " self-update"))
            .build();
        Ok(Client { agent: agent.into() })
    }

    /// GET `url` with at most `limit` body bytes.
    pub fn get(&self, url: &str, accept: &str, limit: u64) -> Result<Fetched, String> {
        allowed(url)?;
        let mut response = self
            .agent
            .get(url)
            .header("Accept", accept)
            .call()
            .map_err(|e| format!("{url}: {e}"))?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .map_err(|e| format!("{url}: {e}"))?;
        Ok(Fetched { status, body })
    }
}

#[cfg(test)]
mod tests {
    use super::allowed;

    #[test]
    fn only_https_or_loopback_http() {
        for ok in [
            "https://api.github.com/repos/x",
            "http://127.0.0.1:8123/repos/x",
            "http://localhost/x",
            "http://[::1]:9/x",
        ] {
            assert!(allowed(ok).is_ok(), "{ok}");
        }
        for bad in [
            "http://api.github.com/x",
            "http://127.0.0.1.evil.example/x",
            "ftp://127.0.0.1/x",
            "http://localhost.evil/x",
            "file:///etc/passwd",
        ] {
            assert!(allowed(bad).is_err(), "{bad}");
        }
    }
}
