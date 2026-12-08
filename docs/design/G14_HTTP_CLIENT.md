# G14 reusable HTTP client

The bounded A09 HTTP response reader supports explicitly granted loopback
connections. The health probe now uses structured status and body checks.
Applications can inspect status, headers and binary body independently.
The delivery sequence below records the design; implemented scope follows.

## Delivery order

1. Add a pure Rust response-head parser beside the existing request parser.
   Return borrowed status/header facts, body offset and framing. Reuse validated
   token and byte rules where they apply. Parsing has no network effects.
2. Add a response owner for outbound streams. Capture the request method and
   one monotonic exchange deadline. Polling retains partial bytes and charges
   cumulative work. Close on invalid framing, timeout, cancellation and explicit
   completion. The listener and server request owners retain their contracts.
3. Expose a checked response value to Sovra through a versioned host operation.
   Record the final operation schema and limits before enabling source access.
   Prove independent source and native consumers against a test server.
4. Replace the health probe's exact wire comparison with status/body assertions.
   Add a second consumer to demonstrate different status and header values.

## Initial protocol scope

Support one GET response with HTTP/1.1 status, case-insensitive field names,
Content-Length framing and a binary body. Admit bounded informational responses
before a final response, with a separate count and cumulative head budget.
HEAD and 204/304 body rules are implemented in the
[HEAD](G14_HEAD_CLIENT.md) and [bodyless](G14_BODYLESS_CLIENT.md) contracts. Refuse
101 upgrades and unsupported transfer encodings. A response with both
Transfer-Encoding and Content-Length must fail before body delivery. Initially
require one canonical Content-Length for responses that carry a body and
reject duplicate lengths. Bounded chunked responses now follow the
[chunked client contract](G14_CHUNKED_CLIENT.md). Close-delimited responses now follow their
[bounded EOF contract](G14_CLOSE_DELIMITED_CLIENT.md). Treat redirects as returned status data.

Use explicit lowerable head, line, header-count, body-byte, work and time
limits. Charge fragmented input against a cumulative exchange budget. Preserve
binary bytes through the host boundary and decode text only at the caller's
request. Permit a zero-length body. Refuse early EOF, numeric overflow, bare LF,
folded fields, invalid status syntax and bytes beyond the selected frame.

## Acceptance

- Feed every valid response at every split point, including CR/LF splits and
  multibyte body bytes. Require identical parsed facts across fragmentations.
- Verify malformed and ambiguous framing produces one bounded error with a
  stable offset. Cover duplicate lengths, conflicting framing, overlong lines,
  header floods, oversized bodies and exact-limit boundaries.
- Hold the peer open after a complete fixed-length body. The client must finish
  without waiting for EOF. Close early and require a truncation error.
- Exercise empty bodies, non-200 status, informational counts and binary output.
- Retain grant isolation, one connection per exchange and cleanup after every
  terminal path. Keep the existing raw stream tests in the qualification suite.
- Run Sovra source and standalone consumers, removing the native source project
  and tool search path before launch. Record supported OS and source revision.

The implementation uses the existing Rust runtime and checked data profile.
Remote hosts, DNS, TLS, redirects and connection pooling require separate
capability and lifecycle work under G14.

## Implemented parser foundation

The pure `parse_http_client_head` API now parses final GET response heads with
one Content-Length for body-bearing statuses. Bodyless 204/304 use the
[bodyless response contract](G14_BODYLESS_CLIENT.md). It borrows field bytes, returns the body offset and size,
and uses the existing lowerable HTTP head/line/header/body/work limits.
Incomplete heads return no metadata. EOF during a head is truncation.
The pure final parser refuses informational input and upgrades; the incremental
reader handles bounded informational prefixes.
Body assembly, response deadlines and the source host boundary are implemented below.
The parser tests are included in the G14 qualification command.

The complete-frame API now borrows the exact binary body after validating its
declared length. It returns incomplete until all declared bytes arrive, reports
truncation at EOF, and rejects extra bytes at the first trailing offset.
An empty body completes at the end of its head. Neither completion path waits
for EOF. The response owner below enforces socket deadlines and cumulative input work.

Boundary regressions verify exact head, line, header and body admission.
Reducing each relevant limit below the valid frame refuses with a limit error.
Unsupported upgrade and transfer-encoding profiles remain explicit refusals;
malformed status syntax and invalid field names retain fixed wire offsets.

