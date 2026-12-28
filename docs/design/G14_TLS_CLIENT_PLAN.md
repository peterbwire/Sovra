# G14 TLS client dependency and transport proposal

Status: **bounded loopback strategy implemented and Linux-qualified through `74acd22`**.
Later library changes have focused evidence; see [qualification](../G14_QUALIFICATION.md).
Remote access remains a separate [proposal](G14_REMOTE_HTTPS_PLAN.md).
Founder continuation after the proposal authorizes this bounded strategy.
Assessment date: 2026-12-13. This document introduces no dependency or network grant.

## Historical assessment and initial scope (2026-12-13)

The current network host connects only to 127.0.0.1 under exact port grants.
`network_v4.rs` uses a connect timeout capped at 50 ms; this is not a suitable
assumption for general Internet latency. Existing HTTP clients are plaintext.
Sovra forbids unsafe code in its own source, requires Rust 1.74, and builds native
runners offline from a checked relocated runtime payload with vendored dependencies.
The current direct dependency is Linux signal-hook; its approved strategy must
not be mistaken for approval to add TLS.

Recommend a **TLS client foundation over explicitly granted loopback endpoints**
first, with independent local TLS peers. This proves certificate verification,
HTTP integration, cleanup and offline packaging before enabling remote addresses.
Do not broaden `connect_ports`, reuse listen grants or silently wrap existing
plaintext requests. Remote/DNS, inbound TLS servers and general HTTPS deployment
remain distinct G14 work after this foundation.

## Dependency alternatives and evidence

Metadata read from crates.io on the assessment date (not an audit or build result):

| Candidate | Published metadata | Assessment |
| --- | --- | --- |
| rustls 0.23.49 | Rust 1.71; Apache-2.0 OR ISC OR MIT | Recommended candidate; explicit provider and verification configuration. |
| ring 0.17.14 | Rust 1.66; Apache-2.0 AND ISC | Proposed provider; native C/assembly build and transitive unsafe code require review. |
| native-tls 0.2.18 | Rust 1.80; MIT OR Apache-2.0 | Current release exceeds the repository MSRV and introduces differing OS TLS backends. No MSRV increase proposed. |
| webpki-roots 1.0.12 | Rust 1.71; CDLA-Permissive-2.0 | Not needed for the initial explicitly supplied test trust anchors. Public trust-store lifecycle remains a later decision. |
| Rustls default provider (AWS-LC) | Current defaults include AWS-LC, logging, TLS 1.2 and post-quantum preference | Viable alternative, but broader provider/build review than the initial ring proposal. Not selected by default. |
| Direct OpenSSL or a TLS subprocess | Adds system-library/tool/runtime packaging and platform differences | Do not make native applications depend on an external TLS executable. OpenSSL may serve as an independent test peer. |

