"""Independent Python/OpenSSL peer. All private material is public test-only data."""
import pathlib, socket, ssl, sys
from peer_io import wait_for_application_close
mode = sys.argv[1]
root = pathlib.Path(__file__).parent
ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
ctx.load_cert_chain(root / 'server.pem', root / 'server-key.pem')
ctx.num_tickets = 0
server_names = []
ctx.set_servername_callback(lambda socket, name, context: server_names.append(name))
ctx.minimum_version = ctx.maximum_version = (ssl.TLSVersion.TLSv1_2 if mode == 'tls12' else ssl.TLSVersion.TLSv1_3)
ctx.set_alpn_protocols(['h2'] if mode == 'alpn' else ['http/1.1'])
with socket.socket() as listener:
    listener.bind((sys.argv[2] if len(sys.argv) > 2 else '127.0.0.1', 0)); listener.listen(1); listener.settimeout(5)
    print(listener.getsockname()[1], flush=True)
    with listener.accept()[0] as raw:
        raw.settimeout(5)
        if mode in ('stall', 'truncate'):
            if mode == 'truncate':
                raw.sendall(b'\x16\x03\x03\x00\x10\x01'); raw.shutdown(socket.SHUT_WR)
            try:
                while raw.recv(4096): pass
            except ConnectionResetError: pass
        else:
            incoming, outgoing = ssl.MemoryBIO(), ssl.MemoryBIO()
            tls = ctx.wrap_bio(incoming, outgoing, server_side=True)
            complete = False
            application_ready = False
            try:
                while not complete:
                    try: tls.do_handshake(); complete = True
                    except ssl.SSLWantReadError: pass
                    data = outgoing.read()
                    size = 7 if mode == 'fragment' else max(1, len(data))
                    for offset in range(0, len(data), size): raw.sendall(data[offset:offset+size])
                    if not complete:
                        data = raw.recv(4096)
                        if not data: break
                        incoming.write(data)
                if complete:
                    assert tls.version() == 'TLSv1.3'
                    if mode.startswith('http-'):
                        request = b''
                        while b'\r\n\r\n' not in request:
                            try: request += tls.read(4096)
                            except ssl.SSLWantReadError:
                                data = raw.recv(4096)
                                assert data, 'client closed before HTTP request'
                                incoming.write(data)
                            assert len(request) <= 8192
                        expected = f'GET /status?x=1 HTTP/1.1\r\nHost: fixture.test:{listener.getsockname()[1]}\r\nConnection: close\r\n\r\n'.encode()
                        assert request == expected, request
                        assert server_names and all(name == 'fixture.test' for name in server_names), server_names
                        if mode == 'http-stall':
                            print('HTTPS request verified; waiting', flush=True)
                            while raw.recv(4096): pass
                            print('peer verified HTTPS cleanup', flush=True)
                            sys.exit(0)
                        payload = b'HTTP/1.1 200 OK\r\nContent-Length: 4\r\nX-Binary: \xff\r\n\r\npong'
                        decoder_bodies = {
                            'http-json': '{"message":"λ","count":9007199254740993}'.encode('utf-8'),
                            'http-invalid-utf8': b'\xff',
                            'http-duplicate-json': b'{"x":1,"x":2}',
                        }
                        if mode in decoder_bodies:
                            body = decoder_bodies[mode]
                            payload = b'HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: ' + str(len(body)).encode('ascii') + b'\r\n\r\n' + body
                        if mode == 'http-materialization': payload = b'HTTP/1.1 200 OK\r\nContent-Length: 4096\r\n\r\n' + b'x' * 4096
                        if mode == 'http-chunked': payload = b'HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\npong\r\n0\r\n\r\n'
                        if mode == 'http-info': payload = b'HTTP/1.1 100 Continue\r\n\r\n' + payload
                        if mode == 'http-conflict': payload = payload.replace(b'Content-Length: 4', b'Content-Length: 4\r\nContent-Length: 5')
                        if mode == 'http-extra': payload += b'x'
                        if mode == 'http-short': payload = payload.replace(b'Content-Length: 4', b'Content-Length: 5')
                        if mode == 'http-redirect': payload = b'HTTP/1.1 302 Found\r\nLocation: https://elsewhere.test/\r\nContent-Length: 0\r\n\r\n'
                        tls.write(payload)
                        if mode != 'http-truncate':
                            try: tls.unwrap()
                            except ssl.SSLWantReadError: pass
                        data = outgoing.read()
                        for offset in range(0, len(data), 7): raw.sendall(data[offset:offset+7])
                        if mode == 'http-truncate': raw.shutdown(socket.SHUT_WR)
                        while raw.recv(4096): pass
                        print('peer verified HTTPS request', flush=True)
                        sys.exit(0)
                    if mode.startswith('app-'):
                        request = b''
                        while len(request) < 4:
                            try: request += tls.read(4 - len(request))
                            except ssl.SSLWantReadError:
                                data = raw.recv(4096)
                                assert data, 'client closed before request'
                                incoming.write(data)
                        assert request == b'ping', request
                        application_ready = True
                        print("application request verified", flush=True)
                        if mode == 'app-stall':
                            while raw.recv(4096): pass
                        else:
                            payload = b'' if mode == 'app-empty' else (b'x' * 16384 if mode == 'app-budget' else b'pong')
                            if payload: tls.write(payload)
                            if mode not in ('app-truncate', 'app-partial'):
                                try: tls.unwrap()
                                except ssl.SSLWantReadError: pass
                            data = outgoing.read()
                            for offset in range(0, len(data), 7):
                                raw.sendall(data[offset:offset + 7])
                            if mode == 'app-truncate': raw.shutdown(socket.SHUT_WR)
                            if mode == 'app-partial': print('partial response sent', flush=True)
                            # Cancellation after the progress marker may close with RST on Windows.
                            # Handshake, request verification and response writes remain strict.
                            wait_for_application_close(raw, allow_reset=(mode == 'app-partial'))
                        print('peer verified authenticated application exchange', flush=True)
                        sys.exit(0)
                    # No application bytes may be sent by the handshake-only owner.
                    while True:
                        try:
                            assert not tls.read(4096), 'unexpected application plaintext'
                            break
                        except ssl.SSLWantReadError:
                            data = raw.recv(4096)
                            if not data: break
                            incoming.write(data)
            except (ssl.SSLError, ConnectionResetError, BrokenPipeError) as error:
                try: raw.sendall(outgoing.read())
                except (ConnectionResetError, BrokenPipeError): pass
                assert (mode == 'app-budget' and application_ready and isinstance(error, (ConnectionResetError, BrokenPipeError))) or (mode not in ('valid', 'fragment') and not mode.startswith(('app-', 'http-'))), 'valid peer failed'
            if mode in ('valid', 'fragment'): assert complete, 'handshake did not complete'
print('peer closed without application plaintext', flush=True)
