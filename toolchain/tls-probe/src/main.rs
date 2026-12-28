#![forbid(unsafe_code)]

fn main() {
    let provider = rustls::crypto::ring::default_provider();
    let config = rustls::ClientConfig::builder_with_provider(provider.into())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_root_certificates(rustls::RootCertStore::empty())
        .with_no_client_auth();
    let name = rustls::pki_types::ServerName::try_from("fixture.test")
        .unwrap()
        .to_owned();
    let connection = rustls::ClientConnection::new(std::sync::Arc::new(config), name).unwrap();
    assert!(connection.is_handshaking());
    println!("PASS explicit ring provider, TLS 1.3 client construction; no socket effects");
}
