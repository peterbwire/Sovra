# Experimental HTTP response helpers

This consumer tests the local Sovra HTTP client package's strict text/JSON body
decoding and duplicate-preserving header lookup. It grants no network authority.
Keeping response tests separate from request/authority tests leaves each package
within the existing compiler test budget.

From the repository root:

```sh
svr test --experimental-generics --experimental-data examples/http-client-responses
python3 scripts/test-http-client-decoding.py
```

The Python check executes the same six response tests through CLI and native
launches. Before native startup it removes the copied application and library
sources and clears PATH. Linux native execution is the verified scope. No HTTP
server, TLS, additional-platform or production qualification is implied.
