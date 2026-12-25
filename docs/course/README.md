# Sovra course

Updated 2026-12-01. Learn the implemented language with the installed `svr`
toolchain, from a console project to tested libraries and persistent applications.

## Start and learn the language

1. [Install Sovra and create a project](getting-started.md)
2. [Functions, parameter types and local inference](functions.md)
3. [Numbers and widening](numbers.md)
4. [Strings and concatenation](strings.md)
5. [Control flow and Boolean logic](control-flow.md)
6. [Arrays and numeric assignments](arrays.md)
7. [Records and named types](records.md)
8. [Inline modules and function validation](modules.md)
9. [Test ordinary Sovra functions](testing.md)
10. [Format source files and packages](formatter.md)
11. [Check toolchain health](doctor.md)

## Build reusable applications

- [Compose library-style inline modules](library-foundations.md)
- [Consume and lock a local library package](local-packages.md)
- [Process arguments, interactive input and exit status](process-input.md)
- [Read and replace UTF-8 text files](text-files.md)
- [Decode text into checked values](text-decoding.md)
- [Display terminal-safe text](terminal-output.md)
- [Build a standalone CLI application](native-builds.md)
- [Practice with the Task Manager and library tests](application-practice.md)

Examples under `examples/` are available in the toolchain package or repository.
The full dogfood suite and acceptance scripts require a repository checkout;
the installed package includes the Task Manager CLI under `samples/task-manager/`.
Older lessons use `cargo run -- ...` for compiler contributors. With an installed
toolchain, replace that prefix with `svr`: `cargo run -- run program.svr` becomes
`svr run program.svr`. Use the working directory stated by each lesson.
Node is needed to execute generated JavaScript, but not to check, run or test
Sovra through the Rust interpreter. Commands using `examples/...` or `dogfood/...`
assume the repository root unless stated otherwise; project-relative commands
run in the directory specified by the lesson. With an installed package, example
paths start at its installation root; the full dogfood tree is not bundled.
See the [examples catalog](../../examples/README.md) for executable versus
checker-only/proposed examples and [current maturity](../LANGUAGE_MATURITY_AUDIT.md)
for implemented scope. Native Windows qualification is separate from source checks.

## Practice with the current toolchain

