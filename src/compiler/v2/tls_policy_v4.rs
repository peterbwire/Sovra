//! Explicit endpoint snapshots, separate from plaintext port authority.
use super::{configure_tls_client, HostError, JsonValue as J};
use std::{fs::OpenOptions, io::Read, net::Ipv4Addr, path::Path};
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
    address: Ipv4Addr,
    remote_connect_ms: Option<u16>,
}
impl TlsClientGrant {
    /// Exact source-selectable endpoint alias.
    pub fn alias(&self) -> &str {
        &self.alias
    }
    /// Fixed destination port.
    pub fn port(&self) -> u16 {
        self.port
    }
    /// Captured destination address; local grants always use 127.0.0.1.
    pub fn address(&self) -> Ipv4Addr {
        self.address
    }
    /// Remote-list connect cap. Some marks a staged remote grant, not execution support.
    pub fn remote_connect_ms(&self) -> Option<u16> {
        self.remote_connect_ms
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
    address: Ipv4Addr,
    remote_connect_ms: Option<u16>,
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
pub(super) fn load_tls_clients(
    local: Option<&J>,
    remote: Option<&J>,
) -> Result<Vec<TlsClientGrant>, HostError> {
    fn entries(value: Option<&J>) -> Result<&[J], HostError> {
        match value {
            None => Ok(&[]),
            Some(J::Array(entries)) if entries.len() <= 16 => Ok(entries),
            _ => Err(error(
                "TLS client lists must be arrays of at most 16 endpoints",
            )),
        }
    }
    let local = entries(local)?;
    let remote = entries(remote)?;
    if local.len() + remote.len() > 16 {
        return Err(error("combined TLS endpoint limit exceeded"));
    }
    let mut validated: Vec<Entry<'_>> = Vec::new();
    for (value, is_remote) in local
        .iter()
        .map(|value| (value, false))
        .chain(remote.iter().map(|value| (value, true)))
    {
        let fields = match value {
            J::Object(fields) if fields.len() == if is_remote { 6 } else { 4 } => fields,
            _ => return Err(error("TLS endpoint has incorrect field count")),
        };
        if fields.iter().any(|(key, _)| {
            !matches!(
                key.as_str(),
                "alias" | "port" | "server_name" | "trust_file"
            ) && !(is_remote && matches!(key.as_str(), "address" | "connect_ms"))
        }) {
            return Err(error("unknown TLS endpoint field"));
        }
        let (address, remote_connect_ms) = if is_remote {
            let text = string(fields, "address")?;
            let address: Ipv4Addr = text
                .parse()
                .map_err(|_| error("invalid remote TLS IPv4 address"))?;
            let octets = address.octets();
            if address.to_string() != text
                || octets[0] == 0
                || octets[0] >= 224
                || (octets[0] == 169 && octets[1] == 254)
            {
                return Err(error("remote TLS IPv4 address is not permitted"));
            }
            let cap = match fields
                .iter()
                .find(|(key, _)| key == "connect_ms")
                .map(|(_, value)| value)
            {
                Some(J::Int(n)) if (1..=250).contains(n) => *n as u16,
                _ => return Err(error("remote TLS connect_ms must be in 1..250")),
            };
            (address, Some(cap))
        } else {
            (Ipv4Addr::LOCALHOST, None)
        };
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
            entry.alias == alias
                || (entry.address == address
                    && entry.port == port
                    && entry.name.eq_ignore_ascii_case(name))
        }) {
            return Err(error("duplicate TLS endpoint alias or identity"));
        }
        validated.push(Entry {
            alias,
            port,
            name,
            path,
            address,
            remote_connect_ms,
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
            address: entry.address,
            remote_connect_ms: entry.remote_connect_ms,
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
