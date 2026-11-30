# Sovra architecture assessment

Current assessment: 2026-11-30. This updates the existing lowercase architecture
path; no case-only duplicate is introduced. See the [master roadmap](MASTER_ROADMAP.md),
[capability matrix](CAPABILITY_MATRIX.md) and [backlog](ENGINEERING_BACKLOG.md).

## Implemented organization

```text
.svr source / captured package graph
  -> lexer -> parser / AST -> semantic and type checks
  -> compiler-owned checked evidence / bounded specialization
  -> IR -> Rust interpreter / checked VM
        -> legacy JavaScript backend + Node host
        -> checked native image + Rust VM + Cargo/linker -> host executable
```

`src/main.rs` and `src/cli.rs` adapt commands to the Rust library. Legacy stages
live under `src/compiler/`; experimental nominal/generic/data/package stages live
under `src/compiler/v2/`. Their modes and representations must not be conflated.
`src/compiler/project*` application inspection is separate from complete
executable source/package checking. Unsupported syntax must fail explicitly.

Compiler-owned identities, source snapshots and finite work/materialization
admission bind checking, lowering, execution and IDE facts. There is inspectable
IR, but no established general optimizing machine-code pipeline or public Wasm
backend. Evaluate direct code generation through an approved ADR while retaining
the working interpreter/IR-native path and backward compatibility.

## Runtime and authority boundaries

The implemented value model uses owned/snapshot values and explicit bounded
operations; it is not a language-wide Rust borrow checker or a physical-memory
safety guarantee. Experimental generics, enums/matches, Map/Set, sealed
Option/Result/Error and Bytes/JSON have executable Linux foundations.
Version-three hosts grant bounded filesystem/time/process services explicitly.
Version-four hosts own loopback/HTTP resources, admission, authentication context
and cleanup within execution scopes. Handles do not duplicate socket ownership.

The [signal mode](reference/http-signal-launch-v4.md) is explicit and one-shot on
Linux. Its callback changes only a scope-owned atomic flag; source performs
cooperative drain. Ordinary embedding installs no handler. Synchronous trusted
callbacks/cleanup and global VM limits prevent hard preemption guarantees.

## Native independence and build requirements

`src/native_build.rs` validates a relocated checksummed payload and embeds checked
images through `toolchain/runtime-source/runner.rs`. The build machine needs
Rust/Cargo and a host linker. Tested application artifacts execute without Node,
Python, Rust, Cargo, project sources or the Sovra compiler on runtime PATH.
This is host-native packaging of a VM, not direct Sovra machine-code lowering,
a general cross-compiler or proof of clean-system support on every OS.

Six pinned Cargo dependencies support the Linux signal boundary. Pristine sources,
archive/checksum-manifest/file hashes and MIT notices are retained in `vendor`,
[the inventory](../third-party.json) and the payload. Native stage configuration
and completed source archives preserve empty-cache offline builds. The approved
safe API uses upstream unsafe platform internals; Sovra's own unsafe prohibition
stays enabled. New dependencies/backends still need separate approval.

## Dependency assessment

| Dependency / technology | Current role and remaining obligation |
| --- | --- |
| errno 0.3.15 | Preserves platform error state in the registry dependency chain. |
| libc 0.2.191 | Upstream platform FFI; unsafe internals are outside Sovra's own unsafe prohibition. |
| signal-hook 0.4.6 | Safe notification registration for explicit Linux one-shot launch. |
| signal-hook-registry 1.4.8 | Process-global handler registry; teardown does not restore default handlers. |
| windows-link 0.2.1 | Conditional linking support retained in the vendored closure. |
| windows-sys 0.61.2 | Conditional platform bindings retained for offline dependency resolution. |
| Node.js | Current JavaScript host and editor/LSP/VS Code tooling; not required by tested native app runtime. Rust tooling is the direction, not an already completed migration. |
| Python | Tests, packaging/qualification and optional experimentation; not a required native application runtime. |
| Rust/Cargo/linker | Compiler implementation and current native build prerequisites; generated native apps do not invoke them. |
| Windows PowerShell/.NET/WPF | Current private desktop/installation platform dependencies; public UI and clean-target qualification remain open. |

All six Rust packages retain upstream source/licenses; inventory, archive and
checksum-manifest/file hashes are checked. This is provenance/integrity evidence,
not an independent audit of every upstream unsafe operation. No LLVM, Cranelift,
TLS, database, numerical or model-provider dependency is selected by this audit.
Future additions require review of licensing, MSRV, update/revocation, target
support and offline packaging. See [inventory](../third-party.json).

## Tooling, packages and UI

Local manifests/source locks and registered modules feed executable package
compilation. Remote version selection, registry authenticity/publication and
package lifecycle CLI remain separate G12/G17 work.

Node-based LSP/VS Code and browser editor reuse compiler facts and diagnostics;
keyword/type suggestions are not full semantic completion. Native application
independence does not mean every developer tool is already Rust/Sovra-only.
Versioned provider-neutral AST/semantic/context/edit APIs remain a proposed
extension above checked snapshots, not an AI dependency inside compilation.

Shared Sovra application/view logic stays separate from renderer/event transport.
Private Windows UI hosts and Node browser prototypes exist; public cross-platform
UI, native Linux/macOS adapters, real browser execution/Wasm and mobile lifecycle
are open. Business applications must consume reusable capabilities, not inject
special compiler primitives. Rust remains the bootstrap; self-hosting is staged
future work, and Nova stays outside the open-source compiler/runtime dependency
boundary.

## Boundaries that require an architectural decision

Memory/closure semantics, concurrency/async, public FFI/ABI, optimizer/native
backend, registry trust/versioning, public UI protocol, mobile hosts and stable
AI inspection/refactoring schemas require explicit contracts, alternatives,
maintainability/cost evidence and approval. The [backlog](ENGINEERING_BACKLOG.md)
records acceptance and affected components. No such implementation is authorized
by this audit alone.

## Historical compact architecture note

The following original note is retained as historical context. Its planned-package
statements predate working local package compilation; the current assessment
above and capability matrix take precedence for present implementation status.

# Architecture

`svr` is organized as a pipeline, with each stage isolated behind a module:

```text
source -> lexer -> parser -> ast -> semantic -> ir -> backend
                                      \-> diagnostics
                         ir -> interpreter
```

The current M11 pipeline has working lexer, parser, AST, semantic analysis,
standard-library registry, IR lowering, text IR rendering, portable JavaScript
backend rendering, and interpreter execution stages. Stages receive explicit
inputs and return structured results. Error reporting belongs in `diagnostics`,
rather than ad-hoc output in individual stages. The CLI remains a thin adapter
over the compiler API.

The compiler, runtime, and core tooling are implemented in Rust. Future Sovra
releases may move stable standard-library modules, packages, templates, and
ecosystem tools into Sovra itself, but those pieces should sit on top of the
Rust implementation boundary until the language has a deliberate self-hosting
story.

## Planned third-party library architecture

Sovra must support libraries published by independent developers. Package
selection, module loading and lexical symbol resolution are separate layers;
resolved module identities include the owning package identity. Imports remain
contained within each resolved package root, while declared dependencies allow
access to other authorized package roots. Applications consume public exports,
not all discovered source declarations.

The current project-local import checker is an initial implementation, not a
permanent single-project restriction. Package manifests, lockfiles, local/Git/
registry dependencies and publishing remain planned. See
[packages and libraries](design/PACKAGES_AND_LIBRARIES.md) for requirements,
implementation order, unresolved decisions and acceptance criteria.

