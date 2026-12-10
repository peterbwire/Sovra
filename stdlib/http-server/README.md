# Sovra HTTP server request readers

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
package consumer's five named tests, CLI execution and a native executable after
removing both source trees and clearing PATH. See the
[acceptance contract](../../docs/design/G14_SERVER_REQUEST_LIBRARY.md).
The HTTP reference server now uses these readers for method, target and JSON
echo handling. Response construction, headers and middleware remain separate work.
