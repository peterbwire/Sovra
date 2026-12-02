# Production Upgrade Flow

Current sequencing (2026-11-11): the user has paused further Task Manager feature
work until the compiler/runtime, shared UI, tooling and Windows distribution
foundations are ready. Follow the prioritized
[Windows foundation review](WINDOWS_FOUNDATION_REVIEW.md). Existing application
regressions remain useful qualification; this does not change milestone numbers,
release gates or the broader platform goal.

Tooling checkpoint (2026-10-21): G10 implementation contract is approved and its standalone formatter
is implemented. Keep token/comment/AST/idempotence gates in every mode; Windows
writes are qualified separately from deferred non-Windows writes. Preserve the
real-program corpus test and installed formatter smoke test when extending it.

This is the handoff flow for continuing the production-grade Sovra upgrade.
Use it when picking up M12 and later project/runtime work.

Carry forward the [platform vision](PLATFORM_VISION.md): mobile, desktop, web,
servers and other environments are Sovra's intended reach. The focused release
target below is one qualification slice, not a restriction on the language's
purpose. Keep portable semantics and explicit target/host boundaries as that
work progresses, and label unimplemented target support as planned.

The current release target is production readiness for the Task Manager CLI,
not a developer preview. The broader application-platform sequence below remains
the roadmap for later versions; see [version-one gates](V1_DELIVERY_GATES.md).
The executable runtime parity matrix now covers 20 reviewed cases and a
131-value finite Float corpus in both engines. G13 implementation contract resolves the confirmed
negative-zero and exponent-text discrepancy in generated JavaScript.
Opt-in M12 body inspection now validates direct `let mut` local reassignment
with E4140 and directly named mutable array indexed writes with E4141. Nested
indexed writes remain unsupported.
Known invalid array literals and indexed reads now report E4143 and E4142
respectively while unresolved type evidence stays conservative.
Follow [PRODUCTION_READINESS.md](PRODUCTION_READINESS.md) for audited gaps,
dependency order and acceptance gates. Keep verification-artifact infrastructure;
do not treat successful packaging as release approval.

## Current Spine

1. Harden `svr check <project>` before `svr test` or project runtime work.
2. Keep the CLI thin; production rules should live behind compiler/project APIs.
3. Validate the Fielddesk app surface incrementally: manifest, source discovery,
   services, routes, pages, auth, data models, scheduled tasks, service
   contracts, policies, then richer page/model checks.
4. Treat each checker rule as a public contract: stable diagnostic code, focused
   test coverage, and matching docs.
5. Keep shallow scanners conservative until the parser owns application syntax.
   A malformed declaration should produce a diagnostic, not disappear silently.

## Current Checkpoint

Toolchain environment diagnostics now follow approved G05 implementation contract: `svr doctor`
checks required/optional capabilities with human or JSON reports. Keep linker
readiness labelled unproven and retain installed/native/application acceptance
tests; prerequisite discovery alone is not release evidence.

G13 implementation contract Stage 1 is accepted and implemented for general executable process
arguments, explicit EOF line input and immediate output. G13 implementation contract now adds
bounded UTF-8 reads and replacement writes in both backends. The task manager
executes interactive cases with optional durable file state using G13 implementation contract text
decoding. Its variable-length text records remove the old three-slot limit,
while bounded file size and larger-data performance remain to qualify.
G08 implementation contract Option A now defines compound value copies and equality in both engines.

Unresolved member receivers now fail opt-in checking with E4133 rather than
silently passing. Known and ambiguous services retain their specific diagnostics.

Task parameter and explicit return annotations now reject unresolved names even
when unused (E4134/E4131). G11 implementation contract now gives unannotated tasks a Unit result
and validates explicit task returns and path completeness under E4131. Task
scheduling and execution remain separate M14 contracts.

Nominal JSON type descriptors now distinguish record identity from unresolved
evidence in locals and call interfaces while retaining existing scalar fields.
Imported alias targets and record fields now use shared module resolution, also
consumed by service contracts and body inspection. Only validated exports propagate.

File-local record declarations and nominal contracts now work in the opt-in
application checker. Source-qualified identity prevents same-shaped cross-file
records from mixing. Field declarations reuse executable validation; exported
ordinary functions cannot expose private records (E4116). File-local field reads
now propagate scalar/nested record types; E4138 rejects invalid member access.
File-local construction now validates required/unique fields and compatible values
(E4139). Imported services now carry exported record field metadata, preserving
private-record opacity and nested nominal identity. Qualified imported record
names now work in locals, ordinary signatures, constructors, record declarations
and alias targets. Ordinary exports now carry public record parameters/results
and field metadata, while rejecting private record exposure.
Service parameters/returns resolve direct imported record names;
returned field metadata does not re-export transitive source names.

