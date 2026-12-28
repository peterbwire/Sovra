//! Actual Sovra host-call HTTPS execution and VM response admission.
#![cfg(target_os = "linux")]
use sovra::compiler::{project::packages::*, v2::*};
use std::{
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};
const SOURCE: &str = r#"
fn main()->std::Result<String,std::Error>{
 let request=std::json_parse("{\"version\":4,\"op\":\"https.get\",\"endpoint\":\"api\",\"target\":\"/status?x=1\"}")?;
 let response=std::host_call(request)?;
 return std::json_stringify(response);
}
"#;
const LIBRARY_SOURCE: &str = r#"
use http::client;
fn main()->std::Result<String,std::Error>{
 let response=http::client::get_https("api", "/status?x=1")?;
 return std::json_stringify(response);
}
"#;
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "svr-https-source-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::write(
            root.join("sovra.toml"),
            "[project]\nname=\"https\"\nentry=\"main.svr\"\n",
        )
        .unwrap();
        std::fs::write(root.join("main.svr"), SOURCE).unwrap();
        std::fs::write(
            root.join("root.der"),
            include_bytes!("fixtures/tls-client/root.der"),
        )
        .unwrap();
        Self(root)
    }
    fn use_client_library(&self) {
        let library = self.0.join("http-client");
        std::fs::create_dir(&library).unwrap();
        for name in ["sovra.toml", "main.svr", "client.svr"] {
            std::fs::copy(
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("stdlib/http-client")
                    .join(name),
                library.join(name),
            )
            .unwrap();
        }
        std::fs::write(self.0.join("sovra.toml"),
            "[project]\nname=\"https\"\nentry=\"main.svr\"\n[dependencies.http]\npath=\"http-client\"\n").unwrap();
        std::fs::write(self.0.join("main.svr"), LIBRARY_SOURCE).unwrap();
    }
    fn program(&self) -> CompiledGenericPackage {
        compile_generic_data_package(
            capture_package_sources(&self.0, PackageCaptureLimits::DEFAULT).unwrap(),
            "main",
            GenericPackageCompilationLimits::DEFAULT,
        )
        .unwrap()
    }
    fn host(&self, port: u16) -> NetworkHostV4 {
        let text = format!(
            r#"{{"version":4,"tls_clients":[{{"alias":"api","port":{port},"server_name":"fixture.test","trust_file":"{}"}}]}}"#,
            self.0.join("root.der").display()
        );
        match DataHostPolicy::from_policy(text.as_bytes()).unwrap() {
            DataHostPolicy::Network(host) => host,
            _ => panic!("host"),
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn peer(mode: &str) -> (Child, BufReader<std::process::ChildStdout>, u16) {
    peer_at(mode, "127.0.0.1")
}
fn peer_at(mode: &str, address: &str) -> (Child, BufReader<std::process::ChildStdout>, u16) {
    let mut child = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/tls-client/peer.py"
        ))
        .args([mode, address])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut port = String::new();
    output.read_line(&mut port).unwrap();
    (child, output, port.trim().parse().unwrap())
}
#[test]
fn sovra_https_source_uses_explicit_policy_and_existing_result_shape() {
    let f = Fixture::new();
    let program = f.program();
    let denied = execute_generic_data_package_with_network_host(
        &program,
        GenericVmPolicy::DEFAULT,
        NetworkHostV4::new(NetworkLimits::DEFAULT).unwrap(),
    )
    .unwrap();
    assert_eq!(denied.value().enum_tag(), Some(1));
    let (mut peer, _output, port) = peer("http-fixed");
    let result = execute_generic_data_package_with_network_host(
        &program,
        GenericVmPolicy::DEFAULT,
        f.host(port),
    )
    .unwrap();
    assert_eq!(result.value().enum_tag(), Some(0));
    assert_eq!(
        result.value().payload().unwrap().as_str(),
        Some(
            r#"{"status":200,"headers":[["Content-Length","NA=="],["X-Binary","/w=="]],"body":"cG9uZw=="}"#
        )
    );
    assert!(peer.wait().unwrap().success());
}
#[test]
fn vm_refuses_oversized_response_materialization_after_authenticated_exchange() {
    let f = Fixture::new();
    let program = f.program();
    let (mut peer, mut output, port) = peer("http-materialization");
    let mut policy = GenericVmPolicy::DEFAULT;
    policy.runtime.materialization.max_text_bytes = Some(4096);
    let result = execute_generic_data_package_with_network_host(&program, policy, f.host(port));
    let diagnostics = result.unwrap_err();
    assert!(
        diagnostics
            .items
            .iter()
            .any(|item| item.message.to_lowercase().contains("materialization")),
        "{diagnostics:?}"
    );
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "peer verified HTTPS request");
    assert!(peer.wait().unwrap().success());
}

