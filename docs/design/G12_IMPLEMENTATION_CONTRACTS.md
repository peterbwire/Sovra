# G12 implementation contracts

These contracts preserve implemented behavior and constraints. Historical status
notes record their original checkpoint. Use the [G checklist](../18_TASK_COMPLETION_CHECKLIST.md)
for current completion and remaining work.

<a id="0005-private-module-functions"></a>

## Callable private inline-module functions

Status: Accepted; implementation added, execution verification pending.
The user directed implementation after presentation of recommended Option A.

## Previous implementation

Semantic analysis validates all module function bodies, but only exported
functions enter the callable map. IR lowering likewise emits only exports.
Every function body receives the same global callable map. Consequently a
private helper is unavailable even to another function in its own module.
This finding is based on source inspection; the current Windows Application
Control policy prevents running rustc to verify a fresh executable probe.

## Decision: Option A, explicit same-module calls

Allow any function in an inline module to call that module's private functions
using the existing qualified spelling. For example, this would become valid:

```svr
mod math {
    fn add(left: Int, right: Int) -> Int { return left + right }
    export fn double(value: Int) -> Int { return math::add(value, value) }
}
fn main() { print(math::double(21)) }
```

Expected output after implementation: `42`. Top-level functions and functions
in other modules still cannot call `math::add`. Such access retains E3004 at
the callee. Private function values remain unsupported; a visible function
name used as a value receives E3015.

Keep existing bare-name resolution: an unqualified call refers to a top-level
function or builtin, never implicitly to a module member. Require `math::add`
inside math too. Permit self-recursion and mutually recursive private helpers
subject to the existing call-depth limit. Do not introduce imports, nested
modules, cross-file loading, new syntax, or function values.

### Builtin collision compatibility

G08 implementation contract currently exempts private module declarations from E3016 because they
are not callable. Making them callable creates ambiguity with builtin-first
dispatch; for example a private `std::len` cannot safely share that symbol.

Extend E3016 to all module declarations whose qualified names exactly match a
builtin. A previously accepted private `std::len` must be renamed. Other private
functions such as `math::len` remain valid. Preserve bare `print` as a builtin
alias and keep top-level collision rules unchanged. This explicitly revises
G08 implementation contract's private-function exemption; it must not be changed silently.

### Implementation and verification plan

1. Add negative and positive semantic regressions before implementation.
2. Build the public callable map once, then add the current module's private
   declarations when checking that module. Never add other modules' private
   declarations or expose them to top-level bodies.
3. Lower all module functions under their existing qualified names. Preserve
   compiler stage signatures and runtime dispatch. Privacy is enforced by source
   checking, not by hiding symbols in inspectable IR or emitted JavaScript.
4. Cover private-to-private calls, exported-to-private calls, recursion, sibling
   isolation, external rejection, bare-name stability, duplicate declarations,
   builtin collisions, arity/type failures, and function-value rejection.
5. Compare interpreter and JavaScript execution; cover CLI check/run/build and
   JSON diagnostic spans. Update the specification, module example/course,
   G08 implementation contract, status and development log. Count blocked tests as unverified.

## Option B: Retain current behavior

Keep private functions validated but uncallable until broader symbol/module
resolution is designed. This preserves G08 implementation contract unchanged but leaves private
helpers unavailable. Document the limitation rather than claiming execution.

## Approval boundary

AGENTS.md requires: "Document and pause before fundamental syntax, memory-model,
type-semantics or compatibility decisions." Option A changes source visibility
and rejects previously accepted private builtin collisions. The subsequent user instruction to add roadmap code selects Option A.
<a id="0010-local-library-foundation"></a>

## First executable local library dependencies

Status: Accepted (2026-09-28). The user approved continuation after the explicit
request to approve A–C. Implementation is incremental; acceptance alone does not
make the examples executable. G11 implementation contract did not select package syntax.

## Boundary

Language modules own names and visibility; standard-library modules ship with
the toolchain; packages own versions and modules; dependencies are declared graph
edges. Preserve existing `mod`, `export fn`, qualified calls, private helpers,
exact builtin collision rules and the bare `print` alias. No `module`/`pub` rewrite.

