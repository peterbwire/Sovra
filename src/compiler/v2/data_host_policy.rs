//! Explicit bounded external policy dispatch; no grants are loaded from program images.
use super::{
    parse_json, CompiledGenericPackage, GenericVmOutcome, GenericVmPolicy, HostError, HostV3,
    JsonLimits, JsonValue as J, NetworkHostV4, NetworkLimits,
};
use crate::compiler::diagnostics::Diagnostics;
use std::{fs::OpenOptions, io::Read, path::Path};
fn error(message: &'static str) -> HostError {
    HostError {
        code: "policy",
        message: message.into(),
    }
}
/// Explicit execution authority selected by an external trusted policy version.
#[derive(Debug)]
pub enum DataHostPolicy {
    /// Existing version-three filesystem/process/time authority.
    V3(HostV3),
    /// Version-four execution-scoped loopback authority, separate from v3 services.
    Network(NetworkHostV4),
}
impl DataHostPolicy {
    /// Load one regular policy file, refusing oversized input before parsing.
    /// Linux opens are nonblocking/no-follow; Windows opens reject reparse files.
    pub fn load_policy(path: &Path) -> Result<Self, HostError> {
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(
                0x800
                    | if cfg!(target_arch = "aarch64") {
                        0x8000
                    } else {
                        0x20000
                    },
            );
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.custom_flags(0x00200000);
        }
        let file = options
            .open(path)
            .map_err(|_| error("cannot open host policy"))?;
        let metadata = file
            .metadata()
            .map_err(|_| error("cannot inspect host policy"))?;
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err(error("policy reparse points refuse"));
            }
        }
        if !metadata.is_file() || metadata.len() > 65536 {
            return Err(error(
                "host policy must be a regular file of at most 64 KiB",
            ));
        }
        let mut bytes = Vec::new();
        file.take(65537)
            .read_to_end(&mut bytes)
            .map_err(|_| error("cannot read host policy"))?;
        Self::from_policy(&bytes)
    }
    /// Validate a complete policy document; versions never select a fallback.
    pub fn from_policy(bytes: &[u8]) -> Result<Self, HostError> {
        if bytes.len() > 65536 {
            return Err(error("host policy exceeds 64 KiB"));
        }
        let value = parse_json(
            bytes,
            JsonLimits {
                bytes: 65536,
                values: 4096,
                ..JsonLimits::DEFAULT
            },
        )
        .map_err(|_| error("invalid host policy JSON"))?;
        let fields = match &value {
            J::Object(fields) => fields,
            _ => return Err(error("host policy must be an object")),
        };
        let version = fields.iter().find(|(k, _)| k == "version").map(|(_, v)| v);
        match version {
            Some(J::Int(3)) => HostV3::from_policy(bytes).map(Self::V3),
            Some(J::Int(4)) => network_policy(fields).map(Self::Network),
            _ => Err(error("host policy version must be 3 or 4")),
        }
    }
    /// Execute the explicit one-shot Linux CLI/native signal launch mode.
    /// SIGINT/SIGTERM only request cooperative stop. The caller MUST terminate
    /// the process after return: unregister does not restore prior default handlers.
    /// Never use this entry point for embedding or repeated executions in a process.
    pub fn execute_with_process_signals(
        self,
        program: &CompiledGenericPackage,
        policy: GenericVmPolicy,
    ) -> Result<GenericVmOutcome, Diagnostics> {
        program.validate_command_entry()?;
        #[cfg(target_os = "linux")]
        {
            let host = match self {
                Self::Network(host) => host,
                Self::V3(_) => {
                    return Err(signal_error(
                        "signal launch requires a version-four network policy",
                    ))
                }
            };
            let _registration = host
                .install_process_signals()
                .map_err(|e| signal_error(&e.message))?;
            super::execute_generic_data_package_with_network_host(program, policy, host)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (self, policy);
            Err(signal_error("signal launch is supported only on Linux"))
        }
    }
    /// Execute using exactly this external authority; network resources close on exit.
    pub fn execute(
        self,
        program: &CompiledGenericPackage,
        policy: GenericVmPolicy,
    ) -> Result<GenericVmOutcome, Diagnostics> {
        match self {
            Self::V3(host) => super::execute_generic_data_package_with_host(program, policy, &host),
            Self::Network(host) => {
                super::execute_generic_data_package_with_network_host(program, policy, host)
            }
        }
    }
}
fn signal_error(message: &str) -> Diagnostics {
    use crate::compiler::diagnostics::{Diagnostic, Severity, Span};
    Diagnostics {
        items: vec![Diagnostic {
            severity: Severity::Error,
            code: "E3125",
            message: message.into(),
            span: Span {
                start: 0,
                end: 0,
                line: 0,
                column: 0,
            },
            source_file: None,
        }],
    }
}
fn number(value: &J) -> Result<u64, HostError> {
    match value {
        J::Int(n) => {
            u64::try_from(*n).map_err(|_| error("network policy limits must be nonnegative"))
        }
        _ => Err(error("network policy limits must be Int")),
    }
}
fn network_policy(fields: &[(String, J)]) -> Result<NetworkHostV4, HostError> {
    let mut limits = NetworkLimits::DEFAULT;
    let mut listen_ports = Vec::new();
    let mut connect_ports = Vec::new();
    let mut tls_clients = None;
    let mut remote_tls_clients = None;
    let mut http = super::HttpExchangeLimits::DEFAULT;
    let mut access = None;
    let mut authentication = None;
    let mut admission = None;
    for (key, value) in fields {
        match key.as_str() {
            "version" => {}
            "listen_ports" | "connect_ports" => {
                let ports = if key == "listen_ports" {
                    &mut listen_ports
                } else {
                    &mut connect_ports
                };
                let entries = match value {
                    J::Array(entries) if entries.len() <= 16 => entries,
                    _ => {
                        return Err(error(
                            "network port grants must be an array of at most 16 ports",
                        ))
                    }
                };
                for entry in entries {
                    let port = u16::try_from(number(entry)?)
                        .map_err(|_| error("network port must be in 0..65535"))?;
                    if ports.contains(&port) {
                        return Err(error("duplicate network port grant"));
                    }
                    ports.push(port);
                }
            }
            "tls_clients" => tls_clients = Some(value),
            "remote_tls_clients" => remote_tls_clients = Some(value),
            "http_admission" => admission = Some(http_admission(value)?),
            "http_authentication" => authentication = Some(http_command(value)?),
            "http_access" => {
                access = Some(http_access(value)?);
            }
            "http" => {
                let entries = match value {
                    J::Object(entries) if entries.len() <= 8 => entries,
                    _ => return Err(error("HTTP limits must be a bounded object")),
                };
                for (key, value) in entries {
                    let n = number(value)?;
                    if key == "milliseconds" {
                        http.milliseconds = n;
                        continue;
                    }
                    let n = usize::try_from(n).map_err(|_| error("HTTP limit overflow"))?;
                    match key.as_str() {
                        "io_operations" => http.io_operations = n,
                        "head_bytes" => {
                            http.request.head_bytes = n;
                            http.response.head_bytes = n;
                        }
                        "line_bytes" => {
                            http.request.line_bytes = n;
                            http.response.line_bytes = n;
                        }
                        "headers" => {
                            http.request.headers = n;
                            http.response.headers = n;
                        }
                        "body_bytes" => {
                            http.request.body_bytes = n;
                            http.response.body_bytes = n;
                        }
                        "response_bytes" => http.response.output_bytes = n,
                        "work" => {
                            http.request.work = n;
                            http.response.work = n;
                        }
                        _ => return Err(error("unknown HTTP limit")),
                    }
                }
            }
            "limits" => {
                let entries = match value {
                    J::Object(entries) if entries.len() <= 4 => entries,
                    _ => return Err(error("network limits must be a bounded object")),
                };
                for (key, value) in entries {
                    let n = number(value)?;
                    match key.as_str() {
                        "listeners" => {
                            limits.listeners =
                                usize::try_from(n).map_err(|_| error("listener limit overflow"))?
                        }
                        "streams" => {
                            limits.streams =
                                usize::try_from(n).map_err(|_| error("stream limit overflow"))?
                        }
                        "bytes" => {
                            limits.bytes =
                                usize::try_from(n).map_err(|_| error("byte limit overflow"))?
                        }
                        "milliseconds" => limits.milliseconds = n,
                        _ => return Err(error("unknown network limit")),
                    }
                }
            }
            _ => return Err(error("unknown version-four policy field")),
        }
    }
    let mut host = NetworkHostV4::new(limits)?;
    host.set_http_limits(http)?;
    if let Some(admission) = admission {
        host.set_http_admission(admission)?;
    }
    if let Some(access) = access {
        host.set_http_access(access)?;
    }
    if let Some(verifier) = authentication {
        host.set_http_bearer_verifier(Box::new(verifier))?;
    }
    for port in connect_ports {
        host.grant_connect_port(port)?;
    }
    for port in listen_ports {
        host.grant_port(port)?;
    }
    host.set_tls_clients(super::tls_policy_v4::load_tls_clients(
        tls_clients,
        remote_tls_clients,
    )?);
    Ok(host)
}