#[test]
fn vm_cancellation_interrupts_pending_https_and_closes_the_peer() {
    use sovra::compiler::execution::CancellationToken;
    let f = Fixture::new();
    let program = f.program();
    let (mut peer, mut output, port) = peer("http-stall");
    let token = CancellationToken::new();
    let signal = token.clone();
    let supervisor = std::thread::spawn(move || {
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "HTTPS request verified; waiting");
        signal.cancel();
        line.clear();
        output.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "peer verified HTTPS cleanup");
    });
    let mut policy = GenericVmPolicy::DEFAULT;
    policy.control.cancellation = Some(token);
    let diagnostics =
        execute_generic_data_package_with_network_host(&program, policy, f.host(port)).unwrap_err();
    assert!(
        diagnostics
            .items
            .iter()
            .any(|item| item.message.to_lowercase().contains("cancel")),
        "{diagnostics:?}"
    );
    supervisor.join().unwrap();
    assert!(peer.wait().unwrap().success());
}
#[test]
fn source_request_schema_denies_overrides_before_socket_effects() {
    let f = Fixture::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut host = f.host(listener.local_addr().unwrap().port());
    let valid = r#"{"version":4,"op":"https.get","endpoint":"api","target":"/"}"#;
    for field in [
        r#""port":1234"#,
        r#""trust_file":"/tmp/root.der""#,
        r#""server_name":"elsewhere.test""#,
        r#""headers":[]"#,
        r#""accept":"application/json""#,
    ] {
        let text = format!("{},{}{}", &valid[..valid.len() - 1], field, "}");
        let request = parse_json(text.as_bytes(), JsonLimits::DEFAULT).unwrap();
        assert_eq!(
            host.call(&request, || Ok::<(), ()>(()))
                .unwrap()
                .unwrap_err()
                .code,
            "input"
        );
    }
    let request = parse_json(
        valid.replace("api", "unknown").as_bytes(),
        JsonLimits::DEFAULT,
    )
    .unwrap();
    assert_eq!(
        host.call(&request, || Ok::<(), ()>(()))
            .unwrap()
            .unwrap_err()
            .code,
        "authority"
    );
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(host.usage(), (0, 0));
}
#[test]
fn cli_and_standalone_native_https_execute_with_external_policy_only() {
    let f = Fixture::new();
    f.use_client_library();
    let distribution = Fixture::new();
    std::fs::remove_file(distribution.0.join("main.svr")).unwrap();
    std::fs::remove_file(distribution.0.join("sovra.toml")).unwrap();
    let source = LIBRARY_SOURCE.replace("fn main()", "fn fetch()")
        + r#"
fn main(){let result=fetch();match result{
 std::Result::Ok(text)=>{if text!="{\"status\":200,\"headers\":[[\"Content-Length\",\"NA==\"],[\"X-Binary\",\"/w==\"]],\"body\":\"cG9uZw==\"}"{let fail=1/0;}},
 std::Result::Err(error)=>{let fail=1/0;}
}}
"#;
    std::fs::write(f.0.join("main.svr"), source).unwrap();
    let cli = env!("CARGO_BIN_EXE_svr");
    let locked = Command::new(cli)
        .args(["lock", "--experimental-generics"])
        .arg(&f.0)
        .output()
        .unwrap();
    assert!(
        locked.status.success(),
        "{}",
        String::from_utf8_lossy(&locked.stderr)
    );
    let policy_file = distribution.0.join("policy.json");
    let write_policy = |port: u16, remote: bool| {
        let (field, extra) = if remote {
            (
                "remote_tls_clients",
                r#", "address":"127.0.0.2", "connect_ms":250"#,
            )
        } else {
            ("tls_clients", "")
        };
        std::fs::write(&policy_file, format!(r#"{{"version":4,"{field}":[{{"alias":"api","port":{port},"server_name":"fixture.test","trust_file":"{}"{extra}}}]}}"#, distribution.0.join("root.der").display())).unwrap();
    };
    for remote in [false, true] {
        let (mut source_peer, _output, port) =
            peer_at("http-fixed", if remote { "127.0.0.2" } else { "127.0.0.1" });
        write_policy(port, remote);
        let ran = Command::new(cli)
            .args([
                "run",
                "--experimental-generics",
                "--experimental-data",
                "--locked",
                "--host-policy",
            ])
            .arg(&policy_file)
            .arg(&f.0)
            .output()
            .unwrap();
        assert!(
            ran.status.success(),
            "{}",
            String::from_utf8_lossy(&ran.stderr)
        );
        assert!(source_peer.wait().unwrap().success());
    }
    let exe = distribution.0.join("https-client");
    let built = Command::new(cli)
        .args([
            "build",
            "--experimental-generics",
            "--experimental-data",
            "--locked",
            "--emit",
            "exe",
            "--output",
        ])
        .arg(&exe)
        .arg(&f.0)
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    std::fs::remove_dir_all(&f.0).unwrap();
    let denied = Command::new(&exe)
        .env_clear()
        .env("PATH", "/nonexistent")
        .current_dir(&distribution.0)
        .output()
        .unwrap();
    assert!(!denied.status.success());
    for remote in [false, true] {
        let (mut native_peer, _output, port) =
            peer_at("http-fixed", if remote { "127.0.0.2" } else { "127.0.0.1" });
        write_policy(port, remote);
        let ran = Command::new(&exe)
            .arg("--host-policy")
            .arg(&policy_file)
            .env_clear()
            .env("PATH", "/nonexistent")
            .current_dir(&distribution.0)
            .output()
            .unwrap();
        assert!(
            ran.status.success(),
            "{}",
            String::from_utf8_lossy(&ran.stderr)
        );
        assert!(native_peer.wait().unwrap().success());
    }
}

#[test]
fn library_https_preserves_authority_errors_and_encodes_arguments() {
    let f = Fixture::new();
    f.use_client_library();
    for (endpoint, target, expected) in [
        ("api", "/status?x=1", "authority"),
        ("api\",\"port\":1,\"x\":\"", "/", "input"),
        ("api", "/\",\"port\":1,\"x\":\"", "authority"),
    ] {
        // Debug quoting produces Sovra string literals for these ASCII cases.
        let endpoint = format!("{endpoint:?}");
        let target = format!("{target:?}");
        let source = format!(
            r#"use http::client;
fn main()->String{{
 let result=http::client::get_https({endpoint},{target});
 match result{{
 std::Result::Ok(value)=>{{return "unexpected success";}},
 std::Result::Err(error)=>{{return error.code;}}
 }}
}}"#
        );
        std::fs::write(f.0.join("main.svr"), source).unwrap();
        let result = execute_generic_data_package_with_network_host(
            &f.program(),
            GenericVmPolicy::DEFAULT,
            NetworkHostV4::new(NetworkLimits::DEFAULT).unwrap(),
        )
        .unwrap();
        assert_eq!(result.value().as_str(), Some(expected));
    }
}

#[test]
fn library_https_decodes_authenticated_responses_without_following_redirects() {
    let f = Fixture::new();
    f.use_client_library();
    std::fs::write(f.0.join("main.svr"), r#"
use http::client;
fn inspect()->std::Result<String,std::Error>{
 let response=http::client::get_https("api","/status?x=1")?;
 let valid=http::client::validate(response)?;
 if valid==false {return std::Result::<String,std::Error>::Ok("invalid");}
 let status=http::client::status(response)?;
 let text=http::client::body_text(response)?;
 let bytes=http::client::body(response)?;
 let hex=std::bytes_to_hex(bytes)?;
 let headers=http::client::header_values(response,"x-binary")?;
 let count=std::array_len(headers);
 let mut binary="";
 if count==1 {
  binary=std::bytes_to_hex(headers[0])?;
 }
 // Neither "pong" nor an empty redirect body is valid JSON.
 let json=http::client::body_json(response);
 match json {
  std::Result::Ok(value)=>{return std::Result::<String,std::Error>::Ok("unexpected JSON");},
  std::Result::Err(error)=>{}
 }
 return std::Result::<String,std::Error>::Ok(std::to_string(status)+":"+text+":"+hex+":"+std::to_string(count)+":"+binary);
}
fn main()->std::Result<String,std::Error>{return inspect();}
"#).unwrap();
    let program = f.program();
    for (mode, expected) in [
        ("http-fixed", "200:pong:706f6e67:1:ff"),
        ("http-chunked", "200:pong:706f6e67:0:"),
        ("http-info", "200:pong:706f6e67:1:ff"),
        ("http-redirect", "302:::0:"),
    ] {
        let (mut peer, _output, port) = peer(mode);
        let result = execute_generic_data_package_with_network_host(
            &program,
            GenericVmPolicy::DEFAULT,
            f.host(port),
        )
        .unwrap();
        assert_eq!(result.value().enum_tag(), Some(0), "{mode}: {result:?}");
        assert_eq!(
            result.value().payload().unwrap().as_str(),
            Some(expected),
            "{mode}"
        );
        assert!(peer.wait().unwrap().success(), "{mode}");
    }
}

#[test]
fn library_https_preserves_exchange_failures_without_partial_responses() {
    let f = Fixture::new();
    f.use_client_library();
    std::fs::write(
        f.0.join("main.svr"),
        r#"
use http::client;
fn main()->String{
 let result=http::client::get_https("api","/status?x=1");
 match result {
  std::Result::Ok(response)=>{return "unexpected response";},
  std::Result::Err(error)=>{return error.code;}
 }
}
"#,
    )
    .unwrap();
    let program = f.program();
    for (mode, expected) in [
        ("http-conflict", "framing"),
        ("http-extra", "framing"),
        ("http-short", "truncated"),
        ("http-truncate", "io"),
        ("http-bodylimit", "limit"),
    ] {
        let (mut peer, _output, port) = peer(mode);
        let mut host = f.host(port);
        if mode == "http-bodylimit" {
            let mut limits = HttpExchangeLimits::DEFAULT;
            limits.request.body_bytes = 3;
            host.set_http_limits(limits).unwrap();
        }
        let result = execute_generic_data_package_with_network_host(
            &program,
            GenericVmPolicy::DEFAULT,
            host,
        )
        .unwrap();
        assert_eq!(result.value().as_str(), Some(expected), "{mode}");
        assert!(peer.wait().unwrap().success(), "{mode}");
    }
}

#[test]
fn library_https_json_decoding_preserves_bytes_and_decoder_errors() {
    let f = Fixture::new();
    f.use_client_library();
    std::fs::write(
        f.0.join("main.svr"),
        r#"
use http::client;
fn inspect()->std::Result<String,std::Error>{
 let response=http::client::get_https("api","/status?x=1")?;
 let before=std::json_stringify(response)?;
 let raw=http::client::body(response)?;
 let hex=std::bytes_to_hex(raw)?;
 let mut text_code="ok";
 let text=http::client::body_text(response);
 match text {
  std::Result::Ok(value)=>{},
  std::Result::Err(error)=>{text_code=error.code;}
 }
 let mut json_value="";
 let decoded=http::client::body_json(response);
 match decoded {
  std::Result::Ok(value)=>{json_value=std::json_stringify(value)?;},
  std::Result::Err(error)=>{json_value=error.code;}
 }
 let repeated=http::client::body_json(response);
 let mut repeated_value="";
 match repeated {
  std::Result::Ok(value)=>{repeated_value=std::json_stringify(value)?;},
  std::Result::Err(error)=>{repeated_value=error.code;}
 }
 let after=std::json_stringify(response)?;
 let raw_after=http::client::body(response)?;
 let hex_after=std::bytes_to_hex(raw_after)?;
 if (before!=after || hex!=hex_after || json_value!=repeated_value) {
  return std::Result::<String,std::Error>::Ok("response changed");
 }
 return std::Result::<String,std::Error>::Ok(text_code+":"+json_value+":"+hex);
}
fn main()->std::Result<String,std::Error>{return inspect();}
"#,
    )
    .unwrap();
    let program = f.program();
    for (mode, expected) in [
        ("http-json", "ok:{\"message\":\"λ\",\"count\":9007199254740993}:7b226d657373616765223a22cebb222c22636f756e74223a393030373139393235343734303939337d"),
        ("http-invalid-utf8", "utf8:utf8:ff"),
        ("http-duplicate-json", "ok:json_duplicate:7b2278223a312c2278223a327d"),
    ] {
        let (mut peer, _output, port) = peer(mode);
        let result = execute_generic_data_package_with_network_host(
            &program, GenericVmPolicy::DEFAULT, f.host(port),
        ).unwrap();
        assert_eq!(result.value().enum_tag(), Some(0), "{mode}: {result:?}");
        assert_eq!(result.value().payload().unwrap().as_str(), Some(expected), "{mode}");
        assert!(peer.wait().unwrap().success(), "{mode}");
    }
}

#[test]
fn explicit_address_library_source_preserves_tls_and_response_errors() {
    let f = Fixture::new();
    f.use_client_library();
    let source = LIBRARY_SOURCE.replace("fn main()", "fn fetch()")
        + r#"
fn main()->String {
 let result=fetch();
 match result {
  std::Result::Ok(value)=>{return value;},
  std::Result::Err(error)=>{return "error:"+error.code;}
 }
}
"#;
    std::fs::write(f.0.join("main.svr"), source).unwrap();
    let program = f.program();
    for (mode, name, expected) in [
        (
            "http-fixed",
            "fixture.test",
            r#"{"status":200,"headers":[["Content-Length","NA=="],["X-Binary","/w=="]],"body":"cG9uZw=="}"#,
        ),
        ("reject", "wrong.test", "error:tls"),
        ("http-truncate", "fixture.test", "error:io"),
    ] {
        let (mut peer, _output, port) = peer_at(mode, "127.0.0.2");
        let policy = format!(
            r#"{{"version":4,"remote_tls_clients":[{{"alias":"api","address":"127.0.0.2","port":{port},"server_name":"{name}","trust_file":"{}","connect_ms":250}}]}}"#,
            f.0.join("root.der").display()
        );
        let host = match DataHostPolicy::from_policy(policy.as_bytes()).unwrap() {
            DataHostPolicy::Network(host) => host,
            _ => panic!("network policy"),
        };
        let result = execute_generic_data_package_with_network_host(
            &program,
            GenericVmPolicy::DEFAULT,
            host,
        )
        .unwrap();
        assert_eq!(result.value().as_str(), Some(expected), "{mode}");
        assert!(peer.wait().unwrap().success(), "{mode}");
    }
    let denied = execute_generic_data_package_with_network_host(
        &program,
        GenericVmPolicy::DEFAULT,
        NetworkHostV4::new(NetworkLimits::DEFAULT).unwrap(),
    )
    .unwrap();
    assert_eq!(denied.value().as_str(), Some("error:authority"));
}
