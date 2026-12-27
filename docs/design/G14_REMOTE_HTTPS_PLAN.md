# G14 explicit-address HTTPS proposal

Status: **strategy approved; policy snapshots and owned connection path implemented; qualification partial**.
Founder continuation after the concrete proposal approved this strategy.
This extends the completed experimental loopback client, not its existing grants.
The first two milestones capture remote metadata and connect through exact-address
TLS grants. Source/native acceptance now includes hosted private-link namespace evidence at
`a45d8cf`, including neighboring address/port isolation. Milestone 4 is complete
for controlled Linux namespaces; milestone 5 qualification remains partial.
Full expanded Linux qualification passed at `08566d1`.
No dependency or syntax was added.

## Assessment and selected scope

`tls_policy_v4.rs` captures alias/port/certificate name/DER trust. `network_v4.rs`
constructs 127.0.0.1 internally and caps connect at 50 ms. The existing transport
owns a shared stream reservation, aggregate deadline, byte/work budgets and caller
checkpoints. `https.get` and the Sovra client helper already accept alias/target.
Keep those source interfaces and the explicit Rustls provider/trust configuration.

Propose an opt-in exact IPv4 destination per remote TLS grant before DNS. This
supports operator-managed endpoints without giving source programs arbitrary
URL, resolver or proxy authority. It does not provide general Internet browsing,
public root-store maintenance, inbound TLS or a production identity lifecycle.

Alternatives: adding optional addresses to existing `tls_clients` risks silently
broadening a loopback contract; system DNS introduces blocking resolution and
address-change authorization; a new async socket dependency expands packaging and
runtime review. Prefer a separate grant list using existing standard-library
connect primitives first. IPv6, DNS, retries and address failover remain separate.

## Proposed policy contract

Add optional `remote_tls_clients` to external version-four policy. Each entry has
exactly `alias`, `address`, `port`, `server_name`, `trust_file`, `connect_ms`.
For example (documentation-only address; not a working service):

```json
{"version":4,"remote_tls_clients":[{"alias":"service","address":"192.0.2.10","port":443,"server_name":"service.example","trust_file":"/absolute/path/root.der","connect_ms":250}]}
```

- Parse address as strict canonical dotted-decimal IPv4, never a hostname, integer,
  abbreviated address, URL or CIDR. Require exact address round-trip equality.
- Reject unspecified, multicast, limited broadcast, link-local, 0/8 and reserved
  240/4 destinations. Permit exact private and loopback addresses only because
  operators explicitly grant them; never infer that a grant is Internet-safe.
  Application-layer service authorization remains necessary. Directed-broadcast
  classification depends on routing/netmasks and is not promised by this parser.
- Port, alias, certificate name and captured DER trust retain existing checks.
  Certificate DNS name selects SNI/Host and identity verification, not resolution.
  An IP destination never weakens certificate verification.
- Cap the combined local/remote lists at 16 grants and require globally unique
  aliases. Reject duplicate destination/port/case-normalized-name identities.
  Validate both lists structurally before opening any trust file; publish only a
  completely validated snapshot. Existing trust-byte ceilings remain unchanged.
- No inheritance from `connect_ports`, listener grants, proxies, environment,
  redirects or another alias. Existing `tls_clients` stays loopback-only.
  Source selects an alias and origin-form target; it cannot override these fields.
- `connect_ms` is an integer in 1..250. Actual timeout is the minimum of this cap,
  remaining aggregate deadline and existing network time allowance. One attempt;
  no retry resets. Existing local grants keep their 50 ms behavior.

Old binaries reject the unknown policy field; omitted lists deny remote access.
Existing valid local policies and source programs retain their behavior. This is
an additive opt-in authority expansion, not a change to language semantics.

## Ownership, cancellation and limitations

Generalize only the internal admitted connection path to an explicit socket
address, retaining the public loopback API's fixed address and port checks. Keep
raw sockets private and shared slot ownership continuous through TLS/exchange.
Rename internal loopback-only types/docs where needed without breaking public
stage APIs or misrepresenting scope. Remote connections remain Linux-only until
platform runtime qualification passes.