## A. Manifest and library root

Recommend retaining `[project]` with name/version/entry, and adding one explicit
section per local dependency:

```toml
[project]
name = "consumer"
version = "1.0.0"
entry = "main.svr"

[dependencies.utilities]
path = "../utilities"
```

The dependency directory contains its own `sovra.toml`. Resolve paths relative
to the declaring manifest, not the shell working directory. A library's entry
file initially contains ordinary inline `mod` declarations; exported functions
form the callable API. A library need not have `main`. Its top-level `main`, if
present, is not executed or exposed by loading it. No installation scripts run.
All loaded declarations receive semantic checks, including private bodies.

This first slice intentionally does not invent implicit filename modules or
general filesystem module discovery for execution. Multi-file packages follow
separately. Project application scanning remains a distinct partial facility.

Alternative: inline-table dependencies or replacing `[project]` with `[package]`.
The latter needlessly breaks existing manifests; neither is selected here.

## B. Explicit executable imports

Recommend `use utilities::arithmetic;` to import the dependency's named inline
module, with calls spelled `utilities::arithmetic::square(7)`. Dependency imports
remain fully qualified, avoiding filename/name-order winners. Existing application
`use app.services` retains its project-file meaning; do not silently reinterpret
it as executable package loading. The new form must be wired through parser,
file-aware semantic resolution, IR and both execution engines before release.

Only exported members are callable by consumers. Module-local private calls keep
their current qualified spelling and resolve in the owning package. Library
top-level helpers resolve within that package, never to consumer functions.
Importing a dependency does not expose its transitive dependencies. Duplicate
imports may be deduplicated; duplicate dependency aliases and conflicting names
must fail. Reserve `std` as a dependency alias without changing the accepted
noncolliding inline `std` member rule.

Alternative: bring dependency modules into an unqualified global namespace.
This introduces collision/alias rules and is not recommended.

## C. Graph, containment and acceptance

Recommend deterministic traversal ordered by dependency alias. Use canonical
manifest roots for local node identity; separate declared aliases from identities.
Deduplicate a shared canonical node. Reject package cycles with the dependency
chain (existing project source-import cycles remain a separate policy). Different
roots with identical display names remain distinct nodes. Two aliases can refer
to the same node, but neither may expose undeclared transitive dependencies.

An explicitly declared sibling directory is allowed. Entry/module paths must stay
inside their selected package root after canonicalization, including symlinks.
Reject missing roots/manifests/entries, unknown dependency fields, duplicate
aliases, invalid names and malformed manifest values. Bound graph traversal and
avoid host recursion. Do not claim local mutable directories are reproducibly
locked artifacts; lockfiles/content integrity are the next package slice.

No fetch, Git, registry, caching, checksum, publish or new package command is
implemented by this decision. Extend actual `check`/`run`/`build` project behavior
only when they share the same resolver and executable pipeline. A project-source
scan must not substitute for semantic validation of a linked consumer.

Acceptance: a consumer in one root uses a library in another and passes source
checking, interpreter execution and JS execution, including a private helper.
Tests must reject private access, missing/malformed/duplicate dependencies,
undeclared transitive access, cycles and path escapes; cover relocation,
deterministic resolution, diamond graphs and equal display names. Keep original
single-file behavior and all builtin collision regressions.

## Approval and implementation status

The user approved A, B and C. Canonical graph resolution, dependency aliases,
deterministic traversal, cycle detection, manifest validation and entry containment
are implemented. `project::packages::compile` additionally parses package entry
files, validates explicit imports and function visibility, checks all loaded
bodies and links IR. CLI dependency-package check/run/build use this pipeline.
The local two-package example executes in the interpreter and generated JavaScript.
General multi-file packages, exported user-defined type interfaces, lockfiles,
registry operations and publishing remain unfinished.

