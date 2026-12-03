# G14 reusable HTTP client

The next A09 milestone is a bounded HTTP response reader for an explicitly
granted loopback connection. The current health probe compares one complete
ASCII response. This milestone allows applications to inspect status, headers
and binary body independently.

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
Treat HEAD, 204 and 304 body rules explicitly before extending methods. Refuse
101 upgrades and unsupported transfer encodings. A response with both
Transfer-Encoding and Content-Length must fail before body delivery. Initially
require one canonical Content-Length for responses that carry a body and
reject duplicate lengths. Close-delimited and chunked responses remain later
increments. Treat redirects as returned status data.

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
one Content-Length. It borrows field bytes, returns the body offset and size,
and uses the existing lowerable HTTP head/line/header/body/work limits.
Incomplete heads return no metadata. EOF during a head is truncation.
Informational, upgrade and bodyless response statuses currently refuse.
Body assembly, exchange deadlines and Sovra exposure remain follow-up stages.
The parser tests are included in the G14 qualification command.

The complete-frame API now borrows the exact binary body after validating its
declared length. It returns incomplete until all declared bytes arrive, reports
truncation at EOF, and rejects extra bytes at the first trailing offset.
An empty body completes at the end of its head. Neither completion path waits
for EOF. Per-exchange socket deadlines and cumulative retry work remain the
responsibility of the planned response owner.

Boundary regressions verify exact head, line, header and body admission.
Reducing each relevant limit below the valid frame refuses with a limit error.
Unsupported informational/bodyless status profiles remain explicit refusals;
malformed status syntax and invalid field names retain fixed wire offsets.

The incremental `HttpClientBuffer` now admits fragmented input against the
aggregate head/body ceiling and a cumulative work allowance. Failures are sticky
and completion is terminal. It conservatively charges repeated validation over
all retained bytes, so highly fragmented large responses can exhaust work
before reaching the byte ceiling. Socket polling and exchange deadlines remain
the next integration step.

The trusted `HttpClientReader` now owns an outbound stream after request
transmission and uses a single monotonic response deadline capped at 30 seconds.
Each poll attempts one byte without waiting. Completion, error and cancellation
drop the stream reservation. This conservative first reader can exhaust the
accumulator work allowance on large responses because each byte causes
revalidation. Batched reads and retained head metadata are required before
general source exposure. Tests exercise completion while the peer remains open,
zero-deadline refusal and cancellation cleanup.
