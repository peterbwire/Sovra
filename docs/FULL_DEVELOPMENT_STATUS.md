# Full development status

Current status index (2026-11-11): use the
[repository maturity audit](LANGUAGE_MATURITY_AUDIT.md) for the present capability
map and prioritized remaining steps. This document retains dated implementation
history; older “pending/planned” statements are not all current limitations.

Local IDE follow-up (2026-11-11): checked `--symbols` reports additionally expose
parameter/local identities and variable references. LSP/VS Code 0.3.0 supports
their hover and same-file definitions through nested scopes and shadowing.
Hover preserves explicit annotations; unannotated locals state that inferred
types are unavailable. Type/field navigation, semantic completion and package
root loading remain planned. Existing function outlines stay function-only.

Function IDE follow-up (2026-11-11): checked standalone source now provides
opt-in bounded function declarations/call references through `check --symbols`
JSON. LSP/VS Code use it for function hover, same-file navigation and outlines,
with registry signatures for builtin calls. No evidence is returned for invalid
source or stale versions. Local-variable/type/field navigation and semantic
completion remain planned. This adds no source syntax or package-root checking.

IDE checkpoint (2026-11-11): an experimental stdio LSP adapter and VS Code
extension under `toolchain/ide/` reuse Rust compiler JSON checks for unsaved
standalone buffers. Implemented diagnostics, UTF-16 ranges, basic keyword/type
suggestions, syntax highlighting and explicit check/build/run tasks. Standard
LSP connection guidance covers Neovim/Eglot; those hosts and dedicated JetBrains/
Visual Studio integrations remain unverified/unimplemented. Semantic completion,
hover, definition/references, package-root loading and browser-editor LSP wiring
remain planned. See the IDE README for limits and verification.

Record aliases (2026-10-24): constructors now retain the canonical declaration's
runtime identity instead of the alias spelling. Direct, chained and module-local
aliases compare equal to the same underlying record, including inside arrays.
Float-field widening remains intact; distinct declarations remain nominally distinct.

Nested-array inference (2026-10-24): compatible later rows now refine unknown
slots from leading empty arrays. The executable checker rejects subsequent
incompatible rows with E3007 and lowering retains Float widening through nested
arrays and replacement rows. Regression tests preserve nominal identity and
source-array value isolation; no new compatibility or annotation rule was added.

Standard-input parity (2026-10-24): generated JavaScript now preserves leading
U+FEFF characters on every input line, matching Rust. Regressions cover BOM-only
EOF/terminated lines, repeated lines, CRLF, buffered input and exact UTF-8 byte
limits. Task Manager persists and looks up these titles without changing bytes.
This fixes decoding under the existing contract; no syntax or API was added.

Conditional text replacement (2026-10-23): approved G13 implementation contract adds
`std::write_text_if` to the stdlib, interpreter process/test hosts and JavaScript
backend. Current Task Manager task/filter/page saves compare original snapshots.
Conflict, busy-marker, mixed-engine and native tests pass locally; retained crash
markers require manual recovery after all writers stop. Unconditional writes,
older binaries and multi-file transactions remain outside coordination.

Project creation hardening (2026-10-21): `svr new` rollback tracks successful
exclusive file creation and preserves interleaved main/manifest collisions and
unrelated entries. Empty failed reservations are removed nonrecursively. This is
failure cleanup, not a directory lock or transaction. The approved command is unchanged.

Source formatter (2026-10-21): approved G10 implementation contract is implemented for standalone
files with comment/token/AST preservation and idempotence gates. Stdout/check modes
do not modify source; guarded Windows writes are enabled. Non-Windows writes,
imports/application syntax, directory traversal and repository-wide enforcement
remain deferred. Real-application parity and installed checks are automated.
Successful publication now disarms staging cleanup, preventing removal of a
reused staging path. Failure cleanup and Windows attribute-change detection have
regressions; the formatter runner includes 261 comment-placement cases.

Toolchain doctor (2026-10-20): approved G05 implementation contract is implemented with required and
optional checks, bounded tool probes, installed integrity validation and human/JSON
reports. It reuses runtime validation; interpreter mode does not require Node or
Rust. Native linking remains explicitly unproven. Validation evidence is recorded
in the development log; clean-host and hosted qualification remain separate.

