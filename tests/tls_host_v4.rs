//! TLS endpoint authority and execution-scoped stop/custody at the trusted host boundary.
#![cfg(target_os = "linux")]
use sovra::compiler::v2::{
    parse_json, DataHostPolicy, JsonLimits, NetworkHostV4, TlsHandshakeLimits,
};
use std::{
    io::{BufRead, BufReader},
    net::TcpListener,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};
struct Trust(PathBuf);
impl Trust {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "svr-tls-host-{}-{}.der",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, include_bytes!("fixtures/tls-client/root.der")).unwrap();
        Self(path)
    }
    fn host(&self, port: u16, name: &str) -> NetworkHostV4 {
        load(&format!(
            r#"{{"version":4,"limits":{{"streams":1}},"tls_clients":[{{"alias":"api","port":{port},"server_name":"{name}","trust_file":"{}"}}]}}"#,
            self.0.display()
        ))
    }
    fn remote_host(&self, port: u16, name: &str, address: &str, limits: &str) -> NetworkHostV4 {
        load(&format!(
            r#"{{"version":4,"limits":{limits},"remote_tls_clients":[{{"alias":"api","address":"{address}","port":{port},"server_name":"{name}","trust_file":"{}","connect_ms":250}}]}}"#,
            self.0.display()
        ))
    }
}
impl Drop for Trust {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn load(json: &str) -> NetworkHostV4 {
    match DataHostPolicy::from_policy(json.as_bytes()).unwrap() {
        DataHostPolicy::Network(host) => host,
        _ => panic!("wrong host"),
    }
}
#[test]
fn no_tls_grant_plaintext_only_and_listen_only_refuse_before_connect() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    for policy in [
        r#"{"version":4}"#.to_string(),
        format!(r#"{{"version":4,"connect_ports":[{port}]}}"#),
        format!(r#"{{"version":4,"listen_ports":[{port}]}}"#),
    ] {
        let host = load(&policy);
        assert_eq!(
            host.tls_exchange("api", b"ping", 4, TlsHandshakeLimits::default())
                .unwrap_err()
                .code,
            "authority"
        );
        assert_eq!(host.usage(), (0, 0));
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}
#[test]
fn invalid_alias_limits_and_stopped_host_refuse_before_connect() {
    let trust = Trust::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let host = trust.host(listener.local_addr().unwrap().port(), "fixture.test");
    assert_eq!(
        host.tls_exchange("other", b"ping", 4, TlsHandshakeLimits::default())
            .unwrap_err()
            .code,
        "authority"
    );
    assert_eq!(
        host.tls_exchange("api", &vec![0; 65537], 4, TlsHandshakeLimits::default())
            .unwrap_err()
            .code,
        "limit"
    );
    assert_eq!(
        host.tls_exchange("api", b"ping", 65537, TlsHandshakeLimits::default())
            .unwrap_err()
            .code,
        "limit"
    );
    assert_eq!(
        host.tls_exchange(
            "api",
            b"ping",
            4,
            TlsHandshakeLimits {
                wire_bytes: 0,
                ..TlsHandshakeLimits::default()
            }
        )
        .unwrap_err()
        .code,
        "limit"
    );
    host.stop_handle().request_stop();
    assert_eq!(
        host.tls_exchange("api", b"ping", 4, TlsHandshakeLimits::default())
            .unwrap_err()
            .code,
        "cancelled"
    );
    assert_eq!(host.usage(), (0, 0));
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}
#[test]
fn captured_endpoint_connects_without_plaintext_grant_and_releases_on_error() {
    for (mode, name) in [
        ("app-clean", "fixture.test"),
        ("reject", "wrong.test"),
        ("app-truncate", "fixture.test"),
    ] {
        let trust = Trust::new();
        let mut child = Command::new("python3")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/tls-client/peer.py"
            ))
            .arg(mode)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let mut port = String::new();
        output.read_line(&mut port).unwrap();
        let port: u16 = port.trim().parse().unwrap();
        let mut host = trust.host(port, name);
        std::fs::remove_file(&trust.0).unwrap();
        let request = parse_json(
            format!(r#"{{"version":4,"op":"net.connect","port":{port}}}"#).as_bytes(),
            JsonLimits::DEFAULT,
        )
        .unwrap();
        assert_eq!(
            host.call(&request, || Ok::<(), ()>(()))
                .unwrap()
                .unwrap_err()
                .code,
            "authority"
        );
        let result = host.tls_exchange("api", b"ping", 4, TlsHandshakeLimits::default());
        match mode {
            "app-clean" => assert_eq!(result.unwrap(), b"pong"),
            "reject" => assert_eq!(result.unwrap_err().code, "tls"),
            _ => assert_eq!(result.unwrap_err().code, "io"),
        }
        assert_eq!(host.usage(), (0, 0));
        assert!(child.wait().unwrap().success());
    }
}
#[test]
fn host_stop_cancels_pending_authenticated_exchange_and_releases_slot() {
    let trust = Trust::new();
    let mut child = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/tls-client/peer.py"
        ))
        .arg("app-stall")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut port = String::new();
    output.read_line(&mut port).unwrap();
    let host = trust.host(port.trim().parse().unwrap(), "fixture.test");
    let stop = host.stop_handle();
    let stopper = std::thread::spawn(move || {
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "application request verified");
        stop.request_stop();
        line.clear();
        output.read_line(&mut line).unwrap();
        assert_eq!(
            line.trim(),
            "peer verified authenticated application exchange"
        );
    });
    let result = host.tls_exchange("api", b"ping", 4, TlsHandshakeLimits::default());
    stopper.join().unwrap();
    assert_eq!(result.unwrap_err().code, "cancelled");
    assert_eq!(host.usage(), (0, 0));
    assert!(child.wait().unwrap().success());
}

