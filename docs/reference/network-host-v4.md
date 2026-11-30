# Execution-scoped network host requests

The additive Rust execution APIs `execute_generic_data_ir_with_network_host` and
`execute_generic_data_package_with_network_host` take an owned `NetworkHostV4`.
A trusted embedder creates that scope with lowerable `NetworkLimits` and grants
exact ports explicitly. Checked data-profile `.svr` code then uses the existing
`std::host_call` builtin with these version-four requests:

| Operation | Required fields beyond `version:4` and `op` | Successful JSON result |
| --- | --- | --- |
| `net.listen` | `port` (Int, 0–65535) | Positive listener token Int |
| `net.port` | `handle` (listener token) | Actual bound port Int |
| `net.accept` | `handle` (listener token) | Positive accepted-stream token Int |
| `net.try_accept` | `handle` (listener token) | Positive accepted-stream token Int, or Null when not ready |
| `net.try_read` | `handle` (stream token), `maximum` (positive Int) | Object: `ready` Bool and `data` Base64 String or Null |
| `net.read` | `handle` (stream token), `maximum` (positive Int) | Strict Base64 String for a nonempty partial chunk; Null for EOF |
| `net.try_write` | `handle` (stream token), `data` (strict Base64 String) | Object: `ready` Bool and `written` Int or Null |
| `net.write` | `handle` (stream token), `data` (strict Base64 String) | Actual partial byte count Int |
| `net.close` | `handle` (listener or stream token) | Null |

Only exact required fields are accepted. Duplicate, missing, unknown or wrongly
typed fields refuse before socket effects. Unknown operations and unsupported
hosts refuse. Base64 input is capped before decoding; malformed or oversized
input sends no prefix. Reads and writes preserve binary bytes, not UTF-8 text.
Callers must handle partial progress and EOF under their own aggregate policy.

## Ownership and authority

Tokens are identifiers, not secret credentials or serialized socket owners.
They alias a single private Rust owner in this execution scope. Copying a JSON
Int does not duplicate a descriptor or extend its lifetime. Live scopes use
process-unique positive identifiers with finite admission and no token reuse;
foreign/stale tokens and wrong resource kinds refuse. Closing removes the owner
before reporting shutdown errors, invalidating every alias. A listener's close
does not close independently owned accepted streams.

Execution consumes its network scope and closes every remaining owner on success,
VM failure or control refusal. A shutdown failure during final cleanup is an
explicit fatal host-cleanup error; all other owners are still closed. Ordinary
Rust scope destruction also drops descriptors. Effects already performed are not
rolled back, including bytes consumed before a later VM materialization refusal.
Returned JSON tokens cannot carry a live socket beyond execution completion.

The network host is a separate explicit adapter from version-three file/process
hosts. Existing data execution and v3 entry points remain unchanged and install
no networking. Requests cannot add grants. Check/build/test commands and native
images gain no authority through this Rust API. [External policy dispatch](network-policy-v4.md)
now enables explicit CLI/native launch without embedding grants. [HTTP exchange operations](http-exchange-v4.md) now add one-request framing and
handler integration. Outbound connect, DNS, remote bind, async scheduling and TLS
remain outside this slice.

## Evidence and continuation

Tests run actual `.svr` source which accepts and echoes a binary byte to an
independently implemented TCP client through the checked data VM. Other source
tests bind only with explicit grants and verify owner cleanup after successful
execution, runtime failure and instruction refusal. Direct adapter tests cover
schema refusal, duplicate fields, strict Base64, wrong-kind/foreign/stale tokens,
cancelled accept, EOF and explicit cleanup. Existing data and v3 host checks
remain regression coverage.

The embedding-driven byte foundation now also has independent CLI/native
acceptance through [external policies](network-policy-v4.md). HTTP is not
implemented. Next is bounded sequential HTTP and independent API acceptance under
the [G14 contract](../design/G14_COMPLETION_CONTRACT.md).

Targeted Linux qualification passes 702 unique Rust tests: six network-host,
seven socket-owner, ten v3 host, 79 data-profile tests and all 600 library tests.
Clippy, formatting, exact Rust 1.74.0 and Windows GNU all-target compilation pass.
Windows compilation is not network runtime acceptance. Logs and the targeted
report are retained in `target/checked-evidence/g14-network-host-execution/`.

## Cooperative accept foundation (2026-11-25)

`net.try_accept` performs at most one nonblocking accept syscall, without sleeping
or retrying. WouldBlock or Interrupted returns Null: no stream owner or token is
published. A successful attempt returns a fresh owned stream token with the same
HTTP accept-time deadline origin as `net.accept`. Existing blocking operations
remain unchanged.