The incremental `HttpClientBuffer` admits fragmented input against the
aggregate head/body ceiling and a cumulative work allowance. Failures are sticky
and completion is terminal. An incremental delimiter cursor scans new head
bytes; the complete head is validated once and its frame length retained.
Feeds charge new bytes plus one unit per call and reserve three head-length
units for head validation. Body fragments do not reparse the head. The response
accessor separately revalidates the completed borrowed view under parser limits.

The trusted `HttpClientReader` owns an outbound stream after request
transmission and uses a single monotonic response deadline capped at 30 seconds.
Each poll attempts one nonblocking read of at most 4096 bytes, narrowed to the
stream byte ceiling. Completion, error and cancellation drop the stream
reservation. Tests exercise completion while the peer remains open,
zero-deadline refusal, cancellation cleanup and a 64 KiB body fed one byte at a
time. The source host boundary below exposes these Rust APIs; verified request-method
custody is now retained for constructed GET/HEAD; wider protocol stages remain open.

## Source host boundary

The additive [version-four client response operations](../reference/http-client-v4.md)
now transfer outbound handles into exclusive response readers and return
status, byte-preserving headers and body through the existing checked JSON host
boundary. Poll count, parser limits and one response deadline are bounded.
GET is currently a caller declaration after raw writes, not a verified request
history. Automatic request construction and full exchange ownership remain open.


The health probe now uses the source host operations and checks status/body
independently of wire header formatting. Linux integration tests cover its CLI
and standalone generated executable against both the reference Sovra server and
an independent peer, including completion while the peer write half remains open.
Native launch removes the source package and clears PATH. Independent cases
also reject unexpected status and body content. A declared body above the probe
policy limit fails before body delivery or EOF. This qualifies the bounded
loopback consumer; automatic requests, remote transport and full HTTP remain open.


## Constructed GET/HEAD ownership

`http.get` and `http.head` validate a bounded origin-form target before connecting to an
explicitly granted loopback port. The host constructs the request with a derived Host
field and fixed close semantics, retains short-write progress and uses one
deadline and poll budget across connect/send/receive. The health probe uses this
path. Existing response-only transfer remains available without changing its
caller-declared GET contract. The current milestone does not add arbitrary
headers/bodies, remote transport, TLS, retries or redirect following.

## Reusable Sovra package

The local stdlib/http-client package exposes constructed GET/HEAD start, polling and
explicit close through the existing host operations. Typed helpers provide
status, binary body, indexed headers and validation of response-value fields.
The health probe consumes the package. A separate consumer exercises valid
values, missing/wrong types, bounds, duplicate headers and malformed Base64.
Broader protocol support and additional-platform qualification remain open.

Constructed GET now offers explicit bounded trailer discard under the
[client trailer contract](G14_CLIENT_TRAILER_DISCARD.md). Default clients still
refuse nonempty trailers; retained metadata and integrity verification remain
separate work.

The [binary POST contract](G14_POST_CLIENT.md) adds immutable bounded request
bodies under host-owned framing and the existing exchange owner. Custom content
types, arbitrary headers and streaming uploads remain separate work.

The [controlled JSON POST extension](G14_JSON_POST_CLIENT.md) adds a closed
binary/JSON media-type choice and a typed JsonValue helper. Arbitrary headers,
additional media types and streaming remain open.

The [PUT/PATCH extension](G14_PUT_PATCH_CLIENT.md) reuses bounded body construction
and response custody while preserving the actual request method. Controlled
additional headers and remaining methods stay open.

[Controlled Accept negotiation](G14_ACCEPT_HEADER.md) is available across the
constructed methods. It is advisory and introduces no response conversion or
arbitrary-header capability.

[Bounded DELETE and OPTIONS](G14_DELETE_OPTIONS_CLIENT.md) reuse bodyless request
construction and ordinary non-HEAD response handling. OPTIONS * remains unsupported.

[Plain-text Accept](G14_TEXT_ACCEPT.md) extends the closed response negotiation
choices without changing request body types or decoding responses.

[UTF-8 text requests](G14_TEXT_REQUESTS.md) add bounded String helpers for
POST/PUT/PATCH with explicit charset and byte-based framing.

[Explicit client Origin](G14_CLIENT_ORIGIN.md) reuses server validation and
adds caller metadata without granting authority or changing transport.
