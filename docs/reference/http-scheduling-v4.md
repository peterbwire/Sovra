# Bounded HTTP connection scheduling

The Sovra HTTP example uses a bounded array of `Slot<String>` values rather than
waiting for one connection to finish before accepting another. Two slots remain
the default; source capacity may be 1..8. Its external policy grants two stream
slots; narrower operator limits still apply.

Each round admits at most one ready connection if a slot is empty, then advances
each active slot once in cyclic order:

1. Poll head preparation; ready heads advance to body preparation.
2. Poll body preparation/progress; complete bodies finish checked receive, run
   the handler and prepare one framed response.
3. Poll final output; completion closes custody and empties the slot.

Each occupied slot receives a turn each round; ready phases may advance within
that turn. Full application slots suppress
accept calls, leaving additional peers in the OS backlog. Resource-limit refusal
from try-accept skips admission; other accept failures terminate. Connection
failures attempt close, empty that slot and allow the other slot to continue.
Accepted attempts are counted once, including failures; the finite demonstration
stops after its configured count has completed. No unbounded application queue,
worker pool or background task is created.

## Pacing and controls

Strict `{"version":4,"op":"net.yield"}` performs one nominal millisecond sleep,
with callback checks before/after. It accepts no caller-selected duration and
uses no socket/resource slot or grants. A zero network deadline disables it;
unsupported runtime hosts refuse. OS scheduling can overshoot: this is not a hard
one-millisecond completion guarantee. It never resets HTTP accepted-time deadlines
or I/O counters. Source callers remain subject to VM/control limits.

The example yields between rounds to avoid spinning on idle readiness and burning
HTTP I/O allowance as quickly as the CPU permits. It refuses after 5,000 consecutive
rounds with no active connections; this is a turn bound, not an exact wall-clock
idle timeout. Global VM/control limits can stop it earlier. Active connections
retain their original HTTP deadlines and per-attempt I/O limits.

## Evidence and limits

Independent Python clients first withhold a request head while another GET
completes, then finish the withheld head and receive its successful response.
They repeat this with an incomplete fixed-length body while another HEAD finishes.
Both delayed connections must subsequently succeed; dropping slow connections
cannot satisfy the test. The fifteen-connection fixture retains the original
thirteen HTTP/protocol/access cases plus these two delayed peers. CLI and
project-free/Node-free native paths use the same Sovra scheduler. Authenticated
CLI/native clients retain their credential/refusal/admission checks separately.
Host tests cover fixed-schema, zero-deadline refusal, resource neutrality and
cancellation before/after scheduler pacing.

This establishes cooperative I/O interleaving for this bounded example, not hard
latency fairness or a production scheduler. Command-verifier I/O now yields as owned jobs; trusted-provider compatibility
fallbacks and native process launch can still wait; automatic admission/head-preparation
refusals and Continue now advance in one-write polling turns; blocking receive
still uses synchronous refusal output; application handler execution is not preempted between
connections. VM exhaustion/fatal cancellation closes the entire execution scope.
Two clients occupying both slots can delay new peers until completion/refusal;
per-identity admission, readiness-driven waiting,
streaming, TLS and deployment controls remain open. Linux remains the qualified
runtime host; Windows compilation alone does not establish runtime support.

## Source-driven bounded shutdown (2026-11-29)

The actual Sovra example now exposes `serve_with_grace(count, grace)` and keeps
`serve(count)` as its 30000ms wrapper. Reaching the accepted-attempt count starts
`net.drain_for`; the loop then polls `net.poll_drain` before advancing its two
existing slots. Listener closure prevents new admission while original accepted
work progresses. Normal completion returns true; forced grace expiry returns
false after host cleanup. HTTP refusal/handler errors remain completed attempts.

Independent actual CLI/native clients require both a healthy response and the
original delayed body's successful response during graceful completion, proving
slow work is not discarded to satisfy the test. A separate run never supplies
the body suffix, requires EOF before its client timeout and clean bounded process
exit. A fresh connection after the healthy response must be refused. HTTP lifetime
and I/O limits are raised above the grace period for isolation. Native cases reuse
one executable without project files or Node/PATH. Existing protocol and delegated
authentication clients remain regression coverage.

This source driver is triggered by a finite accept count, not OS signals or a
production stop endpoint. Readiness-driven scheduling, signal/lifecycle integration,
preemption, TLS/deployment and wider runtime gates remain open.

Shutdown configuration is admitted before listener creation: `count` must be
positive and `grace` must be in 0..30000 milliseconds. Invalid values return an
`input` error without binding or accepting requests; zero grace remains valid
and retains the host's next-poll cleanup semantics. A CLI regression occupies the
granted port and requires configuration refusal to precede any bind failure.

## Bounded configurable pool (2026-11-29)

`serve_with_capacity(count, grace, capacity)` accepts 1..8 connection slots;
`serve_with_grace` preserves the default of two. Validate all arguments before
listen. Initialize a bounded slot array, admit at most one connection per round
only into an empty slot, and visit every occupied slot in index order. Retain
original accepted-time HTTP controls and the existing completion/drain ledger.
Do not replace unchanged slots during idle polls. Pools above two slots make
`capacity` one-millisecond yield calls between rounds; one/two-slot pools retain
one call. This reduces VM allocation pressure during idle polling, without
resetting limits or promising wall-clock latency. VM exhaustion may still end
the entire scope before an application deadline.

The external policy remains authoritative: raising source capacity cannot raise
its stream grant. The example policy keeps two streams; callers selecting a
larger pool must explicitly configure the corresponding bounded policy.
Independent clients cover one/eight slots and seven delayed bodies alongside a
healthy request, followed by completed responses or forced EOF at grace expiry.
This is a bounded cooperative example, not readiness-driven scheduling,
per-identity fairness, streaming or production concurrency qualification.

### Narrow-policy backlog recovery

The pool client also runs an eight-slot source image with an external one-stream
limit. The first POST receives 100 Continue, proving admission while its body is
withheld. A queued GET must produce neither bytes nor EOF during a bounded
100ms observation. Completing the POST must return its original JSON response;
the queued GET and six subsequent requests must then return healthy responses.
This checks recovery after capacity refusal, including repeated slot reuse,
without widening the policy or discarding the held request. The negative
observation is finite; it does not establish a latency or fairness guarantee.

## Supervisor-driven source loop (2026-11-30)

`serve_until_stopped(grace, capacity)` explicitly selects supervisor-driven
execution. It observes `net.stop_requested` before any accept in each round.
Once observed, it starts timed drain once and suppresses subsequent accepts;
accepted slots continue under their original controls. Completion compares the
completed ledger with actually accepted attempts, including zero while idle.
It returns `Ok(true)` for normal drain and `Ok(false)` for forced expiry with
unfinished work; host/cleanup failures retain the existing error channel.
Repeated notifications do not restart grace. Finite-count entry points retain
their argument rules and do not observe supervisor notifications.

The operator entry point omits the demonstration's 5000-idle-round exit. Global
VM/materialization/control limits still apply, so this is not an indefinite or
production service guarantee. Trusted embedding tests execute the actual example
with independent TCP clients: idle stop without a connection, successful delayed
body completion after stop alongside a healthy response, refused new admission,
and forced EOF with the HTTP lifetime above grace. CLI/native stop selectors and
actual OS signal integration remain unimplemented. Using this entry point in an
ordinary CLI host without a supervisor cannot provide an external stop request.
