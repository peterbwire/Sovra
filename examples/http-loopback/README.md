# Bounded Sovra HTTP/JSON demonstration

This Linux experimental data-profile example accepts thirteen connections through
a bounded scheduler with two slots by default,
one fixed-length or restricted chunked HTTP/1.1 request per connection, then
exits. Sovra code owns routing and ordinary Result-based handler recovery. The trusted network host
owns sockets, framing, deadlines and response validation.

From this directory, after building/installing `svr`:

```sh
svr lock --experimental-generics ./app
svr run --experimental-generics --experimental-data --locked --host-policy ./policy.json ./app
```

While it is running, use a separate terminal:

```sh
python3 - <<'PYTHON'
import http.client, json
for method, path, body in [('GET','/health',None), ('HEAD','/health',None),
                           ('POST','/echo',b'{"message":"Sovra"}'),
                           ('POST','/echo',[b'{"chunked":true}']),
                           ('POST','/echo',{'trailers':b'{"trailers":true}'}),
                           ('POST','/echo',{'expect':'100-continue','payload':b'{"continue":true}'}),
                           ('POST','/echo',{'expect':'unsupported','payload':b'{"never":true}'}),
                           ('POST','/echo',{'access':'origin'}),
                           ('POST','/echo',{'access':'host'}),
                           ('DELETE','/health',{'access':'method'}),
                           ('POST','/health?x=1',{'access':'target'}),
                           ('GET','/missing',None), ('GET','/failure',None)]:
    client = http.client.HTTPConnection('127.0.0.1', 47123, timeout=5)
    if isinstance(body, dict) and 'access' in body:
        client.putrequest(method, path, skip_host=True)
        client.putheader('Host', 'evil.test' if body['access'] == 'host' else '127.0.0.1:47123')
        client.putheader('Origin', 'https://evil.example' if body['access'] == 'origin' else 'https://client.example')
        client.putheader('Content-Length', '100')
        client.putheader('Expect', '100-continue')
        client.endheaders()
    elif isinstance(body, dict) and 'expect' in body:
        payload = body['payload']
        client.putrequest(method, path)
        client.putheader('Content-Length', str(len(payload)))
        client.putheader('Expect', body['expect'])
        client.endheaders()
        if body['expect'] == '100-continue':
            interim = client.sock.makefile('rb')
            assert interim.readline(128) == b'HTTP/1.1 100 Continue\r\n'
            assert interim.readline(128) == b'\r\n'
            interim.close()
            client.send(payload)
    elif isinstance(body, dict):
        payload = body['trailers']
        client.putrequest(method, path)
        client.putheader('Transfer-Encoding', 'chunked')
        client.putheader('Trailer', 'X-Trace')
        client.endheaders()
        client.send(('%x\r\n' % len(payload)).encode('ascii') + payload +
                    b'\r\n0\r\nX-Trace: discarded\r\n\r\n')
    else:
        client.request(method, path, body, encode_chunked=True)
    response = client.getresponse()
    data = response.read()
    print(method, path, response.status, data)
    client.close()
PYTHON
```

Expected statuses are 200, 200, 200, 200, 200, 200, 417, 403, 403, 403, 403, 404 and 500. HEAD emits no body but retains
its representation length. `/echo` parses and reserializes JSON; `/failure`
deliberately raises an ordinary JSON Result error, which Sovra handles as a
fixed generic 500 response. Routes use the exact raw target; this demo does not
normalize paths, strip queries or implement a general method/router framework.

For independent native startup:

```sh
svr build --experimental-generics --experimental-data --locked --emit exe --output ./http-server ./app
./http-server --host-policy ./policy.json
```

The policy stays external. The generated executable does not need Node or the
original source tree. Do not pass policy grants to check/test/build. The catalog
checks this example without running it or opening a listener.

The [HTTP exchange contract](../../docs/reference/http-exchange-v4.md) describes
bounds and refusal semantics. This is a restricted loopback demo, not a production
server: trailer integrity/retention, transfer codings beyond chunked, persistence, upgrades,
TLS, async/concurrent scheduling,
authentication and production origin/Host policy remain unimplemented.

Chunked trailers are validated and discarded under [explicit limits](../../docs/reference/http-trailers-v4.md);
they never override request headers or supply verified integrity metadata.

The host performs a bounded [100-continue handshake](../../docs/reference/http-expect-v4.md).
Unsupported expectations receive 417 before body transfer. Sovra catches ordinary
receive failures after host socket cleanup and continues to the next connection;
VM faults/control cancellation and listener/respond failures still terminate.

