# Explicit Linux signal-driven HTTP shutdown

Status: experimental Linux CLI/native launch mode. G14 production deployment,
streaming, TLS, credential lifecycle and other runtime platforms remain partial.

Use an application that calls `serve_until_stopped(grace, capacity)` as shown in
the [HTTP example](../../examples/http-loopback/README.md). A trusted launch may
select the mode explicitly:

```sh
svr run --experimental-generics --experimental-data --locked --host-policy policy.json --stop-on-signal app
./server --host-policy policy.json --stop-on-signal
```

The flag requires a version-four network policy and a checked data package;
unsupported hosts, invalid options and version-three policies refuse. Ordinary
commands and native launches do not install handlers. Without the flag, SIGTERM
keeps its default process-termination behavior; source does not gain signal
registration authority from its network grants.

Before network execution, the process registers SIGINT and SIGTERM to set its
scope-owned atomic stop flag. The callback performs no VM work, socket cleanup,
credential handling or application parsing. The source loop observes stop before
accepting, closes admission once, progresses accepted work during the original
grace and forces remaining owner cleanup on polled expiry. Repeated signals do
not extend grace or trigger an implicit second-signal hard abort. OS scheduling,
trusted cleanup and global VM limits retain their documented constraints.

## One-shot process boundary

This is a process launch mode, not an embedding facility. The underlying signal
registry does not restore default handlers when registrations are removed. Sovra
removes its callbacks on return and refuses a second signal-mode installation in
the same process; the CLI/native process then terminates. The launch-only
`DataHostPolicy::execute_with_process_signals` API must not be used by embedders
that continue executing after return. Embedders retain the ordinary execution
API and explicit `NetworkStopHandleV4` supervisor capability, with no implicit
process-global hooks. Existing third-party signal handlers may be chained by the
upstream registry; arbitrary embedding/supervisor combinations are not qualified.

## Offline sources and notices

Six exact registry packages are pinned by Cargo.lock and preserved under vendor,
including conditional dependency sources needed for offline resolution. The
[dependency inventory](../../third-party.json) records versions, registry archive
checksums, checksum-manifest digests, licenses and source URLs. CI checks the
independently pinned manifests as well as every vendored file, so changing a
source file and rewriting its local checksum is refused. Cargo also validates
used dependency sources;
Git attributes preserve their original bytes on Windows. Sovra's own unsafe-code
prohibition remains enabled; upstream platform implementations contain unsafe
code behind the reviewed safe notification API.

The runtime payload contains vendor sources, Cargo configuration and notices.
Native linking selects that payload's vendor directory explicitly rather than
relying on a developer's Cargo cache. Source-release packaging retains the same
closure even though Cargo omits nested package directories from its initial
archive. `--third-party-notices` retrieves embedded notices from the compiler or
native binary, including after project/payload removal.

## Evidence and remaining gates

Independent Linux clients send actual SIGINT/SIGTERM to CLI/native processes.
They observe listener readiness through the child's procfs descriptor/socket
identity without a dummy connection, verify idle stop, complete a held body after
a healthy request during drain, require new admission refusal, repeat signals,
and require forced EOF when the body stays incomplete. Default launches must
still terminate on SIGTERM. Native qualification builds using a relocated
checksummed payload with an empty Cargo home and offline Cargo, then removes
both payload and project and clears Node/PATH before signal tests.

The authenticated application fixture exercises both launch paths with a real
pending verifier. After SIGINT, the listener closes, the verifier grants the
already accepted request, and the client receives the authenticated principal.
After SIGTERM, an unreleased verifier reaches the 450 ms drain deadline and
the client observes EOF with an empty response. Both cases check credential
redaction, one verifier invocation, child PID disappearance and port reuse.
The native case runs after source removal with an empty tool search path.

Run the integration target on Linux with Python 3 and the native build tools:

```sh
cargo test --locked --offline --test http_authenticated_server_v4
```

Windows/macOS signals, general embedding handler coexistence and hard
preemption remain open.
