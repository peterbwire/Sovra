"""Independent Linux client for the authenticated shutdown integration test."""
import errno
import json
import os
from pathlib import Path
import select
import signal
import socket
import sys
import time

root = Path(sys.argv[1])
port, server = map(int, sys.argv[2:4])
grant = sys.argv[4] == "grant"
secret = root.joinpath("key").read_bytes()
deadline = time.monotonic() + 8
while True:
    try:
        peer = socket.create_connection(("127.0.0.1", port), timeout=3)
        break
    except ConnectionRefusedError:
        assert time.monotonic() < deadline, "listener did not open"
        time.sleep(0.005)

with peer:
    peer.sendall(b"GET /identity HTTP/1.1\r\nHost: 127.0.0.1:" + str(port).encode()
                 + b"\r\nOrigin: https://client.example\r\nAuthorization: Bearer " + secret + b"\r\n\r\n")
    while not root.joinpath("verifier.pid").exists():
        assert time.monotonic() < deadline, "verifier did not accept request"
        time.sleep(0.002)
    start = time.monotonic()
    os.kill(server, signal.SIGINT if grant else signal.SIGTERM)
    # Observe listener closure without consuming a second stream slot.
    address = f"0100007F:{port:04X}"
    while any(row.split()[1] == address and row.split()[3] == "0A"
              for row in Path("/proc/net/tcp").read_text().splitlines()[1:]):
        assert time.monotonic() - start < 2, "listener stayed open"
        time.sleep(0.002)
    with socket.socket() as late:
        late.settimeout(1)
        assert late.connect_ex(("127.0.0.1", port)) == errno.ECONNREFUSED
    assert not select.select([peer], [], [], 0)[0], "response before verifier decision"
    if grant:
        root.joinpath("release").touch()
    response = bytearray()
    while chunk := peer.recv(4096):
        response.extend(chunk)
    assert secret not in response, "credential appeared on wire"
    if grant:
        headers, body = response.split(b"\r\n\r\n", 1)
        assert headers.startswith(b"HTTP/1.1 200 ")
        assert json.loads(body)["principal"] == "fixture-client"
    else:
        assert response == b"", "pending request reached a handler or got a verifier-timeout response"
        assert time.monotonic() - start >= 0.42, "shutdown discarded the configured grace period"
    assert root.joinpath("invocations").read_text() == "x"
