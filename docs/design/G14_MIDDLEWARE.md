# G14 bounded middleware

Status: incremental foundation; callback middleware remains planned.

Current functions are named calls, not first-class values (see the language
specification). Use explicit application sequencing instead of adding callbacks,
syntax, host operations or implicit authority. Middleware cannot replace host
framing, transport limits, authentication or pre-body admission.

## First slice acceptance, before implementation

A local pure Sovra package depends on the existing server helper package.
`middleware::limit_body(request, max_bytes)` returns Result<Option<JsonValue>,Error>:
None continues; Some is a fixed JSON 413 descriptor. Reject negative limits with
`http_middleware_limit`. Decode the selected body through the strict request
reader and compare actual byte length inclusively. Count bytes, not characters
or the Base64 string length. Empty bytes are allowed at zero. Preserve malformed
request/codec errors. Resource exhaustion remains an error under existing VM
limits, not a 413 fallback. Never execute a handler or host operation internally.

This is a post-receive application payload gate: the host has already read the
body. It does not prevent upload allocation, provide streaming, authenticate,
validate whole requests, change CORS or bypass external policy. Large configured
limits cannot expand the host or VM limits. Input remains unchanged.

Independent consumer acceptance: empty/exact/over limits, Unicode/binary bytes,
negative limits, malformed fields/Base64, repeated reads, exact 413 shape and
explicit short-circuit sequencing that skips JSON parsing on an oversized
malformed JSON body. Small malformed JSON must still reach and fail the handler.
Run source tests, CLI and native after copied sources are removed and PATH cleared.
Keep the live reference server unchanged until a separate integration contract.

## Remaining sequence

1. Integrate an explicit application body policy and independent HTTP peer checks.
2. Define additional pure request/response transformations only for demonstrated
   consumer needs, with explicit order, error propagation and immutable inputs.
3. Add pipeline composition only after evidence shows named calls insufficient.
   First-class callable semantics require separate governance approval.
4. Keep production authentication, TLS, rate admission and transport defenses in
   their reviewed host boundaries. Middleware does not complete G14.

## Reference-server integration acceptance (2026-12-12)

Before editing: apply an explicit 1,024-byte decoded-body application limit after
host receive/authentication and before any handler. At or below the limit retain
existing routing/error behavior; above it return the middleware's JSON 413 without
parsing the handler payload. Host limits and policies remain unchanged; this does
not protect upload allocation. Test exact-limit Unicode JSON, oversized malformed
JSON (413), and small malformed JSON (existing 500) through independent CLI/native
peers. Preserve authentication and operator lifecycle tests. Copy the transitive
middleware dependency in fixtures and delete it before source-free native startup.
No compiler, host, language or authority changes.

## Fixed-order composition

The reusable `guard_json(request,max_bytes)` explicitly runs the existing body
limit first, returning its error or 413 without reading headers, then applies the
restricted JSON media gate. It retains the existing result shape, does not parse
the body or mutate input, and introduces no callback or compiler mechanism.
The independent consumer checks size-before-header precedence, media decisions,
invalid configuration/fields, repeated reads and acceptance of invalid JSON bytes
for later handler decoding. Its CLI/native harness now requires 17 named tests.
This closes only fixed-order library composition; general middleware remains open.
