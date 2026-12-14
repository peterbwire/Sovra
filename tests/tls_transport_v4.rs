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

#[test]
#[cfg(target_os = "linux")]
fn reserved_tls_retains_slots_and_releases_every_completed_path() {
    use sovra::compiler::v2::{authenticate_reserved_loopback_tls, LoopbackNetwork, NetworkLimits};
    for (mode, bytes, expected) in [
        ("valid", 65536, Ok(())),
        ("app-clean", 65536, Ok(())),
        ("app-truncate", 65536, Err(TlsHandshakeError::Io)),
        ("reject", 65536, Err(TlsHandshakeError::Tls)),
        ("valid", 3, Err(TlsHandshakeError::Limit)),
        ("app-clean", 4, Ok(())),
        ("stall", 0, Err(TlsHandshakeError::Limit)),
    ] {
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
        let port = port.trim().parse().unwrap();
        let mut network = LoopbackNetwork::new(NetworkLimits {
            streams: 1,
            bytes,
            ..NetworkLimits::DEFAULT
        })
        .unwrap();
        network.grant_connect_port(port).unwrap();
        let stream = network.connect(port, || Ok::<(), ()>(())).unwrap().unwrap();
        assert_eq!(network.usage(), (0, 1));
        assert_eq!(
            network
                .connect(port, || Ok::<(), ()>(()))
                .unwrap()
                .unwrap_err()
                .code,
            "limit"
        );
        let cancel = AtomicBool::new(false);
        let result = authenticate_reserved_loopback_tls(
            stream,
            if mode == "reject" {
                "wrong.test"
            } else {
                "fixture.test"
            },
            &[ROOT],
            Instant::now() + Duration::from_secs(3),
            &cancel,
            TlsHandshakeLimits::default(),
        );
        let result = match result {
            Ok(owner) => {
                assert_eq!(network.usage(), (0, 1), "slot lost during authentication");
                assert_eq!(
                    network
                        .connect(port, || Ok::<(), ()>(()))
                        .unwrap()
                        .unwrap_err()
                        .code,
                    "limit"
                );
                if mode.starts_with("app-") || bytes == 3 {
                    owner
                        .exchange(b"ping", 4, &cancel)
                        .map(|data| assert_eq!(data, b"pong"))
                } else {
                    drop(owner);
                    Ok(())
                }
            }
            Err(error) => Err(error),
        };
        assert_eq!(result, expected, "mode {mode}, bytes {bytes}");
        assert_eq!(network.usage(), (0, 0), "reservation leaked");
        assert!(child.wait().unwrap().success());
        // Reuse the same authority domain's capacity, not merely a fresh counter.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let next = listener.local_addr().unwrap().port();
        network.grant_connect_port(next).unwrap();
        let stream = network.connect(next, || Ok::<(), ()>(())).unwrap().unwrap();
        assert_eq!(network.usage(), (0, 1));
        drop(stream);
        assert_eq!(network.usage(), (0, 0));
    }
}

#[test]
#[cfg(target_os = "linux")]
fn reserved_tls_cancellation_keeps_pending_slot_then_releases_it() {
    use sovra::compiler::v2::{authenticate_reserved_loopback_tls, LoopbackNetwork, NetworkLimits};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut network = LoopbackNetwork::new(NetworkLimits {
        streams: 1,
        ..NetworkLimits::DEFAULT
    })
    .unwrap();
    network.grant_connect_port(port).unwrap();
    let stream = network.connect(port, || Ok::<(), ()>(())).unwrap().unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let cancel = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            authenticate_reserved_loopback_tls(
                stream,
                "fixture.test",
                &[ROOT],
                Instant::now() + Duration::from_secs(3),
                &cancel,
                TlsHandshakeLimits::default(),
            )
        });
        // Actual ClientHello bytes prove the worker is inside the handshake.
        let mut buffer = [0; 4096];
        use std::io::Read;
        assert!(peer.read(&mut buffer).unwrap() > 0);
        assert_eq!(network.usage(), (0, 1));
        assert_eq!(
            network
                .connect(port, || Ok::<(), ()>(()))
                .unwrap()
                .unwrap_err()
                .code,
            "limit"
        );
        cancel.store(true, Ordering::Release);
        assert_eq!(
            worker.join().unwrap().unwrap_err(),
            TlsHandshakeError::Cancelled
        );
    });
    assert_eq!(network.usage(), (0, 0));
}