Indexed-expression recovery (2026-10-20): failed assignment-target probes no
longer fall through to a second expression parse. Malformed index expressions
and missing delimiters retain original errors; later statements are still checked.
Valid reads/assignments and all language contracts remain unchanged.

Nested parser recovery (2026-10-20): failed statements now recover inside their
own block, preserving `else` branches and subsequent statements. Recovery stops
at semicolons or unambiguous statement keywords, with a progress guard. Invalid
source is still rejected by check/run/build; no grammar or runtime contract changed.

Compiler recovery checkpoint (2026-10-20): declaration-level parser recovery now
skips contiguous invalid tokens instead of reporting E2000 once per token. It
retains module closing braces and later declaration boundaries so independent
errors remain visible. Accepted syntax, diagnostic codes and compiler stage APIs
are unchanged; any parser error still rejects the source.

Desktop search/filter (2026-10-20): Sovra-owned title substring search combines
with All/Open/Completed filters in the grouped Task Manager view. A validated
private sidecar persists preferences without changing task format or task bytes.
No compiler, renderer protocol or public language contracts changed.

Task Manager editing (2026-10-20): private grouped desktop views expose Save
fields. Sovra validates and persists renames while preserving ID/completion state.
Escape cancels a focused draft locally. Existing flat browser and CLI interfaces
remain unchanged; no compiler semantics or UI protocol extension was introduced.

Desktop keyboard/accessibility (2026-10-20): unmodified Enter submits focused
inputs with repeat/busy guards; Tab order follows the view. Repeated actions have
contextual accessible names and status changes expose busy/results/errors, with
polite live updates on supporting WPF hosts. Visible keyboard and automation
activation tests through real Sovra pass. Headless checks are added to Windows CI;
hosted execution and manual screen-reader qualification are not yet established.

Grouped desktop layout (2026-10-20): private opt-in v2 views add generic card,
vertical and wrapping-row groups. Task Manager supplies its own grouping from
Sovra; existing flat view output is preserved. The same renderer serves an
unrelated component and retains input state across group movement/orientation
changes. Native/interpreter UI tests, two-engine view parity, browser regressions,
nine dogfood slices, 18 native CLI cases and visible-window interaction pass.
Public component/layout contracts remain proposed; see G04 implementation contract.

Desktop responsiveness (2026-10-20): the private Windows host runs event work
off the dispatcher thread, with visible busy state and one event per window.
Forms disable while the window/scrolling remain active. Close waits for the
current event and does not hide failures or automatically retry mutations.
Native/interpreter event, dispatcher heartbeat, timeout, graceful-close and
visible-window interaction tests pass. The public UI API and source-level async
semantics remain unchanged/unimplemented.

Desktop UI follow-up (2026-10-20): user reports the desktop app works. The next
implemented slice preserves input drafts, text selection, focus and scroll during
view updates, with keyed native-control reuse. Successful inputs clear their own
field; rejected inputs retain text. Removed/changed controls cannot inherit old
drafts. Regression and visible-window tests pass. Layout, responsiveness and
public UI contracts remain subsequent work.

## Active Sovra UI checkpoint (2026-10-15)

The user prioritizes a reusable UI framework powering Task Manager in a desktop
window. A private WPF/Windows PowerShell adapter is implemented under G04 implementation contract:
strict bounded views, native controls, accessible input names, serial event
dispatch and real Sovra persistence. Native-control tests pass with interpreter
and compiled Task Manager plus an unrelated Sovra component. Visible window
Add/Complete/Delete and screenshot capture pass. Existing compiler semantics,
CLI and browser GUI remain unchanged. Public UI contracts, richer layout,
focus/lifecycle, cross-platform adapters and clean-machine qualification remain
pending. See [UI architecture](architecture/SOVRA_UI.md).

## Current toolchain checkpoint (2026-10-14)

