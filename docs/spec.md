# Sovra specification

## Source formatting checkpoint (2026-10-21)

Accepted G10 implementation contract adds `svr fmt [--check | --write] [--] SOURCE.svr` for
standalone executable syntax. It preserves tokens, comments and AST structure
without semantic checking or execution. Writes are enabled on Windows only;
imports/application syntax and other-host write qualification remain deferred.
This tool convention does not change the language grammar. See
[formatter reference](reference/formatter.md) for limits and exit rules.

## Parser diagnostic recovery

Unexpected tokens between executable declarations report E2000 at the first
unexpected token of each invalid run. Recovery resumes at the next declaration
or the current module's closing brace. Recovery changes diagnostic presentation,
not accepted grammar: any parser error rejects the entire compilation. Later
independent errors retain their original source ranges; diagnostic counts are
not a per-token compatibility contract.

Nested `if`/`else` and `while` bodies also recover failed statements within
their current block, retaining its closing brace. Statement recovery stops after
a semicolon or before a subsequent `let`, `return`, `if` or `while` keyword.
It always makes progress on an unrecognized token; recovered AST fragments are
never executable when parser diagnostics exist.

Indexed-statement assignment probing must not reparse an expression after it has
already reported a syntax error. Malformed index expressions retain their original
E2001/E2005 locations without duplicate fallback diagnostics. Clean probes still
distinguish indexed reads from assignments using the existing grammar.

## Host-native executable builds

Accepted G18 implementation contract adds `svr build --emit exe --output PATH SOURCE_OR_PACKAGE`.
It uses existing checked source/package IR and the Rust interpreter without
changing syntax, type identity, value semantics or host API contracts. Output
is required, existing destinations are refused, and Windows paths end in `.exe`.
The installed version-matched runtime snapshot is validated before offline
Cargo linking. Rust/Cargo and a compatible host linker are developer requirements.
This first slice supports the host and preserves IR/JS stdout behavior; see
[native builds](course/native-builds.md) for errors, limits and verification.

## Status

Opt-in M12 body inspection accepts `let mut` and direct local reassignment
using existing executable syntax. It keeps the binding's validated type,
supports recursive array Int-to-Float widening, and reports E4140 for an
immutable, missing, unresolved or incompatible assignment target. Directly
named mutable array indexed writes also validate Int indices and element types;
E4141 reports invalid indexed assignments. Nested indexed writes remain
unsupported. This inspection does not run
application bodies.

Array literals with known incompatible element types report E4143 at the
literal range. Indexed reads with a known non-array receiver or non-Int index
report E4142 at the indexed expression range. These diagnostics supplement
unresolved local evidence; an invalid expression never becomes a validated type.

Opt-in JSON inspection now includes additive type descriptors for locals,
ordinary call results/arguments and member-call arguments. Scalars expose their
canonical name; records expose opaque nominal identity; unresolved evidence is
null. Existing scalar fields retain their schema-one meaning. See
[check JSON](reference/check-json.md) for the descriptor contract.

Application checking now supports file-local nominal record contracts under
`check --service-calls`. Existing `struct` declarations and aliases to records
resolve in service/function signatures and local annotations. Field declarations
reuse executable validation (E3008 duplicates; E3017 unknown types). Identity
includes the canonical declaring source file and record name; identical layouts
never establish compatibility. Service results can retain these identities through
ordinary calls and inferred locals. Exported ordinary functions exposing private
record types fail with E4116. Field reads on records declared in the current file
now propagate validated scalar or nested nominal types, including through aliases.
E4138 rejects missing fields or unavailable field metadata on known receivers;
calling a record field fails with E4133. File-local construction uses
`Point { x: 1, y: 2 }`, including aliases and nested values. E4139 rejects unknown
types, missing/duplicate/unknown fields or incompatible/unresolved field values.
Int-to-Float field widening is accepted; only structurally valid constructors
propagate nominal types. Use parentheses around record expressions in conditions;
bare `if flag {}` retains its existing meaning. `export struct` now exposes field
metadata for records carried by direct imported services. Nested exported records
retain declaring-file types; private records stay opaque in consumers. E4116
rejects exported fields exposing private record types, including through aliases.
This does not preclude future explicit field visibility. Direct application imports
now expose exported record names as paths such as `app::shapes::Point` in local
annotations, ordinary function parameters/returns and constructors. Private types,
type aliases and transitive imports do not introduce such names. Duplicate imports
are idempotent and constructor results preserve declaring-file identity. Imported
types in service parameters/returns now resolve under the same direct-import rule.
Returned values carry exported field metadata without re-exporting type names.
Direct imported records now also resolve in alias targets and record field
declarations through a shared module type pass. Aliases preserve the imported
nominal identity; exported nested field metadata can travel through dependency
chains without re-exporting source names. Invalid or partially inspected exporters
provide no usable interface. Cross-file type-dependent cycles that cannot resolve
without placeholders remain unsupported and report E3017. Ordinary exported
functions now accept and return public record identities, including aliases to
directly imported records. Returned values carry public field metadata without
re-exporting source type names. E4116 still rejects private record exposure, and
those interfaces are not selectable by consumers. Record mutation remains unfinished;
executable package record semantics are unchanged.
See [application record contracts](course/application-record-contracts.md).

Library/package boundaries are audited in
[LIBRARY_ECOSYSTEM_ASSESSMENT.md](LIBRARY_ECOSYSTEM_ASSESSMENT.md). Executable
inline modules are distinct from partial project-file imports and local package
dependencies. G12 implementation contract is accepted. `project::packages::resolve` validates local
graphs and `project::packages::compile` checks and links their entry files.
Dependency sections use
`[dependencies.alias]` with a quoted `path`, relative to the declaring manifest.
This API validates the graph, not source code. It rejects cycles (E4111), more
than 1024 nodes (E4112), canonical manifest/entry escapes (E4113), and missing or
invalid local paths (E4110), retaining existing manifest diagnostic codes.
`use alias::module;` in package entry source imports an inline module from a direct
dependency; calls use `alias::module::function`. Imports are top-level and require
a semicolon. Only exported functions and records are visible externally; private helpers and
top-level names resolve in their owning package. Duplicate identical imports are
deduplicated. Every loaded entry body is checked before linked IR is returned.
Only the root's `main` is the runtime entry point. Internal linked names are not
source syntax or stable package identities. Relocation preserves emitted IR for
the same dependency graph and sources.

Imported scalar aliases are resolved in the declaring package before signatures
enter consumer analysis or lowering. A consumer's same-named alias cannot change
a library parameter or return type. Unresolved library names retain E3017 at
the library annotation. Under accepted G12 implementation contract, `export struct Point { x: Float }`
exposes a nominal record from its declaring module. Consumers use
`alias::module::Point` in annotations and constructors after importing that module.
Unexported records remain private across packages. E4116 rejects private records
in exported function signatures or exported record fields at the library annotation.
Record identity includes the canonical package, module and declaration: identical
names/layouts in different packages never imply structural equivalence. Multiple
aliases and diamond dependency paths to the same declaration preserve its identity.
Scalar aliases and aliases to exported records resolve in their owning package.
Constructing through a record type alias retains the underlying declaration's
runtime identity and displayed name, including alias chains and nested equality.

All fields of an exported record are externally readable and constructible for
this milestone; constructors must provide every field exactly once with compatible
values. This does not add field mutation and does not preclude explicit field
visibility or encapsulation in a future milestone, subject to compatibility design.
Imports do not expose bare type names, private declarations or transitive dependency
aliases. Nested public field types retain identity and field metadata even when
their defining dependency has no direct source spelling in the consumer.
Exported type aliases, re-exports and recursive-type support are not added.
Module-local records and aliases now resolve in their declaring module. Separate
modules may reuse a type name; `a::Point` and `b::Point` retain different nominal
identities. Bare module type names are not visible in root or sibling scopes.
Within a module, its local declaration takes precedence over a root declaration;
otherwise existing root-type references remain available. Existing qualified
same-file record/alias access is preserved. Package consumers still require
explicit exported records and direct imports; this adds no exported alias syntax.

Semantic analysis retains qualified type references in `TypedProgram.program`
without mutating the caller's parsed AST or changing source spans. Alias resolution
uses an iterative, cached walk in sorted name order; cycles and unknown targets
remain E3017. Resolved scalar alias targets are retained for lowering and package
interfaces, avoiding repeated long-chain traversal. A chain of aliases is not a
nested expression and does not consume the structural expression-depth budget.

Explicit imported Float return signatures are retained during lowering, including
inferred mutable locals and inferred array elements. Compatible Int assignments
and array construction values therefore widen just as for local Float-returning
functions, including imported aliases that resolve to Float. Qualified record
constructors also widen compatible Int values in Float fields in both engines.
Lowering retains record field, function result and array element facts through
inferred bindings. Float fields reached through nested records, calls or array
indexing retain widening on reassignment. Mixed arrays infer Float from every
element, and copied array bindings retain their element type for indexed writes.
Replacing a Float array with a compatible Int array widens its numeric elements,
including nested array values and replacement rows. The conversion preserves
shape, accepts empty arrays, and does not change the source Int binding.
Compound-copy and equality semantics are now settled by approved G08 implementation contract;
numeric array widening still preserves the source binding's value.

CLI `check` on a directory with dependency sections invokes this executable
pipeline. `run` and `build` also accept package directories. Directory checks
without dependency sections retain the partial application scanner; the Rust
`project::check_project` API remains that scanner and still rejects dependency
sections. Source-file commands do not implicitly search for package manifests.
No registry, lockfile, multi-file module loading or application runtime is implied.

M11 completes the initial compiler roadmap: Sovra can lex, parse, validate,
lower to explicit IR, interpret, inspect IR, and emit a portable JavaScript
backend.

The release target is production readiness; these implemented slices do not
establish it. See [production acceptance gates](PRODUCTION_READINESS.md).
Both execution engines reject incorrect argument counts at user-function entry,
including direct public-IR execution, before parameter setup.
Generated JavaScript rejects missing named values and stack underflow on store,
widening, binary operations, calls and pops with interpreter-compatible errors.
Empty-stack returns still produce Unit. This is not full IR verification.
Builtin calls enforce registry argument counts in both engines; `std::len`
rejects non-String values rather than coercing them. The interpreter checks call
stack availability before allocating argument storage, including for malformed IR.
Numeric literals supplied through public IR use Rust i64/f64 parsing in both
engines. JavaScript emission normalizes accepted values and preserves invalid
literal failures at execution time. This does not expand source literal syntax.
G13 implementation contract now defines shared Float text rendering for both engines.
For public IR binary operations, JavaScript rejects incompatible runtime kinds
instead of coercing strings, booleans or Unit into arithmetic/ordered comparisons.
Mixed numeric widening, string concatenation/ordering, value equality and
division-by-zero error precedence follow the interpreter. Source type checks
continue to restrict which expressions may reach IR through normal compilation.
Public IR execution rejects duplicate function names and duplicate parameters
before entry execution, including declarations in unused functions. Both engines
share declaration validation; JavaScript emission preserves its String-returning
API by emitting a program that throws the same error. This removes ambiguous
first/last-declaration selection without changing valid source-language behavior.
JavaScript parameter identifiers are generated by position, preserving distinct
public-IR parameter names as escaped runtime keys without lossy sanitization.
This does not expand the source language's ASCII identifier grammar.
Function lookup errors also escape the original IR name when emitting JavaScript;
quotes, backslashes, newlines and Unicode remain data rather than generated code.

