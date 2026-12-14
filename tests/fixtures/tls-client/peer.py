"""Independent Python/OpenSSL peer. All private material is public test-only data."""
import pathlib, socket, ssl, sys
mode = sys.argv[1]
root = pathlib.Path(__file__).parent
ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
ctx.load_cert_chain(root / 'server.pem', root / 'server-key.pem')
ctx.num_tickets = 0
ctx.minimum_version = ctx.maximum_version = (ssl.TLSVersion.TLSv1_2 if mode == 'tls12' else ssl.TLSVersion.TLSv1_3)
ctx.set_alpn_protocols(['h2'] if mode == 'alpn' else ['http/1.1'])
with socket.socket() as listener:
    listener.bind(('127.0.0.1', 0)); listener.listen(1); listener.settimeout(5)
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
                            if mode != 'app-truncate':
                                try: tls.unwrap()
                                except ssl.SSLWantReadError: pass
                            data = outgoing.read()
                            for offset in range(0, len(data), 7):
                                raw.sendall(data[offset:offset + 7])
                            if mode == 'app-truncate': raw.shutdown(socket.SHUT_WR)
                            while raw.recv(4096): pass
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
                assert (mode == 'app-budget' and application_ready and isinstance(error, (ConnectionResetError, BrokenPipeError))) or (mode not in ('valid', 'fragment') and not mode.startswith('app-')), 'valid peer failed'
            if mode in ('valid', 'fragment'): assert complete, 'handshake did not complete'
print('peer closed without application plaintext', flush=True)