#[test]
#[cfg(target_os = "linux")]
fn reserved_tls_honors_narrower_network_deadline_and_configuration_cleanup() {
    use sovra::compiler::v2::{
        authenticate_reserved_loopback_tls, LoopbackNetwork, NetworkLimits, TlsClientConfigError,
    };
    for name in ["fixture.test", "*.test"] {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut network = LoopbackNetwork::new(NetworkLimits {
            streams: 1,
            milliseconds: 100,
            ..NetworkLimits::DEFAULT
        })
        .unwrap();
        network.grant_connect_port(port).unwrap();
        let stream = network.connect(port, || Ok::<(), ()>(())).unwrap().unwrap();
        let (mut peer, _) = listener.accept().unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
        let start = Instant::now();
        let result = authenticate_reserved_loopback_tls(
            stream,
            name,
            &[ROOT],
            start + Duration::from_secs(3),
            &AtomicBool::new(false),
            TlsHandshakeLimits::default(),
        );
        let expected = if name == "fixture.test" {
            TlsHandshakeError::Timeout
        } else {
            TlsHandshakeError::Configuration(TlsClientConfigError::InvalidName)
        };
        assert_eq!(result.unwrap_err(), expected);
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "network deadline was widened"
        );
        assert_eq!(network.usage(), (0, 0));
        use std::io::Read;
        let mut received = Vec::new();
        peer.read_to_end(&mut received).unwrap();
        if name == "*.test" {
            assert!(received.is_empty(), "configuration failure sent bytes");
        }
    }
}

#[test]
#[cfg(target_os = "linux")]
fn caller_checkpoint_error_survives_pending_handshake_and_releases_reservation() {
    use sovra::compiler::v2::{
        authenticate_reserved_loopback_tls_with_checkpoint, LoopbackNetwork, NetworkLimits,
    };
    use std::io::Read;
    for preflight in [true, false] {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut network = LoopbackNetwork::new(NetworkLimits {
            streams: 1,
            ..NetworkLimits::DEFAULT
        })
        .unwrap();
        network.grant_connect_port(port).unwrap();
        let stream = network.connect(port, || Ok::<(), ()>(())).unwrap().unwrap();
        let (mut peer, _) = listener.accept().unwrap();
        peer.set_nonblocking(true).unwrap();
        let mut marker = Some(Box::new(1234_u64));
        let original = &**marker.as_ref().unwrap() as *const u64;
        let mut observed = false;
        let result = authenticate_reserved_loopback_tls_with_checkpoint(
            stream,
            "fixture.test",
            &[ROOT],
            Instant::now() + Duration::from_secs(3),
            &AtomicBool::new(false),
            TlsHandshakeLimits::default(),
            || {
                if preflight {
                    return Err(marker.take().unwrap());
                }
                let mut bytes = [0; 4096];
                match peer.read(&mut bytes) {
                    Ok(n) if n > 0 => {
                        observed = true;
                        assert_eq!(network.usage(), (0, 1));
                        Err(marker.take().unwrap())
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(()),
                    other => panic!("unexpected peer state {other:?}"),
                }
            },
        );
        let returned = result.unwrap_err();
        assert_eq!(
            &*returned as *const u64, original,
            "caller error was replaced"
        );
        assert_eq!(observed, !preflight);
        assert_eq!(network.usage(), (0, 0));
        peer.set_nonblocking(false).unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
        let mut remaining = Vec::new();
        peer.read_to_end(&mut remaining).unwrap();
        if preflight {
            assert!(remaining.is_empty());
        }
    }
}
#[test]
fn caller_checkpoint_error_discards_authenticated_partial_response() {
    let mut child = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/tls-client/peer.py"
        ))
        .arg("app-partial")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut port = String::new();
    output.read_line(&mut port).unwrap();
    let socket = TcpStream::connect(format!("127.0.0.1:{}", port.trim())).unwrap();
    let cancel = AtomicBool::new(false);
    let owner = authenticate_loopback_tls(
        socket,
        "fixture.test",
        &[ROOT],
        Instant::now() + Duration::from_secs(3),
        &cancel,
        TlsHandshakeLimits::default(),
    )
    .unwrap();
    let ready = Arc::new(AtomicBool::new(false));
    let signal = ready.clone();
    let observer = std::thread::spawn(move || {
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "application request verified");
        line.clear();
        output.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "partial response sent");
        signal.store(true, Ordering::Release);
        line.clear();
        output.read_line(&mut line).unwrap();
        assert_eq!(
            line.trim(),
            "peer verified authenticated application exchange"
        );
    });
    let mut marker = Some(Box::new(5678_u64));
    let original = &**marker.as_ref().unwrap() as *const u64;
    let result = owner.exchange_with_checkpoint(b"ping", 4, &cancel, || {
        if ready.load(Ordering::Acquire) {
            Err(marker.take().unwrap())
        } else {
            Ok(())
        }
    });
    assert_eq!(&*result.unwrap_err() as *const u64, original);
    observer.join().unwrap();
    assert!(child.wait().unwrap().success());
}