Stream capacity is reserved before accepting. At capacity, the operation returns
`limit` without dequeuing a peer; after an owner closes, a later attempt can
accept the queued connection. This bounds application-owned streams, not the OS
TCP backlog. A zero operation deadline returns `timeout` before accepting.
Cancellation is checked before the syscall and before publication; cancelled
publication drops the new descriptor and reservation. Consumed TCP connections
cannot be put back into the backlog. Empty attempts allocate no handle IDs.

Checked Sovra source tests distinguish idle Null from an owned connection and
verify execution-scope cleanup. Socket tests cover repeated empty attempts,
capacity preservation/recovery, wrong-kind refusal, zero deadline/capacity and
cancellation after accepting but before publication.

This is the first cooperative scheduling primitive, not concurrent HTTP serving.
Callers must bound polling with VM fuel or their own scheduler; busy loops remain
possible. Read/write and HTTP receive/respond still wait under their existing
limits. Incremental connection state, readiness/fair scheduling, bounded pending
queues, slow-client isolation, streaming and shutdown coordination remain open.
Linux remains the only qualified runtime host.

## Cooperative read foundation (2026-11-25)

`net.try_read` attempts one nonblocking read, without sleeps or retries. The
result always has exactly `ready` and `data`:

- `{"ready":false,"data":null}`: WouldBlock or Interrupted, no bytes consumed.
- `{"ready":true,"data":"/w=="}`: a nonempty partial binary chunk in strict Base64.
- `{"ready":true,"data":null}`: orderly EOF, distinct from idle readiness.

The positive maximum may not exceed the domain byte limit. Allocation is bounded
by that maximum; each idle attempt drops its temporary buffer. A zero operation
deadline refuses before reading. The callback is checked before the read syscall;
there is no post-read cancellation check that hides consumed bytes. Later VM
materialization failure can still lose an already consumed chunk, as with existing
`net.read`. Idle, data, EOF and cancellation leave the stream owner in scope for
explicit close or execution cleanup. EOF does not close the owner's sending half.

A raw client test keeps one connection idle while reading a byte from another,
then distinguishes EOF; other tests prove cancellation does not consume queued
data and a real checked Sovra program receives the idle object and releases its
scope. The operation does not register interest with an OS event loop, promise
future readiness, add an aggregate connection deadline or make HTTP concurrent.
Callers must bound polling. Cooperative writes, resumable HTTP state, fairness
and slow-client scheduling remain open; HTTP receive/respond still wait.

## Cooperative write foundation (2026-11-25)

`net.try_write` performs one nonblocking write syscall without sleeping or
retrying. Its result always contains exactly `ready` and `written`:

- `{"ready":false,"written":null}` means WouldBlock or Interrupted; retry later.
- `{"ready":true,"written":N}` means exactly N bytes were accepted by the socket,
  possibly only a prefix. It does not prove peer receipt.

The caller retains the payload and advances only by the reported count; the host
never queues/retries the suffix. Empty writes may succeed with count zero. A zero
write of a nonempty payload is an I/O error. Existing strict Base64/byte limits
refuse malformed/oversized input before any prefix is sent. A zero operation
deadline refuses before the syscall. Callback cancellation is checked before the
syscall; no post-write check hides completed progress. Later VM materialization
failure can still occur after bytes are sent, as with existing writes. No effects
are rolled back. Stream ownership remains in scope for close/cleanup.

Tests fill a non-reading client's send buffer until the operation yields, then
prove a second connection still accepts a byte. Other tests cover over-limit
refusal before a prefix, exact binary output, empty writes, malformed Base64,
pre-write cancellation without duplicate output, actual checked Sovra consumption
and scope cleanup. This is raw stream backpressure, not a fair scheduler or a
concurrent HTTP server. HTTP receive/respond still wait; resumable HTTP states,
bounded pending output, scheduling, aggregate lifecycle limits and production
controls remain open. Runtime support remains Linux-only.

## Bounded listener drain (2026-11-29)

Strict `{"version":4,"op":"net.drain"}` permanently stops listener admission
in the current host scope and returns the number of listeners closed. Unknown
or extra fields refuse before mutation. Cancellation at the initial checkpoint
preserves all owners. Trusted Rust callers can use `begin_drain()` and inspect
`is_draining()`; no additional grants or process authority are introduced.

