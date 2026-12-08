# G14 bounded binary POST client

Acceptance before implementation:

- Add http.post with exactly version/op/port/target/body. Body is canonical
  Base64, decoded under http.request.body_bytes before connecting. Empty bodies
  are supported. The same body limit also continues to bound response storage.
- The host constructs POST, Host, Connection: close, Content-Length and fixed
  Content-Type: application/octet-stream. No caller-controlled header/framing,
  streaming request body, retry, redirect or new connection authority.
- The generated head fits the existing head-byte ceiling independently of body
  size. Request bytes are immutable while queued; short writes advance the exact
  suffix under one existing connection/send/receive deadline and poll budget.
- Response framing follows ordinary non-HEAD rules. Default trailer refusal
  applies; the GET-only discard option is not added to POST in this slice.
- Add start_post(port, target, body: Bytes) to the local Sovra package. Validate
  binary and empty payloads, exact wire framing, malformed/oversized body and
  invalid target refusal before connect, grant isolation and cleanup.
- Exercise checked-source/native clients against an independent TCP peer that
  validates the actual body bytes and returns existing supported response modes.

No language syntax, dependency or general-purpose HTTP header API is added.

Status: implemented in the experimental Linux profile. Focused host/parser and
Sovra package tests, plus independent-peer CLI/native binary POST checks pass.
See the 2026-12-04 development-log entry for commands and unverified scope.
