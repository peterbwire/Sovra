# Exact-routing package consumer

This application exercises `stdlib/http-routing` through a local package import.
It uses no network authority. Five tests cover exact method/target dispatch,
empty tables, generic payloads, late invalid/duplicate entries and 64/65-route
limits. Case, query, percent-escape, trailing-slash and HEAD distinctions remain
explicit. The runnable main executes the same tests.

```sh
svr test --experimental-generics --experimental-data examples/http-routing
python3 scripts/test-http-routing.py
```

This demonstrates a dispatch library, not a deployed server, URL parser or
middleware framework. The loopback reference server also consumes the package; middleware remains open.