Drain closes all listener owners and invalidates their handles. Subsequent
`net.listen` requests return `draining`; repeating drain returns zero. Even
`close_all()` does not reopen admission: restarting requires a new execution
scope. Accepted raw streams and pending HTTP/verifier/output owners remain live
and can finish under their original deadlines, I/O budgets and admission state.
No quota or deadline resets occur. OS-backlogged connections may be dropped when
the listener closes; no HTTP response is promised for unaccepted peers.

This is a bounded drain primitive, not complete graceful shutdown. The caller
must continue polling accepted work and eventually close remaining owners. No
signal handler, background timeout/watchdog or readiness scheduler is added.
The untimed operation has no forced deadline; timed draining is described below. Fatal VM/control cancellation still closes the execution
scope through its established cleanup path. Rust/socket regressions cover multiple
listeners, repeat calls, malformed/pre-cancelled requests, permanent refusal,
accepted byte I/O, pending HTTP success and original-deadline timeout cleanup.

## Observing drain completion (2026-11-29)

Strict `{"version":4,"op":"net.drain_remaining"}` returns an Int snapshot of
accepted owners remaining after `net.drain`. Before draining it returns `input`,
even in an empty scope; extra fields refuse. Trusted Rust `drain_remaining()`
returns `None` before drain and `Some(count)` afterward. Zero means no accepted
raw/HTTP/verifier/output owners remain. Aliased tokens do not increase the count.

Observation is constant-time and does not read/write sockets, invoke verifiers,
consume HTTP attempt admission, expire owners or reset deadlines. An expired
owner remains counted until its next driven poll or explicit close. Initial
callback cancellation preserves custody. Source callers still consume normal VM
work and must pace their own shutdown loop. This is completion observation, not
an automatic drain driver, deadline, signal handler or watchdog.

## Poll-driven timed drain (2026-11-29)

`{"version":4,"op":"net.drain_for","milliseconds":1000}` begins drain and
returns the number of listeners closed. Duration must be an Int in 0..=30000;
invalid requests refuse before mutation. Trusted Rust callers use
`begin_drain_with_timeout`. The first timed call establishes an absolute monotonic
deadline. Repeated timed calls can shorten it, never extend it; untimed drain
calls do not clear it. Zero requests cleanup on the next drain poll, not during
configuration. Converting an existing untimed drain starts its first grace period.

Strict `{"version":4,"op":"net.poll_drain"}` returns Bool readiness, refusing
before drain. Before expiry it does not drive accepted I/O: the caller must keep
polling that work. At or after expiry it closes every remaining owner using the
existing cleanup path, including pending verifier cancellation and direct-child
kill/reap. Successful cleanup returns true; empty scopes remain ready. Cleanup
errors are reported even though cleanup continues across owners, and a later poll
can observe the empty scope. Initial callback cancellation precedes mutation.

This is poll-enforced termination, not a hard wall-clock guarantee: no background
watchdog or signal integration exists, and OS close/kill/reap or trusted cleanup
callbacks are not preemptible. Read-only drain snapshots still do not expire
owners. Existing connection deadlines and HTTP quotas are never reset. Tests
cover duration caps, shortening/non-extension, preclaim cancellation, socket EOF,
checked-source calls, real verifier reaping and cleanup-error precedence.

## Scope-owned supervisor stop notification (2026-11-29)

Trusted Rust callers may clone `NetworkHostV4::stop_handle()` and call
`NetworkStopHandleV4::request_stop()` from a supervisor thread. The handle owns
only an atomic sticky notification for that host instance. Repeated calls are
idempotent; no reset exists. A retained handle after host destruction cannot
address a new scope. It contains no listener/stream token or credentials.

`NetworkHostV4::stop_requested()` and strict
`{"version":4,"op":"net.stop_requested"}` return the observed Boolean. The
versioned request accepts no additional fields and checks fatal cancellation
before observation. Notification/observation never close listeners, poll or
expire work, begin drain, modify a grace deadline, or cancel the VM. The
execution thread must explicitly observe the request and drive existing drain
operations while accepted work progresses. Another scope remains independent.

This is a trusted embedding foundation. No OS handler is installed, no
async-signal-safety guarantee is made, no CLI signal selector is provided, and
the example consumes the notification only through its explicit
`serve_until_stopped` embedding entry point. Source cannot request or
clear the supervisor flag. CLI/native policies do not embed a stop capability;
normal constructed hosts report false unless their trusted owner requests stop.
Signal integration and the operator-driven source loop remain planned under the
[lifecycle plan](../design/G14_SERVER_LIFECYCLE_PLAN.md).
