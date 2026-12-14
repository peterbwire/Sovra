//! Explicit endpoint snapshots, separate from plaintext port authority.
use super::{configure_tls_client, HostError, JsonValue as J};
use std::{fs::OpenOptions, io::Read, path::Path};
fn error(message: &'static str) -> HostError {
    HostError {
        code: "policy",
        message: message.into(),
    }
}
/// Immutable trusted endpoint metadata and captured DER trust, not a socket grant API.
#[derive(Debug)]
pub struct TlsClientGrant {
    alias: String,
    port: u16,
    server_name: String,
    trust: Vec<u8>,
}
impl TlsClientGrant {
    /// Exact source-selectable endpoint alias for future HTTPS integration.
    pub fn alias(&self) -> &str {
        &self.alias
    }
    /// Fixed IPv4 loopback destination port.
    pub fn port(&self) -> u16 {
        self.port
    }
    /// Fixed certificate/SNI identity.
    pub fn server_name(&self) -> &str {
        &self.server_name
    }
    /// Validated DER bytes captured at policy load; never reread from the path.
    pub fn trust_anchor(&self) -> &[u8] {
        &self.trust
    }
}
struct Entry<'a> {
    alias: &'a str,
    port: u16,
    name: &'a str,
    path: &'a str,
}
fn string<'a>(fields: &'a [(String, J)], name: &str) -> Result<&'a str, HostError> {
    match fields
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
    {
        Some(J::String(value)) => Ok(value),
        _ => Err(error(
            "TLS endpoint requires string identity and trust fields",
        )),
    }
}
pub(super) fn load_tls_clients(value: &J) -> Result<Vec<TlsClientGrant>, HostError> {
    let entries = match value {
        J::Array(entries) if entries.len() <= 16 => entries,
        _ => {
            return Err(error(
                "tls_clients must be an array of at most 16 endpoints",
            ))
        }
    };
    let mut validated: Vec<Entry<'_>> = Vec::new();
    for value in entries {
        let fields = match value {
            J::Object(fields) if fields.len() == 4 => fields,
            _ => return Err(error("TLS endpoint requires exactly four fields")),
        };
        if fields.iter().any(|(key, _)| {
            !matches!(
                key.as_str(),
                "alias" | "port" | "server_name" | "trust_file"
            )
        }) {
            return Err(error("unknown TLS endpoint field"));
        }
        let alias = string(fields, "alias")?;
        if alias.is_empty()
            || alias.len() > 64
            || !alias
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err(error("invalid TLS endpoint alias"));
        }
        let port = match fields
            .iter()
            .find(|(key, _)| key == "port")
            .map(|(_, value)| value)
        {
            Some(J::Int(n)) if (1..=65535).contains(n) => *n as u16,
            _ => return Err(error("TLS endpoint port must be in 1..65535")),
        };
        let name = string(fields, "server_name")?;
        super::tls_client_v4::server_name(name)
            .map_err(|_| error("invalid TLS certificate name"))?;
        let path = string(fields, "trust_file")?;
        if path.is_empty()
            || path.len() > 4096
            || path.contains('\0')
            || !Path::new(path).is_absolute()
        {
            return Err(error("TLS trust file must be a bounded absolute path"));
        }
        if validated.iter().any(|entry| {
            entry.alias == alias || (entry.port == port && entry.name.eq_ignore_ascii_case(name))
        }) {
            return Err(error("duplicate TLS endpoint alias or identity"));
        }
        validated.push(Entry {
            alias,
            port,
            name,
            path,
        });
    }
    let mut grants = Vec::new();
    for entry in validated {
        let trust = read_anchor(Path::new(entry.path))?;
        configure_tls_client(entry.name, &[&trust])
            .map_err(|_| error("invalid TLS trust anchor"))?;
        grants.push(TlsClientGrant {
            alias: entry.alias.into(),
            port: entry.port,
            server_name: entry.name.into(),
            trust,
        });
    }
    Ok(grants)
}
fn read_anchor(path: &Path) -> Result<Vec<u8>, HostError> {
    if !cfg!(any(target_os = "linux", target_os = "windows")) {
        return Err(error(
            "guarded TLS trust loading is unsupported on this platform",
        ));
    }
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
        .map_err(|_| error("cannot open TLS trust file"))?;
    let metadata = file
        .metadata()
        .map_err(|_| error("cannot inspect TLS trust file"))?;
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(error("TLS trust reparse points refuse"));
        }
    }
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > 65536 {
        return Err(error(
            "TLS trust must be a nonempty regular file of at most 64 KiB",
        ));
    }
    let mut bytes = Vec::new();
    file.take(65537)
        .read_to_end(&mut bytes)
        .map_err(|_| error("cannot read TLS trust file"))?;
    if bytes.is_empty() || bytes.len() > 65536 {
        return Err(error("TLS trust size changed outside bounds"));
    }
    Ok(bytes)
}