The original approval boundary was required because the user request
explicitly says to stop before an undecided import/export compatibility change.
AGENTS.md also says: "Document and pause before fundamental syntax, memory-model,
type-semantics or compatibility decisions." This is the blocker to implementing
local consumption, not a claim that documentation completes the package milestone.
<a id="0011-exported-record-interfaces"></a>

## Exported record interfaces between packages

Status: Accepted option A (2026-10-03), explicitly approved by the user.
Implemented for local dependency package interfaces in both execution engines.

## Context

G11 implementation contract approves nominal type identity and direct-import name resolution.
G12 implementation contract implements exported functions from dependency entry modules. Local
records existed, but record declaration exports and cross-package field visibility
had not been selected. Before this decision, E4116 rejected imported record
signatures, preventing unrelated same-named records from being interchangeable.
Scalar aliases already resolve in the library and retain their existing behavior.

## Accepted option A: explicit record exports

Reuse the existing export modifier on a module's record declaration:

```svr
mod geometry {
    export struct Point {
        x: Float,
        y: Float,
    }

    export fn origin() -> Point {
        return Point { x: 0, y: 0 }
    }
}
```

A consumer uses the existing module
import and keeps the dependency/module qualification for explicit type spellings:

```svr
use shapes::geometry;

fn magnitude_squared(point: shapes::geometry::Point) -> Float {
    return point.x * point.x + point.y * point.y
}

fn main() {
    let point = shapes::geometry::Point { x: 3, y: 4 }
    std::println(magnitude_squared(point))
}
```

1. A record is externally nameable and constructible only when explicitly
   exported from the imported module. Its fields are readable by consumers;
   all fields are part of its public interface for this milestone. Field mutation
   is not added. This rule does not preclude explicit field visibility or other
   encapsulation in a future milestone; such changes require a compatibility design.
2. An unexported record remains private. An exported function using a private
   record in its public signature is rejected. This first slice does not silently
   export private types, introduce opaque public handles, or add field-level access
   modifiers. Public record fields must also use externally accessible types.
3. Identity includes canonical local package identity, declaring module and
   declaration name. Two dependency aliases for the same package/module/record
   denote the same type; distinct packages or modules do not, even with identical
   field layouts. Source aliases never become nominal identities.
4. Resolve record signatures and field types in the declaring module's environment.
   Importing a module does not bring its types into a consumer's bare-name scope.
   Qualified annotations and constructor names use `alias::module::Record`.
5. Normalize scalar aliases as already implemented. Aliases to records preserve
   the underlying record identity and cannot expose a private record. This does
   not add exported alias declarations, generics, re-exports or recursive records.
6. Keep ordinary local struct syntax and source-stage APIs compatible where
   possible. Carry canonical type identities and resolved field metadata into
   semantic analysis and lowering; do not make nominal compatibility depend on
   runtime display strings or flatten unrelated records into one global map.

## Alternative B: opaque values through functions only

Permit record values to cross exported function boundaries through inference,
but expose no record annotations, constructors or fields to consumers. All access
goes through exported library functions. This avoids export syntax initially but
does not provide the requested field-metadata interface to ordinary consumers.
An explicit later decision would still be needed for public record declarations.

## Acceptance and compatibility

Test qualified construction, annotations, inferred factory returns, field access,
nested exported records, scalar-alias fields and Float widening in both engines.
Reject same-spelled records from other packages/modules, private type/field-type
leaks, missing/duplicate fields and wrong field types. Test two aliases for one
package, consumer name collisions, transitive visibility and source diagnostic
ranges. Validate every involved declaration before releasing linked IR.

Keep E4116 until each supported boundary is fully implemented; do not remove it
and return an unresolved type as a success. Document any remaining unsupported
recursive/type-export combinations. This completes neither M12 nor publication.

## Implementation limits and approval

The user explicitly approved option A, including public construction and field
reads for this milestone, while reserving future field visibility/encapsulation.
E4116 remains for private record leaks and unsupported exported interface types.
Follow-up implementation isolates module-local type names under G11 implementation contract's
declaring-scope rule. Different modules can reuse record/alias names while
retaining owner-specific signatures and nominal identity. Existing qualified
same-file type access is preserved; cross-package visibility remains governed
by explicit record exports. This does not add recursive-type support, exported
alias syntax, a new same-file visibility policy, or registry publication.
<a id="0036-package-graph-resource-budgets"></a>

