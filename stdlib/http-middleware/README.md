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

Run `python3 scripts/test-http-middleware.py` for five named tests, CLI execution
and native execution after deleting copied app/library sources and clearing PATH.
See the [design and acceptance](../../docs/design/G14_MIDDLEWARE.md).
The HTTP reference server uses this gate with an explicit 1,024-byte application
limit after host receive and before handler dispatch. General callback composition
and streaming remain outside this foundation.
