//! Explicit TLS client configuration only; no sockets, policy grants or source operations.
use std::sync::Arc;

use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, RootCertStore};

/// Failure to admit explicit TLS identity or trust material before socket effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TlsClientConfigError {
    /// The identity is not a bounded ASCII DNS name (IP literals are not accepted).
    InvalidName,
    /// Empty, oversized or duplicate trust input.
    TrustLimit,
    /// An explicitly supplied DER trust anchor could not be parsed.
    InvalidTrust,
    /// The selected provider could not build the TLS 1.3 configuration.
    Provider,
}

pub(super) fn server_name(name: &str) -> Result<ServerName<'static>, TlsClientConfigError> {
    if name.is_empty()
        || name.len() > 253
        || !name.is_ascii()
        || name.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err(TlsClientConfigError::InvalidName);
    }
    match ServerName::try_from(name.to_owned()) {
        Ok(value @ ServerName::DnsName(_)) => Ok(value),
        _ => Err(TlsClientConfigError::InvalidName),
    }
}

fn roots(anchors: &[&[u8]]) -> Result<RootCertStore, TlsClientConfigError> {
    if anchors.is_empty() || anchors.len() > 16 {
        return Err(TlsClientConfigError::TrustLimit);
    }
    let mut total = 0usize;
    for (index, anchor) in anchors.iter().enumerate() {
        if anchor.is_empty() || anchor.len() > 64 * 1024 || anchors[..index].contains(anchor) {
            return Err(TlsClientConfigError::TrustLimit);
        }
        total += anchor.len(); // At most 16 bounded entries, so this cannot overflow.
    }
    if total > 256 * 1024 {
        return Err(TlsClientConfigError::TrustLimit);
    }
    let mut store = RootCertStore::empty();
    for anchor in anchors {
        store
            .add(CertificateDer::from(*anchor))
            .map_err(|_| TlsClientConfigError::InvalidTrust)?;
    }
    Ok(store)
}