## Toolchain contract

Accepted G05 implementation contract implements `svr doctor [--format human|json]
[--target interpreter|js|exe|desktop]`. It reports actual executable identity,
an in-memory compiler self-test, installed integrity and target prerequisites.
Default interpreter mode tolerates missing optional tools. Exit 0 means required
checks pass; 1 means a required failure; 2 means malformed invocation. It performs
no repairs or user-program execution. See [doctor JSON](reference/doctor-json.md)
for the approved schema, limits and distinction from actual native-build evidence.

* The package is named `sovra`; its canonical binary is `svr`.
* The compiler, runtime, and core tooling are implemented in Rust.
* `svr --version` prints `svr <package-version>` and exits successfully.
* `svr --help` documents options and planned commands.
* `run` compiles programs through semantic analysis, IR lowering, and
  interpreter execution.
* `build` compiles programs through semantic analysis and emits human-readable
  IR by default.
* `build --emit js` emits portable JavaScript generated from the lowered IR.
* `check <source.svr>` validates a source file through parsing and semantic
  analysis without executing it.
* `check <project-directory>` validates the project manifest, required
  metadata, runtime target, entry path, source-file discovery, external
  service binding consistency, app routes, page bindings, auth wiring, data
  model references, and scheduled task targets.
* `check --format json <source.svr|project-directory>` emits a versioned JSON
  report for validation/I/O outcomes. Human output remains the default. See
  [the JSON report contract](reference/check-json.md) for schema and usage errors.
* `new`, interpreter-backed `test`, `doctor` and standalone `fmt` are implemented
  within their documented scopes. `init`, `repl`, `install`, `update` and `doc`
  remain reserved and report that they are not implemented.
* Unknown commands are rejected with a non-zero status and a help hint.

## M1 lexical contract

The lexer recognizes keywords, ASCII identifiers, decimal integer and floating
point literals, quoted strings with common escapes, punctuation, operators,
whitespace, and `//` line comments. Every token carries a byte span and
zero-based line and column. Invalid characters and malformed strings produce
structured error diagnostics.

The lexer lives in [`src/compiler/lexer.rs`](../src/compiler/lexer.rs).

## M2 grammar contract

M2 parses function declarations, parameter names with optional annotations,
optional return types, blocks, `let` bindings, `return` statements, literals,
identifiers, function calls, module-qualified names, and binary expressions with
conventional precedence. Binary precedence from lowest to highest is `||`,
`&&`, comparisons, `+`/`-`, then `*`/`/`; operators at one level associate
left-to-right. Statement semicolons are optional before a closing block.

A missing parameter annotation is retained in the AST for a semantic diagnostic;
every valid function parameter requires an explicit type under G08 implementation contract.

The public `Parser::parse_tokens` API requires exactly one EOF token at the end
of the stream. Empty streams and missing, embedded or repeated EOF markers
produce `E2006`; an EOF-only stream parses as an empty program. Source parsing
continues to obtain its EOF marker from the lexer.

Rust callers may opt into `compiler::resources::FrontendLimits` through
`Lexer::tokenize_with_limits` and `Parser::parse_source_with_limits`. Source-byte
and non-EOF token exhaustion return E1003. Lexer/parser diagnostic caps include
a terminal exhaustion notice (E1003/E2008); zero diagnostic capacity is treated
as one so failure is never hidden. Exhaustion returns an error, not a partially
checked successful program. These APIs do not bound file reads, semantic checking
or package totals. Normal lexer/parser entry points now use approved defaults:
16 MiB/source, 1,000,000 non-EOF tokens and 256 diagnostics per frontend stage.
CLI executable source reads (including test/package entries) read at most the
byte ceiling plus one detection byte. The formatter retains its stricter 1 MiB
input limit. Inputs exceeding these ceilings may now be rejected; explicit Rust
with-limits APIs remain available. Scanner-only project checks do not imply the
same end-to-end bounds. See accepted G07 implementation contract.

Rust hosts may compile local dependency packages with
`project::packages::compile_with_source_limit(root, max_source_bytes)`. This adds
an aggregate UTF-8 entry-source budget, including the root and counting each
canonical package once. Reads stop within the remaining allowance plus one
detection byte and retain the per-file ceiling. Exhaustion reports E1003 with
the offending file and returns no linked program. Ordinary package compilation
uses the approved 64 MiB aggregate default, including through package command and
language-test paths. This API does not bound manifests, graph edges, semantic work
or IR expansion; trusted Rust hosts may select explicit aggregate policies.

Rust hosts can additionally select `compiler::resources::PackageGraphLimits`
through `packages::resolve_with_limits` or `packages::compile_with_graph_limits`.
Per-manifest and total UTF-8 byte budgets constrain reads before parsing; total
dependency alias edges are checked before resolving the next target. Manifest
bytes count once per canonical package, while separate aliases count separately
as edges. Exhaustion returns E4112 with the manifest identity (and the header
range for an edge failure), never a partial successful graph or program. IO,
cycle and containment diagnostics retain existing codes. Normal graph loading
uses approved defaults of 1 MiB per manifest, 8 MiB total canonical manifests
and 8,192 alias edges. Initial classification and ordinary project manifest reads
also use the per-file cap. Explicit Rust graph-limit APIs remain available;
see accepted G12 implementation contract. These are input budgets, not a full CPU/memory quota.

Manifest syntax inspection and executable semantic analysis also cap their own
error collections at 256 entries, including the final limit notice. E4018 marks
manifest exhaustion and E3019 marks semantic exhaustion at the stopping error's
original range. Remaining validation is skipped where the exhausted stage can
return safely; a partial result never becomes a successful checked program.
Initial project classification returns malformed-manifest diagnostics directly.
Existing error codes remain on earlier entries. This bounds retained report
entries, not message bytes, every project-helper diagnostic collection, valid-input
semantic work or total IR allocation. Valid-program acceptance is unchanged.

Guarded compiler diagnostic paths retain at most 4,096 UTF-8 bytes per message,
including a visible `[message truncated]` suffix when text is clipped. Clipping
preserves UTF-8, severity, diagnostic code, full source range and owning file.
Oversized backing buffers are replaced so a short message cannot retain a large
allocation. This covers capped semantic/manifest reports and common lexer/parser,
project/package and test-configuration emitters; the public raw Diagnostics API
and manually constructed records are unchanged. The ceiling excludes file identity,
JSON escaping, runtime output and transient formatting allocations. It is not a
total process-memory limit and does not constrain valid identifier lengths.

Semantic diagnostics format their messages directly into a 4 KiB text buffer.
On exhaustion, the writer stops standard Display/Debug production and retains
the same UTF-8 prefix and truncation suffix as the guarded message clipping.
Codes, ranges, owning files and accepted-source rules remain unchanged. Eager
argument construction (including qualified-name lookup strings), other emitters'
formatting and custom formatter internals remain outside this buffer guarantee.
The main project/manifest and executable package emitters use the same bounded
formatter for direct formatted diagnostics. Cycle paths stream in their existing
order without a joined temporary; route/page path validation returns borrowed
formatting context instead of a full intermediate error string. Retained text,
diagnostic codes, locations and schema are unchanged. Other emitters and eagerly
constructed lookup/metadata values remain outside this text-buffer guarantee.
CLI check I/O and language-test configuration/discovery emitters also format
directly into this buffer. JSON path identity, null I/O locations and full test
declaration ranges remain unchanged. Raw application inspection/error-string
APIs retain their existing contracts; this does not add scanner-wide limits.

Human diagnostic/error lines generated by the main CLI render C0 (U+0000–001F),
DEL and C1 (U+007F–009F) as printable uppercase `\u{XXXX}` escapes, matching
`std::escape_terminal`. This includes embedded newlines, carriage returns and
ESC in messages, source-file labels and CLI arguments. Ordinary Unicode and
literal backslashes remain unchanged. Diagnostic codes/ranges, decoded JSON,
emitted code and intentional program output are unchanged. The existing 4 KiB
limit applies to retained messages before human escaping; it is not a limit on
escaped output length. The escape layer formats incrementally without allocating
a full escaped message or an owned source-file prefix.
Delegated formatter/doctor diagnostic fields use the streaming escape policy
without altering help/report line layout. Shared check/test/doctor JSON string
encoding escapes DEL/C1 as standard `\uXXXX` sequences in addition to C0; decoded
targets, messages, file identities and other string values retain their original
scalars. Schema version remains 1. Ordinary Unicode and generated code are not
changed by this report-encoding policy.

`project::check_project_with_scan_limits(root, ProjectScanLimits)` adds explicit
primary-scanner discovery/read quotas: per-source/aggregate UTF-8 bytes, source
path count, scheduled directories (including root), and yielded directory entries
(including non-source entries). E4150 rejects exhaustion without partial successful
project output. Limited reads stop on I/O/UTF-8 failure (E4009) rather than reusing
their byte allowance; source aliases count per read. Approved defaults are
16 MiB/source, 64 MiB total, 4,096 source paths, 4,096 scheduled directories and
100,000 yielded directory entries, enforced by ordinary primary project checking
and its CLI callers (G07 implementation contract). Explicit callers retain their own allowances.
Optional body/service inspection,
aggregate diagnostics and metadata allocations remain separate work.

Caller-selected source-unit admission/emission budgets are available through
`resources::check_ast_budget`, `SemanticAnalyzer::analyze_with_node_limit`,
`ir::lower_with_limits` and checked `ir::lower_program_with_limits`. AST admission
uses borrowed iterator frames before semantic cloning and reports E3020. Retained
IR emission charges instructions and owned UTF-8 string payloads across functions
and reports E3021/E3022 on exhaustion, returning no partial successful program.
Function/parameter names count even without instructions; numeric jump patches
do not consume new payload. Approved standalone defaults admit 250,000 AST nodes,
1,000,000 retained IR instructions and 64 MiB of retained IR string payload.
`SemanticAnalyzer::analyze` and source `check` enforce AST admission;
`ir::lower_program` and standalone run/build/test also enforce emission limits.
Explicit budget APIs remain caller-selected; trusted raw `ir::lower` and package
linking do not acquire these source-unit emission defaults.
These budgets do not bound initial parsing, helper/temporary allocations,
repeated semantic passes or serialized backend output. See accepted G12 implementation contract.

`packages::compile_with_compilation_limits` accepts `PackageCompilationLimits`
for cumulative canonical-source AST admission, interface metadata materializations
and linked IR emission. Source nodes count once per canonical package; imported
signatures/parameters, record cache/attachment fields and generated aliases count
per materialization. E3023 reports interface-node exhaustion; E3020/E3021/E3022
retain their AST/instruction/string meanings. Final linked function/call/record
names are charged at their qualified UTF-8 lengths before emission retention.
No partial linked program succeeds. Approved package defaults admit 1,000,000
cumulative source AST nodes, 250,000 interface metadata nodes, 4,000,000 linked
instructions and 256 MiB retained linked IR string payload. Ordinary compile,
source-limit and graph-limit APIs, plus package check/run/build/test paths using
the executable compiler, enforce these defaults; explicit compilation limits
remain caller-selected. See accepted G12 implementation contract. Interface string bytes, parsing
allocations, semantic repetitions, helper/temporary storage and backend output
are excluded.

