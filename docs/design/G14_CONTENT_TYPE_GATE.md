# G14 exact Content-Type middleware

Acceptance before editing: add `require_content_type_exact(request, expected)`
to the pure middleware package, using the existing request header lookup.

This is explicit byte-exact application policy, not a general media-type parser.
Require a nonempty expected String (`http_middleware_type` otherwise). Compare its
UTF-8 bytes with the one published Content-Type value. Header names match ASCII
case-insensitively; values are not case-folded, trimmed, parameter-parsed or joined.
Applications choosing this gate intentionally restrict allowed representations;
valid alternative casing or parameters may therefore be refused.

Return None to continue for exactly one matching value. Return fixed JSON 415
(`unsupported_media_type`) for no value or a mismatch, including an empty value.
Return fixed JSON 400 (`ambiguous_content_type`) for multiple values, even if
identical. Missing/malformed header arrays and codec failures remain errors, not
HTTP refusals. Validate the full header list before making any decision.

Use Result<Option<JsonValue>,Error>, preserve input, and perform no host calls,
body parsing, authentication or sniffing. This is post-receive middleware; no
pre-body admission claim. Keep the reference server unchanged so existing clients
that omit Content-Type retain behavior. Integration requires a separate explicit
route policy; do not silently narrow all routes.

Test exact success and repeated reads, mixed header-name case, missing/mismatched/
empty/binary values, parameter and value-case distinctions, duplicate 400, invalid
configuration, malformed/late headers and explicit short-circuit before JSON
handler parsing. Execute independent source tests, CLI and source-free native.

## Explicit route integration acceptance (2026-12-12)

Before editing: add `/json` as an explicit alias of JSON echo with the exact
`application/json` gate. Keep `/echo` and other routes unchanged. Order is host
policy/authentication/receive, the existing 1,024-byte application gate, then
Content-Type only for exact `/json`, then handler parsing. Add `/json` to the
example's external target allowlist; do not embed grants. Retain 413 precedence,
415 for absent/mismatched values, duplicate 400 and matching malformed-body 500.
Prove these through CLI/native independent peers, retaining legacy echo cases,
authentication/lifecycle checks and source-free native launches. No host or
language semantics changes; no general MIME parser claim.
