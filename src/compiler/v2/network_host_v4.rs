//! Execution-scoped JSON requests for trusted loopback socket owners.
use super::{
    HostError, JsonValue as J, LoopbackListener, LoopbackNetwork, LoopbackStream, NetworkLimits,
    NetworkRead, RuntimeBytesLimits, RuntimeBytesV2, RuntimeDataWork, RuntimeValueFuel,
};
use crate::compiler::execution::MaterializationLimits;
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
};
fn error(code: &'static str, message: &'static str) -> HostError {
    HostError {
        code,
        message: message.into(),
    }
}
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);
#[cfg(target_os = "linux")]
static PROCESS_SIGNAL_MODE_USED: AtomicBool = AtomicBool::new(false);
/// Callback ownership for the explicit one-shot Linux launch mode.
#[cfg(target_os = "linux")]
#[derive(Debug)]
pub(crate) struct ProcessSignalRegistration(Vec<signal_hook::SigId>);
#[cfg(target_os = "linux")]
impl Drop for ProcessSignalRegistration {
    fn drop(&mut self) {
        for id in self.0.drain(..) {
            signal_hook::low_level::unregister(id);
        }
    }
}

fn token() -> Result<i64, HostError> {
    let mut current = NEXT_HANDLE.load(Ordering::Acquire);
    for _ in 0..128 {
        if current >= i64::MAX as u64 {
            return Err(error("limit", "network handle space exhausted"));
        }
        match NEXT_HANDLE.compare_exchange(
            current,
            current + 1,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => return Ok(current as i64),
            Err(next) => current = next,
        }
    }
    Err(error(
        "limit",
        "network handle admission contention exceeded",
    ))
}
#[derive(Debug)]
enum Owner {
    Listener(LoopbackListener),
    Outbound(LoopbackStream),
    ClientResponse(Box<super::HttpClientReader>, usize),
    Stream {
        stream: LoopbackStream,
        accepted: std::time::Instant,
    },
    Http(super::http_exchange_v4::HttpConnection),
    PendingResponse(Box<super::http_exchange_v4::PendingResponse>),
    PendingRefusal(Box<super::http_exchange_v4::PendingRefusal>),
    PendingVerification(Box<super::http_exchange_v4::PendingVerification>),
    PendingHead(Box<super::http_exchange_v4::PendingHead>),
    PendingBody(Box<super::http_exchange_v4::PendingBody>),
}
/// Trusted supervisor capability to request cooperative stop in one network scope.
/// Clones share a sticky flag, not sockets or authority to execute/clean up work.
/// No OS signal handlers are installed; callers choose their own supervisor.
#[derive(Clone, Debug)]
pub struct NetworkStopHandleV4(Arc<AtomicBool>);
impl NetworkStopHandleV4 {
    /// Request graceful stop. Repeated requests are idempotent and cannot reset it.
    /// This only stores a flag; the execution thread must observe it and drive drain.
    pub fn request_stop(&self) {
        self.0.store(true, Ordering::Release);
    }
}
/// Mutable trusted execution scope. Tokens alias one owner and never duplicate sockets.
/// Closing invalidates all token aliases; tokens are never reused in this process.
#[derive(Debug)]
pub struct NetworkHostV4 {
    network: LoopbackNetwork,
    tls_clients: Vec<super::TlsClientGrant>,
    stop: NetworkStopHandleV4,
    draining: bool,
    drain_deadline: Option<std::time::Instant>,
    owners: BTreeMap<i64, Owner>,
    limits: NetworkLimits,
    // Keep the public DataHostPolicy variants compact on every supported host.
    // Limits remain uniquely owned and connections still receive value snapshots.
    http: Box<super::HttpExchangeLimits>,
    http_access: Option<Box<super::HttpAccessPolicy>>,
    http_verifier: Option<super::http_authentication_v4::Verifier>,
    http_admission: Option<Box<super::http_admission_v4::HttpAdmission>>,
}
impl NetworkHostV4 {
    /// Start a denied host with only lowerable socket limits.
    pub fn new(limits: NetworkLimits) -> Result<Self, HostError> {
        Ok(Self {
            network: LoopbackNetwork::new(limits)?,
            tls_clients: Vec::new(),
            stop: NetworkStopHandleV4(Arc::new(AtomicBool::new(false))),
            draining: false,
            drain_deadline: None,
            owners: BTreeMap::new(),
            limits,
            http: Box::new(super::HttpExchangeLimits::DEFAULT),
            http_access: None,
            http_verifier: None,
            http_admission: None,
        })
    }
    pub(super) fn set_tls_clients(&mut self, grants: Vec<super::TlsClientGrant>) {
        self.tls_clients = grants;
    }
    /// Inspect an explicitly captured TLS endpoint; no plaintext grant fallback.
    pub fn tls_client(&self, alias: &str) -> Option<&super::TlsClientGrant> {
        self.tls_clients.iter().find(|grant| grant.alias() == alias)
    }
    /// One trusted TLS exchange selected solely by a captured endpoint alias.
    ///
    /// No source operation is registered here. Plaintext/listen grants are not
    /// consulted or changed. The original aggregate deadline covers connect,
    /// handshake and exchange; the host's sticky stop flag controls every stage.
    /// Raw transport leaves HTTP framing to the caller; use `https_get` for GET.
    pub fn tls_exchange(
        &self,
        alias: &str,
        request: &[u8],
        max_response: usize,
        limits: super::TlsHandshakeLimits,
    ) -> Result<Vec<u8>, HostError> {
        let deadline = std::time::Instant::now()
            + std::time::Duration::from_millis(
                self.limits
                    .milliseconds
                    .min(self.http.milliseconds)
                    .min(30000),
            );
        self.tls_exchange_until(alias, request, max_response, limits, deadline, &mut || true)
    }
    fn tls_exchange_until(
        &self,
        alias: &str,
        request: &[u8],
        max_response: usize,
        limits: super::TlsHandshakeLimits,
        deadline: std::time::Instant,
        checkpoint: &mut dyn FnMut() -> bool,
    ) -> Result<Vec<u8>, HostError> {
        host_tls_checkpoint(checkpoint)?;
        let grant = self
            .tls_client(alias)
            .ok_or_else(|| error("authority", "TLS endpoint was not granted"))?;
        if self.stop_requested() {
            return Err(error("cancelled", "host stop requested"));
        }
        if self.draining {
            return Err(error("draining", "host is draining"));
        }
        let maximum = super::TlsHandshakeLimits::default();
        if request.len() > self.limits.bytes.min(65536)
            || max_response > self.limits.bytes.min(65536)
            || self.limits.bytes == 0
            || limits.wire_bytes == 0
            || limits.steps == 0
            || limits.wire_bytes > maximum.wire_bytes
            || limits.steps > maximum.steps
        {
            return Err(error("limit", "TLS exchange limits refused"));
        }
        let milliseconds = self
            .limits
            .milliseconds
            .min(self.http.milliseconds)
            .min(30000);
        if milliseconds == 0 {
            return Err(error("timeout", "TLS exchange deadline exceeded"));
        }
        let stream = self.network.connect_tls(grant, deadline, || {
            host_tls_checkpoint(checkpoint)?;
            if self.stop_requested() {
                Err(error("cancelled", "host stop requested"))
            } else if std::time::Instant::now() >= deadline {
                Err(error("timeout", "TLS exchange deadline exceeded"))
            } else {
                Ok(())
            }
        })??;
        let owner = super::tls_transport_v4::authenticate_granted_tls_with_checkpoint(
            stream,
            grant,
            deadline,
            &self.stop.0,
            limits,
            || host_tls_checkpoint(checkpoint),
        )?
        .map_err(tls_error)?;
        owner
            .exchange_with_checkpoint(request, max_response, &self.stop.0, || {
                host_tls_checkpoint(checkpoint)
            })?
            .map_err(tls_error)
    }
    /// Trusted HTTPS GET with grant-derived Host/SNI/trust and existing HTTP framing.
    /// No redirect following, caller headers or proxy support is enabled.
    /// A clean TLS close is required before publishing parsed response metadata.
    pub fn https_get(&self, alias: &str, target: &str) -> Result<J, HostError> {
        self.https_get_checked(alias, target, &mut || true)
    }
    /// HTTPS GET with unchanged caller checkpoint errors outside host errors.
    pub fn https_get_with_checkpoint<E>(
        &self,
        alias: &str,
        target: &str,
        mut checkpoint: impl FnMut() -> Result<(), E>,
    ) -> Result<Result<J, HostError>, E> {
        let mut failure = None;
        let result = self.https_get_checked(alias, target, &mut || match checkpoint() {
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
    fn https_get_checked(
        &self,
        alias: &str,
        target: &str,
        checkpoint: &mut dyn FnMut() -> bool,
    ) -> Result<J, HostError> {
        host_tls_checkpoint(checkpoint)?;
        let deadline = std::time::Instant::now()
            + std::time::Duration::from_millis(
                self.limits
                    .milliseconds
                    .min(self.http.milliseconds)
                    .min(30000),
            );
        let grant = self
            .tls_client(alias)
            .ok_or_else(|| error("authority", "TLS endpoint was not granted"))?;
        let request =
            super::http_client_v4::tls_get_request(grant, target, self.http.request.head_bytes)?;
        let mut parser = super::HttpClientBuffer::new(self.http.request)
            .map_err(|e| error(e.code, e.message))?;
        let wire = self.tls_exchange_until(
            alias,
            &request,
            self.limits.bytes.min(65536),
            super::TlsHandshakeLimits {
                steps: self.http.io_operations,
                ..super::TlsHandshakeLimits::default()
            },
            deadline,
            checkpoint,
        )?;
        host_tls_checkpoint(checkpoint)?;
        parser
            .feed(&wire, true)
            .map_err(|e| error(e.code, e.message))?;
        let response = parser
            .response()
            .map_err(|e| error(e.code, e.message))?
            .ok_or_else(|| error("truncated", "HTTPS response incomplete"))?;
        host_tls_checkpoint(checkpoint)?;
        let result = encode_client_response(response)?;
        host_tls_checkpoint(checkpoint)?;
        if self.stop_requested() {
            return Err(error("cancelled", "host stop requested"));
        }
        if std::time::Instant::now() >= deadline {
            return Err(error("timeout", "HTTPS exchange deadline exceeded"));
        }
        Ok(result)
    }
    /// Obtain a supervisor capability bound only to this execution scope.
    pub fn stop_handle(&self) -> NetworkStopHandleV4 {
        self.stop.clone()
    }
    /// Observe a sticky stop request without changing owners, deadlines or admission.
    pub fn stop_requested(&self) -> bool {
        self.stop.0.load(Ordering::Acquire)
    }
    #[cfg(target_os = "linux")]
    pub(crate) fn install_process_signals(&self) -> Result<ProcessSignalRegistration, HostError> {
        // signal-hook does not restore SIG_DFL on unregister. This mode is for a
        // one-shot launch process that exits after execution, never an embedder.
        PROCESS_SIGNAL_MODE_USED
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| {
                error(
                    "policy",
                    "signal launch mode may be selected only once per process",
                )
            })?;
        let mut registrations = ProcessSignalRegistration(Vec::with_capacity(2));
        for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
            let id = signal_hook::flag::register(signal, self.stop.0.clone())
                .map_err(|_| error("signal", "cannot install process stop notification"))?;
            registrations.0.push(id);
        }
        Ok(registrations)
    }
    /// Permanently stop listener admission in this execution scope.
    /// Existing streams retain their original deadlines and may finish normally.
    pub fn begin_drain(&mut self) -> usize {
        self.draining = true;
        let before = self.owners.len();
        self.owners
            .retain(|_, owner| !matches!(owner, Owner::Listener(_)));
        before - self.owners.len()
    }
    /// Whether listener admission has been permanently stopped.
    pub fn is_draining(&self) -> bool {
        self.draining
    }
    /// Snapshot accepted owners after drain; None means listener admission is still open.
    /// This does not poll, expire or close any owner.
    pub fn drain_remaining(&self) -> Option<usize> {
        self.draining.then_some(self.owners.len())
    }
    /// Begin draining with a lowerable, poll-enforced grace period of at most 30 seconds.
    /// Repeating this can shorten, never extend, an existing deadline.
    pub fn begin_drain_with_timeout(&mut self, milliseconds: u64) -> Result<usize, HostError> {
        if milliseconds > 30000 {
            return Err(error(
                "policy",
                "drain grace period exceeds 30000 milliseconds",
            ));
        }
        let deadline = std::time::Instant::now()
            .checked_add(std::time::Duration::from_millis(milliseconds))
            .ok_or_else(|| error("policy", "drain deadline overflow"))?;
        self.drain_deadline = Some(
            self.drain_deadline
                .map_or(deadline, |old| old.min(deadline)),
        );
        Ok(self.begin_drain())
    }
    /// Observe completion, closing all remaining owners when the grace period expires.
    /// Callers must drive polls; cleanup is synchronous and may report an error.
    pub fn poll_drain(&mut self) -> Result<bool, HostError> {
        if !self.draining {
            return Err(error("input", "network scope is not draining"));
        }
        if !self.owners.is_empty()
            && self
                .drain_deadline
                .is_some_and(|deadline| std::time::Instant::now() >= deadline)
        {
            self.close_all()?;
        }
        Ok(self.owners.is_empty())
    }
    /// Narrow aggregate HTTP policy before any socket owners are issued.
    pub fn set_http_limits(&mut self, limits: super::HttpExchangeLimits) -> Result<(), HostError> {
        limits.validate()?;
        if !self.owners.is_empty() {
            return Err(error(
                "policy",
                "HTTP limits must be configured before socket creation",
            ));
        }
        *self.http = limits;
        Ok(())
    }
    /// Configure trusted HTTP head admission before creating socket owners.
    pub fn set_http_access(&mut self, policy: super::HttpAccessPolicy) -> Result<(), HostError> {
        if !self.owners.is_empty() {
            return Err(error(
                "policy",
                "HTTP access must be configured before socket creation",
            ));
        }
        self.http_access = Some(Box::new(policy));
        Ok(())
    }
    /// Install a trusted Bearer verifier before creating socket owners, after HTTP access policy.
    /// No external JSON policy or Sovra source request can register a verifier.
    pub fn set_http_bearer_verifier(
        &mut self,
        verifier: Box<dyn super::HttpBearerVerifier>,
    ) -> Result<(), HostError> {
        if !self.owners.is_empty() || self.http_access.is_none() {
            return Err(error(
                "policy",
                "HTTP verifier requires access policy and no live socket owners",
            ));
        }
        self.http_verifier = Some(super::http_authentication_v4::Verifier(verifier));
        Ok(())
    }
    /// Set optional aggregate HTTP attempt admission before any socket owners are issued.
    pub fn set_http_admission(
        &mut self,
        policy: super::HttpAdmissionPolicy,
    ) -> Result<(), HostError> {
        if !self.owners.is_empty() {
            return Err(error(
                "policy",
                "HTTP admission must be configured before socket creation",
            ));
        }
        self.http_admission = Some(Box::new(super::http_admission_v4::HttpAdmission::new(
            policy,
        )?));
        Ok(())
    }
    /// Explicit trusted exact-port authority; request data cannot create grants.
    pub fn grant_port(&mut self, port: u16) -> Result<(), HostError> {
        self.network.grant_port(port)
    }
    /// Authorize a single outbound IPv4 loopback destination.
    pub fn grant_connect_port(&mut self, port: u16) -> Result<(), HostError> {
        self.network.grant_connect_port(port)
    }
    /// Current listener and stream reservations in this execution scope.
    pub fn usage(&self) -> (usize, usize) {
        self.network.usage()
    }
    /// Validate and execute a version-four network request, preserving callback errors.
    pub fn call<E>(
        &mut self,
        request: &J,
        mut checkpoint: impl FnMut() -> Result<(), E>,
    ) -> Result<Result<J, HostError>, E> {
        checkpoint()?;
        let fields = match request {
            J::Object(fields) if fields.len() <= 8 => fields,
            _ => return Ok(Err(error("input", "bounded request object required"))),
        };
        let get = |name: &str| {
            fields
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, v)| v)
                .ok_or_else(|| error("input", "missing request field"))
        };
        let setup = (|| {
            if !matches!(get("version")?, J::Int(4)) {
                return Err(error("input", "network request version must be 4"));
            }
            let op = match get("op")? {
                J::String(op) if op.len() <= 32 => op.as_str(),
                _ => return Err(error("input", "network operation required")),
            };
            let allowed: &[&str] = match op {
                "net.listen" | "net.connect" => &["version", "op", "port"],
                "https.get" => &["version", "op", "endpoint", "target"],
                "http.get" if fields.iter().any(|(key, _)| key == "discard_trailers") => {
                    &["version", "op", "port", "target", "discard_trailers"]
                }
                "http.post" | "http.put" | "http.patch"
                    if fields.iter().any(|(key, _)| key == "content_type") =>
                {
                    &["version", "op", "port", "target", "body", "content_type"]
                }
                "http.post" | "http.put" | "http.patch" => {
                    &["version", "op", "port", "target", "body"]
                }
                "http.get" | "http.head" | "http.delete" | "http.options" => {
                    &["version", "op", "port", "target"]
                }
                "net.drain_for" => &["version", "op", "milliseconds"],
                "net.yield"
                | "net.drain"
                | "net.drain_remaining"
                | "net.poll_drain"
                | "net.stop_requested" => &["version", "op"],
                "net.port" | "net.accept" | "net.try_accept" | "net.close" | "http.receive"
                | "http.poll_head" | "http.poll_body" | "http.poll_response" => {
                    &["version", "op", "handle"]
                }
                "http.start_client_response" => &["version", "op", "handle", "method"],
                "http.poll_client_response" => &["version", "op", "handle"],
                "net.read" | "net.try_read" => &["version", "op", "handle", "maximum"],
                "net.write" | "net.try_write" => &["version", "op", "handle", "data"],
                "http.respond" | "http.start_response" => {
                    &["version", "op", "handle", "status", "headers", "body"]
                }
                _ => {
                    return Err(error(
                        "unsupported",
                        "unknown version-four network operation",
                    ))
                }
            };
            let constructed = matches!(
                op,
                "http.get"
                    | "http.head"
                    | "http.delete"
                    | "http.options"
                    | "http.post"
                    | "http.put"
                    | "http.patch"
            );
            let has_accept = constructed && fields.iter().any(|(key, _)| key == "accept");
            let has_origin = constructed && fields.iter().any(|(key, _)| key == "origin");
            if fields.len() != allowed.len() + usize::from(has_accept) + usize::from(has_origin) {
                return Err(error("input", "request field count mismatch"));
            }
            for (index, (key, _)) in fields.iter().enumerate() {
                if !(allowed.contains(&key.as_str())
                    || (has_accept && key == "accept")
                    || (has_origin && key == "origin"))
                    || fields[..index].iter().any(|(other, _)| other == key)
                {
                    return Err(error("input", "unknown or duplicate request field"));
                }
            }
            Ok(op)
        })();
        let op = match setup {
            Ok(op) => op,
            Err(e) => return Ok(Err(e)),
        };
        if op == "https.get" {
            let endpoint = match get("endpoint") {
                Ok(J::String(value))
                    if !value.is_empty()
                        && value.len() <= 64
                        && value
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') =>
                {
                    value
                }
                _ => return Ok(Err(error("input", "bounded TLS endpoint alias required"))),
            };
            let target = match get("target") {
                Ok(J::String(value)) => value,
                _ => return Ok(Err(error("input", "HTTPS target String required"))),
            };
            return self.https_get_with_checkpoint(endpoint, target, checkpoint);
        }
        if op == "net.stop_requested" {
            return Ok(Ok(J::Bool(self.stop_requested())));
        }
        if op == "net.drain_for" {
            let milliseconds = match get("milliseconds") {
                Ok(J::Int(n)) if *n >= 0 => *n as u64,
                _ => {
                    return Ok(Err(error(
                        "input",
                        "nonnegative drain milliseconds required",
                    )))
                }
            };
            return Ok(self
                .begin_drain_with_timeout(milliseconds)
                .map(|n| J::Int(n as i64)));
        }
        if op == "net.poll_drain" {
            return Ok(self.poll_drain().map(J::Bool));
        }
        if op == "net.drain_remaining" {
            return Ok(self
                .drain_remaining()
                .map(|n| J::Int(n as i64))
                .ok_or_else(|| error("input", "network scope is not draining")));
        }
        if op == "net.drain" {
            return Ok(Ok(J::Int(self.begin_drain() as i64)));
        }
        if matches!(
            op,
            "net.listen"
                | "net.connect"
                | "http.get"
                | "http.head"
                | "http.delete"
                | "http.options"
                | "http.post"
                | "http.put"
                | "http.patch"
        ) && self.draining
        {
            return Ok(Err(error(
                "draining",
                "network listener admission is draining",
            )));
        }
        if op == "net.yield" {
            if !cfg!(target_os = "linux") {
                return Ok(Err(error(
                    "unsupported",
                    "network scheduler host is currently supported on Linux only",
                )));
            }
            if self.limits.milliseconds == 0 {
                return Ok(Err(error(
                    "timeout",
                    "network scheduler yield disabled by zero deadline",
                )));
            }
            checkpoint()?;
            std::thread::sleep(std::time::Duration::from_millis(1));
            checkpoint()?;
            return Ok(Ok(J::Null));
        }
        if matches!(
            op,
            "http.get"
                | "http.head"
                | "http.delete"
                | "http.options"
                | "http.post"
                | "http.put"
                | "http.patch"
        ) {
            let method = match op {
                "http.head" => "HEAD",
                "http.delete" => "DELETE",
                "http.options" => "OPTIONS",
                "http.post" => "POST",
                "http.put" => "PUT",
                "http.patch" => "PATCH",
                _ => "GET",
            };
            let head_request = method == "HEAD";
            let discard_trailers = match fields.iter().find(|(key, _)| key == "discard_trailers") {
                None => false,
                Some((_, J::Bool(value))) => *value,
                _ => return Ok(Err(error("input", "discard_trailers Bool required"))),
            };
            let port = match get("port") {
                Ok(J::Int(n)) => match u16::try_from(*n) {
                    Ok(port) => port,
                    Err(_) => return Ok(Err(error("input", "invalid client port"))),
                },
                _ => return Ok(Err(error("input", "client port Int required"))),
            };
            let target = match get("target") {
                Ok(J::String(target)) => target,
                _ => return Ok(Err(error("input", "client target String required"))),
            };
            let content_type = match fields.iter().find(|(key, _)| key == "content_type") {
                None => "application/octet-stream",
                Some((_, J::String(value)))
                    if matches!(
                        value.as_str(),
                        "application/octet-stream"
                            | "application/json"
                            | "text/plain; charset=utf-8"
                    ) =>
                {
                    value.as_str()
                }
                _ => {
                    return Ok(Err(error(
                        "input",
                        "supported body-request content_type String required",
                    )))
                }
            };
            let accept = match fields.iter().find(|(key, _)| key == "accept") {
                None => None,
                Some((_, J::String(value)))
                    if matches!(
                        value.as_str(),
                        "application/json" | "application/octet-stream" | "text/plain"
                    ) =>
                {
                    Some(value.as_str())
                }
                _ => return Ok(Err(error("input", "supported Accept String required"))),
            };
            let origin = match fields.iter().find(|(key, _)| key == "origin") {
                None => None,
                Some((_, J::String(value)))
                    if super::http_access_v4::valid_origin(value.as_bytes()) =>
                {
                    Some(value.as_str())
                }
                _ => {
                    return Ok(Err(error(
                        "input",
                        "bounded serialized Origin String required",
                    )))
                }
            };
            let body = if matches!(op, "http.post" | "http.put" | "http.patch") {
                match get("body").and_then(|value| {
                    super::http_exchange_v4::decode(value, self.http.request.body_bytes)
                }) {
                    Ok(bytes) => Some(bytes),
                    Err(e) => return Ok(Err(e)),
                }
            } else {
                None
            };
            let bytes = match super::http_client_v4::client_request(
                port,
                target,
                self.http.request.head_bytes,
                method,
                body.as_deref(),
                content_type,
                super::http_client_v4::ClientRequestHeaders { accept, origin },
            ) {
                Ok(bytes) => bytes,
                Err(e) => return Ok(Err(e)),
            };
            let milliseconds = self.http.milliseconds.min(self.limits.milliseconds);
            if milliseconds == 0 {
                return Ok(Err(error("timeout", "client exchange deadline exhausted")));
            }
            if self.http.io_operations == 0 {
                return Ok(Err(error("limit", "client exchange poll budget exhausted")));
            }
            let deadline =
                std::time::Instant::now() + std::time::Duration::from_millis(milliseconds);
            let handle = match token() {
                Ok(handle) => handle,
                Err(e) => return Ok(Err(e)),
            };
            return Ok(self
                .network
                .connect(port, &mut checkpoint)?
                .and_then(|stream| {
                    if std::time::Instant::now() >= deadline {
                        return Err(error("timeout", "client exchange deadline exceeded"));
                    }
                    let reader = super::HttpClientReader::with_request(
                        stream,
                        self.http.request,
                        deadline,
                        bytes,
                        head_request,
                        discard_trailers,
                    )?;
                    self.owners.insert(
                        handle,
                        Owner::ClientResponse(Box::new(reader), self.http.io_operations),
                    );
                    Ok(J::Int(handle))
                }));
        }
        if matches!(op, "net.listen" | "net.connect") {
            let port = match get("port").and_then(|v| match v {
                J::Int(n) => u16::try_from(*n).map_err(|_| error("input", "invalid port")),
                _ => Err(error("input", "port must be Int")),
            }) {
                Ok(port) => port,
                Err(e) => return Ok(Err(e)),
            };
            let handle = match token() {
                Ok(handle) => handle,
                Err(e) => return Ok(Err(e)),
            };
            if op == "net.connect" {
                return Ok(self.network.connect(port, &mut checkpoint)?.map(|stream| {
                    self.owners.insert(handle, Owner::Outbound(stream));
                    J::Int(handle)
                }));
            }
            return Ok(self.network.listen(port, &mut checkpoint)?.map(|owner| {
                self.owners.insert(handle, Owner::Listener(owner));
                J::Int(handle)
            }));
        }
        let handle = match get("handle") {
            Ok(J::Int(handle)) if *handle > 0 => *handle,
            _ => return Ok(Err(error("input", "positive handle Int required"))),
        };
        if op == "net.close" {
            return Ok(match self.owners.remove(&handle) {
                Some(Owner::Listener(owner)) => {
                    owner.close();
                    Ok(J::Null)
                }
                Some(Owner::Outbound(stream) | Owner::Stream { stream, .. }) => {
                    stream.close().map(|_| J::Null)
                }
                Some(Owner::ClientResponse(owner, _)) => {
                    drop(owner);
                    Ok(J::Null)
                }
                Some(Owner::Http(owner)) => owner.close().map(|_| J::Null),
                Some(Owner::PendingHead(owner)) => owner.close().map(|_| J::Null),
                Some(Owner::PendingBody(owner)) => owner.close().map(|_| J::Null),
                Some(Owner::PendingResponse(owner)) => owner.close().map(|_| J::Null),
                Some(Owner::PendingRefusal(owner)) => owner.close().map(|_| J::Null),
                Some(Owner::PendingVerification(owner)) => owner.close().map(|_| J::Null),
                None => Err(error("input", "stale or foreign network handle")),
            });
        }
        if op == "http.start_client_response" {
            if !matches!(get("method"), Ok(J::String(method)) if method == "GET") {
                return Ok(Err(error(
                    "unsupported",
                    "client response requires declared GET",
                )));
            }
            if !matches!(self.owners.get(&handle), Some(Owner::Outbound(_))) {
                return Ok(Err(error(
                    "input",
                    "client response requires outbound stream",
                )));
            }
            let Some(Owner::Outbound(stream)) = self.owners.remove(&handle) else {
                unreachable!()
            };
            return Ok(super::HttpClientReader::new(
                stream,
                self.http.request,
                self.http.milliseconds.min(self.limits.milliseconds),
            )
            .map(|reader| {
                self.owners.insert(
                    handle,
                    Owner::ClientResponse(Box::new(reader), self.http.io_operations),
                );
                J::Null
            }));
        }
        if op == "http.poll_client_response" {
            if !matches!(self.owners.get(&handle), Some(Owner::ClientResponse(..))) {
                return Ok(Err(error(
                    "input",
                    "client response poll requires pending reader",
                )));
            }
            let Some(Owner::ClientResponse(mut reader, remaining)) = self.owners.remove(&handle)
            else {
                unreachable!()
            };
            if remaining == 0 {
                return Ok(Err(error("limit", "client response poll limit exceeded")));
            }
            return Ok(match reader.poll(&mut checkpoint)? {
                Err(e) => Err(e),
                Ok(false) => {
                    self.owners
                        .insert(handle, Owner::ClientResponse(reader, remaining - 1));
                    Ok(J::Null)
                }
                Ok(true) => {
                    checkpoint()?;
                    client_response_value(&reader)
                }
            });
        }
        if (op == "http.poll_head" || op == "http.poll_body")
            && matches!(self.owners.get(&handle), Some(Owner::PendingRefusal(_)))
        {
            let Some(Owner::PendingRefusal(pending)) = self.owners.remove(&handle) else {
                unreachable!()
            };
            return self.poll_refusal(handle, pending, &mut checkpoint);
        }
        if op == "http.poll_body"
            && matches!(
                self.owners.get(&handle),
                Some(Owner::PendingVerification(_))
            )
        {
            let Some(Owner::PendingVerification(pending)) = self.owners.remove(&handle) else {
                unreachable!()
            };
            return self.poll_verification(handle, pending, &mut checkpoint);
        }
        if op == "http.poll_body"
            || (op == "http.receive"
                && matches!(self.owners.get(&handle), Some(Owner::PendingBody(_))))
        {
            if !matches!(self.owners.get(&handle), Some(Owner::PendingBody(_)))
                && !(op == "http.poll_body"
                    && matches!(self.owners.get(&handle), Some(Owner::PendingHead(head)) if head.ready()))
            {
                return Ok(Err(error(
                    "input",
                    "HTTP body poll requires prepared head or pending body",
                )));
            }
            let mut pending = match self.owners.remove(&handle) {
                Some(Owner::PendingBody(body)) => *body,
                Some(Owner::PendingHead(head)) => match super::http_exchange_v4::prepare_pending(
                    *head,
                    true,
                    self.http_access.as_deref(),
                    self.http_verifier.as_mut(),
                    &mut checkpoint,
                )? {
                    Ok(super::http_exchange_v4::Prepared::Verification(pending)) => {
                        return self.poll_verification(handle, pending, &mut checkpoint)
                    }
                    Ok(super::http_exchange_v4::Prepared::Body(body)) => *body,
                    Ok(super::http_exchange_v4::Prepared::Refusal(pending)) => {
                        return self.poll_refusal(handle, pending, &mut checkpoint)
                    }
                    Err(e) => return Ok(Err(e)),
                },
                _ => unreachable!(),
            };
            if op == "http.poll_body" {
                return Ok(pending.poll(&mut checkpoint)?.map(|ready| {
                    self.owners
                        .insert(handle, Owner::PendingBody(Box::new(pending)));
                    J::Bool(ready)
                }));
            }
            return Ok(
                super::http_exchange_v4::receive_body_pending(pending, checkpoint)?.map(
                    |(owner, request)| {
                        self.owners.insert(handle, Owner::Http(owner));
                        request
                    },
                ),
            );
        }
        if op == "http.receive" || op == "http.poll_head" {
            if !matches!(
                self.owners.get(&handle),
                Some(Owner::Stream { .. }) | Some(Owner::PendingHead(_))
            ) {
                return Ok(Err(error(
                    "input",
                    "HTTP receive requires a raw or pending-head owner",
                )));
            }
            let mut pending = match self.owners.remove(&handle) {
                Some(Owner::PendingHead(pending)) => *pending,
                Some(Owner::Stream { stream, accepted }) => {
                    if !self
                        .http_admission
                        .as_mut()
                        .map_or(true, |limiter| limiter.admit())
                    {
                        if op == "http.poll_head" {
                            let pending = match super::http_exchange_v4::queue_admission(
                                stream,
                                accepted,
                                self.limits,
                                *self.http,
                            ) {
                                Ok(pending) => pending,
                                Err(e) => return Ok(Err(e)),
                            };
                            return self.poll_refusal(handle, Box::new(pending), &mut checkpoint);
                        }
                        return super::http_exchange_v4::reject_admission(
                            stream,
                            accepted,
                            self.limits,
                            *self.http,
                            checkpoint,
                        );
                    }
                    match super::http_exchange_v4::PendingHead::new(
                        stream,
                        accepted,
                        self.limits,
                        *self.http,
                    ) {
                        Ok(pending) => pending,
                        Err(e) => return Ok(Err(e)),
                    }
                }
                _ => unreachable!(),
            };
            if op == "http.poll_head" {
                return Ok(pending.poll(&mut checkpoint)?.map(|ready| {
                    self.owners
                        .insert(handle, Owner::PendingHead(Box::new(pending)));
                    J::Bool(ready)
                }));
            }
            let body = match super::http_exchange_v4::prepare_pending(
                pending,
                false,
                self.http_access.as_deref(),
                self.http_verifier.as_mut(),
                &mut checkpoint,
            )? {
                Ok(super::http_exchange_v4::Prepared::Body(body)) => *body,
                Ok(super::http_exchange_v4::Prepared::Verification(pending)) => {
                    let _ = pending.close();
                    return Ok(Err(error(
                        "authentication_unavailable",
                        "unexpected pending verification",
                    )));
                }
                Ok(super::http_exchange_v4::Prepared::Refusal(pending)) => {
                    return Ok(Err(pending.finish()))
                }
                Err(e) => return Ok(Err(e)),
            };
            return Ok(
                super::http_exchange_v4::receive_body_pending(body, checkpoint)?.map(
                    |(owner, request)| {
                        self.owners.insert(handle, Owner::Http(owner));
                        request
                    },
                ),
            );
        }
        if op == "http.poll_response" {
            if !matches!(self.owners.get(&handle), Some(Owner::PendingResponse(_))) {
                return Ok(Err(error(
                    "input",
                    "HTTP response poll requires pending output",
                )));
            }
            let Some(Owner::PendingResponse(mut pending)) = self.owners.remove(&handle) else {
                unreachable!()
            };
            return Ok(pending.poll(&mut checkpoint)?.and_then(|done| {
                if done {
                    pending.close()?;
                } else {
                    self.owners.insert(handle, Owner::PendingResponse(pending));
                }
                Ok(J::Bool(done))
            }));
        }
        if op == "http.respond" || op == "http.start_response" {
            if !matches!(self.owners.get(&handle), Some(Owner::Http(_))) {
                return Ok(Err(error(
                    "input",
                    "HTTP response requires one parsed request",
                )));
            }
            let setup = (|| {
                let status = match get("status")? {
                    J::Int(n) => {
                        u16::try_from(*n).map_err(|_| error("input", "HTTP status must fit u16"))?
                    }
                    _ => return Err(error("input", "HTTP status must be Int")),
                };
                let items = match get("headers")? {
                    J::Array(items) if items.len() <= self.http.response.headers => items,
                    _ => return Err(error("input", "bounded HTTP header array required")),
                };
                let mut headers = Vec::new();
                for item in items {
                    let pair = match item {
                        J::Array(pair) if pair.len() == 2 => pair,
                        _ => {
                            return Err(error(
                                "input",
                                "HTTP headers must be name/value String pairs",
                            ))
                        }
                    };
                    let (J::String(name), J::String(value)) = (&pair[0], &pair[1]) else {
                        return Err(error("input", "HTTP header Strings required"));
                    };
                    headers.push(super::HttpResponseHeader {
                        name,
                        value: value.as_bytes(),
                    });
                }
                let body =
                    super::http_exchange_v4::decode(get("body")?, self.http.response.body_bytes)?;
                Ok((status, headers, body))
            })();
            let Some(Owner::Http(owner)) = self.owners.remove(&handle) else {
                unreachable!()
            };
            return match setup {
                Ok((status, headers, body)) if op == "http.start_response" => Ok(owner
                    .start_response(status, &headers, &body, checkpoint)?
                    .map(|pending| {
                        self.owners
                            .insert(handle, Owner::PendingResponse(Box::new(pending)));
                        J::Null
                    })),
                Ok((status, headers, body)) => owner.respond(status, &headers, &body, checkpoint),
                Err(e) => Ok(Err(e)),
            };
        }
        let owner = match self.owners.get_mut(&handle) {
            Some(owner) => owner,
            None => return Ok(Err(error("input", "stale or foreign network handle"))),
        };
        match (op, owner) {
            ("net.port", Owner::Listener(owner)) => {
                Ok(owner.port().map(|port| J::Int(port.into())))
            }
            ("net.try_accept", Owner::Listener(owner)) => {
                let accepted = owner.try_accept(&mut checkpoint)?;
                Ok(accepted.and_then(|stream| {
                    let Some(stream) = stream else {
                        return Ok(J::Null);
                    };
                    let handle = token()?;
                    self.owners.insert(
                        handle,
                        Owner::Stream {
                            stream,
                            accepted: std::time::Instant::now(),
                        },
                    );
                    Ok(J::Int(handle))
                }))
            }
            ("net.accept", Owner::Listener(owner)) => {
                let handle = match token() {
                    Ok(handle) => handle,
                    Err(e) => return Ok(Err(e)),
                };
                let accepted = owner.accept(&mut checkpoint)?;
                Ok(accepted.map(|owner| {
                    self.owners.insert(
                        handle,
                        Owner::Stream {
                            stream: owner,
                            accepted: std::time::Instant::now(),
                        },
                    );
                    J::Int(handle)
                }))
            }
            (
                "net.read" | "net.try_read",
                Owner::Outbound(owner) | Owner::Stream { stream: owner, .. },
            ) => {
                let maximum = match get("maximum") {
                    Ok(J::Int(n)) => usize::try_from(*n).ok(),
                    _ => None,
                };
                let Some(maximum) = maximum else {
                    return Ok(Err(error("input", "nonnegative read maximum required")));
                };
                if op == "net.try_read" {
                    return Ok(owner.try_read(maximum, checkpoint)?.and_then(|value| {
                        let ready = value.is_some();
                        let data = match value {
                            Some(NetworkRead::Data(bytes)) => encode(&bytes)?,
                            Some(NetworkRead::Eof) | None => J::Null,
                        };
                        Ok(J::Object(vec![
                            ("ready".into(), J::Bool(ready)),
                            ("data".into(), data),
                        ]))
                    }));
                }
                Ok(owner
                    .read(maximum, checkpoint)?
                    .and_then(|value| match value {
                        NetworkRead::Eof => Ok(J::Null),
                        NetworkRead::Data(bytes) => encode(&bytes),
                    }))
            }
            (
                "net.write" | "net.try_write",
                Owner::Outbound(owner) | Owner::Stream { stream: owner, .. },
            ) => {
                let bytes = match get("data").and_then(|value| decode(value, self.limits.bytes)) {
                    Ok(bytes) => bytes,
                    Err(e) => return Ok(Err(e)),
                };
                if op == "net.try_write" {
                    return Ok(owner.try_write(&bytes, checkpoint)?.map(|count| {
                        J::Object(vec![
                            ("ready".into(), J::Bool(count.is_some())),
                            (
                                "written".into(),
                                count.map_or(J::Null, |n| J::Int(n as i64)),
                            ),
                        ])
                    }));
                }
                Ok(owner.write(&bytes, checkpoint)?.map(|n| J::Int(n as i64)))
            }
            _ => Ok(Err(error(
                "input",
                "network handle kind does not match operation",
            ))),
        }
    }
    fn poll_verification<E>(
        &mut self,
        handle: i64,
        mut pending: Box<super::http_exchange_v4::PendingVerification>,
        checkpoint: &mut impl FnMut() -> Result<(), E>,
    ) -> Result<Result<J, HostError>, E> {
        match pending.poll(checkpoint)? {
            Err(e) => Ok(Err(e)),
            Ok(None) => {
                self.owners
                    .insert(handle, Owner::PendingVerification(pending));
                Ok(Ok(J::Bool(false)))
            }
            Ok(Some(super::http_exchange_v4::Prepared::Body(body))) => {
                self.owners.insert(handle, Owner::PendingBody(body));
                Ok(Ok(J::Bool(false)))
            }
            Ok(Some(super::http_exchange_v4::Prepared::Refusal(refusal))) => {
                self.poll_refusal(handle, refusal, checkpoint)
            }
            Ok(Some(super::http_exchange_v4::Prepared::Verification(_))) => unreachable!(),
        }
    }
    fn poll_refusal<E>(
        &mut self,
        handle: i64,
        mut pending: Box<super::http_exchange_v4::PendingRefusal>,
        checkpoint: &mut impl FnMut() -> Result<(), E>,
    ) -> Result<Result<J, HostError>, E> {
        match pending.poll(checkpoint)? {
            Ok(false) => {
                self.owners.insert(handle, Owner::PendingRefusal(pending));
                Ok(Ok(J::Bool(false)))
            }
            _ => Ok(Err(pending.finish())),
        }
    }
    /// Close every owner, even after an error. First shutdown failure is explicit.
    pub fn close_all(&mut self) -> Result<(), HostError> {
        let mut first = None;
        for (_, owner) in std::mem::take(&mut self.owners) {
            let closed = match owner {
                Owner::Outbound(stream) | Owner::Stream { stream, .. } => stream.close(),
                Owner::Http(owner) => owner.close(),
                Owner::PendingHead(owner) => owner.close(),
                Owner::PendingBody(owner) => owner.close(),
                Owner::PendingResponse(owner) => owner.close(),
                Owner::PendingRefusal(owner) => owner.close(),
                Owner::PendingVerification(owner) => owner.close(),
                Owner::ClientResponse(owner, _) => {
                    drop(owner);
                    Ok(())
                }
                Owner::Listener(_) => Ok(()),
            };
            if let Err(mut e) = closed {
                e.code = "cleanup";
                if first.is_none() {
                    first = Some(e);
                }
            }
        }
        if let Some(error) = first {
            Err(error)
        } else {
            Ok(())
        }
    }
}
fn fuel() -> RuntimeValueFuel {
    RuntimeValueFuel::new(MaterializationLimits {
        max_value_nodes: Some(131076),
        max_text_bytes: Some(262144),
    })
}
fn encode(bytes: &[u8]) -> Result<J, HostError> {
    let mut fuel = fuel();
    let mut work = RuntimeDataWork::new(4_000_000);
    let bytes =
        RuntimeBytesV2::from_slice(bytes, RuntimeBytesLimits::DEFAULT, &mut fuel, &mut work)
            .map_err(|_| error("limit", "network binary output refused"))?;
    bytes
        .to_base64(RuntimeBytesLimits::DEFAULT, &mut fuel, &mut work)
        .map(J::String)
        .map_err(|_| error("limit", "network Base64 output refused"))
}
fn decode(value: &J, maximum: usize) -> Result<Vec<u8>, HostError> {
    let text = match value {
        J::String(text) => text,
        _ => return Err(error("input", "Base64 String required")),
    };
    if text.len() > maximum.saturating_add(2) / 3 * 4 {
        return Err(error("limit", "network Base64 input limit exceeded"));
    }
    let mut fuel = fuel();
    let mut work = RuntimeDataWork::new(4_000_000);
    let limits = RuntimeBytesLimits {
        max_bytes: maximum,
        ..RuntimeBytesLimits::DEFAULT
    };
    RuntimeBytesV2::from_base64(text, limits, &mut fuel, &mut work)
        .map(|v| v.as_slice().to_vec())
        .map_err(|_| error("input", "strict bounded Base64 required"))
}

