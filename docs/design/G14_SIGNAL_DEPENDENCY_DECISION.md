# Proposed dependency boundary for OS signal shutdown

Status: dependency strategy approved by the user on 2026-11-30. The initial
Linux launch implementation is documented in
[signal-driven shutdown](../reference/http-signal-launch-v4.md). Remaining
production/embedding/platform acceptance is explicitly separate.

## Constraint established from code

The root Cargo manifest has no third-party dependencies and forbids unsafe Rust.
The native builder links a relocated runtime payload using `cargo build
--offline` (`src/native_build.rs`). Rust's standard library provides no safe API
for registering SIGINT/SIGTERM handlers. A direct platform FFI implementation
would require unsafe code; relying on a machine's Cargo cache would undermine
the independent offline build contract.

## Recommended implementation

Introduce a pinned, reviewed Unix signal-handling crate with its complete
transitive source and licenses vendored into the runtime payload. Keep unsafe
Rust forbidden in Sovra's own source. Dependency implementation internals require
a separate review; depending on a safe API does not prove security by itself.
The exact release and dependency closure must be reviewed before addition; this
document does not certify a crate version.

Make registration explicit with a proposed `--stop-on-signal` launch option for
version-four data execution. Ordinary commands, default native startup and
embedded compiler execution must not install handlers. Start with qualified
Linux runtime behavior; unsupported platforms must refuse the requested mode.
Do not infer Windows/macOS runtime support from compilation.

Register SIGINT/SIGTERM to notify the existing execution-owned stop flag only.
Keep parsing, allocation, locks, socket closure, child cleanup and VM work out of
the callback. Registration must precede network execution; failure must produce
a launch error before binding. Retain a registration owner through execution and
review teardown/previous-handler semantics, including subsequent runs and
embedding isolation. Never let a stale registration address a later host.

The source entry point remains explicit: `serve_until_stopped(grace, capacity)`.
Repeated signals request the same non-extensible drain; they do not reset grace
or silently introduce a second-signal hard abort. Fatal cancellation remains a
separate path. Cleanup failure, forced expiry and normal completion must retain
their distinct documented outcomes.

## Files and contracts affected

- Root Cargo manifest/lock and third-party source/license inventory.
- Runtime payload construction, structural limits and checksummed file manifest.
- Native builder Cargo configuration so vendored resolution works outside the
  checkout, with an empty Cargo home and no network access.
- CLI generic data argument validation and native runner launch validation.
- The version-four policy execution boundary, which must retain handler ownership
  only in the explicitly selected launch mode.
- Lifecycle documentation, support matrix and exact-revision qualification.

Do not add a crate first and leave offline payload support for a later slice.
Never weaken archive, payload identity, license or dependency checks to fit it.

## Acceptance required before completion

1. Ordinary CLI/native and embedded execution install no handler by default.
2. Invalid, duplicate, unsupported and non-network launch selections refuse
   before listeners, verifier children or handlers are created.
3. Independent external SIGINT and SIGTERM senders exercise idle stop, accepted
   graceful completion and forced grace expiry in actual CLI/native execution.
4. Repeat signals do not extend grace, admit new streams or leak registrations.
5. Cleanup errors, pending verifier kill/reap and execution-scope isolation remain
   covered; process-global handler behavior is documented and tested.
6. Build a standalone executable using only the relocated checked payload with an
   empty Cargo home and network disabled; remove sources and Node/PATH before
   runtime tests. Preserve Rust 1.74, host qualification and existing CLI tests.
7. Record upstream version, license, source provenance and dependency review.

## Alternative

Keep the existing dependency-free runtime and leave direct OS signals unsupported.
Trusted embedding supervisors can already request stop through the scope-owned
handle. An external shell/Python wrapper is a separate deployment dependency and
must not be presented as native signal integration.

The recommended change is broader than the already implemented notification and
source-loop prerequisites because it extends the trusted dependency/payload
boundary. Choose that strategy before implementing process-global hooks.
