# G14 pure response construction

Acceptance before editing (2026-12-10):

- Add pure `server::response::bytes`, `text` and `json` constructors returning
  Result<JsonValue,Error> descriptors with status, headers and Base64 body.
  These are response fields, not complete host commands or wire bytes.
- Use fixed application/octet-stream, text/plain; charset=utf-8 and application/json
  Content-Type respectively. No arbitrary headers, handle, host call or authority.
- Accept final statuses 200..599; return `http_response_status` otherwise.
  Reject nonempty bodies for 204/205/304 with `http_response_body`, matching the
  existing host's bodyless rule. Never silently discard data. Empty bytes/text
  remain valid; JSON null is a nonempty serialized body.
- Preserve raw bytes and exact text; serialize JSON using existing strict APIs.
  Host remains responsible for final validation, HEAD, framing, limits and I/O.
- Verify exact descriptor shape, binary/Unicode/escaping, JSON values, status
  boundaries, bodyless statuses and repeated construction without input mutation.
- Extend the independent CLI/native consumer; remove copied source before native
  launch. Update copied package fixtures to include the new registered module.
  Keep reference-server response behavior unchanged until a later integration.
  No compiler, protocol, dependencies or language semantics changes.

## Reference-server response integration (2026-12-11)

Before editing: replace app-local status/header/Base64 construction with the JSON
response constructor. Keep the app's existing Reply<String> handler interface and
parse its JSON payload explicitly. Compose version/op/handle using JsonValue map
operations, leaving the actual host call in the application. Preserve existing
JSON bodies, Content-Type, status, HEAD framing, 404/500 recovery, authentication
and lifecycle. Test the pure command shape and malformed payload refusal, plus
independent ordinary/authenticated CLI/native peers and operator lifecycle tests.
Native tests must still delete app and both library sources before launching.
No new host operation, authority, protocol or language semantics.
