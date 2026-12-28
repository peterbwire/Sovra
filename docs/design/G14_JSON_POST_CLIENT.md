# G14 controlled JSON POST

Acceptance before implementation:

- Optional content_type on http.post accepts exactly application/octet-stream or
  application/json. Omission preserves binary behavior. Reject wrong types,
  parameters, case variants, controls and arbitrary media types before connect.
  Other operations do not accept this field. No arbitrary-header API is added.
- Content-Length remains the decoded byte count. Body/head limits, grants,
  immutable partial writes, deadline/poll ownership and no-retry behavior persist.
- Add start_post_json(port,target,JsonValue): use the existing strict JSON
  serializer and UTF-8 Bytes conversion, then bounded Base64 host transport.
  The raw host only labels media type; it does not validate arbitrary body bytes
  as JSON. The typed helper guarantees serialization of its JsonValue input.
- Verify binary default compatibility, JSON wire bytes and Unicode byte length,
  malformed option preflight/no connection, authority, and CLI/native consumers.

Status: implemented in the experimental Linux profile. Focused host/parser,
Sovra package and independent-peer binary/JSON CLI/native checks pass. See the
2026-12-04 final acceptance entry in ../DEVELOPMENT_LOG.md for commands and scope.
