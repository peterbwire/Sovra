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
        let routing = root.join("http-routing");
        std::fs::create_dir(&routing).unwrap();
        for (name, source) in [
            (
                "sovra.toml",
                include_str!("../stdlib/http-routing/sovra.toml"),
            ),
            ("main.svr", include_str!("../stdlib/http-routing/main.svr")),
            (
                "routes.svr",
                include_str!("../stdlib/http-routing/routes.svr"),
            ),
        ] {
            std::fs::write(routing.join(name), source).unwrap();
        }
        let readers = root.join("http-server-library");
        std::fs::create_dir(&readers).unwrap();
        for (name, source) in [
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
        ] {
            std::fs::write(readers.join(name), source).unwrap();
        }
        let middleware = root.join("http-middleware");
        std::fs::create_dir(&middleware).unwrap();
        std::fs::write(
            middleware.join("sovra.toml"),
            include_str!("../stdlib/http-middleware/sovra.toml")
                .replace("../http-server", "../http-server-library"),
        )
        .unwrap();
        std::fs::write(
            middleware.join("main.svr"),
            include_str!("../stdlib/http-middleware/main.svr"),
        )
        .unwrap();
        std::fs::write(
            middleware.join("middleware.svr"),
            include_str!("../stdlib/http-middleware/middleware.svr"),
        )
        .unwrap();
        let probe = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        std::fs::write(
            root.join("app/sovra.toml"),
            include_str!("../examples/http-loopback/app/sovra.toml")
                .replace("../../../stdlib/http-routing", "../http-routing")
                .replace("../../../stdlib/http-server", "../http-server-library")
                .replace("../../../stdlib/http-middleware", "../http-middleware"),
        )
        .unwrap();
        std::fs::write(
            root.join("app/main.svr"),
            include_str!("../examples/http-loopback/app/main.svr")
                .replace("47123", &port.to_string())
                .replace("serve(13)", "serve(46)"),
        )
        .unwrap();
        std::fs::write(
            root.join("policy.json"),
            include_str!("../examples/http-loopback/policy.json")
                .replace("47123", &port.to_string())
                .replace("\"/query\",", &format!("\"/query\", \"/query?name=a+b&x=%26%3D\", \"/query?u=%CE%BB\", \"/query?bad=%C0%AF\", \"/query?bad=%FF\", \"/query?{}\",", ("x=&".repeat(32) + "x="))),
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
cases += [('POST','/echo',('"' + 'λ'*511 + '"').encode('utf-8'),200,'λ'*511),('POST','/echo',b'{'*1025,413,{'error':'payload_too_large'}),('POST','/echo',b'{',500,{'error':'handler'})]
for fields,payload,status,expected in [
 ([('cOnTeNt-TyPe','application/json')],b'{"strict":true}',200,{'strict':True}),
 ([],b'{',415,{'error':'unsupported_media_type'}),
 ([('Content-Type','text/plain')],b'{',415,{'error':'unsupported_media_type'}),
 ([('Content-Type','application/json'),('content-type','application/json')],b'{}',400,{'error':'ambiguous_content_type'}),
 ([('Content-Type','Application/JSON')],b'{}',415,{'error':'unsupported_media_type'}),
 ([('Content-Type','application/json; charset=utf-8')],b'{}',415,{'error':'unsupported_media_type'}),
 ([('Content-Type','application/json')],b'{',500,{'error':'handler'}),
 ([],b'{'*1025,413,{'error':'payload_too_large'})]:
 cases.append(('POST','/json',{'media':fields,'payload':payload},status,expected))
for fields,payload,status,expected in [
 ([('Content-Type','Application/JSON')],b'{}',200,{}),
 ([('Content-Type','application/json ; Charset="UTF-8"')],b'{"media":true}',200,{'media':True}),
 ([('Content-Type','application/json;charset=latin1')],b'{',415,{'error':'unsupported_media_type'}),
 ([('Content-Type','application/json'),('content-type','Application/JSON')],b'{'*1025,413,{'error':'payload_too_large'}),
 ([('Content-Type','Application/JSON')],('\"'+'λ'*511+'\"').encode('utf-8'),200,'λ'*511),
 ([('Content-Type','application/json;charset=utf-8;charset=utf-8')],b'{}',415,{'error':'unsupported_media_type'}),
 ([('Content-Type','application/json'),('content-type','Application/JSON')],b'{}',400,{'error':'ambiguous_content_type'}),
 ([],b'{',415,{'error':'unsupported_media_type'}),
 ([('Content-Type','Application/JSON')],b'{',500,{'error':'handler'}),
 ([],b'{'*1025,413,{'error':'payload_too_large'}),
 ([('Content-Type','application/json'+' '*226+';charset=utf-8')],b'{}',200,{}),
 ([('Content-Type','application/json'+' '*227+';charset=utf-8')],b'{}',415,{'error':'unsupported_media_type'})]:
 cases.append(('POST','/json-media',{'media':fields,'payload':payload},status,expected))
cases += [('GET','/query',None,200,[]),('GET','/query?tag=one&tag=two',None,200,[['tag','one'],['tag','two']]),('GET','/query?name=a+b&x=%26%3D',None,200,[['name','a b'],['x','&=']]),('GET','/query?u=%CE%BB',None,200,[['u','λ']]),('GET','/query?u=%ce%bb',None,403,None),('GET','/query?bad=%C0%AF',None,400,{'error':'invalid_query'}),('GET','/query?bad=%FF',None,400,{'error':'invalid_query'}),('GET','/query?'+'x=&'*32+'x=',None,414,{'error':'query_limit'})]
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
   elif isinstance(body,dict) and 'media' in body:
    connection.putrequest(method,target)
    connection.putheader('Content-Length',str(len(body['payload'])))
    for name,value in body['media']:connection.putheader(name,value)
    connection.endheaders(body['payload'])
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
    // The executable must also run without its local routing dependency source.
    std::fs::remove_dir_all(f.root.join("http-routing")).unwrap();
    std::fs::remove_dir_all(f.root.join("http-server-library")).unwrap();
    std::fs::remove_dir_all(f.root.join("http-middleware")).unwrap();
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

fn signal_fixture() -> Fixture {
    let f = shutdown_fixture();
    let path = f.root.join("app/main.svr");
    let source = std::fs::read_to_string(&path)
        .unwrap()
        .replace("serve_with_grace(2, 2000)", "serve_until_stopped(2000, 2)");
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
fn signal_client(mut server: Command, port: u16, signal: i32, mode: &str) {
    use std::os::unix::process::ExitStatusExt;
    let mut process = Process(Some(
        server
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    ));
    let pid = process.0.as_ref().unwrap().id();
    let script = r#"
import os,sys,socket,time,http.client,json
pid,port,number=map(int,sys.argv[1:4]);mode=sys.argv[4];deadline=time.monotonic()+8
# Observe the child's listening descriptor without making a dummy connection.
while True:
 inodes=set()
 for name in os.listdir('/proc/%d/fd'%pid):
  try:link=os.readlink('/proc/%d/fd/%s'%(pid,name))
  except FileNotFoundError:continue
  if link.startswith('socket:['):inodes.add(link[8:-1])
 ready=False
 for line in open('/proc/%d/net/tcp'%pid).readlines()[1:]:
  fields=line.split()
  if fields[3]=='0A' and int(fields[1].split(':')[1],16)==port and fields[9] in inodes:ready=True
 if ready:break
 assert time.monotonic()<deadline,'listener readiness timeout'
 time.sleep(.005)
if mode in ('idle','default'):
 os.kill(pid,number);sys.exit(0)
held=socket.create_connection(('127.0.0.1',port),timeout=4)
held.sendall(('POST /echo HTTP/1.1\r\nHost: 127.0.0.1:%d\r\nContent-Length: 2\r\nExpect: 100-continue\r\n\r\n{'%port).encode('ascii'))
interim=held.makefile('rb');assert interim.readline(128)==b'HTTP/1.1 100 Continue\r\n';assert interim.readline(128)==b'\r\n';interim.close()
fast=http.client.HTTPConnection('127.0.0.1',port,timeout=4);fast.request('GET','/health')
r=fast.getresponse();assert r.status==200;assert json.loads(r.read())=={'ok':True};fast.close()
os.kill(pid,number);deadline=time.monotonic()+1
while True:
 try:s=socket.create_connection(('127.0.0.1',port),timeout=.1);s.close()
 except ConnectionRefusedError:break
 assert time.monotonic()<deadline,'listener remained open after signal'
 time.sleep(.005)
os.kill(pid,number) # Must neither restart grace nor select default hard termination.
if mode=='graceful':held.sendall(b'}')
wire=b''
while True:
 part=held.recv(4096)
 if not part:break
 wire+=part
held.close()
if mode=='graceful':
 assert wire.startswith(b'HTTP/1.1 200 ');assert json.loads(wire.split(b'\r\n\r\n',1)[1])=={}
else:assert wire==b''
"#;
    let client = Command::new("python3")
        .args([
            "-c",
            script,
            &pid.to_string(),
            &port.to_string(),
            &signal.to_string(),
            mode,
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
        assert!(Instant::now() < deadline, "signal server did not finish");
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = process.0.take().unwrap().wait_with_output().unwrap();
    if mode == "default" {
        assert_eq!(output.status.signal(), Some(signal));
    } else {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(output.stdout.is_empty());
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
}
#[test]
fn cli_explicit_signals_drive_idle_graceful_and_forced_stop() {
    let f = signal_fixture();
    for (signal, mode) in [
        (15, "default"),
        (2, "idle"),
        (15, "idle"),
        (2, "graceful"),
        (15, "forced"),
    ] {
        let mut server = f.cli("run");
        server
            .arg("--locked")
            .arg("--host-policy")
            .arg(f.root.join("policy.json"));
        if mode != "default" {
            server.arg("--stop-on-signal");
        }
        server.arg(f.root.join("app"));
        signal_client(server, f.port, signal, mode);
    }
    let v3 = f.root.join("v3.json");
    std::fs::write(&v3, r#"{"version":3}"#).unwrap();
    let refused = f
        .cli("run")
        .arg("--stop-on-signal")
        .arg("--host-policy")
        .arg(&v3)
        .arg(f.root.join("app"))
        .output()
        .unwrap();
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("version-four network policy"));
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, f.port)).unwrap());
    for flags in [
        vec!["--stop-on-signal"],
        vec!["--stop-on-signal", "--stop-on-signal"],
    ] {
        let output = f
            .cli("run")
            .args(flags)
            .arg(f.root.join("app"))
            .output()
            .unwrap();
        assert!(!output.status.success());
    }
}
#[test]
fn relocated_offline_native_signal_server_runs_without_project_or_node() {
    let f = signal_fixture();
    let installed = f.root.join("installed/bin");
    std::fs::create_dir_all(&installed).unwrap();
    let compiler = installed.join("svr");
    std::fs::copy(env!("CARGO_BIN_EXE_svr"), &compiler).unwrap();
    let script = r#"
import sys,shutil,pathlib,hashlib
root,out=map(pathlib.Path,sys.argv[1:3]);version=sys.argv[3];out.mkdir()
for name in ['Cargo.toml','Cargo.lock','rustfmt.toml','LICENSE','LICENSE-MIT','LICENSE-APACHE','THIRD_PARTY_NOTICES.txt','third-party.json','src','vendor','.cargo']:
 source=root/name
 if source.is_dir():shutil.copytree(source,out/name)
 else:shutil.copyfile(source,out/name)
for name in ['toolchain/runtime-source/runner.rs','toolchain/templates/console','examples/native_builder.rs']:
 source=root/name;dest=out/name;dest.parent.mkdir(parents=True,exist_ok=True)
 if source.is_dir():shutil.copytree(source,dest)
 else:shutil.copyfile(source,dest)
lines=['SVR-RUNTIME 1 '+version]
for file in sorted(out.rglob('*')):
 if file.is_file():lines.append(hashlib.sha256(file.read_bytes()).hexdigest()+'  '+file.relative_to(out).as_posix())
(out/'payload.sha256').write_text('\n'.join(lines)+'\n')
"#;
    assert!(Command::new("python3")
        .args(["-c", script, env!("CARGO_MANIFEST_DIR")])
        .arg(f.root.join("installed/runtime-source"))
        .arg(env!("CARGO_PKG_VERSION"))
        .status()
        .unwrap()
        .success());
    let exe = f.root.join("signal-server");
    let built = Command::new(&compiler)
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
        .arg(f.root.join("app"))
        .env("CARGO_HOME", f.root.join("empty-cargo-home"))
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    std::fs::remove_dir_all(f.root.join("app")).unwrap();
    std::fs::remove_dir_all(f.root.join("installed")).unwrap();
    let notices = Command::new(&exe)
        .arg("--third-party-notices")
        .env_clear()
        .env("PATH", "/nonexistent")
        .output()
        .unwrap();
    assert!(notices.status.success());
    assert!(String::from_utf8_lossy(&notices.stdout).contains("signal-hook 0.4.6"));
    assert!(String::from_utf8_lossy(&notices.stdout).contains("rustls 0.23.49"));
    assert!(String::from_utf8_lossy(&notices.stdout).contains("ring 0.17.14"));
    assert!(String::from_utf8_lossy(&notices.stdout).contains("src/polyfill/once_cell/LICENSE-MIT"));
    for (signal, mode) in [
        (15, "default"),
        (2, "idle"),
        (15, "idle"),
        (2, "graceful"),
        (15, "forced"),
    ] {
        let mut server = Command::new(&exe);
        server.arg("--host-policy").arg(f.root.join("policy.json"));
        if mode != "default" {
            server.arg("--stop-on-signal");
        }
        server
            .env_clear()
            .env("PATH", "/nonexistent")
            .current_dir(&f.root);
        signal_client(server, f.port, signal, mode);
    }
}

#[test]
fn sovra_health_client_runs_as_source_and_standalone() {
    health_client_against_sovra_server(false);
}
#[test]
fn sovra_origin_client_passes_server_admission_as_source_and_standalone() {
    health_client_against_sovra_server(true);
}
fn health_client_against_sovra_server(with_origin: bool) {
    let f = Fixture::new();
    install_client_library(&f);
    let client = f.root.join("client");
    std::fs::create_dir(&client).unwrap();
    std::fs::write(
        client.join("sovra.toml"),
        include_str!("../examples/http-loopback/client/sovra.toml")
            .replace("../../../stdlib/http-client", "../http-library"),
    )
    .unwrap();
    for (path, template) in [
        (
            client.join("main.svr"),
            include_str!("../examples/http-loopback/client/main.svr"),
        ),
        (
            f.root.join("client.json"),
            include_str!("../examples/http-loopback/client-policy.json"),
        ),
    ] {
        std::fs::write(path, template.replace("47123", &f.port.to_string())).unwrap();
    }
    if with_origin {
        let source = std::fs::read_to_string(client.join("main.svr")).unwrap();
        assert!(source.contains("start_get("));
        std::fs::write(
            client.join("main.svr"),
            source.replace(
                &format!("start_get({}, \"/health\")", f.port),
                &format!(
                    "start_get_with_origin({}, \"/health\", \"https://client.example\")",
                    f.port
                ),
            ),
        )
        .unwrap();
        let path = f.root.join("policy.json");
        let policy = std::fs::read_to_string(&path).unwrap();
        assert!(policy.contains("\"https://client.example\""));
        assert!(policy.contains("\"allow_missing_origin\": true"));
        let policy = policy.replace(
            "\"allow_missing_origin\": true",
            "\"allow_missing_origin\": false",
        );
        std::fs::write(path, policy).unwrap();
    }
    let exe = f.root.join("health-client");
    assert!(f
        .cli("build")
        .args(["--emit", "exe", "--output"])
        .arg(&exe)
        .arg(&client)
        .status()
        .unwrap()
        .success());

    let app = f.root.join("app");
    let source = include_str!("../examples/http-loopback/app/main.svr");
    assert!(source.contains("serve(13)"));
    std::fs::write(
        app.join("main.svr"),
        source
            .replace("47123", &f.port.to_string())
            .replace("serve(13)", "serve(2)"),
    )
    .unwrap();
    let mut server = Process(Some(
        f.cli("run")
            .arg("--host-policy")
            .arg(f.root.join("policy.json"))
            .arg(app)
            .spawn()
            .unwrap(),
    ));
    let child = server.0.as_mut().unwrap();
    let address = format!("0100007F:{:04X}", f.port);
    let deadline = Instant::now() + Duration::from_secs(8);
    while !std::fs::read_to_string("/proc/net/tcp")
        .unwrap()
        .lines()
        .any(|row| {
            let mut fields = row.split_whitespace().skip(1);
            fields.next() == Some(address.as_str()) && fields.nth(1) == Some("0A")
        })
    {
        assert!(
            child.try_wait().unwrap().is_none() && Instant::now() < deadline,
            "server failed to listen"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let policy = f.root.join("client.json");
    assert!(f
        .cli("run")
        .arg("--host-policy")
        .arg(&policy)
        .arg(&client)
        .status()
        .unwrap()
        .success());
    std::fs::remove_dir_all(client).unwrap();
    assert!(Command::new(exe)
        .env_clear()
        .env("PATH", "/nonexistent")
        .current_dir(&f.root)
        .arg("--host-policy")
        .arg(policy)
        .status()
        .unwrap()
        .success());
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "server did not finish both requests"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn oversized_health_response_is_refused_before_peer_eof() {
    use std::io::{BufRead, BufReader, Write};
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let f = Fixture::new();
    install_client_library(&f);
    let app = f.root.join("app");
    std::fs::write(
        app.join("sovra.toml"),
        include_str!("../examples/http-loopback/client/sovra.toml")
            .replace("../../../stdlib/http-client", "../http-library"),
    )
    .unwrap();

    std::fs::write(
        app.join("main.svr"),
        include_str!("../examples/http-loopback/client/main.svr").replace("47123", &port),
    )
    .unwrap();
    let policy = f.root.join("client.json");
    std::fs::write(
        &policy,
        include_str!("../examples/http-loopback/client-policy.json").replace("47123", &port),
    )
    .unwrap();
    let mut client = Process(Some(
        f.cli("run")
            .arg("--host-policy")
            .arg(policy)
            .arg(app)
            .spawn()
            .unwrap(),
    ));
    listener.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(8);
    let mut peer = loop {
        match listener.accept() {
            Ok((socket, _)) => break socket,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    Instant::now() < deadline
                        && client.0.as_mut().unwrap().try_wait().unwrap().is_none()
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => panic!("{e}"),
        }
    };
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mut headers = BufReader::new(&peer).lines();
    assert_eq!(headers.next().unwrap().unwrap(), "GET /health HTTP/1.1");
    assert!(headers.any(|line| line.unwrap().is_empty()));
    peer.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 12\r\n\r\n")
        .unwrap();
    // Keep the write half open. Waiting for another chunk would hit the
    // client's three-second read timeout and miss this two-second deadline.
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(status) = client.0.as_mut().unwrap().try_wait().unwrap() {
            assert!(!status.success());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "client waited after exceeding its byte budget"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn typed_client_accepts_fixed_and_bodyless_responses_without_eof_in_cli_and_native() {
    typed_client_response_cases(false, false, false, false, "POST", None);
}
#[test]
fn typed_client_head_preserves_method_without_eof_in_cli_and_native() {
    typed_client_response_cases(true, false, false, false, "POST", None);
}
#[test]
fn typed_client_explicit_trailer_discard_in_cli_and_native() {
    typed_client_response_cases(false, true, false, false, "POST", None);
}
#[test]
fn typed_client_binary_post_in_cli_and_native() {
    typed_client_response_cases(false, false, true, false, "POST", None);
}
#[test]
fn typed_client_json_post_in_cli_and_native() {
    typed_client_response_cases(false, false, true, true, "POST", None);
}
#[test]
fn typed_client_put_in_cli_and_native() {
    typed_client_response_cases(false, false, true, false, "PUT", None);
}
#[test]
fn typed_client_patch_in_cli_and_native() {
    typed_client_response_cases(false, false, true, true, "PATCH", None);
}
#[test]
fn typed_client_accept_get_in_cli_and_native() {
    typed_client_response_cases(false, false, false, false, "POST", Some("application/json"));
}
#[test]
fn typed_client_accept_json_post_in_cli_and_native() {
    typed_client_response_cases(
        false,
        false,
        true,
        true,
        "POST",
        Some("application/octet-stream"),
    );
}
#[test]
fn typed_client_accept_text_in_cli_and_native() {
    typed_client_response_cases(false, false, false, false, "GET", Some("text/plain"));
}
#[test]
fn typed_client_delete_in_cli_and_native() {
    typed_client_response_cases(false, false, false, false, "DELETE", None);
}
#[test]
fn typed_client_options_in_cli_and_native() {
    typed_client_response_cases(false, false, false, false, "OPTIONS", None);
}
#[test]
fn typed_client_text_post_in_cli_and_native() {
    typed_client_response_cases_with_text(false, false, true, false, "POST", (None, None), true);
}
#[test]
fn typed_client_origin_in_cli_and_native() {
    typed_client_response_cases_with_text(
        false,
        false,
        false,
        false,
        "GET",
        (None, Some("https://client.example")),
        false,
    );
}
fn typed_client_response_cases(
    head_request: bool,
    discard_trailers: bool,
    post_request: bool,
    json_post: bool,
    body_method: &str,
    accept: Option<&str>,
) {
    typed_client_response_cases_with_text(
        head_request,
        discard_trailers,
        post_request,
        json_post,
        body_method,
        (accept, None),
        false,
    );
}
fn typed_client_response_cases_with_text(
    head_request: bool,
    discard_trailers: bool,
    post_request: bool,
    json_post: bool,
    body_method: &str,
    headers: (Option<&str>, Option<&str>),
    text_post: bool,
) {
    use std::io::{BufRead, BufReader, Read, Write};
    let (accept, origin) = headers;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let f = Fixture::new();
    install_client_library(&f);
    let app = f.root.join("app");
    std::fs::write(
        app.join("sovra.toml"),
        include_str!("../examples/http-loopback/client/sovra.toml")
            .replace("../../../stdlib/http-client", "../http-library"),
    )
    .unwrap();

    // This test consumer also accepts bodyless statuses; the health app still
    // requires 200 and its exact JSON body.
    let source = include_str!("../examples/http-loopback/client/main.svr").replace("47123", &port);
    assert!(source.contains("let valid = status == 200"));
    let source = if text_post {
        source.replace(
            &format!("http::client::start_get({port}, \"/health\")?"),
            &format!("http::client::start_post_text({port}, \"/health\", \"λ\")?"),
        )
    } else if json_post {
        source.replace(&format!("http::client::start_get({port}, \"/health\")?"),
            &format!("http::client::start_post_json({port}, \"/health\", std::JsonValue::String(\"λ\"))?"))
    } else if post_request {
        source.replace(
            &format!("http::client::start_get({port}, \"/health\")?"),
            &format!(
                "http::client::start_post({port}, \"/health\", std::bytes_from_base64(\"AP8=\")?)?"
            ),
        )
    } else {
        source
    };
    let source = if post_request {
        source.replace(
            "start_post",
            &format!("start_{}", body_method.to_ascii_lowercase()),
        )
    } else {
        source
    };
    let source = if matches!(body_method, "DELETE" | "OPTIONS") {
        source.replace(
            "start_get",
            &format!("start_{}", body_method.to_ascii_lowercase()),
        )
    } else {
        source
    };
    let source = if let Some(origin) = origin {
        source.replace(
            &format!("start_get({port}, \"/health\")?"),
            &format!("start_get_with_origin({port}, \"/health\", \"{origin}\")?"),
        )
    } else {
        source
    };
    let source = if let Some(accept) = accept {
        if post_request {
            source
                .replace("start_post_json(", "start_post_json_with_accept(")
                .replace(
                    "std::JsonValue::String(\"λ\"))?",
                    &format!("std::JsonValue::String(\"λ\"), \"{accept}\")?"),
                )
        } else {
            source.replace(
                &format!("start_get({port}, \"/health\")?"),
                &format!("start_get_with_accept({port}, \"/health\", \"{accept}\")?"),
            )
        }
    } else {
        source
    };
    let source = if discard_trailers {
        source.replace("start_get", "start_get_discarding_trailers")
    } else {
        source
    };
    let source = if head_request {
        source
            .replace("start_get", "start_head")
            .lines()
            .map(|line| {
                if line.contains("let valid = status == 200") {
                    "            let valid = status == 200 && std::bytes_len(body) == 0;"
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        source
    };
    std::fs::write(
        app.join("main.svr"),
        source.replace("let valid = status == 200", "let valid = ((status == 204 || status == 205 || status == 304) && std::bytes_len(body) == 0) || status == 200"),
    )
    .unwrap();
    let policy = f.root.join("client.json");
    std::fs::write(
        &policy,
        include_str!("../examples/http-loopback/client-policy.json").replace("47123", &port),
    )
    .unwrap();
    let exe = f.root.join("independent-health-client");
    assert!(f
        .cli("build")
        .args(["--emit", "exe", "--output"])
        .arg(&exe)
        .arg(&app)
        .status()
        .unwrap()
        .success());
    for native in [false, true] {
        if native {
            std::fs::remove_dir_all(&app).unwrap();
        }
        let get_cases = [
            (
                200,
                "Transfer-Encoding: chunked\r\nTrailer: X-End\r\n",
                "b\r\n{\"ok\":true}\r\n0\r\nX-End: ignored\r\n\r\n",
                discard_trailers,
            ),
            (
                200,
                "Transfer-Encoding: chunked\r\n",
                "b\r\n{\"ok\":true}\r\n0\r\nContent-Digest: unverified\r\n\r\n",
                discard_trailers,
            ),
            (200, "content-length: 11\r\n", "{\"ok\":true}", true),
            (200, "", "{\"ok\":true}", true),
            (200, "", "{\"ok\":null}", false),
            (200, "", "", false),
            (
                200,
                "Transfer-Encoding: chunked\r\n",
                "5\r\n{\"ok\"\r\n6\r\n:true}\r\n0\r\n\r\n",
                true,
            ),
            (
                200,
                "Transfer-Encoding: chunked\r\n",
                "b\r\n{\"ok\":null}\r\n0\r\n\r\n",
                false,
            ),
            (200, "Transfer-Encoding: chunked\r\n", "c\r\n", false),
            (201, "content-length: 11\r\n", "{\"ok\":true}", false),
            (200, "content-length: 11\r\n", "{\"ok\":null}", false),
            (204, "", "", true),
            (205, "content-length: 0\r\n", "", true),
            (205, "content-length: 1\r\n", "", false),
            (304, "", "", true),
            (304, "content-length: 999999\r\n", "", true),
            (204, "content-length: 0\r\n", "", false),
            (304, "content-length: -1\r\n", "", false),
        ];
        let head_cases = [
            (200, "", "", true),
            (200, "content-length: 999999\r\n", "", true),
            (201, "content-length: 999999\r\n", "", false),
            (204, "", "", true),
            (205, "content-length: 0\r\n", "", true),
            (304, "content-length: 999999\r\n", "", true),
            (200, "content-length: -1\r\n", "", false),
        ];
        let cases = if head_request {
            &head_cases[..]
        } else {
            &get_cases[..]
        };
        for &(status, length, body, success) in cases {
            let mut command = if native {
                let mut c = Command::new(&exe);
                c.env_clear()
                    .env("PATH", "/nonexistent")
                    .current_dir(&f.root);
                c
            } else {
                let mut c = f.cli("run");
                c.arg(&app);
                c
            };
            let mut process = Process(Some(
                command
                    .arg("--host-policy")
                    .arg(&policy)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap(),
            ));
            let deadline = Instant::now() + Duration::from_secs(8);
            let mut peer = loop {
                match listener.accept() {
                    Ok((peer, _)) => break peer,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < deadline);
                        assert!(process.0.as_mut().unwrap().try_wait().unwrap().is_none());
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(e) => panic!("{e}"),
                }
            };
            peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            {
                let mut reader = BufReader::new(&peer);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let method = if head_request {
                    "HEAD"
                } else if post_request || matches!(body_method, "DELETE" | "OPTIONS") {
                    body_method
                } else {
                    "GET"
                };
                assert_eq!(line, format!("{method} /health HTTP/1.1\r\n"));
                let mut headers = Vec::new();
                loop {
                    line.clear();
                    assert!(reader.read_line(&mut line).unwrap() > 0);
                    if line == "\r\n" {
                        break;
                    }
                    headers.push(line.clone());
                }
                let accept_headers: Vec<_> = headers
                    .iter()
                    .filter(|line| line.starts_with("Accept:"))
                    .collect();
                if let Some(value) = accept {
                    assert_eq!(accept_headers, vec![&format!("Accept: {value}\r\n")]);
                } else {
                    assert!(accept_headers.is_empty());
                }
                let origin_headers: Vec<_> = headers
                    .iter()
                    .filter(|line| line.starts_with("Origin:"))
                    .collect();
                if let Some(origin) = origin {
                    assert_eq!(origin_headers, vec![&format!("Origin: {origin}\r\n")]);
                } else {
                    assert!(origin_headers.is_empty());
                }
                if post_request {
                    let expected = if text_post {
                        "λ".as_bytes()
                    } else if json_post {
                        "\"λ\"".as_bytes()
                    } else {
                        &[0, 255]
                    };
                    assert!(headers.contains(&format!("Content-Length: {}\r\n", expected.len())));
                    let media = if text_post {
                        "text/plain; charset=utf-8"
                    } else if json_post {
                        "application/json"
                    } else {
                        "application/octet-stream"
                    };
                    assert!(headers.contains(&format!("Content-Type: {media}\r\n")));
                    let mut body = vec![0; expected.len()];
                    reader.read_exact(&mut body).unwrap();
                    assert_eq!(body, expected);
                }
            }
            peer.write_all(
                b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 103 Early Hints\r\nLink: </asset>\r\n\r\n",
            )
            .unwrap();
            // Different reason phrase, casing, order and a binary header value.
            peer.write_all(format!("HTTP/1.1 {status} Result\r\n{length}X-Extra: ").as_bytes())
                .unwrap();
            peer.write_all(b"\xff\r\n\r\n").unwrap();
            peer.write_all(body.as_bytes()).unwrap();
            if !head_request && status == 200 && length.is_empty() {
                // Close-delimited responses must remain pending before peer EOF.
                peer.set_read_timeout(Some(Duration::from_millis(50)))
                    .unwrap();
                let error = peer.read(&mut [0]).unwrap_err();
                assert!(matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ));
                assert!(process.0.as_mut().unwrap().try_wait().unwrap().is_none());
                peer.shutdown(std::net::Shutdown::Write).unwrap();
                peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            }
            // Explicitly framed responses complete while the peer remains open.
            let mut byte = [0];
            assert_eq!(peer.read(&mut byte).unwrap(), 0);
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                if let Some(result) = process.0.as_mut().unwrap().try_wait().unwrap() {
                    assert_eq!(
                        result.success(),
                        success,
                        "native={native}, status={status}, body={body}"
                    );
                    break;
                }
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

fn install_client_library(f: &Fixture) {
    let directory = f.root.join("http-library");
    std::fs::create_dir(&directory).unwrap();
    for (name, contents) in [
        (
            "sovra.toml",
            include_str!("../stdlib/http-client/sovra.toml"),
        ),
        ("main.svr", include_str!("../stdlib/http-client/main.svr")),
        (
            "client.svr",
            include_str!("../stdlib/http-client/client.svr"),
        ),
    ] {
        std::fs::write(directory.join(name), contents).unwrap();
    }
}

#[test]
fn routing_integration_preserves_target_only_handler_selection() {
    let f = Fixture::new();
    let path = f.root.join("app/main.svr");
    let mut source = std::fs::read_to_string(&path).unwrap();
    source.push_str(r#"
fn assert_dispatch(method: String, target: String, expected: Int) -> std::Result<Bool,std::Error> {
    let encoded_method = std::json_stringify(std::JsonValue::String(method))?;
    let encoded_target = std::json_stringify(std::JsonValue::String(target))?;
    let request = std::json_parse("{\"method\":" + encoded_method + ",\"target\":" + encoded_target + ",\"body\":\"e30=\"}")?;
    let reply = handler(request)?;
    return std::Result::<Bool,std::Error>::Ok(reply.status == expected);
}
fn test_route_compatibility() {
    let methods: [String] = ["GET","HEAD","POST","PUT","DELETE","OPTIONS"];
    let mut index = 0;
    while index < std::array_len(methods) {
        let result = assert_dispatch(methods[index],"/health",200);
        match result {
            std::Result::Ok(valid) => { if valid == false { let failed = 1 / 0; } },
            std::Result::Err(error) => { let failed = 1 / 0; }
        }
        let echo = assert_dispatch(methods[index],"/echo",200);
        match echo {
            std::Result::Ok(valid) => { if valid == false { let failed = 1 / 0; } },
            std::Result::Err(error) => { let failed = 1 / 0; }
        }
        let missing = assert_dispatch(methods[index],"/health?x=1",404);
        match missing {
            std::Result::Ok(valid) => { if valid == false { let failed = 1 / 0; } },
            std::Result::Err(error) => { let failed = 1 / 0; }
        }
        index = index + 1;
    }
}
"#);
    std::fs::write(path, source).unwrap();
    let output = f.cli("test").arg(f.root.join("app")).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed; 1 total"));
}

#[test]
fn request_readers_refuse_malformed_handler_inputs() {
    let f = Fixture::new();
    let path = f.root.join("app/main.svr");
    let mut source = std::fs::read_to_string(&path).unwrap();
    source.push_str(r#"
fn malformed_handler(input: String) -> std::Result<Bool,std::Error> {
    let request = std::json_parse(input)?;
    let outcome = handler(request);
    match outcome {
        std::Result::Ok(reply) => { return std::Result::<Bool,std::Error>::Ok(false); },
        std::Result::Err(error) => { return std::Result::<Bool,std::Error>::Ok(error.code == "http_request_value"); }
    }
}
fn test_handler_field_errors() {
    let inputs: [String] = ["null", "{}", "{\"method\":\"GET\",\"target\":null}", "{\"method\":false,\"target\":\"/health\"}", "{\"method\":\"POST\",\"target\":\"/echo\",\"body\":7}"];
    let mut index = 0;
    while (index < std::array_len(inputs)) {
        let result = malformed_handler(inputs[index]);
        match result {
            std::Result::Ok(valid) => { if valid == false { let failed = 1 / 0; } },
            std::Result::Err(error) => { let failed = 1 / 0; }
        }
        index = index + 1;
    }
}
"#);
    std::fs::write(path, source).unwrap();
    let output = f.cli("test").arg(f.root.join("app")).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed; 1 total"));
}

#[test]
fn response_constructor_builds_commands_and_refuses_invalid_payloads() {
    let f = Fixture::new();
    let path = f.root.join("app/main.svr");
    let mut source = std::fs::read_to_string(&path).unwrap();
    source.push_str(r#"
fn verify_command() -> std::Result<Bool,std::Error> {
    let reply = Reply::<String>{status:200,body:"{\"ok\":true}"};
    let command = response_command("17",reply)?;
    let encoded = std::json_stringify(command)?;
    let again = std::json_stringify(response_command("17",reply)?)?;
    return std::Result::<Bool,std::Error>::Ok(encoded == "{\"status\":200,\"headers\":[[\"Content-Type\",\"application/json\"]],\"body\":\"eyJvayI6dHJ1ZX0=\",\"version\":4,\"op\":\"http.start_response\",\"handle\":17}" && again == encoded && reply.body == "{\"ok\":true}");
}
fn test_command_shape() {
    let outcome = verify_command();
    match outcome {
        std::Result::Ok(valid) => { if valid == false { let failed = 1 / 0; } },
        std::Result::Err(error) => { let failed = 1 / 0; }
    }
}
fn test_invalid_reply_refusal() {
    let bad_json = response_command("17",Reply::<String>{status:200,body:"{"});
    match bad_json {
        std::Result::Ok(value) => { let failed = 1 / 0; },
        std::Result::Err(error) => {}
    }
    let bad_status = response_command("17",Reply::<String>{status:199,body:"null"});
    match bad_status {
        std::Result::Ok(value) => { let failed = 1 / 0; },
        std::Result::Err(error) => { if error.code != "http_response_status" { let failed = 1 / 0; } }
    }
    let bodyless = response_command("17",Reply::<String>{status:204,body:"null"});
    match bodyless {
        std::Result::Ok(value) => { let failed = 1 / 0; },
        std::Result::Err(error) => { if error.code != "http_response_body" { let failed = 1 / 0; } }
    }
    let bad_handle = response_command("17,\"op\":\"net.close\"",Reply::<String>{status:200,body:"null"});
    match bad_handle {
        std::Result::Ok(value) => { let failed = 1 / 0; },
        std::Result::Err(error) => {}
    }
}
"#);
    std::fs::write(path, source).unwrap();
    let output = f.cli("test").arg(f.root.join("app")).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("2 passed; 0 failed; 2 total"));
}
