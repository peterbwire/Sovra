# Experimental HTTP client response operations (version 4)

Linux only. These operations use the existing checked data profile and
`std::host_call`. They require an outbound handle obtained through `net.connect`
under an explicit `connect_ports` grant. They add no network authority.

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
Informational responses, 101, 204, 304, transfer encoding, missing/duplicate
lengths, malformed fields, truncation and buffered trailing bytes fail closed.
Bytes arriving after completion are discarded when the connection closes;
there is no connection reuse. DNS, remote hosts, TLS, request construction,
redirect following and automatic retries remain unimplemented here.

Rust host and checked Sovra VM tests cover binary response delivery and owner
lifecycle. The [health probe](../../examples/http-loopback/client/main.svr)
uses this API. Linux CLI/generated-native tests cover the real Sovra server,
independent peers with varied headers, status/body rejection and completion
without EOF. Native launch removes the source project and clears PATH.
Cross-platform installer qualification and broader client protocols remain open.