The Rust compiler, interpreter, Node JavaScript backend and local package
linker execute the supported language subset. `svr new` creates console
projects under accepted G05 implementation contract. The Windows toolchain ZIP includes the
compiler, templates, documentation, examples, installer and a package-contained
self-test; clean Windows installation qualification remains outstanding.

Nine dogfood application slices pass source checks, both builds and behavioral
tests in the interpreter and JavaScript. The Task Manager has variable-length
persistent text records, scripted/interactive operation and a working local
browser GUI. Notes, Budget and HTTP Server provide further reusable capability
tests; the HTTP and browser hosts currently require Node.

Accepted G18 implementation contract has an internal standalone executable proof: checked IR is
embedded with the Rust interpreter. Its builder validates the entry point and
image before linking. Eighteen Task Manager cases match interpreter output,
exit status and persisted bytes locally. Accepted G18 implementation contract now implements
`svr build --emit exe --output PATH` with installed payload validation and
atomic no-overwrite publication. Clean Windows deployment qualification,
native UI and WebAssembly remain planned.
The local-package example also builds into a standalone executable and matches
interpreter output after its sources and generated Cargo project are deleted.
This exercises exported nominal records, private helpers and Float widening.
An additional 22-case general native runtime fixture matches interpreter
errors, process status and bounded UTF-8 file behavior locally, including
preservation of existing files on failed writes. It exercises every one of the
14 registered builtins, value isolation and bounded stdin; the
[native capability matrix](NATIVE_CAPABILITY_MATRIX.md) tracks remaining gaps.

The full Rust baseline is 377 unit tests, 49 CLI tests and one native-builder
example test passing locally. This evidence does not approve publication.
See [version-one gates](V1_DELIVERY_GATES.md),
[Windows toolchain](architecture/WINDOWS_TOOLCHAIN.md), and
[Node-free execution](architecture/NODE_FREE_APPLICATIONS.md) for active work.

## Earlier implementation checkpoints

The notes below record preceding feature slices. Their earlier open-work
statements should be read with the current checkpoint and linked status plans.

G13 implementation contract Stage 1 is accepted and implemented: source/package `run` passes program
arguments after `--`, the standard library provides argument access and explicit
EOF UTF-8 line input, and output is flushed when printed in both execution hosts.
The bounded task manager dogfoods an interactive loop and optional file-backed
state using approved G13 implementation contract and G13 implementation contract operations. Growable storage, HTTP
application execution and full M14 acceptance remain open.

Imported record alias targets and field declarations now resolve through shared
module interfaces. Service contracts and bodies consume the same snapshot and
resolved identities. Private, invalid and partially inspected exporters supply
no usable interface; unresolved cross-file type-dependent cycles remain unsupported.

Nominal JSON evidence is now implemented for opt-in locals and calls. Additive
type descriptors distinguish scalar names, opaque record identities and unresolved
evidence; existing scalar fields retain compatibility.

Service parameters and returns now resolve direct imported exported record types.
Returned exported field metadata travels with nominal values without re-exporting
source type names. Private/transitive service annotations still fail with E4117.

Qualified application record imports now support local annotations, ordinary
signatures and construction. Only direct exported records are exposed; privacy
and nominal identity are preserved. Imported types also resolve in service
declarations, record fields and alias targets.

Direct service imports now retain exported record field metadata across files.
Nested fields use declaring-module identity; private records stay opaque and
exported fields cannot expose private record types (E4116). Ordinary record-bearing
exports now preserve public nominal interfaces and field metadata; private-record
interfaces remain E4116 and unavailable to importers.

Application record contracts: Partial. File-local declarations, field-type
validation, aliases and nominal signature/local compatibility are implemented.
Cross-file identity is preserved. File-local field reads propagate scalar/nested
nominal types and reject invalid accesses with E4138. File-local constructors now
validate required/unique compatible fields (E4139). Exported
application record interfaces remain unfinished.

File-local scalar aliases now resolve in application service/function/local
annotations, including forward chains and exported function interfaces. Existing
E3008/E3017 diagnostics reject invalid alias graphs. Application record types,
exported aliases and the application runtime remain unfinished.

Discarded application non-call expressions now reject unresolved types with
E4137 under `check --service-calls`; known values and valid calls remain accepted.