The external [HTTP access policy](../../docs/reference/http-access-v4.md) admits
only Host `127.0.0.1:47123`, Origin `https://client.example` or explicitly absent
Origin. Unlisted values receive 403 before any Continue/body transfer. These
checks do not authenticate clients or provide CORS response headers.

The policy also grants only GET/HEAD/POST and the four exact targets `/health`,
`/echo`, `/missing` and `/failure`. All listed methods may use all listed targets.
DELETE and unlisted query variants receive 403 before body transfer. These are
coarse request permissions; application routing and authentication remain separate.

The server defaults to a bounded two-slot round-robin loop and nominal one-millisecond
pacing. Each active connection gets one head/body/output phase turn per round;
final responses use `http.start_response` and `http.poll_response`. Full slots
suppress accepts. The default policy grants two streams; narrower operator limits
still apply. See [scheduling scope and limitations](../../docs/reference/http-scheduling-v4.md).

## Bounded shutdown driver

`serve(count)` delegates to `serve_with_grace(count, 30000)`. Once the configured
number of attempts has been accepted, the Sovra loop starts timed drain, closing
the listener before continuing its active head/body/response slots. Each round
polls drain completion and advances accepted work with the existing fixed pacing.
The function returns true when all accepted attempts have finished, or false
when the grace period forces remaining custody closed. Existing request/handler
errors still count as completed attempts; this Bool is not application success.

Independent CLI/native tests use two connections and a 2000ms grace. A healthy
request completes while another withholds its final body byte; new connections
are refused after drain starts. Finishing that body must yield a successful JSON
response. In the forced case the client withholds it and observes EOF before its
own timeout. The fixture's HTTP lifetime/I/O budget exceed the grace period, so
those limits cannot substitute for timed drain. The same native executable runs
both cases after project deletion with Node/PATH unavailable.

This is a finite-accept-count demonstration. Signal handling, deployment stop
requests, configurable production pools and hard wall-clock termination remain
open; cleanup remains synchronous and poll-driven.