## Package manifest and dependency-edge budgets

Status: **Accepted and implemented.** The user approved the 1 MiB per-manifest,
8 MiB total-manifest and 8,192 alias-edge defaults on 2026-11-10. The previously
approved source/frontend and 64 MiB aggregate source limits remain.

## Problem and scope

The existing 1,024-package ceiling does not bound manifest size or alias count.
Multiple dependency aliases can produce substantial path-resolution and pending
traversal work while naming few canonical packages. Entry-source byte limits
apply after graph loading and do not protect this earlier phase.

## Implemented mechanism

`compiler::resources::PackageGraphLimits` has per-manifest bytes, total manifest
bytes and total dependency-edge allowances. Rust callers use
`packages::resolve_with_limits(root, limits)` or
`packages::compile_with_graph_limits(root, limits)`. The latter retains the
approved frontend and aggregate entry-source defaults.

Manifest reads consume at most the smaller of the per-file and remaining total
allowance plus one detection byte, without trusting file metadata. Overflow
returns E4112 with the owning manifest. IO failures retain E4000. Actual UTF-8
bytes, including comments/whitespace, consume the allowance before parsing.
Each canonical package manifest is counted once, including the root; aliases
and shared dependencies do not charge the same manifest again.

Each dependency alias declaration consumes an edge even when another alias
targets the same package. The edge limit is checked before resolving the next
target path or scheduling traversal. Overflow reports E4112 at that declaration's
manifest-header range. Existing cycle, path containment, import visibility and
1,024-package checks remain. Failure returns no partial successful graph or IR.

Ordinary graph entry points use PackageGraphLimits::DEFAULT. Explicit-limit APIs
remain available to trusted Rust hosts. These are graph-input budgets, not total
CPU/memory quotas. Manifest error reports now have a separate 256-entry cap;
guarded messages also have a 4 KiB storage ceiling. Transient formatting,
valid-input semantic analysis, imported-interface duplication and
IR work still need further bounds.

## Approved defaults

1. **1 MiB per manifest**, including the initial project/dependency classification
   read, to avoid an unbounded read before the graph budget can take effect.
2. **8 MiB total manifest bytes** during one canonical package-graph resolution,
   counting each package once, including the root.
3. **8,192 dependency alias edges** across those unique package manifests.

The initial classifier may separately read the root manifest within its per-file
cap; the total manifest allowance measures canonical manifests during resolution,
not every OS read across a CLI invocation. The per-file manifest read cap
also applies to ordinary scanner-only project checks, whose source-file scan
budgets otherwise remain separate work. Existing 1,024-package, 16 MiB/source
and 64 MiB aggregate source ceilings remain unchanged.

Advisory measurement of examples/local-packages/app found two manifests of 121
and 69 bytes (190 total) and one edge. This small example is not representative
production-size performance or evidence that the approved defaults guarantee
safe process memory/CPU. Larger and other-host qualification remains necessary.

## Decision boundary

[AGENTS.md](../../AGENTS.md) requires: “Document and pause before fundamental
syntax, memory-model, type-semantics or compatibility decisions.” Applying these
new ceilings by default rejects some previously accepted manifests/graphs. The
policy was documented and explicitly approved before adoption; no further gate
applies to implementing this approved scope.

## Verification

Tests cover exact/overflow per-file and total bytes, UTF-8 accounting, zero
allowances, alias/diamond deduplication, distinct alias-edge accounting, cycle
rejection, and stopping before resolution of an over-budget missing target.
Command tests cover actual default boundaries and one-byte/one-edge overflow,
including initial classification, canonical manifest deduplication, missing
excess targets and package check/run/build/test rejection without native output.
Existing approved source limits retain regression coverage. Larger and other-host
qualification and semantic/IR quotas remain open.
<a id="0037-source-unit-admission-and-ir-budgets"></a>