`packages::compile_with_interface_string_limit(root, max_bytes)` additionally
charges cumulative interface UTF-8 payload copies before retention, reporting
E3024 without partial linked success. Signature names/parameters/canonical type
annotations, exported/attached records, generated type aliases and qualified
visible-signature labels/reference labels count per materialization. Repeated
imports count again; dropped validation metadata does not refund bytes.
Ordinary package compilation enforces the approved 128 MiB cumulative allowance;
the explicit byte-limit API honors the caller's selected allowance (G12 implementation contract).
Semantic-stage AST copies, helper maps, allocator overhead and type-resolution
temporaries remain outside this payload quota.

Executable package interface normalization builds an immutable type registry for
each prepared canonical package and reuses it for exports and consumer imports.
Registries are scoped to that compilation, and imported types retain their
owner's meaning. This reuse does not discount interface node/string copies or
change source acceptance, diagnostic codes or linked IR.

Lowering propagates Float alias facts and record-field widening metadata through
a reverse-dependency worklist. Record aliases share immutable compiler metadata;
this is an implementation detail and does not change Sovra value/alias semantics.
Lowering also resolves canonical alias names once per invocation, sharing terminal
strings. Checked source retains the same record identities, widening and alias
cycle rejection; no cache persists across compilations.
Inferred record facts share immutable identity strings within one lowering
invocation. This compiler metadata optimization does not change runtime record
copying, emitted identities or per-occurrence IR payload charges.