Check caller/stop/deadline before connect and immediately afterward. A blocking
connect syscall is not interruptible by VM callbacks: selecting 250 ms permits
that much requested syscall timeout, subject to OS scheduling, versus today's
50 ms. Do not claim a strict wall-clock cancellation bound. Reject elapsed
aggregate deadlines before starting TLS or publishing results. Authentication,
HTTP parsing, response limits and failure cleanup keep their current contracts.

No automatic redirect following, credentials, ambient roots, TLS fallback or
verification bypass. Static addresses require operator updates when a service
moves. Failure is explicit; there is no fallback to plaintext or DNS.

## Milestones and acceptance criteria

1. **Policy snapshots:** table-driven valid/invalid/duplicate/combined-bound tests;
   old local policies unchanged; no file opens on structurally invalid lists;
   denial before socket effects when an alias is absent or belongs to other grants.
2. **Owned connection path:** preserve shared slot/deadline/work/byte limits;
   one-attempt timeout narrowing; caller error and stop propagation; all failure
   paths release resources. Existing loopback tests remain mandatory.
3. **HTTPS source and native integration:** unchanged alias/target schema,
   independent TLS peer with matching and mismatched identity, no plaintext
   fallback, strict framing and decoder compatibility; native execution after
   application/library removal with external policy/trust and cleared PATH.
4. **Actual non-loopback evidence:** controlled reachable non-loopback test host or
   isolated network namespace, explicit routing and certificate identity. Check
   successful connection and denied neighboring address/port. Loopback fixtures
   alone cannot qualify this milestone. Record unavailable infrastructure as an
   open gate, never a passed/skipped remote qualification.
5. **Qualification:** full frozen-source G14 run, Rust 1.74, packaging/offline
   payload checks, docs/course updates and exact evidence hashes. Other OS,
   production deployment and DNS remain explicitly open.

Affected components: `src/compiler/v2/{tls_policy_v4,data_host_policy,network_v4,
network_host_v4,tls_transport_v4}.rs`; TLS policy/host/transport/source tests;
independent peer fixtures; native packaging acceptance; G14 qualification,
capability/checklist/course and network-policy documentation. The Sovra helper
API should need no change. No new dependency is proposed.

The approved strategy includes the explicit maximum 250 ms connect-timeout
tradeoff. That timeout now narrows the one-attempt connection deadline.
Approval does not certify security or close the remaining G14 gates.

## Policy milestone evidence

The shared loader validates local and remote lists before reading any trust file,
then captures immutable address/timeout/trust snapshots. The combined ceiling is
16; aliases are global and identity duplicates include the actual IPv4 address.
Existing local grants remain fixed to 127.0.0.1 with no remote timeout metadata.
The private connect path explicitly rejects every remote-list grant, including
loopback-address entries, until connection support is implemented and tested.

`tests/tls_policy_v4.rs` covers canonical/refused addresses, timeout boundaries,
combined counts/duplicates, structural error precedence over missing trust files,
trust snapshots and actual no-socket-effects refusal. This is policy acceptance,
not remote connection or non-loopback qualification. Milestones 2–5 remain open.

## Owned connection milestone

The private admitted connect path now selects the captured IPv4 address and port.
Remote grants use the minimum of connect_ms, network time allowance and the
remaining aggregate deadline; local grants retain a 50 ms cap. Checkpoint time
consumes that attempt deadline. No DNS, retries, fallback or extra grants occur.
A private TLS adapter verifies the socket peer against the exact captured address
and port, retaining certificate-name/trust checks and shared reservation custody.
Public loopback adapters retain their 127.0.0.1 restriction and API names.

Independent-peer tests use 127.0.0.2 with a separate 127.0.0.1 listener on the same
port to detect incorrect destination selection. They cover success, wrong identity,
truncation and cleanup, plus preflight budgets/stop/caller errors. This is still
loopback evidence: actual non-loopback, source/native and full qualification gates
remain open. Earlier policy-only refusal above describes the previous milestone.

## Source and native acceptance

`tests/https_source_v4.rs` now runs the same local-library consumer through local
and explicit-address policies, with independent peers on 127.0.0.1 and 127.0.0.2.
The single built native binary is tested under both policies after app/library
removal, with external trust and cleared PATH; missing-policy execution fails.
The source case separately checks successful descriptors, wrong certificate names,
truncated TLS responses and absent authority. Existing VM cancellation, response
materialization and decoder cases remain in the full ten-test target.

