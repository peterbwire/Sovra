# Sovra engineering backlog

Assessment/proposal: 2026-11-30. Existing G IDs are preserved. A IDs below identify
bounded backlog slices, not new G tasks or approved language designs. A00 was the initial CLI regression; P1 strengthens supported foundations; P2 expands reviewed
capabilities; P3 is a later research/product horizon. G13's closed experimental
Linux contract is not reopened by later standard-library extensions.

## Priorities, dependencies and acceptance

| ID / priority | G owner | Deliverable and acceptance | Dependencies / primary affected components |
| --- | --- | --- | --- |
| A00 / completed on Linux | G05, G01 | Correct command-specific help. `check_help_describes_current_usage` and all 77 CLI tests pass; run-only signal mode is not advertised as a check option. Do not merely weaken the golden assertion. | `src/cli.rs`, `tests/cli.rs`; run-help/argument docs where needed. No backend/dependency decision. |
| A01 / completed on Linux | G14 | Actual authenticated CLI/native SIGINT/SIGTERM tests with a pending verifier: no handler before authorization, grace preserved, forced child kill/reap, no credential output, no admission after observed stop. | A00; `tests/http_authenticated_server_v4.rs`, `tests/http_command_authentication_v4.rs`, `tests/http_server_v4.rs`, `src/compiler/v2/http_command_verifier_v4.rs`, `network_host_v4.rs` if a reproduced defect requires it; G14 qualifier/reference docs. |
| A02 / P1 | G07, G14, G18 | Fresh exact-revision full supported-profile qualification, retained source hashes/logs, no silent skips; additional hosts reported separately. | A00/A01; qualifier scripts, CI and G14 evidence. Previous revision totals do not transfer. |
| A03 / P1 | G05, G18 | Clean supported installs, distinct-version upgrade/rollback/uninstall, PATH, integrity and source-free/Rust-free application execution. Publish actual platform prerequisites. | Installed artifacts and A02; installer/payload/release scripts and clean-OS fixtures. Build-machine Rust requirement remains explicit. |
| A04 / P1 | G08, G11 | Complete supported application parsing/context/type checking and executable integration; negative service/model/page/policy/handler cases cannot disappear into scanner success. | Reviewed application contracts; `src/compiler/project*`, `src/compiler/v2/`, package/CLI checks and application fixtures. |
| A05 / P1 | G12, G17 | Approved semantic-version/compatibility model, deterministic resolution, immutable lock updates, bounded authentic remote acquisition/cache/offline use and independently owned publish/fetch/consume proof. | A04 where required; package capture/resolver/locks, CLI, registry/provenance design. Local source locks remain working. |
| A06 / P2 | G08, G18, G06 | Evaluate current VM wrapper, LLVM, Cranelift and other justified backends for correctness, MSRV/toolchain, licensing, footprint, debug/release and cross-target costs. Approve design decision before implementation; prototype must pass interpreter/native parity and measured benchmarks. | Founder backend/dependency decision; `src/compiler/ir*`, `src/compiler/v2/*ir*`, `src/native_build.rs`, runtime images, doctor/build/payload tests. |
| A07 / P2 | G13 | Expand consistent strings/collections/math/regex/logging/env/system/serialization/database/crypto APIs with explicit failures and independent Sovra packages. Audited crypto/TLS implementations, not invented protocols. | A04/A05 as needed; stdlib registry, generic runtime builtins, v3 hosts, reference examples/tests. Later extensions, not reopening the closed G13 foundation. |
| A08 / P2 | G08, G14 | Reviewed tasks/channels/synchronization/async model with structured cancellation, isolation, bounded scheduling/fairness and failure propagation; prove it on real workloads before distributed supervision. | Memory/concurrency design decision and stable checking; syntax/types/IR/runtime/host policies plus tests/spec/tooling. No syntax implemented by this audit. |
| A09 / P2 | G14 | Outbound TCP/UDP, HTTP clients, WebSockets, routing/middleware, reviewed TLS/remote deployment, streaming/backpressure and per-identity authorization/quotas, with independent consumers and malformed/failure tests. | A01/A08 where required; network/HTTP hosts, source libraries, policy/credential lifecycle and security/dependency design decisions. |
| A10 / P2 | G08, G13, G14 | Public C ABI/FFI contract: type/layout/ownership/lifetime/error rules, static/dynamic linking, capability limits and platform failure tests. C++ wrappers only where justified. | Memory/ABI approval before unsafe boundary changes; backend/host adapters and target libraries. Internal Rust adapters are not this feature. |
| A11 / P2 | G03, G09, G10 | Checked semantic completion, references/rename, error-tolerant snapshots, guarded refactoring and debugging/DAP with real IDE/OS acceptance. Assess Rust tooling migration without replacing working Node tooling unnecessarily. | Checked evidence/profile contracts; `toolchain/ide/`, `toolchain/editor/`, compiler symbol projection, formatter, IDE tests. |
| A12 / P2 | G01, G05, G09, G12 | Implement lint/inspect/doc and dependency add/remove/update/publish when their underlying services exist. Version schemas, command errors and offline behavior; do not count reserved commands as working. | A05/A11 and compiler schemas; CLI registry/arguments, templates, docs and command tests. |
| A13 / P1–P2 | G04 | Qualify private Windows host; approve/version shared components/layout/state/events/navigation/styles/forms/accessibility/animations and host lifecycle. Prove unrelated consumers, then genuine Linux/macOS adapters. | Runtime/packaging gates; `toolchain/ui/`, shared Sovra packages, renderer contracts and graphical acceptance. No application-specific compiler primitives. |
| A14 / P2 | G15, G08, G04 | Real browser execution with explicit browser capabilities and shared UI; evaluate Wasm architecture and JS profile parity. No hidden Node/process/fs fallback. | Backend/UI decisions; JS backend/new reviewed Wasm backend, browser host/editor and real browser tests. |
| A15 / P3 | G16, G04, G18 | Actual Android/iOS runtime/UI/device APIs, permissions, suspend/resume, signing/package/install and crash/recovery evidence for each claimed target. | Approved target/renderer/SDK boundaries and portable logic; mobile adapters and target-specific CI/devices. |
| A16 / P2 | G02, G08, G09, G06 | Provider-neutral versioned AST/type/symbol/dependency/context/contract interfaces and guarded refactoring/test-generation integration; compiler stays offline/model-free. Compare agent correctness/debugging on a reproducible corpus before benefit claims. | Stable checked snapshots and schema approval; compiler reports, IDE projections, inspection tooling, test/benchmark harnesses. |
| A17 / P1 | G17 | Confirm supported-target/version/security-reporting/release/review policy, registry ownership/revocation and dependency auditing; retain MIT/Apache-2.0 consistency and independent contribution paths. | Founder contacts/authority decisions; governance/security/contribution docs, support matrix and supply-chain workflows. Do not invent reporting addresses. |
| A18 / P3 | G13, G06, G08, G14, G18 | Reviewed numerical/matrix/tensor/inference/parallel/GPU library interfaces with reference outputs, hardware/permission detection and reproducible performance. Assembly only for measured hotspots. | Stable core and approved library/backend/accelerator dependencies; numerical packages, target adapters and benchmark suites. |
| A19 / P3 | G18, G08, G13 | Sovra utilities → compiler libraries → selected compiler components → self-compiling compiler, with a trusted Rust seed and reproducible/differential bootstrap checks. | Mature libraries/tooling; new Sovra packages, bootstrap tooling and compiler parity. Not an early-release prerequisite. |
| A20 / P3 | G17, G08, G09 | Nova product boundary, permission/data/privacy model and provider interfaces; commercial services remain separate from the open-source language and are never required by the compiler. | A16 plus separate founder product approval; integration interfaces and separate product artifacts. |
| A21 / P2–P3 | G04, G13–G18 | Independently maintained reference applications expose reusable packages and genuine limitations. Grow API client/calendar/CRM/inventory/chat/SovraBoard only when a capability gate justifies them. | Applicable language/host gates; dogfood catalog, app packages and independent acceptance. Task Manager feature expansion stays paused. |

