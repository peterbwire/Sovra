# G14 restricted JSON media gate

Acceptance before editing: add opt-in `require_json_content_type(request)` to the
middleware package. Preserve the existing exact gate and live `/json` route.

Reviewed RFC 9110 sections 5.6.3/5.6.6/8.3.1 and RFC 8259 section 11:
https://www.rfc-editor.org/rfc/rfc9110.html#section-8.3.1
https://www.rfc-editor.org/rfc/rfc8259.html#section-11

Accept one Content-Type value, at most 256 bytes, matching application/json with
ASCII-insensitive type/subtype. Allow outer SP/HTAB and whitespace around the
semicolon, and optionally one case-insensitive charset=utf-8 parameter, with an
unescaped quoted or token value. No whitespace around '/', within tokens or
around '='. Require the entire value to match. Empty/missing, unsupported or
malformed values return the existing JSON 415; duplicate headers return 400.
Malformed header metadata/Base64 errors propagate before decisions.

This is deliberately a restricted profile, not a general MIME parser. RFC 8259
defines no charset parameter: UTF-8 compatibility acceptance does not introduce
charset negotiation/transcoding. Other parameters, duplicate parameters,
quoted-pair escapes, suffix types and non-UTF-8 charsets are outside this profile,
even where a general media parser could recognize them. Values over 256 bytes
return 415; existing header/VM limits remain in force.

Use bounded byte scanning and unchanged Result<Option<JsonValue>,Error> decisions;
perform no host call/body parsing/authentication. Test accepted casing/OWS/token/
quote variants, malformed/trailing/parameter confusion, 256/257 boundaries,
duplicates/codec errors, immutable inputs and explicit handler short-circuiting.
Run independent CLI/native consumers after source removal. No language/host changes.

## Explicit route adoption acceptance (2026-12-12)

Before editing: add `/json-media` as a separate echo alias using the restricted
JSON media gate after the existing body-size gate. Preserve `/json` byte-exact
policy and legacy `/echo`. Add only the new exact target to external example
policy; no embedded grants. Independent CLI/native peers must cover value-case
and quoted-charset acceptance, missing/duplicate/unsupported media, duplicate
parameters, exact 256/257-byte values, malformed JSON and 413 precedence. Retain
legacy route/authentication/lifecycle tests and source-free native startup.
This is demonstration of an existing opt-in profile, not full MIME conformance.
