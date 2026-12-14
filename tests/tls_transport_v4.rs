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

fn exchange(
    mode: &str,
    maximum: usize,
    expire: bool,
    cancelled: bool,
) -> Result<Vec<u8>, TlsHandshakeError> {
    let mut child = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/tls-client/peer.py"
        ))
        .arg(if mode == "oversized-request" {
            "valid"
        } else {
            mode
        })
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut port = String::new();
    output.read_line(&mut port).unwrap();
    let socket = TcpStream::connect(format!("127.0.0.1:{}", port.trim())).unwrap();
    let cancel = AtomicBool::new(false);
    let deadline = Instant::now()
        + Duration::from_millis(if expire || mode == "app-stall" {
            500
        } else {
            3000
        });
    let owner = authenticate_loopback_tls(
        socket,
        "fixture.test",
        &[ROOT],
        deadline,
        &cancel,
        TlsHandshakeLimits {
            wire_bytes: if mode == "app-budget" {
                4096
            } else {
                256 * 1024
            },
            ..TlsHandshakeLimits::default()
        },
    )
    .unwrap();
    if expire {
        std::thread::sleep(
            deadline.saturating_duration_since(Instant::now()) + Duration::from_millis(1),
        );
    }
    cancel.store(cancelled, Ordering::Release);
    let request = if mode == "oversized-request" {
        vec![0; 65537]
    } else {
        b"ping".to_vec()
    };
    let result = owner.exchange(&request, maximum, &cancel);
    assert!(child.wait().unwrap().success(), "mode {mode}; {result:?}");
    result
}
#[test]
fn authenticated_exchange_requires_clean_close_and_bounds_response() {
    assert_eq!(exchange("app-clean", 4, false, false).unwrap(), b"pong");
    assert_eq!(exchange("app-empty", 0, false, false).unwrap(), b"");
    assert_eq!(
        exchange("app-clean", 3, false, false),
        Err(TlsHandshakeError::Limit)
    );
    assert_eq!(
        exchange("app-truncate", 4, false, false),
        Err(TlsHandshakeError::Io)
    );
}
#[test]
fn authenticated_exchange_retains_original_deadline_and_honors_cancellation() {
    // The original handshake-only peer proves no request is sent on preflight failure.
    assert_eq!(
        exchange("valid", 4, true, false),
        Err(TlsHandshakeError::Timeout)
    );
    assert_eq!(
        exchange("valid", 4, false, true),
        Err(TlsHandshakeError::Cancelled)
    );
}

#[test]
fn authenticated_exchange_retains_wire_budget_and_stall_deadline() {
    assert_eq!(
        exchange("app-budget", 65536, false, false),
        Err(TlsHandshakeError::Limit)
    );
    assert_eq!(
        exchange("app-stall", 4, false, false),
        Err(TlsHandshakeError::Timeout)
    );
}

#[test]
fn application_limits_refuse_before_plaintext_writes() {
    assert_eq!(
        exchange("valid", 65537, false, false),
        Err(TlsHandshakeError::Limit)
    );
    assert_eq!(
        exchange("oversized-request", 4, false, false),
        Err(TlsHandshakeError::Limit)
    );
}
