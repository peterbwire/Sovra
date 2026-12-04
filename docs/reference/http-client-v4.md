# Experimental HTTP client response operations (version 4)

Linux only. These operations use the existing checked data profile and
`std::host_call`. They require an outbound handle obtained through `net.connect`
under an explicit `connect_ports` grant. They add no network authority.

## Constructed GET exchange

The preferred GET operation validates and constructs the request itself:

```json
{"version":4,"op":"http.get","port":47123,"target":"/health"}
```

It requires an explicit connect grant for the port and returns a handle owning
the connection, queued request and response reader. Poll that handle with
`http.poll_client_response` as below. Each poll performs at most one nonblocking
write or read. Partial writes retain their exact suffix. The HTTP poll budget
covers both sending and receiving, including not-ready calls. One deadline
starts immediately before connection and is never restarted at the write/read
transition. The connect operation retains its existing bounded synchronous
handshake; polling does not make connection establishment asynchronous.

Targets must start with a single slash and contain only visible ASCII bytes,
without spaces or fragments. Absolute URLs, authority-form targets, controls,
CR/LF and Unicode are refused. Percent escapes and queries remain literal; the
host performs no URL decoding or normalization. Targets are capped at 8192
bytes and the complete generated request must fit the HTTP head-byte limit.
Host is derived from the granted numeric loopback port. The host supplies
GET, HTTP/1.1 and Connection: close; callers cannot inject header lines or a body.
Invalid targets and zero poll/time budgets fail before connection. Drain refuses
new exchanges. Raw stream and server operations cannot use an exchange handle.

## Response-only transfer

The existing response-only operation remains available for raw-stream callers.
Its deadline begins after the caller's writes, and GET is a declaration rather
than verified request history.

After sending a GET request with raw network operations, submit:

```json
{"version":4,"op":"http.start_client_response","handle":1,"method":"GET"}
```

Success returns Null and transfers the handle into exclusive response-reading
state. The method is a caller declaration: this operation does not inspect
previous writes or construct a request. Other methods are refused. A wrong
handle kind or invalid declaration leaves the original owner intact.
Raw read/write, server operations and repeated start are refused after transfer.

Poll with:

```json
{"version":4,"op":"http.poll_client_response","handle":1}
```

Null means pending. Completion returns an object:

```json
{"status":201,"headers":[["Content-Length","Mg=="]],"body":"AP8="}
```

Status is an Int. Headers preserve wire order, duplicate non-framing fields and
name spelling as pairs of ASCII name and Base64 value. Values have surrounding
HTTP whitespace removed. The body is Base64; the example contains bytes 0 and
255. No UTF-8 conversion is implicit. Decode using `std::bytes_from_base64`.

Completion consumes the handle and closes the socket without waiting for EOF.
Failure during a poll, cancellation after owner acquisition, explicit
`net.close`, scope cleanup and forced drain release the owner. Calls cancelled
at the initial host checkpoint have not acquired or changed any owner.
A completed or failed handle cannot be reused.

## Limits and protocol scope

The existing HTTP `request` limits bound response-head parsing and body storage.
The deadline starts at successful transfer and uses the smaller of network and
HTTP milliseconds; it does not cover earlier request transmission. The HTTP
I/O-operation ceiling bounds total poll attempts, including not-ready polls.
Each poll reads at most 4096 bytes, narrowed to the network byte ceiling.
Fragmented input uses cumulative byte/work accounting.

Only final HTTP/1.1 GET responses with one Content-Length are supported.
The pure final-frame parser refuses informational input. The incremental reader
handles informational heads as described below. Statuses 101, 204, 304, transfer encoding, missing/duplicate
lengths, malformed fields, truncation and buffered trailing bytes fail closed.
Bytes arriving after completion are discarded when the connection closes;
there is no connection reuse. DNS, remote hosts, TLS, custom request headers/bodies,
redirect following and automatic retries remain unimplemented here.

Rust host and checked Sovra VM tests cover binary response delivery and owner
lifecycle. The [health probe](../../examples/http-loopback/client/main.svr)
uses this API. Linux CLI/generated-native tests cover the real Sovra server,
independent peers with varied headers, status/body rejection and completion
without EOF. Native launch removes the source project and clears PATH.
Cross-platform installer qualification and broader client protocols remain open.

## Incremental informational-head support

The incremental reader now admits up to eight informational heads before the
final response, including 100 and 103. All heads share the configured aggregate
head-byte and work ceilings, original deadline and poll budget. Informational
headers are omitted from the final value. Content-Length and Transfer-Encoding
on informational heads are refused. Status 101 remains unsupported. EOF before
a final response is truncation. Pure single-final-response parser APIs retain
their existing refusal of informational input.

Focused Rust split-point and limit tests pass. Independent checked-source and
standalone native consumers accept 100/103 before a final response, including
completion while the peer remains open and wrong final status/body rejection.
