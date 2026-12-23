//! Explicit TLS policy snapshots and separation from plaintext authority.
#![cfg(target_os = "linux")]
use sovra::compiler::v2::{parse_json, DataHostPolicy, JsonLimits, NetworkHostV4};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "svr-tls-policy-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::write(
            root.join("root.der"),
            include_bytes!("fixtures/tls-client/root.der"),
        )
        .unwrap();
        Self(root)
    }
    fn entry(&self) -> String {
        format!(
            r#"{{"alias":"api","port":4321,"server_name":"fixture.test","trust_file":"{}"}}"#,
            self.0.join("root.der").display()
        )
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn host(json: &str) -> NetworkHostV4 {
    match DataHostPolicy::from_policy(json.as_bytes()).unwrap() {
        DataHostPolicy::Network(host) => host,
        _ => panic!("wrong host"),
    }
}
fn policy(entry: &str) -> String {
    format!(r#"{{"version":4,"tls_clients":[{entry}]}}"#)
}
#[test]
fn captures_trust_and_does_not_inherit_or_grant_plaintext_authority() {
    for json in [
        r#"{"version":4}"#,
        r#"{"version":4,"tls_clients":[]}"#,
        r#"{"version":4,"listen_ports":[0],"connect_ports":[4321]}"#,
    ] {
        assert!(host(json).tls_client("api").is_none());
    }
    let fixture = Fixture::new();
    let mut loaded = host(&policy(&fixture.entry()));
    let grant = loaded.tls_client("api").unwrap();
    assert_eq!(grant.port(), 4321);
    assert_eq!(grant.server_name(), "fixture.test");
    assert_eq!(
        grant.trust_anchor(),
        include_bytes!("fixtures/tls-client/root.der")
    );
    std::fs::remove_file(fixture.0.join("root.der")).unwrap();
    assert_eq!(
        loaded.tls_client("api").unwrap().trust_anchor(),
        include_bytes!("fixtures/tls-client/root.der")
    );
    assert!(loaded.tls_client("API").is_none());
    assert_eq!(loaded.usage(), (0, 0));
    let request = parse_json(
        br#"{"version":4,"op":"net.listen","port":4321}"#,
        JsonLimits::DEFAULT,
    )
    .unwrap();
    assert_eq!(
        loaded
            .call(&request, || Ok::<(), ()>(()))
            .unwrap()
            .unwrap_err()
            .code,
        "authority"
    );
    let request = parse_json(
        br#"{"version":4,"op":"net.connect","port":4321}"#,
        JsonLimits::DEFAULT,
    )
    .unwrap();
    assert_eq!(
        loaded
            .call(&request, || Ok::<(), ()>(()))
            .unwrap()
            .unwrap_err()
            .code,
        "authority"
    );
    let request = parse_json(
        br#"{"version":4,"op":"https.unsupported","endpoint":"api","target":"/"}"#,
        JsonLimits::DEFAULT,
    )
    .unwrap();
    assert!(loaded.call(&request, || Ok::<(), ()>(())).unwrap().is_err());
}
#[test]
fn malformed_schema_and_duplicate_identities_refuse() {
    let f = Fixture::new();
    let entry = f.entry();
    for changed in [
        entry.replace("\"api\"", "\"\""),
        entry.replace("\"api\"", "\"bad alias\""),
        entry.replace("\"api\"", &format!("\"{}\"", "a".repeat(65))),
        entry.replace("4321", "0"),
        entry.replace("4321", "65536"),
        entry.replace("4321", "\"4321\""),
        entry.replace("fixture.test", "*.test"),
        entry.replace("fixture.test", "127.0.0.1"),
        entry.replace("trust_file", "unknown"),
        entry.replace(&f.0.join("root.der").display().to_string(), "relative.der"),
        entry.replace("\"alias\":\"api\",", ""),
        entry.replace(
            "\"alias\":\"api\",",
            "\"alias\":\"api\",\"alias\":\"other\",",
        ),
        format!("{entry},{entry}"),
        format!(
            "{entry},{}",
            entry
                .replace("api", "other")
                .replace("fixture.test", "FIXTURE.TEST")
        ),
    ] {
        assert!(
            DataHostPolicy::from_policy(policy(&changed).as_bytes()).is_err(),
            "{changed}"
        );
    }
    let entries: Vec<_> = (0..17)
        .map(|n| {
            entry
                .replace("api", &format!("api{n}"))
                .replace("4321", &(4321 + n).to_string())
        })
        .collect();
    assert!(DataHostPolicy::from_policy(policy(&entries.join(",")).as_bytes()).is_err());
    assert!(DataHostPolicy::from_policy(br#"{"version":4,"tls_clients":null}"#).is_err());
}
#[test]
fn trust_loader_refuses_missing_empty_oversized_malformed_links_and_special_files() {
    let f = Fixture::new();
    let policy = policy(&f.entry());
    let path = f.0.join("root.der");
    for bytes in [vec![], vec![0; 65537], b"not a DER certificate".to_vec()] {
        std::fs::write(&path, bytes).unwrap();
        assert!(DataHostPolicy::from_policy(policy.as_bytes()).is_err());
    }
    std::fs::remove_file(&path).unwrap();
    assert!(DataHostPolicy::from_policy(policy.as_bytes()).is_err());
    std::fs::write(
        f.0.join("target.der"),
        include_bytes!("fixtures/tls-client/root.der"),
    )
    .unwrap();
    std::os::unix::fs::symlink("target.der", &path).unwrap();
    assert!(DataHostPolicy::from_policy(policy.as_bytes()).is_err());
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(DataHostPolicy::from_policy(policy.as_bytes()).is_err());
    std::fs::remove_dir(&path).unwrap();
    assert!(std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap()
        .success());
    assert!(DataHostPolicy::from_policy(policy.as_bytes()).is_err());
}
#[test]
fn validates_all_entries_before_reading_any_trust_file() {
    let f = Fixture::new();
    std::fs::remove_file(f.0.join("root.der")).unwrap();
    let invalid = f.entry().replace("4321", "0").replace("api", "other");
    let error =
        DataHostPolicy::from_policy(policy(&format!("{},{}", f.entry(), invalid)).as_bytes())
            .unwrap_err();
    assert_eq!(error.message, "TLS endpoint port must be in 1..65535");
}

#[test]
fn maximum_endpoint_count_and_alias_length_are_admitted() {
    let f = Fixture::new();
    let alias = "a".repeat(64);
    let entry = f.entry().replace("api", &alias);
    let entries: Vec<_> = (0..16)
        .map(|n| {
            entry
                .replace(&alias, &format!("{}{:02}", "a".repeat(62), n))
                .replace("4321", &(65535 - n).to_string())
        })
        .collect();
    let loaded = host(&policy(&entries.join(",")));
    for n in 0..16 {
        let grant = loaded
            .tls_client(&format!("{}{:02}", "a".repeat(62), n))
            .unwrap();
        assert_eq!(grant.port(), 65535 - n);
    }
    assert_eq!(loaded.usage(), (0, 0));
}

fn remote_entry(f: &Fixture, address: &str, cap: u16) -> String {
    let entry = f.entry();
    format!(
        r#"{},"address":"{address}","connect_ms":{cap}}}"#,
        &entry[..entry.len() - 1]
    )
}
fn remote_policy(entry: &str) -> String {
    format!(r#"{{"version":4,"remote_tls_clients":[{entry}]}}"#)
}
#[test]
fn remote_snapshots_capture_exact_address_timeout_and_trust() {
    let f = Fixture::new();
    for address in ["192.0.2.10", "10.0.0.1", "127.0.0.1", "223.255.255.254"] {
        for cap in [1, 250] {
            let loaded = host(&remote_policy(&remote_entry(&f, address, cap)));
            let grant = loaded.tls_client("api").unwrap();
            assert_eq!(grant.address().to_string(), address);
            assert_eq!(grant.remote_connect_ms(), Some(cap));
            assert_eq!(
                grant.trust_anchor(),
                include_bytes!("fixtures/tls-client/root.der")
            );
        }
    }
    let loaded = host(&remote_policy(&remote_entry(&f, "192.0.2.10", 250)));
    std::fs::remove_file(f.0.join("root.der")).unwrap();
    assert_eq!(
        loaded.tls_client("api").unwrap().trust_anchor(),
        include_bytes!("fixtures/tls-client/root.der")
    );
}
#[test]
fn remote_schema_rejects_ambiguous_addresses_and_timeout_bounds() {
    let f = Fixture::new();
    for address in [
        "",
        "example.com",
        "192.0.2.01",
        "127.1",
        "2130706433",
        "0x7f000001",
        "::1",
        "192.0.2.1:443",
        "192.0.2.0/24",
        " 192.0.2.1",
        "192.0.2.1 ",
        "0.0.0.0",
        "0.1.2.3",
        "224.0.0.1",
        "239.1.1.1",
        "240.0.0.1",
        "255.255.255.255",
        "169.254.1.1",
    ] {
        assert!(
            DataHostPolicy::from_policy(remote_policy(&remote_entry(&f, address, 250)).as_bytes())
                .is_err(),
            "{address}"
        );
    }
    let entry = remote_entry(&f, "192.0.2.1", 250);
    for changed in [
        entry.replace(":250", ":0"),
        entry.replace(":250", ":251"),
        entry.replace(":250", ":-1"),
        entry.replace(":250", ":true"),
        entry.replace(":250", ":\"250\""),
        entry.replace("connect_ms", "unknown"),
        entry.replace("\"address\":\"192.0.2.1\",", ""),
    ] {
        assert!(DataHostPolicy::from_policy(remote_policy(&changed).as_bytes()).is_err());
    }
    assert!(DataHostPolicy::from_policy(br#"{"version":4,"remote_tls_clients":null}"#).is_err());
    // A local grant cannot acquire remote fields.
    assert!(DataHostPolicy::from_policy(policy(&entry).as_bytes()).is_err());
}
#[test]
fn local_and_remote_grants_share_identity_and_count_limits_before_trust_io() {
    let f = Fixture::new();
    let local = f.entry();
    for remote in [
        remote_entry(&f, "192.0.2.1", 1),
        remote_entry(&f, "127.0.0.1", 1)
            .replace("api", "other")
            .replace("fixture.test", "FIXTURE.TEST"),
    ] {
        let text =
            format!(r#"{{"version":4,"tls_clients":[{local}],"remote_tls_clients":[{remote}]}}"#);
        assert!(DataHostPolicy::from_policy(text.as_bytes()).is_err());
    }
    let entries: Vec<_> = (0..16)
        .map(|n| {
            remote_entry(&f, "192.0.2.1", 250)
                .replace("api", &format!("remote{n}"))
                .replace("4321", &(4400 + n).to_string())
        })
        .collect();
    let text = format!(
        r#"{{"version":4,"tls_clients":[{local}],"remote_tls_clients":[{}]}}"#,
        entries[..15].join(",")
    );
    let loaded = host(&text);
    assert_eq!(loaded.tls_client("api").unwrap().remote_connect_ms(), None);
    assert_eq!(
        loaded.tls_client("api").unwrap().address().to_string(),
        "127.0.0.1"
    );
    assert!(loaded.tls_client("remote14").is_some());
    let text = format!(
        r#"{{"version":4,"tls_clients":[{local}],"remote_tls_clients":[{}]}}"#,
        entries.join(",")
    );
    assert!(DataHostPolicy::from_policy(text.as_bytes()).is_err());
    std::fs::remove_file(f.0.join("root.der")).unwrap();
    let invalid = remote_entry(&f, "192.0.2.1", 0).replace("api", "other");
    let text =
        format!(r#"{{"version":4,"tls_clients":[{local}],"remote_tls_clients":[{invalid}]}}"#);
    assert_eq!(
        DataHostPolicy::from_policy(text.as_bytes())
            .unwrap_err()
            .message,
        "remote TLS connect_ms must be in 1..250"
    );
}
#[test]
fn staged_remote_grants_cannot_connect_even_to_loopback() {
    let f = Fixture::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let entry = remote_entry(&f, "127.0.0.1", 250).replace("4321", &port.to_string());
    let mut loaded = host(&remote_policy(&entry));
    assert_eq!(
        loaded.https_get("api", "/").unwrap_err().code,
        "unsupported"
    );
    assert_eq!(
        loaded.https_get("absent", "/").unwrap_err().code,
        "authority"
    );
    let request = parse_json(
        format!(r#"{{"version":4,"op":"net.connect","port":{port}}}"#).as_bytes(),
        JsonLimits::DEFAULT,
    )
    .unwrap();
    assert_eq!(
        loaded
            .call(&request, || Ok::<(), ()>(()))
            .unwrap()
            .unwrap_err()
            .code,
        "authority"
    );
    assert_eq!(loaded.usage(), (0, 0));
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}