// Approved classical provider; no post-quantum guarantee. Keep this allowance
// local to provider selection, rather than suppressing unrelated deprecations.
#[allow(deprecated)]
fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// Construct a TLS 1.3 client configuration from explicit DER trust anchors.
///
/// No ambient roots, global provider, client credentials or socket access are used.
/// The DNS identity is validated here and returned for connection construction.
/// At most 16 distinct anchors, 64 KiB each and 256 KiB total, are admitted before
/// parsing. These input bounds are not a TLS handshake CPU/allocation guarantee.
/// Returned configuration is for trusted Rust callers; external policy admission
/// and the bounded transport owner are separate, not yet implemented layers.
pub fn configure_tls_client(
    name: &str,
    anchors: &[&[u8]],
) -> Result<(Arc<ClientConfig>, ServerName<'static>), TlsClientConfigError> {
    let name = server_name(name)?;
    let roots = roots(anchors)?;
    let mut config = ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|_| TlsClientConfigError::Provider)?
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    config.resumption = rustls::client::Resumption::disabled();
    config.enable_early_data = false;
    config.enable_secret_extraction = false;
    config.key_log = Arc::new(rustls::NoKeyLog);
    Ok((Arc::new(config), name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::client::danger::ServerCertVerifier;
    use rustls::pki_types::UnixTime;
    use std::time::Duration;

    const ROOT: &[u8] = include_bytes!("../../../tests/fixtures/tls-client/root.der");
    const WRONG: &[u8] = include_bytes!("../../../tests/fixtures/tls-client/wrong-root.der");
    const SERVER: &[u8] = include_bytes!("../../../tests/fixtures/tls-client/server.der");

    #[test]
    fn explicit_configuration_has_no_ambient_provider_or_early_data() {
        assert!(rustls::crypto::CryptoProvider::get_default().is_none());
        for _ in 0..2 {
            let (config, name) = configure_tls_client("fixture.test", &[ROOT]).unwrap();
            assert_eq!(config.alpn_protocols, [b"http/1.1".to_vec()]);
            assert!(!config.enable_early_data);
            let client = rustls::ClientConnection::new(config, name).unwrap();
            assert!(client.is_handshaking());
        }
        assert!(rustls::crypto::CryptoProvider::get_default().is_none());
    }

    #[test]
    fn invalid_identity_and_trust_are_refused_before_connection() {
        for name in [
            "",
            "127.0.0.1",
            "::1",
            "*.test",
            "a..test",
            "a.test.",
            "-a.test",
            "a_.test",
            "é.test",
        ] {
            assert_eq!(
                configure_tls_client(name, &[ROOT]).unwrap_err(),
                TlsClientConfigError::InvalidName
            );
        }
        for anchors in [
            vec![],
            vec![ROOT, ROOT],
            vec![b"".as_slice()],
            vec![ROOT; 17],
        ] {
            assert_eq!(
                configure_tls_client("fixture.test", &anchors).unwrap_err(),
                TlsClientConfigError::TrustLimit
            );
        }
        assert_eq!(
            configure_tls_client("fixture.test", &[b"not DER"]).unwrap_err(),
            TlsClientConfigError::InvalidTrust
        );
        assert_eq!(
            configure_tls_client("fixture.test", &[&vec![0; 65537]]).unwrap_err(),
            TlsClientConfigError::TrustLimit
        );
    }

    #[test]
    fn name_and_aggregate_trust_limits_precede_parsing() {
        assert_eq!(
            server_name(&format!("{}.test", "a".repeat(64))).unwrap_err(),
            TlsClientConfigError::InvalidName
        );
        let maximum = [
            "a".repeat(63),
            "b".repeat(63),
            "c".repeat(63),
            "d".repeat(61),
        ]
        .join(".");
        assert_eq!(maximum.len(), 253);
        assert!(server_name(&maximum).is_ok());
        assert!(server_name(&(maximum + "e")).is_err());
        let buffers: Vec<_> = (0..5).map(|n| vec![n; 65536]).collect();
        let slices: Vec<_> = buffers.iter().map(Vec::as_slice).collect();
        assert_eq!(
            roots(&slices).unwrap_err(),
            TlsClientConfigError::TrustLimit
        );
        // Exactly 256 KiB passes the size gate, then fails DER parsing.
        assert_eq!(
            roots(&slices[..4]).unwrap_err(),
            TlsClientConfigError::InvalidTrust
        );
    }

    #[test]
    fn standard_verifier_checks_chain_name_and_time() {
        let verify = |root, name: &str, seconds| {
            let verifier = rustls::client::WebPkiServerVerifier::builder_with_provider(
                Arc::new(roots(&[root]).unwrap()),
                provider(),
            )
            .build()
            .unwrap();
            verifier.verify_server_cert(
                &CertificateDer::from(SERVER),
                &[],
                &server_name(name).unwrap(),
                &[],
                UnixTime::since_unix_epoch(Duration::from_secs(seconds)),
            )
        };
        assert!(verify(ROOT, "fixture.test", 1798761600).is_ok()); // 2027-01-01
        use rustls::{CertificateError, Error};
        assert!(matches!(
            verify(WRONG, "fixture.test", 1798761600),
            Err(Error::InvalidCertificate(CertificateError::UnknownIssuer))
        ));
        assert!(matches!(
            verify(ROOT, "wrong.test", 1798761600),
            Err(Error::InvalidCertificate(
                CertificateError::NotValidForNameContext { .. }
            ))
        ));
        assert!(matches!(
            verify(ROOT, "fixture.test", 1924992000),
            Err(Error::InvalidCertificate(
                CertificateError::ExpiredContext { .. }
            ))
        ));
        assert!(matches!(
            verify(ROOT, "fixture.test", 1704067200),
            Err(Error::InvalidCertificate(
                CertificateError::NotValidYetContext { .. }
            ))
        ));
    }
}
