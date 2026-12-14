//! Owned handshake foundation for an already admitted loopback TCP stream.
use super::{configure_tls_client, TlsClientConfigError};
use std::{
    io::{self, Read, Write},
    net::{Shutdown, TcpStream},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

/// Finite handshake input/output and work ceilings; values may only narrow defaults.
#[derive(Clone, Copy, Debug)]
pub struct TlsHandshakeLimits {
    /// Combined ciphertext bytes read and written.
    pub wire_bytes: usize,
    /// Maximum nonblocking pump iterations, including idle iterations.
    pub steps: usize,
}
impl Default for TlsHandshakeLimits {
    fn default() -> Self {
        Self {
            wire_bytes: 256 * 1024,
            steps: 30_000,
        }
    }
}

/// Handshake failure; no socket or authenticated application stream is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TlsHandshakeError {
    /// Invalid explicit trust or DNS identity.
    Configuration(TlsClientConfigError),
    /// Non-loopback socket or limits exceeding hard ceilings.
    Policy,
    /// Original deadline elapsed.
    Timeout,
    /// Caller cancellation was observed.
    Cancelled,
    /// Ciphertext or work budget exhausted.
    Limit,
    /// TCP failure or peer EOF before authenticated completion.
    Io,
    /// Certificate, handshake or negotiated protocol failure.
    Tls,
}

/// Owns a TLS 1.3 / HTTP/1.1 authenticated connection, with no raw socket access.
/// Application I/O and source policy integration are intentionally not exposed yet.
#[derive(Debug)]
pub struct AuthenticatedTlsStream {
    socket: TcpStream,
    connection: rustls::ClientConnection,
}
impl AuthenticatedTlsStream {
    /// Negotiated protocol, checked before this owner is issued.
    pub fn protocol(&self) -> Option<rustls::ProtocolVersion> {
        self.connection.protocol_version()
    }
}
impl Drop for AuthenticatedTlsStream {
    fn drop(&mut self) {
        let _ = self.socket.shutdown(Shutdown::Both);
    }
}
struct CappedWriter<'a> {
    socket: &'a mut TcpStream,
    remaining: usize,
}
impl Write for CappedWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = self
            .socket
            .write(&bytes[..bytes.len().min(self.remaining)])?;
        self.remaining -= n;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn control(deadline: Instant, cancel: &AtomicBool) -> Result<(), TlsHandshakeError> {
    if cancel.load(Ordering::Acquire) {
        return Err(TlsHandshakeError::Cancelled);
    }
    if Instant::now() >= deadline {
        return Err(TlsHandshakeError::Timeout);
    }
    Ok(())
}
fn pending(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    )
}

/// Authenticate an already-authorized loopback socket with explicit trust.
///
/// Ownership is consumed on every outcome. No connect, DNS, plaintext fallback,
/// application write or provider-global registration occurs here. The caller must
/// supply its original deadline (at most 30 seconds ahead); it is never renewed.
/// Ciphertext and pump work are bounded, but a provider verification call cannot
/// be preempted mid-call: these are cooperative, not hard CPU/allocation limits.
pub fn authenticate_loopback_tls(
    socket: TcpStream,
    name: &str,
    anchors: &[&[u8]],
    deadline: Instant,
    cancel: &AtomicBool,
    limits: TlsHandshakeLimits,
) -> Result<AuthenticatedTlsStream, TlsHandshakeError> {
    control(deadline, cancel)?;
    let maximum = TlsHandshakeLimits::default();
    if limits.wire_bytes > maximum.wire_bytes
        || limits.steps > maximum.steps
        || deadline.saturating_duration_since(Instant::now()) > Duration::from_secs(30)
        || socket.peer_addr().map_err(|_| TlsHandshakeError::Io)?.ip()
            != std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    {
        return Err(TlsHandshakeError::Policy);
    }
    let (config, name) =
        configure_tls_client(name, anchors).map_err(TlsHandshakeError::Configuration)?;
    let connection =
        rustls::ClientConnection::new(config, name).map_err(|_| TlsHandshakeError::Tls)?;
    let mut owner = AuthenticatedTlsStream { socket, connection };
    owner
        .socket
        .set_nonblocking(true)
        .map_err(|_| TlsHandshakeError::Io)?;
    owner.connection.set_buffer_limit(Some(32 * 1024));
    let mut remaining = limits.wire_bytes;
    for _ in 0..limits.steps {
        control(deadline, cancel)?;
        if !owner.connection.is_handshaking() && !owner.connection.wants_write() {
            if owner.connection.protocol_version() != Some(rustls::ProtocolVersion::TLSv1_3)
                || owner.connection.alpn_protocol() != Some(b"http/1.1")
            {
                return Err(TlsHandshakeError::Tls);
            }
            return Ok(owner);
        }
        if remaining == 0 {
            return Err(TlsHandshakeError::Limit);
        }
        let mut progress = false;
        if owner.connection.wants_write() {
            let mut writer = CappedWriter {
                socket: &mut owner.socket,
                remaining,
            };
            match owner.connection.write_tls(&mut writer) {
                Ok(0) => return Err(TlsHandshakeError::Io),
                Ok(n) => {
                    remaining -= n;
                    progress = true;
                }
                Err(e) if pending(&e) => {}
                Err(_) => return Err(TlsHandshakeError::Io),
            }
        }
        control(deadline, cancel)?;
        if owner.connection.wants_read() && remaining > 0 {
            let mut reader = (&mut owner.socket).take(remaining.min(16 * 1024) as u64);
            match owner.connection.read_tls(&mut reader) {
                Ok(0) => return Err(TlsHandshakeError::Io),
                Ok(n) => {
                    remaining -= n;
                    progress = true;
                    owner
                        .connection
                        .process_new_packets()
                        .map_err(|_| TlsHandshakeError::Tls)?;
                }
                Err(e) if pending(&e) => {}
                Err(_) => return Err(TlsHandshakeError::Io),
            }
        }
        if !progress {
            std::thread::sleep(
                Duration::from_millis(1).min(deadline.saturating_duration_since(Instant::now())),
            );
        }
    }
    Err(TlsHandshakeError::Limit)
}
