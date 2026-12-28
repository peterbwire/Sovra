//! Strict network requests, execution-scoped handles and actual Sovra binary echo.
#![cfg(target_os = "linux")]
use sovra::compiler::{diagnostics::Diagnostics, project::packages::*, v2::*};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
fn request(text: &str) -> JsonValue {
    parse_json(text.as_bytes(), JsonLimits::DEFAULT).unwrap()
}
fn call(host: &mut NetworkHostV4, text: &str) -> Result<JsonValue, HostError> {
    host.call(&request(text), || Ok::<_, ()>(())).unwrap()
}
fn integer(value: JsonValue) -> i64 {
    if let JsonValue::Int(n) = value {
        n
    } else {
        panic!("expected Int")
    }
}
fn host() -> NetworkHostV4 {
    let mut host = NetworkHostV4::new(NetworkLimits {
        milliseconds: 1000,
        ..NetworkLimits::DEFAULT
    })
    .unwrap();
    host.grant_port(0).unwrap();
    host
}
fn listener(host: &mut NetworkHostV4) -> (i64, u16) {
    let handle = integer(call(host, r#"{"version":4,"op":"net.listen","port":0}"#).unwrap());
    let port = integer(
        call(
            host,
            &format!(r#"{{"version":4,"op":"net.port","handle":{handle}}}"#),
        )
        .unwrap(),
    );
    (handle, port as u16)
}
struct Fixture(PathBuf);
impl Fixture {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "svr network host {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("sovra.toml"),
            "[project]\nname=\"app\"\nentry=\"main.svr\"\n",
        )
        .unwrap();
        std::fs::write(path.join("main.svr"), source).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn program(source: &str) -> CompiledGenericPackage {
    let f = Fixture::new(source);
    compile_generic_data_package(
        capture_package_sources(&f.0, PackageCaptureLimits::DEFAULT).unwrap(),
        "main",
        GenericPackageCompilationLimits::DEFAULT,
    )
    .unwrap()
}
#[test]
fn strict_schema_grants_and_wrong_kind_refusal_have_no_socket_effects() {
    let mut denied = NetworkHostV4::new(NetworkLimits::DEFAULT).unwrap();
    assert_eq!(
        call(&mut denied, r#"{"version":4,"op":"net.listen","port":0}"#)
            .unwrap_err()
            .code,
        "authority"
    );
    assert_eq!(denied.usage(), (0, 0));
    let mut host = host();
    for text in [
        r#"{"version":3,"op":"net.listen","port":0}"#,
        r#"{"version":4,"op":"net.listen","port":65536}"#,
        r#"{"version":4,"op":"net.listen","port":-1}"#,
        r#"{"version":4,"op":"net.listen","port":0,"extra":true}"#,
        r#"{"version":4,"op":"net.listen"}"#,
    ] {
        assert_eq!(call(&mut host, text).unwrap_err().code, "input");
        assert_eq!(host.usage(), (0, 0));
    }
    assert_eq!(
        call(
            &mut host,
            r#"{"version":4,"op":"net.connect","address":"example.com"}"#
        )
        .unwrap_err()
        .code,
        "input"
    );
    let (handle, _) = listener(&mut host);
    assert_eq!(
        call(
            &mut host,
            &format!(r#"{{"version":4,"op":"net.read","handle":{handle},"maximum":1}}"#)
        )
        .unwrap_err()
        .code,
        "input"
    );
    let duplicate = JsonValue::Object(vec![
        ("version".into(), JsonValue::Int(4)),
        ("op".into(), JsonValue::String("net.close".into())),
        ("handle".into(), JsonValue::Int(handle)),
        ("handle".into(), JsonValue::Int(handle)),
    ]);
    assert_eq!(
        host.call(&duplicate, || Ok::<_, ()>(()))
            .unwrap()
            .unwrap_err()
            .code,
        "input"
    );
    assert_eq!(host.usage(), (1, 0));
    host.close_all().unwrap();
    assert_eq!(host.usage(), (0, 0));
}
#[test]
fn foreign_stale_and_copied_tokens_never_duplicate_or_reopen_owners() {
    let mut first = host();
    let mut second = host();
    let (handle, _) = listener(&mut first);
    let (other, _) = listener(&mut second);
    assert_ne!(handle, other);
    assert_eq!(
        call(
            &mut second,
            &format!(r#"{{"version":4,"op":"net.port","handle":{handle}}}"#)
        )
        .unwrap_err()
        .code,
        "input"
    );
    let close = format!(r#"{{"version":4,"op":"net.close","handle":{handle}}}"#);
    assert_eq!(call(&mut first, &close).unwrap(), JsonValue::Null);
    assert_eq!(call(&mut first, &close).unwrap_err().code, "input");
    let (new, _) = listener(&mut first);
    assert_ne!(new, handle);
    assert_eq!(call(&mut first, &close).unwrap_err().code, "input");
    assert_eq!(first.usage(), (1, 0));
    first.close_all().unwrap();
    second.close_all().unwrap();
}
#[test]
fn cancelled_accept_invalid_base64_and_explicit_close_preserve_scope_ownership() {
    let mut host = host();
    let (handle, port) = listener(&mut host);
    let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let accept = request(&format!(
        r#"{{"version":4,"op":"net.accept","handle":{handle}}}"#
    ));
    let mut checks = 0;
    let cancelled = host.call(&accept, || {
        checks += 1;
        if checks == 2 {
            Err("cancel accept")
        } else {
            Ok(())
        }
    });
    assert_eq!(cancelled.unwrap_err(), "cancel accept");
    assert_eq!(host.usage(), (1, 0));
    let stream = integer(host.call(&accept, || Ok::<_, ()>(())).unwrap().unwrap());
    assert_eq!(
        call(
            &mut host,
            &format!(r#"{{"version":4,"op":"net.write","handle":{stream},"data":"/x=="}}"#)
        )
        .unwrap_err()
        .code,
        "input"
    );
    client.write_all(&[255]).unwrap();
    assert_eq!(
        call(
            &mut host,
            &format!(r#"{{"version":4,"op":"net.read","handle":{stream},"maximum":1}}"#)
        )
        .unwrap(),
        JsonValue::String("/w==".into())
    );
    assert_eq!(
        call(
            &mut host,
            &format!(r#"{{"version":4,"op":"net.write","handle":{stream},"data":"/w=="}}"#)
        )
        .unwrap(),
        JsonValue::Int(1)
    );
    let mut byte = [0];
    client.read_exact(&mut byte).unwrap();
    assert_eq!(byte, [255]);
    call(
        &mut host,
        &format!(r#"{{"version":4,"op":"net.close","handle":{stream}}}"#),
    )
    .unwrap();
    assert_eq!(client.read(&mut byte).unwrap(), 0);
    host.close_all().unwrap();
    assert_eq!(host.usage(), (0, 0));
}
fn execute(source: &str, host: NetworkHostV4) -> Result<GenericVmOutcome, Diagnostics> {
    execute_generic_data_package_with_network_host(&program(source), GenericVmPolicy::DEFAULT, host)
}
#[test]
fn sovra_source_accepts_echoes_binary_and_scope_exit_closes_both_socket_owners() {
    let mut host = host();
    let (handle, port) = listener(&mut host);
    let peer = std::thread::spawn(move || {
        let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        client
            .set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        client.write_all(&[255]).unwrap();
        let mut byte = [0];
        client.read_exact(&mut byte).unwrap();
        assert_eq!(byte, [255]);
        assert_eq!(client.read(&mut byte).unwrap(), 0);
    });
    let source = format!(
        r#"
 fn call(text:String)->std::Result<std::JsonValue,std::Error>{{let request=std::json_parse(text)?;return std::host_call(request);}}
 fn main()->std::Result<String,std::Error>{{
 let accepted=call("{{\"version\":4,\"op\":\"net.accept\",\"handle\":{handle}}}")?;
 let handle=std::json_stringify(accepted)?;
 let data=call("{{\"version\":4,\"op\":\"net.read\",\"handle\":"+handle+",\"maximum\":1}}")?;
 let encoded=std::json_stringify(data)?;
 let written=call("{{\"version\":4,\"op\":\"net.write\",\"handle\":"+handle+",\"data\":"+encoded+"}}")?;
 return std::json_stringify(written);
 }}"#
    );
    let out = execute(&source, host).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(out.value().payload().unwrap().as_str(), Some("1"));
    peer.join().unwrap();
    let rebound = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    drop(rebound);
}
#[test]
fn source_listen_is_explicit_and_vm_failure_still_releases_live_listener() {
    let source = r#"fn main()->std::Result<String,std::Error>{let request=std::json_parse("{\"version\":4,\"op\":\"net.listen\",\"port\":0}")?;let response=std::host_call(request)?;return std::json_stringify(response);}"#;
    let p = program(source);
    let denied = execute_generic_data_package(&p, GenericVmPolicy::DEFAULT).unwrap();
    assert_eq!(denied.value().enum_tag(), Some(1));
    let denied = execute(source, NetworkHostV4::new(NetworkLimits::DEFAULT).unwrap()).unwrap();
    assert_eq!(denied.value().enum_tag(), Some(1));
    assert_eq!(
        denied.value().payload().unwrap().field(0).unwrap().as_str(),
        Some("authority")
    );
    let allowed = execute(source, host()).unwrap();
    assert_eq!(allowed.value().enum_tag(), Some(0));
    assert!(
        allowed
            .value()
            .payload()
            .unwrap()
            .as_str()
            .unwrap()
            .parse::<i64>()
            .unwrap()
            > 0
    );
    let mut host = host();
    let (_, port) = listener(&mut host);
    assert!(execute("fn main(){let fail=1/0;}", host).is_err());
    let rebound = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    drop(rebound);
}

#[test]
fn vm_instruction_refusal_releases_the_owned_network_scope() {
    let mut host = host();
    let (_, port) = listener(&mut host);
    let mut policy = GenericVmPolicy::DEFAULT;
    policy.runtime.execution.max_instructions = Some(0);
    let result =
        execute_generic_data_package_with_network_host(&program("fn main(){}"), policy, host);
    assert!(result.is_err());
    let rebound = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    drop(rebound);
}

#[test]
fn try_accept_yields_without_owners_and_preserves_queued_peers_at_capacity() {
    let mut h = NetworkHostV4::new(NetworkLimits {
        streams: 1,
        milliseconds: 1000,
        ..NetworkLimits::DEFAULT
    })
    .unwrap();
    h.grant_port(0).unwrap();
    let (l, p) = listener(&mut h);
    let accept = format!(r#"{{"version":4,"op":"net.try_accept","handle":{l}}}"#);
    // Empty attempts must not consume stream slots or globally unique handle IDs.
    for _ in 0..100 {
        assert_eq!(call(&mut h, &accept).unwrap(), JsonValue::Null);
        assert_eq!(h.usage(), (1, 0));
    }
    let mut first = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    first
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let a = integer(call(&mut h, &accept).unwrap());
    assert!(a > l);
    let mut second = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    second
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    second.write_all(b"queued").unwrap();
    assert_eq!(call(&mut h, &accept).unwrap_err().code, "limit");
    assert_eq!(h.usage(), (1, 1));
    call(
        &mut h,
        &format!(r#"{{"version":4,"op":"net.close","handle":{a}}}"#),
    )
    .unwrap();
    let b = integer(call(&mut h, &accept).unwrap());
    let received = call(
        &mut h,
        &format!(r#"{{"version":4,"op":"net.read","handle":{b},"maximum":6}}"#),
    )
    .unwrap();
    assert_eq!(received, JsonValue::String("cXVldWVk".into()));
    assert_eq!(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.try_accept","handle":{b}}}"#)
        )
        .unwrap_err()
        .code,
        "input"
    );
    h.close_all().unwrap();
    let mut bytes = Vec::new();
    first.read_to_end(&mut bytes).unwrap();
    assert!(bytes.is_empty());
    assert_eq!(h.usage(), (0, 0));
}

#[test]
fn try_accept_cancellation_releases_unpublished_stream_and_reservation() {
    let mut h = host();
    let (l, p) = listener(&mut h);
    let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let request = request(&format!(
        r#"{{"version":4,"op":"net.try_accept","handle":{l}}}"#
    ));
    let mut ticks = 0;
    assert_eq!(
        h.call(&request, || {
            ticks += 1;
            if ticks == 3 {
                Err("cancel publication")
            } else {
                Ok(())
            }
        })
        .unwrap_err(),
        "cancel publication"
    );
    assert_eq!(ticks, 3);
    assert_eq!(h.usage(), (1, 0));
    let mut wire = Vec::new();
    peer.read_to_end(&mut wire).unwrap();
    assert!(wire.is_empty());
    assert_eq!(
        h.call(&request, || Ok::<_, ()>(())).unwrap().unwrap(),
        JsonValue::Null
    );
    h.close_all().unwrap();
}

#[test]
fn try_accept_zero_deadline_and_zero_capacity_refuse_without_dequeuing() {
    for (milliseconds, streams, code) in [(0, 1, "timeout"), (1000, 0, "limit")] {
        let mut h = NetworkHostV4::new(NetworkLimits {
            milliseconds,
            streams,
            ..NetworkLimits::DEFAULT
        })
        .unwrap();
        h.grant_port(0).unwrap();
        let (l, p) = listener(&mut h);
        let _peer = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
        assert_eq!(
            call(
                &mut h,
                &format!(r#"{{"version":4,"op":"net.try_accept","handle":{l}}}"#)
            )
            .unwrap_err()
            .code,
            code
        );
        assert_eq!(h.usage(), (1, 0));
        h.close_all().unwrap();
    }
}

#[test]
fn checked_sovra_try_accept_distinguishes_idle_from_owned_connection() {
    for ready in [false, true] {
        let mut h = host();
        let (l, p) = listener(&mut h);
        let _peer = ready.then(|| TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap());
        let source = format!(
            r#"
fn main()->std::Result<String,std::Error>{{
 let request=std::json_parse("{{\"version\":4,\"op\":\"net.try_accept\",\"handle\":{l}}}")?;
 let accepted=std::host_call(request)?;
 return std::json_stringify(accepted);
}}"#
        );
        let out = execute(&source, h).unwrap();
        assert_eq!(out.value().enum_tag(), Some(0));
        let value = out.value().payload().unwrap().as_str().unwrap();
        if ready {
            assert!(value.parse::<i64>().unwrap() > l);
        } else {
            assert_eq!(value, "null");
        }
        drop(TcpListener::bind((Ipv4Addr::LOCALHOST, p)).unwrap());
    }
}

#[test]
fn cooperative_reads_yield_to_ready_peer_and_distinguish_eof() {
    let mut h = host();
    let (l, p) = listener(&mut h);
    let accept = format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#);
    let _slow = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    let slow = integer(call(&mut h, &accept).unwrap());
    let mut fast = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    let active = integer(call(&mut h, &accept).unwrap());
    let read = |id, maximum| {
        format!(r#"{{"version":4,"op":"net.try_read","handle":{id},"maximum":{maximum}}}"#)
    };
    let idle = request(r#"{"ready":false,"data":null}"#);
    for _ in 0..20 {
        assert_eq!(call(&mut h, &read(slow, 1)).unwrap(), idle);
    }
    fast.write_all(&[255]).unwrap();
    // Use bounded retries because readiness after write is an OS scheduling event.
    let mut received = idle.clone();
    for _ in 0..1000 {
        received = call(&mut h, &read(active, 1)).unwrap();
        if received != idle {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(received, request(r#"{"ready":true,"data":"/w=="}"#));
    assert_eq!(call(&mut h, &read(slow, 0)).unwrap_err().code, "input");
    assert_eq!(call(&mut h, &read(slow, 65537)).unwrap_err().code, "limit");
    fast.shutdown(std::net::Shutdown::Write).unwrap();
    for _ in 0..1000 {
        received = call(&mut h, &read(active, 1)).unwrap();
        if received != idle {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(received, request(r#"{"ready":true,"data":null}"#));
    assert_eq!(h.usage(), (1, 2));
    h.close_all().unwrap();
}

#[test]
fn cancelled_cooperative_read_does_not_consume_queued_byte() {
    let mut h = host();
    let (l, p) = listener(&mut h);
    let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    let n = integer(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#),
        )
        .unwrap(),
    );
    peer.write_all(b"x").unwrap();
    let read = request(&format!(
        r#"{{"version":4,"op":"net.try_read","handle":{n},"maximum":1}}"#
    ));
    let mut ticks = 0;
    assert_eq!(
        h.call(&read, || {
            ticks += 1;
            if ticks == 2 {
                Err("cancel read")
            } else {
                Ok(())
            }
        })
        .unwrap_err(),
        "cancel read"
    );
    // Existing deadline-based read independently proves the byte was not consumed.
    assert_eq!(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.read","handle":{n},"maximum":1}}"#)
        )
        .unwrap(),
        JsonValue::String("eA==".into())
    );
    h.close_all().unwrap();
}

#[test]
fn checked_sovra_cooperative_read_reports_idle_and_cleans_scope() {
    let mut h = host();
    let (l, p) = listener(&mut h);
    let _peer = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    let n = integer(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#),
        )
        .unwrap(),
    );
    let source = format!(
        r#"
fn main()->std::Result<String,std::Error>{{
 let request=std::json_parse("{{\"version\":4,\"op\":\"net.try_read\",\"handle\":{n},\"maximum\":16}}")?;
 let result=std::host_call(request)?;
 return std::json_stringify(result);
}}"#
    );
    let out = execute(&source, h).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(
        request(out.value().payload().unwrap().as_str().unwrap()),
        request(r#"{"ready":false,"data":null}"#)
    );
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, p)).unwrap());
}

#[test]
fn cooperative_write_preserves_data_on_cancellation_and_reports_exact_progress() {
    let mut h = host();
    let (l, p) = listener(&mut h);
    let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let n = integer(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#),
        )
        .unwrap(),
    );
    let write = request(&format!(
        r#"{{"version":4,"op":"net.try_write","handle":{n},"data":"/w=="}}"#
    ));
    let mut ticks = 0;
    assert_eq!(
        h.call(&write, || {
            ticks += 1;
            if ticks == 2 {
                Err("cancel write")
            } else {
                Ok(())
            }
        })
        .unwrap_err(),
        "cancel write"
    );
    assert_eq!(
        h.call(&write, || Ok::<_, ()>(())).unwrap().unwrap(),
        request(r#"{"ready":true,"written":1}"#)
    );
    let mut byte = [0];
    peer.read_exact(&mut byte).unwrap();
    assert_eq!(byte, [255]);
    assert_eq!(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.try_write","handle":{n},"data":""}}"#)
        )
        .unwrap(),
        request(r#"{"ready":true,"written":0}"#)
    );
    assert!(call(
        &mut h,
        &format!(r#"{{"version":4,"op":"net.try_write","handle":{n},"data":"bad"}}"#)
    )
    .is_err());
    h.close_all().unwrap();
    assert_eq!(
        peer.read(&mut byte).unwrap(),
        0,
        "cancelled write must not send a duplicate"
    );
}

#[test]
fn checked_sovra_cooperative_write_sends_binary_and_cleans_scope() {
    let mut h = host();
    let (l, p) = listener(&mut h);
    let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let n = integer(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#),
        )
        .unwrap(),
    );
    let source = format!(
        r#"
fn main()->std::Result<String,std::Error>{{
 let request=std::json_parse("{{\"version\":4,\"op\":\"net.try_write\",\"handle\":{n},\"data\":\"/w==\"}}")?;
 let result=std::host_call(request)?;
 return std::json_stringify(result);
}}"#
    );
    let out = execute(&source, h).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(
        request(out.value().payload().unwrap().as_str().unwrap()),
        request(r#"{"ready":true,"written":1}"#)
    );
    let mut wire = Vec::new();
    peer.read_to_end(&mut wire).unwrap();
    assert_eq!(wire, [255]);
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, p)).unwrap());
}

#[test]
fn checked_sovra_can_yield_http_head_and_scope_exit_closes_pending_owner() {
    let mut h = host();
    let (l, p) = listener(&mut h);
    let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let n = integer(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#),
        )
        .unwrap(),
    );
    let source = format!(
        r#"
fn main()->std::Result<String,std::Error>{{
 let request=std::json_parse("{{\"version\":4,\"op\":\"http.poll_head\",\"handle\":{n}}}")?;
 let result=std::host_call(request)?;
 return std::json_stringify(result);
}}"#
    );
    let out = execute(&source, h).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(out.value().payload().unwrap().as_str(), Some("false"));
    let mut byte = [0];
    assert_eq!(peer.read(&mut byte).unwrap(), 0);
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, p)).unwrap());
}

#[test]
fn checked_sovra_body_poll_retains_metadata_privately_and_cleans_pending_body() {
    let mut h = host();
    let (l, p) = listener(&mut h);
    let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, p)).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let n = integer(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#),
        )
        .unwrap(),
    );
    peer.write_all(b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 3\r\n\r\n")
        .unwrap();
    let poll = format!(r#"{{"version":4,"op":"http.poll_head","handle":{n}}}"#);
    let mut ready = false;
    for _ in 0..100 {
        ready = call(&mut h, &poll).unwrap() == JsonValue::Bool(true);
        if ready {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(ready);
    let source = format!(
        r#"
fn main()->std::Result<String,std::Error>{{
 let request=std::json_parse("{{\"version\":4,\"op\":\"http.poll_body\",\"handle\":{n}}}")?;
 let result=std::host_call(request)?;
 return std::json_stringify(result);
}}"#
    );
    let out = execute(&source, h).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(out.value().payload().unwrap().as_str(), Some("false"));
    let mut byte = [0];
    assert_eq!(peer.read(&mut byte).unwrap(), 0);
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, p)).unwrap());
}

#[test]
fn scheduler_yield_is_fixed_schema_resource_neutral_and_cancellable() {
    let mut h = host();
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.yield"}"#).unwrap(),
        JsonValue::Null
    );
    assert_eq!(h.usage(), (0, 0));
    assert_eq!(
        call(
            &mut h,
            r#"{"version":4,"op":"net.yield","milliseconds":1000}"#
        )
        .unwrap_err()
        .code,
        "input"
    );
    for stop in [2, 3] {
        let mut ticks = 0;
        assert_eq!(
            h.call(&request(r#"{"version":4,"op":"net.yield"}"#), || {
                ticks += 1;
                if ticks == stop {
                    Err("cancel yield")
                } else {
                    Ok(())
                }
            })
            .unwrap_err(),
            "cancel yield"
        );
        assert_eq!(h.usage(), (0, 0));
    }
    let mut denied = NetworkHostV4::new(NetworkLimits {
        milliseconds: 0,
        ..NetworkLimits::DEFAULT
    })
    .unwrap();
    assert_eq!(
        call(&mut denied, r#"{"version":4,"op":"net.yield"}"#)
            .unwrap_err()
            .code,
        "timeout"
    );
}

#[test]
fn drain_stops_listener_admission_but_preserves_accepted_streams() {
    let mut h = host();
    assert_eq!(h.drain_remaining(), None);
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.drain_remaining"}"#)
            .unwrap_err()
            .code,
        "input"
    );
    let (l, port) = listener(&mut h);
    let (other, _) = listener(&mut h);
    let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let stream = integer(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#),
        )
        .unwrap(),
    );
    let drain = request(r#"{"version":4,"op":"net.drain"}"#);
    assert!(h.call(&drain, || Err("cancel before drain")).is_err());
    assert!(!h.is_draining());
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.drain","extra":0}"#)
            .unwrap_err()
            .code,
        "input"
    );
    assert!(!h.is_draining());
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.drain"}"#).unwrap(),
        JsonValue::Int(2)
    );
    assert!(h.is_draining());
    assert_eq!(h.usage(), (0, 1));
    assert_eq!(h.drain_remaining(), Some(1));
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.drain_remaining"}"#).unwrap(),
        JsonValue::Int(1)
    );
    assert!(call(
        &mut h,
        r#"{"version":4,"op":"net.drain_remaining","handle":1}"#
    )
    .is_err());
    assert!(h
        .call(
            &request(r#"{"version":4,"op":"net.drain_remaining"}"#),
            || Err("stop observation")
        )
        .is_err());
    assert_eq!(h.drain_remaining(), Some(1));
    assert!(call(
        &mut h,
        &format!(r#"{{"version":4,"op":"net.port","handle":{other}}}"#)
    )
    .is_err());
    assert!(call(
        &mut h,
        &format!(r#"{{"version":4,"op":"net.port","handle":{l}}}"#)
    )
    .is_err());
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.listen","port":0}"#)
            .unwrap_err()
            .code,
        "draining"
    );
    peer.write_all(b"x").unwrap();
    let received = call(
        &mut h,
        &format!(r#"{{"version":4,"op":"net.read","handle":{stream},"maximum":1}}"#),
    )
    .unwrap();
    assert_ne!(received, JsonValue::Null);
    call(
        &mut h,
        &format!(r#"{{"version":4,"op":"net.write","handle":{stream},"data":"eA=="}}"#),
    )
    .unwrap();
    let mut byte = [0];
    peer.read_exact(&mut byte).unwrap();
    assert_eq!(&byte, b"x");
    assert_eq!(h.begin_drain(), 0);
    h.close_all().unwrap();
    assert_eq!(h.usage(), (0, 0));
    assert_eq!(h.drain_remaining(), Some(0));
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.drain_remaining"}"#).unwrap(),
        JsonValue::Int(0)
    );
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.listen","port":0}"#)
            .unwrap_err()
            .code,
        "draining"
    );
    let rebound = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    drop(rebound);
}

#[test]
fn checked_sovra_can_begin_listener_drain() {
    let mut h = host();
    let (_, port) = listener(&mut h);
    let source = r#"fn main()->std::Result<String,std::Error>{
        let request=std::json_parse("{\"version\":4,\"op\":\"net.drain\"}")?;
        let result=std::host_call(request)?;
        return std::json_stringify(result);
    }"#;
    let out = execute(source, h).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(out.value().payload().unwrap().as_str(), Some("1"));
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
}

#[test]
fn checked_sovra_can_observe_completed_drain() {
    let mut h = host();
    let (_, port) = listener(&mut h);
    let source = r#"fn main()->std::Result<String,std::Error>{
        let drain=std::json_parse("{\"version\":4,\"op\":\"net.drain\"}")?;
        let closed=std::host_call(drain)?;
        let query=std::json_parse("{\"version\":4,\"op\":\"net.drain_remaining\"}")?;
        let remaining=std::host_call(query)?;
        return std::json_stringify(remaining);
    }"#;
    let out = execute(source, h).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(out.value().payload().unwrap().as_str(), Some("0"));
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
}

#[test]
fn timed_drain_is_driven_bounded_and_cannot_be_extended() {
    let mut h = host();
    assert_eq!(h.poll_drain().unwrap_err().code, "input");
    for value in ["-1", "30001", "1.5", "true"] {
        assert!(call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.drain_for","milliseconds":{value}}}"#)
        )
        .is_err());
        assert!(!h.is_draining());
    }
    let (l, port) = listener(&mut h);
    let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let _stream = integer(
        call(
            &mut h,
            &format!(r#"{{"version":4,"op":"net.accept","handle":{l}}}"#),
        )
        .unwrap(),
    );
    assert!(h
        .call(
            &request(r#"{"version":4,"op":"net.drain_for","milliseconds":0}"#),
            || Err("cancel timed drain")
        )
        .is_err());
    assert!(!h.is_draining());
    assert_eq!(h.begin_drain(), 1);
    assert_eq!(h.begin_drain_with_timeout(30000).unwrap(), 0);
    assert!(!h.poll_drain().unwrap());
    assert_eq!(h.begin_drain_with_timeout(0).unwrap(), 0);
    assert_eq!(h.begin_drain_with_timeout(30000).unwrap(), 0);
    assert_eq!(h.drain_remaining(), Some(1));
    assert!(h
        .call(&request(r#"{"version":4,"op":"net.poll_drain"}"#), || Err(
            "cancel force close"
        ))
        .is_err());
    assert_eq!(h.drain_remaining(), Some(1));
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.poll_drain"}"#).unwrap(),
        JsonValue::Bool(true)
    );
    assert_eq!(h.drain_remaining(), Some(0));
    assert!(h.poll_drain().unwrap());
    assert_eq!(peer.read(&mut [0]).unwrap(), 0);
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.listen","port":0}"#)
            .unwrap_err()
            .code,
        "draining"
    );
}

#[test]
fn checked_sovra_can_drive_timed_drain_completion() {
    let mut h = host();
    let (_, port) = listener(&mut h);
    let source = r#"fn main()->std::Result<String,std::Error>{
        let start=std::json_parse("{\"version\":4,\"op\":\"net.drain_for\",\"milliseconds\":0}")?;
        let closed=std::host_call(start)?;
        let poll=std::json_parse("{\"version\":4,\"op\":\"net.poll_drain\"}")?;
        let ready=std::host_call(poll)?;
        return std::json_stringify(ready);
    }"#;
    let out = execute(source, h).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(out.value().payload().unwrap().as_str(), Some("true"));
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
}

#[test]
fn supervisor_stop_is_sticky_thread_safe_and_scope_local_without_implicit_cleanup() {
    let mut h = host();
    let other = host();
    let (_, port) = listener(&mut h);
    let stop = h.stop_handle();
    assert!(!h.stop_requested());
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.stop_requested"}"#).unwrap(),
        JsonValue::Bool(false)
    );
    std::thread::spawn(move || {
        stop.request_stop();
        stop.request_stop();
    })
    .join()
    .unwrap();
    assert!(h.stop_requested());
    assert!(!other.stop_requested());
    assert!(!h.is_draining());
    assert_eq!(h.usage(), (1, 0));
    assert_eq!(
        call(&mut h, r#"{"version":4,"op":"net.stop_requested"}"#).unwrap(),
        JsonValue::Bool(true)
    );
    let stale = h.stop_handle();
    h.begin_drain_with_timeout(0).unwrap();
    assert!(h.poll_drain().unwrap());
    assert!(h.stop_requested());
    drop(h);
    stale.request_stop();
    assert!(!other.stop_requested());
    assert!(!host().stop_requested());
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
}
#[test]
fn stop_observation_preserves_schema_and_fatal_checkpoint_errors() {
    let mut h = host();
    h.stop_handle().request_stop();
    for malformed in [
        r#"{"version":4,"op":"net.stop_requested","handle":1}"#,
        r#"{"version":3,"op":"net.stop_requested"}"#,
    ] {
        assert_eq!(call(&mut h, malformed).unwrap_err().code, "input");
    }
    let duplicate = JsonValue::Object(vec![
        ("version".into(), JsonValue::Int(4)),
        ("op".into(), JsonValue::String("net.stop_requested".into())),
        ("op".into(), JsonValue::String("net.stop_requested".into())),
    ]);
    assert_eq!(
        h.call(&duplicate, || Ok::<_, ()>(()))
            .unwrap()
            .unwrap_err()
            .code,
        "input"
    );
    assert_eq!(
        h.call(
            &request(r#"{"version":4,"op":"net.stop_requested"}"#),
            || Err("fatal")
        )
        .unwrap_err(),
        "fatal"
    );
    assert!(h.stop_requested());
    assert!(!h.is_draining());
}
#[test]
fn checked_sovra_observes_supervisor_stop_without_automatic_drain() {
    for requested in [false, true] {
        let h = host();
        if requested {
            h.stop_handle().request_stop();
        }
        let source = r#"fn main()->std::Result<String,std::Error>{
            let query=std::json_parse("{\"version\":4,\"op\":\"net.stop_requested\"}")?;
            let stopped=std::host_call(query)?;
            return std::json_stringify(stopped);
        }"#;
        let out = execute(source, h).unwrap();
        assert_eq!(out.value().enum_tag(), Some(0));
        assert_eq!(
            out.value().payload().unwrap().as_str(),
            Some(if requested { "true" } else { "false" })
        );
    }
}

fn operator_program(source: &str) -> CompiledGenericPackage {
    let f = Fixture::new(source);
    for (directory, files) in [
        (
            "http-routing",
            &[
                (
                    "sovra.toml",
                    include_str!("../stdlib/http-routing/sovra.toml"),
                ),
                ("main.svr", include_str!("../stdlib/http-routing/main.svr")),
                (
                    "routes.svr",
                    include_str!("../stdlib/http-routing/routes.svr"),
                ),
            ][..],
        ),
        (
            "http-server",
            &[
                (
                    "sovra.toml",
                    include_str!("../stdlib/http-server/sovra.toml"),
                ),
                ("main.svr", include_str!("../stdlib/http-server/main.svr")),
                (
                    "request.svr",
                    include_str!("../stdlib/http-server/request.svr"),
                ),
                (
                    "response.svr",
                    include_str!("../stdlib/http-server/response.svr"),
                ),
            ][..],
        ),
        (
            "http-middleware",
            &[
                (
                    "sovra.toml",
                    include_str!("../stdlib/http-middleware/sovra.toml"),
                ),
                (
                    "main.svr",
                    include_str!("../stdlib/http-middleware/main.svr"),
                ),
                (
                    "middleware.svr",
                    include_str!("../stdlib/http-middleware/middleware.svr"),
                ),
            ][..],
        ),
    ] {
        let path = f.0.join(directory);
        std::fs::create_dir(&path).unwrap();
        for (name, contents) in files {
            std::fs::write(path.join(name), contents).unwrap();
        }
    }
    std::fs::write(
        f.0.join("sovra.toml"),
        include_str!("../examples/http-loopback/app/sovra.toml")
            .replace("../../../stdlib/http-routing", "http-routing")
            .replace("../../../stdlib/http-server", "http-server")
            .replace("../../../stdlib/http-middleware", "http-middleware"),
    )
    .unwrap();
    compile_generic_data_package(
        capture_package_sources(&f.0, PackageCaptureLimits::DEFAULT).unwrap(),
        "main",
        GenericPackageCompilationLimits::DEFAULT,
    )
    .unwrap()
}
fn operator_source(port: u16, grace: u64) -> String {
    let source =
        include_str!("../examples/http-loopback/app/main.svr").replace("47123", &port.to_string());
    let end = source.rfind("fn main()").unwrap();
    format!(
        "{}fn main()->std::Result<Bool,std::Error>{{return serve_until_stopped({grace},2);}}",
        &source[..end]
    )
}
#[test]
fn operator_source_stops_when_idle_without_accepting_a_connection() {
    for already_requested in [true, false] {
        let h = host();
        let stop = h.stop_handle();
        let compiled = operator_program(&operator_source(0, 2000));
        if already_requested {
            stop.request_stop();
        }
        let supervisor = std::thread::spawn(move || {
            if !already_requested {
                std::thread::sleep(Duration::from_millis(20));
            }
            stop.request_stop();
        });
        let out =
            execute_generic_data_package_with_network_host(&compiled, GenericVmPolicy::DEFAULT, h);
        supervisor.join().unwrap();
        let out = out.unwrap();
        assert_eq!(out.value().enum_tag(), Some(0));
        assert_eq!(out.value().payload().unwrap().as_bool(), Some(true));
    }
}

#[test]
fn operator_source_drains_accepted_http_work_or_reports_forced_expiry() {
    for finish in [true, false] {
        let probe = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let mut h = host();
        h.grant_port(port).unwrap();
        let stop = h.stop_handle();
        let source = operator_source(port, if finish { 2000 } else { 200 });
        let compiled = operator_program(&source);
        let peer = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            let mut held = loop {
                match TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
                    Ok(stream) => break stream,
                    Err(_) => {
                        assert!(std::time::Instant::now() < deadline);
                        std::thread::sleep(Duration::from_millis(2));
                    }
                }
            };
            held.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
            held.write_all(format!("POST /echo HTTP/1.1\r\nHost: localhost:{port}\r\nContent-Length: 2\r\nExpect: 100-continue\r\n\r\n{{").as_bytes()).unwrap();
            let mut interim = [0; 25];
            held.read_exact(&mut interim).unwrap();
            assert_eq!(&interim, b"HTTP/1.1 100 Continue\r\n\r\n");
            let mut fast = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            fast.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
            fast.write_all(
                format!("GET /health HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n").as_bytes(),
            )
            .unwrap();
            let mut response = Vec::new();
            fast.read_to_end(&mut response).unwrap();
            assert!(response.starts_with(b"HTTP/1.1 200 "));
            assert!(response.ends_with(b"{\"ok\":true}"));
            stop.request_stop();
            let deadline = std::time::Instant::now() + Duration::from_secs(1);
            loop {
                match TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
                    Err(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => break,
                    Ok(stream) => drop(stream),
                    Err(e) => panic!("unexpected connect error: {e}"),
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "listener did not drain"
                );
                std::thread::sleep(Duration::from_millis(2));
            }
            stop.request_stop();
            if finish {
                held.write_all(b"}").unwrap();
            }
            let mut response = Vec::new();
            held.read_to_end(&mut response).unwrap();
            if finish {
                assert!(response.starts_with(b"HTTP/1.1 200 "));
                assert!(response.ends_with(b"{}"));
            } else {
                assert!(response.is_empty());
            }
        });
        let out =
            execute_generic_data_package_with_network_host(&compiled, GenericVmPolicy::DEFAULT, h);
        peer.join().unwrap();
        let out = out.unwrap();
        assert_eq!(out.value().enum_tag(), Some(0));
        assert_eq!(out.value().payload().unwrap().as_bool(), Some(finish));
        drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
    }
}

#[test]
fn outbound_policy_preserves_existing_streams_during_drain() {
    let peer = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    peer.set_nonblocking(true).unwrap();
    let port = peer.local_addr().unwrap().port();
    let connect = format!(r#"{{"version":4,"op":"net.connect","port":{port}}}"#);
    let mut denied = host();
    denied.grant_port(port).unwrap();
    assert_eq!(call(&mut denied, &connect).unwrap_err().code, "authority");
    assert_eq!(
        peer.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    let policy = format!(
        r#"{{"version":4,"connect_ports":[{port}],"limits":{{"streams":1,"milliseconds":1000}}}}"#
    );
    let DataHostPolicy::Network(mut host) = DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
    else {
        panic!("network policy required")
    };
    assert_eq!(
        call(
            &mut host,
            &format!(r#"{{"version":4,"op":"net.listen","port":{port}}}"#)
        )
        .unwrap_err()
        .code,
        "authority"
    );
    let handle = integer(call(&mut host, &connect).unwrap());
    let (mut remote, _) = peer.accept().unwrap();
    remote
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    assert_eq!(host.usage(), (0, 1));
    assert_eq!(call(&mut host, &connect).unwrap_err().code, "limit");
    assert_eq!(
        peer.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(
        call(
            &mut host,
            &format!(r#"{{"version":4,"op":"http.receive","handle":{handle}}}"#)
        )
        .unwrap_err()
        .code,
        "input"
    );
    host.begin_drain();
    assert_eq!(host.drain_remaining(), Some(1));
    assert_eq!(call(&mut host, &connect).unwrap_err().code, "draining");
    assert_eq!(
        peer.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(
        integer(
            call(
                &mut host,
                &format!(r#"{{"version":4,"op":"net.write","handle":{handle},"data":"eA=="}}"#)
            )
            .unwrap()
        ),
        1
    );
    let mut byte = [0];
    remote.read_exact(&mut byte).unwrap();
    assert_eq!(byte, *b"x");
    call(
        &mut host,
        &format!(r#"{{"version":4,"op":"net.close","handle":{handle}}}"#),
    )
    .unwrap();
    assert_eq!(remote.read(&mut byte).unwrap(), 0);
    assert_eq!(host.usage(), (0, 0));
    assert_eq!(host.drain_remaining(), Some(0));
    assert!(call(
        &mut host,
        &format!(r#"{{"version":4,"op":"net.close","handle":{handle}}}"#)
    )
    .is_err());
}

fn outbound_reader_fixture() -> (NetworkHostV4, i64, TcpStream) {
    outbound_reader_with_limits(HttpExchangeLimits::DEFAULT)
}
fn outbound_reader_with_limits(limits: HttpExchangeLimits) -> (NetworkHostV4, i64, TcpStream) {
    let peer = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = peer.local_addr().unwrap().port();
    let policy =
        format!(r#"{{"version":4,"connect_ports":[{port}],"limits":{{"milliseconds":1000}}}}"#);
    let DataHostPolicy::Network(mut host) = DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
    else {
        panic!("network policy required")
    };
    host.set_http_limits(limits).unwrap();
    let handle = integer(
        call(
            &mut host,
            &format!(r#"{{"version":4,"op":"net.connect","port":{port}}}"#),
        )
        .unwrap(),
    );
    let (remote, _) = peer.accept().unwrap();
    (host, handle, remote)
}
fn client_start(handle: i64) -> String {
    format!(r#"{{"version":4,"op":"http.start_client_response","handle":{handle},"method":"GET"}}"#)
}
fn client_poll(handle: i64) -> String {
    format!(r#"{{"version":4,"op":"http.poll_client_response","handle":{handle}}}"#)
}

#[test]
fn client_response_host_preserves_binary_and_consumes_handle() {
    let (mut host, handle, mut peer) = outbound_reader_fixture();
    assert_eq!(
        call(&mut host, &client_start(handle).replace("GET", "HEAD"))
            .unwrap_err()
            .code,
        "unsupported"
    );
    assert_eq!(host.usage(), (0, 1));
    assert_eq!(
        call(&mut host, &client_start(handle)).unwrap(),
        JsonValue::Null
    );
    assert_eq!(
        call(&mut host, &client_poll(handle)).unwrap(),
        JsonValue::Null
    );
    assert_eq!(
        call(
            &mut host,
            &format!(r#"{{"version":4,"op":"net.read","handle":{handle},"maximum":1}}"#)
        )
        .unwrap_err()
        .code,
        "input"
    );
    peer.write_all(b"HTTP/1.1 201 Created\r\nX-Raw: \xff\r\nContent-Length: 2\r\n\r\n\x00\xff")
        .unwrap();
    let end = std::time::Instant::now() + Duration::from_secs(2);
    let result = loop {
        let value = call(&mut host, &client_poll(handle)).unwrap();
        if value != JsonValue::Null {
            break value;
        }
        assert!(std::time::Instant::now() < end);
    };
    assert_eq!(
        result,
        request(
            r#"{"status":201,"headers":[["X-Raw","/w=="],["Content-Length","Mg=="]],"body":"AP8="}"#
        )
    );
    assert_eq!(host.usage(), (0, 0));
    assert_eq!(
        call(&mut host, &client_poll(handle)).unwrap_err().code,
        "input"
    );
}

#[test]
fn client_response_host_releases_on_budget_cancel_and_close() {
    for mode in 0..4 {
        let (mut host, handle, _peer) = outbound_reader_with_limits(HttpExchangeLimits {
            io_operations: if mode == 0 { 0 } else { 4096 },
            milliseconds: if mode == 3 { 0 } else { 1000 },
            ..HttpExchangeLimits::DEFAULT
        });
        call(&mut host, &client_start(handle)).unwrap();
        match mode {
            0 => assert_eq!(
                call(&mut host, &client_poll(handle)).unwrap_err().code,
                "limit"
            ),
            1 => {
                let mut checks = 0;
                assert_eq!(
                    host.call(&request(&client_poll(handle)), || {
                        checks += 1;
                        if checks == 2 {
                            Err("cancel")
                        } else {
                            Ok(())
                        }
                    })
                    .unwrap_err(),
                    "cancel"
                );
            }
            2 => {
                call(
                    &mut host,
                    &format!(r#"{{"version":4,"op":"net.close","handle":{handle}}}"#),
                )
                .unwrap();
            }
            _ => assert_eq!(
                call(&mut host, &client_poll(handle)).unwrap_err().code,
                "timeout"
            ),
        }
        assert_eq!(host.usage(), (0, 0));
        assert!(call(&mut host, &client_poll(handle)).is_err());
    }
}

#[test]
fn sovra_source_receives_checked_client_response() {
    let (host, handle, mut peer) = outbound_reader_fixture();
    peer.write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 2\r\n\r\n\x00\xff")
        .unwrap();
    let source = r#"
fn call(text:String)->std::Result<std::JsonValue,std::Error>{
    let request=std::json_parse(text)?;return std::host_call(request);
}
fn main()->std::Result<String,std::Error>{
    let started=call("START")?;
    let mut value="null";
    while value == "null" {
        let response=call("POLL")?;
        value=std::json_stringify(response)?;
    }
    return std::Result::<String,std::Error>::Ok(value);
}"#
    .replace("START", &client_start(handle).replace('"', "\\\""))
    .replace("POLL", &client_poll(handle).replace('"', "\\\""));
    let out = execute(&source, host).unwrap();
    assert_eq!(out.value().enum_tag(), Some(0));
    assert_eq!(
        request(out.value().payload().unwrap().as_str().unwrap()),
        request(r#"{"status":202,"headers":[["Content-Length","Mg=="]],"body":"AP8="}"#)
    );
}

#[test]
fn constructed_body_methods_own_short_writes_and_response_under_one_handle() {
    for origin in [None, Some("https://client.example:443")] {
        for accept in [
            None,
            Some("application/json"),
            Some("application/octet-stream"),
            Some("text/plain"),
        ] {
            for (operation, method, length, encoded_length, empty_post) in [
                ("http.get", "GET", "0", "MA==", false),
                ("http.delete", "DELETE", "0", "MA==", false),
                ("http.options", "OPTIONS", "0", "MA==", false),
                ("http.head", "HEAD", "999999", "OTk5OTk5", false),
                ("http.post", "POST", "0", "MA==", false),
                ("http.post", "POST", "0", "MA==", true),
                ("http.put", "PUT", "0", "MA==", false),
                ("http.put", "PUT", "0", "MA==", true),
                ("http.patch", "PATCH", "0", "MA==", false),
                ("http.patch", "PATCH", "0", "MA==", true),
            ] {
                let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
                let port = listener.local_addr().unwrap().port();
                let policy = format!(
                    r#"{{"version":4,"connect_ports":[{port}],"limits":{{"bytes":7,"milliseconds":1000}}}}"#
                );
                let DataHostPolicy::Network(mut host) =
                    DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
                else {
                    panic!()
                };
                if matches!(method, "POST" | "PUT" | "PATCH") {
                    host.set_http_limits(HttpExchangeLimits {
                        request: HttpRequestLimits {
                            body_bytes: if empty_post { 0 } else { 10 },
                            ..HttpRequestLimits::DEFAULT
                        },
                        ..HttpExchangeLimits::DEFAULT
                    })
                    .unwrap();
                }
                let body_field = if empty_post {
                    r#", "body":"""#
                } else if matches!(method, "POST" | "PUT" | "PATCH") {
                    r#", "body":"AAECAwQFBgcI/w==", "content_type":"application/octet-stream""#
                } else {
                    ""
                };
                let accept_field = accept
                    .map(|value| format!(r#", "accept":"{value}""#))
                    .unwrap_or_default();
                let origin_field = origin
                    .map(|value| format!(r#", "origin":"{value}""#))
                    .unwrap_or_default();
                let origin_line = origin
                    .map(|value| format!("Origin: {value}\r\n"))
                    .unwrap_or_default();
                let handle = integer(
            call(
                &mut host,
                &format!(
                    r#"{{"version":4,"op":"{operation}","port":{port},"target":"/health?q=%20"{body_field}{accept_field}{origin_field}}}"#
                ),
            )
            .unwrap(),
        );
                let (mut peer, _) = listener.accept().unwrap();
                peer.set_nonblocking(true).unwrap();
                let framing = if empty_post {
                    "Content-Length: 0\r\nContent-Type: application/octet-stream\r\n"
                } else if matches!(method, "POST" | "PUT" | "PATCH") {
                    "Content-Length: 10\r\nContent-Type: application/octet-stream\r\n"
                } else {
                    ""
                };
                let accept_line = accept
                    .map(|value| format!("Accept: {value}\r\n"))
                    .unwrap_or_default();
                let mut expected = format!("{method} /health?q=%20 HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n{accept_line}{origin_line}{framing}\r\n").into_bytes();
                if matches!(method, "POST" | "PUT" | "PATCH") && !empty_post {
                    expected.extend_from_slice(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 255]);
                }
                let mut received = Vec::new();
                for _ in 0..256 {
                    assert_eq!(
                        call(&mut host, &client_poll(handle)).unwrap(),
                        JsonValue::Null
                    );
                    let mut bytes = [0; 512];
                    match peer.read(&mut bytes) {
                        Ok(n) => received.extend_from_slice(&bytes[..n]),
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(e) => panic!("{e}"),
                    }
                    if received.len() == expected.len() {
                        break;
                    }
                }
                assert_eq!(received, expected);
                assert_eq!(
                    call(
                        &mut host,
                        &format!(
                            r#"{{"version":4,"op":"net.write","handle":{handle},"data":"eA=="}}"#
                        )
                    )
                    .unwrap_err()
                    .code,
                    "input"
                );
                // Accept is advisory: return the opposite representation label.
                let (media, encoded_media) = match accept {
                    Some("application/json") => (
                        "Content-Type: application/octet-stream\r\n",
                        r#",["Content-Type","YXBwbGljYXRpb24vb2N0ZXQtc3RyZWFt"]"#,
                    ),
                    Some(_) => (
                        "Content-Type: application/json\r\n",
                        r#",["Content-Type","YXBwbGljYXRpb24vanNvbg=="]"#,
                    ),
                    None => ("", ""),
                };
                peer.write_all(
                    format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n{media}\r\n")
                        .as_bytes(),
                )
                .unwrap();
                let end = std::time::Instant::now() + Duration::from_secs(2);
                loop {
                    let result = call(&mut host, &client_poll(handle)).unwrap();
                    if result != JsonValue::Null {
                        assert_eq!(
                            result,
                            request(&format!(
                                r#"{{"status":200,"headers":[["Content-Length","{encoded_length}"]{encoded_media}],"body":""}}"#
                            ))
                        );
                        break;
                    }
                    assert!(std::time::Instant::now() < end);
                }
                assert_eq!(host.usage(), (0, 0));
            }
        }
    }
}

#[test]
fn constructed_get_and_head_preflight_refuse_without_connecting() {
    for operation in ["http.get", "http.head", "http.delete", "http.options"] {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let policy = format!(r#"{{"version":4,"connect_ports":[{port}]}}"#);
        let DataHostPolicy::Network(mut allowed) =
            DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
        else {
            panic!()
        };
        for target in [
            "",
            "//other/",
            "http://other/",
            "/x y",
            "/x#fragment",
            "/x\r\nInjected: yes",
            "/λ",
        ] {
            let req = JsonValue::Object(vec![
                ("version".into(), JsonValue::Int(4)),
                ("op".into(), JsonValue::String(operation.into())),
                ("port".into(), JsonValue::Int(port.into())),
                ("target".into(), JsonValue::String(target.into())),
            ]);
            assert_eq!(
                allowed
                    .call(&req, || Ok::<_, ()>(()))
                    .unwrap()
                    .unwrap_err()
                    .code,
                "input"
            );
        }
        let get = format!(r#"{{"version":4,"op":"{operation}","port":{port},"target":"/"}}"#);
        assert_eq!(call(&mut host(), &get).unwrap_err().code, "authority");
        allowed
            .set_http_limits(HttpExchangeLimits {
                io_operations: 0,
                ..HttpExchangeLimits::DEFAULT
            })
            .unwrap();
        assert_eq!(call(&mut allowed, &get).unwrap_err().code, "limit");
        allowed
            .set_http_limits(HttpExchangeLimits {
                milliseconds: 0,
                ..HttpExchangeLimits::DEFAULT
            })
            .unwrap();
        assert_eq!(call(&mut allowed, &get).unwrap_err().code, "timeout");
        allowed
            .set_http_limits(HttpExchangeLimits {
                request: HttpRequestLimits {
                    head_bytes: 1,
                    ..HttpRequestLimits::DEFAULT
                },
                ..HttpExchangeLimits::DEFAULT
            })
            .unwrap();
        assert_eq!(call(&mut allowed, &get).unwrap_err().code, "limit");
        allowed.begin_drain();
        assert_eq!(call(&mut allowed, &get).unwrap_err().code, "draining");
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(allowed.usage(), (0, 0));
    }
}
#[test]
fn constructed_get_and_post_share_poll_budget_and_deadline_across_send_and_receive() {
    for operation in [
        "http.get",
        "http.post",
        "http.put",
        "http.patch",
        "http.delete",
        "http.options",
    ] {
        for deadline_case in [false, true] {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let port = listener.local_addr().unwrap().port();
            let policy = format!(
                r#"{{"version":4,"connect_ports":[{port}],"limits":{{"milliseconds":1000}}}}"#
            );
            let DataHostPolicy::Network(mut host) =
                DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
            else {
                panic!()
            };
            host.set_http_limits(HttpExchangeLimits {
                io_operations: if deadline_case { 4096 } else { 1 },
                milliseconds: 1000,
                ..HttpExchangeLimits::DEFAULT
            })
            .unwrap();
            let body = if matches!(operation, "http.post" | "http.put" | "http.patch") {
                r#", "body":"AA==""#
            } else {
                ""
            };
            let handle = integer(
                call(
                    &mut host,
                    &format!(
                        r#"{{"version":4,"op":"{operation}","port":{port},"target":"/"{body}}}"#
                    ),
                )
                .unwrap(),
            );
            let (mut peer, _) = listener.accept().unwrap();
            assert_eq!(
                call(&mut host, &client_poll(handle)).unwrap(),
                JsonValue::Null
            );
            peer.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
                .unwrap();
            if deadline_case {
                std::thread::sleep(Duration::from_millis(1010));
            }
            assert_eq!(
                call(&mut host, &client_poll(handle)).unwrap_err().code,
                if deadline_case { "timeout" } else { "limit" }
            );
            assert_eq!(host.usage(), (0, 0));
        }
    }
}
#[test]
fn client_trailer_discard_option_is_strict_and_does_not_grant_authority() {
    let mut host = host();
    for op in ["http.get", "http.head"] {
        for value in ["null", "1", "\"true\""] {
            let input = format!(
                r#"{{"version":4,"op":"{op}","port":47123,"target":"/","discard_trailers":{value}}}"#
            );
            assert_eq!(call(&mut host, &input).unwrap_err().code, "input");
        }
    }
    for value in ["true", "false"] {
        let input = format!(
            r#"{{"version":4,"op":"http.get","port":47123,"target":"/","discard_trailers":{value}}}"#
        );
        assert_eq!(call(&mut host, &input).unwrap_err().code, "authority");
    }
    assert_eq!(
        call(
            &mut host,
            r#"{"version":4,"op":"http.head","port":47123,"target":"/","discard_trailers":true}"#
        )
        .unwrap_err()
        .code,
        "input"
    );
    assert_eq!(host.usage(), (0, 0));
}

#[test]
fn post_body_and_target_preflight_refuse_without_connecting() {
    for body_operation in ["http.post", "http.put", "http.patch"] {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let policy = format!(r#"{{"version":4,"connect_ports":[{port}]}}"#);
        let DataHostPolicy::Network(mut host) =
            DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
        else {
            panic!()
        };
        for body in ["null", "1", "\"%%\"", "\"AB==\"", "\"AA=\""] {
            let input = format!(
                r#"{{"version":4,"op":"{body_operation}","port":{port},"target":"/","body":{body}}}"#
            );
            assert!(call(&mut host, &input).is_err());
        }
        let denied = format!(
            r#"{{"version":4,"op":"{body_operation}","port":{port},"target":"/","body":""}}"#
        );
        let mut ungranted = self::host();
        assert_eq!(call(&mut ungranted, &denied).unwrap_err().code, "authority");
        assert_eq!(
            call(&mut host, &denied.replace("\"/\"", "\"//other/\""))
                .unwrap_err()
                .code,
            "input"
        );
        host.set_http_limits(HttpExchangeLimits {
            request: HttpRequestLimits {
                body_bytes: 0,
                ..HttpRequestLimits::DEFAULT
            },
            ..HttpExchangeLimits::DEFAULT
        })
        .unwrap();
        let oversized = denied.replace("\"body\":\"\"", "\"body\":\"AA==\"");
        assert_eq!(call(&mut host, &oversized).unwrap_err().code, "limit");
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        host.begin_drain();
        assert_eq!(call(&mut host, &denied).unwrap_err().code, "draining");
        assert_eq!(host.usage(), (0, 0));
    }
}
#[test]
fn post_content_type_is_a_closed_preflight_choice() {
    for body_operation in ["http.post", "http.put", "http.patch"] {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let policy = format!(r#"{{"version":4,"connect_ports":[{port}]}}"#);
        let DataHostPolicy::Network(mut allowed) =
            DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
        else {
            panic!()
        };
        for value in [
            "null",
            "true",
            "1",
            r#""""#,
            r#""text/plain""#,
            r#""application/json; charset=utf-8""#,
            r#""Application/Json""#,
            r#""Text/Plain""#,
            r#""text/plain; charset=ascii""#,
            r#""text/*""#,
            r#""text/plain,application/json""#,
            r#"" text/plain""#,
            r#""text/plain\r\nHost: other""#,
            r#""application/json\r\nX-Injected: yes""#,
        ] {
            let input = format!(
                r#"{{"version":4,"op":"{body_operation}","port":{port},"target":"/","body":"","content_type":{value}}}"#
            );
            assert_eq!(call(&mut allowed, &input).unwrap_err().code, "input");
        }
        for media in ["application/json", "application/octet-stream"] {
            let input = format!(
                r#"{{"version":4,"op":"{body_operation}","port":{port},"target":"/","body":"","content_type":"{media}"}}"#
            );
            assert_eq!(call(&mut host(), &input).unwrap_err().code, "authority");
        }
        for operation in ["http.get", "http.head", "http.delete", "http.options"] {
            let input = format!(
                r#"{{"version":4,"op":"{operation}","port":{port},"target":"/","content_type":"application/json"}}"#
            );
            assert_eq!(call(&mut allowed, &input).unwrap_err().code, "input");
        }
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(allowed.usage(), (0, 0));
    }
}

#[test]
fn accept_option_is_strict_bounded_and_composes_with_existing_fields() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let policy = format!(r#"{{"version":4,"connect_ports":[{port}]}}"#);
    let DataHostPolicy::Network(mut allowed) =
        DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
    else {
        panic!()
    };
    for op in [
        "http.get",
        "http.head",
        "http.post",
        "http.put",
        "http.patch",
        "http.delete",
        "http.options",
    ] {
        let body = if matches!(
            op,
            "http.get" | "http.head" | "http.delete" | "http.options"
        ) {
            ""
        } else {
            r#", "body":"", "content_type":"application/json""#
        };
        for value in [
            "null",
            "1",
            r#""*/*""#,
            r#""application/json;q=1""#,
            r#""Application/Json""#,
            r#""Text/Plain""#,
            r#""text/plain; charset=utf-8""#,
            r#""text/*""#,
            r#""text/plain,application/json""#,
            r#"" text/plain""#,
            r#""text/plain\r\nHost: other""#,
            r#""application/json\r\nHost: other""#,
        ] {
            let input = format!(
                r#"{{"version":4,"op":"{op}","port":{port},"target":"/"{body},"accept":{value}}}"#
            );
            assert_eq!(call(&mut allowed, &input).unwrap_err().code, "input");
        }
        let valid = format!(
            r#"{{"version":4,"op":"{op}","port":{port},"target":"/"{body},"accept":"application/json"}}"#
        );
        assert_eq!(call(&mut host(), &valid).unwrap_err().code, "authority");
        let mut duplicate = request(&valid);
        if let JsonValue::Object(fields) = &mut duplicate {
            fields.push((
                "accept".into(),
                JsonValue::String("application/json".into()),
            ));
        }
        assert_eq!(
            allowed
                .call(&duplicate, || Ok::<_, ()>(()))
                .unwrap()
                .unwrap_err()
                .code,
            "input"
        );
    }
    let composed = format!(
        r#"{{"version":4,"op":"http.get","port":{port},"target":"/","discard_trailers":true,"accept":"text/plain"}}"#
    );
    assert_eq!(call(&mut host(), &composed).unwrap_err().code, "authority");
    assert_eq!(
        call(
            &mut allowed,
            r#"{"version":4,"op":"net.yield","accept":"application/json"}"#
        )
        .unwrap_err()
        .code,
        "input"
    );
    // The added header must consume generated-head capacity before connecting.
    let base = format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    allowed
        .set_http_limits(HttpExchangeLimits {
            request: HttpRequestLimits {
                head_bytes: base.len(),
                ..HttpRequestLimits::DEFAULT
            },
            ..HttpExchangeLimits::DEFAULT
        })
        .unwrap();
    assert_eq!(call(&mut allowed, &composed).unwrap_err().code, "limit");
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(allowed.usage(), (0, 0));
}

#[test]
fn delete_and_options_refuse_bodies_special_targets_and_extra_options() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let policy = format!(r#"{{"version":4,"connect_ports":[{port}]}}"#);
    let DataHostPolicy::Network(mut allowed) =
        DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
    else {
        panic!()
    };
    for operation in ["http.delete", "http.options"] {
        for extra in [
            r#", "body":"""#,
            r#", "content_type":"application/json""#,
            r#", "discard_trailers":true"#,
        ] {
            let input =
                format!(r#"{{"version":4,"op":"{operation}","port":{port},"target":"/"{extra}}}"#);
            assert_eq!(call(&mut allowed, &input).unwrap_err().code, "input");
        }
        let input = format!(r#"{{"version":4,"op":"{operation}","port":{port},"target":"*"}}"#);
        assert_eq!(call(&mut allowed, &input).unwrap_err().code, "input");
    }
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(allowed.usage(), (0, 0));
}

#[test]
fn utf8_text_requests_preserve_bytes_and_refuse_invalid_or_over_limit_before_connect() {
    for operation in ["http.post", "http.put", "http.patch"] {
        for (encoded, body) in [("", ""), ("zrsNCg==", "λ\r\n")] {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            listener.set_nonblocking(true).unwrap();
            let port = listener.local_addr().unwrap().port();
            let policy =
                format!(r#"{{"version":4,"connect_ports":[{port}],"limits":{{"bytes":7}}}}"#);
            let DataHostPolicy::Network(mut host) =
                DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
            else {
                panic!()
            };
            let input = |body: &str| {
                format!(
                    r#"{{"version":4,"op":"{operation}","port":{port},"target":"/","body":"{body}","content_type":"text/plain; charset=utf-8","accept":"text/plain"}}"#
                )
            };
            assert_eq!(call(&mut host, &input("/w==")).unwrap_err().code, "input");
            host.set_http_limits(HttpExchangeLimits {
                request: HttpRequestLimits {
                    body_bytes: body.len().saturating_sub(1),
                    ..HttpRequestLimits::DEFAULT
                },
                ..HttpExchangeLimits::DEFAULT
            })
            .unwrap();
            if !body.is_empty() {
                assert!(call(&mut host, &input(encoded)).is_err());
            }
            assert_eq!(
                listener.accept().unwrap_err().kind(),
                std::io::ErrorKind::WouldBlock
            );
            assert_eq!(host.usage(), (0, 0));
            host.set_http_limits(HttpExchangeLimits {
                request: HttpRequestLimits {
                    body_bytes: body.len(),
                    ..HttpRequestLimits::DEFAULT
                },
                ..HttpExchangeLimits::DEFAULT
            })
            .unwrap();
            let JsonValue::Int(handle) = call(&mut host, &input(encoded)).unwrap() else {
                panic!()
            };
            let (mut peer, _) = listener.accept().unwrap();
            peer.set_nonblocking(true).unwrap();
            let method = operation
                .strip_prefix("http.")
                .unwrap()
                .to_ascii_uppercase();
            let expected = format!("{method} / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nAccept: text/plain\r\nContent-Length: {}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{body}", body.len());
            let mut received = Vec::new();
            for _ in 0..512 {
                assert_eq!(
                    call(&mut host, &client_poll(handle)).unwrap(),
                    JsonValue::Null
                );
                let mut bytes = [0; 512];
                match peer.read(&mut bytes) {
                    Ok(n) => received.extend_from_slice(&bytes[..n]),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(e) => panic!("{e}"),
                }
                if received.len() == expected.len() {
                    break;
                }
            }
            assert_eq!(received, expected.as_bytes());
            call(
                &mut host,
                &format!(r#"{{"version":4,"op":"net.close","handle":{handle}}}"#),
            )
            .unwrap();
            assert_eq!(host.usage(), (0, 0));
        }
    }
}

#[test]
fn client_origin_is_bounded_and_does_not_grant_authority() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let policy = format!(r#"{{"version":4,"connect_ports":[{port}]}}"#);
    let DataHostPolicy::Network(mut allowed) =
        DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
    else {
        panic!()
    };
    for value in [
        "null",
        "true",
        "1",
        r#""null""#,
        r#""https://client.example/""#,
        r#""https://u@client.example""#,
        r#""https://client.example?q=1""#,
        r#""https://client.example#x""#,
        r#""https://client.example\r\nX: y""#,
    ] {
        let input = format!(
            r#"{{"version":4,"op":"http.get","port":{port},"target":"/","origin":{value}}}"#
        );
        assert_eq!(call(&mut allowed, &input).unwrap_err().code, "input");
    }
    let oversized = format!(
        r#"{{"version":4,"op":"http.get","port":{port},"target":"/","origin":"https://{}"}}"#,
        "a".repeat(257)
    );
    assert_eq!(call(&mut allowed, &oversized).unwrap_err().code, "input");
    let input = format!(
        r#"{{"version":4,"op":"http.get","port":{port},"target":"/","discard_trailers":true,"accept":"text/plain","origin":"https://client.example"}}"#
    );
    assert_eq!(call(&mut host(), &input).unwrap_err().code, "authority");
    let mut duplicate = request(&input);
    if let JsonValue::Object(fields) = &mut duplicate {
        fields.push((
            "origin".into(),
            JsonValue::String("https://client.example".into()),
        ));
    }
    assert_eq!(
        allowed
            .call(&duplicate, || Ok::<_, ()>(()))
            .unwrap()
            .unwrap_err()
            .code,
        "input"
    );
    assert_eq!(
        call(
            &mut allowed,
            r#"{"version":4,"op":"net.yield","origin":"https://client.example"}"#
        )
        .unwrap_err()
        .code,
        "input"
    );
    let base = format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nAccept: text/plain\r\n\r\n");
    allowed
        .set_http_limits(HttpExchangeLimits {
            request: HttpRequestLimits {
                head_bytes: base.len(),
                ..HttpRequestLimits::DEFAULT
            },
            ..HttpExchangeLimits::DEFAULT
        })
        .unwrap();
    assert_eq!(call(&mut allowed, &input).unwrap_err().code, "limit");
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(allowed.usage(), (0, 0));
}

#[test]
fn constructed_origin_client_obeys_actual_server_admission() {
    for (origin, missing, wrong_host, expected) in [
        (Some("https://client.example"), false, false, 200),
        (None, true, false, 200),
        (None, false, false, 403),
        (Some("https://other.example"), true, false, 403),
        (Some("http://client.example"), false, false, 403),
        (Some("https://CLIENT.example"), false, false, 403),
        (Some("https://client.example:443"), false, false, 403),
        (Some("https://client.example"), false, true, 403),
    ] {
        // Reserve a port before configuring the immutable server policy.
        let reservation = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = reservation.local_addr().unwrap().port();
        let authority = if wrong_host {
            "wrong.example".into()
        } else {
            format!("127.0.0.1:{port}")
        };
        let mut server = NetworkHostV4::new(NetworkLimits::DEFAULT).unwrap();
        server.grant_port(port).unwrap();
        server
            .set_http_access(
                HttpAccessPolicy::new(&[&authority], &["https://client.example"], missing).unwrap(),
            )
            .unwrap();
        drop(reservation);
        let listener = integer(
            call(
                &mut server,
                &format!(r#"{{"version":4,"op":"net.listen","port":{port}}}"#),
            )
            .unwrap(),
        );
        let policy = format!(r#"{{"version":4,"connect_ports":[{port}]}}"#);
        let DataHostPolicy::Network(mut client) =
            DataHostPolicy::from_policy(policy.as_bytes()).unwrap()
        else {
            panic!()
        };
        let origin = origin
            .map(|value| format!(r#", "origin":"{value}""#))
            .unwrap_or_default();
        let handle = integer(
            call(
                &mut client,
                &format!(
                    r#"{{"version":4,"op":"http.get","port":{port},"target":"/health"{origin}}}"#
                ),
            )
            .unwrap(),
        );
        let stream = integer(
            call(
                &mut server,
                &format!(r#"{{"version":4,"op":"net.accept","handle":{listener}}}"#),
            )
            .unwrap(),
        );
        let worker = std::thread::spawn(move || {
            let result = call(
                &mut server,
                &format!(r#"{{"version":4,"op":"http.receive","handle":{stream}}}"#),
            );
            if expected == 200 {
                assert!(result.is_ok(), "{result:?}");
                call(&mut server, &format!(r#"{{"version":4,"op":"http.respond","handle":{stream},"status":200,"headers":[],"body":"b2s="}}"#)).unwrap();
            } else {
                assert_eq!(result.unwrap_err().code, "authority");
                assert_eq!(server.usage(), (1, 0));
            }
            server.close_all().unwrap();
            assert_eq!(server.usage(), (0, 0));
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            let response = call(&mut client, &client_poll(handle)).unwrap();
            if response != JsonValue::Null {
                let JsonValue::Object(fields) = response else {
                    panic!()
                };
                assert!(fields.contains(&("status".into(), JsonValue::Int(expected))));
                if expected == 200 {
                    assert!(fields.contains(&("body".into(), JsonValue::String("b2s=".into()))));
                }
                break;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        worker.join().unwrap();
        assert_eq!(client.usage(), (0, 0));
    }
}
