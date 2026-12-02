# Roadmap

The founder's 2026-11-30 directive is reconciled in the [master roadmap](MASTER_ROADMAP.md)
and [engineering backlog](ENGINEERING_BACKLOG.md), preserving G01–G18 and existing
milestone/qualification scopes. See [current status](IMPLEMENTATION_STATUS.md)
before interpreting historical checkpoints below.

The [current maturity audit](LANGUAGE_MATURITY_AUDIT.md) maps actual capabilities,
remaining work, dependencies and contributor-sized tasks onto this roadmap.
The [18-task completion checklist](18_TASK_COMPLETION_CHECKLIST.md) assigns the
six product goals to explicit implementation and qualification criteria.
Historical foundation milestone labels below do not imply a complete language,
standard library or qualified platform runtime.

The enduring goal is a general-purpose language powering mobile, desktop, web,
servers and other environments; see [platform vision](PLATFORM_VISION.md).
Android/iOS runtime, UI and packaging remain planned. Current compiler, editor,
Windows host and Task Manager work are foundation and validation slices toward
that goal. Existing M0–M15 numbers and release gates remain unchanged; completing
a focused release does not complete platform coverage.

Conditional persistence checkpoint (2026-10-23): approved G13 implementation contract is implemented
in both engines and current Task Manager save paths. Cooperative conditional
replacement rejects stale snapshots/busy markers. Retained crash markers need
deliberate recovery; automatic unlocking, transactions and protection from old
or unconditional writers remain outside this slice. Hosted/clean-VM qualification
remains a release gate; this does not renumber the established milestones.

Tooling checkpoint (2026-10-21): accepted G10 implementation contract implements standalone `svr fmt`
with stdout/check modes and guarded Windows writes. Package imports/application
syntax and non-Windows writes remain deferred. See [formatting](reference/formatter.md).

The [Windows developer toolchain plan](architecture/WINDOWS_TOOLCHAIN.md)
tracks installable `svr.exe`, project creation and developer command gates
separately from standalone application output.

Accepted G05 implementation contract adds `svr doctor` for installation health and target prerequisites.
It complements installed and native acceptance tests; it does not replace actual
linking, application behavior or clean-machine qualification. See
[doctor reports](reference/doctor-json.md).

The [Node-free application execution plan](architecture/NODE_FREE_APPLICATIONS.md)
adds N1–N5 work packages for standalone executables, native UI and WebAssembly.
G18 implementation contract approves the N1 checked-IR direction; its internal proof is partial.
These work packages do not renumber M0–M15 or change the version-one gates.

Production readiness is the release target; the developer-preview publication
plan is superseded. Follow [the production audit and gates](PRODUCTION_READINESS.md)
without renumbering these milestones. Completed foundation slices do not imply
that the full language or application platform is production-ready.

On 2026-10-09 the user revised version-one scope: Sovra must be able to build a
production-quality Task Manager CLI. Later versions will add platform capacity
and validate it with their own applications. This supersedes the 2026-10-03
requirement to deliver the full application platform and third-party registry
publishing before 1.0. [Version-one delivery gates](V1_DELIVERY_GATES.md)
track the required evidence; setting Cargo's version to 1.0.0 does not satisfy them.

The [library ecosystem assessment](LIBRARY_ECOSYSTEM_ASSESSMENT.md) records the
actual executable module/stdlib boundary and package prerequisites. Local package
graph resolution and entry-module consumption are implemented under accepted
G12 implementation contract, including source validation, private helpers and both execution engines.
Locks, general multi-file loading and publication remain planned. This package
track retains the roadmap's established milestone numbers and does not complete M12.

## M0 — Repository Foundation (complete)

Cargo package, canonical `svr` binary, repository documentation, and CI.

## M1 — Token & Lexer System (complete)

Source locations, token kinds, comments, literals, identifiers, and lexical
diagnostics.

## M2 — Parser (complete)

Recursive-descent parsing for the Sovra grammar with structured diagnostics.

## M3 — AST (complete)

Validated function, statement, and expression abstract syntax trees.

## M4 — Semantic Analysis (complete)

Name resolution, type checking, declaration validation, and stable diagnostics.