After the local-package lesson, install the packaged extension using the
[VS Code instructions](../../toolchain/ide/README.md). Open your copied package
in a trusted workspace, follow an imported call to its definition, then change a
function name in the caller and inspect the diagnostic before saving. Undo the
edit. The [installed extension checks](../reference/generic-package-ide-host.md#installed-extension-on-linux)
cover the tested Linux host and restricted workspace behavior.

For the experimental Linux server track, run the
[loopback HTTP example](../../examples/http-loopback/README.md) and follow the
[signal launch exercise](../reference/http-signal-launch-v4.md). Compare the
outcome of an accepted request that finishes during grace with one that stays
pending until expiry. The reference gives the CLI and standalone launch forms.

## Application checker lessons

These teach separately checked, partial application syntax, not application execution:

- [Service and ordinary argument types](service-argument-types.md)
- [Application aliases](application-aliases.md)
- [Application record contracts](application-record-contracts.md)
- [Application arrays](application-arrays.md)
- [Application task returns](application-task-returns.md)

Browser HTTP/UI adapters use Node. Private Windows desktop hosts include a
compiled C#/WPF adapter and a retained PowerShell/.NET compatibility adapter.
An experimental stdio language server and VS Code extension now support checked
function/parameter/local navigation; see [IDE integration](../../toolchain/ide/README.md).
Public cross-platform UI contracts, a registry and WebAssembly remain planned.
Formatter imports/application syntax and
non-Windows writes remain deferred. Native Windows deployment qualification
remains pending. Scanner success is not proof of runnable code.

### Experimental HTTP client responses

For Linux checked-data programs, the
[version-four HTTP client response guide](../reference/http-client-v4.md)
documents transferring an explicitly granted outbound socket into a bounded
response reader. Polls return Null while pending, then status, headers and a
Base64 body. Decode binary data with `std::bytes_from_base64`; convert to text
only when the application expects UTF-8. Use `http.get` or `http.head` to construct
and send a bounded GET or HEAD under one exchange deadline, then poll the returned
handle. HEAD returns headers and an empty body, even when Content-Length describes
a larger representation. The local `stdlib/http-client` package provides
`start_get`, `start_head`, `poll`, `close` and typed response helpers. Raw callers can still transfer a
response-only handle after sending their own request. The health probe exercises this API through Linux CLI and standalone native
launches. GET also accepts bounded chunked responses, decoded into the same binary
body value. Nonempty response trailers refuse by default; the explicit
`start_get_discarding_trailers` helper validates and discards them without
merging metadata or verifying digests. Responses without an
explicit length or transfer coding wait for peer EOF, under the same bounds.
EOF delimiting cannot detect an accidentally shortened body. Custom request
bodies/headers and other-host qualification remain open.


For a bounded binary upload, the same HTTP package provides
`start_post(port, target, body: std::Bytes)`. It uses the existing poll/close
operations and returns the same typed response value. The host supplies
Content-Length and application/octet-stream; custom content types and streaming
uploads remain planned. POST is never automatically retried, since a failed
exchange may already have caused a server-side effect.


For JSON APIs, use `start_post_json(port, target, value: std::JsonValue)` instead
of assembling JSON text yourself. It uses the strict serializer, UTF-8 bytes and
application/json, with byte-based Content-Length. The host accepts only the
binary, JSON and explicit UTF-8 text content-type choices; arbitrary headers and other media types
remain unsupported.


PUT and PATCH use `start_put` / `start_patch` for Bytes, or `start_put_json` /
`start_patch_json` for JsonValue bodies. They share the POST limits and lifecycle.
Supply empty bodies explicitly. Generic JSON PATCH does not implement JSON Patch
or Merge Patch formats, and no method is automatically retried.


Use `start_get_with_accept(port,target,accept)` or
`start_post_json_with_accept(port,target,value,accept)` for bounded format
negotiation. The choices are application/json, application/octet-stream and text/plain.
Accept is advisory: inspect the actual response instead of assuming the requested
format. Existing helpers send no Accept header.


Use `start_delete(port,target)` and `start_options(port,target)` for bodyless
requests to a path. Poll and inspect the status and body as with GET: these
methods do not imply an empty response. OPTIONS `*`, automatic capability probes
and retries are unsupported. DELETE can change remote state; the application
chooses when to send it. These helpers retain explicit loopback port authority.


For plain text, use `start_post_text(port,target,text)` (or `start_put_text` /
`start_patch_text`). The String is sent as UTF-8, without JSON quotes, under
text/plain; charset=utf-8. A lambda character occupies two bytes; limits and
Content-Length use that byte count. Empty text is allowed, newlines are preserved,
and no response text conversion is implied. These remain bounded loopback APIs.


For a server configured with explicit Origin admission, use
`start_get_with_origin(port,target,"https://client.example")`. The server still
checks its own policy. Origin describes the caller's declared context; it does
not authenticate that caller or change the plaintext loopback transport.
Paths, credentials and opaque null are unsupported. No automatic CORS preflight
is performed; existing helpers continue omitting Origin.


Origin admission is exact: `https://client.example`, `http://client.example`
and `https://client.example:443` are distinct policy entries. A matching Origin
also needs an allowed destination Host. Missing Origin requires the explicit
allow_missing_origin policy choice. A rejected request returns 403 before the
application handler receives it; inspect the client response status accordingly.


After checking a response's status and expected representation, use
`http::client::body_text(response)?` for strict UTF-8, or
`http::client::body_json(response)?` for parsed JsonValue. These helpers do not
turn HTTP errors into success or infer the media type. Empty responses are valid
text but not JSON. Use `body(response)` when the application needs raw bytes.


Use `http::client::header_values(response,"content-type")?` to retrieve matching
raw header values regardless of name casing. Inspect the returned array: missing
headers return no elements, while repeated fields remain separate and ordered.
Do not assume one value or join fields such as Set-Cookie. Convert individual
Bytes values to text explicitly only when the application requires it.


The HTTP client examples use two test packages: `examples/http-client-library`
for request authority and base response access, and `examples/http-client-responses`
for text/JSON decoding and header lookup. Run each with
`svr test --experimental-generics --experimental-data`. Keeping each package
within the existing test budget avoids weakening compiler limits as coverage grows.


For explicit dispatch tables, see [the exact-routing consumer](../../examples/http-routing/README.md)
and [package contract](../../stdlib/http-routing/README.md). A Route<T> stores
method, raw target and a payload; select<T> returns Some(payload) or None inside
Result. Tables allow at most 64 unique method/target pairs. No URL normalization,
implicit HEAD route or wildcard is supplied. Validate HTTP input at the transport
boundary first; this helper only selects an application value.


The loopback HTTP server now consumes the exact-routing library. To preserve its
original handler behavior, its health/echo/failure entries use the current
admitted method; the external access policy still restricts allowed methods.
Applications that need method-specific handlers can provide separate explicit
Route entries. Raw-target mismatches remain route misses, with no normalization.

### Experimental local HTTPS GET

For a local TLS service, use the [explicit HTTPS request](../reference/https-client-v4.md)
in the generic/data profile. The operator supplies an external `tls_clients`
endpoint and DER trust file. Source selects its alias and a raw path/query; it
cannot override the destination or verification. Plaintext connect/listen grants
do not grant HTTPS. The call returns the final HTTP response descriptor, so the
existing HTTP client status/body/header helpers apply directly without polling.

Exercise: run a trusted local endpoint, fetch through its alias, then remove the
TLS grant and verify refusal before connection. Restore the grant and test a wrong
certificate name, then a malformed HTTP response. Treat verification and framing
errors as failures; do not add a skip-verification fallback. This is the bounded
Linux loopback profile, not public Internet or cross-platform HTTPS qualification.

### Experimental explicit-address HTTPS exercise

The [explicit-address policy](../design/G14_REMOTE_HTTPS_PLAN.md) separates the
operator's destination IP from the certificate DNS name. Keep calling
`http::client::get_https("api", "/status?x=1")`; the application cannot supply a
new destination. In a controlled local exercise, bind the TLS service to 127.0.0.2
and grant that address with `remote_tls_clients`, a matching server_name and an
absolute DER trust path. Use connect_ms between 1 and 250. Verify success, then
remove the grant and verify refusal. A wrong certificate name must fail rather
than disabling verification. No DNS, proxy or redirect authority is implied.

Automated source/CLI/native tests cover this loopback-address exercise, including
execution after project removal. Cross-machine/routed-network acceptance and additional OS support remain open.
The full expanded Linux suite passed at `08566d1`. See the current
[qualification record](../G14_QUALIFICATION.md) before making support claims.
