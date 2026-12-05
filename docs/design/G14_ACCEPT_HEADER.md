# G14 controlled Accept header

Acceptance before implementation:

- All constructed GET/HEAD/POST/PUT/PATCH operations optionally accept an accept
  String equal to application/json or application/octet-stream. Omission emits
  no Accept header. No lists, parameters, wildcard, case variants or controls.
- The option composes with existing content_type and GET discard_trailers flags.
  Bound host request objects to seven fields; exact per-operation field and
  duplicate checks remain. Other operations refuse the new field.
- Validate before connection and again at header construction. Count the generated
  line against the head-byte limit. Do not allow arbitrary framing/auth headers.
- Negotiation is advisory: a server may return another representation or 406.
  No response validation/conversion, retry, authority or lifetime change follows.
- Add Sovra helpers for GET and JSON POST with explicit Accept choices. Verify
  both allowed values, omitted defaults, invalid preflight, composition, exact
  wire bytes/head bounds, and independent checked-source/native consumption.

Status: implemented in the experimental Linux profile. Focused host/client and
Sovra package tests pass, including advisory response handling. Independent
CLI/native peers qualify GET and JSON POST Accept helpers. See the 2026-12-05
final acceptance entry in ../DEVELOPMENT_LOG.md for commands and unverified scope.