Application integer literals now use the executable signed 64-bit range rule
(E3012). Tests cover boundaries, unused values, grouped calls and skipped branches.

File-local scalar aliases now reuse the executable parser and iterative type
resolver. They apply to service/function/local annotations and exported function
interfaces retain declaring-file meaning. E3008/E3017 reject invalid alias graphs;
application record types and runtime remain unfinished. See the application-aliases
example and course lesson for the supported boundary.

Primitive service signature resolution is implemented behind
`project::service_types::resolve_service_signatures` and opt-in
`check --service-calls`. It retains canonical owners and resolved types; unknown
annotations produce E4117 and owner failures E4118. Literal argument checking now
reports E4119 and permits Int-to-Float widening. Primitive parameters and inferred
locals now propagate through lexical scopes. Primitive annotated initializers are
checked with E4120 and widening; only validated types propagate. Primitive binary
arithmetic/comparisons now propagate types and report incompatible operands with
E4121. Valid resolved service calls now propagate contract return types, including
direct imports. Known explicit service returns now validate against contracts with
E4122. E4123 now checks non-Unit return paths through if/else and while bodies,
conservatively treating loops as potentially skipped. E4124 rejects known non-Bool
conditions. E4125/E4126 now prevent unresolved conditions/service returns from
passing silently. Same-file ordinary calls now resolve primitive interfaces before
body inspection, validate arguments and propagate result types. Call
checking also resolves the Rust-owned stdlib registry, including bare print,
without granting wildcard semantics to user Any annotations. Ordinary return
contracts and duplicate declarations are checked. Direct exported ordinary imports
now resolve under G11 implementation contract. Next, resolve application named types and remaining unknown expressions.
Unresolved ordinary calls now fail explicitly with E4133. JSON ordinary-call
records expose resolution kind, primitive type evidence and source ranges to
support inspection while these remaining boundaries are implemented.
Ordinary unknown parameter annotations now produce E4134 even for unused functions.
G11 implementation contract Option A is accepted and implemented for primitive function interfaces:
explicit export fn, qualified direct calls, private helpers and no transitive exposure.
Ordinary project checks remain partial wiring checks.
Unused locals now reject unresolved annotations/initializers with E4135/E4136.
JSON local-binding evidence preserves widening, unknown types and lexical ranges.
Discarded non-call expressions reject unresolved types with E4137, including
nested control-flow bodies. Direct calls retain their existing diagnostics.
Application guards now support existing &&/|| semantics and executable precedence;
static inspection checks both operands, preserving source ranges and depth limits.

M12 now validates manifest metadata, source discovery, service bindings, app
routes, page routes, auth target wiring, app data model references, and
scheduled task targets. This pass also validates auth policy shape and policy
model references. The handoff assessment identified prerequisite executable
subset correctness gaps. All module function bodies now receive semantic
checks. Numeric conversion/bounds, checked Int arithmetic, JS numeric kinds,
token ranges and branch-aware return completeness have since been hardened.
G08 implementation contract is approved and implemented: executable function parameters require
explicit types (`E3014`), with local inference and the default Unit return type
preserved. Expression diagnostics now retain precise source ranges. Named-type
resolution and richer diagnostics remain
before broader type-system claims. The project scanner does not enforce source
semantic rules. See `FULL_DEVELOPMENT_STATUS.md` before further service-contract
and model/page expansion.

## Verification Flow

Agents can request `svr check --format json <path>` for structured outcomes.
See `reference/check-json.md`: project success remains a wiring check, and
manifest parsing, source scanning and declaration-based value/wiring errors
retain file/line ranges. Missing keys, discovery and I/O errors keep null locations.
Malformed entry service/data lists now report E4024/E4062 at the declaration
instead of silently losing invalid items; list parsing remains single-line.
Source scanning now strips `//` comments separately from manifest `#` comments,
preserving markers within quoted strings and original diagnostic line ranges.

Run these in order after each slice:

```text
cargo fmt --check
cargo check
cargo test --no-run
cargo test
```

On this machine, Windows Application Control may block executing freshly built
Rust test binaries or `target/debug/svr.exe`. If that happens, record the block
and rely on `cargo test --no-run` plus compile checks until policy allows local
execution.

## Next M12 Slices

1. Service contracts: structured headers/parameters/return text and JSON operation
   metadata are implemented with passing Windows regressions. Service-call
   references use accepted G11 implementation contract import scopes and G11 implementation contract explicit service
   implementation scopes. Opt-in service-call checks validate operation names
   and arity in supported bodies; signature type resolution remains unfinished.
2. Page bindings: validate page targets, view references, and data dependencies
   once the application parser can provide structured nodes.