No product source changed in this milestone. This covers milestone 3 on controlled
loopback addresses only. Milestone 4 requires genuine non-loopback infrastructure;
milestone 5 requires a fresh full qualification and packaging checks.

## Local-interface evidence — 2026-12-23

The opt-in [local-interface runner](../reference/https-local-interface-acceptance.md)
passes six CLI cases on an assigned non-loopback IPv4 address, recording source/
compiler hashes and the kernel local route. This strengthens address-handling
coverage but does not close milestone 4: cross-machine/routed-namespace and native
acceptance remain open. Namespace creation is unavailable in the current workspace
(read-only uid_map). No cross-machine success or passing skip is inferred.

## Packaging component of milestone 5 — 2026-12-23

The existing relocated offline native signal-server test and source-vendor
archive checks passed through `797329a`, with unchanged source hashes. See
[commands and retained evidence](../G14_QUALIFICATION.md). The native build used
an empty Cargo home and the relocated runtime payload; startup/signals/notices
passed after installation and app removal with PATH cleared. This verifies the
updated toolchain's packaging path, not remote HTTPS exchange from that payload.
The full frozen-source G14 run and cross-machine acceptance remain outstanding;
this does not close milestone 5 or G14.

## Full expanded Linux checkpoint — 2026-12-24

The retry at `08566d1` passed all 24 stages and 903 Rust tests across 23 targets,
with complete coverage and unchanged source hashes. See [qualification](../G14_QUALIFICATION.md)
for the 14,400-second Rust allowance, command and retained evidence. This supersedes
historical pending full-suite notes above. The existing offline packaging check
and this full suite establish their documented Linux scope; milestone 4's
cross-machine/routed-network evidence remains open. No deployment/other-OS or
production readiness claim follows, and G14 remains active.

## Hosted isolated-network harness — 2026-12-25

An opt-in [manual workflow and namespace fixture](../reference/https-namespace-acceptance.md)
now provide a path to milestone 4's isolated-network CLI evidence. Separate client/
peer namespaces use a private veth route; test execution drops setup privileges.
Hosted run 51883302593 passed on `3e5dafc` on 2026-12-26: four topology tests and
six CLI cases, with distinct namespace identities, a non-local private route and
matching start/end source hashes. The linked report records artifact identity and
limits. The subsequent native checkpoint below closes native namespace execution;
milestone 4 remains open for additional destination/port isolation. Physical cross-machine and production acceptance are not implied.

## Native namespace checkpoint — 2026-12-26

[Hosted run 51963117836](https://github.com/peterbwire/Sovra/actions/runs/51963117836)
passed at `1c6b6db`: seven harness tests, six CLI cases and four native cases after
source removal and environment clearing. The [acceptance record](../reference/https-namespace-acceptance.md)
retains topology, exact source/compiler/executable hashes and artifact identity.
Matching/wrong identity, truncated TLS and missing-authority behavior now have
native private-link evidence. Next add denied neighboring address/port checks;
milestone 4 and G14 remain partial. Installed-payload HTTPS, full-suite/other-host
and production qualification are not established by this harness.


## Neighboring endpoint checkpoint — 2026-12-27

[Run 52105923966](https://github.com/peterbwire/Sovra/actions/runs/52105923966) passed
at `a45d8cf`: twelve harness tests and eighteen CLI/native cases. Calibrated TCP
observers at another address/same port and the same address/another port remained
uncontacted by all eight isolation cases. Positive probes before and after each
fixture confirmed reachability from the client namespace. Exact error assertions
and external alias grants verify no fallback or borrowing of another alias's
permissions. The [evidence record](../reference/https-namespace-acceptance.md)
retains artifact identity, actual tuples, topology and fingerprints.

This supersedes earlier pending milestone-4 notes above: controlled Linux
non-loopback acceptance is complete. Milestone 5 remains partial. Next exercise
HTTPS from the relocated offline compiler/runtime payload, remove the installation
and source before launch, and refresh consolidated frozen-source qualification.
Existing packaging evidence tests signal-server startup/shutdown; it does not
establish that HTTPS exchange. G14, additional-host and production gates remain open.
