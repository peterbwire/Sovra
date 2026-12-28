# Sovra HTTP middleware foundation

Experimental pure Sovra application middleware using existing named calls.
It requires `--experimental-generics --experimental-data` and depends locally on
[the server helpers](../http-server/README.md).

```toml
[dependencies.http]
path = "path/to/stdlib/http-middleware"
```

Import `use http::middleware;` and call
`http::middleware::limit_body(request, max_bytes)`.
The result is `Result<Option<JsonValue>,Error>`:

- `None`: the decoded body is at most max_bytes; continue to the next application
  stage explicitly.
- `Some(response)`: stop the pipeline and use the fixed JSON 413 descriptor with
  `{"error":"payload_too_large"}`.
- `Err`: invalid configuration, malformed body field/Base64, or resource failure.
  Negative limits return `http_middleware_limit`; request/codec errors propagate.

The gate counts decoded bytes inclusively, including binary data. Zero accepts
an empty body. Unicode text is counted in bytes, not characters. It does not
parse JSON, invoke a handler, send a response or mutate the request. Application
code chooses its stage order and explicitly returns an early response; see the
[independent consumer](../../tests/fixtures/http-middleware/main.svr).

This gate runs **after receive**, once the host has already admitted and read the
body. It does not prevent upload allocation or replace host body limits,
authentication, framing checks or rate admission. Configuring a larger limit
cannot expand host/VM authority or budgets. No callbacks, implicit pipeline,
streaming, arbitrary headers or new language semantics are provided.

Run `python3 scripts/test-http-middleware.py` for seventeen named tests, CLI execution
and native execution after deleting copied app/library sources and clearing PATH.
See the [design and acceptance](../../docs/design/G14_MIDDLEWARE.md).
The HTTP reference server uses this gate with an explicit 1,024-byte application
limit after host receive and before handler dispatch. General callback composition
and streaming remain outside this foundation.

## Exact Content-Type gate

`http::middleware::require_content_type_exact(request, expected)` returns the same
`Result<Option<JsonValue>,Error>` decision shape. `expected` must be nonempty
(`http_middleware_type` otherwise). One Content-Type value matching its UTF-8 bytes
returns None. No value or a mismatch returns a JSON 415 descriptor with
`unsupported_media_type`. Multiple values, even identical ones, return JSON 400
with `ambiguous_content_type`. Malformed header metadata/codec errors propagate;
the complete header list is validated before any decision. Inputs stay unchanged.

This is **byte-exact application policy**, not a MIME parser: header names are
case-insensitive, but value case, whitespace and parameters are not normalized.
For example, expecting `application/json` refuses `Application/JSON` and
`application/json; charset=utf-8`, even though these may be valid media types.
Applications requiring semantic media-type matching need a separately specified
parser. No sniffing, body parsing, authentication or pre-body admission occurs.

The reference server enables this gate only on exact `/json`, after the body-size
gate. Existing `/echo` clients without Content-Type remain compatible. The example
external policy explicitly admits `/json`; no grants are embedded. See the
[acceptance contract](../../docs/design/G14_CONTENT_TYPE_GATE.md).

## Restricted JSON media profile

`http::middleware::require_json_content_type(request)` offers a separate opt-in
profile. It accepts a single Content-Type of `application/json` case-insensitively,
with outer SP/HTAB and optionally one `charset=utf-8` parameter. Parameter names
and UTF-8 spelling are case-insensitive; an unescaped quoted `"UTF-8"` also works.
SP/HTAB may surround the semicolon, but not `/`, `=` or tokens. The whole value
must match, and its decoded length must not exceed 256 bytes.

Missing, malformed or unsupported values return JSON 415; duplicate headers
return 400. Header metadata/codec errors propagate. Other parameters, duplicate
parameters, quoted escapes, suffix media types and other charsets are outside
this profile. RFC 8259 defines no JSON charset parameter: accepting UTF-8 here
is compatibility policy, not negotiation or transcoding. Body parsing remains
separate, as do host admission and authentication.

The byte-exact gate and existing `/json` route remain unchanged. The separate
`/json-media` reference route opts into this profile explicitly, after its body
limit; other applications must opt in as well. See the
[design and standards references](../../docs/design/G14_JSON_MEDIA_GATE.md).

## Fixed-order JSON request guard

`guard_json(request, max_bytes)` composes `limit_body` followed by
`require_json_content_type`, returning the same `Result<Option<JsonValue>,Error>`.
A body-limit error or 413 returns immediately without examining headers. Otherwise
the media gate returns its existing None/400/415/error result. The first failure
wins; this is intentional application policy, not complete request validation.

The guard does not parse JSON: after None, the application may call
`server::request::body_json` and handle its independent decoding error. Empty and
malformed JSON bytes can pass the guard. Repeated calls leave the request unchanged.
This is pure post-receive composition with a fixed order; host limits and grants
remain authoritative. Existing separate gates retain their behavior. The `/json-media` reference route
now uses this guard after the existing global body gate; other routes are unchanged.
General callback middleware and streaming remain planned.