## Architectural decisions requiring approval

| Decision | Required alternatives/evidence before implementation |
| --- | --- |
| Backend/optimization | VM wrapper vs direct code generation; LLVM/Cranelift/toolchain costs, target support, debug information, reproducibility and licensing. |
| Memory and closures | Preserve current snapshot semantics while evaluating ownership/borrowing/GC/closure capture; specify aliasing, mutation, lifetime and ABI effects. |
| Concurrency/distribution | Task ownership, scheduling/fairness, cancellation/errors, synchronization and isolation; no implicit unsandboxed background work. |
| FFI and cryptographic/TLS/database dependencies | ABI/authority boundary, audited implementation selection, license/provenance, packaging, MSRV and update/revocation obligations. |
| Package ecosystem | Version compatibility, trust/registry identities, integrity/authenticity, deterministic locks and publication authority. |
| Public UI and mobile | Shared protocol/versioning, renderer choices, accessibility/device lifecycle, real target prerequisites and packaging. |
| AI schemas and Nova | Stable provider-neutral evidence/edit boundaries, evaluation methodology, privacy and commercial/open-source separation. |
| Self-hosting | Trusted seed, component selection, reproducible/diverse bootstrap checks and release authority; preserve the working Rust path. |

## Technical risk register

| Risk | Consequence and control |
| --- | --- |
| Stale/contradictory status documents | Overclaims and repeated work. Use dated matrix/evidence; retain historical scope and link the current assessment. |
| Multiple compiler profiles | A feature accepted in one mode may be rejected or behave differently in another. Keep explicit selection, parity tests and unsupported-mode refusal. |
| Scanner vs complete checking | Invalid application bodies may appear validated. Migrate through structured compiler-owned evidence; never silently count partial scanning as execution. |
| Native wrapper vs optimizing backend | Misleading performance/cross-compilation claims. Document Rust VM packaging and review a backend design decision before replacement. |
| One-shot signals and synchronous trusted cleanup | No general embedding teardown or hard real-time stop guarantee. Preserve explicit process mode, ordinary embedding and independent lifecycle tests. |
| Third-party/platform growth | Unsafe upstream internals, license/update obligations and offline regressions. Pin the six-package closure, validate archive/manifest/file hashes, retain notices and isolated builds. |
| Incomplete target evidence | Build CI is mistaken for deployed runtime support. Qualify exact artifacts/OS/architecture and label skipped/unrun cases. |
| AI/scientific scope expansion | Foundation instability and unmeasured claims. Stage behind core gates and reproducible evaluations. |

