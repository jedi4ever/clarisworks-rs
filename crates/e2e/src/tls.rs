//! The test site's TLS: a self-signed certificate for `localhost` and `127.0.0.1`, made
//! fresh per run (no key in the repository). The browser session sets
//! `acceptInsecureCerts`, so the page is a secure `https:` origin, as on GitHub Pages.

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::ServerConfig;
use std::sync::Arc;

/// A rustls server configuration with a new self-signed certificate.
///
/// # Panics
///
/// When the certificate cannot be generated (it always can with the ring provider).
#[must_use]
pub fn server_config() -> Arc<ServerConfig> {
    let names = vec!["localhost".to_string(), "127.0.0.1".to_string()];
    let certified = rcgen::generate_simple_self_signed(names).expect("self-signed certificate");
    let cert = CertificateDer::from(certified.cert.der().to_vec());
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(certified.signing_key.serialize_der()));
    // ring is deprecated in rustls 0.23.49 (no post-quantum key exchange); a test-only
    // localhost server does not need it, and it matches cwk-cli's provider (ADR 0055).
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("TLS versions")
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .expect("certificate and key match");
    Arc::new(config)
}

#[cfg(test)]
mod tests {
    #[test]
    fn makes_a_server_config() {
        let config = super::server_config();
        assert_eq!(config.alpn_protocols.len(), 0);
    }
}
