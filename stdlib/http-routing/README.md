# Experimental exact HTTP routing foundation

Add a local dependency on this directory and import `routing::routes` (using your
chosen dependency alias). `Route<T>` contains method:String, target:String and
value:T. `select<T>(routes,method,target)` returns Result<Option<T>,Error>.

At most 64 routes are accepted. Method and target are nonempty, opaque dispatch
keys matched exactly. A match returns Some(payload); a miss returns None. Empty
queries/table keys and duplicate method/target pairs fail, even when a match
appears earlier in the table. Error codes are http_route_key,
http_route_duplicate and http_route_limit. Every selection validates the whole
table. Existing finite compiler/VM budgets still apply; there is no caching or
mutation of caller data.

The payload can be an integer or other supported value used by application
handler selection. This library does not add first-class callable handler values.
It does not normalize case, percent escapes, queries or trailing slashes, insert
HEAD/GET fallback, parse URLs, validate HTTP syntax, grant authority or implement
middleware. A transport must validate actual HTTP requests before dispatch.

Run the consumer from the repository root:

```sh
svr test --experimental-generics --experimental-data examples/http-routing
python3 scripts/test-http-routing.py
```

The verified scope is the experimental Linux profile. The native consumer removes
both application and library source and clears PATH before launch. The reference
HTTP server now uses this package for health/echo/failure selection. Its three
entries use the current admitted request method to preserve its existing
target-only handler behavior. HTTP access policy still owns method grants;
applications can instead supply distinct explicit method entries.