Updated: 2026-10-05. Status terms: Implemented, Partial, Experimental, Stub, Planned.

Unresolved local annotations/initializers now fail with E4135/E4136 even when
unused. JSON local_bindings retains declared, initializer and validated primitive
types with source ranges; unsupported types remain explicit rather than validated.

Application guards now support && and || with Bool operands and executable
precedence. Both operands/calls are inspected statically; known invalid operands
produce E4121. Unary syntax and full application execution remain unfinished.

Accepted G11 implementation contract Option A is implemented for primitive application function
interfaces. Direct imports expose export fn declarations through qualified module
paths, with private helpers, nontransitive visibility and canonical declaring-file
metadata. Snapshot/interface collection supports cyclic and repeated imports.
This is checking and inspection, not application execution or registry publication.

Unused ordinary functions now reject unresolved parameter annotations (E4134),
following accepted G11 implementation contract. Accepted G11 implementation contract now supplies direct exported,
qualified cross-file application function checking as described above.

Ordinary calls without a unique supported signature now fail with E4133 rather
than disappearing from validation. Additive JSON `ordinary_calls` records expose
ordinary/builtin/unresolved classifications, argument type evidence, declared
return types and source ranges. This advances partial inspection; signature
resolution is not call validity; unsupported imports remain explicit errors.

Application ordinary-call resolution now consumes the existing Rust stdlib registry.
Qualified names preserve their identity; stdlib results propagate and invalid
arguments fail checking. Bare print is preserved, user Any annotations remain
unsupported and ordinary builtin collisions produce E4132.

Same-file ordinary function checking now collects primitive signatures before
body analysis, supporting forward references and mutual recursion. Arguments,
duplicate declarations and ordinary return contracts are checked; validated
results flow into conditions, service arguments and locals. Shadowed names, task
names and unsupported qualified calls do not acquire ordinary signatures.
`examples/application-functions` demonstrates the checker subset, not execution.

Unresolved condition and service return types now fail opt-in checks with E4125
and E4126. These report incomplete type validation at expression ranges without
claiming a proven mismatch. Syntax coverage can remain complete while typing fails.

Structured if/else-if/else and while inspection now retains calls and lexical
types in each block. E4123 requires both conditional arms to return and treats
loops as potentially skipped. E4124 rejects known non-Bool conditions; unresolved
conditions remain outside full validation. Else-if chain depth is bounded.

Non-Unit service implementations now require an explicit return within the
supported straight-line/unconditional-block syntax (E4123). Unit bodies and
declaration-only contracts are exempt. Branches/loops remain unsupported;
unknown return types are not validated by this presence check.

Known explicit service implementation returns now validate against resolved
contracts with E4122, including bare Unit returns and Int-to-Float widening.
This does not prove return-path completeness or resolve unknown return expressions.

Service call result types now propagate through nested calls, local bindings and
binary expressions using canonical contracts and existing direct import visibility.
Shadowed/ambiguous receivers, wrong arity and invalid/unknown arguments do not
supply result types. Ordinary function calls and implementation typing remain open.

Primitive binary expression typing is now implemented in the opt-in application
checker, including numeric widening, String concatenation and comparisons. E4121
rejects known incompatible operands. Call results and full body typing remain open.

Primitive annotated local initializers now validate known type compatibility
with E4120. Compatible initializers propagate the declared type, including Float
after Int widening. Invalid/unknown initializers do not supply type evidence.
Compound expressions and full application body typing remain unfinished.

Service argument checking now follows primitive parameters and inferred locals
through lexical scopes, including nested shadowing and unknown binding barriers.
Annotated locals and compound expressions remain outside the typed subset.

Literal service-call argument validation is now implemented within the partial
opt-in checker: E4119 reports mismatches, Int may widen to Float, and argument
ranges are preserved. Variables and compound expressions remain unresolved.
The full suite passed 244 library and 42 CLI tests with no skips; an additional
argument-evidence regression verifies unresolved expressions and nested calls.

## 2026-10-03 primitive service contracts: Partial

