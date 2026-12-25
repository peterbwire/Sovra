# Sovra implementation status

Assessment: 2026-11-30, component-level repository audit against the master
directive. Source baseline: local `a60337c`, tree
`bb4d69a1ef21300e3e989366214c8bc2f1efe0a1`, matching published `faeb054`.
This is not a line-by-line security audit or an exhaustive platform qualification.

## Scope and evidence

Reviewed the Rust CLI/compiler/stage exports, legacy and experimental v2 package
paths, IR/runtime/native builder, standard-library and host registries, HTTP and
signal implementations, Node LSP/editor/VS Code source, shared UI/Windows host,
installer/release workflows, dependency inventory, examples, dogfood catalog,
design decisions, specifications, roadmap and G-task completion contracts. The repository
contains 277 test files and 42 design decision documents at this checkpoint; counts are not
feature-completion or quality guarantees. Vendored source is assessed through
its pinned inventory/integrity boundary, not claimed as independently audited.

Fresh audit baseline (logs under `target/checked-evidence/master-directive-audit/`):

| Check | Actual result |
| --- | --- |
| `cargo test --locked --offline --lib` | 606 passed, zero failed/ignored. |
| `cargo test --locked --offline --test cli` | 76 passed, one failed, zero ignored. |
| Failing CLI test | `check_help_describes_current_usage`: check help contains the run-only signal flag. |

The baseline is not fully green. Preserve the failure as A00; no compiler/runtime
fix is included in this documentation audit. Full all-target Rust/Node/Electron,
new native builds, fuzzing, benchmarks and clean-machine OS qualification were
not rerun for this audit. Historical passing counts belong to their recorded
revisions, especially [G13 qualification](G13_QUALIFICATION.md) and
[G14 qualification](G14_QUALIFICATION.md).

## Latest G14 qualification — 2026-12-24

The expanded Linux profile passed at `08566d1`: 24 stages and 903 Rust tests across
23 targets, without failures, ignored or filtered tests. Exact source hashes
remained unchanged. The existing `--rust-timeout 14400` allowance permitted the
full run to complete; the earlier two-hour timeout remains recorded as failed.
See [commands, hashes and coverage](G14_QUALIFICATION.md). This includes the HTTPS
library, explicit-address host/source/native cases and composed middleware.
Cross-machine/routed-network, broader G14 features and other-platform gates remain
open; this does not declare G14 or production readiness complete.

## Historical G14 qualification — 2026-12-19

The expanded Linux loopback HTTP/HTTPS profile passed at `74acd22`: all 24 stages,
890 Rust tests across 23 targets, with no failures, ignored or filtered tests.
Explicit TLS endpoint/trust grants, VM cancellation/materialization controls and
source-free native HTTPS acceptance are included. See [retained evidence and
commands](G14_QUALIFICATION.md). This closes the bounded Linux qualification gate,
not G14 as a whole. Remote/DNS grants, inbound TLS, production trust/identity
lifecycle and additional-platform runtime acceptance remain open.

## Completed bounded foundations

- Rust lexer/parser/AST/semantic/IR pipeline, interpreter and inspectable IR;
  checked arithmetic, explicit parameter annotations and local inference.
- Legacy JavaScript generation with a Node host; local packages and source locks.
- Compiler-owned bounded checked symbol/type/source evidence and diagnostic JSON.
- Project creation, checking/execution/build/test/formatting/doctor foundations.
- Experimental G13 Linux contract: generic/nominal data, enums/matching,
  collections, Option/Result/Error propagation, Byte/Bytes/codecs, strict JSON,
  explicit filesystem/date/clock/timer/process hosts, package execution/native
  images and checked package IDE integration. Its closed foundation stays closed.
- Host-native standalone executables embedding checked IR and a Rust runtime;
  runtime execution does not require Node, Cargo or the Sovra compiler in tested
  cases. Build machines still require Rust/Cargo and a linker.

These are scoped implementations, not completion of every profile or target.

## Experimental and partial capabilities

- G14: denied-by-default loopback TCP, bounded HTTP/JSON, exact access grants,
  delegated authentication, cooperative 1..8-slot scheduling, timed drain and
  explicit Linux one-shot SIGINT/SIGTERM launch. Production TLS, remote binding,
  general concurrency and credential lifecycle remain open.
- Tooling: Node LSP/VS Code/editor reuse compiler checks, hover/definitions,
  package overlays and formatting. Completion currently suggests keywords/types;
  semantic completion, rename/references and debugging remain incomplete.
- UI: Sovra-owned component/view logic and private Windows rendering/transport
  prototypes exist. A stable public cross-platform UI framework does not.
- Application DSL/project checks remain separate from complete executable
  package compilation. Fielddesk/model/page/service scanner acceptance is not
  proof of complete typing or execution.
- Installers/payload integrity/rollback and downloaded Windows artifact checks
  have evidence; clean-system support and full multi-version lifecycle remain
  release gates. Windows compilation does not qualify Linux-only network hosts.

## Missing or not established as usable public capabilities

Direct optimized machine-code lowering; a qualified Wasm/browser backend;
general cross-compilation/mobile runtime; closures/function values and a reviewed
general async/task/actor model; user-facing C/C++ FFI; comprehensive regex/logging/
crypto/database/environment/system/numerical libraries; HTTP clients, general
remote TCP/UDP, WebSockets, production/remote HTTPS/TLS and distributed services; remote package
resolution/registry/publication; complete developer command surface; debugger;
stable provider-neutral AST/semantic/refactoring APIs; measured AI-agent benefit;
GPU/tensors/inference framework; commercial Nova; self-hosting/bootstrap.

The [capability matrix](CAPABILITY_MATRIX.md) distinguishes bounded foundations
from missing product-level APIs. Internal SHA-256 helpers are not a cryptographic
standard library; Rust host adapters are not a language FFI; JavaScript output
under Node is not browser qualification.

## Current risks and next action

The confirmed CLI help failure is the immediate regression. Larger risks are
profile/documentation drift, incomplete application checking, build/runtime
prerequisite confusion, incomplete platform evidence, one-shot signal semantics,
and growth of the trusted dependency boundary. Correct the baseline first, then
continue the bounded G14 authenticated signal-cleanup acceptance slice.
See [backlog and affected files](ENGINEERING_BACKLOG.md).


G14 HTTPS source checkpoint: the experimental Linux generic/data profile now
accepts exact `https.get` requests through explicit endpoint aliases and captured
trust. VM checkpoints propagate through TLS and response materialization remains
subject to existing VM limits. See [scope and acceptance](reference/https-client-v4.md).
This does not complete G14, production TLS or other-platform qualification.

## Linux offline packaging recheck — 2026-12-23

At `797329a`, source-vendor archive checks and relocated offline native-server
acceptance passed, including empty-cache build and execution after installation/
project removal with PATH cleared. See [exact-revision evidence](G14_QUALIFICATION.md).
This is focused packaging evidence; the last full G14 checkpoint remains separate.
Cross-machine HTTPS, full expanded qualification and other-platform runtime gates
remain open.
