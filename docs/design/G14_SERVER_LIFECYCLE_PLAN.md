# Operator-driven server shutdown

Status: partial; notification and the embedding source loop are implemented. No
OS signal handler or deployment supervisor is implemented. This slice follows
finite-count draining and configurable connection pools.

## Existing foundation

The source HTTP example supports 1..8 slots and explicit finite request counts.
The owned network host already closes listener admission permanently, preserves
accepted-work controls, and supports a non-extensible 0..30000ms grace deadline.
The application must drive polls; expiry closes remaining owners, including
private verifier children. External stream grants remain authoritative.
See [scheduling](../reference/http-scheduling-v4.md) and the
[G14 completion contract](G14_COMPLETION_CONTRACT.md).

## Proposed boundary

Keep operator stop requests distinct from fatal VM cancellation. Fatal
cancellation still terminates execution and closes the scope; graceful stop must
leave accepted work executable during grace. A trusted host-owned stop request
must carry no socket tokens, credentials, peer data or process-wide authority.

Introduce a bounded, sticky stop notification owned by one execution scope.
Repeated notifications cannot reopen admission or extend grace. A notification
is a request only: signal callbacks must not parse requests, execute Sovra, lock
host state, allocate response data, wait, close sockets or reap child processes.
The execution thread observes it at a documented cooperative checkpoint and
starts the existing drain protocol. A safe platform integration must be selected
and reviewed separately; this plan does not authorize unsafe Rust or silently
add process-global signal behavior to embedded callers.

Expose notification observation to checked source through the versioned host
boundary, with strict schemas and denied/unsupported behavior. The server checks
for stop before attempting another accept. Once stop is observed, no subsequent
accept syscall may publish a new stream. Connections already owned continue
under their original accepted-time deadlines, quotas and verifier context.
The OS backlog is not accepted work and may be closed when the listener drops.

Keep finite-count entry points compatible. Add a deliberate operator-driven
entry point rather than using a magic negative count. Its completion condition
must compare completed work with actually accepted work, including zero accepted
connections, instead of an unattained configured count. Normal drain, forced
expiry and cleanup failure must remain distinguishable to the caller. Do not
expose private host errors or credentials through HTTP responses.

CLI and standalone native startup need the same explicit lifecycle selection;
ordinary commands and embedded compiler use must not install handlers implicitly.
Platform behavior belongs behind host boundaries. Qualify Linux first and refuse
unsupported integrations explicitly; Windows compilation alone is insufficient.

## Required acceptance before marking implemented

- Request stop while idle: close the listener and exit successfully without a
  dummy connection, accept attempt or VM exhaustion.
- Hold a partial body and complete a healthy request, request stop, require new
  admission to cease, then finish the original body successfully during grace.
- Withhold the body after stop: require grace-expiry cleanup and an explicit
  forced outcome, without substituting the HTTP lifetime for the grace deadline.
- Stop during private verifier execution: kill/reap the owned child on expiry or
  fatal cancellation, preserve credential redaction, and publish no handler for
  an incomplete authentication decision.
- Repeat notifications before/during drain: never extend the first deadline or
  reopen admission. Verify finite-count behavior remains unchanged.
- Separate stop notification tests from actual OS-signal integration. Exercise
  the real supported CLI and project-free/Node-free native executable with an
  independent client and external signal sender, without helper Node servers.
- Preserve embedding isolation: stop in one execution scope must not stop another;
  handler registration/teardown must not outlive its documented owner.

These checks do not close readiness-driven scheduling, streaming, TLS, remote
binding, credential lifecycle, clean-machine distribution or additional-platform
runtime gates. Production server support remains partial.

## Implemented notification prerequisite (2026-11-29)

`NetworkStopHandleV4` now provides a scope-owned sticky trusted supervisor flag,
with read-only `net.stop_requested` observation through checked source. Tests
cover cross-thread notification, scope/stale-handle isolation, strict schema,
fatal callback precedence and absence of implicit drain. This implements the
notification boundary only. Source-loop integration, outcome reporting,
CLI/native lifecycle selection and actual OS-signal acceptance remain open.

## Implemented embedding source loop (2026-11-30)

`serve_until_stopped(grace, capacity)` now observes stop before accepting, starts
non-extensible drain once and waits for actually accepted work, including idle
completion. Actual example tests cover idle, graceful and forced outcomes plus
listener closure. Finite-count entry points retain their behavior. CLI/native
lifecycle selection and actual OS signals remain the next implementation gate;
embedding evidence does not satisfy those deployment requirements.

## Signal dependency decision

Actual OS registration needs a safe platform dependency while preserving the
current dependency-free/offline native payload contract. Review the proposed
[vendored signal dependency boundary](G14_SIGNAL_DEPENDENCY_DECISION.md) before
implementation. This proposal adds no signal support or completed checklist gate.

## Initial Linux launch implementation (2026-11-30)

The approved dependency strategy now supports explicit one-shot CLI/native Linux
signal launches. See [implemented scope](../reference/http-signal-launch-v4.md)
for the upstream teardown constraint, offline payload acceptance and remaining
verifier/handler/platform gates. This does not provide arbitrary process-global
handler registration for embedding or production deployment qualification.