The opt-in service checker now resolves primitive parameter/return annotations,
defaults omitted returns to Unit and rejects unresolved types with E4117.
The new Rust signature API preserves canonical source/service identity and omits
invalid operations instead of retaining unknown types. E4118 identifies source
owner failures. Ordinary project inspection still retains raw annotation text.
Named application types, argument values and implementation bodies are not yet
typed; application execution and library publishing remain unfinished.
Validation: **243 library + 42 CLI = 285 passed**, no skips, with required Windows
CLI execution; strict Clippy, formatting and the documentation test stage passed.

## 2026-10-03 exported-record package interfaces

Subsequent compiler upgrade: module-local record/alias scopes are implemented,
with qualified references retained through semantic analysis, lowering and
package linking. Same-named types in different modules no longer collide or
capture each other's fields/signatures. Iterative alias resolution fixes a
reproduced 20,000-alias stack overflow. Latest suite: **241 library + 42 CLI =
283 passed**, no skips; strict Clippy and formatting passed. The runnable
`examples/scoped-types` example executes in both engines. This does not finish
M12, application execution, compound-copy semantics or registry publication.

Implemented accepted G12 implementation contract option A for local dependency packages:
`export struct`, qualified annotations/construction, public field reads and
nominal identity across packages. Unexported records cannot cross public
signatures or public record fields. Multiple aliases for one package retain the
same identity; identical layouts in different packages do not. Public fields are
the current milestone rule, not a prohibition on future explicit encapsulation.
Both execution engines are covered. Latest Windows validation: 230 library and
40 CLI tests passed, no skips; strict Clippy and formatting passed at that earlier
checkpoint. Registry publication and full M12 remain unfinished.

## 2026-10-02 language-core follow-up

The in-progress executable subset now includes arrays, indexing, `if`/`while`,
`let mut`, and assignment. Direct indexed writes require a mutable array binding;
the compiler writes the modified array back to that binding. Nested indexed
writes remain unsupported. Boolean `&&` and `||` are typed, short-circuit during
execution, and use conditional branches in the JavaScript backend. User-defined
aliases and structs are executable: record literals construct runtime values,
field reads work across local and function boundaries, and both engines display
nested records consistently. Interpreter and JavaScript array reads/writes
agree on index type and bounds errors. Float aliases preserve numeric widening
at local, parameter and return boundaries. Branch and loop local declarations
now preserve lexical shadowing at runtime. Float widening also applies to
mutable assignment and inferred Float array elements and indexed writes. This
incremental work does not establish a complete semantic type system or
application runtime; see the corresponding entries in `DEVELOPMENT_LOG.md`
and `spec.md`.

Current release direction: **production readiness, not yet achieved**. The
developer-preview plan is superseded by [the production audit](PRODUCTION_READINESS.md).
The latest pre-audit Windows baseline is 192 executed tests with no skips;
formatting, strict Clippy, source packaging and optimized artifact smoke checks
passed. Historical blocked/pending notes below describe earlier checkpoints and
are superseded for tests in that baseline. Hosted platform and Rust 1.74 jobs
remain unverified. Project service-call inspection and JSON member references
are implemented for a limited subset; full application typing/runtime and package
publication remain unfinished. Consult the development log for subsequent counts.

## Repository state and audit

The comprehensive audit is in `CODEX_HANDOFF_ASSESSMENT.md`; the subsequent
module validation fix is recorded in `DEVELOPMENT_LOG.md`. The foundation pass reviewed
the current diff, numeric semantics, IR, interpreter, JavaScript generator,
test infrastructure and existing architecture. Prior edits remain in place.
The repository is a single Rust 2021 package with no third-party dependencies.
No restart or crate/layout migration is needed.

## Current capabilities