## M5 — Minimal Interpreter (complete)

IR execution with values, operators, function calls, output capture, and runtime
errors.

## M6 — `svr run` (complete)

Expose the complete source-to-execution pipeline through the `svr run
<source.svr>` command with user-facing diagnostics and end-to-end coverage.

## M7 — Core Type System (complete)

Typed locals, parameter declarations, numeric widening, and type-directed diagnostics.

## M8 — Modules (complete)

Source modules, exports, and module-aware name resolution for namespaced calls.

## M9 — Standard Library (complete)

Define stable standard-library boundaries for I/O, conversions, and utility
functions under a `std` namespace.

## M10 — IR (complete)

Make the intermediate representation explicit, extensible, and independently
inspectable.

## M11 — Compiler Backend (complete)

Add a native or portable compiled backend over the stable IR.

## Product experience track

### Third-party package track (planned)

Independent developers must be able to publish reusable Sovra libraries.
Project-local imports are a first stage, not a permanent ecosystem restriction.
Preserve package-qualified module identities and public/private exports while
finishing cross-file resolution. Local dependencies already execute; complete
general multi-file package loading and reproducible lockfiles, then
Git/registry resolution and caching, followed by publishing and ownership flows.
Integrate package-aware testing and inspection with M13 and M15 without
renumbering existing milestones. Exact manifest/import syntax and registry
policies remain open design decisions. See the
[package/library requirements](design/PACKAGES_AND_LIBRARIES.md).

The next roadmap turns the foundation into the application language shown in
[`examples/fielddesk`](../examples/fielddesk):

G12 is now the active contributor track alongside partial G11. The
[multi-file module and local lock design](design/G12_MODULES_AND_LOCKS.md) is
approved. Bounded opt-in module source inventory is partially implemented;
source-owned capture/parsing and registered-header validation are implemented as
an additive Linux-guarded API. An additive primitive callable compiler now checks
source-owned bodies and links an independent consumer in interpreter/Node JS.
A separate nominal record slice, including visible record-valued fields, now
executes across registered source/package boundaries. Remaining type contexts, executable CLI routing,
source locks/locked CLI and complete tooling remain planned.
Starting it does not close G11 or renumber M12.

## M12 — Project Checker (started)

Ordinary exported functions now carry public record parameter/result interfaces,
including imported aliases, while rejecting private record exposure. Return values
retain field metadata without exposing transitive source type names.

Shared application module type resolution now supports direct imported records
in alias targets and field declarations, with nested exported metadata and nominal
identity preserved. Unresolved cross-file type-dependent cycles remain E3017;
full application runtime remains unfinished.

Implemented: file-local record declaration validation and nominal contracts in
service/function/local annotations. Partial: application records still lack
exported type imports. File-local construction now validates field completeness,
uniqueness and value compatibility (E4139). File-local field reads propagate
validated types; exported field metadata now travels through imported service
results. Private records remain opaque. Qualified imported record names now work
in locals, ordinary signatures, service contracts and constructors. Imported types
in record declarations/alias targets now resolve; ordinary exported record
interfaces preserve public type identity and privacy. Same-shaped records from
different declarations/files remain incompatible.

Application integer literal range validation now matches the executable E3012
rule, including unused and statically skipped expressions.

Make `svr check <project>` validate project manifests, modules, app routes,
models, auth policies, standard-library calls, service contracts, and page
bindings before execution.

Current implementation validates the project manifest, required project
metadata, runtime target, configured entry path, source-file discovery, external
service binding consistency between the manifest, source declarations, and app
entry, app route and page path/target bindings, auth target wiring, app data
model references, scheduled task targets, and auth policy model references.
Full service contracts and richer page/model checks remain next.