#[test]
fn trusted_https_get_reuses_http_framing_and_grant_identity() {
    use sovra::compiler::v2::JsonValue as J;
    for mode in [
        "http-fixed",
        "http-chunked",
        "http-info",
        "http-conflict",
        "http-extra",
        "http-short",
        "http-redirect",
        "http-truncate",
        "http-bodylimit",
    ] {
        let trust = Trust::new();
        let mut child = Command::new("python3")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/tls-client/peer.py"
            ))
            .arg(mode)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let mut port = String::new();
        output.read_line(&mut port).unwrap();
        let mut host = trust.host(port.trim().parse().unwrap(), "fixture.test");
        if mode == "http-bodylimit" {
            let mut limits = sovra::compiler::v2::HttpExchangeLimits::DEFAULT;
            limits.request.body_bytes = 3;
            host.set_http_limits(limits).unwrap();
        }
        let result = host.https_get("api", "/status?x=1");
        match mode {
            "http-fixed" | "http-chunked" | "http-info" | "http-redirect" => {
                let J::Object(fields) = result.unwrap() else {
                    panic!("expected response descriptor")
                };
                assert_eq!(
                    fields.iter().find(|(key, _)| key == "status").unwrap().1,
                    J::Int(if mode == "http-redirect" { 302 } else { 200 })
                );
                assert_eq!(
                    fields.iter().find(|(key, _)| key == "body").unwrap().1,
                    J::String(
                        if mode == "http-redirect" {
                            ""
                        } else {
                            "cG9uZw=="
                        }
                        .into()
                    )
                );
                if mode == "http-fixed" {
                    let J::Array(headers) =
                        &fields.iter().find(|(key, _)| key == "headers").unwrap().1
                    else {
                        panic!("headers")
                    };
                    assert!(headers.contains(&J::Array(vec![
                        J::String("X-Binary".into()),
                        J::String("/w==".into())
                    ])));
                }
            }
            "http-truncate" => assert_eq!(result.unwrap_err().code, "io"),
            "http-bodylimit" => assert_eq!(result.unwrap_err().code, "limit"),
            "http-short" => assert_eq!(result.unwrap_err().code, "truncated"),
            _ => assert_eq!(result.unwrap_err().code, "framing"),
        }
        assert_eq!(host.usage(), (0, 0));
        assert!(child.wait().unwrap().success(), "peer failed: {mode}");
    }
}
#[test]
fn https_invalid_targets_and_http_limits_refuse_before_connection() {
    let trust = Trust::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut host = trust.host(listener.local_addr().unwrap().port(), "fixture.test");
    for target in [
        "",
        "https://elsewhere/",
        "//elsewhere/",
        "/#fragment",
        "/\r\nHost: attacker",
    ] {
        assert_eq!(host.https_get("api", target).unwrap_err().code, "input");
    }
    host.set_http_limits(sovra::compiler::v2::HttpExchangeLimits {
        io_operations: 0,
        ..sovra::compiler::v2::HttpExchangeLimits::DEFAULT
    })
    .unwrap();
    assert_eq!(host.https_get("api", "/").unwrap_err().code, "limit");
    assert_eq!(host.usage(), (0, 0));
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn explicit_address_tls_keeps_identity_and_releases_custody() {
    for (mode, name) in [
        ("app-clean", "fixture.test"),
        ("reject", "wrong.test"),
        ("app-truncate", "fixture.test"),
    ] {
        let trust = Trust::new();
        let mut child = Command::new("python3")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/tls-client/peer.py"
            ))
            .args([mode, "127.0.0.2"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let mut port = String::new();
        output.read_line(&mut port).unwrap();
        let port = port.trim().parse().unwrap();
        // A distinct listener detects accidental connection to the legacy address.
        let wrong = TcpListener::bind(("127.0.0.1", port)).unwrap();
        wrong.set_nonblocking(true).unwrap();
        let host = trust.remote_host(port, name, "127.0.0.2", r#"{"streams":1}"#);
        let result = host.tls_exchange("api", b"ping", 4, TlsHandshakeLimits::default());
        match mode {
            "app-clean" => assert_eq!(result.unwrap(), b"pong"),
            "reject" => assert_eq!(result.unwrap_err().code, "tls"),
            _ => assert_eq!(result.unwrap_err().code, "io"),
        }
        assert_eq!(host.usage(), (0, 0));
        assert_eq!(
            wrong.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert!(child.wait().unwrap().success(), "{mode}");
    }
}
#[test]
fn remote_connect_preflight_preserves_budgets_stop_and_caller_errors() {
    let trust = Trust::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    for (limits, expected) in [
        (r#"{"streams":0}"#, "limit"),
        (r#"{"milliseconds":0}"#, "timeout"),
    ] {
        let host = trust.remote_host(port, "fixture.test", "127.0.0.1", limits);
        assert_eq!(host.https_get("api", "/").unwrap_err().code, expected);
        assert_eq!(host.usage(), (0, 0));
    }
    let host = trust.remote_host(port, "fixture.test", "127.0.0.1", "{}");
    let error = host
        .https_get_with_checkpoint("api", "/", || Err::<(), _>("caller stopped"))
        .unwrap_err();
    assert_eq!(error, "caller stopped");
    host.stop_handle().request_stop();
    assert_eq!(host.https_get("api", "/").unwrap_err().code, "cancelled");
    assert_eq!(host.usage(), (0, 0));
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn public_loopback_authentication_does_not_inherit_remote_authority() {
    let listener = TcpListener::bind("127.0.0.2:0").unwrap();
    let socket = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (peer, _) = listener.accept().unwrap();
    let result = sovra::compiler::v2::authenticate_loopback_tls(
        socket,
        "fixture.test",
        &[include_bytes!("fixtures/tls-client/root.der")],
        std::time::Instant::now() + std::time::Duration::from_secs(1),
        &std::sync::atomic::AtomicBool::new(false),
        TlsHandshakeLimits::default(),
    );
    assert!(matches!(
        result,
        Err(sovra::compiler::v2::TlsHandshakeError::Policy)
    ));
    drop(peer);
}