| Area | Status | Working scope / remaining work |
| --- | --- | --- |
| Lexer/parser/AST | Implemented subset | Functions, locals, literals, binary operations, inline modules, control flow, arrays, aliases and records. |
| Name/type analysis | Partial | All bodies and annotations checked; definite returns include nested conditionals; aliases and nominal records implemented; no general typed HIR. |
| Typed representation/IR | Partial | Validated AST wrapper, stack IR, explicit Float widening, branches, arrays and record operations; no general typed HIR, optimizer or native ABI. |
| Interpreter/runtime | Partial | Primitive and record values, arrays, functions, builtins, depth bound, numeric widening and checked Int arithmetic. |
| Backend | Partial | Text IR and JavaScript emission with G13 implementation contract Float display parity on a differential corpus; full runtime parity remains incomplete. No native/WASM target. |
| CLI | Partial | Help/version, source run/build/check, JSON check reports and shallow project check work. Other recognized commands are stubs. |
| Standard library | Partial | print/println, len, to_string only; filesystem, collections, networking and other modules are planned. |
| Project system | Partial | Manifest, source discovery and application wiring scanner; not application type-checking or execution. |
| Tooling | Partial | Versioned JSON check outcomes implemented. Sovra test runner first slice is implemented (G05 implementation contract). Formatter, REPL, registry, debugger, LSP and symbol inspection remain planned. |
| Application libraries | Planned | Web/data/auth/cloud libraries follow a stable core; Fielddesk is target syntax. |

Working features include `Int`, `Float`, `Bool`, `String`, `Unit`, typed
parameters/locals/returns, functions, exported inline module calls, aliases,
records, arrays, basic control flow and local mutation. Every function parameter
requires an explicit type under approved G08 implementation contract; local `let` inference and
omitted return annotations meaning Unit are preserved. Char, Never, general
collections, closures, generics, enums, traits, pattern matching, Result/Option,
field mutation and concurrency remain planned.
Nova integration follows inspectable compiler/tooling interfaces; no custom
foundation model is planned in this development pass.

## Verification and documentation

The structured service-parameter slice passed 132 library and 31 CLI tests on
Windows (163 total, no skips/failures). Service parameter names and annotation
text are now parsed structurally; application types remain unresolved.

The user reports a successful Windows baseline after resolving Application
Control: 127 library tests and 31 CLI tests passed (158 total, zero failures),
plus successful binary/doc-test stages, using rustc/cargo 1.98.1. This supersedes
the historical Windows blocking notes below for that baseline. Later changes
require their own validation results.

The annotation-location follow-up adds exact-token and missing-span fallback
coverage. Its latest local compilation/test attempts were blocked by Windows
Application Control (rustc, 4551); execution verification remains pending.

The public token parser now rejects malformed EOF boundaries with `E2006`
instead of panicking, failing to terminate or silently ignoring trailing tokens.
See the latest development-log entry for this incremental hardening validation.

The unresolved-annotation slice passed 108 library and 27 CLI tests without
skips. The combined all-target run was interrupted by Application Control
blocking the binary test harness; the CLI suite passed separately.
Formatting, compilation, test compilation and strict Clippy passed. Windows
Application Control has intermittently blocked earlier runs; inspect skip/block
messages rather than trusting counts alone. CI explicitly installs Node 22.

Specification, architecture, roadmap, handoff, examples, agent context and
function, module, numeric and record course lessons exist. JSON check reports
have a reference and automation guide; the complete curriculum is unfinished.
New stable behavior needs executable examples and tests, not just prose.
Numeric implementation decisions were recorded in G08 implementation contract before code.
The user approved G08 implementation contract before enforcement of required function parameter
annotations. The diagnostic is `E3014` at the parameter name; the parser retains
missing annotations for this semantic error. This rejects formerly accepted
untyped declarations. See `DEVELOPMENT_LOG.md` for validation of that later slice.

## Blockers and debt

Accepted G08 implementation contract rejects unresolved executable-source annotations with E3017.
Unit, Bool, Int, Float, String, declared aliases and structs resolve. E3017
identifies precise type-token spans in parsed source; manually constructed ASTs
without those spans use declaration locations.
Project scanning is unaffected.

- Numeric widening, Int bounds/overflow and JS numeric kinds are now fixed and
  tested. Non-finite Float/output policy and structured runtime errors remain.
- String concatenation retains its String result type through local inference,
  typed calls and returns; invalid numeric annotations no longer pass checking.
- Qualified function references used as values now report E3015 instead of
  being typed as the function's return value and failing at runtime.