Sources: [Rustls metadata](https://crates.io/api/v1/crates/rustls/0.23.49),
[ring metadata](https://crates.io/api/v1/crates/ring/0.17.14),
[native-tls metadata](https://crates.io/api/v1/crates/native-tls/0.2.18),
[roots metadata](https://crates.io/api/v1/crates/webpki-roots/1.0.12).

Proposed root selection: pin Rustls `=0.23.49`, disable default features, enable
`std` and `ring`; pin ring `=0.17.14` in the resolved closure. Start with TLS 1.3
and HTTP/1.1 only. Do not enable TLS 1.2, early data, certificate compression,
key logging or a process-global provider installation. No FIPS/post-quantum claim.

Root MSRV metadata is insufficient: Rustls depends on rustls-pki-types,
rustls-webpki, subtle, zeroize and once_cell; ring also uses build/runtime crates
including cc/getrandom/libc/untrusted and target-specific dependencies. Resolve and
review the complete closure before adding it, including compatible transitive
pins and advisories. Reject an incompatible or vulnerable candidate rather than
raising MSRV or selecting an unreviewed older release silently. A different
provider/version strategy requires updating this decision for review.

No dependency closure, advisory scan, build, licensing completeness or memory
bound has yet been validated. Approval authorizes that work, not a security claim.

## Proposed authority and execution shape

- Add a separate optional `tls_clients` list in external v4 host policy, bounded
  to 16 distinct named endpoint grants. Omission denies TLS. A grant binds an
  endpoint alias, loopback port, exact ASCII certificate server name and explicitly
  supplied trust-anchor file. Port zero, wildcards and malformed/duplicate grants
  refuse. Do not inherit plaintext, listener, environment or OS proxy authority.
- A proposed `https.get` request selects an endpoint alias and raw target only.
  The source cannot override address, trust, SNI, verification, protocol version
  or client credentials. Existing `http.*` operations retain their contracts.
- TCP still connects to 127.0.0.1 in the first profile. SNI/certificate identity
  are checked against the policy name, not an untrusted Host or forwarded header.
  Host and ALPN are derived consistently; advertise only http/1.1 and refuse a
  negotiated incompatible protocol. Never fall back to plaintext.
- Trust files are explicitly external policy inputs, bounded and captured before
  socket effects using guarded file handling. No ambient root discovery or public
  root bundle in this first profile. Validate expiry, chain and server name using
  the selected verifier; never ship a skip-verification switch.
- Pending TCP/TLS/HTTP operations share the original monotonic deadline,
  cancellation, work/I/O and stream-custody limits. Failed handshake, verification,
  truncated TLS, close, drain or cancellation must release ownership. Keep raw
  socket operations separate from TLS application I/O so no ciphertext/plaintext
  confusion is possible. No successful response before authenticated completion.
- Disable cross-endpoint session sharing and 0-RTT. Redirects, DNS, retries,
  cookies, client certificates and credential forwarding remain unsupported.
- Bound handshake records/buffers, peer certificate input and retained output
  through real library APIs. Document unavoidable provider work; no hard CPU or
  allocation guarantee merely because socket reads are bounded. If current
  interfaces cannot meet the selected bounds, stop before exposing source calls.

Exact JSON field grammar, byte caps and error schema must be recorded and tested
before implementation of the policy step. This proposal fixes the authority
separation; it does not approve arbitrary additional knobs.

## Milestones and acceptance

1. **Dependency and offline payload gate.** Resolve/pin the complete closure;
   review source/provenance/advisories/licenses/target/MSRV and provider internals.
   Vendor sources and notices; update package/payload verification together.
   Pass exact Rust 1.74, all-target check/Clippy and existing vendor/payload tests.
   Build a relocated native runner offline with an empty Cargo home. Report any
   C compiler/assembler requirements at build time, and prove no added tool is
   needed by the resulting executable at runtime. Do not relax payload limits
   without measured file/size justification and review.
2. **Trusted Rust TLS owner.** Test a real independent loopback peer: valid chain,
   wrong name/root, expired certificate, fragmented handshake, no application
   bytes before verification, timeout/cancellation, peer truncation and cleanup.
   Test TLS-1.2-only refusal for the selected TLS-1.3 profile. Test concurrent
   host scopes and provider configuration without global registration.
3. **Explicit policy/source/native integration.** Document strict operation and
   policy schemas, then prove no-grant/listen-only/plaintext-only denial before
   connection; unchanged old policy behavior; malformed trust inputs before
   effects; and a Sovra GET using existing response metadata helpers. Repeat after
   app/library removal with cleared PATH and external trust/policy fixtures.
4. **Qualification and limits.** Add mandatory positive-evidence stages to G14,
   preserve HTTP framing regressions, run the full Linux profile and retain exact
   versions/hashes. Other OS runtime, production identity/revocation and remote
   networking are not implied by local TLS success.

## Remote transport follow-up (not enabled by the first milestones)

Decide endpoint identity/address grants, DNS resolution budgets and rebinding
checks, forbidden destinations, redirect reauthorization, proxy policy, trust
updates/revocation and connection timeout behavior before any remote socket API.
The present 50-ms loopback connect limit must be reassessed without silent retries
or blocking cancellation regressions. Server certificate/key custody and inbound
TLS are separate from client verification. No public-network tests using private
credentials or deployment changes are authorized by this plan.

## Files affected after approval

- `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`, `vendor/`, `third-party.json`,
  `THIRD_PARTY_NOTICES.txt` and package inclusion/provenance checks.
- `src/native_build.rs`, runtime-source manifests/runner packaging,
  `scripts/build-native-runtime-payload.ps1`, native/vendor verification tests.
- New trusted TLS owner beside `src/compiler/v2/network_v4.rs`, plus
  `network_host_v4.rs`, `data_host_policy.rs` and HTTP client integration.
- Explicit Sovra client helpers/examples, independent peer tests,
  `scripts/qualify-g14.py`, qualification/support/checklist documentation.

Approved scope: proceed with this Rustls/ring **loopback TLS client** strategy
and the dependency/offline-payload gate first, preserving MSRV and old authority.
Do not add remote access, change language semantics or claim production TLS.


## Dependency packaging checkpoint — 2026-12-14

The verifier now accepts explicit relative `license_files` and optional vendor
`directory` values equal to the crate name or `name-version`. Identities match
both name and version; duplicate identities/directories and unsafe paths are
refused. Existing MIT-only inventories retain byte-for-byte notice compatibility.
Explicit inventories must list licenses for every package; license selection
still requires human dependency review, not inference by the verifier.

The isolated Rustls 0.23.49/ring 0.17.14 probe constructed a TLS 1.3 client with
Rust 1.74.0 using `cargo +1.74.0 run --offline --locked` against staged vendor
sources. The first cache-only attempt failed to resolve rustls; vendored source
replacement resolved that environmental failure. This was a Linux construction
probe, not a handshake, cross-platform check or relocated Sovra payload test.
Rustls emitted a deprecation warning for the ring provider's lack of post-quantum
algorithms. Provider integration must account explicitly for that limitation.
A preliminary OSV batch query for the 30 resolved registry packages returned no
matching advisories on 2026-12-13; this is not a security audit or a release gate.
The temporary probe is exploratory evidence, not a committed reproducible fixture.

Repository Cargo dependencies and vendor contents are unchanged. Remaining gate:
review and retain the exact closure, feature graph, licenses and advisory evidence;
add pinned sources and a reproducible provider test; measure payload bounds and
qualify offline relocated builds. TLS operations and certificate/handshake failure
tests follow that gate. G14 remains partial.


## Reproducible dependency probe — 2026-12-14

[The retained probe](../../toolchain/tls-probe/README.md) now includes the exact
candidate Cargo lock and integrity/license inventory. Nested license paths are
validated component by component; absolute, empty, dot, parent and backslash
components are refused. This preserves ring's nested third-party notices without
relaxing symlink or file checksum verification.

`python3 scripts/test-tls-dependency-probe.py /tmp/sovra-tls-vendor` passed on
Linux with Rust 1.74.0: 30 crates / 1,866 hashed source files (1,896 including
checksum manifests), offline build with an empty Cargo cache, then copied binary
execution after deleting sources/build output and clearing PATH. The provider's
post-quantum deprecation warning remains visible. This replaces the earlier
unretained constructor experiment with reproducible inputs; it does not replace
full Sovra payload or handshake qualification. Root dependencies remain unchanged.

## Root dependency integration — 2026-12-14

The root toolchain now pins Rustls 0.23.49 and ring 0.17.14 with the retained
30-package closure, source checksums and complete collected license notices.
See [dependency review](../../toolchain/tls-probe/DEPENDENCY_REVIEW.md) for the
resolved feature tree, dated OSV response, native build tools and trust limits.
All 1,896 vendor files are tracked, including conditional Windows libraries;
no runtime payload size limit was raised. The root Rust 1.74 all-target check,
strict all-target/all-feature Clippy, formatting, vendor regression and source
archive tests passed. The native payload test now also requires Rustls/ring and
nested once_cell notices in the distributed executable.

This integrates build dependencies, not TLS host operations. TLS certificate and
handshake failure cases, bounded I/O, policy grants and cleanup remain the next
transport work. Windows/macOS and full G14 qualification remain outstanding.

The Linux relocated offline native signal-server test passed with the expanded
closure, empty Cargo cache and unchanged payload bounds. Native startup, embedded
notices and existing shutdown behavior passed after project/installed removal
with PATH cleared. The first attempt was blocked by sandbox loopback permissions;
the permitted rerun passed. This completes the Linux dependency/payload gate,
not TLS transport implementation or cross-platform qualification.

## Explicit configuration and certificate verification — 2026-12-14

`configure_tls_client` in `src/compiler/v2/tls_client_v4.rs` is a trusted Rust
configuration helper, not a socket owner or source-visible operation. It admits
an ASCII DNS name up to 253 bytes, nonempty labels up to 63 bytes, alphanumeric
or interior hyphens only, with no IP literal, wildcard or trailing dot. It admits
1–16 distinct DER anchors, each nonempty and at most 64 KiB, total at most 256 KiB;
size/duplicate checks precede DER parsing. Invalid name, trust limit, malformed
anchor and provider configuration have distinct error variants. No file access,
ambient roots, global provider registration or network effect occurs.

The helper selects TLS 1.3, advertises only HTTP/1.1, disables session resumption,
early data and secret extraction, and installs no key logger or client identity.
The ring provider's deprecation allowance is confined to the approved provider
selection function, with its lack of post-quantum protection documented. This is
not a general warning suppression. The returned configuration is intended for
trusted Rust code; policy admission and transport ownership still must constrain
source programs before any HTTPS operation is exposed.

Committed independently generated public DER fixtures exercise the standard
WebPKI verifier at fixed times: accepted chain/name, unknown issuer, wrong name,
expired and not-yet-valid leaf. Input tests cover DNS boundaries, empty/duplicate/
malformed/oversized trust, aggregate limits and repeated construction without a
global provider. These verify configuration and chain validation only; they do
not test handshake signatures, negotiated protocol, resumption on the wire,
independent peer interoperability, I/O bounds, cancellation or cleanup. Those
remain milestone 2 work before policy/source integration.

## Bounded handshake owner — 2026-12-14

`authenticate_loopback_tls` consumes an already-authorized TCP stream whose peer
must be exactly IPv4 127.0.0.1. It does not connect or grant authority. It returns
an opaque authenticated owner only after TLS 1.3 and HTTP/1.1 ALPN completion;
missing/incompatible ALPN is refused. There is no raw socket accessor or
application-write API, and no plaintext fallback. Drop shuts down the socket.
All errors consume and close the supplied owner.

The caller supplies its original monotonic deadline, at most 30 seconds ahead,
and an atomic cancellation flag. The nonblocking pump checks both between I/O
and provider calls and before returning success. Combined ciphertext reads and
writes are capped at 256 KiB, pump iterations at 30,000; both may be lowered to
zero. Each read is at most 16 KiB. Rustls output buffering is limited to 32 KiB;
this setting is **not** a bound on all internal allocations or certificate work.
Idle waits are at most 1 ms or the remaining deadline. Provider calls are not
preemptible, so CPU/deadline enforcement is cooperative, not a hard real-time
or total-memory guarantee. Errors distinguish policy/configuration, cancellation,
timeout, work/byte limits, TCP/EOF and TLS/protocol failures.

The independent Python ssl/OpenSSL MemoryBIO peer covers valid and fragmented
handshakes, wrong name/root, TLS-1.2-only and incompatible ALPN refusal, truncated
handshake, stalled peer, cancellation and exhausted byte/work budgets. It waits
for closure and refuses application plaintext. Fixtures include an intentionally
public test-only leaf key; root keys remain discarded. Fixed-time unit tests
cover expiry; the live peer tests currently use a leaf valid through 2030.

This is milestone 2 progress, not a complete HTTPS transport: authenticated
application reads/writes, post-handshake truncation, shared lifetime budget and
stream-slot custody, further hostile-peer bounds, policy/source/native integration
and full qualification remain open. No TLS source operation is exposed.

## Authenticated one-shot application exchange — 2026-12-14

`AuthenticatedTlsStream::exchange` consumes the authenticated owner, accepts at
most 64 KiB request plaintext and at most 64 KiB response allowance (including
zero), and uses the remaining original ciphertext, pump-step and monotonic deadline
budgets. It cannot reset them. The caller passes its cancellation flag; no source
operation or authority is installed. Request admission occurs before any plaintext
write. Output is collected privately and published only after Rustls reports
peer close_notify; truncated TCP EOF, cancellation, time/work/wire limits and
response overflow discard the partial result and close the socket. Empty clean
responses succeed. Write success does not prove peer application processing.

The common pump is shared by handshake and application I/O. Application writes
are queued in at most 16 KiB chunks. Response reads are at most 4 KiB and probe
one byte beyond the remaining application allowance to distinguish exact-size
clean responses from overflow. Provider work remains cooperatively bounded;
output-buffer settings are not a whole-process memory guarantee.

The independent peer verifies authenticated `ping`/`pong`, fragmented response
records and close_notify, empty clean response, response overflow, omitted
close_notify, a stalled application peer, original deadline expiration after
handshake, cancellation, retained ciphertext exhaustion and oversized application
admission before plaintext. No HTTP parser is bypassed or added here: this is a
close-delimited one-shot transport, not HTTP keep-alive, pooling, retry or streaming.
Shared host stream-slot custody, strict external trust-file/policy admission,
HTTP framing integration, source/native operations and full qualification remain
open. The existing host continues to expose no HTTPS operation.

## Shared stream reservation custody — 2026-12-14

The trusted `authenticate_reserved_loopback_tls` adapter consumes a
`LoopbackStream` without cloning its socket or releasing/reacquiring its slot.
The same network authority domain counts the reservation during handshake,
authenticated ownership and one-shot application I/O. Admission/configuration
failure, handshake failure/cancellation/timeout, application failure/success and
explicit drop all release it. Socket fields close before reservation fields drop.
The raw trusted socket API remains available with its original behavior.

The adapter inherits narrower network byte ceilings: each underlying TLS read
or write is at most the network allowance (and at most 16 KiB), while each
application request/response allowance is at most that network allowance and
64 KiB. Zero network byte allowance refuses before TLS bytes. The deadline is
the earlier of the caller's original deadline and the current network operation's
millisecond limit; handshake/application exchange never refresh that deadline.
Ciphertext and pump budgets still span the entire TLS lifetime.

Independent-peer cases exercise one-slot exhaustion before/after authentication,
normal drop, successful exchange, truncated exchange, certificate failure,
zero/small byte allowances and reuse of the same authority domain. A stalled
handshake test observes real ClientHello bytes before checking pending reservation
custody and cancelling. Separate tests exercise the narrower network timeout and
configuration rejection before bytes, then verify peer EOF and a zero slot count.

This adapter is a Rust embedding boundary, not an implicit TLS grant for source
programs. The future host must separately validate TLS endpoint policy before
connecting/upgrading. External trust-file snapshots, denied-by-default TLS grants,
HTTP integration and source/native operations remain open; no HTTPS operation is
yet available to Sovra programs.

## TLS policy schema for the next implementation slice

Optional version-four `tls_clients` is an array of at most 16 objects, each with
exactly `alias`, `port`, `server_name` and `trust_file`. Alias is 1–64 ASCII bytes:
letters/digits, underscore or hyphen. Port is an integer 1–65535; server_name
uses the existing bounded ASCII DNS grammar. Duplicate aliases or duplicate
(port, server_name) identities refuse. Trust_file is a nonempty absolute native
path up to 4096 UTF-8 bytes, without NUL. It names exactly one DER trust anchor
in a regular file, 1–65536 bytes. No PEM bundle, ambient roots or relative-path
resolution is implied. All entries are structurally validated before opening
trust files; files are captured before a host is returned. Linux uses nonblocking,
no-follow final-component opens; Windows rejects final reparse points. Other
platforms refuse this new trust-loading path until guarded loading is qualified.
Parent directories are trusted administrator inputs, not a sandbox containment
boundary. Existing generic JSON duplicate-key rejection continues to apply.

Omission/empty array grants nothing. This table is independent of listen_ports
and connect_ports; loading it must not populate either plaintext grant set.
This slice only captures endpoint authority for future host integration; unknown
HTTPS source operations remain refused. A later request must select the alias,
never override the port, certificate name or captured trust.

## TLS endpoint policy snapshot implementation — 2026-12-14

The schema above is now loaded by the version-four policy dispatcher into an
immutable `TlsClientGrant` table on `NetworkHostV4`. All endpoint structures are
validated before trust-file opens. Case-insensitive DNS comparison rejects
same-port duplicate identities; alias lookup itself remains exact. Captured DER
is validated by the selected Rustls configuration before the host is returned.
TLS records never call plaintext listen/connect grant methods. Existing policy
omission and empty-table behavior remain denied, and source `https.get` is still
unsupported. Trusted Rust metadata inspection does not create socket authority.

Linux tests cover snapshots surviving trust-file deletion, no inherited/granted
plaintext authority, unknown HTTPS refusal, malformed/unknown/duplicate fields,
invalid aliases/names/ports/paths, duplicate endpoints, 16-entry/64-byte alias
positive boundaries, oversize count, and missing/empty/oversized/malformed/symlink/
directory/FIFO trust refusal. A missing first trust file plus invalid later entry
proves structural validation precedes trust I/O. Windows guarded-open code follows
the existing loader convention but is not runtime-qualified here; other platforms
refuse nonempty trust loading. No native HTTPS execution is claimed.

Next: connect under a separate TLS endpoint grant using shared stream custody,
derive Host/SNI from that grant, build/validate bounded HTTP GET request/response
framing, then expose the exact source operation and prove denial before socket
effects when the TLS grant is absent. Full G14 qualification remains outstanding.

## Trusted host exchange through explicit TLS grants — 2026-12-14

`NetworkHostV4::tls_exchange` now selects a captured endpoint by exact alias and
performs one authenticated bounded exchange. No source operation is registered.
Alias absence is refused before connection; listen/connect port grants are never
consulted or changed. The network's internal TLS connection path accepts only a
validated grant and shares the existing stream counter. It connects solely to
127.0.0.1 at the grant port, using the captured certificate name and DER snapshot.
The method has no address, SNI, certificate or trust override parameter.

Preflight rejects stopped/draining hosts and invalid byte/work limits before
connecting. A single deadline, narrowed by host network and HTTP time ceilings,
covers connect, handshake and application exchange. The TCP syscall retains the
existing 50 ms maximum and also honors the remaining total time. The execution
scope's sticky stop flag is used at every stage; all outcomes release the slot.
Transport failures use stable policy/limit/timeout/cancelled/io/tls error classes
and a generic message without reflecting certificate or trust-path details.

Independent-peer tests prove grant separation with a nonblocking listener that
receives no denied connection, valid captured trust after file deletion, successful
exchange without plaintext authority, certificate/truncation failure cleanup, and
host-stop cancellation after the peer confirms receipt of authenticated request
bytes. The request is still raw trusted-Rust transport data: HTTP request building,
Host derivation, response framing and exact source/native operation integration
remain mandatory before exposing HTTPS to Sovra programs. Full G14 qualification
and additional-OS execution remain open.

## Trusted HTTPS GET request/response integration — 2026-12-14

`NetworkHostV4::https_get(alias, target)` now builds a GET using the shared client
request validator and a grant-derived `Host: server_name:port`. The target stays
raw origin-form; absolute/network-path URLs, fragments, control/space bytes and
oversized heads refuse before connection. Callers cannot override Host, SNI,
trust, credentials or headers. It sends `Connection: close`; no redirect, proxy,
retry, cookie or credential-forwarding behavior is installed.

After authenticated TLS close_notify, the shared `HttpClientBuffer` parses the
response using existing HTTP head/body/work limits. Existing informational,
fixed-length and chunked framing rules apply. The shared response encoder returns
the same status/header-pair/Base64-body descriptor as plaintext clients, preserving
non-UTF-8 header bytes. Duplicate/conflicting lengths, extra bytes, incomplete
bodies and body-limit violations refuse. A complete HTTP body without TLS
close_notify still fails at the transport layer. Redirects are returned as data.

One deadline spans request construction, connection, TLS exchange, parsing and
final result admission. HTTP io_operations narrows the TLS pump-step allowance;
the response's total collected wire plaintext remains capped at the network byte
limit or 64 KiB, whichever is lower. This is a bounded close-delimited one-shot
profile, not streaming or persistent HTTPS. Stop/time are rechecked before the
parsed descriptor is published. Parser work is bounded, not preemptible mid-call.

Independent peers verify the exact request bytes and all observed SNI callbacks,
fixed/chunked/informational responses, binary headers, redirect return, framing
errors, lower body bounds and missing TLS closure. The first fixture incorrectly
required exactly one SNI callback; it now requires every observed name to match
the grant while permitting repeated callbacks during handshake.

No source operation has been registered. Remaining work includes the exact HTTPS
source schema, VM checkpoint/cancellation integration, response admission under
VM limits, standalone native acceptance and full G14 qualification. Trusted Rust
helper success does not imply these layers are complete.

## Caller checkpoint propagation in TLS transport — 2026-12-14

Added `authenticate_reserved_loopback_tls_with_checkpoint` and
`AuthenticatedTlsStream::exchange_with_checkpoint`, following the network
adapter's nested result convention: `Result<Result<T, TlsHandshakeError>, E>`.
The caller's arbitrary error is returned unchanged as the outer error; it is
neither cloned nor converted into a transport error. Existing APIs delegate with
an infallible checkpoint and retain their contracts.

Checkpoints run before admission/I/O, between pump stages, before processing
received TLS packets, while waiting and before application-result publication.
Stop/time controls are checked around the callback, so a callback that consumes
the deadline cannot authorize a later socket effect. Provider work remains
non-preemptible. Failure closes the consumed owner, releases reservations and
discards partial application output.

Tests preserve the identity of a caller-owned error allocation, prove preflight
failure sends no ClientHello, observe real ClientHello bytes before cancelling a
pending handshake and verify slot cleanup. An independent peer sends partial
authenticated response bytes before triggering the caller failure; no response
is returned. Existing TLS/HTTPS behavior remains covered.

This provides the transport hook needed by the VM, but does not yet route the VM
callback through the host HTTPS helper or register `https.get`. Those host/source
changes, response materialization checks and native acceptance remain next.

## Source schema for host/VM integration

The new synchronous version-four request is exactly
`{"version":4,"op":"https.get","endpoint":"alias","target":"/path?query"}`.
Endpoint is a nonempty ASCII alias of at most 64 bytes with letters/digits/underscore/
hyphen; target uses the existing raw origin-form validator. Unknown/duplicate
fields, port/name/trust/header overrides and optional plaintext-client knobs are
rejected. The result is the existing final response descriptor, not a handle.
The caller's VM checkpoint must run throughout the operation and before result
publication. The existing host-call JSON cost and materialization preflight must
admit the result before building a Sovra value. Requests remain sequential,
cooperatively interruptible and bounded; this does not introduce async syntax.

## Source/VM and standalone acceptance — 2026-12-14

The exact source schema above is now registered. `https_get_with_checkpoint`
threads the VM callback through preflight, shared connect, TLS authentication,
application pumping, parsing and final response publication. The original caller
error remains the outer result; internal cancellation placeholders never replace
it. Existing no-callback Rust APIs keep their contracts. `std::host_call` continues
to use its existing JSON cost/materialization preflight before building VM values.

Actual Sovra package tests pass for explicit-authority success, absent-authority
refusal, cancellation after the independent peer observes the authenticated
request, and a materialization diagnostic after a valid 4096-byte HTTP body
exceeds a 4096-byte VM text allowance once encoded. Strict request overrides are
rejected before connection. CLI and standalone native acceptance also pass: the
native run uses external policy/trust after project deletion with cleared PATH,
and a run without policy fails. No Node/Python/Rust tool is used by that executable
at runtime; Python/OpenSSL is the independent peer only.

The new TLS policy/host/transport/source targets are mandatory in the G14 runner,
now 23 Rust targets including the library. This extends the next qualification
run; it does not relabel old retained evidence. Native positive acceptance and
focused regressions do not complete the full G14/other-OS/production gates.
See [the source reference](../reference/https-client-v4.md) for usage and limits.

## Full expanded Linux qualification — 2026-12-19

The source/native checkpoint above is now covered by the full G14 run at
`74acd22`: all 24 stages and 890 Rust tests across 23 targets passed, without
failures, ignored or filtered tests. Start, stage-end and final source hashes
match. See [qualification evidence and commands](../G14_QUALIFICATION.md).
This closes the expanded Linux qualification milestone only. Additional OS
runtime acceptance, DNS/remote grants, inbound TLS and production trust lifecycle
remain outside the implemented loopback client contract.
