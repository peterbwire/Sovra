# Sovra HTTP server helpers

Experimental pure Sovra local library for version-four host request descriptions.
Use `--experimental-generics --experimental-data`. A consumer manifest declares:

```toml
[dependencies.server]
path = "path/to/stdlib/http-server"
```

Import `use server::request;` and call `server::request::method(value)`,
`target(value)`, `body(value)`, `body_text(value)` or `body_json(value)`.
Each returns `Result<T,Error>` for String, String, Bytes, String or JsonValue.

Method and target preserve exact nonempty strings, including method case, query
strings and escapes. Missing/null/wrongly typed selected fields and empty dispatch
keys return `http_request_value`. Each accessor checks only its selected field;
these helpers do not validate an entire request, HTTP grammar, URLs, headers,
authentication or permissions. Use the trusted host for those boundaries.

Body readers use strict Base64, UTF-8 and JSON decoders in order and propagate
errors, including their offsets. Raw bytes may be non-UTF-8; text decoding is
explicit, without replacement or normalization. Empty bytes/text are valid;
empty JSON is invalid. No Content-Type inference or content decompression occurs.
Repeated reads leave the input unchanged. Existing compiler/VM resource limits
apply; no network or filesystem host operation is performed.

Validation: `python3 scripts/test-http-server-library.py` runs a separate local
package consumer's fifteen named tests, CLI execution and a native executable after
removing both source trees and clearing PATH. See the
[acceptance contract](../../docs/design/G14_SERVER_REQUEST_LIBRARY.md).
The HTTP reference server now uses these readers for method, target and JSON
echo handling, and the JSON response constructor for outgoing replies. Arbitrary
headers and middleware remain separate work.

## Pure response constructors

Import `use server::response;` to call:

- `server::response::bytes(status, body)` with Bytes: application/octet-stream.
- `server::response::text(status, body)` with String: text/plain; charset=utf-8.
- `server::response::json(status, body)` with JsonValue: application/json.

Each returns `Result<JsonValue,Error>` containing only `status`, `headers` and a
Base64 `body`. Header values are plain strings as required by the host response
input schema (they are not the Base64-encoded received-header representation).
These are descriptors, not complete host commands or serialized HTTP responses.
No handle, operation, authority, Content-Length or Connection field is supplied.

Final status must be 200..599 (`http_response_status` otherwise). For 204, 205
and 304, nonempty bodies refuse with `http_response_body`. Empty bytes/text work;
JSON null serializes to four bytes and therefore refuses for these statuses.
Text and bytes remain exact; JSON uses the existing serializer. Codec/VM errors
propagate. Inputs remain unchanged across repeated construction.

The host independently validates descriptors, owns HEAD/bodyless framing and
resource limits, and performs I/O. This library grants no authority and has no
host calls. Arbitrary headers, streaming and sending helpers are not implemented.
See the [response acceptance contract](../../docs/design/G14_SERVER_RESPONSE_LIBRARY.md).

## Received request header lookup

`server::request::header_values(request, name)` returns `Result<[Bytes],Error>`.
It reads the received-header **object array** (`name`, Base64 `value`), not outgoing
response pairs. ASCII case-insensitive matching preserves duplicate order and
raw decoded bytes, including empty/non-UTF-8 values. Missing matches and empty
arrays yield an empty result. It never joins values or strips/normalizes contents.

Query names must be nonempty ASCII HTTP tokens (`http_header_name` on failure).
Missing/non-array headers, missing/wrongly typed entry fields and invalid entry
names return `http_request_value`; malformed Base64 propagates its codec error.
Every entry is checked, including late/unmatched entries, before returning values.
At most 64 headers are accepted (`http_request_headers` above that), matching the
current host ceiling. Existing VM work/byte limits still apply. Unrelated object
fields are ignored; this is not whole-envelope or HTTP field-value validation.

Inputs remain unchanged. Authentication, protocol validation and Authorization
redaction remain with the host; lookup cannot recover redacted credentials or
merge discarded trailers. Caller-created JSON is not trusted identity metadata.
See [acceptance](../../docs/design/G14_REQUEST_HEADERS.md).