- Excess call arguments are now checked after E3006, retaining nested expression
  diagnostics. Regression execution remains pending due to local Windows policy.
- Approved G08 implementation contract rejects exact callable builtin collisions with E3016,
  preserving the print alias and noncolliding std members. E3008 now covers
  duplicate module functions regardless of visibility.
- JavaScript string escaping now preserves control characters and Unicode,
  including NUL followed by digits, with interpreter/Node output comparisons.
- Both engines enforce the same 256 active user-frame limit, counting main and
  excluding builtins. JavaScript releases frames on returns and thrown errors.
- JavaScript string ordering now follows Unicode scalar values like the
  interpreter, including supplementary characters; no normalization is applied.
- Token and expression byte ranges now cover the full spelling, including
  grouping parentheses. Semantic expression diagnostics and JSON source reports
  retain these ranges. Project parsing, scanning and declaration-based value/wiring
  errors retain file/line ranges. Missing keys, discovery and I/O errors still
  use null JSON locations; related-location notes remain unimplemented.
- G12 implementation contract adds qualified private calls within the declaring module and lowers
  private functions. External access remains rejected. Execution verification
  is pending due to Windows policy; cross-file loading remains planned.
-   Non-Unit fallthrough across nested conditionals and missing parameter
  annotations are rejected. Loops conservatively do not establish definite
  return. G08 implementation contract is approved and implemented; a retained expression-level typed
  HIR remains incomplete.
- Project scanning is line-based, scope-insensitive and not full validation.
  Malformed entry service/data lists now fail with E4024/E4062 instead of
  silently dropping invalid items; multiline application parsing remains absent.
  Source comments use `//`, separately from manifest `#` comments, with quoted
  markers preserved. This does not make scanning full lexical validation.
- Tests need backend execution comparisons and meaningful platform coverage.
- Windows execution policy has intermittently blocked CLI subprocess assertions;
  the latest run executed all of them. Do not bypass policy or count future skips
  as validation.

## Development sequence

Third-party library publishing and consumption are explicit planned requirements.
The current local import boundary must evolve into per-package containment with
declared dependencies, package-qualified identities and public exports. See
`design/PACKAGES_AND_LIBRARIES.md`. There is no package resolver, lockfile,
registry client or publisher yet; existing import checks do not provide them.

1. Completed: numeric widening/Int correctness, real differential tests, token
   ranges, branch-aware return completeness and explicit function parameter
   typing under approved G08 implementation contract, followed by versioned JSON check reports.
2. Close remaining type holes and add
   expression/file-aware structured diagnostics.
3. Resolve/document private modules and cross-file loading before package work.
4. Continue hardening control flow and structured data, with design records for
   syntax/type decisions and a reviewed memory-model decision before references
   and concurrency. Do not select a final memory model from scaffolding alone.
5. Broader tooling beyond implemented new/run/build/test/doctor/fmt: package formatting, REPL and additional test targets.
6. Stdlib, packages/lockfiles, LSP/VS Code and structured agent inspection.
7. Benchmark infrastructure, interop/native/WASM targets, cross-platform releases.
8. Application libraries, deployment integration and Nova workflows.

Keep existing M0-M15 labels; this sequence records dependencies rather than
renumbering completed slices. Continue authorized routine engineering between
milestones. Document and pause before fundamental syntax, memory, type or
compatibility changes. Do not label the overall platform production-ready.

## Language testing checkpoint (2026-10-14)

Accepted G05 implementation contract implements `svr test` through the Rust interpreter. Root
`test_` functions must be parameterless and resolve to Unit. The full input is
checked before any test executes. Each test has fresh frames/status, captured
output and empty arguments. Runtime errors/nonzero status fail the test and
remaining tests continue. Stdin is unavailable; file APIs retain real effects
without sandboxing or rollback. Testless input fails. Native/JS test targets
remain planned. See [testing](course/testing.md) and [JSON](reference/test-json.md).

The optimized toolchain refresh is now locally verified at `target/toolchain/language-tests-release/sovra-windows.zip`. Its language-test acceptance and restricted-PATH installation/self-test pass; hosted CI and clean Windows qualification remain pending.