The partial multiline service scanner now includes duplicate-operation E4025
checks and excludes service signatures from route/task callable targets.
Code and regression cases have been executed successfully on Windows.
Structured headers, parameter records and return annotations now feed retained
Rust service-operation metadata. This does not implement service execution or
full application parsing. Experimental opt-in
`check --service-calls` now resolves primitive service signatures and checks
operation existence and argument counts in
supported function/task and service-operation bodies, with explicit per-file
coverage. G11 implementation contract defines explicit service calls and lexical shadowing. Unsupported
syntax produces E4096;
complete coverage does not mean full application type checking.
Literal argument checking is implemented with Int-to-Float widening and E4119
for mismatches. Primitive parameters and inferred locals now contribute argument
types with lexical shadowing. Primitive annotated locals validate known initializers
with E4120 before propagating declared types. Primitive binary arithmetic and
comparisons propagate result types and reject known invalid operands with E4121.
Resolved service calls propagate return types after receiver/argument validation.
Known explicit implementation returns validate against service contracts with
E4122. E4123 rejects missing returns in fully inspected non-Unit straight-line
service bodies. Structured if/else and while inspection now extends return-path
checks; loops alone never guarantee return. E4124 rejects known non-Bool conditions.
Unknown service return/condition types now fail with E4126/E4125 respectively;
their type resolution remains unfinished.
Same-file ordinary function calls now support primitive signatures, forward and
recursive references, argument checks and return-contract validation. Direct
exported application functions now resolve with qualified calls under G11 implementation contract;
general unknown-name resolution remains unfinished.
Application checking now resolves existing stdlib call contracts and results,
including bare print, with E4132 guarding builtin callable collisions.
Unresolved ordinary calls produce E4133. Opt-in JSON `ordinary_calls` now exposes
resolved/unresolved callees and primitive type evidence, advancing partial M15
inspection without claiming full application validation.
Unused ordinary functions now reject unresolved parameter annotations with E4134.
Tasks likewise reject unresolved parameters (E4134) and explicit return annotations
(E4131), without claiming task return-path validation or execution.
G11 implementation contract Option A is accepted: qualified direct imports expose only exported
functions, retain source ownership and do not expose private/transitive helpers.
Application Boolean guards now support &&/|| with executable precedence and
static checking of both operands. General unary expressions remain unsupported.
Unresolved local annotations and initializers now produce E4135/E4136 even when
unused. JSON local_bindings exposes primitive evidence and source ranges.
Discarded non-call expressions now require resolved types (E4137), closing an
unchecked expression-statement path without changing existing call diagnostics.
File-local scalar aliases now reuse the executable resolver for forward chains,
service/function/local annotations and declaring-file imported interfaces.
Application records and broader implementation body typing remain unfinished.
Unsupported signature types produce E4117 rather than typed
placeholder records. See `examples/service-contracts` for the checked subset.

Before expanding this surface, the handoff assessment recommends hardening the
existing executable subset. Module bodies, numeric widening/bounds, Int
overflow, token ranges and straight-line return completeness are now covered.
G08 implementation contract is approved and implemented: every function parameter requires an
explicit annotation, while local inference and default Unit returns remain.
Named-type resolution, full runtime/backend equivalence and rich diagnostics
remain incomplete. Project checking still does not validate function bodies
or parameter annotations through the executable compiler.

## M13 — Sovra Tests

Implemented first slice (accepted G05 implementation contract): source/local-package root Unit
`test_` functions through the Rust interpreter, captured output, human/JSON
reports and installed-template verification. Additional backend targets and
application contract tests remain planned.

Make `svr test <project>` run Sovra-native unit, integration, service-contract,
policy, and page tests.

## M14 — Application Runtime

Implemented foundation (G13 implementation contract Stage 1): executable program arguments,
UTF-8 line input with explicit EOF, and immediately flushed output in the Rust
interpreter and generated Node.js. The repository task manager dogfoods an
interactive command loop with optional versioned file-backed state. Resource
lifecycle, HTTP hosting and scalable task storage remain open; see
`docs/DOGFOOD_STATUS.md`.

Make `svr run <project>` start an integrated application with APIs, pages,
auth, background tasks, concurrency, and external services.

## M15 — Agent Inspection

Implemented slice: opt-in local/call type descriptors now retain nominal record
identity alongside scalar types and unresolved evidence, without replacing the
existing scalar JSON fields.

Expose structured project metadata, diagnostics, tests, routes, models, and
dependency boundaries so AI agents can inspect and modify Sovra projects
without reverse-engineering the codebase.
