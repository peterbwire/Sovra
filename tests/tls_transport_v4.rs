//! Independent Python/OpenSSL handshake peer; no source-level TLS authority.
use sovra::compiler::v2::{authenticate_loopback_tls, TlsHandshakeError, TlsHandshakeLimits};
use std::{
    io::{BufRead, BufReader},
    net::TcpStream,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
const ROOT: &[u8] = include_bytes!("fixtures/tls-client/root.der");
const WRONG: &[u8] = include_bytes!("fixtures/tls-client/wrong-root.der");
fn run(
    mode: &str,
    name: &str,
    root: &[u8],
    timeout: u64,
    limits: TlsHandshakeLimits,
) -> Result<(), TlsHandshakeError> {
    let mut child = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/tls-client/peer.py"
        ))
        .arg(if mode == "cancel" { "stall" } else { mode })
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut port = String::new();
    output.read_line(&mut port).unwrap();
    let socket = TcpStream::connect(format!("127.0.0.1:{}", port.trim())).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker = (mode == "cancel").then(|| {
        let cancel = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(25));
            cancel.store(true, Ordering::Release);
        })
    });
    let result = authenticate_loopback_tls(
        socket,
        name,
        &[root],
        Instant::now() + Duration::from_millis(timeout),
        &cancel,
        limits,
    )
    .map(|owner| {
        assert_eq!(owner.protocol(), Some(rustls::ProtocolVersion::TLSv1_3));
        drop(owner);
    });
    if let Some(worker) = worker {
        worker.join().unwrap();
    }
    assert!(
        child.wait().unwrap().success(),
        "peer mode {mode}; client result {result:?}"
    );
    result
}
#[test]
fn independent_valid_and_fragmented_handshakes() {
    for mode in ["valid", "fragment"] {
        run(
            mode,
            "fixture.test",
            ROOT,
            3000,
            TlsHandshakeLimits::default(),
        )
        .unwrap();
    }
}
#[test]
fn independent_identity_protocol_and_truncation_refusal() {
    for (mode, name, root, error) in [
        ("reject", "wrong.test", ROOT, TlsHandshakeError::Tls),
        ("reject", "fixture.test", WRONG, TlsHandshakeError::Tls),
        ("tls12", "fixture.test", ROOT, TlsHandshakeError::Tls),
        ("alpn", "fixture.test", ROOT, TlsHandshakeError::Tls),
        ("truncate", "fixture.test", ROOT, TlsHandshakeError::Io),
    ] {
        assert_eq!(
            run(mode, name, root, 3000, TlsHandshakeLimits::default()),
            Err(error),
            "mode {mode}"
        );
    }
}
#[test]
fn independent_stall_and_wire_budget_refusal() {
    assert_eq!(
        run(
            "stall",
            "fixture.test",
            ROOT,
            25,
            TlsHandshakeLimits::default()
        ),
        Err(TlsHandshakeError::Timeout)
    );
    assert_eq!(
        run(
            "stall",
            "fixture.test",
            ROOT,
            3000,
            TlsHandshakeLimits {
                wire_bytes: 1,
                steps: 100
            }
        ),
        Err(TlsHandshakeError::Limit)
    );
}

#[test]
fn independent_cancellation_and_work_budget_refusal() {
    assert_eq!(
        run(
            "cancel",
            "fixture.test",
            ROOT,
            3000,
            TlsHandshakeLimits::default()
        ),
        Err(TlsHandshakeError::Cancelled)
    );
    assert_eq!(
        run(
            "stall",
            "fixture.test",
            ROOT,
            3000,
            TlsHandshakeLimits {
                wire_bytes: 65536,
                steps: 0
            }
        ),
        Err(TlsHandshakeError::Limit)
    );
}
