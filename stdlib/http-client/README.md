# Experimental Sovra HTTP client package

Add a local dependency pointing to this directory and use `http::client`.
The checked data profile is required.

- `get_https(endpoint, target)` synchronously returns `Result<JsonValue,Error>`
  containing the completed response, usable with the existing response helpers.
  Both strings are JSON-encoded; the endpoint selects an external loopback TLS
  grant. It cannot supply trust, ports or certificate names. Errors propagate
  unchanged. No polling/close is needed. See the [experimental HTTPS contract](../../docs/reference/https-client-v4.md)
  for TLS, deadline, size and platform limits; redirects are not followed.
- `start_get(port, target)` returns the execution-owned handle as JsonValue Int.
- `start_head(port, target)` returns the same kind of handle for a HEAD request;
  its completed response contains headers and an empty body.
- `start_get_discarding_trailers(port, target)` explicitly validates and discards
  bounded trailers. It does not retain metadata or verify digests/signatures.
  Ordinary `start_get` continues to reject nonempty trailers.
- `start_post(port, target, body: std::Bytes)` sends a bounded binary POST with
  host-owned Content-Length and application/octet-stream Content-Type.
- `start_post_json(port, target, value: std::JsonValue)` serializes UTF-8 JSON
  and selects application/json; framing and limits remain host-owned.
- `start_put` / `start_patch` send bounded Bytes bodies under the same rules.
- `start_put_json` / `start_patch_json` serialize JsonValue bodies as ordinary
  application/json; this is not JSON Patch or Merge Patch support.
- `start_get_with_accept` and `start_post_json_with_accept` request either
  application/json, application/octet-stream or text/plain. Accept does not guarantee the
  response format; callers still inspect the response.
- `start_delete(port, target)` / `start_options(port, target)` send bodyless
  requests; their responses may contain bodies. OPTIONS requires a path, not `*`.
- `start_post_text` / `start_put_text` / `start_patch_text` take a String and send
  bounded UTF-8 bytes as text/plain; charset=utf-8, with byte-based framing.
- `start_get_with_origin(port,target,origin)` sends a bounded serialized Origin.
  This is caller metadata; it does not authenticate the caller or enable TLS.
- `poll(handle)` returns Null while pending, then the host response object.
- `close(handle)` releases a pending exchange explicitly.

The package JSON-encodes targets before calling the version-four host.
Connection grants, request validation, budgets, deadlines and cleanup are
enforced by that host. Applications drive polling and pacing and decode response
fields according to docs/reference/http-client-v4.md. Host errors propagate
through Result. Completion consumes the handle.

The consumer in examples/http-client-library checks package resolution and
denied execution without a network grant. The health probe in
examples/http-loopback/client uses this package for start, poll and close.
The Linux health integration tests copy the actual package into their fixture
and exercise the reference server and an independent peer through CLI/native
launches. Applications must retain the package dependency when building.

Typed field helpers are also available. status(response) returns Result<Int,Error>
for a status in 200 through 599. body(response) returns Result<Bytes,Error>
using strict Base64 decoding. Missing or incorrectly typed fields return
http_response_value. Base64 errors retain the existing codec error.
These helpers validate their individual fields. The header_at and validate
helpers below provide header access and response-value validation.

Consumer tests cover status boundaries 200/599, out-of-range 199/600, missing
and incorrectly typed fields, malformed/noncanonical Base64, empty bodies and
binary 0xff preservation. Run from the repository root:

```sh
target/debug/svr test --experimental-generics --experimental-data examples/http-client-library
```

header_at(response, index) returns Result<Header<Bytes>,Error> for a zero-based
wire-order entry. Duplicate names and original spelling are retained, and the
value is decoded as binary bytes. Missing headers, invalid indexes, malformed
pairs and invalid Base64 return errors. This accessor validates the selected
pair's shape and encoding. HTTP field-name/value protocol validation remains
the host parser's responsibility. It does not validate other entries.

validate(response) returns Result<Bool,Error>, succeeding with true after checking
status, decoding the body and validating the shape and Base64 value of every
header pair. Missing fields and malformed later entries return an error.
Extra object fields are allowed. The helper validates the public value shape
and codecs. Network framing, field syntax, byte limits and deadlines are
enforced by the HTTP host before publication. Manually constructed JSON values
do not acquire protocol-validity guarantees by calling this helper.

The health probe now uses validate/status/body instead of local field decoders.
Run python3 scripts/test-http-client-library.py for independent TCP-peer CLI
checks of successful status/body handling and application-level rejection.


`body_text(response)` explicitly decodes the body using strict UTF-8;
`body_json(response)` then applies the existing strict JSON parser. Errors from
body shape, Base64, UTF-8 and JSON propagate. Empty text succeeds; empty JSON,
duplicate JSON keys and invalid encodings fail. Neither helper checks status or
Content-Type, decompresses data, replaces invalid bytes or modifies the response.
Callers choose the appropriate decoder and retain `body` for raw bytes.

Run `python3 scripts/test-http-client-decoding.py` to execute decoder tests as a
CLI application and a standalone native executable, removing both the copied
application and library source before native launch.


`header_values(response,name)` returns `Result<[Bytes],Error>` with every matching
header value in wire order. Names use ASCII case-insensitive matching; duplicates
are not joined or overwritten, and binary values are not converted to text.
No match (including an empty headers array) returns an empty array. An empty
matched value remains a one-element array containing empty Bytes.

The query must be a nonempty HTTP token; invalid queries return http_header_name.
Every stored pair, name and Base64 value is checked, even after a matching value
or for an unmatched header. Malformed entries refuse instead of returning partial
results. Header value protocol validation still belongs to the host parser;
lookup on manually constructed JSON is not a complete HTTP validity check.
`header_at` retains its existing indexed-access behavior and original spelling.
The existing decoder consumer script also checks lookup in CLI/native execution.


Response-decoding and header-lookup assertions live in
`examples/http-client-responses`, separate from the 26 request/authority and
base-accessor tests in `examples/http-client-library`. Run both packages with
`svr test --experimental-generics --experimental-data`. This preserves the
compiler's existing per-package test limit; the native helper script uses the
response consumer directly. G14 qualification checks/tests both packages and
runs the native helper script.

HTTPS library acceptance is exercised in `tests/https_source_v4.rs` against an
independent Python/OpenSSL peer. Fixed-length, chunked and informational responses
retain text/byte decoding and binary header lookup. Redirects return status/body
without following Location. Invalid JSON bodies remain decoder errors. Conflicting
lengths, extra bytes, short bodies, unauthenticated EOF and lower body limits
propagate their host errors instead of publishing partial descriptors. Run:

```sh
cargo test --locked --test https_source_v4 library_https -- --test-threads=1
```

These are Linux loopback tests; they do not establish general Internet or
other-platform HTTPS support.

The HTTPS consumer also verifies valid JSON containing Unicode and an integer
above JavaScript's exact Number range. Invalid UTF-8 preserves raw bytes and
returns `utf8` from both text and JSON decoding; duplicate JSON keys return
`json_duplicate`. Repeated decoding leaves the response descriptor and raw body
unchanged. Content-Type alone never guarantees that decoding succeeds.