## Source-unit AST admission and retained IR budgets

Status: **Accepted and implemented.** User approved the source-unit defaults.

## Implemented mechanisms

`resources::check_ast_budget(program, max_nodes)` counts borrowed AST nodes with
iterator frames, avoiding a cloned queue proportional to body/array width.
Modules, aliases, record declarations/fields, functions/parameters, statements
and expressions each count one. Program/collection containers and field-label
tuples do not add nodes. `SemanticAnalyzer::analyze_with_node_limit` applies the
admission check before normal semantic cloning. Exhaustion reports E3020 with
the encountered node's source range and returns no successful typed program.

This admission check receives an already parsed AST. It does not bound initial
parsing allocations, repeated semantic passes, alias resolution or imported
interface expansion. Structural depth checks remain separate.

`ir::lower_with_limits(typed, LoweringLimits)` bounds retained emitted instructions
and UTF-8 string payload bytes across all functions in that lowering invocation.
Strings include function/parameter names, literal text, load/store names, operator
text, call names, record identities/field names and field-access names. Repeated
owned occurrences count separately. Bool literals and numeric instruction fields
do not add string bytes. Function names count even when their bodies emit no IR.

The private emitter charges before appending each instruction and propagates
E3021/E3022 on exhaustion, discarding partial output. It exposes no mutable vector
access; branch patching changes only numeric jump targets. Future instruction
variants require an explicit string-accounting match. Function/parameter names
are charged before their IR copies are retained.

`ir::lower_program_with_limits(program, max_nodes, limits)` combines admission,
normal semantic validation and emission. Direct TypedProgram lowering remains a
trusted-stage API; manually constructing TypedProgram still bypasses semantics.
Stage API signatures remain unchanged. Resource errors use source context
from the function or the statement/expression being lowered, not a target-machine
instruction address, and never return a partial successful IR program.

## Approved source-unit defaults

- **250,000 AST nodes** admitted before semantic cloning.
- **1,000,000 retained IR instructions** per source-unit lowering.
- **64 MiB retained IR string payload bytes** per source-unit lowering.

These apply to standalone source units and equivalent checked unit APIs.
SemanticAnalyzer::analyze and semantic-only source check apply AST admission
without beginning to emit IR; ir::lower_program and standalone run/build/test
additionally enforce emission limits. Explicit budget APIs honor the caller's
selected allowance without a second hidden default check. Raw trusted ir::lower
continues returning IrProgram and has no implicit emission quota. Package
linking needs separate cumulative admission/emission accounting, including generated
qualified names and imported interfaces, before claiming an equivalent whole-graph
IR quota. The existing 64 MiB aggregate package entry-source limit remains.

## Measurement and limitations

Local measurements without executing programs:

| Source | AST nodes | IR instructions | IR string bytes |
| --- | ---: | ---: | ---: |
| examples/functions/main.svr | 19 | 13 | 72 |
| examples/records/main.svr | 40 | 25 | 137 |
| examples/scoped-types/main.svr | 71 | 48 | 258 |
| tests/fixtures/native-runtime.svr | 534 | 471 | 2,004 |

These small fixtures do not establish production-scale performance or a safe
process-memory/CPU guarantee. Profiles are retained in target/fuzz-evidence/.
Instruction/string ceilings bound retained IR payloads, not Vec capacity, allocator
overhead, helper maps, pending temporary payloads, backend output bytes or all
semantic operations. Source strings and an AST already exist before admission.
Empty programs contain zero counted nodes; an empty main still retains its name.

## Decision boundary

[AGENTS.md](../../AGENTS.md) requires: “Document and pause before fundamental
syntax, memory-model, type-semantics or compatibility decisions.” Default adoption
rejects some previously accepted valid source units. The concrete mechanisms
were implemented and tested before review; the user explicitly approved these
defaults. Package cumulative policy remains a separate decision.

## Verification