Under accepted G07 implementation contract, source compilation permits at most 128 nested open
parentheses, square brackets and braces (each counted independently), and
expression-tree depth 128. Brace accounting includes function/module bodies and
record literals. A leaf has depth one; binary, call, array, record, field-read and
index nodes add one to their deepest child (including a call's callee). Grouping consumes
parenthesis nesting but does not add an AST node. Thus 128 grouping pairs,
127 nested calls/arrays, or a left-associated chain of 128 leaves are boundary
examples. A top-level function body permits 127 nested `if`/`while` blocks.
Unbraced `else` statements, including `else if` chains, count toward the same
statement depth as nested blocks. Their depth is checked before recursive parsing,
so a long chain cannot bypass the limit by keeping few braces open.
Wide argument lists do not consume extra depth. Excess depth returns one E2007
at the offending delimiter/operator/call token, before constructing an over-deep
tree; no recursive recovery cascade follows. This is a compatibility restriction
on deeply nested input, not a total memory/work budget or a guarantee for
manually constructed public ASTs.
Semantic analysis now checks caller-built AST depth iteratively before recursive
analysis/cloning and reports E3018 at an over-depth expression or block. The
borrowed worklist checks both branch bodies, loop bodies and assignment targets
as well as values; deeply nested statements cannot evade the preflight. This also
protects `ir::lower_program`, which performs analysis. Caller-owned recursive
drop/clone and direct lowering of manually constructed `TypedProgram` values
remain outside that checked-entry guarantee.
Expression lowering itself now uses an explicit worklist, preserving left-to-right
operand/argument evaluation without growing the native stack with expression
depth. Direct `lower` still requires valid typed input; this refactor neither
validates fabricated TypedProgram values nor makes caller-owned AST drop safe.

Application inspection uses the same parentheses/tree ceiling and separately
limits open braces to 128, including the outer body block. Member nodes add one
to receiver depth. Any depth failure rejects the whole file inspection and the
opt-in CLI reports E4096. Comments/strings do not affect delimiter accounting.

## M3-M8 semantic, type, module, and IR contract

The analyzer validates local names, function names, declared return types,
function call arity, parameter types, duplicate declarations, module exports,
and operand compatibility. Logical `&&` and `||` require `Bool` operands and
produce `Bool`; both operators short-circuit, so the right operand is evaluated
only when needed. Successful analysis is followed by lowering to a stack IR containing loads,
stores, operators, branches, calls, returns, and value pops.
Diagnostics use stable `E30xx` codes. Function names and parameters must be
unique, and the `main` entry function takes no arguments and returns `Unit`.
Invalid assignment targets do not suppress checking of the assigned expression.
Invalid computed call targets do not suppress checking of their callee expression
or arguments. Independent errors retain their original source ranges and are
reported once per occurrence; source with any error still cannot run or build.
Record literals check all field values even when the record type is unknown or
a field name repeats. Duplicate fields retain E3008 and unknown records retain
E3004; their independent value diagnostics are no longer skipped. Missing required
fields are reported in alphabetical field-name order for reproducible output.
Entry return validation resolves declared aliases, including alias chains and
qualified names: an alias to `Unit` is valid, while aliases to other primitives
and record return types produce E3010. Unresolved annotations retain E3017.
Module function-name uniqueness applies to private and exported declarations
alike; E3008 identifies the repeated declaration regardless of visibility.

Parsed expressions retain byte ranges and zero-based line/character columns.
Undefined variables and out-of-range literals identify that expression;
invalid operators identify the binary expression. Call-target errors identify
the callee, argument type errors identify the argument, and arity errors identify
the full call. Grouping parentheses are included in the grouped expression's
range. Binding/return contract errors still identify the statement, and
declaration errors identify the declaration. These ranges also appear in JSON
source-check reports without changing diagnostic codes or the report schema.

Calls with excess arguments report E3006 and still check every argument
expression. Errors inside excess arguments retain their own expression spans;
this applies to user functions, builtins and the bare print alias.

Every function parameter must declare its type, for example `value: String`.
This includes unused parameters and every top-level, exported module and
non-exported module function. A missing annotation produces `E3014` at the
parameter name:

```text
parameter `value` requires an explicit type annotation; write `value: Type`
```

Replace the suggested `Type` with the intended type.
Local `let` bindings continue to infer their type from the initializer unless
annotated. An omitted function return type means `Unit`, not return inference.
Requiring parameter annotations rejects previously accepted untyped declarations;
see [G08 implementation contract](design/G08_IMPLEMENTATION_CONTRACTS.md#0002-function-typing), the [function lesson](course/functions.md)
and [executable example](../examples/functions/main.svr).

Primitive types are `Unit`, `Bool`, `Int`, `Float` and `String`. A type alias
has the form `type Name = Target;` and targets a primitive, alias, or struct
type; a declaration like `struct Name { field: Type, ... }` defines a nominal
record. Struct literals must provide
each declared field exactly once with a compatible value. Field reads use
`record.field`, including chained reads. Records can pass through function
parameters, return values and local bindings. Field mutation and first-class
type values are not implemented. Other unknown annotation names produce E3017.
Every function is checked, including unused/private/exported declarations.
Names are case-sensitive; no implicit aliases are introduced. See approved
[G08 implementation contract](design/G08_IMPLEMENTATION_CONTRACTS.md#0004-unresolved-type-annotations). Local inference and default
Unit returns remain. E3017 identifies the exact annotation token, including
its byte range and line/column in JSON reports. Missing annotations still use
the parameter name (E3014). This is not a general typed HIR or complete type
system.

`String + String` produces `String`, including in inferred local bindings and
chained concatenations. Its result must satisfy ordinary parameter, binding
and return type checks; it cannot implicitly satisfy an Int or Float annotation.
See [the string lesson](course/strings.md) and [example](../examples/strings/main.svr).

String ordering is lexicographic by Unicode scalar value, matching UTF-8 byte
ordering for valid strings, in both execution engines. A prefix sorts before
its longer extension. Comparisons are not locale-sensitive and do not normalize
Unicode; composed and decomposed spellings remain distinct.

### Arrays and mutation

Array literals use `[value, ...]`; elements must have compatible types. Mixed
Int/Float elements promote the array element type to Float, with Int values
widened during construction. Indexing uses an `Int` index and reports an
out-of-bounds runtime error. `let name = ...` creates an immutable binding;
`let mut name = ...` permits reassignment.
Indexed assignment is supported for a direct mutable array binding, for example
`values[0] = 42`. Assigning through an immutable binding reports E3011; nested
indexed assignment such as `values[0][1] = 42` is not supported and reports
E3003. The interpreter and JavaScript backend both validate index type and
bounds.

Empty nested literals contribute unknown element slots during inference. Later
compatible rows refine those slots; a leading empty row must not hide a known
element type or allow a later incompatible row. Thus `[[], [1], ["bad"]]`
reports E3007. `[[], [2.0]]` retains its Float row element type for subsequent
compatible assignments and numeric operations. Lowering preserves these facts
through deeper arrays and inferred/copied bindings without changing source values.
This refinement does not introduce a new common-type, nominal-equivalence or
array-annotation rule; existing compatibility checks still decide acceptance.

Structural array annotations use `[T]`, including nested `[[T]]`, in parameters,
returns, local annotations, type aliases and record fields. For example,
`fn echo(items: [Int]) -> [Int] { return items; }`. Element types must resolve;
`[]` is an expression literal, not a type. Array element records retain nominal
identity and public interfaces cannot expose private element types. Explicit
expected types admit empty literals and preserve existing recursive Int-to-Float
conversion at parameter, initialization, return and record-field boundaries.

Array type syntax and expanded aliases allow at most 127 array wrappers plus a
leaf (128 structural levels). Alias cycles or excess expansion fail before checked
execution. Written wrappers count against AST admission; normalized interface
copies count against package interface admission, alongside string/evidence limits.
No general generic parameter, shared reference or resizing rule is introduced.

`std::array_len(values) -> Int` accepts an array of any element type and returns
its element count, including zero for an empty array. Nonarrays are semantic
errors and also fail runtime guards when presented through raw IR. `std::len`
continues to accept String and measure UTF-8 bytes. Internal builtin metadata
`Array` is not a source type. See the [approved G13 contract](design/G13_COLLECTIONS_AND_DATA.md)
and [typed-array package example](../examples/typed-array-packages/README.md).

Arrays and records have value semantics: reading a binding, assigning a value,
passing an argument and returning a value transfer a logical snapshot. Changing
an indexed element of a mutable array does not change a prior binding or the
caller's argument. Array `==`/`!=` compare length and elements recursively;
record equality requires the same nominal declaration and equal fields by name,
regardless of constructor order. Same-shaped records from different packages
are distinct. Primitive numeric, Boolean, String and Unit equality retain their
existing rules. See [G08 implementation contract](design/G08_IMPLEMENTATION_CONTRACTS.md#0012-compound-value-semantics) and the
[array lesson](course/arrays.md). Resource handles and shared references are not
introduced by this rule.

Parameter and body checks apply to every function, including exported and
non-exported module functions that are never called. Each function has its own
local scope. Only top-level `main` has entry-signature restrictions; a module
function named `main` is an ordinary function.
Every path through a function declared to return a non-Unit type must reach an
explicit `return`; possible fallthrough produces `E3013`. An `if` is considered
complete only when it has an `else` and both branches guarantee a return;
nested conditionals follow the same rule. A `while` body is not considered
guaranteed to execute, even when its condition is a literal, so a return inside
a loop does not by itself satisfy the function's return requirement. An
expression statement is not an implicit return. Unit functions may fall
through.

`if` and `while` conditions require `Bool`. Logical expressions also require
Boolean operands; for example, `ready && authorized` evaluates
`authorized` only when `ready` is true, while `fallback || load()` calls
`load` only when `fallback` is false. The operands are checked statically even
when runtime short-circuiting makes the right side unreachable.
Bindings declared inside an `if` branch or `while` body are local to that block.
They may shadow an outer binding without changing it; assignments to an outer
mutable binding remain visible after the branch or loop.

In the current subset, calls resolve top-level functions by bare name and
exported module functions by `module::function`, including from inside that
module. Under G12 implementation contract, private functions are callable by qualified name only
within their declaring module. External access produces E3004. All module
functions are lowered; source checking enforces visibility. Bare names retain
top-level/builtin lookup; implicit module-local lookup remains unsupported.
See [the module lesson](course/modules.md) and
[executable example](../examples/modules/main.svr).

Functions are not first-class values in this subset. A resolved qualified name
such as `std::len` or `math::add` used without a call produces E3015 at that name;
write a call with parentheses and the required arguments. It does not represent
the function's return value. Unresolved qualified names still produce E3004.

## M5 runtime contract

### Process input (G13 implementation contract Stage 1)

`svr run <source.svr|package-directory> -- <argument>...` passes only arguments
after the delimiter to the running program. `std::arg_count() -> Int` reports the
count and `std::arg(index: Int) -> String` returns a zero-based argument; a
negative or out-of-range index is a runtime error. Generated JavaScript accepts
the corresponding arguments after its script path.

`std::read_line() -> std::InputLine` returns the public nominal standard record
with `eof: Bool` and `text: String`. EOF is distinct from an empty input line.
One LF and its preceding CR are removed. Other characters, including U+FEFF at
the start of any line, remain data; a BOM-only line is not empty or EOF. Its
three UTF-8 bytes count toward the byte limit. Invalid UTF-8, read errors and lines
longer than 1,048,576 UTF-8 bytes are runtime errors. The input-line identity is
reserved; a source declaration cannot redefine `std::InputLine`.

`print`, `std::print` and `std::println` write and flush their output line when
called. Output produced before a later runtime error remains visible. The
interpreter's Rust `run` API can still capture output for tests; process execution
uses a streaming host. See [process input](course/process-input.md).

### Process status (G13 implementation contract)

`std::set_exit_code(code: Int) -> Unit` sets the eventual process status without
ending execution. The initial code is 0; the last successful call wins. Valid
codes are 0 through 125 inclusive; an out-of-range value is a runtime error.
`svr run` returns the selected status after normal completion and output
flushing. Generated JavaScript sets Node's eventual exit code after `main`
returns. A later uncaught runtime error still exits unsuccessfully regardless
of the selected code. The public output-only interpreter APIs are unchanged;
an additive status-returning API supports process execution.

### Terminal-safe text (G13 implementation contract)

`std::escape_terminal(text: String) -> String` replaces C0 controls (U+0000 to
U+001F), DEL and C1 controls (U+007F to U+009F) with printable ASCII
`\u{XXXX}` notation. Hexadecimal digits are uppercase with at least four
digits; for example, ESC becomes `\u{001B}`. Other Unicode scalars and literal
backslashes are unchanged. The result is intended for display and is not a
reversible encoding. It does not change `print`, string equality or stored text.
See [terminal output](course/terminal-output.md) for application use.

### Bounded text files (G13 implementation contract)

`std::read_text(path: String) -> std::TextRead` reads at most 16 MiB of UTF-8.
The public nominal result has `ok: Bool`, `text: String`, and `error: String`.
`std::write_text(path: String, text: String) -> std::TextWrite` replaces a text
file through a unique temporary file in the same directory, flushes and syncs
it, then renames it over the destination. Its result has `ok: Bool` and
`error: String`. Both records reserve their `std::` nominal identities. On
success `error` is empty; on failure it is one of `not_found`,
`permission_denied`, `invalid_path`, `invalid_utf8`, `too_large`, or `io`.
Read failure returns empty text. Invalid UTF-8 is never decoded lossily.

Paths use host-native syntax and resolve relative to the process working
directory. Parent directories must already exist. Empty or NUL-containing paths
are invalid. Reads follow host symlinks; writes may replace a symlink path
rather than its target. The API is not a security boundary.
Handled pre-rename failures leave an existing destination intact; atomic
replacement depends on filesystem support and does not promise power-loss
durability. Persistent handles, append, binary I/O and transactions remain
outside this slice. The host-backed runtime provides file operations; the
in-memory `run` test host returns `io` for them unless a caller supplies a host.
On Unix, replacement creates its temporary file with owner read/write mode
`0600`, subject to a more restrictive umask (G13 implementation contract). This intentionally
narrows previously shared files on replacement. On Windows, directory security
controls access; custom file ACL preservation is not guaranteed.

### Conditional text replacement (G13 implementation contract)

`std::write_text_if(path: String, expected_exists: Bool, expected_text: String,
replacement: String) -> std::TextWrite` coordinates cooperating conditional
writers. Both text inputs are bounded to 16 MiB. A missing expected file requires
empty expected text (`invalid_snapshot` otherwise). After exclusive creation of
`<filename>.svr-write-lock` in the canonical existing parent, compare existence
and exact UTF-8 content under that marker, then use the existing atomic replacement.
A mismatch returns `conflict`; an existing marker returns `busy`, without waiting
or retries. Existing symlink/non-regular destinations return `invalid_path`.
Read failures preserve their category and destination bytes. UTF-8 BOM characters
remain part of file contents, including comparisons, in both engines.

The marker is internal coordination metadata, never application data. A call
removes only the marker it created on handled completion/failure. A crash or
cleanup failure can leave a marker; subsequent calls fail closed with `busy`.
Stop all writers and inspect the state before manually removing a retained
marker. No age/PID-based unlocking is performed. A successful committed rename
remains success even if marker removal subsequently fails. This is cooperative
single-file coordination in a private local directory, not power-loss recovery,
rollback, a multi-file transaction, a sandbox, or protection against unconditional
`write_text`, old binaries, external editors, hard-link aliases or hostile path
mutation. Runtime hosts without a conditional-write implementation return `io`.

### Text decoding (G13 implementation contract)

`std::split_once(text: String, delimiter: String) -> std::SplitOnce` splits at
the first exact delimiter and returns the nominal record `found: Bool`,
`before: String`, `after: String`. An absent delimiter returns the original
text in `before` and empty `after`; an empty delimiter matches at the start.
Matching is Unicode-exact without normalization.

`std::lines_unique(text: String) -> Bool` returns true when all LF-separated
lines are distinct. A final LF terminates the last line without adding an
empty line; an empty string has zero lines. An unterminated final line counts
as a line. CR and empty lines are ordinary content, and comparison is exact
without normalization, case folding or trimming (G13 implementation contract).

`std::parse_int(text: String) -> std::ParsedInt` accepts only ASCII signed
decimal text matching `-?(0|[1-9][0-9]*)` within the signed 64-bit `Int` range.
The nominal result has `ok: Bool` and `value: Int`. Failure yields `ok: false`
and zero; `-0` succeeds as zero. Neither function performs I/O. Their result
types reserve their `std::` identities.
See [text files](course/text-files.md) for a runnable example.

### Numeric execution

`Int` uses signed 64-bit values; out-of-range literals produce `E3012` during
semantic checking. Integer arithmetic overflow is a runtime error in every
build profile. Integer division truncates toward zero. `Float` uses binary64.
Float annotations on locals, parameters and returns widen Int values before
use, and mixed Int/Float operators widen the Int operand before evaluation,
including equality and ordering. Large Int values may round when widened;
Int-only arithmetic and comparison remain exact. Division by zero is an error
for both numeric types. No implicit Float-to-Int narrowing is provided.
Aliases resolving to `Float` preserve the same widening at annotated local,
parameter and return boundaries.
Assignments to a mutable Float binding, including one declared through an
alias, widen compatible Int values before storage. In an array inferred as
`[Float]`, compatible Int elements and indexed writes are likewise widened;
any Float element promotes the array element type, including when the first
element is Int. Int values assigned to Float-typed record fields are widened
when the record is constructed.

The IR carries `widen-float` at scalar boundaries and `widen-float-array N` for
numeric leaves beneath N array levels. Array depth must be positive. Both engines
reject stack underflow, non-array intermediate values and nonnumeric leaves;
conversion uses an iterative traversal. The JavaScript backend
uses BigInt for Int and Number for Float and requires a runtime supporting
BigInt and TextEncoder. `std::len` counts UTF-8 bytes in both engines.
Under G13 implementation contract, Float display uses Rust-style shortest decimal text without
exponent notation, preserves negative zero as `-0`, and spells arithmetic
non-finite results `NaN`, `inf` or `-inf` in both engines. `print`,
`std::to_string` and nested array/record display share this rule. The runtime
matrix covers 131 finite literals plus signed-zero and non-finite cases; this
does not establish complete parity for every binary64 value.
See [G08 implementation contract](design/G08_IMPLEMENTATION_CONTRACTS.md#0001-numeric-execution), the
[numeric lesson](course/numbers.md), and [example](../examples/numbers/main.svr).

### Function execution

The interpreter executes `main` and user-defined functions. Function arguments
are bound to parameters in declaration order, return values are passed back to
the caller, and `print` captures one rendered value per call. Integer and
floating-point arithmetic, string concatenation, equality, and ordered
comparisons are supported at runtime. Both execution engines allow at most 256
simultaneously active user-function frames, including `main`; builtin calls do
not add frames. Entering a 257th frame reports a call-depth error naming the
function. Returning or unwinding an error releases the frame, so sequential
calls do not accumulate depth. The interpreter uses an explicit frame stack, so
language call depth does not consume one native Rust stack frame per Sovra call.

## M9 standard-library contract

M9 exposes a stable `std` namespace containing `std::print`, `std::println`,
`std::len`, and `std::to_string`. The legacy bare `print` call remains accepted
as an alias for `std::print` so early examples continue to run.

`std::print` and `std::println` accept any single value and return `Unit`.
`std::len` accepts a `String` and returns `Int`. `std::to_string` accepts any
single value and returns `String`.

Under approved [G08 implementation contract](design/G08_IMPLEMENTATION_CONTRACTS.md#0003-builtin-name-collisions), user declarations
cannot collide with exact builtin callable names. E3016 rejects top-level
`fn print` and exported functions matching registered `std` members. Other
exports in `std`, top-level `len`, and `other::print` remain valid. Private module
functions also receive this collision check under G12 implementation contract; previously accepted
private builtin collisions must be renamed. The bare
`print` call remains a compatibility alias. This rejects previously accepted
colliding declarations; rename those functions to migrate.

The initial standard-library registry is Rust-owned. Future standard-library
modules can be written in Sovra once module loading, packaging, and bootstrap
behavior are stable enough to support that without changing the trusted core.

## M10 IR contract

The current IR is backend-neutral, typed at the literal boundary, and
inspectable through `svr build`.

## M11 backend contract

The initial compiler backend emits portable JavaScript through
`svr build --emit js <source.svr>`. The generated program preserves the current
IR execution model, including stack-based local execution, user-function calls,
standard-library output capture, arithmetic, comparison, short-circuit Boolean
operators and conditional/loop branches, along with runtime division-by-zero
checks. JavaScript execution remains an experimental backend; parity is covered
for the tested subset, not guaranteed for all runtime behavior.

JavaScript string emission escapes quotes, backslashes, control characters and
Unicode line/paragraph separators without changing the decoded value. NUL uses
a fixed-width escape so a following digit cannot turn it into an octal escape.
This backend encoding does not introduce new Sovra source escape sequences.

## M12 project-checker contract

Project checking is a line-based manifest and wiring scan. It does not invoke
the executable parser or semantic analyzer, so a successful project check does
not verify function parameter types or bodies. Use `svr check <source.svr>` for
semantic validation of an executable source file.

Manifest parsing and source-scan diagnostics retain the actual file path and
full-line byte range (excluding LF/CRLF). Human output includes file/line/column,
and JSON reports include the same provenance. Manifest-value errors identify
their assignment. Service, route, page, auth, data, task and policy validation
errors identify the declaration or reference being checked; duplicates identify
the repeated declaration. Missing manifest keys, discovery and I/O errors keep
null JSON locations. This location support does not expand the scanner's
validation scope.

The initial project checker reads `sovra.toml` from a project directory. It
requires `project.name` and `project.entry`, accepts `project.version`,
`runtime.target`, and arbitrary service bindings under `[services]`, and emits
stable `E40xx` diagnostics for malformed or unsupported project metadata.
Manifest service bindings must correspond to `service <name>` declarations in
project source, and app-entry service references must be both declared and
manifest-bound. App entry route declarations must use
`route METHOD "/path" -> target`; methods are limited to common HTTP verbs,
paths must be slash-rooted without whitespace, empty segments, trailing slashes
outside `/`, or invalid `:parameter` names, and targets must resolve to a
function or task symbol. Page route declarations use `page "/path" -> target`
with the same path rules and must resolve to a page or view symbol. App
`auth: module.symbol` bindings must resolve to an `auth` declaration, app
`data: [...]` entries must resolve to known models, and scheduled
`task <schedule> -> module.symbol` declarations must resolve to known task or
function symbols. Auth policies use `allow role to action on Model` with single
items or bracketed action/model lists, plus `allow role to action Model where
...` shorthand for conditional policies; policy model references must resolve
to known model declarations and duplicate policies are rejected.

Entry-file `services: [...]` and `data: [...]` lists must contain comma-separated
bare identifiers on one line. Empty lists and a single trailing comma are
accepted, as are an optional trailing semicolon and line comment. Invalid items,
empty interior items, missing delimiters, or trailing non-comment text produce
`E4024` (services) or `E4062` (data) at the declaration line. A malformed list
contributes no entries to wiring validation. This hardens the existing scanner;
it does not add multiline lists or executable application syntax.

The project scanner follows source `//` line comments and manifest `#` line
comments separately, ignoring either marker inside quoted strings (including
escaped quotes/backslashes). Trailing source comments do not become part of
wiring targets. `#` is not a source comment and is no longer silently removed;
use `//` in `.svr` files. Diagnostic ranges still cover the original full line,
including comments. This scanner fix does not provide full lexical validation.

## Application-language direction

### Application import records (partial)

Under G11 implementation contract, top-level `use app.services` resolves to `app/services.svr`
relative to the project root; a trailing semicolon and source comment are
permitted. Path segments must be identifiers. E4090 reports malformed imports,
E4091 inaccessible or missing source targets, and E4092 canonical targets outside
the project root. Diagnostics identify the importing source line. Repeated
imports of the same target in one file retain one record; cycles terminate
because file discovery scans sources once rather than recursively following imports.

Rust `ProjectCheck.imports` retains the source, module spelling, canonical target
and span. This validates file references only. Import visibility, binding scopes,
service-call resolution and application execution are not yet implemented.
Imports inside bodies are outside this top-level scanner's scope. Executable
source parsing and inline `module::function` semantics remain unchanged.

An experimental Rust `project::scope` API resolves explicitly supplied receiver
names against nested bindings and service identities. A parser supplies each
binding's visibility start byte offset: parameters at body entry and locals
after their initializer. Bindings shadow services, duplicate service identities
are idempotent, and distinct same-name candidates are ambiguous. Nested scopes
do not leak bindings to parents or siblings. This API does not itself parse
application source or emit project service-call diagnostics; callers must
not treat its existence as validation of scanned application bodies.

Experimental `project::application::inspect_body` now connects lexer-produced
body expressions to the scope resolver. It accepts a braced body plus explicitly
supplied parameter names and visible service identities. Supported forms are
local bindings with optional structural annotations, nested blocks, returns,
literals, grouping, positional calls, member access, and binary arithmetic
(`+`, `-`, `*`, `/`) and comparisons (`==`, `!=`, `<`, `<=`, `>`, `>=`).
Binary expressions use the executable subset's precedence and left associativity;
inspection visits calls in both operands without evaluating them and retains
primitive type evidence. Qualified names and calls (`module::function(...)`,
including multi-segment paths) are recognized. Project inspection supplies
direct exported interfaces under G11 implementation contract; body-only inspection has no import
context. `maps::send` is not a dotted service reference. Malformed paths reject inspection.
Results retain operation names, argument counts,
receiver classifications and member-expression ranges relative to the supplied
body. Local initializers resolve before their binding becomes visible.
Comments and strings do not create call references. Complex receiver expressions
remain unresolved. If/else, while and logical operators are supported. Unsupported
forms such as closures fail the whole inspection rather than returning a
partial list. The opt-in service-call check uses this API; ordinary project
checks do not. This does not imply that Fielddesk bodies parse or execute.

Local annotation scanning preserves the initializer boundary through balanced
generic, tuple/function-like and array-like delimiters. Scalar aliases resolve;
these compound spellings do not imply implemented application types. Empty,
unclosed or mismatched annotations make the file inspection partial. Initializer
calls resolve before the local name shadows an imported service.

Experimental `project::application::inspect_functions` accepts whole files made
of top-level function/task declarations in that same limited body subset. It
derives parameter bindings from structured signatures and returns per-declaration
call records with original file-relative spans, including across CRLF and UTF-8
comments. Scalar annotations and file-local aliases resolve; functions have independent scopes.
Callers still provide visible services. Service operation bodies use the same
file/import visibility and independent lexical scopes as functions (G11 implementation contract).
Calls to the enclosing service are explicit, such as `mail.send(message)`;
parameters and locals shadow service receivers. No implicit `self` or sibling
operation lookup is introduced. Body records use qualified names (`mail.relay`),
with `is_task: false`; declaration-only operations have no body record. Unsupported
body syntax rejects the entire file. Other unsupported top-level forms also reject inspection.
The opt-in CLI service-call check uses this API and reports E4096 for such files.

Experimental `project::application::inspect_project` connects a successful
ProjectCheck to per-file inspection. Same-file services and services in direct
validated imports become receiver candidates; transitive imports do not expose
services. Empty service declarations retain file identity too. Each file has
either function/call records or an explicit partial-inspection error. A partial
file is not reported as having zero calls. This opt-in Rust API does not alter
CLI check success or enforce operation existence/arity. Local canonical file
paths temporarily identify source modules; published packages will require
resolved package-qualified identities rather than treating those paths as portable.

Experimental `project::application::check_service_calls` validates calls in files
that the inspector can fully parse. E4093 identifies a missing service operation,
E4094 a positional argument-count mismatch and E4095 an ambiguous service receiver.
Locations identify the member expression in its original file. Local/unresolved
receivers are outside this service rule. Service parameter/return annotations
resolve to Unit, Bool, Int, Float or String; omitted returns mean Unit. Unknown
annotations, including application records and generic forms not yet linked
to this checker, produce E4117. Source-owner canonicalization failures produce
E4118. These diagnostics retain the whole declaration range in its original file.
The Rust `project::service_types::resolve_service_signatures` API retains only
fully resolved operation signatures with canonical source/service identity.
File-local scalar aliases use the existing `type Name = Target;` syntax and
executable alias resolver. Forward references and alias chains are supported;
terminal targets are Unit, Bool, Int, Float, String or a file-local record. These aliases resolve in
service contracts, function/task parameters, ordinary returns and local annotations.
Duplicate declarations/primitive-name collisions retain E3008; cycles and unknown
targets retain E3017 with the original declaring file and ranges, including unused
aliases. Invalid alias sets supply no validated alias types. Malformed aliases
leave inspection incomplete. Exported ordinary function interfaces carry canonical
scalar types resolved in the declaring file; consumers cannot reinterpret them
with same-named aliases. Alias names are not imported or exported. File-local
record aliases retain nominal identity; exported private-record signatures fail
with E4116. Qualified package types remain outside this application slice.
See [application aliases](course/application-aliases.md).
Literal service arguments, including parenthesized literals, are checked against
resolved parameters. Int may widen to Float; other mismatches produce E4119 at
the argument expression range. Primitive function/task/service parameters and
unannotated locals initialized from known literals or bindings also contribute
argument types. Bindings become visible after their initializer; nested bindings
do not escape their block, and unknown bindings hide outer type evidence.
Primitive annotated locals with known initializers are checked for compatibility,
including Int-to-Float widening. E4120 reports mismatches at the initializer range.
Only compatible known initializers propagate the declared type to later calls;
unsupported annotations produce E4135 at the annotation range, and unknown
initializers with no unresolved annotation produce E4136 at the initializer range.
Discarded non-call expressions also require a resolved type: `missing;` and
`missing + 1;` produce E4137 at the full expression range. This includes nested
blocks and statically inspected branches/loops, even when unreachable at runtime.
Direct call statements retain their existing callable/argument diagnostics.
Known values may be discarded; this does not impose a Unit-only statement rule.
Application integer literals now enforce the executable signed 64-bit limit with
E3012 at the literal token range, including unused locals and statically skipped
branches. Parentheses do not expand that diagnostic range. Type evidence remains
Int, matching executable semantic analysis; it does not certify numeric validity.
This check does not evaluate arithmetic or prove absence of runtime overflow.
Both apply even to unused locals. No placeholder type is propagated as validated.
Supported binary expressions now retain their operator and infer primitive result
types: numeric arithmetic, String concatenation with `+`, numeric/String ordering,
and numeric/String/Bool equality. Same-nominal-record `==` and `!=` also yield
Bool; differently identified records report E4121. Array literals and indexing
carry inferred element types through locals; compatible array equality yields
Bool. Mixed numeric arithmetic yields Float; comparison yields Bool. E4121
reports known incompatible operands at the expression range.
Application inspection also supports && and || with Bool operands. Precedence
from lowest to highest is ||, &&, comparisons, +/-, */. Both sides are inspected
statically, including calls on a potentially skipped short-circuit branch. Unknown
operand types remain unresolved; general unary expressions remain unsupported.
Incompatible array literals and invalid indexing do not provide validated
result types; existing E4136/E4137 diagnostics prevent local or discarded uses
from passing silently. Malformed syntax remains an incomplete-inspection error.
Array annotations and indexed assignment
remain outside this application-inspection slice. JSON `*_type_info` fields
describe validated arrays with an `array` kind and nested element descriptor;
legacy scalar fields remain null for arrays. See
[application arrays](course/application-arrays.md).
Invalid or unresolved expressions do not supply downstream type evidence.
Project inspection resolves service call result types through canonical contracts,
including direct imports. Results propagate only for unambiguous, unshadowed
service receivers with correct arity and known compatible arguments. Invalid or
unknown arguments prevent result propagation. Known explicit service implementation
returns are compared with the owning resolved contract. E4122 reports incompatible
types at the returned expression, or at the `return` keyword for a bare Unit return.
Int may widen to Float. Non-Unit service bodies without explicit returns produce
E4123 at the full function range when an inspected body can fall through.
Inspection supports `if`/`else if`/`else` and `while`. Both conditional arms must
guarantee return; a missing else can fall through. Loops conservatively may execute
zero times, even for literal true conditions. A subsequent unconditional return
satisfies the rule. E4124 identifies known non-Bool conditions at their expression
ranges; unresolved condition types produce E4125. Branch/loop bindings do not
escape their blocks. Declaration-only contracts need no body return.
Unresolved service return expression types produce E4126. These errors indicate
incomplete type validation, not a proven type mismatch.

Ordinary same-file function signatures are collected before body inspection, so
forward and recursive calls resolve without declaration-order dependence. Primitive
call results propagate only after known compatible positional arguments and arity
are validated. Parameters/locals shadow ordinary names; duplicate declarations
are rejected and do not provide a selectable signature. Tasks and service operations
are excluded from bare ordinary function resolution. Named application types and general unknown-name resolution
remain unfinished. Unsupported parameter annotations retain Unknown; calls using
such interfaces fail validation rather than supplying result types.
E4134 also rejects each unresolved ordinary function or task parameter annotation
at its owning declaration range, even when the declaration is unused. This implements G11 implementation contract's
annotation requirement rather than treating absence of calls as validation.
Explicit task return annotations also resolve in the declaring module, including
aliases and direct imported records; unresolved names produce E4131 at the task
declaration. Under G11 implementation contract, omitted task results default to Unit. Explicit
non-Unit results require a compatible return on every supported path, while
Unit tasks may fall through or use bare `return`. E4131 reports mismatched or
unresolved returned expressions at their ranges and possible fallthrough at the
task declaration. This validates M12 task bodies only; scheduling and execution
remain unimplemented.

E4127 identifies duplicate ordinary/task declarations in the same source scope,
including function/task name collisions. Colliding names provide no selectable
ordinary signature locally or through exported imports, regardless of declaration
order. Service operation names remain scoped to their service.
E4128 identifies wrong arity at
the whole call; E4129 identifies incompatible arguments at the argument expression;
E4130 identifies unresolved call signatures or argument types. E4131 identifies
ordinary return-contract failures: unresolved return annotations, possible fallthrough,
unknown returned expression types or known mismatches. It uses the full declaration
for annotation/fallthrough errors and the expression/keyword for explicit returns.
Ordinary return paths use the same conservative branch/loop rules as services.
Complete application implementation typing remains unfinished.

Application checking now resolves the existing Rust-owned `std::print`,
`std::println`, `std::len` and `std::to_string` registry, including the bare `print`
compatibility alias. Qualified names retain their spelling and range. Builtin
results feed ordinary/service calls, locals and returns after argument validation.
Builtin Any slots accept known values of any type; unresolved arguments still
produce E4130. User annotations named Any remain unsupported, not wildcards.
E4132 rejects ordinary declarations colliding with builtin callables. Local
bindings still shadow bare print; explicit std-qualified calls remain available.
E4133 reports bare, qualified or computed ordinary calls without a unique supported
callable signature. This includes shadowing local bindings, missing names and
unsupported imports/function values. The checker does not
silently assume a callable contract for these expressions. Member receiver
classification retains its separate service/local/unresolved rules.
Member calls on known scalar receivers also produce E4133: primitive values do
not supply callable members. This includes typed parameters, locals, literals,
and resolved function/service results. A local scalar that shadows a service
does not acquire that service's operations. Member calls on unresolved receivers
also produce E4133, including unknown local types and computed receivers without
a callable contract. Known and ambiguous service receivers retain their existing
service diagnostics; no implicit service or dynamic-method contract is inferred.

Opt-in JSON reports add `ordinary_calls` alongside `member_calls`. Records identify
the containing function/task, callee (null for computed expressions), resolution
kind, unresolved reason, declared return type, positional type evidence and original
call/argument locations. A resolved signature is not proof of call validity; clients
must inspect diagnostics. Only fully inspected files contribute records.
The additive `local_bindings` array retains names, declared/initializer/resolved
primitive types and declaration/annotation/initializer ranges in source order.
Invalid or unresolved bindings have no resolved type. Annotation location
distinguishes an absent annotation from an unsupported one.

Under accepted G11 implementation contract, `use app.helpers` exposes only that source's top-level
`export fn` declarations as `app::helpers::name(...)`. Bare names remain local;
unexported helpers remain private. Direct imports are not transitive and do not
re-export imported symbols. Qualified module paths are separate from local value
bindings. Duplicate imports are idempotent; cyclic imports collect interfaces
before body inspection. Only fully parsed files supply interfaces, and duplicate
function declarations do not supply a selectable exported signature. Each check
uses one snapshot per discovered source. Imported calls retain canonical declaring
file identity in the Rust interface and JSON `declaration_file`; their call spans
remain in the caller. Executable package imports and service visibility are unchanged.
The result retains per-file inspection outcomes alongside diagnostics and emits
E4096 for every unsupported file, including through the Rust API. Callers must first
obtain a successful ProjectCheck, which validates service manifest bindings.
`svr check --service-calls <project-directory>` explicitly requests this inspection
after ordinary project validation. Unsupported files produce E4096 and exit 1;
contract errors also exit 1. Complete inspection without errors exits 0. Source
targets reject the flag with usage exit 2. JSON includes per-file service_coverage,
and human output includes inspected/total counts. Ordinary checks remain unchanged.
Opt-in JSON also exposes `member_calls` with enclosing function/task identity,
member range, operation, argument count and receiver classification/candidates.
Only fully inspected files contribute records; coverage must be checked before
interpreting absence. This metadata does not validate ordinary object operations.

### Partial service-contract scan

For top-level multiline service blocks whose opening brace is on the service
declaration line or alone on the next nonempty, non-comment line, the project
scanner tracks brace nesting and checks direct
`fn` operation names. Duplicate names within one service produce E4025 at the
repeated signature's source line; different services may reuse operation names.
Braces in quoted strings and line comments do not change this tracking.
Declaration-name scanning accepts ASCII whitespace, including tabs, between
keywords, names and their opening delimiters; indentation does not affect
operation-name uniqueness.
Recognized service headers missing an opening brace before the next declaration
or end of file, and tracked service blocks missing their closing brace at end
of file, produce E4026 at the original service declaration. An abandoned header
does not consume the following ordinary function during scanner recovery.
Unexpected header suffixes and nonempty inline service bodies also produce
E4026 rather than silently skipping operation checks. Use the multiline form
for operations; empty `{}` blocks allow whitespace between the braces.
Service headers are parsed into explicit pending, open or empty body forms.
Missing or invalid service names produce E4026. Invalid headers do not create
service declarations in the index; a corresponding manifest binding can also
report a missing declaration. This header parser does not yet parse signatures.
Direct operation lines now retain a name, parameter-list text and trailing
return/body text as separate fields. Missing/invalid names or missing/unclosed
parameter parentheses produce E4027 at the operation line. Parentheses inside
quoted strings do not close the list. Parameter lists may continue across lines;
comments and blank lines are ignored, and a new declaration or block boundary
ends recovery for an unclosed list. This is structural validation:
parameters retain a name and optional annotation text. Empty annotations,
invalid or duplicate parameter names, empty interior list items and mismatched
delimiters produce E4027. Commas inside balanced angle brackets, parentheses,
square brackets or quoted strings do not split parameters. Empty lists and a
single trailing comma are accepted. Omitted annotations remain represented as
absent in the structural parser, but project service validation now rejects them
with E4097 under accepted G11 implementation contract. No parameter types are inferred. Annotation
text and the trailing return/body text remain unresolved. Recognized top-level
function, task, page and view signatures with parenthesized parameter lists also
require annotations (E4097); malformed signatures report E4098. This scanner
validation accepts multiline parameter lists but does not cover nested or
unsupported declaration forms. Return annotations must begin on the line that
closes the parameter list; fully general multiline headers remain unfinished.
Structured function/task/service inspection independently rejects omitted
parameter annotations, including when called through the public Rust API.
M12 remains partial; these checks do not resolve annotation types.
No signature type resolution or default-expression checking is implied.
Return annotations are separated from a trailing semicolon or opening body
brace. Missing text after `->`, unsupported suffixes and text after a terminator
produce E4027. Return type text remains unresolved, and bodies are not parsed.
When a body opens and closes on its signature line, trailing declarations or
other text produce E4027 instead of disappearing from the operation index.
Nested braces and quoted strings are respected; a final service-closing brace
is allowed. This boundary check does not validate body statements.
Return annotation delimiters (`<>`, `()` and `[]`) must balance and match;
commas must be nested inside those groups. Function-type arrow spelling does
not close an angle bracket. These structural checks also report E4027 and do
not establish that a named, tuple, array or function type is implemented.
An omitted return annotation is retained as absent rather than inferred.

The Rust `ProjectCheck.service_operations` result retains each operation's
owning service, name, ordered parameter names/annotations, optional return
annotation, body-presence flag and source file/line span. A body may start on the
signature line or the next nonblank, noncomment line. Empty services remain
in `declared_services`. Successful project JSON checks expose these records as
the additive `service_operations` field in schema version 1. Source/error
reports retain their existing shape. This does not implement service execution.
Functions inside these service blocks are excluded from the global callable
index, so operation signatures alone cannot satisfy route or scheduled-task
targets. A separate ordinary function with the same name remains a valid target.
Other service-body lines are also excluded from application indexes: nested
models, tasks, services, pages, auth declarations and wiring entries do not
become project-level symbols or bindings. This isolation does not validate
whether those body constructs are legal service syntax.

Task declaration indexing accepts whitespace between the task name and its
opening parenthesis, consistently with function declaration indexing.

This is partial wiring validation. Signature types, implementations and service-call
resolution are not validated by this rule. Full application parsing remains
planned. Existing manifest binding checks still apply to service declarations.

The Fielddesk example documents the intended full application surface: typed
models, service declarations, auth policies, routes, pages, background tasks,
structured concurrency, tests, and project-level commands. Those constructs are
the product direction for the next compiler milestones, not the current parser
contract.

## Language testing checkpoint (2026-10-14)

Accepted G05 implementation contract implements `svr test` through the Rust interpreter. Root
`test_` functions must be parameterless and resolve to Unit. The full input is
checked before any test executes. Each test has fresh frames/status, captured
output and empty arguments. Runtime errors/nonzero status fail the test and
remaining tests continue. Stdin is unavailable; file APIs retain real effects
without sandboxing or rollback. Testless input fails. Native/JS test targets
remain planned. See [testing](course/testing.md) and [JSON](reference/test-json.md).


## Partial model field inspection (approved first M12 slice)

The additive Rust source checker accepts explicitly annotated model fields with
newline or comma separators and one optional trailing comma. An annotation is
one simple identifier resolving to Unit, Bool, Int, Float, String or a file-local
primitive alias. Whitespace/comments may separate name, colon and annotation;
a physical newline separates fields only after the annotation is complete.
Duplicate fields and unknown annotations are errors. Empty models have no fields.

This does not enable executable model values, layout, defaults, optional/generic
annotations, relationships or generated APIs. Unsupported syntax/context rejects
the optional projection. Default application/CLI checking remains partial and
retains incomplete-check diagnostics. See the [bounded API contract](reference/application-type-syntax.md#primitive-model-field-checking).


## Registered external module inventory (partial G12)

The approved `[modules]` manifest section maps existing module identifiers to
explicit portable relative `.svr` paths. Additive Rust inventory/source-unit APIs
admit it for bounded selection and original source parsing. Older compile/context/overlay modes reject it rather than ignore registered files.
Executable CLI commands and package formatting now consume registered graphs. Inventory metadata
alone does not parse headers or bodies; the source-unit loader below adds syntax
admission without semantic linking or locks. See the [inventory contract](reference/package-source-inventory.md)
and [approved G12 plan](design/G12_MODULES_AND_LOCKS.md).


The additive [source-unit loader](reference/package-source-units.md) now validates
registered files as exactly one matching existing inline `mod` plus optional
existing dependency imports. It captures/parses original file-owned bytes without
concatenation and rejects duplicate module names within a package. This is syntax
admission only. The separate primitive callable compiler below adds checked
linking; the separate record compiler and executable CLI now consume these units. Older
entry-only compilation APIs still reject module manifests.


The additive [registered primitive-function compiler](reference/registered-package-functions.md)
now checks all captured bodies and links canonical primitive/local primitive-alias
interfaces across registered source units. Existing exports, private helpers and
file-local direct dependency imports govern callable access. Record-capable compilation, executable CLI and explicit locks are now separate
implemented paths; complete context/editor integration remains planned; this does not
change older record-language semantics or complete G12.


The separate [registered record compiler](reference/registered-package-records.md)
now applies existing nominal/export rules to record interfaces, construction,
arguments, returns and aliases across selected sources. Fields may reference
visible declared records through canonical IDs. Public signatures and public record
fields cannot expose private types. Field graphs are not recursively expanded;
recursive declarations retain existing executable checker behavior without new
allocation or ownership rules. Existing public standard result records also retain their global identities in
fields and callable interfaces. The approved G13 array annotation slice now also
permits structural array interfaces, preserving nominal element identities.
No new source syntax or general record-language restriction is introduced.


## Executable CLI routing for registered packages

CLI check/run/build/test now detects `[modules]` anywhere in the declared local
graph and selects source-owned checked registered compilation. Even an empty
section selects full executable checking. Entry-only dependency packages retain
their older pipeline; default application scanning remains for projects without
dependencies/registrations. Tests keep root-only discovery. Invalid/unsupported
registered sources fail without scanner/entry-only fallback or partial emission.
See the [CLI contract](reference/registered-package-cli.md). Older Rust/context/
overlay APIs remain strict until complete inventory integration. Package formatting
now includes registered sources under its bounded existing publication safeguards.

## Local source locks (partial G12)

[Explicit source locks](reference/package-source-locks.md) now hash exactly retained
parsed manifests/sources and complete graph identity. `svr lock DIR` explicitly
generates a deterministic version-one root lock; `lock --check` verifies without
writing. `run`, `build` and `test --locked`, and
`check --executable-package --locked`, fail without fallback/rewrite on mismatches.
Compilation consumes those verified owned inputs without source/manifest rereads.
Unlocked commands do not enforce lock presence. Guarded capture/publication
currently requires supported Linux/procfs hosts; this is not an atomic filesystem
snapshot or completed cross-platform qualification.


## Compound runtime traversal

Rust cloning, runtime-owned compound cleanup and Rust/JavaScript display now use
iterative traversal with the existing snapshot, ordering, scalar text and equality
semantics. Explicit Rust `Value::drop_iterative` supports caller-owned cleanup
without changing movable public enum fields or ordinary Rust Drop/Debug/PartialEq.
This does not add source syntax, implicit references or runtime allocation/work
budgets. See [runtime value boundaries](reference/runtime-values.md).


## Optional execution allowances

Trusted Rust hosts may select `compiler::execution::ExecutionLimits` through
`run_with_limits`, `run_with_host_status_and_limits` or
`run_function_with_host_status_and_limits`. The JavaScript backend exposes
`render_javascript_with_limits`. Each fresh run/script shares optional u64
instruction and printed UTF-8 byte counters across all frames. Zero is a real
zero allowance; existing APIs/CLI/native runner retain earlier policies.

Charge executed IR instructions before dispatch. Count each printed payload plus
one LF, reserving/formatting within the remaining allowance before host output.
Exhaustion returns/throws an error without fallback or rollback of previous
host effects. These component controls do not bound heap, helper work or host I/O
and add no source syntax, default limit or native-image policy. See the
[exact contract](reference/execution-limits.md).


## Read-only runtime value measurements

Rust embedding hosts can inspect `Value::logical_footprint()` and combine
independent `ValueFootprint` values with checked addition. The three u64 totals
count value nodes, owned UTF-8 payload/record-label bytes, and existing display
bytes excluding printed LF. Borrowed traversal uses iterator frames proportional
to depth and constructs no full compound display string. Overflow yields None.
This adds no Sovra source syntax or enforced allocation policy. See
[value measurements](reference/value-footprint.md). Separate optional
[materialization limits](reference/materialization-limits.md) enforce the approved
model-v1 cumulative logical node/text costs through RuntimePolicy. Zero is a real
allowance; snapshots consume full logical footprints and drops never refund fuel.
Both dimensions admit atomically. Host I/O minimum shape is checked before the
call; unknown payloads are admitted afterward, so prior effects can remain.
Existing default/CLI/native policies and physical memory accounting are unchanged.


## Optional Rust cooperative control

Trusted embedding hosts can add ExecutionControl through the three additive
`*_with_policy_and_control` interpreter APIs. A permanent shared CancellationToken
and optional monotonic elapsed Duration are checked at explicit run/frame/dispatch/
return/host boundaries, before new fuel at dispatch. Initial declaration/entry
validation retains priority; cancellation precedes elapsed exhaustion. Host Err
results keep their errors, and completed effects/committed fuel are not rolled
back. Existing source semantics, defaults, CLI/native images and JavaScript
remain unchanged. These checks do not preempt helper work or blocked host I/O.
See the [precise Rust contract](reference/execution-control.md).


## Optional Node Worker cooperative control

The additive backend `render_javascript_worker_with_policy_and_control` API takes
RuntimePolicy and JavaScriptWorkerControl. It emits worker-only CommonJS code,
validates an enabled version-1 shared atomic cancellation flag, and checks exact
monotonic BigInt elapsed time at the approved checkpoints. Cancellation precedes
elapsed exhaustion and dispatch fuel; host failures preserve their existing
errors and earlier effects/committed charges remain. Ordinary JavaScript APIs,
source syntax and CLI/native/default policies retain their behavior. Node workers
share process descriptors/filesystem authority and cannot preempt blocked I/O or
helper work. See the [precise transport contract](reference/javascript-worker-control.md).


## Snapshot array slicing

`std::array_slice(values, start, end)` accepts an array and two Int bounds,
returning an independent snapshot with the same element type, including nominal
package identities and nested arrays. Bounds count elements and require
`0 <= start <= end <= length`; equal bounds yield a typed empty array. Invalid
bounds fail without clamping. Validate types/bounds before result admission.
Optional model-v1 fuel charges one result-array node plus complete selected-child
node/text footprints, atomically before copying. Existing argument evaluation,
numeric widening, source syntax and control defaults remain. See the
[exact contract](reference/array-slice.md).


## Snapshot array growth

`std::array_append(values, item)` and `std::array_concat(left, right)` return
independent arrays whose fully known element type comes from the first argument.
Check/coerce the second argument against that element/array type, allowing existing
recursive Int-to-Float widening without backward inference. Typed empty first
inputs work; unknown first-element types fail. New result length is limited to
4,294,967,295 elements with checked refusal before fuel/allocation. Atomic model-v1
fuel charges one container plus complete output-child footprints before iterative
copying, with no duplicate charges or refunds. Existing argument costs, source
syntax, defaults and CLI/native policies remain. See the
[exact growth contract](reference/array-growth.md).


## Opt-in enum declaration syntax metadata

The additive Rust `compiler::sum_syntax::parse_enum_declaration` API parses one
optional-export enum declaration with ordered nullary/single-payload variants,
existing type spelling and exact source spans. Explicit source/token/variant/
payload-node/text caps reject exhaustion without partial syntax. Duplicate names
and empty enums remain syntactic data, not proven semantic declarations. Existing
lexer/parser diagnostics and contextual identifier behavior remain; executable
parsers, public AST/Value/IR/native formats and CLI defaults do not gain enum
semantics. See the [syntax reference](reference/enum-syntax.md).

## Opt-in versioned enum type metadata

The additive `compiler::v2` APIs resolve nominal root/module enum payloads
against existing alias/record headers, reject empty/duplicate variants and produce
constructor-type and exhaustive arm-shape plans. Their immutable identities are
environment-local. Caller-supplied argument annotations are not checked expressions,
and arm shapes are not checked bodies. This API does not enable executable enum
syntax in CLI or change public v1 AST/Value/IR formats. See the
[versioned enum type reference](reference/enum-types-v2.md).

The separate `compiler::v2::parse_match_statement` API now retains standalone
match patterns and ordinary untyped arm bodies with original spans and bounded
admission. It does not enable matches in v1 functions or prove semantic validity.
See the [match syntax reference](reference/match-syntax-v2.md).

The additive `CheckedEnumTypes::check_match_bodies` API checks ordinary arms
against caller-supplied closed locals and an expected return annotation. It checks
nominal scrutinee/coverage, immutable payload bindings, core body types and
conservative return flow. It does not establish whole-function checking, module
visibility, user call targets or executable lowering. See
[closed-scope match checking](reference/match-bodies-v2.md).

The opt-in `CheckedEnumTypes::check_function_source` API now derives one function's
annotated parameters and local scopes from source, retains direct matches in
separate versioned syntax and validates required return coverage. It supports
standard calls; constructors/user calls, nested matches, complete programs and
execution remain open. See [source-driven function checking](reference/enum-function-v2.md).

The separate `check_callable_function_source` API now checks canonical enum
constructor calls and self-recursion through explicit private signatures and
retains bounded resolved call/actual-expected context facts. It does not supply
complete lowering evidence or execution; earlier APIs remain standard-only. See
[constructor/self-call checking](reference/callable-function-v2.md).

The separate `check_typed_callable_function_source` API now records unit-owned
core value-expression types and call/context links, including array-literal
element conversions. Scoped declarations/uses and executable lowering remain
open; previous APIs and their quota behavior remain unchanged. See
[typed callable evidence](reference/typed-callable-v2.md).

The separate `check_scoped_callable_function_source` API now records unit-owned
value declarations, scope-resolved read/write uses and direct match-scrutinee
bindings. It follows core and arm lexical scopes under independent binding/frame
quotas. Structural IR mapping/validation and executable lowering remain open;
see [scoped callable identities](reference/scoped-callable-v2.md).

The additive `CheckedScopedCallableFunction::map_for_lowering` API now maps
immutable checked syntax and facts into a borrowed structural graph. It validates
source/fact attachment and coverage, refusing ambiguous/missing locations without
fallback. It does not emit or execute IR instructions. See
[checked structural mapping](reference/callable-mapping-v2.md).

`MappedCallable::emit_expression_ir` now emits/validates typed register operations
for core expression trees, resolved calls/constructors and ordered operand
conversions. Roots and deferred statement contexts require later stores/control
flow/return emission; no executable function/runtime is claimed. See
[versioned expression IR](reference/expression-ir-v2.md).

`ExpressionIr::emit_function_ir` now emits checked single-function scopes/stores,
branches/loops, nominal match snapshot/dispatch/payload cleanup and returns. A
bounded reachable-flow validator checks availability, scope joins and payload tag
guards. Execution, model-v2 resource policy and backend/native integration remain
open; see [versioned function IR](reference/function-ir-v2.md).

The additive RuntimeValueV2/RuntimeValueFuel API now implements flat owned
snapshots and nominal enum construction/tag/extraction/equality/display with
atomic model-v2 value-layer materialization costs. Function-IR execution and
complete runtime/backend policy integration remain open. See
[versioned runtime values](reference/runtime-values-v2.md).

The separate `FunctionIr::execute` API now runs sealed single-function IR in Rust
with enum/array/record operations, iterative self-recursion, shared component
budgets and cooperative control. The initial standard adapter supports only
print/to_string/len/array_len; other calls refuse before execution. No default
CLI/backend/package/host integration is claimed. See
[opt-in Rust VM](reference/runtime-vm-v2.md).

The opt-in v2 Rust VM now also adapts existing `std::array_slice`,
`std::array_append` and `std::array_concat` with their existing checked typing,
snapshot semantics and atomic result fuel. This does not extend CLI enum support.

The v2 Rust VM also adapts existing split_once/parse_int/lines_unique/escape_terminal
and println. Standard record identities/fields, strict decimal grammar, escaping
and cumulative fuel match the existing runtime; `std::len` counts UTF-8 bytes.
These pure adapters introduce no host authority or CLI/backend feature selection.

Additive `FunctionIr::execute_with_arguments` supplies explicitly borrowed program
arguments for std::arg_count/std::arg and captures std::set_exit_code (0..=125)
in a separate command outcome. Status updates follow Unit admission and are shared
across self-calls, reset for each invocation and published only by caller choice.
Ordinary execute still preflight-refuses these operations; no process I/O is added.

Additive `FunctionIr::execute_with_input` accepts an explicit `RuntimeVmInput`
line host and enables existing std::read_line semantics/standard InputLine records.
It preflights minimum result fuel before the read, checks control around it and
admits complete returned text afterward. Host errors have no result fuel charge;
oversize returns above MAX_INPUT_LINE_BYTES refuse. Consumed input cannot be rolled
back and blocking reads are not interrupted. Earlier APIs and file access stay unchanged.

Additive `FunctionIr::execute_with_services` accepts independently optional input
and file capabilities. RuntimeVmFiles adapts existing read_text/write_text/
write_text_if records/contracts, with minimum preflight before effects and complete
result admission after cooperative checkpoints. Explicit ProcessHost delegation
reuses bounded/atomic/conditional operations under its existing path authority.
Oversized read text refuses; effects are not rolled back on later refusal. Earlier
APIs, default CLI/backend behavior and filesystem authority remain unchanged.

The opt-in [single-entry source-unit API](reference/entry-source-v2.md) now checks
aliases/records/enums and exactly one function from the same complete supported
root source. Original tokens retain file coordinates; unknown declarations and
additional functions refuse. Checked units can lower/execute through the v2 Rust
VM with explicit compilation/runtime limits and optional services. Default CLI,
legacy AST/stages and JS/native/package/tooling behavior remain unchanged.

The separate [root-program source checker](reference/program-source-v2.md) now
checks every root function against one source-owned signature/type environment,
retaining canonical per-request function identities and forward/mutual/self-call
links. Signature/text/evidence/link quotas are explicit; previous single-entry
APIs stay strict. These targets survive IR mapping/validation. Standalone IR
execution retains preflight refusal; the checked-program runtime below supplies
the complete owned table.

[Checked root-program execution](reference/program-execution-v2.md) now selects
callee-owned expression/instruction/scope state by canonical function identity.
Frames share invocation fuel/control/depth/services/status; all functions are
validated/preflighted before effects. Explicit cumulative graph admission precedes
execution and its clock. Standalone IR retains program-target refusal; default CLI,
legacy APIs, modules/packages/tooling and JS/native integration remain unchanged.

Program-only [recursive match-arm bodies](reference/recursive-match-v2.md) now
retain complete versioned statements, check exhaustive nested return flow and
immutable payload scopes, and lower to nested snapshots/tag dispatch/releases.
Original token/depth limits and cumulative arm/header/scope quotas apply. Earlier
standalone/single-entry APIs remain strict; matches under if/while and extended
CLI/backend/package/tooling support remain open. Runtime value/fuel costs are unchanged.

[Structured checked-program bodies](reference/control-match-v2.md) now retain
if/else-if/else/while conditions and complete recursive branches without v1 body
projection. Matches inside controls and controls inside arms use Bool checks,
lexical immutable payload scopes, conservative return coverage and existing IR.
An explicit statement-depth guard also bounds unbraced else-if chains (E2007).
Earlier standalone/single-entry/default CLI APIs remain unchanged; package/tooling/
backend integration and broader G13 qualification remain open.

The opt-in `svr check --experimental-v2` command now checks v2 root sources with
human/JSON diagnostics and no execution. Default commands are unchanged; G13 remains partial.
Package/backend/tooling integration remains open. See [experimental checking](reference/experimental-v2-check.md).

`svr run --experimental-v2` now explicitly executes root sources with finite VM
limits, arguments/status and success-only output publication. No stdin/file hosts
are granted by default. See [experimental execution](reference/experimental-v2-run.md).

`svr test --experimental-v2` now runs parameterless Unit root test_ functions in
source order with isolated invocation state, bounded suite output/test count and
no input/file hosts. See [experimental testing](reference/experimental-v2-test.md).
Default testing is unchanged; packages/backends/tooling and G13 completion remain open.

Experimental `run` now accepts independent `--allow-stdin` and `--allow-files`
grants for existing bounded ProcessHost services. Without flags, v2 execution
denies both; experimental check/test remain host-free. File grants use process permissions without path confinement and
completed effects survive later refusal. See [explicit hosts](reference/experimental-v2-hosts.md).

`svr build --experimental-v2 [--emit ir]` now emits deterministic bounded linked
IR inspection without requiring main or executing source. IDs are local, source
coordinates retained and controls escaped. See [IR inspection](reference/experimental-v2-ir.md).
This is not an executable image/codec; v2 native/JS/package/tooling gates remain open.

Experimental v2 check/run/test/IR commands now accept guarded single-entry package
directories. Captured entry bytes and canonical diagnostic identity are retained;
dependencies/registered modules still refuse. See [root packages](reference/experimental-v2-packages.md). Linux/procfs package capture is qualified;
other package hosts and full linking/locks/backends/tooling remain open.

Single-entry v2 packages now support `lock --experimental-v2 [--check]` and
`--locked` check/run/test/IR over the same captured bytes, using the existing
strict schema and guarded publication. See [v2 locks](reference/experimental-v2-locks.md). Lock integrity is not source validity/authentication;
dependency/module and other-host/backend/tooling gates remain open.

`svr fmt --experimental-v2` now formats root enum/match syntax without requiring
semantic validity, with token/comment/AST/idempotence gates and the existing guarded
source-write path. See [v2 formatting](reference/experimental-v2-format.md). Default formatting is unchanged; opt-in package formatting and standalone
editor selection are now available. Syntax-only parsing does not establish checked success.

Opt-in v2 IDE mode now provides standalone buffer diagnostics, snapshot formatting
and source-only check/IR/run tasks. See [v2 editor mode](reference/experimental-v2-ide.md).
V2 package overlays, type/field navigation, semantic completion and other-host
qualification remain open; G13 remains partial. Legacy mode remains the default.

`fmt --experimental-v2 --package --check|--write` now reuses bounded package
selection, all-source preflight and guarded staged publication with the v2 syntax
formatter. See [package formatting](reference/experimental-v2-format.md). It does not link or execute
dependencies/registered modules; v2 compilation and G13 completion gates remain open.

`build --experimental-v2 --emit exe --output PATH` now builds a private
source-backed native runner with a version/model/feature-checked image, finite
shared CLI policy and no stdin/file services. See [v2 native scope](reference/experimental-v2-native.md).
The binary rechecks/lowers embedded source at startup; it is not an executable IR
codec or optimizing backend. Legacy images retain their path. G13 remains partial;
module/dependency integration and the E2/C1/D1/H1/H2 library phases remain open.

Standalone v2 JSON checks can now request `--symbols` for bounded checked root-
function hover/definition/outline. The v2 LSP requests it automatically; failed
checks and optional projection refusals clear facts. See [root-function navigation](reference/program-symbols-v2.md).
No constructor/standard/type/field/package navigation is implied. G13 stays partial.

V2 standalone symbols now also project scope-owned parameters, locals and match
payloads, including shadowing, indexed writes and match-scrutinee identities.
Checked type labels are bounded; unresolved array holes remain explicitly unavailable.
See [binding navigation](reference/program-symbols-v2.md). Type/field/package navigation remains open.

V2 standalone symbols now also expose checked enum/variant outline entries and
constructor/match-arm variant definitions, selected by nominal IDs and coverage
plans. See [nominal navigation](reference/program-symbols-v2.md). Alias/record/annotation/field and
package navigation still require their own evidence; G13 remains partial.

V2 enum aliases now work as constructor and match-arm qualifiers under the same
canonical nominal IDs, payload rules and standard-call collision refusals. Alias
signatures consume existing count/text quotas; the canonical lookup index is
charged to retained type metadata. See [enum aliases](reference/enum-aliases-v2.md).
Default legacy behavior is unchanged; G13 remains partial.

V2 now admits type-only inline modules containing enums/aliases/records, with
qualified use by root functions, original spans and qualifier-work admission.
See [type modules](reference/type-modules-v2.md). Module functions, nested modules, imports and
dependency linking remain refused; same-file lookup is not package visibility.
G13 remains partial.

V2 raw syntax/formatting now retains module function bodies with original names,
spans and parallel module paths under shared admission. Checked source, execution
and native decoding still explicitly refuse those bodies. See [syntax-only module
bodies](reference/type-modules-v2.md). Scope/visibility/call linking remain open; G13 is partial.

V2 program checking/execution now supports qualified same-file module functions,
private/exported call filtering and module-owned type views with charged aggregate
metadata. See [checked module functions](reference/module-functions-v2.md). Root entry/test selection
remains root-only. Conflicting root-type shadows, nested modules/imports/dependency
linking remain refused; the single-entry API stays strict. G13 is partial.