// Header values and bodies use Base64 so arbitrary HTTP octets survive JSON.
fn client_response_value(reader: &super::HttpClientReader) -> Result<J, HostError> {
    let response = reader
        .response()
        .map_err(|e| error(e.code, e.message))?
        .ok_or_else(|| error("input", "client response incomplete"))?;
    encode_client_response(response)
}
fn encode_client_response(response: super::HttpClientResponse<'_>) -> Result<J, HostError> {
    let mut headers = Vec::new();
    for (name, value) in &response.head().headers {
        headers.push(J::Array(vec![
            J::String((*name).into()),
            J::String(super::http_exchange_v4::encode(value)?),
        ]));
    }
    Ok(J::Object(vec![
        ("status".into(), J::Int(response.head().status.into())),
        ("headers".into(), J::Array(headers)),
        (
            "body".into(),
            J::String(super::http_exchange_v4::encode(response.body())?),
        ),
    ]))
}

fn tls_error(value: super::TlsHandshakeError) -> HostError {
    use super::TlsHandshakeError as E;
    let code = match value {
        E::Configuration(_) | E::Policy => "policy",
        E::Timeout => "timeout",
        E::Cancelled => "cancelled",
        E::Limit => "limit",
        E::Io => "io",
        E::Tls => "tls",
    };
    error(code, "TLS exchange failed")
}

fn host_tls_checkpoint(checkpoint: &mut dyn FnMut() -> bool) -> Result<(), HostError> {
    if checkpoint() {
        Ok(())
    } else {
        Err(error("cancelled", "caller checkpoint interrupted TLS"))
    }
}
