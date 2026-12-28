# Experimental loopback HTTPS GET (v4)

The explicit generic/data execution profile supports one synchronous HTTPS GET
through `std::host_call`. The qualified loopback Linux profile connects to 127.0.0.1, uses TLS
1.3 and HTTP/1.1, and requires an external named endpoint and captured DER trust.
It is not general Internet HTTPS, a production identity service or a mobile API.

## Policy and request

Example external policy (replace the absolute trust path and local port):

```json
{"version":4,"tls_clients":[{"alias":"api","port":47124,"server_name":"fixture.test","trust_file":"/absolute/path/root.der"}]}
```

The trust file contains one DER certificate, 1–65536 bytes. Policy loading captures
and validates the bytes before execution. Parent directories are trusted operator
inputs; the guarded open rejects a final symlink/special file on Linux. No ambient
root store is used. Up to 16 endpoints are allowed; aliases are 1–64 ASCII letters,
digits, underscores or hyphens. Ports are 1–65535 and certificate names use bounded
ASCII DNS labels. Duplicate aliases and same-port/name identities refuse. See the
[TLS design and dependency record](../design/G14_TLS_CLIENT_PLAN.md) for full bounds.

The source request has exactly four fields:

```sovra
fn fetch() -> std::Result<std::JsonValue, std::Error> {
    let request = std::json_parse("{\"version\":4,\"op\":\"https.get\",\"endpoint\":\"api\",\"target\":\"/status?x=1\"}")?;
    return std::host_call(request);
}
```

The reusable local `stdlib/http-client` package provides
`http::client::get_https(endpoint, target) -> Result<JsonValue,Error>`. Add it as
an `http` dependency and `use http::client;`. It JSON-encodes both arguments and
returns the completed descriptor directly, preserving host errors. Existing
`status`, `body`, `body_text`, `body_json` and header helpers accept the response.

Use `std::json_stringify` when inserting variable strings into request JSON.
The request cannot supply a port, certificate name, trust path, headers, credentials,
proxy or redirect option. The target is a bounded raw origin-form path/query:
absolute URLs, network-path URLs, fragments, spaces and control bytes refuse.
Neither `listen_ports` nor `connect_ports` authorizes HTTPS; TLS grants also do
not authorize plaintext access. Missing aliases fail before connection.

## Response and limits

Success returns the existing HTTP client descriptor: integer `status`, ordered
`headers` as `[name, Base64-value]` pairs, and Base64 `body`. Existing response
helpers in the [HTTP client package](../../stdlib/http-client/README.md) can inspect
that value. GET returns the final descriptor directly, not a polling handle.
HTTP error/redirect status is data; redirects are not followed automatically.

The grant determines Host, SNI and certificate validation. TLS verification and
HTTP framing must both succeed, including authenticated TLS close_notify. TCP EOF
without it fails even if an HTTP body appears complete. Shared HTTP parsing admits
its bounded fixed-length, chunked and informational response profile and rejects
ambiguous lengths, extra/truncated bodies and exceeded limits.

A stream reservation spans connect, handshake and exchange. Network byte/time
limits can narrow the transport. Total collected response plaintext is capped at
64 KiB or the lower network allowance. Existing HTTP head/body/work limits still
apply, and HTTP I/O operations narrow TLS pump steps. There is one aggregate
deadline. VM checkpoints and the sticky host stop flag apply throughout I/O;
provider/parser calls are bounded but not preemptible mid-call. Failures discard
partial results and release the stream. Existing VM JSON/materialization admission
also applies before returning a Sovra value.

## Execution and acceptance

Use the existing explicit toolchain flags and external policy:

```sh
svr run --experimental-generics --experimental-data --locked --host-policy policy.json app
svr build --experimental-generics --experimental-data --locked --emit exe --output https-client app
./https-client --host-policy policy.json
```

`tests/https_source_v4.rs` covers real Sovra execution, absent authority, rejected
request overrides, VM cancellation after an authenticated request and response
materialization refusal. `tests/tls_host_v4.rs` and `tests/tls_transport_v4.rs`
cover the independent Python/OpenSSL peer and transport failure paths. Native
acceptance uses external policy/trust after project deletion and clears PATH.
The full Linux qualification through `74acd22` predates the library wrapper.
Wrapper acceptance additionally covers independent CLI/native consumers with
the copied package removed before native launch, and argument encoding/error
propagation. Fresh full qualification, additional OS execution, remote/DNS support, trust lifecycle,
streaming/pooling and production deployment remain separate gates.

## Explicit-address implementation progress

The [approved remote strategy](../design/G14_REMOTE_HTTPS_PLAN.md) now captures
separate `remote_tls_clients` grants and has an exact-address trusted connection
path. It uses the same certificate/trust and alias/target boundary, with no DNS or
redirect following. Policy and trusted-host tests pass against controlled loopback
addresses. Explicit-address source/CLI/native consumers now run against 127.0.0.2 using the
same alias/target library API. The native binary executes with external policy
and trust after app/library removal, with PATH cleared, and refuses without a
policy. Source tests preserve certificate-name and truncated-response errors.
This is loopback-address evidence; cross-machine/routed-network acceptance remains pending. Full expanded Linux
qualification passed at `08566d1`; see [evidence](../G14_QUALIFICATION.md). It does not establish general remote support.
