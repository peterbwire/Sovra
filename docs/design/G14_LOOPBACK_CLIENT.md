# G14 outbound loopback client

Implemented for experimental Linux. The first consumer is a Sovra API client that
requests the health endpoint of the [reference server](../../examples/http-loopback/README.md).

## Decision

Extend the experimental v4 host policy with an optional `connect_ports` array.
Omission or an empty array denies every connection. Accept up to 16 distinct
integer ports in 1..65535. Reject zero, duplicates, malformed values and excess
entries at policy load. Keep existing listen grants independent. A server-only
policy must still lack client authority even for a port on which it can listen.
Reusing listen grants would give existing applications a new permission.

The proposed request is `{"version":4,"op":"net.connect","port":47123}`.
The host supplies the address 127.0.0.1. Reject additional address or hostname
fields. Initially qualify Linux only. Successful calls return an ordinary owned
stream handle for the existing bounded read, write and close operations.

## First implementation and acceptance

1. In the policy parser and network domain, check the destination grant,
   platform, drain state, stream capacity, cancellation and remaining time
   before opening a socket. Count pending connections and accepted streams
   against the same stream budget. Release the reservation on every failure.
2. Evaluate Rust standard-library timed connect with one overall monotonic
   deadline. Check cancellation before the call and again before publishing
   the handle. A blocking timed connect can delay observation of cancellation
   until it returns. Measure that delay and review it against the existing host
   contract before enabling the operation. Do not retry a timed-out connection
   as a polling strategy. If the measured behavior requires nonblocking OS
   support, return for backend/dependency review.
3. Test absent grants, listen-only and connect-only policies, invalid ports,
   zero deadlines, exhausted slots, refused connections, cancellation, drain
   and cleanup. Verify that denied requests produce no accepted peer and that
   closed or failed handles release capacity for a later permitted connection.
4. Launch the reference server and client as separate processes with separate
   policies. The client sends one HTTP GET, bounds the response, validates
   status and body, then closes its stream. Repeat with the standalone client
   after removing its project. Record the target and exact revision.

Remote destinations, DNS, redirects, HTTPS and credential forwarding require
separate policy and protocol decisions. This proposal introduces no dependency.

## Trusted Rust implementation

The first implementation adds exact destination grants and timed connect to
`LoopbackNetwork`. Each attempt uses the shared stream budget and a syscall
timeout of at most 50 ms, further narrowed by policy. The Linux network tests
cover denied listen-only grants, capacity exhaustion, successful handshakes,
refused connections and cancellation before handle publication. They do not
measure worst-case scheduler delay.

The experimental v4 policy now accepts `connect_ports`, and the
[health client](../../examples/http-loopback/client/main.svr) uses `net.connect`
with raw request writes followed by checked client response polling. Draining refuses new connections.
Outbound handles are distinct from accepted server streams and cannot enter
HTTP request processing.

The G14 qualification suite runs the published examples on a dynamically
selected loopback port with separate policies. One client runs through the CLI.
A second runs as a native executable after removal of the client project with
an empty tool search path. Each validates the health response, and the server
must exit successfully after serving both requests. Run this case with:

```sh
cargo test --locked --offline --test http_server_v4 sovra_health_client_runs_as_source_and_standalone
```

The host regression also parses a connect-only policy, checks denial of listen
authority, and verifies that a listen-only policy cannot connect. It observes
the peer queue after grant, capacity and drain refusals. An existing outbound
stream remains writable during drain, rejects server-side HTTP processing,
and releases its reservation on close. The drained owner count reaches zero,
and the closed handle is rejected on reuse.

Outbound preflight tests observe the listening peer to verify that a zero
deadline, zero stream capacity or cancellation before connection produces no
accepted socket. Each refusal leaves the reservation count at zero. The test
also fills all 16 destination grants and verifies that a refused seventeenth
grant cannot authorize a connection.