Tests cover exact/overflow/zero budgets, UTF-8, metadata and empty functions,
wide AST admission, ordinary semantic rejection, and every instruction cutoff
in a branching/loop/short-circuit/widening/record/array fixture. Successful bounded
lowering equals the original IR byte-for-byte in its structured representation;
errors do not corrupt branch patching or leak state into later invocations.
Source fuzzing also exercises the checked bounded path without executing programs.
<a id="0038-package-compilation-budgets"></a>

## Cumulative package compilation budgets

Status: **Accepted and implemented.** User approved the graph defaults.

## Implemented

`packages::compile_with_compilation_limits(root, PackageCompilationLimits)` adds
cumulative syntax, interface and final linked IR accounting. Existing graph
resolution/manifest/source defaults still apply. Ordinary package APIs and their
CLI callers enforce the approved compilation ceilings below; the explicit API
honors caller-selected compilation quotas without a second hidden default check.

- `max_ast_nodes`: the G12 implementation contract node definition, summed over unique canonical
  package entry ASTs, including root. Checked after each parse, before retaining
  that unit and before semantic cloning. Aliases to one canonical dependency do
  not count its source twice. Exhaustion reports E3020 in the excess unit.
- `max_interface_nodes`: cumulative metadata materializations. A normalized
  function signature and each parameter count one; this includes exported
  signature validation and every import occurrence, even repeated imports.
  Exported-record cache entries and fields, consumer record attachments and
  generated imported-type aliases count one each. Attached records deduplicate
  by canonical identity within a consumer; aliases deduplicate by spelling.
  Nodes are charged before the corresponding metadata clone/normalization.
  Exhaustion reports E3023. Consumer-side copies of imported records use the
  import statement's location, preserving source-file/range provenance.
- `lowering`: one shared instruction/string budget across all packages. Function
  names, call targets and record identities are rewritten during emission, before
  charging and retention. Final qualified names count at their linked UTF-8
  lengths. Names/parameters of empty functions count; numeric jump patching does
  not add payload. E3021/E3022 returns no successful partial linked program.

Signature normalization now copies metadata directly instead of cloning a full
function body and clearing it for each import. Shared lowering still uses the
consumer's normalized imported types for widening and inference. No Sovra package
code executes during compilation.

## Approved graph defaults

- **1,000,000 cumulative source AST nodes**.
- **250,000 cumulative interface metadata nodes**.
- **4,000,000 linked IR instructions**.
- **256 MiB retained linked IR string payload**.

These apply to executable package compilation, including package check,
run/build/test paths using that compiler, not the partial application scanner.
They are graph limits, independent of the standalone source-unit ceilings.
The existing 64 MiB canonical entry-source total, per-file frontend ceilings,
manifest/edge budgets and 1,024-package cap remain separate.

## Evidence and boundaries

Local profiles without program execution:

| Graph | Packages | AST nodes | Interface nodes | IR instructions | IR strings |
| --- | ---: | ---: | ---: | ---: | ---: |
| examples/local-packages/app | 2 | 63 | 18 | 45 | 409 bytes |
| examples/local-packages/utilities | 1 | 33 | 7 | 21 | 190 bytes |

These small examples do not establish production-scale performance or safe
process-memory/CPU bounds. Profiles are retained in target/fuzz-evidence/.
Tests independently sum final linked payloads and reject every smaller instruction
and string allowance. They cover exact/overflow/zero budgets, two aliases to one
canonical dependency, record attachment/cache copies, import-source ranges,
ordinary semantic errors, empty entry names and successful execution parity.
The existing full suite exercises package float/record/private-function behavior.

ASTs are already parsed when admitted. Interface nodes do not bound interface
string bytes, repeated type resolution or internal temporary signature objects.
Source/prepared/typed AST copies, helper maps, allocator overhead, temporary
payloads, backend serialization and runtime execution remain outside the IR
payload ceiling. These are component quotas, not a compiler-wide memory budget.

## Decision boundary

