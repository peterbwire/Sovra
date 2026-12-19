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