fn http_access(value: &J) -> Result<super::HttpAccessPolicy, HostError> {
    let J::Object(fields) = value else {
        return Err(error("http_access must be an object"));
    };
    if !(3..=5).contains(&fields.len()) {
        return Err(error(
            "http_access requires hosts, origins and allow_missing_origin",
        ));
    }
    let mut hosts = None;
    let mut origins = None;
    let mut missing = None;
    let mut methods = None;
    let mut targets = None;
    for (key, value) in fields {
        match key.as_str() {
            "methods" => methods = Some(access_strings(value)?),
            "targets" => targets = Some(access_strings(value)?),
            "hosts" => hosts = Some(access_strings(value)?),
            "origins" => origins = Some(access_strings(value)?),
            "allow_missing_origin" => {
                let J::Bool(value) = value else {
                    return Err(error("allow_missing_origin must be Bool"));
                };
                missing = Some(*value);
            }
            _ => return Err(error("unknown HTTP access field")),
        }
    }
    let policy = super::HttpAccessPolicy::new(
        &hosts.ok_or_else(|| error("HTTP hosts missing"))?,
        &origins.ok_or_else(|| error("HTTP origins missing"))?,
        missing.ok_or_else(|| error("HTTP origin absence rule missing"))?,
    )?;
    match (methods, targets) {
        (None, None) => Ok(policy),
        (Some(methods), Some(targets)) => policy.with_requests(&methods, &targets),
        _ => Err(error(
            "HTTP methods and targets must be configured together",
        )),
    }
}
fn access_strings(value: &J) -> Result<Vec<&str>, HostError> {
    let J::Array(values) = value else {
        return Err(error("HTTP access grants must be String arrays"));
    };
    if values.len() > 16 {
        return Err(error("HTTP access list exceeds 16 entries"));
    }
    values
        .iter()
        .map(|value| match value {
            J::String(value) => Ok(value.as_str()),
            _ => Err(error("HTTP access grants must be Strings")),
        })
        .collect()
}