## Recommended next task and handoff

A00 passed on Linux with all 77 CLI tests. The installed guide examples also
passed using a locally extracted Linux compiler bundle. See the G checklist for
the Windows qualification scope. G09 passed both installed Linux host modes.

A01 passed its focused CLI/native acceptance. A02 now has a full expanded Linux
G14 pass through `08566d1` (2026-12-24): 24 stages and 903 Rust tests; later source changes require fresh evidence. At a G-task transition, push the completed task and
open its PR before beginning the next G task. Push completed slices without
waiting for CI, but do not report pending jobs as passed. Major architectural
work above remains proposed for founder approval.

## A09 transport decision prepared — 2026-12-13

The [TLS client proposal](design/G14_TLS_CLIENT_PLAN.md) compares current dependency
metadata against Rust 1.74 and relocated/offline native packaging. Recommended
next scope is Rustls/ring with explicit loopback TLS client grants, independently
verified trust and no plaintext fallback. Full dependency-closure/MSRV/advisory/
license/provider review and offline packaging are mandatory before exposure.
The founder approved proceeding with the bounded strategy. Packaging verifier
support is tested and the reviewed closure is pinned and vendored. Linux payload
qualification is recorded in the TLS plan; other-platform qualification remains
open. The bounded `https.get` source operation is now implemented with explicit
loopback endpoint/trust grants and VM controls. The full expanded Linux G14 run
passed at `74acd22`; see [qualification](G14_QUALIFICATION.md). No remote network
permissions have been added. DNS/remote grants, inbound TLS and production
trust/revocation remain separate A09 decisions.

## Next A09 decision: explicit-address HTTPS

The [remote HTTPS proposal](design/G14_REMOTE_HTTPS_PLAN.md) specifies a separate
opt-in IPv4 grant list, unchanged source API and trust verification, bounded
connect-timeout tradeoff, no DNS/retries/proxies, and required actual non-loopback
acceptance. The founder approved this bounded strategy. Policy snapshots and the owned exact-address connection path are implemented;
source/native acceptance has loopback-address evidence. CLI non-loopback acceptance now includes the bounded hosted namespace result below;
native namespace and neighboring address/port isolation acceptance now pass at
`a45d8cf` (run 52105923966). Full expanded Linux qualification passed through
`08566d1`; do not count policy parsing or
loopback peers as remote qualification.

A09 now has [same-host non-loopback CLI evidence](reference/https-local-interface-acceptance.md).
Physical cross-machine acceptance remains open. The local
workspace cannot create the topology; hosted execution supplies the separate
namespace evidence below.

An opt-in [isolated-network HTTPS workflow](reference/https-namespace-acceptance.md)
passed on hosted Linux at `3e5dafc` (run 51883302593): four topology tests and six
CLI cases. The retained report confirms distinct namespaces and a non-local
private-link route. The later `1c6b6db` run 51963117836 additionally passed four native cases,
with source removal and cleared environment. Run 52105923966 at `a45d8cf` subsequently passed twelve harness tests and
eighteen CLI/native cases, closing bounded neighboring address/port isolation.
Next: verify HTTPS execution from a relocated offline toolchain payload after
installation/source removal, then refresh consolidated frozen-source qualification.
A09 and G14 remain partial; this does not establish production readiness.


## Immediate CI gate — 2026-12-27

Before further G14 feature expansion, verify the focused private HTTP-limit boxing
fix against Windows Clippy, triage the 34 CodeQL findings in vendored Rustls/cc,
and obtain macOS runner evidence. The `67d2b81` Windows failure is a large policy
enum variant; the change preserves public variant types and copied connection
limits. Existing focused Linux policy/host/TLS/admission/exchange tests pass.
Keep vendor files and scanner policy unchanged until findings are individually
reviewed; alert severity alone does not establish exploitability. macOS cancellation
was runner capacity, not a passing platform check. Recheck GitHub before each push.


## Windows cancellation fixture follow-up — 2026-12-28

Run 52148501734 at `f1e82cf` passed Windows Clippy, macOS CI and both G14 Linux
jobs. Windows then failed `caller_checkpoint_error_discards_authenticated_partial_response`:
the independent peer rejected the TCP reset following explicit caller cancellation.
The fixture now admits that reset only during cleanup after verified request and
sent-response progress markers. Runtime/TLS implementation and existing Rust
assertions are unchanged. Four deterministic helper tests cover strict EOF/reset/
timeout/error behavior, and all thirteen TLS transport tests pass locally. Verify
this fix on Windows before closing the execution gate. CodeQL findings remain open.