[AGENTS.md](../../AGENTS.md) requires: “Document and pause before fundamental
syntax, memory-model, type-semantics or compatibility decisions.” Enabling the
approved defaults rejects some previously accepted valid graphs. The opt-in
implementation was complete and tested before review; the user explicitly
approved default activation. compile, compile_with_source_limit and
compile_with_graph_limits all retain the approved compilation defaults. Package
test compilation uses the same default root compiler as package check/run/build.
<a id="0039-interface-string-materialization"></a>

## Cumulative interface string materialization

Status: **Accepted and implemented.** User approved the 128 MiB default.

## Implemented

`packages::compile_with_interface_string_limit(root, max_bytes)` checks cumulative
UTF-8 payload bytes before retaining interface string copies. Existing source,
manifest, AST, interface-node and linked IR defaults still apply. Ordinary package
APIs and their executable CLI callers enforce the approved byte ceiling below.

One budget spans all canonical packages in a compilation. Count each owned
occurrence when materializing:

- Normalized imported/export-validated signature names, parameter names and
  present canonical parameter/return annotations. Function bodies are excluded.
- Canonical exported-record cache names, field names and normalized field types.
- Record attachments to consumers: record names and all field names/types.
- Generated type-alias AST names and canonical targets, on first spelling only.
- Qualified visible-signature labels and their copies into the signature-reference
  vector. Overwritten/repeated imports consume their materialization allowance
  again; only the final visible labels are copied into that vector.

Canonical names count their actual UTF-8 length, including generated package
prefixes. Long aliases that normalize to Int count the three copied bytes of
Int, rather than the annotation spelling. A byte is not refunded when temporary
validation output or overwritten metadata is dropped. Empty text consumes zero.
An empty metadata interface can compile with a zero allowance.

E3024 rejects exhaustion with no successful partial linked program. Import
normalization failures caused by this quota point to the consuming import;
ordinary type errors retain owner-source context. Exported-cache copies of
attached records also point to their import, rather than foreign declaration
offsets paired with the consumer's file.

Signature normalization builds parameter metadata directly, avoiding a clone
of source annotation strings before canonical replacement. Exported-record
normalization now copies fields directly and no longer constructs an intermediate
synthetic function signature. Type resolution rules and successful IR remain.
Public PackageCompilationLimits and existing API signatures are preserved.

## Approved default

**128 MiB cumulative interface string payload per executable package graph.**
Ordinary executable package compiler APIs and check/run/build/test paths using
them enforce it. compile_with_compilation_limits, compile_with_source_limit and
compile_with_graph_limits retain this default. The explicit byte-limit API honors
caller-selected allowances, with existing non-string defaults retained.

Measured without executing source:

| Graph | Interface string materialization |
| --- | ---: |
| examples/local-packages/app | 464 bytes |
| examples/local-packages/utilities | 117 bytes |

These small fixtures do not demonstrate production-scale performance or a safe
process memory ceiling. Profiles are retained in target/fuzz-evidence/.

## Verification and boundaries

Tests independently sum a two-alias record/signature graph and reject every
smaller byte allowance. They cover exact/zero limits, repeated imports, generated
canonical names, long annotation aliases, correct file/range attribution,
invocation independence, UTF-8 byte accounting and usize overflow prevention.
The full suite retains package execution, widening and semantic rejection checks.

This quota counts interface payload materialization, not all resident memory.
It excludes parsed/prepared/typed AST and semantic-stage copies, type-resolution
temporaries, lookup/target/record-identity maps, allocator capacity/overhead,
source-local names, IR strings, backend output and runtime data. A formatted alias
or canonical-resolution temporary may already exist before its copy is charged.
The compiler still has no complete memory/CPU budget or execution isolation.

## Decision boundary

[AGENTS.md](../../AGENTS.md) requires: “Document and pause before fundamental
syntax, memory-model, type-semantics or compatibility decisions.” Enabling a new
default rejects previously accepted valid graphs. The concrete mechanism was
implemented and tested before review; the user explicitly approved activation.
Default-boundary tests admit exactly 128 MiB, reject overflow through all ordinary
package APIs and five CLI paths, and accept a larger explicit byte allowance.