fn http_command(value: &J) -> Result<super::HttpCommandVerifier, HostError> {
    let J::Object(fields) = value else {
        return Err(error("HTTP authentication must be an object"));
    };
    if !(4..=5).contains(&fields.len()) {
        return Err(error(
            "HTTP authentication requires executable, cwd, arguments, milliseconds and optional max_jobs",
        ));
    }
    let mut executable = None;
    let mut cwd = None;
    let mut args = None;
    let mut milliseconds = None;
    let mut max_jobs = 2;
    for (key, value) in fields {
        match (key.as_str(), value) {
            ("executable", J::String(path)) => executable = Some(path),
            ("cwd", J::String(path)) => cwd = Some(path),
            ("arguments", J::Array(values)) if values.len() <= 16 => {
                args = Some(
                    values
                        .iter()
                        .map(|value| match value {
                            J::String(s) => Ok(s.clone()),
                            _ => Err(error("HTTP verifier arguments must be Strings")),
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                );
            }
            ("milliseconds", _) => milliseconds = Some(number(value)?),
            ("max_jobs", _) => {
                max_jobs = usize::try_from(number(value)?)
                    .map_err(|_| error("HTTP verifier job limit invalid"))?
            }
            _ => return Err(error("unknown or mistyped HTTP authentication field")),
        }
    }
    let executable =
        Path::new(executable.ok_or_else(|| error("HTTP verifier executable missing"))?);
    let cwd = Path::new(cwd.ok_or_else(|| error("HTTP verifier cwd missing"))?);
    if !executable.is_absolute() || !cwd.is_absolute() {
        return Err(error("HTTP verifier paths must be absolute"));
    }
    super::HttpCommandVerifier::with_job_limit(
        executable,
        cwd,
        &args.ok_or_else(|| error("HTTP verifier arguments missing"))?,
        milliseconds.ok_or_else(|| error("HTTP verifier duration missing"))?,
        max_jobs,
    )
}

fn http_admission(value: &J) -> Result<super::HttpAdmissionPolicy, HostError> {
    let J::Object(fields) = value else {
        return Err(error("http_admission must be an object"));
    };
    if fields.len() != 2 {
        return Err(error("http_admission requires requests and milliseconds"));
    }
    let mut requests = None;
    let mut milliseconds = None;
    for (key, value) in fields {
        match key.as_str() {
            "requests" => {
                requests = Some(
                    usize::try_from(number(value)?)
                        .map_err(|_| error("HTTP admission count overflow"))?,
                )
            }
            "milliseconds" => milliseconds = Some(number(value)?),
            _ => return Err(error("unknown HTTP admission field")),
        }
    }
    let policy = super::HttpAdmissionPolicy {
        requests: requests.ok_or_else(|| error("HTTP admission requests missing"))?,
        milliseconds: milliseconds.ok_or_else(|| error("HTTP admission window missing"))?,
    };
    policy.validate()?;
    Ok(policy)
}
