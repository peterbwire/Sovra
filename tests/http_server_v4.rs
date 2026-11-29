//! Independent Python HTTP client against actual Sovra CLI and native handlers.
#![cfg(all(
    target_os = "linux",
    any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")
))]
use std::{
    net::{Ipv4Addr, TcpListener},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};
struct Fixture {
    root: PathBuf,
    port: u16,
}
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "svr http server {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(root.join("app")).unwrap();
        let probe = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        std::fs::write(
            root.join("app/sovra.toml"),
            include_str!("../examples/http-loopback/app/sovra.toml"),
        )
        .unwrap();
        std::fs::write(
            root.join("app/main.svr"),
            include_str!("../examples/http-loopback/app/main.svr")
                .replace("47123", &port.to_string())
                .replace("serve(13)", "serve(15)"),
        )
        .unwrap();
        std::fs::write(
            root.join("policy.json"),
            include_str!("../examples/http-loopback/policy.json")
                .replace("47123", &port.to_string()),
        )
        .unwrap();
        Self { root, port }
    }
    fn cli(&self, action: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_svr"));
        command.arg(action).arg("--experimental-generics");
        if action != "lock" {
            command.arg("--experimental-data");
        }
        command
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
struct Process(Option<Child>);
impl Drop for Process {
    fn drop(&mut self) {
        if let Some(child) = self.0.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
fn client_and_wait(mut server: Command, port: u16) {
    let mut process = Process(Some(
        server
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    ));
    let script = r#"
import http.client,json,sys,time,socket
port=int(sys.argv[1]);deadline=time.monotonic()+8
cases=[('GET','/health',None,200,{'ok':True}),('HEAD','/health',None,200,None),('POST','/echo','{"n":7,"message":"λ😀"}'.encode('utf-8'),200,{'n':7,'message':'λ😀'}),('POST','/echo',[b'{"chunked":"', 'λ😀'.encode('utf-8')[:1], 'λ😀'.encode('utf-8')[1:], b'"}'],200,{'chunked':'λ😀'}),('POST','/echo',{'trailers':'{"trailers":"λ😀"}'.encode('utf-8')},200,{'trailers':'λ😀'}),('POST','/echo',{'expect':'100-continue','payload':b'{"continue":true}'},200,{'continue':True}),('POST','/echo',{'expect':'unrecognized','payload':b'{"never":true}'},417,None),('POST','/echo',{'access':'origin','payload':b'{"never":true}'},403,None),('POST','/echo',{'access':'host','payload':b'{"never":true}'},403,None),('DELETE','/health',{'access':'method','payload':b'{"never":true}'},403,None),('POST','/health?x=1',{'access':'target','payload':b'{"never":true}'},403,None),('GET','/missing',None,404,{'error':'not_found'}),('GET','/failure',None,500,{'error':'handler'})]
slow=None
for index,(method,target,body,status,expected) in enumerate(cases):
 if index in (0,1):
  while True:
   try:slow=socket.create_connection(('127.0.0.1',port),timeout=3);break
   except ConnectionRefusedError:
    if time.monotonic()>deadline:raise
    time.sleep(.02)
  if index==0:slow.sendall(b'G')
  else:slow.sendall(('POST /echo HTTP/1.1\r\nHost: 127.0.0.1:%d\r\nContent-Length: 2\r\n\r\n'%port).encode('ascii'))
 while True:
  connection=http.client.HTTPConnection('127.0.0.1',port,timeout=3)
  try:
   if isinstance(body,dict) and 'access' in body:
    connection.putrequest(method,target,skip_host=True)
    connection.putheader('Host','evil.test' if body['access']=='host' else '127.0.0.1:%d'%port)
    connection.putheader('Origin','https://evil.example' if body['access']=='origin' else 'https://client.example')
    connection.putheader('Content-Length',str(len(body['payload'])))
    connection.putheader('Expect','100-continue')
    connection.endheaders()
   elif isinstance(body,dict) and 'expect' in body:
    payload=body['payload']
    connection.putrequest(method,target)
    connection.putheader('Content-Length',str(len(payload)))
    connection.putheader('Expect',body['expect'])
    connection.endheaders()
    if body['expect']=='100-continue':
     interim=connection.sock.makefile('rb')
     assert interim.readline(128)==b'HTTP/1.1 100 Continue\r\n'
     assert interim.readline(128)==b'\r\n'
     interim.close()
     connection.send(payload)
   elif isinstance(body,dict):
    payload=body['trailers']
    connection.putrequest(method,target)
    connection.putheader('Transfer-Encoding','chunked')
    connection.putheader('Trailer','X-Trace, Content-Digest')
    connection.endheaders()
    connection.send(('%x\r\n'%len(payload)).encode('ascii')+payload+b'\r\n0\r\nX-Trace: ignored\r\nContent-Digest: not-verified\r\n\r\n')
   else:connection.request(method,target,body=body,encode_chunked=True,headers={'Origin':'https://client.example'} if target=='/health' else {})
   break
  except ConnectionRefusedError:
   connection.close()
   if index or time.monotonic()>deadline:raise
   time.sleep(.02)
 response=connection.getresponse();assert response.status==status,(target,response.status)
 if status not in (403,417):assert response.getheader('Content-Type')=='application/json'
 assert response.getheader('Connection')=='close'
 data=response.read()
 if status in (403,417):assert data==b'' and response.getheader('Content-Length')=='0'
 elif method=='HEAD':assert data==b'' and int(response.getheader('Content-Length'))==len(b'{"ok":true}')
 else:assert int(response.getheader('Content-Length'))==len(data) and json.loads(data)==expected,(target,data)
 connection.close()
 if index in (0,1):
  if index==0:slow.sendall(('ET /health HTTP/1.1\r\nHost: 127.0.0.1:%d\r\n\r\n'%port).encode('ascii'))
  else:slow.sendall(b'{}')
  delayed=http.client.HTTPResponse(slow);delayed.begin();assert delayed.status==200
  assert json.loads(delayed.read())==({'ok':True} if index==0 else {})
  delayed.close();slow.close()
print('Independent HTTP client: GET/HEAD, fixed/chunked/trailer JSON, 100-continue, early 417, 404, handler 500 and close framing passed')
"#;
    let client = Command::new("python3")
        .arg("-c")
        .arg(script)
        .arg(port.to_string())
        .output()
        .unwrap();
    if !client.status.success() {
        let _ = process.0.as_mut().unwrap().kill();
        let server = process.0.take().unwrap().wait_with_output().unwrap();
        panic!(
            "client: {}\nserver: {}",
            String::from_utf8_lossy(&client.stderr),
            String::from_utf8_lossy(&server.stderr)
        );
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while process.0.as_mut().unwrap().try_wait().unwrap().is_none() {
        assert!(
            Instant::now() < deadline,
            "Sovra server did not exit after bounded request count"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = process.0.take().unwrap().wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rebound = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    drop(rebound);
}
#[test]
fn sovra_cli_dispatches_http_json_routes_and_handler_failures() {
    let f = Fixture::new();
    assert!(f
        .cli("lock")
        .arg(f.root.join("app"))
        .output()
        .unwrap()
        .status
        .success());
    let checked = f
        .cli("check")
        .arg("--locked")
        .arg(f.root.join("app"))
        .output()
        .unwrap();
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let mut server = f.cli("run");
    server
        .arg("--locked")
        .arg("--host-policy")
        .arg(f.root.join("policy.json"))
        .arg(f.root.join("app"));
    client_and_wait(server, f.port);
}
#[test]
fn native_http_handlers_run_without_project_or_node() {
    let f = Fixture::new();
    assert!(f
        .cli("lock")
        .arg(f.root.join("app"))
        .output()
        .unwrap()
        .status
        .success());
    let exe = f.root.join("http-server");
    let built = f
        .cli("build")
        .arg("--locked")
        .arg("--emit")
        .arg("exe")
        .arg("--output")
        .arg(&exe)
        .arg(f.root.join("app"))
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    std::fs::remove_dir_all(f.root.join("app")).unwrap();
    let mut server = Command::new(exe);
    server
        .arg("--host-policy")
        .arg(f.root.join("policy.json"))
        .env_clear()
        .env("PATH", "/nonexistent")
        .current_dir(&f.root);
    client_and_wait(server, f.port);
}

fn shutdown_fixture() -> Fixture {
    let f = Fixture::new();
    let policy_path = f.root.join("policy.json");
    let policy = std::fs::read_to_string(&policy_path)
        .unwrap()
        .replace("\"io_operations\": 512", "\"io_operations\": 4096")
        .replace("\"milliseconds\": 5000", "\"milliseconds\": 30000");
    std::fs::write(policy_path, policy).unwrap();
    let path = f.root.join("app/main.svr");
    let source = std::fs::read_to_string(&path).unwrap();
    let start = source.rfind("fn main()").unwrap();
    let source = format!("{}fn main() {{ let result=serve_with_grace(2, 2000); match result {{ std::Result::Ok(done)=>{{}},std::Result::Err(error)=>{{let failed=1/0;}} }} }}", &source[..start]);
    std::fs::write(path, source).unwrap();
    assert!(f
        .cli("lock")
        .arg(f.root.join("app"))
        .output()
        .unwrap()
        .status
        .success());
    f
}
fn shutdown_client(mut server: Command, port: u16, finish: bool) {
    let mut process = Process(Some(
        server
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    ));
    let script = r#"
import socket,http.client,json,sys,time
port=int(sys.argv[1]);finish=sys.argv[2]=='yes';deadline=time.monotonic()+8
while True:
 try:slow=socket.create_connection(('127.0.0.1',port),timeout=4);break
 except ConnectionRefusedError:
  if time.monotonic()>deadline:raise
  time.sleep(.02)
slow.sendall(('POST /echo HTTP/1.1\r\nHost: 127.0.0.1:'+str(port)+'\r\nContent-Length: 2\r\n\r\n{').encode('ascii'))
fast=http.client.HTTPConnection('127.0.0.1',port,timeout=3)
fast.request('GET','/health');r=fast.getresponse();assert r.status==200;assert json.loads(r.read())=={'ok':True};fast.close()
try:
 extra=socket.create_connection(('127.0.0.1',port),timeout=.5);extra.close();raise AssertionError('listener remained open during drain')
except ConnectionRefusedError:pass
if finish:slow.sendall(b'}')
wire=b''
while True:
 part=slow.recv(4096)
 if not part:break
 wire+=part
slow.close()
if finish:
 assert wire.startswith(b'HTTP/1.1 200 OK\r\n'),wire
 head,body=wire.split(b'\r\n\r\n',1);assert json.loads(body)=={}
else:assert wire==b'',wire
"#;
    let client = Command::new("python3")
        .args([
            "-c",
            script,
            &port.to_string(),
            if finish { "yes" } else { "no" },
        ])
        .output()
        .unwrap();
    if !client.status.success() {
        let _ = process.0.as_mut().unwrap().kill();
        let output = process.0.take().unwrap().wait_with_output().unwrap();
        panic!(
            "client: {} server: {}",
            String::from_utf8_lossy(&client.stderr),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while process.0.as_mut().unwrap().try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "draining server did not exit");
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = process.0.take().unwrap().wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
}
#[test]
fn cli_drives_graceful_completion_and_forced_shutdown() {
    let f = shutdown_fixture();
    for finish in [true, false] {
        let mut server = f.cli("run");
        server
            .arg("--locked")
            .arg("--host-policy")
            .arg(f.root.join("policy.json"))
            .arg(f.root.join("app"));
        shutdown_client(server, f.port, finish);
    }
}
#[test]
fn native_drives_shutdown_without_project_or_node() {
    let f = shutdown_fixture();
    let exe = f.root.join("shutdown-server");
    let output = f
        .cli("build")
        .arg("--locked")
        .args(["--emit", "exe", "--output"])
        .arg(&exe)
        .arg(f.root.join("app"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::remove_dir_all(f.root.join("app")).unwrap();
    for finish in [true, false] {
        let mut server = Command::new(&exe);
        server
            .arg("--host-policy")
            .arg(f.root.join("policy.json"))
            .env_clear()
            .env("PATH", "/nonexistent")
            .current_dir(&f.root);
        shutdown_client(server, f.port, finish);
    }
}

#[test]
fn shutdown_rejects_invalid_configuration_before_binding() {
    let f = Fixture::new();
    // If listen is attempted first, the occupied granted port produces a host
    // error instead of the required application configuration error.
    let _occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, f.port)).unwrap();
    let path = f.root.join("app/main.svr");
    let source = std::fs::read_to_string(&path).unwrap();
    let start = source.rfind("fn main()").unwrap();
    let mut main = String::from("fn main() {");
    for (count, grace) in [
        ("(0 - 1)", "30000"),
        ("0", "30000"),
        ("1", "(0 - 1)"),
        ("1", "30001"),
    ] {
        main.push_str(&format!(
            "let result=serve_with_grace({count},{grace}); match result {{ std::Result::Ok(done)=>{{let failed=1/0;}}, std::Result::Err(error)=>{{if error.code != \"input\" {{let failed=1/0;}}}} }}"
        ));
    }
    for capacity in ["(0 - 1)", "0", "9"] {
        main.push_str(&format!(
            "let result=serve_with_capacity(1,30000,{capacity}); match result {{ std::Result::Ok(done)=>{{let failed=1/0;}}, std::Result::Err(error)=>{{if error.code != \"input\" {{let failed=1/0;}}}} }}"
        ));
    }
    main.push('}');
    std::fs::write(&path, format!("{}{}", &source[..start], main)).unwrap();
    assert!(f
        .cli("lock")
        .arg(f.root.join("app"))
        .output()
        .unwrap()
        .status
        .success());
    let output = f
        .cli("run")
        .arg("--locked")
        .arg("--host-policy")
        .arg(f.root.join("policy.json"))
        .arg(f.root.join("app"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
}

fn pool_fixture(capacity: usize) -> Fixture {
    let f = shutdown_fixture();
    let path = f.root.join("app/main.svr");
    let source = std::fs::read_to_string(&path).unwrap().replace(
        "serve_with_grace(2, 2000)",
        &format!("serve_with_capacity({capacity}, 2000, {capacity})"),
    );
    std::fs::write(path, source).unwrap();
    let path = f.root.join("policy.json");
    let policy = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\"streams\": 2", "\"streams\": 8");
    std::fs::write(path, policy).unwrap();
    assert!(f
        .cli("lock")
        .arg(f.root.join("app"))
        .output()
        .unwrap()
        .status
        .success());
    f
}
fn pool_client(mut server: Command, port: u16, capacity: usize, finish: bool, single_stream: bool) {
    let mut process = Process(Some(
        server
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    ));
    let script = r#"
import http.client,json,socket,sys,time
port,capacity,finish,single_stream=map(int,sys.argv[1:]);deadline=time.monotonic()+8
if single_stream:
 while True:
  try:held=socket.create_connection(('127.0.0.1',port),timeout=4);break
  except ConnectionRefusedError:
   if time.monotonic()>deadline:raise
   time.sleep(.02)
 held.sendall(('POST /echo HTTP/1.1\r\nHost: 127.0.0.1:%d\r\nContent-Length: 2\r\nExpect: 100-continue\r\n\r\n'%port).encode('ascii'))
 interim=held.makefile('rb');assert interim.readline(128)==b'HTTP/1.1 100 Continue\r\n'
 assert interim.readline(128)==b'\r\n';interim.close()
 queued=socket.create_connection(('127.0.0.1',port),timeout=4)
 queued.sendall(('GET /health HTTP/1.1\r\nHost: 127.0.0.1:%d\r\n\r\n'%port).encode('ascii'))
 queued.settimeout(.1)
 try:
  queued.recv(1)
  raise AssertionError('policy admitted or discarded queued connection while stream occupied')
 except socket.timeout:pass
 queued.settimeout(4)
 held.sendall(b'{}');response=http.client.HTTPResponse(held);response.begin()
 assert response.status==200;assert json.loads(response.read())=={};response.close();held.close()
 response=http.client.HTTPResponse(queued);response.begin()
 assert response.status==200;assert json.loads(response.read())=={'ok':True};response.close();queued.close()
 for index in range(capacity-2):
  connection=http.client.HTTPConnection('127.0.0.1',port,timeout=4)
  connection.request('GET','/health');response=connection.getresponse()
  assert response.status==200;assert json.loads(response.read())=={'ok':True};connection.close()
 sys.exit(0)
peers=[]
for index in range(capacity-1):
 while True:
  try:s=socket.create_connection(('127.0.0.1',port),timeout=4);break
  except ConnectionRefusedError:
   if time.monotonic()>deadline:raise
   time.sleep(.02)
 s.sendall(('POST /echo HTTP/1.1\r\nHost: 127.0.0.1:%d\r\nContent-Length: 2\r\n\r\n{'%port).encode('ascii'))
 peers.append(s)
while True:
 fast=http.client.HTTPConnection('127.0.0.1',port,timeout=4)
 try:fast.request('GET','/health');break
 except ConnectionRefusedError:
  fast.close()
  if time.monotonic()>deadline:raise
  time.sleep(.02)
r=fast.getresponse();assert r.status==200;assert json.loads(r.read())=={'ok':True};fast.close()
for s in peers:
 if finish:s.sendall(b'}')
for s in peers:
 if finish:
  response=http.client.HTTPResponse(s);response.begin();assert response.status==200
  assert json.loads(response.read())=={};response.close()
 else:assert s.recv(1)==b''
 s.close()
"#;
    let output = Command::new("python3")
        .args([
            "-c",
            script,
            &port.to_string(),
            &capacity.to_string(),
            if finish { "1" } else { "0" },
            if single_stream { "1" } else { "0" },
        ])
        .output()
        .unwrap();
    if !output.status.success() {
        let child = process.0.as_mut().unwrap();
        let _ = child.kill();
        let server = process.0.take().unwrap().wait_with_output().unwrap();
        panic!(
            "client: {} server: {}",
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&server.stderr)
        );
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while process.0.as_mut().unwrap().try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "pool shutdown did not finish");
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = process.0.take().unwrap().wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
}
#[test]
fn cli_runs_bounded_one_and_eight_slot_pools() {
    for capacity in [1, 8] {
        let f = pool_fixture(capacity);
        for finish in [true, false] {
            let mut server = f.cli("run");
            server
                .arg("--locked")
                .arg("--host-policy")
                .arg(f.root.join("policy.json"))
                .arg(f.root.join("app"));
            pool_client(server, f.port, capacity, finish, false);
        }
    }
    let f = pool_fixture(8);
    narrow_pool_policy(&f);
    let mut server = f.cli("run");
    server
        .arg("--locked")
        .arg("--host-policy")
        .arg(f.root.join("policy.json"))
        .arg(f.root.join("app"));
    pool_client(server, f.port, 8, true, true);
}
#[test]
fn native_eight_slot_pool_completes_and_forces_cleanup_without_project_or_node() {
    let f = pool_fixture(8);
    let exe = f.root.join("pool-server");
    let output = f
        .cli("build")
        .arg("--locked")
        .args(["--emit", "exe", "--output"])
        .arg(&exe)
        .arg(f.root.join("app"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::remove_dir_all(f.root.join("app")).unwrap();
    for finish in [true, false] {
        let mut server = Command::new(&exe);
        server
            .arg("--host-policy")
            .arg(f.root.join("policy.json"))
            .env_clear()
            .env("PATH", "/nonexistent")
            .current_dir(&f.root);
        pool_client(server, f.port, 8, finish, false);
    }
    narrow_pool_policy(&f);
    let mut server = Command::new(&exe);
    server
        .arg("--host-policy")
        .arg(f.root.join("policy.json"))
        .env_clear()
        .env("PATH", "/nonexistent")
        .current_dir(&f.root);
    pool_client(server, f.port, 8, true, true);
}
fn narrow_pool_policy(f: &Fixture) {
    let path = f.root.join("policy.json");
    let policy = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\"streams\": 8", "\"streams\": 1");
    std::fs::write(path, policy).unwrap();
}
