"""Exercise the real typed Sovra health probe against independent TCP peers."""
import json
import socket
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
compiler = ROOT / "target/debug/svr"
source = (ROOT / "examples/http-loopback/client/main.svr").read_text()
policy_template = json.loads((ROOT / "examples/http-loopback/client-policy.json").read_text())
with tempfile.TemporaryDirectory() as directory:
    app = Path(directory)
    (app / "sovra.toml").write_text(
        '[project]\nname="typed-client-test"\nentry="main.svr"\n'
        '[dependencies.http]\npath=' + json.dumps(str(ROOT / "stdlib/http-client")) + '\n')
    for status, body, success in [
        (200, b'{"ok":true}', True),
        (201, b'{"ok":true}', False),
        (200, b'{"ok":null}', False),
    ]:
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            listener.listen()
            listener.settimeout(10)
            port = listener.getsockname()[1]
            (app / "main.svr").write_text(source.replace("47123", str(port)))
            policy = dict(policy_template, connect_ports=[port])
            policy_file = app / "policy.json"
            policy_file.write_text(json.dumps(policy))
            child = subprocess.Popen([
                str(compiler), "run", "--experimental-generics", "--experimental-data",
                "--host-policy", str(policy_file), str(app),
            ], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                with listener.accept()[0] as peer:
                    peer.settimeout(5)
                    request = b""
                    while b"\r\n\r\n" not in request:
                        part = peer.recv(1024)
                        assert part, "request truncated"
                        request += part
                        assert len(request) <= 4096
                    assert request.startswith(b"GET /health HTTP/1.1\r\n")
                    peer.sendall(b"HTTP/1.1 100 Continue\r\n\r\n"
                                 b"HTTP/1.1 103 Early Hints\r\nLink: </asset>\r\n\r\n")
                    peer.sendall(f"HTTP/1.1 {status} Result\r\ncontent-length: 11\r\nX-Raw: ".encode()
                                 + b"\xff\r\n\r\n" + body)
                    assert peer.recv(1) == b"", "client must close without waiting for peer EOF"
                    stdout, stderr = child.communicate(timeout=5)
                    assert (child.returncode == 0) == success, (status, body, stdout, stderr)
            finally:
                if child.poll() is None:
                    child.kill()
                child.communicate(timeout=5)
print("PASS typed HTTP client CLI: success, wrong status, wrong body, completion without EOF")
