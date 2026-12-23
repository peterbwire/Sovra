//! Owned TLS transport for an already admitted loopback TCP stream.
use super::network_v4::Slot;
use super::{configure_tls_client, LoopbackStream, TlsClientConfigError};
use std::{
    io::{self, Read, Write},
    net::{Shutdown, TcpStream},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

/// Finite lifetime input/output and work ceilings; values may only narrow defaults.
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

/// Transport failure; no socket or partial application result is returned.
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
/// One bounded application exchange is available to trusted Rust callers only.
#[derive(Debug)]
pub struct AuthenticatedTlsStream {
    socket: TcpStream,
    connection: rustls::ClientConnection,
    deadline: Instant,
    wire_remaining: usize,
    steps_remaining: usize,
    _slot: Option<Slot>,
    io_limit: usize,
    application_limit: usize,
}
impl AuthenticatedTlsStream {
    /// Negotiated protocol, checked before this owner is issued.
    pub fn protocol(&self) -> Option<rustls::ProtocolVersion> {
        self.connection.protocol_version()
    }
}
impl AuthenticatedTlsStream {
    fn pump(
        &mut self,
        cancel: &AtomicBool,
        checkpoint: &mut dyn FnMut() -> bool,
    ) -> Result<(), TlsHandshakeError> {
        checked_control(self.deadline, cancel, checkpoint)?;
        if self.steps_remaining == 0 || self.wire_remaining == 0 {
            return Err(TlsHandshakeError::Limit);
        }
        self.steps_remaining -= 1;
        let mut progress = false;
        if self.connection.wants_write() {
            let mut writer = CappedWriter {
                socket: &mut self.socket,
                remaining: self.wire_remaining.min(self.io_limit),
            };
            match self.connection.write_tls(&mut writer) {
                Ok(0) => return Err(TlsHandshakeError::Io),
                Ok(n) => {
                    self.wire_remaining -= n;
                    progress = true;
                }
                Err(e) if pending(&e) => {}
                Err(_) => return Err(TlsHandshakeError::Io),
            }
        }
        checked_control(self.deadline, cancel, checkpoint)?;
        if self.connection.wants_read() && self.wire_remaining > 0 {
            let mut reader = (&mut self.socket).take(self.wire_remaining.min(self.io_limit) as u64);
            match self.connection.read_tls(&mut reader) {
                Ok(0) => return Err(TlsHandshakeError::Io),
                Ok(n) => {
                    self.wire_remaining -= n;
                    progress = true;
                    checked_control(self.deadline, cancel, checkpoint)?;
                    self.connection
                        .process_new_packets()
                        .map_err(|_| TlsHandshakeError::Tls)?;
                }
                Err(e) if pending(&e) => {}
                Err(_) => return Err(TlsHandshakeError::Io),
            }
        }
        if !progress {
            std::thread::sleep(
                Duration::from_millis(1)
                    .min(self.deadline.saturating_duration_since(Instant::now())),
            );
        }
        Ok(())
    }

    /// Send one bounded request and collect a bounded response through TLS close_notify.
    ///
    /// Consumes the owner on every outcome. Request and response limits are at most
    /// 64 KiB each. The original handshake deadline, ciphertext and pump budgets
    /// are retained, never replenished. Pass the caller's cancellation flag.
    /// No partial response is returned on failure, including TCP EOF without an
    /// authenticated close_notify. This is transport only, not HTTP framing or
    /// retry logic; successful writes do not prove peer application processing.
    pub fn exchange(
        self,
        request: &[u8],
        max_response: usize,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>, TlsHandshakeError> {
        self.exchange_checked(request, max_response, cancel, &mut || true)
    }
    /// Exchange with cooperative caller checkpoints between I/O and provider calls.
    /// Callback errors remain outer errors unchanged; transport errors remain inner.
    /// The consumed socket/slot and partial response are dropped on either failure.
    pub fn exchange_with_checkpoint<E>(
        self,
        request: &[u8],
        max_response: usize,
        cancel: &AtomicBool,
        checkpoint: impl FnMut() -> Result<(), E>,
    ) -> Result<Result<Vec<u8>, TlsHandshakeError>, E> {
        run_with_checkpoint(checkpoint, |hook| {
            self.exchange_checked(request, max_response, cancel, hook)
        })
    }
    fn exchange_checked(
        mut self,
        request: &[u8],
        max_response: usize,
        cancel: &AtomicBool,
        checkpoint: &mut dyn FnMut() -> bool,
    ) -> Result<Vec<u8>, TlsHandshakeError> {
        checked_control(self.deadline, cancel, checkpoint)?;
        if request.len() > self.application_limit || max_response > self.application_limit {
            return Err(TlsHandshakeError::Limit);
        }
        let mut sent = 0;
        while sent < request.len() || self.connection.wants_write() {
            checked_control(self.deadline, cancel, checkpoint)?;
            if sent < request.len() {
                match self
                    .connection
                    .writer()
                    .write(&request[sent..request.len().min(sent + 16384)])
                {
                    Ok(n) => sent += n,
                    Err(e) if pending(&e) => {}
                    Err(_) => return Err(TlsHandshakeError::Io),
                }
            }
            self.pump(cancel, checkpoint)?;
        }
        let mut response = Vec::new();
        let mut buffer = [0; 4096];
        loop {
            checked_control(self.deadline, cancel, checkpoint)?;
            let capacity = buffer.len().min(max_response - response.len() + 1);
            match self.connection.reader().read(&mut buffer[..capacity]) {
                Ok(0) => return Ok(response), // Rustls only yields clean EOF after close_notify.
                Ok(n) => {
                    if n > max_response - response.len() {
                        return Err(TlsHandshakeError::Limit);
                    }
                    response.extend_from_slice(&buffer[..n]);
                }
                Err(e) if pending(&e) => self.pump(cancel, checkpoint)?,
                Err(_) => return Err(TlsHandshakeError::Io),
            }
        }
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
    authenticate_owned_tls(
        TlsSocket {
            socket,
            expected_peer: None,
            slot: None,
            io_limit: 16384,
            application_limit: 65536,
        },
        name,
        anchors,
        deadline,
        cancel,
        limits,
        &mut || true,
    )
}

/// Authenticate a reserved network stream without releasing or duplicating its slot.
///
/// This is a trusted embedding adapter, not a source authority grant. A future
/// host must separately admit its TLS endpoint; plaintext grants do not grant TLS.
/// Existing network byte/time limits can only narrow TLS limits. The reservation
/// survives authentication and application I/O and is released on any failure/drop.
pub fn authenticate_reserved_loopback_tls(
    stream: LoopbackStream,
    name: &str,
    anchors: &[&[u8]],
    deadline: Instant,
    cancel: &AtomicBool,
    limits: TlsHandshakeLimits,
) -> Result<AuthenticatedTlsStream, TlsHandshakeError> {
    match authenticate_reserved_loopback_tls_with_checkpoint(
        stream,
        name,
        anchors,
        deadline,
        cancel,
        limits,
        || Ok::<(), std::convert::Infallible>(()),
    ) {
        Ok(result) => result,
        Err(never) => match never {},
    }
}

/// Authenticate with a cooperative caller checkpoint while retaining stream custody.
/// Callback errors propagate unchanged outside transport errors. No caller callback
/// runs inside the cryptographic provider, so provider work remains non-preemptible.
pub fn authenticate_reserved_loopback_tls_with_checkpoint<E>(
    stream: LoopbackStream,
    name: &str,
    anchors: &[&[u8]],
    deadline: Instant,
    cancel: &AtomicBool,
    limits: TlsHandshakeLimits,
    checkpoint: impl FnMut() -> Result<(), E>,
) -> Result<Result<AuthenticatedTlsStream, TlsHandshakeError>, E> {
    authenticate_reserved_tls_with_peer(
        stream, name, anchors, deadline, cancel, limits, None, checkpoint,
    )
}

// Only a policy-validated endpoint from the admitted connect path reaches this adapter.
pub(super) fn authenticate_granted_tls_with_checkpoint<E>(
    stream: LoopbackStream,
    grant: &super::TlsClientGrant,
    deadline: Instant,
    cancel: &AtomicBool,
    limits: TlsHandshakeLimits,
    checkpoint: impl FnMut() -> Result<(), E>,
) -> Result<Result<AuthenticatedTlsStream, TlsHandshakeError>, E> {
    let peer = std::net::SocketAddr::from((grant.address(), grant.port()));
    authenticate_reserved_tls_with_peer(
        stream,
        grant.server_name(),
        &[grant.trust_anchor()],
        deadline,
        cancel,
        limits,
        Some(peer),
        checkpoint,
    )
}

#[allow(clippy::too_many_arguments)]
fn authenticate_reserved_tls_with_peer<E>(
    stream: LoopbackStream,
    name: &str,
    anchors: &[&[u8]],
    deadline: Instant,
    cancel: &AtomicBool,
    limits: TlsHandshakeLimits,
    expected_peer: Option<std::net::SocketAddr>,
    checkpoint: impl FnMut() -> Result<(), E>,
) -> Result<Result<AuthenticatedTlsStream, TlsHandshakeError>, E> {
    let (socket, slot, network) = stream.into_tls_parts();
    let deadline = deadline.min(Instant::now() + Duration::from_millis(network.milliseconds));
    run_with_checkpoint(checkpoint, |hook| {
        authenticate_owned_tls(
            TlsSocket {
                socket,
                expected_peer,
                slot: Some(slot),
                io_limit: network.bytes.min(16384),
                application_limit: network.bytes.min(65536),
            },
            name,
            anchors,
            deadline,
            cancel,
            limits,
            hook,
        )
    })
}

// Preserve field order: socket closes before the reservation is released on
// admission/configuration errors, just as it does in AuthenticatedTlsStream.
struct TlsSocket {
    socket: TcpStream,
    // None preserves the public adapters' loopback-only contract.
    expected_peer: Option<std::net::SocketAddr>,
    slot: Option<Slot>,
    io_limit: usize,
    application_limit: usize,
}
fn authenticate_owned_tls(
    transport: TlsSocket,
    name: &str,
    anchors: &[&[u8]],
    deadline: Instant,
    cancel: &AtomicBool,
    limits: TlsHandshakeLimits,
    checkpoint: &mut dyn FnMut() -> bool,
) -> Result<AuthenticatedTlsStream, TlsHandshakeError> {
    checked_control(deadline, cancel, checkpoint)?;
    if transport.io_limit == 0 {
        return Err(TlsHandshakeError::Limit);
    }
    let maximum = TlsHandshakeLimits::default();
    if limits.wire_bytes > maximum.wire_bytes
        || limits.steps > maximum.steps
        || deadline.saturating_duration_since(Instant::now()) > Duration::from_secs(30)
        || {
            let peer = transport
                .socket
                .peer_addr()
                .map_err(|_| TlsHandshakeError::Io)?;
            match transport.expected_peer {
                Some(expected) => peer != expected,
                None => peer.ip() != std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            }
        }
    {
        return Err(TlsHandshakeError::Policy);
    }
    let (config, name) =
        configure_tls_client(name, anchors).map_err(TlsHandshakeError::Configuration)?;
    let connection =
        rustls::ClientConnection::new(config, name).map_err(|_| TlsHandshakeError::Tls)?;
    let mut owner = AuthenticatedTlsStream {
        socket: transport.socket,
        connection,
        deadline,
        wire_remaining: limits.wire_bytes,
        steps_remaining: limits.steps,
        _slot: transport.slot,
        io_limit: transport.io_limit,
        application_limit: transport.application_limit,
    };
    owner
        .socket
        .set_nonblocking(true)
        .map_err(|_| TlsHandshakeError::Io)?;
    owner.connection.set_buffer_limit(Some(32 * 1024));
    loop {
        checked_control(owner.deadline, cancel, checkpoint)?;
        if !owner.connection.is_handshaking() && !owner.connection.wants_write() {
            if owner.connection.protocol_version() != Some(rustls::ProtocolVersion::TLSv1_3)
                || owner.connection.alpn_protocol() != Some(b"http/1.1")
            {
                return Err(TlsHandshakeError::Tls);
            }
            return Ok(owner);
        }
        owner.pump(cancel, checkpoint)?;
    }
}

// Preserve non-Clone caller failures without coupling the transport to VM types.
fn run_with_checkpoint<T, E>(
    mut checkpoint: impl FnMut() -> Result<(), E>,
    run: impl FnOnce(&mut dyn FnMut() -> bool) -> Result<T, TlsHandshakeError>,
) -> Result<Result<T, TlsHandshakeError>, E> {
    let mut failure = None;
    let result = run(&mut || match checkpoint() {
        Ok(()) => true,
        Err(error) => {
            failure = Some(error);
            false
        }
    });
    match failure {
        Some(error) => Err(error),
        None => Ok(result),
    }
}
fn checked_control(
    deadline: Instant,
    cancel: &AtomicBool,
    checkpoint: &mut dyn FnMut() -> bool,
) -> Result<(), TlsHandshakeError> {
    control(deadline, cancel)?;
    if !checkpoint() {
        return Err(TlsHandshakeError::Cancelled);
    }
    control(deadline, cancel)
}