`serve_with_capacity(count, grace, capacity)` selects 1..8 slots; invalid capacity,
count or grace refuses before listen. Larger pools require an explicit external
stream limit increase and use proportionally paced polling. See the
[pool contract](../../docs/reference/http-scheduling-v4.md#bounded-configurable-pool-2026-11-29).

Trusted Rust embedders may select `serve_until_stopped(grace, capacity)` and use
`NetworkHostV4::stop_handle()` to request drain. This entry point is separate from
the default finite-count demonstration. Ordinary CLI/native startup does not yet
install an OS signal handler or expose a stop selector; see the
[supervisor loop contract](../../docs/reference/http-scheduling-v4.md#supervisor-driven-source-loop-2026-11-30).

Linux CLI/native launches can now explicitly select `--stop-on-signal` with a
version-four policy and `serve_until_stopped`; SIGINT/SIGTERM request draining.
Default launches retain their prior behavior. See the
[one-shot signal mode](../../docs/reference/http-signal-launch-v4.md) for launch
syntax, dependency notices and the process-lifetime restriction.

## Check the health response from Sovra

Start the reference server as described above. From the repository root, run:

```sh
svr run --experimental-generics --experimental-data --host-policy examples/http-loopback/client-policy.json examples/http-loopback/client
```

The client uses an exact outbound grant for 127.0.0.1:47123. It starts
a constructed `http.get` exchange through the reusable `stdlib/http-client`
package and polls with cooperative yields. The host
owns request transmission and response reading under one deadline and budget. Its policy limits heads to 1024 bytes, bodies to 11 bytes,
poll attempts to 512 and response time to three seconds.

Success requires status 200 and the exact UTF-8 body `{"ok":true}`. Header order,
case, reason phrase and extra valid headers do not affect the result. The reader
closes the connection on a complete frame without waiting for EOF; malformed or
oversized frames fail. Cleanup of an already-consumed handle does not overwrite
the exchange result. The server continues serving its remaining request count.

See the [client response API](../../docs/reference/http-client-v4.md).
Linux tests exercise the CLI and generated executable, including an independent
peer that keeps its write half open. Native tests remove the source project and
clear the tool search path before launch.


The server imports the local `stdlib/http-routing` package for health, echo and
failure-handler selection. Its table uses the current admitted method on all
three entries, preserving the original target-only behavior. Method restrictions
remain in the external HTTP access policy. Unknown raw targets still return 404;
query strings are not stripped and handler failures still recover as 500.
Build/check the app with its local dependency available. Native images retain
the checked package graph; runtime network grants remain external.

Focused Linux native tests for ordinary and authenticated HTTP handling now remove
the copied app, routing, server-helper and middleware libraries before startup and clear PATH.
Runtime policy remains external. Authentication still uses an explicit external
Python verifier and credential fixtures; this is not evidence of a bundled
production identity provider. Native signal and relocation variants have separate
acceptance coverage.

The app now imports `stdlib/http-server` for strict method/target extraction and
explicit JSON body decoding. Valid host-produced requests retain the same routing
and responses. Direct malformed handler inputs return errors rather than coercing
missing or wrongly typed fields to empty strings. The serving loop still maps
handler errors to its existing JSON 500 reply. Host framing, authentication and
access checks remain authoritative. See the [request-reader contract](../../stdlib/http-server/README.md).

Outgoing replies now use `server::response::json`. The app parses its existing
JSON reply string, obtains the library's status/header/body descriptor, then adds
version, operation and handle through JSON map operations before the host call.
The host still validates handles, owns framing and drives output. Valid route,
HEAD, JSON Content-Type and handler-error responses retain their existing behavior.
Malformed direct reply payloads refuse before sending; this helper does not
provide arbitrary pre-serialized response bodies or new network authority.

The example now applies `middleware::middleware::limit_body(request, 1024)` after
host receive/authentication and before route handlers. This is an explicit demo
application policy: decoded bodies up to 1,024 bytes continue; larger bodies
return JSON 413 (`payload_too_large`) without handler parsing. The limit applies
to all admitted requests. Small invalid JSON on `/echo` retains the existing 500
handler-error response. Host framing/access/authentication and transport limits
still run first. This post-receive gate does not prevent upload allocation.
The independent CLI/native peer cases cover an exact-limit Unicode JSON body,
an oversized malformed JSON body and a small malformed JSON body.

### Strict JSON route

`/json` shares the echo handler but opts into an exact `application/json`
Content-Type policy. The host validates/adjudicates the request first, then the
1,024-byte body gate runs, then the Content-Type gate, then JSON parsing.
Missing/mismatched media returns JSON 415; duplicate Content-Type values return
JSON 400 even when identical. An oversized request returns 413 before the media
check; matching media with malformed JSON retains handler-error 500.

Header names are case-insensitive, but this example deliberately uses byte-exact
media values: `Application/JSON` and `application/json; charset=utf-8` are refused.
This is not general media-type parsing. `/echo` remains compatible with omitted
Content-Type. The external example policy includes `/json`; compiled applications
still require their runtime grants. No authentication or pre-body defense is added.

### JSON media profile route

`/json-media` uses the reusable `guard_json(request,1024)` while sharing the echo
handler. It accepts case-insensitive `application/json` and an optional UTF-8
charset token or unescaped quoted value, subject to the documented 256-byte
media-value limit. It does not implement general MIME parsing or transcoding.
Order remains host admission/authentication/receive, body-size gate, media gate,
then handler. Duplicate headers return 400; missing/unsupported media returns 415;
matching malformed JSON returns 500; oversized bodies take precedence with 413.

The external target allowlist explicitly includes `/json-media`. `/json` retains
its byte-exact policy and `/echo` remains compatible with omitted Content-Type.
The global body gate still runs before target extraction; the route guard repeats
its bounded size check to preserve that existing ordering. Independent CLI/native
peer tests retain all previous routes and cover twelve media-profile cases,
including 256/257-byte media values, the inclusive 1,024-byte body boundary and
413 precedence over duplicate Content-Type headers.

### Query inspection

`/query` and the explicit raw `/query?` prefix select a query-inspection handler.
It returns ordered `[name,value]` arrays, preserving duplicate keys. The helper
uses form-style `+`/single percent decoding with strict UTF-8; it does not decode
or normalize the path. Known decoding errors return JSON 400; query limits return
414. Other recoverable errors retain the existing handler recovery path.

External authorization still compares the complete raw target first. The example
policy grants only `/query` and `/query?tag=one&tag=two`; other query strings require
explicit grants. Equivalent decoded query spellings are not interchangeable grants.
The independent fixtures grant extra test targets deliberately and prove that
an ungranted lower-case escape spelling remains 403. Host policy already forbids
malformed escapes and target grants above 256 bytes; application tests use invalid
decoded UTF-8 and a 33-field query within the host's limit instead.
