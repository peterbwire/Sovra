# Experimental HTTP client response operations (version 4)

Linux only. These operations use the existing checked data profile and
`std::host_call`. They require an outbound handle obtained through `net.connect`
under an explicit `connect_ports` grant. They add no network authority.

## Constructed GET and HEAD exchanges

The preferred operations validate and construct the request themselves:

```json
{"version":4,"op":"http.get","port":47123,"target":"/health"}
{"version":4,"op":"http.head","port":47123,"target":"/health"}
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
GET or HEAD, HTTP/1.1 and Connection: close; callers cannot inject header lines or a body.
Invalid targets and zero poll/time budgets fail before connection. Drain refuses
new exchanges. Raw stream and server operations cannot use an exchange handle.

HEAD retains the constructed method in its response owner. Every final response
has an empty body and completes at the header terminator, without EOF. Optional
Content-Length is representation metadata, not a body allocation or read length;
its decimal syntax, uniqueness and overflow are still checked. Status-specific
204/205 restrictions remain. Transfer-Encoding remains unsupported. The Sovra
package exposes `start_get(port, target)` and `start_head(port, target)` with the
same poll/close and typed response helpers.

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

Completion consumes the handle and closes the socket. Explicitly framed
responses do not wait for EOF; close-delimited responses require it.
Failure during a poll, cancellation after owner acquisition, explicit
`net.close`, scope cleanup and forced drain release the owner. Calls cancelled
at the initial host checkpoint have not acquired or changed any owner.
A completed or failed handle cannot be reused.

## Limits and protocol scope

The existing HTTP `request` limits bound response-head parsing and body storage.
For response-only transfer, the deadline starts at transfer and uses the smaller
of network and HTTP milliseconds; it does not cover earlier raw writes.
Constructed GET/HEAD use the pre-connect deadline described above. The HTTP
I/O-operation ceiling bounds total poll attempts, including not-ready polls.
Each poll reads at most 4096 bytes, narrowed to the network byte ceiling.
Fragmented input uses cumulative byte/work accounting.

Body-bearing final HTTP/1.1 GET responses require one Content-Length or the
bounded chunked framing, or peer EOF as described below.
Statuses 204 and 304 complete at the header terminator with an empty body.
204 forbids Content-Length, including zero. 304 permits one decimal length as
representation metadata: it is preserved but does not consume the body allowance.
Duplicate, malformed or overflowing metadata lengths refuse.
205 Reset Content requires Content-Length: 0 in this profile; nonzero content
is refused, matching the existing server-side restriction.
The pure final-frame parser refuses informational input. The incremental reader
handles informational heads as described below. Status 101, unsupported transfer
codings, missing required or duplicate
lengths, malformed fields, truncation and buffered trailing bytes fail closed.
Bytes arriving after completion are discarded when the connection closes;
there is no connection reuse. DNS, remote hosts, TLS, custom request headers,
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


## Incremental chunked GET responses

The reader admits exactly one `Transfer-Encoding: chunked` field (case-insensitive
coding). Content-Length together with Transfer-Encoding always refuses, as do
multiple transfer fields, coding lists and unsupported codings. HEAD and statuses
204/205/304 continue to refuse transfer encoding. The pure borrowed single-frame
parser APIs retain their fixed-length/bodyless contracts.

The existing chunk decoder validates chunk sizes, extensions and delimiters.
Only a completely decoded binary body is published; the original final headers
remain in wire order. By default an empty trailer section is required. Nonempty trailers refuse
unless the caller explicitly selects the discard mode described below. Extra buffered bytes,
truncated chunks and malformed delimiters fail and consume the exchange owner.
Completion closes the socket without waiting for peer EOF.

Decoded bytes use the HTTP body-byte limit. Encoded body bytes are capped at
`min(2 MiB, 2 * body_bytes + head_bytes)`, with at most 4096 nonempty chunks and
chunk-size/extension lines bounded by the HTTP line limit. Framing-heavy bodies
can hit these limits before the decoded-byte ceiling. Head/input processing and
decoder validation share one remaining work allowance; each feed also charges
one unit, so unusually fragmented input can exhaust work sooner. Deadlines and
poll-operation allowances are never reset at the chunked transition.

Encoded fragments are consumed once. The retained logical input buffer is
truncated to the heads; its allocated capacity can remain until exchange cleanup.
The decoder separately owns bounded decoded bytes. Applications receive neither
partial bodies nor decoded chunk extensions. Compression, application body
streaming, trailer retention and integrity verification remain unsupported.


## Close-delimited GET responses

For ordinary final GET responses with neither Content-Length nor Transfer-Encoding,
the incremental reader treats peer EOF as the body delimiter. Empty bodies also
wait for EOF. All bytes after the head are opaque body bytes, including anything
that resembles another HTTP response. No connection is reused. HEAD and 204/304
still complete at the head terminator; 205 still requires explicit zero length.
Malformed or unsupported framing never falls back to close delimiting. Pure
borrowed single-frame APIs retain their original framing requirements.

Body bytes remain private until EOF. Decoded body limits (here also wire-body
limits), cumulative work, the existing deadline and poll allowance apply across
the whole exchange. Timeout, cancellation, I/O errors and limit exhaustion release
the owner without publishing a partial body. EOF within a partial head, fixed-length
body or chunked body remains truncation.

EOF framing cannot distinguish a complete response from one unintentionally
shortened by the peer. Applications needing completeness guarantees must require
explicit framing or application-level integrity information. This implementation
adds no TLS or content-integrity guarantee.


## Explicit trailer discard for GET

Constructed GET optionally accepts a Boolean `discard_trailers` field:

```json
{"version":4,"op":"http.get","port":47123,"target":"/health","discard_trailers":true}
```

The default (omitted or false) continues to reject nonempty trailers. HEAD and
raw response-only transfer do not accept this option. Non-Boolean values fail
before connection. The Sovra package provides the explicitly named
`start_get_discarding_trailers(port, target)` helper. No connection authority,
deadline or poll budget is added.

Opt-in chunked GET uses the existing [validated-discard policy](http-trailers-v4.md):
strict syntax, the same prohibited field names, no header merging, no application
trailer values, and no digest/signature verification. A discarded Content-Digest
is not evidence that a body is intact. Select this mode only when the application
does not require trailer metadata or integrity verification.

Trailer bytes, line bytes and field count inherit the HTTP head, line and header
limits as independent trailer-section ceilings. They also consume the encoded
body allowance and shared work; each field costs an additional 32 units per line
byte. No response is published before the final trailer CRLF. Malformed,
prohibited, truncated or oversized trailers fail and consume the owner.

In discard mode an optional single Trailer declaration must be a bounded comma-
separated list of permitted field-name tokens, with SP/HTAB allowed around names.
Empty names, duplicate declarations, prohibited names and declarations on non-
chunked responses refuse. Declared fields need not occur, and undeclared permitted
trailers may be discarded. Declaration values cost 32 work units per byte and
name count is limited by the HTTP header ceiling. Declaration errors identify
the start of the final head; trailer errors retain their original wire offsets.
Default mode retains its existing treatment of declarations as ordinary headers.


## Bounded binary POST

```json
{"version":4,"op":"http.post","port":47123,"target":"/upload","body":"AP8="}
```

This sends bytes 0 and 255. The Sovra package exposes
`start_post(port, target, body: std::Bytes)`, using canonical Base64 at the host
boundary. The host validates the body against `http.request.body_bytes` before
connecting. Empty bodies are admitted, including with a zero body allowance.
The same existing limit continues to bound received response bodies.

POST uses the GET target rules and exact port grants. The host supplies Host,
Connection: close, Content-Length from decoded bytes and fixed Content-Type:
application/octet-stream by default (the controlled JSON choice is described
below). Callers cannot provide arbitrary headers, media types
or transfer coding. The generated head must fit the HTTP head-byte ceiling;
body bytes are bounded separately. Decoding and queue construction may temporarily
hold two bounded body copies in addition to the input JSON value.

The immutable queued request advances through the existing partial-write path.
One deadline captured before connect covers the exchange; one poll budget covers
sending and receiving. Request-body transmission never resets either. Normal non-HEAD response framing
applies, including fixed-length, chunked and close-delimited bodies. Nonempty
trailers refuse by default, and the GET-specific discard option is not accepted
on POST. Completion/failure/close/cancellation retain the existing owner cleanup.
No redirect following or automatic retry is performed; callers must account for
POST side effects themselves if retrying after an uncertain result.

Additional media types, streaming uploads, other methods, remote hosts and TLS
remain separate G14 work.


## Controlled content type and JSON POST

`http.post` optionally accepts `content_type`, a String equal to
`application/octet-stream`, `application/json` or `text/plain; charset=utf-8`.
Omission keeps binary behavior. Other values, parameter variants, case variants,
non-String values and control characters refuse before connection. GET and HEAD do not
accept the option. This is a closed choice, not an arbitrary header interface.

```json
{"version":4,"op":"http.post","port":47123,"target":"/echo","body":"bnVsbA==","content_type":"application/json"}
```

The example sends JSON `null`. For application code, prefer
`http::client::start_post_json(port, target, value: std::JsonValue)`. The helper
serializes the value with the existing strict JSON serializer, converts that
text to UTF-8 Bytes and sends bounded Base64 with application/json. Serialization
errors propagate before any host request. Content-Length counts actual UTF-8
bytes, not characters or Base64 text. All existing body/head limits, grant checks,
partial-write ownership, deadlines and no-retry behavior remain unchanged.

The raw host's content_type is a label, not a JSON validation service: it may
carry arbitrary bounded bytes. The typed helper is responsible for producing
serialized JSON. This does not add schema validation, custom headers or new
network authority.


## Bounded PUT and PATCH

`http.put` and `http.patch` use the same required version/op/port/target/body
fields and optional closed content_type choice as POST. Bodies are canonical
Base64; an empty body must still be supplied explicitly. The host constructs the
actual PUT or PATCH method, Content-Length and selected binary/JSON/UTF-8 text Content-Type.
GET/HEAD remain bodyless request constructors; no arbitrary method string is
accepted through the public host API.

The Sovra package exposes `start_put` / `start_patch` with Bytes bodies and
`start_put_json` / `start_patch_json` with JsonValue inputs. JSON helpers serialize
with the existing strict serializer and UTF-8 conversion. PATCH supports ordinary
application/json only: JSON Patch and JSON Merge Patch media types/semantics are
not implemented here.

Existing port grants, target validation, body/head ceilings, immutable partial
writes, response framing, deadline/poll accounting and cleanup apply unchanged.
Drain refuses new exchanges. Nonempty response trailers still refuse for these
methods. No retry or redirect is automatic, including for PUT: application-level
side effects and retry decisions belong to the caller. Controlled additional
headers, streaming, remote transport and TLS remain separate work.


## Controlled Accept negotiation

All constructed GET/HEAD/POST/PUT/PATCH/DELETE/OPTIONS operations optionally accept an `accept`
String equal to `application/json`, `application/octet-stream` or `text/plain`. Omission emits
no Accept header. Lists, parameters, wildcard values, case variants, controls and
non-Strings refuse before connection. Other host operations reject the field.

```json
{"version":4,"op":"http.get","port":47123,"target":"/health","accept":"application/json"}
```

The option composes with GET's discard_trailers and body methods' content_type.
Request objects remain bounded to eight fields with exact per-operation schemas
and duplicate refusal. The host emits one Accept line, charged to the generated
head-byte limit; callers cannot inject Host, framing, cookies or credentials.
Grants, body limits, deadlines, poll custody and no-retry behavior are unchanged.

The Sovra package provides `start_get_with_accept(port,target,accept)` and
`start_post_json_with_accept(port,target,value,accept)`. Other constructed methods
can select the same option through std::host_call. Helpers JSON-encode the choice;
the host enforces the closed set. Existing helpers preserve omission behavior.

Accept is advisory. Servers may return another representation or a status such
as 406; the host neither rejects a differing response Content-Type nor converts
its body. Callers still inspect status, headers and bytes. Arbitrary request
headers, weighted media lists and authentication headers remain unsupported.


## Bounded DELETE and OPTIONS

`http.delete` and `http.options` take version, op, port and an origin-form target,
plus optional closed `accept`. They send no request body and reject `body`,
`content_type` and `discard_trailers`. OPTIONS `*` is unsupported; use a path such
as `/health`. Port grants and generated-head limits apply before connection.

Use `start_delete(port,target)` or `start_options(port,target)`, then the existing
poll/close and response accessors. Responses follow ordinary non-HEAD framing and
may contain bodies. No automatic retry, redirect, capability probe, Allow/CORS
interpretation or deletion confirmation is performed. Callers decide whether to
issue a DELETE and interpret the returned status. Partial writes, aggregate
budgets, deadlines, drain refusal and terminal cleanup remain shared.

Plain-text negotiation uses the existing `start_get_with_accept(port,target,"text/plain")`
helper (or the JSON POST Accept helper). It does not decode the response as text
or choose a request Content-Type. Inspect the actual response and use
explicit UTF-8 conversion only when appropriate. Parameters such as charset=utf-8
remain unsupported in Accept. See [acceptance criteria](../design/G14_TEXT_ACCEPT.md).


## Bounded UTF-8 text request bodies

POST/PUT/PATCH support exact `content_type: "text/plain; charset=utf-8"` with
canonical Base64 body bytes. Invalid UTF-8 refuses before connection. Empty
bodies, Unicode and newlines are preserved; Content-Length and limits count
UTF-8 bytes. Bare text/plain and other charset/parameter variants refuse.
Existing binary and JSON behavior is unchanged.

Use `start_post_text(port,target,text)`, `start_put_text` or `start_patch_text`
with a String. Helpers encode UTF-8 bytes without JSON quoting. Accept remains
independent; text requests do not force text responses or automatic decoding.
The existing lifecycle, explicit grants and no-retry policy apply.
See [acceptance criteria](../design/G14_TEXT_REQUESTS.md).


## Explicit client Origin

All constructed methods optionally accept `origin`, a String of at most 256 bytes
using the existing server Origin syntax: http://authority or https://authority,
without path, query, fragment, credentials, controls or opaque null. Exact bytes
are preserved. Invalid values refuse before connection; duplicates and fields on
unrelated host operations refuse. The generated line consumes the head budget.
Origin composes with Accept, body content_type and GET trailer discard.

`start_get_with_origin(port,target,origin)` JSON-encodes an explicit Origin.
Other methods can use the same host option directly. Omission emits no header.
Origin is caller-supplied metadata, not authenticated identity, a CORS grant or
proof of TLS. An https Origin still travels over the currently supported
plaintext loopback connection; explicit destination port grants remain required.
No automatic browser preflight or CORS enforcement is added.
See [acceptance criteria](../design/G14_CLIENT_ORIGIN.md).


### Server admission integration

Constructed clients are tested against the real Sovra server host with exact
Origin admission. A matching Origin succeeds; absence succeeds only when the
server allows it. Different origin, scheme, host case or explicit default port
is denied without normalization, and matching Origin does not bypass a denied
Host. Denials produce 403 before a request is published to application code;
client and server ownership is released. This is policy enforcement, not caller
authentication. See [integration acceptance](../design/G14_ORIGIN_ADMISSION_ACCEPTANCE.md).


## Explicit text and JSON response decoding

The local package adds `body_text(response) -> Result<String,Error>` and
`body_json(response) -> Result<JsonValue,Error>`. They compose the existing body
accessor, strict UTF-8 codec and JSON parser; failures retain those APIs' errors.
No status/media check or response mutation is implicit. Empty bodies decode as
empty text but fail JSON parsing. Invalid UTF-8 is never replaced; duplicate JSON
keys refuse under the existing JSON rules. Inspect status and representation
metadata before selecting a decoder. For compressed bodies, these helpers do
not supply decompression. See [acceptance criteria](../design/G14_RESPONSE_DECODING.md).


## Duplicate-preserving header lookup

`header_values(response,name)` explicitly returns all matching raw Bytes values
in order using ASCII case-insensitive HTTP-token names. No match returns an
empty array; an empty matched value stays present. Values are never comma-joined,
UTF-8 decoded, or interpreted as credentials/media metadata. Invalid query names
return http_header_name. Every stored pair/name/Base64 value is checked before
publishing results, so malformed later or unmatched entries also fail. Indexed
access and original response spelling/bytes remain unchanged. Host parsing still
owns protocol-level header-value validation. Work and allocations remain subject
to existing finite VM limits. See [acceptance criteria](../design/G14_HEADER_LOOKUP.md).
