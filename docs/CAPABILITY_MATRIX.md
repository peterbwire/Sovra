# Sovra capability matrix

Dated 2026-11-30. **Implemented** means a bounded capability exists; **Experimental**
requires its documented opt-in/profile; **Partial** means a product-level area has
only some working slices; **Planned** means no qualified implementation was
established by this assessment. None means universal target support.

| Directive area | Current capability and evidence | Missing / partial scope | G owners |
| --- | --- | --- | --- |
| Independent language | Rust compiler/runtime; native execution independent of AI/Node/Python in tested cases | General ecosystem maturity and clean-target qualification | G05/G18 |
| Frontend/types | Lexer, AST, semantic checks, typed functions/local inference; checked evidence | Full application checking, broader inference/diagnostic recovery | G08/G11 |
| Algebraic data | Experimental generics, nominal records/enums, match, Option/Result/Error; [G13 evidence](G13_QUALIFICATION.md) | Wider/default profile qualification and compatibility decisions | G08/G13 |
| Functions | Named functions, modules, local/dependency calls | Closures/function values and richer functional abstractions | G08/G13 |
| Memory/resources | Snapshot/value semantics, checked representations, quotas, unique host-owned resources | Language borrow/lifetime/GC decision; physical-memory guarantees; no Rust-style ownership claim | G08/G13/G14 |
| Optimization/native | Checked IR embedded with Rust VM in host executable | Direct machine-code backend, optimizer, debug information, general target selection/cross-compilation | G06/G08/G18 |
| JS/browser/Wasm | Legacy JS/Node backend | Experimental-profile JS parity, real browser host, Wasm backend | G08/G15/G18 |
| Core standard library | Text/arrays; experimental Map/Set, bytes/codecs/JSON and structured errors | Broad mathematics, regex, logging, audited crypto APIs, database and portable environment/system APIs | G13 |
| OS services | Explicit bounded filesystem/date/time/process hosts, mostly qualified Linux scope | Complete portable API and per-OS runtime acceptance | G13/G14/G18 |
| Networking/server | Loopback TCP and bounded HTTP/JSON clients/servers, experimental explicitly granted HTTPS GET, access checks, verifier delegation, cooperative slots | Remote TCP/UDP, WebSockets, production routing/middleware, streaming, production TLS/remote deployments | G14 |
| Shutdown | Supervisor stop and explicit one-shot Linux SIGINT/SIGTERM; [scope](reference/http-signal-launch-v4.md) | Actual signal-time authenticated-verifier acceptance, arbitrary handler coexistence and other OS modes | G14 |
| Concurrency/async | Host polling, bounded interleaving and child job ownership | General language tasks/channels/async runtime, synchronization, structured cancellation, supervision/distribution | G08/G14 |
| FFI | Trusted Rust host adapters; internal OS library use | Public reviewed ABI/ownership/error model for C/C++ interoperability | G08/G13/G14 |
| Desktop UI | Sovra view/component logic and private Windows renderer/hosts | Public contracts, unrelated consumers, accessibility/IME/DPI/lifecycle qualification and Linux/macOS adapters | G04 |
| Web/mobile UI | Shared UI direction, browser-hosted prototypes | Qualified browser execution/renderer; Android/iOS build/runtime/device/lifecycle/UI | G04/G15/G16 |
| CLI | new/run/build/check/test/fmt/doctor/lock foundations | lint/add/remove/inspect/publish absent; update/doc/install/repl/init reserved; command/profile consistency | G01/G05/G09/G12 |
| IDE/editor | Node LSP, VS Code, local browser editor; checked hover/definition/formatting/package overlays | Completion is basic keywords/types; semantic completion, references/rename, debugger and wider host coverage | G03/G09/G10 |
| Packages | sovra.toml, source-hashed sovra.lock, local dependency/module compilation | Semantic version resolution, remote authenticity/acquisition/cache/auditing/registry/publication | G12/G17/G18 |
| Machine-readable AI interfaces | JSON diagnostics and checked symbol/type/source facts, IR inspection | Stable AST/semantic/dependency contracts, safe refactoring/test-generation APIs and measured benefit | G02/G06/G08/G09/G17 |
| Scientific/AI computing | Basic numeric operations and general data foundations | Numerical/matrix/tensor libraries, GPU/parallel hardware, inference integration | G06/G08/G13/G14/G18 |
| Nova | Architectural separation intent | Commercial product implementation, permissions/billing/enterprise workflows | G17, later horizon |
| Self-hosting | Rust implementation; some Sovra applications/UI logic | Compiler libraries in Sovra and reproducible self-compiling bootstrap | G08/G13/G18, later horizon |
| Quality/release | Tests, properties/fuzz harnesses, benchmarks, CI, licenses and vendored integrity | Sustained campaigns, independent review, current green baseline and clean supported-system release evidence | G01/G06/G07/G17/G18 |
| Reference applications | Task Manager, Notes, Budget, File Manager, HTTP and other [dogfood fixtures](../dogfood/suite.json) | Independently maintained API client/calendar/CRM/inventory/chat/SovraBoard where useful | G04/G13–G18 |

## Command audit

`build --emit exe` is implemented host-native packaging; it is not evidence of a
new optimizing backend. Experimental data/package/IDE modes require their own
flags and support contracts. Do not add placeholder commands to make the command
list appear complete. `inspect` must be a deliberately versioned interface, not
an alias for an arbitrary unstable IR text dump.

## Platform claims

Rust/CLI CI configuration exists for Linux, Windows and macOS. G13's closed
experimental runtime profile is Linux; newer features need their own evidence.
Linux loopback/signal qualification does not establish Windows/macOS networking.
Private Windows UI acceptance is not a public toolkit or a clean-system release.
Android/iOS and qualified browser/Wasm execution remain planned.
