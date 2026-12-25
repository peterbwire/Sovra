# Development log

## 2026-11-18: C1 nonempty collection insertion

Added exact typed insertion builtins, private flat map-entry nodes, immutable map replacement and set duplicate retention. Result planning preflights every copied descendant before output creation; shared VM work meters key scans, planning and copying. Both VM and snapshot equality now compare associations/membership independently of order. Real source tests cover 64 oracle histories, recursive values, type/resource refusals and published insertion source. Lookup/removal/iteration and native/CLI qualification remain open. See [insertion contract](reference/generic-collection-insertion-v2.md).

## 2026-11-18: C1 initial source collection operations

Added contextual typed empty Map/Set creation and strict length builtins through all source/body/concrete/layout/IR/VM stages of an explicit package profile. Distinct flat collection kinds preserve snapshots, generic calls, compound values, equality and propagation. Existing global VM budgets/control apply, with exact empty-container and Int-result charges. The new IR admission marker requires explicit execution and prevents old native words from encoding even unused collection annotations. Nonempty operations and CLI/native qualification remain open. See [operation contract and runnable library example](reference/generic-collection-operations-v2.md).

## 2026-11-18: C1 opaque collection layout graphs

Added explicit Map/Set shapes to the bounded checked layout graph through an opt-in planner. Existing type keys preserve constructor/argument identity, recursive value edges close normally, and expanding recursion consumes the same combined instantiation budget. Actual checked layouts now bind typed storage without reinterpreting another table's indexes. Construction and propagation-IR lowering explicitly refuse collection-bearing graphs; old planner/CLI/native profiles remain unchanged. See [layout graph contract](reference/generic-collection-layout-graphs-v2.md).

## 2026-11-16: C1 intrinsic collection source semantics

Added sealed compiler-owned collection syntax/definition categories and an explicit package semantic checker profile registering Map/Set. Real source annotations now validate arity, bounds, aliases, nested types and source visibility through existing core proofs and cumulative budgets. Opaque literals/fields remain refused; concrete forwarding rechecks before the executable layout gate refuses publication. Default compiler/CLI/native profiles are preserved. See [semantic scope and remaining execution work](reference/generic-collection-types-v2.md).

## 2026-11-16: C1 checked opaque collection layout plans

Added distinct compiler-owned Map/Set plan constructors with retained concrete argument proofs, primitive key constraints, finite type comparison and storage factories derived from those arguments. Wrong-kind and whole-container materialization refusals remain atomic. Existing user records and native feature words are unchanged; source intrinsics remain refused pending executable layout/IR/VM qualification. See [plan scope and contract](reference/generic-collection-layouts-v2.md).

## 2026-11-16: C1 generic package-owned map storage

Added typed ordered maps consuming generic snapshots without converting or guessing declaration ownership. New/get/insert/remove/snapshot/iteration/equality retain exact value proof and bounded comparison profiles. Aggregate result admission covers every copied descendant, including updated map plus removed value, before any entry copying. Tests include real multi-file package values, owner/type refusal, resource boundaries and 1,296 oracle histories. See [storage contract](reference/generic-collection-maps-v2.md). Source/layout/IR/VM/native qualification remains open.

## 2026-11-16: C1 generic package-owner value bridge

Added proof-carrying snapshots captured only from their own generic VM outcomes, with bounded subtree selection, exact semantic type tokens, key-domain inspection and structural equality. Package declaration owners, aliases and phantom generic arguments remain significant. Copies atomically admit existing generic node/label units before allocation. No foreign-table or name-based value constructor is exposed. See [bridge scope and costs](reference/generic-collection-values-v2.md); collection storage/source/IR/VM/native admission remains open.

## 2026-11-16: C1 sealed checked-record owners

Added checked-environment record IDs and an exact typed constructor, preserving ownership through copied/extracted values. Opaque maps now accept sealed record leaves and transitive enum payload records; name-only records remain refused. Record association comparison charges each field-name candidate search. Existing legacy public Value and name-only record events remain unchanged. See [ownership and cost contracts](reference/runtime-record-owners-v2.md). Generic collection compiler/backend integration remains open.

## 2026-11-16: C1 nominal enum map values

Extended opaque map leaves with sealed checked enum IDs, preserving environment ownership even for empty maps/arrays. Bounded ingress recounts all wrappers, owned type/variant labels and payload descendants before any result copying. Record payloads remain refused transitively until record-owner evidence exists. Tests cover ownership, atomic event boundaries, payload work and recursive enum snapshots. See [checked enum leaves](reference/runtime-maps-v2.md#checked-enum-value-leaves).

## 2026-11-16: C1 opaque typed map foundation

Added private ordered maps with exact primitive/array value ingress, retained empty-map type descriptors, association equality and full descendant costs before copying. Removal admits the updated map and removed value together. Shared finite work covers key scans, bounded ingress, planning, copying and value comparisons. Nominal values and source/IR/VM/native integration remain open. See [API and cost table](reference/runtime-maps-v2.md).

## 2026-11-16: C1 opaque runtime set foundation

Added private homogeneous primitive-key sets with ordered snapshots, missing-key Options, membership equality and complete node/text admission before copying. A finite shared helper-work allowance covers scans, comparisons and result copies. No existing CLI, VM value, feature word or legacy event changes. See [API costs and remaining integration](reference/runtime-sets-v2.md).

## 2026-11-16: C1 source reference collections

Added the snapshot collections package, an independent consumer and regression coverage for ordering, logical equality, snapshots, malformed records, Key bounds and VM limits. Package-wide explicit body type arguments now have a finite 4096 allowance; standalone/per-list defaults are preserved. See [package API and limitations](../stdlib/snapshot-collections/README.md). Intrinsic C1 and G13 remain open.

## 2026-11-15: G13 E2 host-free Rust execution of generic IR

Added a real Rust executor for sealed generic IR from zero-argument roots, with
iterative invocation frames and private flat owned value arenas. The current
body profile executes calls/recursion, branches/loops/short-circuiting, primitive
arithmetic/equality/String operations, arrays/records/enums, payload matching,
field/index snapshots and mutable local/indexed replacement. Arena compaction
preserves cached subtree intervals and independent snapshots across repeated
writes; declaration-order record equality ignores physical initializer order.
Returned, overwritten and failed deep values clean up without recursive Rust
value destruction. Borrowed result inspection retains the original checked IR.

All frames share existing instruction/materialization/control fuel plus explicit
work, active-local and active-operand bounds; depth remains in 1..=256. Defaults
are finite and do not alter older API/CLI policies. Existing logical wrapper,
String/nominal-label, snapshot, zero-cost widening/move/overwrite/return accounting
is preserved. Bounds and checked Int arithmetic refuse; runtime Float behavior
preserves the earlier IEEE contract. Cancellation/zero elapsed control refuse
before entry allocation. The API grants no host services or unchecked external
arguments and never returns partial success or falls back to another engine.

All 326 generic integration tests across 45 targets and 10 focused generic unit
tests passed (336 targeted tests), including 9 new production-runtime regressions.
Tests cover actual factorial/loops/short-circuit execution, compounds, enum payloads,
parent/callee snapshot isolation, repeated replacement, 2,000-level copy/equality/
inspection/drop, exact/one-under shared policy and cooperative/frame refusals.
Strict all-target/all-feature Clippy, rustfmt, whitespace and documentation checks
passed (276 Markdown files / 1097 local links).
Verification: `target/checked-evidence/g13-generic-runtime-verification.json`.
Changes remain local/unpushed; no current full-suite/cross-platform qualification
is claimed. Source/program/package/CLI and native/JavaScript integration, validated
external argument ingress, standard Option/Result and structured errors remain
open. G13 E2 stays incomplete; Task Manager remains paused.

## 2026-11-15: G13 E2 typed generic instruction/control-flow lowering

Added owned typed stack IR for every concrete function instance, covering exact
constants/Unit, binding snapshots, local/indexed replacement, explicit conversions,
primitive/structural operations, arrays, nominal constructors/fields/indexes,
concrete calls, branches, loops, match dispatch and returns. Iterative expression/
statement lowering preserves source evaluation order, short-circuit RHS skipping,
loop re-evaluation and one match scrutinee snapshot. Labels resolve to function-
local instruction addresses; match targets begin with their exact tag/payload bind.
A terminal sentinel detects missing exits rather than falling out of a function.

All function/slot/callee tables and instruction structures are checked before
reachable typed CFG validation. Canonical persistent stacks require matching
layout sequences at joins, including equal-height/different-type rejection,
without copying full stacks per instruction. Returns consume exactly one result.
Unreachable code retains sealed source/type facts and receives structural checks.
Finite function/instruction/slot/operand/label/target/pending-frame/stack-node/depth/
work allowances admit fan-out and call-map storage before allocation. Refusal
publishes no partial IR and has no legacy/execution fallback. Source spans and
immutable literal payloads retain their original owners.

All 317 generic integration tests across 44 targets and 10 focused generic unit
tests passed (327 targeted tests), including 8 new integration and 2 new private
negative regressions. An independent scalar-only test probe verifies loop totals,
short-circuit skipped failures and recursive factorial; it is not a production VM.
Strict all-target/all-feature Clippy, rustfmt, whitespace and documentation checks
passed (275 Markdown files / 1092 local links).
Verification: `target/checked-evidence/g13-generic-ir-verification.json`.
Changes remain local/unpushed; no current full-suite/cross-platform qualification
is claimed. Production generic runtime/backend execution, value/resource policy,
source/program/package/CLI integration and structured errors remain open. G13 E2
stays incomplete; Task Manager remains paused.

## 2026-11-15: G13 E2 nominal constructor/field/match plans

Added sealed instance-specific plans linking nominal source operations to exact
logical layouts. Record operands preserve source evaluation order while naming
declaration-order slots and retaining explicit source/target conversion edges.
Enum tags/payloads keep nullary/Unit shape. Field reads retain the original
receiver and exact record slot/result layout. Source operands must belong to the
selected arena and precede their consuming expression; no conversions are inferred.

Match plans retain one source scrutinee read, immutable payload destinations and
source-order arms plus exhaustive tag-to-arm dispatch. Arm ranges are contiguous,
bounded and source-contained, including nested facts; stale ranges cannot absorb
statements after an arm. Nested matches and parent-local replacement retain
separate scrutinee identities. Plans include unreachable operations and are sparse
metadata, not an executable instruction stream or jump table. Original lexical/
return-flow proofs remain retained. All instances/plans/fields/operands/arms/tag
entries and source/range processing work consume cumulative finite allowances;
coverage storage is admitted before allocation and refusal returns no partial plan.

All 309 generic integration tests across 43 targets and 8 focused generic unit
tests passed (317 targeted tests), including 8 new integration and 2 new private
negative regressions. Strict all-target/all-feature Clippy, rustfmt, whitespace
and documentation checks passed (274 Markdown files / 1087 local links).
Verification: `target/checked-evidence/g13-generic-construction-verification.json`.
Changes remain local/unpushed; no current full-suite/cross-platform qualification
is claimed. Executable generic IR/control-flow lowering, backend/runtime value
allocation/snapshot/bounds behavior, package linking and structured errors remain
open. G13 E2 stays incomplete; Task Manager remains paused.

## 2026-11-15: G13 E2 finite logical runtime layouts

Added sealed backend-neutral primitive/array/record/enum layout graphs from decoded
concrete generic proofs. Instance type arguments (including phantoms), value
parameters, results, bindings and expressions map into one exact normalized table.
Record slots and enum tags/payloads preserve declaration order, nominal identity
and nullary/Unit shape. Original source/alias provenance and arena-owned lookups
remain retained. Register-before-expansion closes recursive records/enums through
finite indexed edges without allocating recursive values or choosing a native ABI.

Function instances and newly discovered nominal type instances share the approved
1,024 standalone / 4,096 package-profile cap. Expanding nominal recursion refuses
on finite instance/depth/work admission, including signatures producing little
code. Record/member/edge/reference, generated substitution/key and exact linear
lookup work budgets remain cumulative. Independent input/member arena limits are
checked before temporary depth/mapping allocations, including alias-discarded
nodes. Every failure returns no partial or unresolved layout table and no fallback.

All 301 generic integration tests across 42 targets and 6 focused generic unit
tests passed (307 targeted tests), including 9 new layout regressions. Strict
all-target/all-feature Clippy, rustfmt, whitespace and documentation checks passed
(273 Markdown files / 1082 local links).
Verification: `target/checked-evidence/g13-generic-layouts-verification.json`.
Changes remain local/unpushed; no current full-suite/cross-platform qualification
is claimed. Constructor/field/match execution plans, executable generic lowering/
backends, runtime allocation/snapshot/bounds behavior, package linking and structured
errors remain open. G13 E2 stays incomplete; Task Manager remains paused.

## 2026-11-15: G13 E2 decoded generic literal payloads

Added sealed source-backed primitive payload tables for the complete concrete
generic graph. Exact original expression ranges are relexed through the shared
lexer and must contain one literal with balanced grouping/trivia only. Int range,
finite Float bits, Bool and decoded UTF-8 values retain original source identities;
contextual conversions remain explicit. Lexer diagnostic locations translate back
to original multiline/Unicode function sources. No new literal syntax, Unit
literal, expression evaluation or executable backend path is introduced.

Original function instances share immutable literal facts/String payloads. Unique
source facts, instance references, source bytes/tokens including EOF, retained
decoded UTF-8 bytes and work have cumulative limits, with independent fragment and
grouping caps. Every reference is checked against its concrete expression type.
Unreachable literals remain included and foreign/nonliteral ID lookup refuses.
All failures return no partial decoded graph.

All 292 generic integration tests across 41 targets and 6 focused generic unit
tests passed (298 targeted tests), including 8 new integration and 2 new private
source-shape/diagnostic regressions. Strict all-target/all-feature Clippy, rustfmt,
whitespace and documentation checks passed (272 Markdown files / 1077 local links).
Verification: `target/checked-evidence/g13-generic-literals-verification.json`.
Changes remain local/unpushed; no current full-suite/cross-platform qualification
is claimed. Runtime layouts, constructor/match plans, executable lowering/backend
integration, package linking and structured errors remain open. G13 E2 stays
incomplete; Task Manager remains paused.

## 2026-11-15: G13 E2 concrete generic body rechecking

Added sealed concrete signature/binding/expression type tables for every instance
in a finite specialization graph. Exact original source/table/body owners remain
retained; lookup selects an instance before using a symbolic binding/expression ID.
The new stage rechecks primitive operations, explicit conversions, array contexts,
mutable replacement, concrete call targets, nominal fields/constructors, enum
payloads/matches and return contexts. Function/nominal Key constraints are checked
again. Recursive callees use prebuilt concrete signatures; no recursive body pass
or execution fallback is introduced. Original lexical/return-flow proofs remain
sealed and source/control-flow shape stays unchanged.

Found and fixed a concrete-substitution boundary for parameter-independent fields
whose aliases discard type arguments: symbolic arenas can retain unused foreign
declaration owners. Bounded original-root projection removes only unreachable
nodes before exact-owner substitution, preserves provenance and charges its copies
against shared type/node/edge/work limits. Reachable foreign parameters still
refuse. Final substituted graphs must be fully concrete. Temporary member and
projection contexts share cumulative graph admission; independent substitution/
comparison profiles remain active.

All 284 generic integration tests across 40 targets and 3 focused consistency
unit tests passed (287 targeted tests), including 12 new integration and 3 private
negative regressions. Strict all-target/all-feature Clippy, rustfmt, whitespace and
documentation checks passed (271 Markdown files / 1072 local links).
Verification: `target/checked-evidence/g13-generic-concrete-bodies-verification.json`.
Changes remain local/unpushed; no current full-suite/cross-platform qualification
is claimed. Literal decoding, nominal/runtime layouts, executable lowering/backend
integration, package linking and structured propagation remain open. G13 E2 stays
incomplete; Task Manager remains paused.

## 2026-11-15: G13 E2 finite concrete generic call discovery

Added a bounded nongeneric root syntax adapter sharing original-source header/
annotation/body admission and distinct empty parameter ownership. The original
explicit-generic parser remains strict. Checked plain main can seed this library
pipeline; generic main and public generic Program compilation remain unavailable.

Added sealed finite concrete function-call closure discovery from checked symbolic
bodies. Caller-owned substitutions retain source/alias provenance and reject any
remaining symbolic nodes. Exact normalized argument vectors preserve nominal
heads/order and deduplicate aliases. Instances register before traversal so direct
and mutual recursion close; expanding recursion refuses on finite instance/type/
work limits without partial results or fallback. All source calls, including
unreachable ones, are visited. Duplicate candidates consume cumulative generated
argument/type/key/work allowances before reuse; cache lookup equality is metered.
Defaults retain the approved 1,024 standalone / 4,096 explicit package-profile
instance caps, including the root. This API does not load/link package sources.

All 272 generic tests across 39 targets passed, including 10 new discovery/root
adapter regressions, plus strict all-target/all-feature Clippy, rustfmt, whitespace
and documentation checks (270 Markdown files / 1067 local links).
Verification: `target/checked-evidence/g13-generic-specialization-verification.json`.
Changes remain local/unpushed. No current full-suite or cross-platform qualification
is claimed. Concrete signature/body operation rechecking, nominal/runtime layouts,
executable lowering/backend integration and structured propagation remain open.
G13 E2 stays incomplete; Task Manager remains paused.

## 2026-11-15: G13 E2 symbolic generic match bodies

Integrated original-token matches with active lexical scrutinee lookup, one
checked read, exhaustive nominal coverage and exact substituted payload contexts.
Immutable arena-owned payload IDs stay isolated to each arm; ordinary shadowing,
parent mutable locals, nested matches/calls and all-arm return coverage are checked.
All unreachable/unused arm bodies are inspected. Private flat parser overlays
preserve Program grammar and drain temporary arm ASTs iteratively. Payload graphs,
ASTs, bindings, scope copies and work share cumulative body budgets; per-match
header/arm and per-payload limits remain finite. Standalone header proofs retain
their narrower contract through a shared private coverage checker.

All 262 generic tests across 38 targets, 27 parser tests and 26 formatter/typed-array
regressions passed (315 targeted tests), plus strict all-target/all-feature Clippy,
rustfmt, whitespace and documentation checks (269 Markdown files / 1062 local links).
Verification: `target/checked-evidence/g13-generic-match-bodies-verification.json`.
Changes remain local/unpushed. No current full-suite or cross-platform qualification
is claimed. Finite specialization, executable generic lowering/runtime/backend
integration and structured error propagation remain open; G13 E2 stays incomplete.

## 2026-11-15: G13 E2 exhaustive generic enum pattern headers

Added sealed standalone pattern/type coverage for an explicitly selected checked
enum binding, including exact arena/name/nominal checks, every-variant coverage
and substituted payload types. Nullary/Unit patterns remain distinct. Source/header
syntax and cumulative/per-payload graph/work quotas bound admission; temporary
ordinary arm ASTs drain iteratively and are not published as checked bodies.
Active match-site scope, arm typing/return coverage and runtime plans stay open.
All 252 focused generic tests across 37 targets passed, plus strict Clippy,
rustfmt, whitespace and documentation checks (268 Markdown files / 1057 local links).
Verification: `target/checked-evidence/g13-generic-enum-patterns-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 explicit symbolic enum construction

Added original-source `Enum::<T>::Variant(...)` with checked nominal arguments,
variant ownership, zero/one payload shape and contextual payload substitution.
Nullary and Unit payloads stay distinct. Shared nominal-head checks preserve
record behavior; flat Enum facts keep original variant/type/value ranges and IDs.
Enum count, shared input/generated/payload-context and body work/comparison
ledgers remain cumulative. Match plans, specialization and execution stay open.
All 245 generic tests across 36 targets, 27 parser tests and 26 formatter/typed-array
regressions passed (298 targeted tests total), plus strict Clippy, rustfmt, whitespace
and documentation checks (267 Markdown files / 1052 local links).
Verification: `target/checked-evidence/g13-generic-enum-construction-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 explicit symbolic record construction

Added original-source `Record::<T>{...}` syntax in the private generic adapter,
validated nominal type heads and complete unique/known field coverage, and
substituted contextual field checking. Flat Record facts retain source initializer
order, declaration indices, value arena IDs and conversions. Constructor type
views share the existing function source without text rewriting. Constructor
count, shared explicit-input/generated ledgers, field substitution and body
comparison/work budgets apply cumulatively. Runtime/layout integration stays open.
All 236 generic tests across 35 targets, 27 parser tests and 26 formatter/typed-array
regressions passed (289 targeted tests total), plus strict Clippy, rustfmt, whitespace and documentation
checks (266 Markdown files / 1046 local links). Grouped record literals retain
original head metadata and compose with source-backed generic calls.
Verification: `target/checked-evidence/g13-generic-record-construction-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 source-backed symbolic generic body calls

Connected original explicit root call ASTs and type-list metadata to caller-scoped
argument checking, callee/bound matching, signature substitution and contextual
value matching. Added flat Call facts with arena-owned values and cumulative
call/input/generated ledgers plus shared body work/comparison admission. Nested
calls, contextual arrays and recursion are symbolic only. Active value shadowing,
unused/unreachable errors and original source provenance remain checked. Private
index probes roll metadata back, enforce depth and clean discarded ASTs iteratively.
Public Program/CLI behavior, specialization and execution remain unchanged/open.
All 227 generic tests across 34 targets, 27 parser tests and 26 formatter/typed-array
regressions passed (280 targeted tests total), plus strict Clippy, rustfmt, whitespace
and documentation checks (265 Markdown files / 1040 local links).
Verification: `target/checked-evidence/g13-generic-body-calls-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 symbolic body arena identity

Added private arena ownership to binding/expression IDs and checked lookup paths,
preventing interchange between separate checks of one signature. Body clones
retain identity, and value matching rejects cross-arena expressions. Atomic
compare/exchange refuses exhausted IDs without wrap/reuse. This prepares separate
call-source arenas without introducing runtime handles or executable calls.
All 216 generic tests across 33 targets plus the isolated arena-exhaustion unit
test passed (217 focused tests), along with strict Clippy, rustfmt, whitespace and documentation
checks (264 Markdown files / 1034 local links).
Verification: `target/checked-evidence/g13-generic-arena-identities-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 original-token call value expressions

Added a private original-token expression prefix adapter and exact range checking
for call envelope values. Parsed ASTs retain original call coordinates without
source/token rewriting. Postparse root/node/edge/work admission and existing
source/token/parser bounds apply; shared AST cleanup drains iteratively.
Caller-scope typing, source-call facts, nested generic expressions and execution stay open.
All 214 generic tests across 33 targets and 52 parser/legacy regressions passed
(266 targeted tests total), plus strict Clippy, rustfmt, whitespace and documentation checks
(263 Markdown files / 1028 local links). Added a local postparse operator guard
for assignment-like forms accepted by the legacy raw expression parser.
Verification: `target/checked-evidence/g13-generic-call-expressions-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 source-backed generic call envelopes

Added explicit generic call envelope parsing with original callee/type/value
ranges, qualified path syntax, grammar-checked types and opaque balanced value
fragments. Type nodes relocate into original call coordinates without text edits
and feed existing caller-scope checking. Whole-call/name/value/depth and type-list
limits remain independent. Body expression/call integration and execution stay open.
All 208 focused tests across 32 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (262 Markdown files / 1023 local links).
Verification: `target/checked-evidence/g13-generic-call-syntax-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 generic value-argument type matching

Added sealed matching of supplied caller expression IDs against substituted
callee parameters, retaining original body/argument IDs and explicit scalar
widening. Caller/body/expression owners and exact value counts are checked.
Cumulative/per-comparison pairs/edges/work refuse exhaustion without type
decisions. This is compatibility evidence, not source-call association or execution.
All 201 focused tests across 31 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (261 Markdown files / 1018 local links).
Verification: `target/checked-evidence/g13-generic-call-values-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 bounded callee signature substitution

Added sealed signature instantiation after caller/callee type matching. Exact
parameter substitution preserves caller/nominal identity and per-node argument,
callee and alias provenance. Total/per-type node/edge/work/depth admission and
annotation counts bound flat graph copies. Implicit Unit remains distinct.
Value matching, checked body calls, concrete body rechecking and execution stay open.
All 195 focused tests across 30 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (260 Markdown files / 1013 local links).
Verification: `target/checked-evidence/g13-generic-signature-instantiation-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 generic callee type matching

Added sealed type-parameter matching for root caller/callee signatures with exact
table/environment/caller-scope identity checks, explicit arity and expanded Key
proofs. Matching work and binding count have independent limits. Foreign owners
and partial mappings are refused. Signature/value matching, module visibility,
body call facts, specialization and execution remain open.
All 188 focused tests across 29 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (259 Markdown files / 1008 local links).
Verification: `target/checked-evidence/g13-generic-call-binding-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 caller-scope explicit type arguments

Added sealed caller-scoped type-argument checking against complete definitions,
including names, type-head arities, aliases and declared Key constraints. Original
list ranges and caller identities survive admitted syntax subarena copying.
Cumulative input/copy/generated/work limits complement per-argument expansion
caps. Callee count/bounds/value matching, call facts and execution remain open.
All 182 focused tests across 28 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (258 Markdown files / 1003 local links).
Verification: `target/checked-evidence/g13-generic-argument-checking-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 explicit type-argument list syntax

Added source-owned `::<T,E>` parsing with a shared flat type arena and ordered
argument roots. Existing grammar and original coordinates are retained; source,
token, node, edge, name, depth and argument budgets apply across the list.
This is syntax only: callee/type binding, arity/bounds, call facts, specialization
and execution remain open. Existing generic CLI strictness is preserved.
All 176 focused tests across 27 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (257 Markdown files / 998 local links).
Verification: `target/checked-evidence/g13-generic-type-arguments-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 composite record field substitution

Added composite array/nominal field substitution with validated environment,
nominal/parameter ownership and postorder argument mapping. Added independent
field node/edge/work/depth caps and cumulative generated-node/edge body ledgers.
Composed types retain per-node input sources; `node_source` resolves each origin
without confusing receiver and declaration fragments. Calls/execution stay open.
All 170 focused tests across 26 generic targets passed, plus strict Clippy,
rustfmt, whitespace and documentation checks (256 Markdown files / 993 local links).
Verification: `target/checked-evidence/g13-generic-field-substitution-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 direct field-parameter projection

Added direct record-parameter field reads through validated receiver argument
projection, preserving caller parameter IDs, source/provenance and shared arenas.
Nominal identity, parameter ownership and argument ordinal are verified. No
composite substitution arena is generated. Field writes remain disallowed by
existing language semantics; composite fields/calls/execution remain open.
All 164 focused tests across 25 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (255 Markdown files / 987 local links).
Verification: `target/checked-evidence/g13-generic-field-arguments-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 parameter-independent symbolic record fields

Added checked record field reads preserving nominal/receiver/field identity and
original ranges. Bounded iterative reachable-type inspection refuses fields
requiring record parameter substitution, even for concrete receiver arguments.
Concrete array and chained record fields compose with existing checks. No runtime
layout, field writes, record construction or generic execution is introduced.
All 158 focused tests across 24 generic targets passed, plus strict Clippy,
rustfmt, whitespace and documentation checks (254 Markdown files / 982 local links).
Verification: `target/checked-evidence/g13-generic-field-bodies-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 context-typed symbolic arrays

Added nested/empty array literals using expected types from typed locals, returns
and direct/indexed assignments. Items retain source order and explicit scalar
widening; existing aggregate values are not coerced. Context projection shares
validated immutable type owners and creates no synthetic arena. Typed local
annotations now check before initializers without changing value binding scope.
Inferred array literals, generic calls and executable integration remain open.
All 153 focused tests across 23 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (253 Markdown files / 977 local links).
Verification: `target/checked-evidence/g13-generic-array-literals-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 symbolic indexed assignment

Added direct mutable array element replacement with concrete Int indexes, exact
element types and explicit scalar widening. Retained source/binding/operand
identity without fabricating element reads. Immutable/nested targets and invalid
replacements remain refused, including unreachable writes. Runtime snapshot
ownership, bounds and generic execution remain future integration.
All 147 focused tests across 22 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (252 Markdown files / 971 local links).
Verification: `target/checked-evidence/g13-generic-index-assignment-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 read-only symbolic indexing

Added array reads with concrete Int indexes and exact element types, including
opaque parameters, nested arrays and transparent aliases. A private validated-edge
projection shares immutable arenas and preserves original owners/provenance.
Existing expression/comparison/work budgets remain active. No bounds proof, array
construction, indexed mutation or generic execution is introduced.
All 141 focused tests across 21 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (251 Markdown files / 964 local links).
Verification: `target/checked-evidence/g13-generic-index-bodies-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 symbolic while loops

Added concrete-Bool while typing, loop-local scopes, fixed outer assignment
identity and conservative return coverage. False/unreachable bodies are checked.
Heap-worklist traversal visits loop bodies once; flat ranges preserve structure
without runtime execution. Scope copies consume work admission before allocation.
Calls, specialization, backedge lowering and generic execution remain open.
All 135 focused tests across 20 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (250 Markdown files / 959 local links).
Verification: `target/checked-evidence/g13-generic-loop-bodies-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 symbolic conditionals

Added concrete-Bool `if`/`else` checking, branch-local scope restoration, fixed
parent assignment identity and conservative all-path return coverage. Every
branch is checked, including literal-dead and unreachable branches. Traversal
uses a heap worklist; branch facts are flat ranges, and scope copies consume
semantic work admission before allocation. Loops/calls/execution remain open.
All 129 focused tests across 19 generic targets passed, plus strict Clippy, rustfmt, whitespace
and documentation checks (249 Markdown files / 952 local links). Identifier
conditions use existing parentheses to disambiguate record literal syntax.
Verification: `target/checked-evidence/g13-generic-conditional-bodies-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 symbolic expression statements

Added discarded-result statements for existing checked expressions, retaining
source/type/binding identity without conversions or fabricated locals. Non-Unit
return coverage remains mandatory; unreachable and discarded expressions are
fully checked. Calls, control flow, specialization and execution remain open.
All 123 focused tests across 18 generic targets passed, plus strict Clippy, formatting,
whitespace and documentation checks (248 Markdown files / 947 local links).
Verification: `target/checked-evidence/g13-generic-expression-statements-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 mutable symbolic locals

Added inferred/explicit `let mut` and direct local assignment with fixed symbolic
types, retained binding/target ranges and explicit Int-to-Float replacement
conversion. Parameters and ordinary locals remain immutable. Shadowing and
unreachable errors remain checked; aggregate targets remain refused. No runtime
reference/storage or snapshot ownership changes. Generic execution stays open.
All 118 focused tests across 17 generic targets passed; strict Clippy, rustfmt, whitespace and
documentation checks (247 Markdown files / 942 local links) passed.
Verification: `target/checked-evidence/g13-generic-mutable-bodies-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 concrete String symbolic expressions

Added concrete String concatenation and lexical ordering with source-owned
operands and cumulative expression/work budgets. Transparent aliases qualify;
opaque parameters and implicit formatting do not. No concatenation allocation
or evaluation occurs. Existing runtime allocation admission must be preserved
when generic execution is added. Calls, controls and specialization remain open.
All 112 focused tests across 16 generic targets passed, plus strict all-target/
all-feature Clippy, rustfmt, whitespace and documentation checks (246 Markdown
files / 935 local links).
Verification: `target/checked-evidence/g13-generic-string-bodies-verification.json`.
Changes remain local/unpushed; no current full-suite qualification claimed.

## 2026-11-15: G13 E2 Boolean symbolic body expressions

Added bounded concrete Bool `&&`/`||` typing with original operand identity and
source spans. Both operands must check even when runtime short-circuiting would
skip one. Transparent Bool aliases qualify; opaque Key parameters do not.
Executable short-circuit lowering and generic execution remain open.
All 107 focused tests across 15 generic targets passed. Documentation targets:
245 Markdown files / 929 local links.
Verification: `target/checked-evidence/g13-generic-logical-bodies-verification.json`.
Changes remain local and unpushed; no current full-suite claim.

## 2026-11-15: G13 E2 concrete numeric symbolic expressions

Added concrete Int/Float arithmetic and ordering to symbolic generic bodies,
including explicit mixed-operand conversions and cumulative work/expression
admission. Opaque parameters remain refused. This stage does not evaluate or
lower arithmetic; runtime error checks and generic execution remain open.
All 101 focused tests across 14 generic targets passed; strict Clippy, rustfmt,
whitespace and documentation checks (244 Markdown files / 922 local links) passed.
Results are recorded in `target/checked-evidence/g13-generic-numeric-bodies-verification.json`.
No current full-suite qualification is claimed. Changes remain local/unpushed.

## 2026-11-15: G13 E2 explicit immutable generic local annotations

- Extended the symbolic body profile with explicit immutable local types, including
  generic applications and transparent aliases. Checked names/arity/Key bounds
  under function-local parameter ownership and compared initializer types before
  introducing shadowing bindings. Concrete scalar widening is an explicit let edge;
  binding types retain the declared expected type.
- Added a private original-token local-type grammar adapter. Public legacy Program
  parsing and existing block parsing remain strict. Adjacent type-end/assignment
  >= handling preserves exact type ranges without changing expression comparisons.
  Extended annotations are independently parsed/resolved before any proof publishes.
- Added cumulative annotation count/source/token/node/edge/name/generated budgets,
  remaining per-fragment/expansion caps and shared body work/comparison admission.
  Preserved full-source fragment and separate inner alias provenance in errors.
- Validation: 94 focused generic tests plus 26 parser, 16 v2 formatter and 10 legacy
  typed-array tests passed (146 targeted tests total). Strict all-target/all-feature
  Clippy, rustfmt and documentation links passed. The previous 1,300-test full-suite
  baseline was not rerun for this slice.
- Mutation, calls, controls, aggregate construction/access/coercions, concrete
  specialization and generic execution remain open, alongside other G13 phases.
- Evidence: `target/checked-evidence/g13-generic-local-annotations-verification.json`.

## 2026-11-15: G13 E2 initial symbolic copy/return/equality bodies

- Checked every body in a complete signature table under an explicit initial
  profile: value reads/literals, inferred immutable locals, returns and structural
  equality. Opaque types remain identity-based; existing concrete scalar numeric
  widening is retained as explicit context metadata rather than assumed for T.
- Parsed original body token suffixes without synthetic programs/source rewriting.
  Retained flat sealed source-owned statement/expression/binding facts, preserving
  initializer-before-shadowing resolution, Unit fallthrough/void-return distinction
  and return coverage. Unreachable statements are still checked.
- Added cumulative source/token/postparse-AST/fact/binding/text/type-comparison/work
  admission, independent comparison caps and iterative AST inspection/cleanup.
  Literal ranges/finiteness are checked. Unsupported constructs fail completely.
- Validation: 87 focused generic tests, strict all-target/all-feature Clippy,
  rustfmt and documentation links passed. The previous 1,300-test full-suite
  baseline was not rerun for this slice.
- This is symbolic evidence for the copy/equality profile, not concrete executable
  IR or specialization. Calls, aggregate conversions/construction, controls,
  mutation/typed locals, matches and remaining G13 phases stay open. Generic CLI
  execution remains blocked.
- Evidence: `target/checked-evidence/g13-generic-copy-bodies-verification.json`.

## 2026-11-15: G13 E2 exact type equivalence and normalized keys

- Added iterative expanded-root comparison with memoized node pairs, preserving
  nominal registry/parameter-owner identities and ordered arguments. Alias-erased
  roots compare independently of arena indices, sharing, provenance or unused nodes.
- Added deterministic left-to-right structural interning for exact in-process
  type keys. Key equality uses complete structure/IDs, not hashes alone; visited
  input nodes, canonical nodes/edges, pending frames and work are independently
  admitted. Shared immutable nodes avoid copying index/output payloads.
- Keys are not persistent/native codecs, body/type-validity proofs or code
  specialization results. Runtime ownership and generic source refusal stay intact.
- Validation: 77 focused generic tests, strict all-target/all-feature Clippy,
  rustfmt and documentation links. The prior 1,300-test full-suite baseline was
  not rerun. Tests cover equal indices with unequal types, alias/DAG equivalence,
  foreign owners, exact/one-under caps and deep iterative array handling.
- Symbolic body checking, call plans, specialization and remaining G13 phases
  stay open. Evidence: `target/checked-evidence/g13-type-equivalence-verification.json`.

## 2026-11-15: G13 E2 sealed generic signature checking

- Checked every supplied root generic function parameter/return annotation against
  complete checked type definitions. Retained symbolic expanded types and original
  scope identities, with no fabricated annotation node for implicit Unit.
- Rejected duplicate functions, builtin conflicts, primitive-name type parameters
  and generic main (entry has no explicit generic-argument selection). Assigned
  owner-scoped function IDs only after complete table success; foreign IDs refuse.
- Added cumulative function/value/metadata/source/name/generated-node/edge/work
  admission and remaining per-annotation expansion caps. Signature proofs retain
  the full checked type context; annotation-use arrays now share immutable storage.
- Validation: 69 focused generic tests, strict all-target/all-feature Clippy,
  rustfmt and documentation links passed. The previous 1,300-test full-suite
  baseline was not rerun for this slice.
- Bodies remain explicitly opaque and may contain invalid statements/calls. This
  is not checked function body/IR or generic execution evidence. Body checking,
  specialization and remaining G13 library/host/package phases stay open.
- Evidence: `target/checked-evidence/g13-generic-signatures-verification.json`.

## 2026-11-15: G13 E2 complete type-definition annotation checking

- Required exactly one original alias/record/enum definition per registered type,
  including unused definitions. Matched category/parameter owners and published
  sealed checked definitions in registry order, with independent retained owners.
- Symbolically expanded every field/payload annotation and checked names, arities
  and Key constraints. Empty enums refuse; nullary and Unit payloads remain
  distinct. Nominal recursive references are retained without layout unfolding.
- Enforced cumulative declaration/member/metadata/source/name/generated-node/
  edge/work ledgers in addition to remaining per-annotation expansion caps.
  Preserved full-source member ranges and inner alias provenance in bounded errors.
- Validation: 62 focused generic tests, strict all-target/all-feature Clippy,
  rustfmt and documentation links. The prior 1,300-test full-suite baseline was
  not rerun for this slice. Tests cover unused invalid definitions, wrong owners,
  complete coverage, exact/one-under quotas and nominal-head capture avoidance.
- This is type-definition annotation checking, not function/body checking, runtime
  layout/constructors/matching or specialization. Generic source execution and
  remaining G13 phases stay open.
- Evidence: `target/checked-evidence/g13-generic-declarations-verification.json`.

## 2026-11-15: G13 E2 prepared transparent alias expansion

- Attached every alias target to its exact registered parameter owner. Validated
  target names/arity, rejected direct/indirect/nested/growing cycles iteratively,
  and symbolically checked all alias targets before environment publication.
- Added bounded identity-based substitution into immutable compiler type DAGs.
  Expanded arguments now prove Key through transparent aliases; unproven symbolic
  bounds refuse even if one concrete use could succeed. Nominal heads remain
  intact, aliases disappear and original input/target provenance is retained.
- Admitted referenced/resolved target metadata and cumulative generated validation
  work/nodes/edges. Dependency, expansion and substituted structural depth have
  fixed ceilings. Unused eager arguments remain charged; no drop refund/fallback.
- Kept the public header-only resolver's alias-bound refusal. Internal head-only
  traversal returns no public checked proof and is followed by expanded checking.
- Runtime value ownership, constructors/IR/execution and default generic refusal
  are unchanged. Complete record/enum/function/body checking and specialization
  remain open, alongside the remaining G13 library/host/package phases.
- Validation: 53 focused generic tests, strict all-target/all-feature Clippy,
  rustfmt and documentation links passed. The previous 1,300-test full-suite
  baseline was not rerun for this slice.
- Hashes: `target/checked-evidence/g13-generic-alias-expansion-verification.json`.

## 2026-11-15: G13 E2 bounded annotation name/arity/bound resolution

- Indexed source-owned root generic alias/record/enum headers with registry-owned
  IDs, immutable parameter owners and duplicate/primitive conflict refusal.
- Resolved complete annotation arenas into primitive/parameter/declared/array
  structures, rejecting unknown heads and wrong arities. Initial Key proof accepts
  existing Int/Bool/String and explicitly constrained symbolic parameters; arrays,
  Float/Unit and nominal compound types refuse. Unexpanded alias arguments return
  an explicit expansion-required refusal rather than an assumed Key proof.
- Added independent registry declaration/parameter/name/source admission plus
  resolved node/edge/work caps. Shared metadata avoids deep copies. IDs cannot
  wrap; foreign registry IDs refuse. Error variants distinguish source contexts.
- Validation: 44 focused generic tests, strict all-target/all-feature Clippy,
  rustfmt and documentation links passed. The prior 1,300-test full-suite baseline
  was not rerun for this slice.
- This is annotation resolution only, not complete declaration/signature/body
  checking. Alias expansion/cycles, nongeneric/module/package contexts, Byte,
  substitution/specialization and remaining G13 phases stay open.
- Evidence: `target/checked-evidence/g13-generic-type-resolution-verification.json`.

## 2026-11-15: G13 E2 generic function header attachment

- Attached one type-parameter owner across explicit value-parameter and return
  annotation syntax. Retained source-order value names, declaration/name ranges,
  export intent, omitted return intent and original body source without copying it.
- Added cumulative header name/source/node/edge/use ledgers, independent value
  parameter admission and separate body token/depth limits with fixed ceiling 128.
  Body delimiter scanning is iterative and retains no invented semantic facts.
- Bodies are explicitly opaque: lexically valid balanced text may contain invalid
  statements/unknown names. This API is not checked function syntax or execution
  evidence. Missing annotations, duplicate values, malformed/truncated/extra input,
  applied type parameters and body quota exhaustion refuse completely.
- Validation: 37 focused generic grammar/ownership/attachment tests, strict
  all-target/all-feature Clippy, rustfmt and documentation links passed. The prior
  1,300-test full-suite baseline was not rerun for this slice.
- Root attachment profiles now cover aliases, records, enums and function headers.
  Semantic name/arity/bounds/body checking, specialization and remaining G13 phases
  stay open; default source checking still refuses generic executable programs.
- Evidence: `target/checked-evidence/g13-generic-function-attachment-verification.json`.

## 2026-11-15: G13 E2 generic enum attachment

- Added root generic enum syntax with one parameter owner across nullary and
  single-payload variants. Retained original declaration/variant/payload ranges,
  export intent and full-source span/error mapping. Unit payloads remain distinct
  from nullary variants; foreign identities and nullary payload lookups refuse.
- Enforced cumulative variant/name/source/type-node/type-edge/use ledgers with
  independent parameter/annotation profiles. Nullary names/records remain charged.
  Duplicate, malformed, tuple/named/empty-payload and truncated forms refuse.
- Validation: 31 focused generic syntax/ownership/alias/record/enum tests, strict
  all-target/all-feature Clippy, rustfmt and documentation links. The previous
  1,300-test full-suite baseline was not rerun for this slice.
- This is syntax attachment. Function attachment, semantic type/constructor/match
  checking, bounds, substitution/specialization and remaining G13 phases stay open.
  Empty raw enums may parse; executable checking still requires inhabited enums.
- Evidence: `target/checked-evidence/g13-generic-enum-attachment-verification.json`.

## 2026-11-15: G13 E2 generic record attachment

- Attached one source-owned generic parameter list across all record field type
  annotations. Retained original declaration/name/field ranges, export intent and
  full-source mapping for fragment nodes/errors. Other record owners' IDs refuse.
- Added record-wide field/node/edge/name/source/use ledgers in addition to existing
  fragment profiles. Remaining allowances cap each field before parsing/copying;
  subsequent fields cannot reset quotas. Nested generic commas remain inside types.
- Empty records/trailing commas follow existing record syntax. Duplicate fields,
  malformed/truncated/extra input and parameter applications refuse completely.
- Validation: 25 focused generic grammar/ownership/alias/record tests, strict
  all-target/all-feature Clippy, rustfmt and documentation links. The previous
  1,300-test full-suite baseline was not rerun for this slice.
- Syntax attachment does not establish semantic arity/bounds, layout, constructors,
  field access or specialization. Generic function/enum attachment and remaining
  G13 phases stay open; default source execution stays strict.
- Evidence: `target/checked-evidence/g13-generic-record-attachment-verification.json`.

## 2026-11-15: G13 E2 generic alias declaration attachment

- Added complete root generic alias syntax with source-owned declaration/name
  ranges, an attached parameter owner and bound target annotation occurrences.
  Generic aliases with equal written parameter names retain distinct identities.
- Retained exact fragment ranges and translated errors/lookup spans to original
  full-source byte/line/column coordinates. Adjacent parameter terminator/assignment
  syntax is handled in this declaration grammar without changing comparison lexing.
- Admitted full/fragment source bytes and alias/parameter/target copied names
  cumulatively before copying. Independent fragment limits and parameter-use
  quotas remain in force. Malformed, extra and unsupported forms publish no
  partial successful declaration.
- Validation: 19 focused generic grammar/ownership/attachment tests, strict
  all-target/all-feature Clippy, rustfmt and documentation links passed. The prior
  1,300-test full-suite baseline was not rerun for this slice.
- This is syntax attachment only. Function/record/enum attachment, alias resolution,
  semantic arity/bounds, specialization, errors and remaining G13 phases stay open.
- Evidence: `target/checked-evidence/g13-generic-alias-attachment-verification.json`.

## 2026-11-14: G13 E2 parameter ownership and annotation binding

- Added bounded source-owned `<T,K:std::Key>` lists with distinct owner-scoped
  parameter identities, original name/bound ranges and source-order ordinals.
  Duplicate names, unsupported bounds/defaults and malformed lists refuse.
- Bound exact unqualified parameter occurrences in admitted annotation arenas;
  qualified names remain separate and applying arguments to a parameter refuses.
  Tables retain both immutable owners without copying entire metadata arenas.
- Shared lexer admission preserves source/token (including EOF) boundaries.
  Parameter records/names and per-annotation uses have independent finite limits.
  Owner allocation uses checked compare/exchange compatible with Rust 1.74;
  exhaustion cannot wrap. Actual MSRV qualification remains separate.
- This does not enable generic declaration bodies or executable generic programs.
  Semantic arity/bounds, substitution/specialization, Option/Result and remaining
  G13 library/host/package phases stay open.
- Validation: 12 focused grammar/ownership/binding tests, strict all-target/
  all-feature Clippy, rustfmt and documentation links passed. The previous
  1,300-test full-suite baseline was not rerun for this slice.
- Evidence: `target/checked-evidence/g13-generic-parameters-verification.json`.

## 2026-11-14: G13 full checkpoint regression and E2 type grammar

- Requalified commit `3a3f1d9`: 1,294 Rust tests across all 99 Cargo targets
  passed in sequential batches. A monolithic build exhausted disk at link time;
  only rebuildable generated test binaries were released between batches.
- Added the approved E2 `Name<T,E>`/`[T]` grammar as an additive source-owned
  v2 Rust API with an immutable postorder arena and original spans. Pending
  parents, nodes, edges, copied names, tokens (including EOF), input bytes and
  fixed depth are independently admitted. No partially parsed success escapes.
- Malformed/empty/trailing forms and exact/one-under limits have regressions.
  Existing source checking/CLI still refuse unsupported generic programs.
- Final qualification passed 1,300 tests across all 100 Cargo targets, zero
  failures/ignored tests, in sequential batches against the updated Rust source.
  Strict all-target/all-feature Clippy, rustfmt and documentation links passed.
- This is syntax preparation. Generic declaration/type checking, specialization,
  Option/Result/propagation, Map/Set, binary/JSON, filesystem/time/process work and
  E1 package/backend qualification remain open. G13 is not complete.
- Evidence: `target/checked-evidence/g13-generic-type-syntax-verification.json`.

## 2026-11-14: G13 explicit enum header navigation

- Projected direct enum parameter/return annotations through each checked
  function's environment and canonical enum IDs. Array wrappers are iterative;
  references select the original final identifier and canonical declaration.
- Covered same-named module types and qualified cross-module annotations,
  exact/one-under aggregate limits and refusal to invent alias/record targets.
  Existing function/constructor/variant indices remain stable.
- Alias/local/payload/record annotation targets, field navigation, imports,
  dependency linking and later G13 phases remain open. No executable semantics
  or Task Manager behavior changes.
- Validation: 21 focused Rust tests, strict all-target/all-feature Clippy,
  formatting, legacy/v2 LSP, VSIX admission and real VS Code 1.106.0 passed.
  Exact hashes:
  `target/checked-evidence/g13-v2-enum-annotation-verification.json`.

## 2026-11-14: G13 checked record and alias outlines

- Added checked root/module record and type-alias declarations with canonical
  qualified outline names and original short-name/full-declaration ranges.
  Alias detail preserves written headers. Existing function/variant reference
  indices and the function-only projection remain unchanged.
- Extended strict LSP decoding and VS Code display mappings for Struct and
  TypeParameter (alias) kinds. Shared quotas remain all-or-nothing; oversized
  written headers refuse optional IDE facts without undoing successful checking.
- Type-use/field target evidence, imports, nested modules, dependency linking and
  the remaining G13 phases stay open. This slice changes no executable semantics.
- Validation: 19 focused Rust tests, strict all-target/all-feature Clippy,
  formatting, legacy/v2 LSP, VSIX admission and real VS Code 1.106.0 passed.
  Exact source hashes are retained in
  `target/checked-evidence/g13-v2-type-outline-verification.json`.

## 2026-11-14: G13 checked module containers in IDE outlines

- Added module declaration/name ranges and Module kind to the checked v2 symbol
  envelope, including empty modules. Retained enum target indices remain stable;
  the function-only API is unchanged. The strict LSP decoder admits Module kind.
- Module entries share aggregate item/text budgets. Exact and one-under tests
  verify all-or-nothing refusal; invalid bodies continue to clear IDE facts.
- Qualified module functions remain the executable profile. Imports, nested
  modules, dependency linking, full type shadowing and later G13 phases stay open.
- Validation: 17 focused Rust tests, strict all-target/all-feature Clippy,
  formatting, legacy/v2 LSP, VSIX admission and real VS Code 1.106.0 passed.
  The host caught and verified the extension Module-kind mapping fix.
  Exact source hashes are recorded in
  `target/checked-evidence/g13-v2-module-outline-verification.json`.

## 2026-11-14: G13 checked qualified module functions

- Linked same-file module functions through scoped type views, canonical headers,
  sealed function IDs, checked IR, VM execution, explicit v2 CLI and native hosts.
  Qualified calls respect private/exported visibility. Root main and test discovery
  remain root-only; the older single-entry API stays strict.
- Charged scoped metadata and signatures to cumulative admission budgets. Reject
  conflicting root-type shadows and enum-constructor/callable name collisions.
- Verified 84 focused Rust tests across eight targets, strict all-target/all-feature
  Clippy, formatting, protocol/legacy LSP, VSIX, package navigation, real VS Code
  and relocated Linux native execution without source or Node/PATH tools. The
  prior full-suite baseline was not rerun for this slice.
- G13 remains partial: imports, nested modules, dependency linking, full type
  shadowing and later backend/platform gates remain open. Native images still
  recheck bounded source at startup. Changes remain local and unpushed.
- Evidence: `target/checked-evidence/g13-v2-module-functions-verification.json`.

## 2026-11-14: G13 module function syntax ownership

- Extended the syntax-only parser with original module function bodies, written
  names/export intent and parallel `function_modules()` paths. Same-named bodies
  in different modules remain distinguishable without rewriting source names.
  The v1 core projection still contains type headers only, never fake executable
  enum/module bodies. Root and module syntax share function/declaration/work caps.
- The v2 formatter can now prepare module-function drafts through its existing
  token/comment/AST/fixed-point and guarded-write gates, including supported
  package selection. Semantic errors are not formatting errors; imports/nested
  modules remain outside syntax admission.
- Checked entry/program APIs use strict admission and still reject module
  functions. CLI check/run/test/IR and native source-image decoding also refuse,
  even for unused bodies. Tests exercise a file-capable run after formatting and
  verify no marker file or partial checked facts are produced.
- Passed 48 focused Rust checks across raw modules, source syntax, CLI formatting,
  check admission and native-image refusal. Strict Clippy/rustfmt/docs/whitespace
  checks pass; no new full-suite total is claimed because it was not rerun.
- Actual v2 LSP and Linux VS Code 1.106.0 development-host tests format module
  drafts while preserving E3120 and empty navigation facts. Existing function/
  binding/type-module formatting, tasks/restart and legacy LSP behavior pass.
- This is parser/formatter preparation only. Module function scope qualification,
  private/exported call visibility, canonical function links and executable
  lowering remain required before module functions can execute. G13 remains
  partial. See [module body scope](reference/type-modules-v2.md).
- Evidence: `target/checked-evidence/g13-v2-module-body-syntax-verification.json`.

## 2026-11-14: G13 type-only inline modules

- Extended the source/syntax projector with one level of inline module containers
  and enum/alias/record children. Root functions consume qualified types through
  existing scoped type resolution; module functions (even unused), nested/exported
  module containers and imports remain explicit refusals. Same-file type lookup
  is not package/interface visibility or dependency linking.
- Preserved global token spans, source fragments and core module wrappers rather
  than concatenating source or projecting enum bodies into v1 syntax. Added
  parallel raw enum module paths backed by shared immutable strings and a Module
  declaration-coverage category; containers/children share declaration admission.
- Added pre-elaboration module-prefix work admission using existing type-text
  ceilings, including exact/one-under tests. Long prefixes cannot silently expand
  through many member identifiers before that check. Existing frontend/nesting/
  type/AST/retained metadata limits remain; no hard isolation claim is made.
- Qualified enum/variant projection validates the written short declaration name
  at the canonical module-owned location. V2 keyword suggestions include mod for
  this limited type-only scope. No module container/function/field navigation is
  fabricated; root callable/binding behavior remains unchanged.
- Seven new type-module tests cover root execution with local records/aliases and
  recursive enums, root/module and inter-module homonyms, Unicode/CRLF provenance,
  unsupported syntax, unused errors/duplicates/cycles, declaration admission and
  qualifier limits. All 62 focused source/syntax/CLI/formatter regressions pass;
  strict Clippy, rustfmt, docs and whitespace checks pass. Full Rust-suite totals
  were not updated because the full suite was not rerun.
- Added a [runnable same-file example](../examples/type-modules/README.md). CLI
  check/symbols/test/IR/run and formatting preserve its output. Actual LSP and
  Linux VS Code 1.106.0 development-host tests pass with qualified module aliases,
  nominal definitions, existing scoped navigation, formatting/tasks and restart.
  Legacy/package navigation and exact-source VSIX admission pass.
- Actual locked Linux native acceptance passes with module-owned enums/aliases,
  source removal, relocation, empty PATH, arguments/status, no I/O grants, fuel/
  output limits, no-overwrite/stale-lock refusals and cleanup. Installed/other-host
  acceptance remains separate. G13 stays partial; full module functions/imports,
  package linking and the remaining library phases still need implementation.
- Evidence: `target/checked-evidence/g13-v2-type-modules-verification.json` and
  `target/checked-evidence/g13-v2-type-module-native-host-verification.json`.

## 2026-11-14: G13 transparent enum qualifier aliases

- Extended v2 constructor and match checking to resolve validated enum aliases
  and alias chains to the same canonical enum/variant IDs. Mixed spellings retain
  payload arity/type/widening, equality and owned snapshot behavior. Array/scalar/
  record aliases are not constructor namespaces; foreign enums never mix.
- Added closed `resolve_enum` lookup without changing exact canonical `find`.
  Retained canonical-name indexing is charged one node/name copy per enum;
  exact/one-under metadata tests now account for those records. Alias resolution
  reuses flattened validated types rather than repeatedly walking source chains.
- Alias constructor signatures are counted before retention, deterministically
  ordered and charged through existing per-function/cumulative signature/text
  budgets. Structural mapping validates qualifier resolution against the retained
  target. Standard-call collisions still refuse E3110, now naming the callable;
  unused colliding aliases also refuse rather than shadowing standard identity.
- Added six focused semantic/execution tests, including recursive calls, nominal
  equality, nested-array payload widening and snapshot isolation, non-enum/foreign
  rejection, exact signature limits and collisions. All 69 unique focused Rust
  regressions pass across callable/types/mapping/execution/CLI/image/symbol layers.
  Strict Clippy, rustfmt, docs/whitespace and LSP/VS Code checks pass. No new full
  Rust-suite total is claimed; that suite was not rerun in this slice.
- Added a formatted [root-source example](../examples/enum-aliases/README.md).
  CLI check/test/IR/run and formatting preserve its behavior. Actual Linux native
  acceptance uses aliases in a locked package, removes source/tools from runtime
  PATH, and passes arguments/status, host denial, fuel/output, no-overwrite,
  stale-lock and cleanup checks. A harness-only unused-stdin EPIPE race was fixed
  by removing unnecessary input; refusal assertions remain unchanged.
- V2 LSP and Linux VS Code 1.106.0 development-host tests verify alias-qualified
  constructor/pattern definitions retain canonical variant targets. Legacy LSP
  behavior passes. Native/editor installed/other-host qualification remains open.
- Default legacy behavior remains unchanged. This is transparent nominal alias
  integration, not generic std::Result, error propagation, package linking or G13
  completion. See [alias contract](reference/enum-aliases-v2.md).
- Evidence: `target/checked-evidence/g13-v2-enum-aliases-verification.json` and
  `target/checked-evidence/g13-v2-alias-native-host-verification.json`.

## 2026-11-14: G13 checked enum/variant navigation

- Extended the full standalone symbol projection with checked enum/variant
  declarations and constructor/match-arm references. Canonical nominal IDs and
  exhaustive match plans select targets; tokens only validate original ranges.
  An iterative preorder walk follows controls and nested matches without guessing
  targets from source names. Function-only projection remains unchanged.
- Added enum/member symbol kinds (LSP 10/22), strict kind validation and VS Code
  enum/member glyph mapping. Function default 12 and legacy/package navigation
  remain compatible. Native VS Code sorts flat outline entries by source range;
  tests verify that host behavior independently of compiler table indices.
- Constructor hover shows canonical payload signatures with bounded arrays,
  records and recursive nominal leaves; nullary/Unit payloads stay distinct.
  Nominal declarations/references share existing global symbol admission and
  unavailable-on-refusal behavior with functions and bindings.
- Five new Rust tests cover alias-annotated values, reordered arms, distinct
  same-named variants, nested/sibling/control preorder, payload signatures and
  exact/exceeded all-table quotas. All 23 focused projection/check/CLI tests pass,
  with strict Clippy, rustfmt, documentation links and whitespace checks. The
  full Rust suite was not rerun or assigned a new total.
- Actual v2 protocol tests pass for Unicode constructor/pattern definitions and
  hover while retaining function/binding/failure retirement checks. Legacy
  protocol strict decoder mutations, package navigation/diagnostics and VSIX
  exact-source admission pass. Linux VS Code 1.106.0 development-host acceptance
  passes for enum/member glyphs, constructor definition/hover and prior features.
- No new syntax or name-resolution behavior is introduced. Alias-qualified
  constructor/match spellings currently rejected by the checker remain rejected;
  aliases can still annotate values with existing nominal identity. Alias/record/
  annotation/field and qualified type-prefix navigation remain unavailable.
  Installed/other-host editor qualification and remaining G13 phases stay open.
- Evidence: `target/checked-evidence/g13-v2-enum-symbols-verification.json`.

## 2026-11-14: G13 checked v2 binding navigation

- Added `CheckedProgramSource::render_symbols` for checked root functions plus
  parameter/local/match-payload declarations and read/write/indexed-write/
  scrutinee targets. The earlier function-only projection retains its behavior.
  CLI `--symbols` now selects the full standalone projection.
- Targets resolve retained per-function declaration IDs with checked output-table
  offsets; tokens only validate original ranges. Indexed-write metadata exposes
  the root identifier separately from its index reads. Shadowed names and same-
  named bindings in different functions/arms remain distinct.
- Hover labels use retained checked types, bounded iterative array labels and
  actual mutability/payload roles. Unknown empty-array holes and unavailable
  labels stay explicit; no Any or inferred type is fabricated. Existing strict
  LSP decoding/UTF-16 mapping/Markdown escaping remain the consumer boundary.
- All selected declarations/references share the existing 8192-record/512 KiB
  optional quota. Range/ownership/output refusal exposes empty unavailable tables;
  semantic failure and document-generation changes clear previous facts.
- Five new projection tests cover initializer/shadow/cross-function identities,
  nested payloads and scrutinees, indexed writes, exact/exceeded aggregate quotas
  and empty-array holes. Existing function/CLI/scoped-checker regressions pass;
  exact focused totals and logs are recorded in the verification artifact.
- Actual v2 protocol and Linux VS Code 1.106.0 development-host tests pass for
  scoped definitions and checked hover, including same-line Unicode, source
  failure/unavailable retirement, existing function navigation, formatting/tasks
  and restart. Legacy standalone/package navigation, package diagnostics and
  exact-source VSIX regression pass. Strict Clippy/rustfmt/docs checks pass.
- G13 remains partial. Nominal type/field and package navigation, semantic
  completion, installed/other-host acceptance and the remaining E1/library
  phases stay open. The full Rust suite was not rerun or assigned a new total.
- Evidence: `target/checked-evidence/g13-v2-binding-symbols-verification.json`.

## 2026-11-14: G13 checked v2 root-function IDE navigation

- Added optional `ProgramSymbolLimits` and a checked-program projection of root
  function declarations, written signatures and canonical call references. IDs
  come from successful program checking; original tokens validate retained spans.
  Constructor/standard/type/local targets are not invented or exposed.
- Added explicit standalone `check --experimental-v2 --format json --symbols`.
  No opt-in leaves report shape unchanged; failed checks have no symbol table.
  Package/human/duplicate/other-command misuse refuses. Shared test argument
  parsing retains its existing option contract.
- Projection caps total records at 8192, complete escaped output at 512 KiB and
  strings at 4096 bytes under frontend quotas. Exhaustion/projection failure
  returns only an unavailable empty envelope and preserves successful checking.
- V2 LSP now requests the evidence and enables root-function hover/definition/
  outline through the existing strict decoder, UTF-16 conversion and generation
  invalidation. Plaintext signatures remain escaped in the VS Code UI.
- Passed 31 focused Rust tests (five projection, one CLI symbols, seven check,
  eight lock, nine test-command and one help regression), strict all-target/
  all-feature Clippy, rustfmt, document links and whitespace checks. The full
  Rust suite was not rerun or given a new total in this slice.
- Actual v2 LSP tests pass for forward/canonical function navigation, same-line
  Unicode, missing constructor facts, failed/unavailable evidence retirement and
  formatting/cancellation limits. Legacy LSP, package diagnostics/navigation and
  exact-source VSIX checks pass. Linux VS Code 1.106.0 development-host acceptance
  passes for function hover/definition/outline, formatting, tasks and mode restart.
- Package contexts, local/payload/type navigation, semantic completion, installed
  VSIX/other-host acceptance and the remaining E1/library phases stay open.
  G13 remains partial. See [navigation scope](reference/program-symbols-v2.md).
- Evidence: `target/checked-evidence/g13-v2-symbols-verification.json`.

## 2026-11-14: G13 source-backed v2 native execution

- Added `build --experimental-v2 --emit exe --output PATH`, including guarded
  single-entry package `--locked` selection. The existing native builder shares
  its runtime-source validation, staged linking, no-overwrite publication and
  cleanup path with legacy output. IR remains the v2 default; JS/grant flags refuse.
- Added a private exact version/model/feature/length source image (1 MiB), bounded
  UTF-8 decoding and full semantic rechecking before execution. Encoding validates
  linked lowering. Native binaries embed source and recheck/lower at startup;
  this is not an executable IR codec, optimizer or stable ABI. Old image decoding
  and execution remain separate and unchanged.
- Shared the existing finite CLI runtime policy with v2 native execution. Native
  arguments cap at 1024 entries/64 KiB UTF-8; no file/stdin services are supplied.
  Whole-program host-call preflight still refuses unused privileged calls.
  Output is published only on success; diagnostics are bounded and escaped.
- Passed 34 focused image/IR/run/package Rust tests, 16 native-related library
  tests, the CLI help test, strict all-target/all-feature Clippy, rustfmt, v2 LSP
  and documentation/whitespace checks. A unit link initially exhausted workspace
  space; only stale generated test artifacts were removed and the check reran
  successfully. The previous full-suite baseline was not rerun or relabeled.
- Actual Linux v2 native acceptance passes for locked build, relocation after
  source removal, empty PATH, enum/function behavior, Unicode arguments/status,
  denied I/O, finite fuel, failure output, no-overwrite/stale-lock refusal and
  staging cleanup. Separate successful and denied-host binaries preserve preflight
  behavior. An initial smoke fixture incorrectly used a missing argument; its
  corrected behavior is verified with the CLI before native building.
- The existing legacy native corpus initially refused its stale builtin inventory;
  added the four existing array helpers, snapshot/empty/widening checks and invalid
  slicing. The unchanged strict inventory check now passes, followed by all 33
  native/interpreter conformance cases over 19 builtins and I/O bounds.
- Reorganized G13's checklist around actual phase status. G13 is not finalized:
  module/dependency/backend/tooling qualification, generic Option/Result and
  propagation, Map/Set, bytes/codecs/JSON, filesystem/time and owned processes
  remain open under the approved contract. Windows/macOS/installed v2 acceptance
  also remains a separate qualification gate.
- Evidence: `target/checked-evidence/g13-v2-native-host-verification.json` and
  `target/checked-evidence/g13-v2-native-verification.json`.

## 2026-11-14: G13 opt-in v2 package formatting

- Connected `fmt --experimental-v2 --package --check|--write` to the existing
  canonical package/inventory selection, manifest/source snapshots, cumulative
  byte quotas, all-source preflight and guarded staged publication. Only the
  syntax formatter is selected differently; legacy defaults remain unchanged.
- Added four CLI regressions for dependency-alias deduplication, type-invalid
  declaration files, source-owned parse refusal before notices/writes, selected
  registered files, no execution, untouched manifests/locks/unrelated drafts and
  source/manifest limit failures. Added deterministic v2 preflight and late
  manifest-conflict coverage with staging cleanup and retained prior effects.
- Formatter qualification passes on Linux: 17 replacement/unit tests, 14 v2 CLI
  tests, seven syntax tests, eight real programs in both engines, 261 comment
  placements and existing package/quota/write regressions. Missing/wrong compiler
  qualification refusal and v2 LSP regression pass. Strict all-target/all-feature
  Clippy, rustfmt and documentation links pass. The previous 1228-test full Rust
  baseline was not rerun or promoted to a new full-suite claim in this slice.
- Formatting a graph is syntax tooling: v2 compilation still refuses dependencies
  and registered modules; imports/inline modules still refuse in v2 formatting.
  Locks are not verified or updated, and multi-file publication is not atomic.
  Windows v2 package execution remains a host qualification gate. G13 stays partial;
  next compiler integration work includes v2 module/dependency linking, symbol
  evidence and executable backend support before claiming E1 qualification.
- Evidence: `target/formatter/v2-package-linux-verification.json` and
  `target/checked-evidence/g13-v2-package-format-verification.json`.

## 2026-11-14: G13 opt-in v2 editor integration

- Added explicit v2 initialization and restricted VS Code setting for standalone
  enum/match diagnostics, keyword suggestions, snapshot formatting and source-only
  check/IR/run tasks. Legacy remains the default; unavailable v2 symbols are empty.
- Formatting uses private copies, compiler safety gates, bounded output/deadlines,
  cancellation and version checks; shutdown waits for formatting cleanup. Legacy
  editing also gains its existing compiler formatter through LSP.
- Actual protocol checks cover UTF-16 diagnostics, semantic-error formatting,
  CR-only ranges, fixed points, stale/cancelled requests, request/output limits,
  temporary cleanup, no original writes and legacy behavior. Package/navigation
  and exact-source VSIX regressions pass.
- Official Linux VS Code 1.106.0 development-host checks pass for v2 editing/tasks,
  explicit JS refusal and pipeline restart; legacy, package and restricted-trust
  hosts pass. Installed VSIX and Windows/macOS execution remain unqualified here.
- No Rust sources changed in this slice; the prior 1228-test Rust/Clippy baseline
  is recorded separately, not claimed as rerun. G13 remains partial: package-aware
  v2 editing, symbol evidence, semantic completion and backend gates remain open.
  See [editor scope](reference/experimental-v2-ide.md).

## 2026-11-12: G09 checked cross-file function navigation

- Added optional bounded navigation projected from the same successful checked
  graph and exact raw source reads/overlays. Structural/import IDs and existing
  canonical IR targets link calls; declarations use their own source tokens.
  No foreign signature spans or client spelling search creates definitions.
- Added source size/SHA fingerprints, strict table/index/UTF-8 validation and
  bounded readonly closed-file verification. Missing/changed source or projection
  exhaustion exposes no partial links; ordinary compilation/IR stays unchanged.
- LSP definition/hover/outlines now support imported functions, aliases, distinct
  same-named providers, closed targets and unsaved edits. Existing generation
  invalidation clears facts after failure/rename/close; plaintext UI remains safe.
- Regression coverage includes source/file-count/serialized navigation quotas,
  metadata mutations, Unicode coordinates, alias identity, distinct providers,
  privacy and fresh rename/close targets. All 624 Rust tests pass, along with
  strict Clippy, standalone/workspace/navigation LSP and relocated installed-tool
  suites. VSIX source identity remains strict; disabled VSCE relative-link rewriting
  after its README transform was correctly rejected. Formatting/docs/diff checks
  pass. Local hashes: target/checked-evidence/g09-navigation-verification.json.
  G09 remains partial: package task
  targeting and real package-specific editor-host acceptance are next.

## 2026-11-12: G09 package workspace diagnostics

- Added bounded JSON-only --package-context preflight, explicitly graph-only and
  source_check:false. LSP membership comes from the compiler, not a second manifest
  parser. Existing entry buffers then use the correlated overlay transport.
- Wired workspace folders, bounded ancestor discovery, conservative workspace-wide
  invalidation, child/pending-request cancellation, rejected-buffer blocking and
  file/version-correct Unicode diagnostics. Closed dependency failures are explicit
  operational summaries, never foreign offsets applied to consumer buffers.
- Preserved standalone behavior and optional single-entry local hover. Imported
  navigation remains unavailable until checked provenance is projected. VS Code
  sends workspace roots/watch events and restarts on folder changes.
- Added real package LSP and metadata decoder regressions, pure POSIX/Windows path
  containment tests, CI coverage and relocated installed-tool workspace acceptance.
  New package module is source-verified in the local unpublished G09 VSIX.
- Validation: all 620 Rust tests pass, strict Clippy/formatting/docs/diff checks
  pass. Source and relocated installed package/standalone LSP suites pass; final
  local VSIX is source-verified and real VS Code 1.106 Linux basic regressions pass.
  Package-specific editor-host acceptance remains distinct. Local hashes:
  target/checked-evidence/g09-workspace-verification.json.
- G09 remains partial. Next: checked cross-file navigation and package task
  targeting/real editor-host workspace acceptance. Task Manager remains unchanged.

## 2026-11-12: G09 bounded CLI overlay transport

- Added version-one SVROVL1 stdin framing and JSON-only package check transport
  with request-ID correlation. Paths/source UTF-8, counts, declared lengths,
  per-buffer/aggregate input and trailing data are strictly admitted before graph
  work. No JSON parser dependency, source writes or input execution is introduced.
- Added E4119 malformed/oversized request failures and E4120 replacement for
  oversized reports. Rejected framing has null request ID; valid requests preserve
  IDs through compiler/report failures. Ordinary check/symbol modes are unchanged.
- Regression coverage includes all truncations, hostile lengths/counts, malformed
  Unicode/paths, exact/overflow payloads, bounded reads from non-EOF input, actual
  stdin/stdout Unicode checks, no disk writes/execution, incompatible flags and
  complete capped-report replacement. Wire contract records EOF/deadline scope.
- Validation: all 619 Rust tests pass; focused transport tests also pass after
  pinning wire constants independently of library defaults. Strict Clippy,
  formatting, documentation targets and diff checks pass. Updated CLI help
  snapshot documents the new mode. Local hashes are recorded under
  target/checked-evidence/g09-transport-verification.json.
- Next: LSP workspace/dependency generations and cross-file diagnostics, then
  checked navigation. G09 remains partial; Task Manager is unchanged.

## 2026-11-12: G09 compiler unsaved-source overlay foundation

- Added compile_with_source_overlays using borrowed UTF-8 buffers for existing
  canonical package entries. Disk manifests/resolver remain authoritative; no
  source is written, no input executes and no new/missing/manifest file overlay
  is accepted. Existing checked evidence/source/AST/interface/IR budgets apply.
- Added explicit overlay admission (32 files/512 KiB each/4 MiB total by default),
  E4117 invalid/duplicate target errors and E4118 quota errors without fabricated
  locations. Parser/semantic diagnostics use actual unsaved text and canonical
  source identity. Returned output retains no caller buffer references.
- Four focused tests cover simultaneous dependency/consumer edits, aliases,
  unchanged disk text, retry/no stale facts, UTF-8/CRLF diagnostics, exact/one-below
  quotas and unrelated/missing/duplicate targets. All 613 Rust tests, strict
  Clippy, formatting, documentation links and diff checks pass. Local hashes:
  target/checked-evidence/g09-overlays-verification.json.
- G09 remains partial. Next: bounded CLI overlay transport, then workspace/dependency
  generations, cross-file diagnostics/navigation and installed LSP acceptance.
  Task Manager remains on hold; G08 evidence is retained separately as a dated record.

## 2026-11-12: G08 final portable/Linux qualification complete

- Extended the source fuzz harness to compare active compilation and legacy IR,
  including Unicode trivia, complete lowering evidence and AST-only ownership.
  Sanitizers remain enabled; final formatted-harness campaign completes 30,839
  runs in 21 seconds with seed 42/reused corpus and no finding. No fuzz input
  programs execute.
- Current compiler passes source-verified local VSIX/relocated developer-tool
  acceptance, full installed LSP, strict symbol regressions and real VS Code
  1.106 Linux host activation/diagnostics/inferred hover/shadowing/edit/restart/
  check/IR/JS/run tasks. Official downloader required inherited proxy settings;
  no extension was published.
- Fresh release versioned corpora pass: five-case compiler/runtime corpus with
  21 observations, and 16 checked-evidence cases preserving exact IR, three
  samples each. Existing 13-process aggregate boundary results and 609-test Rust
  suite qualify current ordinary standalone/package consumers. One compile-fail
  doctest, Clippy and formatting pass. Local hashed evidence is recorded in
  target/checked-evidence/g08-final-verification.json.
- Marked G08 complete for its portable behavior/Linux qualification scope.
  Next is G09 package-aware LSP/unsaved-workspace navigation. Windows G04/G05,
  MSRV, other-target and clean-machine release gates remain separate; this is
  not security certification or whole-language maturity. Task Manager stays on hold.

## 2026-11-12: G08 ordinary package caller migration

- Activated cumulative PackageEvidenceLimits::DEFAULT and migrated all ordinary
  package compile entry points, including explicit source/graph/interface/IR
  limits, CLI package checks/builds/runs and package language tests. Existing
  normalized import identities and shared emission counters remain intact.
- Added explicit compile_with_legacy_lowering for compatibility/parity consumers;
  migrated reference probes/tests to it. It is never used as quota fallback.
- Added ordinary/default/explicit API parity regression. Updated aggregate corpus
  version 2 passes 13 isolated processes, including exact graph/IR and one-below
  rejection plus a four-provider nominal-type graph that legacy accepts and active
  cumulative metadata rejects with E3025. No input programs execute in the probe.
- Compatibility impact and active profile are documented; ordinary metadata
  exhaustion keeps null diagnostic location. Task Manager is unchanged.
- Validation: all 609 Rust tests pass, strict all-target Clippy, formatting,
  documentation links and diff checks pass. Rebuilt compiler passes full LSP and
  22-case interpreter/JavaScript parity including the 131-value Float corpus.
  Aggregate corpus passes all 13 isolated boundary processes.
- Next: final G08 qualification and status reconciliation, without claiming
  security certification or unverified platform support.

## 2026-11-12: G08 standalone executable caller migration

- Activated the documented standalone metadata profile through shared
  compiler::compile_program; CLI run/build/native emission and language tests now
  consume retained evidence. Existing AST/IR budgets, legacy public stage APIs,
  package compilation, plain check and IDE evidence fallback remain separate.
- Documented compatibility impact: previously semantically valid programs beyond
  active metadata limits can fail compilation with E3025. No fallback inference
  or unlimited retry; no syntax/type/runtime behavior change for admitted input.
- Added ordinary-helper IR/error parity, AST E3020, active type-budget rejection
  and real language-test JSON regression coverage. Corrected language-test error
  attribution so E3025 keeps null location rather than a fabricated file range.
- Validation: all 608 Rust tests pass, including real CLI/native and active-limit
  regressions; strict all-target Clippy, formatting, documentation links and diff
  checks pass. Rebuilt compiler passes full LSP regressions and the 22-case
  interpreter/JavaScript matrix including 131 finite Float values.
- Next: package caller migration and final G08 qualification. Task Manager stays
  on hold; no security or cross-platform certification is implied.

## 2026-11-12: G08 aggregate graph and actual-IR boundaries

- Added manual Rust/Python aggregate boundary corpus: four 249,999-node providers
  plus a four-node root reach the existing one-million-node graph admission limit.
  No package programs execute and no compiler defaults are changed.
- Exact legacy/checked linked IR is 999,994 instructions/500,078 owned string bytes.
  Exact output allowances pass; one-below IR allowances preserve E3021/E3022
  diagnostics; one additional AST node preserves E3020. A checked-only evidence
  allowance of 999,999 nodes rejects cumulatively with E3025.
- Initial successful process peaks are roughly 408 MB checked/366 MB legacy,
  including lowering/output, not allocator bounds or simultaneous table maxima.
  Local report: target/benchmarks/checked-package-boundary.json.
- Validation: release probe passes all 11 isolated boundary processes; strict
  all-target Clippy, formatting, Python syntax, documentation links and diff
  checks pass. The prior 605-test result was not rerun for this manual
  probe/corpus/documentation slice; compiler implementation is unchanged.
- Next: active-limit and compatibility decision, standalone caller migration,
  then package callers. Existing shared emission/input quotas and IDE fallback
  remain separate. Task Manager is unchanged; G08 remains partial.

## 2026-11-12: G08 combined metadata/lowering and package peaks

- Added candidate-profile selection to the opt-in benchmark probe/runner and
  version 3 cases combining 16,384 nominal factories and a five-unit graph with
  four 8,192-function providers. All 16 cases preserve exact legacy IR for every
  warmup and three measured samples per mode under candidate profiles.
- Combined case peaks around 136 MB (legacy 112 MB); large graph around 206 MB
  (legacy 188 MB). Exact standalone node/type saturation can now include lowering:
  roughly 132/109 MB respectively. No input programs execute in these probes.
- Reports: target/benchmarks/checked-evidence-v3-candidate.json and
  target/benchmarks/checked-evidence-lowering-peaks.json. These are process
  observations, not allocator accounting, hard bounds or graph-limit saturation.
- Strict all-target Clippy passes. Compiler implementation/defaults and Task
  Manager behavior are unchanged; the prior 605-test result was not rerun for
  this probe/corpus/documentation slice.
- Next: larger aggregate graph/IR boundary qualification, then active-limit
  selection and normal caller migration. Candidate profiles remain proposed.

## 2026-11-12: G08 candidate boundaries and metadata diagnostics

- Added explicit evidence/package error-to-diagnostic conversions: metadata
  exhaustion becomes E3025 with null location; original source/interface/emission
  diagnostics remain unchanged. Normal commands and IDE fallback are unchanged.
- Added regression coverage for real exhaustion, semantic-error precedence,
  preserved source identity/spans, JSON failure/null location and no accidental
  path disclosure from converted package metadata errors.
- Added manual release saturation probe for exact 250,000-node and 65,536-type
  candidates and the next reachable overflow shapes. All four processes assert
  expected results. Initial process RSS is roughly 105/109 MB at exact boundaries,
  including generation/parsing/checking but excluding lowering. Raw local artifact:
  target/benchmarks/checked-evidence-saturation.json.
- Validation: all 605 Rust tests pass; strict all-target Clippy, formatting,
  documentation links and diff checks pass. Release probe passes all four
  boundary cases. No runtime/IDE code was changed in this slice.
- Candidates remain proposed. Next qualify combined table/graph and lowering peaks
  before choosing active defaults and migrating normal callers. Task Manager
  remains on hold; no hard memory bound or platform certification is claimed.

## 2026-11-12: G08 adversarial evidence shapes and candidate policy

- Expanded checked-evidence corpus to version 2: 14 cases include shallow syntax
  with 192 inferred array layers, many nominal types, long names, wide calls and
  an eight-branch shared-provider graph. Five samples per mode plus warmups pass
  exact legacy/checked IR parity. Raw local report:
  target/benchmarks/checked-evidence-v2.json.
- Added exact/one-below metadata-quota and fresh-retry regression coverage for
  deep inferred types, long names and nominal/coercion pressure. This checks typed
  exhaustion, not just timing; input programs are not executed.
- Documented concrete standalone/graph candidate limits, independent accounting,
  lifetime and fail-closed exhaustion policy. Candidates remain proposed; ordinary
  compiler defaults and Task Manager behavior are unchanged.
- Validation: 22 focused checked shape/type/flow/lowering/package tests, strict
  all-target Clippy, formatting, documentation links and diff checks pass. The
  prior full-suite result was not rerun for this test/corpus/documentation slice.
- Next: candidate saturation, stable normal-command metadata diagnostics, then
  caller migration. G08 remains partial; local evidence is not cross-platform or
  security certification.

## 2026-11-12: G08 initial checked-evidence overhead qualification

- Added a release Rust probe plus versioned Python comparison corpus, using
  fresh alternating legacy/checked children, exact debug IR equality on every
  warmup/sample and deterministic evidence counters. Input programs are compiled
  only. No compiler defaults or Task Manager behavior changed.
- Nine cases include existing versioned runtime inputs, 1,024/4,096-context
  functions, local packages and 16 aliases over 128 exports. Five samples per
  mode passed exact IR parity. The largest source case showed meaningful checked
  overhead; small-case peak RSS hits the process-launch floor. Details and limits
  are in benchmarks/checked-evidence/README.md; raw local report is
  target/benchmarks/checked-evidence.json.
- Release build, probe compilation, strict all-target Clippy, formatting and
  Python syntax checks pass. Existing compiler behavior was not changed; the
  previous 602-test result is historical, not a new full-suite run this slice.
- G08 remains partial. Next qualify more adversarial metadata shapes/graphs and
  review production-limit policy before normal caller migration. No Windows,
  mobile, MSRV, hard memory bound or security certification is claimed.

## 2026-11-12: G08 opt-in import-aware checked packages

- Added resolver-owned import/call evidence with canonical linked targets and
  original provider record identities. Imported signatures remain separate from
  local declarations; augmented snapshots make no local source-navigation claim.
- Added `compile_with_checked_evidence` with explicit cumulative metadata limits
  and the existing shared package emission budget. Default compiler entry points
  remain compatible on the legacy path; G08 is still partial.
- Covered aliases, transitive records, private exports, provider refresh,
  relocation, exact IR/diagnostic parity, metadata boundaries and actual checked
  JavaScript execution. Validation: 602 Rust tests pass, strict Clippy, one
  compile-fail doctest, full LSP regressions and the 22-case interpreter/JavaScript
  matrix pass. Production defaults, overhead qualification and normal caller
  promotion remain next; no Windows qualification is claimed.

## 2026-11-11: G08 slice 4 started — explicit standalone checked lowering

- Added lowering-ready source/AST constructors with explicit LoweringEvidenceLimits
  for function results and contextual expected types, including identity contexts.
  Non-identity coercion edges alone cannot reproduce existing identity WidenFloat
  instructions. Retain default Unit results and charge all new type records to
  existing explicit semantic limits; old evidence APIs do not collect this data.
- Added ir::lower_checked with explicit emission limits and a distinct missing-
  evidence error. It consumes immutable retained types/targets/contexts without
  semantic rechecking, legacy alias/return/field inference tables or partial
  fallback. Reuse the existing emitter and budget logic. Exact legacy spelling,
  shadow-name policy and redundant identity widening remain compatible.
- Use declaration IDs for emitted reads/writes/calls and canonical retained
  record identities. Temporary borrowed-address lookup only locates structural
  IDs in this snapshot. Per-emission binding-name state is separate from the
  immutable/Send/Sync snapshot, so clones/retries do not share mutable emitter
  state. Private lowering array facts now share immutable Arc-backed children
  instead of repeatedly cloning owned nested trees.
- Four focused tests cover exact IR/interpreter parity for all eight runnable
  standalone examples plus three numeric/array/record/scope/control-flow programs;
  every smaller IR instruction/string budget versus legacy diagnostics; exact/
  zero context/result allowances and shared type budgets; missing metadata,
  diagnostic precedence, clone/retry and equal synthetic spans. A caller-AST
  one-part qualified print alias reproduced an IR-spelling difference; corrected
  it without changing the source grammar or canonical builtin identity.
- Extended the 4,096 ordinary source mutations to lowering-ready analysis and
  exact checked/legacy IR comparison for accepted inputs. Mutated programs are
  never executed. Context/helper limits do not claim total memory/CPU accounting.
- Validation: locked all-target Rust suite passes 595 tests, none ignored;
  targeted checked-lowering/security tests, one compile-fail doctest, strict
  Clippy and formatting pass. Rebuilt compiler passes full LSP regressions and
  the interpreter/JavaScript matrix (22 PASS cases including 131 finite Float
  values). Documentation/diff checks pass. Logs retained at
  /tmp/sovra-g08-lowering-tests.log and /tmp/sovra-g08-lowering-runtime.log.
- This is the standalone API part of slice 4, not full G08 completion or default
  caller promotion. Normal CLI/test/native/package lowering still uses legacy
  entry points. Next add import-aware checked snapshots and package shared-budget
  integration, preserving imported alias/record provenance and G12 implementation contract limits;
  production evidence defaults and overhead qualification remain pending.
  No Task Manager features, Windows qualification or external push changed.

## 2026-11-11: G08 slice 3 — compiler-owned IDE projection and inferred hover

- Opt-in standalone `check --format json --symbols` now constructs a source-backed
  immutable checked snapshot. Function/local declarations, calls and reads/writes
  project stored identities; removed the independent local-scope resolver and AST
  call-target reconstruction. Lexer tokens supply source name ranges, annotation
  spelling and signature excerpts only. Default JSON/check/build/run stay on the
  existing paths; updated check help to describe checked symbol/type evidence.
- Unannotated locals add nullable inferred_type and concrete checked signatures
  for scalar, nominal and nested-array types. Preserve explicit source annotations;
  inference holes/oversized labels remain unavailable rather than invented types.
  References to omitted declarations are omitted, including shadowing cases.
- IDE requests explicitly select existing 250,000-node admission for record counts,
  8,192 types and 512 KiB nominal/declaration-name payload allowances. Projection
  retains 8,192-entry tables, 512 KiB reports and 4 KiB strings. Collection failure
  retries ordinary checking: valid source returns empty unavailable/truncated
  metadata, while actual source errors fail normally. These do not bound total
  compiler memory/CPU or change ordinary language acceptance limits.
- Added strict LSP metadata decoder: bounded tables/strings/envelopes, valid
  definition indices, inferred label/signature consistency, UTF-8 boundaries and
  UTF-16 conversion. Malformed metadata cannot become hover/navigation. Legacy
  reports without inferred_type remain accepted. Decoder source is explicitly
  included in developer-tools packaging and the real VSIX source checks.
- Regressions cover inferred scalars/records/arrays, holes, annotations, output
  caps, skipped shadow declarations, long labels, small-buffer qualified-name
  metadata exhaustion and edit/failure/close clearing. A 129-level inferred array
  across shallow bindings reproduced an initially incorrect decoder depth guard;
  fixed it to follow the label byte budget instead of AST syntax depth. Null
  tables are rejected. VS Code's hover assertion now expects escaped Markdown
  plaintext; no product escaping was weakened to make it pass.
- Validation: locked all-target Rust suite passes 591 tests, none ignored; one
  compile-fail doctest, strict Clippy, formatting, compiler symbol tests and full
  LSP tests pass. Real Linux VS Code 1.106 passes inferred hover, scoped definitions,
  invalid-buffer refresh and existing check/IR/JS/run tasks. Real VSIX packaging,
  source identity/archive admission and relocated tools with supplied VSIX pass.
  Documentation targets/diff checks pass. No Windows or fresh sanitizer/overhead
  qualification claimed. Logs: /tmp/sovra-g08-ide-tests.log and
  /tmp/sovra-g08-ide-host-current.log; hashed source/compiler/package/host evidence
  retained in target/ide/g08/verification.json with the unpublished VSIX.
- Standalone slices 1–3 implemented; G08 remains partial. Next slice 4 migrates
  checked lowering and package consumers, followed by parity/resource/performance
  qualification. Package roots, type/field navigation, semantic completion and
  browser-editor LSP remain planned. No Task Manager features or external push.

## 2026-11-11: G08 slice 2 finished — scoped uses and numeric conversion edges

- Added explicitly flow-enabled source/AST checked constructors with separate
  FlowEvidenceLimits. Structural-only/type-only APIs, limit structs, errors and
  ordinary compiler behavior remain compatible. Flow evidence is immutable and
  optional; no CLI/IDE/lowering/package consumer uses it yet.
- Record source function/parameter/local declaration identities, resolved value
  reads/direct writes/indexed writes and function-call heads. Use structural IDs,
  not spans or name spelling, including equal-span/module functions. Mirror
  existing lexical scope boundaries; initializer resolution precedes shadowing
  installation. Call targets use the checker's selected function object, separate
  from same-spelled local values. Builtins retain canonical static registry names.
- Record non-identity numeric requirements at initialization, assignment, indexed
  assignment, return, argument, record field, array element and mixed numeric
  binary contexts. Edges preserve intrinsic/from and contextual/to TypeIds plus
  owner/value nodes and array depth. Unknown holes, identity and nonnumeric
  conversions are omitted. Array edges use previously checked item types and the
  final inferred element type; no second inference walk or backend change.
- Bound declaration/use/coercion counts and retained declaration-name bytes
  before retention. Scope maps share retained name strings; builtin names use
  static storage. Contextual types share semantic type/name limits. Exhaustion
  returns no partial snapshot; source diagnostics take precedence. These limits
  exclude helper/container capacity and process-wide memory/CPU accounting.
- Six focused tests verify scope restoration, initializer shadowing, namespaces,
  builtin/module/equal-span identities, all eight conversion contexts and exact
  source expressions/depths, atomic/exact/zero limits, shared type limits,
  diagnostic parity and leading-Unicode-trivia invariance. Extended the ordinary
  4,096-source mutation comparison to legacy/type-only/full evidence paths.
- Validation: locked all-target Rust suite passes 590 tests, zero ignored; all
  six flow tests also pass after stronger exact-edge/accounting assertions. One
  immutability compile-fail doctest, strict all-target/all-feature Clippy,
  formatting, existing compiler symbol export, full LSP integration and local
  documentation/diff checks pass. Full Rust log: /tmp/sovra-g08-flow-tests.log.
  No fresh sanitizer campaign, performance-overhead or Windows claim made.
- Standalone slices 1–2 complete; G08 remains partial until consumer migration
  and qualification. Next is slice 3: bounded IDE projection/inferred-local hover.
  Type/field annotation navigation, package provenance and checked lowering still
  need implementation. No new language semantics, Task Manager features or push.

## 2026-11-11: G08 slice 2, type recording during semantic checking

- Added opt-in CheckedUnit source/AST constructors taking separate explicit
  SemanticEvidenceLimits. Existing structural-only constructors/CheckError and
  TypedProgram/analyzer/lowering APIs remain compatible. New EvidenceError wraps
  existing check failures or reports recording exhaustion; no new CLI default,
  diagnostic code, JSON field or language behavior introduced.
- Existing semantic checks now record value-expression results, parameter types
  and local binding types at the points they are established. Existing scope
  handling determines shadowed types. Legacy calls use a disabled recorder with
  no evidence/index allocation; there is no parallel inference implementation.
  Initializer and binding types remain distinct, preserving widening information
  for the later explicit coercion-edge work.
- Immutable evidence uses snapshot-local NodeId/TypeId tables with interned
  scalars, canonical standalone nominal names and array layers; explicit Unknown
  holes remain for nested/empty-array inference. Original alias spelling remains
  in AST/source. Borrow array types during interning instead of repeatedly
  cloning nested structures. Temporary normalized-AST addresses only locate
  structural IDs during checking and are discarded before returning a snapshot.
- Charge fact/type counts and unique retained nominal-name bytes before retention.
  Exhaustion yields no partial snapshot; existing source diagnostics take
  precedence when checking fails. These counters exclude map/Vec capacity and
  transient/existing semantic work and are not total memory/CPU quotas.
- Six new tests cover scoped inferred/annotated types, initializer-vs-binding
  types, module alias/nominal identity, record fields, builtin results, nested
  holes, interning, exact/zero/overflow allowances, equal spans and failure
  diagnostic parity. Extended all 4,096 ordinary source mutations to compare
  recorded/legacy normalized ASTs and full diagnostics. An initial test selected
  a field receiver by start offset alone; corrected it to select the full field
  node, preserving the distinct receiver/field facts rather than changing code.
- Validation: locked all-target Rust suite passes 584 tests, zero ignored; one
  immutability compile-fail doctest, strict all-target/all-feature Clippy,
  formatting, existing compiler symbol export and full LSP integration pass.
  Documentation targets/diff checks pass. Full Rust log is retained at
  /tmp/sovra-g08-types-tests.log. No new sanitizer campaign or Windows run claimed.
- G08 remains partial. This completes the type-recording part of slice 2;
  resolved declaration uses/coercion edges, package evidence provenance and
  CLI/IDE/lowering consumers are not implemented. Unchecked call heads/assignment
  targets have absent facts rather than fabricated Unknown/Any values. Next:
  finish slice 2 with scoped use identities and explicit coercion edges. No Task
  Manager features or external push changed; G04/G05 Windows status unchanged.

## 2026-11-11: G08 slice 1 — immutable checked ownership and structural IDs

- Added public additive compiler::checked foundation: CheckedUnit privately owns
  a successful normalized AST, optional exact original source and a deterministic
  structural node index. Clones share immutable Arc ownership; AST borrowing is
  read-only. Detached AST clones and legacy TypedProgram construction remain
  supported without modifying snapshots. No existing stage/CLI caller migrated.
- Source-backed construction parses/checks the exact text retained; AST-only
  construction reports source unavailable. Structural IDs use snapshot-local
  ordinals and parent links, independent of equal/synthetic byte ranges. Index
  coverage includes all current declarations, statements and expression forms;
  Program/collection containers remain excluded as in AST admission.
- EvidenceLimits requires explicit index-node and retained-source allowances.
  Borrowed counting precedes semantic cloning/index storage; source bytes are
  checked before parse/retention and each index record before insertion. Existing
  frontend/AST/depth admission remains independent. No production default or new
  diagnostic code selected. Exhaustion returns no partial snapshot through the
  new error type, distinct from unchanged parse/semantic diagnostics. These are
  record/source counters, not AST-string, allocation-capacity or process quotas.
- Five focused regressions verify ownership/cloning, normalization compatibility,
  deterministic parent/ID traversal, all AST forms, Unicode byte ranges, equal
  synthetic spans, exact/zero/overflow limits and ordinary parse/semantic/depth
  failures. Compile-fail doctest verifies snapshot AST mutation is rejected.
- Validation: current-source locked all-target Rust suite passes 578 tests,
  zero failures/ignored; one compile-fail doctest passes. Strict locked Clippy
  across all targets/features, formatting, documentation targets (148 files/311
  links) and diff checks pass. Full-suite log: /tmp/sovra-g08-snapshot-tests.log.
- G08 implementation contract/architecture/task board now mark slice 1 implemented, G08 partial.
  Inferred type/use/coercion records and IDE/lowering/package consumer migration
  remain pending. Next slice records semantic facts during existing checking;
  no new language semantics, Task Manager behavior or external push introduced.

## 2026-11-11: G08 design — retained checked type/symbol evidence

- Reviewed semantic checking, TypeFacts reconstruction, lowering boundaries,
  standalone CLI symbol rendering and lexical IDE collection. Current
  TypedProgram publicly owns a mutable AST; adding authoritative cached facts
  directly to that wrapper would permit stale evidence after caller mutation.
- Added proposed G08 implementation contract recommending an additive private immutable CheckedUnit,
  snapshot-local structural node/declaration identities, interned checked types,
  resolved uses and explicit coercion edges. Preserve public legacy APIs and
  existing semantic outcomes; do not declare a full typed AST/HIR implemented.
- Specified shadowing/initializer order, alias/nominal package identity, explicit
  inference holes, source-backed range provenance, failure/no-partial-artifact
  behavior, pre-allocation resource accounting and separate bounded IDE export.
  New production limit values/diagnostic codes are not silently selected.
- Defined five migration slices with verification gates: immutable/indexed
  ownership; semantic recording; IDE projection; checked lowering/package callers;
  parity/resource/fuzz/performance qualification. Existing compiler and LSP
  behavior remains unchanged. No fundamental syntax/type/memory semantics or
  compatibility change is authorized or introduced by this design document.
- Validation: source inspection and documentation review; local documentation
  targets pass (148 files/309 links), diff checks pass. This documentation-only
  change does not warrant a fresh compiler test run or new execution claims.
- G08 design ready, implementation pending; do not mark its IDE/lowering gate
  complete. Next is slice 1, immutable/indexed checked ownership. G04 remains
  deferred and G05 partial pending Windows execution. No Task Manager or push.

## 2026-11-11: Contributor task G07 — frontend/native-image properties and campaigns

- Added ordinary regressions for Unicode/comment/CRLF prefix invariance of
  checked IR/native encoding and exact diagnostic byte-offset shifts. Added
  systematic byte insertion/deletion/replacement across three native images,
  canonical re-encoding, canonical truncation and trailing-byte rejection.
  These are compilation/decoder properties; mutated programs are never executed.
- Extended both libFuzzer targets with matching properties and added a reviewed
  Unicode/local-shadowing source seed. No normal-package dependency was added;
  ordinary tests do not depend on excluded fuzz files and remain in existing CI.
- Validation: all four compiler_security tests pass (none ignored); root/fuzz
  formatting, strict locked/all-target/all-feature Clippy and documentation/diff
  checks pass. Both updated cargo-fuzz sanitizer targets build successfully.
- Initial 30-second runs completed their inputs but exited 1 when LeakSanitizer
  failed under the sandbox ptrace restriction. Retained logs and empty artifacts
  as infrastructure failures, not compiler findings. Reran outside that sandbox
  restriction with ASan/LSan enabled and no machine-wide policy changes: source
  passed 52,615 executions and native_ir passed 2,596,561, each reporting 31
  seconds. No compiler failure was found; no minimization/fix is claimed.
- Campaign settings: cargo-fuzz 0.13.2; rustc 1.102.0-nightly
  (ac8310ba6 2026-11-09), seed 20261111, max_total_time 30 seconds, per-input
  timeout 5 seconds, RSS 1024 MiB, mutation max_len 4096, source dictionary.
  Reused/evolving corpora include source initialization inputs above 4096 bytes
  (within the 16 KiB harness cap); fixed random seed does not alone reproduce
  the sequence. Logs/toolchain/binary/seed hashes and initial corpus sizes are
  retained locally in target/fuzz-g07/verification.json and four hashed logs.
- G07 complete for this bounded contribution. Short Linux campaigns are not
  sustained fuzzing, Windows qualification or security certification. Findings
  remain private until reviewed under SECURITY.md. Next G08 is design work for
  retained checked type/symbol evidence. G04 deferred/G05 partial remain as before;
  no Task Manager features or external push changed.

## 2026-11-11: Contributor task G06 — compiler/runtime performance corpus

- Added version-1 independent corpus: empty startup, 5,000 integer iterations,
  300 Unicode string concatenations and generated 32/256 typed-function inputs.
  Manifest fixes expected output, including UTF-8 byte-length semantics.
- Added Node runner and isolated Python process measurement helper. Measure
  compiler version startup and check/JS build/interpreter/Node execution for all
  five cases. Check output/status on warmups and every sample. Record exact
  input/compiler/corpus/runner/helper hashes, generated JS size/hash, host/tool
  versions, Git revision/dirty status and min/median/max plus raw observations.
  POSIX memory is per-child peak RSS in bytes; unsupported hosts use null.
- Documented repeat commands, optional compiler/Python/sample/report paths and
  limits: warm environment, startup included, whole CLI phases, interpreter
  compilation included, no isolated stage/native/browser/mobile performance claim
  and no fabricated CI speed gates. Future larger graphs/invalid inputs remain.
- Validation: `cargo build --release --locked` passes. Full benchmark succeeds:
  21 measurements, 105 retained samples plus 21 checked warmups. Independent
  report checks verify executable/corpus/runner/helper hashes, sample counts,
  ordered timing summaries and positive POSIX memory measurements. JavaScript
  syntax, documentation links and diff checks pass. No compiler behavior changed.
- Local machine: Linux x64, AMD EPYC 9V74, 3 visible logical CPUs; Rust/Cargo
  1.99.1, Node 24.22.1, Python 3.12.14. Warm median compiler version startup
  1.21 ms; 256-declaration check 2.25 ms, JS build 3.90 ms. Sampled process peak
  RSS across all operations ranges 8,781,824–37,842,944 bytes. These values are
  observations of this shared host/corpus, not universal limits or benchmarks
  against another language. Full raw report: target/benchmarks/compiler-runtime.json.
- G06 complete; next G07 property/fuzz regressions. G04 stays deferred and G05
  partial pending Windows execution. No Task Manager changes or external push.

## 2026-11-11: G04 deferred; G05 portable installer qualification preparation

- User requested skipping G04 because Windows is unavailable and moving to G05.
  G04 remains deferred, not passed. G05 also requires Windows; completed its
  portable evidence/reporting preparation without claiming platform execution.
- Added optional JSON evidence to installer transaction fixtures: host and
  PowerShell versions, test/helper SHA-256 hashes, completed checks, failures and
  explicit false flags for real compiler/clean Windows qualification. Windows
  CI now requests and uploads the report even when the suite fails.
- Added INSTALLER_QUALIFICATION.md with distinct old/new package, recovery,
  foreign-file, PATH/profile preservation and clean-machine procedures. Existing
  packaged acceptance replaces a candidate with itself; documented that this
  cannot establish distinct-version compatibility or clean-machine readiness.
- Validation: actual PowerShell 7 on Linux passes all 12 fixture checkpoints;
  target/installer/transaction-verification.json hashes and qualification flags
  were independently checked. A temporary isolated test copy with an injected
  failure exits nonzero and saves a failed report containing only completed
  checks. Documentation targets (146 files/301 links) and diff checks pass.
- No installer production behavior, Task Manager features or external publishing
  changed. G05 is partial pending actual Windows evidence; next independent
  contributor task is G06, the performance corpus.

## 2026-11-11: Contributor task G03 — LSP document lifecycle regressions

- Added batched protocol regressions without sleeps: cancelling one pending
  hover leaves its sibling outline and compiler diagnostics working; closing an
  edited document cancels its pending outline with ContentModified and clears
  diagnostics. Queries while closed return null. Reopening the same URI with
  version reset to 1 returns only the fresh function declaration.
- Replacing checked source with rejected Unicode produces an operational
  diagnostic and empty/null symbol results. Assert lifecycle requests receive
  exactly one response and no leftover stale diagnostics after server exit.
  Existing rapid-edit and invalid-source regressions remain in the same suite.
- These focused pending/debounce lifecycle cases passed existing server code;
  no compiler/server behavior change was required. They do not simulate an
  arbitrarily delayed compiler or prove all possible concurrent schedules.
- Validation: full LSP integration and developer-tools relocation suite pass,
  including the full LSP suite through installed launchers, unrelated working
  directories/spaced paths and installed editor check. Documentation links,
  JavaScript syntax and diff checks pass. No Task Manager changes or push.
- G03 complete. Next: G04, execute the existing responsive native fixture on
  actual Windows and retain source/compiler hashes and layout/focus evidence;
  Linux compilation cannot satisfy that platform gate.

## 2026-11-11: Contributor task G02 — combined Unicode diagnostic coordinates

- Added a focused CLI regression with an astral character in a preceding comment,
  combining/astral characters and a source escape before an invalid argument,
  a leading tab, CRLF line endings and a Unicode filename. Generate exact bytes
  in the test to avoid checkout newline conversion changing the fixture.
- Assert E3007/E3001, original UTF-8 byte slices, zero-based Unicode-scalar
  columns, one-based human locations and JSON file identity. Explicitly show
  scalar columns differ from both UTF-16 length and UTF-8 byte length. A tab
  remains one scalar; the decoded string newline does not change source lines.
  Check commands leave the source unchanged. Corrected source succeeds cleanly.
- Added matching LSP edits asserting UTF-16 positions and clearing both errors
  on the newer valid version, then closing the document. Clarified the existing
  JSON coordinate contract. This exposed a coverage gap, not a compiler bug;
  diagnostic codes, formatting and runtime/language behavior are unchanged.
- Validation: focused CLI regression passes (one test; 76 others filtered), full
  LSP integration passes, strict locked/all-target/all-feature Clippy and Rust
  formatting pass. Existing total Rust-suite results remain historical; no new
  full-suite total or Windows execution is claimed. Documentation links and diff
  checks pass. G02 recorded complete; next is G03. No Task Manager changes/push.

## 2026-11-11: Contributor task G01 — documentation/example baseline

- Started the contributor board in order. Added examples/catalog.json and a
  readable index classifying every example directory: eight executable programs,
  one local-package consumer, one host component, six checker-only samples and
  one proposal (Fielddesk). Internal Rust helpers are labeled separately.
- Real compiler smoke coverage checks all 17 directories. Runnable entries are
  executed through the interpreter and generated Node JavaScript with matching
  output; the host component only generates a view using fresh test state.
  Checker examples use --service-calls; the proposal receives wiring checks only.
  No proposal/service/native UI execution is implied. Evidence is written to
  target/docs/examples-verification.json.
- Added dependency-free local Markdown target checks with regression coverage
  for encoded/angle paths, reference definitions, code fences/generated folders,
  missing files/images, malformed escapes and machine-local/escaping targets.
  External URL availability and heading fragments are explicitly not checked.
  Both checker regression and real-repository/example checks are now in CI.
- Corrected README/course stale language-server/native-host/test status and
  working-directory guidance; made Fielddesk's proposed command flow explicit.
  Marked older assessment/handoff/release checkpoints as historical and linked
  current maturity/Windows status without rewriting historical validation claims.
  Updated contributor validation instructions and marked G01 complete in the
  maturity task board. Next contributor task: G02 diagnostic/Unicode regression.
- Validation: 145 Markdown files and 298 local targets pass; checker regressions
  pass; all 17 classified example checks and executable two-engine comparisons
  pass. Node syntax and diff checks pass. No compiler/runtime/native UI/Task
  Manager behavior changed, so the previous 570-test compiler run was not
  repeated. Platform-only commands retain their qualification limits. No push,
  external issue creation or release performed.

## 2026-11-11: Repository-wide maturity and contributor audit

- User requested a whole-repository assessment and recorded steps toward a
  serious general-purpose language that outside developers can help grow.
  Added docs/LANGUAGE_MATURITY_AUDIT.md with component/capability boundaries,
  prioritized development dependencies, per-track completion gates, a source map
  and 18 scoped contributor tasks. This is an engineering assessment of the dirty
  local tree, not a line-by-line security audit or remote release verification.
- Covered language/typing/IR/backends, partial application checking, local package
  lifecycle, stdlib/runtime/networking, UI/platforms, editor/LSP, installation,
  CI/releases, examples/course, contributor/security/conduct/licensing materials.
  Distinguish experimental contribution readiness from production/all-platform
  support. Windows foundations remain first and Task Manager enhancements paused.
- Main remaining sequence: review/share accumulated changes and qualify exact
  artifacts; truthful docs/version/support/maintainer policy; retained compiler
  type/symbol facts and structured project/multi-file compilation; useful data/
  error/resource APIs and reproducible packages; real server/browser/mobile and
  other desktop hosts; measured performance, sustained quality and stable releases.
  Existing milestones/semantics/design decisions and release approval rules are unchanged.
- Improved CONTRIBUTING with a reproducible checkout/smoke path, targeted test
  guidance and task-board links; added a concise local PR template. Corrected
  stale reserved-command/CI guidance, editor/native-UI status and package roadmap
  wording; labeled aspirational Fielddesk developer-experience material. Linked
  the current audit prominently from README/AGENTS/roadmap/status docs. No issues,
  maintainer assignments, new legal obligations or private contacts were invented.
- Fresh Linux validation: all 570 Rust all-target tests passed, no failures or
  ignored tests; formatting and strict locked/all-target/all-feature Clippy pass.
  Doc-test command succeeds with zero doctests. Nine dogfood applications pass;
  runtime differential matrix including 131 Float values passes. Formatter
  exercises eight real programs/both engines and 261 comment placements; language
  test integration passes. Relocated developer tools/full LSP/editor, VSIX
  admission, compiler symbol metadata, 115 UI admission checks and responsive
  source parity pass. Actual PowerShell installer-core transactions pass on Linux.
  Contribution greeting/JSON check/new project/generated test were exercised.
- Rust 1.74 is not installed locally; its current execution remains a CI gate.
  No new Windows/WPF, macOS, browser-language or mobile execution is claimed.
  Earlier VS Code/browser/reference-compile evidence remains separate. No runtime
  behavior changed in this audit, and no push/publication/Task Manager changes
  were performed. Evidence summary: target/repo-audit/verification.json.

## 2026-11-11: Native Windows UI responsive layout

- User redirected work to native UI. Updated only the shared compiled WPF host:
  bind horizontal text/row widths to actual available group space, wrap long
  labels/button captions, give row inputs a bounded preferred width and clear
  row-specific bindings when controls move into vertical groups. Native controls,
  drafts, selection, accessible names and event protocol remain intact. Initial
  size/minimums are capped to the primary Windows work area with a margin.
- Added an unrelated real-Sovra responsive fixture and native acceptance checks
  for narrow/wide/narrow overflow, retained control identity/draft/selection/focus
  and no application events on resize. Included the source in native evidence
  hashing. No Task Manager business changes or private UI protocol expansion.
- Downloaded Microsoft .NET Framework 4.8 reference assemblies (official NuGet
  package 1.0.3); PowerShell/Roslyn compiles the actual host and acceptance harness
  as C# 5 on Linux. Optional reproducible script records source hashes and
  native_windows_executed=false at target/native-ui-compile/verification.json.
  This checks compilation only; no Linux WPF rendering or Windows runtime pass
  is claimed. Windows CI runs the existing compiled-host suite with new cases.
- Real-Sovra interpreter/JavaScript fixture parity passes with strict v2 decoding,
  long labels and no view-generation state writes; added to CI. Native resize,
  screen-reader, work-area/DPI and multi-monitor execution remain Windows gates.
  No host default change, packaging release or push performed.

## 2026-11-11: Opt-in Windows upgrade and explicit recovery

- Added install-core.ps1 for manifest-owned tree verification and serialized
  same-parent directory replacement. Existing install defaults still refuse
  replacement; -Upgrade explicitly opts in. Source and copied candidate integrity
  are checked, candidate compiler/version/template checks run before and after
  activation, and previous files remain in an owned sibling backup.
- Failed activation restores the prior snapshot when possible and retains the
  failed candidate. No automatic backup deletion or application-data migration.
  Reject changed/unmanaged files, reparse points, duplicate/unsafe manifest paths
  and filesystem-root targets. Canonicalize trailing separators and Windows case
  for exclusive installer lease identity; retain lease files to avoid name races.
- Write/flush a bounded recovery receipt before moving the old directory, binding
  backup path, target prefix and compiler hash. Explicit rollback verifies that
  receipt and both package trees; it can restore a missing prefix after an
  interrupted move, or retain the displaced current snapshot for reversal.
  Preserve unrelated PATH text when adding bin; NoPersistPath remains available.
- Downloaded official PowerShell 7.7.0 to /tmp and verified its published SHA-256
  to execute real portable transaction tests on Linux. Tests pass for fresh and
  upgrade activation failures, overwrite refusal, lease contention, modified/
  unmanaged files, corrupt candidate, backup retention, rollback, target-bound
  receipts, simulated missing-prefix recovery, links and prefix normalization.
  PowerShell syntax checks pass. This does not execute Windows file-locking,
  PowerShell 5.1 or the full Windows installer locally.
- Windows CI now runs the transaction suite on PowerShell 5.1 and installed ZIP
  tests exercise real compiler upgrade/rollback, preserved outside state and user
  PATH. Packager includes the new helpers under integrity coverage. Native/clean-
  machine qualification is still pending. Directory moves/receipt flushing do not
  establish power-loss durability or registry atomicity; PATH errors occur after
  activation and retained snapshots remain available for explicit recovery.
- No compiler/UI/Task Manager behavior changes, no push or release. Updated
  Windows foundation review and operational docs. Uninstall, publisher signing
  and Windows qualification remain next foundation work.

## 2026-11-11: Windows developer-tools distribution

- Continued foundation work with a portable developer-tools bundle builder,
  installed fixed-mode Node launcher and PowerShell editor wrapper. Windows
  packager/installer now include editor, LSP and extension sources under
  developer-tools and preserve them in the existing integrity file list.
- Launcher checks Node 22+, manifest and adjacent installed compiler version,
  uses fixed script paths, and never loads project scripts or a compiler from
  project cwd. LSP uses direct Node binary stdio, avoiding PowerShell text-pipeline
  encoding. Node remains optional for normal compiler/application execution.
- Optional supplied VSIX is bounded and compared member-by-member with current
  extension sources and identity using a ZIP reader that never extracts paths.
  Reject unexpected/duplicate/missing members, stale code and unsupported layouts.
  Record VSIX SHA-256. Windows CI uses official vsce and supplies its artifact.
- Cross-platform relocation tests use a real compiler, full LSP from a spaced
  installation path/unrelated cwd, editor startup/check, Node-version boundary,
  version mismatch, missing compiler, invalid VSIX and existing-output refusal.
  Existing VSIX 0.3.0 passed source verification and bundle creation locally.
  Installed tests verify supplied VSIX bytes/identity. Windows tests exercise the
  editor wrapper; restricted-PATH tests retain Node-free compiler acceptance and
  now reject editor startup without Node.
- Linux relocated acceptance passed. Node syntax/diff checks passed. No Rust,
  Task Manager or WPF runtime behavior changed; prior compiler tests were not
  repeated. PowerShell installation and downloaded Windows artifact execution
  remain unverified locally and assigned to CI. Safe in-place upgrades and release
  qualification remain open. Updated review and installed-tool documentation.
  Version equality cannot distinguish every edited build sharing a version;
  integrity checks and exact installed acceptance remain necessary. No push/release.

## 2026-11-11: Review Windows foundations before application enhancements

- User set the sequence: review/qualify compiler, UI and surrounding Windows
  foundations first; update Task Manager afterward. Persisted in AGENTS.md,
  README and production handoff, with docs/WINDOWS_FOUNDATION_REVIEW.md recording
  findings, evidence boundaries and ordered readiness gates.
- Reviewed shared protocol/transport, native bridge/profile/process boundaries,
  Windows packaging/installer, CI and compiler/tooling qualification evidence.
  Priorities: current exact Windows/MSVC/native artifacts and clean-machine
  qualification, real accessibility/DPI/theme checks, safe installation lifecycle,
  developer-tool distribution and browser-host execution scope. New editor/LSP/
  VSIX tools are not copied by the Windows packager/installer. Existing install
  prefixes are deliberately refused; safe upgrades remain a separate gap.
- Reproduced browser acceptance failure: page-script fetch was denied by the
  fixture CSP. Replaced only that probe with the test HTTP client; retained the
  page policy and stale-action rejection assertion. Browser acceptance now passes.
- This review's checks passed: 115 protocol admissions, grouped/flat layout and
  persisted-event parity in both engines, actual Chromium component save/reset,
  literal markup/Unicode, stale-action rejection and narrow layout. Desktop/narrow
  screenshots inspected. Native WPF test was attempted and stopped explicitly
  because the host is Linux; no Windows execution or release readiness is claimed.
  Prior 570-test compiler and real VS Code evidence is recorded separately and
  was not rerun for this review-only change.
- No Task Manager source/business changes made in this review. Existing dirty
  compiler/UI/editor changes preserved. No push, packaging default change or
  release action performed. Next: Windows foundation qualification and highest
  priority shared-host/distribution fixes before application feature work resumes.

## 2026-11-11: Persist the cross-platform product goal

- User reaffirmed that Sovra should power mobile, desktop, web and more, then
  requested durable repository guidance. Added docs/PLATFORM_VISION.md and a
  prominent AGENTS.md instruction for future development sessions.
- Linked the direction from README, architecture, roadmap, UI architecture and
  production handoff. Distinguish intended Android/iOS, Windows/macOS/Linux,
  browser, server/CLI and other targets from actual support. Mobile runtime/UI/
  packaging remains planned; current Task Manager and IDE/host work are slices.
- Record portable compiler semantics and explicit target rendering/device/
  lifecycle/packaging boundaries as implementation guidance. No mobile framework,
  backend technology, ABI, syntax or memory-model decision is made here. Preserve
  milestone numbering and release gates. Reword the README desktop focus as an
  implementation checkpoint so it does not obscure the general-purpose goal.
- Validation: documentation links and diff whitespace checked. Documentation and
  agent guidance only; no executable behavior changed and no tests rerun.

## 2026-11-11: Parameter and local IDE navigation

- Extended opt-in successful standalone symbol reports with separate `locals`
  and `local_references` arrays, preserving function declaration/reference indices
  and default JSON/failed-source behavior. Parameters and let declarations have
  exact identifier spans and bounded signature text. Explicit annotation spelling
  is retained; inferred local types are explicitly unavailable, without guessing.
- Compiler-owned AST traversal processes let initializers before inserting their
  bindings, restores branch/loop scopes and keeps function/local namespaces
  separate. Cover assignment targets, array indices/targets, record value fields
  and field receivers without treating field names as variable references.
  Independent function scopes prevent cross-function parameter identity leakage.
- Local traversal is restricted to successfully checked/depth-bounded ASTs, with
  an 8,192-node allowance and the remaining shared 512 KiB metadata budget. Stop
  safely on exhausted or oversized metadata and preserve valid included indices.
  No source syntax, semantic rules, stage APIs, Task Manager or package loading
  changes. Existing function-only outlines remain unchanged.
- LSP 0.3.0 includes local ranges in the existing forward UTF-16 conversion pass;
  hover/definition select variable identities before function-call evidence.
  Existing version invalidation, bounded pending requests, cancellation, strict
  framing and Workspace Trust boundaries remain in force.
- Validation on Linux: all 570 Rust all-target tests passed, none ignored;
  strict all-target/all-feature Clippy and formatting passed. Real-compiler symbol
  regressions cover parameter, branch/loop/same-scope shadowing, initializer order,
  assignment, function/local namespaces, arrays/records, separate functions and
  shared metadata exhaustion. LSP tests verify parameter hover and inner/outer
  definition targets across CRLF sources. Actual VS Code 1.106.0 passed new
  parameter/local hover and shadowing definitions plus existing IDE/task tests.
- Package: target/ide/sovra-language-0.3.0.vsix; actual host evidence is in
  target/ide/vscode-verification.json. Rebuild compiler before using the upgraded
  extension. Other host platforms remain unverified locally. No push, PR update
  or Marketplace publication performed.
- Next: retain checked inferred types and type/field symbol evidence, then use
  compiler scope information for semantic completion. References/rename, package
  roots and browser-editor LSP wiring remain planned.

## 2026-11-11: Checked function IDE navigation

- Continued IDE work with opt-in standalone `check --format json --symbols`.
  The compiler emits function declarations with exact name ranges, bounded source
  signature excerpts and validated AST call targets, including module/private
  functions within valid visibility contexts. Builtin signatures come from the
  Rust registry. Plain JSON and failed-source reports retain their existing shape;
  no source syntax/type semantics or stage APIs change. Reject non-JSON/project/
  service-call combinations and repeated flags; update the exact CLI help test.
- Bound evidence by 8,192 declarations, 8,192 visited body nodes, 512 KiB report
  allowance and 4 KiB signature excerpts, marking truncation. Included reference
  indices remain valid. Existing source/AST budgets continue to apply. Export is
  compiler-owned and restricted to semantically valid whole-source ASTs, rather
  than JavaScript regex name guessing. Local/type/field resolution is omitted.
- LSP/VS Code 0.2.0 adds function hover, same-file definition navigation and
  outlines. Convert symbol byte offsets together in a forward UTF-16 pass;
  invalidate evidence on changes/failures/close. Hover uses plaintext and escaped
  VS Code Markdown. Definition returns declaration identifier ranges; builtin
  calls have signatures with no invented file definition.
- Actual VS Code tests exposed cached empty outlines from requests arriving
  before checks completed. Fixed by waiting for the checked document version:
  at most 64 pending symbol queries, eleven-second deadline, cancellation and
  ContentModified errors on version changes. Added focused protocol regressions.
- Validation on Linux: all 570 Rust all-target tests passed, none ignored;
  formatting and strict all-target/all-feature Clippy passed. Real-compiler
  symbol suite verifies compatibility, Unicode ranges, visibility, actual calls
  vs string contents, flag rejection and traversal/byte ceilings. LSP integration
  verifies hover/definition/outline, CRLF/astral Unicode, waiting, cancellation and
  stale evidence alongside existing lifecycle/admission tests. Added symbol suite
  to CI. No changes to Task Manager or package-root checking.
- Actual VS Code 1.106.0 passed function hover/navigation/outline plus existing
  diagnostics, restart and check/IR/JS/run tasks. Restricted-mode host passed
  again. Metadata-boundary tests also revealed the prior extension advertised
  unsupported block comments; removed that setting/grammar pattern to match the
  compiler's actual line-comment syntax. Local package is
  target/ide/sovra-language-0.2.0.vsix; host evidence is in target/ide JSON files.
  No Marketplace publication, push or PR update performed.
- Next: compiler-resolved local/parameter/type evidence and semantic completion;
  package roots, references/rename and browser-editor LSP connection remain planned.

## 2026-11-11: Standard language server and VS Code integration

- User requested popular-IDE integration. Added a dependency-free Node stdio
  LSP adapter under toolchain/ide/language-server and an installable VS Code
  extension in toolchain/ide. No Rust stage/CLI/diagnostic schema changes.
- Live unsaved standalone source checks use the real compiler's JSON report.
  Preserve diagnostic codes, map snapshot identity back to document URI, convert
  UTF-8 byte offsets to UTF-16 positions including astral Unicode and CRLF.
  Versioned changes debounce/serialize, cancel older checks and reject stale
  output. Closing clears diagnostics. Basic keyword/type suggestions are explicit;
  no semantic completion, hover, definitions or package-root support is advertised.
- Bounded framing (2 MiB messages/4 KiB headers), strict UTF-8 JSON, document
  limits (32 open, 512 KiB each, 4 MiB total), fixed compiler arguments with no
  shell, closed stdin, private temporary snapshots, ten-second direct-child
  timeout and 1 MiB output. Compiler failures become operational diagnostics.
  Normal protocol shutdown waits for cleanup; forced termination is qualified.
- VS Code adds syntax highlighting, comments/brackets, live diagnostics,
  basic suggestions, restart and explicit check/IR/JS/run process tasks. Gate
  compiler/server processes on Workspace Trust; executable settings restricted.
  Commands handle single-file windows and paths containing spaces. Commands run
  trusted source with normal user permissions; LSP itself never executes source.
- Validation on Linux: real-compiler LSP integration passed framing/lifecycle,
  source updates, UTF-16/CRLF, stale versions, malformed UTF-8, close, per-document/
  open-count/aggregate limits and a valid file-writing source checked without
  executing it. Added the dependency-free suite to cross-platform CI.
- Actual VS Code 1.106.0 host passed activation, unsaved diagnostics, Unicode
  ranges, basic suggestions, edit refresh, restart and check/IR/JS/run tasks with
  spaces in paths. Separate restricted workspace passed diagnostics/restart
  gating. The official test helper disables Workspace Trust unconditionally;
  restricted tests launch the downloaded official host directly to exercise it.
  Evidence: target/ide/vscode-verification.json and
  vscode-untrusted-verification.json. Official vsce 3.6.2 packages the local
  target/ide/sovra-language-0.1.0.vsix. No Marketplace publication or push.
- Documented VS Code installation and standard Neovim/Eglot connection examples.
  Other editors and Windows/macOS IDE hosts remain unverified locally. Dedicated
  JetBrains/Visual Studio plugins, semantic LSP capabilities and browser-editor
  LSP wiring remain planned. Compiler and prior UI/editor work are preserved.
  Next: compiler-backed symbol information for semantic IDE capabilities.

## 2026-11-11: Multi-document editor workspaces

- Continued the requested editor work with new source files, a selectable list,
  independent drafts, cursor retention and version-one JSON workspace export/
  import. Export includes stable workspace identity and active source; existing
  single-file local drafts migrate. Browser storage remains origin-specific.
- Shared browser/Node validation rejects unsafe/duplicate case-insensitive names,
  invalid Unicode, absent active files, unsupported schemas and invalid identities.
  Enforce 64 files, 512 KiB aggregate UTF-8 source and 4 MiB imported JSON. Import
  validates before replacing current state; no imported filename is a host path.
- Compiler actions still pass only selected source through the existing bounded
  temporary-file host. Display the selected identity in diagnostics and discard
  results on file switches. Package manifests/dependency filesystem access need
  separate containment work; these drafts do not establish linked-package support.
- Validation: workspace roundtrip/admission tests pass at exact count/Unicode byte
  limits; Chromium covers separate source drafts, selected-file execution, cursor
  retention, reload, workspace export/import, invalid import recovery and stale
  results after file switching. Existing check/run/Stop and diagnostic workflows
  remain covered. Added dependency-free workspace tests to CI. Screenshots live
  in target/editor/. No language/Task Manager changes or push performed.
- Next: language-aware highlighting/search and contained package-root loading.

## 2026-11-11: Experimental compiler editor

- User explicitly requested a compiler editor after choosing shared UI work.
  Added a dependency-free local Node host and responsive browser editing surface
  under toolchain/editor, preserving existing compiler and application contracts.
- Source editing/open/download and browser drafts; real JSON check with clickable
  UTF-8-to-UTF-16 diagnostic navigation; real IR/JS builds and interpreter Run.
  Source edits invalidate pending results. No arbitrary path/flag/shell interface.
- Loopback-only host with exact Host/Origin/session-token checks, fixed assets,
  CSP, strict UTF-8/scalar source admission, 1 MiB request/output caps, ten-second
  direct-child limit, Stop and one active operation. Private temporary source is
  cleaned before the next operation. Integration tests exposed and fixed a race
  where a response arrived before cleanup released the compiler slot.
- Linux validation: core editor integration and actual Chromium browser suites
  passed, including real check/run/IR/JS, Unicode diagnostic selection, literal
  markup output, file open/download, reload drafts, Stop/recovery, time/output
  caps, invalid sessions/requests and narrow layout. Browser screenshots were
  inspected at target/editor/desktop.png and narrow.png. Core suite added to CI.
- Experimental single-file developer preview, not a complete IDE or runtime
  sandbox. No multi-file/package editing, highlighting, completion, debugger,
  native packaging or write-back saves yet. Run retains real OS file permissions.
  Windows/macOS browser execution remains unverified locally. Prior compiler and
  shared UI changes are preserved; no new push or PR update performed.
  Next: multi-file workspace identity and language-aware editing capabilities.

## 2026-11-11: Enable approved primary project scanner defaults

- User approved G07 implementation contract defaults. Ordinary check_project now enforces
  16 MiB/source, 64 MiB cumulative source bytes, 4,096 source paths, 4,096
  scheduled directories (including root) and 100,000 yielded directory entries.
  Explicit check_project_with_scan_limits callers retain their own allowances.
  Default primary scanning now shares limited mode's fail-fast read-error policy.
- Added real exact-default regressions for 16 MiB source bytes, 4,096 source
  files and 4,096 directories, with overflow rejection. A 16 MiB + 1 explicit
  allowance still succeeds, proving there is no hidden second default check.
  Human/JSON check and --service-calls CLI admission reject oversized primary
  source with E4150 and null filesystem-error location before body inspection.
- Validation on Linux: all 570 tests passed, none ignored (455 library, 76 CLI,
  two mutation, seven frontend-limit, eight lowering-limit, twelve package-limit,
  nine primary-scan-limit and one example). Cargo check/build, root/fuzz formatting,
  strict root/fuzz all-target Clippy and diff checks passed.
- Updated accepted design decision, specification, JSON/security references and changelog.
  Work remains local on compiler/interface-string-budgets; PR #2 and Task
  Manager/UI are unchanged. These are primary-scan input allowances, not optional
  service/body-read quotas or complete diagnostic/metadata/CPU/memory bounds.
  Next: remaining scanner error and metadata production with explicit API scope.

## 2026-11-11: Add caller-selected primary project scan input quotas

- Added ProjectScanLimits and check_project_with_scan_limits for primary
  application-wiring discovery/read admission: per-source/aggregate UTF-8 bytes,
  retained source paths, scheduled directories and yielded directory entries.
  Non-source entries and root/empty directories count; source aliases consume
  each read allowance. Existing ProjectCheck/public stage signatures remain.
- Discovery stops before retaining an excess path; reads honor the smaller
  per-file/remaining aggregate allowance plus one detection byte. E4150 reports
  resource/path exhaustion with no invented source location or partial successful
  ProjectCheck. Downstream wiring/import validation is skipped after stopping.
- A failed read may consume bytes before erroring, so limited mode stops on
  E4009 I/O/UTF-8 failure instead of reusing the uncharged allowance. Legacy
  check_project retains its prior policy and error-collection behavior; optional
  service/body inspection still rereads sources through separate APIs.
- Six integration tests cover exact/overflow dimensions, zero/empty input,
  UTF-8 bytes, ignored-file fan-out, failure stopping, invocation independence,
  valid-project parity and Unix symlink read duplication.
- Validation on Linux: all 566 tests passed, none ignored (455 library, 75 CLI,
  two mutation, seven frontend-limit, eight lowering-limit, twelve package-limit,
  six primary-scan-limit and one example). Cargo check/build, root/fuzz formatting,
  strict root/fuzz all-target Clippy and diff checks passed.
- G07 implementation contract proposes primary-scan defaults of 16 MiB/source, 64 MiB total source,
  4,096 source paths, 4,096 scheduled directories and 100,000 yielded entries.
  Default activation awaits the compatibility decision required by AGENTS.md.
  Updated specification, JSON/security notes and changelog. Work remains local
  on compiler/interface-string-budgets; PR #2 and Task Manager/UI are unchanged.
- These are input quotas, not aggregate diagnostic/metadata/CPU/memory bounds;
  source-line copies, filesystem races/containment and optional body/contract
  inspection remain separate work. Next: decide the primary-scan default policy,
  then address remaining scanner error/metadata production.

## 2026-11-11: Stream delegated tool diagnostics and escape JSON DEL/C1

- Audit confirmed formatter/doctor human fields already used the established
  terminal policy. Replaced temporary escaped-string copies with the shared
  streaming adapter, and append doctor report fields directly to their existing
  output buffer. Help/report layout, ordinary Unicode and full field text remain.
- Reproduced a failing serialization regression: shared check/test/doctor JSON
  string encoding emitted DEL/C1 as raw scalars. Encode U+007F–009F with standard
  JSON Unicode escapes alongside existing C0 handling. Parsed targets, messages,
  file identities and other values are unchanged; schema version remains 1.
- Added all-control-character JSON round-trip coverage, exact doctor human
  report comparison with 20 KiB evidence, delegated fmt/doctor argument-error
  checks retaining static help, and raw DEL/C1 absence checks on CLI JSON output.
  Decoder assertions preserve original control scalars rather than human-display
  escape text. Before-fix evidence: target/terminal-diagnostics/json-before.log.
- Validation: all 560 tests passed, none ignored (455 library, 75 CLI, two
  mutation, seven frontend-limit, eight lowering-limit, twelve package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy and diff checks passed.
- Updated specification, JSON/security notes and changelog. Work remains local
  on compiler/interface-string-budgets; PR #2 and Task Manager/UI are unchanged.
  No new acceptance limits, output quota or runtime/formatter value semantics
  were introduced. Raw scanner resource contracts and aggregate report-memory
  accounting remain open. Next: source/error resource accounting for scanner
  paths with explicit compatibility boundaries.

## 2026-11-11: Prevent terminal control injection in main CLI error lines

- Reproduced failing subprocess regressions: main CLI human I/O/argument errors
  and check/run/build source diagnostics emitted raw ESC, carriage-return,
  newline, DEL or C1 controls from supplied text. Added a streaming formatting
  adapter using the existing std::escape_terminal C0/DEL/C1 policy and routed
  main CLI-generated stderr error lines through it.
- Control scalars render as uppercase printable Unicode escapes; ordinary
  Unicode and backslashes remain unchanged. Source-file prefixes now format
  directly instead of constructing an owned prefix. The adapter allocates no
  complete escaped message and propagates downstream formatting exhaustion.
- Human presentation changes only: decoded JSON messages/targets/locations,
  raw Diagnostic data, emitted code, exit status and intentional program output
  retain existing behavior. Retained message caps still apply before escaping;
  escaped display length can grow and is not a new output byte quota.
- Unit tests cover every C0/DEL/C1 scalar, printable Unicode/backslashes, Debug
  formatting and early exhaustion. Subprocess tests cover I/O paths, arguments,
  check/run/build source controls, unchanged JSON target/message data and raw
  intentional program output. Both source/control regressions failed before
  the fix. Before-fix evidence: target/terminal-diagnostics/before.log.
- Validation: all 557 tests passed, none ignored (453 library, 74 CLI, two
  mutation, seven frontend-limit, eight lowering-limit, twelve package-limit and
  one example); the expanded program-output assertion also passed separately.
  Cargo check/build, root/fuzz formatting, strict root/fuzz all-target Clippy,
  24 isolated security checks, depth-probe assertions and diff checks passed.
- Updated specification, JSON/security notes and changelog. Work remains local
  on compiler/interface-string-budgets; PR #2 and Task Manager/UI are unchanged.
  Delegated tooling/report renderers, raw scanner contracts and complete
  memory/CPU bounds remain separate work. Next: audit delegated diagnostic
  renderers and machine-readable control escaping without changing decoded data.

## 2026-11-11: Stream guarded CLI I/O and language-test diagnostics

- Migrated four already-guarded emitters to diagnostic_message!: CLI check
  metadata/source-read failures, language-test source-read failures and invalid
  test signature discovery. They no longer eagerly format full source-derived
  names/paths before the existing retained-message guard.
- Scanner audit found that public application inspection/error-string APIs and
  some service reports still expose raw results. Their contracts were preserved;
  imposing scanner-wide caps requires separate resource-policy work. This slice
  does not alter command-line option errors, runtime output or raw inspection.
- Added a 20 KiB invalid test-name regression preserving E5001, the full function
  range and source-file identity, with no test execution. A subprocess regression
  verifies identical human clipping and JSON E0001/null location while preserving
  the entire 20 KiB requested path in the version-one target field.
- Validation: all 553 tests passed, none ignored (451 library, 72 CLI, two
  mutation, seven frontend-limit, eight lowering-limit, twelve package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy and diff checks passed.
- Updated specification, JSON/security references and changelog. Work remains
  local on compiler/interface-string-budgets; PR #2 and Task Manager/UI are
  unchanged. Raw scanner results, eager metadata, formatter internals, full target
  identity and JSON escaping remain outside complete memory/CPU bounds.
  Next: audit terminal diagnostic rendering and raw scanner resource contracts.

## 2026-11-11: Stream project, manifest and package diagnostic production

- Added an internal diagnostic_message! wrapper around the verified bounded
  formatter and migrated 57 direct formatting sites in the main project,
  manifest and executable package emitters. Private/public compiler stage
  signatures and the existing 4 KiB retained-message policy are unchanged.
- Package cycle diagnostics now format borrowed active paths in their original
  order, without collecting displayed path strings and joining a full chain.
  Route/page path validation returns a borrowed structured problem rather than
  building a full intermediate error string before the outer diagnostic.
- Added exact old/new clipping comparisons for long Unicode manifest sections,
  long manifest keys, short/large cycle chains, all four path-problem forms and
  long undeclared dependency/missing module names. Regressions retain consuming
  source ranges, file identity, line context, error codes and message capacities.
- Validation: all 551 tests passed, none ignored (450 library, 71 CLI, two
  mutation, seven frontend-limit, eight lowering-limit, twelve package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy and diff checks passed. Existing deterministic compiler
  mutations remain part of the full suite; focused project/package formatting
  regressions directly exercise the changed emitters.
- Updated specification, JSON/security references and changelog. Work remains
  local on compiler/interface-string-budgets; PR #2 and Task Manager/UI are
  unchanged. Other emitters, eager lookup/metadata construction, formatter
  internals, source-file strings and JSON escaping remain outside complete
  memory/CPU bounds. Next: audit remaining scanner, CLI and test-configuration
  diagnostic producers.

## 2026-11-10: Bound semantic diagnostic formatting during production

- Semantic diagnostics previously built full format! strings before applying
  the approved 4 KiB retained-message guard. Added a fmt::Write sink with a
  4 KiB text buffer that stops standard Display/Debug production on exhaustion,
  preserves UTF-8 boundaries and emits the existing prefix/truncation suffix.
  Small results release spare capacity; public raw diagnostics remain unchanged.
- Converted 52 direct semantic diagnostic formatting sites (including scoped
  types and imported interfaces) to lazy format_args! through the guarded
  constructor. Qualified lookup keys and other eager argument construction are
  explicitly outside this text-buffer guarantee. Codes, ranges, owning files,
  clipped text and valid-source acceptance are unchanged.
- New tests compare streaming output byte-for-byte with existing clipping for
  exact/overflow boundaries, UTF-8, escaped Debug output and nested named-type
  diagnostics. A counted Display producer proves production stops early rather
  than constructing its entire oversized output. Existing long-name and report
  flood/CLI regressions continue passing.
- Validation: all 547 tests passed, none ignored (447 library, 71 CLI, two
  mutation, seven frontend-limit, eight lowering-limit, eleven package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy, 24 isolated security checks, depth-probe assertions and diff
  checks passed. AddressSanitizer source fuzzing completed 34,081 runs in
  16 seconds without a reported failure; retained log/hash:
  target/fuzz-evidence/streamed-diagnostics-source.*.
- Updated specification/security notes/changelog. Work remains local on
  compiler/interface-string-budgets; PR #2 and Task Manager/UI are unchanged.
  Formatter internals, eager values, nonsemantic emitters, source-file strings
  and JSON escaping still lack complete memory/CPU bounds. Next: extend bounded
  production to remaining source-controlled diagnostic emitters.

## 2026-11-10: Share inferred record identities across lowering facts

- Found repeated full-name copies in ValueType::Record: annotation lookup owned
  a fresh record name and local/array fact cloning duplicated it again. Record
  registry keys and inferred facts now share immutable Arc<str> identity storage
  within the lowering invocation. Distinct record identities remain distinct;
  fresh invocations create independent registries.
- Runtime record copying, emitted owned IR identities, per-occurrence IR string
  accounting, language rules, public APIs and resource defaults are unchanged.
  This is trusted Rust compiler metadata sharing, not a Sovra memory-model change.
- Added and passed a baseline end-to-end regression before the change: a record
  with a 4 KiB name flows through 200 local bindings and nested array replacement,
  emits the underlying identity and prints 1.5. A helper regression proves 10,000
  inferred fact copies and aliases share the registry's identity allocation,
  with distinct module records and fresh invocations remaining independent.
- Validation: all 544 tests passed, none ignored (444 library, 71 CLI, two
  mutation, seven frontend-limit, eight lowering-limit, eleven package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy and diff checks passed.
- Updated spec/security/changelog. Work remains local on
  compiler/interface-string-budgets; PR #2 and Task Manager/UI are unchanged.
  Other helper maps, array-fact containers, semantic copies and transient
  formatting still lack a complete process memory/CPU quota. Next: audit
  declaration-backed helper copies and transient diagnostic formatting.

## 2026-11-10: Precompute canonical alias names for lowering

- Replaced TypeFacts' per-lookup chain walk and allocated cycle-detection set
  with one iteratively resolved table per lowering invocation. Terminal Arc<str>
  values are shared across chains and fan-out rather than copied into every
  alias entry. The temporary source graph and terminal interner are dropped
  after construction; no persistent/global cache was introduced.
- Preserved the old walker's defensive behavior for trusted-stage cycles: cycle
  members retain their own spelling and incoming paths retain their first cycle
  entry. Unknown spellings remain unchanged; checked source still rejects cycles.
  Canonical runtime record identities, widening, diagnostics and defaults remain.
- Added differential comparison against the original walker over 32 generated
  256-node graphs, explicit self/cycle/tail cases, 10,000-node chains plus 10,000
  fan-out aliases sharing one 4 KiB terminal, fresh per-lowering contexts and an
  end-to-end 1,000-alias fixture with repeated alias-returning calls/local binds.
- Validation: all 542 tests passed, none ignored (443 library, 71 CLI, two
  mutation, seven frontend-limit, seven lowering-limit, eleven package-limit and
  one example); the expanded local-binding fixture also passed separately.
  Cargo check/build, root/fuzz formatting, strict root/fuzz all-target Clippy,
  24 isolated security checks, depth-probe assertions and diff checks passed.
  AddressSanitizer source fuzzing completed 37,989 runs in 16 seconds without a
  reported failure; log/hash retained in target/fuzz-evidence/canonical-table-source.*.
- One isolated debug-build profile emitted byte-identical IR for 1,000 aliases
  and 1,000 record constructions: pre-change binary 1.8849 s, current 0.0478 s.
  This single synthetic measurement is not production-scale qualification.
  Artifact: target/fuzz-evidence/canonical-table-profile.json; no source executed.
- Updated spec/security/changelog. Changes remain local on
  compiler/interface-string-budgets; PR #2 and Task Manager/UI are unchanged.
  Table/graph construction and temporary/helper storage are still outside a
  complete memory/CPU budget. Next: audit remaining helper storage amplification.

## 2026-11-10: Replace repeated IR alias propagation and share field metadata

- Confirmed that semantic alias resolution already memoizes chains. Lowering
  still walked each Float alias chain independently and repeatedly scanned all
  record aliases until propagation converged, cloning field sets per alias.
  Replaced these operations with one reverse-dependency graph and worklists.
  Each reachable alias is enqueued once per fact propagation; record aliases
  share immutable Arc-owned Float-field sets instead of duplicating their names.
- Checked source acceptance, widening, language value/alias semantics, diagnostics
  and resource defaults are unchanged. This is trusted compiler metadata sharing,
  not a change to Sovra's memory model. Disconnected cycles/unknown endpoints in
  trusted-stage helper inputs terminate without gaining Float/record facts.
- Added and passed a 1,200-record-alias execution regression before the change;
  it still prints 1.5 afterward. A helper test covers 5,000 record and 5,000 Float
  aliases, module-qualified aliases, shared metadata identity and defensive cycles.
- Validation: all 538 tests passed, none ignored (440 library, 71 CLI, two
  mutation, seven frontend-limit, six lowering-limit, eleven package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy, all 24 isolated security checks, depth-probe assertions and
  diff checks passed. AddressSanitizer source fuzzing completed 38,178 runs in
  16 seconds without a reported failure; retained log/hash:
  target/fuzz-evidence/alias-worklist-source.*.
- One isolated debug-build profile emitted byte-identical IR for 2,000 root-record
  aliases: preserved pre-change binary 6.8591 s, current binary 0.0329 s. This is
  one synthetic local measurement, not production-scale qualification. Artifact:
  target/fuzz-evidence/alias-worklist-profile.json; source was not executed.
- Updated specification/security notes/changelog. Changes remain local on
  compiler/interface-string-budgets; PR #2 and Task Manager/UI are unchanged.
  Helper name storage, per-expression canonical-name walks and other semantic
  work remain outside complete memory/CPU bounds. Next: address repeated
  canonical-name lookup without introducing persistent caches or changing types.

## 2026-11-10: Reuse immutable package interface type registries

- Package interface normalization previously rebuilt the owner's complete named
  type registry for each import and independently for record/export validation.
  Added one immutable InterfaceTypes context per prepared canonical package,
  reused by those operations and retained only within that compilation.
- Existing public APIs, accepted-source rules, diagnostics and node/string quota
  definitions are unchanged. Every metadata copy is still charged. Contexts
  retain owner types despite consumer aliases and are rebuilt for later graph
  compilations; no process-global or filesystem-persistent cache was added.
- New regressions check snapshot isolation for Int/Float aliases, per-copy E3024
  exhaustion under reuse, duplicate aliases to one producer, imported widening
  despite a consumer-owned alias, dependency changes between compilations and
  rejection of newly invalid dependency types.
- Validation: all 536 tests passed, none ignored (439 library, 71 CLI, two
  mutation, seven frontend-limit, five lowering-limit, eleven package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy and diff checks passed.
- One isolated debug-build profile searched exact interface-byte thresholds for
  a 500-alias dependency with 100 imports and that dependency alone. Preserved
  pre-change and current profiler binaries measured 4.2606 s and 0.2998 s with
  identical resulting byte counts. This is a single synthetic local measurement,
  not production-scale performance/security evidence. Artifact retained at
  target/fuzz-evidence/interface-context-profile.json; no source was executed.
- Updated specification, compiler security notes and changelog. Work remains
  local on compiler/interface-string-budgets; PR #2 and Task Manager/UI are
  unchanged. Registry storage and remaining per-annotation resolution are still
  helper/semantic work outside complete memory/CPU bounds. Next: examine alias
  resolution complexity and temporary registry growth.

## 2026-11-10: Enable approved interface string materialization default

- User approved G12 implementation contract's 128 MiB cumulative graph allowance. Ordinary package
  compilation, source-limit, graph-limit and compilation-limit APIs now retain
  this default; executable package check/run/build/test share it. The explicit
  interface byte API continues honoring the caller's selected allowance.
- Added a real exact-default regression: 65,535 repeated imports of a 1,020-byte
  function name, plus export/reference metadata, materialize exactly 128 MiB.
  One more import fails with E3024 through all ordinary package APIs; an explicit
  allowance of 128 MiB + 2,048 bytes still compiles and executes correctly.
  Five CLI paths (human/JSON check, run, build and test) reject overflow before
  program execution, without hitting the separate source/AST/interface-node caps.
- Validation: all 534 tests passed, none ignored (438 library, 71 CLI, two
  mutation, seven frontend-limit, five lowering-limit, ten package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy and diff checks passed.
- Updated accepted design decision, specification, JSON/security references, local-package
  course and changelog. Task Manager/UI unchanged. This work remains local on
  compiler/interface-string-budgets; PR #2 is unchanged. Component exclusions
  remain documented. Next compiler hardening: repeated type-resolution work and
  temporary/helper storage growth.

## 2026-11-10: Add opt-in cumulative interface string materialization

- Added compile_with_interface_string_limit with one byte allowance across the
  canonical package compilation. Normalized signature names/parameters/types,
  exported/attached records, generated alias ASTs and qualified visible/reference
  labels are charged before retained copies. Repeated materializations count
  again even when overwritten or discarded; E3024 returns no partial success.
- Signature copying now constructs parameter metadata directly instead of
  cloning annotations before canonical replacement. Exported record fields
  normalize directly without intermediate synthetic function signatures.
  Factored these related operations into semantic/interfaces.rs; public stage
  signatures and PackageCompilationLimits remain compatible.
- Import quota failures point to consumer import statements, while ordinary
  semantic errors retain owner context. Cached attached-record copies use their
  import ranges. Added independent exact payload counts and every-smaller-limit
  checks, repeated imports, zero metadata, generated record identities, long
  aliases normalizing to Int, UTF-8 bytes and usize overflow prevention.
- Validation: all 532 tests passed, none ignored (438 library, 70 CLI, two
  mutation, seven frontend-limit, five lowering-limit, nine package-limit and
  one example). The expanded long-alias regression also passed separately.
  Cargo check/build, root formatting, strict root/fuzz all-target Clippy and
  diff checks passed. Profiles without execution measured 464 interface bytes
  for the local-package app and 117 for its utilities package.
- G12 implementation contract proposes a 128 MiB graph default, pending the compatibility decision
  required by AGENTS.md. Ordinary package byte acceptance remains unchanged.
  Specification, JSON/security references and changelog describe the opt-in API
  and exclusions: semantic AST copies, lookup/target maps, type-resolution and
  formatting temporaries, allocator overhead and IR/backend/runtime storage.
- Work is local on compiler/interface-string-budgets, based on PR #2; it has not
  changed that published PR. Task Manager/UI untouched. Next: review the byte
  default, then investigate repeated type-resolution work and temporary storage.

## 2026-11-10: Enable approved cumulative package compilation defaults

- User approved G12 implementation contract graph ceilings: 1,000,000 source AST nodes, 250,000
  interface metadata nodes, 4,000,000 linked IR instructions and 256 MiB retained
  linked IR strings. Ordinary package compile, source-limit and graph-limit APIs
  now apply these quotas; package check/run/build/test inherit the same compiler.
  Explicit compilation-limit callers retain their selected allowances.
- Added real default-boundary regressions for exactly 1,000,000 AST nodes across
  two canonical sources and exactly 250,000 materialized interface nodes.
  Overflow is rejected with E3020/E3023; a larger explicit interface allowance
  still compiles and executes correctly. All five CLI paths (human/JSON check,
  run, build and test) reject interface overflow before program execution.
- Validation: all 529 tests passed, none ignored (437 library, 70 CLI, two
  mutation, seven frontend-limit, five lowering-limit, seven package-limit and
  one example). Cargo check/build, root/fuzz formatting, strict root/fuzz
  all-target Clippy and diff checks passed.
- Updated accepted design decision, specification, diagnostic/security references and
  changelog. Task Manager/UI unchanged; changes remain local. Component quotas
  still exclude interface string bytes, initial parsing allocations, repeated
  semantic work, helper/temporary storage and backend output. Next compiler work:
  bound interface string materialization and investigate repeated semantic work.

## 2026-11-10: Add cumulative package admission and linked IR quotas

- Implemented compile_with_compilation_limits with canonical-source AST,
  interface metadata-materialization and final linked instruction/string quotas.
  ASTs are counted before semantic cloning; signatures, parameters, record cache
  entries/attachments and aliases are charged before metadata materialization.
  Exhaustion uses E3020/E3023 and E3021/E3022 without successful partial output.
- Moved function/call/record symbol rewriting into the shared IR emitter so
  qualified UTF-8 names count at their final linked sizes across all packages.
  Signature normalization now copies metadata directly instead of cloning and
  immediately clearing a function body for each import.
- Five package regression tests cover exact/overflow/zero quotas, canonical alias
  deduplication, repeated interface copies, every smaller instruction/string
  allowance, empty entry names, semantic failure and interpreter output parity.
  A new failing provenance assertion reproduced foreign declaration offsets being
  paired with a consumer path; consumer record-copy errors now use import ranges.
- Validation: all 526 tests passed, none ignored. Cargo check/build, root/fuzz
  formatting and strict root Clippy passed. An AddressSanitizer source campaign
  on the shared emitter completed 41,802 runs in 16 seconds without a reported
  failure; retained log/hash: target/fuzz-evidence/package-emitter-source.*.
- Profiled the two reviewed local-package examples without executing source;
  exact counts and limits are documented in G12 implementation contract. Proposed graph defaults:
  1,000,000 AST nodes, 250,000 interface nodes, 4,000,000 IR instructions and
  256 MiB linked IR strings. Existing package default acceptance is unchanged
  pending the compatibility decision required by AGENTS.md.
- Updated specification, diagnostic/security references and changelog. Task
  Manager/UI untouched. These quotas exclude interface string bytes, temporary
  and helper storage, initial parsing, repeated semantic work and backend output;
  they are not complete memory/CPU bounds. Next: decide the graph default policy.

## 2026-11-10: Enable approved standalone AST and IR defaults

- User approved G12 implementation contract defaults: 250,000 AST nodes, 1,000,000 retained IR
  instructions and 64 MiB retained IR string payload per standalone source unit.
  SemanticAnalyzer::analyze now admits syntax before semantic cloning; checked
  ir::lower_program, standalone run/build and source test compilation additionally
  enforce emission quotas. Test compilation preserves diagnostic file identity.
- Explicit budget APIs continue honoring selected limits without an additional
  hidden default check. Trusted raw IR lowering and imported package linking keep
  their existing contracts; no whole-package emission ceiling is claimed.
- Added exact 250,000-node admission and overflow regressions, explicit allowance
  override coverage, default/ordinary IR equality, and CLI overflow rejection for
  check (human/JSON), run, build and test before execution/emission.
- Validation: all 521 tests passed with none ignored (437 library, 69 CLI,
  two mutation, seven frontend-limit, five lowering-limit and one example).
  Cargo check/build, root/fuzz formatting, strict root/fuzz all-target Clippy
  and diff checks passed. No Task Manager/UI changes.
- Updated accepted design decision, specification, JSON/security references, fuzz guide and
  changelog. Limits remain component quotas rather than complete memory/CPU
  bounds. Next compiler work: cumulative package admission/linking accounting.

## 2026-11-10: Add opt-in AST admission and retained IR quotas

- Implemented borrowed AST node counting before semantic cloning and checked
  lowering APIs with caller-selected instruction/string budgets. Exhaustion
  reports E3020/E3021/E3022 without returning partial typed/IR success.
- Sealed instruction storage behind a charging emitter; jump patching can only
  change numeric targets. Exhaustive accounting includes owned instruction text,
  function names and parameters. Original stage APIs/default acceptance remain.
- Added exact/overflow/zero/UTF-8/metadata/wide-input coverage and tested every
  instruction cutoff in a branching, looping and short-circuit fixture. Successful
  bounded lowering matches ordinary IR and executes with the expected output.
- Validation: all 519 tests passed, none ignored; focused quota tests passed again
  after final accounting cleanup. Root check/build, formatting and strict Clippy
  passed. Source fuzzing exercised bounded admission/lowering for 51,143 runs in
  16 seconds without a reported failure; log and binary hash are retained in
  target/fuzz-evidence/admission-ir-source.*.
- G12 implementation contract proposes per-source-unit defaults of 250,000 AST nodes, 1,000,000 IR
  instructions and 64 MiB retained IR string bytes. Default adoption awaits the
  compatibility decision required by AGENTS.md. Package cumulative/linker quotas,
  parser allocation, temporary/helper storage and repeated semantic work remain
  separate limits to address; these mechanisms are not process memory/CPU bounds.
- Compiler/security/specification references and fuzz documentation updated.
  Task Manager/UI unchanged. Next: review the proposed defaults, then wire the
  approved source-unit policy before extending accounting to package linking.

## 2026-11-10: Bound retained diagnostic messages and release oversized buffers

- Reproduced failing regressions for oversized semantic/Unicode manifest messages
  and a short message retaining a 1 MiB backing allocation. Added a guarded 4 KiB
  message-storage ceiling with UTF-8-safe prefix clipping and a visible
  [message truncated] suffix. Allocate a bounded replacement instead of merely
  truncating String length; short messages with excessive capacity are recopied.
- Capped-error production now uses bounded storage. Common lexer/parser,
  project/package and test-discovery/configuration emitters use the same guarded
  path; source-check IO diagnostics are bounded before human/JSON rendering.
  Severity, error codes, full ranges and source-file identity are unchanged.
  The public raw Diagnostic/Diagnostics APIs and caller-owned records remain
  unchanged and are not automatically capped at rendering time.
- Added exact 4,096-byte/overflow, UTF-8, backing-capacity release, idempotence,
  raw-API compatibility, source/manifest range and CLI human/JSON regressions.
  A valid 10,000-character identifier still checks/runs, printing 42; invalid long
  identifiers retain full token spans despite clipped display text. Mutations and
  source fuzzing now assert retained message length and capacity as well as counts.
- Validation on Linux/Rust 1.99.1: all 515 tests pass (437 library, 68 CLI,
  two mutation, seven frontend-limit and one example tests), none ignored.
  Cargo check/build, root/fuzz formatting, strict root/fuzz all-target Clippy and
  diff checks pass. An AddressSanitizer source campaign with seed 5, a reviewed
  long-name seed and 16 KiB maximum input completed 89,420 runs in 16 seconds
  without a reported failure. Log and binary SHA-256 are retained in
  target/fuzz-evidence/bounded-message-source.*.
- Updated specification, JSON/security references, design decision notes, fuzz guide and
  changelog. This hardens presentation/storage for invalid-input diagnostics,
  not valid-source acceptance. It excludes transient format allocations, owning
  file strings, JSON escaping, runtime output and unrelated raw emitters; it is
  not a total process memory limit or security certification.
- Next: measured valid-input semantic/IR expansion budgets and transient
  formatting limits. No application/UI/release work was performed; changes remain local.

## 2026-11-10: Bound manifest and executable semantic error reports at production

- Reproduced three failing regressions before fixes: malformed manifests and
  semantic body/type/declaration floods exceeded a 256-entry report budget.
  Added a scoped capped-error emitter without changing the public raw Diagnostics
  struct/push API. Compiler-owned failing stages retain the first 255 errors and
  a final stopping notice at the incoming error's original location.
- Manifest syntax errors use E4018 and stop further line inspection; malformed
  initial project classification now returns attached diagnostics immediately
  instead of classifying a partial manifest or reparsing it through another path.
  Executable semantic errors use E3019 across normal analysis/type qualification.
  Exhausted body/expression/type validation skips later work where safe and
  always returns failure, never a successful partially checked program or IR.
- This changes reports for already-invalid inputs, not valid-source acceptance,
  type rules or runtime behavior. It does not introduce a new valid-input size
  ceiling requiring another compatibility decision. Raw caller-mutated diagnostic
  collections and unrelated application-checker helpers are not globally capped.
- Tests cover 255/256/1,000-error boundaries, body/declaration/module-type floods,
  source ranges, package dependency file identity, source/package test reports,
  malformed classification, and no execution or native publication on failure.
  Deterministic mutations now assert report counts as well as ranges; the source
  fuzz target includes the same invariant and a reviewed semantic-flood seed.
- Validation on Linux/Rust 1.99.1: all 510 tests pass (433 library, 67 CLI,
  two mutation, seven frontend-limit and one example tests), none ignored.
  The strengthened mutation checks pass separately. Cargo check/build, formatting,
  strict all-target/all-feature Clippy and diff checks pass. AddressSanitizer
  source fuzzing with seed 4 completed 119,703 runs in 16 seconds without a
  reported failure; log and binary SHA-256 are retained under target/fuzz-evidence/.
- Updated specification, JSON/security guidance, design decision status notes and changelog.
  Message bytes, valid-input semantic/IR expansion and complete CPU/memory quotas
  remain open; this is not an execution sandbox or security certification.
- Next: bound retained diagnostic message bytes, then design measured semantic/IR
  work budgets. No application/UI/release work was performed; changes remain local.

## 2026-11-10: Enable approved manifest and dependency-edge defaults

- User explicitly approved G12 implementation contract defaults: 1 MiB per manifest, 8 MiB total
  canonical manifest bytes and 8,192 dependency alias edges. Added public
  PackageGraphLimits::DEFAULT and applied it through normal resolve/compile
  paths, including source-limit compilation and package language tests.
- Initial dependency classification and ordinary scanner-only project checks
  now share a bounded 1 MiB manifest reader. This prevents a full unbounded root
  read before graph quotas apply. IO errors retain E4000; exhaustion is E4112
  with the owning manifest. Canonical graph accounting and explicit Rust graph
  limits remain available; existing source/frontend ceilings are unchanged.
- Added command tests at actual default boundaries: 1 MiB manifests, exactly
  8 MiB total across unique packages with an alias, and 8,192 distinct aliases
  targeting one dependency. One-byte/one-edge overflow rejects through package
  check/run/build/test paths. The excess edge names a missing target and still
  reports the quota before target resolution. Native output is never published.
- Direct ordinary project-check rejection is also covered, along with initial
  classification of oversized manifests without dependencies. Existing source
  boundary, graph accounting, UTF-8, cycle and containment regressions remain green.
- Validation on Linux/Rust 1.99.1: all 506 tests pass (430 library, 66 CLI,
  two mutation, seven frontend-limit and one example tests), none ignored.
  Cargo check/build, formatting, strict all-target/all-feature Clippy and diff
  whitespace checks pass. Other-host/MSRV and broad performance qualification
  were not performed in this slice.
- Updated design decisions 0035/0036, spec, JSON/security references, package course and
  changelog. These newly enforced compatibility ceilings are approved and
  implemented; no further gate applies to their scope. Graph totals count
  canonical input bytes, not every repeated OS read across a CLI invocation.
- Next: bound manifest diagnostic accumulation and semantic/IR expansion work.
  Current input limits are not a complete CPU/memory quota or execution sandbox.
  No application/UI/release work was performed; changes remain local.

## 2026-11-10: Add caller-selected manifest and dependency-edge budgets

- Added public PackageGraphLimits with per-manifest bytes, total manifest bytes
  and dependency alias-edge allowances, plus resolve_with_limits and
  compile_with_graph_limits. Existing approved entry-source/frontend defaults
  remain intact; default manifest/edge acceptance awaits its separate decision.
- Reused the metadata-independent bounded UTF-8 reader with the smaller remaining
  manifest allowance plus one detection byte. Actual bytes count once per unique
  canonical package, including the root. Aliases/diamonds do not reload or charge
  the same manifest twice. Each alias declaration consumes an edge separately.
- Edge exhaustion is checked before resolving the next target or scheduling its
  traversal. E4112 identifies the owning manifest/header; manifest byte overflow
  identifies the file. Existing IO E4000, cycle E4111 and containment behavior
  remain. Exhaustion returns no partial graph/IR and executes no package code.
- Added exact/overflow, UTF-8, zero allowance, shared-manifest/alias accounting,
  missing excess-target and cycle-preservation tests. Non-limiting graph budgets
  produce the same resolved graph and linked IR as ordinary compilation.
- Validation on Linux/Rust 1.99.1: all 503 tests pass (430 library, 63 CLI,
  two mutation, seven frontend-limit and one example tests), none ignored.
  Formatting, cargo check, strict all-target/all-feature Clippy and diff checks
  pass. The existing actual 64 MiB package command regression remains green.
- G12 implementation contract proposes 1 MiB per manifest, 8 MiB aggregate canonical manifest bytes
  and 8,192 alias edges. Default adoption must include the initial classifier's
  root read; its per-file cap would also cover scanner-only project manifests.
  Advisory example measurement found 121/69-byte manifests, 190 total, one edge;
  this is not representative production memory/CPU evidence.
- Updated spec/security guidance and changelog. Approval of the new default
  ceilings is pending under AGENTS.md's compatibility-decision requirement.
  Existing CLI graph acceptance remains unchanged; this is not a complete
  manifest-diagnostic, semantic/IR or process-resource quota.
- Next after approval: wire the policy into normal graph/compiler paths and
  initial manifest classification, then add command-level boundary/overflow
  coverage before semantic/IR budgeting. No application/UI/release work was done.

## 2026-11-10: Enable approved 64 MiB aggregate package-source default

- User explicitly approved the proposed aggregate entry-source ceiling. Added
  DEFAULT_PACKAGE_SOURCE_BYTES (64 MiB) and applied it through the shared package
  compiler entry used by check/run/build and package language tests. Explicit
  compile_with_source_limit remains available to trusted Rust hosts; the 16 MiB
  per-file ceiling and existing canonical-package deduplication remain intact.
- Added a real command-level boundary fixture: four 16 MiB entry sources, an
  alias to an existing package and an empty fifth dependency. Exact 64 MiB
  check succeeds. One additional whitespace byte in the final dependency produces
  E1003 with the aggregate ceiling and source identity through check, run, IR/JS/
  native build and package tests. No native executable is published, no runtime
  output executes, and the excess source is unchanged.
- Validation on Linux/Rust 1.99.1: all 500 tests pass (427 library, 63 CLI,
  two mutation, seven frontend-limit and one example tests), none ignored.
  Formatting, cargo build, strict all-target/all-feature Clippy and diff checks
  pass. The aggregate command fixture completes in about 30 seconds in this debug
  environment; it is boundary evidence, not a general performance guarantee.
- Updated G07 implementation contract, language specification, JSON/security references, package
  course and changelog. Both per-file and aggregate policy decisions are now
  approved and implemented; no further gate applies to those scopes.
- Remaining resource work: bound manifests/graph edges and semantic/IR expansion,
  then qualify CPU/memory behavior and supported hosts. The aggregate source-byte
  limit is not an execution sandbox or total compilation resource quota. No
  application/UI/release work was performed; changes remain local.

## 2026-11-10: Add caller-selected aggregate package entry-source budgets

- Added public packages::compile_with_source_limit(root, max_source_bytes),
  preserving default command acceptance while the 64 MiB aggregate policy is
  reviewed separately from the already approved per-file ceilings.
- Count the root and each canonical dependency package once in existing
  deterministic traversal order. Shared dependencies and aliases do not double
  count. Each read uses the smaller of remaining aggregate bytes and the 16 MiB
  per-file ceiling, plus one detection byte; returned UTF-8 byte length consumes
  the allowance. This avoids relying on file metadata or reading a whole excess
  entry. Aggregate overflow retains E1003 and the offending source file.
- All source loading/parsing finishes before body checking and linking. Exhaustion
  returns no IR and never executes package code. Empty files consume no bytes;
  UTF-8 comments/whitespace do consume their actual encoded bytes. Graph loading,
  manifest/edge work and semantic/IR expansion remain outside this byte budget.
- Added exact/overflow, diamond/alias deduplication, UTF-8, malformed excess-source,
  zero/empty-file and per-file-ceiling regressions. Advisory metadata measurement
  found examples/local-packages/app uses two packages, one edge and 765 source
  bytes; this sample is not representative large-program or CPU/memory evidence.
- Validation on Linux/Rust 1.99.1: all 499 tests pass (427 library, 62 CLI,
  two mutation, seven frontend-limit and one example tests), none ignored.
  Formatting, cargo check, strict all-target/all-feature Clippy and diff checks
  pass. Updated spec/security guidance, G07 implementation contract and changelog. No application,
  UI, native runtime behavior or deployment changed.
- Default-policy approval for the proposed 64 MiB aggregate ceiling is pending,
  as required by the repository's compatibility-decision rule. The opt-in
  implementation is concrete and reviewable; no default aggregate guard is claimed.
- Next after approval: apply that aggregate policy to package CLI/language-test
  compilation and add command-level boundary/rejection coverage; then address
  manifest/edge and semantic/IR work budgets. All changes remain local.

## 2026-11-10: Enable approved frontend defaults and bounded executable-source reads

- User explicitly approved the proposed 16 MiB/source, 1,000,000 non-EOF token
  and 256 lexer/parser diagnostic ceilings. Marked G07 implementation contract accepted for that
  per-file scope; the separate 64 MiB aggregate proposal remains unimplemented.
- Normal lexer/parser APIs now use FrontendLimits::DEFAULT. Caller-selected APIs
  remain available for trusted Rust consumers. Public token parsing enforces
  the default token cap as well as its diagnostic cap; package preprocessing
  consumes the original token budget before stripping imports.
- Added shared bounded source reads for CLI check/run/build, source language
  tests and every executable package entry. At most the source-byte ceiling plus
  one detection byte is read; no file-size metadata is trusted for that bound.
  Existing I/O error codes are preserved, size overflow reports E1003, and
  package errors retain their owning source identity. Formatter's existing
  bounded 1 MiB guard remains stricter and its parser gains the default caps.
- Added metadata-free infinite-reader and UTF-8/boundary tests, exact million-token
  boundary and overflow, default diagnostic floods, exact 16 MiB source check/run,
  command-level source overflow, no native output on rejection, package dependency
  byte limits and import-stripping token-bypass rejection. Oversized source is
  rejected before any checked program can execute or native linking can publish.
- Validation on Linux/Rust 1.99.1: all 496 tests pass (424 library, 62 CLI,
  two mutation, seven frontend-limit and one example tests), none ignored.
  Formatting, cargo check/build, strict all-target/all-feature Clippy and diff
  checks pass; all 185 depth probes and 24 isolated security checks pass.
  A seed-3 AddressSanitizer source campaign completed 124,440 runs in 16 seconds
  without a reported failure; log retained under target/fuzz-evidence/.
- Updated specification, JSON/security guidance, design decision, fuzz guide and changelog.
  This changes acceptance for oversized inputs, as approved. Aggregate package
  sources, manifest/edge counts, semantic/IR quotas, scanner-only project reads
  and full CPU/memory isolation remain outside this slice. No other-host/MSRV
  qualification or complete compilation resource guarantee is claimed.
- Next: measure aggregate package work and design its bounded loading/semantic
  quotas. All changes remain local; no application/UI/release work was performed.

## 2026-11-10: Add opt-in frontend budgets and prepare default-policy review

- Traced frontend allocations, diagnostic accumulation, CLI/package source reads
  and graph loading. Package resolution already limits canonical packages to
  1,024; source/token/diagnostic and aggregate-source budgets were absent.
- Implemented public FrontendLimits and Lexer::tokenize_with_limits /
  Parser::parse_source_with_limits. Source bytes are checked before token
  allocation, non-EOF tokens are bounded before scanning the next token, and
  lexical/parser error floods stop with bounded diagnostics. E1003/E2008 retain
  error status; capacity zero normalizes to one and exhaustion never returns a
  partially successful program. Existing APIs/CLI defaults remain unchanged.
- Added five boundary/overflow/zero-budget tests, including UTF-8 byte counting,
  EOF/comment accounting and parser recovery. Existing 4,096-source mutation
  tests now compare generous-budget parsing against default parsing and exercise
  strict budgets. Source fuzzing also checks bounded diagnostics and ranges.
- Validation on Linux/Rust 1.99.1: all 488 tests pass (422 library, 58 CLI,
  two mutation, five frontend-budget and one example tests), none ignored.
  Formatting, cargo check, root/fuzz strict all-target Clippy and diff checks
  pass. All 185 depth probes and 24 isolated security checks pass. A seed-2
  AddressSanitizer campaign completed 138,884 source runs in 16 seconds without
  a reported failure; log retained at target/fuzz-evidence/frontend-limits-source.log.
- G07 implementation contract documents the implemented opt-in mechanism and a concrete proposed
  default policy: 16 MiB/source, 1,000,000 non-EOF tokens and 256 frontend
  diagnostics, followed by bounded reads and 64 MiB aggregate package source.
  These are proposed ceilings, not a complete process-memory/CPU guarantee.
- Default adoption is pending the compatibility decision required by AGENTS.md:
  "Document and pause before fundamental syntax, memory-model, type-semantics or
  compatibility decisions." Defaults would reject previously accepted large
  files. No default acceptance change or bounded source-file reader is claimed.
- Next after approval: wire the selected policy through executable source CLI
  and package paths using bounded reads, then enforce package aggregates and
  design semantic/IR work quotas. No application/UI/release work was performed.

## 2026-11-10: Run coverage-guided source and native-image fuzzing

- Added isolated cargo-fuzz source and native_ir targets, reviewed source seeds,
  a keyword dictionary and a generator that seeds both working corpora from the
  current checked compiler. Fuzz dependencies and their lockfile live separately
  under fuzz/; normal compiler Cargo.toml/Cargo.lock are unchanged.
- Source fuzzing checks parser/semantic errors and UTF-8 byte ranges, then lowers
  accepted programs, round-trips their images and renders JS. Native-image fuzzing
  decodes arbitrary bytes and round-trips accepted programs. Neither target
  executes generated programs or invokes native linking. Harness input ceilings
  and process budgets do not change the language's accepted-input contracts.
- Built with cargo-fuzz 0.13.2, libfuzzer-sys 0.4.13, nightly rustc
  1.102.0 (ac8310ba6, 2026-11-09) and AddressSanitizer on Linux x86_64.
  Two seed-1, 30-second campaigns completed normally (31 seconds reported each):
  270,659 source runs and 1,683,584 native IR runs. No crash, sanitizer finding
  or per-input timeout was reported. The campaign maximum was 4,096 input bytes,
  five seconds per input and 1,024 MiB RSS; larger workloads remain unqualified.
- Retained logs and exact instrumented-binary SHA-256 identities under ignored
  target/fuzz-evidence/, with report.json recording the dirty working-tree build.
  Working corpora remain ignored for continued campaigns. No minimized crash
  regression was needed because these runs found no failure.
- All 483 ordinary tests pass; root/fuzz formatting and strict fuzz-target
  all-target Clippy pass. Documented setup, replay/minimization and private
  triage. Short successful fuzz campaigns are not an exhaustive audit, security
  certification or evidence of sustained long-term fuzzing.
- Next: longer diverse-seed campaigns, package-linker fuzz coverage and explicit
  compilation work-budget design. No application, UI, release or deployment
  work was performed; all changes remain local.

## 2026-11-10: Reject malformed native numerics and exercise mutated compiler inputs

- Continued compiler-only security work, preserving preceding local changes.
  A failing regression confirmed native image decoding accepted invalid integer
  and Float strings, including out-of-range integers in unreachable instructions.
  This was a validation gap; no code-injection exploit was demonstrated, and the
  existing JavaScript emitter already parses/escapes numeric payloads safely.
- Decoder preflight now validates numeric payloads with the same i64/f64 parsing
  used by execution before returning any program. Invalid images fail closed
  even when an invalid instruction is unreachable. Signed integer boundaries,
  negative zero, exponent overflow, NaN and infinities retain supported runtime
  behavior; no source grammar or native format version changed.
- Added dependency-free fixed-seed integration checks: 4,096 source mutations
  across eight seeds and 4,096 native-image mutations, plus every truncation of
  a valid image and trailing-byte rejection. Accepted source passes semantic
  analysis, lowering, image round-tripping and JS rendering without execution;
  rejected source has nonempty diagnostics with valid UTF-8 byte ranges. Accepted
  mutated images must round-trip. No mutated program executes host effects.
- Added a two-minute CI step for these tests and updated compiler security
  guidance/changelog. These are deterministic regression cases, not sustained
  coverage-guided fuzzing or a security certification.
- Validation on Linux/Rust 1.99.1: all 483 tests pass (422 library, 58 CLI,
  two mutation tests, one example), none ignored; formatting, cargo check,
  strict all-target/all-feature Clippy and diff whitespace checks pass. No
  application, UI, packaging or deployment changes were made.
- Next: add coverage-guided source/native-image fuzz targets and retain minimized
  counterexamples, then address total compilation-work budgets and native build
  configuration trust as documented in COMPILER_SECURITY.md.

## 2026-11-10: Establish compiler security boundaries and close else-chain depth bypass

- User prioritizes security while retaining compiler-only scope. Reviewed source
  parsing, public AST/IR boundaries, JavaScript name/literal rendering, native IR
  decoding and native linking/payload handling. This was a focused source review,
  not exhaustive audit or comparative security certification.
- Reproduced a structural-limit bypass with a failing bounded regression:
  unbraced else chains exceeded the existing AST statement-depth limit because
  token preflight counted open braces but parsing recursed before AST validation.
  Long chains could therefore exhaust the parser's stack before diagnostics.
- Parser entry to each statement now checks active statement depth before
  recursion and unwinds the counter after success or failure. If/while nodes
  retain the existing block-depth contract. Boundary 127 chains pass; level 128
  and mixed block/else nesting reject with one E2007. No new syntax, resource
  ceiling or execution permission model was introduced.
- Added two parser regressions, expanded isolated depth probes to else chains,
  and added a CI security regression runner with timeouts. Its 24 checks cover
  check/JSON, run, IR and JS builds against a 20,000-branch chain, mixed nesting,
  deep arrays/grouping, an invalid integer and malformed declarations. All reject
  normally without executing source, emitting code, mutating input or timing out.
- Validation on Linux/Rust 1.99.1: all 479 Rust tests pass (420 library, 58 CLI,
  one example), none ignored; formatting, cargo check/build, strict all-target
  all-feature Clippy and diff checks pass. All 185 depth/fixed-point probes pass.
  Node subprocess probes initially hit sandbox EPERM; the same probes passed
  through approved execution outside the sandbox. No Windows/MSRV result claimed.
- Added compiler security threat model and review requirements, linked from the
  existing security policy, and synchronized specification/course/design decision/changelog.
  Recorded open total-work budgets, sustained fuzzing, native-build trust and
  runtime isolation work. Current run/test are not sandboxes, payload hashes are
  not signatures, and this fix does not establish "most secure" status.
- Next security work: build a minimized malformed-input corpus and sustained
  lexer/parser/IR fuzzing; define compatible source/token/diagnostic work budgets
  and audit native build environment inheritance before stronger assurances.
  No application, UI, packaging or deployment work was performed.

## 2026-11-09: Complete record-literal error inspection and stabilize output

- Continued compiler-only validation work, preserving earlier local fixes.
  A failing regression reproduced field-value diagnostics being skipped when
  the record type was unknown or a field name was duplicated.
- Semantic inspection now checks every field value in these cases, retaining
  the original E3004/E3008 errors and reporting independent expression errors
  once at their original ranges. Accepted syntax, record identity and runtime
  behavior are unchanged; invalid literals remain compilation failures.
- Missing required fields now use alphabetical name order rather than hash-map
  iteration order. Presence checks reuse the existing field-name set instead
  of rescanning every supplied field for each required field.
- Added unknown-record, primitive-alias constructor, duplicate/extra-field,
  later-statement and repeated-order regressions, plus CLI JSON range/order
  checks. Updated the spec, JSON reference and changelog.
- Validation on Linux/Rust 1.99.1: all 477 tests pass (418 library, 58 CLI,
  one example), none ignored. Formatting, cargo check, strict all-target and
  all-feature Clippy, and diff whitespace checks pass. No application, UI,
  packaging or deployment changes were made; no other-host qualification claimed.
- Next compiler task: inspect declaration-level recovery and diagnostic ordering
  for similar skipped validation or nondeterministic output, with reproductions
  before fixes and no syntax expansion.

## 2026-11-09: Retain independent semantic errors after invalid targets

- Continued compiler-only hardening while preserving the preceding entry-return
  fix. Reproduced hidden diagnostics with a failing regression:
  `missing_target = missing_value` diagnosed only the target and skipped the
  value. Non-array indexed assignments and computed calls had similar exits.
- Semantic analysis now checks assignment values even when their target is
  undefined, non-array or unsupported. Computed calls still report E3003 and
  also inspect their callee expression and every argument. Validation remains
  static: no expression executes, and invalid programs cannot reach lowering.
- Regression coverage checks each independent undefined-name occurrence exactly
  once at its original byte range, including computed callees/indexes, multiple
  arguments and later statements. CLI coverage verifies JSON locations and
  rejection without stdout code/output from run, IR build and JavaScript build.
  Diagnostic codes, schema and accepted syntax remain unchanged.
- Validation on Linux/Rust 1.99.1: all 474 tests pass (416 library, 57 CLI,
  one example), none ignored; formatting, cargo check, strict all-target and
  all-feature Clippy, and diff whitespace checks pass. Updated compiler spec,
  JSON reference and changelog; no application/UI/release files changed.
- Next compiler task: continue auditing early semantic exits for independent
  expression coverage, with focused reproductions before implementation.

## 2026-11-09: Resolve entry return types before enforcing the Unit contract

- Compiler-only work: reproduced a semantic validation bypass with a failing
  regression. `type Result = Int; fn main() -> Result { return 1; }` passed
  analysis because entry validation classified the spelling without consulting
  the resolved type registry. Record names bypassed the same rule.
- Entry validation now uses the existing named-type resolver and canonical type.
  Unit aliases remain valid; other primitive aliases, alias chains, qualified
  module types and record results obey the existing E3010 restriction. Unknown
  annotations retain the existing E3017 path. No syntax or runtime rule changed.
- Added semantic cases and subprocess coverage for human/JSON check, run, IR
  and JavaScript build. Invalid programs emit no executable output or code;
  valid chained Unit aliases still execute. Updated the spec, function lesson
  and changelog. No application, UI, packaging or deployment changes were made.
- Validation on Linux with Rust 1.99.1: all 472 tests pass (415 library, 56 CLI,
  one example), none ignored. Formatting, cargo check, strict all-target and
  all-feature Clippy, and diff whitespace checks pass. The regression was
  observed failing before the implementation change. Other-host and minimum
  Rust qualification were not performed in this slice.
- Next compiler task: audit other declaration-specific checks for raw annotation
  spelling where resolved type identity is required; reproduce defects before
  changing behavior.

## 2026-10-24: Qualify the optimized record-identity toolchain candidate

- Rebuilt the release compiler and matching runtime-source payload with the
  constructor alias fix. Extended the shipped installation self-test with actual
  record alias/array equality, nested empty-row Float widening and unchanged
  source Int-array checks. No command or runtime contract changed.
- Candidate: `target/toolchain/record-identity-release-v1.zip`, SHA-256
  `fce9ccf22eaa8f6a8d436a6feb125dd67297f3352fe97fd32e548e5a3e23ec8c`.
  Compiler SHA-256:
  `6aec861674edf2f2292fd78ecb66700441d756d69344aa09df35793b5bc31d87`.
  Retained local evidence: `target/toolchain/record-identity-release-v1.qualification.json`.
- The ZIP passes integrity, corruption/overwrite rejection, member preflight,
  installation and all bundled/independent tests under restricted PATH with
  Node/Cargo/Rust unavailable. ZIP guard regression runner passes all 30 checks.
  The exact staged compiler passes interpreter/JavaScript alias equality and all
  162 depth/fixed-point checks. A manual JavaScript probe initially used Windows
  PowerShell's UTF-16 redirection; rerunning with explicit UTF-8 passes.
- Installed optimized native-build acceptance passes template, Task Manager and
  package-consumer compilation outside the checkout, then removes compiler,
  runtime payload and app sources before executing standalone programs. Task
  Manager passes 23 state-byte/exit-status parity cases. Installed conditional
  text tests pass both engines and all eight same/mixed-engine stale snapshots.
- Updated installation guidance and candidate handoff. Existing 469-test source
  baseline is unchanged; no compiler implementation changed in this slice.
  Desktop v11 is unchanged. Next gates: exact-commit hosted CI, MSVC execution
  and a clean compatible Windows VM. This is local GNU qualification, not a
  published release or evidence that a clean machine has been tested.

## 2026-10-24: Preserve declared record identity through constructor aliases

- Reproduced a valid-source miscompile before the fix: constructing the same
  record through an alias made equality return false. The failing regression
  covered direct aliases, alias chains, module-local aliases and array equality;
  Float fields already widened correctly and that behavior is preserved.
- Lowering now resolves constructor aliases to the canonical declaration name
  before emitting MakeStruct. The existing IR and both runtimes are unchanged.
  This repairs the approved nominal identity contract rather than introducing
  structural equivalence or new syntax. Added both-engine package coverage for
  dependency-owned constructors and consumer alias chains; existing rejection
  tests for distinct package record identities remain in the full suite.
- Native runtime conformance now passes 31 cases/all 15 builtins, including
  constructor identity, nested equality and canonical record display with source
  removed and PATH restricted. All nine dogfood applications pass in both engines.
- Full validation: 469 Rust tests pass (413 library, 55 CLI, one example), none
  ignored, with required CLI execution. Rustfmt and strict all-target Clippy pass.
- Updated the specification, record course, changelog, full status and native
  conformance documentation. Earlier optimized toolchain ZIPs and desktop v11
  have not been rebuilt for this fix. Next: rebuild/qualify a release candidate,
  then exact-commit hosted/MSVC and clean-Windows VM acceptance; local GNU results
  do not close those qualification gates.

## 2026-10-24: Retain nested-array inference through leading empty rows

- Reproduced two executable-compiler defects before fixing them: `[[], [1],
  ["bad"]]` passed semantic checking because the first empty row kept an unknown
  element slot forever; accepted Float-row programs lost widening during indexed
  row replacement. An exact precision regression printed Int 9007199254740993
  where the inferred Float value must round to 9007199254740992. Initially,
  arithmetic through the unresolved slot could also reject otherwise valid code.
- Semantic analysis now refines unknown nested-array slots only after existing
  compatibility checks succeed. It does not select a new numeric common-type
  policy or broaden nominal identity. Later incompatible rows and assignments
  report existing E3007. All-empty arrays remain valid; independently using an
  empty binding does not couple the inferred element types of other literals.
- Lowering now merges widening facts through compatible nested arrays instead
  of treating the first row as definitive. Existing Float-array widening IR is
  reused; no runtime instruction, source syntax, memory rule or stage API changed.
  Tests cover deeper rows, known incompatible and nominal records, inferred
  bindings, numeric operations and unchanged original Int-array values.
- Validation: 467 Rust tests pass (411 library, 55 CLI, one example), no ignored
  tests, with required CLI execution. Formatting and strict Clippy pass. All nine
  dogfood applications pass in both engines. Native runtime conformance passes
  30 cases/all 15 builtins, including nested-empty-row widening and copy isolation.
  Expanded the existing depth probe with compatible empty/Float row inference:
  all 162 supported/rejected check/build/fmt/fixed-point cases pass locally with
  compiler-bound evidence at `target/depth-probe/results-debug.json`.
- Rebuilt the optimized toolchain. Its exact staged compiler rejects the invalid
  mixed-row repro with JSON E3007 and passes interpreter/JS precision/value-copy
  execution. Repro files and diagnostic report are retained under
  `target/array-inference-proof`. The ZIP passes shared member preflight and full
  restricted-PATH installation, self-test, conditional-I/O and Task Manager checks.
- Candidate: `target/toolchain/array-inference-release-v1.zip`, SHA-256
  `ca56d356739f5d2ff888f83bea2af476f1f8228b5392e6ce1c1ab176450c5a09`.
  Compiler SHA-256:
  `78fc3cbd5a6fa9fba5da650f5c4f60e831187d034f8dadac26e59c676e1ba002`.
  Local evidence: `target/toolchain/array-inference-release-v1.qualification.json`.
- Updated specification, array course, full status, native case documentation,
  handoff, toolchain checkpoint, gates and changelog. Existing CI already runs the
  new Rust regressions, expanded depth probe and native fixture. Desktop v11 is
  unchanged and no new GUI run is claimed. Earlier toolchain archives remain
  historical; exact-commit hosted/MSVC and clean-VM qualification remain pending.

## 2026-10-24: Preserve UTF-8 BOM characters in JavaScript standard input

- Reproduced a backend mismatch before the fix: Rust retained leading U+FEFF
  characters on input lines, while generated JavaScript silently removed them
  from each separately decoded line. A two-line differential regression passed
  the interpreter and failed JavaScript with the missing characters visible.
- Configured the JS stdin TextDecoder to preserve BOM characters, matching Rust
  and the existing strict UTF-8 contract. Only the documented LF/CR terminator
  handling removes input characters. No syntax, API, result record or resource
  limit changed. File reads already had this byte-preservation fix.
- Expanded real-process input coverage for repeated BOM-prefixed lines, BOM-only
  terminated/EOF input, a multibyte character across a read-buffer boundary and
  exact/overflow 1 MiB byte limits. Added explicit compiler selection and owned
  temp-directory cleanup to the input runner. Existing empty/CRLF/invalid-UTF-8,
  retained-output, EOF and prompt-before-input regressions remain.
- Added Task Manager regression transcripts that persist a BOM-prefixed Unicode
  title and complete it through exact argument lookup in both engines. Native
  parity additionally compares stored bytes for the same workflow. Extended
  general native runtime stdin tests to verify byte counts for BOM-prefixed,
  BOM-only and repeated-line input.
- Validation: all 465 Rust tests pass (409 library, 55 CLI, one example), with
  required CLI execution; strict Clippy and formatting pass. Both-engine input
  tests, prompt flushing and full Task Manager persistence suites pass. Native
  runtime passes 29 cases/all 15 builtins; the retained native Task Manager
  proof passes 23 parity cases. Node syntax/diff checks pass. Existing CI already
  runs the expanded input, persistence and native suites.
- Rebuilt the optimized compiler and matching toolchain ZIP. The exact staged
  compiler passes the expanded interpreter/JS input suite via `--compiler PATH`;
  its ZIP passes shared member preflight, installation/integrity, conditional
  I/O and Task Manager self-tests with developer tools removed from PATH.
  Candidate: `target/toolchain/stdin-unicode-release-v1.zip`, SHA-256
  `9179b228a135886e9be9cf138a847757cbc7e33f20866fe5b7479dbe7916cf46`.
  Compiler SHA-256:
  `d1fed32f067c317958065f4fb41da3eed28ac005a49486fb3c99d47513581b6d`.
  Local evidence: `target/toolchain/stdin-unicode-release-v1.qualification.json`.
- Updated spec, G13 implementation contract clarification, course/status/handoff and changelog.
  The prior conditional-write archive is historical and lacks this JS fix.
  Desktop v11 is unchanged: its native Rust stdin decoder was already correct;
  no new GUI interaction run is claimed. Exact-commit hosted/MSVC and clean-VM
  qualification remain pending, and publication remains unapproved.

## 2026-10-24: Reject unsafe Windows ZIP members before artifact extraction

- Found that toolchain and native-app artifact verifiers checked checksums but
  extracted before validating member paths. A correctly checksummed controlled
  traversal fixture reached extraction in the toolchain verifier and failed only
  later on root layout. The regression required preflight rejection instead.
  Fixtures contain no executable payloads; integration traversal stays inside
  the verifiers' owned temporary extraction areas even before the fix.
- Added private `scripts/assert-windows-zip.ps1`, validating every member before
  extraction: canonical separator form, relative components, reserved/ambiguous
  Windows names, one root, case-insensitive duplicates, file/directory prefix
  conflicts and link/reparse/special-type metadata. Entry type/path conflicts
  are rejected; ordinary Windows Compress-Archive backslashes remain supported.
- Integrated the shared policy into toolchain/native/desktop ZIP verification.
  Replaced desktop's duplicate member loop while retaining its manifest-path,
  extracted-reparse, required-file and complete-integrity checks. No compiler,
  language, installer or application behavior changed and no archive was rebuilt.
- Validation: all 30 fixture checks pass, covering preflight rejection through
  all three verifier entry points plus invalid/valid helper cases. An attempted
  control-character fixture was rejected by .NET's ZIP creation API itself; it
  is not counted as an executed archive-reader test. The helper still rejects
  control characters in its path policy.
- The existing optimized conditional-write toolchain ZIP passes full installation
  and restricted-PATH self-tests under the new preflight. Desktop v11 passes
  checksum/member/integrity verification. The older retained native launch-ready
  archive passes its own verifier; this is backward-compatibility evidence, not
  current Task Manager runtime qualification. Corrupted native download rejection
  still retains accurate failure evidence. PowerShell syntax and diff checks pass.
- Added the 30-check fixture runner to Windows CI and updated release/handoff/VM
  documentation. No new Rust suite, GUI interaction, hosted run or clean-VM test
  is claimed. Existing optimized-toolchain and desktop artifact hashes remain.
- Remaining: exact-commit hosted qualification and the user's clean Windows VM
  run. Preflight/checksums do not authenticate a publisher or make an attacker-
  mutable artifact directory a security boundary. Publication remains unapproved.

## 2026-10-23: Qualify the current optimized installed toolchain locally

- Built the current release-profile `svr.exe` and packaged a matching runtime
  source snapshot. The prior conditional-write package used a debug compiler;
  it remains historical evidence, not the current optimized candidate.
- Extended the shipped `toolchain/verify-install.ps1` self-test to exercise an
  owned busy marker, nonzero Task Manager save rejection, byte-for-byte state
  and marker preservation, and continued task operations after removal of only
  that test's marker. No user profile or user lock recovery is performed.
- Strengthened the external restricted-PATH installed test with conditional
  create/commit/conflict/invalid-snapshot cases, busy rejection and explicit
  recovery. Added `--compiler PATH` selection to conditional engine tests and
  forwarded that compiler to mixed-engine subprocesses. Installed native CLI
  acceptance now runs the complete conditional suite through the installed
  executable, avoiding accidental fallback to the checkout's debug compiler.
- Validation: optimized ZIP installation, integrity, reinstall refusal, shipped
  self-test and independent Task Manager/API checks pass with developer tools
  removed from PATH. The separately installed release compiler passes both-engine
  conditional behavior and all eight existing/absent same/mixed snapshot schedules.
  Public native builds outside the checkout pass for the console template,
  Task Manager and package consumer, including missing/corrupt payload and output
  failure isolation. After installer/compiler/runtime/source removal from that
  test area, resulting executables still run; native Task Manager passes all
  21 interpreter parity cases. Node/PowerShell syntax and diff checks pass.
- No language/runtime implementation changed this turn. No additional full Rust
  suite or desktop GUI rerun is claimed; their previously recorded checks remain.
  Existing CI invokes these strengthened installation/native tests automatically.
- Candidate: `target/toolchain/conditional-write-release-v1.zip`, SHA-256
  `7f573001029851c5d3e2d5056efe17b1028ccf0dbd3d82e7caf3b2e39a1ef388`.
  Release compiler SHA-256:
  `721d668709841c5c9bc71d735944b2291b505ae73211a1816e1163101dddc37d`.
  Local evidence: `target/toolchain/conditional-write-release-v1.qualification.json`.
  The separately tested desktop v11 archive is unchanged.
- Remaining: exact-commit hosted/Windows MSVC and clean-compatible-Windows VM
  qualification, supported-host policy and publication approval. Local restricted
  PATH is not a clean machine, and removing a temporary installation does not
  prove that development tools are absent from this host. Retained conditional
  crash markers still require the approved deliberate recovery procedure.

## 2026-10-23: Implement approved cooperative conditional text replacement

- The user approved G13 implementation contract's additive API and fail-closed recovery policy.
  Added `std::write_text_if(path, expected_exists, expected_text, replacement)`
  returning the existing nominal `std::TextWrite`. Registry, semantic checks,
  IR call handling, process/test hosts and generated JavaScript agree. Existing
  unconditional `std::write_text` remains available and noncooperating.
- Both hosts exclusively create the same sibling `.svr-write-lock` marker,
  compare original existence/UTF-8 bytes under ownership and reuse existing
  bounded private-file atomic replacement. Parent canonicalization coordinates
  ordinary aliases; symlink/non-regular destinations are rejected. Explicit
  conflict/busy/invalid-snapshot results do not replay mutations. Handled failure
  releases only an owned marker; crashes or cleanup failures can retain it.
  Operator recovery requires stopping all writers and inspecting the state.
  No stale-marker expiry, PID inference, dependency or unsafe code was added.
- Migrated every Task Manager save, including interactive/direct/UI task state,
  page movement, view preferences and page reset, using the actual read snapshot.
  Existing task/view/page formats remain. Preference updates are still separate
  writes; a later failure does not roll back an earlier preference commit.
- Found that JavaScript's TextDecoder removed a UTF-8 BOM from file reads while
  Rust retained it. Added a byte-preservation regression and configured the JS
  file decoder to preserve that character, matching strict file/snapshot semantics.
- Validation: 465 Rust tests passed (409 library, 55 CLI, one example), no ignored
  tests; strict Clippy, formatting and focused language-test-host follow-up pass.
  All 55 CLI tests also passed with `SOVRA_REQUIRE_CLI_EXECUTION=1`, preventing
  Application Control failures from being counted as skipped successful checks.
  Rust fault/competition tests cover guarded replacement and unchanged data.
  Both-engine conditional tests cover exact bounds, BOM/Unicode, missing/empty
  snapshots, live/orphan markers, parent aliases, invalid files and Task Manager
  busy rejection across interactive/direct/UI/preference paths. Eight ordered
  same/mixed-engine existing/absent schedules reject the stale second snapshot;
  the separate unconditional probe still confirms its four original limitations.
- Existing text-file, Task Manager persistence, pagination, browser GUI, grouped
  UI and all nine dogfood applications pass in both engines. Public native runtime
  tests pass 26 cases/all 15 builtins with restricted PATH; rebuilt Task Manager
  passes 21 interpreter/native cases including busy-save status/state preservation.
- Packaged native GUI passes 281 checks, including visible busy rejection,
  retained drafts, unchanged state/foreign marker and continued window lifetime.
  ZIP members/integrity verification and Node/diff checks pass. New desktop ZIP:
  `target/compiled-desktop/task-manager-compiled-v11.zip`, SHA-256
  `cd6149f8c0e264888e26b0decdaf2635b8b7aa6fabca61a8e193eee14dd3df3c`.
  Verified extraction: `target/compiled-desktop/verified-v11/task-manager-compiled-v11`.
  The native proof is retained at
  `target/compiled-desktop/native-task-manager-conditional-v1/target/release/sovra-native-proof.exe`.
- Built the matching development toolchain from the current debug compiler at
  `target/toolchain/conditional-write-v1.zip`, SHA-256
  `5ccd755ff9390ff2ae4632ecfe72b400656ed1b4252a34ff363ed1bd90bafd25`.
  Installation/integrity/self-test, project commands and the updated Task Manager
  pass through the installed compiler with developer tools removed from PATH.
  This is a local debug-compiler verification package with matching runtime
  source, not optimized release or clean-machine qualification.
- Added conditional tests to the existing host-platform CI matrix and synchronized
  spec/course/design decision, capability/status/handoff docs, samples and changelog. Local
  Windows runs do not claim hosted Linux/macOS/MSVC or clean-VM qualification.
- Remaining: older apps, external editors, unconditional writes, hostile path
  mutation and multi-file transactions remain outside coordination. Cancellation
  can leave a marker and does not roll back committed data. Next release work is
  exact-commit hosted qualification and a clean compatible Windows VM run; automatic
  crash recovery needs a separate portable-locking design.

## 2026-10-23: Reproduce cross-engine stale writes and prepare coordination decision

- Inspected Task Manager interactive/direct/UI save paths, Node execution host,
  Rust bounded replacement and existing file-I/O design decisions. Whole-file replacement
  does not serialize read/modify/write operations. The interactive pre-save
  recheck also leaves a check/write window. Existing single-writer guarantees
  are preserved; this is a missing capability, not a violated API promise.
- Added `scripts/fixtures/text-write-conflict.svr` and a bounded process probe,
  `node scripts/probe-text-write-conflict.mjs [--compiler PATH]`. Snapshot barriers
  deterministically arrange two stale writes without timing races or compiler
  shortcuts. Four schedules (both same-engine pairs and both mixed orders)
  confirm both callers report success while the second overwrites the first.
  The probe uses only its own temporary directory, cleans up owned processes,
  and writes labelled observation evidence with compiler/source hashes at
  `target/text-write-conflict/observation.json`. It is not a green concurrency
  test or a new application and has not been added as a release gate in CI.
- Added proposed G13 implementation contract for additive `std::write_text_if`, retaining existing
  unconditional replacement behavior. It specifies cooperative cross-engine
  serialization, conflict/busy results, path/size limits, Task Manager migration
  and deterministic future acceptance gates. The proposed create-new marker
  policy fails closed after crashes and explicitly requires operator recovery;
  no automatic stale-lock deletion or crash-safe availability is promised.
- Validation: all four limitation schedules executed and confirmed, the source
  fixture passes actual `svr check`, Node syntax and diff whitespace checks pass.
  No compiler/runtime changes, new full-suite run, new desktop package or clean
  VM qualification is claimed. The v10 desktop candidate remains unchanged.
- Next: obtain approval under AGENTS.md before introducing the proposed public
  callable, error categories and crash/recovery compatibility policy. Then build
  true conflict-prevention tests and implement/migrate both execution engines.

## 2026-10-23: Cancel complete desktop invocation trees without closing the GUI

- Reproduced the transport gap before fixing it: a timed-out invocation left
  a descendant alive. Added private `InvocationWorker.cs`, re-entering the same
  compiled executable before application execution. Each worker installs its own
  nested kill-on-close job, so the application cannot run before protection is
  established. The existing GUI-owned job still protects host-exit cleanup.
- The bridge supervises the worker with its existing deadline, strict UTF-8 and
  64 KiB stream bounds. Timeout/output overflow kills the worker; Windows closes
  its non-inheritable job handle and terminates the invocation tree. Worker exit
  also cleans up descendants after application completion. Direct inherited
  stdout/stderr handles preserve output bytes; application status is returned.
  Worker failures report stderr/nonzero status rather than opening a GUI.
- No shell, new deployed executable, process enumeration, app-specific compiler
  behavior, language/runtime contract, view protocol or persistence format change.
  This is private adapter wiring; no public cancellation API is promised. The
  baseline PowerShell adapter and packager default remain unchanged.
- Added controlled child/grandchild regressions for timeout, output overflow and
  nonzero application completion, suppression of delayed writes, and successful
  subsequent invocation. These supplement real Sovra Task Manager/component
  execution and the existing GUI responsiveness/error tests, not replace them.
- Validation: 244 core checks and all 266 packaged checks passed. The actual
  WinExe worker path passes native Task Manager operations, literal arguments,
  keyboard/layout behavior, persistence, profile exclusion and startup failures.
  ZIP safety/integrity, Node syntax and diff whitespace checks passed. The runner
  already used by Windows CI compiles/hashes the new source. No new hosted CI,
  clean-VM qualification or Rust-suite execution is claimed; Rust is unchanged.
- Candidate: `target/compiled-desktop/task-manager-compiled-v10.zip`, SHA-256
  `7d4b34514440bea29774312ada13197018f8548195e9928d2012caa8fb37abd1`.
  Verified extraction: `target/compiled-desktop/verified-v10/task-manager-compiled-v10`.
- Remaining: cancellation is not rollback or an atomic lease handoff. Cooperating
  compiled hosts alone honor the profile lease; CLI/browser/legacy writers still
  require coordination. Next: design that storage coordination boundary and
  qualify the exact desktop archive on a clean compatible Windows VM.

## 2026-10-23: Bound compiled desktop descendants to the host lifetime

- Reproduced the orphan writer with a controlled process regression before the
  fix: terminating its parent left the writer alive. Added private
  `ProcessLifetime.cs`, installing an unnamed Windows kill-on-close job before
  the desktop entry point starts children. Descendants inherit job membership;
  the host alone retains the non-inheritable handle until process exit. Closing
  it explicitly would kill the host, so this one handle deliberately has no
  disposer/finalizer. Setup failure is reported before application execution.
- Uses managed P/Invoke marshalling, no unsafe code, no process-start rewrite,
  breakaway flags, public language changes or application-specific behavior.
  Existing outer job restrictions are respected. Windows 8+ nested-job support
  is required. Source is included in package compilation and hashed test evidence.
- Controlled tests cover child and grandchild termination after forced shutdown
  and normal exit, unchanged successful exit status, repeated initialization and
  suppression of delayed writes. Real Sovra Task Manager/component GUI tests
  remain in the same runner; the fixture is fault injection, not an application.
- Validation: 223 core checks passed, then 245 packaged checks passed through
  an isolated test profile. Actual GUI startup failures still return status 1;
  normal packaged GUI closes successfully. ZIP member/integrity verification,
  Node syntax and diff whitespace checks passed. No Rust code changed or Rust
  suite rerun is claimed. Hosted CI and clean-VM qualification remain pending.
- Candidate: `target/compiled-desktop/task-manager-compiled-v9.zip`, SHA-256
  `fe878d065c7505a3323ffcd8c5608a39e15632827e5e30cbb5246068cb88e735`.
  Verified extraction: `target/compiled-desktop/verified-v9/task-manager-compiled-v9`.
- Limits/next: host termination is not an atomic profile lease handoff or
  transaction rollback. CLI/browser/legacy hosts remain uncoordinated. Invocation
  timeout currently kills the direct child; descendants while the host stays
  alive need a separate bounded cancellation design. Qualify the exact archive
  on a clean compatible Windows VM before promoting the optional adapter.

## 2026-10-23: Guard cooperating compiled desktop profile owners

- Added private `ProfileLease.cs`, holding an exclusive read/write file handle
  at `<profile>/.desktop.lock` before the entry point starts any Sovra child.
  The handle spans the window lifetime and is disposed on normal close/errors.
  A sharing/locking violation produces an actionable duplicate-instance startup
  diagnostic; unrelated I/O errors retain their original cause. The marker is
  not deleted, avoiding release/recreation races, and contains no application data.
- Tests cover same-process and cross-process exclusion, independent directories,
  double disposal, clean release, missing-directory diagnostics and reacquisition
  after terminating an owned test holder. The packaged regression attempts a
  second GUI for the same profile, requires a diagnostic/nonzero exit, and checks
  that the original writer and stored bytes are undisturbed.
- The initial pre-implementation packaged test did not execute: automatic
  approval review failed because account usage limits prevented review. It was
  not treated as an unsafe verdict or a failing application regression. Completed
  the implementation, workspace-contained core checks and package verification;
  a later normal approval review succeeded and the packaged test then ran.
  No approval or operating-system policy was bypassed.
- Validation: 212 core checks passed, followed by all 234 packaged checks through
  a temporary owned LocalAppData profile. ZIP integrity, Node syntax and diff
  whitespace checks passed. New candidate:
  `target/compiled-desktop/task-manager-compiled-v7.zip`, SHA-256
  `650e7a8150b0d2a4a14863927a26f96eba6ba389678d84b8a7b323c4e7c5add5`.
  Verified extraction: `target/compiled-desktop/verified-v7/task-manager-compiled-v7`.
  No new Rust-suite, hosted CI or clean-VM qualification is claimed.
- Boundary: this is ownership among cooperating compiled hosts, not a general
  Sovra file-lock API. CLI/browser/legacy hosts do not acquire the lease. A child
  does not inherit it; forced host termination during an event can leave an
  orphaned writer. The termination test covered a holder without an application
  child and is not proof of process-tree lifetime protection. Next: design and
  qualify child lifetime handling and the cross-entry-point writer policy before
  describing concurrency as production-ready or promoting the default adapter.

## 2026-10-23: Fix grouped Task Manager capacity through Sovra-owned pagination

- Reproduced the actual desktop failure: 62 short open tasks emit 257 leaves
  and fail the existing 256-leaf decoder limit. Added a focused regression before
  changing application code; it failed with exactly that count. A 1,000-task
  view also exceeded the 64 KiB stream bound.
- Implemented 25-matching-task pages, Previous/Next actions and page labels in
  ordinary Sovra. A new private `.page` sidecar preserves navigation independently
  of unchanged task/`.view` formats. Missing metadata defaults to page one;
  malformed metadata is rejected without replacement. Search/filter changes reset
  navigation; stale/huge saved page numbers clamp safely after data changes.
  Views do not write task data, and unavailable page actions fail explicitly.
- Grouped title/query display now uses bounded length notices when either raw
  or escaped text exceeds 512 UTF-8 bytes. Original bytes, exact lookup, search
  matching and flat/CLI output are preserved. No substring builtin, compiler
  shortcut, new host node or raised renderer resource limit was introduced.
- A sparse-filter regression caught repeated/skipped rows in the first draft;
  the matching-row counter was corrected inside the filter condition. Final
  tests cover 1,000 tasks, filtered pages, restart, boundaries, Int-max saved
  indices, deletion of the final page, long Unicode titles/queries, malformed
  metadata and interpreter/JavaScript equality. Windows oversized-argv testing
  was corrected to seed long persisted queries, rather than exceeding OS argv
  limits; no OS or language rule was changed.
- Added native-control tests retaining stable Add drafts/focus during navigation,
  discarding removed task drafts, and navigating an actual packaged native
  1,000-task profile. The generic renderer is unchanged. The core compiled suite
  passed 201 checks; the verified package passed all 220 checks in host context.
  The new cross-engine pagination runner is included in CI.
- Other validation passed: all nine dogfood applications, existing grouped/flat
  view parity, Task Manager persistence in both engines, 18 native/interpreter
  CLI parity cases, and the formatter corpus (eight real programs/261 comment
  placements). Node syntax and diff whitespace checks passed. No new full Rust
  suite, hosted CI or clean-VM result is claimed.
- Retained artifact: `target/compiled-desktop/task-manager-compiled-v6.zip`,
  SHA-256 `1270a03a753db6d75a9787e6d4a003d0f0ce2da032cad26c423d6a90f92781d9`.
  Verified extraction: `target/compiled-desktop/verified-v6/task-manager-compiled-v6`.
  The native application was freshly built from current source. Single-writer
  limitations remain; search/filter save and navigation reset are separate
  atomic writes, not a multi-file transaction. Next: per-profile desktop writer
  protection and explicit CLI/GUI concurrency policy before default promotion.

## 2026-10-23: Repository cleanup with retained current artifacts and local data

- Audited all 441 initially tracked files, current untracked development work,
  repository layout, generated output sizes, exact content duplicates and local
  Markdown references. Found no empty tracked files or exact duplicate files.
  Compiler/tests, distinct dogfood apps, website assets, metadata and compatibility
  UI adapters retain real uses; they were not deleted because of old names.
- Removed the unused M0-era `config/svr.toml` placeholder and its empty directory.
  No source/documentation references used it; implemented project configuration
  remains `sovra.toml`.
- Removed root `tasks.txt` from Git's index while preserving the file and its
  contents on disk. Added exact root state/preferences and OS metadata ignore
  rules. Test transcripts and deliberate sample files remain tracked. Only this
  index removal was staged; other existing work was preserved.
- Removed 4,843 obsolete generated files in 211 named entries (445,613,960 bytes,
  about 425 MiB): old candidate rehearsals, probes, corrupt-package fixtures,
  superseded package copies and old diagnostic scratch outputs. Every resolved
  deletion path was checked inside `target/`, protected paths were rejected,
  file counts/bytes were rechecked, and links/reparse points were refused before
  any recursive removal. Audit/result manifests remain in
  `target/repository-cleanup/plan.json` and `result.json`.
- Retained Rust caches, the compiled v4 ZIP/verified extraction/evidence, the
  legacy baseline ZIP/extraction, the native build/launch-ready CLI package,
  latest `project-rollback-v1` toolchain, MSVC installer downloads/qualification
  diagnostics, depth evidence and latest compiler test logs. Historical artifact
  paths in older log entries need not still exist after this cleanup.
- Post-cleanup validation passed: all 461 Rust tests (405 library, 55 CLI, one
  example) with CLI execution required; all nine dogfood applications through
  interpreter and generated JavaScript; all three website tests; 198 local links
  across 128 Markdown files with none broken; retained desktop ZIP checksum.
  Added contributor guidance to prevent generated output/local state returning
  to source control. No compiler behavior or public contract changed.

## 2026-10-23: Bound desktop startup reads and qualify failure responsiveness

- Extracted private `ApplicationProfile.cs` from the entry point. Its 16 KiB
  limit now bounds the actual read, including an extra byte to detect overflow,
  rather than relying on an earlier FileInfo size observation before ReadAllText.
  Parsing uses a bounded snapshot, retains existing BOM detection and validates
  the same schema, ID, executable name and optional view command. Caller-owned
  streams remain open. This is startup hardening, not a new language contract.
- Added profile checks for exact/oversized limits, invalid field types/values
  and malformed UTF-8. Packaged tests now inspect real startup dialogs for an
  invalid profile and missing application, require exit 1, and verify existing
  application state remains unchanged.
- Added a clearly separated compiled process fixture for controlled latency,
  nonzero exit, timeout and malformed refreshed views. Dispatcher heartbeats
  continue during slow work; failures stay visible; timed-out children are
  terminated; subsequent stale actions cannot mutate behind an invalid view.
  The fixture is host fault injection, not a replacement for real Sovra tests.
- Validation: 190 core compiled-host checks passed. The fresh verified package
  passed all 204 checks through host-context execution with one temporary owned
  LocalAppData profile. Its native Sovra Task Manager retained restart persistence.
  Node syntax/diff whitespace checks passed. Verification evidence now also hashes
  the entry point, fault fixture and actual Sovra application/component inputs.
- Artifact: `target/compiled-desktop/task-manager-compiled-v4.zip`, SHA-256
  `f081d6a089cb1ce47aeb7ac86cefc268999888451b3e29f56d0f40ffec7d85b9`.
  Verified extraction: `target/compiled-desktop/verified-v4/task-manager-compiled-v4`.
  Hosted CI/clean-VM checks remain pending; no new full Rust-suite or local MSVC
  qualification is claimed. Next: complete remaining manual desktop qualification
  and review default-adapter migration with the collected evidence.

## 2026-10-23: Enlarge compiled desktop presentation and interaction coverage

- Added `DesktopTheme.cs`: ordinary styling, Windows high-contrast system
  colors, and dispatcher-owned response to Windows setting notifications.
  Presentation updates retain controls and never dispatch an application event.
  Closed windows unsubscribe from static notifications. Enabled layout rounding
  and pixel snapping. The system-color test does not change OS settings; actual
  high-contrast switching, DPI and screen-reader qualification remain pending.
- Extended real Sovra/native-control coverage for Enter/Escape, forward/reverse
  focus traversal, contextual action names and live status; rename with literal
  delimiters and completion preservation; combined search/status filters; and
  view-only operations preserving task bytes and unrelated input drafts.
- Added `scripts/fixtures/ui-moving.svr`, an independent executable regression
  fixture that changes its interface through ordinary Sovra file state/events.
  Tests retain input identity, text, selection and focus across group movement
  and orientation changes, then verify kind changes/removal discard drafts.
  This is a host regression fixture, not another claimed dogfood application.
- Runner now writes `target/compiled-desktop/verification.json` with actual
  completed check count, compiler/source and packaged executable hashes. A
  failed test or cleanup cannot produce success. CI retains this evidence with
  the compiled candidate artifact.
- Validation: 157 compiled adapter checks passed. The fresh package's integrity
  verification and full 166-check host-context acceptance passed, including
  native Sovra events and persistence across packaged restarts under restricted
  PATH. Node syntax and diff whitespace checks passed. Existing compiler syntax,
  semantics and backends are unchanged; no new full Rust-suite result is claimed.
- Candidate: `target/compiled-desktop/task-manager-compiled-v3.zip`, SHA-256
  `0849674e84dd3f5b9f5742fad344dbbc2347b89569d9ff1d70bc1b5f7b8ab7ed`.
  Verified extraction: `target/compiled-desktop/verified-v3/task-manager-compiled-v3`.
  Earlier artifacts are retained. Hosted CI and clean-VM qualification remain
  pending; the compatibility adapter remains the packaging default.

## 2026-10-23: Compiled desktop candidate without a PowerShell application host

- Following the user's sustainability direction, implemented a reusable C#/WPF
  host in `toolchain/ui/windows/compiled`. It renders the existing private
  `SVR-UI-1`/`SVR-UI-2` streams and directly invokes actual Sovra execution.
  The host contains no Task Manager storage rules or task commands. Existing
  IDs, state paths, node/stream limits, timeout and serial event behavior remain.
  G04 implementation contract records this private implementation direction without publishing a UI
  ABI or changing language semantics, runtime contracts or compiler targets.
- Added opt-in `-CompiledHost` packaging and validation. These packages contain
  no PowerShell runtime scripts; `Sovra UI.exe` owns the window itself. The
  original adapter remains the default while parity qualification continues.
  Compatible Windows x64/.NET Framework/WPF remains required; this is not a
  dependency-free native host or an implemented mobile framework.
- New compiled acceptance harness exercises strict views, duplicate/stale actions,
  output limits on both streams, malformed UTF-8, timeouts, literal Windows
  argument boundaries, actual Sovra operations and persistence, flat/grouped
  WPF controls, accessible names, concurrent-event rejection, draft/selection/
  focus retention, close-after-success/error and an unrelated Sovra component.
  Tests reproduced UI-thread completion and focus-loss bugs before fixes.
- Local validation: 87 compiled adapter checks passed; 96 checks passed with the
  extracted native package, including direct EXE window ownership, spaced paths,
  restricted PATH, real native Sovra Add, close and persisted-state restart.
  The packaged test initially reported a sandbox-denied LocalAppData write;
  host-context execution passed using a fresh test-only profile and removed it.
  No security policy was changed. Baseline ZIP verification and the existing
  desktop UI acceptance also passed. Node syntax/diff whitespace checks passed.
- Retained artifact: `target/compiled-desktop/task-manager-compiled-v2.zip`,
  SHA-256 `68ff79e623a63ab218376a671f1f1d37c1c1b3aa4c6970b6e3812b79fd4adb73`.
  Verified extraction is `target/compiled-desktop/verified-v2/task-manager-compiled-v2`.
  The native program was freshly built from current Task Manager source with
  the real generic native builder and default GNU toolchain. Hosted CI now
  includes compiled adapter/package gates and a separate candidate artifact;
  no hosted run on these uncommitted changes has been observed.
- Finished the previous packaging checks: removing optional `Get-FileHash` also
  reproduced a failure in the outer Windows packager. Both it and the shipped
  installer now stream .NET SHA-256. The installed public native-build acceptance
  passed with that function deliberately unavailable, including template/local
  package executables, 18 Task Manager parity cases and compiler-free execution.
  The exact archive also passed restricted-PATH installation/self-tests. An
  earlier parallel run passed behavior but failed scratch cleanup with EPERM;
  it was not counted as a passing run. The later full run exited zero.
- Local MSVC qualification ended **failed**, not waiting: the installer exited
  without a usable linker/SDK. Evidence remains in `target/msvc-qualification`.
  Hosted MSVC's earlier 461-test result is separate. Next: broaden compiled-host
  accessibility/layout parity and clean-Windows qualification before changing
  desktop packaging defaults; resolve local MSVC installation independently.

## 2026-10-22: Remove optional hashing-command dependency from runtime packaging

- Inspected hosted CI for commit `a555cce7640b8b08e67978bf7e55d1a3b1d56c58`:
  [Windows MSVC job](https://github.com/peterbwire/Sovra/actions/runs/39674084497/job/119479249380)
  passed 405 library, 55 CLI and one example test (461 total), strict Clippy,
  documentation tests, formatter corpus and language-test checks. Linux, macOS
  and minimum-Rust jobs passed. Overall CI failed in runtime payload packaging;
  downstream downloaded-artifact acceptance jobs were skipped.
- Reproduced the exact missing `Get-FileHash` error before fixing it by removing
  that function and disabling module autoload in a child Windows PowerShell.
  Empty/incompatible module-path probes alone did not reproduce the failure;
  the underlying hosted module-discovery cause is not established.
- Payload hashing now streams through .NET SHA-256 and disposes both the file
  stream and algorithm. Manifest format, overwrite refusal and digest validation
  are unchanged. The existing relocation/offline-build test now exercises the
  missing-command condition and independently checks every digest using Node.
- Validation passed locally with the default GNU Rust toolchain: full payload
  hashes, existing-output refusal, relocation, offline native linking and 18
  standalone Task Manager parity cases matching state bytes and exit status.
  Node syntax checks and `git diff --check` passed. This does not qualify MSVC
  packaging or a clean Windows VM.
- Local MSVC installation remains separate from the hosted result: the repair
  and queued readiness monitor are still waiting for physical linker/SDK files.
  Hosted CI must rerun on this change before claiming the packaging gate passes.

## 2026-10-22: Resume MSVC installation and qualification

- The previous Build Tools installation ended with exit 1603 after Microsoft's
  download host failed to resolve (0x80072ee7/0x80072efd). Linker and SDK files
  remained missing. Rust's MSVC toolchain being installed was insufficient.
- Confirmed current Microsoft download connectivity and requested an elevated
  repair of the same Build Tools 2022 instance. A non-elevated quiet operation
  returned 5007; no Windows policy was weakened. Repair is processing packages
  and verifying downloads; completion and compiler execution remain unclaimed.
- Hardened `scripts/test-msvc.mjs` preflight: check a complete C++ installation
  and physically locate its x64 linker, rather than trusting installer metadata
  alone. This caught a registered-complete instance with link.exe still absent.
  Failed evidence is retained with success false, not counted as passing tests.
- Runner isolates Cargo output, requires CLI execution, selects MSVC only in
  subprocesses, and retains logs/compiler hashes for Rust, formatter, dogfood,
  depth and standalone console build/run evidence. No default toolchain change.
  Added the developer-host guide; this does not replace hosted or clean-VM gates.
- `cargo +stable-x86_64-pc-windows-msvc check --locked --all-targets` passed.
  This is compile-check evidence only: linked tests still failed while link.exe
  was missing, and no successful MSVC executable test count is claimed.
- A direct Microsoft x64 runtime download succeeded and matched its published
  payload SHA-256; the repair's own downloads subsequently advanced but remain
  slow. No active installer files were replaced and no installer was killed.
- Added bounded `--wait-for-tools` mode: wait up to one hour for physical linker,
  x64 SDK libraries and installer exit, then execute qualification once. Waiting,
  running, passed and failed are distinct report states. It creates no service,
  scheduled task or startup entry and never stops installation processes.
- Queued one hidden task-owned Node process. Its first sandboxed launch stopped
  safely when process enumeration was denied; the approved host-context launch
  is active, and readiness timestamps advanced after its launcher exited.
  See `target/msvc-qualification/readiness.json`, `waiter.log`, `waiter-errors.log`,
  `waiter-process.json` and `verification.json`. Current status is waiting, not
  passed. Read the final report before changing any MSVC release gate.
- Node syntax and diff whitespace checks passed. GNU remains the default Rust
  toolchain. Next: inspect queued qualification after repair; if installation or
  the bounded wait fails, retain vendor logs and report the actual blocker.

## 2026-10-21: Preserve foreign files during project-creation rollback

- Audited project creation and native publication cleanup after the formatter fix.
  Reproduced a separate project-creation bug with a private post-reservation hook:
  an interleaved main.svr/sovra.toml create_new collision fails generation, then
  unconditional rollback deletes the other writer's file. The regression failed
  with the foreign file/directory missing before the fix.
- Record each successful exclusive file creation before writing its content.
  On failure, remove only recorded template files, then try nonrecursive directory
  removal. Failed exclusive reservations and unrelated entries remain untouched.
  This does not provide locking or filesystem transactions against path replacement.
- Regressions cover both template collision points, rollback of the completed
  main file on manifest collision, and failures before writes with empty versus
  foreign-populated reserved directories. No public command, naming, template,
  language or runtime compatibility changes.
- Native publication uses no-overwrite hard linking and owns a separate staging
  directory; no equivalent output-path cleanup defect was confirmed in that audit.
- Validation: all 461 Rust tests passed (405 library, 55 CLI, one example) with
  CLI execution required. Rustfmt check, strict all-target/all-feature Clippy,
  documentation tests and diff whitespace checks passed. The initial collision
  regression failed before the fix and both collision points pass afterward.
- Optimized build and exact archive installation passed: installed create/check/
  run/test/fmt and Task Manager operations execute without Node/Rust on PATH.
  Packaged doctor integrity, tamper/missing/extra/unsafe/duplicate and relocation
  checks passed. Retained fix: `target/toolchain/project-rollback-v1/sovra-windows.zip`.
  SHA-256: `e824090b155bb708d09a0905e3738926aaff618fe9869f5c4c077a300c98b5da`.
  `verification.json` beside it records actual local checks. Previous artifacts
  remain retained for provenance. MSVC execution, hosted and clean-VM qualification
  remain pending; this does not approve publication.

## 2026-10-21: Fix formatter cleanup after atomic publication

- Reviewed the approved formatter filesystem contract and preserved all existing
  work. A new regression reproduced a successful-publication cleanup bug: if the
  old staging name is reused before the guard drops, unconditional removal deletes
  the other writer's new file. The regression failed with the reused file missing.
- The private staging guard now disarms removal immediately after successful
  rename. Failed publication still cleans owned staging files and preserves the
  destination. The regression covers both successful path reuse and failed rename
  to a directory. No public CLI, syntax, runtime or compatibility rule changed.
- Added a real Windows hidden-attribute change regression: the existing snapshot
  comparison already detects it and rejects replacement; no metadata behavior
  change was needed. It restores the fixture's attributes before cleanup.
- Promoted a 261-case comment-placement audit to the automated formatter runner:
  trailing, standalone and blank-separated comments at every token boundary of
  a record/function/control-flow program must format without source mutation.
- Validation: all 459 Rust tests passed (403 library, 55 CLI, one example) with
  CLI execution required. The final failure-publication branch also passed its
  focused rerun. Rustfmt check, strict Clippy and documentation tests passed.
  Formatter corpus passed eight real programs in both engines plus all 261
  comment placements, fixed-point/resource checks and persisted event comparisons.
  The optimized compiler also passed the same expanded formatter corpus and all
  139 depth cases; the depth report hash matches the packaged compiler.
- Retained fix: `target/toolchain/formatter-v2/sovra-windows.zip`. Exact archive
  installation, restricted-PATH create/check/run/test/fmt and Task Manager checks
  passed, as did packaged doctor integrity/corruption checks. SHA-256:
  `4b49f04a58207e04f5c601928a4c71107d1d57feadee976921ee3737c413f33e`.
  `verification.json` beside the ZIP records the actual checks. Earlier v1 remains
  retained for provenance; use v2 for the cleanup fix. MSVC, hosted, clean-VM and
  Windows file-symlink execution qualification remain pending. No publication claimed.

## 2026-10-21: Extend exact-compiler structural-depth qualification

- Continued release qualification after formatter acceptance. Attempted the full
  current suite with installed `stable-x86_64-pc-windows-msvc`, a separate
  `target/msvc-qualification` Cargo directory and required CLI execution. Linking
  failed because `link.exe` is unavailable. The Visual Studio C++ installation
  locator is also absent. No MSVC test execution or passing result is claimed.
- Added fmt stdout/check to the existing excessive-depth CLI regression: all nine
  expression/block shapes must return E2007, emit no source and preserve input.
  This focused test passed under Windows GNU with actual subprocess execution.
- Extended the reusable depth probe to fmt and formatted-output fixed points.
  Reports now include compiler SHA-256, enforced-limit status, total/failure counts
  and full per-case results; CI uploads them for each supported OS.
- Optimized GNU compiler passed all 139 depth cases. Its hash matches the compiler
  in the retained formatter-v1 toolchain exactly:
  `da154bb0b23735682b8cdbd3387b87c53e253e499227ec8fddcb72bdb0847406`.
  Evidence: `target/depth-probe/results-release.json`. No executable source changed,
  so the existing ZIP remains the tested artifact; no redundant rebuild performed.
- Rustfmt check, strict all-target/all-feature Clippy and diff whitespace checks
  passed. No syntax, runtime, public CLI compatibility or depth limit changed.
- Next: collect MSVC execution on a host with its C++ linker available, hosted
  artifact evidence and clean-VM qualification. GNU success does not clear those gates.

## 2026-10-21: Implement approved G10 implementation contract source formatter

- User approved stdout/check/write command, style, first-slice scope, resource
  limits and write contract. Added a private Rust formatter without changing
  compiler stage APIs, language syntax, type semantics or runtime behavior.
- Retained lexer token slices and source comments drive AST-guided layout.
  Every mode validates exact token spelling/order, comment content/attachment,
  AST equivalence ignoring spans, and idempotence. Formatting does not check types
  or execute source; imports and application syntax fail explicitly.
- Input/output limits are 1/4 MiB. Windows writes use a bounded snapshot, ordinary
  permission checks, same-parent owned staging, flush/sync/close, source recheck
  and atomic rename. Added injected failure/concurrent-edit/noop/readonly tests.
  Conflict detection is best effort, not a filesystem lock or exact ACL guarantee.
- Write mode is enabled only on Windows pending Unix qualification; Unix helper
  tests are retained for hosted runs. Local Windows file-symlink fixture creation
  required administrator privileges, so actual file-symlink execution is unverified
  here; production guards reject links/reparse metadata. No privilege bypass used.
- CLI tests cover stdout/check/write, invalid source/UTF-8/imports, options, dashed
  filenames, type-invalid syntax, and proof that formatting does not execute code.
  Corpus runner formats eight temporary copies, including Task Manager and the
  unrelated UI component, comparing both engines and persisted events. Input and
  output budget failures produce no source output or mutation.
- Updated installation verification and CI, reference, main-repository course,
  command documentation and status. No repository-wide source formatting applied.
  A former reserved-command test was updated for the now-implemented fmt contract.
- Validation: 457 Rust tests passed (401 library, 55 CLI, one example), with actual
  CLI execution required. Rustfmt check, strict Clippy and documentation tests
  passed. All nine dogfood slices and both grouped UI parity applications passed.
  Formatter corpus passed eight real programs in both engines, fixed-point checks,
  input/output budgets and persisted event comparisons. A transient Windows binary
  lock during concurrent rebuild/application execution was resolved by sequencing
  those checks; no test or OS policy was weakened.
- Next: qualify the rebuilt exact Windows ZIP, then collect hosted/clean-VM and
  privileged Windows file-link evidence. Extend imports only through a shared
  validated parse path; qualify non-Windows replacement before enabling writes.

### Retained formatter Windows distribution

- Release build and release-compiler formatter corpus passed. Exact archive
  `target/toolchain/formatter-v1/sovra-windows.zip` passed checksum/member and
  installation tests, including restricted-PATH create/check/run/test/format and
  Task Manager operations with no Node/Rust on PATH. Package doctor corruption,
  missing/extra files, duplicate/unsafe entries and relocation checks also passed.
- SHA-256: `26a82be220867bb1af3520758cb9ab3ed12daccb5ab0ee19060d4f2105c323c6`.
  The package excludes the course, which remains in the main repository.
  This is local Windows evidence, not hosted CI or clean-VM qualification.
- The packaged runtime source also built `target/toolchain/formatter-v1/hello.exe`
  through public `svr build --emit exe`; it printed `Hello, Sovra!` with developer
  tools absent from PATH. `verification.json` beside the ZIP records these local
  checks and explicitly leaves clean-machine/hosted/file-symlink qualification false.

## 2026-10-21: Finish the source formatter proposal

- Inspected reserved fmt handling, lexer comment/whitespace removal, executable
  grammar and separate package-import path. AST-only regeneration cannot preserve
  comments or all original token spelling; no compiler API replacement is proposed.
- Added G10 implementation contract with exact stdout/check/write modes, fixed style, limited standalone
  scope, resource limits, comment/token/AST/idempotence gates and reviewed write
  behavior. Imports/application syntax remain explicitly unsupported in this first
  proposal. Concurrent replacement is a best-effort guard, not a locking promise.
- Proposal only: no CLI registration, source rewrites or implementation claims.
  git diff --check validates the documentation change; compiler tests need no rerun.
- Next: approval of the concrete public CLI/style/write contract, then a pure
  retained-trivia formatter engine and focused valid/invalid/preservation tests.

## 2026-10-20: Implement approved toolchain doctor

- User approved G05 implementation contract. Added doctor command/options, target-specific required
  checks, human and schema-1 JSON reports, fixed check ordering and exit codes
  0/1/2. Captured in-memory parse/check/lower/interpreter self-test exercises
  ordinary language features; no application-specific behavior was introduced.
- Reused native runtime discovery/validation through a private shared helper.
  Installed bin copies cannot fall back to the builder checkout. Standard source
  builds explicitly report installed integrity not_checked; relocated bare copies
  fail. Added bounded Rust integrity validation matching the package inventory,
  with safe paths, duplicate rejection, hash/required-file checks and no reparse
  points or links. Existing installer verification remains independent.
- Tool probes use explicit executable/argument vectors, hidden Windows launches,
  five-second deadlines and 64 KiB combined captures. Private temporary files
  avoid stranded pipe-reader threads; output-size polling can overshoot on disk,
  and cleanup failures are reported. Probes isolate working directories, disable
  automatic Rustup installation/Cargo networking and remove Node startup/coverage
  hooks. Parent environment/project/installation files are unchanged. Evidence
  exposes only validated numeric tool versions, never arbitrary child chatter.
- Native linker readiness is explicitly unproven; desktop checks load WPF in STA
  without opening a window. No repairs, user-program execution, builds or policy bypass
  are performed by doctor. These checks do not replace deployment qualification.
- 395 library tests, 54 CLI tests and one native-builder test pass (450 total),
  including corruption, invalid paths/Unicode/JSON, target requirements, version
  parsing, option validation, timeout/overflow, child environment and JSON ranges.
  CLI execution was required. Doc tests, rustfmt, strict Clippy, all nine dogfood
  slices and grouped UI parity pass. Actual interpreter/js/exe/desktop doctor
  targets pass on this host. Installed-package evidence is recorded below.
- Updated spec, CLI help, report reference, course (repository-only), architecture,
  roadmap, upgrade flow, README, changelog and installation checks. Added Windows
  CI acceptance for damaged, missing/extra, unsafe/duplicate, junction and bare-EXE
  packages. Hosted CI execution is not claimed.
- Next: retain clean-VM qualification as a separate release gate; implement future
  developer tools only after their public compatibility contracts are reviewed.

Doctor installation follow-up: the first exact-archive test exposed an existing
installer omission: integrity.json listed install.ps1, but installation did not
copy it. The installed doctor correctly failed its inventory check. A focused
installed-manifest regression fails on the retained doctor-v1 ZIP with the omitted
filename. Fixed the installer to preserve that file instead of weakening integrity
checks. The updated archive and installed/corruption acceptance are tracked below.
The installed runtime snapshot also successfully builds a standalone Hello app;
the result runs with Node/Rust/Sovra tools removed from PATH.

Final doctor-v2 archive passes complete installation, installed-manifest inventory,
restricted-PATH doctor and create/check/run/test/Task Manager acceptance. The
packaged-doctor fixture passes healthy state and rejects changed/missing/extra
files, missing manifest, traversal/duplicate entries, a real Windows junction and
a relocated bare EXE, then restores a healthy result. The compiler EXE and runtime
payload manifest are byte-identical to the successful native-build proof above.
Artifact: target/toolchain/doctor-v2/sovra-windows.zip
SHA-256: 0c7ed458b6b3462e53f52fe1119a717a7ae9596bb472ff5d0c1cb5f8914b02dc.
Doctor-v1 is retained as the installer-omission reproducer, not the recommended
distribution. Final git diff --check passes. Clean-VM and hosted CI evidence remain
outstanding; current checks establish local Windows behavior only.

## 2026-10-20: Propose toolchain doctor contract

- Inspected CLI command registration/help, native runtime discovery/validation,
  installer integrity checks and installed/restricted-PATH acceptance scripts.
  Existing mechanisms remain implemented; doctor is not registered or implemented.
- Added G05 implementation contract with a concrete read-only command, interpreter/js/exe/desktop
  requirements, explicit unknown-linker evidence, bounded probes, JSON schema,
  exit codes and validation milestones. Missing optional tools must not break
  interpreter use. Finding prerequisites does not certify linking or deployment.
- Public CLI/schema compatibility needs approval under AGENTS.md. No source code,
  installed toolchain, syntax or runtime contract changed. Documentation-only
  validation uses git diff --check; compiler tests need no rerun for this proposal.
- Next after approval: private check/report model and bounded probe runner, then
  shared validators, real probes, CLI and exact installed-package acceptance.

## 2026-10-20: Avoid duplicate malformed-index diagnostics

- Reproduced duplicate E2001 reports for an empty indexed statement before the
  fix. Assignment-target probing could diagnose a malformed index, then fall
  through to ordinary expression parsing and report the same fault again.
- A failed probe that reports errors now returns to statement recovery instead
  of reparsing. The depth-limit failure path is preserved. Clean probes continue
  supporting indexed reads, binary expressions and assignments unchanged.
- Added parser valid/invalid regressions and a JSON CLI fixture covering missing
  index expressions, missing closing delimiters and a later independent error,
  with original source ranges and stable E2001/E2005 codes. No grammar, runtime,
  type, stage API or diagnostic schema changed.
- 383 library tests, 52 CLI tests and one native-builder test pass (436 total).
  Doc-test stage, formatting and strict all-target/all-feature Clippy pass;
  CLI execution was required, so policy-based skips were disabled. Updated spec,
  JSON reference, course, status and changelog. All nine dogfood slices and
  interpreter/JavaScript grouped UI parity pass.
- Optimized svr.exe builds; packaged compiler verifies the new index fixture,
  rejects invalid execution and checks Task Manager. Archive integrity/install,
  restricted-PATH project creation/check/run, self-test and Task Manager acceptance
  pass. Artifact: target/toolchain/index-recovery-v1/sovra-windows.zip
  SHA-256: 54471d7bc91a4a5a49d77b84ae6d06c028ccd15eb9ea68e536b93c84e5b7598f.
  Clean-VM and hosted release qualification remain pending.
- Next: broaden malformed-call/constructor diagnostic recovery coverage while
  preserving the accepted grammar and compiler stage boundaries.

## 2026-10-20: Preserve nested statements during parser recovery

- Reproduced two failures before fixing them: malformed statements escaped an
  if-block and lost its else branch; missing initializers swallowed subsequent
  statement keywords. Nested blocks now recover locally, retaining closing braces,
  and synchronization preserves let/return/if/while with an explicit progress guard.
- Added focused parser regressions and a CLI fixture checking four original E2001
  ranges across both branches and a following statement. CLI run/build reject the
  entire invalid program with no executable output. No syntax, type, runtime,
  compiler-stage API or diagnostic-code compatibility changes were introduced.
- Full tests pass: 381 library, 51 CLI, one native-builder test (433 total), plus
  the doc-test stage. CLI execution was required, disabling policy-based skips.
  Formatting and strict all-target/all-feature Clippy pass. Updated spec, JSON
  reference, course, README, status and changelog. All nine dogfood application
  slices and interpreter/JavaScript grouped UI parity pass.
- Release svr.exe builds and the packaged optimized compiler verifies all four
  nested error ranges and rejects invalid-program execution. Windows archive
  integrity/install, restricted-PATH package self-test, create/check/run and Task
  Manager acceptance pass. Artifact:
  target/toolchain/statement-recovery-v1/sovra-windows.zip
  SHA-256: 376642fd74b262d42684f69ddd3af021f6860106535313be0a22573156501bed.
  These local checks do not establish clean-VM or hosted release qualification.
- Next: diagnostics for malformed expressions without widening accepted syntax;
  clean-machine and hosted release qualification remain separate gates.

## 2026-10-20: Compiler declaration-error recovery

- Reproduced per-token E2000 floods with focused failing parser regressions.
  Added declaration synchronization at top level and inside modules, preserving
  declaration starts and module closing braces. Later independent syntax errors
  retain their original ranges; invalid source still cannot compile or execute.
- Added CLI JSON regression for recovery across a module and malformed function,
  with stable E2000/E2001 codes and original source locations. No accepted syntax,
  type/runtime semantics, public compiler APIs or JSON schema changed.
- Full Windows validation passes: 379 library tests, 50 CLI tests, one native
  builder test; zero failures. Doc-test stage, rustfmt and strict all-target/all-
  feature Clippy pass. Focused CLI JSON execution also verifies recovery output.
- Updated specification, check-JSON reference, course, development status and
  changelog. Built target/release/svr.exe and a matching Windows toolchain ZIP.
- Package integrity/installation, restricted-PATH self-test, project creation,
  check/run and Task Manager acceptance pass. Packaged optimized svr.exe also
  passes the recovery fixture, checks the current Task Manager and runs Hello.
  Artifact: target/toolchain/compiler-recovery-v1/sovra-windows.zip
  SHA-256: aa14a4c7c4cdf5e6a76c85a36e86c3824a7a1bb3515c103018942da9270f1a14.
  These are local Windows checks, not clean-VM/hosted release qualification.
- Next: improve statement-level recovery without changing the approved grammar;
  retain clean-VM and hosted release qualification as separate gates.

## 2026-10-20: Sovra-owned desktop search and status filters

- Added All/Open/Completed and submitted case-sensitive title substring search
  through existing generic input/button nodes. Clear search retains the status
  filter. Matching and preference validation execute in Sovra, with no renderer
  business rules, compiler changes or public UI protocol additions.
- Private SVR-TASK-VIEW-1 preferences live at <task-path>.view, separate from task
  bytes. They persist across restarts and are shared per path. Malformed or
  unreadable preferences fail without overwriting; flat browser/CLI stay independent.
  Controls hidden by filtering follow existing removal/draft-discard behavior.
- Interpreter/JavaScript parity covers combined filtering, literal/case-sensitive
  search, clear, status selection, rejected query/value and corrupt preferences.
  Native/interpreter desktop controls verify matching, clear, unrelated drafts
  and unchanged task bytes. Existing browser tests and 18 native CLI cases pass.
- Exact extracted package passes layout/filter controls, visible keyboard and
  automation checks, archive safety/integrity verification and git diff --check.
  Hosted CI and clean-machine/manual screen-reader qualification remain pending.
- Package: target/desktop-ui/filtering-v1/sovra-task-manager.zip
  SHA-256: 8176ebe43d3214ada31eb3cfa5f4944a3b38c446a9b031d9390f81ea75cedc60.
- Next: reusable confirmation dialogs and recovery flows; public UI contracts
  still require review before publication.

## 2026-10-20: Task Manager desktop editing

- Added ordinary Sovra rename validation/persistence and grouped-view Save fields.
  IDs, completion flags and next ID survive edits. Empty, duplicate, multiline,
  terminal-control and missing-task edits fail without changing stored bytes.
- Generic unmodified Escape clears a focused local draft without an event or
  persistence. Save uses existing input events; failures retain drafts. Editors
  are replacement-title fields, not prefilled modal forms. Flat views stay intact.
- Interpreter/JavaScript edit and rejection parity, native control editing,
  completion preservation, all 18 native CLI cases and existing browser/component
  regressions pass. Extracted-package visible Escape/Enter/Tab/focus/automation
  checks and package integrity validation pass. No Rust/compiler changes made.
- Package: target/desktop-ui/editing-v1/sovra-task-manager.zip
  SHA-256: 5bfa2b74fe1eb46d1db2d16cb2d37ca2553f067dab3222c3fcb3123a95f0c7b4.
- Next: Sovra-owned search/filter state and reusable richer forms; manual desktop
  accessibility/clean-host qualification remains outstanding.

## 2026-10-20: Desktop keyboard and accessibility defaults

- Added a regression reproducing indistinguishable repeated action names, then
  generic contextual names derived from Sovra view text. No application-specific
  renderer rules or language/public UI contract changes were introduced.
- Inputs submit on unmodified Enter, reject repeats/overlapping work and preserve
  existing draft/focus behavior. Explicit forward/reverse Tab order follows the
  view. Status names update for busy/results/errors; supported WPF hosts receive
  polite live-region events without raising the required platform API baseline.
- Interpreter control regressions, grouped-layout and responsiveness checks pass.
  The extracted native package passes visible Enter, Tab/reverse Tab, focus,
  contextual naming, status and automation activation tests through real Sovra.
  Added headless accessibility checks to Windows CI; hosted execution is pending.
- ZIP integrity/member checks and git diff --check pass. Retained package:
  target/desktop-ui/keyboard-v1/sovra-task-manager.zip
  SHA-256: 3ed671bec943d2a04d052940a1b7728e78852a55d20bd072444bfa23c8407aa0.
- Next: manual screen-reader, high-contrast/DPI and clean-host qualification;
  request approval before publishing a stable accessibility/UI metadata contract.

## 2026-10-20: Add opt-in Sovra-owned grouped desktop layouts

- Preserved ui-view/SVR-UI-1 output and added private ui-layout-view/SVR-UI-2
  under G04 implementation contract. Desktop profiles explicitly opt in. No compiler syntax,
  type semantics, public UI ABI or old browser command behavior changed.
- Sovra now emits Task Manager's input/task-list cards and one horizontal row
  per task. The generic host maps bounded groups to native stacks, wrapping
  panels and borders. An unrelated message component uses the same mechanism.
- Validate matching group boundaries, unique keys/actions, known properties,
  eight nesting levels, 256 primitive nodes, 256 groups/768 records and 64 KiB.
  Action duplication is now rejected during parsing before event dispatch.
  Group markers do not consume the existing primitive-control capacity.
- Reconcile stateful controls across parent/orientation changes; tests verify
  retained drafts/selection and native action placement. Malformed layout
  prevents ui-event mutation. The worker carries explicit view-command data.
- Validation passed: grouped and flat desktop conformance; interpreter/JS view
  and persistence parity for both components; existing browser GUI/component
  checks; all nine dogfood slices; 18 native Task Manager parity cases; actual
  grouped-window Add/Complete/Delete with draft/focus/scroll preservation.
- Rebuilt the native Task Manager from current source and verified the exact
  grouped desktop ZIP checksum, member safety and complete integrity list.
  Retained package: target/desktop-ui/grouped-v1/sovra-task-manager.zip.
  SHA-256: 8f8847f83756ac81aab24c50a1a30d1557436396aaf855f47077c40723b23b23.
  Extract all files and open Sovra UI.exe; existing task storage remains compatible.
- Added Windows grouped-layout and all-host two-engine parity CI steps. Local
  evidence is not hosted, accessibility or minimum-Windows qualification.
- Next: keyboard/accessibility and lifecycle hardening, then review a typed
  public component/layout package contract before publishing the prototype.

## 2026-10-20: Keep the desktop window responsive during Sovra operations

- Reproduced application work blocking the dispatcher with a slow real Sovra
  event before the fix. Native clicks now start an isolated PowerShell worker;
  only data crosses the boundary and native controls remain dispatcher-owned.
- Added busy status, disabled forms, per-window single-flight rejection and
  dispatcher-timer completion. Preserve drafts/focus/scroll after async updates,
  including scroll changes while the worker runs. No queued or automatic retries.
- Close waits for an in-flight event once and closes on success. Failure/timeout
  keeps the error visible. Resources are disposed on completion; worker startup
  failures restore enabled UI. Initial pre-window view loading remains synchronous.
- Tests pass for source/interpreter and packaged native Task Manager plus the
  unrelated component; dispatcher heartbeat, overlapping events, startup failure,
  timeout cleanup, graceful close, exactly-once persistence and interaction state.
  The actual visible native-window Add/Complete/Delete regression also passes.
- Builder/manifest verification and Windows CI now include the worker and
  responsiveness regression. No compiler, source-level async, callback, memory
  semantics, private wire grammar or public UI compatibility rules changed.
- Retained package: target/desktop-ui/responsive-v1/sovra-task-manager.zip.
  SHA-256: 2b6aa2c46cab3c15f84af6b6e19a254e5cc99eb089204b5b238ebd1b7069838e.
  Extract all files and open Sovra UI.exe; existing application/state paths remain.
- Next: grouped component layouts; public component/lifecycle contracts still
  need concrete review. Hosted and clean Windows/accessibility qualification
  remain separate from these local tests.

## 2026-10-20: Preserve desktop UI interaction across Sovra events

- User reports the desktop app works and requests the next UI improvements.
  Reproduced completing an existing task erasing an unrelated unfinished draft
  with a real Sovra/native-control regression before fixing it.
- Reconcile native action controls by private action ID plus node kind instead
  of clearing the panel. Preserve drafts and selection for retained fields,
  restore keyboard focus/scroll, and recover focus to the first input when its
  action disappears. Reject duplicate action IDs before mutating the tree.
- Clear only a successfully submitted input. Preserve rejected input and never
  transfer drafts to another kind or resurrect drafts after a field is removed.
  This is a private renderer change: no new wire grammar, compiler semantics,
  public UI API or app-specific host logic.
- Validation: source/interpreter and packaged native desktop conformance pass,
  including Task Manager, unrelated component, silent failures, malformed views,
  bounds/timeouts, stale actions, kind changes and removed-field tests. Actual
  visible-window Add/Complete/Delete preserves draft/selection/focus/scroll.
  ZIP checksum/member/integrity verification passes before native tests.
- Updated package: target/desktop-ui/interaction-v1/sovra-task-manager.zip.
  SHA-256: cad224e54894b4d6f6ad020cda1c536cc2ebc94e6611e34e82acbede9686c19b.
  Extract all files and open Sovra UI.exe; existing profile/state paths remain
  unchanged. This functional feedback does not establish a minimum Windows
  deployment contract or full screen-reader/high-contrast qualification.
- Next: component grouping/layout and nonblocking host operations, with explicit
  review before expanding the private protocol into a public UI contract.

## 2026-10-14: Implement approved language testing (G05 implementation contract)

- Implemented `svr test [--format human|json] SOURCE_OR_PACKAGE`: full preflight,
  root parameterless Unit discovery, sequential fresh frames/status, captured
  output, continued runtime/nonzero failures and testless rejection.
- Package checking preserves root AST and original IR/main. Stdin is unavailable;
  arguments are empty and file operations retain real effects without rollback.
- Added template testing, six reusable Notes/Budget library tests, subprocess
  acceptance, CI integration and installed compiler verification.
- Validation: 377 unit + 49 CLI + 1 example tests passed (427 total), strict Clippy,
  subprocess acceptance, nine dogfood slices and Windows installation self-test.
- New debug package: target/toolchain/language-tests/sovra-windows.zip.
  Earlier final release artifacts predate this command. Release rebuild, hosted
  CI evidence and clean Windows VM qualification remain pending.
- Next: qualify refreshed release artifacts; propose further public tooling
  contracts before compatibility changes. No syntax/type changes were needed.


## 2026-10-14: Add reusable execution support for developer tools

- Added trusted Rust `run_function_with_host_status` for a caller-selected
  zero-argument lowered function. Existing main execution delegates to it;
  original IR/main/helper calls stay intact, and each invocation resets frames
  and status. This is not a new Sovra call syntax or visibility rule.
- Added an internal `function_probe` Cargo example that checks source/packages
  before invoking a selected function. It executed the existing local-package
  example and produced its expected 49/25/1.5 output.
- Added source-driven regressions for original main/helper preservation, qualified
  function calls, exit-status isolation, unknown functions and parameter rejection.
- Validation: 370 unit tests, 48 CLI tests, one example test and strict Clippy
  passed. Prepared G05 implementation contract for the public language test command; discovery,
  signatures, effects, exit categories and human/JSON output await user approval.
  `svr test` remains reserved until that decision is accepted and implemented.

## 2026-10-14: Verify downloaded standalone artifacts in a separate CI job

- Added a Windows job that downloads the native ZIP uploaded by the build job,
  with no Rust/Node setup step, then verifies provenance/imports/checksums and
  runs the package-contained self-test with developer tools absent from PATH.
- Added schema-one JSON evidence for exact archive/binary hashes, build record,
  imports, Windows/process details and success/failure. It explicitly records
  `clean_machine_qualified: false`; hosted/local PATH isolation is not a VM test.
- Added a corrupted-ZIP regression. A copied archive with one altered byte is
  rejected before application execution and produces an accurate failure report.
- Validation: both success and failure paths passed locally against the retained
  final artifact. CI execution remains pending. The compiler/application bytes
  are unchanged, so the existing final ZIP hashes remain valid.

## 2026-10-14: Finish local implementation and pin the final handoff

- Final review reproduced the runtime payload file-count budget allowing a
  flat directory beyond its intended bound. Added a focused failing regression
  and enforced the budget before each file insertion.
- Final validation: 367 unit tests, 48 CLI tests, one example test, strict
  Clippy, formatting and optimized compilation passed. Rebuilt final artifacts
  from this compiler rather than reusing the preceding qualification copies.
- `target/toolchain/final/sovra-windows.zip` passed exact-package restricted-PATH
  installation/self-tests. The public-command Task Manager artifact at
  `target/native-task-manager/final/sovra-task-manager.zip` passed checksum,
  provenance/import verification, packaged self-test and 18 extracted-binary
  parity cases. Both matching SHA-256 sidecars are retained.
- Added `V1_IMPLEMENTATION_HANDOFF.md` with final hashes, implementation scope,
  local evidence and the remaining hosted/MSRV/MSVC/clean VM publication gates.
  Implementation is complete for this native CLI slice; release qualification
  remains incomplete. Existing JavaScript, interpreter and GUI baselines remain.

## 2026-10-14: Qualify optimized public-command artifacts locally

- Added a compiler selector to installed native acceptance and ran it against
  `target/release/svr.exe`. Template, Task Manager and local-package builds,
  failure isolation and compiler/source-independent launches passed; Task
  Manager passed all 18 parity cases. Archive/install harness operations now
  have their own two-minute deadline after an initial 30-second packaging timeout.
- Native Task Manager packaging now invokes the approved public command instead
  of the internal example. It records compiler version/hash, source hash, method
  and architecture in `build.json`; extraction validates that provenance along
  with checksum/imports and the packaged self-test. Exact extracted executable
  passed all 18 parity cases locally.
- Retained Task Manager artifact at
  `target/native-task-manager/public-cli-qualified/sovra-task-manager.zip` and
  optimized toolchain at `target/toolchain/optimized-qualified/sovra-windows.zip`,
  each with SHA-256 sidecar. The optimized toolchain's package-contained
  installation self-test passed with restricted PATH.
- CI now uses the release compiler for installed native acceptance and retains
  separate internal-builder failure checks. Updated VM/artifact documentation.
- Local evidence is Windows GNU x86_64. Hosted CI/MSVC, minimum Rust and clean
  compatible Windows VM qualification remain pending. Neither ZIP is a published
  or fully qualified release. Next: collect those host/VM results for exact bytes.

## 2026-10-14: Implement approved public native executable builds

- Recorded user approval of G18 implementation contract and implemented
  `svr build --emit exe --output PATH SOURCE_OR_PACKAGE`. Native builds require
  explicit output and preserve existing IR/JS stdout behavior. Windows output
  requires `.exe`; usage errors return 2 and compilation/linking failures 1.
- Added a Rust-owned native linking module. It validates checked image/entry,
  discovers installed runtime source without checkout fallback, checks complete
  payload hashes/file list/version, links offline in owned staging, publishes
  with an atomic no-overwrite hard link and cleans staging. SHA-256 validation
  has standard vectors including multi-block padding and million-byte input.
- Added an installed-toolchain acceptance script covering missing/damaged/extra/
  version-mismatched payloads, missing Cargo, invalid source/options, existing
  output preservation, and template/Task Manager/local-package executable builds.
  The executables run after installed compiler, payload and source trees are
  deleted; Task Manager then passes all 18 parity cases.
- That acceptance exposed and fixed the installer's omitted runtime copy and
  Windows verbatim path incompatibilities with Cargo/GNU linking. Added path
  normalization regression coverage. General native runtime/package suites
  now exercise the public CLI on all host CI platforms.
- Validation: 366 unit tests, 48 CLI tests, one example test, all nine dogfood
  slices, 22 public native runtime cases/all 14 builtins, public package linking,
  installed native acceptance/18 Task Manager cases, formatting and strict
  Clippy passed locally. Added native build course/spec/reference/status updates.
- Limitations: host-only linking, developer Rust/Cargo/linker requirements,
  source-based runtime payload and hard-link-capable destination filesystem.
  Clean compatible Windows VM, hosted platform/MSRV results and exact optimized
  release artifact qualification remain pending. No language semantics changed.
- Next: qualify the optimized installed artifact and public native output on
  supported hosts, then collect the user's clean Windows VM evidence.

## 2026-10-14: Populate the Windows toolchain with native linking source

- Added an owned-stage payload builder that snapshots trusted Rust source,
  Cargo manifest/lock, native builder and console template, with a complete
  SHA-256 file manifest. Existing destinations are refused. The Windows package
  now includes this version-matched snapshot and installer required-file checks.
- Added payload isolation coverage: hashes and file lists, overwrite refusal,
  relocation outside the checkout, offline Cargo bootstrap/linking, deletion of
  runtime/source/build trees, and all 18 native Task Manager parity cases.
- Validation: the relocated Windows build and parity suite passed. A new local
  toolchain ZIP containing the debug compiler installed and passed its existing
  restricted-PATH template/local-package/Task Manager checks. This does not
  qualify an optimized release artifact or a clean Windows VM.
- Prepared proposed G18 implementation contract for public native-build syntax, required output,
  no-overwrite publication, payload discovery and host-only target scope.
  Public implementation awaits the AGENTS.md compatibility approval; internal
  payload work uses accepted G18 implementation contract and changes no language semantics.
- Next: approve G18 implementation contract, implement the installed native command with failure
  isolation tests, then qualify exact release artifacts on supported hosts.

## 2026-10-14: Cover the complete current builtin registry in native execution

- Expanded general native conformance from 12 to 22 cases. The fixture now
  exercises all 14 registered builtins and the bare print alias, strict integer
  parsing, splitting, line uniqueness, terminal escaping, process arguments,
  EOF/CRLF input, exact/oversized stdin, malformed stdin and invalid exit status.
  Array copy isolation, nominal equality, loop output, short-circuit side
  effects and negative-zero text also have explicit expected outcomes.
- Added a registry/fixture coverage guard and the native capability matrix,
  separating implemented language/runtime evidence from missing public native
  builds, runtime packaging, locks, test/format commands and editor tooling.
- Validation: source check and all 22 cases passed through a real standalone
  Windows executable after its generated source/build tree was removed.
  No semantics changed. Hosted results and clean Windows VM remain pending.
- Next: propose the public native build/output/target contract and installed
  runtime payload before implementing them under AGENTS.md approval rules.

## 2026-10-14: Verify standalone runtime failures and file boundaries

- Added `tests/fixtures/native-runtime.svr` and a native conformance runner
  using existing general language/stdlib operations. One executable exercises
  12 cases after its generated source copy and Cargo project are deleted.
- Verified overflow with retained output, division by zero, invalid indexing,
  call-depth limits, exit code 125, missing/invalid UTF-8 reads, exact 16 MiB
  reads, oversized rejection, failed-write preservation and replacement bytes.
  The native executable matches interpreter stdout, stderr, status and files
  with restricted PATH; explicit expected outcomes prevent shared failures
  from being counted as parity success.
- Validation: source checking, the real Windows native build, all 12 runtime
  cases and JavaScript harness syntax passed. Added all-platform CI coverage.
  No compiler or semantic changes were required. Hosted results and clean VM
  deployment remain pending.
- Next: qualify the exact artifacts and supported hosts, retaining the existing
  toolchain and native proof deployment gates.

## 2026-10-14: Prove general local packages in standalone executables

- Added `scripts/test-native-packages.mjs`, building the existing local-package
  consumer outside the repository. Its exported nominal record, qualified type
  signature, private helper call and Float widening match interpreter output.
- The test copies only the executable, deletes package sources and the Cargo
  project, and launches with restricted PATH from two working directories.
  It also exercises inherited `CARGO_TARGET_DIR` and a package path with spaces.
  Added this proof to all three host-platform CI jobs.
- Validation: the real Windows native build and both source-independent
  launches passed; script syntax and Git whitespace checks passed. No compiler
  special cases or language-contract changes were needed.
- Local Unicode copying initially failed in the Node harness before Sovra ran;
  Unicode path qualification remains separate from this space-path test.
  Hosted Linux/macOS/Windows results and clean VM qualification remain pending.
- Next: extend general native conformance to runtime failures and bounded I/O,
  then collect exact-artifact deployment evidence.

## 2026-10-14: Audit the working codebase and isolate native Cargo output

- Reproduced a real Task Manager native build failing after a successful link
  when inherited `CARGO_TARGET_DIR` redirected its executable. The nested build
  now passes an explicit staging target directory. The default parity runner
  retains this environment regression; Linux/macOS CI now run native parity
  alongside the existing Windows exact-artifact checks.
- Updated the front README, architecture overview, changelog, full-status
  checkpoint and native architecture plan to reflect current implementation.
  Corrected the superseded full-platform/registry v1 requirement in the changelog.
- Validation: 362 unit tests, 47 CLI tests, one example test, all nine dogfood
  slices, 18 native Task Manager cases under redirected Cargo output, runtime
  matrix/131 Float values, process input, text files/decoding, Task Manager
  persistence/GUI, File Manager, Notes, HTTP, GUI bridge and UI prototype passed
  locally. Formatting, strict Clippy and archive member-safety tests passed.
- Hosted Linux/macOS native checks and clean Windows VM qualification remain
  external evidence to collect. Native public build syntax and target selection
  remain separate decisions; this update does not change language semantics.

## 2026-10-14: Reject unusable standalone programs before linking

- Reproduced the internal native builder reaching Cargo for a checked source
  containing only a helper function. It now requires a parameterless `main`
  and decodes its generated image before reserving staging or linking.
- Expanded the subprocess failure test to verify a missing entry fails with
  the entry diagnostic and creates neither output nor staging directories.
- Validation: failure-isolation regression, native-builder unit test, all 18
  native Task Manager parity cases, formatting and strict Clippy passed locally.
  Clean Windows VM qualification remains for the user; public native build
  syntax remains a separate decision.
- Next: extend standalone application conformance beyond Task Manager and
  continue exact-artifact deployment qualification.

## 2026-10-13: Validate standalone IR calls before execution

- Reproduced a private native image with an unknown call target loading
  successfully. The decoder now resolves each call against the standard
  library and linked program functions and rejects wrong argument counts.
  The bare `print` compatibility alias remains valid.
- Validation: 362 unit tests, 47 CLI tests, one example test, strict Clippy,
  and 18 native Task Manager parity cases passed locally. The user's clean
  Windows VM qualification remains outstanding.
- Next: continue internal native runner hardening and deployment checks;
  retain the existing interpreter and JavaScript backend.

## 2026-10-13: Exercise interactive native Task Manager behavior

- Expanded standalone/interpreter parity from 11 to 18 cases. The new cases
  cover interactive stdin, persistent state across processes, clean EOF,
  mid-command EOF, terminal-control title rejection, legacy-file read without
  mutation and migration on write.
- The extracted Windows GNU proof passed all 18 cases with matching stdout,
  stderr, exit status and state bytes. Hosted Windows CI and the user's later
  clean VM test remain separate qualification gates.

## 2026-10-13: Keep failed native builds out of the requested output

- Reproduced `native_builder` accepting an existing directory and writing a
  generated Cargo project into it. It now refuses existing output, reserves a
  sibling staging directory, builds there and moves into place only after a
  successful link. Failed builds clean their owned staging directory.
- Added a Rust reservation regression and a Windows CI failure-path test for
  existing output and missing Cargo. Local tests confirmed both failures leave
  the requested output untouched; the full 11-case native Task Manager parity
  runner passed after the staging change. This remains an internal N1 tool.

## 2026-10-13: Retain an exact native Task Manager proof artifact

- Added a Windows artifact builder for the approved internal checked-IR proof.
  It packages `task-manager.exe`, binary and ZIP checksums, a direct PE import
  record, README and a PowerShell self-test. The extraction test checks the
  ZIP and import record and runs the packaged self-test; the 11-case parity
  runner can target the extracted executable directly.
- Added a hosted Windows CI artifact upload and a clean-VM procedure for the
  user to run later. A local Windows GNU artifact passed extraction, self-test
  and all 11 interpreter parity cases. This is still a partial N1 proof, not
  a public native build interface or clean-machine deployment qualification.

## 2026-10-13: Automate standalone Task Manager parity

- Added `scripts/test-native-task-manager.mjs` to build the approved internal
  checked-IR executable proof and compare 11 operations with `svr run`:
  add/list/complete/delete, duplicate rejection, malformed state and a missing
  parent write failure. It compares stdout, stderr, exit status and state bytes
  after each case; the proof runs with restricted PATH on Windows.
- Added the parity runner to hosted Windows CI. It passed locally on the Windows
  GNU host. This does not replace the user's later clean Windows VM test or
  establish a public native build command.

## 2026-10-13: Validate standalone IR instruction payloads at load time

- Added a regression showing the private image decoder accepted an unknown
  binary operator, zero array-widening depth and duplicate record fields. It
  now rejects these before the standalone runner executes; valid runtime binary
  operators retain image round trips.
- Validation: 360 Rust unit tests, 47 CLI tests, formatting and strict Clippy
  passed. Rebuilt the internal Task Manager executable and ran add/list/
  complete/delete through its embedded image locally.
- This is internal N1 image validation, not a language or public CLI change.
  The user will perform clean-machine Windows deployment testing later.

## 2026-10-13: Keep standalone IR encoder within decoder limits

- Reproduced a private native-image bug: `encode` accepted an overlong string
  or count that `decode` rejected. Added a focused regression, then made the
  encoder enforce the decoder's item cap and 32 MiB image bound.
- This hardens the approved N1 internal proof without changing `.svr` syntax,
  runtime semantics or public build commands. Next: continue native executable
  parity and exact-artifact qualification; clean Windows VM testing remains
  available to the user later.

## 2026-10-13: Check extracted Windows toolchain files before installation

- The package builder now emits `integrity.json` with SHA-256 hashes for every
  staged file. The installer checks the complete file list and hashes before
  copying; the artifact test modifies the console template and verifies that
  installation fails without creating a prefix.
- A freshly built ZIP passed its checksum, package integrity, restricted-PATH
  install, project and Task Manager tests locally. The in-ZIP manifest detects
  changes after extraction; it is not a signature or a substitute for checking
  the downloaded ZIP checksum. Clean-machine qualification remains open.

## 2026-10-13: Verify project creation from the Cargo source archive

- Extended the isolated offline source-package verifier to require the
  installed `svr` to create, check and run a console project, compare its
  embedded source with the packaged template, and reject overwriting it.
- `cargo package --locked --allow-dirty` compiled the packaged source, and the
  isolated offline install verifier passed project creation, Task Manager
  persistence, browser GUI and reusable bridge. This is local artifact evidence;
  hosted CI and clean-machine Windows qualification remain open.

## 2026-10-13: Implement project creation in the compiler toolchain

- Implemented the approved G05 implementation contract contract in Rust: `svr new <path>` embeds
  the console template, validates the project name, and refuses existing paths.
  The packaged PowerShell creator now delegates to this command.
- Added CLI and unit coverage and updated the package-contained self-test to
  create and execute a project through installed `svr.exe`. Compiler source
  remains in `src/`; `toolchain/` contains the packaging assets assembled with
  the compiled executable. Clean Windows installation remains an open gate.

## 2026-10-13: Prepare clean Windows and project-creation decisions

- Local host has no Windows Sandbox/VM command available; optional-feature
  inspection requires elevation. Added a clean-image artifact procedure with
  checksum, install, fresh-shell self-test and evidence requirements, without
  claiming the test has run.
- Drafted G05 implementation contract with a concrete public `svr new <path>` contract based on
  the working PowerShell creator. Implementation is intentionally paused under
  AGENTS.md's public compatibility-decision rule; `svr init` remains planned.

## 2026-10-13: Bundle and exercise Task Manager in Windows toolchain

- The Windows ZIP now includes the Task Manager CLI source as a sample copied
  unchanged from `dogfood/01-task-manager/main.svr`. The package-contained
  self-test checks and executes add/list/complete/delete across processes from
  a temporary copy, so clean-machine testers need no repository checkout.
- Artifact tests compare the bundled source hash with the dogfood source and
  retain the external copied-source check. The local ZIP passed checksum,
  import, installation and restricted-PATH behavior checks. The GUI remains
  Node-hosted and outside this compiler toolchain package.

## 2026-10-13: Record Windows compiler DLL imports

- Added a dependency-free PowerShell PE import inspector with bounds and
  malformed-file checks. Windows toolchain builds record `svr.exe` architecture
  and direct DLL imports in `imports.json`; extracted-artifact tests recompute
  and compare the list. The local x86_64 GNU compiler imports Windows API
  and `msvcrt.dll` directly. The standalone Task Manager proof was inspected
  separately; its direct list also includes `USERENV.dll` and `WS2_32.dll`.
- This audit does not resolve transitive/dynamic dependencies or prove a
  minimum Windows version. Clean-machine testing and target/CRT policy remain.

## 2026-10-13: Harden Windows installer and project-directory execution

- Confirmed a generated console project runs through `svr run <directory>`.
  The installed self-test now checks this path in addition to the full source
  file check/run. The user guide shows the directory invocation.
- Installer now preflights required package files, rejects package/install
  path overlap, stages files beside the destination and moves the complete
  tree into place. Negative package tests reject missing files before a prefix
  exists and reject nested destinations. Existing-prefix refusal remains.
- Rebuilt a local ZIP and passed its checksum, restricted-PATH installation,
  template/local-package self-test and independent Task Manager checks.
  Clean Windows VM evidence and upgrade/uninstall design remain open.

## 2026-10-13: Complete toolchain package layout audit

- Fixed the Windows ZIP's flattened documentation layout by bundling the docs
  and examples trees with their original paths. The installed self-test now
  checks/runs the bundled local dependency example and owns the template's
  manifest/overwrite checks; the CI-only child keeps the independent Task
  Manager check without duplicating template behavior.
- Updated roadmap and version-one gates to reflect approved G18 implementation contract and the
  current installer proof. Four development-doc links still point to source or
  dogfood files outside the binary toolchain; the package README says so.
  No tracked application or historical design decision was safely obsolete, so none was
  deleted. Rebuilt ZIP and reran installer acceptance locally.

## 2026-10-13: Package-contained Windows installation self-test

- Added `verify-install.ps1` to the Windows toolchain ZIP and installed tree.
  It resolves `svr.exe` from PATH and creates/checks/runs a temporary template
  project without repository scripts, Rust or Node. The existing artifact test
  invokes it in a fresh restricted-PATH PowerShell process, then continues to
  exercise the separately copied Task Manager source.
- Built a new local ZIP and passed its checksum, installation, self-test and
  Task Manager checks. Clean compatible Windows VM acceptance is still open.

## 2026-10-12: Test downloaded Windows toolchain artifact in CI

- Added a separate Windows CI job that downloads the uploaded toolchain ZIP
  and checksum, then runs checksum, install, project and independent Task
  Manager checks from those exact bytes. The job does not set up Rust or Node;
  the child test process restricts PATH. Hosted runner execution is pending,
  and this does not replace the clean-machine acceptance test.

## 2026-10-12: Reject damaged toolchain packages and accidental reinstalls

- Extended the Windows toolchain test with negative acceptance cases. A
  one-byte-corrupted ZIP must fail checksum verification before extraction;
  reinstalling to an existing prefix must fail and preserve the compiler bytes.
  The extracted package still passes the restricted-PATH template and Task
  Manager tests. No compiler or language contract changed.

## 2026-10-12: Refresh repository front page

- Replaced the root README's speculative Fielddesk showcase with the current
  implemented compiler/toolchain, Task Manager, Windows installation and nine
  dogfood slices. Labeled reserved commands and native executable proof
  accurately; linked release gates and limitations. Verified every README
  local link resolves and no Fielddesk reference remains on the front page.

## 2026-10-12: Installed toolchain exercises independent Task Manager source

- Strengthened the Windows package test to verify ZIP SHA-256, extract and
  install it, then launch a fresh PowerShell process with Node, Cargo and Rust
  absent from PATH. The child resolves installed `svr.exe`, creates/checks/runs
  a template project, and checks/adds/lists/completes/deletes the copied Task
  Manager source from outside this repository. Existing-project overwrite is
  rejected. The local test passed.
- This is stronger than the previous same-process smoke test, but it is still
  the developer machine; a clean Windows VM and binary import audit remain.

## 2026-10-12: First installable Windows developer toolchain slice

- Audited the compiler, `svr` command status, runtime, Node backend, built-in
  stdlib, local package linker, existing candidate archive and UI boundary.
  Recorded capability states and D1-D6 milestones in
  `docs/architecture/WINDOWS_TOOLCHAIN.md`.
- Added a staged Windows ZIP with `svr.exe`, PowerShell installer/PATH setup,
  project creator, template, docs, licenses and checksum. No reserved `svr`
  command or language semantics changed. CI now tests installation and
  create/check/run on Windows.
- Local validation: release binary built; package staged and zipped; isolated
  install test resolved installed `svr.exe` from PATH, created an external
  project, checked and ran it successfully. Clean-machine installation and
  standalone application deployment remain unproven.

## 2026-10-12: First standalone Task Manager executable proof

- User approved G18 implementation contract's N1 direction. Added a private, versioned and
  bounded IR image codec, plus an internal Cargo example that compiles checked
  source or local packages and links an executable with the existing Rust
  `ProcessHost`. No public CLI or language semantics changed.
- Built `dogfood/01-task-manager/main.svr` into a Windows `.exe`. Compared
  independent add/list/complete/delete launches with `svr run`; output, exit
  status and persistent state bytes matched. Malformed state and missing-parent
  write errors also matched. Added codec round-trip and corrupt
  image tests. `cargo test --all-targets`, strict Clippy and formatting passed.
- Remaining: clean Windows VM without Node/Rust/`svr`, binary import audit,
  broader failure parity, artifact packaging, and a separately
  approved public build interface. The GUI remains Node-hosted.

## 2026-10-12: Node-free application execution proposal

- Inspected the compiler pipeline, IR, Rust interpreter/ProcessHost, Node JS
  backend, Task Manager CLI/browser GUI, UI architecture and release pipeline.
  The current `svr` executable is native, but an installed Task Manager still
  needs `svr`; its browser GUI also needs Node. No standalone application
  emitter or native UI host exists.
- Added `docs/architecture/NODE_FREE_APPLICATIONS.md` and proposed G18 implementation contract.
  The recommended first proof compiles checked IR into a standalone Windows
  executable linked with the existing Rust runtime. This is a native artifact
  containing an interpreter, not direct native code generation. Cranelift,
  LLVM, desktop renderers and Wasm remain evaluated later stages.
- Validation: documentation-only change; no compiler/API/test behavior changed.
  Next: obtain approval of the N1 direction, then specify the private IR image,
  resource bounds, build command and Windows target/CRT contract before coding.

## 2026-10-12: Sovra Notes, Budget and HTTP Server dogfood

- Added Sovra Notes first: an importable local library exposes validated
  nominal note records, encoding/parsing and complete store validation; the CLI persists list/get/put/
  delete operations in a bounded versioned UTF-8 file. A separate two-engine
  test covers persistence, update, Unicode, deletion and corrupt-file
  preservation. Concurrent writers remain unsupported.
- Added Sovra Budget next: an importable local library evaluates bounded
  whole-unit plans and returns explicit invalid results. The CLI reports
  spending, balance and truncated utilization, with success/error cases in
  the shared dogfood suite. No new numeric semantics were introduced.
- Added Sovra HTTP Server last: a private reusable Node loopback adapter
  receives bounded requests, invokes the actual Sovra package for routing,
  and sends its validated response. A two-engine test sends independent HTTP
  requests for successful routes, Unicode echo, misses and bad request bodies,
  then runs a second unrelated Sovra handler through the same adapter.
  This is a Node-hosted slice, not a native Sovra socket runtime or a public
  HTTP protocol decision.
- The dogfood runner now requires every post-original-six application to
  declare an existing reusable local package or host adapter and a contract.
  Each new app's README documents how future apps can use it. CI runs the
  Notes and HTTP behavioral tests alongside the shared suite.
- Validation: shared dogfood source/IR/JavaScript/interpreter tests passed for
  all nine registered apps and 33 scenarios with local debug and optimized
  compilers. Notes and HTTP standalone tests passed in both engines against
  debug and optimized compilers after the Notes store-validation extraction;
  the HTTP adapter reuse fixture passed in both engines with debug and
  optimized compilers.
  Whitespace checks passed. Hosted results remain pending.

## 2026-10-12: Expand dogfood to six executable applications

- Added unnumbered Invoice and Log Report CLIs using existing typed records,
  argument parsing, UTF-8 input, text splitting, bounded arithmetic and exit
  status. Each has reviewed success and failure transcripts. They do not reuse
  Task Manager or File Processor application logic and require no compiler
  special case or public language decision.
- Registered both in the shared source/IR/interpreter/JavaScript dogfood suite.
  Registered the existing File Manager program as a sixth suite app with an
  empty-view and file-preview case; its separate browser test continues to
  cover interactive file actions. The established numbered 01–07 roadmap is
  unchanged.
- Validation: all six apps and 22 reviewed scenarios passed in both engines
  with the locally built debug and optimized compilers. The File Manager browser
  regression and whitespace checks also passed. No compiler or public API changed.

## 2026-10-12: Exercise File Manager empty and stale listings

- Extended the browser dogfood runner to start with an empty workspace, verify
  the Sovra-emitted empty state and Create action, then populate files while
  the same host is running. An old snapshot now also exercises Preview/Copy
  after its source file disappears; both requests are rejected and the failed
  Copy does not create a destination.
- Validation: debug and optimized local compiler runs passed in interpreter
  and generated JavaScript modes. The shared UI prototype, Node syntax and
  whitespace checks passed. CI is configured to run this runner on Linux,
  Windows and macOS; hosted results for this revision remain unobserved.
- Remaining scope: trusted-workspace races and host-owned directory listing
  remain documented. G13 implementation contract still gates general directory/move/delete APIs.

## 2026-10-12: Clarify file dogfood applications and Package Consumer status

- Documented that `02-file-processor` is the numbered CLI text transformation
  application, while the unnumbered `file-manager` is the local browser UI
  prototype. Both exercise different behavior and should remain separate.
- Confirmed `05-package-consumer` already has a runnable direct-local-dependency
  slice with two registered dogfood scenarios. Registry publication and install
  remain outside that verified slice; no code or milestone number changed.

## 2026-10-12: Create empty File Manager text files through Sovra

- Added a private Create control to the Sovra-emitted File Manager view and a
  `create` branch using the already approved `std::write_text` operation. The
  Node adapter validates a single file name and rejects existing names before
  passing the selected workspace path to Sovra.
- Browser regressions cover successful empty-file creation, duplicate-name
  rejection, traversal rejection and unchanged existing content in both
  execution engines. The host check is not exclusive against concurrent
  writers, so the trusted-workspace limitation remains explicit.
- Validation: source checking and debug/optimized browser tests passed in both
  engines; private UI prototype, Node syntax and whitespace checks passed. No public
  filesystem API, syntax or semantics changed; G13 implementation contract remains proposed.

## 2026-10-12: Show empty File Manager previews

- Fixed the browser adapter's empty-file preview: an empty string is valid file
  content, while `null` now means there is no active preview. Successful empty
  previews display an empty Preview panel instead of disappearing.
- Extended the browser regression with an empty UTF-8 file and non-ASCII file
  name; the existing content fixture already exercised non-ASCII text. Debug and optimized
  local compilers passed the File Manager browser test in interpreter and
  generated JavaScript modes. Node syntax checking also passed. No public
  language or filesystem semantics changed.

## 2026-10-12: Paginate the File Manager view

- Replaced the 80-file workspace error with 80-file pages. Sovra emits page
  number and navigation controls; Node slices the host directory listing and
  retains each page's file names with the corresponding form token.
- Preview and Copy return to their originating page. Browser regression covers
  page navigation and operations on a second-page file in interpreter and
  generated JavaScript modes, including the old snapshot mapping behavior.
- Validation: File Manager browser test passed in both engines, and the source
  passed `svr check`. The host still materializes and sorts the full directory;
  directory enumeration and move/delete remain outside Sovra pending G13 implementation contract.

## 2026-10-12: Move File Manager controls into Sovra

- Reused the Task Manager's private `SVR-UI-1` decoder/renderer for the File
  Manager. `main.svr` now emits heading, file labels and Preview/Copy controls
  from host-supplied directory names. Node retains directory enumeration,
  path validation, CSRF and HTML rendering as adapter responsibilities.
- Bound the view to 80 files and 32 live per-page listing snapshots. Each form
  token resolves against the listing it was rendered from, so a newly inserted
  file cannot redirect an old index-based action. The browser regression covers
  this alongside cross-engine Preview/Copy behavior and malformed requests.
- Local browser tests, Sovra source checking and Node syntax checks pass.
  The private protocol still lacks navigation and a public lifecycle contract;
  design decisions 0023 and 0024 remain proposed.

## 2026-10-12: Local File Manager browser foundation

- Rebuilt the current optimized compiler and passed Task Manager GUI, private
  Sovra UI component and persistence checks against it in both engines. A fresh
  local Windows GNU candidate archive passed extraction, checksum, compiler,
  Task Manager persistence, browser GUI, bridge and PATH verification. Hosted
  exact-artifact qualification remains open, so version-one release is not
  marked ready. A current `cargo package --locked --allow-dirty` build passed
  and the source package passed isolated offline installation with Task Manager
  persistence, browser GUI and reusable bridge checks.
- Added an unnumbered File Manager browser prototype without changing the
  established 01–07 dogfood order. Node enumerates regular entries in a
  required trusted workspace; `dogfood/file-manager/main.svr` performs bounded
  UTF-8 Preview and Copy through the approved general text APIs. Browser tests
  pass in interpreter and generated JavaScript modes, covering Unicode, HTML
  escaping, invalid UTF-8, oversized previews, path checks and CSRF token.
  CI runs the test. No compiler syntax or semantics changed.
- Directory enumeration and file lifecycle operations remain host-side or
  unavailable. G13 implementation contract proposes the general Sovra API decisions needed for
  full browsing, move and delete. Next: review those contracts, then extend
  the File Manager through the same cross-engine dogfood process.

## 2026-10-12: Move private UI add/delete and notices into Sovra

- Extended the private view renderer with a validated single-line input node
  and a generic accessible status notice. The Task Manager now emits its Add
  form and Delete buttons from `ui-view`; `ui-event` applies Add, Complete and
  Delete through existing Sovra business functions and stable task IDs.
- Browser regressions first failed on the missing Add form. After the change,
  both engines pass Add, duplicate-title rejection, Delete, stale Complete and
  forged-value rejection, including HTML escaping of a title entered through
  `/ui`. Dogfood and Task Manager persistence suites pass in both engines;
  Node syntax and `git diff --check` pass. The normal `/` interface remains
  unchanged.
- No compiler semantics or public UI contract changed. The `/ui` prototype is
  still bounded to 64 KiB and 256 nodes; exact candidate qualification and
  G04 implementation contract public API review remain next.

## 2026-10-12: First Sovra-owned UI component and Task Manager route

- Added a private, versioned heading/text/button view stream and reusable Node
  decoder/HTML renderer with size, node and action validation. A standalone
  Sovra fixture renders and responds to a loopback browser event in both the
  interpreter and generated JavaScript; malformed view cases are rejected.
- Added Task Manager `ui-view` and `ui-event` commands using existing Sovra
  business functions. The `/ui` route renders Sovra-selected task rows and
  Complete buttons. Its browser test completes a task, confirms persisted state
  in the existing GUI, and rejects a stale repeated action in both engines.
- CI now exercises the prototype. Candidate packaging includes the renderer
  required by the server and the unrelated fixture; extracted-candidate checks
  exercise their view/event output. Source-package checks require the fixture
  and renderer. The existing `/` interface and CLI remain available. The private
  UI route is bounded to 64 KiB and 256 nodes and has no add/delete controls.
  Public component/protocol decisions remain proposed in G04 implementation contract.
- Next: qualify the candidate archive on hosted platforms, then expand generic
  nodes and move Task Manager add/delete and notices into Sovra views/events.

## 2026-10-11: Plan a unified Sovra UI boundary

- Inspected the compiler's typed subset, Node-oriented JavaScript backend,
  executable package imports, interpreter and Task Manager browser bridge.
- Added `docs/architecture/SOVRA_UI.md` and proposed G04 implementation contract. The plan keeps
  Sovra responsible for component views, events and domain rules, with renderer
  and platform capabilities behind a versioned host boundary. It names a
  private Task Manager web prototype and conformance tests before a public API.
- No compiler, runtime or language behavior changed for this design. Public
  UI protocol, lifecycle, async/callback and native/browser target decisions
  remain unapproved. Next: implement the private fixture and generic web
  renderer using the existing process bridge, then review the public contract.

## 2026-10-11: Decode GUI form requests after assembling bytes

- A regression request split the UTF-8 bytes of an emoji across HTTP chunks.
  The Node GUI host previously decoded each chunk separately, silently saving
  replacement characters in the task title. The focused test failed before
  the fix and passes afterward in interpreter and generated-JavaScript modes.
- Assemble form-body bytes under the existing 64 KiB limit, then decode UTF-8
  once. Reject malformed UTF-8 with HTTP 400 before invoking Sovra; a test
  confirms the task file remains unchanged. The reusable GUI bridge test and
  Node syntax checks pass. The request limit now applies to bytes, as intended.
- Next: exact-commit hosted Windows MSVC CI and downloaded-artifact release
  qualification remain pending.

## 2026-10-11: Preserve compiler depth on Windows MSVC

- Hosted CI for commit `8455727` passed Linux, macOS and the Rust 1.74 job,
  but its Windows MSVC depth probe reproduced a process stack overflow at
  supported structural depths 127 and 128. The existing
  `scripts/probe-compiler-depth.mjs --assert-limits` is the regression test;
  depth 129 and above still correctly report E2007.
- Run the Windows CLI on a worker thread with a 16 MiB reserved stack. This
  changes the CLI process stack only; it preserves the 128 nesting limit and
  compiler APIs. Worker creation failure exits nonzero and worker panics
  propagate. Library callers on unusually small stacks still need to provide
  sufficient stack space.
- Windows MSVC `cargo check --locked --all-targets` passed. Local Windows GNU
  validation passed: 354 unit and 46 CLI tests, strict Clippy, formatting and
  the depth probe. The MSVC runtime fix still needs an exact-commit hosted CI
  rerun; a local MSVC executable could not be linked in this environment.
- Next: rerun Windows hosted CI and qualify the resulting downloadable artifact
  before changing the version-one release gate to passed.

## 2026-10-11: Move Task Manager GUI view data into Sovra

- Added a private `gui-list` command that emits a versioned row stream from
  the Sovra Task Manager after it decodes and validates the state file. The
  Node browser host now renders that stream and no longer opens or parses the
  application's private storage format.
- Preserved exact titles containing pipes, trailing spaces and Unicode line
  separators. Legacy titles with terminal controls display as printable text
  and are CLI-only in the GUI, avoiding browser form normalization of raw
  control characters. A corrupt state file remains untouched and yields an
  error page.
- GUI tests pass through generated JavaScript and the interpreter; dogfood
  application and Task Manager persistence tests pass. A fresh optimized
  Windows GNU candidate archive passed its full verifier, and a Cargo source
  package passed isolated offline installation with the GUI and bridge tests.
  The view stream is internal pending a reviewed general protocol contract
  and hosted downloaded-artifact qualification.

## 2026-10-11: Extract a reusable Sovra GUI execution bridge

- Moved compiler invocation, generated-JavaScript temporary-file management,
  subprocess execution and cleanup from the Task Manager server into
  `dogfood/01-task-manager/gui/bridge.mjs`. The browser server still owns HTTP,
  forms and task presentation; no Sovra language or runtime contract changed.
- Tested the module with an unrelated hello-world Sovra program in both
  engines, alongside the Task Manager GUI parity suite. Generated-code tests
  remove a temporary source copy after build and still execute successfully,
  proving the request path uses compiled output. Added the bridge to
  candidate archives and required it in both extracted candidate and Cargo
  source-package verification.
- Next: define a reviewed data protocol for Sovra-owned view models so the
  browser host no longer parses the Task Manager's private state format.

## 2026-10-11: Add a local browser GUI for the Task Manager

- Added a Node 22 local browser front end that builds the Sovra Task Manager
  to JavaScript and executes that generated code for list, add, complete and
  delete; `svr run` remains a selectable comparison engine. It binds
  only to loopback, escapes stored titles in HTML, limits request size and
  validates a per-process form token and request origin.
- Added an end-to-end GUI test for identical persisted task state in the
  generated-JavaScript and interpreter paths, duplicate and control-title
  rejection, HTML escaping, and cross-origin/form-token rejection. Wired it
  into CI and both extracted candidate and source-package verification; the
  candidate bundle includes the GUI script. A local optimized Windows GNU
  candidate passed its extracted verifier, and an isolated offline Cargo
  source-package installation passed its verifier with the GUI check.
- This is a Node-hosted adapter, not a new Sovra HTTP or desktop runtime. The
  existing CLI remains the application authority; external simultaneous edits
  still need the documented single-writer discipline.
- Next: qualify the GUI on hosted platforms and exact downloaded artifacts.

## 2026-10-11: Repair hosted CI MSRV and Windows formatting failures

- Inspected the public CI run for commit `85b3264`: Linux and macOS checks
  passed; the Rust 1.74 job failed because four CLI unit tests compared
  `std::process::ExitCode` values, which do not implement equality there.
  Windows stopped at rustfmt because Git checkout converted Rust source to
  CRLF while the repository requires LF.
- Moved the affected status assertions into executable CLI integration tests,
  which compare subprocess exit status and retain the help-terminator coverage.
  Added `.gitattributes` to keep Rust source LF on Windows checkout.
- Local validation passed: 354 unit and 46 CLI tests with required execution,
  formatting, strict Clippy, and `git diff --check`. The fixes still require a
  new hosted CI run; this local toolchain is newer than Rust 1.74.
- Next: run CI on the committed fix and review all supported-host and minimum
  Rust jobs before advancing candidate publication gates.

## 2026-10-11: Rehearse optimized version-one artifacts locally

- Built the current Windows GNU compiler with `cargo build --locked --release`,
  staged a local candidate tarball with the Task Manager source, checksummed
  it, and passed the extracted-archive verifier. The verifier exercised the
  packaged compiler, generated JavaScript, full Task Manager persistence and
  use from a fresh working directory through `PATH`.
- Created a Cargo source package with `--allow-dirty` for local documentation
  edits. Its checksum and isolated offline installation verifier passed,
  including Task Manager persistence in both engines. These are local rehearsal
  artifacts; neither is a downloaded hosted artifact from the final commit.
- Next: obtain exact-commit Linux, macOS, Windows and Rust 1.74 CI evidence,
  then review the downloaded candidate and source artifacts before publication.

## 2026-10-11: Implement approved terminal-safe Task Manager output

- Implemented approved G13 implementation contract's general `std::escape_terminal` function in
  semantic checking, interpreter execution, and generated JavaScript. It renders
  C0, DEL and C1 controls as printable `\u{XXXX}` text and preserves other text.
- Reproduced raw ESC output with a persistence regression before the fix. The
  Task Manager now rejects new control-bearing titles and escapes untrusted
  titles and error text when printing. Legacy file bytes and exact title lookup
  remain unchanged.
- The Task Manager persistence suite passed in both engines; all executable
  dogfood applications and the runtime matrix passed. The full local Rust suite
  passed (358 unit and 45 CLI tests), as did formatting and strict Clippy.
- Next: qualify exact release artifacts on supported hosts and confirm Rust
  1.74 compatibility before publication.

## 2026-10-11: Proposed Task Manager terminal-control policy

- Audited untrusted application output: a persisted title containing ESC is
  emitted verbatim by `list`, and user-supplied missing titles and unknown
  commands also reach output. The current interpreter reproduced the ESC case.
- Drafted G13 implementation contract for a general `std::escape_terminal` display function and a
  Task Manager policy that rejects new control-bearing titles while rendering
  older stored titles safely. This changes observable input/output behavior, so
  implementation is paused pending the AGENTS.md compatibility decision.
- Archive-verifier hardening and release checks proceeded independently.

## 2026-10-11: Reject archive links before release verification extraction

- Reproduced a candidate-verifier gap with a checksum-correct tar archive
  containing a symlink: member names passed validation and Windows `tar` attempted
  extraction before rejecting the link. Both candidate and Cargo source verifiers
  now inspect member types before unpacking and accept only regular files and
  directories. This also rejects hardlinks and special members.
- Added crafted symlink and hardlink fixtures for both verifiers and wired the
  regression into platform CI and the manual candidate workflow. The four
  malicious cases now fail at the explicit pre-extraction check.
- A normal local Cargo source archive still passed isolated offline installation
  and full Task Manager persistence. A locally staged Windows candidate archive
  passed checksum, extraction, compiler/JavaScript and Task Manager verification.
  The staging used the debug binary to test the verifier; it is not a qualified
  optimized release artifact or hosted workflow result.
- Next: observe the new archive checks on Linux/macOS and the exact candidate
  revision. Keep extracted-artifact qualification separate from publication.

## 2026-10-11: Isolate source-package installation and qualify packaged Task Manager

- The downloaded Cargo source-package verifier inherited the user's `CARGO_HOME`,
  so its offline install could silently depend on local Cargo configuration or
  cached crates. A poisoned ambient Cargo config reproduced this failure before
  the fix. The verifier now gives `cargo install --offline --locked --path` a
  fresh Cargo home and build directory under its temporary workspace.
- The same verifier now runs the full Task Manager persistence suite against the
  compiler installed from the packaged source and the application source
  extracted from that package. This covers both execution engines, corruption,
  failure status, 1,000-task workflows, and the 16 MiB boundary in addition to
  its fresh-state and legacy-migration checks.
- The shared persistence runner now checks Unix `0600` creation and narrowing
  after replacement under a `022` umask. Candidate archives and downloaded
  source packages both use this runner, so hosted Linux/macOS jobs can verify
  G13 implementation contract against the actual distribution artifacts.
- Local Windows validation passed with the poisoned ambient Cargo home: the
  existing `.crate` installed offline into the fresh home, and the installed
  binary passed the full interpreter/JavaScript persistence suite. The Unix
  permission assertions are conditional and remain unexecuted on this host.
- Next: run exact-commit hosted CI and the manual candidate workflow on Linux,
  Windows and macOS, then inspect the downloaded artifacts before publication.

## 2026-10-09: Implement Unix owner-only text-file replacement

- Accepted G13 implementation contract after the user directed the next implementation step. The
  Rust interpreter now requests Unix `0600` mode for each exclusive temporary
  file; generated JavaScript requests the same mode from Node. Existing shared
  files narrow to owner-only mode on a successful replacement.
- Added a cross-engine regression under a `022` umask for new files, replacement
  of a `0600` file, and narrowing of a `0644` file. The Windows run checks the
  existing behavior but cannot execute the conditional Unix mode assertions.
  Windows ACL privacy, symlink paths and simultaneous writers remain limits.
- Local Windows GNU validation passed: formatting, strict Clippy, 353 Rust unit
  tests, 45 CLI tests, text-file parity, Task Manager persistence, and the
  dogfood suite. Windows MSVC `cargo check --locked --all-targets` passed; this
  machine still lacks the linker for an MSVC executable test.
- `cargo package --locked --allow-dirty` passed. An isolated offline install
  from that source archive ran the packaged Task Manager for fresh state and
  legacy migration. This is local source-package evidence, not exact-commit
  hosted artifact qualification.
- Next: run Linux/macOS CI for the Unix permission assertions and qualify the
  exact release commit and candidate artifacts before publishing version one.

## 2026-10-09: Proposed private text-file creation policy

- Audited G13 implementation contract's Rust and Node file replacements. Both currently create
  their temporary file with the host-default mode, so a Unix `0600` task file
  can become `0644` under a `022` umask after a successful edit.
- Drafted G13 implementation contract with an explicit choice: make `std::write_text` create
  owner-only (`0600`) temporary files on Unix in both engines, including
  replacement of previously shared files, or retain the current behavior.
  Windows ACLs, symlink handling and multi-writer safety remain separate limits.
- This changes a public file-I/O compatibility contract. Per AGENTS.md, pause
  runtime/backend implementation until the user approves the policy. Existing
  single-writer and private-directory guidance remains in force.

## 2026-10-09: Local committed-code qualification checkpoint

- Code and release workflow changes are in local commit `23171d5` on `master`;
  only documentation updates remained in the working tree at this checkpoint.
- On Windows GNU Rust 1.98.1, `cargo fmt --all -- --check`, strict Clippy,
  353 unit tests, 45 CLI tests, dogfood and Task Manager persistence passed.
  `cargo check --locked --all-targets` also passed with the installed Windows
  MSVC toolchain. These are local results, not hosted workflow results.
- A local MSVC `cargo build --locked` could not link because `link.exe` is not
  installed in this Windows environment. The preceding MSVC `cargo check`
  succeeded, but executable MSVC behavior still needs the hosted Windows job.
- Rust 1.74 is not installed locally. A remote read failed for lack of Git
  credentials, and the public web view did not expose this exact commit's
  workflow status. Therefore Rust 1.74, Linux/macOS jobs and uploaded candidate
  artifacts remain unverified. No release or tag was created.
- Next: obtain exact-commit hosted CI and manual candidate workflow results,
  inspect downloaded artifacts, then decide any remaining release blockers.

## 2026-10-09: Verify downloaded Cargo source installation

- Added `scripts/verify-source-package.mjs` for the distributed `.crate`. It
  checks a SHA-256 sidecar and archive paths, extracts to a fresh temporary
  directory, installs offline with `cargo install --locked --path` into an
  isolated prefix and build directory, then runs the packaged Task Manager.
- The installed `svr` creates and lists fresh state from an unrelated working
  directory. A legacy `SVR-TASKS-1` file remains untouched on list and migrates
  to `SVR-TASKS-2` on add, preserving task IDs and statuses.
- The manual candidate workflow now uploads the source checksum and runs this
  verifier on the downloaded `.crate` on every candidate host. Local Windows
  `cargo package --locked --allow-dirty` verification and isolated offline
  installation passed. Final-commit hosted evidence is still pending.
- Next: run the exact candidate workflow on the committed revision and review
  Linux, Windows and macOS artifacts. Source install verification is a local
  rehearsal, not proof of fresh-host upgrades or publication readiness.

## 2026-10-09: Reusable candidate archive verification

- Added `scripts/verify-candidate-archive.mjs` and wired the manual release
  workflow to it. The verifier checks the SHA-256 sidecar and archive entry
  paths, extracts outside the repository, checks bundled files and version,
  runs hello-world in the interpreter and generated JavaScript, validates the
  JSON check report, and runs Task Manager persistence in both engines from
  the extracted source directory. It also invokes `svr` through a temporary
  PATH from an unrelated working directory and confirms relative task state
  is created there.
- A locally staged Windows archive with the current optimized binary and
  current Task Manager source passed the verifier, including the expanded
  1,000-task and stale-session cases and portable PATH use. This is local
  rehearsal evidence, not
  proof that the final committed workflow or other hosts pass.
- The manual workflow now downloads each uploaded platform artifact, checks
  its embedded commit/target/version manifest against the running job, and
  reruns the archive verifier on those downloaded bytes. Hosted execution of
  that step remains pending.
- Next: qualify exact-commit hosted artifacts and clean installation/upgrade
  paths; preserve the single-writer/private-directory guidance until a
  reviewed file-permission and transaction contract is available.

## 2026-10-09: Detect stale interactive Task Manager saves

- Reproduced data loss: an interactive session loaded an empty path, a second
  process added a task, and the first session's add overwrote that newer file.
  The two-process regression failed before the fix (first session exited 0 and
  replaced the external task) and passes after it in both engines.
- Interactive mode now refreshes the file before each command and remembers
  the exact bytes and existence state. Before a state-changing save it rereads
  the path and rejects any intervening creation, removal or byte change with
  status 1, leaving the external file intact. Regressions cover changes to an
  existing file and a fresh `list` after another process adds a task.
- This is stale-session detection, not atomic multi-writer safety. G13 implementation contract has
  no lock or conditional replacement; two simultaneous processes can still
  pass the comparison and race at rename. Document a single-writer contract
  for v1; a stronger general file transaction API needs separate approval.
- Audit also found that replacement uses new-file permissions and may replace a
  symlink path rather than its target. Task Manager guidance now asks for a
  regular path in a private directory. A cross-engine permission-preservation
  contract needs a separate design decision before claiming stronger privacy behavior.
- Next: verify updated dogfood and persistence suites, then continue exact
  release-artifact and supported-host qualification.

## 2026-10-09: Larger persisted-state and ID-boundary qualification

- Expanded the Task Manager persistence runner from 200 to 1,000 active tasks.
  It now checks restart, add, complete and delete at that size; duplicate titles
  and IDs appended near the end remain invalid without changing the file.
- Exercised the maximum signed-64-bit next-ID boundary. Add reports
  `error: task ID exhausted` with status 1 and preserves the file, while an
  existing high-ID task can still be completed. No language semantics changed.
- Both engines passed the expanded suite with the local debug compiler. A local
  tar archive containing the current optimized Windows binary and Task Manager
  source was checksummed, extracted outside the repository, and passed the same
  interpreter and JavaScript suite. This validates local artifact behavior,
  not the hosted workflow or final committed candidate.
- Next: finish exact-commit Windows/Linux/macOS and Rust 1.74 checks, then run
  the manual candidate workflow and inspect its uploaded artifacts.

## 2026-10-09: Isolated candidate application execution

- Candidate archives now extract into the host temporary directory. The
  persistence runner launches the compiler and generated JavaScript from the
  tested Task Manager source directory, so extracted-artifact checks do not
  inherit the repository root as their working directory. The workflow also
  checks its generated SHA-256 value and manifest before exercising the archive.
- Isolated copies of the current debug and optimized release compiler, each
  with the Task Manager source under the Windows temporary directory, passed
  interpreter and JavaScript persistence, migration, corruption and size-bound
  cases. This is local evidence only; hosted checks on the exact release commit
  remain required.
- Next: exercise the exact candidate archive from the final committed revision,
  then collect supported-host workflow evidence before publication.

## 2026-10-09: Implemented G13 implementation contract and restored Task Manager capacity

- Following user approval, added pure `std::lines_unique(String) -> Bool` to
  the registered standard library, interpreter and JavaScript backend. Exact
  LF-line semantics include empty, trailing-LF, CR and Unicode cases. Source
  execution, semantic rejection and malformed IR have regression coverage.
- The Task Manager now gathers decoded IDs and titles and checks each set once.
  It still rejects duplicate-ID/title corruption without changing the stored
  format; the persistence suite passes in both engines.
- Local Windows benchmark of the canonical source measured list/add/restart-list
  at 100 tasks: interpreter 227/132/166 ms, JavaScript 395/444/348 ms; at
  1,000: interpreter 971/641/906 ms, JavaScript 686/561/639 ms; at 5,000:
  interpreter 3,791/3,281/3,079 ms, JavaScript 1,085/932/1,087 ms. All
  completed within the 10-second operation timeout. These are local results,
  not hosted artifact qualification.
- Next: complete exact-artifact and supported-host release qualification,
  remaining compiler/runtime correctness gates and release documentation.

## 2026-10-09: Task Manager capacity benchmark and G13 implementation contract proposal

- Made the Task Manager's default no-argument behavior show usage and moved the
  deterministic rejected-operation transcript behind explicit `-- demo`.
  Dogfood checks now cover usage, help and demo in both engines.
- Added a repeatable local benchmark for 100, 1,000 and 5,000 stored tasks.
  On Windows, both engines complete 100-task lists but time out at 10 seconds
  for 1,000 tasks. A diagnostic copy under `target/` with duplicate checks
  removed completed 1,000-task lists in under one second and 5,000-task lists
  in roughly 1.4–2.9 seconds. That copy is intentionally not shipped because
  it accepts duplicate IDs and titles.
- G13 implementation contract proposes general `std::lines_unique` for one-pass exact duplicate
  detection, retaining the Task Manager's malformed-file contract. Approval
  is pending; no semantics or compiler code changed for this proposal.

## 2026-10-09: Approved process status and Task Manager input hardening

- User approved G13 implementation contract. `std::set_exit_code(Int)` now selects a portable
  eventual status in the range 0–125. The interpreter exposes an additive
  status-returning API, `svr run` returns it, and generated JavaScript uses
  Node's eventual process status. Output-only interpreter APIs are preserved.
  A pre-fix CLI regression reproduced unresolved builtin diagnostics; the
  completed test covers last-call wins, reset to zero, helper-function status,
  the maximum portable code 125, output preservation, invalid negative and
  excessive codes, and runtime failure after status selection in both engines.
- Task Manager direct, interactive and argument errors now set status 1.
  The default batch transcript intentionally resets status to zero after its
  demonstration of rejected operations. Direct titles containing LF or CR
  are rejected before they can corrupt the line-oriented state file.
- Dogfood schema-one cases now specify expected exit codes when needed.
  Persistence tests cover direct/interactive interoperability, malformed
  state, duplicate/missing titles, invalid arguments and save failures in
  both engines. Validation passed on Windows with execution required: 350
  library and 44 CLI tests, strict Clippy, formatting, dogfood, persistence,
  host-input, text-file and text-decoding runners, plus the 20-case runtime
  matrix and its 131-value Float corpus. The 248-file
  Cargo source package verified with `--locked --allow-dirty`. Hosted CI and
  optimized candidate results for this revision remain unobserved.

## 2026-10-09: Scriptable Task Manager commands

- Added one-command `list <path>`, `add <path> <title>`,
  `complete <path> <title>` and `delete <path> <title>` modes to the Sovra
  dogfood application. They use the same validated versioned state as
  interactive sessions, with no compiler syntax or runtime changes.
- Persistent-command acceptance now covers independent processes, direct and
  interactive interoperability, Unicode titles, duplicate/missing titles,
  malformed files, invalid argument counts and save failure without false
  success output in both execution engines.
- Program-level errors are currently reported as text because Sovra does not
  expose an application-selected process exit status. That limits scripting
  reliability and remains a version-one decision and implementation gate.

## 2026-10-09: Local extracted release-artifact rehearsal

- Built the optimized Windows compiler with `cargo build --locked --release`,
  staged it with `task-manager.svr`, created and extracted a local tar archive,
  then checked the extracted source using the extracted binary.
- The full Task Manager persistence runner passed against that extracted binary
  and source in both interpreter and generated JavaScript modes, including the
  201-task and 16 MiB cases. This verifies a local archive-shaped artifact;
  it does not establish hosted workflow success, exact-commit provenance,
  checksums, other operating systems or clean-machine installation.
- Candidate packaging now includes the Task Manager usage guide alongside
  its source and verifies that the extracted guide exists.

## 2026-10-09: Task Manager size and release-artifact checks

- Expanded interpreter/JavaScript persistence acceptance to a 200-row stored
  task file and a 201st addition. Exact 16 MiB task files load, growth past the
  bound reports `too_large` without changing the file or claiming success, and
  a file one byte over the bound is rejected before decoding.
- The release-candidate archive now includes `task-manager.svr`. Its extracted
  binary checks that source and runs the persistence suite against the extracted
  source, including migration, corruption, size-bound and both-engine workflows.
  Cargo source packages also include dogfood applications; local
  `cargo package --locked --allow-dirty` verified the 246-file package.
  Hosted candidate results remain unobserved until the workflow runs on a
  committed revision.
- The 200-row and exact-boundary checks pass locally on Windows. Larger-data
  performance and exact-artifact testing on all target hosts remain open gates.

## 2026-10-09: Task Manager variable-length storage

- Replaced three fixed task slots with application-owned newline records,
  using existing Sovra strings, `std::split_once`, strict integer parsing,
  and bounded atomic text writes. No language semantics or compiler shortcut
  changed. IDs remain monotonic; listing now follows insertion order.
- `SVR-TASKS-2` stores any number of rows within the text-file byte bound.
  Existing `SVR-TASKS-1` files still load and migrate on the next successful
  edit. Decoder checks row grammar, unique IDs/titles and next-ID ordering.
- Interactive success messages now follow successful file replacement. A
  missing-parent save regression verifies an error without a false `added`
  confirmation in both engines.
- Dogfood tests now exercise 25 additional tasks across restarts, edit/delete,
  legacy migration and malformed files in the interpreter and JavaScript
  backend. String scans and rewrites are quadratic for large task counts;
  boundary/performance qualification remains v1 work.

## 2026-10-09: Version-one scope revised to Task Manager CLI

- The user replaced the earlier full-platform-and-registry prerequisite with a
  production-quality Task Manager CLI as the version-one application gate.
  Later versions will use their own applications as the language grows. M0-M15
  retain their numbering and remain roadmap work.
- Updated the version-one gates, roadmap, readiness audit, release notes and
  dogfood status to separate this release target from later HTTP, database,
  WebSocket, board and registry milestones. The existing Task Manager passes
  bounded behavioral tests but its three active-task slots are not practical
  release capacity. General-purpose collection growth and corresponding
  persistence/migration acceptance are the next implementation dependency.
- This scope update changes no language syntax or semantics. It does not mark
  the current candidate ready for publication.

## 2026-10-09: Executable cross-backend matrix and approved Float rendering

- Added a 20-case subprocess matrix that checks local compiler source
  validation, JavaScript build, interpreter output and Node output. It covers
  integer arithmetic and failures, Unicode ordering/byte length, short-circuit
  calls, recursion, mutable loops, array copies/widening, nominal record values,
  text decoding, and retained output before errors. CI and release-candidate
  workflows now run this matrix against their built compiler.
- A separate probe confirmed a Float text mismatch:
  `0.0 / (0.0 - 1.0)` prints `-0` in Rust and `0` in generated JavaScript.
  User approved G13 implementation contract. Generated JavaScript now uses a shared formatter for
  print, `std::to_string` and nested array/record output: signed zero,
  non-finite spellings and expanded shortest decimal notation match Rust.
- Validation: 20 hand-reviewed cases and a deterministic 131-value finite
  Float corpus passed on Windows in both engines. The full suite passed with
  execution required (348 library and 43 CLI tests), as did formatting, strict
  Clippy, dogfood, persistence, text-file and text-decoding runners. A package
  test harness now runs generated JavaScript from a file so the larger backend
  template does not exceed Windows command-line limits. Hosted CI remains
  unobserved. Next: broaden production differential coverage and complete the
  remaining application-platform and publishing gates.


## 2026-10-09: Approved task return contracts

- User continued after the concrete G11 implementation contract approval request; the recommended
  rule is accepted. Unannotated M12 tasks now return Unit. Explicit non-Unit
  tasks require compatible returns on all supported paths; ordinary functions
  and service operations retain their existing contracts.
- A focused project regression first showed that `task count() -> Int {}`
  passed with no diagnostics. E4131 now reports fallthrough, mismatched or
  unresolved returned values with declaration/expression locations. Tests cover
  Unit, scalar, nominal, branches, loops and unknown values. A CLI fixture
  checks source ranges in JSON. Task scheduling/execution remains M14 work.
- Validation: 348 library and 43 CLI tests passed with execution required;
  formatting, strict Clippy, dogfood, persistence, text-file and large-decimal
  differential runners passed on Windows. Hosted CI remains unobserved.


## 2026-10-09: Bounded integer text parsing

- Audited G13 implementation contract integer parsing with a 1 MiB decimal input. Both engines
  returned the correct failure result before the change, but generated
  JavaScript constructed an unnecessary large `BigInt` before discovering that
  the value could not fit in signed 64-bit `Int`.
- Both engines now reject more than 19 decimal digits before conversion. This
  preserves the accepted grammar and all boundary results, including `i64::MIN`.
  Added a large-input differential runner to CI and release-candidate checks,
  plus a focused Rust unit case. No language semantics changed.
- Validation: 347 library and 43 CLI tests passed with execution required;
  formatting, strict Clippy, dogfood, persistence, text-file and large-decimal
  differential runners passed on Windows. Hosted CI remains unobserved.


## 2026-10-09: Array expression diagnostics in application inspection

- A focused M12 regression showed that `[1][false]` and `[1, "wrong"]`
  surfaced only as unresolved local initializers. The opt-in checker now emits
  E4142 for known non-array indexed receivers or non-Int indices, and E4143
  for known incompatible array literal elements. It checks expressions passed
  directly to calls as well as local initializers and does not turn unresolved
  evidence into a valid type.
- Tests cover scalar/non-Int indexed reads, nested incompatible arrays, direct
  `Any` arguments, valid array reads, and the existing 128-depth boundary.
  No executable syntax or runtime behavior changed.
- Validation: 347 library and 43 CLI tests passed with execution required;
  formatting, strict Clippy, dogfood, persistence and text-file runners passed
  on Windows. Hosted CI remains unobserved.


## 2026-10-09: Application indexed-write inspection

- A focused M12 regression reproduced E4096 for an executable-style mutable
  array indexed write. The opt-in checker now validates `name[index] = value`
  with a directly named mutable array, Int index, and compatible element value.
  Recursive Int-to-Float array widening and empty array replacement follow the
  existing executable contracts. E4141 reports invalid targets, indices, values
  and nested writes with the indexed expression range.
- Tests cover valid scalar/row replacement, immutable and non-array targets,
  invalid indices and values, missing bindings and unsupported nested writes.
  No syntax, runtime or memory semantics changed. Next: continue M12 structured
  checking beyond this supported body subset.
- During verification, placing indexed-write validation inside the recursive
  block parser increased its Windows stack frame enough to overflow the
  existing depth-limit test at the accepted 128-block boundary. Moving that
  validation into a separate method restored the boundary; the focused depth
  test and full suite now pass. No depth limit was weakened.
- Validation: 346 library and 43 CLI tests passed with execution required;
  formatting, strict Clippy, dogfood, persistence and text-file runners passed
  on Windows. Hosted CI remains unobserved.


## 2026-10-09: Application mutable-local inspection

- A focused M12 regression first reproduced E4096 on an executable-style
  `let mut` declaration and direct assignment. The opt-in checker now records
  mutable local bindings and validates direct reassignment through lexical
  scopes. E4140 reports immutable, missing, unresolved or incompatible targets.
- Recursive array assignment compatibility retains the executable Int-to-Float
  widening rule. Tests cover valid mutable scalars, nested arrays, invalid
  values, immutable targets and nested shadowing. Indexed assignment remains
  outside the partial checker; no source syntax or runtime behavior changed.
- Validation: 345 library and 43 CLI tests passed with execution required;
  formatting, strict Clippy and dogfood behavior passed on Windows. Hosted CI
  remains unobserved.


## 2026-10-09: File Processor text transformation

- Added a `select SOURCE DESTINATION DELIMITER` command to the dogfood File
  Processor using approved G13 implementation contract/0016 operations. It extracts each line's
  first column, validates all lines before replacement, and preserves the final
  newline. Empty delimiters, malformed rows, input above 1 MiB and more than
  10,000 lines return explicit errors without changing the destination.
- Extended the existing cross-backend file runner with Unicode, multicharacter
  delimiters, malformed input, empty files and bound checks. No compiler syntax
  or semantics changed. Validation: 344 library and 43 CLI tests passed with
  execution required; formatting, strict Clippy, dogfood, persistence and
  text-file runners passed on Windows. Next: continue M12 structured checking and the larger
  M14 runtime gates; binary/streaming file I/O remains unimplemented.


## 2026-10-09: Text decoding and durable Task Manager slice

- User approved G13 implementation contract. Added general, pure `std::split_once` and fallible
  `std::parse_int` with nominal result records, strict decimal grammar, signed
  bounds and interpreter/JavaScript parity. Semantic analysis and the M12
  application checker now recognize their types and fields.
- Task Manager now supports `interactive PATH`: it loads a versioned, validated
  UTF-8 file and atomically saves changes. Rejected malformed files are not
  overwritten. Existing pathless interactive behavior remains available.
- Focused tests cover Unicode/empty/missing delimiters, numeric boundaries and
  invalid text; a cross-backend restart/corruption runner covers persistence.
  CI and release-candidate workflows run it. Documentation and course updated.
- Validation: 344 library and 43 CLI tests passed with execution required;
  formatting, strict Clippy, dogfood, text-file parity and Task Manager
  persistence runners passed on Windows. Hosted CI remains unobserved.
- Next: design growable collections and tackle remaining M12/M14 application
  runtime gates. Three-slot storage and the broader 1.0 platform remain partial.

## 2026-10-09: Application array expression inspection

- The opt-in M12 checker now parses array literals and indexed reads using the
  existing executable syntax. Compatible elements, local bindings, indexed
  results and array equality propagate type evidence. Incompatible elements and
  invalid index types fail closed rather than presenting a checked local.
- Additive JSON type descriptors now represent arrays and nested element facts;
  legacy scalar fields remain null. Focused project and JSON regressions cover
  valid and invalid cases. Array annotations and indexed assignment remain
  outside this partial checker; no runtime syntax or behavior changed.
- Validation: 342 library and 42 CLI tests passed with CLI execution required;
  formatting and strict Clippy passed on Windows.

## 2026-10-09: Application nominal equality inspection

- The opt-in M12 application checker now recognizes equality of records with
  the same resolved nominal identity and propagates Bool into locals and guards.
  Cross-file same-shaped record comparisons report E4121. A focused project
  regression reproduced the false rejection before the checker change.
- This is an inspection increment only; application bodies and HTTP routes
  remain non-executable under the partial project checker.
- Validation: 340 library and 42 CLI tests passed with CLI execution required;
  strict Clippy and formatting checks passed on Windows.

## 2026-10-09: Approved compound value semantics

- User approved G08 implementation contract Option A. Arrays and records now transfer logical value
  snapshots. Generated JavaScript copies nested arrays/records at binding,
  parameter and element/field reads, matching Rust interpreter values.
- Both engines compare arrays recursively and records by nominal type and fields
  regardless of constructor field order. Executable source checking accepts
  compatible compound equality and rejects unrelated nominal records. Focused
  regressions cover nested copy isolation, function boundaries, field ordering,
  invalid comparisons and cross-package nominal mismatch.
- This closes the confirmed array-copy discrepancy; full compiler correctness,
  resource limits and application checking remain separate release gates.
- Windows validation: 339 library and 42 CLI tests passed with CLI execution
  required; all ten dogfood cases and both text-file subprocess backends passed.
  Strict Clippy and formatting checks passed. Hosted CI remains to be observed.

## 2026-10-09: Approved bounded text-file I/O

- User approved G13 implementation contract Option A. Added `std::read_text` and
  `std::write_text`, public nominal `std::TextRead`/`std::TextWrite` results,
  recoverable error categories and a 16 MiB UTF-8 limit. The process host and
  generated Node.js use the same source API; file writes use a unique same-
  directory temporary file, sync and rename. A Rust fault-injection test verifies
  that a pre-rename failure keeps existing content.
- Semantic and application checkers recognize the result fields and reserve
  their identities. The File Processor now has a real copy mode. A differential
  subprocess script tests both engines on Unicode, empty/missing/invalid files,
  existing-file replacement and boundary sizes; CI runs it on all three OSes.
  The release-candidate workflow also runs dogfood and text-file parity against
  the optimized candidate compiler.
- Task Manager persistence still needs general text splitting and fallible
  numeric parsing. This file API alone does not complete durable task state.
- Validation on Windows: 334 library and 42 CLI tests passed with CLI execution
  required; all ten registered dogfood cases and both text-file subprocess
  backends passed. Formatting, strict Clippy and whitespace checks passed.
  The cross-platform CI job is configured but its hosted results remain to be
  observed after push.

## 2026-10-09: Stream-processing dogfood

- Added the first `02-file-processor` executable slice using existing process
  input, output, arguments and UTF-8 byte length. It numbers lines, optionally
  filters empty lines and reports read/emitted counts. Three reviewed fixtures
  cover Unicode input, blank lines and immediate EOF in both backends.
- All nine dogfood cases passed on Windows. The initial transcript incorrectly
  counted Unicode characters; the established `std::len` contract counts UTF-8
  bytes, so the application and transcript explicitly report bytes. No compiler
  behavior changed.
- The later G13 implementation contract implementation adds path-based copying; this entry records
  the preceding stream-only slice.

## 2026-10-09: Local-package consumer dogfood

- Added `dogfood/05-package-consumer`: separate library and application manifests,
  exported nominal records and functions, a private helper, qualified construction,
  field reads, totals and immutable revision. Two reviewed transcripts exercise
  the default and argument-driven paths.
- Registered both cases in the shared dogfood suite. The local runner checks and
  builds the package, then executes each case with the Rust interpreter and
  generated JavaScript; all six dogfood cases passed on Windows. Formatting,
  strict Clippy and `cargo test --locked --all-targets` with required CLI
  execution passed (330 library and 42 CLI tests).
- This covers direct local path dependencies only. Registry publication,
  installation and version resolution remain open; no compiler shortcuts or
  new language semantics were added.

## 2026-10-08: General CLI input and interactive dogfood

- User approved G13 implementation contract Stage 1. Added `svr run <source|package> -- args`,
  `std::arg_count`, `std::arg`, and `std::read_line() -> std::InputLine` with
  distinct EOF and empty-line states. The public nominal record has Bool `eof`
  and String `text` fields; source and application checkers validate field use.
- Process output now flushes at each print call in the Rust host and generated
  Node.js. Earlier printed lines remain visible on later failures. The Rust
  `RuntimeHost` allows deterministic host tests; process input has a 1 MiB UTF-8
  line limit, CRLF handling and matching argument-index errors.
- The task manager now accepts interactive add/list/complete/delete/quit commands
  by unique title. The dogfood runner supports multiple cases, program arguments
  and stdin fixtures. Four cases cover batch, interaction, clean EOF and missing
  command data. Separate subprocess tests verify parity for Unicode, empty lines,
  malformed UTF-8, oversized input, invalid argument indices, output retained on
  failure and prompt visibility before input in both engines.
- Exact 1 MiB input and output were tested in both engines. Generated JavaScript
  now loops over partial synchronous writes so long printed lines are not cut off.
- A focused failing semantic regression reproduced redeclaration of
  `std::InputLine`; E3008 now reserves its identity. Application nominal mapping
  preserves that standard identity instead of rewriting it as a source-local
  record. No task-manager-specific compiler behavior was introduced.
- Validation: **330 library + 42 CLI = 372 passed**, with Windows CLI execution
  required (`target/stage1-host-input-tests.log`). Local dogfood and host-input
  scripts passed on interpreter and generated Node.js. Strict Clippy, formatting
  and whitespace checks passed. Hosted CI execution remains to be observed.
- A semantic test rejects invalid input-builtin arity and argument type. The CLI
  delimiter treats `--help` after `--` as program data.
- Stage 2 file persistence is still proposed; dynamic storage and release gates
  remain open. G13 implementation contract now proposes a concrete file I/O and atomic-write
  contract. Parsing helpers are also needed before durable task state can be
  claimed; expand dogfood into package and file workloads as capabilities land.

## 2026-10-08: Establish repository dogfood infrastructure

- Inspected project guidance, executable syntax, stdlib, CLI, Rust tests and CI;
  reported capabilities, missing host I/O and approval boundaries before changes.
- Added `dogfood/01-task-manager/main.svr`: bounded in-memory add/list/complete/
  delete logic using existing records, functions, control flow and strings. Its
  29-line behavioral transcript covers rejection, Unicode, idempotence, deletion,
  slot reuse and final empty state. No application-specific compiler code exists.
- Added a manifest-driven Node runner using the locally built binary for source
  checks, IR/JS builds and real interpreter/JS execution. Missing binaries, errors,
  timeouts and output mismatches fail; JSON/artifacts are retained per run. CI runs
  it on the existing three-platform matrix after building and uploads evidence.
- Added dogfood documentation and all seven roadmap applications to
  `docs/DOGFOOD_STATUS.md`. Interactive input, persistence and scalable collections
  remain blocked on general APIs/approved contracts. The task manager is Partial,
  not a completed interactive CLI. No language decisions were silently selected.
- Validation: dogfood passed on Windows in both engines; a missing compiler
  produced exit 1 as required. Existing **327 library + 42 CLI = 369 tests passed**
  with CLI execution required (`target/dogfood-compiler-tests.log`). Strict Clippy,
  formatting and whitespace checks passed. Hosted CI execution is pending.
- The source initially hit identifier-ended condition/record-literal ambiguity;
  explicit parentheses use existing syntax. No compiler fix is claimed. Next:
  propose general-purpose input/EOF/error contracts and add an interactive slice
  after approval, while preserving the working batch regression baseline.

## 2026-10-08: Reject duplicate task/callable declarations

- Reproduced accepted duplicate tasks and function/task name collisions. E4127
  now covers both in the source's callable scope; service operations retain their
  own service scope. Colliding ordinary interfaces are unavailable locally and
  to importing consumers, independent of declaration order.
- Added local collision/call-resolution regressions, a cross-file test for both
  declaration orders, and CLI JSON coverage for an invalid exported interface.
- Validation: full suite passed **326 library + 42 CLI**, with Windows CLI
  execution required (`target/v1-callable-collisions-tests.log`). The subsequently
  added cross-file order regression also passed, bringing verified tests to
  **369 total**. Strict Clippy, formatting and whitespace checks passed.
- M12 remains partial. Next: audit remaining declaration namespace boundaries
  and supported application syntax coverage; runtime and publishing remain open.

## 2026-10-08: Reject unresolved member-call contracts

- Reproduced silently accepted calls on missing and nested unresolved receivers.
  Structured inspection now records these as unresolved ordinary calls and emits
  E4133 at the whole call range. Local/unresolved member metadata stays available.
  Known service and ambiguous service receivers retain existing service checks.
- Updated missing-import and unknown-local regressions to require errors rather
  than treating receiver classification as validation. Added a CLI JSON fixture.
- Validation: **325 library + 42 CLI = 367 passed**, with required Windows CLI
  execution. Library results are in `target/v1-unresolved-members-tests.log`;
  after updating the CLI's expected diagnostics, all CLI tests passed in
  `target/v1-unresolved-members-cli-tests.log`. Strict Clippy, formatting and
  whitespace checks passed.
- M12 remains partial. Next: audit declaration coverage and retained application
  types before enabling full default checking; runtime/publication gates remain.

## 2026-10-08: Reject callable members on scalar receivers

- Reproduced silent acceptance of member calls on scalar locals, literals and
  ordinary function results. Structured inspection now emits E4133 with the whole
  call range and a receiver-type explanation, retaining member-call metadata.
- Service-shadowing tests now assert the new scalar-call errors alongside existing
  service argument, arity and unknown-operation diagnostics. Record-field call
  rejection remains unchanged. Added a CLI JSON regression fixture.
- Validation: **324 library + 42 CLI = 366 passed**, with required Windows CLI
  execution (`target/v1-scalar-member-calls-tests.log`). Strict Clippy, formatting
  and whitespace checks passed.
- Unknown receiver types remain a partial validation boundary. Next: audit
  unresolved member receivers and their diagnostic/inspection coverage under
  G11 implementation contract; runtime and library publication remain unfinished.

## 2026-10-08: Resolve explicit task return annotations

- Validation: **323 library + 42 CLI = 365 passed**, with required Windows CLI
  execution (`target/v1-task-return-annotations-tests.log`). Strict all-target,
  all-feature Clippy, formatting and whitespace checks passed.
- Reproduced acceptance of unknown explicit task result annotations in structured
  inspection. The checker now retains their resolved types and emits E4131 for
  unknown names, even in unused tasks; omitted task results remain unspecified.
- Project coverage exposed a separate scanner bug: task result arrows were also
  parsed as scheduled-task wiring. Parenthesized task declarations now bypass
  schedule parsing while existing scheduled-task validation remains intact.
- Coverage includes primitive results, aliases, directly imported nominal records,
  declaration diagnostic ranges and CLI JSON failure for an unknown result type.
- Task return-path checking, scheduling execution and runtime result semantics
  remain unfinished. This does not mark M12 or version 1.0 ready.
- Next: define the remaining task result contract before implementing return-path
  checks; continue other approved application validation work independently.

## 2026-10-08: Validate unused task parameter annotations

- Reproduced missing diagnostics for unused task parameters with unknown types.
  Structured application checking now emits E4134 per unresolved task parameter,
  retaining the owning declaration range and source file. Tasks remain excluded
  from ordinary callable signatures.
- Regression coverage includes unused unknown annotations, valid primitives,
  local aliases and directly imported exported records, plus CLI JSON failure.
  Duplicate parameters were already rejected by the project scanner; a regression
  preserves E4027/E4098 across service, function and task declarations.
- Validation: **322 library + 42 CLI = 364 passed**, with required Windows CLI
  execution (`target/v1-task-annotations-tests.log`). Strict all-target/all-feature
  Clippy, rustfmt and whitespace checks passed.
- M12 remains partial; this is annotation validation, not task execution or
  scheduling support. Next: audit remaining task contracts and application
  validation boundaries before runtime and publishing release gates.

## 2026-10-07: Record-bearing exported application functions

- Validation: **319 library + 42 CLI = 361 passed**, with required Windows CLI
  execution (`target/v1-exported-record-functions-tests.log`). Strict all-target,
  all-feature Clippy, formatting and whitespace checks passed.
- Reproduced blanket rejection of public record function interfaces. Replaced it
  with nominal visibility checks against validated public field metadata. E4116
  still rejects private records, including aliases, and invalid private-record
  exports no longer provide a selectable consumer signature.
- Shared public field interfaces now travel with ordinary function signatures.
  Imported results preserve declaring-module identity and readable fields without
  re-exporting dependency type names. Scalar/builtin interfaces remain unchanged.
- Added public/private alias, factory result, consumer-name collision and
  transitive-name isolation tests. Extended the multi-file CLI example and its
  JSON identity/declaration-owner assertions.
- Remaining: broader application syntax/type coverage, recursive cross-file type
  design, native test/runtime support and library publication/release qualification.

## 2026-10-07: Shared application module type resolution

- Validation: **316 library + 42 CLI = 358 passed**, with required Windows CLI
  execution (`target/v1-module-types-tests.log`). Strict Clippy passed; the CLI
  inspection matrix was rerun successfully after extending its example/JSON
  assertions. Formatting and whitespace checks passed.
- Extended the existing iterative executable alias resolver with an internal
  imported-type registry; existing executable callers retain their original API.
  Application modules now resolve direct imported alias targets and record fields.
- Shared resolved module interfaces feed service contracts and body inspection
  from one source snapshot. Bounded propagation follows validated exports; private,
  invalid and partially inspected exporters do not provide usable interfaces.
- Preserved canonical nominal identity and direct-name visibility while carrying
  nested public field metadata through dependency chains. No structural record
  equivalence, alias exports or placeholder records were introduced.
- Added imported alias constructors, exported fields, multi-file chains, invalid
  exporter and unresolved cycle coverage; extended the real CLI example and JSON
  field evidence assertions.
- Remaining: ordinary record-bearing exports, application runtime and publishing.
  Cross-file type-dependent cycles requiring placeholder interfaces remain
  unsupported (E3017); the pass does not claim full recursive-type support.

## 2026-10-07: Nominal JSON type descriptors

- Validation: **312 library + 42 CLI = 354 passed**, with required Windows CLI
  execution (`target/v1-nominal-json-tests.log`). Strict all-target/all-feature
  Clippy, formatting and whitespace checks passed.
- Added schema-one descriptors for local declared/initializer/resolved types,
  ordinary result/argument types and member-call arguments. Existing scalar fields
  and argument counts remain unchanged. Records carry opaque nominal identity;
  scalars carry canonical names; unresolved/unsupported evidence remains null.
- Added same-layout distinct-record, constructor/call identity, scalar field and
  unresolved-value assertions, including real multi-file CLI JSON parsing.
- Imported alias targets and record fields remain unfinished and need a shared
  module type-resolution pass. This slice closes the inspection gap where valid
  records and unresolved values were indistinguishable in scalar-only JSON.

## 2026-10-07: Imported record types in service contracts

- Validation: **311 library + 42 CLI = 353 passed**, with required Windows CLI
  execution (`target/v1-imported-service-contracts-tests.log`). Strict all-target,
  all-feature Clippy, formatting and whitespace checks passed.
- Reproduced unresolved direct-import service parameters/returns. Resolved them
  from immutable declaring-module export interfaces, preserving nominal identity.
- Service results retain exported field metadata even when the caller imports
  only the service module. This does not make the type's source name transitively
  visible. Private/transitive contract names remain E4117 and yield no signature.
- Added service implementation/return, metadata propagation and visibility tests;
  extended the multi-file CLI example with an imported record relay contract.
- Remaining: imported alias targets/record fields, ordinary record-bearing
  exports, nominal JSON evidence and application runtime/publishing.

## 2026-10-07: Qualified application record names and constructors

- Validation: **308 library + 42 CLI = 350 passed**, with required Windows CLI
  execution (`target/v1-qualified-application-records-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed.
- Collected exported record interfaces from fully inspected source snapshots and
  exposed qualified names only through direct imports. No source alias/private
  record or transitive name is exported. Repeated imports remain idempotent.
- Qualified record paths now resolve in locals and ordinary function signatures;
  constructors share existing required-field, compatibility and depth checks.
  Field metadata also works for imports from modules without any service.
- Added direct/private/transitive, duplicate-import, declaring-identity and
  same-name nominal mismatch tests. Extended the multi-file CLI example.
- Remaining: imported types in service/record declarations and alias targets,
  record-bearing ordinary exports, nominal JSON metadata, runtime and publishing.

## 2026-10-07: Exported service record field metadata

- Validation: **305 library + 42 CLI = 347 passed**, with required Windows CLI
  execution (`target/v1-exported-service-records-tests.log`). Strict all-target,
  all-feature Clippy, formatting and whitespace checks passed.
- Applied approved explicit export-struct semantics to application service record
  metadata. Direct imported service results retain exported field interfaces and
  nested nominal identity; consumer aliases/declarations cannot reinterpret them.
- Private records remain opaque across files. E4116 rejects exported field types
  resolving to private records, including through aliases. Invalid type graphs
  expose no metadata. Shared immutable interfaces avoid copying a module's record
  map into each operation; scopes deduplicate repeated interfaces.
- Added exported/private nested-field and alias privacy regressions plus a checked
  multi-file example. Qualified imported type spellings/construction and ordinary
  exported functions carrying records remain unfinished, as do runtime/publishing.

## 2026-10-07: Application record construction

- Validation: **303 library + 42 CLI = 345 passed**, with required Windows CLI
  execution (`target/v1-application-constructors-tests.log`). Strict all-target,
  all-feature Clippy, formatting and whitespace checks passed.
- Added file-local and alias constructors with nested values, lexical call
  inspection and existing structural-depth guards. E4139 rejects unknown record
  types, missing/extra/duplicate fields and incompatible/unresolved field values.
- Valid constructors propagate nominal identity. Int values can widen to Float
  fields; invalid constructor types do not propagate to locals or arguments.
- Preserved bare identifier conditions; parentheses enable record expressions in
  conditions, and call arguments accept constructors. Added valid/invalid syntax,
  type, nested, depth and CLI coverage and extended the checked record example.
- Remaining: cross-file field metadata, exported application record types,
  nominal JSON metadata and application runtime/publishing. Construction here is
  statically checked, not executed by an application runtime.

## 2026-10-07: Application record field reads

- Validation: **300 library + 42 CLI = 342 passed**, with required Windows CLI
  execution (`target/v1-application-fields-tests.log`). Strict all-target,
  all-feature Clippy, formatting and whitespace checks passed.
- Retained validated field interfaces with canonical nominal identities and
  exposed them through lexical scopes. File-local field reads now propagate
  primitive/nested nominal types through arguments, returns and local bindings.
- Added E4138 for invalid member reads on known receivers. Record fields are not
  callable service operations; field calls fail with E4133. Invalid field graphs
  do not supply field metadata. Existing service receiver rules are preserved.
- Added nested/aliased field, scope, invalid member/call and CLI regressions;
  extended the record example with a field passed to a typed service operation.
- Remaining: construction, cross-file field metadata, exported application
  records, runtime and publishing. Field reads are implemented for records whose
  declarations are available in the inspected file.

## 2026-10-07: Nominal application record contracts

- Validation: **298 library + 42 CLI = 340 passed**, with required Windows CLI
  execution (`target/v1-application-record-contracts-tests.log`). Strict Clippy,
  formatting and whitespace checks passed. CLI coverage includes a valid record
  flow and rejection of same-shaped distinct records with E4119.
- Added file-local record declaration parsing and field validation through the
  existing executable parser/type checker. Alias and record names share duplicate
  checks; unknown field types and duplicate fields keep E3017/E3008.
- Record annotations now carry declaring-module identity through services,
  ordinary functions and locals. Aliases preserve identity; same layouts or names
  from different files do not imply compatibility. Raw single-file inspection
  uses an isolated synthetic owner; project inspection uses canonical owners.
- Exported ordinary functions exposing private record contracts fail with E4116.
  Added checker examples and unit/CLI nominal-mismatch and invalid-field coverage.
- Remaining: application record construction, field reads, exported type imports,
  nominal JSON metadata, runtime and publishing. This is useful contract checking,
  not complete record execution or complete M12 validation.

## 2026-10-05: Application integer literal bounds

- Validation completed 2026-10-07: **295 library + 42 CLI = 337 passed**, with
  required Windows CLI execution (`target/v1-application-integer-bounds-tests.log`).
  Strict all-target/all-feature Clippy and formatting checks passed. Updated the
  course and production checkpoint to describe the numeric validity boundary.
- Reproduced silent acceptance of three oversized integer literals. Application
  inspection now reports executable diagnostic E3012 at original token ranges,
  including unused initializers, calls, returns and statically skipped branches.
- Preserved Int type evidence as in executable semantic analysis. Diagnostics
  determine validity; type evidence alone does not prove a value fits its domain.
- Added boundary, grouping, Unicode/CRLF, function-isolation and CLI JSON checks.
- Remaining: application records and field typing, runtime and publishing. This
  check does not evaluate arithmetic or prove runtime overflow cannot occur.

## 2026-10-05: File-local scalar aliases in application checking

- Validation: **293 library + 42 CLI = 335 passed**, with required Windows CLI
  execution (`target/v1-application-aliases-tests.log`). Strict all-target,
  all-feature Clippy, formatting and whitespace checks passed.
  Optimized build passed the alias example with imported Float JSON evidence;
  the invalid fixture returned exit 1 with E4129/E4120/E4119 as expected.
- Reproduced rejection of scalar aliases across service, function and local
  annotations. Added top-level alias token extraction and reused the executable
  parser and iterative alias resolver rather than defining another type system.
- Forward aliases now resolve to canonical scalar types before ordinary interface
  collection and service/body checks. Imported exported functions retain their
  owner's resolved signature. Alias names stay private to their declaring file;
  no exported aliases, record equivalence or new source syntax was introduced.
- Invalid graphs retain E3008/E3017 with source ownership, even when unused. No
  validated alias map escapes an invalid graph. Malformed/nested declarations
  retain incomplete inspection rather than silently disappearing.
- Signature aliases, imported interfaces and body inspection share one source
  snapshot; a regression changes the on-disk alias after snapshot capture and
  verifies the supplied snapshot still determines the resolved service type.
- Added unit, integration and CLI coverage for valid/invalid aliases, owner-local
  imports, source ranges, a 5,000-alias chain, tasks, service bodies and JSON type
  evidence. Added the application-aliases example and course lesson.
- Remaining: application record types/construction/fields, broader body typing,
  runtime and publishing. Ordinary project checks remain partial wiring checks.

## 2026-10-05: Validate discarded application expressions

- Validation: **282 library + 42 CLI = 324 passed**, with required Windows CLI
  execution (`target/v1-discarded-expressions-tests.log`). The CLI fixture checks
  failure status, complete inspection coverage and exact JSON expression ranges.
  Strict all-target/all-feature Clippy, formatting and whitespace checks passed.
- Reproduced three silently accepted unresolved expression statements before
  fixing inspection. E4137 now rejects unresolved non-call statement types at
  their full expression ranges. Known discarded values remain valid; direct
  calls retain their existing contract diagnostics.
- Added project regression, per-function evidence isolation and nested/skipped
  loop coverage, plus a CLI fixture for structured diagnostics and exit failure.
- Remaining: named application types, broader expression support, application
  runtime and publishing. This is incremental M12 validation, not M12 completion.

## 2026-10-05: Local binding validation and JSON type evidence

- Validation: **280 library + 42 CLI = 322 passed**, with required Windows CLI
  execution (`target/v1-local-type-evidence-tests.log`). Strict all-target,
  all-feature Clippy, formatting and whitespace checks passed. The optimized
  build verified E4135/E4136 failures and Int-to-Float JSON widening evidence;
  the valid application-functions example also passed its service-call check.
- Reproduced silent acceptance of three unused unresolved locals. Added E4135
  at unsupported annotation ranges and E4136 at unresolved initializer ranges.
  An unresolved annotation takes precedence over an unresolved initializer to
  avoid duplicate incomplete-validation diagnostics for the same declaration.
- Retained local binding records with declared/initializer/validated types and
  all three source ranges. Known incompatibilities still use E4120 and invalid
  bindings do not propagate types. Added schema-one local_bindings inspection
  metadata with lexical occurrences, preserving shadowed names and widening.
- Added source-range, Unicode/CRLF, shadowing, unknown-type and CLI regressions.
  Generic metadata fixtures retain their original annotations and now expect
  the corresponding local annotation diagnostic.
- Remaining: implement named application types and unresolved expression support;
  explicit rejection is not a substitute for those features or runtime execution.

## 2026-10-05: Boolean guards in application inspection

- Validation: **278 library + 42 CLI = 320 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-logical-guards-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed.

- Reproduced rejection of a valid mixed comparison/logical condition. Application
  expressions now support the existing && and || operators with executable
  precedence: ||, &&, comparisons, addition/subtraction, multiplication/division.
- Both operands must have known Bool types to propagate a Bool result. Known
  invalid operands use E4121; unresolved conditions retain E4125. Both sides are
  inspected statically even when runtime short-circuiting could skip one side.
- Added operator precedence, source-range, nested-call ordering, unresolved-call
  and structural-depth regressions, plus valid/invalid CLI coverage. Updated the
  application-functions example with a combined guard. No unary syntax or new
  execution semantics were introduced.
- Remaining: named application interfaces and broader structured application
  syntax/type validation, runtime execution and publication infrastructure.

## 2026-10-04: Exported cross-file application functions (G11 implementation contract)

- Validation: **275 library + 42 CLI = 317 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-function-imports-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed.
  Optimized build passed the exported import example and declaring-file JSON
  assertions; private access and argument mismatch failures returned the expected
  exit 1 with E4133/E4129 in the negative fixture.

- Recorded the user's affirmative continuation as approval of the concrete
  Option A proposal. Added top-level export fn recognition and multi-segment
  qualified calls such as app::helpers::format through existing direct imports.
- Project inspection reads one source snapshot per discovered file, collects
  interfaces from fully parsed files and then checks bodies against direct exported
  interfaces. Cycles do not recursively load bodies; duplicate imports are
  idempotent. Bare helpers remain in their own file and imports are nontransitive.
- Imported signatures retain canonical declaring files. JSON ordinary-call records
  add declaration_file while preserving caller/argument locations. Duplicate or
  partially parsed declarations do not provide selectable exported interfaces.
- Added positive/negative CLI fixtures, examples/application-imports, and regressions
  for private/nontransitive access, cycles, duplicate imports, lexical/module
  namespace separation, owner-correct errors and invalid export interfaces.
- Remaining: named application interfaces, complete application parsing/typing,
  runtime execution and package publication. Existing executable package imports
  and service visibility rules remain separate.

## 2026-10-04: Unused ordinary parameter annotation validation

- Validation: **270 library + 42 CLI = 312 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-ordinary-annotations-tests.log`).
  The pre-fix regression reproduced zero diagnostics instead of two. Formatting
  and whitespace checks passed; strict all-target/all-feature Clippy passed.

- Added E4134 for unresolved ordinary parameter annotations even when no call
  reaches the function, applying accepted G11 implementation contract. Diagnostics retain the owning
  declaration range and are emitted once per unresolved parameter.
- Added regression and CLI coverage for Text/Any annotations; scope-only project
  fixtures now use canonical String annotations so their original receiver and
  shadowing assertions continue to isolate those rules.
- Reviewed G11 implementation contract/0009 before cross-file ordinary work. Their existing service
  and type import rules do not specify ordinary callable visibility/spelling.
  Prepared G11 implementation contract with exported module-qualified calls and requested approval
  under AGENTS.md; no imported-call syntax or visibility was silently selected.
- Next: implement approved cross-file function import semantics after a decision;
  named application types and full execution remain unfinished.

## 2026-10-04: Explicit ordinary call resolution and JSON inspection

- Validation: **269 library + 42 CLI = 311 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-call-inspection-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed; doc stage
  completed with 0 tests.
  Optimized build checks verified valid stdlib inspection metadata and the expected
  three E4133 failures/unresolved records for the negative call fixture.

- Reproduced silently accepted missing, misspelled stdlib and locally shadowed
  callees (zero instead of three diagnostics). Retained unresolved bare/qualified
  and computed call records; opt-in checking now emits E4133 at whole call ranges.
  Existing member-call receiver boundaries remain separate.
- Added schema-one `ordinary_calls` metadata for resolved ordinary/builtin and
  unresolved calls, containing declared return types, argument evidence, reasons
  and source ranges. Only fully inspected files contribute; resolved signature
  metadata is explicitly not proof that a call's arguments validate.
- Added Unicode/CRLF range, nested/computed-call, mixed-coverage JSON tests and CLI
  checks. Updated shadowing/duplicate tests to require the new unresolved-call
  diagnostic while preserving their original resolution assertions.
- Remaining: implement cross-file ordinary resolution and general callable/type
  semantics rather than treating these explicit rejections as feature completion.
  Application runtime, native testing and registry publication remain unfinished.

## 2026-10-04: Application stdlib contract resolution

- Validation: **267 library + 42 CLI = 309 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-application-stdlib-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed; doc stage
  completed with 0 tests. A compiled stdlib smoke program produced identical
  interpreter/JavaScript output (`value: 12`, `5`).
  Optimized build passed the application-functions check; the invalid stdlib
  fixture returned exit 1 with the expected E4129/E4128/E4130 diagnostics.

- Reproduced lost result evidence for std::len/std::to_string/print calls. Qualified
  expression nodes now retain names as well as spans; the existing Rust-owned
  registry supplies builtin signatures and the bare print compatibility alias.
- Builtin arity, known argument types and unresolved arguments use the ordinary
  checker diagnostics. Builtin Any slots are explicit metadata and never grant
  wildcard behavior to a user annotation. Validated builtin results propagate
  into application expressions, locals and return contracts.
- Added E4132 for ordinary declarations colliding with builtins. Local bindings
  still shadow bare print. Regression coverage includes result types, invalid
  calls, unresolved arguments, shadowing and user Any rejection; added CLI fixture
  and upgraded the application-functions example to use std::to_string.
- Remaining: cross-file ordinary calls, named application types, complete unknown
  name/expression resolution and runtime execution. No new stdlib runtime APIs
  were introduced and this does not complete M12.

## 2026-10-04: Ordinary application functions and contracts

- Validation: **264 library + 42 CLI = 306 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-ordinary-functions-tests.log`).
  Strict all-target/all-feature Clippy, formatting and whitespace checks passed;
  documentation test stage completed with 0 tests.
  The optimized release build checked `examples/application-functions` successfully;
  the negative ordinary-call fixture returned exit 1 with the expected five codes.

- Reproduced missing result types for forward ordinary calls. Reused the existing
  structured parser in signature collection and body inspection passes, retaining
  public entry points. No separate line-scanned function resolver was introduced.
- Added same-file primitive interfaces and ordinary call records. Forward and
  mutually recursive calls propagate validated results through conditions, locals,
  service arguments and returns. Lexical bindings shadow function names; duplicate
  names supply no selectable signature. Task/service names remain separate.
- Added E4127 duplicate declarations, E4128 call arity, E4129 argument mismatches,
  E4130 unresolved call contracts/arguments and E4131 ordinary return failures.
  Ordinary returns use the existing conservative branch/loop completeness rules.
- Added recursion, shadowing, duplicate, call-boundary, source-range and return
  regressions, CLI positive/negative fixtures, and `examples/application-functions`.
  The existing generic metadata fixture now also reports its previously unchecked
  ordinary return expression; its original raw metadata remains intact.
- Remaining: cross-file/qualified ordinary calls, named application types and
  general unresolved expression handling. Same-file body validation does not
  implement the application runtime or complete M12.

## 2026-10-04: Explicit unresolved condition and return diagnostics

- Validation: **259 library + 42 CLI = 301 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-unresolved-types-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed.

- Reproduced silent acceptance of unresolved conditions/service returns (zero
  instead of three diagnostics). Added E4125 for unresolved condition types and
  E4126 for unresolved service return types, retaining expression source ranges.
- These are incomplete-validation errors, distinct from known mismatches.
  Complete syntax coverage can coexist with failed type validation. Ordinary
  project scans and raw inspection remain separate from opt-in contract checks.
- Added project regression and human/JSON CLI coverage. Ordinary calls, named
  application types and other unresolved expressions still need actual resolution;
  this change does not claim full type checking or runtime readiness.

## 2026-10-04: Structured application control flow

- Validation: **258 library + 42 CLI = 300 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-control-flow-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed.

- Reproduced rejection of a valid conditional service-call body before extending
  structured inspection to if/else-if/else and while. Calls, local types and
  returns are retained in each lexical block; malformed bodies still reject the
  entire file. Older incomplete-coverage fixtures now use malformed conditionals.
- Function inspection retains a conservative return-path result. E4123 requires
  both conditional arms to return; loops may execute zero times, and a later
  unconditional return can establish completeness. E4124 identifies known
  non-Bool condition expressions. Unknown condition types remain unresolved.
- Added tests for conditional paths, loops, scope isolation, bounded else-if
  chain depth and CLI coverage/diagnostics. No runtime execution is added.
- Next: resolve unknown expressions and ordinary calls; complete application
  parsing/typing and runtime remain open before version 1.0.

## 2026-10-04: Missing returns in supported service bodies

- Validation: **255 library + 42 CLI = 297 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-missing-returns-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed.

- Reproduced a non-Unit service body accepted without a return. Added E4123 at
  the full function range when a resolved non-Unit implementation has no explicit
  return. Unit bodies and external declaration-only contracts remain exempt.
- The rule relies on the inspector's restricted straight-line statements and
  unconditional nested blocks. Branches/loops still reject full-file inspection
  with E4096; this is not general control-flow analysis. Unknown return expression
  types remain unresolved rather than being treated as compatible.
- Added regression and CLI coverage for missing returns, nested returns, Unit
  bodies, declaration-only contracts, unknown expressions and diagnostic spans.
- Next: structured control-flow inspection, unresolved return expressions and
  ordinary function result types. Full application typing/runtime remain unfinished.

## 2026-10-03: Explicit service implementation returns

- Validation: **254 library + 42 CLI = 296 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-service-returns-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed.

- Reproduced three missed return mismatches (zero diagnostics instead of three).
  Function inspection now retains explicit return type evidence and source ranges,
  resetting it between declarations and respecting nested lexical scopes.
- Resolved service implementations compare known returns with their owning
  file/service contract. E4122 identifies incompatible expressions or bare return
  keywords. Bare returns are Unit; Int-to-Float widening remains valid.
- Added regressions for return ranges, scope shadowing, unknown expressions,
  declaration isolation, default Unit contracts and CLI reporting.
- Remaining: missing-return/return-path checks, unknown return expression types,
  ordinary function results and full implementation validation. No execution
  support or complete M12 claim is implied.

## 2026-10-03: Service call result propagation

- Validation: **252 library + 42 CLI = 294 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-service-results-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed.

- Reproduced missing diagnostics for an imported Float-returning service used
  directly and through a local in an Int argument position (zero instead of two).
- Project inspection now supplies canonical resolved contracts to expression
  typing. Existing public source/body inspection entry points retain their
  signatures and remain contract-free unless called through project inspection.
- Call results propagate only for visible unshadowed/unambiguous services with
  correct arity and known compatible arguments. Invalid/unknown calls do not
  produce misleading downstream type errors. Added imported-call, shadowing,
  invalid-inner-call, unknown-argument and CLI regressions.
- Remaining: ordinary function call results, named application types, service
  implementation return/body validation and execution. This does not complete M12.

## 2026-10-03: Primitive compound expression checking

- Validation: **250 library + 42 CLI = 292 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-compound-types-tests.log`). Strict
  all-target/all-feature Clippy, formatting and whitespace checks passed. Added
  `docs/course/service-argument-types.md` for the verified checker subset.

- Reproduced missing Float type evidence for a mixed numeric service argument.
  The application expression representation now retains binary operators and
  propagates primitive results into arguments and inferred/annotated locals.
- Matched existing scalar rules for arithmetic, numeric widening, String `+`,
  numeric/String ordering and numeric/String/Bool equality. Known invalid operands
  produce E4121 at their expression range; unresolved operands remain unknown.
  Invalid inner expressions do not produce cascading outer type errors.
- Added result-type, nested-invalid-expression and CLI coverage for valid and
  invalid compound arguments. This is type validation, not evaluation: overflow,
  division by zero, call-result resolution and complete body typing remain outside
  this application-checking slice.

## 2026-10-03: Primitive annotated local initializers

- Validation: **248 library + 42 CLI = 290 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-local-initializers-tests.log`).
  Strict all-target/all-feature Clippy, formatting and whitespace checks passed.

- Reproduced two missing diagnostics for an incompatible String initializer and
  a widened Float local passed to an Int service parameter (zero instead of two).
- Added retained initializer mismatch records to function inspection and E4120
  diagnostics through opt-in service checking. Known compatible primitive
  initializers propagate the declared type, preserving Int-to-Float widening.
  Invalid initializers do not cause misleading downstream argument errors.
- Added regressions for unknown initializers/annotations, diagnostic spans,
  per-function isolation, valid String initializers and CLI error behavior.
- Remaining: compound expressions, unknown initializer resolution, named
  application types and complete implementation typing. Ordinary project checks
  remain partial wiring checks; `inspect_body` remains a call-inspection API.

## 2026-10-03: Lexical service argument types

- Validation: **246 library + 42 CLI = 288 passed**, no failures/skips, with
  required Windows CLI execution (`target/v1-service-variable-tests.log`).
  Strict all-target/all-feature Clippy, formatting and whitespace checks passed.

- Extended the existing application scope with optional primitive binding types;
  retained the untyped binding API and literal evidence field. Argument records
  expose additional binding evidence through `resolved_type()`.
- Primitive declaration parameters and unannotated locals initialized from known
  literals/bindings now participate in E4119 service argument checks. Reverse
  lexical lookup respects initializer visibility, nested scopes and unknown
  bindings that hide outer known types.
- Added a nested-scope regression and CLI cases for parameter/copy mismatches and
  valid inner shadowing. Annotated locals conservatively remain unresolved until
  initializer compatibility is validated; no unknown type is treated as proof
  of compatibility. Compound expressions and implementation typing remain next.

## 2026-10-03: Literal service-call argument validation

- Reproduced acceptance of `mail.send((true))` for a String parameter (expected
  one diagnostic, received zero). The inspector now retains positional literal
  type evidence and argument ranges, including parentheses and nested calls.
- Resolved service contracts reject literal mismatches with E4119. Existing
  Int-to-Float widening is accepted; arity failures do not cascade into type
  errors. Receiver shadowing and unresolved receivers retain their prior rules.
- Added CLI fixtures for String/Int/Float/Bool mismatches and valid widening,
  plus regressions for argument spans and deliberately unresolved expressions.
- Full Windows suite passed: 244 library and 42 CLI tests, no failures/skips,
  with required CLI execution (`target/v1-service-arguments-tests.log`). A further
  argument-evidence regression was added and checked separately.
- Remaining: variables, compound expressions, implementation return/body types,
  named application types and runtime execution. Literal success is not complete
  argument validation; JSON schema and syntax coverage semantics are unchanged.

## 2026-10-03: Resolved primitive service signatures

- Added `project::service_types` with typed parameters/operations, canonical
  service ownership and declaration spans. Only fully resolved contracts enter
  the typed result. Unit, Bool, Int, Float and String are supported; omitted
  returns resolve to Unit. Missing annotations retain E4097, unresolved types
  use E4117 and owner-path failures use E4118.
- Connected signature diagnostics to opt-in `check --service-calls`. Reproduced
  the missing integration first: the regression expected two unresolved-type
  diagnostics and received zero. Ordinary scanner metadata and JSON schema 1
  remain unchanged. Added `examples/service-contracts` as a checker-only example.
- Coverage includes all five primitives, default returns, invalid-operation
  omission, canonical identities, missing annotations/owners, CRLF/Unicode
  declaration spans and CLI JSON/exit behavior. Existing arity fixtures now use
  supported primitive contracts; the generic metadata fixture remains intact.
- Validation: **243 library + 42 CLI = 285 passed**, no failures or skips, with
  `SOVRA_REQUIRE_CLI_EXECUTION=1`; see `target/v1-service-signatures-tests.log`.
  Strict all-target/all-feature Clippy and formatting passed; doc stage: 0 tests.
- Remaining: retain argument expressions for type checking, connect application
  named types and check implementation bodies. This does not complete M12 or
  supply application execution or registry publishing for version 1.0.

## 2026-10-03: Module-scoped named types and iterative alias resolution

- **Upgrade:** Added a dedicated type-scope resolution pass under accepted G11 implementation contract's declaring-module rule. It rewrites module-local type references in
  signatures, record fields, aliases, local annotations and constructors before
  validation. The caller's parsed AST and source spans are preserved; the typed
  program retains qualified identities and resolved scalar alias targets.
- **Compiler/linker:** Removed globally flattened bare module types from semantic
  registries and lowering metadata. Separate modules can independently declare
  `Point`/`Scalar`; root declarations cannot capture their signatures/fields.
  Package interfaces and record relocation now use the validated scoped program,
  preserving module/package nominal identity and private package boundaries.
- **Crash fix:** A 20,000-alias source reproduced Windows stack overflow
  (exit 3221225725) in the prior debug compiler. Replaced recursive alias chasing
  with an iterative cached walk and sorted traversal. Scalar alias targets are
  flattened in validated metadata so lowering does not repeat long chains.
  Root-record alias paths are retained when flattening could rebind a shadowed
  name on re-analysis. Existing unknown/cycle/duplicate codes remain stable.
- **Coverage:** Repeated names across modules and root, Float alias widening,
  cross-module nominal mismatch through a dependency, bare-name leakage,
  duplicates/builtin names/unknowns/cycles, input/span preservation and idempotent
  analysis. Added a 4,096-alias unit regression and 20,000-alias CLI check/run/IR/JS
  build regression. `examples/scoped-types` is executed in both engines and CLI.
- **Validation:** **241 library + 42 CLI = 283 passed**, no failures/skips, with
  strict CLI execution (`target/v1-type-scopes-tests.log`). Strict all-target/
  all-feature Clippy, formatting, doc stage (0 tests) and diff checks passed.
  Debug and optimized builds now check the previously crashing 20,000-alias
  source. The optimized scoped-type example prints `1.5`, `1.5`, `1`, `root`.
- **Compatibility/limits:** Leaked bare module type names must become qualified
  references. Existing qualified same-file record/alias access is preserved;
  this does not add a new same-file visibility policy or exported alias syntax.
  Package consumers still require explicit record exports/direct imports.
  Full retained expression typing, application checking/runtime, native tests,
  registry publication and G08 implementation contract compound-value semantics remain unfinished.
- **Next:** Build retained typed application/service declarations on the scoped
  type foundation and continue production correctness work. Version-one scope
  remains the full platform and third-party publishing, not this compiler slice.

## 2026-10-03: Close compound and control-flow depth-guard gaps

- **Reproduced:** A parser regression accepted an array tree beyond depth 128;
  a public-AST regression accepted an over-depth expression in an else body.
  Inspection also found unchecked field/index chains, source block recursion
  and assignment targets in the semantic preflight.
- **Fixed:** Applied accepted G07 implementation contract's existing limit to square brackets and
  braces before recursive source parsing, and checked array/record/field/index
  node depth before wrapping children. Semantic preflight now uses a borrowed
  statement worklist for both branches and loops, checks targets and values,
  and bounds nested blocks. E2007/E3018 remain the corresponding diagnostics.
- **Coverage:** Boundary tests, public-AST regressions, CLI checks/run/build/JS
  rejection and exact JSON ranges for 2,048-level compound/control-flow inputs.
  Extended the shared CI/candidate probe with arrays and if/while block shapes.
- **Validation:** **235 library + 40 CLI = 275 passed**, no failures/skips, with
  strict CLI execution (`target/v1-compound-depth-tests.log`). Formatting,
  strict all-target/all-feature Clippy, doc stage (0 tests) and whitespace checks
  passed. Debug and optimized Windows GNU builds each passed all **84** depth
  probe cases; logs: `target/v1-depth-debug.log`, `target/v1-depth-release.log`.
- **Limits/next:** This enforces the existing structural bound, not a total
  runtime/allocation budget or unrestricted public-AST destruction guarantee.
  Hosted platform/MSRV evidence and full application/library-publishing gates
  remain open. Compound-copy/equality semantics still await G08 implementation contract approval;
  further independent compiler correctness work can proceed meanwhile.

## 2026-10-03: Whole-array numeric conversion correctness

- **Reproduced:** Type checking accepted replacing a Float array with an Int
  array, but both engines retained integer leaves. A regression obtained `1`,
  `2`, `3`, `4` where Float division required `1.5`, `2.5`, `3.5`, `4.5`.
  Nested array construction and row replacement had the same missing conversion.
- **Fixed:** Lowering uses retained destination types for assignments and array
  elements, emitting `WidenFloatArray { depth }` for compound conversion. Both
  engines traverse iteratively, preserve shape and empty arrays, and reject
  invalid public IR with matching errors. JavaScript conversion builds new
  numeric arrays so it cannot change a source Int binding.
- **Coverage:** Whole-array replacement, mixed nested arrays, row replacement,
  empty replacements, source binding preservation and six malformed-IR cases.
  Removed redundant Float flags from lowering bindings now that retained value
  types drive conversion. Added an arrays lesson and updated the IR/spec contract.
- **Validation:** Strict CLI execution full suite: **233 library + 40 CLI = 273
  passed**, zero failures/skips (`target/v1-array-widening-tests.log`). Formatting,
  strict all-target/all-feature Clippy, doc stage (0 tests) and diff checks passed.
- **Pending:** Requested explicit clarification whether “NEXT” approves G08 implementation contract
  option A. Its compound copy/equality decision remains unimplemented pending
  that answer; numeric widening implements existing compatibility rules only.
  Full application/platform publication gates remain open.

## 2026-10-03: Full-platform v1 scope and retained lowering type facts

- **Release contract:** User explicitly selected full application platform and
  third-party library publishing before version 1.0. Corrected compiler-only
  release claims in README/changelog/draft notes and added V1_DELIVERY_GATES.md.
  Cargo's existing 1.0.0 target version is unchanged. No publication occurred.
- **Confirmed bug/fix:** A new six-case regression reproduced lost Float
  widening through record fields, factory returns, mixed arrays, copied arrays
  and indexing: expected `1.5`/`2.5`, obtained `1`/`2`. Lowering now retains
  alias-resolved field/return/array type facts through local scopes, rather than
  relying only on a set of Float-returning function names. Both execution engines
  pass the regression. Qualified imported factory/field inference is also covered.
- **Verification:** Full strict-execution Windows suite passed **231 library +
  40 CLI = 271 tests**, no failures/skips (`target/v1-type-facts-tests.log`).
  Strict all-target/all-feature Clippy passed. Package regression was extended
  after that run and verified separately; formatting and doc checks also passed.
- **New blocking decision:** An isolated copy/mutation probe printed `1` in the
  interpreter and `2` in JavaScript. G08 implementation contract proposes independent compound
  values and nominal record/content equality; explicit approval requested under
  AGENTS.md's memory/type-semantics rule. This was not silently resolved by
  choosing either engine. Ordinary whole-array numeric conversions and broader
  retained semantic typing still require further correctness work.
- **Next:** Implement approved compound semantics with differential regressions,
  then module-local type resolution and the structured M12/application/library
  milestones. Version one is not ready for publication; hosted platform/MSRV,
  native tests, application runtime and registry workflows remain incomplete.

## 2026-10-03: Implemented approved exported-record package interfaces

- **Decision:** User approved G12 implementation contract option A: explicit `export struct`, qualified
  consumer types/construction, private unexported records and nominal identity.
  Public fields are readable/constructible now; future explicit field visibility
  and encapsulation remain possible under a compatibility design.
- **Implementation:** Parser/AST retain record exports. Package compilation checks
  dependencies before consumers and transports canonical record identities and
  resolved field metadata. Exported signatures and fields resolve in the library;
  E4116 rejects private-record leaks. Aliases and diamond paths preserve identity,
  while unrelated packages with identical record names/layouts remain distinct.
  Qualified constructors preserve Float field widening in IR and both engines.
- **Regression evidence:** A direct field-division test initially produced `1`
  instead of `1.5`; alias-aware field metadata fixed constructor widening.
  Added valid/invalid export syntax, qualified annotations/construction, field
  validation/access, private annotations/construction/leaks, distinct same-name
  records, cross-package mismatch, alias identity, nested transitive records,
  consumer name collisions and diagnostic file/range coverage. The CLI example
  now checks/runs/builds records and executes emitted JavaScript with Node.
- **Verification:** `SOVRA_REQUIRE_CLI_EXECUTION=1 cargo test --locked --all-targets
  -- --nocapture`: **230 library + 40 CLI = 270 passed**, zero failures or skips;
  evidence `target/exported-records-tests.log`. Strict all-target/all-feature
  Clippy, formatting, doc tests (0 cases) and diff whitespace checks passed.
- **Limits:** Local path packages only. Existing same-file type lookup still
  shares bare module type names and rejects duplicate local module type names.
  No exported aliases, field mutation, new recursive-type support, registry or
  publishing was added. M12 and production readiness remain incomplete.
- **Next:** Harden module-local named-type scope resolution incrementally, then
  continue the library/application roadmap without changing nominal semantics.

## 2026-10-03: Proposed exported-record interface decision

Before extending E4116 into usable package record interfaces, inspected accepted
G11 implementation contract/0010 and the struct parser/AST. Nominal identity is approved, but record
export syntax, qualified type spellings and consumer field visibility are not.
Created G12 implementation contract with a concrete recommended `export struct` rule, qualified
constructor/annotation examples, private-type leakage checks and acceptance tests.
Alternative B permits opaque values accessed only through exported functions.
No syntax or runtime changes were made, and no tests were rerun for this
documentation-only proposal. Next: obtain the required design choice, then
implement the selected boundary while preserving the E4116 guard until verified.

## 2026-10-03: Resolve imported scalar aliases in their owning package

Two regressions reproduced unsound package signature handling: a consumer's
`Shared = Bool` alias changed a library's `Shared = Float` parameter, accepting
a Boolean that failed at runtime; unrelated records with the same name were
accepted across a package boundary. Imported function signature copies now resolve
scalar aliases using the declaring package's type environment before consumer
analysis and lowering. Valid scalar alias calls preserve Float inference and
widening without requiring consumer redeclarations.

Imported non-scalar signatures now fail explicitly with E4116 at the declaring
library annotation until package-qualified nominal identity is implemented.
This does not implement record import/export semantics. Original library bodies
continue through semantic checking; normalized signature copies do not execute.
Public compiler-stage APIs and standalone behavior remain intact.

Validation: both regressions failed before the fix. All 224 library and 40 CLI
tests passed on Windows (264 total), with mandatory CLI execution and no skips.
The scalar alias regression compares interpreter and emitted JavaScript output.
Strict Clippy, formatting and the doc-test stage passed (zero doc tests).
Evidence: target/imported-signature-tests.log. Next: carry package-qualified
record identities and field metadata through imported signatures before enabling
record-valued package interfaces; keep E4116 until that path is complete.

## 2026-10-03: Preserve imported Float return types during lowering

Re-audited the updated workspace before continuing package work; preserved its
records, arrays, control-flow and local numeric-widening changes. Current baseline
was 221 library and 40 CLI tests. A new package regression reproduced a gap:
an inferred mutable local initialized from an imported Float-returning function
lost Float lowering metadata, so reassignment to 3 followed by division by 2
produced 1 instead of 1.5. Inferred array construction had the same problem.

Package lowering now receives imported function signatures and includes explicit
Float returns in its inference context. Standalone `ir::lower` retains its public
API and behavior. The regression verifies both interpreter and generated JavaScript
outputs. Grouped shared statement type information into an internal context to
resolve the strict-Clippy argument-count failure in the updated lowering code.
Corrected stale package status documents; user-defined exported type identity,
lockfiles and publication remain unfinished.

Validation after all code changes: 222 library and 40 CLI tests passed on Windows
(262 total), mandatory CLI execution enabled, no skips. Formatting, strict Clippy
and diff whitespace checks passed; the doc-test stage passed with zero tests.
Evidence: target/package-float-final-tests.log. Next: resolve exported signatures
in their defining package's type environment, without capturing consumer aliases,
before claiming user-defined types cross package boundaries safely.

## 2026-10-03: Numeric widening on reassignment and mixed arrays

Fixed a runtime mismatch where assigning an Int to an existing Float binding
skipped conversion and changed subsequent arithmetic to integer semantics.
Lowering now retains Float-ness for local bindings and inserts widening for
assignments, including aliases and values inferred as Float. Inferred array
elements are unified to Float when any element is Float, including when the
first item is Int. Lowering widens Int elements during construction and Int
values on indexed writes. Float-typed record fields now widen compatible Int
values during record construction. Float-returning calls and indexed reads
participate in local Float inference.

Regressions initially reproduced integer division after Float reassignment and
an Int-first mixed array retaining an Int element type. Coverage now compares
interpreter and JavaScript results for local and indexed writes, mixed array
construction, Float record fields and type rejection when assigning Float to an
Int binding.

## 2026-10-03: Float widening for reassignment and arrays

Fixed another gap between accepted Float compatibility and generated runtime
values. Assignments to Float-typed mutable locals now widen Int values before
storage, including aliases and inferred Float locals. Inferred Float arrays now
widen compatible Int elements during construction and widen Int values written
through indexed assignment. Float-returning calls are tracked so inference
continues across call-to-local and array-element boundaries.

The regression verifies fractional division after annotated, inferred and
indexed reassignment, plus an Int element in an array inferred as Float. The
interpreter and JavaScript backend produce identical results. Formatting,
all 220 library tests and all 40 CLI tests passed on Windows (260 total).
Strict Clippy, `cargo fmt --check` and `git diff --check` passed.

## 2026-10-02: Lexical shadowing across control-flow blocks

Fixed a semantic/runtime mismatch: semantic analysis already checked `if` and
`while` bodies in child scopes, but lowering stored shadowed declarations under
the outer variable's runtime name. The interpreter and JavaScript backend
therefore overwrote the outer value. Lowering now assigns an internal runtime
name when a declaration shadows a visible local and lowers each branch/loop
body with an independent name environment. Assignments to outer mutable names
continue to target the outer binding.

The regression initially reproduced the incorrect outer-value overwrite and
now checks branch and loop shadowing in both execution engines. Formatting,
all 219 library tests and all 40 CLI tests passed on Windows (259 total).
Strict Clippy, `cargo fmt --check` and `git diff --check` passed.

## 2026-10-02: Float alias widening at typed boundaries

Fixed a mismatch where semantic analysis accepted Int-to-Float widening through
aliases, but IR lowering emitted conversion instructions only for annotations
spelled exactly `Float`. Lowering now resolves declared alias chains and emits
the same conversions for Float aliases on parameters, local bindings and return
values. Alias cycles and unresolved aliases remain semantic errors and are not
treated as valid widening types.

A regression reproduces loss of precision with an integer beyond binary64's
exact-integer range, checking chained aliases across all three boundaries in
the interpreter and generated JavaScript backend. Formatting, all 218 library
tests and all 40 CLI tests passed on Windows (258 total). Strict Clippy,
`cargo fmt --check` and `git diff --check` passed.

## 2026-10-02: Short-circuit Boolean expressions and backend branches

Added Boolean-only `&&` and `||` with conventional precedence and branch-based
short-circuit lowering. The JavaScript backend now dispatches IR instructions
by program counter, supporting conditional and loop branches instead of
rejecting them. Interpreter and JavaScript both permit a jump to the
instruction-count boundary, and validate conditional jump targets consistently
whether or not the branch is taken.

Regressions cover precedence, invalid operand types, skipped side effects,
logical combinations, `if`/`while` execution and interpreter/Node output parity.
Formatting passed; all 217 library tests and 40 CLI tests passed on Windows
(257 total), including the Node-backed parity checks. Strict Clippy and
`git diff --check` passed.

## 2026-10-02: Branch-aware non-Unit return completeness

Replaced the prior “contains any return” check with definite-return analysis
over statement sequences. An `if` guarantees a return only when it has an `else`
and both blocks guarantee a return; nested conditionals compose. Loops are
conservatively not treated as guaranteed to execute. Non-Unit functions that
can fall through now report the existing E3013, while Unit behavior and
diagnostic codes remain unchanged.

Regressions cover missing `else`, a non-returning alternate branch, return-only
loops, complete two-branch conditionals, nested branches and `else if`.
Formatting, strict Clippy, all 213 library tests and all 40 CLI tests passed on
Windows; `git diff --check` passed.

## 2026-10-02: Executable record construction and field access

Completed the previously parsed/type-checked-only record path. Lowering now
emits explicit record construction and field-load instructions. The interpreter
stores nominal record values with construction-order fields; the JavaScript
backend emits equivalent records, validates malformed public-IR field accesses,
and renders nested records and arrays consistently with interpreter output.
Records pass through locals, aliases, function parameters and return values.
Field mutation remains unsupported. The added runtime representation exposed
host-stack exhaustion at the documented 256-call limit, so interpreter calls
now use an explicit call-frame stack rather than Rust recursion; language-level
call-depth errors remain unchanged.

Added an executable records example, a course lesson, and tests spanning nested
records, aliases, function boundaries, interpreter/Node output parity, and CLI
check/run/IR/JS commands. Formatting, strict Clippy, all 213 library tests and
all 40 CLI tests passed on Windows. The Node-backed tests executed successfully.

## 2026-10-02: Mutable array write-back and index parity

Hardened the in-progress array/mutability slice. Indexed assignment now requires
a directly named mutable binding; immutable arrays report E3011 and nested
indexed writes report E3003 instead of producing lossy lowering. Lowering stores
the updated array back into its binding and consumes the store result, preventing
stale reads and operand-stack residue. The JavaScript backend now validates
array/index kinds and bounds consistently with the interpreter for both reads
and writes.

Added semantic and execution regressions for successful mutation, immutable
assignment, nested-write rejection, element type mismatch, backend parity and
negative indices. A Unit-returning helper regression also confirms assignment
does not leave a value on the operand stack. Formatting, strict Clippy, all 211
library tests and all 39 CLI tests passed on Windows; the backend parity test
executed with Node.js. Next: continue checking the type information lost between
semantic analysis and lowering before expanding collection behavior.

## 2026-09-28: Accepted local package graph foundation

User approved continuation after the G12 implementation contract A–C approval request. Recorded the
decision and implemented `project::packages::resolve`: reuses strict manifest
parsing with explicit dependency sections, canonical package/entry identities,
manifest-relative dependency paths, ordered aliases, iterative traversal,
diamond deduplication, cycle-chain diagnostics and a 1024-node bound. Manifest
and entry symlink escapes are rejected after canonicalization. Equal package
display names do not alias. No package scripts or source programs execute.

Ordinary manifest checking retains its unsupported-dependency error until linking
is implemented. The new Rust API validates metadata/graphs only; its success is
not source validation or usable package consumption. No fake CLI was introduced.

Validation: full Windows suite passed 192 library + 37 CLI tests (229), mandatory
CLI execution and no skips. An additional API-boundary regression passed afterward
(230 distinct Windows tests). Formatting and strict Clippy passed. A Unix-only
symlink escape regression was added but was not executed on this Windows host.
Evidence: target/local-packages-tests.log. Next: implement explicit executable
imports and package-aware semantic linking, preserving source provenance and
private visibility, then connect project check/run/build and a two-package example.

## 2026-09-28: Library ecosystem audit and executable module composition

Read the supplied ecosystem mission and audited source/compiler/runtime/CLI,
manifest/import handling, std registry, tests and examples before modifications.
Confirmed a current 224-test Windows baseline, superseding the supplied historical
158 count. Preserved all existing M12 work. Recorded IMPLEMENTED/PARTIAL/
EXPERIMENTAL/STUB/PLANNED boundaries in LIBRARY_ECOSYSTEM_ASSESSMENT.md and the
dependency chain/functional acceptance for real networking in
REAL_HTTP_APPLICATION_PLAN.md. No architecture rewrite or empty std-module split
was justified by the four-function registry.

Added examples/library-foundations/main.svr and a course lesson using only current
mod/export syntax, private helpers, arithmetic and string composition. Its new
CLI regression validates check, run, IR build, JS emission and actual Node output.
No language feature, builtin, package manager command or dependency capability
was added. Proposed G12 implementation contract defines local manifest sections, explicit executable
imports, isolation, graph-cycle policy and end-to-end acceptance for approval.

Final validation: 188 library + 37 CLI tests passed (225 total), no skips, with
mandatory CLI execution. Formatting, strict Clippy and doc-test stage passed.
Logs: target/library-audit-baseline.log and target/library-foundations-tests.log.
Next: obtain the explicitly required approval of G12 implementation contract before implementing
compatibility-affecting executable package imports. Package consumption and M12
are not complete; creating these files does not satisfy either milestone.

## 2026-09-28: Multiline application parameter lists

The project scanner now collects balanced parameter-list continuations for
functions, tasks, pages, views and service operations. Annotation enforcement
works across comments, blank lines and CRLF input. Service metadata spans cover
the collected signature; diagnostics still identify its opening line. Recovery
stops before a new declaration or block boundary instead of consuming unrelated
code. Nested function-like annotations retain their parameter grouping.

The multiline regression failed before implementation. Full Windows validation:
187 library and 36 CLI tests passed with mandatory CLI execution. An additional
focused recovery regression passed afterward (224 distinct tests total).
General multiline return annotations, nested application declarations and named
type resolution remain unfinished. M12 remains partial.

## 2026-09-28: Extend application parameter annotation enforcement

Recognized top-level function/task/page/view parameter lists now require explicit
annotations under G11 implementation contract, reporting E4097. Malformed signatures report E4098.
Scheduled task bindings and page routes are excluded from signature recognition.
Structured function/task/service inspection independently rejects untyped
parameters, so direct Rust API callers cannot bypass that rule.

Both new regressions failed before implementation. Full Windows validation passed
186 library and 36 CLI tests (222 total) with mandatory CLI execution. Strict
Clippy passed. The project scanner remains single-line and partial; this slice
does not establish named-type resolution or complete nested-declaration checking.
Next: structured application declaration parsing and accepted nominal type
resolution. M12 is not complete.

## 2026-09-28: G11 implementation contract accepted; service parameter annotations required

The user explicitly approved all six M12 checker-contract decisions. Recorded
acceptance without claiming completion. First implementation slice: project
service operations now require parameter annotations, reporting E4097 at the
original signature line. The structural parser still preserves omitted text for
diagnostics; annotation name resolution remains unfinished. Updated the metadata
fixture with an explicit Int parameter and added Rust/CLI diagnostic regressions.

The Rust regression failed before the fix. Full Windows suite: 184 library and
35 existing CLI tests passed; the newly added CLI regression then passed separately
(220 distinct passing tests). Mandatory CLI execution was enabled. Formatting
and strict Clippy passed. Next: extend annotation enforcement to remaining
application declarations and implement accepted nominal type/name resolution.
Default project checking is still partial until the broader G11 implementation contract work lands.

## 2026-09-28: Reject hidden declarations after inline operation bodies

Reproduced the contract scanner silently accepting `fn send() {} fn hidden() {}`
while indexing only `send`. Completed same-line bodies now reject trailing text
with existing E4027 and original file/line provenance. The boundary scan respects
nested braces, quoted strings and escapes, and permits the service closing brace.
Multiline bodies remain tracked by the existing scanner; this is not statement
validation or full application parsing.

The focused regression failed before the fix. Windows validation passed 183
library and 35 CLI tests (218 total), with mandatory CLI execution enabled.
Formatting and strict Clippy passed. Evidence: `target/service-tail-tests.log`.
Next: replace remaining line-oriented service declaration boundaries incrementally;
application signature-type resolution remains unfinished and M12 remains partial.

## 2026-09-28: Service body metadata across line breaks

Fixed service-operation metadata reporting `has_body: false` when an implemented
operation opens its body on the next substantive line. Blank lines and comments
are ignored; a semicolon, another declaration or the service closing brace ends
the pending signature association. Signature source locations remain unchanged.
This aligns scanner metadata with the existing structured inspector and introduces
no new syntax or type rules. The CLI metadata fixture now exercises this layout.

The focused regression failed before the fix. Full Windows validation passed
181 library and 35 CLI tests (216 total), with mandatory CLI execution enabled.
M12 remains partial; application signature types and wider declaration parsing
remain unfinished.

## 2026-09-28: Service-body project and CLI integration coverage

Verified imported service receivers inside operation bodies through the project
checker. Regression coverage checks E4094 argument counts, E4093 missing operations,
original UTF-8/CRLF byte spans and file provenance, qualified operation names,
parameter shadowing and independent sibling scopes. CLI JSON assertions verify
`mail.send` as the enclosing operation, service receiver classification, and exact
agreement between call and diagnostic locations. No implementation changes were
needed for these cases.

Validation: 180 library and 35 CLI tests passed on Windows (215 total), with
mandatory CLI execution enabled. Formatting and strict Clippy passed. Evidence:
`target/service-integration-tests.log`. M12 remains partial; next work is extending
structured application parsing and resolving application signature types under
documented language decisions.

## 2026-09-28: Explicit service implementation scopes and iterative AST ownership

Implemented user-approved G11 implementation contract. Structured project inspection parses service
operation bodies with file/import service visibility, independent parameter/local
scopes and explicit receivers. Records use qualified operation names. Unsupported
syntax discards the whole file; declaration-only operations emit no body record.
The CLI regression now reports E4093 for a missing operation inside a service body,
instead of rejecting that body with E4096. Source execution is unchanged.

Expression cloning now traverses iteratively. Added explicit consuming
Expression::drop_iterative and Program::drop_iterative APIs with a 10,000-node
regression. Ordinary Rust drop, Debug and equality still have recursive behavior;
this does not establish arbitrary-input resource safety for every public API.

Validation: 179 library and 35 CLI tests passed on Windows (214 total), with
SOVRA_REQUIRE_CLI_EXECUTION=1 and no skips. Formatting, strict all-target/all-feature
Clippy and diff whitespace checks passed. Service-scope regression failed before
the implementation and passed afterward. Evidence: target/service-scopes-tests.log.

M12 remains partial. Next: broaden service-body project integration coverage for
imported receivers, qualified JSON metadata and arity errors, then continue the
structured application parser and named-type resolution under documented decisions.


## 2026-09-28 — Iterative expression lowering

- **Changed:** Lowering now uses explicit visit/emit work items instead of
  recursive expression calls. Argument and binary operand order, widening sites,
  output IR and public stage signatures are preserved. Validated input is still
  required; direct lowering is not a semantic validator.
- **Coverage:** Added exact instruction-order/execution coverage before refactoring.
  A caller-built 10,000-node expression lowers and runs without native expression
  recursion; the test dismantles the owned AST iteratively to isolate lowering
  from the unresolved public AST recursive-drop behavior.
- **Additional fix:** Full testing exposed an existing parallel fixture-name
  collision (Windows AlreadyExists). Project test directories now include an
  atomic per-process sequence in addition to timestamp/PID.
- **Validation:** After the fixture fix, 176 library and 35 CLI tests passed
  (211 total), strict CLI execution enabled, no skips. Formatting and strict
  Clippy passed. The initial full run's fixture failure is not counted as a pass.
- **Next:** Ownership/drop and clone safety of caller-built ASTs remains open;
  runtime budgets and hosted platform verification also remain production gates.

## 2026-09-28 — Public AST semantic-depth preflight

- **Fixed:** Caller-built ASTs bypassed parser depth guards and could enter
  recursive semantic analysis/cloning. A borrow-only iterative preflight now
  returns E3018 for expression depth above 128, including module/private bodies.
  Checked `lower_program` inherits this validation; public signatures are intact.
- **Coverage:** Reproduced acceptance of a manually built depth-129 tree before
  the fix. Tests cover depth 128/129, module/top-level bodies, initializers,
  returns, expression statements, nested arguments and nested callees, including
  retained diagnostic spans and rejection by checked lowering.
- **Validation:** 174 library and 35 CLI tests passed (209 total), with strict CLI
  execution and no skips. Formatting and strict Clippy passed.
- **Limits/next:** Borrowed validation cannot protect caller-owned recursive
  drop/clone, and direct `lower` accepts publicly fabricated TypedProgram values.
  Its validated-input precondition is now explicit. Audit ownership/checked API
  boundaries before claiming complete AST resource safety.

## 2026-09-28 — Approved structural-depth limit implemented

- **Decision:** User explicitly approved the 128-depth policy in G07 implementation contract.
  Source and application parsers now enforce it; no unrestricted override added.
- **Implementation:** Shared iterative token preflight guards parentheses and
  application block nesting. Iterative child-depth inspection rejects binary,
  call and application member nodes before over-deep tree construction. Source
  parsing returns one E2007 at the relevant token without recovery cascades;
  application failures reject all file call records and surface CLI E4096.
- **Coverage:** Exact boundary/next-depth grouping, calls, binary chains, blocks,
  member chains, mixed block/group nesting and shallow 1024-argument lists.
  Boundary programs survive semantic analysis/lowering/interpreter execution.
  Subprocess tests cover check/run/IR/JS rejection, UTF-8/CRLF JSON locations and
  explicit incomplete application coverage for the former crash inputs.
- **Validation:** 172 library and 35 CLI tests passed (207 total), strict CLI
  execution enabled, no skips. Formatting and strict Clippy passed. Debug and
  optimized Windows GNU builds each passed 42 depth-probe assertions, including
  normal E2007 exits for all previously crashing depth-2048 shapes.
- **CI:** Platform CI now runs the asserting debug probe; candidate verification
  runs the optimized probe. Hosted platform/MSRV execution remains unverified.
- **Limits/next:** Source guards do not protect arbitrarily constructed public
  AST ownership/drop, cap total memory or impose runtime work/output budgets.
  Continue those audits independently; this is not full production readiness.

## 2026-09-27 — Measured compiler depth and proposed policy

- **Added:** Reusable Node subprocess depth probe with timeouts, bounded captured
  output and per-profile JSON results under target. It is diagnostic tooling,
  not a passing safety test; its exit success means only that probing completed.
- **Measured:** 60 check/build invocations across grouping, calls and binary
  chains at depths 32/128/256/512/2048. Windows GNU debug builds passed 24 and
  crashed with stack overflow on all six depth-2048 cases. Optimized builds
  passed all 30. rustc 1.98.1; no platform-independent crash threshold inferred.
- **Proposal:** G07 implementation contract recommends a fixed structural-depth bound of 128 with
  diagnostics before recursive parsing or construction of over-deep expression
  trees, including application inspection. Public AST/resource budgets remain
  separate work. No cap is implemented pending compatibility-policy approval.
- **Validation:** Debug/release builds and probe JavaScript syntax checks passed.
  No compiler source changed; the existing 203-test baseline was not rerun.
- **Next:** Obtain the design decision decision required by AGENTS.md, then implement guards
  with boundary, subprocess crash-regression and platform validation.

## 2026-09-27 — Resource audit and iterative source discovery

- **Changed:** Replaced recursive directory descent with a pending-directory
  worklist, retaining sorted source results, extension filtering and E4006 I/O
  errors. This removes native call-stack growth with directory depth; it does
  not impose a directory, memory or program-size budget.
- **Audit:** RESOURCE_BOUNDS.md records parser/grouping/call recursion, deep
  binary AST traversal/cloning/drop, application scopes, and unbounded runtime
  output/data. Existing call-depth enforcement is not a total execution budget.
  Compatibility-affecting caps require a concrete policy and review first.
- **Coverage:** Nested discovery through 48 levels, sibling/root source files,
  non-source filtering, sorted paths and missing-directory diagnostics.
- **Validation:** 169 library and 34 CLI tests passed (203 total), with strict CLI
  execution and no skips. Formatting and strict Clippy passed.
- **Next:** Measure compiler structural-depth failure modes in isolated processes
  and propose a tested limit/API policy covering downstream AST work as well as
  parsing. Production resource guarantees remain unfinished.

## 2026-09-27 — Escaped IR function lookup errors

- **Fixed:** Missing-function errors interpolated raw IR names into JavaScript
  strings. Quotes/newlines could break emitted syntax instead of reporting the
  interpreter's error. Messages now use the existing shared string escaper.
- **Coverage:** Reproduced the malformed JavaScript before the fix. Tests cover
  missing and successful calls for quote/backslash/newline/Unicode names, empty
  names and __proto__/constructor keys. Error assertions compare exact message
  values before Node's Windows newline formatting; wrappers preserve strict mode.
- **Validation:** 168 library and 34 CLI tests passed (202 total), strict CLI
  execution enabled, no skips. All 21 backend tests passed again after tightening
  the error assertion wrapper. Formatting and strict Clippy passed.
- **Next:** Parser/runtime resource-bound audit. Current IR hardening does not
  establish complete verification or production readiness.

## 2026-09-27 — Collision-free IR parameter encoding

- **Fixed:** Distinct public-IR names such as `a-b` and `a_b`, or two Unicode
  characters, were sanitized into identical JavaScript parameters and caused a
  strict-mode syntax error. Emission now uses unique positional parameter names
  and retains original names as escaped runtime-environment keys.
- **Coverage:** Reproduced the duplicate-parameter JavaScript failure before the
  fix. Differential execution checks argument identity for punctuation, Unicode,
  empty names, arguments, __proto__, constructor and quote/backslash/newline keys.
- **Validation:** 167 library and 34 CLI tests passed (201 total), with strict CLI
  execution enabled and no skips. Formatting and strict Clippy passed.
- **Next:** Complete the remaining IR name/error-escaping audit, then address
  compiler/runtime resource bounds. Source identifiers and public APIs are
  unchanged; production readiness remains incomplete.

## 2026-09-27 — Shared IR declaration validation

- **Fixed:** Public IR duplicate function names previously selected the first
  declaration in the interpreter and the last in JavaScript. A shared validator
  now rejects duplicate functions and duplicate parameter names before execution,
  including unused declarations. JavaScript emits an equivalent throwing program
  so its existing String-returning API is preserved.
- **Coverage:** Reproduced duplicate acceptance before implementation. Differential
  regressions cover duplicate main, ordinary and qualified helper names, and
  duplicate parameters in an unused function.
- **Validation:** 166 library and 34 CLI tests passed (200 total), with strict CLI
  execution enabled and no skips. Formatting and strict Clippy passed.
- **Next:** Audit backend parameter-name encoding and remaining IR identity
  invariants, then compiler/runtime resource bounds. No source syntax changed;
  general IR validation and production readiness remain incomplete.

## 2026-09-27 — Binary runtime-kind parity

- **Fixed:** JavaScript binary helpers now reject incompatible runtime kinds
  instead of silently coercing values or emitting host-specific TypeErrors.
  Preserve mixed numeric widening, string concatenation/scalar ordering,
  equality and interpreter division-by-zero precedence. Source semantics and
  public stage signatures remain unchanged.
- **Coverage:** Reproduced the Int-plus-Bool error mismatch before the fix.
  A differential matrix checks 396 combinations: eleven operators (including an
  unknown one) over Int, Float, Bool, String, Unit and zero operands. Both values
  and failure messages are compared against interpreter execution.
- **Validation:** 165 library and 34 CLI tests passed (199 total), strict CLI
  execution enabled, no skips. Formatting and strict Clippy passed.
- **Next:** Audit malformed-IR function identity and resource bounds; Float
  formatting/non-finite policy still needs an explicit decision. These tests
  improve supported-subset correctness, not full production readiness.

## 2026-09-27 — Numeric IR literal parity

- **Fixed:** JavaScript numeric conversion accepted malformed IR spellings that
  Rust rejected. Emission now parses i64/f64 with Rust, normalizes valid values,
  and emits execution-time errors matching the interpreter for invalid literals.
  Stage APIs and source literal syntax are unchanged.
- **Coverage:** Reproduced malformed empty-literal acceptance. Differential cases
  cover whitespace, hexadecimal/underscore spellings, Int bounds and malformed
  floats. Node value assertions cover signed/zero-padded integers, i64 minimum,
  infinity, NaN, signed zero and exponent spellings accepted by public IR.
- **Validation:** 164 library and 34 CLI tests passed (198 total), with strict CLI
  execution and no skips. Formatting and strict Clippy passed.
- **Next:** Audit binary runtime-kind compatibility and error parity. Non-finite
  Float/output policy and broader resource limits remain open production gates.

## 2026-09-27 — Builtin validation and call allocation guard

- **Fixed:** Generated JavaScript checks builtin arity using the Rust registry
  and rejects non-String `std::len` inputs instead of JavaScript coercion. The
  interpreter validates available stack arguments before allocating storage.
- **Reproduced:** Missing builtin arguments silently succeeded in JavaScript;
  `usize::MAX` IR argument count caused a capacity-overflow panic in Rust.
- **Coverage:** Differential cases cover zero/excess arguments for all builtins
  and the print alias, plus Int/Float/Bool/Unit inputs to len. An interpreter
  regression verifies extreme counts return stack-underflow errors without panic.
- **Validation:** 162 library and 34 CLI tests passed (196 total), with strict CLI
  execution and no skips; formatting and strict Clippy passed.
- **Next:** Malformed literal/runtime-kind parity and broader resource bounds.
  These fixes do not establish full IR validation or production readiness.

## 2026-09-27 — IR stack and name parity

- **Fixed:** Generated JavaScript now rejects empty/insufficient stacks for store,
  widening, binary, call and pop instructions with interpreter-compatible errors.
  Missing-name loads check property existence rather than silently yielding Unit.
  Empty-stack returns retain their existing Unit behavior.
- **Coverage:** Reproduced silent empty-stack pop success before the fix. A
  differential regression covers each affected instruction, a binary expression
  with only one operand, and a missing variable.
- **Validation:** 160 library and 34 CLI tests passed (194 total), with strict CLI
  execution enabled and no skips. Formatting and strict Clippy passed.
- **Next:** Audit builtin arity/runtime kinds, malformed IR literals and allocation
  bounds. These corrections do not constitute full public-IR validation or
  production readiness; source syntax and stage APIs are unchanged.

## 2026-09-27 — Production audit and first runtime invariant fix

- **Direction:** User requires production readiness; superseded the preview
  publication plan in README, release checklist/notes and current planning docs.
  Existing verification workflows remain useful but confer no release readiness.
- **Audit:** Added PRODUCTION_READINESS.md with code evidence, blockers,
  dependency-ordered work and testable acceptance gates. Preserve milestone
  numbering, implementation and truthful Partial/Experimental labels. Application
  typing/runtime and independent library publication are still substantial gaps.
- **Fixed:** JavaScript emitted from public IR silently accepted missing/excess
  user-function arguments that the interpreter rejected. Reproduced the missing
  argument bug before adding entry arity guards; no source-language semantics or
  public compiler APIs changed. Guards run before frame entry/parameter setup.
- **Validation:** 159 library and 34 CLI tests passed (193 total), with strict CLI
  execution enabled and no skips. Regression tests cover missing/excess arguments
  and invalid main arity, comparing interpreter and Node failure messages.
  Formatting, strict Clippy and the doc-test stage passed (zero doc tests).
- **Next:** Continue public-IR/backend invariant parity (stack underflow, missing
  names and runtime kinds), then resource-bound analysis and structured project
  typing. Float policies, service-body scope, new syntax and package contracts
  require concrete design review before semantic changes. Production is not yet
  achieved; hosted platform/MSRV evidence remains outstanding.

## 2026-09-27 — Candidate acceptance gates

- **Changed:** Candidate platform jobs now depend on a Rust 1.74 compile job.
  After archive creation, each job extracts a fresh copy and checks exact version,
  hello-world output, source JSON schema/success/diagnostics and generated
  JavaScript execution before uploading artifacts.
- **Validation:** Rehearsed the expanded packaging block on Windows against the
  optimized binary, with all assertions passing. The local rehearsal substitutes
  the Windows selector for PowerShell 5 and labels metadata local-dirty-rehearsal.
  No Rust source changed; the prior 192-test baseline remains applicable.
- **Unverified:** Hosted matrix/MSRV runs still require committed workflows.
  Remote repository/release-history reads were unsuccessful, so version and URL
  decisions remain open; no remote publication state has been inferred.
- **Next:** Confirm public repository and release version, then commit/review the
  candidate and execute hosted checks. No tag, push or publication was performed.

## 2026-09-27 — First developer-preview release preparation

- **Scope:** User selected a developer preview. Added explicit README limitations,
  draft standalone release notes and a release checklist; no publication occurred.
- **Infrastructure:** CI now configures Linux/Windows/macOS and Rust 1.74 checks.
  Strict CLI execution is enabled in CI so OS-blocked tests cannot silently pass.
  A manual candidate workflow runs checks, verifies Cargo packaging and creates
  target-named archives, checksums and commit metadata without publishing.
- **Packaging:** Explicit Cargo include rules exclude the website and repository
  administration while retaining source, fixtures, examples, docs and licenses.
- **Validation:** 192 tests ran successfully with strict CLI execution enabled;
  formatting, strict Clippy and the doc-test stage passed. Offline Cargo package
  verification passed with --allow-dirty. Windows GNU optimized build passed;
  packaging script syntax/rehearsal, archive extraction and hello-world smoke
  execution passed. PowerShell 5 used a local Windows-selector substitution;
  the hosted PowerShell 7 workflow itself remains unexecuted.
- **Release blockers:** Hosted platform/MSRV jobs and clean-commit candidates
  remain unverified. Cargo repository metadata differs from origin. Version
  0.1.0 conflicts with the existing dated changelog history; confirm identity,
  remote release history and distribution/version before tagging or publishing.
- **Next:** Resolve those release decisions, review accumulated changes and run
  the candidate workflow on the exact committed release revision.

## 2026-09-27 — Complete complex-receiver ranges

- **Fixed:** Member references on call results, literals and grouped/binary
  expressions previously lost the receiver and could point only at the member
  name. Every inspected expression now retains its span, so chained member
  locations cover the full receiver through the operation name. Grouping is
  retained without changing receiver resolution.
- **Coverage:** Reproduced the truncated range before the fix. Regression cases
  cover chained/grouped calls, binary and literal receivers, grouped service
  names, CRLF and a preceding Unicode comment.
- **Validation:** 158 library and 34 CLI tests passed (192 total), without skips.
  Formatting and strict all-target Clippy passed.
- **Next:** Continue structural inspection hardening; full application semantics,
  service implementation scopes and package loading remain unfinished.

## 2026-09-27 — Machine-readable member-call references

- **Added:** Opt-in JSON reports expose additive `member_calls` records with
  enclosing function/task, operation, argument count, source range and receiver
  classification. Service identities and ambiguous candidates are retained;
  local/unresolved receivers have no service candidates.
- **Coverage:** A failing JSON regression preceded implementation. Tests cover
  all four receiver classifications, candidate lists, argument count, locations
  and exclusion of unsupported files. CLI tests verify records only reference
  successfully inspected files, including when contract checks fail.
- **Validation:** 157 library and 34 CLI tests passed (191 total), without skips.
  Formatting and strict all-target Clippy passed.
- **Limitations/next:** Records describe inspection rather than application type
  checking or execution. Canonical local module paths are temporary identities;
  package-qualified identities remain planned. Continue improving supported
  inspection coverage before implementing service bodies or package loading.

## 2026-09-27 — Qualified calls in application inspection

- **Added:** Recognition of the existing two-component `module::function` syntax
  in experimental application expressions. Nested call arguments are traversed;
  namespace names cannot accidentally resolve as dotted service receivers.
  Member ranges retain the qualified receiver's full source range.
- **Coverage:** Reproduced rejection of qualified calls before implementation.
  Added namespace/service distinction, nested argument and malformed-path tests.
  CLI success and error fixtures now wrap service calls in `std::println`.
- **Validation:** 156 library and 34 CLI tests passed (190 total), without skips.
  Formatting and strict all-target Clippy passed.
- **Limitations/next:** Recognition does not resolve namespace exports or validate
  qualified call types. Longer paths remain unsupported, matching the executable
  parser's current limit. Continue supported-expression coverage; service-body
  scope and application execution still require separate work.

## 2026-09-27 — Shared coverage diagnostics

- **Changed:** Moved incomplete-inspection E4096 generation from CLI orchestration
  into the experimental Rust service checker. Library and CLI consumers now get
  the same contract and coverage diagnostics. Existing CLI output/order is retained.
- **Coverage:** Updated the mixed complete/partial project regression and observed
  its failure before the fix. It verifies the coverage code, affected filename
  and absence of a fabricated source location alongside precise contract errors.
- **Validation:** 154 library and 34 CLI tests passed (188 total), without skips;
  formatting and strict all-target Clippy passed.
- **Next:** Define service implementation scope rules before extending inspection
  to those bodies. Application type checking and package publication remain planned.

## 2026-09-27 — Honest service implementation coverage

- **Fixed:** File inspection previously skipped nonempty service implementation
  bodies while reporting complete coverage. These files now return an explicit
  unsupported-body reason; opt-in CLI checking reports E4096 and exits 1.
  Service signatures and empty/comment-only bodies remain inspectable.
- **Coverage:** Reproduced the false success with a failing regression. Added
  cases for hidden calls, returns, nested blocks and comment-only bodies, plus
  a project fixture checked through human and JSON CLI output.
- **Validation:** All 154 library and 34 CLI tests passed (188 total), with no
  skips. Formatting and strict all-target Clippy passed.
- **Limitations/next:** Service implementation scope and call inspection remain
  unimplemented. Define those rules before claiming coverage of those bodies;
  ordinary project wiring checks retain their existing partial scope.

## 2026-09-27 — Binary expressions in application inspection

- **Changed:** Experimental service-call inspection accepts arithmetic and
  comparison expressions with the executable subset's precedence and left
  associativity. Calls in both operands and nested arguments are inspected;
  initializer calls still resolve before the new binding shadows a service.
- **Coverage:** Reproduced the previous arithmetic rejection with a failing
  regression, then added operand traversal, argument count, shadowing and
  malformed-expression coverage. The successful CLI fixture now contains calls
  inside a comparison and arithmetic inside a call argument.
- **Validation:** All 152 library and 34 CLI tests passed (186 total), without
  skips. Formatting and strict all-target Clippy passed.
- **Limitations:** Structural inspection only; no application execution or type
  checking. Logical operators, conditionals and closures remain unsupported and
  cause incomplete coverage rather than partial successful inspection.
- **Next:** Continue expanding structured application inspection; package loading
  and publishing remain planned separate work.

## 2026-09-27 — Typed locals in application inspection

- **Changed:** Optional local annotations are structurally consumed before the
  initializer. Balanced generic/tuple/function-like/array-like forms are accepted
  without resolving types. Malformed annotations reject the entire file inspection.
- **Scope:** Initializer receivers still resolve before the new local shadows the
  service name. Subsequent member calls on that binding are ordinary local calls.
- **Coverage:** Nested annotation forms, malformed delimiter/list syntax and
  initializer/shadowing order. Expanded the successful CLI service-metadata fixture
  with a typed local whose later member must not be validated as a service call.
- **Validation:** All 150 library and 34 CLI tests passed (184 total), without
  skips. CLI tests passed again after expanding the fixture. Formatting, strict
  all-target Clippy and diff checks passed.
- **Next:** Expand expression support while keeping scope and coverage guarantees;
  full application type checking and package loading remain separate work.

## 2026-09-27 — Opt-in CLI service-call checking

- **Added:** check --service-calls for project directories, with human/JSON output.
  Runs after successful manifest/import/wiring validation. Contract errors fail;
  incomplete file inspection adds E4096 and fails rather than claiming success.
- **Coverage reporting:** JSON service_coverage retains complete status and every
  file's inspected flag/reason. Completeness refers to supported syntax, not full
  application type checking. Ordinary check reports and execution are unchanged.
- **Tests added:** Complete success, operation/arity failures, partial Fielddesk,
  human summaries, JSON coverage and source/duplicate-option usage errors.
- **Validation:** 148 library tests passed. Updated the existing exact help-text
  assertion for the new flag, then all 34 CLI tests passed (182 total), without
  skips. Formatting, strict all-target Clippy and diff checks passed.
- **Next:** Expand supported application syntax incrementally while preserving
  explicit partial coverage. Third-party package resolution remains planned.

## 2026-09-27 — Resolved service-call contract checks

- **Added:** Opt-in check_service_calls API consumes successful project metadata
  and per-file structured inspection. E4093 reports unknown operations, E4094
  positional arity mismatches and E4095 ambiguous receivers at member-call spans.
  Only receivers resolved as services are compared with retained contracts.
- **Coverage:** Imported service calls with wrong/matching arity, missing members,
  parameter shadowing, unresolved receivers and discarded partial-file results.
- **Validation:** All 148 library and 32 CLI tests passed (180 total), without
  skips. Formatting, strict all-target Clippy and diff checks passed.
- **Boundary:** ServiceCheck retains file outcomes and diagnostics separately;
  empty diagnostics never establish full coverage. Ordinary CLI check is unchanged,
  application types remain unresolved, and unsupported files are not enforced.
- **Next:** Expose opt-in service checking with machine-readable coverage so CLI
  consumers cannot confuse a partial inspection with complete application checks.

## 2026-09-27 — Import-aware per-file application inspection

- **Connected:** inspect_project supplies same-file/direct-import service identities
  to structured function inspection. Retained service declarations now include
  empty contracts and source identity. Repeated imports remain idempotent and
  transitive imports do not implicitly expose service names.
- **Parsing:** Recognizes import declarations and balanced service blocks while
  inspecting supported function/task bodies. Each file returns records or an
  explicit error for unsupported syntax; project checking is not made stricter
  based on partial inspection. Operation existence/arity checks remain next.
- **Coverage:** Direct imports, same-file/empty services, parameter shadowing,
  transitive exclusion and partial-file outcomes. The identity adapter uses local
  canonical paths temporarily; future package identities remain a separate boundary.
- **Compatibility:** ProjectCheck literals now need service_declarations. No CLI
  JSON additions or source execution changes were made in this slice.
- **Validation:** Full suite passed 147 library and 32 CLI tests (179 total),
  without skips. The expanded transitive-import regression also passed separately.
  Formatting, strict all-target Clippy and diff checks passed.
- **Next:** Validate operation existence and positional arity only for receivers
  resolved as services, while retaining explicit partial coverage for other files.

## 2026-09-27 — Whole-file function/task receiver inspection

- **Added:** Experimental inspect_functions extracts top-level function/task
  signatures and bodies from lexer tokens, uses the structured signature parser
  for parameter bindings, and invokes scoped body inspection. It returns ordered
  FunctionCalls records with original source spans rather than substring offsets.
- **Coverage:** Parameter shadowing, independent function/task scopes, multiline
  signatures/comments, CRLF and UTF-8 locations, missing bodies, stray terminators
  and unsupported declarations/bodies. Unsupported files return no partial list.
- **Validation:** All 146 library and 32 CLI tests passed (178 total), without
  skips. Formatting, strict all-target Clippy and diff checks passed.
- **Boundary:** Visible service identities remain an explicit caller input;
  imports and other application top-level forms are not accepted by this API yet.
  Project checking and library/package resolution are unchanged.
- **Next:** Connect validated imports and per-file service declarations to the
  inspector, with explicit partial coverage for unsupported application constructs.

## Third-party library architecture requirement

- **Requirement:** User explicitly requires other developers to publish reusable
  libraries when Sovra reaches full capability. Recorded this as a planned
  ecosystem requirement rather than a claim about the current toolchain.
- **Design:** Added package/library requirements covering separate dependency,
  module and symbol resolution; package-qualified identities; declared dependency
  roots; public exports; local/Git/registry sources; lockfiles; offline builds;
  author/consumer workflows and publish/consume acceptance criteria.
- **Integration:** Updated architecture, roadmap, status and G11 implementation contract so current
  root containment is explicitly local-package scope, not a permanent ban on
  third-party libraries. No manifest grammar, version policy, registry endpoint
  or publishing command was silently selected.
- **Validation:** Documentation-only change; checked diff formatting and local
  documentation links. No compiler behavior changed or test rerun required.
- **Next:** Continue application parser/import resolution while preserving the
  package-identity boundary; implement local library consumption before registry
  publication. Detailed package syntax/policies require a separate decision.

## Structured application-body receiver inspection

- **Added:** Experimental application::inspect_body parses a bounded body subset
  using the existing lexer, builds expression nodes and connects traversal to
  nested scopes. Member-call records contain operation, arity, receiver class and
  source range. Initializers are inspected before the local binding takes effect.
- **Coverage:** Parameter/local shadowing, nested block isolation, initializer
  calls, nested call arguments, comments/strings and unsupported/incomplete input.
- **Validation:** All 144 library and 32 CLI tests passed (176 total), without
  skips. Formatting, strict all-target Clippy and diff checks passed.
- **Boundary:** Callers supply one body, parameters and visible service identities.
  Unsupported syntax fails the whole inspection. Closures, typed locals, binary
  operators and general application statements remain unsupported. No project
  service-call enforcement or full Fielddesk parsing is claimed.
- **Next:** Add structured function/task extraction and import-service wiring,
  preserving explicit partial results until supported bodies can be checked.

## Experimental application receiver-scope resolver

- **Added:** Rust project::scope API with nested scopes, visibility-offset bindings
  and module-qualified service identities. Receiver lookup distinguishes Local,
  Service, Ambiguous and Unresolved. Locals/parameters/closure bindings shadow
  service names; repeated imports of one identity do not create ambiguity.
- **Coverage:** Declaration-order visibility, nested inheritance, sibling/parent
  isolation, duplicate imports, conflicting service identities and unknown names.
- **Validation:** All 141 library and 32 CLI tests passed (173 total), without
  skips. Formatting, strict all-target Clippy and diff checks passed.
- **Status:** Experimental foundation, not completed application parsing. No
  source scanner feeds this API yet, so project acceptance and service-call
  diagnostics are unchanged. Parser-produced binding/member-call nodes remain
  necessary before enforcing G11 implementation contract on application source.
- **Next:** Connect structured application nodes to the resolver with explicit
  partial-syntax handling, then validate resolved service operations.

## G11 implementation contract import-validation foundation

- **Decision:** User directed continuation after recommended G11 implementation contract Option A.
  Recorded acceptance with partial implementation status.
- **Changed:** Structured top-level use declarations map identifier-separated
  module paths to project-relative .svr files. E4090/E4091/E4092 distinguish
  malformed syntax, inaccessible targets and canonical root escapes. Retained
  ProjectImport records include source, target and location; duplicate imports
  are idempotent per source file. Discovery-based indexing terminates cycles.
- **Coverage:** Import syntax, malformed/missing targets, repeated imports,
  cyclic references and source locations. Existing Fielddesk imports are checked.
- **Validation:** All 138 library and 32 CLI tests passed (170 total), without
  skips. Formatting, strict all-target Clippy and diff checks passed.
- **Boundary:** This adds file-reference validation, not lexical scope or service
  receiver resolution. ProjectCheck literals must supply the new imports field.
- **Next:** Build application binding/member-call nodes before enforcing imported
  service visibility or argument checks. No heuristic dotted-call matching.

## Service-reference resolution design boundary

- **Inspected:** Fielddesk imports app.services and calls maps.travel_minutes and
  payments.draft_invoice. Current project indexes contain no import or lexical
  binding resolution, so dotted-text matching would misclassify shadowed names.
- **Prepared:** G11 implementation contract recommends explicit project-relative imports, lexical
  shadowing and service checks only for resolved receivers. Includes examples,
  parser/resolver implementation order, verification cases and a defer alternative.
- **Boundary:** No new call enforcement or application execution was added.
  AGENTS.md requires a decision before introducing these name-resolution rules.
- **Validation:** Documentation/source review only; prior 167-test baseline stands.
- **Next:** Obtain the G11 implementation contract decision, then implement the application syntax
  and import/scope foundations before service-call diagnostics.

## Service contract metadata in project JSON reports

- **Changed:** Successful project JSON checks expose service_operations with
  names, parameter/return annotation text, body flags and source locations.
  Source/error reports and human output retain their existing behavior.
- **Contract:** Additive schema-version-one field; source/error reports omit it.
  Empty arrays mean no operations were found. Annotation nulls mean absent,
  never inferred/resolved types. Documented unknown-field tolerance and scope.
- **Coverage:** Added a CLI fixture checking nested type text, omitted annotations,
  body flags and byte ranges through real JSON parsing.
- **Validation:** All 135 library and 32 CLI tests passed (167 total), with no
  skips. Formatting, strict all-target Clippy and diff checks passed.
- **Next:** Service-call resolution needs structured application expressions;
  this inspection output supplies declarations, not executable contracts.

## Service return-annotation delimiter checks

- **Changed:** E4027 rejects unclosed/mismatched return-annotation groups and
  top-level commas. Nested generic/tuple/array-like text remains preserved;
  function-type arrows do not consume closing angle brackets. Names remain
  unresolved and these checks do not add executable type features.
- **Coverage:** Added invalid grouping cases and positive nested/arrow/unknown-name
  cases. Existing metadata and project checks continue through the same parser.
- **Validation:** All 135 library and 31 CLI tests passed (166 total), without
  skips. Formatting, strict all-target Clippy and diff checks passed.
- **Next:** Retain the distinction between structurally valid contracts and
  resolved service types when adding service-reference analysis.

## Service return annotations and operation metadata

- **Changed:** Parsed optional return annotations, terminators and same-line body
  markers separately. E4027 rejects missing return text and unsupported suffixes.
  Return types stay unresolved; body contents and default expressions are not
  validated by this structural parser.
- **Inspection:** Added documented ServiceOperation/ServiceParameter records to
  ProjectCheck, preserving service/name, ordered parameter annotations, optional
  return annotation, body flag and source file/span. Public function signatures
  and CLI diagnostic JSON schema remain unchanged. Rust callers constructing
  ProjectCheck literals must now supply service_operations.
- **Coverage:** Return forms/errors plus an end-to-end project metadata regression
  covering application types, absent annotations, body markers and exact ranges.
- **Validation:** Full run passed 133 library and 31 CLI tests without skips;
  the final metadata regression passed separately (165 distinct passing tests
  across both runs). Formatting, strict all-target Clippy and diff checks passed.
- **Next:** Use retained contracts for structured service-reference checking;
  do not infer runtime implementations from metadata alone.

## Structured service parameter declarations

- **Changed:** Operations retain ordered parameter records with names and
  optional annotation slices. Top-level commas delimit parameters; nested
  generic/tuple/array-like delimiters and quoted text remain intact. Duplicate
  names, empty annotations/items and mismatched delimiters report E4027.
- **Compatibility boundary:** Empty lists and one trailing comma are accepted.
  Unannotated parameters remain representable; no executable primitive-only
  annotation policy is applied to application contracts. Type/default-expression
  resolution and return/body parsing remain unfinished.
- **Validation:** All 132 library and 31 CLI tests passed without skips (163 total),
  including existing Fielddesk checks. Added positive nested-type extraction and
  malformed-list regressions. No Application Control block occurred.
- **Next:** Structure return annotations and retain operation metadata for
  service-reference validation without claiming executable application support.

## Windows baseline and structured operation recognition

- **Baseline:** User reports Windows Application Control resolved and cargo test
  passing with rustc/cargo 1.98.1: 127 library tests plus 31 CLI tests, 158 total,
  zero failures; binary and documentation stages also completed. This records
  the user's run, not a newly executed agent verification.
- **Changed:** Service operations now have structured name, parameter-text and
  suffix fields. E4027 diagnoses missing/invalid names and absent or unclosed
  single-line parameter lists. Duplicate checking consumes the parsed name.
- **Boundary:** Application parameter types and trailing return/body syntax
  remain opaque. Balanced nested parentheses and quoted parentheses are retained;
  this does not introduce executable generics or service type resolution.
- **Coverage added:** Structured extraction, malformed declarations and project
  diagnostic source locations. Next: parse parameter declarations incrementally
  without conflating application types with executable primitive annotations.
- **Verified:** All-target run passed 129 library and 31 CLI tests without skips.
  The subsequently added location regression also passed separately, bringing
  exercised coverage to 130 library plus 31 CLI tests. Formatting and strict
  all-target Clippy passed. Windows execution is working in this agent session.

## 2026-09-26 — Structured service-header parser

- **Changed:** Extracted service header recognition into a private project parser
  module with explicit Header and BodyStart representations. The scanner consumes
  pending/open/empty forms instead of interpreting suffixes inline. Public
  compiler and project APIs remain unchanged.
- **Correctness:** Missing/invalid names report E4026 instead of disappearing.
  Invalid headers no longer create service index entries. Existing binding checks
  may additionally identify a manifest binding without a valid declaration.
- **Coverage added:** Header forms, keyword boundaries, invalid identifiers,
  unsupported inline bodies and scanner rejection without indexing.
- **Boundary:** Only headers are structured. Body tracking, operation signatures
  and application wiring remain incremental scanner work; full service parsing
  and type checking are not claimed.
- **Validation:** Formatting, strict all-target Clippy and diff checks passed.
  The all-target test attempt was blocked at rustc startup by Windows Application
  Control (4551); regression execution remains pending.
- **Next:** Extend structured parsing to operation signatures while preserving
  the separation between project wiring checks and executable type checking.

## 2026-09-26 — Address scanner review findings

- **Fixed:** Task names followed by spaces/tabs before parentheses now enter the
  callable index. Service headers with unexpected suffixes or nonempty inline
  bodies report E4026 instead of bypassing contract checks. Empty inline blocks
  still accept internal whitespace. Updated the stale header-recovery regression.
- **Coverage:** Added task-spacing and malformed/inline service-header cases.
  Removed vertical tab from the ASCII-whitespace acceptance matrix because Rust's
  is_ascii_whitespace excludes it; this does not broaden scanner grammar.
- **Validation:** Formatting and strict all-target Clippy passed. The requested
  all-target test attempt was blocked by Windows Application Control before
  rustc's version query executed (4551). Accumulated runtime regressions remain
  unverified; no OS-policy bypass attempted.
- **Next:** Run the accumulated regression suite in an allowed environment,
  then replace service scanning incrementally with structured application parsing.

## 2026-09-26 — Isolate service contents from application wiring

- **Changed:** Recognized service bodies now contribute only direct operation
  duplicate checks and brace tracking. Nested declaration-looking lines no
  longer create global task/model/service/page/auth symbols or entry-file wiring.
  Closing the service resumes ordinary declaration indexing.
- **Coverage added:** Both supported header layouts, nested function bodies,
  fake declarations and wiring entries, and valid functions/models/routes after
  the block. Isolation does not imply validation of service-body syntax.
- **Validation:** Formatting/diff checks only; compilation and test execution
  remain deferred at the user's request.
- **Next:** Service signature/call checking still requires structured parsing;
  retain these scope boundaries when replacing the line-based scanner.

## 2026-09-26 — Whitespace-consistent service indexing and JSON coverage

- **Changed:** Declaration scanning now splits names on all ASCII whitespace,
  instead of literal spaces alone. Tabs before parentheses/braces no longer
  hide service names, operations or ordinary callable declarations.
- **Coverage added:** Keyword boundaries and invalid identifiers, tabbed service
  operation duplicates and following functions. Added a project CLI fixture
  asserting E4025/E4026 file identities and exact diagnostic source lines in JSON.
- **Validation:** Formatting and diff checks only; compilation and test execution
  remain deferred at the user's request. Updated scanner/report documentation.
- **Next:** Execute accumulated compiler/project regressions when requested;
  further service-call analysis requires structured application parsing.

## 2026-09-26 — Incomplete service-block diagnostics

- **Changed:** E4026 identifies recognized service declarations missing their
  opening brace, and tracked service blocks left open at EOF. Locations retain
  the original service declaration file/line/range. Recovery from a missing
  opening brace continues scanning the following ordinary declaration.
- **Coverage added:** EOF after a header, intervening comments, missing closing
  braces with both supported header layouts, CRLF provenance and recovery.
  Inline or otherwise unrecognized contract syntax remains outside this rule.
- **Validation:** Formatting/diff checks only. Compilation and tests remain
  deferred as requested; the implementation is not yet execution-verified.
- **Next:** Verify the accumulated M12 cases before broader service parsing.

## 2026-09-26 — Service headers across lines

- **Changed:** Recognize a standalone opening brace after a service name, with
  blank lines and source comments permitted between them. Duplicate-operation
  checking and callable exclusion now apply to that layout too. An intervening
  declaration cancels the pending header, preventing unrelated blocks from
  being mistaken for service bodies. Same-line headers require an exact brace
  suffix rather than accepting arbitrary text before a trailing brace.
- **Coverage added:** LF/CRLF layouts, comments, duplicate signatures, following
  free functions and abandoned/malformed header isolation. Full syntax errors
  remain outside this scanner rule; no new language grammar is introduced.
- **Validation:** Formatting/diff checks only; compilation and test execution
  remain deferred at the user's request.
- **Next:** Full application parsing is still needed for reliable service-call
  reference and signature validation; verify accumulated scanner regressions.

## 2026-09-26 — M12 service operation scope

- **Changed:** Track top-level multiline service blocks and direct operation
  names; repeated names within one service report E4025 at the repeated source
  line. Service signatures no longer enter the ordinary callable target index.
  Braces in strings/comments do not change scope; following free functions
  remain indexed. Existing manifest binding rules remain in place.
- **Scope:** Supports the checked-in Fielddesk contract layout. Inline operations,
  later-line opening braces, complete syntax/type validation and service-call
  reference resolution remain unsupported. This is a partial scanner extension.
- **Coverage added:** Per-service duplicates, same names across services, source
  provenance, route-target exclusion, quoted/comment braces and later functions.
- **Validation:** User explicitly requested writing code and testing later.
  Ran formatting only; no compilation or tests were attempted for this slice.
- **Next:** Verify accumulated changes, then add service-call reference validation
  when scope-aware application nodes can distinguish calls reliably.

## 2026-09-26 — Check expressions in excess call arguments

- **Finding:** User and builtin calls zipped arguments with parameters, leaving
  excess argument expressions unchecked after the arity error. Source inspection
  identified the gap; the pre-fix regression attempt was blocked by OS policy.
- **Changed:** Visit excess expressions after checking matched arguments. Keep
  E3006 and all existing type rules; report nested expression errors at their
  own spans. This does not change which source programs are accepted.
- **Coverage:** Added user/builtin/print-alias cases with undefined extra values,
  a zero-parameter function with an invalid nested call, and JSON code/span checks.
- **Validation:** Formatting and strict all-target Clippy passed. Focused and full
  tests, including the pending private-helper suite, were blocked at rustc startup
  by Application Control (4551). No test execution is claimed or bypass attempted.
- **Next:** Run the accumulated regression suite on an allowed environment before
  broadening language semantics; preserve the existing website work.

## 2026-09-26 — Implement qualified private module helpers

- **Decision:** User directed roadmap implementation after the G12 implementation contract Option A
  proposal. Added same-module private calls using existing qualified syntax.
- **Code:** Module checking extends the public callable map with only that
  module's private declarations. IR emits all module functions. Bare lookup
  remains top-level/builtin; outside access retains E3004. E3016 now includes
  private builtin collisions, superseding G08 implementation contract's exemption.
- **Coverage added:** Visibility boundaries, arity/type errors, function values,
  private builtin collisions, bare-name stability, helper chains, numeric widening,
  self/mutual recursion, interpreter/Node parity, CLI acceptance/rejection and
  JSON callee ranges. The module example now uses a private add helper.
- **Validation:** Initial regression and subsequent check/test attempts were
  blocked by Application Control at rustc startup (4551). Strict all-target
  Clippy passed after implementation. Tests are added but execution is pending;
  no policy bypass used. Updated design decisions, specification and module lesson.
- **Next:** Execute regression suites in an allowed environment before expanding
  module loading. Cross-file imports and implicit local lookup remain planned.

## 2026-09-26 — Private-module execution design

- **Verification:** Retried the pending all-target tests. Application Control
  blocked rustc's version query (4551); no compilation or tests executed.
- **Inspection:** Private module declarations are absent from both the semantic
  callable map and IR output. Builtin-first call resolution makes private std
  collisions an explicit compatibility issue when private calls are introduced.
- **Proposal:** G12 implementation contract specifies qualified same-module private calls, continued
  external rejection and unchanged bare-name resolution. It recommends extending
  E3016 to private builtin collisions and records the necessary G08 implementation contract revision.
  Includes a concrete example and compiler/backend/CLI verification plan.
- **Next:** Obtain the compatibility decision required by AGENTS.md before
  implementation. Existing compiler and website changes remain preserved.

## 2026-09-26 — Complete annotation-location hardening coverage

- **Resumed:** The type-span implementation and CLI JSON assertions were already
  present from the interrupted compiler slice. Reviewed parser-to-AST-to-semantic
  propagation and synchronized the specification, design decision, course and status.
- **Coverage:** Exact-token regression covers parameter, return and local types
  across comments, CRLF and preceding UTF-8 text. Added assertions for absent
  parameter/return spans and a regression for declaration-location fallback in
  manually constructed ASTs without annotation spans. E3014 remains at the name.
- **Validation limitation:** Windows Application Control blocked rustc (4551)
  during cargo check, test compilation and all-target tests. No new Rust tests
  executed and no policy bypass was attempted. This slice remains pending
  executable verification on an allowed toolchain or CI. Formatting, strict
  all-target Clippy and diff checks did pass; Clippy completed after the blocked
  rustc invocations, but does not establish test execution.
- **Next:** Run compiler checks on an allowed environment, then assess remaining
  correctness gaps before private-module/cross-file design. Website work remains
  preserved separately in the working tree.

## 2026-09-26 — Functional Sovra website

- **Changed:** Replaced placeholder links with repository/course destinations,
  added actual Cargo installation commands, and replaced proposed struct syntax
  and reserved CLI demonstrations with implemented source-file workflows.
  Roadmap cards retain M0–M15 labels and distinguish partial/planned features.
- **Interactions:** Added example download and copy controls with manual-copy
  fallback, Escape/outside-click menu dismissal, focus indicators, skip link,
  reduced-motion support, and navigation without JavaScript. Preserved the
  existing visual design and static hosting model.
- **Local workflow:** Added a dependency-free Node preview server, npm start/test
  commands, and hosting instructions. No website deployment was performed.
- **Validation:** Three Node tests passed for links/assets, HTTP delivery/errors,
  and navigation/clipboard interaction logic. Linked repository documents exist
  locally; external availability and visual browser layout were not verified.
  The downloadable example matches the displayed code. Cargo compiled the CLI,
  but Windows Application Control blocked execution (4551); no bypass attempted.
- **Next:** Visual desktop/mobile browser review and deployment to the chosen host.

## 2026-09-21 — Reject unresolved source annotations

- **Decision:** User directed continuation of G08 implementation contract's recommended Option A.
  Executable annotations now accept only the five implemented primitive types;
  unknown names report E3017. User-defined type declarations remain planned.
- **Regression evidence:** A focused test reproduced acceptance of Strng before
  the fix. Coverage includes parameter, return and local annotations in top-level,
  private and exported functions, Any/Text rejection, declaration-only reporting,
  primitive acceptance, local inference and numeric widening execution.
- **Changed:** Annotation declarations validate once, recovering with Unknown to
  avoid repeated call-site errors and spurious return diagnostics. Existing public
  stage APIs and the separate project scanner are preserved. CLI regressions
  cover check/run/IR/JS rejection and JSON file identity/declaration spans.
- **Validation:** 108 library tests and 27 CLI tests passed without skips.
  The all-target command stopped when Windows Application Control blocked the
  binary test harness (4551); the CLI suite passed separately. Formatting,
  cargo check, test compilation and strict Clippy passed. No policy bypass used.
- **Docs/limitations:** Updated specification, function course, status and design decision.
  Locations use parameter-name, function or let-statement spans; precise type
  token ranges and general named-type resolution remain incomplete.
- **Next:** Improve annotation diagnostic spans without changing language policy;
  private-module execution and user-defined types require separate design work.

## 2026-09-21 — Unresolved annotation audit

- **Evidence:** The CLI accepted `fn identity(value: Strng) -> Strng { return
  value } fn main() {}` with exit 0 and an empty JSON diagnostic array despite
  Strng having no declaration. Unknown names become unresolved Named types.
- **Proposal:** G08 implementation contract recommends rejecting unknown source annotations with
  planned E3017 until type declarations exist. Primitive types/local inference
  and the separate Fielddesk project scanner remain unchanged. The alternative
  retains nominal placeholders and their unchecked spelling.
- **Validation/scope:** Documentation-only assessment and one real CLI probe;
  no compiler behavior changed. Temporary probe removed and diff checks passed.
- **Next:** Obtain the type/compatibility decision required by AGENTS.md, then
  implement it with declaration, CLI/JSON and execution regression coverage.

## 2026-09-21 — Builtin collisions and module declaration uniqueness

- **Decision:** User approved Option 1, recorded as accepted G08 implementation contract: reject
  exact callable-name collisions while permitting other names in `std`.
- **Changed:** E3016 checks top-level names and qualified exported names against
  the builtin registry, including bare print. Noncolliding std exports, unrelated
  same-named functions and private names remain valid. Duplicate module functions
  now produce existing E3008 for all private/exported combinations.
- **Regression evidence:** Duplicate private declarations and builtin collisions
  passed before the fixes. Tests cover all four visibility combinations, every
  registered builtin plus print, exact duplicate spans, permitted names executing,
  CLI check/run/IR/JS rejection, and JSON E3016 locations. Calls through bare print
  and std::len remain working.
- **Validation:** 105 library and 26 CLI tests passed without skips. Formatting,
  compilation, test compilation, strict Clippy and diff checks passed.
- **Compatibility/docs:** Previously accepted colliding declarations must be
  renamed. Public stage signatures and runtime dispatch remain unchanged. Updated
  spec, function/module lessons, development status and the accepted design decision.
- **Next:** Assess remaining named-type validation gaps and document any required
  type-semantics decision before enforcement; private execution remains separate.

## 2026-09-21 — Reject unsupported qualified function values

- **Changed:** A known qualified function name in value position reports E3015
  at the expression and suggests making a call. Normal builtin/exported calls
  are unchanged; unknown qualified names retain E3004. This closes acceptance
  of values with no runtime representation, without implementing function types.
- **Regression evidence:** `let value = std::len` passed checking as Int before
  the fix despite lowering to an unresolved variable load. Six negative cases
  cover builtins/exports in locals, arguments and effect expressions with exact
  spans. CLI tests verify check/run/IR/JS rejection; existing call/execution tests
  continue to pass. Updated spec and function lesson.
- **Validation:** All 102 library and 24 CLI tests passed without skips, including
  the expanded Unicode-ordering test previously blocked by OS policy. Formatting,
  compilation, test compilation and strict Clippy passed (after removing one
  redundant format invocation in the new test); diff checks passed.
- **Next:** Audit function namespace collisions with builtins and duplicate
  private module declarations. Named-type resolution remains a separate design
  boundary; do not introduce function values or inference implicitly.

## 2026-09-21 — Unicode string-ordering parity

- **Changed:** JavaScript ordered string comparisons iterate Unicode scalar
  values instead of using native UTF-16 ordering. This matches existing Rust
  UTF-8 ordering, including prefix handling. Equality, concatenation, numeric
  comparisons and source syntax are unchanged; strings are not normalized.
- **Regression evidence:** Emoji versus U+E000 reversed ordering before the fix.
  Differential tests cover all six comparison operators, reversed operands,
  supplementary-character prefixes, empty/equal strings and composed versus
  decomposed Unicode. Added specification and course guidance.
- **Validation:** 101 library tests passed, including the initial 42 comparison
  cases. All 23 CLI tests passed separately without skips. Three additional pairs
  (18 assertions) were added afterward; that rebuilt library executable compiled
  but was blocked by Application Control twice. The empty binary test target was
  also blocked in the all-target run. Formatting, compilation, test compilation,
  strict Clippy and diff checks passed; no final full-suite pass is claimed.
- **Next:** Execute the expanded boundary cases when OS policy permits, then
  audit remaining accepted-source/runtime mismatches before broader features.

## 2026-09-21 — JavaScript call-depth parity

- **Changed:** Both engines share the existing 256-frame limit. Generated
  functions check before entry and release their count in `finally`, including
  early returns, fallthrough and runtime errors. Main counts; builtins do not.
  Errors name the rejected function using the interpreter's existing message.
- **Regression evidence:** JavaScript reached a 257th user frame before the fix
  while the interpreter rejected it. Differential tests cover success with 256
  frames and a builtin at the deepest frame, and failure on frame 257. Additional
  Node tests cover 300 sequential early/fallthrough calls and repeated recursion
  failures followed by successful calls, verifying frame cleanup.
- **Validation:** 100 library and 23 CLI tests passed without skips. Formatting,
  compilation, test compilation, strict Clippy and diff checks passed.
- **Docs:** Updated runtime specification, function lesson and development status.
  No source syntax or public stage signatures changed; full backend parity is
  still experimental.
- **Next:** Test Unicode string ordering parity: Rust string ordering and native
  JavaScript UTF-16 comparisons may disagree for supplementary characters.

## 2026-09-21 — JavaScript string escaping parity

- **Changed:** JavaScript emission now uses dedicated string escaping rather
  than Rust Debug formatting. Quotes/backslashes and control characters are
  escaped for JavaScript; NUL uses fixed-width `\u0000`, and Unicode line/paragraph
  separators are escaped. Other Unicode scalar values are retained.
- **Regression evidence:** Node rejected generated `\0123` in strict mode before
  the fix. Tests compare raw output bytes against the interpreter for all ASCII
  control characters, NUL followed by digits, quotes/backslashes, non-ASCII text,
  emoji and Unicode separators. A source-to-IR-to-Node test also verifies lexer
  escape decoding and emission together.
- **Validation:** 98 library and 23 CLI tests passed without skips. Formatting,
  compilation, test compilation, strict Clippy and diff checks passed.
- **Scope:** No new Sovra escapes or syntax were introduced. Text IR keeps its
  existing inspection format. Updated the specification and String lesson.
- **Next:** Reproduce and align generated JavaScript's call-depth behavior with
  the interpreter's existing 256-frame limit. Full runtime parity remains partial.

## 2026-09-21 — Preserve concatenation's String type

- **Changed:** Arithmetic result typing now returns String for String operands
  after operator compatibility checks. Previously concatenation returned Unknown,
  accepting invalid Int contracts and rejecting valid subsequent concatenations.
  No syntax, stage API, IR instruction or runtime behavior was changed.
- **Regression evidence:** Both invalid Int annotation acceptance and valid
  chained-concatenation rejection failed before the fix. Coverage includes
  binding/return/parameter contracts, inferred locals, length and equality,
  interpreter/Node output parity, and rejection by check/run/IR/JS commands.
- **Example/docs:** Added executable `examples/strings/main.svr`, a String course
  lesson, specification guidance and the invalid-concatenation CLI fixture.
- **Validation:** All 96 library and 23 CLI tests passed without skips. Formatting,
  compilation, test compilation, strict Clippy and diff checks passed.
- **Next:** Test generated JavaScript string escaping against the interpreter;
  the backend still uses Rust Debug string formatting, whose escapes may differ
  from JavaScript. Named-type and private-module semantics remain separate work.

## 2026-09-21 — Separate source and manifest comments

- **Changed:** Source scanning strips unquoted `//`; manifest parsing strips
  unquoted `#`. Shared quote/escape handling preserves markers within strings.
  Removed the list parser's redundant comment handling now that source scanning
  consistently owns it. Diagnostic ranges still refer to original source lines.
- **Regression evidence:** A valid route with a trailing source comment failed
  before the fix. Added checks for quoted URLs/hash fragments, escaped quotes,
  escaped backslashes, comment-only lines, and wrong comment markers in each
  input format. Source `#` text is no longer silently discarded; `.svr` comments
  must use the existing language's `//` syntax.
- **Validation:** 93 library and 22 CLI tests passed without skips. Formatting,
  compilation, test compilation, strict Clippy and diff checks passed.
- **Limits/next:** Project scanning remains line-based, not full lexical or
  application validation. Next, reproduce the semantic checker's apparent loss
  of String type after concatenation and harden existing-subset inference.

## 2026-09-21 — Reject malformed application lists

- **Changed:** Entry service/data lists validate their complete shape and every
  item. E4024/E4062 identify malformed declarations with existing file/line
  provenance. Rejected lists contribute no partial entries to wiring checks.
  Empty lists, identifier items, a single trailing comma, optional semicolon
  and trailing comments remain accepted. Similar key prefixes are ignored.
- **Regression evidence:** Before the fix, `services: [valid, bad-name]` silently
  dropped the invalid item and diagnosed only the remaining reference. Added
  26 invalid cases across both keys and six positive project cases, including
  Unicode/CRLF locations. CLI JSON fixtures cover both new codes.
- **Validation:** 91 library and 22 CLI tests passed without skips, including
  the previously blocked JSON library regression. Compilation, test compilation,
  formatting, strict Clippy and diff checks passed.
- **Limits/next:** The scanner still accepts only single-line lists and is not
  a full application parser. Next, separate source `//` comment handling from
  manifest `#` handling so source comments cannot distort wiring declarations.

## 2026-09-21 — Manifest-value and wiring diagnostic locations

- **Changed:** Manifest entries retain assignment spans. Project index values
  carry their file/range together through sorting and validation. Name/runtime/
  entry/service manifest errors and every service, route, page, auth, data,
  scheduled-task and policy validator now attach declaration provenance.
  Missing targets point at the reference; duplicates at the repeated declaration.
- **Architecture:** Private located values preserve public project result types,
  ordering, diagnostic codes, stage signatures and JSON schema. Full-line ranges
  match the scanner's scope. Entirely missing required keys and filesystem/
  discovery errors remain unlocated rather than using an invented assignment.
- **Regression evidence:** Missing route-target provenance failed before the
  change. Tests cover eight manifest-value cases, 17 wiring cases, locations
  surviving sorting, duplicate occurrences, Unicode/CRLF offsets, and missing-key
  null provenance. Extended CLI fixtures verify manifest and two source files.
- **Validation:** Formatting, compilation, test compilation, strict Clippy and
  diff checks passed. 88 library tests passed before adding a separate JSON
  library regression. All 22 CLI tests passed afterward with no skips, including
  new JSON location assertions. The final 89-test library executable compiled
  but Application Control blocked it twice (initial attempt and unchanged retry).
  That additional library test is not claimed as executed; no OS policy bypass.
- **Next:** Re-run the final library suite when execution is permitted, then
  harden the scanner's malformed list handling so invalid service/data items do
  not silently disappear. Named-type/private-module decisions remain separate.

## 2026-09-21 — Project scan diagnostic provenance

- **Milestone:** Incremental project-file locations for structured diagnostics.
- **Changed:** Manifest parse errors and per-file source-scan errors retain the
  scanned path and full-line byte range, excluding LF/CRLF. JSON reports use
  explicit file provenance; human diagnostics include file, line and column.
  No file is guessed for later validation or I/O errors.
- **Architecture:** Added optional `Diagnostic::source_file`; Rust callers
  constructing diagnostics must initialize it. Stage function signatures,
  diagnostic codes and the version-one JSON envelope remain unchanged.
- **Regression evidence:** Reproduced a malformed route's empty byte range
  before implementation. Tests cover Unicode/CRLF offsets, first-line manifest
  errors, two distinct source files, JSON locations and human output. Corrected
  the CLI test to compare Windows paths after normalization; reported paths
  intentionally preserve the supplied root rather than being canonicalized.
- **Validation:** Formatting, compilation, test compilation, strict Clippy and
  diff checks passed. Final all-target run passed 84 library and 22 CLI tests
  with no Application Control skips, including Node JSON/backend checks.
- **Limits/next:** Retain declaration locations through the project index and
  manifest entries so later value/wiring validation can identify its source.
  Those errors, discovery and I/O errors currently retain null JSON locations.
  Project success still means a shallow wiring check, not application execution.

## 2026-09-21 — Expression source ranges

- **Milestone:** Structured diagnostic precision for the executable subset.
- **Changed:** AST expressions now contain `kind: ExpressionKind` and `span`.
  The parser retains literal/name, qualified-name, call, binary and grouped
  expression ranges. Semantic diagnostics use the relevant expression rather
  than an enclosing statement or an all-zero fallback; argument mismatches
  identify the argument and call-target errors identify the callee.
- **Architecture:** Compiler stage function signatures, diagnostic codes, JSON
  schema and IR instructions are preserved. Rust consumers matching AST variants
  must now match `expression.kind`; IR lowering was adapted accordingly.
  No Sovra syntax or execution semantics changed. Statement-level type contracts
  and declaration diagnostics keep their existing ranges.
- **Regression evidence:** Reproduced E3001's all-zero location before the fix.
  Coverage checks 22 semantic cases across top-level/private module bodies,
  nested parentheses and precedence, every literal kind, Unicode/escapes,
  multiline/CRLF input, and source-to-CLI JSON byte/line/column locations.
- **Validation:** `cargo check`, test compilation, strict Clippy and all-target
  tests passed: 82 library tests and 21 CLI tests, including Node-backed checks,
  with no skipped subprocess assertions. Formatting and diff checks passed.
- **Limits/next:** Project-file provenance remains the next diagnostic slice.
  Runtime errors still lack expression locations because IR does not retain
  spans. Named-type resolution and private module execution remain unfinished.

## 2026-09-21 — Token-stream boundary hardening

- **Milestone:** Existing-subset correctness prerequisite to M12 expansion.
- **Changed:** `Parser::parse_tokens` validates that its input contains exactly
  one EOF token at the end before entering recursive descent. Empty streams,
  missing EOF and early/repeated EOF now return E2006, preserving the public
  stage signature and source-language behavior.
- **Regression evidence:** The empty-stream test reproduced an index-out-of-bounds
  panic before the fix. Added missing/embedded EOF rejection and EOF-only empty
  program coverage, including diagnostic spans. Missing EOF could otherwise
  fail to terminate; early EOF could silently discard trailing tokens.
- **Validation:** Formatting, `cargo check` and test compilation passed.
  `cargo test --all-targets -- --nocapture` passed 80 library and 20 CLI tests,
  including Node-backed checks, with no skipped subprocess assertions.
  Strict all-target/all-feature Clippy and `git diff --check` also passed.
- **Scope/limits:** This validates EOF boundaries, not arbitrary caller-supplied
  token spellings or spans. No syntax/type decision or AST redesign was made.
- **Next:** Preserve expression spans and project-file provenance in diagnostics;
  named-type resolution and private module execution remain unfinished.

## 2026-09-12 — Structured check reports

- **Milestone:** Initial machine-readable diagnostic interface.
- **Changed:** `svr check --format json` / `--format=json` report source and
  project outcomes on stdout. Human output and 0/1/2 exit conventions remain;
  help and usage errors stay human-readable. Input I/O errors use JSON E0001.
- **Architecture:** Dedicated dependency-free `compiler/check_report.rs`
  serializes a versioned envelope without changing compiler diagnostic structs.
  Source locations retain byte/line/character offsets; unavailable and project
  locations are null rather than assigned to a guessed file.
- **Tests:** Four CLI JSON cases failed before implementation. Added Node
  JSON.parse assertions for source success/errors, parameter locations, project
  success/failure, I/O failures, format errors and serialization of all JSON
  control characters and Unicode. Existing human CLI tests remain in place.
- **Review fixes:** Reproduced and fixed help handling after the `--` option
  terminator. Reproduced and fixed E1000 zero-length invalid-character spans;
  ASCII and multibyte characters now have full byte ranges, including at byte 0.
- **Validation:** Latest library run: 77 passed, including Node JSON parsing and
  direct CLI dispatch for the option-terminator fix. Formatting, compile/test
  compile checks, strict Clippy and `git diff --check` passed. Eight focused CLI
  check tests passed after initial JSON integration. The final full-suite attempt
  and one unchanged CLI retry skipped all 20 subprocess assertions because Windows
  Application Control blocked `svr.exe`; no final CLI pass is claimed.
- **Documentation:** Added `docs/reference/check-json.md` and
  `docs/guides/automated-checks.md`; updated spec, status and agent context.
- **Limitations:** Project checks remain partial wiring scans. Expression spans,
  per-file project provenance and full symbol inspection remain incomplete.
  Success reports do not yet carry project statistics or symbol graphs.
- **Next:** Preserve expression and project-file provenance for better diagnostic
  locations, then close remaining type-resolution gaps. Final subprocess
  assertions need an environment that permits executing the built CLI.

## 2026-09-12 — Required function parameter annotations (G08 implementation contract)

- **Decision:** User approved Option A. Every function parameter now requires
  an explicit type; inferred local `let` types and default Unit returns remain.
- **Implementation:** Semantic E3014 reports each missing annotation at its
  parameter name and suggests `name: Type`. All top-level/exported/private
  functions are covered, even if unused. Parser/AST retain absent annotations
  for diagnostics; Unknown is only recovery after the error in this path.
- **Regression evidence:** Both missing-annotation tests failed before the fix.
  Afterward `cargo test -- --nocapture` passed 71 library and 14 CLI tests,
  with no failures or skipped assertions. Coverage includes mixed signatures,
  exact spans, the original std::len type hole, local inference, a typed-call
  mismatch, parser recovery and check/run/IR/JS-build rejection.
- **Docs/example:** Accepted design decision, spec, status/handoff/agent context, changelog,
  functions course lesson and executable `examples/functions/main.svr` updated.
- **Compatibility:** Previously accepted untyped declarations now fail source
  validation. Project-directory wiring scans do not enforce source semantics.
  Named-type resolution and general inference remain separate unfinished work.
- **Next:** Versioned JSON reports for source/project checking, with honest
  null locations where the current checker does not retain source provenance.

## 2026-09-12 — Return completeness and token source ranges

- **Milestone:** Foundational semantic and diagnostic hardening.
- **Changes:** Non-Unit functions without an explicit return now report E3013,
  including private/exported module bodies. Successful lexer tokens now include
  their full byte ranges; line/column tracking remains character-based.
- **Reason/tests:** Reproduced both defects with failing tests first. Added
  return-contract coverage for top-level/private/exported functions, allowed
  Unit fallthrough and explicit returns. Token-range tests include multibyte
  UTF-8 strings, punctuation, multiple lines and EOF.
- **Files:** `semantic.rs`, `lexer.rs`, spec and module course lesson.
- **Final verification:** `cargo test -- --nocapture` passed 67 library tests
  and 13 CLI tests, with zero failures/ignored tests and no skip messages.
  The previously blocked executable targets ran successfully this time.
  Formatting, `cargo check`, `cargo test --no-run`, strict Clippy and
  `git diff --check` passed. Generated JavaScript tests executed through Node.
- **Limits:** Return analysis is for the existing straight-line AST, not future
  branch/loop control flow. Expressions still lack individual source spans;
  file identities and rich/JSON diagnostics remain to be implemented.
- **Next decision:** G08 implementation contract proposes explicit function parameter types versus
  sound inference. This affects source compatibility/type semantics and needs
  the user's decision under the full-development directive before enforcement.
  `docs/design/MEMORY_MODEL.md` records current behavior and evaluation criteria;
  a final memory model is deliberately not selected ahead of its milestone.

## 2026-09-12 — Full development audit and numeric correctness

- **Milestone:** Foundational correctness before ecosystem expansion.
- **Changes/reason:** Added `FULL_DEVELOPMENT_STATUS.md` and G08 implementation contract. Preserved
  existing Int/Float rules with explicit `WidenFloat` IR conversions at Float
  local/parameter/return boundaries. Mixed numeric runtime operators widen Ints.
  Semantic checking diagnoses oversized integers with E3012; interpreter
  literal decoding returns errors and integer arithmetic uses checked operations.
- **Backend:** Generated JavaScript uses BigInt/Number to retain numeric kinds,
  preserve large integers, implement correct division and check i64 overflow.
  JS stdlib length now produces a BigInt and counts UTF-8 bytes. Numeric helpers
  live in `src/compiler/numeric_runtime.js`, embedded by the Rust backend.
- **Tests:** Four failures reproduced before implementation: mixed arithmetic,
  overflow panic, oversized literal acceptance and invalid leading-zero JS output.
  Afterward all 65 library tests passed, including real Node output/error
  comparisons with interpreter results. CI now explicitly installs Node 22.
- **Docs/examples:** Added the numeric example, expected-output fixture and
  lesson; updated spec, contributor prerequisites and permanent agent context.
- **Limitations:** Full Float formatting/non-finite parity, typed HIR, source
  spans, return completeness and private module execution remain incomplete.
  Windows Application Control has previously blocked CLI execution; library/Node
  results do not imply CLI assertions ran. No native/WASM or platform-readiness
  claims are made.
- **Next dependency:** Return completeness and diagnostic locations in the
  existing straight-line language, before adding control flow.

## 2026-09-12 — Validate module function bodies

- **Milestone:** Executable-subset correctness prerequisite to M12 expansion.
- **Changed:** Extracted shared function-body validation in
  `src/compiler/semantic.rs` and applied it to every module function, exported
  or not. Each body gets its own scope. Entry-signature restrictions remain
  exclusive to top-level `main`; existing diagnostic codes are reused.
- **Why:** Invalid module bodies previously passed semantic analysis and could
  reach execution or code generation. Two new regression tests failed before
  the fix: invalid module bodies and references outside a function's scope.
- **Tests added:** Four semantic tests cover 16 invalid exported/private body
  cases, scope isolation, ordinary module `main` execution, and the executable
  module example. A CLI regression and `tests/fixtures/invalid-module.svr`
  check rejection by source `check`, `run`, IR build and JS build.
- **Documentation/example:** Added `examples/modules/main.svr` and initial
  `docs/course/` module lesson; updated spec, roadmap, production handoff,
  assessment follow-up and agent briefing. Parser/AST/IR/runtime contracts
  required no representation changes; this fixes traversal of existing nodes.
- **Validation:** Focused module tests passed after reproducing the failure.
  The full test attempt passed all 60 library tests (including the module example
  producing `42`), then Windows Application Control blocked the binary test
  target with OS error 4551. The separate CLI run also encountered the existing
  helper's Application Control skips, so CLI assertions are not verified on
  this machine for this change. Formatting, `cargo check`, `cargo test --no-run`,
  strict all-target/all-feature Clippy and `git diff --check` completed without
  code errors. Cargo printed home-path canonicalization warnings.
- **Remaining limitations:** Private module functions are checked but not
  callable/lowered. No implicit module-local lookup was added; exported calls
  use `module::function`. Numeric conversion, overflow, return completeness,
  source spans and backend consistency remain as documented in the assessment.
- **Next task:** Add regression coverage for numeric widening accepted by the
  checker but unsupported by the interpreter, then fix conversion consistently
  across validation, IR and execution. Run CLI regressions in an environment
  where Application Control permits the built binaries.

## 2026-09-12 — Repository handoff and M12 assessment

- **Milestone:** M12 project checker remains in progress; assessed inherited
  M0-M11 foundations before implementation.
- **Changed:** Added `docs/CODEX_HANDOFF_ASSESSMENT.md` and root `AGENTS.md`;
  established this development log. No compiler, syntax, tests or examples changed.
- **Why:** Preserve the existing Rust architecture, distinguish executable
  functionality from Fielddesk's target syntax, and provide persistent context
  for human and AI contributors.
- **Inspection:** Reviewed documentation, configuration/CI, all compiler and CLI
  modules, tests, examples, repository status/history and unfinished-work markers.
- **Tests added:** None; this is reconnaissance and documentation only.
- **Validation:** `cargo test -- --nocapture` passed 56 library and 12 CLI tests,
  with zero failures/ignored tests and no Application Control skip messages.
  Formatting, `cargo check`, `cargo test --no-run`, strict all-target/all-feature
  Clippy and `git diff --check` completed without errors.
  Cargo initially stalled with a home-path canonicalization warning; an approved
  outside-sandbox test run completed successfully.
- **Limitations:** Findings in the assessment are based on source inspection,
  not newly added regression probes. Existing tests do not establish module-body
  validation, numeric correctness or interpreter/JavaScript equivalence. Course
  materials remain absent. Prior Claude authorship cannot be determined per file
  from the inspected Git author metadata.
- **Next task:** Reproduce and fix missing module-body semantic validation in a
  bounded regression-tested change, then address numeric/runtime/backend contract
  gaps before returning to the documented M12 service-contract expansion.

## 2026-10-14: Refresh optimized Windows toolchain after G05 implementation contract

- Built `cargo build --release --locked`; the optimized compiler passes the
  complete language-test subprocess acceptance suite, including both reusable
  dependency test packages, malformed input, effects and status isolation.
- Packaged target/toolchain/language-tests-release/sovra-windows.zip and verified
  its exact ZIP checksum, corruption rejection, installation/no-overwrite rules,
  restricted-PATH project creation/check/run/test and Task Manager operations.
- ZIP SHA-256: b99feff319aa97ce1b58371fc28a5e752d3d839a316e57c4b65380be27d882cf.
- Compiler SHA-256: ef67d3988c307ee1c85bcdffd6526d252deb8aba49024929a99ea22e666f648e.
- Formatting and diff whitespace checks pass. This is local release-profile
  artifact evidence, not hosted CI or clean-machine deployment qualification.
  The retained standalone Task Manager ZIP still belongs to the earlier baseline.
- Next: run this ZIP on a clean compatible Windows VM and collect hosted CI
  evidence; formatting/registry/editor tools remain planned public contracts.

## 2026-10-14: Update the course for the installed toolchain

- Added Windows installation and first-project lesson, plus Task Manager and
  reusable Notes/Budget package exercises. Expanded the course index to include
  existing I/O, decoding, terminal and application-checker lessons.
- Explained installed `svr` versus contributor Cargo commands, shipped examples
  versus repository-only dogfood paths, and Node/native deployment boundaries.
- Updated native-build tutorial to test before building and module lesson to
  distinguish executable local packages from partial application scanning.
- Verified create/check/run/test with the optimized compiler, Task Manager
  add/complete/list by exact title, all six library tests, relative course links
  and diff whitespace. Corrected the draft completion example after actual
  execution rejected a numeric selector; no compiler change was necessary.
- Repaired accidental character substitutions in the preceding roadmap edit,
  preserving HEAD content and adding the intended M13 implementation checkpoint.
- Existing ZIPs retain their packaged documentation snapshot. Rebuild packaging
  to include these newest lessons; clean Windows qualification remains pending.

## 2026-10-14: Pre-VM functionality audit and package correction

- Inspected current CLI/test routing, root package compilation, native runtime
  validation/linking, project creation and Windows installation/packaging.
- Reproduced the unwanted packaged course with a failing artifact regression.
  The builder now excludes docs/course before computing integrity and ZIP hashes;
  the replacement ZIP passes course exclusion and full installation verification.
- Executed 427 Rust tests (none ignored), strict Clippy, formatting, doc-test stage,
  Windows MSVC all-target compile check and all configured non-native acceptance
  suites: nine dogfood apps, process/file/text/runtime parity, persistence, GUIs,
  reusable adapters, Notes, HTTP, archive safety and structural depth checks.
- Relocated/offline native runtime, installed optimized compiler builds and
  source-independent package/application launches pass. Native runtime passed
  22 cases exercising all 14 registered builtins. Task Manager parity passed
  18 cases, matching output/status and stored bytes.
- No compiler/runtime defect was reproduced by these checks; no speculative
  semantics change or test weakening was introduced. See PRE_VM_AUDIT.md for
  verified boundaries, remaining hosted/MSRV/clean-Windows qualification and
  native/Node requirements. Fresh artifact verification is recorded below.

### Final pre-VM artifact evidence

- target/toolchain/pre-vm-ready/sovra-windows.zip passed exact-archive installation,
  course exclusion and restricted-PATH create/check/run/test. SHA-256:
  77942828ef471e3d98b460e433b0ac6da710ea6d8e754999fc636cb0904dfca3.
- target/native-task-manager/pre-vm-audit/sovra-task-manager.zip passed archive
  verification without developer tools on PATH, damaged-download rejection and
  all 18 retained-executable parity cases. SHA-256:
  47242e87ea7fa9a9f00e8cf3e3ac302db4ddd32da06cac14bfe2f44cca5408f9.
- verification.json records local Windows evidence and clean_machine_qualified
  false. User VM and hosted execution remain next gates, not completed claims.

## 2026-10-14: Diagnose double-click launch and add terminal launcher

- Executed the user's older downloaded native artifact with help and no arguments.
  Both print usage and exit 0: this is the documented CLI behavior, not an OS block
  or runtime crash. That archive explicitly omits the browser GUI.
- Added start-task-manager.cmd to native packaging. It opens existing interactive
  mode and uses LOCALAPPDATA/Sovra/Task Manager/tasks.txt for persistence. It keeps
  failures visible and preserves exit status without changing compiler/main semantics.
- Added real-launcher regression and CI coverage for paths containing spaces/!,
  restricted PATH, task creation/restart and corruption preservation/error visibility.
  The regression passes using the validated native application. A fresh launch-ready
  package is being verified; no files in the user's extracted folder were changed.

## 2026-10-15: Prioritize Sovra UI and implement a private desktop renderer

- User clarified the app must open with Sovra UI in a desktop window; browser
  and terminal launchers do not meet that goal. UI work is the active priority.
- Added generic WPF/Windows PowerShell renderer and small C# WinExe launcher,
  separate from the trusted Rust compiler. Existing private SVR-UI-1 views,
  ui-view/ui-event functions and all application/persistence logic remain Sovra.
  No browser, Node host, HTTP listener, public ABI or language changes were added.
- Native Task Manager and an unrelated reusable component share the renderer.
  Added real WPF control/event tests through interpreter and native execution,
  literal Windows argv transport, views/size/node limits, stale actions, corrupt
  state preservation, process-output limits, timeout and failure behavior.
- Code review found hidden startup failures and invisible silent nonzero events.
  Moved host import inside error handling, added launcher fallback diagnostics,
  explicit nonzero event notices, and regression checks. Labels use literal
  TextBlocks rather than interpreting underscores as native access-key markup.
- Visible native-window Add/Complete/Delete test passed; screenshot retained at
  target/desktop-ui/desktop-v1/window.png and inspected. Actual packaged WinExe
  startup/close, spaced paths, no developer tools on PATH and missing-host error
  dialog test also passed using isolated data; user state was not modified.
- Exact desktop-v2 ZIP passes checksum/member safety/complete integrity checks
  and actual native control tests after extraction to a path with spaces.
  Corrupt ZIP, unsafe paths/links, duplicate members and bad manifests are rejected.
- CI now packages/verifies/tests this private Windows adapter and uploads the ZIP.
  Existing browser component tests still pass. No hosted or clean Windows
  qualification is claimed. Public UI API and other platform adapters remain planned.
- Retained UI ZIP: target/desktop-ui/desktop-v2/sovra-task-manager.zip
  SHA-256: 520a0f44ab7662bbaa76145aff6e4141a8409a391f28675ff27eed6be5d12ed2.
  Extract all files and open Sovra UI.exe. Windows PowerShell/.NET is required;
  neither Node, Rust nor the Sovra compiler is required for this packaged app.
- Next: stabilize component/layout/state/lifecycle contracts, preserve focus/input
  during updates, improve Task Manager grouping, qualify accessibility/VM behavior,
  then request approval before publishing a UI package/compatibility contract.

## 2026-11-12: package task and real-host acceptance

Compiler-owned task descriptors now select package roots/cwd, including nested
entries. Bounded preparation saves related source buffers and refuses dirty
manifests. Package Check explicitly compiles dependency-free entry graphs with
`--executable-package`; ordinary scanner behavior remains. Real Linux VS Code
1.106.0 accepts unsaved dependency diagnostics/navigation, manifest refusal,
Check/IR/JS/Run tasks and restart. Its global task save policy remains user-owned;
the unrelated-draft test selects `task.saveBeforeRun=never`. See
[task contract](reference/editor-package-tasks.md)
for bounds and limits. G09 bounded existing-entry scope is complete for portable
behavior/Linux; G10 formatter qualification is next. Windows/macOS, MSRV, release
and independent security qualification remain separate. Task Manager stays on hold.

## 2026-11-12: G10 Linux write qualification

`fmt --write` now enables the existing guarded replacement path on Linux as well
as Windows. Tests cover permission preservation, unchanged inode/timestamp,
read-only/link/special-mode refusal, staging cleanup and failure injection for
source identity, mode and parent changes. A test fixture now sets its initial
mode explicitly so restrictive process umasks cannot hide the injected change.
Existing token/comment/AST/fixed-point and interpreter/JavaScript preservation
checks remain active. Other hosts stay disabled. Imports and package-directory
formatting remain deferred; this is a partial G10 checkpoint. No Task Manager
features changed. Replacement remains a best-effort conflict check, without an
atomic cross-process lock or ACL/xattr preservation guarantee.

## 2026-11-12: G10 import-aware single-file formatting

The package compiler and formatter now share the existing token-level import
parser. No new grammar or resolver is introduced. Formatter output validates
ordered import alias/module identities alongside token spelling, comments,
normalized AST and fixed points. Unresolved imports require no manifest or
dependency reads; nested/malformed imports still fail. Regression coverage uses
comments inside import paths, duplicates, CRLF/Unicode, malformed syntax and
formatting both entries in a copied real package graph with interpreter/JS
behavior comparison. Guarded Windows/Linux writes remain available. Directory
formatting and macOS write qualification remain G10 work. No Task Manager
features changed. This supersedes the first-slice import rejection above.

Import-slice validation: 627 all-target Rust tests, strict Clippy, rustfmt and
documentation links passed on Linux. The real formatter suite passed eight
programs, 261 existing comment placements, import trivia and copied-package
guarded writes with interpreter/JavaScript parity. Local hashes and results are
recorded in `target/checked-evidence/g10-import-formatter-verification.json`.
Windows execution of this slice remains a separate platform gate.

## 2026-11-12: G10 read-only package graph formatting checks

Explicit `fmt --package --check DIR` now follows the existing compiler resolver
and deduplicates canonical entry files. It includes local dependencies outside
the root, without recursive scanning, execution or writes. A 128-package cap,
16 MiB cumulative manifest/source input cap and 64 MiB cumulative output cap
bound preparation. Manifest snapshots precede a second graph resolution; source
and manifest snapshots are rechecked before reporting any formatting notices.
Errors retain source ownership and emit no partial style report. This remains
best-effort disk conflict detection. Package stdout/write modes are usage errors.
Regression coverage includes shared aliases, nested entries, unrelated sources,
clean/dirty states, malformed provider syntax, missing dependencies, link policy,
no-write timestamps and graph/byte ceilings. CI runs the package formatter suite.
Next is multi-file write qualification; macOS writes remain deferred. No Task
Manager features changed.

Package-check checkpoint validation: 628 all-target Rust tests, strict Clippy,
rustfmt, doc links, the dedicated package formatter CLI suite and existing
interpreter/JavaScript formatter preservation suite passed on Linux. Local
evidence: `target/checked-evidence/g10-package-check-verification.json`.

## 2026-11-12: G10 staged package writes

Explicit `fmt --package --write DIR` now preflights and stages all canonical graph
entry outputs before any original replacement. Local dependencies outside the
root are included; manifests and unrelated sources stay unchanged. All snapshots
and staging identities/metadata/bytes are validated before publication; manifests
and the current source/staging are checked again per replacement. Staging reads
use retained handles. Linux metadata comparisons now include link counts and
Windows comparisons include file attributes. Existing single-file writes reuse
the same staging primitive.

Publication is atomic per file, not across the package: late failures stop,
report the changed-file completion count, retain earlier replacements and clean
unpublished staging files. No rollback or filesystem locking is claimed. The
existing 128-entry, cumulative input/output and per-file limits remain active.
Regression tests inject manifest/source/staging-content/staging-identity/link
changes before publication and external edits after the first replacement.
CLI tests cover valid writes, late-invalid-source preflight refusal, read-only
and hard-link policies, unchanged inode/timestamps and unchanged manifests.
Windows/Linux enable the command; new execution evidence is Linux-only. macOS
writes and cross-platform qualification remain G10 gates. Task Manager remains
on hold. This supersedes the earlier package-write deferral.

Staged-write validation: 630 all-target Rust tests, strict Clippy, rustfmt,
documentation links, package CLI write/no-op/failure tests and the existing
formatter interpreter/JavaScript preservation suite passed on Linux. Local
evidence: `target/checked-evidence/g10-package-write-verification.json`.

## 2026-11-12: G10 exact-host qualification reports

`scripts/qualify-formatter.mjs` now retains platform/architecture, compiler and
selected checkout hashes, version logs, formatter-related Rust regressions and
both real CLI formatter suites. It checks hashes again after execution and
records command statuses, timeouts/signals and log hashes. Missing/wrong compiler
regressions require failed reports and forbid qualification. Package tests accept
an explicit compiler path; unsupported hosts now explicitly verify standalone
write refusal as well as package write refusal.

Three-OS CI invokes the report runner and uploads reports/logs with `always()`.
Windows/Linux success means writes verified on that host. macOS success means
its disabled-write policy was verified, not that writes were enabled or qualified.
Only actual retained host reports can close execution gates; this change does
not claim remote Windows/macOS runs. Task Manager remains unchanged.

Host-report validation: all five recorded commands passed on Linux, including
14 formatter-related Rust regressions and both real CLI suites. Missing/wrong
compiler and malformed-option regressions, workflow YAML structure, rustfmt and
doc links passed. Actual report: `target/formatter/linux-x64-verification.json`.
No remote platform execution was performed in this checkpoint.

## 2026-11-12: formatter open-race hardening

Review before G11 found that pathname regular-file checks preceded a plain open:
a replacement FIFO could block before bounded reads began. Snapshot and conflict
reads now share an opened-handle check that rejects unexpected metadata before
reading. Linux x86/x86_64/aarch64 add nonblocking/no-follow flags; Windows opens
reparse points directly and rejects their handles. No dependency was added;
Linux flag values are explicitly limited to the stated architectures. Other
architectures retain regular-handle/metadata checks without those flags.

A deterministic Linux test replaces the already-statted source with a no-writer
FIFO, a link to the original and a different regular file. All are rejected and
original/external bytes remain intact. Existing best-effort parent/final-rename
race limitations remain. Windows execution and macOS write gates stay open.
Next: G11 structured application work under accepted G11 implementation contract. Task Manager
features remain unchanged.

Open-race validation: 631 all-target Rust tests, strict Clippy, rustfmt and
documentation links passed on Linux x86_64. The host qualification runner passed
all five commands, including replacement regressions and both real formatter CLI
suites. Local evidence: `target/checked-evidence/g10-open-race-verification.json`.

## 2026-11-12: G11 retained application alias/record syntax

Added `compiler::project::application::syntax::parse` as a library-only partial
syntax API. The existing application collector retains executable alias/record
AST nodes and source byte ranges with explicit unparsed token envelopes. Module
clones share the metadata through Arc. Limits are 1 MiB source, 4096 declarations
and 8192 fields; metadata exhaustion is explicit and does not disable existing
application inspection. No grammar, default-check contract, execution or Task
Manager behavior changed. Unresolved semantic names may still have syntax nodes;
unknown application forms remain unparsed, never asserted as valid.

Regression coverage includes Unicode/CRLF source ranges, exported records/field
annotations, unresolved names, malformed declarations, lexical failures, nested
unparsed declarations, exact/exceeded quotas and ordinary inspection continuing
when optional metadata is unavailable. Next: structured callable/body coverage.
Platform gates and full M12 acceptance remain separate.

The public source-span integration test also exposed that executable record
`type_span` included the field name/colon. Fixed the shared parser to retain the
annotation-only range, including qualified names, with a Unicode/CRLF parser
regression. Both application and executable consumers now use the corrected
source-owned annotation range.

G11 type-syntax validation: 637 all-target Rust tests, strict Clippy, rustfmt,
doc links and formatter interpreter/JavaScript preservation checks passed on
Linux. Evidence: `target/checked-evidence/g11-type-syntax-verification.json`.

## 2026-11-12: G11 callable/body and service syntax

Added `syntax::parse_callables` and `syntax::parse_services` as library-only APIs.
Current application inspection admits file syntax, then shared executable parsing
retains source-owned callable headers and actual nested body AST nodes. Task
keyword adaptation retains original spans without making tasks executable.
Service containers retain prototypes, signatures and optional bodies; prototype
adapter braces are discarded. Aggregate token gaps remain explicit, and unknown
or malformed syntax rejects the whole request. Ordinary functions/aliases named
`service` are skipped through their retained declaration ranges, preventing false
container recognition.

Limits cover 1 MiB source, 65,536 tokens, 4096 body-bearing callables, 1024 services
and 4096 operations, alongside existing type syntax quotas. Exact/exceeded limits,
Unicode/CRLF spans, exports, nested bodies, signature-only services, unsupported
forms, unresolved semantic names and no partial tables have regression coverage.
No default checker, runtime, grammar or Task Manager changes were made. Next:
application import nodes and checker coverage integration. Full M12 acceptance
and platform qualification remain separate.

Callable/service validation: 646 all-target Rust tests, strict Clippy, rustfmt
and documentation links passed on Linux. Local source/test artifact hashes and
results: `target/checked-evidence/g11-callable-service-syntax-verification.json`.

## 2026-11-12: application import nodes and opt-in checker coverage

`syntax::parse_file` now retains single-line dotted import nodes with source
segments/order/duplicates/spans and aggregate coverage. It reuses existing
application import grammar without resolving filesystem targets. Unsupported
syntax fails rather than becoming covered; empty gaps never establish semantic
validity.

`check_service_calls_with_syntax` returns the existing service-check result plus
separate optional coverage built from the exact same loaded source strings.
A private snapshot-inspection result supports reuse without a second source read.
Default APIs/CLI schemas stay unchanged. Coverage admits 128 files, 16 MiB source
and 262,144 retained tokens, with existing per-file limits; cumulative exhaustion
makes the projection unavailable while semantic diagnostics remain intact.
Regression tests cover grammar/order/spans, exact/exceeded quotas, malformed and
unavailable files, semantic errors despite full syntax coverage and equivalence
to existing checker results. Coverage limits are not new blanket read budgets on
the partial checker. Structured route/model/auth/page coverage and eventual
default strict validation remain G11/M12 work. Task Manager remains unchanged.

Import/coverage validation: 651 all-target Rust tests, strict Clippy, rustfmt
and doc links passed on Linux. The strengthened cumulative token test also
passed at and above 262,144 retained tokens. Evidence:
`target/checked-evidence/g11-import-coverage-verification.json`.

## 2026-11-12: structured entry containers and existing binding members

Added `syntax::parse_entry_blocks` as an independent bounded library projection
for source-line top-level app headers and existing route/page/schedule/services/
data/auth members. It reuses current scanner grammar helpers and preserves
source spans, list order/duplicates, decoded paths and target/schedule spellings.
No binding/type/HTTP/policy resolution, parameter injection, new syntax or runtime
behavior is introduced. Unknown fields and nested forms remain explicit gaps;
malformed recognized members reject the whole request. Entry-only coverage never
asserts full validation, and existing `parse_file`/checker/default APIs are unchanged.

Limits admit 1 MiB source, 65,536 tokens, 128 app containers and 4096 cumulative
member/unknown-line records. Regression tests include exact/exceeded limits,
Unicode/CRLF spans, preserved grammar, malformed declarations, nested unknown
forms and the real Fielddesk entry with its title explicitly unparsed. Next:
combined entry/declaration coverage. Model/auth/page bodies, concrete unapproved
binding/policy designs and full M12 acceptance remain open. Task Manager remains
unchanged.

Entry-node validation: 656 all-target Rust tests, strict Clippy, rustfmt and
documentation links passed on Linux. Evidence:
`target/checked-evidence/g11-entry-syntax-verification.json`.

## 2026-11-12: combined entry/declaration coverage

`syntax::parse_combined` now composes entry and declaration/import projections
against original tokens. Only recognized entry envelopes are privately filtered
from declaration admission; no source masking/rewriting changes byte or Unicode
scalar positions. Full-token structural preflight and existing quotas apply
before filtering, and EOF is retained. Source ranges unparsed by both projections
remain gaps, including unknown entry fields/nested forms. Known entry coverage
never promotes hidden imports/callables/services or authorizes runtime behavior.

Regressions cover the real Fielddesk file, explicit unknown title retention,
Unicode/CRLF and inline-after-entry positions, unknown nested content, EOF-only
entries, strict existing APIs and identical ordinary declaration projections when
no entries exist. Default checkers/CLI and existing opt-in checker projection stay
unchanged. Next: project integration of combined coverage. Full M12 checking,
model/auth/page bodies and platform gates remain open; Task Manager is unchanged.

Combined-coverage validation: 661 all-target Rust tests, strict Clippy, rustfmt
and documentation links passed on Linux. Evidence:
`target/checked-evidence/g11-combined-syntax-verification.json`.

## 2026-11-12: opt-in combined project coverage

Added `check_service_calls_with_combined_syntax` with separate checker and combined
syntax results from the same loaded source strings. Shared generic quota accounting
serves both the unchanged declaration-only projection and the new projection.
Limits remain 128 files, 16 MiB source and 262,144 retained tokens; original entry
tokens, including unknown contents, count before filtering. Per-file failures
remain explicit and cumulative exhaustion returns no partial projection.

Project regressions confirm unchanged diagnostics/files, E4096 preserved despite
empty combined gaps, Unicode unknown-field ranges and semantic errors preserved
on metadata exhaustion. Exact/exceeded file/byte/token limits are exercised,
including large unknown entry contents to prevent hidden-token quota bypass.
No default checker, CLI, syntax grammar, runtime or Task Manager behavior changed.
Further structured M12 validation, model/auth/page bodies and platform gates remain.

Combined project validation: 665 all-target Rust tests, strict Clippy, rustfmt
and documentation links passed on Linux. Evidence:
`target/checked-evidence/g11-project-combined-coverage-verification.json`.

## 2026-11-12: core semantic validation of self-contained local functions

Added `check_local_functions(source)` as an additive source-only API. It builds
an executable Program from retained ordinary function/alias/record ASTs and uses
the core SemanticAnalyzer, preserving canonical primitive/type/name/call/field/
condition/return-path rules and original diagnostic ranges. The result separates
combined syntax, submitted function count and local semantic diagnostics.

Application imports, service declarations and task/service callables explicitly
make this limited request unavailable rather than being silently omitted or
misclassified. Entry bindings/unknown fields remain unvalidated even with empty
local diagnostics; entry-only input submits zero functions. Existing AST/depth/
diagnostic and combined syntax limits remain active. No default checker, CLI,
runtime, grammar or Task Manager behavior changed.

Parity regressions compare standalone and entry-adjacent local functions across
valid records/aliases/widening and invalid annotations, calls, fields, conditions,
unknown names and return paths, including exact diagnostic codes/messages and
Unicode/CRLF source ranges. Additional tests cover missing semantic contexts,
invalid syntax and continued strict behavior of existing inspection. Imported/
service/task contexts, model/auth/page bodies and full M12 validation remain open.

Local semantic validation: 669 all-target Rust tests, strict Clippy, rustfmt
and documentation links passed on Linux. Standalone/application parity covered
ten valid/invalid cases. Evidence:
`target/checked-evidence/g11-local-semantic-verification.json`.

## 2026-11-12: structured route/page shape validation

Added source-only `check_entry_paths` over retained app members. Extracted scanner
route/page method/path/duplicate helpers so structured validation reuses existing
rules/codes instead of creating a second dialect. Scanner target resolution,
locations and ordering remain unchanged; the additive API emits exact member
ranges in source order. Counts describe submitted declarations, not valid bindings.

The limited scope deliberately excludes target resolution, placeholder arguments,
import visibility, policies, schedules and body validation. Missing targets still
fail ordinary project checks even when this API has empty path diagnostics.
Existing entry quotas plus 1024 diagnostics/1 MiB cumulative message bytes bound
results. Exhaustion rejects the whole request without partial success.

Regressions compare scanner codes/messages across ten invalid cases, preserve
Unicode/CRLF member spans, verify target-check separation and exercise exact/
exceeded diagnostic counts and cumulative byte exhaustion. No syntax/default
checker/runtime/CLI or Task Manager behavior changed. Further structured binding/
context checks and full M12 acceptance remain open.

Entry-path validation: 673 all-target Rust tests, strict Clippy, rustfmt and
documentation links passed on Linux. Scanner parity covered ten invalid cases.
Evidence: `target/checked-evidence/g11-entry-path-validation-verification.json`.

## 2026-11-12: unqualified local route target resolution

Added `check_local_route_targets` against retained ordinary function declarations
in the same source. Resolution returns original route/identifier/declaration
ranges and callable indices; it never selects comments/literals or file-order
winners. Missing names retain E4033 scanner wording at exact identifier tokens.
Ambiguous names, imports, services/tasks and qualified route targets explicitly
make the limited context unavailable. Diagnostic count/message-byte exhaustion
returns no partial result under existing quotas.

Tests cover Unicode/CRLF spans, misleading literal/comment spellings, declaration
indices, exact/exceeded diagnostic counts, byte exhaustion and scanner code/message
parity. Separate tests prove resolved name identity does not establish body/type
validity or placeholder/parameter compatibility. Existing source/checker/CLI and
runtime behavior are unchanged. Cross-module/parameter context and model/auth/page
bodies remain M12 work; Task Manager remains unchanged.

Local route target validation: 677 all-target Rust tests, strict Clippy,
rustfmt and documentation links passed on Linux. Final targeted regressions
also passed after a lint-only comparison cleanup. Evidence:
`target/checked-evidence/g11-local-route-target-verification.json`.

## 2026-11-12: explicit local placeholder parameter names

Added `check_route_placeholders` implementing the accepted requirement that each
route placeholder match an explicit handler parameter name. Missing names use
E4144 at the original path string token; missing target and shared route shape
errors remain present. Parameters are indexed once per handler and diagnostics
are source ordered. No implicit request/session injection, HTTP decoding/type
rule, extra-parameter binding or task execution is introduced.

Repeated placeholder names explicitly require unavailable binding context rather
than choosing semantics. Duplicate parameters fail existing signature parsing or
the ambiguity guard. Existing unsupported target contexts and diagnostic quotas
remain active; exhaustion yields no partial result. Tests cover original Unicode/
CRLF ranges, missing/matching names, retained missing-target/shape failures,
unresolved types/extra parameters outside scope, duplicate/repeated ambiguity,
exact/exceeded diagnostic counts and cumulative byte exhaustion. An initial test
expected all duplicate parameter failures at the new guard; it now correctly
asserts the existing parser's earlier duplicate rejection. Default checker/CLI,
language grammar and Task Manager behavior stay unchanged. Full binding/type/
context validation and M12 completion remain open.

Placeholder-name validation: 681 all-target Rust tests, strict Clippy, rustfmt
and documentation links passed on Linux. Evidence:
`target/checked-evidence/g11-route-placeholder-verification.json`.

## 2026-11-12: local scheduled-declaration target checks

Added `check_local_schedule_targets` using retained ordinary/function task
identities and exact identifier spans. Shared scanner helpers preserve duplicate
schedule-text/target E4071 and missing-target E4072 rules/messages without changing
default scanning. Only unique existing bindings return indices; ambiguous/import/
service/qualified contexts remain explicitly unavailable. Existing source/entry
and diagnostic quotas reject exhausted requests without partial bindings.

Regressions cover source identity/kinds, Unicode/CRLF ranges, scanner parity,
unsupported contexts, exact/exceeded diagnostic count and cumulative bytes.
Separate return-contract tests demonstrate that a bound task may still fail
E4131. Schedule text, argument/return/type validity, task invocation, scheduler
execution and lifecycle are outside scope. Task Manager software is unchanged.
Qualified route binding spelling and HTTP conversion still need focused design;
further authorized structured M12 areas remain available without inventing those
semantics. Full M12 acceptance and platform qualification remain open.

Schedule target validation: 685 all-target Rust tests, strict Clippy, rustfmt
and documentation links passed on Linux. Parity compares code/message sets while
separately preserving structured source order and scanner target order. Evidence:
`target/checked-evidence/g11-schedule-target-verification.json`.

## 2026-11-12: auth containers and policy-header syntax

Added independent `syntax::parse_auth_blocks`, reusing current scanner policy
header grammar and retaining role/action/model lists, original spans and explicit
condition coverage. Every where clause stays `Unparsed` and remains in aggregate
gaps. Provider/user fields, nested forms and outside declarations remain gaps;
malformed recognized policies and unclosed containers reject the request. No
role/model/context/type checking or runtime authorization is established, even
when a header matches scanner metadata or all syntax gaps are empty.

Limits are 1 MiB source, 65,536 tokens, 128 containers, 4096 nontrivia body lines
and 8192 cumulative action/model items. Tests exercise exact/exceeded metadata
bounds, source/token refusal, malformed/nested syntax, Unicode/CRLF ranges,
Fielddesk provider/user/guard gaps and scanner header parity without erasing an
explicit false condition. Existing combined/checker APIs and CLI behavior are
unchanged. Policy contexts/typing still need the focused designs required above;
model/page bodies, broader structured integration and full M12 acceptance remain
open. Task Manager and application runtime behavior are unchanged.

Auth syntax validation: 690 all-target Rust tests, strict Clippy, rustfmt and
documentation links passed on Linux. Strengthened targeted source/token quota
regressions also passed. Evidence:
`target/checked-evidence/g11-auth-header-syntax-verification.json`.

## 2026-11-12: additive auth-aware source/project coverage

Added `syntax::parse_with_auth` and `check_service_calls_with_auth_syntax` without
relaxing earlier syntax/checker APIs. Recognized auth and entry envelopes are
privately filtered from declaration admission using original tokens; overlapping
container ranges are rejected. Shared token-gap intersection preserves every
where clause, provider/user field and unknown nested form. No hidden function,
service or import is promoted from unparsed auth content, and no policy validity
or permission result is asserted. Unsupported outside model/page declarations
still reject the source.

The project report uses the same loaded sources and generic file/source/token
quotas as existing projections, while semantic diagnostics remain unchanged,
including E4096 with empty metadata gaps. Tests cover guard/context preservation,
hidden nodes, Unicode/CRLF coordinates, EOF containers, strict older APIs,
project diagnostic equivalence and original opaque guard-token accounting at and
above cumulative limits. Policy typing/context design, model/page coverage and
full M12 checking remain open. Task Manager and runtime behavior are unchanged.

Composition review additionally found an interrupted-header hazard: excluding a
container between a service/function/type header and later tokens could make a
filtered stream appear valid. Original-token boundary checks now reject that
case before declaration admission, including on the existing app-aware path.
Regressions cover service/auth, function/auth, alias/auth and service/app cases.

Auth-aware coverage validation: 695 all-target Rust tests, strict Clippy,
rustfmt and documentation links passed on Linux, including actual opaque guard
tokens at/exceeding project quota and interrupted-header regressions. Evidence:
`target/checked-evidence/g11-auth-aware-coverage-verification.json`.

## 2026-11-12: data declaration headers and local policy model references

Added independent `parse_data_declarations` with model/enum category, name-token
and envelope spans, keeping every nonempty field/variant body explicitly unparsed.
No model-to-record translation, generic/optional/default grammar, enum runtime
representation, nominal type assertion or generated model/query API is introduced.
Limits admit 1 MiB source, 65,536 tokens and 4096 data headers; nested unknown
forms are not promoted and unclosed recognized containers reject the request.

`check_local_policy_models` resolves unqualified source-header model references
only to unique explicit same-source Model declarations. Enums/records do not
satisfy them; imports, qualified names and ambiguous data names remain unavailable
contexts. A shared scanner helper preserves E4081 wording while the source API
uses original header spans. Conditions/context fields and data bodies stay gaps,
so name matching never validates or authorizes a policy. Existing diagnostic
count/byte quotas return no partial result on exhaustion.

Tests cover source categories/spans, opaque bodies, exact/exceeded declaration
and diagnostic caps, lexical/source/token refusal, enum/model distinction,
ambiguity/import boundaries, scanner parity and real Fielddesk model/enum headers.
Default checking, aggregate coverage, CLI/runtime and Task Manager behavior are
unchanged. Typed model/page bodies, policy context/type design and full M12
acceptance remain open.

Data/policy-model validation: 701 all-target Rust tests, strict Clippy, rustfmt
and documentation links passed on Linux. Strengthened targeted regressions
also reject ordinary records as model references. Evidence:
`target/checked-evidence/g11-data-policy-model-verification.json`.

## 2026-11-12: render headers and local page-route names

Added independent `parse_render_declarations` using existing scanner signature
structure for explicit page/view parameters. Names/header/envelope spans and raw
annotations are retained; every nonempty render body remains unparsed. Absent
return text is not converted to Unit, and pages/views are never fabricated as
executable Function nodes. No render result, generic/optional type, UI component,
binding or lifecycle semantics are introduced.

`check_local_page_targets` resolves unqualified source-local page-route names only
to unique Page/View declarations, not ordinary functions. Imports, qualified and
ambiguous contexts remain unavailable. Shared scanner E4042 rules/messages use
exact target spans in the additive API while default behavior remains unchanged.
Source/token/declaration/parameter and diagnostic count/byte quotas bound results
with no partial result on exhaustion.

Tests cover explicit/unknown/missing annotations, no Unit defaults, opaque/nested
UI bodies, exact/exceeded metadata/diagnostic limits, source spans, declaration
kinds, scanner parity and real Fielddesk page/view headers. Placeholder/argument
binding, result/type checking, typed bodies and full M12 integration remain open.
Default checking/CLI/runtime and Task Manager behavior are unchanged.

Render-header review additionally found that unresolved return text could extend
into a following declaration and consume its body. Boundary checks now reject
intervening declaration keywords/recognized line-start headers; regressions cover
following functions and views. This does not select render/function-type results.

Render/page target validation: 707 all-target Rust tests, strict Clippy,
rustfmt and documentation links passed on Linux, including interrupted-header
regressions. Evidence:
`target/checked-evidence/g11-render-header-page-target-verification.json`.

## 2026-11-12: explicit local page/view placeholder parameters

Added `check_page_placeholders` for the accepted explicit-name requirement on
page-route placeholders. Missing names use E4145 at original path literal spans;
existing missing-target/page shape errors stay visible. Only resolved shape-valid
Page/View targets submit placeholders. Signature name sets are cached per retained
declaration; diagnostics are source ordered and bounded by existing count/byte
quotas. Exhaustion returns no partial binding result.

Unresolved parameter types, extra parameters, HTTP conversion, implicit context
injection, render-result typing and UI bodies remain unvalidated. No default Unit
is assigned. Repeated placeholder semantics remain an unavailable context, while
duplicate parameters fail existing signature parsing or the guard. Tests cover
Page/View kinds, Unicode/CRLF spans, missing/matching parameters, preserved target/
shape errors, old inspection strictness and exact/exceeded diagnostic count/byte
budgets. Default checker/CLI, runtime and Task Manager behavior are unchanged.
Full binding/type/context and M12 validation remain open.

Page placeholder validation: 711 all-target Rust tests, strict Clippy, rustfmt
and documentation links passed on Linux. Evidence:
`target/checked-evidence/g11-page-placeholder-verification.json`.

## 2026-11-12: integrated partial source/project header coverage

Added `parse_structured` and `check_service_calls_with_structured_syntax` as
additive APIs composing entry/declaration, auth, data and render header projections.
Recognized container envelopes must be nonoverlapping and begin/end at supported
original-token declaration boundaries; the next excluded container is recognized
by its compiler-owned range, not by globally weakening older parser categories.
No source rewriting changes Unicode coordinates, and interrupted declarations
still fail before ordinary admission.

Every opaque field/variant/UI body, condition/context field and unknown entry
form stays in aggregate gaps. Hidden declarations are not promoted. Unknown
ordinary DSL bodies outside excluded containers still reject the request.
Shared snapshots and file/source/original-token quotas serve the project report
without suppressing semantic errors or E4096. Empty header-only gaps never assert
type, permission or render validity; earlier APIs and default checking stay strict.
Tests cover composition, exact source coordinates, boundary failures, real
Fielddesk guard/data-body gaps, original opaque-token quota accounting, per-file
failures and unchanged project diagnostics. Typed/context/render/policy designs
and full M12 acceptance remain open. Task Manager/runtime behavior is unchanged.

Integrated-header validation: 716 all-target Rust tests, strict Clippy,
rustfmt and documentation links passed on Linux. Evidence:
`target/checked-evidence/g11-integrated-header-coverage-verification.json`.

## 2026-11-12: concrete typed-model-field proposal (approval pending)

Prepared `docs/design/M12_MODEL_FIELDS.md` with proposed newline/comma grammar,
primitive/file-local alias scope, original source diagnostics, resource bounds,
valid/invalid examples and acceptance matrix. Existing model examples use newlines
while executable records require commas, so selecting the implemented model field
grammar crosses the AGENTS syntax/type decision boundary. No compiler behavior
was changed and the proposal is not counted as implemented or approved. Runtime
layout, defaults, generic/optional/model-valued fields, policy authorization and
Task Manager behavior remain outside this proposal.


## 2026-11-12: approved primitive model-field slice

- User approved option A in the model-field design: newline/comma separators,
  explicit primitive/local primitive-alias annotations and one trailing comma.
- Added source-only `check_model_primitive_fields` with model-owned field nodes,
  original byte/scalar spans and explicit declaration/field indices. Models never
  become executable records or constructors. Core alias resolution/errors are
  reused; duplicate fields and unknown annotations use exact E3008/E3017 spans.
- Unsupported/default/generic/optional/qualified/nonprimitive/import contexts
  refuse the whole optional projection. Diagnostic failures clear primitive facts;
  source/token/depth/header/field/count/message-byte limits prevent truncation.
- Tests cover separators/comments/LF/CRLF, alias parity, duplicate/unknown errors,
  nominal ownership, empty bodies, malformed/interrupted headers and exact/exceeded
  quotas, plus unchanged E4096 and policy name-only behavior. Existing header-only
  gaps, default APIs and Task Manager runtime/features are unchanged.
- Next: deliberate project integration of this bounded source projection. Full
  model/enum semantics, contextual policy/render/application checking, platform
  qualification and G11/M12 completion remain open.

- Linux verification: all 724 all-target Rust tests passed (zero failures/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Local source/log hashes are retained in
  `target/checked-evidence/g11-model-fields-verification.json`; this is local
  evidence, not Windows/macOS/MSRV or release qualification.


## 2026-11-12: optional project primitive model-field checks

- Added `check_service_calls_with_model_fields`, returning the unchanged service
  result alongside file-owned field outcomes from the same loaded source strings.
  Unsupported syntax, source-read failures and semantic field diagnostics remain
  independently inspectable; E4096 and all existing default APIs/CLI are intact.
- Reused optional project file/source/token bounds. Added cumulative admission
  for 8192 fields, 1024 diagnostics and 1 MiB message bytes before retaining each
  file result. Exhaustion returns no partial project projection. This bounds
  optional retention, not the existing checker source-reading pipeline.
- Added original token counts to source results so opaque bodies still count.
  No imports/cross-file field types, model runtime, policy grants or Task Manager
  feature changes are introduced.
- Regression coverage checks source ownership, read/unsupported failures,
  unchanged project diagnostics and exact/exceeded field, diagnostic count/bytes,
  file/source/original-token limits. Older projections use the same admission
  helper with unchanged rules.
- Next: contextual application validation beyond file-local primitive fields;
  model values/enum variants, policy/render semantics and full G11/M12 remain open.

- Linux verification: 728 all-target Rust tests passed, with zero failures/ignored;
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Local source/log hashes are retained in
  `target/checked-evidence/g11-project-model-fields-verification.json`.
  Windows/macOS/MSRV/release qualification remains separate.


## 2026-11-12: ordinary function semantics beside structured headers

- Added `check_structured_local_functions` with structured coverage, submitted
  function counts and core semantic diagnostics. Extracted shared semantic
  submission while keeping the older checker on its original strict parser path.
- Excluded auth/data/render bodies and bindings stay opaque/unvalidated. Imports,
  services/tasks and executable uses of excluded declaration spellings explicitly
  require context; conservative shadowed-name refusal selects no new namespace
  semantics. Model constructors/fields, enum values, rendering and policy grants
  are not introduced. No Task Manager behavior changes.
- Tests compare eleven valid/invalid executable cases with core diagnostics,
  adjusting only original Unicode/CRLF source coordinates. They cover hidden
  declaration exclusion, independent bad model fields, guards/UI/entry gaps,
  unavailable/ambiguous contexts, interrupted headers and original source/token/
  depth limits. Existing local and project checks retain their behavior and E4096.
- Next: contextual application checks beyond this self-contained executable scope;
  full model/enum/policy/render semantics and G11/M12 acceptance remain open.

- Linux verification: all 733 all-target Rust tests passed (zero failed/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Local source/log hashes are retained in
  `target/checked-evidence/g11-structured-local-functions-verification.json`.
  Windows/macOS/MSRV/release qualification remains separate.


## 2026-11-12: optional project ordinary-function checks

- Added `check_service_calls_with_local_functions`, retaining the original service
  result alongside file-owned structured local-function outcomes from the same
  loaded source strings. Core spans/diagnostics stay with their source; read,
  syntax and contextual failures remain explicit. No implicit cross-file linking.
- Reused project file/source/original-token admission and added cumulative bounds
  of 4096 submitted functions, 1024 diagnostics and 1 MiB diagnostic-message bytes
  before retaining each result. Cumulative exhaustion exposes no partial table;
  original checking/E4096 still returns. Core per-source exhaustion stays an error.
- Regression coverage includes independent scopes, unsupported/read failures,
  core source-span parity, unchanged project diagnostics and exact/exceeded file,
  source, token, function, diagnostic count/byte quotas. Diagnostic count fixtures
  exercise cumulative admission below the per-file semantic error cap.
- Next: contextual application validation beyond self-contained function scopes;
  full model/enum/policy/render checking and G11/M12 remain open. Task Manager,
  runtime behavior and default CLI/API contracts are unchanged.

- Linux verification: all 737 all-target Rust tests passed (zero failures/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Local source/log hashes are retained in
  `target/checked-evidence/g11-project-local-functions-verification.json`.
  Windows/macOS/MSRV/release qualification remains separate.


## 2026-11-12: structured-header local route checks

- Added `check_structured_route_placeholders`, composing local ordinary target
  identities, shared method/path/duplicate rules and explicit placeholder-name
  checks beside opaque auth/data/render headers. Factored private helpers while
  preserving both older public parser admission paths and all existing rules.
- Moved combined syntax into the existing route result and retained remaining
  header metadata/gaps separately, avoiding a second combined AST. Diagnostic
  codes/messages/source ranges and target ownership remain original.
- Excluded-header target collisions explicitly need context; no namespace or
  model constructor semantics is selected. Hidden functions never become
  handlers. Field/variant/UI/guard/handler body/type checking, HTTP decoding and
  complete argument binding remain independent. Task Manager is unchanged.
- Tests cover rule/diagnostic parity with Unicode/CRLF offsets, opaque gaps,
  unsupported/ambiguous contexts, interrupted headers, exact/exceeded source/
  token/diagnostic quotas and unchanged default project diagnostics/E4096.
- Next: contextual application binding beyond this same-source ordinary route
  scope. Full model/enum/policy/render semantics and G11/M12 remain open.

- Linux verification: all 742 all-target Rust tests passed (zero failures/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Local source/log hashes are retained in
  `target/checked-evidence/g11-structured-routes-verification.json`.
  Windows/macOS/MSRV/release qualification remains separate.


## 2026-11-12: optional project route checks

- Added `check_service_calls_with_routes` and file-owned route outcomes using
  existing service-inspection source snapshots. Original checker diagnostics and
  E4096 remain unchanged; unsupported/read contexts stay explicit. No extra source
  reads, implicit cross-file target fallback or new global path analysis.
- Reused shared project file/source/token admission. Added cumulative bounds for
  4096 submitted routes, 8192 checked placeholders, 1024 retained diagnostics and
  1 MiB message bytes before retaining each result. Combined and nested target
  diagnostic copies both count. Excess exposes no partial optional report.
- Tests cover independent local scopes, file ownership, core source-span parity,
  unavailable/read failures, unchanged E4096 and exact/exceeded route, placeholder,
  diagnostic count/byte and shared file/token limits. Duplicate retained target
  diagnostic records and messages have explicit quota regressions.
- Next: contextual application validation beyond local bindings. Full model/enum/
  policy/render semantics, HTTP argument typing and G11/M12 remain open. No Task
  Manager, runtime or default CLI/API behavior changes.

- Linux verification: all 747 all-target Rust tests passed (zero failures/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Local source/log hashes are retained in
  `target/checked-evidence/g11-project-routes-verification.json`.
  Windows/macOS/MSRV/release qualification remains separate.


## 2026-11-12: G12 started alongside partial G11

- User agreed to start G12 rather than require every remaining G11 application
  semantic feature first. G11 remains explicitly partial; Task Manager is on hold.
- Reviewed G12 implementation contract, package requirements, current canonical local graph,
  executable entry loader, checked budgets, overlays/navigation and CLI modes.
  Current packages compile one entry per canonical root; general module files
  and Sovra source locks are absent.
- Added a concrete proposed G12 contract: explicit manifest mappings to existing
  inline module syntax, source-owned checking, per-file dependency imports,
  deterministic graph-local lock IDs and raw-input SHA-256, explicit lock/locked
  CLI workflow, verified snapshot use and bounded conflict-safe publication.
- Included resource limits, compatibility alternatives, tooling refusal/integration
  requirements and independent consumer/relocation/privacy/integrity/containment
  acceptance cases. Proposed module/lock/CLI behavior is not implemented.
- Next: obtain the required decision approval under AGENTS.md, then implement
  bounded manifest/source inventory first. Docs-only work does not requalify Rust
  or any host; the previous 747-test checkpoint remains historical evidence for
  unchanged compiler code.

- Validation: documentation target check passed (158 Markdown files, 371 local
  links; external URLs/fragments not checked), and whitespace checks passed.
  No Rust tests were rerun for this documentation-only decision proposal.


## 2026-11-12: approved G12 registered source inventory

- User approved recommended G12 A/C/D and limits. Added additive
  `packages::inspect_source_inventory` with optional manifest `[modules]` parsing,
  preserving existing LocalPackage/LocalGraph shapes and default API admission.
- Reused canonical graph traversal/manifests rather than rereading them for the
  inventory. Selected paths retain their package, kind, decoded manifest spelling,
  canonical location, original assignment span and observed size in alias-DFS/
  entry/module-name order. Canonical package aliases contribute sources once.
- Enforced portable registration paths, case collisions, canonical containment,
  regular-file selection, Unix device/inode alias rejection, 1024 mappings per
  package, 4096 total selected files and 16/64 MiB observed-size bounds. Other
  hosts explicitly report unavailable identity checks. Metadata is mutable and
  provides no verified byte-snapshot or race-proof compilation authority.
- Tests cover deterministic ownership/order and graph parity/cycles, manifest
  failures, invalid UTF-8/header metadata-only admission, unregistered-file
  exclusion, symlink escapes, hard links, FIFO/directory refusal and exact/exceeded
  mapping/source-count/observed-size limits. The FIFO fixture avoids socket
  creation, which this execution environment blocks. No tests skip the refusal.
- Existing resolve/compile/classifier/tooling still reject module manifests,
  preventing entry-only fallback. This is not external module compilation, header
  matching, source/body validation, locks or locked CLI support. G11/Task Manager
  behavior is unchanged. Next: implement source-owned multi-file compilation and
  verified byte capture under the approved plan, then locks/tooling integration.

- Linux verification: all 756 all-target Rust tests passed (zero failures/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Local source/log hashes are retained in
  `target/checked-evidence/g12-source-inventory-verification.json`.
  Unix metadata support is implemented; Windows identity support is unavailable.
  Actual macOS/Windows/MSRV and release qualification remain separate.


## 2026-11-12: G12 source-owned registered source units

- Reviewed the existing package semantic/linker path: each package currently owns
  one Program and entry-attributed diagnostics. Added source-owned parsed units
  before semantic migration rather than concatenating files or mislabeling spans.
- Added `load_package_sources` with read-only inventory/unit/source/AST/import
  accessors. Original buffers and AST spans remain together; imports stay local.
  Registered files require their single matching inline module and no unrelated
  root declarations. Package-local duplicate module names use E3008; shape errors
  use E4162 and capture/UTF-8/unavailable errors E4161.
- Guarded Linux capture validates opened regular-file identity/change metadata
  and procfs exact-path/containment before and after bounded reads. No-follow and
  nonblocking opens reject tested link/FIFO/regular/parent-link substitutions;
  repeated opened identities fail. Other reader hosts fail explicitly.
- Actual source bytes, original tokens and parsed AST nodes have cumulative
  admission alongside existing inventory/per-source limits. Tests cover exact/
  exceeded two-file budgets, source mutation, UTF-8/parse ownership and independent
  imports, headers and scope. Parsed bad types/undeclared imports remain visibly
  outside this semantic scope. No partial successful unit collection is returned.
- Next: checked source-aware semantic interfaces and linking using these units,
  then retained manifest snapshots, locks and tooling. Existing APIs/CLI still
  refuse module manifests. This is not module execution, locked verification or
  atomic filesystem snapshotting. Task Manager and G11 behavior are unchanged.

- Linux verification: all 763 all-target Rust tests passed (zero failures/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Local source/log hashes are retained in
  `target/checked-evidence/g12-source-units-verification.json`.
  Guarded capture is implemented for Linux x86/x86_64/aarch64 with procfs; actual
  other-host/MSRV/release qualification remains separate.


## 2026-11-12: G12 source-aware primitive callable compilation

- Added an opt-in compiler/result retaining captured source units, per-file checked
  units, linked IR and remaining evidence. Reused source type qualification,
  canonical alias/interface normalization and checked lowering rather than merging
  source programs or applying entry-file locations to foreign spans.
- Registered primitive function interfaces before body checking, preserving
  same-package recursion, package-root helpers and private module rules. Explicit
  imports remain file-local/direct; package/module targets use canonical owning
  identities and deterministic symbols. Every private/unused loaded body is checked.
- Reused cumulative interface node/string, checked evidence and linked emission
  budgets. Repeated imports count again; exhaustion returns no partial IR and no
  legacy fallback. User record declarations are explicitly unavailable (E4163)
  until source-aware type/record interfaces are integrated, without changing the
  older executable record language.
- Added an independent registered app/utilities fixture using a local alias and
  private helper; interpreter/Node JS print 49. Regressions cover original provider/
  caller diagnostics, wrong arguments, imported Float coercions, private access,
  same-named roots/modules, alias identity, relocation, mutual recursion, direct
  imports, record refusal and interface/evidence/emission exhaustion.
- Next: source-owned nominal record/type interfaces and CLI integration, then
  manifest snapshots, locks and complete tooling. Default APIs/CLI still refuse
  module maps. G12/G11 remain partial and Task Manager is unchanged.

- Linux verification: all 773 all-target Rust tests passed (zero failures/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Interpreter/Node JS fixtures verify 49 and Float coercion outputs;
  dependency entry points are checked without automatic execution. Final focused
  quota tests also passed after making temporary-directory cleanup ownership safe.
  Local hashes are retained in
  `target/checked-evidence/g12-registered-functions-verification.json`.
  Other-host/MSRV/native/release qualification remains separate.


## 2026-11-12: G12 source-aware nominal primitive-field records

- Added a separate record-capable Rust entry point while preserving primitive-only
  refusal/default CLI behavior. Shared canonical identities and core alias/field/
  signature rules now support construction, returns, arguments and coercions.
- Original ASTs remain source-owned; normalized checking shapes/aliases are
  metadata with consumer contexts, never foreign spans attributed to a caller.
  Direct file-local exports govern type spellings; private constructor names and
  public private-type leaks fail. Every loaded body still uses checked lowering.
- Charged registry/field/alias/attached-shape/string/runtime mapping copies against
  existing cumulative budgets. Exact/exceeded interface nodes and zero metadata/
  string/emission allowances reject without partial IR or legacy fallback.
- Reproduced a canonical label collision between a root record and a record in a
  module named root. Shared identity generation now escapes that module category;
  entry-only and registered regressions verify distinct tags without reserving a
  source name or changing ordinary module identities.
- Independent shapes consumer prints 25 and 1.5 in interpreter/Node JS. Tests cover
  alias identity, distinct equal-shaped packages, wrong fields/calls, provider/
  caller coordinates, private leaks, duplicate/unknown fields and old API scope.
- Record-valued/nonprimitive fields explicitly require later integration (E4164).
  Next: remaining type contexts and CLI integration, then locks/tooling. G12/G11
  remain partial, and Task Manager behavior is unchanged.

- Linux verification: all 781 all-target Rust tests passed (zero failures/ignored),
  strict all-target/all-feature Clippy, rustfmt, documentation links and whitespace
  checks passed. Full logs reach the final native-builder example suite; local
  hashes are retained in `target/checked-evidence/g12-record-interfaces-verification.json`.
  Interpreter/Node examples verify 25 and 1.5; other-host/MSRV/native/release
  qualification remains separate.


## 2026-11-12: G12 visible record-valued fields

- Extended registered record field normalization from primitives to visible
  declared record identities through core alias resolution. Field edges reference
  canonical IDs without recursively copying layouts or traversing type graphs.
- Added exact provider-span E4116 checks when public fields expose private record
  types. Unknown fields retain core diagnostics; unsupported nonregistered
  contexts still return E4164. Primitive-only API/default CLI behavior is unchanged.
- Reused checked semantic/lowering/type metadata for nested constructors, returns,
  field access and coercions. Source/interface/evidence/emission budgets remain
  active, including the newly materialized field-target lookup strings.
- Tests exercise imported aliases and nested values in interpreter/Node JS,
  nominal substitute rejection, public/private field boundaries and source
  ownership. Inferred access to a returned public nested type does not grant a
  transitive source import. Recursive record declarations match existing core
  acceptance without new default/allocation/ownership semantics or layout expansion.
- Next: executable CLI integration, remaining type contexts, manifest snapshots,
  locks and complete tooling. G12/G11 remain partial; Task Manager is unchanged.

- Added an early lower-bound admission check for unavoidable graph-wide canonical
  shape copies, preventing impossible budgets from reaching repeated source/record
  scans. Focused resource tests cover this early E3023 path and preserve the exact
  25-node success/24-node failure behavior of the existing record fixture.

- Final Linux verification after early graph admission: all 784 all-target Rust
  tests passed (zero failures/ignored), strict Clippy, rustfmt, documentation links
  and whitespace checks passed. Interpreter/Node nested-field fixtures verify 1.5
  outputs, nominal mismatch refusal and no transitive import grant. Local hashes
  are retained in `target/checked-evidence/g12-record-valued-fields-verification.json`.
  Actual other-host/MSRV/native/release qualification remains separate.


## 2026-11-12: G12 executable CLI routing

- Added bounded CLI graph classification recognizing module sections in roots or
  any declared dependency. Existing public resolver/compiler and context/overlay/
  formatter APIs remain strict; CLI-only dispatch chooses the source-owned record
  compiler. Application and entry-only paths retain previous behavior.
- Wired check (automatic/explicit executable and JSON), run, IR/JS builds and
  package tests. Root test discovery consumes the checked root program, without
  running main, dependency tests or module-local tests. Native building consumes
  the same fully checked linked IR; no new host qualification is inferred.
- Canonical root-manifest containment is checked before classification reads.
  Classification may perform additional bounded manifest reads; there is no
  atomic/locked snapshot claim or compiler fallback on unsupported module inputs.
- Focused CLI tests cover both examples and Node execution, module-only packages,
  empty module sections, unused registered dependencies, actual module error
  coordinates and no partial stdout/artifacts. Valid framed overlays, package
  context and formatter explicitly refuse registered graphs. Existing 77 CLI
  regressions pass. JSON remains version one with zero-based source positions.
- Next: retained manifest snapshots and lock workflows, remaining type contexts,
  then complete formatter/context/editor graph integration and host qualification.
  G12/G11 remain partial and Task Manager behavior is unchanged.

## 2026-11-13: G12 retained manifests, source locks and registered formatting

- Retained exact guarded manifest snapshots alongside parsed sources, including
  declared dependency locators and raw-byte SHA-256. Graph parsing and lock hashing
  share those bytes; ordinary inventory metadata remains a separate API.
- Added deterministic version-one local source locks and strict bounded JSON
  generation/verification. Relative relocation, alias diamonds, shared canonical
  identities, raw comment/line-ending mutations, forged/duplicate/unknown fields
  and exact/exceeded JSON admission have regressions. No registry/network code.
- Added `svr lock [--check] DIR` and explicit locked check/run/build/test. Executable
  checks require `--executable-package`; incompatible modes and standalone inputs
  are refused. Locked compilation verifies and consumes the same captured inputs,
  with no manifest/source rereads, partial IR, unchecked fallback or lock rewrite.
  A regression removes the entire graph after capture/verification and still
  compiles the owned buffers. Lock generation does not bypass semantic checking.
- Added guarded Linux root-directory-anchored staging/publication: no-clobber
  creation, atomic replacement, preserved ownership/mode requirements and staging/
  target/parent conflict checks. Tests preserve intervening bytes and reject
  tampering, parent moves, links/hard links and read-only targets. This does not
  exclude a writer racing final rename or guarantee directory crash durability.
- Extended registered record interfaces to existing public standard result types
  without new layouts, syntax or value semantics. Interpreter/JS tests cover
  std::ParsedInt through aliases, calls, returns and nested record fields. Registry
  identities consume interface budgets; exact node admission now includes them.
- Package formatter now selects entries and registered sources through the compiler
  inventory, preserving the 128-source/byte profiles and existing conflict checks.
  A dependency-module conflict prevents all initial publication. Formatting leaves
  lock bytes intact, so changed source correctly requires explicit regeneration.
- A temporary relocated registered-record consumer built with `--locked --emit exe`
  and executed on Linux, printing 25 then 1.5. This is exact-host smoke evidence,
  not Windows/macOS, MSRV, all native APIs or release qualification.
- Updated specification/reference/example/status/handoff contracts. G12 remains
  partial: registered context/overlay/navigation/editor integration, remaining type
  contexts and exact-host qualification remain. G11 remains partial; Task Manager
  feature work stays on hold.
- Began G13 design in `docs/design/G13_COLLECTIONS_AND_DATA.md`: proposed structural
  array annotations and array length while preserving G08 implementation contract value semantics.
  Its new type/syntax contract awaits the requested decision under AGENTS.md;
  general collections/errors/binary/JSON implementation is not claimed.
- Final validation: **805 all-target Rust tests passed**, zero failures/ignored;
  strict all-target/all-feature Clippy, rustfmt, documentation targets and diff
  whitespace checks passed. Retained checkpoint/log hashes:
  `target/checked-evidence/g12-source-locks-verification.json`. Linux locked native
  smoke output was 25 then 1.5; new registered record interpreter/Node and formatter
  conflict regressions passed. No other-host/release qualification is inferred.

## 2026-11-13: G13 approved structural array interfaces

- The user approved `[T]` annotations and `std::array_len` in
  `docs/design/G13_COLLECTIONS_AND_DATA.md`; implemented that first contract without
  introducing general generics, shared references or a new ownership model.
- Parser retains bounded nested type spellings and complete annotation spans while
  preserving AST/stage APIs. Alias resolution iteratively handles array edges,
  cycles and expanded depth; 127 wrappers plus a leaf fit the 128-level bound.
- Arrays now cross aliases, locals, parameters, returns and record fields, including
  executable package interfaces. Public arrays preserve nominal record identity
  and reject private element leaks. Empty literals use explicit expected types.
- Checked and legacy lowering preserve recursive numeric array conversion at
  parameter, initialization, return and record-field boundaries. Mutating returned/
  copied arrays does not change the caller's logical value. The standard registry,
  interpreter and JS implement array length with semantic/runtime array guards;
  String length stays unchanged.
- Written type wrappers consume AST admission; normalized interface wrappers count
  per copied signature/record shape under existing quotas. An exact 10/9-node
  registered primitive-array fixture verifies admission/exhaustion without fallback.
- Added independent `examples/typed-array-packages`: consumer/library output is
  9, 1.5, 0, 1, 4.5 in interpreter, Node and tested Linux native output. A relocated
  copy also passes formatting, explicit lock generation and locked check/test/run/
  JS/native builds. Native compiler/artifact hashes are retained with the smoke log.
- Compiler-owned local IDE projection now understands explicit nested annotations;
  strict decoder regressions pass. Existing inferred `Array<Int>` JSON labels stay
  compatible and do not introduce source generic syntax. Formatter token/AST gates
  accept the new annotations. Partial application alias/record inspection explicitly
  refuses array declarations until its own privacy/identity contract is integrated.
- Updated specification, course, references, audit and durable handoff. G13 remains
  partial: general collections/resizing, generic/sum-type errors, binary/JSON APIs,
  dynamic runtime value/allocation hardening and exact-platform qualification remain.
  G11/G12 remain partial; Task Manager feature work remains on hold.
- Final validation: **816 all-target Rust tests passed**, zero failures/ignored;
  strict all-target/all-feature Clippy, rustfmt, documentation targets, diff checks,
  compiler IDE symbols/strict decoder and real LSP regressions passed. Node child
  spawning returned EPERM inside the sandbox even for /bin/true; symbol/LSP tests
  passed through approved execution outside that restriction. Retained evidence:
  `target/checked-evidence/g13-typed-arrays-verification.json`. Other-host/MSRV,
  installed editor/desktop and full runtime resource qualification remain separate.

## 2026-11-13: G13 deep runtime value traversal and cleanup

- Reproduced a 16,000-level array clone stack overflow in an isolated test child;
  the previous runtime aborted. Added isolated regressions so failures cannot abort
  the entire Rust harness. Tests cover arrays and alternating arrays/records.
- Replaced recursive Rust Value cloning and Rust/JavaScript compound display with
  iterative work lists, preserving scalar text, ordering, separators, nominal
  metadata and snapshot copies. Scalar clones keep a direct allocation-free path.
- Added private runtime ownership guards and iterative frame/value/argument cleanup
  for ordinary returns, discarded results, replaced names/array elements and tested
  early-error paths (binary/field/widening/builtin/duplicate-field/host failures).
  Existing iterative language equality and JavaScript copying remain in use.
- Preserved public enum field moves: no Drop implementation was added to Value.
  Added explicit Value::drop_iterative for caller-owned deep values. Ordinary
  caller-owned Rust Drop/Debug/PartialEq retain their earlier contracts; arbitrary
  Rust host code, allocator failures/panics and resource isolation are not covered.
- Regression coverage includes 26 isolated deep cases, 16,000-level values,
  reduced-stack Node helper display/copy, public enum destructuring/cleanup and a
  source-level recursive record/array fixture with exact equality/display parity.
  A 1,600-step source fixture produced true and 33621 in interpreter, Node with a
  256 KiB stack setting and an actual Linux native executable. Compiler/native
  hashes are retained with its smoke log; other hosts remain separate gates.
- Final validation: **820 all-target Rust tests passed**, zero failures/ignored;
  strict all-target/all-feature Clippy, rustfmt, documentation targets and diff
  whitespace checks passed. Evidence:
  `target/checked-evidence/g13-runtime-values-verification.json`.
- Updated security/spec/course/reference/design/audit/handoff scope. Runtime total
  allocation, output, execution-work/interruption policy and exact-host release
  qualification remain open. G13 collections/errors/binary/JSON and remaining G12
  editor integration stay partial/planned. Task Manager feature work is unchanged.

## 2026-11-13: G13 optional instruction and printed-output allowances

- Added additive `compiler::execution::ExecutionLimits` with independently optional
  u64 instruction/output dimensions. Zero is an actual zero allowance; explicit
  UNLIMITED preserves existing APIs/CLI/native policy and result shapes. This is
  an opt-in component API, not a new default, source rule or ownership model.
- Added `run_with_limits`, host/status and selected-function variants, and
  `render_javascript_with_limits`. Counters are fresh per invocation/script and
  shared by callees. JS BigInt preserves exact u64 values without Number rounding.
- Charge executed IR instructions before dispatch, including calls/jumps/Return/Pop
  and typed parameter-conversion instructions. Unreachable code/fallthrough are
  not charged. A bounded loop stops without unchecked fallback or counter resets.
- Printed-output accounting reserves LF and bounds iterative formatting before
  host output. UTF-8, empty lines, nested records and earlier callee lines count
  cumulatively. Refused lines publish no prefix; earlier host effects remain and
  normal host failures are preserved. Heap/helper/file/blocked-I/O work is outside
  these exact counters, and allocation/time/process isolation is not claimed.
- Added 11 Rust/Node parity cases for zero/exact/exceeded/unlimited dimensions,
  Unicode/LF, cross-frame counters, prior effects, large u64 values, typed conversion
  prologues, declaration admission, host failures and an independent registered
  package. Loop test harnesses have deadlines; those are not runtime preemption.
- Expanded isolated deep-value regressions from 26 to 30 cases to cover 16,000-level
  array/record cleanup after instruction/output exhaustion. Existing snapshot and
  public value API contracts remain intact.
- Default relocated registered formatting/locked check/test/run/JS/native smoke
  still produces 9, 1.5, 0, 1, 4.5 on Linux. This verifies default compatibility,
  not bounded native CLI artifacts or Windows/macOS/MSRV/release qualification.
- Final validation: **831 all-target Rust tests passed**, zero failures/ignored;
  strict all-target/all-feature Clippy, rustfmt, documentation targets and diff
  whitespace checks passed. Evidence:
  `target/checked-evidence/g13-execution-limits-verification.json`.
- Documented the exact API/reference and next allocation-accounting alternatives
  in `docs/design/G13_RUNTIME_BUDGETS.md`. Heap/materialization, total-work and
  interruption contracts, CLI/native/default policy, broader G13 libraries and
  remaining G12 editor integration stay open. Task Manager features are unchanged.

## 2026-11-13: G13 logical footprints and concrete allocation-policy review

- Added read-only Value::logical_footprint and checked ValueFootprint aggregation.
  Independent u64 totals count value nodes, owned UTF-8 String/record-label bytes
  and existing display bytes excluding printed LF. Overflow exposes no partial
  result. This is not allocator capacity, peak live heap, RSS or enforced fuel.
- Borrowed iterator frames use scratch proportional to depth, without copying
  retained payloads or constructing full compound display text. Scalar numeric
  formatting may allocate small temporaries. Existing execution paths do not call
  this observer automatically; instruction/output/CLI/native policies stay intact.
- Six regression tests cover checked aggregate boundaries, primitive/empty values,
  Unicode payloads and raw Rust/IR labels, exact actual Rust/Node display agreement,
  50,000-element width and isolated 16,000-level arrays/records. Packet data measures
  five nodes, 19 owned-text bytes and 38 display bytes; Unicode metadata measures
  two nodes, eight owned-text bytes and 15 display bytes in both engines.
- Inspected actual checked IR for the proposed copy/print accounting example:
  two String literals, MakeArray, two LoadName snapshots, stores, print and Pop.
  Existing execution prints [λ, 😀]. The proposed 11-node/28-text-unit charge
  includes the implicit root Unit and is explicitly a policy forecast, not an
  implemented allocation limit or measured resident memory.
- Prepared docs/design/G13_MATERIALIZATION_FUEL.md with recommended cumulative
  logical accounting, complete operation costs, no release credits, exact UTF-8/
  label/display treatment, conversion representation exclusions, host-I/O minimum
  admission and effects, atomic counter order and compatible API/versioning gates.
  Requested the required accounting choice; enforcement remains pending approval
  under the durable AGENTS review boundary. Existing G13 array and instruction/
  output contracts do not imply this separate allocation-model decision.
- Final validation: **837 all-target Rust tests passed**, zero failures/ignored;
  strict all-target/all-feature Clippy, rustfmt, documentation targets and diff
  whitespace checks passed. Evidence:
  `target/checked-evidence/g13-value-footprint-verification.json`.
- G11/G12/G13 remain partial. Allocation enforcement, live/RSS/full-work/interruption
  and default/native policy remain open; no new platform/native/release
  qualification or Task Manager feature change is claimed.

## 2026-11-13 — Approved G13 cumulative logical materialization fuel

- Implemented user-approved option A and the complete model-v1 cost/effect table.
  Additive MaterializationLimits/RuntimePolicy APIs compose node/text fuel with
  existing instruction/output limits; earlier APIs and CLI/native defaults stay
  compatible. Generated JavaScript uses exact BigInt counters and version 1.
- Charge literals, full snapshots, parameters, containers/labels, binary results,
  implicit Units and every supported standard producer. Numeric widening and
  transfers cost zero; overwrites/drops never refund fuel. Premeasure concat,
  escaping and display payloads before construction. Atomic node/text admission
  preserves both counters on refusal; operation validation retains priority.
- Host I/O preflights minimum result shape before calling the host, then admits
  complete returned payload before VM publication. Tests retain prior effects
  when unknown payload admission fails. Print composes output/text admission
  before formatting/publication. There is no unlimited fallback or rollback.
- Rust/Node exact-cost regressions verify the approved 11-node/28-text example,
  table rows, Unicode/labels, snapshots, callee sharing, overwrite, malformed IR,
  checked arithmetic, effects and independent registered-package consumption.
  Expanded isolated deep cleanup to 38 cases, including 16,000-level failed
  snapshot copies and partially initialized parameter frames.
- Strict all-target/all-feature Clippy, formatting and documentation targets pass.
  Locked package formatter/check/test/run/Node/native Linux compatibility smoke
  passes with identical output. Logical fuel is not heap/RSS, scratch, host memory,
  full work, cancellation or process isolation. Task Manager features unchanged.
- Next: full-work/interruption and physical-memory/host policy need their own
  contracts; bounded native serialization/default profiles, broader collections,
  binary/JSON/error APIs and other platform qualification remain open. G13 and
  G11/G12 are still partial.
- Final regression result: **851 all-target Rust tests passed**, zero failures/ignored.
  Evidence: `target/checked-evidence/g13-materialization-verification.json`.

## 2026-11-13 — G13 deep admission and host-input qualification

- Added generated-JavaScript 16,000-level array/alternating-record snapshot
  admission under Node's 256 KiB stack. Exact node/text limits permit a distinct
  complete copy; one-under limits publish no copy and leave both counters intact.
- Added Rust/Node EOF, empty-line and host-error admission tests. Minimum node or
  text refusal prevents the host call; valid minimum admits EOF/empty records,
  while host errors preserve their own failure.
- All **15 materialization integration tests passed**, zero failures/ignored;
  strict all-target/all-feature Clippy, formatting, documentation targets and
  diff whitespace checks passed. The preceding 851-test full-suite and Linux
  native evidence remains a prior checkpoint; this test/documentation slice
  does not claim a new full-suite/native run. Evidence:
  `target/checked-evidence/g13-admission-followup-verification.json`.
- Prepared docs/design/G13_COOPERATIVE_INTERRUPTION.md for the next review:
  additive Rust cancellation tokens and elapsed control, explicit checkpoints,
  no default/native changes, no blocked-I/O or hard-deadline claim. JavaScript
  needs a separate synchronous control transport. No interruption code was added.
  Paused implementation at AGENTS' explicit broader interruption-policy review
  boundary. Existing fuel/array approvals remain in force.

## 2026-11-13 — Approved Rust cooperative execution control

- Implemented the explicitly approved G13 cooperative interruption contract.
  Added shared permanent CancellationToken and separate ExecutionControl with
  optional elapsed Duration. New policy-and-control run/host/named-function APIs
  preserve earlier signatures, RuntimePolicy fields, defaults and JS generation.
- Start monotonic elapsed accounting before declaration validation; retain initial
  declaration/entry/arity error priority. Compare elapsed Duration directly,
  including zero and Duration::MAX, without overflowing deadline construction.
  Cancellation wins over elapsed, and checkpoints precede dispatch/fuel, parameter
  snapshots, implicit returns, host entry and successful host-result publication.
  Final success is checked after iterative result cleanup.
- Preserve host Err failures even if the callback cancels. Text result records
  remain ordinary values subject to post-host admission. Completed effects and
  committed fuel remain after interruption; no fallback, refunds or rollback.
- Deterministic private clocks verify exact deadline boundaries, dispatch/return
  admission priority, unspent refused fuel, post-input ordering and committed
  print charges. Supervisor/elapsed callee-loop child tests have a separate
  20-second test-harness kill deadline. Expanded runtime child coverage from
  38 to 40 cases; two additional isolated 16,000-level partial-frame cases verify
  elapsed failure cleanup after the first parameter copy.
- Validation: **866 all-target tests passed**, zero failed/ignored. After adding
  the final dispatch-priority regression and elapsed-loop child scenario, all
  **8 private control tests** and **6 control integration tests** passed again.
  The 866-test full run precedes that test-only addition; no later production
  behavior changed. Strict all-target/all-feature Clippy, rustfmt, documentation
  targets and diff checks passed. Locked formatter/check/test/run/Node/native
  Linux smoke produced identical output, preserving default compatibility.
  Evidence: `target/checked-evidence/g13-cooperative-control-verification.json`.
- Cooperative checks cannot preempt validation, helper work, cleanup or blocked
  host I/O and supply no fixed stop latency/heap/RSS/process isolation guarantee.
  JavaScript control transport, full-work metering, hard process interruption,
  physical memory policy, bounded native serialization/default profiles and
  other platform/MSRV/release qualification remain separate work. G13 remains
  partial; Task Manager feature behavior remains unchanged.

## 2026-11-13 — Node Worker interruption transport review

- Reviewed current generated function dispatch/copy/return and host I/O paths.
  Prepared docs/design/G13_JAVASCRIPT_WORKER_CONTROL.md: proposed additive
  worker-only generator, explicit version-1 shared atomic cancellation flag,
  monotonic exact BigInt elapsed accounting, checkpoint/error/effect ordering,
  disabled/invalid transport behavior and concrete qualification gates.
- Ran a standalone Linux/Node v24.22.1 transport experiment. Six categories
  passed: atomic cancellation of a busy worker, permanent flag/cancellation
  priority, elapsed busy-loop exhaustion, huge exact BigInt allowance, invalid
  transport refusal, and inherited fd-1/worker-local exit behavior. This probe
  executes no generated Sovra code and is not a runtime API implementation.
- Confirmed existing backend direct readSync(0)/writeSync(1) operations inherit
  process descriptors; Worker stream options do not isolate them. The design
  explicitly retains this host boundary and does not imply per-worker capture,
  filesystem isolation, browser/mobile support or a process sandbox.
- Documentation targets passed (177 Markdown files, 476 local links); diff
  whitespace checks passed. No production Rust/backend source changed, so the
  prior full Rust/native qualification was not rerun for this design slice.
  Evidence and retained probe source:
  `target/checked-evidence/g13-worker-transport-review.json`.
- Paused before implementation at the explicit AGENTS/approved Rust-contract
  review boundary for separate JavaScript transport. Rust cancellation/fuel
  approvals remain valid. No default/CLI/native or Task Manager change.

## 2026-11-13 — Approved generated Node Worker control

- Implemented the explicitly approved worker-only backend API and
  JavaScriptWorkerControl. An internal generator mode emits lexical checkpoints;
  ordinary generators retain their APIs and do not depend on worker globals.
  Existing CLI/native/default policies and Task Manager features remain unchanged.
- Validate worker mode and the exact version-1 cancellation envelope; reject
  ordinary/view/larger/growable buffers, extra/wrong fields and disabled-mode
  supplied envelopes without fallback. Read a host-owned shared atomic flag;
  embed exact BigInt Duration nanoseconds and monotonic elapsed checks.
- Preserve declaration/entry/arity and cancellation/elapsed/fuel priority. Poll
  before frames/parameter copies, dispatch, implicit returns, host entry, successful
  result ingress and final status. Host throws retain their errors. Print checks
  before the first write and after the completed line, never between partial writes.
- Eight real-worker integration tests cover malformed/pre-cancelled/disabled/zero
  controls, actual busy-callee cancellation and elapsed exhaustion, private exact
  clocks/Duration::MAX, host effects/throws/minimum-shape preflight, partial writes,
  model-v1 exact costs and an independent registered-package consumer. Deep tests
  use 16,000-level arrays/alternating records with a 0.5 MiB worker stack, including
  control failure after the first copied parameter and successful exact admission.
  Supervisor test deadlines are harness controls, not runtime hard deadlines.
- Strict all-target/all-feature Clippy, rustfmt and documentation target/diff
  checks passed. Locked formatter/check/test/run/Node/native Linux compatibility
  smoke passed with identical output. Evidence is recorded in
  `target/checked-evidence/g13-worker-control-verification.json`.
- Worker direct fd-0/fd-1 operations and filesystem authority remain shared with
  the process; worker stream proxies do not redirect them. No preemption of host
  I/O/helper work/GC, fixed latency, physical-memory cap, process isolation,
  browser/mobile runtime, Node 22 CI, other-platform/MSRV/release or bounded-native
  qualification is claimed. G13 remains partial. Next work includes explicit
  host adapters/capabilities, full-work/physical-memory policy and the remaining
  collection/error/binary/JSON decisions, each under its own review boundary.
- Final validation: **875 all-target Rust tests passed**, zero failures/ignored;
  eight worker tests are included in that total. Local worker execution used
  Node v24.22.1. The retained report records source/log hashes and scope limits.

## 2026-11-13 — Expanded 18-task product checklist and next collection review

- Added docs/18_TASK_COMPLETION_CHECKLIST.md at the user's request, preserving
  G01–G18 IDs and completed foundation scopes. Mapped the six product goals to
  explicit remaining implementation/acceptance steps: independent installed
  toolchain, Node-free native artifacts, general stdlib, Sovra-owned HTTP,
  unified desktop/web/mobile UI and distributed packages.
- Made G12 registry/version/cache/offline/publish work, G13 filesystem/date/process
  APIs, G14 real server/resource lifecycle, G04/G15/G16 target UI work and G18 native
  artifact qualification explicit. Preserved Windows deferral, exact-host release
  gates, builder prerequisites and the Task Manager feature hold.
- Updated current audit/roadmap/AGENTS links and stale summary descriptions for
  local locks and implemented cooperative controls. Remaining features are not
  marked implemented merely because the checklist now names them.
- Continued G13 by inspecting canonical stdlib signatures and semantic array
  argument checking, then prepared docs/design/G13_ARRAY_SLICE.md: typed snapshot
  slicing, half-open checked bounds, runtime/type/fuel order, exact proposed cost
  and an independent registered-library consumer gate. No builtin was added yet.
- Paused new collection implementation at the explicit AGENTS and approved G13
  next-collection review boundary. Prior typed-array/fuel/control contracts remain
  approved. Checklist expansion does not determine new operation semantics.
- Documentation targets and diff whitespace checks pass. This documentation/design
  slice changes no production compiler code, so the prior 875-test/full native
  checkpoint was not rerun or presented as new execution evidence.

## 2026-11-13 — Snapshot array slicing and independent library consumption

- Continued the reviewed G13 slice contract as directed by the user. Added the
  canonical std::array_slice registry entry, dependent checked result typing and
  legacy lowering facts. Preserve aliases, nested arrays, nominal package records,
  inferred IDE types and existing recursive numeric widening without new syntax.
- Rust and ordinary/worker Node runtimes validate Array/Int/Int and strict half-open
  bounds before charging result fuel. Checked host-size/BigInt bounds prevent
  truncation/clamping. Admit one container plus selected descendants atomically,
  then clone iteratively without double charging. Rust partial output uses the
  existing iterative ownership guard. Defaults and Task Manager features remain.
- Six new integration tests cover legacy/checked parity, rejected source/type/
  nominal mismatches, full/empty/invalid/i64-extreme bounds, Unicode/exact fuel,
  malformed-IR validation priority, deep copies/refusal and independent package
  consumption across Rust, ordinary Node and Node workers. IDE regression retains
  Array<Float>/Array<Point> inferred facts. Expanded isolated Rust deep cases
  from 40 to 44; worker selected copies use 16,000-level values and a 0.5 MiB stack.
- Added examples/array-slice-packages: independent registered library exports tail
  and nominal Sample arrays; consumer verifies snapshots, Float widening and empty
  input behavior. Locked formatter/check/test/run/Node/native Linux smoke passed
  with identical output. Node-free native execution now exercises the actual new
  collection capability, not only default compatibility.
- Updated spec, course, stdlib metadata documentation, reference, complete fuel
  table, example catalog and expanded 18-task checklist. Verified the reviewed
  source example's 18-node/6-text/7-output cost and one-under behavior.
- Strict all-target/all-feature Clippy, rustfmt and documentation target/diff checks
  passed. Evidence: `target/checked-evidence/g13-array-slice-verification.json`.
  No other-platform/MSRV/release, browser/mobile runtime, physical-memory or
  helper-preemption qualification is inferred. G13 remains partial; Map/Set,
  general generics, errors/sum types, binary/JSON and filesystem/time/process APIs
  remain separate work under the existing review boundaries.
- Final validation: **882 all-target tests passed**, zero failures/ignored.
  Guarded example package formatting/check and its consumer regression also passed
  after formatting the library source. Retained evidence records hashes and limits.

## 2026-11-13 — Next G13 snapshot growth contract

- Inspected implemented slicing, dependent stdlib typing/coercion paths and the
  expanded G13 checklist. Prepared docs/design/G13_ARRAY_GROWTH.md, reviewing
  returned-snapshot append and concatenation together as useful array-growth APIs.
- Made first-argument-directed element typing explicit, including permitted
  second-argument numeric widening, typed-empty first inputs, preserved nominal
  identity, no new backward generic inference and no heterogeneous Any result.
- Specified the shared new-operation result-length ceiling, stable validation/
  overflow/fuel order, complete selected-child snapshot charges, iterative cleanup
  and forecasts for exact source-level accounting. No builtin/runtime code added.
- Defined reusable independent collection-library/consumer acceptance, checked/
  legacy/IDE/package coercion evidence, Rust/Node/worker parity, deep/wide values
  and actual locked Linux native execution gates. Existing slice/resource/default
  contracts remain unchanged; G13 and the wider product checklist remain partial.
- Documentation targets pass (183 Markdown files, 511 local links), as does diff
  whitespace validation. No production code changed, so prior 882-test/native
  evidence was not rerun or counted as new qualification for this proposal.
- Paused implementation at the explicit AGENTS/G13 next-collection review boundary
  for new growth/type/length decisions; requested review of this concrete combined
  contract. Task Manager features and release/platform gates remain unchanged.

## 2026-11-13 — Approved snapshot array growth

- Implemented the user-approved append/concat contract together. First input fixes
  the known canonical element type; typed empty input works, unknown first leaves
  fail, and second-side empty compatibility is preserved. No backward widening,
  heterogeneous Any, mutating resize or new source generic syntax was introduced.
- Semantic checking records dependent second-argument contexts/coercions and
  result types. Checked and legacy lowering emit numeric conversion immediately
  after the second argument, including nested/aliased Float arrays. IDE regressions
  retain Array<Float>, nested arrays and package/nominal records.
- Rust and ordinary/worker Node validate container shapes and checked result length
  before admission. Shared new-operation ceiling is 4,294,967,295 elements;
  boundary/overflow helpers are tested without giant allocation. Atomically charge
  one output container plus all output-child footprints, then clone iteratively
  with no duplicate child/container charges or refunds. Existing defaults remain.
- Eight new integration tests compare Rust/Node/worker results/errors, first-directed
  widening, rejected unknown/backward/nominal types, Unicode/record label fuel,
  exact/one-under source costs, empty concat, deep refusal and 50,000-element width.
  Two unit regressions cover inferred IDE types and checked length arithmetic.
  Expanded isolated Rust deep cases from 44 to 52; worker 16,000-level copies use
  a 0.5 MiB stack. Wide worker graphs avoid a huge generated switch function.
- Extended the reusable registered sequence library with keep_positive, join_float
  and appended_sample, consumed by separate growth-app. Existing slice app output
  stays compatible. Guarded formatter/check, lock/check/test/run, Node and actual
  Linux native output passed with identical results. Native execution exercises
  real filtering, dependent numeric coercion and nominal record results.
- Updated spec, course, reference, complete model-v1 cost table, example catalog
  and the existing 18-task checklist. Confirmed append's 11-node and concat's
  12-node forecasts, each with 6 text/7 independent output bytes, including root
  completion and one-under prior-effect behavior.
- Strict all-target/all-feature Clippy, rustfmt, documentation targets and diff
  checks passed. Evidence: `target/checked-evidence/g13-array-growth-verification.json`.
  Broader G13 collection/error/binary/JSON/filesystem/time/process work remains
  open. No helper-preemption, physical-memory cap, browser/mobile, other-platform,
  MSRV/release or Task Manager feature qualification/change is implied.
- Final validation: **892 all-target tests passed**, zero failures/ignored;
  this includes all eight growth tests and both new unit regressions. Retained
  evidence records source/log hashes, supported-host scope and resource limits.

## 2026-11-13 — Next G13 error-handling syntax contract

- Reviewed current executable AST/stage contracts, lexer token/keyword behavior
  and G11 enum-header inspection. Enum bodies remain unparsed; recognizing a
  header does not implement error values or exhaustive handling. The lexer already
  recognizes =>; enum/match remain contextual identifiers.
- Prepared docs/design/G13_SUM_TYPE_SYNTAX.md for an additive bounded standalone
  enum-declaration parser: nullary/single-payload variants, existing bounded type
  spelling, original spans, strict unsupported-syntax refusal and explicit source/
  token/variant/type-node/text admission. Proposed default values and exact EOF
  counting are concrete; there is no new CLI default or public AST field.
- Linked the next step from the existing 18-task checklist and collection/data
  plan. The proposed API is syntax-only and leaves type/constructor/match/runtime,
  generic Option/Result and standard-result migration as later explicit gates.
  Current native formats, earlier parsers, G11 gaps and runtime semantics remain.
- Documentation targets passed (186 Markdown files, 529 local links); diff
  whitespace checks passed. No production code changed, so prior 892-test/native
  evidence was not rerun or claimed for this design slice.
- Paused at AGENTS' explicit new syntax/type/compatibility review boundary and
  requested review of the concrete first parser API. Existing array/resource
  approvals remain valid. This proposal does not complete G13 or error handling.

## 2026-11-13 — Publish foundation checkpoint before continuing

- User requested pushing current work, then a fresh pull before continuation.
  Captured the accumulated compiler/runtime/package/tooling/shared-UI and roadmap
  work, preserving existing changes and the Task Manager feature hold.
- Fetched main at 81f93284ef055bf475960c0cee463c9b07d74668. Its tree exactly
  matches the existing a758fba base, incorporating the earlier merged compiler
  PR without a content divergence. Publish this checkpoint on a new feature
  branch for review; do not overwrite or merge main automatically.
- Latest production checkpoint remains 892 passing all-target tests, strict
  Clippy/format and locked Linux native growth-consumer execution. Subsequent
  changes only prepare the still-proposed enum syntax contract. Documentation
  targets (186 Markdown files, 529 local links) and diff checks pass at publication.
- Enum syntax proposal remains pending its own review; publishing it does not
  approve or implement enums/match/Option/Result. G11/G12/G13 and platform/release
  gates remain partial. Private target evidence is not a shipped release artifact.

## 2026-11-13 — Approved bounded payload-enum syntax API

- Implemented compiler::sum_syntax::parse_enum_declaration under the user's
  explicit approval. New owned declaration/variant types retain optional export,
  ordered duplicate/nullary/single-payload syntax, canonical type spelling and
  exact original spans. This is not executable enum/type/match semantics.
- Enforce independent source/token/variant/payload-node/retained-text admission,
  with real zero caps, checked sums, no partial successful declarations and no
  unbounded retry. Shared 128-level type depth and existing lexer diagnostic guard
  remain active. Canonical payload text is admitted before allocation/retention.
- Added private lexer resource classification to report structured dimensions
  without parsing diagnostic messages. Earlier public lexer result/error formats,
  token/EOF behavior and contextual identifiers remain unchanged. No public core
  AST fields/variants, IR/native formats or CLI modes were changed.
- Nine integration tests cover grammar/unsupported forms, original Unicode/CRLF
  spans, duplicate/empty metadata, known type spelling, all exact/zero/one-under
  limits and all default saturation boundaries. Two private unit tests verify
  arithmetic overflow and old public lexer diagnostics. Core enum parsing stays
  rejected; G11 enum-header bodies remain unparsed; enum/match identifiers still
  compile in ordinary source.
- Full validation: **903 all-target tests passed**, zero failed/ignored. Strict
  all-target/all-feature Clippy, rustfmt, documentation targets and diff checks
  passed. Unchanged depth/security scripts initially reported sandbox spawnSync
  EPERM; authorized outer-environment reruns passed, including 24 isolated security
  checks. Retain both failed sandbox and successful outer logs as environment
  evidence, without weakening assertions or treating failed execution as success.
- Evidence: `target/checked-evidence/g13-enum-syntax-verification.json`.
  No new native/browser/mobile/runtime/MSRV/release qualification is inferred from
  this metadata API. Updated reference/spec/design/checklist status keeps G13
  partial. Next: separately reviewed nominal enum/type checks, constructors,
  exhaustive handling/return flow and bindings, then runtime/package/fuel evidence
  and eventually generic Option/Result/propagation. Broader stdlib and G11/G12/
  G14–G18 work remains open; Task Manager features stay paused.

## 2026-11-13 — G13 finish request, ordinary algorithms and coordinated contract

- User requested finishing G13. Kept all expanded checklist items open unless
  actually implemented; enum syntax metadata is not executable errors/generics.
  Prepared docs/design/G13_COMPLETION_CONTRACT.md for coordinated review of the
  remaining enum/match/generic/Option/Result, Map/Set, binary/JSON and host APIs.
- The contract makes versioned compatibility, source/IR/value migration, new-type
  logical costs, first supported data/time boundaries, deny-by-default new host
  authority and process ownership/cleanup prerequisites explicit. G14 resource
  dependencies must be implemented where required; HTTP/network/server features
  themselves remain G14. No new host powers or type semantics were implemented
  from a broad checklist alone. Requested review through the user-input tool.
- Completed unaffected existing-language library work: reversed([Int]) and
  sorted([Int]) in the separate registered sequence package, plus an independent
  algorithms-app. Cover negative/duplicate values, original snapshots, empty/
  single/already/reverse-sorted inputs. Document quadratic work/copy costs rather
  than claiming generic or optimized collections.
- Nine collection integration tests pass, including the new bounded-consumer case
  in Rust/ordinary Node/Node workers with exhausted fuel refusing without fallback.
  Guarded package formatter/check and locked check/test/run/Node/native Linux smoke
  passed with identical output. Existing compiler/runtime source semantics and
  Task Manager features remain unchanged by this ordinary-library addition.
- Strict Clippy, rustfmt and documentation/diff checks pass. Evidence:
  `target/checked-evidence/g13-algorithms-completion-review.json`.
- G13 remains partial. The repository's explicit syntax/type/compatibility review
  boundary still applies to the proposed completion contract; prior approved
  array/resource/enum-syntax work remains valid. No sandbox, hard memory/deadline,
  browser/mobile or new other-platform/MSRV/release qualification is inferred.
- Final validation: **904 all-target tests passed**, zero failures/ignored.
  The report retains log hashes and distinguishes completed ordinary-library work
  from the still-proposed G13 completion contract.

## 2026-11-13 — Approved G13 completion: initial E1 type foundation

Implemented additive compiler::v2 enum environments, bounded nominal payload
resolution through aliases/records/modules, environment-owned identities,
constructor type/coercion plans and exhaustive arm-shape plans. Source-origin
diagnostics and exact budget boundaries have focused regression coverage.
Existing v1 AST/runtime APIs remain unchanged. This is metadata checking only;
E1 source-body checking, versioned IR/runtime, packages and tooling are next,
followed by the remaining approved G13 phases. See
[API scope](reference/enum-types-v2.md).

Verification: all 916 all-target tests passed, including 11 focused enum-type
tests; strict all-target/all-feature Clippy, rustfmt and documentation targets passed.
Local evidence: `target/checked-evidence/g13-enum-types-verification.json`.

## 2026-11-13 — G13 E1 standalone match parsing

Added bounded compiler::v2::parse_match_statement with qualified variant patterns,
optional payload bindings and ordinary core bodies. A crate-private parser entry
consumes an admitted token suffix directly, preserving original spans without
manufacturing a v1 Program. Source/token/header/arm limits and fixed depth checks
reject without partial success. Parser diagnostics honor caller-selected frontend
allowances. Contextual match/enum identifiers remain compatible. This is syntax
only: scoped immutable binding/type/return-flow checking, nested match bodies,
versioned lowering/runtime and packages/tooling remain open. See
[reference](reference/match-syntax-v2.md).

Verification: all 924 all-target tests passed, including eight focused match
syntax regressions. Strict all-target/all-feature Clippy, rustfmt and documentation
target checks passed. Evidence: `target/checked-evidence/g13-match-syntax-verification.json`.

## 2026-11-13 — G13 E1 closed-scope match body validation

Added check_match_bodies beside unchanged v1 stages. Reused core checking through
a private borrowed body entry and shared standard-record field initialization.
Each arm receives fresh supplied locals plus an immutable typed payload binding;
checks preserve core shadowing, assignment/return/coercion rules and conservative
return flow. Real record fields are retained under enum-environment quotas, while
private enum type probes never authorize record literals/projections. Added exact
record-retention and closed-scope admission boundaries and nominal/scope/body
regressions. Whole-function source integration, user function targets, nested
matches, lowering/runtime and package/tooling remain open; no executable enum
claim. See [reference](reference/match-bodies-v2.md).

Verification: all 936 all-target tests passed; 31 focused enum/match tests
passed, including 11 closed-body regressions. Strict all-target/all-feature Clippy,
rustfmt and documentation targets passed. Local evidence:
`target/checked-evidence/g13-match-bodies-verification.json`.

## 2026-11-13 — G13 E1 source-driven single-function checking

Added check_function_source with separate versioned function/statement syntax,
source-derived annotated parameters/local inference/mutability, direct matches
and required return coverage. Reused original-token core header/statement parsing
and a private persistent semantic scope; match arms remain isolated. Factored
payload conversion for both closed-body and source-function checking. New quotas
cover function admission and cumulative arm/header/scope-copy counts. Tests cover
return continuations, scope leakage, immutable shadowing, signature/entry rules,
original Unicode/CRLF spans, limits and explicit unsupported forms. No v1 Program
projection or executable enum claim. Constructor/user calls, nested matches,
complete programs, lowering/runtime and packages/tooling remain next. See
[reference](reference/enum-function-v2.md).

Verification: the full 946-test all-target suite passed. A subsequent additional
truncation regression and all 11 source-function tests passed; implementation
behavior did not change after the full suite. Strict all-target/all-feature
Clippy, rustfmt and documentation targets passed. Evidence:
`target/checked-evidence/g13-enum-function-verification.json`.

## 2026-11-13 — G13 E1 constructor/self-call source checking

Added check_callable_function_source with private nominal constructor/current
function signatures, core arity/type checking and bounded call/context recording.
Existing source and closed-body APIs retain their standard-only call scope.
Extended the optional core recorder hooks without changing v1 fact construction,
then reused the same persistent/arm semantic paths with explicit call maps.
Verified nullary/Unit distinction, record/enum identities, array widening, recursion,
standard aliases, original spans, exact quota boundaries, diagnostic precedence
and original-provenance builtin collisions. Full lowering evidence (array elements,
expression/value identities), external user calls, nested matches, programs and
execution/package/tooling remain open. See
[reference](reference/callable-function-v2.md).

Verification: 958 all-target tests passed after clearing disposable Rust
incremental caches. The initial run exhausted disk space while CLI fixtures were
created; its log remains `/tmp/sovra-callable-all-storage-failure.log`. No code
change or test weakening was needed for the rerun. All 11 focused callable tests,
strict all-target/all-feature Clippy, rustfmt and documentation targets passed.
Evidence: `target/checked-evidence/g13-callable-function-verification.json`.

## 2026-11-13 — G13 E1 typed callable expression/context evidence

Added check_typed_callable_function_source beside unchanged callable APIs. Core
semantic callbacks now optionally retain unit-owned expression IDs/types, call
result links and actual-value context links. Array literals record inferred item
contexts, including scalar/nested array widening and identity/hole contexts.
Pointer maps are private checking scratch and disappear before syntax ownership
moves; foreign unit IDs are refused, while clones retain IDs. Added independent
expression/type-copy quotas; array contexts share existing callable counters only
in this opt-in mode. Tests verify exact limits, error precedence, source spans,
empty-array holes, nominal call results, indexed assignment and compatibility.
Scoped declarations/read/write/match-scrutinee identities and executable lowering
remain open. See [reference](reference/typed-callable-v2.md).

Verification: all 967 all-target tests passed, including nine new typed
callable regressions. Related focused callable/function/type checks, strict
all-target/all-feature Clippy, rustfmt and documentation targets passed. Removed
only disposable Rust incremental caches after compilation to preserve fixture
space. Evidence: `target/checked-evidence/g13-typed-callable-verification.json`.

## 2026-11-13 — G13 E1 scoped callable value identities

Added check_scoped_callable_function_source with unit-owned declaration/use IDs,
source parameter/local/payload types and scope-resolved read/write/indexed-write/
match-scrutinee facts. Reads link to typed expression IDs; writes/scrutinees remain
separate sites. Core scope/declaration/use hooks and explicit match-arm frames
preserve initializer ordering, shadowing and branch/loop/arm isolation. Added
independent declaration/use/name/type/frame admission and retained previous API
quotas. Tests cover exact limits, precedence, ID isolation/clones, original spans,
multiple/reordered matches, branch/loop restoration and typed compatibility.
Versioned IR mapping/validation, executable lowering/runtime and broader source/
package/tooling integration remain open. See
[reference](reference/scoped-callable-v2.md).

Verification: all 978 all-target tests passed, including 11 new scoped
callable regressions. Related typed/callable/function focused checks, strict
all-target/all-feature Clippy, rustfmt and documentation targets passed. Cleared
only completed Rust incremental caches to preserve CLI fixture space. Evidence:
`target/checked-evidence/g13-scoped-callable-verification.json`.

## 2026-11-13 — G13 E1 checked structural mapping for versioned lowering

Added map_for_lowering with borrowed preorder syntax nodes, mapping-local IDs,
parent edges and checked expression/declaration/use/call/context attachments.
Iterative scheduling admits nodes before retention. Validation checks all source
value/declaration/use coverage, canonical call targets, actual context types and
source role/name/permission agreement. Original locations are locators only;
ambiguity, missing/foreign facts or disagreements refuse without fallback. Tests
cover nested core structure, matches/payloads, writes, grouped/Unicode/CRLF spans,
exact limits, ID isolation/clones and defensive ambiguous/missing/shape refusals.
This is a structural map, not emitted IR. IR operation emission/validation and
executable lowering/runtime remain next. See
[reference](reference/callable-mapping-v2.md).

Verification: all 988 all-target tests passed, including seven integration
mapping tests and three defensive refusal tests. Strict all-target/all-feature
Clippy, rustfmt and documentation targets passed. Cleared only completed Rust
incremental caches to preserve CLI fixture space. Evidence:
`target/checked-evidence/g13-callable-mapping-verification.json`.

## 2026-11-13 — G13 E1 expression register instruction emission/validation

Added emit_expression_ir from checked structural maps: graph-local typed registers,
borrowed literals/types, binding reads, binary/call/constructor/array/record/field/
index operations and explicit operand context conversions. Iterative tasks preserve
left-to-right evaluation with each conversion before later siblings. Statement
initialization/write/return contexts remain explicit deferred indexes; roots from
branches/loops/arms are not an executable function stream. Validation checks
source/target/type/definition/context/root coverage under instruction/value/operand/
root/deferred/step limits. Tests cover conversion order, exact quotas, IDs, source
forms and defensive dependency/type/target/conversion refusals. Stores/scope
cleanup/control-flow/match dispatch/returns and runtime/backend integration remain
next. See [reference](reference/expression-ir-v2.md).

Verification: all 1000 all-target tests passed, including eight expression IR
emission tests and four defensive verifier tests. Strict all-target/all-feature
Clippy, rustfmt and documentation targets passed. Cleared only completed Rust
incremental caches to preserve CLI fixture space. Evidence:
`target/checked-evidence/g13-expression-ir-verification.json`.

## 2026-11-13 — G13 E1 function control-flow emission/validation

Added emit_function_ir over checked expression graphs, with parameter/local
initialization, stores/indexed stores, boundary conversions, root release, scopes,
branches/loops, once-captured nominal matches, guarded payload snapshots and
returns. Verified expression-root segment ownership. Bounded worklist validation
checks static coverage/types/targets and reachable binding/root/context/snapshot
availability, tag guards, scope joins and completion cleanup. Logical work/state
counters refuse without partial results. Tests cover joins/back edges, matches,
cleanup, shadowing, unreachable checked source, limits and corrupted target/
availability/tag/type/cleanup refusal. Runtime values/execution/model-v2 policy and
backend/native integration remain next. See
[reference](reference/function-ir-v2.md).

Final refinement: function-flow validation now separately tracks definite
availability and possibly live resources, intersecting the former and unioning
the latter at joins. A corrupted single-branch missing release is refused at
completion. Statement/expression address indexes also use separate domains.

Verification: all 1013 all-target tests passed after the final join-cleanup
refinement, including nine function IR integration tests and four defensive flow
tests. Strict all-target/all-feature Clippy, rustfmt and documentation targets
passed. Unit-test compilation temporarily exhausted disk space; the failure log
is retained at `/tmp/sovra-function-ir-refusal-storage-failure.log`. Cleared only
disposable incremental caches and used two compiler jobs for the final rerun.
Evidence: `target/checked-evidence/g13-function-ir-verification.json`.

## 2026-11-13 — G13 E1 model-v2 runtime values/enum materialization

Added opaque flat RuntimeValueV2 arenas with safe deep ordinary drop, transferred
array/record/enum construction, guarded payload/member snapshots, nominal enum
equality, exact display/footprints and scalar inspection. Reused v1 atomic node/
text admission through a separate opt-in RuntimeValueFuel; v1 markers/Value APIs
remain unchanged. Wrapper labels charge once, descendants transfer without double
charge, and numeric widening stays free. Ingress validates complete enum payloads
and record schemas before admission. Tests cover Unicode costs, atomic refusal,
nominal/arity/record disguise rejection, import parity, formatting and 16,000-level
construction/copy/extraction/equality/display/drop. This is the enum/value-layer
subset, not function execution; instruction/output/control/host policy, arithmetic/
bounds, frame cleanup and backend integration remain open. See
[reference](reference/runtime-values-v2.md).

Verification: all 1022 all-target tests passed. Strengthened existing positive
record/deep legacy-import assertions afterward and reran the same nine focused
value tests; implementation behavior remained unchanged. Deep record import/schema
validation and 16,000-level enum operations passed. Strict all-target/all-feature
Clippy, rustfmt and documentation targets passed. Cleared only disposable Rust
incremental caches. Evidence: `target/checked-evidence/g13-runtime-values-v2-verification.json`.

## 2026-11-13 — G13 E1 initial Rust VM execution

Added FunctionIr::execute with iterative frames, source-resolved slots, expression
root execution, boundary conversions, stores/scopes/branches/loops, nominal enum
construction/match/payload snapshots and returns. Added trusted private value
helpers for free coercion/transfer/index replacement without dead arena nodes.
One invocation shares instruction/output/materialization/control limits across
self-calls. Print preflight/commit preserves output-first admission and common
materialization costs; supported standard calls are print/to_string/len/array_len.
All other calls refuse before execution; no process host or fallback is enabled.
Tests cover exact enum/common fuel costs, legacy output/fuel parity, recursion,
array ownership/rebasing, arithmetic/bounds, ingress types, control, output and
instruction limits. Broader adapters/host/backend/native/source/program/package/
tooling qualification remain open. See [reference](reference/runtime-vm-v2.md).

Verification: all 1035 all-target tests passed, including 13 focused VM tests.
Strict all-target/all-feature Clippy, rustfmt, documentation targets and diff
whitespace checks passed. Removed only completed disposable incremental caches
to preserve fixture space. Evidence: `target/checked-evidence/g13-runtime-vm-verification.json`.

## 2026-11-13 — G13 E1 Rust VM snapshot array adapters

Extended the opt-in sealed-function VM with array_slice/append/concat, preserving
first-directed checked widening and independent nominal/nested snapshots. The
private shared result builder checks container/bounds/length, measures selected
descendants, admits the entire node/text cost, then iteratively copies without a
second fuel charge. Tests cover legacy common-cost/output parity, exact and
one-under allowances, invalid/empty bounds, nominal payloads, widening, Unicode
atomic refusal and 16,000-level copying/cleanup. Other standard/host adapters,
complete programs and CLI/JS/native/package/tooling integration remain open.

Verification: all 1040 all-target tests passed, including 16 VM execution tests
and two private array-value tests. Strict all-target/all-feature Clippy, rustfmt,
documentation targets and diff whitespace checks passed. Removed only completed
disposable incremental caches for fixture space. Evidence:
`target/checked-evidence/g13-runtime-vm-arrays-verification.json`.

## 2026-11-13 — G13 E1 Rust VM pure string/result adapters

Added split_once, parse_int, lines_unique, escape_terminal and println adapters
to the opt-in VM, with existing standard result record identities and atomic
whole-result node/text admission. Pure helper semantics reuse the standard library;
terminal output is premeasured before construction. A regression reproduced the
new VM's incorrect Unicode scalar len (2 versus existing UTF-8 byte len 6 for λ😀);
fixed it and corrected the earlier assertion/reference. Tests compare output and
exact/one-under common fuel to the legacy interpreter, cover decimal boundaries
and invalid grammar, empty/missing delimiters, LF line rules and terminal controls.
Private tests check unchanged fuel after whole-record/escaped-text refusal.
Input/argument/exit/file host adapters and full program/backend/package/tooling
integration remain open; G13 is partial and default APIs/CLI remain unchanged.

Verification: all 1046 all-target tests passed, including 20 VM execution tests
and two private string-value admission tests. Strict all-target/all-feature Clippy,
rustfmt, documentation targets and diff whitespace checks passed. Removed only
completed disposable incremental caches for fixture space. Evidence:
`target/checked-evidence/g13-runtime-vm-strings-verification.json`.

## 2026-11-13 — G13 E1 explicit VM command context

Added execute_with_arguments and RuntimeVmCommandOutcome without changing existing
execute/outcome shapes. Explicit borrowed strings support arg_count/arg; captured
0..=125 exit status starts at zero and is shared across iterative self-calls.
Argument snapshots use existing fuel costs/checkpoints; status validates before
Unit admission and updates afterward. No actual process arguments/status or I/O
are touched, and existing execute still refuses command calls in preflight.
Tests compare legacy output/status/exact common fuel, Unicode snapshots, bounds,
exit-code ranges, empty context, shared recursion and per-invocation reset. Input/
file calls still refuse before execution, including unreachable calls. Full host/
program/backend/package/tooling integration remains open and G13 remains partial.

Verification: all 1051 all-target tests passed, including 24 VM execution tests
and one private status-admission test. Strict all-target/all-feature Clippy,
rustfmt, documentation targets and diff whitespace checks passed. Removed only
completed disposable incremental caches for fixture space. Evidence:
`target/checked-evidence/g13-runtime-vm-command-verification.json`.

## 2026-11-13 — G13 E1 explicit VM line-input host

Added RuntimeVmInput/execute_with_input without changing earlier APIs or granting
file/output/process authority. The read_line adapter preflights minimum shape/
labels, checks cooperative control around the host, validates the existing line
byte ceiling, then admits the full standard InputLine record and returned text.
Host failures do not create a value or charge result fuel. Consumed input remains
consumed on later cancellation/size/fuel refusal; blocking reads are not interrupted.
Tests compare legacy output/EOF/empty/Unicode semantics and exact/one-under fuel,
verify no reads after preflight refusal, post-read text refusal, host errors,
oversize returns, cancellation before/after reads, shared recursive input and
preflight refusal of file calls. Broader file-host integration and full program/
CLI/backend/package/tooling qualification remain open; G13 remains partial.

Verification: all 1057 all-target tests passed, including 29 VM execution tests
and one private input-admission test. Strict all-target/all-feature Clippy,
rustfmt, documentation targets and diff whitespace checks passed. Removed only
completed disposable incremental caches for fixture space. Evidence:
`target/checked-evidence/g13-runtime-vm-input-verification.json`.

## 2026-11-13 — G13 E1 explicit VM file services

Added RuntimeVmFiles/RuntimeVmServices/execute_with_services with independently
granted input/files. The explicit ProcessHost file implementation delegates its
existing bounded read, atomic replacement and conditional-write coordination. No
default filesystem is installed; earlier APIs retain refusals. Adapters preflight
minimum record nodes/labels, checkpoint around calls, reject oversized read returns
and atomically admit complete result records afterward. Unknown error text/fuel or
cancellation can refuse after effects; no rollback or hard interruption is claimed.
Tests compare legacy records/output/effect order/exact common fuel, missing reads,
conditional conflicts, minimum preflight, post-read payload refusal, post-write
cancellation, independent capabilities, combined input/files and oversized returns.
A real temporary-file consumer verifies existing ProcessHost read/replacement/
conditional conflict behavior. A private test checks post-effect result refusal
without partial fuel charge. Full program/CLI/backend/package/tooling and broader
host/platform qualification remain open; G13 is partial.

Verification: all 1064 all-target tests passed, including all 35 VM execution
tests and one private file-admission test. The final full suite verified the direct
production ProcessHost delegation (focused suite preceded that reuse change).
Actual temporary-file operations passed on Linux; other hosts are not inferred.
Strict all-target/all-feature Clippy, rustfmt, documentation targets and diff
whitespace checks passed. Removed only completed disposable incremental caches
for fixture space. Evidence: `target/checked-evidence/g13-runtime-vm-files-verification.json`.

## 2026-11-13 — G13 E1 single-entry source units

Added check_entry_source/CheckedEntrySource: complete supported root sources now
derive aliases/records/enums and one checked entry from original tokens without
caller-supplied type metadata or sliced/reconstructed function source. Private
preparsed bridges preserve byte/line/column spans through existing bounded type/
function/scoped checking; old fragment APIs still use their original parse paths.
A bounded declaration inventory rejects every unsupported/additional declaration.
Checked source units explicitly lower and execute through existing VM APIs with
separate lowering/runtime limits and optional services. The independent enum-entry
fixture prints 7; tests cover forward declarations, original Unicode/CRLF spans,
errors/limits/truncations, legacy parity, root export intent and service boundaries.
Single-entry integration is partial: cross-function/module/import/nested-match,
full program/CLI/backend/package/tooling and later G13 phases remain open.

Verification: all 1076 all-target tests passed, including 12 source-unit tests.
Strict all-target/all-feature Clippy, rustfmt, documentation targets and diff
whitespace checks passed. Initial full-run compilation exhausted disk; after
confirming compilation had stopped, removed only disposable incremental caches
(source/binaries/evidence preserved), then the complete retry passed. Linux
qualification only; broader host/platform support is not inferred. Evidence:
`target/checked-evidence/g13-entry-source-verification.json`.

## 2026-11-13 — G13 E1 checked root-program call links

Added check_program_source/CheckedProgramSource with one source-owned type/header
environment, private per-request function identities, all-body checking and
retained canonical caller/callee links. Forward/mutual/self calls use program IDs;
existing numeric/array contexts and nominal enum checks survive IR mapping and
validation. Shared headers are admitted before copies; initial/per-body signature
records/text and retained evidence/link totals have explicit cumulative allowances
alongside existing per-function syntax/type/scope limits. Earlier single-entry
APIs remain strict. The standalone VM refuses program calls before any execution
effects instead of treating them as self-calls. Tests cover links/coercions, invalid
unused bodies/signatures/arity/nominals, foreign identities, exact/one-under caps,
original coordinates, old scope boundaries and VM refusal. This is checked
compiler linking only: linked-program execution and broader backend/package/
tooling integration remain the next slices, and G13 stays partial.

Verification: all 1086 all-target tests passed, including 10 program-link tests
and the existing 12 single-entry source tests. Strict all-target/all-feature
Clippy, rustfmt, documentation targets and diff whitespace checks passed. Removed
only completed disposable incremental caches for fixture space. Evidence:
`target/checked-evidence/g13-program-links-verification.json`.

## 2026-11-13 — G13 E1 linked root-program Rust execution

Added checked-program execute/execute_with_services and ProgramLoweringLimits with
cumulative mapping/link/register/instruction admission, including unused graphs.
A shared runner preserves earlier standalone refusal while linked mode validates
the complete owned table and all service capabilities before effects. Iterative
frames select callee-owned instructions/expressions/scopes, resume caller waiting
registers and share one invocation fuel/control/depth/command/services context.
The independent enum-functions fixture prints 14. Tests cover forward/mutual/self
calls, snapshot/scope isolation, numeric coercions, legacy output/common-cost
parity, exact/one-under aggregate graph limits, instruction/depth/cancellation,
shared input/arguments/status, unused-service refusal and post-write cancellation
without rollback. Modules/imports/nested matches, CLI/backend/package/tooling and
broader host/platform qualification remain open; G13 remains partial.

Verification: all 1095 all-target tests passed, including nine linked-execution,
ten program-link and 35 existing VM execution tests. The initial focused run
covered eight linked tests; the final full suite also covered the subsequently
added aggregate exact/one-under graph-boundary test. Strict all-target/all-feature
Clippy, rustfmt, documentation targets and diff whitespace checks passed. Removed
only completed disposable incremental caches for fixture space. Linux verification
only; broader platforms/releases are not inferred. Evidence:
`target/checked-evidence/g13-linked-vm-verification.json`.

## 2026-11-13 — G13 E1 recursive program match arms

Added program-only RecursiveMatchSyntax with original headers and separately
retained complete versioned arm bodies. Parsing checks global depth first and
admits cumulative match arms/header text before retention. Semantic checking
forks bounded scopes, preserves ancestor mutability while removing it for payload
shadows, validates every exhaustive arm and incorporates nested return flow.
Scoped scrutinee/payload plans, mapping and function IR now share lexical preorder
and emit nested snapshots/tag guards/payloads/releases through the existing VM.
Earlier standalone/single-entry grammars remain strict; if/while matches stay open.
Tests cover linked returns, shadowing/escape, mutable outer updates versus captured
snapshots, permuted/sibling/three-level matches, 16-level execution/depth refusal,
exact/one-under quotas and model-v2 fuel. The nested-matches fixture prints 7/0/0.
No new value model, default CLI or backend/package/tooling support is claimed;
those and broader G13 work remain open.

Verification: all 1106 all-target tests passed, including 11 nested-match tests.
The final suite includes strengthened exact header/scope quotas and independent
fixture assertions added after the focused pass. Strict all-target/all-feature
Clippy, rustfmt, documentation targets and diff whitespace checks passed. Initial
linking/CLI verification exhausted disk (failed CLI log preserved); after removing
only completed incremental caches, reran all cases with two harness threads and
automatic cache cleanup immediately after compilation. Complete retry passed.
Source/binaries/evidence preserved; Linux qualification only. Evidence:
`target/checked-evidence/g13-nested-match-verification.json`.

## 2026-11-13 — G13 E1 structured program control bodies

Added RecursiveControlSyntax and original-token conditional header parsing with
complete versioned if/else-if/else/while bodies. Explicit statement-depth admission
bounds unbraced else-if chains beyond brace nesting. Program semantic checking
reuses core Bool rules, lexical scope forks and conservative return coverage while
retaining every match/control body. Mapping and function lowering now traverse
control bodies in source order, preserve match preorder and emit existing scopes/
branches/jumps/snapshot releases. Loop conditions re-evaluate and locals/snapshots
release before backedges. Earlier standalone/single-entry parsers remain strict.
Tests cover linked branch returns, loop scopes, controls in arms, invalid/unused
coverage and conditions, payload immutability, legacy exact output/fuel parity,
frame admission, instruction limits, once-per-test conditions and deep else-if
refusal. The independent control-matches fixture prints 9. No new VM/value model
or default CLI/backend/package/tooling integration is claimed; G13 remains partial.

Verification completed 2026-11-14: all 1115 all-target tests passed, including
nine control-match, 11 existing nested-match and nine existing linked-execution
tests. The full suite includes the independent fixture assertion added after the
focused pass. Strict all-target/all-feature Clippy, rustfmt, documentation targets
and diff whitespace checks passed. Disk exhaustion initially blocked compilation/
linking. Cleared completed incremental caches and orphan generated objects,
rebuilt the obsolete unit-test executable, and removed redundant temporary npm
download/PowerShell installer caches while retaining installed tools and evidence.
Full verification ran with two harness threads and automatic completed-cache
cleanup. Linux qualification only. Evidence:
`target/checked-evidence/g13-control-match-verification.json`.

## 2026-11-14 — G13 E1 opt-in CLI source checking

Added `svr check --experimental-v2` for the checked root-program subset, including
linked typed functions, enums and recursive match/control bodies. Human output
escapes paths; JSON keeps check schema version 1. The source-only mode rejects
package/symbol/service options and never executes print, input, file or exit
operations. Default commands and v1 stage APIs retain their existing behavior.

A public bounded error projection preserves original root coordinates and codes,
clears internal fragment labels, caps output at 64 diagnostics, and fails closed
for empty/warning-only error containers. Unsupported roots, missing functions and
unavailable evidence use E3120/E3121/E3122; quotas retain E3025 and null locations.
Ten new integration tests cover output, effects, coordinates, usage, read bounds,
projection quotas and terminal controls. Updated the contract, checklist, examples
and experimental checker reference. CLI execution, packages, IDE selection and
backend integration remain open; G13 is partial.

Verification: all 1125 all-target Rust tests passed with two harness threads,
including seven new CLI and three diagnostic-projection tests. Strict all-target/
all-feature Clippy, formatting, documentation links and diff whitespace checks
passed. All four enum/match examples passed manual opt-in CLI checking. Updated
the existing exact help snapshot after the full suite exposed the new usage
lines. An earlier compile attempt exhausted workspace disk; removed only completed
incremental caches and orphan generated object files, then reran successfully.
Logs preserve both interrupted attempts and the final passing suite. Local hashes
and verification record: `target/checked-evidence/g13-v2-check-cli-verification.json`.
Linux execution is verified here; Windows/macOS acceptance remains a CI gate.

## 2026-11-14 — G13 E1 opt-in CLI linked execution

Added `svr run --experimental-v2` for regular root-source files with a checked
parameterless Unit main, linked enum/record/match/control execution and explicit
program arguments/status. Default command behavior, native builds and library
runtime defaults are unchanged. Shared bounded source reading now serves both
experimental CLI modes; checking still grants no execution or services.

The command installs finite instruction/output/node/text/depth limits plus a
30-second cooperative elapsed allowance. It grants no stdin or filesystem host;
all bodies undergo capability preflight, including unused functions. It publishes
raw captured lines and requested status only after successful VM execution.
Output write/flush failures return 1 without a panic; a publication failure may
leave a partial OS write. No package execution, unlimited fallback or policy
option was added. Compiler work/helper traversals are outside hard deadline
claims; this is not an OS sandbox.

Ten new Linux integration tests cover four independent fixtures, default-pipeline
compatibility, linked arguments/status and flag delimiters, main/source failures,
unused-host denial, failure output withholding, finite instruction/call/output/
node/text refusals and a closed output pipe. Updated docs, examples and the G13
checklist; package/host/backend/tooling and cross-platform qualification remain
open. G13 is partial.

Verification: all 1135 all-target Rust tests passed with two harness threads,
including ten new execution tests and the existing check/projection suites.
Strict all-target/all-feature Clippy, formatting, documentation targets and diff
whitespace checks passed. Targets were compiled in small batches with completed
incremental/orphan-object cleanup to stay within workspace disk capacity; no
source, production binaries or retained evidence was removed. Execution is
verified on Linux; Windows/macOS acceptance remains a CI gate. Verification
record: `target/checked-evidence/g13-v2-run-cli-verification.json`.

## 2026-11-14 — G13 E1 opt-in CLI language tests

Added host-free `CheckedProgramSource::test` and `svr test --experimental-v2`.
The runner discovers parameterless Unit test_ functions (including Unit aliases),
rejects all invalid signatures before execution, lowers the complete linked
program once and runs tests in source order with fresh VM state/fuel/empty
arguments/status. No main is required or automatically invoked. Runtime failure
and nonzero status fail a test while later tests continue. Unused input/file
calls are denied by whole-program preflight; no hosts are granted.

CLI tests use the finite experimental run profile independently per invocation,
with additional admission of at most 32 tests and one MiB total retained capture,
including LF. Suite-output refusal discards that outcome without consuming the
remaining capture allowance. Human/JSON renderers retain test schema 1. V2 runtime
failure output is unavailable; nonzero ordinary returns retain capture/status.
Source/read failures also produce test reports, never a check-schema document.
Regular bounded source loading is shared across all experimental CLI modes.
Default testing and native builds are unchanged; G13 remains partial.

Added ten library and nine Linux CLI tests plus an independent enum test source
without main. Coverage includes alias/signature/span admission, no-tests behavior,
fresh fuel/status, ordered failure continuation, unused-host denial, lowering and
suite quotas, diagnostic caps, report schemas/escaping and closed stdout. Replaced
a race in the run/test closed-output test setup with a Unix socket whose reader
is closed before spawn; the assertions still require failure without a panic.
Docs/examples/checklist describe precise limits and remaining package/backend/
tooling/platform gates. Logical fuel and cooperative elapsed allowances do not
establish physical-memory isolation or a hard whole-suite deadline.

Verification: all 1154 all-target Rust tests passed with two harness threads,
including 19 new tests. All 36 focused test/check/run regressions passed; strict
all-target/all-feature Clippy, formatting, documentation links and diff whitespace
checks passed. Precompiled targets in small batches and removed only completed
incremental caches/orphan object files to remain within disk capacity. Linux
execution is verified; Windows/macOS acceptance remains a CI gate. Local source
hashes and logs: `target/checked-evidence/g13-v2-test-cli-verification.json`.

## 2026-11-14 — G13 E1 explicit CLI process hosts

Connected existing v2 process adapters to experimental run using independent,
duplicate-checked `--allow-stdin` and `--allow-files` grants before the program-
argument delimiter. Added explicit ProcessHost delegation for RuntimeVmInput,
reusing the bounded strict-UTF-8 line reader without publishing VM output. File
services retain existing read/write/conditional-write contracts and process path
permissions. Neither host is installed by default; v2 check/test and default
commands retain their behavior. Grant flags after `--` are ordinary arguments.

Whole-program capability preflight remains before all effects, including unused
calls. Existing finite CLI limits are unchanged. Captured print output is still
published only after successful execution; completed host effects survive later
arithmetic, fuel or output-publication failures. Blocking host operations are
not interrupted by cooperative elapsed checks. File grants are deliberately
process authority, not confined roots or separate read/write policies, and do not
complete the future H1 filesystem policy.

Added an independent enum/helper input-to-file fixture and ten Linux CLI tests:
independent/default grant admission, exact one-MiB CRLF input and strict UTF-8,
EOF/final-CR semantics, shared linked hosts, atomic/conditional results, stable
file failure categories and byte ceilings, prior effects after runtime/fuel/
publication refusal, missing-capability and source-error preflight, flag delimiters/
usage and caller-CWD authority. Every effect test uses owned temporary paths.
Updated CLI help, references, examples and G13 checklist. Packages, confined/new
host policies, IDE integration, v2 JS/native backends and cross-platform
qualification remain open; G13 remains partial.

Verification: all 1164 all-target Rust tests passed with two harness threads,
including ten new host tests. All 36 focused CLI check/run/test/host tests passed.
Strict all-target/all-feature Clippy, formatting, documentation links and diff
whitespace checks passed. Precompiled targets in small batches with only completed
incremental-cache/orphan-object cleanup to stay within workspace disk capacity.
Linux execution is verified; Windows/macOS host acceptance remains a CI gate.
Local verification record: `target/checked-evidence/g13-v2-host-cli-verification.json`.

## 2026-11-14 — G13 E1 deterministic linked IR inspection

Added `CheckedProgramSource::render_ir` and explicit
`svr build --experimental-v2 [--emit ir]` for standalone sources. Complete linked
lowering/validation happens before bounded text generation and publication. No
main or runtime host is required; input/file/status/print/loop operations are
inspected without execution. Default builds and old image encoding are unchanged.
Unsupported v2 native/JS/output/package/host modes refuse before compilation.

Inspection includes flat enum/type tables, sorted record schemas, source-order
functions, bindings/uses/contexts, typed expression operations/roots and function
instructions. Calls and dispatch use normalized local IDs, never process-global
ownership nonces; labels/paths are omitted, original byte spans retained, and
strings/operators escaped. Recursive nominal metadata stays flat. Output admission
counts the complete escaped artifact, with a four-MiB CLI default; refusal returns
no partial artifact or unlimited fallback. Publication errors return 1 without
panic but can leave a partial OS write. This text is not a stable machine schema
or executable codec, and does not close native/JS/package/tooling/G13 gates.

Added eight library and seven Linux CLI tests for linked/recursive enum metadata,
mutual calls without main, instruction/context coverage, determinism across
requests/labels, exact byte boundaries, Unicode/control escaping, lowering refusal,
no host effects/execution, backend/option refusal and output-publication errors.
Updated the exact build-help expectation and earlier v2 rejection checks to target
still-unsupported JS emission. Docs/checklist/examples reflect inspection support.

Verification: all 1179 all-target Rust tests passed with two harness threads,
including 15 new IR tests. All 32 focused compiler/CLI checks passed, plus strict
all-target/all-feature Clippy, formatting, documentation links and diff whitespace.
An initial generated unit-test link exhausted disk and failed with linker SIGBUS;
removed the failed output and completed incremental/orphan-object caches, cleaned
three exact stale fixture directories from aborted historical CLI tests, and
preserved six old temporary profiling binaries as verified gzip archives (index:
`/tmp/sovra-profile-archive-index.json`). Installed tools, production binaries,
source and verification logs were retained. Rebuilt the generated unit-test
binary, precompiled targets in small batches and completed the full suite. Linux
execution is verified; other hosts remain CI gates. Local source hashes/logs:
`target/checked-evidence/g13-v2-ir-inspection-verification.json`.

## 2026-11-14 — G13 E1 guarded single-entry package integration

Added `packages::capture_root_source` and immutable `CapturedRootSource`, reusing
existing inventory/manifest admission and the guarded opened-source reader.
Supported packages have exactly one root entry and no dependencies or registered
module files. Unsupported package shapes refuse with E3124 before entry-byte
capture; existing graph/path/budget diagnostics can refuse earlier. Capture alone
does not parse/check source, verify a lock or establish an atomic filesystem
snapshot. Supported capture hosts remain Linux x86/x86_64/aarch64 with procfs;
other hosts refuse rather than weakening the reader.

Experimental check/run/test/IR commands now share this capture path and consume
its bytes without source rereads. Nested entry paths work; known diagnostics keep
canonical entry filenames and original Unicode/CRLF byte spans. Check JSON retains
schema 1 directory kind project; test JSON retains package kind and the supplied
target. Manifest diagnostics preserve their own provenance. Main is still required
only for run, test discovery remains entry-local, and IR agrees with standalone
inspection of the same source. Package selection changes neither CWD nor host
grants. All v2 locked requests still reject before capture; unlocked capture reads
no lock and never changes it. Defaults and existing package/compiler APIs remain
unchanged apart from clarified directory-kind documentation.

Added an independent nested-entry enum package, seven capture tests and nine
Linux CLI tests. Proof covers all four commands, captured bytes after disk edits,
no parsing/execution during capture, Unicode/source provenance, source size/UTF-8,
unsafe/outside entry refusal, dependency/module refusal before entry capture,
unregistered-file exclusion, unchanged locks, caller-CWD effects with explicit
grants and helper-only packages. Updated usage/help expectations and references;
full linking/locks, package-host qualification, IDE and v2 native/JS gates remain
open. G13 remains partial.

Verification: all 1195 all-target Rust tests passed with two harness threads,
including 16 new package tests. All 59 focused capture/CLI regressions passed.
Strict all-target/all-feature Clippy, formatting, documentation targets and diff
whitespace checks passed. To stay within disk capacity, rebuilt obsolete generated
unit/CLI test executables after clearing completed incremental/orphan-object caches,
then precompiled targets in small batches. Production binaries, installed tools,
source and retained evidence were preserved. Linux execution is verified; other
package hosts remain explicit qualification gates. Verification/source hashes:
`target/checked-evidence/g13-v2-root-package-verification.json`.

## 2026-11-14 — G13 E1 locked single-entry packages

Added root-capture lock generation, in-memory verification, guarded existing-lock
verification and guarded publication/check APIs. Shared lock-document construction
retains the existing strict version-one schema and original legacy input order;
ordinary root packages produce identical canonical bytes through both paths.
Root locks retain exact captured manifest/source hashes, byte counts and portable
paths, with no source/manifest rereads during verification. Lock integrity does
not establish source validity, toolchain pinning or publisher authentication.

`svr lock --experimental-v2 [--check]` now generates or verifies root-only locks;
all four experimental compiler commands support package `--locked`. Verification
precedes semantic checking, lowering, test discovery and VM effects. Missing,
unsafe, stale, malformed/oversized locks refuse with E4165 and no unlocked fallback
or compiler lock modification. Dependency/module scope remains denied before
verification; standalone/duplicate/unrelated options remain usage errors. CWD,
arguments/status and runtime host grants are unchanged. Lock status publication
errors return 1 without a panic and cannot undo completed guarded publication.
Unlocked behavior and legacy APIs/formats are unchanged.

Added eight library and eight Linux CLI tests covering legacy byte parity,
relocation, retained inputs after disk removal, same-length changes, strict JSON/
version/size refusal, explicit stale-lock regeneration, read-only/symlink/hardlink
publication safety, all locked compiler modes, no effects/tests/IR after refusal,
option scope, unchanged file authority and semantic errors after valid integrity.
Updated the previous package-lock refusal test for configuration-report behavior.
Generated and verified a concrete lock for the enum-package example. Docs and G13
checklist separate root lock support from open dependency/module/backend/tooling/
other-host gates; G13 remains partial.

Verification: all 1211 all-target Rust tests passed with two harness threads,
including 16 new lock tests. All 62 focused root/legacy lock and v2 CLI regressions
passed; strict all-target/all-feature Clippy, formatting, documentation links and
diff whitespace checks passed. The concrete example lock was generated and checked
through the new CLI. A preparation-time library rebuild exhausted disk; cleared
completed incremental/orphan objects and retried successfully. Rebuilt obsolete
generated unit/CLI/runtime test executables in small batches, then released only
the generated library-unit executable after its completed full-suite run to keep
runtime fixtures within disk capacity. No production binary, installed tool,
source or retained evidence was removed. Linux execution is verified; other
package-host qualification remains open. Source hashes/logs:
`target/checked-evidence/g13-v2-root-lock-verification.json`.

## 2026-11-14 — G13 E1 syntax-only v2 source formatter

Factored root syntax parsing into `parse_program_syntax`/`ParsedProgramSyntax`,
retaining original declaration/enum/versioned-body coordinates without semantic
facts or old-AST projection of executable v2 nodes. Checked entry/program APIs
still perform type/evidence checking and preserve their prior missing-function
error precedence. Syntax parsing admits declaration-only/empty and semantically
invalid source but refuses unsupported modules/imports and explicit parser quotas.

Added `svr fmt --experimental-v2` with stdout/check/guarded-write modes for one
source file. Existing layout now accepts syntax-derived boundary sets; default
formatting keeps its path and style. V2 gates compare token kind/spelling/order,
comment content/attachment, normalized complete versioned syntax and fixed-point
output before replacement/publication. No source executes or manifest/lock is
read. Unknown-location quotas retain their code without fabricated line/column.
Writes reuse existing snapshot/atomic guards; unchanged metadata stays unchanged.
Package formatting/editor selection remain open. Formatting writes intentionally
invalidate byte-based source locks and never regenerate them automatically.

Added seven parser and ten CLI cases covering unresolved/duplicate/type-only
syntax, original spans/depth/quota refusal, recursive enum/control fixture runtime
parity, literal/comment/CRLF/Unicode fidelity, no effects, refusal/write integrity,
fixed points/metadata, links/readonly paths, closed stdout and a relocated
standalone formatter executable. Qualification now hashes v2 parser/formatter
inputs and runs these cases against the selected compiler through an explicit
test-only override. Its negative harness requires unrelated compilers to fail
the v2 step, preventing workspace-binary substitution from qualifying old tools.
Docs/checklist/examples label CLI-only scope and remaining G13 gates accurately.

Verification: all 1228 all-target Rust tests passed with two harness threads,
including 17 new parser/formatter cases. All 39 focused parser/CLI/entry/program
regressions and strict all-target/all-feature Clippy, formatting, documentation
links and diff whitespace checks passed. Final exact-host formatter qualification
passed: 16 replacement/filter cases, 17 versioned cases, eight real programs in
both engines, 261 comment placements and package selection/write regressions.
Its missing/wrong-compiler negative regression also passed. Final report:
`target/formatter/v2-linux-final-verification.json`.

The first qualification attempt correctly stayed unqualified when sandboxed Node
subprocess supervision returned EPERM, even though Rust children produced passing
output. Retained that report and reran the same timeouts/assertions with approved
process-execution permission. After the unlocated-quota diagnostic fix, repeated
qualification and negative checks against the final compiler/source hashes.
Completed incremental/orphan-object caches and obsolete generated test outputs
were cleared for disk capacity; small-batch precompilation preserved build flags.
Released only completed generated unit/array test executables after their passing
full-suite runs to make room for runtime fixtures. Source, production binaries,
installed tools and retained evidence were preserved. Linux execution is verified;
other-host/installer/IDE/package-formatter gates remain open. Consolidated hashes:
`target/checked-evidence/g13-v2-formatter-verification.json`.

## 2026-11-15 — G13 E2 complete standalone generic source pipeline

Added `compile_generic_source` and `execute_generic_source` as opt-in Rust APIs.
Complete admitted files retain their original source and declaration slices;
all definitions, signatures and symbolic bodies are checked before reachable
specialization, concrete rechecking, literal/layout/operation planning and typed
IR lowering. Nongeneric helper calls now share the checked body pipeline,
including ordinary recursion and calls from generic functions. Generic callees
still require explicit arguments; shadowing and cumulative admission remain
strict. Whole-file primary errors preserve nested fragment/alias provenance.

Collection bounds original input and aggregate retained source, declarations,
tokens, names, parameters, members, annotation graphs/uses and work. No stage
budget resets per declaration. The scanner recognizes the lexer's identifier
representation of `enum`; strings and line comments do not affect brace matching.
Unknown top-level contexts refuse without partial successful compilation.

Verification: 340 distinct generic integration tests across 46 targets passed
(the family run included the initial 12 source cases; the final source run passed
all 14), plus 10 focused generic unit tests. Strict all-target/all-feature Clippy,
formatting, documentation links and diff whitespace checks passed. Source tests
cover forward declarations, recursion, strict generic calls, unused-body refusal,
original-file diagnostics, UTF-8 boundaries, exact cumulative quotas, unsupported
contexts and runtime exhaustion. Full repository tests and other-platform
qualification were not rerun. Evidence:
`target/checked-evidence/g13-generic-source-verification.json`.

Changes remain local and unpushed. CLI/package/native/JavaScript/tooling
integration, standard Option/Result and propagation, and later G13 phases remain
open; Task Manager behavior is unchanged.

## 2026-11-15 — G13 E2 explicit standalone generic CLI

Added `svr check/run --experimental-generics SOURCE.svr` over the sealed complete
source pipeline. Check compiles all admitted declarations and bodies without
execution; optional human/JSON output uses existing report conventions. Run
requires parameterless Unit main and uses the host-free generic VM with finite
instruction/materialization/work/frame/storage policy plus a 30-second cooperative
elapsed limit. Inputs use existing bounded UTF-8 reading with a 4 MiB ceiling.
No standard/host service or program-argument authority is granted.

Thin command routing explicitly refuses mixed modes, unsupported flags, packages,
permissions and unavailable build/test modes. Generic errors have bounded messages
and original-file primary locations when available (E3123 compile/entry, E3124
runtime). Existing source-read codes remain intact. Added a documented real generic
record/enum/function example consumed directly by subprocess tests. Updated the
existing exact check-help assertion for the new command line.

Verification: all 137 selected integration regressions passed: CLI 77, existing
v2 check 7, v2 packages 9, v2 run 14, new generic CLI 16, and generic source 14.
The first regression run caught only the expected help snapshot change; the final
complete selected run passed. Strict all-target/all-feature Clippy, formatting,
documentation links (278 Markdown files, 1112 local links) and diff whitespace
checks passed. Full repository tests and other-platform qualification were not
rerun. Evidence: `target/checked-evidence/g13-generic-cli-verification.json`.

Changes remain local/unpushed. Package linking, native/JavaScript and tooling
integration, standard Option/Result and propagation and later G13 library phases
remain open. Task Manager behavior remains unchanged.

## 2026-11-15 — G13 E2 standalone generic native packaging

Added `build --experimental-generics --emit exe --output PATH SOURCE.svr` through
the existing staged offline host-native linker and atomic no-overwrite publisher.
The separate private generic source-image family validates exact header/version/
model/features/length/UTF-8 and a 1 MiB embedded-source ceiling, then repeats
complete bounded compilation and Unit-main admission at startup. Generic command
entry and finite runtime policy are now shared between CLI execution and native
images. The runner dispatches generic images separately and refuses all runtime
arguments. No host authority or caller-selected policy is embedded.

This is an executable bundling the Rust VM and original checked source, not direct
machine-code lowering of generic operations. It removes Node.js/compiler/source
runtime requirements while retaining startup compilation. CLI parsing requires
explicit exe/output options, refuses unsupported backends/permissions/mixed modes
and respects the option delimiter for generic build help. Updated the exact build
help regression and linked native scope from the current references/checklist.

Verification: 139 selected integration tests passed across seven targets:
77 ordinary CLI, 7 existing v2 IR/build, 16 generic CLI, 14 generic source,
9 plain-v2 native image, 10 generic image and 6 generic native CLI tests. The
native CLI target passed its five initial tests including actual offline release
linking; its subsequently added delimiter case passed separately. The executable
ran after deleting the original source and with an empty PATH, emitted no output,
refused arguments and left no staging directory. Existing output/source bytes
were preserved on refusal. Header tampering, every image prefix, exact source
limits, semantic rechecking, finite-loop/runtime refusal and legacy/plain-v2 image
separation passed. Strict all-target/all-feature Clippy, formatting, documentation
links (279 Markdown files, 1122 local links) and diff whitespace checks passed.
Full repository tests, installed-payload and other-platform execution qualification
were not rerun. Evidence: `target/checked-evidence/g13-generic-native-verification.json`.

Changes remain local/unpushed. Package linking, JavaScript/tooling integration,
standard Option/Result and propagation, later G13 library phases and exact-host
qualification remain open. Task Manager behavior remains unchanged.

## 2026-11-15 — G13 E2 guarded generic root packages and locks

Generic check/run/native build now accept guarded single-entry root package
captures and optional `--locked`. Added generic source-lock generation/checking
through the existing guarded version-one lock machinery and shared selector-aware
lock parser. Existing v2/default lock paths remain intact. Compilation consumes
the captured original entry bytes and canonical filename, without rereading source
paths. Lock verification precedes compilation, execution and output creation;
unsupported dependencies/registered modules still refuse without entry-only
fallback. Unregistered source files are not compiled.

Added `capture_root_source_with_source_limit` to reduce existing guarded entry
admission without changing `capture_root_source` defaults. Generic commands select
4 MiB before entry copying; zero never selects unlimited reads. Compiler/runtime
profiles stay finite and unchanged. Project JSON keeps canonical source provenance
and null global locations. Corrected the earlier experimental diagnostic collision:
generic runtime errors now use E3125; existing package-shape E3124 and lock E4165
retain their meanings. Updated current references and tests, preserving historical
checkpoint records. Generic package-host support remains Linux/procfs only.

Verification: all 125 selected integration tests passed: 77 ordinary CLI, 8 existing
v2 lock, 9 existing v2 package, 16 generic CLI and 15 new generic package tests.
Coverage includes exact reduced capture limits, 4 MiB refusal, canonical locations,
missing/stale/malformed locks, unchanged lock bytes, invalid bodies despite valid
fingerprints, symlink refusal, unavailable dependency/module/import contexts and
lock refusal before creating output parents. A real locked package built offline;
its executable ran successfully with source, manifest and lock removed and an empty
PATH. Strict all-target/all-feature Clippy, formatting, documentation links
(280 Markdown files, 1132 local links) and diff whitespace checks passed. Full
repository tests, installed-runtime and other-host qualification were not rerun.
Evidence: `target/checked-evidence/g13-generic-package-verification.json`.

Changes remain local/unpushed. This closes root-project integration only, not
reusable dependency/module linking or the package ecosystem. JavaScript/tooling,
standard Option/Result and propagation, later G13 libraries and platform/release
qualification remain open. Task Manager behavior remains unchanged.

## 2026-11-15 — G13 E2 qualified standard Option/Result

Complete generic source compilation now adds compiler-owned nominal std::Option<T>
and std::Result<T,E> definitions. Qualified constructors and exhaustive match
qualifiers use canonical registered names; ordinary user Option/Result names stay
available and distinct. Immutable standard tags and fixed synthetic declaration
fragments preserve provenance without forging user spans. Raw registration APIs
remain explicit. Standard definitions consume registry/definition/member/source/
annotation/work allowances, while source syntax usage still describes user input.
Qualified nominal label bytes are charged under existing VM materialization policy.

Standard wrappers pass through symbolic/concrete checking, aliases, generic
functions, nested owned snapshots, layouts, lowering and host-free execution.
Payload arity, exact wrapped type identities, Key bounds, exhaustive coverage and
immutable bindings remain strict. Unit Some is distinct from nullary None.
No existing builtin return type changes. std::Error, adapters and postfix ? remain
open, alongside dependency/module/JavaScript/tooling and later G13 library work.

Generic native images now advertise feature word 3 (base bit 1 plus standard-enum
bit 2). The decoder retains word 1 under its prior standard-free environment and
rejects unsupported combinations; old images cannot gain the new names merely by
changing embedded source. Format version/header size and source bounds remain
unchanged. Legacy and plain-v2 image families remain separate.

Verification: 382 distinct generic integration tests across 50 targets passed,
plus 10 focused generic unit tests. The family run passed 376 tests across 49
non-linking targets, including the initial 10 standard cases; the final focused
run superseded that standard target with 14 passing cases. Two further command/
native tests passed: the exact documented standard example checks/runs, and a real
locked package executable runs after removing source, manifest and lock with an
empty PATH. Expensive prior generic native/package targets were excluded from the
family run; the new locked-standard native proof covered that path once. Strict
all-target/all-feature Clippy, formatting, documentation links (281 Markdown files,
1141 local links) and diff whitespace checks passed. Full repository tests,
installed-runtime and other-platform qualification were not rerun. Evidence:
`target/checked-evidence/g13-generic-standard-verification.json`.

Changes remain local/unpushed. G13 E2 and G13 remain incomplete; Task Manager
behavior remains unchanged.

## 2026-11-15 — G13 E2 structured std::Error

Added the compiler-owned nongeneric std::Error record with code/message String
fields and offset std::Option<Int>. A private fixed-template record parser adapter
provides an empty parameter owner and immutable standard-error marker; public
generic record parsing remains strict and user Error<T> remains available.
Canonical names and synthetic provenance stay separate from user source. The
definition consumes existing semantic-stage admission, including unused metadata.

Qualified construction validates original head tokens, admits a zero-argument
nominal type under per-input/cumulative source/token/node/name/depth/work limits,
and shares the existing nominal expansion/identity checker. Existing record field
coverage/type checks, initialization order, access, equality and owned snapshots
apply. Generic Result<T,std::Error> payloads and optional offsets execute through
symbolic/concrete checking, layouts, lowering and VM policy. Materialization
charges qualified nominal and field labels. No builtin return type or exception
behavior changes; general nongeneric user records remain outside this profile.

New native images use feature word 7 (base source, standard enums, standard Error).
Decoding retains word 1 without standards and word 3 with enums only; word 5 and
unknown combinations refuse. Prior images cannot gain Error via source tampering
alone. Header version/size, source ceilings, fixed policy and other image families
are unchanged.

Verification: 391 selected integration tests across 51 targets passed, plus 10
focused generic unit tests. The non-linking generic family passed 389 cases
across 50 targets, including nine new structured-error cases. Two further command/
native cases passed: the exact documented example checks/runs, and a real locked
native package runs after removing source/manifest/lock with an empty PATH. Older
expensive native/package/std CLI targets were excluded from the family run; the
new structured-error native proof exercised the path once. Exact constructor
syntax caps, materialization refusal, namespace/provenance separation, aliases,
grouped/commented heads, owned snapshots and old native feature profiles passed.
Strict all-target/all-feature Clippy, formatting, documentation links (282 Markdown
files, 1152 local links) and diff whitespace checks passed. Full repository tests,
installed-runtime and other-platform qualification were not rerun. Evidence:
`target/checked-evidence/g13-generic-error-verification.json`.

Changes remain local/unpushed. Explicit adapters, postfix propagation, dependency/
module linking, JavaScript/tooling and later G13 libraries and qualification remain
open. G13 E2/G13 are incomplete; Task Manager behavior remains unchanged.

## 2026-11-15 — G13 E2 sealed symbolic propagation compatibility

Added `plan_generic_propagations` over existing immutable checked body operands.
Opaque function/body/expression and environment ownership, compiler-owned standard
wrapper identity and explicit enclosing return contracts are required. Successful
payload types may differ from the caller's success type; Result error types must
match exactly after alias expansion, without numeric/nominal/parameter conversion.
User lookalikes, incompatible wrappers, repeated sites and foreign owners refuse.

Complete plans retain original bodies, operand identities, source-aware type
refusals, standard declaration/variant identities, success/failure type projections
and the exact caller return wrapper. Sites, retained contexts, comparison pairs/
edges and work share finite whole-batch admission. Projections retain admitted
immutable arenas rather than copying type graphs. Failure publishes no partial
plans or unlimited fallback. Empty batches may succeed without allowance.

This is a Rust planning API only. It does not parse source question marks, recheck
concrete substitutions, allocate payload snapshots, insert early returns or emit
executable control flow. Source `?` remains refused in all existing native feature
profiles. Parser/body/concrete/lowering/runtime/native integration, explicit
adapters and remaining G13 work stay open; no executable propagation is claimed.

Verification: 58 distinct selected integration regressions passed across five
targets: structured Error 9, generic native images 10, source 14, standard enums
14 and propagation 11. The combined run included the initial 10 propagation cases;
the final focused run superseded that target with all 11 passing cases. Coverage
includes differing success payloads, exact generic/structured error types, aliases,
foreign tables and same-signature foreign arenas, duplicates, exact cumulative
quota boundaries, original source retention, correct function/span refusal and
continued source/image question-mark refusal. Strict all-target/all-feature Clippy,
formatting, documentation links (283 Markdown files, 1158 local links) and diff
whitespace checks passed. Full repository tests and actual native/package/platform
qualification were not rerun for this additive metadata-only slice. Evidence:
`target/checked-evidence/g13-generic-propagation-verification.json`.

Changes remain local/unpushed. G13 E2/G13 are incomplete; Task Manager behavior
remains unchanged.

## 2026-11-15 — G13 E2 original-source postfix syntax capture

Added `parse_generic_propagation_block` for exactly one complete block, returning
owned original source and operand/question/result ranges in parser application
order. Private lexer/parser selection admits postfix markers, nested/chained
suffixes, generic calls, branches/loops/matches and original Unicode/CRLF trivia.
The temporary AST is dropped privately; no unwrapped public legacy AST or new
public AST shape is published. Ordinary lexer diagnostics, parser defaults,
checked source, CLI and native profiles remain strict about question marks.

Speculative indexed assignment rewinds marker capture with explicit-call facts;
valid expression statements cannot duplicate sites. Unsupported assignment targets
refuse in the new mode. Exact marker/token coverage uses a bounded index, refusing
duplicate or missing original questions, including markers in opaque type lists.
Input bytes/tokens and marker bookkeeping are admitted before capture, with finite
source/token/site/chain/work profiles and existing nesting guards. Syntax-only
capture can retain unresolved/primitive operands without claiming type validity.

Verification: 138 selected integration tests passed across seven targets: 77 CLI,
7 generic call syntax, 10 generic match bodies, 12 new propagation syntax, 11
propagation compatibility, 14 generic source and 7 program syntax. All 27 parser
and 7 lexer unit tests passed. New cases cover exact original nested/chained
ranges, speculative rollback, control/record contexts, strings/comments/Unicode/
CRLF, malformed/type-position markers, exact resource boundaries, deep/long-chain
refusal, raw legacy token-stream refusal and every UTF-8 prefix of a small input.
Strict all-target/all-feature Clippy, formatting, documentation links (284 Markdown
files, 1165 local links) and diff whitespace checks passed. Full repository tests
and actual native/package/platform qualification were not rerun for this syntax-
only slice. Evidence:
`target/checked-evidence/g13-generic-propagation-syntax-verification.json`.

This does not connect source question marks to typed body operands, concrete
substitution checking, snapshot/return control flow or executable native features.
Those integrations, explicit adapters and remaining G13 work remain open. Changes
remain local/unpushed; G13 E2/G13 are incomplete and Task Manager is unchanged.

## 2026-11-15 — G13 E2 opt-in checked symbolic postfix bodies

Added `parse_generic_propagation_function` for strict generic/plain headers with
opaque postfix-capable bodies, and `check_generic_propagation_bodies` for complete
symbolic checking. Original markers bind to active body-owned operands and emit
postorder Propagate facts with successful types, exact failure compatibility and
caller return wrappers. Shared body-independent GenericPropagationTypes avoid
self-owning body cycles and reuse the earlier planner's compatibility algorithm.
No original source is rewritten or masked, and public legacy AST shapes remain
unchanged.

Checking covers parameters/locals, aliases, calls, contextual conversions, fields,
indexes/indexed assignment, branches, loops, matches, grouping/chains and all
unused/unreachable code. Group-aware source ownership preserves base and extracted
ranges. Question failures retain primary token and nested operand/function
provenance. Header parsing alone remains explicitly opaque, never body authority.

Admission is cumulative across functions: virtual nodes count toward AST/expression
budgets and the 128-node expression ceiling. Error-type comparisons consume both
propagation and existing body/per-comparison allowances; shared work is capped
before compatibility checking. Marker coverage is exact, and every site must bind
before successful publication. The ordinary strict checker remains unchanged.

Question-bearing tables explicitly refuse specialization, including unused
question-bearing functions. Concrete rechecking and IR lowering also have explicit
unavailable cases. Zero-site opt-in bodies can use the old pipeline. Full source,
CLI and native feature profiles remain strict; no executable propagation feature
or fallback is enabled.

Verification: 427 distinct generic integration cases passed across 53 targets,
plus 10 focused generic unit tests. The family run passed 425 cases, including the
initial 13 body cases; the final focused run superseded that target with all 15
passing cases. Tests cover generics/aliases/scopes/grouped calls, strict errors,
invalid unreachable code, exact shared quota boundaries, indexed assignment,
virtual depth, question/operand provenance, header strictness and downstream
refusal. Strict all-target/all-feature Clippy, formatting, documentation links
(285 Markdown files, 1173 local links) and diff whitespace checks passed. Older
expensive native/package/standard/error CLI targets were excluded from the family
run. Full repository tests and actual native/package/platform qualification were
not rerun. Evidence:
`target/checked-evidence/g13-generic-propagation-body-verification.json`.

Changes remain local/unpushed. Concrete/layout/early-return/runtime/native
integration, explicit adapters, dependency/module/JavaScript/tooling and later
G13 work remain open. G13 E2/G13 are incomplete; Task Manager is unchanged.

## 2026-11-15 — G13 E2 explicit concrete propagation rechecking

Added opt-in finite propagation specialization and concrete rechecking APIs while
ordinary entry points retain explicit refusal. Existing exact keys, recursive
reuse, bounds/depth and generated graph admission remain shared. Concrete checking
reconstructs each site's standard wrapper, closed success/error/return contexts
and variant identities from actual instance types, then independently substitutes
and checks the original symbolic descriptors. Original operand/question ownership
is validated and retained per concrete instance; stale metadata is refused rather
than repaired.

ConcreteGenericBody now retains closed ConcreteGenericPropagation facts. Repeated
specializations of one source site consume separate site/context allowances.
Propagation and ordinary concrete budgets share retained type facts, descriptor
generation, comparisons and work. Independent comparison work applies to the
comparison itself, including in symbolic checking, rather than unrelated site
bookkeeping. Existing literal decoding and logical/nominal layouts preserve
source ranges adjacent to questions without source rewriting.

IR lowering now has a whole-source-table PropagationUnavailable gate, including
when all questions are in unreachable functions; local unavailable-operation
checks remain. Default source/CLI/native profiles 1/3/7 still refuse question
marks. Zero-site source tables retain ordinary execution. No early-return
instruction or runtime payload operation is authorized by this metadata slice.

Verification: all 441 generic integration tests across 54 non-linking targets
passed, plus all 12 focused generic unit tests. Fourteen new integration cases
cover distinct closed instances, recursion reuse, aliases, structured errors,
chained sites, exact propagation/concrete budget boundaries, independent comparison
work, literal/layout retention and the unconditional IR gate. Two test-only fault
injections verify rejection of stale symbolic payload descriptors and cyclic
operand identities, without adding a production mutation API. Strict all-target/
all-feature Clippy, formatting, documentation links (286 Markdown files, 1181
local links) and diff whitespace checks passed. Expensive native/package/standard/
error CLI targets were excluded from the generic run. Full repository tests and
actual native/package/platform qualification were not rerun. Evidence:
`target/checked-evidence/g13-generic-propagation-concrete-verification.json`.

Changes remain local/unpushed. Propagation operation layouts, early-return
control flow, payload snapshots/fuel/temporary cleanup, executable source/native
integration, adapters and remaining G13 work remain open. G13 E2/G13 are incomplete;
Task Manager is unchanged.

## G13 E2 propagation operation layouts (2026-11-15)

Added `plan_generic_propagation_layouts` and an immutable retained layout owner.
Each concrete question site has input/extraction/return layouts, success/failure
tags and an optional exact failure payload. The planner checks mapped types and
standard wrapper variant shapes under shared instance/plan/work/comparison
allowances. Different input and caller success types remain valid. Internal
fault tests cover coherent mapping swaps and injected Option failure payloads.

Validation: 446 generic integration tests across 54 targets; generic library
unit tests, strict all-target/all-feature Clippy, formatting, documentation links
and whitespace checks recorded in local evidence. The four existing real-native/
package/standard-CLI/error-CLI targets were excluded from the generic run. Full
repository and native/platform qualification were not rerun. Evidence:
`target/checked-evidence/g13-generic-propagation-layout-verification.json`.

Changes remain local/unpushed. Early-return control flow, payload cleanup and
runtime fuel, executable source/native integration, adapters and remaining G13
work remain open. Executable postfix propagation, E2 and G13 remain incomplete.
Task Manager is unchanged.

## G13 E2 inspection-only propagation IR (2026-11-15)

Added `lower_generic_propagation_ir` over sealed propagation layout plans. Its
separate `CheckedGenericPropagationIr` owner exposes instructions/layouts/usage
for inspection without providing the VM's executable IR type. Each question
emits exactly one `Propagate` after its operand. Success retains pending operands;
failure specifies return-wrapper reconstruction and terminal current-frame
cleanup. Structural validation independently verifies standard identities,
wrapper/payload/tag contracts and the enclosing result; typed validation checks
successful continuation and joins. Construction and IR quotas remain shared and
bounded. Mapping admission and both control outcomes are charged.

Ordinary IR lowering stays strict for every question-bearing source table. The
VM has both a pre-dispatch source-table refusal and a defensive opcode refusal.
Tests cover specialization, nested questions, pending arithmetic operands,
short-circuit/loop/match joins, unreachable questions, exact quota boundaries,
corrupted mappings/tags/payloads and VM gating. Passed 452 generic integration
tests across 54 targets and 17 generic unit tests. Validation results and source/log
hashes are in `target/checked-evidence/g13-generic-propagation-ir-verification.json`.
The generic run excludes the four existing real-native/package/standard-CLI/
error-CLI targets. Full repository tests and actual native/platform qualification
were not rerun for this inspection-only slice.

Changes remain local/unpushed. Runtime payload extraction/reconstruction,
current-frame operand/local cleanup and fuel tests are next. Executable
source/native integration, adapters and remaining G13 contract work remain open.
E2/G13 are incomplete; Task Manager is unchanged.

## G13 E2 explicit propagation VM (2026-11-15)

Added `execute_generic_propagation_ir` for the separate checked early-return IR
owner. It uses the existing VM and shared policy with explicit propagation
admission; ordinary `execute_generic_ir` retains the source-table gate. Success
copies the selected payload with snapshot fuel. Failure copies any error payload,
builds the enclosing result wrapper and returns from only the current frame.
Pending operands and local slots are released with corrected active counts.
Early-failure cleanup admits slot/value-node work and cancellation checks before
frame destruction; cumulative materialization is never refunded. Existing normal
returns share the return-delivery path without changing their work charges.

Tests cover owned snapshots, distinct caller success types, structured errors,
Unit versus nullary payloads, chains, short circuits, repeated early-return
cleanup, recursive propagation and caller handling, cancellation and exact shared
work/instruction/node/text limits with question-site error ranges. Passed 461
generic integration tests across 54 targets and 17 generic unit tests. Strict
all-target/all-feature Clippy, format, documentation links and diff
checks are recorded in local evidence:
`target/checked-evidence/g13-generic-propagation-vm-verification.json`.
The generic family excludes the four existing real-native/package/standard-CLI/
error-CLI targets. Full repository tests and actual native/platform qualification
were not rerun for this library-only slice.

Changes remain local/unpushed. Full-source/CLI/native-image propagation integration,
explicit standard-library adapters and remaining E2/G13 contract work remain open.
E2/G13 are incomplete; Task Manager is unchanged.

## G13 E2 complete-source propagation (2026-11-15)

Added `compile_generic_propagation_source` with explicit whole-source and
propagation-stage limits. The existing collector lexes original question tokens
only in this profile; headers/type declarations retain strict parsers. Every
symbolic body is checked, including unused functions. Finite specialization,
concrete rechecking, operation planning and early-return IR compose without
rewriting source. `CompiledGenericSource` privately retains the explicit
propagation proof, and `execute_generic_source` selects its VM path from that
proof. Compiler/runtime errors retain full-file mappings through concrete
specializations and Unicode source origins.

Source testing exposed missing nominal label accounting in reconstructed failure
wrappers from the preceding VM slice. Propagation now uses the same label
calculation as ordinary enum constructors, charging those bytes and retaining the
correct value footprint. A regression compares propagated and explicitly
constructed failure footprints. No materialization allowances are refunded.

Tests cover complete files, aliases/generic specialization, original Unicode
ranges, exact question-site runtime failures, unused-body errors, strict
headers/types, independent shared stage limits and native-profile refusal.
Native encoding refuses this new profile even for zero-question files; existing
source/native profiles and image feature words remain unchanged. Passed 468
generic integration tests across 54 targets and 17 generic unit tests. Strict
Clippy, format, documentation links and diff checks are recorded in
`target/checked-evidence/g13-generic-propagation-source-verification.json`.
The generic family excludes the four existing real-native/package/standard-CLI/
error-CLI targets. Full repository tests and actual native/platform qualification
were not rerun for this library-only slice.

Changes remain local/unpushed. CLI/package/native-image integration, explicit
standard-library adapters and remaining E2/G13 contract work remain open.
E2/G13 are incomplete; Task Manager is unchanged.

## G13 E2 propagation CLI/package/native qualification (2026-11-16)

The existing `--experimental-generics` source/root-package commands now select
complete-source propagation compilation. Existing locked-package capture,
authority, dependency/module restrictions and parameterless Unit main contract
remain active. Native encoding selects feature word 15 for propagation profiles;
startup decoding repeats bounded complete-source checking and explicit VM execution.
Historical words 1/3/7 retain strict profiles; unknown/partial combinations refuse.
Tests cover downgrade refusal, tampered source, old images and complete round trips.

Added a documented executable propagation example and three command tests covering
source check/run, original question diagnostics, failed-build nonpublication and a
real locked Linux package native build. Its executable ran successfully after
removing source/manifest/lock and with empty PATH, produced no output, rejected
arguments and left no staging directories. This is a Rust host executable embedding
source and VM startup checking, not direct Sovra machine-code lowering.

Validation: 469 generic integration tests across 54 targets, three additional
propagation command/native tests and 17 generic unit tests passed. Strict
all-target/all-feature Clippy, format, documentation links and diff checks passed.
The four existing real-native/package/standard-CLI/error-CLI targets were excluded
from the family run; the new propagation CLI target ran separately including its
real native link. Full repository tests and other-host qualification were not
rerun. Evidence:
`target/checked-evidence/g13-generic-propagation-cli-verification.json`.

Changes remain local/unpushed. Explicit standard-library adapters, remaining
E2/G13 contract work and exact other-host qualification remain open. E2/G13 are
incomplete; Task Manager is unchanged.

## G13 E2 explicit legacy standard-result adapters (2026-11-16)

Added immutable compiler-owned std::InputLine/TextRead/TextWrite/SplitOnce/ParsedInt
schemas in an explicit adapter source profile. A unit test compares every field
against the existing core standard record contract. Qualified construction checks
original tokens, exact nominal identity, field coverage/types and zero type
parameters; the existing std::Error constructor path now shares that validation.
Ordinary source and historical image environments remain unchanged.

Added reusable ordinary Sovra adapter functions in
`src/compiler/v2/standard_result_adapters.svr`, exported as
`STANDARD_RESULT_ADAPTER_SOURCE`. Consumers explicitly include the source; nothing
is implicitly converted or injected. Option conversions preserve absence flags and
empty successes; split preserves both parts. Text adapters retain exact failure
messages with explicit stable codes and absent offsets; successful writes carry
Unit. Existing builtin return types and host authority are unchanged. This slice
adapts provided record values; generic builtin-call bridging remains open.

Experimental CLI compilation now selects the adapter environment. Native feature
word 31 repeats its bounded source checking at startup; words 1/3/7/15 retain their
prior environments and unknown/partial combinations refuse. Runtime payloads
already copy all of src, including the included Sovra adapter source.

Validation: 475 generic integration tests across 55 targets, three additional
command/native tests and 18 generic unit tests passed. A real locked Linux native
adapter consumer ran after removing source/manifest/lock and with empty PATH,
rejected arguments and left no staging directories. Strict all-target/all-feature
Clippy, formatting, documentation links and diff checks passed. The four older
real-native/package/standard-CLI/error-CLI targets were excluded from the family
run; the updated propagation CLI target ran separately including its real link.
Full repository tests, installed payload execution and other-host qualification
were not rerun. Evidence:
`target/checked-evidence/g13-generic-result-adapters-verification.json`.

Changes remain local/unpushed. Existing builtin-call bridging, remaining E2/G13
contract work and other-host qualification remain open. E2/G13 are incomplete;
Task Manager is unchanged.

## G13 E2 host-free standard builtin bridging (2026-11-16)

Added checked std::parse_int/std::split_once calls in an explicit builtin source
profile. Exact qualified names, String arity/types and absent type arguments are
validated symbolically; result types require immutable std::ParsedInt/SplitOnce
schemas. Shared call/argument/type-generation/work quotas apply across all bodies.
Concrete rechecking verifies argument types and nominal identities. IR validates
standard field layouts and typed argument stacks independently. Builtin facts do
not create fictitious Sovra call-graph instances.

The VM reuses the existing strict decimal parser and first-delimiter semantics.
Scanning, copied strings, scalar/result nodes and nominal labels consume shared
instruction/work/materialization/control policy. String allocation follows
admission. Split conservatively admits checked `(input+1)*(delimiter+1)` byte-work
before searching; checkpoints surround scans/copies. Errors retain original call
ranges and do not fall back to legacy/host execution.

Experimental CLI now selects the builtin profile; native feature word 63 repeats
bounded startup checking. Historical words 1/3/7/15/31 retain previous environments.
The updated explicit adapter consumer executes actual parsing/splitting and ?.
No host I/O, filesystem, console, process or network operation is enabled.

Validation: 483 generic integration tests across 56 targets, three additional
command/native tests and 19 generic unit tests passed. A real locked Linux native
consumer ran with source/manifest/lock removed and empty PATH, rejected arguments
and left no staging directories. Tests cover decimal grammar/overflow parity,
Unicode/empty/absent/first splits, generic adapter/question composition, invalid
unused calls, old-profile downgrade refusal, exact shared budgets, conservative
scan refusal and corrupted IR argument/result checks. Strict all-target/all-feature
Clippy, format, documentation links and diff checks passed. The four older native/
package/standard-CLI/error-CLI targets were excluded from the family; the propagation
CLI target ran separately with a real link. Full repository tests, installed payload
execution and other-host qualification were not rerun. Evidence:
`target/checked-evidence/g13-generic-builtin-calls-verification.json`.

Changes remain local/unpushed. Other builtin bridging, remaining E2/G13 contract
work and other-host qualification remain open. E2/G13 are incomplete; Task Manager
is unchanged.

## G13 E2 checked String standard calls (2026-11-16)

Added explicit String utility source compilation and experimental command support
for std::len/lines_unique/escape_terminal. Byte length retains existing UTF-8 byte
semantics; uniqueness preserves exact LF/terminal-line/CR behavior; terminal
escaping reuses the existing uppercase control formatter. String arguments and
primitive results are independently checked symbolically, concretely and in IR.
Shared call/argument quotas apply even in unused functions.

The VM admits line scanning/comparison work and borrowed ordered-set entries
under cumulative node/work/control limits. Temporary nodes are not refunded.
Escaping computes exact output bytes and admits work/node/text allowances before
formatting. Byte-length conversion is checked. Host I/O remains disabled.
Native feature 127 preserves this environment at startup; older words and source
APIs retain their previous environments.

Validation covers Unicode byte lengths, exact line cases, controls/backslashes,
empty values, generic composition, old-profile refusal, exact budgets and
corrupted primitive result/return layouts. The generic family passed 489 tests
across 57 targets; generic unit checks passed 20 tests. Three command/native tests, strict all-target/all-feature Clippy, formatting,
documentation links and diff checks passed. The locked Linux native consumer ran
with source/manifest/lock removed and empty PATH. Evidence:
`target/checked-evidence/g13-generic-string-builtins-verification.json`.
An initial concurrent unit/native attempt exhausted workspace disk; eight generated
passing-test executables were removed, preserving source and evidence logs, and
affected checks were rerun sequentially. The four older real-native/package/
standard-CLI/error-CLI targets were excluded from the family; the updated propagation
CLI target runs separately with a real locked Linux native consumer. Full repository,
installed-payload and other-host qualification were not rerun.

Changes remain local/unpushed. Polymorphic to_string, array/host builtin bridging
and remaining E2/G13 requirements remain open. E2/G13 are incomplete; Task Manager
is unchanged.

## G13 E2 polymorphic display and array length (2026-11-16)

Added explicit value builtin compilation and experimental command support for
std::to_string and std::array_len. Display accepts any checked value, including an
opaque generic parameter; length requires a real array, including [T]. Symbolic,
concrete and typed IR checks preserve these contracts. Primitive output types,
call/argument quotas and checked Int length conversion remain explicit.

Added two-pass iterative formatting over flat owned values. The first pass admits
traversal work and computes exact output bytes. Output and conservative 4*N+1
pending-task storage are admitted before emission allocation. The second pass
uses shared work/control checks and verifies the preflight size. Primitive/array
and versioned nominal display conventions are preserved; record fields use checked
declaration slots. Formatting is not serialization or terminal escaping. A 200-node
runtime recursive record chain verifies that formatting does not recurse through
user value depth. Temporary allowances are cumulative and not refunded.

Native feature 255 retains this profile at bounded startup checking; older words
and source APIs retain their previous environments. A real locked Linux native
consumer executed array length and display after project files were removed and
with empty PATH. Host I/O and array append/concat/slice remain gated.

Validation: 496 generic integration tests across 58 targets, three additional
command/native tests and 21 generic unit tests passed. Exact shared limits,
compound/primitive/enum/record display, generic arrays, old-profile downgrade and
corrupted IR operand/result contracts are covered. Strict checks and source/log
hashes are recorded in
`target/checked-evidence/g13-generic-value-builtins-verification.json`.
Unused generated executable artifacts were removed before qualification to retain
workspace disk headroom; source and evidence logs were preserved. The four older
real-native/package/standard-CLI/error-CLI targets were excluded from the family;
the propagation CLI target ran separately with a real link. Full repository,
installed-payload and other-host qualification were not rerun.

Changes remain local/unpushed. Append/concat/slice, host builtin bridging and
remaining E2/G13 contract requirements remain open. E2/G13 are incomplete;
Task Manager is unchanged.

## G13 E2 array growth and slicing (2026-11-16)

Added explicit array source compilation and experimental commands for
std::array_append/array_concat/array_slice. The typed first array determines the
result; dependent argument contexts retain generic/nominal identities. Symbolic
checking, concrete rechecking and typed IR independently validate types. Append/
concat support existing Int-to-Float widening through structural array layers,
with explicit right conversion layouts in IR. Narrowing and nominal type-argument
conversion refuse. Slices preserve half-open Int bounds, including empty edges.

The VM performs bounded flat snapshot conversion and whole-result node/text plus
temporary-slot preflight before result allocation. All selected children are owned
snapshots; later source mutations do not alter results. Conversion plans and copies
share existing node/text/work/control budgets without refunds. Growth reuses the
core maximum array length; invalid bounds retain original call spans.

Native feature 511 repeats bounded startup checking; older feature words and APIs
retain previous environments. The locked Linux native consumer executed all three
operations and numeric widening after removing project inputs and with empty PATH.
Arguments were refused and staging was cleaned. No host I/O was added.

Validation: 504 generic integration tests across 59 targets, three additional
command/native tests and 22 generic unit tests passed. Coverage includes nested
numeric widening and empty arrays, generic nominal elements, owned snapshots,
negative/reversed/extreme bounds, exact work/node/text/instruction limits,
conversion-target/operand corruption and native downgrade refusal. Strict
all-target/all-feature Clippy, format, documentation links and diff checks passed.
Generated test executables were released as needed for disk headroom; source and
passing logs were retained. The four older native/package/standard-CLI/error-CLI
targets were excluded from the family; propagation CLI ran separately with its
real native link. Full repository, installed-payload and other-host qualification
were not rerun. Evidence:
`target/checked-evidence/g13-generic-array-builtins-verification.json`.

Changes remain local/unpushed. Remaining E2 integration criteria, host-service
boundaries and remaining G13 contract work stay open. E2/G13 are incomplete;
Task Manager is unchanged.

## G13 E2 explicit generic editor integration (2026-11-16)

Added restricted user setting sovra.experimentalGenerics and explicit LSP
initialization selection, mutually exclusive with experimentalV2. Generic buffers
use check --experimental-generics --format json without unsupported symbols.
Compiler checking preserves original UTF-16 editor ranges and existing bounded
snapshot/job/generation behavior; no source runs during diagnostics. Generic
workspace buffers and task targets remain standalone, even under broken manifests.
Capabilities correctly disable generic navigation/formatting; keyword suggestions
remain static. Unsupported IR/JS tasks launch no compiler. Check/Run save the
selected source and pass the correct generic flag under existing trust checks.

Real editor testing exposed the missing contributed sovra task-type declaration;
it is now declared. Generic unsupported-task notifications return without waiting
for UI dismissal. The optional host harness accepts a cached executable and adds
a generic fixture, preserving existing host modes. Product task manager code is
unchanged.

Validation: seven compiler/LSP/symbol/VSIX-admission regression scripts passed,
including generic, legacy, v2, package and navigation cases. Actual cached VS Code
1.106.0 Linux acceptance passed for both the new generic workflow and existing v2
workflow. The generic fixture verifies unsaved Unicode diagnostics, source saving,
Check/Run process arguments/status under an invalid manifest, unavailable
format/navigation and IR/JS nonlaunch. JS syntax, documentation links and diff
checks passed. Default sandbox denied Node subprocess creation (also affecting the
existing baseline); local integration tests were rerun with subprocess permissions.
No Rust behavior changed, so compiler/native family suites were not rerun. Packaged
VSIX installation, other-host execution and generic package overlays are not
qualified by this slice. Evidence:
`target/checked-evidence/g13-generic-ide-verification.json`.

Updated the E2 checklist summary to reflect implemented errors/propagation rather
than historical syntax-only status. Changes remain local/unpushed. Dependency/
module linking, JavaScript integration, generic navigation/formatting, package
editor overlays and remaining E2/G13 requirements stay open. E2/G13 are incomplete;
Task Manager is unchanged.

## G13 E2 checked generic root symbols (2026-11-16)

Added generic_source_symbols over sealed complete original source, with independent
count/string/JSON/work limits. Functions, records, enums and aliases retain checked
whole/name spans, kinds and source headers; injected standard definitions and all
unprojected references are omitted. Names are verified against their original
source slices. Header scanning, full declaration provenance comparisons and escaped
JSON emission are admitted before work/allocation. Optional quota/provenance refusal
returns only an unavailable empty envelope, preserving successful compilation.

Standalone check --experimental-generics --format json --symbols now emits this
evidence; duplicate, human-only, package, Run and Build combinations refuse. Failed
compilation publishes no symbols. Generic editor mode requests the facts and enables
root outlines and hover at declaration names. Go to Definition and call/type/local
reference navigation remain unavailable. Invalid/unavailable snapshots clear facts;
formatting and package-overlay gates remain unchanged. No native feature changed.

Validation: 510 generic integration tests across 60 targets and 22 generic unit
tests passed. Eight compiler/LSP/symbol/VSIX-admission regression scripts passed,
including fresh generic JSON and optional-unavailability checks. Actual cached
VS Code 1.106.0 Linux acceptance passed with declaration outlines/hover, unsaved
Unicode ranges, continued Check/Run and reference/format refusal. Strict Clippy,
Rust formatting, JavaScript syntax, documentation links and diff checks passed.
Full family rerun followed the provenance-work admission regression. Generated
executables were released for disk headroom while preserving source/logs. The four
older native/package/standard-CLI/error-CLI targets and real propagation native
link were excluded; native execution, packaged VSIX installation and other-host
qualification were not rerun. Node integration tests used local subprocess
permissions as required by this environment. Evidence:
`target/checked-evidence/g13-generic-symbols-verification.json`.

Changes remain local/unpushed. Checked call/type/local reference projection,
generic formatting, package editor overlays, dependency/module/JavaScript linking
and remaining E2/G13 requirements stay open. E2/G13 are incomplete; Task Manager
is unchanged.

## G13 E2 checked direct call navigation (2026-11-16)

Symbolic call facts now retain the exact original callee identifier token after
resolution, with grouping/token validation under shared body work. Optional source
symbol projection uses checked caller/callee identities and owner-validated source
function mappings to emit definition indices. It visits original symbolic bodies,
including unused/recursive calls, once rather than duplicating specialization
instances. Type/function name collisions, comments/strings and value shadowing
cannot substitute a target. Independent max_references plus shared work/JSON caps
remain fail closed for the complete optional batch.

Generic editor mode enables Go to Definition and declared-signature hover at
these direct calls. Root outlines/hover and Check/Run are preserved. Local/type-use
references, generic formatting and package overlays remain unavailable. Native
format and runtime instruction behavior are unchanged. An existing complete Call
pattern test was updated to verify the new retained span instead of ignoring it.

Validation: 515 generic integration tests across 61 targets and 22 generic unit
tests passed. Eight compiler/LSP/symbol/VSIX-admission regression scripts passed;
actual cached VS Code 1.106.0 Linux acceptance verified call definition/hover,
continued declaration outlines/Check/Run and unsupported formatting refusal.
Coverage includes exact generic/plain/grouped/recursive/unused call spans, source
sites shared by multiple specializations, type/function collisions, shadowing,
non-code text, reference quotas and UTF-16 ranges after Unicode. Strict all-target/
all-feature Clippy, formatting, JS syntax, documentation links and diff checks
passed. Generated executables were released for disk headroom with logs/source
preserved. Older native/package/standard-CLI/error-CLI and real propagation native
link targets were excluded; native execution, packaged VSIX installation and
other-host qualification were not rerun. Node tests used local subprocess
permissions. Evidence:
`target/checked-evidence/g13-generic-call-navigation-verification.json`.

Changes remain local/unpushed. Local/type-use reference projection, generic
formatting, package overlays, dependency/module/JavaScript integration and
remaining E2/G13 requirements remain open. E2/G13 are incomplete; Task Manager
is unchanged.

### 2026-11-16 — Generic local binding navigation

Retain bounded checked read/write binding identities and project original parameter, local and match-payload definitions for optional generic editor navigation. Hover reports role/name; inferred type display remains open. Task Manager unchanged.

### 2026-11-16 — Checked generic local type hover

Parameter/local/match-payload hover now renders retained symbolic types, arrays and ordered nominal arguments, transparently expanding aliases. Shared work/string/task limits refuse the full optional evidence envelope on exhaustion. Execution and Task Manager behavior unchanged.

Validation: 520 generic integration tests across 61 targets, 22 generic unit tests, eight compiler/editor Node regression scripts, real cached Linux VS Code 1.106.0, strict all-target/all-feature Clippy, formatting and documentation links passed. Native execution, packaged VSIX installation and other hosts were not rerun. Local evidence: `target/checked-evidence/g13-generic-type-hover-verification.json`.

### 2026-11-16 — Generic function-header type navigation

Optional generic symbols now link checked parameter/return annotation names to user records, enums and aliases, preserving written alias and type/function namespace identities. Shared reference/work/byte limits discard incomplete evidence. Broader type contexts remain open. Runtime and Task Manager unchanged.

Validation: 522 generic integration tests across 61 targets, 22 generic unit tests, eight compiler/editor Node regression scripts, actual Linux VS Code 1.106.0, strict all-target/all-feature Clippy, formatting, documentation links and diff checks passed. Native execution, packaged VSIX installation and other hosts were not rerun. Local evidence: `target/checked-evidence/g13-generic-type-navigation-verification.json`.

### 2026-11-16 — Generic source/package test command

`svr test --experimental-generics [--locked] [--format human|json]` now runs nongeneric parameterless Unit `test_` roots without invoking main. Every selected specialization is checked before any run, suites have finite count/source allowances, runtime failures continue with fresh VM state, and package capture/lock failures use empty test reports. Dependency/module linking remains open. No editor polish or Task Manager changes.

Validation: 546 integration tests across 63 generic/package targets, 22 generic unit tests, eight compiler/editor regression scripts, independent source CLI report consumption, strict all-target/all-feature Clippy, formatting and documentation/diff checks passed. The package regression built and executed its native output after removing input sources. Real VS Code, other hosts, full-repository tests and packaged VSIX installation were not rerun. Evidence: `target/checked-evidence/g13-generic-testing-verification.json`. Changes remain local.

### 2026-11-16 — Versioned linker input capture

Add immutable syntax-independent graph capture across registered modules and local dependencies, preserving canonical package ownership, original per-file bytes and exact manifests. Reduced source count/aggregate/per-file quotas retain guarded read safeguards. Captured graph locks reuse the strict existing schema and match parsed-source locks. Generic import linking and CLI enablement remain open; capture/lock success does not authorize execution. No editor or Task Manager changes.

Validation: 55 affected package/generic integration tests across seven targets, 41 package unit tests (including guarded-source regressions), strict all-target/all-feature Clippy, formatting and documentation/diff checks passed. Existing generic package dependency/module refusals remain tested. Native build, the full generic/repository suites, editor hosts and other platforms were not rerun for this input-only API slice. Evidence: `target/checked-evidence/g13-package-graph-capture-verification.json`.

### 2026-11-16 — Generic package declaration ownership and import visibility

Add table-owned source/declaration identities over captured graph bytes, original module/root declaration spans, duplicate namespace refusal and direct dependency module imports scoped to the declaring file. Explicit lookup preserves private/export boundaries and refuses foreign table IDs. Cumulative syntax/import quotas apply across files. This is declaration/visibility metadata, not semantic checking or executable linking; CLI dependencies/modules remain refused. No editor or Task Manager changes.

Validation: 62 affected generic/package integration tests across eight targets, 41 package unit tests, 22 generic unit tests, strict all-target/all-feature Clippy, formatting and documentation/diff checks passed. Coverage includes canonical owners with matching display names, separate namespaces, foreign table IDs, file-scoped imports, private/export boundaries, original Unicode/CRLF spans and exact cumulative declaration/import admission. Native output, full-repository/generic integration suites, editor hosts and other platforms were not rerun for this declaration-only API. Evidence: `target/checked-evidence/g13-generic-package-bindings-verification.json`.

### 2026-11-16 — Semantic generic package types and signatures

Add package-aware lookup to the existing generic registry and reuse transparent alias, declaration and signature checking across captured source scopes. Same-spelled nominal/function declarations retain distinct owners, aliases use definition imports, and private/unimported types or invalid arity/Key bounds refuse. Semantic admission is cumulative across the graph. All flat body profiles reject package-scoped signatures until executable contexts are linked. CLI dependencies/modules and native feature contracts remain unchanged. No editor or Task Manager work.

Validation: 561 generic/package integration tests across 65 targets passed sequentially, including source-removal native package execution; 22 generic and 41 package unit tests, eight compiler/editor Node scripts, strict all-target/all-feature Clippy, formatting and documentation/diff checks passed. The first parallel-build-style family invocation exhausted workspace disk while linking; only rebuildable test executables were removed and final per-target compilation/execution completed successfully. No source or prior verification records were removed. Real editor hosts, other platforms, full-repository tests and packaged VSIX installation were not rerun. Evidence: `target/checked-evidence/g13-generic-package-types-verification.json`.

### 2026-11-16 — Source-aware generic package bodies and calls

Add an explicit package body profile that binds qualified/unqualified calls and nominal constructors/patterns through per-source visibility and canonical IDs. Every original body is checked under shared limits, with source-owned diagnostics; flat body profiles remain gated. Existing explicit specialization/IR/VM stages execute imported generic calls, transitive helpers, remote records, enums/matches and standard propagation in tests. CLI dependency/module enablement, selected-root compilation and package native-image integration remain open. No editor or Task Manager work.

Validation: 569 generic/package integration tests across 66 targets passed sequentially, including the existing single-entry locked package native executable after removing inputs. The eight new package-body tests explicitly execute cross-package generic calls, transitive helpers, remote records/enums and propagation through checked Rust stages; callee identities are independently compared with source visibility lookup. Another targeted run verified the final strengthened assertions. Also passed: 22 generic unit tests, 41 package unit tests, eight compiler/editor Node scripts, strict all-target/all-feature Clippy, formatting and documentation/diff checks. New multi-file native execution, real editor hosts, other platforms, full-repository tests and packaged VSIX installation were not claimed. Evidence: `target/checked-evidence/g13-generic-package-bodies-verification.json`.

### 2026-11-16 — Owned generic package compilation and CLI graph consumers

Add selected-root compilation over retained source/type/body proofs through bounded specialization, concrete checking, layouts and IR, with original-file runtime diagnostics. Generic package Check/Run and Lock now consume registered local dependency/module graphs and verify locks against the same captured bytes before compilation. Source mutation/removal does not alter compiled execution. Multi-file Test/native Build remain explicit refusals without output side effects; single-entry paths/native feature words remain unchanged. No editor or Task Manager work.

Validation: 577 generic/package integration tests across 67 targets passed sequentially, including the existing single-entry locked native executable after input removal. The final selected-root target passed all eight API/CLI tests, covering snapshot execution after deletion, dependency-file Unicode runtime locations, public range rejection, locked graph priority and explicit multi-file Test/Build gates. Also passed: 22 generic unit tests, 41 package unit tests, eight compiler/editor Node scripts, independent consumption of the runnable generic example from an unrelated temporary cwd, strict all-target/all-feature Clippy, formatting and documentation/diff checks. New multi-file native execution, real editor hosts, other platforms and full-repository tests were not claimed. Evidence: `target/checked-evidence/g13-generic-package-compilation-verification.json`.

### 2026-11-16 — Shared-snapshot generic package test suites

Generic package Test now consumes registered module/dependency graphs after lock verification, discovers only source-order root-entry Unit `test_` functions, and preflights every selected specialization before execution. Replay shares immutable frontend/body proofs with bounded two-pass instance reservations and fresh VM state/policy; runtime outcomes retain original dependency-file locations. Dependency/module test functions and main are not auto-invoked. Standalone source suites remain separate; multi-file native Build remains gated. Runnable package example includes two consumer tests. No editor or Task Manager work.

Validation: 585 generic/package integration tests across 68 targets passed sequentially, including the existing single-entry locked native executable after source removal. The final eight package-suite tests verify all-root preflight, exact count/two-pass instance admission, fresh per-test instruction allowance, immutable execution after source deletion, root-only discovery, unused dependency rejection and locked report priority. Another targeted run covered the final strengthened runtime assertions. Also passed: 22 generic and 41 package unit tests, eight compiler/editor Node scripts, independent consumption of the two-test published example from an unrelated cwd, strict all-target/all-feature Clippy, formatting and documentation/diff checks. New multi-file native execution, real editor hosts, other platforms and full-repository tests were not claimed. Evidence: `target/checked-evidence/g13-generic-package-testing-verification.json`.

### 2026-11-16 — Source-backed generic package native builds

Add a distinct SVRGP version-one source/topology image with strict structural/resource admission and full in-memory semantic rechecking. Embedded package inputs carry logical locations and cannot yield guarded filesystem capture authority. Locked generic native Build now embeds registered graphs; runners reject arguments and retain finite host-free policy without reading original projects. Source-only/single-entry builds retain the old SVRG2 image contract. A native generic record/propagation consumer runs after project deletion with no usable PATH and ignores conflicting logical-path files. Existing builder publication/cleanup is reused. No editor or Task Manager changes.

Validation: 596 generic/package integration tests across 70 targets passed sequentially, including old single-entry native output and a locked registered-graph native consumer. A final ten-test codec run additionally includes byte-corruption panic checks (the family run included the earlier nine codec cases). The graph executable ran after deleting its project, from another cwd with empty environment and nonexistent PATH; conflicting logical-path files were ignored and arguments refused. Also passed: 22 generic unit tests, 41 package unit tests, eight compiler/editor Node scripts, strict all-target/all-feature Clippy, formatting and documentation/diff checks. Other-host runtime/native execution, real editor hosts and full-repository/release qualification were not claimed. Evidence: `target/checked-evidence/g13-generic-package-native-verification.json`.

2026-11-18 membership checkpoint: the explicit collection package profile now
checks and executes `std::map_contains` and `std::set_contains` with exact key
types, primitive Bool results and shared metered key searches. See
[collection operations](reference/generic-collection-operations-v2.md).
Value lookup/Option ownership, removal, iteration, formatting and CLI/native
qualification remain open; C1/G13 are incomplete.

2026-11-18 typed lookup checkpoint: the explicit collection package profile now
checks and executes `std::map_get` and `std::set_get`, deriving sealed standard
Option result types from checked payload ownership. Missing keys produce real
None values; present values copy complete independent snapshots. The whole
wrapper/payload node and text cost is admitted before output copying. See
[typed collection lookup](reference/generic-collection-lookup-v2.md).
Removal, iteration, formatting and CLI/native qualification remain open;
C1/G13 are incomplete.

2026-11-19 typed removal checkpoint: the explicit collection package profile now
checks and executes `std::map_remove` and `std::set_remove`, returning Some(updated
collection) on a hit and None on a miss. Surviving entries keep their order and
full ownership; remove/reinsert appends. Whole Option/container/descendant node
and text costs are admitted before copying. See
[typed collection removal](reference/generic-collection-removal-v2.md).
Source iteration, formatting and CLI/native qualification remain open;
C1/G13 are incomplete.

2026-11-19 iteration snapshot checkpoint: the explicit collection package profile
now checks and executes `std::map_keys`, `std::map_values` and `std::set_values`,
returning exact typed insertion-order arrays with independent complete copies.
Generated array proofs and whole-result node/text/copy work remain bounded; see
[collection iteration snapshots](reference/generic-collection-iteration-v2.md).
Map entry-pair snapshots, formatting, CLI/native admission and consolidated
backend/host/resource qualification remain open; C1/G13 are incomplete.

2026-11-19 public entry snapshot checkpoint: the explicit collection package
profile now checks and executes `std::map_entries` as insertion-order arrays of
sealed `std::MapEntry<K,V>` records with public key/value fields. Actual record
wrappers and all descendant/label copies are admitted together; typed ownership,
Key bounds and source/default-profile/native gates remain explicit. See
[public map entries](reference/generic-collection-entries-v2.md).
Collection formatting, CLI/native admission and consolidated backend/host/resource
qualification remain open; C1/G13 are incomplete.

2026-11-19 collection display checkpoint: explicit collection package execution
now formats maps/sets and nested values in insertion order with checked private
entry ownership and exact two-pass output sizing. Existing temporary-task/node,
text, work and cooperative controls remain active; raw String/scalar and public
record display conventions remain unchanged. See
[collection display](reference/generic-collection-display-v2.md).
CLI/native admission and consolidated backend/host/resource qualification remain
open; C1/G13 are incomplete.

2026-11-19 collection image checkpoint: separate explicit encoding/decoding and
execution APIs now admit exact package feature word 1023, rechecking all embedded
collection source with finite compiler/VM policies and memory-only ownership.
Word 511 and the ordinary compiler/encoder/decoder remain strict; feature flips,
source errors and resource refusal never select a fallback. See
[collection package images](reference/generic-collection-native-images-v2.md).
Installed CLI/native backend/runtime dispatch and generated-executable launch
qualification remain open, along with consolidated backend/host/resource gates;
C1/G13 are incomplete.

2026-11-19 collection command/launch checkpoint: `--experimental-generics
--experimental-collections` now opts package Check/Run/Test/native Build into
collection semantics and exact word-1023 runner dispatch. Collection suites retain
all-root preflight and finite fresh per-test VM policies. Single-entry packages
use the new package profile; default and word-511 paths remain unchanged. See
[collection CLI/native workflow](reference/generic-collection-cli-v2.md).
Linux collection launch, 71 generic integration targets, all 600 library tests
and eight IDE scripts pass. Byte-key/additional-host integration and
E2/D1/H1/H2/Q1 completion remain open. G13 is incomplete.

2026-11-19 D1 byte-runtime checkpoint: explicit Rust checked Byte/immutable Bytes
APIs now provide typed scalar conversion, complete buffer/array snapshots,
index/slice/concat, strict lowercase-hex/standard-base64/UTF-8 codecs and original
input offsets. Packed physical bytes retain one logical Byte node each; whole
outputs and finite helper work/cooperative controls are admitted explicitly. See
[byte runtime foundation](reference/runtime-bytes-v2.md).
Source type/layout/IR/VM and Result-wrapper integration, Byte keys, CLI/native
admission and JSON remain open; this does not complete D1 or G13.

2026-11-19 compiler data-type checkpoint: the explicit data package semantic API
now registers sealed zero-argument std::Byte/std::Bytes headers, checks Byte Key
bounds through aliases/calls/concrete forwarding and preserves exact primitive,
buffer, phantom and imported ownership. Empty parameter scopes are explicitly
validated against registered headers. See
[compiler data annotations](reference/generic-data-types-v2.md).
Default/collection-only APIs still reject data annotations; actual data layouts
explicitly refuse. Source operations, owned Result costs, runtime Byte keys,
CLI/native data admission and JSON remain open; D1/G13 are incomplete.

2026-11-19 data layout checkpoint: the explicit data layout planner now publishes
closed Byte/Bytes metadata with exact declaration identities, a sealed Byte edge
inside Bytes, canonical alias interning and bounded recursive/phantom collection
graphs. Existing construction and IR paths reject data-bearing tables independently;
Byte storage plans refuse instead of selecting Int keys. See
[checked data layout graphs](reference/generic-data-layouts-v2.md).
Checked byte operations, owned Result/error admission, runtime Byte keys, CLI/native
data profiles and JSON remain open; D1/G13 are incomplete.


2026-11-24 G14 chunked decoding foundation: added the experimental incremental
Rust `HttpChunkedDecoder`, reviewing RFC 9112 sections 7.1–7.1.3. Per-byte state
tracks strict CRLF, checked hexadecimal sizes, binary data, bounded extensions
and the terminal empty trailer line. Body publication requires consuming
completion; errors and trailing bytes permanently revoke it. Aggregate wire,
body, line, chunk-count and logical work limits persist across feeds. Nine
focused tests cover fragmentation, truncation, grammar, mutation and exact limits;
existing HTTP framing/exchange regressions remain strict. Nonempty trailers
refuse. This is a Rust decoder foundation, not CLI/native chunked admission.
Next: checked head/socket integration and independent client acceptance under
existing deadlines before enabling transfer coding in actual Sovra servers.
See [contract and scope](reference/http-chunked-v4.md).
Validation for this checkpoint: 638 Rust tests, strict Clippy, Rust 1.74.0,
Windows GNU all-target compilation, formatting and documentation links pass.
CLI/native HTTP acceptance was not rerun for this isolated Rust helper.


2026-11-24 G14 chunked socket integration: refactored the existing parser to share
internal checked head framing while preserving the public borrowed fixed-length
API. Socket receive parses the head once and incrementally decodes exactly one
chunked coding; head work passes its remaining budget to the decoder. Decoded
bytes/extension lines inherit HTTP limits, and the existing aggregate deadline,
I/O count, cancellation and owned cleanup span all input and output. Original
header metadata stays separate from decoded body content. Five additional socket
tests cover binary one-byte reads/extensions, framing/coding/trailer refusals,
truncation, shared work/body/line limits, slow input, cancellation and I/O refusal.
The six-request Sovra example and independent Python CLI/native client now cover
fixed/chunked Unicode JSON with splits inside UTF-8; native startup still removes
project files and Node/PATH. Nonempty trailers and remaining HTTP/production
gates remain open. Next: trailer policy/handling and broader protocol qualification
under the [G14 contract](design/G14_COMPLETION_CONTRACT.md).

Latest chunked serving validation: 671 Rust tests pass (600 library and 71
HTTP/network/v3-host integration tests), including independent CLI/native
fixed-length and chunked Unicode JSON clients. Four Node security/language/
example/documentation checks, strict Clippy, exact Rust 1.74.0, Windows GNU
all-target compilation and formatting pass. Windows runtime and full HTTP
conformance remain unqualified. Local evidence:
`target/checked-evidence/g14-http-chunked-serving/verification.json`.


2026-11-24 G14 validated-discard trailers: reviewed RFC 9112 section 7.1.2 and
RFC 9110 section 6.5.1, then added explicit bounded trailer admission while
preserving the Rust decoder's original empty-only constructor. Socket hosts opt
into validating/discarding fields without merging request headers or exposing
integrity metadata. Trailer declarations and actual lines reject malformed or
known security-sensitive names. Inherited section/line/count limits and shared
wire/work/deadline/I/O budgets span all feeds; claimed failures close owners.
Six decoder and four socket cases cover splits, truncation, mutation, limits,
non-merging, refusal, cancellation and slow progress. Independent Python clients
exercise declared trailers through CLI/native Sovra JSON handlers alongside
fixed/chunked requests. Next: broader HTTP protocol and production authorization
qualification; trailer retention/integrity requires a separate explicit contract.
See [implemented scope](reference/http-trailers-v4.md).

Validation: 681 unique Rust tests pass (600 library and 81 HTTP/network/v3-host
integration tests), including independent CLI/native declared-trailer clients
and 18 socket exchange tests. Four Node security/language/catalog/documentation
checks, strict Clippy, exact Rust 1.74.0, Windows GNU all-target compilation and
formatting pass. Windows runtime/full HTTP/production qualification remain open.
Local evidence: `target/checked-evidence/g14-http-trailers/verification.json`.


2026-11-24 G14 expectation handling: reviewed RFC 9110 section 10.1.1 and added
one exact case-insensitive 100-continue expectation to the owned socket host.
Checked head/framing admission precedes a fixed interim packet; fully buffered
or empty frames omit it. Unknown expectations receive early bounded 417 and
close without awaiting a body. Interim writes honor response output/head/line/
work bounds and existing aggregate I/O/deadline/cancellation controls. The public
borrowed fixed-length parser and source final-response operation retain their
contracts. Six socket tests cover fixed/chunked handshake, omission, early
refusal, output limits, cancellation/I/O exhaustion and timeout. Sovra now
recovers ordinary per-connection receive errors in its bounded example. Actual
CLI/native clients wait for 100 before body transfer and exercise 417 without
sending content, then verify subsequent routes. Next: Host/origin authorization
and remaining protocol/production qualification under the G14 contract.

Validation: 687 unique Rust tests pass (600 library and 87 HTTP/network/v3-host
integration tests), including 24 socket exchange tests and independent CLI/native
100-continue/early-417 clients. Four Node security/language/catalog/documentation
checks, strict Clippy, exact Rust 1.74.0, Windows GNU all-target compilation and
formatting pass. This is targeted Linux G14 evidence; Windows runtime, full HTTP
conformance and production qualification remain open. Local evidence:
`target/checked-evidence/g14-http-expect/verification.json`.


2026-11-24 G14 explicit HTTP access: added immutable Rust and optional external
`http_access` policies with required Host/Origin lists and missing-Origin Bool.
Bounded exact matching, duplicate/malformed grants and duplicate Origin refusal
run before Continue/body/handler publication. Admission precharges shared HTTP
work; denial closes the claimed owner with best-effort 403. Raw grants and
policies without access configuration preserve existing behavior. Six focused
policy/socket tests cover grammar, limits, matching, absence, timing and work.
The eleven-connection example enables access and independent CLI/native clients
withhold bodies for denied Host/Origin cases, then verify continued service.
This does not implement authentication, CORS response headers or complete CSRF
protection. Next: application authentication/deployment and broader G14 protocol/
production qualification. See [access contract](reference/http-access-v4.md).

Validation: 693 unique Rust tests pass (600 library and 93 HTTP/network/v3-host
integration tests), including six access-policy tests and independent CLI/native
403 clients withholding request bodies. Four Node security/language/catalog/
documentation checks, strict Clippy, exact Rust 1.74.0, Windows GNU all-target
compilation and formatting pass. This targeted Linux G14 checkpoint does not
establish Windows runtime, complete HTTP conformance or production readiness.
Local evidence: `target/checked-evidence/g14-http-access/verification.json`.


2026-11-24 G14 exact request permissions: extended explicit HTTP access policy
with paired optional method and raw-target lists. Lists are independent exact
allowlists, bounded to 16 unique entries (methods 32 bytes, targets 256 bytes).
No URL decoding, normalization, wildcard/prefix or method-case folding occurs.
Empty lists deny all; incomplete/malformed configuration refuses. Comparison
work precharges the same head/access/chunk/trailer budget, and denial closes
with bounded 403 before Continue/body/handler processing. Four additional tests
cover policy grammar/limits, case/escape/query variants, empty denial and shared
work. The thirteen-connection example enables the restrictions and independent
CLI/native clients withhold bodies for denied method/query requests, then verify
continued service. Next: application authentication and broader protocol/
deployment qualification. See [request permission scope](reference/http-access-v4.md).

Latest request-permission validation: 697 unique Rust tests pass (600 library
and 97 HTTP/network/v3-host integration tests), including ten access-policy
tests and independent CLI/native clients withholding bodies for denied methods/
query targets. Four Node security/language/catalog/documentation checks, strict
Clippy, exact Rust 1.74.0, Windows GNU all-target compilation and formatting pass.
This is targeted Linux G14 evidence; client authentication, full HTTP conformance,
production and Windows runtime qualification remain open. Local evidence:
`target/checked-evidence/g14-http-request-access/verification.json`.


2026-11-24 G14 repeatable qualification: added `scripts/qualify-g14.py`, unique
UTC evidence directories, source/toolchain/CLI identities, per-stage progress
reports, command timeout/interrupt cleanup and fail-closed Rust target coverage.
Eight Python regressions cover failed/missing commands, timeout, source drift,
new inputs and silent skips. Separate Linux x86_64/ARM64 CI jobs retain evidence
even on failure. Reconciled redundant G14 parent checklist items with completed
restricted loopback behavior; authentication, complete HTTP, production and
additional-platform qualification remain open. Validation uses the runner and
its failure regressions; exact current results are retained in each report.
See [qualification scope](G14_QUALIFICATION.md).


2026-11-24 G14 qualification source capture: regressions reproduced acceptance
of linked source and initial missing-input errors without a persisted report.
Capture now uses Linux no-follow directory/file descriptors, regular-file
admission, nonblocking opens and bounded manifest/file/aggregate bytes. Descriptor
metadata and guarded path reopen checks reject read-time mutation/replacement.
Qualification persists unsuccessful reports before initial fingerprinting.
Eighteen Python tests exercise links/parent links, missing/FIFO/directory inputs,
absent Git metadata, mutation/replacement, limits and previous runner failure
paths. Existing runtime and protocol behavior is unchanged. Re-run the complete
frozen-source qualifier to retain integrated positive-path evidence; production
authentication and full HTTP qualification remain open.


2026-11-24 G14 trusted Bearer-verifier boundary: added a Send/Sync Rust embedding
interface with bounded checked credential context, validated public principals,
fixed 401/403/503 decisions and opaque debug formatting. Installation requires
HTTP access policy and no live sockets. Verification runs before body/Continue
with shared framework work and cancellation/deadline checkpoints before/after
the trusted callback. Successful descriptions omit Authorization and publish a
separate principal field; failures never publish an HTTP owner. Eight tests
exercise malformed credentials, provider outcomes, redaction, real Sovra source,
verified Continue, policy/work ordering and post-provider controls/cleanup.
Boxed optional access policy keeps host size bounded and preserves its public
API. The G14 qualifier now includes this target. CLI/native credential backends,
secure transport, reviewed cryptography/storage and identity permissions remain
open; no credential scheme or secrets are embedded.
See [authentication boundary scope](reference/http-authentication-v4.md).


2026-11-24 G14 authentication audience context: extended the trusted borrowed
verifier request with exact admitted Host/Origin getters and a non-exhaustive
actual-transport enum, currently LoopbackPlaintext. Forwarded/Referer metadata
never supplies authority/origin or promotes transport security. This lets a
backend bind credentials to one admitted audience or refuse a nonconfidential
channel before body/Continue. Framework context scans/UTF-8 validation consume
shared work; Debug continues to omit all context values. Three new tests cover
per-audience denial, raw/missing metadata and spoofed secure proxy headers;
existing verifier API implementations remain source compatible. TLS/proxy trust,
reviewed credential backends and production qualification remain open.
See [provider context contract](reference/http-authentication-v4.md).


2026-11-24 G14 explicit external verifier: added HttpCommandVerifier using a
private HostV3 owned-process grant, fixed program/cwd/argv, empty environment and
strict version-one JSON stdin/stdout. Protocol/stdio bytes, argument count/bytes
and child duration are bounded; malformed/nonzero/oversized replies fail closed.
An additive cooperative verifier control hook preserves existing implementations
while allowing command I/O to observe aggregate HTTP cancellation/deadline and
kill/reap the direct child. Optional external v4 policy dispatch requires access
configuration; it does not expose v3 endpoints or embed backend credentials.
Five protocol/process tests and two independent authenticated CLI/native clients
cover valid principals/redaction, 401/403, continued service, source deletion,
empty environment, absence of fixture credentials in native bytes and cleanup.
The fixture backend/key are test-only dependencies. Production credential
lifecycle, TLS and deployment qualification remain open.
See [delegation scope](reference/http-command-authentication-v4.md).


2026-11-25 G14 fixed-window HTTP admission: added optional external and trusted
Rust policies with bounded count/window limits and per-domain monotonic state.
Admission precedes parser/verifier work; failed claimed attempts consume quota,
while preclaim cancellation and invalid handles do not. State spans listeners
and survives owner closure. Exhaustion attempts empty non-cacheable 429 under
remaining output/I/O/deadline controls and drops the raw stream. Three clock
tests and four policy/socket cases cover exact reset, no idle credits, denial,
cancellation, output limits and cross-listener counting. Authenticated CLI/native
consumers now verify a fifth connection gets 429 without a fifth verifier spawn.
No TCP/OS/per-identity/distributed admission or production fairness is claimed.
See [bounded scope](reference/http-admission-v4.md).

## 2026-11-25: G14 cooperative accept foundation

Added additive `net.try_accept` to the owned v4 host and Rust listener: one syscall,
no sleep/retry, Null on no readiness, slot admission before dequeue and control
checks before syscall/publication. Empty attempts allocate no handle IDs;
cancellation drops unpublished sockets. Four new tests cover real checked Sovra
idle/ready results and cleanup, queued-peer preservation/recovery at capacity,
empty polls, wrong-kind refusal, zero limits and post-accept cancellation.
Concurrent HTTP parsing, fairness, readiness scheduling and production server
controls remain open; runtime support remains Linux-only.

Focused validation: 648 Rust tests (603 library, four HTTP admission, 24 HTTP
exchange, ten network-host and seven socket-owner tests), strict all-target/
all-feature Clippy, exact Rust 1.74.0 all-target check, Windows GNU all-target
compile, formatting, 24 compiler security cases and documentation links pass.
This is a focused follow-up, not a new full frozen-source G14/native qualification.

## 2026-11-25: G14 cooperative read foundation

Added `LoopbackStream::try_read` and strict version-four `net.try_read` requests:
one syscall, no waiting/retry, bounded buffer and explicit ready/data result so
idle is distinct from orderly EOF. Pre-read callback refusal consumes no bytes;
raw stream ownership remains in scope. Tests exercise idle-peer yielding,
binary data, EOF, limits, cancellation with queued-byte preservation and an actual
checked Sovra consumer. HTTP remains sequential; cooperative writes, resumable
HTTP state and fair scheduling remain open. Linux runtime support is unchanged.

Focused validation passes 48 socket/HTTP integration tests (four admission,
24 exchange, 13 network-host and seven socket-owner tests), strict all-target/
all-feature Clippy, exact Rust 1.74.0 all-target check, Windows GNU all-target
compile, formatting and documentation links. This is follow-up evidence, not a
new full frozen-source G14/native qualification.

## 2026-11-25: G14 cooperative write foundation

Added `LoopbackStream::try_write` and strict v4 `net.try_write` with one syscall,
no sleep/retry, explicit ready/written results and exact partial progress. Input
bounds and cancellation refuse before sending; pending suffixes remain caller
owned. Tests force send-buffer backpressure on a non-reading client while another
connection progresses, and cover binary/empty output, invalid/oversized payloads,
cancellation without duplicate output, checked Sovra consumption and cleanup.
Resumable HTTP and fair scheduling remain open; no wider OS runtime claim.

Focused validation passes 51 socket/HTTP tests (four admission, 24 exchange,
15 network-host and eight socket-owner tests), strict all-target/all-feature
Clippy, exact Rust 1.74.0 all-target check, Windows GNU all-target compile,
formatting and documentation links. This follow-up does not replace the earlier
full frozen-source/native qualification.

## 2026-11-25: G14 resumable HTTP head-state foundation

Extracted `HttpHeadBuffer` with owned bounded bytes, retained delimiter cursor,
completion and sticky failures. Existing receive now uses it before strict
one-time parsing; aggregate deadlines, authentication/admission and body handling
remain unchanged. Fragmentation tests cover every two-part split and byte-wise
heads, co-read body preservation, exact/zero limits and sticky over-limit refusal
without prefix append. This is resumable head state, not concurrent HTTP; socket
receive, body/authentication/output state machines and scheduling remain open.

Focused validation passes 60 HTTP tests (ten access, four admission, 11
authentication, 24 exchange and 11 request-framing tests), strict all-target/
all-feature Clippy, exact Rust 1.74.0 all-target check, Windows GNU all-target
compile, formatting and documentation links. This is focused follow-up evidence,
not a new full frozen-source/native qualification.

## 2026-11-25: G14 yielding HTTP head preparation

Added strict `http.poll_head` and owned pending-head state. Successful polls read
at most one available fragment, retain head/deadline/I/O state and publish only a
readiness Bool. Existing receive consumes pending state and rechecks the aggregate
deadline before strict framing/access/authentication/body processing. Admission
is charged once; idle reads consume I/O budget. Raw I/O/respond cannot bypass
pending custody, and cancellation/error/close release it. Tests cover fragmented
heads, idle-peer yielding to another handler, invalid/EOF readiness, cancellation,
I/O exhaustion and single admission across poll/receive. Body/verifier/output
phases remain waiting; fair scheduling and production concurrency remain open.

Pending-head review also adds opaque debug for retained head buffers, credential
redaction regression, actual Sovra polling/cleanup and a prepared-head deadline
expiry test. A ready head cannot bypass the original connection deadline.

Focused validation passes 82 tests (ten access, five admission, 11 authentication,
29 HTTP exchange, 11 request framing and 16 network-host tests), strict all-target/
all-feature Clippy, exact Rust 1.74.0 all-target check, Windows GNU all-target
compile, formatting and documentation links. This follow-up does not replace
full frozen-source/native G14 qualification.

## 2026-11-25: G14 resumable fixed-length body-state foundation

Added bounded `HttpFixedBody` and integrated it into actual fixed-length receive
after existing parsing/access/authentication. Partial fragments remain private;
excess refuses without prefix append and sticks through finish, truncation never
publishes a partial body, and debug output omits payload contents. Tests cover
all two-part splits, bytewise input, binary data, exact/zero bounds, truncation,
sticky errors and debug redaction. Socket body handling still waits; persistent
checked metadata, yielding body/Continue/output phases and scheduling remain open.

Focused validation passes 69 HTTP tests (ten access, five admission, 11
authentication, 29 exchange and 14 request/body-framing tests), strict all-target/
all-feature Clippy, exact Rust 1.74.0 all-target check, Windows GNU all-target
compile, formatting and documentation links. This is focused follow-up evidence,
not a replacement full frozen-source/native qualification.

## 2026-11-25: G14 checked metadata and yielding body polling

Added pending-body custody containing owned checked metadata/verifier outcome and
fixed/chunked body state. `http.poll_body` prepares a ready head once, then reads
at most one available body fragment per poll; readiness never publishes partial
payloads or principals. Existing receive consumes pending bodies without repeating
verification. Shared admission/I/O/deadline, pre-body access/authentication,
Continue, trailer discard and response custody remain. Pending debug omits all
metadata. Tests cover fragments, EOF, wrong kinds/raw-I/O exclusion, deadline,
cancellation, actual Sovra polling/cleanup and exactly one verifier invocation
across idle polls. Initial verifier/Continue and final output can still wait;
fair scheduling and production concurrency remain open.

Validation passes 99 tests across nine focused HTTP/network targets, including
both authenticated/default CLI and independent native servers (project files and
Node/PATH unavailable), actual Sovra body polling/cleanup and command-verifier
regressions. Strict all-target/all-feature Clippy, exact Rust 1.74.0 all-target
check, Windows GNU all-target compile, formatting and documentation links pass.
This follow-up does not replace complete frozen-source G14 qualification.

## 2026-11-25: G14 cooperative final-response output

Added strict `http.start_response` and `http.poll_response`: validate/render before
sending, retain immutable wire bytes and exact unsent suffix, then attempt one
nonblocking write per poll. Shared accepted-time deadline, byte quantum and I/O
budget remain; successful completion closes/invalidate custody. Failures drop the
queue without appending a second error packet to transmitted prefixes. Debug
omits wire content. Blocking respond shares preparation/rendering. Tests cover
one-byte exact wire output and HEAD context, wrong-kind/stale refusal, invalid
framing, cancellation, deadline and shared I/O exhaustion. The actual Sovra HTTP
example now prepares/polls output; its loop is still sequential. Fair scheduling
and cooperative verifier/interim/denial output remain open.

Validation passes 94 tests across eight focused HTTP/network targets, including
independent authenticated/default CLI/native consumers of the updated Sovra
response-polling example. Strict all-target/all-feature Clippy, exact Rust 1.74.0
all-target check, Windows GNU all-target compile, formatting and documentation
links pass. This follow-up does not replace full frozen-source G14 qualification.

## 2026-11-25: G14 two-slot cooperative HTTP scheduling

The Sovra example now owns two explicit slot states, admits at most one peer per
round and advances each active connection once through head/body/output phases.
Full slots suppress accepts; resource-limit refusal skips admission while other
accept errors terminate. Failed connections close/release only their slot.
Added strict fixed one-millisecond `net.yield` with pre/post control checks,
zero-deadline refusal and no resource/grant consumption. The finite example caps
empty rounds at 5,000 and retains VM/HTTP bounds. Independent clients require a
ready request to finish before completing a slow head/body, then require both
slow requests to succeed. Fixtures run fifteen requests; authenticated consumers
retain their separate five-request checks. Production fairness, readiness-driven
waiting and cooperative verifier/interim/denial output remain open.

Validation passes 74 tests across six focused HTTP/network targets, including
independent authenticated/default CLI/native consumers. The default fixture
preserves thirteen protocol/access requests plus two delayed peers that must
succeed after other requests finish. Strict all-target/all-feature Clippy,
exact Rust 1.74.0 all-target check, Windows GNU all-target compile, formatting
and documentation links pass. This follow-up is not a replacement full
frozen-source G14 qualification.

## 2026-11-25: G14 cooperative Continue output

Body preparation now queues the bounded interim packet; pending body state retains
its exact unsent offset. Each body poll performs one nonblocking interim write,
consuming the shared I/O/deadline/byte limits, then yields before any body read.
Blocking receive resumes the remaining suffix before body handling. Tests cover
byte-exact one-byte output and a poll-to-blocking transition without duplicate
prefixes. Complete co-read bodies still suppress Continue; initial verification
and denial/error output remain waiting phases.

Validation passes 76 tests across six focused HTTP/network targets, including
independent authenticated/default CLI/native servers and delayed-peer scheduling
cases. Five focused Continue transitions also pass; they are included in the
76-test total, not added again. Strict all-target/all-feature Clippy, exact
Rust 1.74.0 all-target check, Windows GNU all-target compile, formatting and
documentation links pass. This is not replacement full frozen-source qualification.

## 2026-11-25: G14 cooperative automatic refusal output

Added opaque pending-refusal custody sharing the existing status/header renderer
and response writer. Cooperative quota and head/body-preparation refusals perform
one write attempt per poll, retain suffix/deadline/I/O state and return only false
until the original terminal error. Denied connections cannot become handlers,
receive raw I/O or accept application responses. Packet/close failure preserves
the original refusal category; cancellation drops suffixes without adding another
packet. Blocking receive retains synchronous best-effort refusal and later polling
failures may still close silently. Tests cover byte-exact 400 output, state
exclusion, cancellation/deadline after a prefix and no-input no-store 429.
Initial verifier execution and production fairness remain open.

Validation passes 90 tests across seven focused HTTP/network targets, including
independent authenticated/default CLI/native servers and delayed-peer scheduling
clients. Strict all-target/all-feature Clippy, exact Rust 1.74.0 all-target check,
Windows GNU all-target compile, formatting and documentation links pass. This
follow-up does not replace full frozen-source G14 qualification.

## 2026-11-25: G14 owned process polling prerequisite

Extracted a private owned process task retaining child, pipe offsets/buffers,
original limits/deadline, EOF and exit state. Each poll performs at most one write,
one read per output stream and one try-wait without sleeping. Interrupted or
WouldBlock yields, bounded output refuses before append, and completion publishes
one result. Existing synchronous process.run reuses these polls with explicit
kill/reap cleanup and Drop fallback. Tests cover a multi-fragment native-child
exchange, bounded per-turn output, opaque debug, one-result publication and
control refusal/reaping. HTTP verification still waits; pending-job integration
remains the next layer, and no source-visible process authority was added.

Validation passes two focused process-state unit tests and 29 integration tests
(v3 host, command-verifier protocol, trusted verifier and authenticated CLI/native
server), 31 distinct tests total. The final process fixture includes NUL and
non-UTF-8 bytes. Strict Clippy, exact Rust 1.74.0 all-target check, Windows GNU
all-target compile, formatting and documentation links pass. This is focused
follow-up evidence, not full frozen-source G14 qualification.

## 2026-11-25: G14 pending command verification

Added trusted owned verification jobs with an explicit synchronous compatibility
fallback. The command backend uses private child-process polls and a two-live-job
ceiling shared with its blocking path. Pending HTTP verification owns redacted
checked metadata, original request context/limits and co-read prefix; body/Continue
processing and principal publication wait for grant. Body polls never respawn or
recharge admission. Denials enter cooperative output; close/control refusal kills
and reaps children. Tests gate one verifier until another request completes,
assert one spawn per request, exercise capacity/refusal/reuse, and check PID cleanup
after close/cancellation/timeout. Authenticated CLI/native fixtures now use six
connections and five backend calls, including independently gated/fast identities.
Legacy providers/blocking receive remain synchronous, native launch can wait and
no OS watchdog/hard preemption or production credential system is claimed.

Validation passes 99 tests across eight focused host/HTTP targets, including
independent default/authenticated CLI/native servers. The authenticated fixture
proves a fast identity request finishes before a gated verifier is released,
then both identities succeed; six connections invoke five backends, with the last
refused before verification. Capacity, close/cancellation/timeout reaping and
existing v3/HTTP controls pass. Strict all-target/all-feature Clippy, exact Rust
1.74.0 all-target check, Windows GNU all-target compile, formatting and documentation
links pass. This follow-up does not replace full frozen-source qualification.

## 2026-11-25: qualification platform guard correction

GitHub macOS job 139148392272 failed strict Clippy because the test-only formatter
publication helper was compiled where all its callers are disabled. Restrict its
cfg to the same Windows/Linux test platforms as those callers. This changes no
formatter/runtime behavior or platform support. The first local G14 qualification
was deliberately interrupted and retained as unsuccessful before this edit;
qualification restarts on the corrected frozen source. Hosted acceptance still
requires actual successful job/artifact evidence.

## 2026-11-25: captured native launch-name correction

Hosted Ubuntu 26.04 qualification exposed a nonzero captured cat invocation.
A native dispatch-name regression reproduced a launch defect independently:
argv[0] was the internal /proc/self/fd execution path. Preserve the grant-time
absolute executable name as fixed argv[0] while continuing to execute the captured
ELF descriptor. Bound the fixed name to 4096 bytes and reject NUL; source arguments
cannot override it. The regression removes the grant-time executable alias before
launch, proving execution does not reopen that pathname. Existing v3 and command
verifier checks pass. The second local qualification remains interrupted and
unsuccessful; restart frozen-source qualification after this correction.

## 2026-11-25: ARM64 lock guards and macOS formatter expectations

Hosted ARM64 G13/G14 reports exposed x86-only directory/no-follow bits in guarded
lock publication. Use the same architecture-specific Linux ABI values already
used by the handle-rooted host; no-follow/directory checks remain mandatory.
Hosted macOS tests also incorrectly expected qualified write behavior on an
unsupported write host. Keep portable check/format assertions and explicitly
verify write refusal/unchanged bytes on macOS instead of skipping the tests.
The two existing lock-publication conflict tests and all 16 v2 formatter CLI tests
pass locally. Hosted ARM64/macOS acceptance still requires fresh CI reports.
The third local qualification was interrupted and retained as unsuccessful before
these edits; restart on the corrected source.

## 2026-11-25: hosted fixture portability and verifier PID publication

Frozen Linux qualification at a3d08e5 passed 770 Rust tests, exact MSRV, strict
Clippy, Windows compile checking and the required Node checks. Hosted G13 x64
and ARM64 profiles also passed. Broader hosted checks exposed remaining test
harness assumptions: PID file creation can precede numeric contents, macOS temp
paths can resolve through aliases, and generated JavaScript exceeds Windows'
command-line bound. Observe a positive numeric PID before cleanup assertions,
canonicalize inventory fixture roots and compare resolved diagnostic files, and
execute generated JavaScript through Node stdin. Preserve process-reaping,
source-location and backend-output assertions. These test changes require fresh
qualification; the earlier successful report remains evidence for its own source.

## 2026-11-25: full G14 evidence and relocated launcher follow-up

Frozen qualification at a1d7f4e passed all 14 stages and 770 Rust tests, retaining
matching start/end source hashes in the 20261125T111534.540981Z report. Broader
hosted jobs passed both supported G13 Linux profiles. macOS completed Rust tests
but exposed an installed launcher guard comparing aliased argv paths with resolved
module paths. Compare real paths and exercise an installed-directory symlink in
relocation acceptance. Windows' diagnostic test now uses Node's native realpath
resolver because its JavaScript resolver fails on extended drive paths. These
subsequent tooling/test edits have focused validation; they do not retroactively
change the frozen report's source or establish fresh hosted acceptance.

## 2026-11-25: hosted G14 ARM64/x64 acceptance and Windows formatter assertions

Inspected both uploaded G14 reports from CI run 45604357126 at e47470d: each
passes 770 Rust tests, all 13 mandatory stages and matching start/end source
hashes. Record artifact IDs and exact scope in G14 qualification/checklist.
Broader macOS and Ubuntu jobs passed. Windows advanced past the earlier CLI
failures but exposed two formatter-test assumptions: compare against canonical
source paths, and require the existing guarded package-capture refusal on
Windows while retaining successful formatting. All 16 formatter CLI tests pass
locally. Windows execution of this follow-up still requires hosted evidence.

## 2026-11-25: explicit pending-verifier cleanup on abandoned custody

Pending HTTP verification previously called the trusted job's cancel hook on
explicit close but relied entirely on job Drop for callback/deadline abandonment.
Add a pending-owner destructor that takes/cancels outstanding work; explicit close
also takes the job, preventing duplicate host cancellation. Preserve original
control errors and socket destruction. A four-path trusted-job regression fails
against the prior implementation and passes for close, cancellation, timeout and
host destruction, with no interim or identity publication. Existing command
verifier process cleanup tests remain part of focused validation. Production
preemption, descendant supervision and wider G14 gates remain open.

## 2026-11-25: failed cleanup hooks and error precedence

Expand pending verifier lifecycle acceptance to ten cases: successful/failing
cleanup hooks through close, close-all, callback cancellation, timeout and host
destruction. Assert exactly one host cleanup call, released stream capacity,
invalidated claimed tokens and no Continue or identity publication. Pre-claim
cancellation preserves caller custody and does not call cleanup. Explicit cleanup
surfaces the cleanup error; cancellation/deadline retain their original errors.
This extends regression coverage without broadening supported hosts or changing
runtime behavior. Full qualification remains tied to the source of each report.

## 2026-11-25: portable JavaScript backend acceptance harness

Hosted run 45612634553 passed G14 on Linux x64/ARM64 and broader Ubuntu/macOS
checks at bc846f6. Windows reached typed-array backend parity, then failed two
Node launches with OS error 206 because generated JavaScript exceeded the
command-line limit. Move the existing CLI stdin runner into shared test support
and use it for typed arrays, value footprints and deep runtime values. Generated
programs execute through Node stdin, preserving interpreter/JavaScript output
assertions and avoiding command-line length limits. This is a test transport
correction, not an expansion of runtime platform claims. Hosted Windows
acceptance still requires a fresh run.

## 2026-11-25: verifier startup handoff custody

A trusted verifier could return a newly owned job, then hit a cancellation or
post-provider failure before PendingVerification existed. The pending-owner
cleanup guard could not cover that interval. Wrap successful start results in
temporary owned custody immediately, before checking provider control outcomes,
post-start deadlines or metadata preparation. Transfer once into pending custody;
otherwise invoke explicit cancel and preserve the original error. Extend the
cleanup matrix with both provider-internal and post-return cancellation, each
with successful/failing cleanup. The expanded regression fails against the prior
implementation. No scheduling, production identity or platform gate is closed.

## 2026-11-25: lowerable command-verifier job admission

Add explicit `HttpCommandVerifier::with_job_limit` and optional external
`http_authentication.max_jobs`, permitting 0..=2 with the existing default two.
Zero disables launches without disabling authentication. Shared atomic admission
covers synchronous and pending jobs; no policy can raise the hard ceiling.
Regressions cover zero refusal, one pending job blocking synchronous verification,
slot release/reuse, existing two-job behavior and malformed/excessive policy values.
This adds operator-controlled narrowing, not production fairness or identity quotas.

The previous Windows run passed all Rust targets but its formatter package Node
harness compared mixed-separator input spelling with canonical diagnostic paths.
Use native realpath for the expected malformed source before comparing, preserving
the requirement that the diagnostic identifies that exact file. The downloaded
failed formatter report remains unsuccessful evidence for its original revision.

## 2026-11-25: independent disabled-verifier CLI/native acceptance

Extend the actual authenticated server fixture with a second six-connection run
using max_jobs zero. Raw independent clients withhold request bodies and assert
five empty 503 finals with no Continue/credentials, then the unchanged admission
429 and no backend invocation file. Both CLI and standalone native paths exit
cleanly and release the port. Reuse the same native executable after deleting
project files and changing only external policy, preserving no-Node/PATH startup.
This qualifies disabled launch admission for the restricted Linux profile; it does
not add production credentials, fairness, TLS or broader runtime support.

## 2026-11-25: single-job CLI/native backpressure acceptance

Extend independent authenticated consumers to reload external max_jobs one
between existing default-two and disabled-zero runs. Hold one recorded verifier
behind a gate, require a second valid request's pre-body 503 without another
backend start, then release the original and require its successful identity
response. A subsequent request proves capacity reuse. Preserve denial/privacy,
admission-429, exact backend counts, bounded exit and port-rebind checks. Reuse
the same project-free native executable with cleared environment/no Node/PATH.
This adds acceptance for bounded admission, not production scheduling guarantees.

## 2026-11-25: consolidated G14 qualification and Windows Node selection

Completed frozen-source qualification at 55451f1: 773 Rust tests, all 14 stages,
strict Clippy, exact MSRV, Windows GNU compile checking and four Node scripts;
all 18 runner regressions passed separately. Independently recomputed the source
fingerprint after completion and confirmed identical start/end hashes. Retain
20261125T182140.765554Z evidence without rewriting its source scope.

Hosted Windows now advances through Rust/formatter acceptance to packaging, where
Get-Command returns two Node installations and PowerShell combines their paths.
Select the first Application in PATH order in both build and installed-toolchain
acceptance scripts. Preserve failure on missing Node. PowerShell is unavailable
locally; fresh hosted Windows execution is required for this packaging correction.
Task Manager application behavior is unchanged.

## 2026-11-25: zero-duration process prelaunch refusal

The process adapter previously spawned an owned child before its first poll
observed a zero duration. Refuse zero duration after validating the grant, fixed
arguments and input, before creating pipes or starting the executable. Shared
synchronous/pending command verification inherits this fail-closed prelaunch
check. A private-start regression requires timeout instead of any owned-child
result and preserves ungranted-program authority refusal. This does not alter
nonzero launch/preemption or descendant-supervision guarantees.

## 2026-11-29: bounded listener drain foundation

Add trusted begin_drain/is_draining and strict source-visible net.drain. Draining
permanently stops new listeners, closes existing listener owners and preserves
accepted raw/HTTP/verifier/output custody without resetting deadlines or quotas.
Initial callback cancellation and malformed requests precede mutation. Repeated
drain is harmless and close_all cannot reopen admission. Real socket tests cover
multiple listeners, stale handles, continued byte I/O, HTTP completion and
original-deadline cleanup. This is the shutdown primitive; a driven graceful
shutdown loop, signals, forced deadlines and production scheduling remain open.

## 2026-11-29: bounded drain completion observation

Add trusted drain_remaining and strict net.drain_remaining for source shutdown
loops. Refuse observations before drain; return a scalar count afterward, with
zero establishing empty accepted custody. Observation does not poll sockets,
invoke backends, mutate deadlines or consume HTTP admission. Tests cover active
and empty drained scopes, malformed/cancelled observations, raw/HTTP lifecycle
counts and checked Sovra source. A complete shutdown driver, signals and forced
drain deadlines remain separate.

## 2026-11-29: explicit poll-driven drain deadline

Add net.drain_for/begin_drain_with_timeout with a 0..30000ms grace period and an
absolute monotonic deadline that repeated calls may shorten but never extend.
Add net.poll_drain/poll_drain: before expiry observe completion, after expiry
close every remaining owner through existing cleanup, reporting cleanup errors.
Test real socket EOF, preclaim cancellation, caps, permanent admission refusal,
checked source, pending trusted-job error precedence and real child kill/reap.
Read-only snapshots remain inert. No background timer, signal handler, hard
preemption or complete graceful shutdown driver is claimed.

## 2026-11-29: actual Sovra shutdown driver and independent acceptance

Wire the two-slot example into serve_with_grace: after the accepted count is
reached, stop listener admission and poll drain completion while advancing owned
HTTP phases. Preserve serve(count) with a 30s wrapper; distinguish normal Bool
completion from forced expiry. Independent clients hold a partial body while a
healthy request finishes, reject new connects, then require either the original
successful JSON reply or forced EOF. Isolate forced drain with a 2s grace and
larger HTTP lifetime/I/O ceilings. Both CLI and project-free/Node-free native
paths exercise graceful/forced outcomes, with existing protocol/auth fixtures
retained. This remains finite-count lifecycle handling, not signals or deployment
shutdown integration.

The existing hosted Windows run 46239378236 at 0c9d5a4 advanced through native
acceptance but failed developer-tools packaging: VSIX source verification found
extension/readme.md differed from the expected source. Source-identity checks
remain intact; that independent packaging issue is still open and is not closed
by these Linux server-driver tests.

## 2026-11-29: preserve README identity in Windows VSIX packaging

Reproduce VSIX README source mismatch with the exact pinned VSCE 3.6.2 packager:
default packaging rewrites relative links, while the documented
no-rewrite-relative-links option preserves bytes and passes the unchanged source
verifier. CI omitted that option; align its package command with the documented
command. Use absolute repository documentation links in the extension README so
links also work outside the checkout. Add admission regressions requiring exact
README bytes for LF and CRLF and refusing URL/line-ending transformations even
with valid ZIP CRCs. Package actual LF and Windows-style CRLF fixtures, and run
installed developer-tools acceptance against the corrected actual VSIX. Source
identity/path/size/CRC checks are not weakened. Fresh Windows-hosted packaging
execution remains a separate acceptance gate.

## 2026-11-29: VSIX local-header and descriptor consistency

Reproduce central/local header disagreement admitted by the earlier verifier.
Require exact local/central names, flags and compression methods; validate local
CRC/sizes and mandatory signed/unsigned descriptors for streamed entries. Bound
all payload/descriptor bytes before the central directory. Keep exact source,
identity, size and CRC admission intact. New adversarial fixtures fail against
the prior implementation and pass with rejection enforced. Real pinned VSCE LF
and all-CRLF archives and installed developer-tools acceptance still pass. No
archive extraction or source-identity normalization is introduced.

## 2026-11-29: reject unused compressed VSIX payload bytes

Reproduce a valid-CRC/source-matching archive admitted despite an unused suffix
inside the declared DEFLATE payload. Require decoder input consumption to equal
the declared compressed size, preserving output limits and exact decoded-source
checks. Cover junk suffixes and concatenated streams with ordinary, signed and
unsigned descriptor fixtures; the new rejection regression fails against the
prior verifier. Actual pinned VSCE LF/all-CRLF archives and installed developer
tools acceptance still pass. Fresh hosted Windows validation remains pending.

## 2026-11-29: avoid duplicate and superseded PR validation matrices

The full CI matrix ran on both branch pushes and pull-request updates, duplicating
expensive native/platform work while acceptance runs queued. Trigger push builds
for main and all tags, retaining PR validation for contribution branches. Group
PR runs by workflow/event/PR number so newer commits cancel superseded PR work;
main/tag runs use unique run IDs and cannot cancel one another. Preserve all job,
permission and environment definitions. Cancellation is not a passing report, and
this change does not retroactively cancel runs created by older workflow versions.
Fresh observed Windows acceptance remains required.

## 2026-11-29: combined qualification and accurate native-harness exit status

Frozen-source G14 qualification at 88a0e64 passed 783 Rust tests and all 14 stages,
with an independently recomputed unchanged source fingerprint. All 18 runner
regressions and separate VSIX regressions passed. Retain the original source
scope and report 20261129T083210.809958Z.

Hosted run 46242023500 at dc1c1dc passed Windows Rust/formatter/build-install and
downloaded-toolchain acceptance, plus macOS/Ubuntu and G13/G14 Linux profiles.
The downloaded-native report itself records success/error null, but its wrapper
leaks the nonzero exit code from an intentional corrupt-state rejection. Add
explicit success exits after finally cleanup to both positive and negative
command-line harnesses. Assertions, damaged-archive refusal and cleanup failures
still throw; Task Manager application behavior is unchanged. PowerShell is not
available locally, so fresh Windows harness execution remains required. No clean-
machine, Windows network-runtime or production-server gate is inferred.

## 2026-11-29: clear restored CI package staging before rebuilding

Hosted run 46263198307 passed Rust/formatter and created its VSIX, then Windows
packaging correctly refused an already-existing target/toolchain/sovra-windows
output. Reset only the five fixed CI-generated package/UI/VSIX staging roots
under target after cache restoration, before validation/repackaging. Preserve
Rust debug/release caches, evidence folders and every subsequent check. Do not
weaken builder overwrite refusal or delete caller-selected paths. This addresses
stale generated staging in CI; fresh Windows execution remains required.

## 2026-11-29: chunked mutation results across read boundaries

Strengthen the existing deterministic chunked-decoder mutation campaign: mutate
every byte of a chunk-extension/binary-body fixture through all 256 values,
then compare whole-input decoding against fragment widths 1, 2, 3 and 7.
Repeat with default limits, a one-byte body ceiling and a shortened wire ceiling.
Require identical successful bytes or complete refusal category/offset/message;
feed errors must remain sticky through later input and final extraction.
All nine http_chunked_v4 tests pass locally. This is bounded regression evidence,
not full HTTP conformance or production-server qualification. Current hosted
Windows packaging acceptance remains pending independently of this test change.

## 2026-11-29: hosted Windows acceptance recovered

Run 46271776989 at 3c29f1e passed all ten hosted jobs, including Windows
build/install and both downloaded-artifact checks, plus G13/G14 Linux x64 and
ARM64 qualification. Record the exact tested revision without extending its
result to later decoder tests or documentation changes. G14 production/platform
gates remain open; no G-task transition or merge is performed.

## 2026-11-29: admit shutdown configuration before server effects

The source HTTP example previously bound a listener before checking grace and
could report success for nonpositive request counts. Validate positive count and
0..30000ms grace at entry, returning a structured input error before listen.
A regression occupying the granted port fails on the previous source and passes
with preflight checks for negative/zero counts and negative/oversized grace.
The focused regression and both existing CLI HTTP/shutdown tests pass, as do
strict focused Clippy, Rust 1.74 checking, formatting and documentation targets.
A fresh native shutdown executable also passes graceful/forced acceptance after
project removal with no Node/PATH (97.30 seconds including compilation).
This changes example argument admission, not the host policy or production
signal/deployment lifecycle contract. The active hosted run still tests e77e4b5;
this follow-up requires separate hosted acceptance.

## 2026-11-29: bounded configurable source HTTP pool

Replace the example's duplicated two-slot state with a bounded array selected by
serve_with_capacity(count, grace, capacity), accepting 1..8 before listener effects.
Default wrappers preserve two slots and external policy still independently caps
streams. Admit only into empty slots, visit all occupied slots each round, and
preserve original HTTP controls, completion accounting and timed drain. Avoid
unchanged slot writes and pace pools above two by capacity yield calls per round;
the unpaced eight-slot regression exposed cumulative VM allocation exhaustion.
Independent clients cover one/eight slots, seven delayed bodies plus a healthy
request, completed delayed responses and forced EOF. Invalid capacities refuse
before an occupied-port bind. Existing CLI HTTP/shutdown and new pool tests,
focused Clippy, exact Rust 1.74, formatting and documentation targets pass.
Production scheduling/fairness, readiness-driven waiting, streaming, signals,
TLS/deployment and broader runtime support remain open.

The final paced pool also passes a fresh native build and both graceful/forced
client runs after deleting project files and clearing Node/PATH (101.42 seconds
including compilation). Hosted results for this follow-up remain pending.

## 2026-11-29: narrower-policy pool backlog recovery

Extend the existing CLI/native pool clients with an eight-slot source image and
an external one-stream grant. A held POST must receive 100 Continue; a queued
GET must return neither bytes nor EOF during a finite 100ms observation. After
the POST body completes, require both original JSON responses and six later
healthy requests. This exercises grant precedence, recovery after capacity
refusal and repeated slot reuse without widening policy or dropping slow work.
The CLI case, fresh source-free/Node-free native case (103.86 seconds including
build), focused Clippy, Rust 1.74 checking, formatting and documentation targets
pass. A negative control deliberately widens the fixture grant and confirms the
new client fails, then restores the test. No runtime behavior changes; the finite
observation does not establish production fairness or a latency guarantee.

## 2026-11-29: bound the next G14 operator lifecycle slice

Document the next implementation milestone: explicit scope-owned operator stop,
separate from fatal cancellation, observed before accept and driven through the
existing non-extensible drain protocol. Require idle stop, partial-body graceful
completion, explicit forced outcome, verifier cleanup, repeated-notification and
embedding-isolation evidence through actual CLI/native signal paths. Preserve
finite-count entry points and make platform integration explicit. This is planned
design and acceptance criteria, not implemented signal handling or production
completion. Split this gate out of the broad production-controls checklist so
future work has a concrete finish condition. Documentation targets pass.

## 2026-11-29: scope-owned cooperative supervisor stop prerequisite

Add exported NetworkStopHandleV4 with an idempotent cross-thread atomic stop
request bound to one NetworkHostV4. Expose read-only stop_requested and strict
version-four net.stop_requested, retaining fatal checkpoint precedence. Request
and observation do not close owners, begin drain, reset deadlines or cancel the
VM. Source cannot set/reset the flag; stale retained handles cannot target new
scopes. This is a trusted embedding prerequisite, not OS signal handling or an
operator-driven example loop. All 26 network-host tests pass, including actual
checked-source true/false observation, scope/thread/stale isolation and schema
refusal. Strict all-target/all-feature Clippy, exact Rust 1.74 all-target checking,
formatting and documentation targets pass. CLI/native signal selection, source
loop integration and the remaining lifecycle acceptance plan stay open.

## 2026-11-30: supervisor-driven HTTP source loop

Add explicit serve_until_stopped(grace, capacity) over the shared bounded source
scheduler. Observe supervisor stop before accepts, enter timed drain once, stop
new admission and finish actually accepted work, including zero idle connections.
Return true for normal drain and false for forced unfinished work; propagate
host/cleanup errors. Preserve finite-count argument rules and polling behavior.
Embedding tests execute the actual example for preexisting/asynchronous idle
stop, delayed-body graceful completion alongside a healthy response, listener
closure, repeated notifications and forced EOF with HTTP lifetime above grace.
All 28 network-host tests, four CLI compatibility/input cases, fresh project-free
Node-free native pool acceptance (104.38 seconds including build), strict
all-target/all-feature Clippy, exact Rust 1.74 all-target checks, formatting and
documentation checks pass. Operator execution remains subject to VM limits;
actual CLI/native OS-signal integration and production lifecycle remain open.

## 2026-11-30: identify the OS signal dependency boundary

The runtime currently has no third-party Cargo dependencies and native linking
uses --offline. Direct safe OS signal registration is absent from std; adding
FFI would violate Sovra's unsafe-code prohibition. Prepare a concrete proposed
vendored-dependency/launch/payload acceptance decision covering opt-in Linux
SIGINT/SIGTERM, registration ownership, empty-Cargo-home offline native builds
and source-free runtime tests. No dependency or handler is added. The dependency
strategy needs a decision before process-global hooks are implemented; existing
embedding stop remains usable. Documentation target checks pass.

## 2026-11-30: approved vendored Linux signal launch and offline payload closure

Implement explicit --stop-on-signal for generic data-package run and native
launch with a v4 network policy. SIGINT/SIGTERM use signal-hook 0.4.6's safe
atomic notification API; source drives existing non-extensible timed drain.
Default launches do not register handlers. Validate launch selection before
registration/binding, reject v3 policies, and limit registration to a one-shot
process mode. Upstream unregister does not restore default handlers: callbacks
are removed on return and the caller must terminate; ordinary embedding keeps
its existing supervisor handle and never installs handlers implicitly.

Pin and vendor the six-package Cargo closure, preserving upstream bytes and
licenses under Git attributes. Record package/archive and checksum-manifest
hashes independently; CI checks all 771 upstream files, extra/changed sources,
rewritten checksum manifests and embedded notices. Keep unsafe forbidden in
Sovra; upstream platform internals remain part of the approved trusted boundary.
Payload builders include vendor/config/notices, runtime validation requires their
markers, and native linking uses explicit stage Cargo configuration. Preserve
existing builder overwrite refusal and structural limits. Cargo omits nested
packages from source archives: add checked archive completion without dropping
Cargo's original verification, then retain downloaded-source offline install.
Source and native binaries expose --third-party-notices.

Local checks pass: strict all-target/all-feature Clippy, exact Rust 1.74 offline
all-target checking, Windows GNU all-target compile checking, 28 network-host
regressions, five native-builder guard tests, CLI protocol/pool/shutdown/input
and real SIGINT/SIGTERM cases, vendor/archive/documentation regressions and YAML
syntax checks. A relocated native payload builds with an empty Cargo home and
offline Cargo; the final integration case passes in 107.82 seconds including
build, then removes source/payload and clears Node/PATH before real signal tests.
An independent retained artifact additionally builds in the default execution
sandbox where socket creation is denied, then passes all five real signal cases
under a network-enabled test client after source/payload removal. Evidence:
target/checked-evidence/g14-signals/20261130T093358.402294Z/proof.json.
The completed Cargo source archive also installs into an empty Cargo home with
network denied and passes notices/new/check/run with Node absent from PATH.

These are focused development checks, not a fresh full frozen-source G14 or
Windows/macOS runtime qualification. Actual signal-time authenticated verifier
cleanup, arbitrary handler coexistence/embedding, additional platforms and the
remaining production networking/TLS/credential gates stay open. PowerShell
payload changes require hosted Windows execution. Push this slice without
waiting for hosted CI, as requested by the user.

## 2026-11-30: master directive gap analysis and existing G-task mapping

Audit compiler/runtime/native/host, tooling/UI, packages, dependency inventory,
examples/dogfood, architecture/governance and test surfaces against the founder's
master directive. Create MASTER_ROADMAP, CAPABILITY_MATRIX, ENGINEERING_BACKLOG
and IMPLEMENTATION_STATUS; update existing lowercase docs/architecture.md rather
than creating a case-colliding uppercase filename. Preserve G01–G18/M0–M15 and
closed experimental G13 scope, append missing core/backend/stdlib/concurrency/
server/UI/package/AI/Nova/scientific/self-hosting criteria, and link historical
status tables to the current assessment. No compiler/runtime code changes.

Fresh source baseline a60337c/tree bb4d69a (published as faeb054): library tests
606 pass; CLI tests 76 pass/one fail. check_help_describes_current_usage catches
a run-only signal option printed from the check-help branch. Record A00 as the
first G05 repair; A01 then resumes authenticated signal/verifier cleanup in G14.
Do not rewrite the assertion or claim a green baseline. Logs are retained under
target/checked-evidence/master-directive-audit/. This audit does not rerun full
native/Node/Electron/fuzz/performance/clean-machine qualification and does not
approve major architectural implementation. Dependency assessment retains the six
pinned Rust packages, Node developer-tool role and offline native distinctions.

## 2026-11-30 — Developer toolchain audit

Audited the CLI, console scaffold, local locks, formatter, offline native builder,
editor server, LSP, VS Code extension, developer-tools packager, Windows
installation instructions and release checks. Compiler source was the G14 audit
checkpoint (local a5b1b98, published ac1d220). Linux x86-64, Node 24.22.1.

- From outside the checkout, created a console project under a spaced parent,
  checked, tested, ran and format-checked it, generated and verified its source
  lock, and built locked JS and native outputs. Interpreter, Node and the native
  executable printed the template greeting. Native launch used an empty
  environment with PATH=/nonexistent after removal of the project. Build used
  the checkout runtime payload, Rust/Cargo and the host linker.
- Offline Cargo build passed. The CLI suite reproduced the A00 failure (76/77).
  All 27 tests across cli_v2_lock, generic_package_native_cli_v2,
  package_source_locks and root_source_locks passed.
- Exercised formatter source/package behavior, language tests, interpreter/JS
  parity, symbol projections, v2/generic LSP modes, editor server/workspaces,
  candidate archive checks, vendor and VSIX validation. Relocated developer
  tools passed with a verified VSIX, including actual stdio LSP and editor use.
  VS Code 1.106.0 ran the generic package fixture using the development
  extension. Windows installation/upgrade/rollback, macOS runtime and an
  installed VSIX inside a GUI host remain outside this run.
- The G checklist now assigns stale bundled guidance to G01, command help to
  G05, installed VSIX host qualification to G09 and packaging the verified VSIX
  buffer to G18. The last item comes from source inspection. No mismatch was
  observed in the successful package test. First fix remains A00.
- Local logs: target/checked-evidence/toolchain-review/. Node harnesses initially
  encountered sandbox EPERM starting subprocesses and passed on rerun with
  socket access. CLI product behavior was unchanged during this audit.

## 2026-12-01 — G05, G01 and G09 toolchain review follow-ups

All 77 CLI tests passed on Linux after moving signal and policy guidance into
run help. The installed guide now covers upgrade/rollback, project names,
package formatting and local locks. Its console commands passed from an
extracted Linux compiler bundle under a spaced parent path. The Windows
PowerShell self-test includes the same lock and formatter checks. Windows
execution is pending. The installed VSIX passed trusted package and restricted
workspace checks in VS Code 1.106.0 on Linux. For the archive digest,
reproduction commands and evidence scope, see the
[installed host qualification](reference/generic-package-ide-host.md#installed-extension-on-linux).
The next G14 acceptance item is A01, authenticated shutdown.

## 2026-12-01 — G14 authenticated shutdown acceptance

Added an independent loopback client for A01. It signals the actual server
after the external verifier records its PID, observes listener closure and
checks the accepted request during grace and after forced expiry. The Rust
fixture checks server exit, absence of the verifier PID and port reuse. The
authenticated CLI/native cases use the same app, policy and client. The native
launch removes the source project and clears the tool search path. The client
is included in the Cargo source package. See
[G14 qualification](G14_QUALIFICATION.md) for scope. A02 is next.

## 2026-12-03 — G14 bounded HTTP client read optimization

The response accumulator now scans for the head delimiter incrementally and
retains the validated frame length. New body fragments no longer reparse the
head or charge all previously received body bytes. Input bytes, feed calls and
head validation retain cumulative work limits and sticky failure. The completed
response accessor still validates its borrowed view under parser limits.
Socket polling reads up to 4096 bytes per syscall, narrowed by stream limits,
while preserving the original response deadline and terminal owner cleanup.

Validation: all 50 tests across http_client_v4, network_v4, network_host_v4 and
network_policy_v4 passed on Linux; strict all-target/all-feature Clippy passed.
The added regression completes a 64 KiB body delivered one byte per feed.
General HTTP client source exposure remains open. Next: define the checked
host response operation and request-method custody before wiring source and
standalone native consumers. This does not complete G14 or qualify other OSes.

## 2026-12-03 — G14 checked HTTP client response host operations

Added strict version-four start/poll operations for outbound GET response
readers. Exclusive handle transfer prevents raw or server I/O from racing
response parsing. Pending polls return Null; completion returns Int status,
ordered name/Base64-value header pairs and a Base64 body. Completion and
terminal polling paths consume the handle. Poll attempts use the configured
HTTP I/O budget; the response deadline is narrowed by HTTP/network limits.
GET is a caller declaration after raw writes, not verified request history.

Validation: 53 focused HTTP/network tests passed on Linux, including real
checked Sovra source receiving a binary response and host budget, cancellation,
timeout and explicit-close cleanup. Strict all-target/all-feature Clippy passed.
The first test run exposed a fixture configuring limits after socket creation;
the fixture now configures policy before creating owners. API and course
documentation record scope and unsupported protocol cases.

Next: migrate the health probe and qualify independent installed CLI/native
consumers. Automatic request construction, full exchange custody, wider HTTP
protocol coverage and other OS qualification remain open; G14 is incomplete.

## 2026-12-03 — G14 structured health probe and native client acceptance

Migrated the Sovra health probe from an exact ASCII wire comparison to the
checked response start/poll API. It checks status 200 and the expected decoded
body, yields between pending polls and retains cleanup without overwriting an
exchange result when the reader already consumed its handle. Its external
policy bounds heads to 1024 bytes, bodies to 11 bytes, polls to 512 and response
time to three seconds.

Validation: all three focused health integration tests passed on Linux.
The real Sovra server serves CLI and native clients. An independent peer tests
header casing/order, an arbitrary byte header value and a different reason
phrase while keeping its write half open. Both CLI and native clients succeed
on the valid response and reject wrong status or body. Native launches remove
the source project and clear PATH. Oversized declared bodies fail before peer
EOF. Strict all-target/all-feature Clippy and whitespace checks passed.
Example, API, course and design documentation now reflect the verified scope.

Next: bounded request construction and ownership across request transmission
and response reading. Broader protocol, remote/TLS and other-host qualification
remain open under G14.

## 2026-12-03 — G14 constructed GET exchange ownership

Added strict version-four http.get with explicit port and bounded origin-form
target. Validation precedes connection. The host derives Host from the granted
loopback endpoint and owns a fixed GET/Connection-close request, retained short
writes and response parsing. One deadline begins before connect; one poll budget
covers sending and receiving. Invalid targets, absent grants, zero budgets and
drain refuse before connection. Existing response-only transfer is preserved.

The health probe now uses http.get. The checklist marks the bounded constructed
GET/response host milestone complete and explicitly retains reusable Sovra
library work and wider protocol support as open.

Validation on Linux: 55 focused HTTP/network tests passed, followed by three
constructed-GET tests (two repeated plus a new shared deadline/budget regression).
All three health integration tests passed, including real Sovra server and
independent-peer CLI/native launches with source removed and PATH cleared.
Strict all-target/all-feature Clippy and whitespace checks passed. Partial
seven-byte writes, exact wire output, raw-handle isolation, request injection
refusal and preflight no-connection behavior have dedicated coverage.

Next: reusable Sovra client library above this host contract. Additional methods,
request headers/bodies, broader response framing, remote/TLS transport and
other-host qualification remain open. G14 is not complete.

## 2026-12-03 — Task Manager reviewability pilot (local, unpublished)

The founder explicitly authorized a narrowly scoped Task Manager pilot despite
the older feature freeze and requested no publication. Prewritten acceptance
criteria require completed-count to count validated completed rows without
saving task state or changing existing command output. The eight-line app change
reuses matching_count and the existing load/validation path. Public tests cover
empty/mixed/all-open/all-done/legacy state, repeat-read bytes/mtime/sidecars,
corruption, UTF-8 errors and arity in interpreter and generated JavaScript.

The compiler build/source check pass. New behavior tests fail before the feature
and pass afterward. Existing persistence and GUI tests pass. An attempted help
addition failed an existing exact-output test and was removed before delivery.
svr test on this app reports E5002/no test_ functions, not a pass. See
benchmarks/review-pilot/RESULTS.md for actual commands, environment restriction,
evidence and skipped checks.

The local benchmark kit includes a focused pilot diff, review packet, matched
read-only Sovra/Python baselines, common task/packet templates, coordinator oracle,
two correct and four seeded faulty calibration controls, empty measurement CSVs
and a pre-registered-style comparison plan. The installed go executable is not
the Go compiler; no Go result is claimed. Baselines pass ten shared cases.
The setup author saw all calibration tests: no blinded writer trials or human
reviews occurred. Speed and missed-bug differences remain unmeasured. Future
trials require isolated writer/reviewer workspaces, independently reviewed hidden
tests, counterbalanced tasks and human participants. No evidence supports a
tooling/semantics change or review-speed advantage yet. Nothing was published.

2026-12-04 review pilot: added matched Sovra/Python fixture faults that overwrite
a saved view preference while returning the correct count. The automated run
accepted both correct controls and detected all six seeds, including both new
faults exclusively through persistence assertions. See benchmarks/review-pilot/RESULTS.md.

2026-12-04 review pilot: reproduced an automated false acceptance on wrong
argument count, then extended the persistence check to argument errors. Both
paired faulty controls are now detected. The real Task Manager passed the
updated oracle. Full results are in benchmarks/review-pilot/RESULTS.md.

2026-12-04 review pilot: added paired list-total regression controls after the
candidate oracle accepted a faulty Sovra list total. The updated mixed-list
compatibility check detected both controls and passed on the real interpreter.
See benchmarks/review-pilot/RESULTS.md for measured scope.

2026-12-04 review pilot: the calibration runner now checks every Sovra candidate
through interpreter and emitted JavaScript. Three correct backend executions
passed, and fifteen faulty executions across ten seeded patches were detected.
The validation artifact records each backend. Full results remain local.

2026-12-04 review pilot: added deterministic generated-state acceptance for the
actual Task Manager interpreter, emitted JS and Python fixture. All 48
executions passed count and repeated-read persistence checks. The seed and
case sizes/counts are retained in the benchmark directory.

2026-12-04 pilot closeout: founder directed work back to G tasks. Closed the
local pilot with its eight-line Task Manager feature, public tests, review
packet, paired fixtures and reproducible automated evidence. Further benchmark
expansion is deferred. G14 resumes at the reusable Sovra HTTP client library
over the constructed GET host contract. Comparative review benefit remains
unmeasured. The existing no-publication instruction remains active.

2026-12-04 G14 library foundation: added stdlib/http-client as a local Sovra
package exposing start_get, poll and close over the version-four host. Target
JSON encoding uses the existing serializer. A separate package consumer passes
experimental checked-data Check and Test (one denied-operation test). Successful
network exchange through this package and health-probe migration remain pending.

2026-12-04 G14 library integration: migrated the health probe to the local
http-client dependency for start_get, poll and close. Temporary integration
fixtures now copy the real package files and install its dependency path.
Source Check passed. All three Linux health integration tests passed, including
successful exchanges against the Sovra server and independent-peer CLI/native
cases with varied headers, bad status/body, completion without EOF and oversized
response refusal. Native launches remove the app source and clear PATH.
Strict Clippy for the modified integration-test target and whitespace checks
passed. Additional-platform qualification and higher-level typed responses
remain open. Changes are local.

2026-12-04 G14 typed client fields: added status and binary body helpers to the
Sovra HTTP library. Four consumer tests pass, covering denied GET, status/binary
body extraction and missing fields. Initial test syntax used direct call
scrutinees unsupported by this profile; local result bindings corrected it.
Whole-response validation, header helpers and broader malformed-field tests
remain open. No compiler semantics changed.

2026-12-04 G14 typed-field refusal coverage: the library consumer now has seven
passing tests. Added wrong-type/missing status and body cases, status range
refusal at 199/600, admission at 200/599, malformed/noncanonical Base64 refusal,
empty-body success and binary 0xff preservation without UTF-8 decoding.
Experimental checked-data source Check and Test pass. Header access and
whole-response validation remain open.

2026-12-04 G14 header accessor: added header_at returning Header<Bytes> with
ordered duplicate-name and binary-value preservation. Nine consumer tests pass,
including bounds, missing headers, malformed pairs, wrong types and Base64
refusal. The exported record uses a generic value parameter accepted by the
current package profile. Selected-entry shape/encoding validation does not
revalidate complete response protocol semantics. Whole-response validation
remains open. Changes are local.

2026-12-04 G14 response-value validation: added a Sovra library validate helper
checking status/body and every header pair, including malformed later entries.
Experimental package Check passes and all ten consumer tests pass. Extra fields
are accepted. Validation covers public value shape and Base64 encoding; host
protocol validation and exchange limits retain their existing responsibility.
Successful validation returns true and refusals propagate Result errors.
Changes remain local.

2026-12-04 G14 typed health consumer: replaced application-local field/text
decoding with library validate/status/body calls. Source Check and all ten
library consumer tests pass. The new independent TCP-peer CLI script passes
success, wrong-status and wrong-body cases with a binary header and peer write
half kept open. The client closes on complete framing. Native acceptance was
previously qualified for the package transport but was not rerun for this typed
consumer edit. Changes remain local.

2026-12-04 G14 typed library qualification: all three health CLI/native
integration tests passed after migration to validate/status/body. Native
launches remove app source and clear PATH. All ten library consumer tests pass.
Strict Clippy for the integration-test target passes. Updated the G14 checklist
to close the bounded local library milestone while retaining broader protocol
and additional-platform criteria. Changes remain local.

2026-12-04 G14 qualification integration: added HTTP library Check/Test and the
independent typed-client CLI script to the qualifier after its compiler build.
Fixed Cargo source packaging to include stdlib, required by the new integration
test include_str fixtures. Cargo package --list confirms library/consumer files.
All ten source consumer tests, independent CLI checks and 18 qualifier harness
tests pass. The complete frozen-source qualification was not rerun.

2026-12-04 G14 source-archive verification: cargo package --offline --locked
--allow-dirty --no-verify succeeded. Explicit cargo check of http_server_v4 from
the extracted archive succeeded. The existing compiler checked the extracted
health probe and passed all ten extracted client-library tests. This verifies
relative dependency paths and include_str inputs from the distribution archive.
Full archive runtime and other-platform qualification remain open.

2026-12-04 G14 library checkpoint: strict offline all-target/all-feature Clippy
and cargo fmt checks pass. The health probe Check and ten library source tests
pass after a readability-only helper indentation cleanup. Consolidated the
bounded library, consumer integration, qualification stages and source-packaging
fix on local branch compiler/g14-http-client-library. Prior CLI/native and
archive verification evidence is recorded above. Next protocol scope remains
bounded informational response handling under the existing client design.

2026-12-04 G14 informational-client preparation: reviewed the existing final-head
parser and incremental accumulator. Recorded the next acceptance contract in
docs/design/G14_INFORMATIONAL_CLIENT.md before changing parser behavior. It
specifies eight informational heads, aggregate head/work admission, original
error offsets, forbidden informational framing and persistent exchange custody.
Implementation and tests remain pending. Current runtime behavior still refuses
informational responses.

2026-12-04 G14 informational-head implementation: incremental response buffering
now admits up to eight informational heads under aggregate head/work limits
and existing owner deadlines/poll budgets. Prefix bytes are retained within
the bounded allocation, preserving wire error offsets. Only final headers/body
are published. Informational framing fields and upgrades refuse. All ten
http_client_v4 tests pass, including every split across 100/103/final binary
frames, count/byte boundaries and truncation. Source/native informational
acceptance remains pending.

2026-12-04 G14 informational integration acceptance: the independent-peer
CLI/native health test passes with 100 Continue and 103 Early Hints preceding
each final response. Success, wrong status and wrong body cases execute through
the typed Sovra library. Native launch removes app source and clears PATH;
the peer write half remains open until client closure. The standalone Python
peer CLI script also passes these cases. Targeted strict Clippy for both HTTP
client and server integration targets passes. Wider platform and full
qualification remain open.

2026-12-04 G14 informational regression closure: all twelve http_client_v4 tests
pass. New coverage feeds informational/final frames bytewise, asserts no early
publication, checks original wire offsets after an informational prefix and
for trailing bytes, verifies sticky error behavior, and proves informational
heads consume one cumulative work allowance. No implementation change was
needed for these cases.

2026-12-04 G14 bodyless client responses: recorded acceptance in
`docs/design/G14_BODYLESS_CLIENT.md` before implementation. GET 204/304 now
complete with an empty body at the head terminator. 204 rejects Content-Length;
304 retains an optional checked decimal length as metadata without charging
body storage. Transfer encoding, duplicates, overflow and buffered trailing bytes
still refuse. Every-split tests cover direct and informational-prefixed responses
with a zero body allowance and original trailing-error offsets. Fourteen focused
tests passed after granting socket access; the initial restricted run had 13
passes and one OS permission failure. Independent CLI/native acceptance passed
all eight response cases, including positive 204/304, metadata larger than the
body limit, malformed lengths and completion while the peer remains open.
The native test removes application source and clears PATH before execution.

2026-12-04 G14 Reset Content framing correction: a new regression demonstrated
that the client accepted Content-Length: 1 on status 205. The test failed before
the fix. Nonzero 205 lengths now return framing errors, matching the server's
existing no-content restriction; this profile requires explicit zero length.
All 15 HTTP client tests pass after the fix. Final source/native integration and
strict all-target/all-feature Clippy are being rerun. This adds no language
syntax, dependency or network authority. HEAD, chunked/close-delimited responses,
remote grants/DNS/TLS and broader platform qualification remain separate work.

2026-12-04 G14 constructed HEAD implementation: added the acceptance contract
`docs/design/G14_HEAD_CLIENT.md`, then implemented additive `http.head` and the
Sovra package's `start_head`. The host constructs the method and retains it in
response custody; raw response-only transfer stays GET-only. HEAD optional
lengths are validated metadata, never body read sizes. Split-point tests prove
empty-body completion, informational prefixes, trailing refusal and unchanged
GET interpretation. Constructed GET/HEAD host tests cover exact request bytes,
short writes, wrong-owner access, denied grants, invalid targets, exhausted
budgets and drain refusal. All 16 client and 35 network-host tests pass; the
Sovra package consumer passes 11 tests. Final strict all-target/all-feature
Clippy and formatting pass. CLI/native method acceptance and Rust 1.74 checks
are still running; their results will be recorded separately. The earlier
bodyless/205 final-native session result was unavailable after the user turn,
so the new integration run covers both GET and HEAD from the final implementation.

2026-12-04 G14 bodyless/HEAD final validation: both independent-peer integration
tests passed in 251.59 seconds. Each exercises CLI and standalone native launches;
the peer verifies GET versus HEAD request bytes and stays open until client
closure. Ten GET and seven HEAD cases run in each mode (34 launches total).
Native application sources are removed and PATH cleared before launch; copied
library files remain in the fixture, so this is not a dependency-tree deletion
claim. Bodyless metadata, 205 framing, wrong application status/body and malformed
lengths are covered. Final commands and results:

- `cargo test --offline --locked --test http_client_v4 --test network_host_v4 --test http_request_v4 --test http_response_v4`: 76 passed.
- `cargo test --offline --locked --test http_server_v4 typed_client_ -- --test-threads=1 --nocapture`: 2 passed, 11 unrelated tests filtered out.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 11 passed.
- `python3 scripts/test-http-client-library.py`: independent GET CLI peer checks passed.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `node scripts/check-doc-links.mjs`: 352 Markdown files / 1,876 local links passed.

Socket checks used explicit sandbox network access. Full G14 qualification,
non-Linux execution, full repository regression and external URL/heading checks
were not run in this slice. No new dependency, syntax or broader network grant
was introduced. Next implementation priority is bounded chunked client responses
using the existing decoder while preserving response custody and aggregate
limits. Close-delimited responses, remote/DNS/TLS and broad G14 milestones remain
open; these results do not establish production readiness.

2026-12-04 G14 chunked client implementation: recorded acceptance in
`docs/design/G14_CHUNKED_CLIENT.md` before editing. Incremental GET clients now
admit a single chunked transfer coding and reuse HttpChunkedDecoder. Final
headers retain wire order, while body() borrows only completely decoded bytes.
Pure borrowed parsers retain transfer-encoding refusal. Conflicting lengths,
duplicate/unsupported codings, nonempty trailers and transfer encoding on
HEAD/informational/204/205/304 responses refuse. Existing server decoder behavior
is unchanged; new internal methods expose completed bytes and narrow decoder
work to the enclosing exchange's remaining allowance.

Encoded bodies have a separate finite ceiling derived from existing HTTP
limits; decoded bytes, chunk lines, count, deadlines and poll budgets remain
bounded. Encoded fragments are consumed once; initial input-buffer capacity can
remain allocated after logical truncation to headers. All failures remain
sticky and offsets include informational prefixes and the final head.

Focused validation passes: 20 client, 9 decoder, 6 trailer, 41 HTTP exchange and
35 network host tests (111 total). Coverage includes every split, every
incomplete prefix, binary and empty bodies, a bytewise 64 KiB body, conflicting
framing, malformed chunks, trailer refusal, exact encoded and decoded limits,
original offsets and one shared work allowance. Strict all-target/all-feature
Clippy, formatting and Rust 1.74 all-target checking pass. The eleven Sovra
library tests, independent GET peer script and local documentation link check
also pass. Expanded final CLI/native GET/HEAD tests are still running; results
will be recorded separately. No dependency or language syntax change.

2026-12-04 G14 chunked client final acceptance: the two independent-peer
CLI/native GET/HEAD integration tests passed in 223.11 seconds. Thirteen GET
and seven HEAD cases run in each execution mode (40 launches). Chunked GET
success, wrong decoded application content and a chunk exceeding the body limit
are exercised after informational prefixes. The peer remains open until client
closure. Native launches remove application source and clear PATH; copied
library files remain in the fixture. Final commands/results:

- `cargo test --offline --locked --test http_client_v4 --test http_chunked_v4 --test http_trailers_v4 --test http_exchange_v4 --test network_host_v4`: 111 passed.
- `cargo test --offline --locked --test http_server_v4 typed_client_ -- --test-threads=1 --nocapture`: 2 passed; 11 unrelated tests filtered out.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check`: passed.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 11 passed.
- `python3 scripts/test-http-client-library.py`: passed.
- `node scripts/check-doc-links.mjs`: 353 Markdown files / 1,877 local links passed.

Socket checks used sandbox network access. Full repository/G14 qualification,
other operating systems, external URLs and heading fragments were not checked
in this slice. Next bounded protocol work is close-delimited responses;
nonempty client trailers need an explicit metadata/discard contract. Remote
transport, DNS/TLS, production credentials/concurrency and wider platform
qualification remain open under G14. No production-readiness claim is made.

2026-12-04 G14 close-delimited client implementation: recorded acceptance in
`docs/design/G14_CLOSE_DELIMITED_CLIENT.md` before implementation. Incremental
ordinary GET responses without length/transfer encoding now retain binary bytes
until peer EOF. A private framing enum distinguishes fixed, chunked and close
modes; pure borrowed parser APIs retain their previous requirements. HEAD,
informational and bodyless-status precedence is unchanged, including explicit
zero-length framing for GET 205. Invalid/ambiguous framing never selects a
close-delimited fallback. Subsequent body fragments are checked against the
body allowance before append. Work, deadline and poll custody are retained.

All 23 client and 35 network-host tests pass. New coverage checks every split,
empty/binary bodies, no publication before EOF, response-looking body text,
HEAD precedence, exact limits, stable refusal offsets, partial-head truncation,
sticky errors and work exhaustion at EOF. A real pending-reader test verifies
timeout/cancellation releases socket usage without exposing its partial body.
The eleven Sovra package tests, existing independent GET peer script and local
link checks pass. Expanded CLI/native and compatibility checks are in progress.

2026-12-04 G14 close-delimited final acceptance: both independent-peer integration
tests passed in 229.03 seconds. Sixteen GET and seven HEAD cases run through
both CLI and standalone native execution (46 launches). The three new GET cases
verify success, wrong content and an empty body; each remains pending until the
peer half-closes its write side. Explicit framing and HEAD still complete with
the peer open. Native launches remove app source and clear PATH; copied library
files remain in the fixture. Actual commands/results:

- `cargo test --offline --locked --test http_client_v4 --test network_host_v4`: 58 passed.
- `cargo test --offline --locked --test http_server_v4 typed_client_ -- --test-threads=1 --nocapture`: 2 passed; 11 unrelated tests filtered out.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check`: passed.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 11 passed.
- `python3 scripts/test-http-client-library.py`: passed.
- `node scripts/check-doc-links.mjs`: 354 Markdown files / 1,878 local links passed.

Socket checks used explicit sandbox network access. Full repository/G14
qualification, other-OS execution, external links and heading fragments were
not checked. EOF framing cannot detect an accidentally shortened peer body;
this limitation is explicit in the reference/course and acceptance contract.
Next response work is a bounded nonempty-trailer policy, followed by additional
request capabilities. Remote/DNS/TLS and broader G14 requirements remain open.

2026-12-04 G14 explicit client trailer-discard implementation: recorded acceptance
in `docs/design/G14_CLIENT_TRAILER_DISCARD.md` before editing. Constructed GET
accepts an optional strict Boolean discard_trailers; omitted/false preserves
nonempty-trailer refusal. HEAD/raw-transfer schemas stay unchanged. The Sovra
package exposes start_get_discarding_trailers as an explicit choice. Invalid
option types reject before connection; selecting discard adds no authority.

The incremental client opts into the existing bounded validated-discard decoder,
using independent HTTP-derived trailer byte/line/field ceilings and existing
encoded-byte/work/deadline/poll budgets. Trailer fields never merge into headers.
Digests/signatures are discarded without verification. Optional declarations in
discard mode use bounded token lists and the server's prohibited-name policy;
malformed/duplicate declarations or declarations on non-chunked responses refuse.
Declaration errors identify the final head start; trailer errors retain wire
offsets. Default declaration behavior is preserved.

Focused validation passes 26 client, 36 network-host and six existing trailer
tests (68 total). Coverage includes all split points and incomplete prefixes,
non-merging, default refusal, declarations, prohibited fields, strict option
schema/authority, inherited exact byte/line/field/name-count limits and shared
work. The Sovra library's twelve tests and the existing independent GET peer
script pass. Clippy passes; final compatibility/native acceptance is pending.
No dependency, language syntax or new network authority is introduced.

2026-12-04 G14 client trailer-discard final acceptance: all three independent-peer
CLI/native tests passed in 310.96 seconds. Default GET and explicit-discard GET
run eighteen cases each; HEAD runs seven, in both execution modes (86 launches).
Declared and undeclared trailers fail by default and succeed only with discard
selected. HEAD, fixed/chunked/EOF framing and bodyless status regressions pass.
Native launches remove app source and clear PATH; copied dependency files remain
in the fixture. Actual commands/results:

- `cargo test --offline --locked --test http_client_v4 --test network_host_v4 --test http_trailers_v4`: 68 passed.
- `cargo test --offline --locked --test http_server_v4 typed_client_ -- --test-threads=1 --nocapture`: 3 passed; 11 unrelated tests filtered out.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check`: passed.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 12 passed.
- `python3 scripts/test-http-client-library.py`: passed.
- `node scripts/check-doc-links.mjs`: 355 Markdown files / 1,880 local links passed.

Socket checks used explicit sandbox network access. Full repository/G14
qualification, other operating systems, external URLs and heading fragments
were not checked. Trailer retention and integrity verification remain unsupported;
this slice deliberately requires an explicit discard choice. Next bounded client
work is additional request methods/bodies, with acceptance recorded before
implementation. Remote/DNS/TLS and broader G14 milestones remain open.

2026-12-04 G14 binary POST client: recorded the acceptance contract in
`docs/design/G14_POST_CLIENT.md` before editing. Added strict http.post with
version/op/port/target/body and the reusable Sovra start_post(port,target,Bytes)
helper. Canonical Base64 body decoding is bounded before connection. The host
constructs POST, Host, Connection: close, Content-Length and a fixed binary
Content-Type; callers cannot inject framing or headers. Immutable queued bytes
reuse the existing short-write path, pre-connect deadline and send/read poll
budget. Empty bodies work with a zero body allowance. POST follows non-HEAD
response rules and default trailer refusal; no automatic retry or redirect.

Host tests independently compare all request bytes with seven-byte writes,
including a ten-byte binary body at its exact limit and an empty body at zero.
Malformed/noncanonical/oversized bodies, bad targets and ungranted ports fail
before connection. POST shares the GET deadline/poll exhaustion tests and
releases ownership on failure. Test development corrected a nonexistent default
constructor and a mistakenly zero-valued binary-body fixture limit; final reruns
pass. No product regression was identified by those fixture failures.

The independent-peer POST integration test passed in 97.63 seconds. Eighteen
response cases run through CLI and standalone native execution (36 launches).
The peer reads and verifies POST, exact Content-Length/Content-Type and bytes
0/255, then tests fixed/chunked/EOF/bodyless responses and default trailer refusal.
Native startup removes app source and clears PATH; copied libraries remain in
the fixture. Commands/results:

- `cargo test --offline --locked --test network_host_v4 --test http_client_v4`: final 63 passed.
- `cargo test --offline --locked --test http_server_v4 typed_client_binary_post_in_cli_and_native -- --nocapture`: 1 passed; 14 other tests filtered out.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 13 passed.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `python3 scripts/test-http-client-library.py`: existing independent GET checks passed.

Socket tests used explicit sandbox network access. Full repository/G14
qualification and other-OS/native GET/HEAD reruns were not performed in this
slice; focused Rust GET/HEAD wire regressions did run. Next bounded request work
is controlled content types/JSON convenience, with arbitrary headers, streaming,
remote/DNS/TLS and larger G14 goals remaining open.

Final POST formatting check (`cargo fmt --all -- --check`) passed. Local link
validation passed for 356 Markdown files and 1,881 local links; external URLs
and heading fragments were not checked.

2026-12-04 G14 controlled JSON POST implementation: recorded acceptance in
`docs/design/G14_JSON_POST_CLIENT.md` before editing. Optional content_type on
http.post now admits exactly application/octet-stream or application/json;
omission preserves binary behavior. Host preflight and request construction
both enforce the closed choice. Other operations reject the field. Parameters,
case variants, non-Strings and controls cannot become generated header text.

The Sovra start_post_json(port,target,JsonValue) helper uses the existing JSON
serializer, UTF-8 Bytes conversion and bounded Base64 transport. Raw host calls
only label content type, not validate arbitrary bytes as JSON. No schema
validation or additional headers are implied. Existing framing/limits, authority,
partial writes, deadline/poll custody and no-retry behavior remain unchanged.

Focused Rust validation passes 26 client and 38 host tests (64 total), including
explicit binary media type wire compatibility, omitted binary defaults, strict
JSON option validation and no connection on malformed input. All fourteen
Sovra package tests and the independent GET peer script pass. Strict all-target/
all-feature Clippy passes. Binary/JSON CLI/native and Rust 1.74 checks are still
running; final results will be recorded separately. No dependency or language
semantics change was introduced.

2026-12-04 G14 JSON POST final acceptance: binary and JSON independent-peer
CLI/native tests both passed in 208.08 seconds. Each runs eighteen response cases
in both execution modes (72 launches). The JSON peer verifies application/json,
Content-Length: 4 and exact UTF-8 bytes for the serialized string "λ". Binary POST
still sends bytes 0/255 and application/octet-stream. Native launches remove app
source and clear PATH; copied dependencies remain in the fixture. Results:

- `cargo test --offline --locked --test network_host_v4 --test http_client_v4`: 64 passed.
- `cargo test --offline --locked --test http_server_v4 post_in_cli_and_native -- --test-threads=1 --nocapture`: 2 passed; 14 other tests filtered out.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 14 passed.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check`: passed.
- `python3 scripts/test-http-client-library.py`: passed.
- `node scripts/check-doc-links.mjs`: 357 Markdown files / 1,882 local links passed.

Socket checks used explicit sandbox network access. Full repository/G14
qualification, other operating systems and other native client modes were not
rerun; focused Rust GET/HEAD wire regressions did run. External URLs and heading
fragments were not checked. Additional methods/header capabilities, streaming,
trailer integrity/retention, remote/DNS/TLS and broader G14 requirements remain
open. The controlled JSON POST slice does not establish full HTTP or production
qualification.

2026-12-04 G14 PUT/PATCH implementation: recorded acceptance in
`docs/design/G14_PUT_PATCH_CLIENT.md` before editing. Added strict http.put and
http.patch using POST's required bounded Base64 body and optional closed binary/
JSON content-type choice. Request construction now receives and validates the
actual method/body combination rather than inferring POST from body presence.
Existing GET/HEAD/POST wire behavior is preserved. No arbitrary method string or
caller-defined headers are exposed at the host boundary.

The local Sovra package adds start_put/start_patch and JSON counterparts. JSON
PATCH means ordinary application/json; JSON Patch/Merge Patch formats are not
implemented. Immutable writes, grants, target/body/head checks, response framing,
deadline/poll custody, drain refusal and no-retry behavior reuse the existing
implementation. The body is required even when empty; default trailer refusal
is unchanged for these methods.

Focused tests pass 26 client and 38 host cases (64 tests), now parameterized over
PUT/PATCH for exact binary and zero-length wire output, seven-byte writes,
preflight rejection, content-type closure, denied authority, drain refusal and
shared deadline/poll exhaustion. All eighteen Sovra library tests and the
independent GET script pass. Strict all-target/all-feature Clippy passes.
Independent binary PUT CLI/native acceptance passed in 106.60 seconds; JSON
PATCH and final compatibility checks are still running. No dependency or
language semantics change was introduced.

2026-12-05 G14 PUT/PATCH final acceptance: the earlier PATCH process result was
not retained across the session change, so it was rerun and passed in 116.65
seconds. Binary PUT previously passed in 106.60 seconds on the same code. Each
independent peer exercises eighteen response cases in CLI and native execution,
verifying PUT binary bytes or PATCH UTF-8 JSON, method spelling, framing and
content type. Native launches remove app source and clear PATH; copied libraries
remain in the fixture. Recorded validation:

- `cargo test --offline --locked --test network_host_v4 --test http_client_v4`: 64 passed, including expanded PUT/PATCH parameter cases and drain checks.
- `cargo test --offline --locked --test http_server_v4 typed_client_put_in_cli_and_native -- --nocapture`: 1 passed, 17 filtered out.
- `cargo test --offline --locked --test http_server_v4 typed_client_patch_in_cli_and_native -- --nocapture`: rerun 1 passed, 17 filtered out.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 18 passed.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check`: passed.
- `python3 scripts/test-http-client-library.py`: passed.

Socket checks used sandbox network access. Full repository/G14 qualification,
other operating systems and other native request combinations were not rerun.
Native acceptance specifically covers binary PUT and JSON PATCH; focused Rust
wire tests cover binary/empty bodies for both, while source tests cover all four
new helpers. No JSON Patch/Merge Patch interpretation is claimed. Next bounded
work is controlled request headers; wider G14 goals remain open.

2026-12-05 G14 controlled Accept implementation: recorded acceptance in
`docs/design/G14_ACCEPT_HEADER.md` before editing. Constructed GET/HEAD/POST/PUT/
PATCH optionally accept a closed application/json or application/octet-stream
choice; omission emits no Accept line. Host request objects now have a seven-
field ceiling to accommodate body/content_type/accept together, while exact
per-operation schemas and duplicate checks remain. Accept composes with GET
trailer discard; other operations reject it. Preflight and request construction
both validate the choice, and the generated line consumes the head-byte limit.

The Sovra library exposes start_get_with_accept and start_post_json_with_accept.
Both JSON-encode the choice before host validation. No framing, credential or
arbitrary header map is introduced. Accept is advisory; response type/body are
returned without conversion or automatic rejection based on the requested type.

Focused tests pass 26 client and 39 host tests (65 total), parameterizing omitted
Accept and both choices across all five methods and binary/empty body cases.
They verify exact short-write wire output, opposite response Content-Type
acceptance, strict invalid/duplicate-field refusal, authority isolation, option
composition and header-byte preflight limits. A duplicate-field test initially
hit the strict JSON parser before the host; it was corrected to construct a
JsonValue object directly so host rejection is independently exercised.
All twenty Sovra package tests, strict Clippy, Rust 1.74 all-target checking,
formatting, independent GET checks and local links pass. Final CLI/native
Accept-specific consumer checks are still running. No dependency, language
syntax or network authority change was introduced.

2026-12-05 G14 Accept final acceptance: independent GET and JSON POST CLI/native
checks both passed in 267.34 seconds, each running eighteen response cases in
both execution modes (72 launches). Peers verify exactly one Accept header,
method/body framing and JSON UTF-8 bytes. GET requests application/json; JSON
POST requests application/octet-stream while retaining application/json request
Content-Type. Focused host wire tests explicitly return the opposite response
Content-Type and verify it is preserved. Native startup removes app source and
clears PATH; copied dependencies remain in the fixture. Validation:

- `cargo test --offline --locked --test network_host_v4 --test http_client_v4`: 65 passed; host target rerun after the advisory-response assertions: 39 passed.
- `cargo test --offline --locked --test http_server_v4 typed_client_accept_ -- --test-threads=1 --nocapture`: 2 passed, 18 filtered out.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 20 passed.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed; final changed host-test target also passed targeted all-feature Clippy.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check`: passed.
- `python3 scripts/test-http-client-library.py`: passed.
- `node scripts/check-doc-links.mjs`: 359 Markdown files / 1,884 local links passed.

Socket checks used sandbox network access. Full repository/G14 qualification,
other operating systems and other native Accept combinations were not rerun.
All five methods and both media choices have focused Rust wire coverage; native
coverage specifically exercises GET and JSON POST helpers. External links and
heading fragments were not checked. Arbitrary/authentication headers, remaining
methods, streaming, remote/DNS/TLS and wider G14 requirements remain open.

2026-12-05 G14 bounded DELETE/OPTIONS: acceptance recorded in
`docs/design/G14_DELETE_OPTIONS_CLIENT.md` before implementation. Added exact
http.delete/http.options schemas and start_delete/start_options Sovra helpers.
Both construct bodyless origin-form requests with optional closed Accept and
reuse non-HEAD response handling, port grants, partial writes, shared deadlines,
poll budgets, drain refusal and terminal cleanup. Bodies, content_type,
discard_trailers and OPTIONS * refuse before connection. No automatic retry,
redirect, Allow/CORS interpretation, dependency or language-semantic change.
Reference, package, course and G14 handoff documentation now describe the limits.

Validation completed:

- `cargo test --offline --locked --test network_host_v4 --test http_client_v4`: 40 host and 26 client tests passed. Coverage includes exact wire methods, omitted/both Accept choices, short writes, strict schemas, preflight limits, authority, drain, timeout and consumed-owner cleanup.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 22 passed.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check`: passed.
- `python3 scripts/test-http-client-library.py`: independent GET regression passed.
- `node scripts/check-doc-links.mjs`: 360 Markdown files / 1,885 local links passed; external URLs and heading fragments not checked.
- `cargo test --offline --locked --test http_server_v4 typed_client_delete_in_cli_and_native -- --nocapture`: 1 passed, 21 filtered out (105.61 seconds).

Socket tests used sandbox network access. Native fixtures remove the application
source and clear PATH; the copied library dependency remains. Full repository,
full G14 qualification and other OS runs were not repeated. G14 remains partial;
controlled additional headers/media, trailer retention/integrity, streaming,
remote networking/DNS/TLS and wider server requirements remain open. Next bounded
work should address the remaining client capability gaps under the existing G14
completion contract.

Final OPTIONS acceptance also passed:
`cargo test --offline --locked --test http_server_v4 typed_client_options_in_cli_and_native -- --nocapture`
(1 passed, 21 filtered out). Together DELETE and OPTIONS exercised eighteen
response cases in each of CLI and native modes, totaling 72 launches. Peers
check the actual method; cases include body-bearing fixed/chunked/EOF responses,
bodyless statuses, informational prefixes and rejected framing/trailers.
`git diff --check` passed. Changes remain local; nothing was pushed or merged.

2026-12-05 G14 plain-text Accept: acceptance was recorded before implementation
in `docs/design/G14_TEXT_ACCEPT.md`. Extended both host preflight and constructed
request validation to accept exact text/plain alongside JSON and binary. Existing
helpers and omission behavior remain unchanged. Accept remains advisory; response
bytes/metadata are preserved without text decoding. Request content_type still
rejects text/plain. No dependencies, authority or language semantics changed.

Validation:

- `cargo test --offline --locked --test network_host_v4 --test http_client_v4`: 40 host and 26 client tests passed. Exact text/plain wire output is covered across seven methods, including short writes, conflicting response Content-Type preservation, invalid values, head capacity and GET trailer-discard composition.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check`: passed.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 22 passed.
- `node scripts/check-doc-links.mjs`: 361 Markdown files and 1,887 local links passed. External URLs and heading fragments were not checked.

`cargo test --offline --locked --test http_server_v4 typed_client_accept_text_in_cli_and_native -- --nocapture`
passed (1 test, 22 filtered out). It exercises eighteen response cases in each
of CLI and native execution (36 launches), checking the exact Accept header.
Native execution removes the app source and clears PATH; copied dependencies
remain. `git diff --check` passed. Changes are local and unpushed.

Full repository/G14
qualification and other platforms were not rerun. Socket checks use sandbox
network access. G14 remains partial: broader controlled headers, request media,
streaming, trailer retention/integrity, remote/DNS/TLS and server requirements
remain open. Next work should address bounded request media without introducing
arbitrary header injection or implicit response conversion.

2026-12-05 G14 UTF-8 text requests: recorded acceptance before code in
`docs/design/G14_TEXT_REQUESTS.md`. POST/PUT/PATCH now accept exact
text/plain; charset=utf-8 with bounded canonical Base64 bytes. Request construction
validates UTF-8 before connecting. New start_post_text/start_put_text/
start_patch_text helpers encode String bytes without JSON quoting. Empty bodies,
Unicode and newlines are preserved; framing and limits use byte counts. Existing
JSON/binary behavior, independent Accept, grants and owned lifecycle are retained.
No dependencies or language-semantic changes were introduced.

The first focused run exposed a stale test expecting the newly supported charset
value to fail. It was changed to an unsupported ASCII charset; the revised run
passed 26 client and 41 host tests. The new real-peer test covers all three
methods, empty and Unicode/CRLF bodies, seven-byte writes, exact wire output,
byte-limit refusal, invalid UTF-8 without connection and explicit owner cleanup.

Validation completed:

- `cargo test --offline --locked --test network_host_v4 --test http_client_v4`: 67 passed after the expectation update.
- `cargo test --offline --locked --test http_server_v4 typed_client_text_post_in_cli_and_native -- --nocapture`: 1 passed, 23 filtered out, 103.33 seconds. Eighteen response cases per mode (36 launches) verify text POST's two-byte lambda body, exact charset and Content-Length, plus existing response success/refusal paths.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.

Native fixtures remove app source and clear PATH; copied library dependencies
remain. Native success specifically covers POST; all three methods have Rust
wire coverage. Full repository/G14 qualification and other OS runs were not
repeated. Socket tests used sandbox network access. G14 remains partial; next
work is additional controlled client headers, with streaming, trailer retention,
remote/DNS/TLS and wider server requirements still open.

Remaining focused checks passed:

- `cargo +1.74.0 check --offline --locked --all-targets`.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 25 passed, including all three new helper calls without authority.
- `cargo fmt --all -- --check` and `git diff --check`.
- `node scripts/check-doc-links.mjs`: 362 Markdown files / 1,889 local links; external URLs and heading fragments excluded.

Changes are committed locally; nothing was pushed or merged.

2026-12-05 G14 explicit client Origin: acceptance recorded before implementation
in `docs/design/G14_CLIENT_ORIGIN.md`. All constructed methods now accept optional
bounded Origin metadata using the unchanged server validator. Omission remains
header-free. The object ceiling is eight fields to compose Origin with Accept
and body content_type; exact schemas and duplicate checks remain. The request
builder independently validates Origin and charges its line to the head limit.
The Sovra package adds start_get_with_origin. No dependencies, language semantics,
transport, grants, credentials or automatic CORS behavior were introduced.

`cargo test --offline --locked --test network_host_v4 --test http_client_v4`
passed 42 host and 26 client tests. Wire cases cover omitted/explicit Origin on
all seven methods, all Accept choices and binary/empty bodies under short writes.
Additional tests reject malformed/mistyped/oversized/duplicate Origin, enforce
head capacity and authority, and compose GET trailer discard without connecting
on refusal. Course, package, reference and G14 handoff documentation are updated.

Final verification passed:

- `cargo test --offline --locked --test http_server_v4 typed_client_origin_in_cli_and_native -- --nocapture`: 1 passed, 24 filtered out; eighteen response cases in each mode (36 launches), checking exactly one Origin header. Native startup removes app source and clears PATH; copied dependencies remain.
- `cargo test --offline --locked --test http_access_v4`: 10 passed.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 26 passed.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check` and `git diff --check`: passed.
- `node scripts/check-doc-links.mjs`: 363 Markdown files / 1,891 local links passed; external URLs and heading fragments excluded.

Socket tests used sandbox network access. Native coverage specifically exercises
the GET helper; the other methods have focused Rust wire coverage. Work remains
local and unpushed.

Full repository/G14
qualification and other OS runs are not repeated. G14 remains partial; broader
headers, streaming, trailer retention/integrity, remote networking/DNS/TLS and
wider server capabilities remain open. Next bounded work should exercise these
client headers against configured server admission, keeping Origin distinct from
authentication and transport security.

2026-12-05 G14 Origin admission integration: acceptance recorded before editing
in `docs/design/G14_ORIGIN_ADMISSION_ACCEPTANCE.md`. Added actual constructed
client/server host coverage for eight cases: exact Origin success, explicitly
allowed absence, denied absence, mismatched origin/scheme/case/default port and
wrong destination Host. Denials return 403 without application request publication;
success returns the expected body. Server/client resource usage returns to zero.
No runtime/compiler or policy behavior changes were needed.

The reference-app fixture now has a separate Origin-enabled test using the real
Sovra library helper and server admission policy, alongside the original no-Origin
test. Both exercise CLI and native clients against the CLI Sovra HTTP application.
Course, reference and G14 checklist documentation explain exact policy matching.

Completed validation:

- `cargo test --offline --locked --test network_host_v4 constructed_origin_client_obeys_actual_server_admission`: 1 passed, 42 filtered out (eight scenarios).
- `cargo test --offline --locked --test network_host_v4 --test http_access_v4 --test http_client_v4`: 43 host, 10 access and 26 client tests passed (79 total).
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --all-targets`: passed.
- `cargo fmt --all -- --check` and `git diff --check`: passed.
- `node scripts/check-doc-links.mjs`: 364 Markdown files / 1,893 local links passed. External URLs and heading fragments excluded.

CLI/native reference checks are running. Socket checks use sandbox network
access. Full repository/G14 qualification and other OS checks are not repeated.
Native client execution removes client app source and clears PATH, but copied
library dependencies and the server application remain. These checks do not
qualify a native server or production authentication/TLS. G14 remains partial;
next work is remaining controlled client capabilities and restricted-profile
qualification, with streaming, remote/DNS/TLS and wider server requirements open.

The first Origin reference-app run failed because the new fixture inserted a
second http_access object into a policy that already contained one. The strict
JSON parser rejected the duplicate before startup (E3125). Fixed only the fixture:
assert the expected existing Origin/missing-Origin configuration, then change
allow_missing_origin from true to false. The original no-Origin CLI/native test
passed (1 test, 25 filtered out, 104.74 seconds). The corrected Origin test is
being rerun; no parser relaxation or runtime workaround was introduced.

Corrected final acceptance passed:
`cargo test --offline --locked --test http_server_v4 sovra_origin_client_passes_server_admission_as_source_and_standalone -- --nocapture`
(1 passed, 25 filtered out). Both Origin-enabled and original no-Origin reference
cases now pass in CLI/native client modes. Focused final Clippy and Rust 1.74
checks of http_server_v4, formatting, documentation links and diff whitespace
also passed after the fixture correction. No runs are pending for this slice.
Work is committed locally, not pushed or merged.

2026-12-05 G14 library qualification evidence: recorded acceptance in
`docs/design/G14_LIBRARY_QUALIFICATION.md`. The runner already executed the real
HTTP package tests but previously accepted a zero exit code with zero tests.
A new regression demonstrated that false success before the fix (19 tests run,
one expected regression failure). The runner now requires a positive summary,
zero failures, equal passed/total counts and matching unique PASS names. Missing,
duplicate, contradictory and unknown output refuses; evidence and coverage_valid
are retained, and later stages stop on invalid output. No fixed test-count
threshold or independent source-inventory guarantee is introduced.

Validation:

- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 21 passed after the fix, including persisted evidence, zero-test rejection and malformed-output cases. The final regression also verifies coverage_valid:false and the retained failure reason.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 26 passed. The new library_results parser accepted this actual log and returned the same 26 unique names and counts.
- `node scripts/check-doc-links.mjs`: 365 Markdown files / 1,894 local links passed; external URLs and heading fragments excluded.
- `git diff --check`: passed.

Only Python runner/tests and documentation changed. Rust/native regressions and
full frozen-source G14 qualification were not rerun; this is qualification-runner
hardening, not a new full acceptance result. G14 remains partial. Next work is
refreshing restricted-profile evidence and prioritizing remaining client/server
capabilities (streaming, remote/DNS/TLS and wider server requirements remain open).

2026-12-06 G14 frozen-source qualification attempt: ran
`CARGO_NET_OFFLINE=true python3 scripts/qualify-g14.py` with sandbox loopback
network access and the workspace Rust toolchains. Evidence retained under
`target/checked-evidence/g14-qualification/20261206T100740.750821Z` for source
SHA-256 2c295c9a9273ee149c2b8b14ac8475890ca0813578ed6fad603925d0dc67c2e7.
Formatting, all-target checking and strict Clippy passed. The aggregate Rust
stage timed out after 1200.003 seconds with exit 124 while running the expanded
http_server_v4 suite. No individual test failure was reported. Thirteen complete
target summaries contain 764 passes; partial http_server_v4 results are not
counted as a completed target. The runner correctly retained success:false and
stopped later MSRV/build/library/Node stages. No source changed during this run.

Corrected the runner's execution-budget limitation: --rust-timeout now accepts
1..14400 whole seconds and defaults to 7200 for the aggregate Rust suite only.
Other stages retain 1200 seconds. Each stage records timeout_seconds. Timeout
still terminates the process group and fails qualification; coverage, source
fingerprints and application deadlines are unchanged. The failed report was
not rewritten or promoted to success.

Validation after the runner change:

- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 23 passed, including per-stage timeout forwarding/retention and CLI bounds.
- `python3 scripts/qualify-g14.py --help`: passed; documents scope, bounds and default.
- `node scripts/check-doc-links.mjs`: 365 Markdown files / 1,895 local links passed; external URLs and heading fragments excluded. `git diff --check` passed.

A fresh full run with the corrected budget remains the next task. No full-pass,
production or other-platform claim is made. G14 remains partial. Only runner,
tests and documentation changed after the retained attempt; work stays local.

2026-12-07 recovered G14 qualification: the prior background run finished at
2026-12-06 12:18 UTC. Retained evidence is
`target/checked-evidence/g14-qualification/20261206T114135.487616Z`.
All 854 required Rust tests passed across 19 targets in 2177.837 seconds, with
no ignored/filtered tests. MSRV, fresh CLI build, package check, 26 named library
tests, independent CLI peer, compiler security and language tests also passed.
The source fingerprint stayed c5269c78c1be75df1b0b6cef355b0ed26c30b5ac869d6aad51a6b39b500bd232.

Overall qualification failed on the catalog's existing exhaustive-directory
regression: http-client-library had no classification. Added its experimental
Linux data-profile test entry, preserving all existing catalog assertions and
adding example guidance. No language/compiler/runtime change was needed.
The failure log establishes the before-fix regression; the original report is
unchanged and still success:false.

Validation after correction:

- `node scripts/test-example-catalog.mjs`: 37 classified directories passed, including actual execution of the HTTP library tests. Initial restricted invocation failed spawning svr with EPERM; rerun under qualification's additional sandbox network permissions passed.
- `node scripts/check-doc-links.mjs`: 365 Markdown files / 1,896 local links passed before final status notes; final link check repeated below.
- `git diff --check`: passed.

The final link stage had not run inside the failed qualifier and is now checked
separately. Full Rust/native tests were not repeated for this catalog/docs-only
fix. A single green frozen-source run remains outstanding; combined evidence is
not relabeled as one. G14 remains partial. Next: retain/review qualification
closure and continue the open client/server capability backlog. Work stays local.

2026-12-07 G14 full restricted-profile qualification passed. Ran
`CARGO_NET_OFFLINE=true python3 scripts/qualify-g14.py` against clean commit
f1b0d6e with sandbox loopback access, workspace Rust toolchains and the corrected
Rust-stage budget. Evidence:
`target/checked-evidence/g14-qualification/20261207T112046.192305Z`.
All 16 stages passed and verification.json reports success:true. Start/end source
SHA-256: 330b2948e3db057bb5717909fd3819d887e582b9f71f8cf35c28f271ba441923.
CLI SHA-256: 2d54a873a1420dd97705d60c7003be092f97dec4376273d6957e86f82f4c727b.

Evidence includes 854 passing Rust tests over all 19 required targets, no
failures/ignored/filtering, 26 passing named Sovra HTTP library tests, independent
CLI peer, exact Rust 1.74 checking, fresh CLI build, formatting, all-target check,
strict Clippy and Node security/language/catalog/link checks. All 37 example
directories were classified. Rust stage: 2197.866 seconds; complete run:
2026-12-07 11:20:46–11:57:32 UTC. The earlier failed reports remain unchanged.

Updated the qualification summary and G14 checklist only after the run finished.
No compiler/runtime/test source changed after qualification. Documentation links
and diff whitespace are rechecked for these evidence notes. No Windows compile
option or other-host runtime qualification was run. This closes the outstanding
Linux loopback rerun, not G14's broader remote/DNS/TLS, streaming, concurrency or
production requirements. Next: review/push the qualified checkpoint and continue
prioritized G14 capability work. These evidence notes remain local until pushed.

2026-12-08 G14 explicit response decoding: recorded acceptance before editing
in `docs/design/G14_RESPONSE_DECODING.md`. The Sovra HTTP library now exposes
body_text and body_json, composing existing body/Base64 decoding, strict UTF-8
and strict JSON. Errors propagate without replacement, normalization or implicit
status/media approval. Raw bytes remain available and repeated reads preserve
response values. No Rust/compiler/language semantics or dependencies changed.
The health probe remains unchanged.

Added consumer tests for Unicode/CRLF byte preservation, empty text, structured
and scalar JSON, repeated reads, schema/Base64/UTF-8 failures, empty/malformed
JSON and duplicate keys. The first test fixture used syntax unsupported by the
current profile (bare Boolean condition and direct qualified-call match); it was
rewritten using the established explicit condition/local-result pattern. No
parser relaxation was made.

Validation:

- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 30 passed (26 existing, four new).
- `python3 scripts/test-http-client-decoding.py`: passed CLI and standalone native execution of all four new test functions. This dedicated fixture removes both copied application and library source before native startup, clears PATH and grants no network authority. Build used workspace Rust, offline dependencies and sandbox network permissions.
- `node scripts/test-example-catalog.mjs`: all 37 classifications passed, including the expanded library tests.
- `node scripts/check-doc-links.mjs`: 366 Markdown files / 1,897 local links passed; external URLs and heading fragments excluded.
- `git diff --check`: passed.

The 2026-12-07 full checkpoint remains evidence for f1b0d6e; this library-only
extension has the focused evidence above, not a fresh full qualification. Other
OS runs and Rust suites were not repeated for unchanged Rust code. G14 remains
partial. Next: continue the remaining reusable client/server capability backlog;
remote/DNS/TLS, streaming and general concurrency remain open. Work is local,
not pushed or merged.

2026-12-08 G14 duplicate-preserving header lookup: acceptance recorded before
implementation in `docs/design/G14_HEADER_LOOKUP.md`. Added header_values to the
Sovra client package using existing byte/array primitives. It matches ASCII HTTP
token names without case sensitivity, returns all raw values in original order,
and preserves empty/binary/duplicate entries. It never joins values or interprets
status, media or credentials. Invalid query tokens return http_header_name.
Every stored pair/name/Base64 value is checked before publication, including
unmatched/later entries. Existing indexed access remains unchanged; protocol
validation of header values remains the host parser's responsibility.

Added valid/invalid source tests covering mixed case, duplicate Set-Cookie values,
0xff, empty values/lists, no matches, allowed token punctuation, invalid query
names, malformed later/unmatched entries and repeated-read preservation. Initial
fixture checks exposed identifier-before-brace parsing ambiguity; explicit
parentheses preserve existing syntax. Four new top-level tests exceeded the
existing 32-test package budget, so assertions were grouped into two valid/invalid
test functions without dropping cases or raising compiler limits.

Validation:

- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 32 passed.
- `python3 scripts/test-http-client-decoding.py`: passed all six selected response-decoding/header-lookup functions in CLI and native execution. Both copied app and library sources were removed, and PATH cleared before native launch. The script's displayed success label was clarified afterward; test behavior was unchanged.
- `node scripts/test-example-catalog.mjs`: all 37 example classifications passed.
- `node scripts/check-doc-links.mjs`: 367 Markdown files / 1,898 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

No Rust/compiler/network or language-semantic changes. Full qualification and
other OS tests were not rerun for this library extension; the prior frozen-source
checkpoint remains separate from these focused results. G14 remains partial.
Next: continue remaining reusable client/server work, preserving explicit limits
and authority. Changes are local, unpushed and unmerged.

2026-12-08 G14 client test-package separation: acceptance recorded before edits
in `docs/design/G14_CLIENT_TEST_PACKAGES.md`. The original consumer had reached
the 32-test compiler allowance. Moved all six response-decoding/header-lookup
tests and their assertion helpers into examples/http-client-responses, leaving
26 request/authority/base-accessor tests in the original package. A comparison
against the committed source verified the moved response-test block is unchanged.
Neither compiler limits nor library behavior changed.

The example catalog now executes both consumers. Qualification adds explicit
response check/test/native stages; the existing positive named-evidence validator
applies to both package test stages. Added runner regressions proving zero-test
response evidence refuses and valid named evidence is retained. The native script
now uses the actual response consumer main rather than rewriting the original
request consumer. It still removes both copied app and library source before
launch and clears PATH.

Validation:

- `target/debug/svr check --experimental-generics --experimental-data examples/http-client-library` and the same command for examples/http-client-responses: passed.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-library`: 26 passed.
- `target/debug/svr test --experimental-generics --experimental-data examples/http-client-responses`: 6 passed; all previous 32 tests remain covered.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 25 passed.
- `python3 scripts/test-http-client-decoding.py`: CLI/native execution of all six response tests passed after removal of copied app/library source and clearing PATH.
- `node scripts/test-example-catalog.mjs`: all 38 classifications passed.
- `node scripts/check-doc-links.mjs`: 369 Markdown files / 1,899 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

Native/catalog checks used sandbox network permissions and the workspace offline
Rust toolchain. Rust/compiler suites and the full 19-stage qualification were
not rerun for this package/test-runner organization change. The historical full
16-stage checkpoint remains separately scoped. G14 is partial; next work returns
to the open reusable client/server capability backlog with room for more tests.
Changes remain local, unpushed and unmerged.

2026-12-09 G14 exact-routing library foundation: acceptance recorded before
implementation in `docs/design/G14_EXACT_ROUTING.md`. Added stdlib/http-routing
with generic Route<T> payload records and select<T> returning Result<Option<T>,
Error>. Tables are bounded to 64 entries; empty query/table keys and duplicate
method/target pairs reject. Whole-table validation precedes successful return,
including malformed entries after an otherwise matching route. Dispatch is exact
and preserves query/case/percent-escape/slash/HEAD distinctions. Keys are opaque;
actual HTTP syntax validation and authority remain the transport's responsibility.
No normalization, callable handler model, middleware or server integration is
implied. The existing HTTP app and all compiler/runtime behavior are unchanged.

The new independent consumer runs five tests for mixed/empty tables, generic
String payloads, exact distinctions, repeated reads, late invalid/duplicate keys
and 64/65 boundaries. The native script executes the same tests through the CLI
and standalone executable, then removes both copied app/library source and clears
PATH before native startup. The catalog classifies the example; qualification
adds routing check/test/native stages with strict named execution evidence.

Validation:

- `target/debug/svr test --experimental-generics --experimental-data examples/http-routing`: 5 passed.
- `python3 scripts/test-http-routing.py`: CLI/native consumer passed after source removal/PATH clearing.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 26 passed, including refusal of empty successful-exit routing test evidence.
- `node scripts/test-example-catalog.mjs`: all 39 classifications passed.
- `node scripts/check-doc-links.mjs`: 372 Markdown files / 1,903 local links passed; external URLs and heading fragments excluded.
- `git diff --check`: passed.

Native/catalog execution used sandbox network permissions and workspace offline
Rust tools. No dependencies or language semantics were introduced. Rust/compiler
suites, other OS runs and the expanded 22-stage full qualification were not
repeated for this new source-library foundation. G14 remains partial. Next is
reference-server integration preserving existing dispatch semantics, then broader
routing/middleware work. Changes are local, unpushed and unmerged.

2026-12-09 G14 reference-server routing integration: acceptance recorded in
`docs/design/G14_ROUTING_SERVER_INTEGRATION.md` before editing. The HTTP example
now imports the local routing package and selects existing health/echo/failure
handler IDs through its bounded table. Entries use the current validated request
method, preserving the example's target-only handler behavior for every admitted
method. External HTTP access policy remains responsible for method restrictions.
No target normalization, new authority, middleware or compiler/runtime changes.

Both server integration fixtures now copy the real routing package and rewrite
the dependency to their local fixture path. The authentication fixture's existing
test-only identity handler injection now anchors on the routed health branch.
A source-level compatibility test exercises six methods (including PUT, DELETE,
OPTIONS) on health/echo and exact-query misses without transport policy narrowing.
Existing independent peers retain GET/HEAD, JSON body framing, admission refusal,
route miss and handler-error expectations.

Validation:

- `target/debug/svr check --experimental-generics --experimental-data examples/http-loopback/app`: passed.
- `cargo test --offline --locked --test http_server_v4 sovra_cli_dispatches_http_json_routes_and_handler_failures -- --nocapture`: passed.
- `cargo test --offline --locked --test http_server_v4 native_http_handlers_run_without_project_or_node -- --nocapture`: passed (91.79 seconds).
- `cargo test --offline --locked --test http_server_v4 routing_integration_preserves_target_only_handler_selection`: passed; one source test covers 18 dispatch assertions.
- `cargo test --offline --locked --test http_authenticated_server_v4 cli_delegates_authentication_and_recovers_after_credential_and_permission_refusal`: passed.
- `cargo test --offline --locked --test http_authenticated_server_v4 native_delegates_authentication_without_project_node_or_embedded_credentials`: passed (92.23 seconds).
- `cargo test --offline --locked --test http_server_v4 cli_runs_bounded_one_and_eight_slot_pools` and `cli_drives_graceful_completion_and_forced_shutdown`: both passed.
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`, `cargo +1.74.0 check --offline --locked --all-targets`, and `cargo fmt --all -- --check`: passed.
- `node scripts/test-example-catalog.mjs`: 39 classifications passed.
- `node scripts/check-doc-links.mjs`: 373 Markdown files / 1,903 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

Socket tests used sandbox network permissions. Native server fixtures delete app
source and clear PATH; their copied routing dependency remains in the fixture,
so these runs do not prove removal of the complete dependency tree. The separate
routing-consumer native test from the preceding slice covers that property for
its consumer. Full qualification, relocated/signal-native variants and other OS
runs were not repeated. G14 remains partial; next is reusable server request/
response handling and middleware planning under explicit behavior contracts.
Changes remain local, unpushed and unmerged.

2026-12-09 G14 native routing dependency-source removal: strengthened the two
existing ordinary/authenticated native HTTP tests under the acceptance recorded
in `docs/design/G14_ROUTING_SERVER_INTEGRATION.md`. Both now delete the copied
routing dependency as well as the application before launching with PATH cleared.
Existing independent peer assertions remain unchanged. Runtime policy, external
Python authentication verifier and credential fixtures remain available. No
compiler, runtime, application behavior or language semantics changed.

Validation (workspace offline Rust tools; socket tests granted sandbox network access):

- `cargo test --offline --locked --test http_server_v4 native_http_handlers_run_without_project_or_node -- --nocapture`: 1 passed, 26 filtered out (95.88 seconds).
- `cargo test --offline --locked --test http_authenticated_server_v4 native_delegates_authentication_without_project_node_or_embedded_credentials -- --nocapture`: 1 passed, 2 filtered out (96.19 seconds).
- `cargo clippy --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --test http_server_v4 --test http_authenticated_server_v4`: passed.
- `cargo fmt --all -- --check`: passed.

These results close source-dependency availability for these two native paths
only. Full qualification, native signal/relocation/pool variants and other OS
runs were not repeated. The earlier full qualification checkpoint does not cover
this change. G14 remains partial; reusable server request/response handling and
middleware planning remain next under explicit behavior contracts. Local work;
not pushed or merged.

Documentation verification: `node scripts/check-doc-links.mjs` passed (373 Markdown
files / 1,903 local links; external URLs and fragments excluded); `git diff --check`
passed.

2026-12-10 G14 pure server request readers: acceptance recorded first in
`docs/design/G14_SERVER_REQUEST_LIBRARY.md`. Added `stdlib/http-server` with
method/target and explicit bytes/text/JSON body readers. Selected missing/null/
wrongly typed fields refuse with `http_request_value`; empty dispatch keys refuse.
Raw method/target strings remain exact. Existing strict decoder errors propagate
with their codes/messages/offsets. No HTTP syntax validation, authentication,
whole-envelope validation, media inference or authority is implied.

A separate fixture package imports the library. Five named tests cover repeated
immutable reads, exact dispatch keys, Unicode/CRLF, binary and empty bodies,
invalid field/container types, decoder error preservation and JSON values.
The reusable Python harness requires all five named passes, runs the CLI and
builds a native consumer that executes the same assertions after both copied
source trees are removed and PATH is cleared. Qualification now includes that
harness as a 23rd stage; no new full frozen-source run is claimed.

Initial fixture checks exposed unsupported shortened imported calls and standalone
statement blocks; corrected the fixture to established qualified calls and flat
statements. No compiler or language semantics were changed. Reference-server
integration and response construction remain next; existing app behavior is
unchanged. G14 remains partial.

Validation:

- `target/debug/svr check --experimental-generics --experimental-data tests/fixtures/http-server-library`: passed.
- `target/debug/svr test --experimental-generics --experimental-data tests/fixtures/http-server-library`: 5 passed, 0 failed.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 26 passed.
- `node scripts/check-doc-links.mjs`: 375 Markdown files / 1,905 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

Full Rust/compiler suites, live HTTP regression suites, expanded frozen-source
qualification and other operating systems were not rerun for this pure-library
addition. No dependencies or host operations were added. Work remains local,
unpushed and unmerged.

Native consumer result: `python3 scripts/test-http-server-library.py` passed all
five named source tests, CLI execution and native execution after app/library
source deletion and PATH clearing, using offline workspace Rust tools. A later
fixture indentation-only cleanup also passed the source check and all five tests.

2026-12-10 G14 server request-reader integration: recorded acceptance in
`docs/design/G14_SERVER_REQUEST_LIBRARY.md` before editing. The HTTP reference
app now imports the reusable request package for method, target and JSON echo
body decoding. Removed the app's permissive field/text helpers. Valid host request
behavior remains the same; direct malformed handler inputs now return explicit
field errors. The existing serving loop still converts handler failures to its
JSON 500 reply. Routing, framing, access policy and authentication are unchanged.

Ordinary/authenticated fixtures copy the new dependency and remove it alongside
the app and routing library before their source-free native launches. A new
source-level handler test covers null/missing/wrongly typed fields. Inspection
also found operator lifecycle fixtures compiling the real app as a standalone
source without its declared dependencies: the idle-stop test reproduced E3124
before the fixture fix. These two tests now compile a copied real package graph,
without weakening their stop/drain/expiry assertions.

Validation:

- `target/debug/svr check --experimental-generics --experimental-data examples/http-loopback/app`: passed.
- `cargo test --offline --locked --test http_server_v4 request_readers_refuse_malformed_handler_inputs`: 1 passed (five malformed input cases).
- `cargo test --offline --locked --test http_server_v4 routing_integration_preserves_target_only_handler_selection`: 1 passed (18 dispatch assertions).
- `cargo test --offline --locked --test http_server_v4 sovra_cli_dispatches_http_json_routes_and_handler_failures`: 1 passed.
- `cargo test --offline --locked --test http_authenticated_server_v4 cli_delegates_authentication_and_recovers_after_credential_and_permission_refusal`: 1 passed.
- `cargo test --offline --locked --test network_host_v4 operator_source`: 2 passed after the package fixture repair.
- `cargo clippy --offline --locked --test network_host_v4 --test http_server_v4 --test http_authenticated_server_v4 --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --test network_host_v4 --test http_server_v4 --test http_authenticated_server_v4`: passed.
- `cargo fmt --all -- --check`: passed.
- `node scripts/test-example-catalog.mjs`: 39 classifications passed.
- `node scripts/check-doc-links.mjs`: 375 Markdown files / 1,906 local links passed (external URLs and fragments excluded).
- `git diff --check`: passed.

Initial socket runs were blocked by sandbox EPERM and rerun with network access.
Initial native attempts exposed a copied library directory colliding with the
existing executable name; renamed the fixture directory to `http-server-library`.
External runtime policy and the authentication Python verifier/credentials remain
required. Full frozen-source qualification, native signal/relocation/pool variants
and other OS runs were not repeated. G14 remains partial; reusable response
construction is next. No compiler/runtime/language changes. Local, unpushed work.

Native results after correcting the fixture directory:

- `cargo test --offline --locked --test http_server_v4 native_http_handlers_run_without_project_or_node -- --nocapture`: 1 passed, 27 filtered out (102.23 seconds).
- `cargo test --offline --locked --test http_authenticated_server_v4 native_delegates_authentication_without_project_node_or_embedded_credentials -- --nocapture`: 1 passed, 2 filtered out (102.60 seconds).

Both ran after deleting the app, routing library and request-reader library,
with PATH cleared; external policy/authentication fixtures stayed available.

2026-12-10 G14 pure response construction: acceptance recorded before editing in
`docs/design/G14_SERVER_RESPONSE_LIBRARY.md`. Added the registered response module
to `stdlib/http-server`, exposing bytes/text/JSON constructors with fixed media
types and status/headers/Base64-body descriptors. No host call or network authority
is introduced. Final statuses outside 200..599 refuse; 204/205/304 reject nonempty
bodies without discarding data. The host still independently validates responses
and owns framing, HEAD handling, limits and I/O. Server response integration is
not included in this slice.

The separate consumer now has ten named tests: five existing request tests plus
exact binary/text/JSON descriptors, repeated immutable construction, invalid
statuses and bodyless acceptance/refusal. The native entry point calls all ten.
Copied server/operator fixtures now include the newly registered module. The
qualification harness checks the complete ten-name result and count; its stage
count remains 23. Initial fixture syntax used an unsupported unary negative
literal; changed it to established subtraction syntax, without compiler changes.

Validation:

- `target/debug/svr test --experimental-generics --experimental-data tests/fixtures/http-server-library`: 10 passed, 0 failed.
- `cargo test --offline --locked --test http_server_v4 routing_integration_preserves_target_only_handler_selection`: 1 passed.
- `cargo test --offline --locked --test http_authenticated_server_v4 cli_delegates_authentication_and_recovers_after_credential_and_permission_refusal`: 1 passed.
- `cargo test --offline --locked --test network_host_v4 operator_source`: 2 passed.
- `cargo clippy --offline --locked --test network_host_v4 --test http_server_v4 --test http_authenticated_server_v4 --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --test network_host_v4 --test http_server_v4 --test http_authenticated_server_v4`: passed.
- `cargo fmt --all -- --check`: passed.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 26 passed.
- `node scripts/check-doc-links.mjs`: 376 Markdown files / 1,907 local links passed; external URLs and heading fragments excluded.
- `git diff --check`: passed.

Socket tests used sandbox network access; compiler/native tools use the offline
workspace Rust installation. No new dependency, compiler/runtime, language or
reference-server response behavior changes. Full frozen-source qualification,
live native server suites and other OS runs were not repeated. G14 remains
partial; response integration is next. Local, unpushed and unmerged work.

`python3 scripts/test-http-server-library.py` passed: ten named source tests,
CLI execution and all ten behaviors in native execution after deleting app and
library source and clearing PATH. A subsequent edit corrected only the harness's
final success-message spelling.

2026-12-12 G14 reference-server response integration: completed the slice begun
2026-12-11 under acceptance recorded in `docs/design/G14_SERVER_RESPONSE_LIBRARY.md`.
The app now uses `server::response::json` for outgoing descriptors and adds
version/op/handle through JSON map operations. The application retains its
Reply<String> interface, explicitly parses its JSON payload, and performs the
host call itself. Removed duplicated status/header/Base64 construction. Trusted
host framing, handle validation, resource limits and I/O remain unchanged.

A new pure command test checks exact descriptor/command fields, repeated reads,
unchanged reply input, invalid JSON/status/bodyless rejection and malformed handle
JSON refusal. Valid independent HTTP cases preserve Content-Type, HEAD lengths,
JSON echo, route misses and handler-error recovery. Authentication and operator
lifecycle tests retain their prior expectations. No new authority, dependencies,
compiler/runtime behavior or language semantics.

Validation (offline workspace Rust tools; network permission for socket fixtures):

- `target/debug/svr check --experimental-generics --experimental-data examples/http-loopback/app`: passed before integration tests.
- `cargo test --offline --locked --test http_server_v4 response_constructor_builds_commands_and_refuses_invalid_payloads`: 1 passed, containing two executed source tests.
- `cargo test --offline --locked --test http_server_v4 sovra_cli_dispatches_http_json_routes_and_handler_failures`: 1 passed.
- `cargo test --offline --locked --test http_authenticated_server_v4 cli_delegates_authentication_and_recovers_after_credential_and_permission_refusal`: 1 passed.
- `cargo test --offline --locked --test network_host_v4 operator_source`: 2 passed.
- `cargo clippy --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4 --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4`: passed.
- `cargo fmt --all -- --check`: passed.
- `node scripts/check-doc-links.mjs`: 376 Markdown files / 1,907 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

Full frozen-source qualification, native signal/relocation/pool variants and
other OS runs were not repeated. External runtime policy and authentication
Python verifier/credential fixtures remain required. G14 remains partial;
next is a bounded middleware design using existing language capabilities and
explicit authority boundaries. Work remains local, unpushed and unmerged.

Native integration results:

- `cargo test --offline --locked --test http_server_v4 native_http_handlers_run_without_project_or_node -- --nocapture`: 1 passed, 28 filtered out (77.00 seconds).
- `cargo test --offline --locked --test http_authenticated_server_v4 native_delegates_authentication_without_project_node_or_embedded_credentials -- --nocapture`: 1 passed, 2 filtered out (77.27 seconds).

Both executed after deleting app and both library sources and clearing PATH;
external runtime policy and authentication fixtures stayed available.

2026-12-12 G14 middleware foundation: inspected the language's named-call limits
and recorded acceptance before implementation in `docs/design/G14_MIDDLEWARE.md`.
Added a local pure Sovra `http-middleware` package depending on existing server
helpers. `limit_body` returns None to continue or a JSON 413 descriptor to stop;
negative configuration and malformed request/codec inputs return errors. It counts
decoded bytes inclusively, preserving input and existing resource errors.

This is an application gate after receive: the host already admitted/read the
body. It provides no transport allocation protection, authentication, pre-body
admission, streaming, new authority or callback semantics. Application code must
sequence stages and return early explicitly. Reference-server behavior is unchanged.
The design records remaining live integration/composition work and governance
requirements for any future first-class callable semantics.

A separate consumer tests byte/Unicode/binary boundaries, zero/negative limits,
exact 413 descriptors, repeated immutable reads, malformed fields/Base64 and
short-circuit behavior. An oversized malformed JSON payload skips handler parsing;
a small malformed payload reaches the handler and fails, while valid small JSON
produces 200. The qualification runner includes this harness as stage 24 without
claiming a new frozen-source checkpoint.

Validation:

- `target/debug/svr check --experimental-generics --experimental-data tests/fixtures/http-middleware`: passed.
- `target/debug/svr test --experimental-generics --experimental-data tests/fixtures/http-middleware`: 5 passed, 0 failed.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 26 passed.
- `node scripts/check-doc-links.mjs`: 378 Markdown files / 1,911 local links passed; external URLs and heading fragments excluded.
- `git diff --check`: passed.

No compiler/runtime/host changes or external dependency were introduced. Rust
suites, live server regressions, full qualification and other operating systems
were not rerun for this isolated pure package. G14 remains partial; next is an
explicit reference-app body policy with independent HTTP integration acceptance.
Changes are local, unpushed and unmerged.

`python3 scripts/test-http-middleware.py`: passed all five named source tests,
CLI execution and the same five behaviors through the native executable after
removing the app and both dependency source trees and clearing PATH. Native
compilation used the offline workspace Rust tools.

2026-12-12 G14 application middleware integration: recorded acceptance before
editing in `docs/design/G14_MIDDLEWARE.md`. The reference server now explicitly
applies a 1,024-byte decoded-body limit after host receive/authentication and
before handlers. Inclusive accepted bodies retain prior routing; oversized bodies
use the middleware's JSON 413 descriptor without parsing the handler payload.
Small malformed echo payloads retain the existing JSON 500 response. This is a
post-receive demo application policy, not upload-allocation protection or a host
limit change. The policy applies to all admitted requests.

The app now separates descriptor-to-host-command composition so middleware and
handler descriptors share the same trusted host call. Server/authentication/
operator fixtures include the transitive middleware package, rewriting its local
server dependency to the existing copied server library. Source-free native tests
also delete the middleware package. The independent peer adds exact-limit Unicode
JSON (1,024 bytes, 200), oversized malformed JSON (1,025 bytes, 413) and small
malformed JSON (500). Fixture request count increases by those three cases only;
the app's demonstration count stays unchanged.

Validation (offline workspace Rust tools; socket fixtures granted network access):

- `target/debug/svr check --experimental-generics --experimental-data examples/http-loopback/app`: passed.
- `cargo test --offline --locked --test http_server_v4 sovra_cli_dispatches_http_json_routes_and_handler_failures`: 1 passed, including all new peer cases.
- `cargo test --offline --locked --test http_server_v4 response_constructor_builds_commands_and_refuses_invalid_payloads`: 1 passed (two source tests).
- `cargo test --offline --locked --test http_authenticated_server_v4 cli_delegates_authentication_and_recovers_after_credential_and_permission_refusal`: 1 passed.
- `cargo test --offline --locked --test network_host_v4 operator_source`: 2 passed.
- `cargo clippy --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4 --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4`: passed.
- `cargo fmt --all -- --check`: passed.
- `node scripts/check-doc-links.mjs`: 378 Markdown files / 1,911 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

No compiler/runtime/host/language changes or external dependencies. Full
frozen-source qualification, native signal/relocation/pool variants and other OS
runs were not repeated. External runtime policy and Python authentication verifier/
credential fixtures remain required. G14 remains partial. Next is the expanded
frozen-source G14 qualification checkpoint before further API expansion. Changes
remain local, unpushed and unmerged.

Native integration results:

- `cargo test --offline --locked --test http_server_v4 native_http_handlers_run_without_project_or_node -- --nocapture`: 1 passed, 28 filtered out (80.72 seconds), including the three new independent payload cases.
- `cargo test --offline --locked --test http_authenticated_server_v4 native_delegates_authentication_without_project_node_or_embedded_credentials -- --nocapture`: 1 passed, 2 filtered out (80.71 seconds).

Both native paths remove the app, routing, server-helper and middleware sources
and clear PATH before startup; external policy/authentication fixtures remain.

2026-12-12 expanded G14 qualification: `python3 scripts/qualify-g14.py` passed
all 24 stages against clean source commit `5ef4cf2`, with offline workspace Rust
tools and sandbox network access for loopback tests. Evidence retained under
`target/checked-evidence/g14-qualification/20261212T081917.401269Z`.
Source SHA-256 at start, every stage and finish:
`7894e2cd7fdef14ecaa4c8c22a503ac0095583e4820649b23cad4c609ae58bc9`.
CLI SHA-256: `2d54a873a1420dd97705d60c7003be092f97dec4376273d6957e86f82f4c727b`.
Run time 08:19:17–08:58:35 UTC; Rust stage 2,045.697 seconds.

All 857 Rust tests across 19 mandatory targets passed; none failed, ignored or
filtered. All-target check, strict Clippy, formatting, exact Rust 1.74 check and
fresh CLI build passed. Client26/response6/routing5/server-helper10/middleware5
source tests and their configured CLI/native consumers passed. Native lifecycle,
signal and relocated-offline paths passed. Node compiler-security, language tests,
39-directory catalog and 378-Markdown/1,911-local-link checks passed.
The harness's 26 unit tests also passed before the full run:
`python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`.

No implementation fix was needed during this run; source remained unchanged.
Updated qualification/checklist evidence afterward only. This qualifies the
experimental Linux subset, not all G14 or production/multiplatform readiness.
Windows compile/runtime, macOS, mobile/browser, remote/DNS/TLS and broader server
capabilities remain open. External auth verifier/runtime policy requirements
remain. Next: choose the next unmet G14 capability from the completion contract.
Local documentation commit only; no push or merge.

2026-12-12 G14 received-request header lookup: reviewed the remaining A09
middleware gap and recorded acceptance first in `docs/design/G14_REQUEST_HEADERS.md`.
Added `server::request::header_values` for the host's name/value object arrays,
not response header pairs. It matches ASCII HTTP token names case-insensitively,
preserves duplicate order and raw/empty/binary values, and validates every entry
before returning matches. Invalid query names use `http_header_name`; malformed
fields/names use `http_request_value`; Base64 errors propagate. The 64-header
ceiling matches the current host parser maximum and uses `http_request_headers`
for excess. Unrelated object fields are ignored; whole-envelope and field-value
protocol validation remain host responsibilities.

This introduces no host call or authority, trailer merging, authentication or
redaction change. Published headers cannot restore redacted credentials; synthetic
JSON is not trusted identity metadata. Existing private ASCII token/folding logic
was adapted from the client helper to retain matching conventions without adding
a client-library dependency to the server package. Live server behavior is unchanged.

Five new consumer tests cover mixed/duplicate/empty/binary values, misses,
repeated unchanged inputs, invalid query names/entry shapes, late unmatched codec
errors and 64/65 limits. The existing server harness now requires and executes
fifteen named tests. Qualification remains 24 stages; the full `5ef4cf2` checkpoint
is historical evidence for its exact source, not this later addition.

Validation:

- `target/debug/svr test --experimental-generics --experimental-data tests/fixtures/http-server-library`: 15 passed, 0 failed.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 26 passed.
- `node scripts/check-doc-links.mjs`: 379 Markdown files / 1,914 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

Rust/compiler suites, live HTTP regressions, full qualification and other OS
runs were not repeated for this pure-library addition. G14 remains partial;
next is an explicit header-driven middleware consumer under its own behavior
contract. Work remains local, unpushed and unmerged.

`python3 scripts/test-http-server-library.py`: passed all fifteen named source
tests, CLI execution and native execution after deleting app/library sources and
clearing PATH. Native compilation used offline workspace Rust tools.

2026-12-12 G14 exact Content-Type middleware: recorded acceptance first in
`docs/design/G14_CONTENT_TYPE_GATE.md`. Added `require_content_type_exact` using
the request header lookup. One byte-exact value continues, missing/mismatched
values return JSON 415, and duplicate values return JSON 400 even when identical.
Empty expected configuration returns `http_middleware_type`; malformed metadata
and codec errors propagate before any decision. Inputs remain unchanged.

This is opt-in application policy, not media-type parsing: header-name case is
ignored but value case/parameters/whitespace are exact. Documented that valid
alternative media-type spellings may be refused. The helper performs no host
call, body parsing, sniffing, authentication or pre-body admission. The reference
server does not enable it, preserving clients that omit Content-Type. General
media-type matching and explicit route integration remain separate tasks.

Five new source tests extend the consumer to ten, covering exact/repeated reads,
missing/empty/binary/mismatched values, casing/parameters, duplicates, invalid
configuration, malformed/late headers, complete codec-error propagation and
short-circuit sequencing. Rejected media avoids JSON handler parsing; matching
media with malformed JSON still fails in the handler; matching valid JSON succeeds.
The existing native harness requires all ten named passes and executes all ten
through the CLI/native entry point.

Validation:

- `target/debug/svr test --experimental-generics --experimental-data tests/fixtures/http-middleware`: 10 passed, 0 failed; the harness subsequently reran all ten with the added late-codec assertion.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 26 passed.
- `node scripts/check-doc-links.mjs`: 380 Markdown files / 1,916 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

No compiler/runtime/language/authority changes or new external dependencies.
Rust suites, live server regressions, full qualification and other OS runs were
not repeated for this pure helper. The 24-stage `5ef4cf2` qualification remains
valid for its original snapshot only. G14 remains partial; next is an explicit
opt-in route consumer with independent HTTP acceptance. Local, unpushed work.

`python3 scripts/test-http-middleware.py`: passed all ten named source tests,
CLI execution and native execution after deleting app and both dependency source
trees and clearing PATH. Native compilation used offline workspace Rust tools.

2026-12-12 G14 explicit Content-Type route integration: acceptance recorded before
editing in `docs/design/G14_CONTENT_TYPE_GATE.md`. Added exact `/json` as an echo
route with the media gate, after the existing 1,024-byte application body gate and
host receive/authentication. The external example target allowlist now explicitly
includes `/json`; no grants are embedded. `/echo` retains omitted-Content-Type
compatibility. This is exact application policy, not semantic MIME parsing.

The independent ordinary-server peer now covers eight new cases: mixed-case
header-name success, missing/mismatched media, identical duplicate headers,
value-case/parameter distinctions, matching malformed JSON and oversized missing-
media payloads. It verifies JSON status/body/framing; 413 precedes media refusal,
415/400 precede handler parsing, and matching malformed JSON yields the existing
500. The test fixture handles eight more connections; the app's demo count is
unchanged. Existing legacy routes/authentication/lifecycle assertions remain.

Validation (offline workspace Rust; socket tests granted network access):

- `target/debug/svr check --experimental-generics --experimental-data examples/http-loopback/app`: passed.
- `cargo test --offline --locked --test http_server_v4 sovra_cli_dispatches_http_json_routes_and_handler_failures`: 1 passed, including eight new independent cases.
- `cargo test --offline --locked --test http_authenticated_server_v4 cli_delegates_authentication_and_recovers_after_credential_and_permission_refusal`: 1 passed.
- `cargo test --offline --locked --test network_host_v4 operator_source`: 2 passed.
- `cargo clippy --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4 --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4`: passed.
- `cargo fmt --all -- --check`: passed.
- `node scripts/check-doc-links.mjs`: 380 Markdown files / 1,916 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

No compiler/runtime/language changes, new dependencies or implicit authority.
Full qualification, native signal/relocation/pool variants and other OS runs were
not repeated. External policy and Python authentication verifier/credentials
remain required. G14 remains partial; semantic media-type matching and broader
A09 capabilities remain open. The previous full checkpoint covers `5ef4cf2`, not
these later edits. Local work, unpushed and unmerged.

Native results:

- `cargo test --offline --locked --test http_server_v4 native_http_handlers_run_without_project_or_node -- --nocapture`: 1 passed, 28 filtered out (78.49 seconds), including all eight new `/json` peer cases.
- `cargo test --offline --locked --test http_authenticated_server_v4 native_delegates_authentication_without_project_node_or_embedded_credentials -- --nocapture`: 1 passed, 2 filtered out (79.14 seconds).

Both remove app/routing/server-helper/middleware sources and clear PATH before
startup; external runtime policy and authentication fixtures stay available.

2026-12-12 G14 restricted JSON media gate: reviewed primary RFC 9110 media-type,
parameter and whitespace rules and RFC 8259 JSON registration. Recorded acceptance
before editing in `docs/design/G14_JSON_MEDIA_GATE.md`. Added separate opt-in
`require_json_content_type`, accepting case-insensitive application/json and one
optional unescaped token/quoted UTF-8 charset parameter, with SP/HTAB only at
explicit boundaries. The scanner requires the entire value and caps it at 256
bytes. Missing/unsupported values produce 415; duplicate headers produce 400;
header metadata/codec errors propagate. Existing exact gate and live `/json`
route behavior are unchanged.

RFC 8259 defines no JSON charset parameter: the helper is restricted compatibility
policy, not charset negotiation/transcoding or a complete MIME parser. Other
parameters, repeated parameters, quoted escapes and suffix types remain outside
its documented profile. No host call, body parsing or authority is introduced.

Five new named tests extend the independent middleware consumer to fifteen. They
cover casing, whitespace, token/quoted charset, malformed/trailing/parameter
confusion, binary values, 256/257 boundaries, duplicate/malformed headers, late
codec-error propagation, input preservation and explicit short-circuiting.

Validation:

- `target/debug/svr test --experimental-generics --experimental-data tests/fixtures/http-middleware`: 15 passed, 0 failed; the harness reran all fifteen after adding duplicate/malformed-header assertions.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 26 passed.
- `node scripts/check-doc-links.mjs`: 381 Markdown files / 1,918 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

No compiler/runtime/language changes or external dependency. Rust suites, live
HTTP regressions, full qualification and other OS runs were not repeated for
this isolated opt-in helper. G14 remains partial; explicit route adoption and
broader A09 capabilities remain open. Historical `5ef4cf2` full evidence does not
cover these later edits. Changes remain local, unpushed and unmerged.

`python3 scripts/test-http-middleware.py`: passed all fifteen named source tests,
CLI execution and native execution after deleting app/dependency source trees
and clearing PATH. Native compilation used offline workspace Rust tools.

2026-12-12 G14 restricted media route adoption: recorded acceptance before edits
in `docs/design/G14_JSON_MEDIA_GATE.md`. Added `/json-media` as a separate echo
alias using the JSON media gate after the existing 1,024-byte body gate. External
example target policy explicitly grants the new route; no embedded grants or
host changes. Byte-exact `/json` and legacy `/echo` remain unchanged.

The independent ordinary HTTP peer retains all prior cases and adds ten profile
cases: type casing, quoted UTF-8, unsupported charset, duplicate parameters,
duplicate headers, absent media, valid media with malformed JSON, 413 precedence,
and exact 256/257-byte media values with internal whitespace. Fixture connection
count increases by ten; the app's demonstration count is unchanged. General MIME
parsing, charset negotiation and transcoding are not implied.

Validation (offline Rust tools; socket fixtures granted network access):

- `target/debug/svr check --experimental-generics --experimental-data examples/http-loopback/app`: passed.
- `cargo test --offline --locked --test http_server_v4 sovra_cli_dispatches_http_json_routes_and_handler_failures`: 1 passed, including all ten new peer cases and prior route cases.
- `cargo test --offline --locked --test http_authenticated_server_v4 cli_delegates_authentication_and_recovers_after_credential_and_permission_refusal`: 1 passed.
- `cargo test --offline --locked --test network_host_v4 operator_source`: 2 passed.
- `cargo clippy --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4 --all-features -- -D warnings`: passed.
- `cargo +1.74.0 check --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4`: passed.
- `cargo fmt --all -- --check`: passed.
- `node scripts/check-doc-links.mjs`: 381 Markdown files / 1,918 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

No compiler/runtime/language changes or new dependencies. Full qualification,
native signal/relocation/pool variants and other OS runs were not repeated.
External runtime policy and Python authentication verifier/credential fixtures
remain required. G14 remains partial; broader A09 protocol/transport and production
capabilities remain open. The full `5ef4cf2` checkpoint does not cover later edits.
Local work, unpushed and unmerged.

Native results:

- `cargo test --offline --locked --test http_server_v4 native_http_handlers_run_without_project_or_node -- --nocapture`: 1 passed, 28 filtered out (82.17 seconds), including all ten new media-route cases.
- `cargo test --offline --locked --test http_authenticated_server_v4 native_delegates_authentication_without_project_node_or_embedded_credentials -- --nocapture`: 1 passed, 2 filtered out (82.68 seconds).

Both native paths delete app/routing/server-helper/middleware sources and clear
PATH before startup, retaining external runtime policy and authentication fixtures.

2026-12-13 G14 form-query reader completion: collected the successful native
result from the slice started 2026-12-12. Acceptance was recorded before editing
in `docs/design/G14_FORM_QUERY.md`. Added `server::request::form_query` with typed
ordered name/value records. It splits the raw query before decoding, ignores
empty segments, preserves duplicate/empty fields, decodes percent escapes once,
explicitly treats plus as space, and requires strict UTF-8. Path routing remains
raw and unchanged. Invalid escapes/raw fragments report original target byte
offsets; UTF-8 errors retain decoded-component offsets. Late errors publish no
partial result. This is not URL validation, sanitization or authorization.

The initial 1,024-byte proposal failed its real boundary test with VM
Materialization(NodeLimit), including an array-scan variant. Narrowed the new
helper to 256 complete UTF-8 target bytes and 32 nonempty query fields rather
than changing compiler budgets. Both accepted/exceeded boundaries and a full
256-byte target with a long decoded value now pass. Larger-query support remains
open; narrower caller budgets can still refuse. No existing helper behavior changed.

Six new named consumer tests bring the server-library suite to twenty-one:
absent/empty queries, ordered duplicates and empty fields, plus/encoded delimiter/
Unicode/single decoding, malformed escapes/fragments, UTF-8/field errors and
resource boundaries. The harness requires all twenty-one named passes and invokes
the same tests through CLI and native entry points.

Validation:

- `target/debug/svr test --experimental-generics --experimental-data tests/fixtures/http-server-library`: 21 passed, 0 failed after the cap revision and maximum-value assertion.
- `python3 scripts/test-http-server-library.py`: all 21 named tests, CLI execution and native execution passed after app/library source removal and PATH clearing; retained log `/tmp/sovra-form-query.log`. Native compilation used offline workspace Rust tools.
- `python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py`: 26 passed during the slice.
- `node scripts/check-doc-links.mjs`: 382 Markdown files / 1,920 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

No new dependencies, host operations or compiler/runtime/language semantics.
Rust suites, live server integration, full qualification and other OS runs were
not repeated for the pure helper. The historical full `5ef4cf2` checkpoint does
not cover this addition. G14 remains partial; next is a deliberate query-consuming
application example while preserving exact routing/authority boundaries. Local,
unpushed and unmerged work.

2026-12-13 G14 query-inspection endpoint: recorded acceptance before editing in
`docs/design/G14_FORM_QUERY.md`. Added `/query` and the explicit raw `/query?`
prefix to application dispatch, without path decoding/normalization. The handler
returns ordered JSON [name,value] arrays. Known query-encoding/UTF-8 errors map to
fixed JSON 400, query-limit errors to 414, and other recoverable errors propagate
to existing handler recovery. External policy still admits the complete raw target
before decoding; the example grants only `/query` and a duplicate-tag sample.

Independent fixtures explicitly grant test query strings and retain a denied
equivalent lowercase-percent spelling. Eight new peer cases cover empty fields,
duplicates, plus/escaped delimiters, Unicode, raw-authority distinction, invalid
decoded UTF-8 and a 33-field limit. Prior routes/authentication/lifecycle assertions
remain. The test connection count changes; app demonstration count stays unchanged.

Initial CLI/native attempts correctly refused an invalid fixture policy: malformed
percent escapes and target grants above 256 bytes are already forbidden by the
host. Replaced those grants with valid escapes producing invalid UTF-8 and a
33-field target inside the host bound; no host policy was weakened. Clippy also
caught nested formatting in the test grant construction; fixed it and reran lint
and the CLI peer. Initial failed logs remain in /tmp/sovra-query-route-*.

Validation (offline workspace Rust; network permission for socket fixtures):

- `target/debug/svr check --experimental-generics --experimental-data examples/http-loopback/app`: passed.
- `cargo test --offline --locked --test http_server_v4 sovra_cli_dispatches_http_json_routes_and_handler_failures`: passed after fixture correction and again after the lint-only formatting correction.
- `cargo test --offline --locked --test http_server_v4 routing_integration_preserves_target_only_handler_selection`: 1 passed.
- `cargo test --offline --locked --test http_authenticated_server_v4 cli_delegates_authentication_and_recovers_after_credential_and_permission_refusal`: 1 passed.
- `cargo test --offline --locked --test network_host_v4 operator_source`: 2 passed.
- `cargo clippy --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4 --all-features -- -D warnings`: passed after formatting correction.
- `cargo +1.74.0 check --offline --locked --test http_server_v4 --test http_authenticated_server_v4 --test network_host_v4`: passed.
- `cargo fmt --all -- --check`: passed.
- `node scripts/check-doc-links.mjs`: 382 Markdown files / 1,920 local links passed; external URLs and fragments excluded.
- `git diff --check`: passed.

No compiler/runtime/language changes or new external dependencies. Full
qualification, native signal/relocation/pool variants and other OS runs were not
repeated. External runtime policy and Python auth verifier/credentials remain
required. G14 remains partial; the full `5ef4cf2` evidence covers its original
snapshot only. Local, unpushed and unmerged work.

Native results:

- `cargo test --offline --locked --test http_server_v4 native_http_handlers_run_without_project_or_node -- --nocapture`: corrected fixture passed (1 passed, 28 filtered out, 98.05 seconds); all eight query peer cases and previous route cases ran. The subsequent lint-only string-construction edit produces the same grants and passed the CLI peer again.
- `cargo test --offline --locked --test http_authenticated_server_v4 native_delegates_authentication_without_project_node_or_embedded_credentials -- --nocapture`: 1 passed, 2 filtered out (103.18 seconds).

Native launches delete app/routing/server-helper/middleware source and clear PATH,
retaining external policy/authentication fixtures.

2026-12-13 G14 TLS/remote transport assessment: reviewed Cargo/MSRV/unsafe policy,
existing 50-ms loopback connect/grant handling, external v4 policy, native offline
payload/vendor verification and the approved signal dependency precedent.
Prepared `docs/design/G14_TLS_CLIENT_PLAN.md` with alternatives, authority model,
implementation sequence, affected files, failure tests and acceptance gates.

Read current crates.io metadata: rustls 0.23.49 declares Rust 1.71, ring 0.17.14
Rust 1.66, native-tls 0.2.18 Rust 1.80, and webpki-roots 1.0.12 Rust 1.71. Read
Rustls/ring dependency metadata too. This is metadata evidence only, not a resolved
closure, build, security audit, license-completeness finding or production claim.
Recommended candidate is pinned Rustls with default features disabled, std/ring
selected and TLS 1.3 only; no public roots dependency for the initial local test
trust boundary. Rust 1.74, vendored offline payload, no own unsafe code and old
plaintext authority remain required. Provider C/assembly build requirements and
transitive unsafe/MSRV/advisory review must be measured, not assumed away.

The first proposed scope is explicitly granted loopback TLS clients. Remote/DNS,
inbound TLS, public trust lifecycle and production revocation/deployment stay
separate. The repository roadmap explicitly requires founder approval for major
dependency changes; therefore no Cargo/lock/vendor/runtime/host changes were made.
Updated the existing G14 checklist and A09 backlog with the pending decision.
No compiler or runtime tests were rerun for this documentation-only proposal.
Next action after approval is complete dependency/offline-payload qualification,
not remote deployment. Changes remain local, unpushed and unmerged.

Documentation validation: `node scripts/check-doc-links.mjs` passed (383 Markdown
files / 1,922 local links; external URLs and fragments excluded), and
`git diff --check` passed.


## 2026-12-14 — G14 TLS dependency packaging preparation

Extended vendor verification for simultaneous crate versions, underscore crate
names and explicit license files, preserving existing checksum, source identity,
file inventory, symlink and notice checks. Existing MIT inventory output remains
unchanged. Regression fixtures cover versioned directories, two versions of one
crate, malformed identities, duplicate entries, unsafe/missing/duplicate license
paths and changed checksums. The second-version fixture is synthetic verifier
data, not a claimed released crate or Cargo resolution test.

Validation: `node scripts/test-vendored-dependencies.mjs` and
`python3 scripts/test-source-vendor-package.py` passed. The isolated vendored Rust
1.74 TLS constructor probe passed with the ring post-quantum deprecation warning;
see the TLS plan for limitations. No compiler/runtime source or dependencies
changed, so full Rust/G14 and Windows payload runs were not repeated. Next is
retained closure/license evidence and reproducible offline payload qualification,
then the bounded TLS host. G14 is partial; nothing pushed or merged.


## 2026-12-14 — G14 reproducible TLS closure probe

Retained candidate lock, source-manifest hashes and license paths under
`toolchain/tls-probe`. Ring's license index references nested once_cell notices,
so vendor verification now supports safe relative license paths. Added nested
license acceptance and absolute/traversal/empty/dot/backslash rejection tests.
The isolated probe script checks the pinned closure, builds offline with an empty
Cargo cache and executes a copied binary after deleting source/build directories
and clearing PATH. No root dependency, host authority or language change.

Passed on Linux: `python3 scripts/test-tls-dependency-probe.py /tmp/sovra-tls-vendor`
with Rust 1.74.0 (ring post-quantum warning retained),
`node scripts/test-vendored-dependencies.mjs`,
`python3 scripts/test-source-vendor-package.py`, documentation links and diff checks.
Full Rust/G14 and other OS checks were not run for this isolated packaging work.
Next: review provider feature/advisory evidence and import the reviewed closure,
then qualify the complete Sovra runtime payload before implementing TLS handshakes.
G14 remains partial. No push or merge.

## 2026-12-14 — G14 pinned TLS dependencies in the root toolchain

Integrated the approved Rustls/ring closure without TLS host operations or new
network grants. Retained all published license-named files, including nested
ring notices, and source integrity metadata. Updated vendor regressions for
explicit multi-license inventories and simultaneous versions. Added native
executable notice assertions. Recorded feature resolution (including transitive
ring defaults), build-tool requirements and a fresh timestamped OSV query with
no matching advisories; this is not an exhaustive security audit.

Passed: `cargo +1.74.0 check --locked --all-targets`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo fmt --all -- --check`, `node scripts/test-vendored-dependencies.mjs`,
`node scripts/verify-vendored-dependencies.mjs`,
`python3 scripts/test-source-vendor-package.py` and documentation link checks.
All 1,896 vendor files are tracked, including files excluded by generic ignore
patterns. No full G14 suite or Windows/macOS execution was performed.

The initial relocated server test was blocked at loopback bind by sandbox
permissions before testing the payload; it was rerun with network access.
The permitted rerun passed:
`cargo test --locked --test http_server_v4 relocated_offline_native_signal_server_runs_without_project_or_node -- --exact`.
It built offline with an empty Cargo cache from the relocated payload, then
executed existing server/signal cases and checked embedded notices after deleting
project/installed files with PATH cleared. This verifies Linux payload admission
without raising limits; it does not exercise a TLS handshake. Next is the bounded
TLS owner and independent certificate/handshake tests. G14 remains partial.

## 2026-12-14 — G14 explicit TLS configuration and certificate checks

Added a trusted Rust configuration helper with bounded explicit DER roots and
ASCII DNS identity, TLS 1.3/HTTP/1.1 selection and disabled resumption/early data/
key logging/secret extraction. No socket, external policy or source operation was
added. Provider selection is per configuration, with a narrow documented allowance
for the approved classical ring provider's post-quantum deprecation warning.

Independent Python cryptography-generated public certificate fixtures test the
standard verifier at fixed times; private keys are discarded. Boundary tests
cover name lengths and per-anchor/aggregate input caps before parsing. No Python
or cryptography installation is needed to run the committed Rust tests. This is
certificate verification, not an independent peer handshake or a claim of HTTPS
readiness. Next is the bounded transport owner and independent handshake/failure
fixtures; G14 remains partial.

Validation passed: `cargo test --locked --lib tls_client_v4` (4 passed, 606
filtered out), `cargo +1.74.0 check --locked --all-targets`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo fmt --all -- --check`, documentation links and diff checks.
The full G14 suite, native payload rebuild and other OS execution were not rerun
for this configuration-only change. Changes remain local, unpushed and unmerged.

## 2026-12-14 — G14 bounded owned TLS handshake

Added a trusted handshake owner consuming an already-admitted 127.0.0.1 TCP
stream with original deadline, cancellation, combined ciphertext/work ceilings,
nonblocking I/O and drop cleanup. Success requires TLS 1.3 and HTTP/1.1 ALPN.
No source authority, connection operation, plaintext fallback or application I/O
API was added. Limits are cooperative around non-preemptible provider calls.

Added an independent Python/OpenSSL peer with public test-only leaf key and
fragmented MemoryBIO output. Four integration tests cover success/fragmentation,
wrong name/root, protocol/ALPN refusal, truncation, timeout, cancellation and
byte/work limits; peer cleanup and absence of application plaintext are checked.
Initial tests exposed peer fixture errors: session tickets sent after client drop
and unflushed TLS failure alerts. Disabling peer tickets and flushing failure
alerts fixed the fixtures; the rerun passed all four tests.

Next: authenticated application I/O, shared lifetime budgets/stream custody,
further hostile-peer bounds and explicit policy integration. G14 remains partial;
this is not production HTTPS or cross-platform qualification.

Validation passed on Linux: `cargo test --locked --test tls_transport_v4`
(4 passed, loopback network permission enabled),
`cargo test --locked --lib tls_client_v4` (4 passed, 606 filtered),
`cargo +1.74.0 check --locked --all-targets`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo fmt --all -- --check`, Python fixture syntax, documentation links and diff
checks. Full G14, native payload rebuild and Windows/macOS runtime tests were not
run for this slice. No push or merge.

## 2026-12-14 — G14 authenticated one-shot TLS application exchange

Retained the handshake's deadline, remaining ciphertext and pump-step budgets in
the owned TLS stream. Added a consuming one-shot exchange with 64 KiB request/
response ceilings, cancellation checks and clean close_notify requirement before
publishing the response. Every error discards partial output and drops the owner.
Refactored the existing handshake pump for shared accounting rather than adding
independent application budgets. No source authority or HTTP interpretation added.

Extended the independent Python/OpenSSL peer for fragmented authenticated
application exchange, clean empty output, response overflow, missing close_notify,
application stall and ciphertext exhaustion. Additional tests cover expired
original deadline after handshake, cancellation and oversized admission before
any application write. Earlier handshake cases remain in the same suite.
Next: shared host stream-slot custody and explicit policy/HTTP integration.
G14 remains partial; close-delimited transport is not general HTTPS readiness.

Validation passed on Linux: `cargo test --locked --test tls_transport_v4`
(8 passed with loopback network permission),
`cargo +1.74.0 check --locked --all-targets`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo fmt --all -- --check`, documentation links and diff checks. Full G14,
native payload and Windows/macOS execution were not rerun for this slice.
Changes remain local, unpushed and unmerged.

## 2026-12-14 — G14 shared network/TLS stream reservation

Transferred the existing network slot into TLS ownership without cloning the
socket or releasing/reacquiring the reservation. Added the trusted reserved-stream
adapter and inherited narrower network byte/time limits. Kept socket-before-slot
drop order on pre-authentication failures and authenticated-owner destruction.
No VM/source operation or TLS policy grant was added; plaintext source grants
still do not expose a TLS operation.

Extended independent-peer tests for one-slot exhaustion before and after TLS,
release/reuse on success, explicit drop, certificate/truncation failures and
small/zero network byte ceilings. A stalled handshake exposes ClientHello bytes
before asserting pending slot custody and cancellation cleanup. Additional cases
exercise narrowed network deadlines and invalid-name rejection before bytes.
Next: strict external TLS endpoint/trust-file policy, HTTP integration and source/
native acceptance. G14 remains partial.

Validation passed on Linux: `cargo test --locked --test tls_transport_v4`
(11 passed), `cargo test --locked --test network_v4` (10 passed), both with
loopback network permission; `cargo +1.74.0 check --locked --all-targets`;
`cargo clippy --locked --all-targets --all-features -- -D warnings`;
`cargo fmt --all -- --check`; documentation links and diff checks. The initial
`cargo test --locked --lib network_v4` matched zero tests (610 filtered out),
so it was replaced by the integration target and is not counted as coverage.
Full G14, native payload and Windows/macOS execution were not rerun.
Changes remain local, unpushed and unmerged.

## 2026-12-14 — G14 explicit TLS endpoint/trust policy snapshots

Documented the exact bounded optional `tls_clients` schema before implementation.
Added immutable endpoint records and a version-four policy loader with complete
structural validation before trust-file opens, guarded regular-file capture and
Rustls DER validation before host publication. Trust snapshots survive file
replacement/removal. Endpoint records do not populate listen/connect port grants;
HTTPS source operations remain unsupported pending explicit host integration.

Tests exercise schema and duplicate rejection, bounded positive cases, denial
separation, snapshot lifetime, regular/no-follow/nonblocking trust handling and
all-entry validation before I/O. No dependencies or language semantics changed.
Next is separately granted endpoint connection and HTTP/source integration.
G14 remains partial; Windows runtime validation and other-platform trust loading
remain open.

Validation passed on Linux: `cargo test --locked --test tls_policy_v4 --test
network_policy_v4` (5 TLS policy tests and 3 existing policy regressions), then
`cargo test --locked --test tls_policy_v4` after strengthening the symlink fixture
to reference a valid DER target; `cargo +1.74.0 check --locked --all-targets`;
`cargo clippy --locked --all-targets --all-features -- -D warnings`;
formatting, documentation links and diff checks. Full G14, native payload and
Windows/macOS execution were not rerun. No push or merge.

## 2026-12-14 — G14 trusted host TLS exchange via explicit endpoint grants

Added an alias-only trusted host exchange path using captured endpoint identity
and trust, the shared network stream counter and the execution scope's sticky
stop flag. Plaintext authority remains separate. Reused bounded TCP connection
logic behind separate admission paths; preserved the existing plaintext API.
One deadline spans connection, handshake and exchange. Preflight rejects absent
TLS grants, stopped/draining hosts and invalid limits before socket effects.
No HTTPS source operation or HTTP framing behavior was added.

New host tests cover no-grant/plaintext-only/listen-only denial before connection,
invalid inputs/stop before connection, snapshot-only trust, valid TLS with no
plaintext grant, verification/truncation cleanup and stop after an independently
observed authenticated request. The initial stop test closed its stdout reader
too early, causing the peer's final acknowledgement to fail with BrokenPipe;
the fixture controller now reads that acknowledgement before exiting.
Next: bounded HTTP GET construction/parsing and exact source/native integration.
G14 remains partial.

Validation passed on Linux: `cargo test --locked --test tls_host_v4 --test
tls_transport_v4 --test network_v4` (4 host, 11 TLS transport, 10 network tests;
loopback permission enabled), `cargo +1.74.0 check --locked --all-targets`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo fmt --all -- --check`, documentation links and diff checks. Full G14,
native payload and Windows/macOS execution were not rerun. No push or merge.

## 2026-12-14 — G14 trusted HTTPS GET using shared HTTP framing

Added a trusted alias/target GET helper with grant-derived Host/SNI/trust, shared
request validation, the existing bounded HTTP response accumulator and shared
Base64 response encoding. Kept plaintext request behavior and descriptors intact.
A single deadline spans construction through result publication; HTTP I/O budget
narrows TLS pumping and stop/deadline are rechecked before returning metadata.
No source operation or VM execution integration was added.

Independent peer cases check exact request identity, fixed/chunked/informational
responses, binary headers, redirects without following, framing failures, body
limits and missing TLS closure. The initial fixture's exactly-one-SNI-callback
assertion was too strict for the observed handshake; it now checks that every
observed SNI value matches the grant. Target and zero-I/O rejection are checked
before connection. Existing HTTP client and TLS transport suites were retained.
Next: source operation, VM checkpoint/materialization integration and native
acceptance. G14 remains partial.

Validation passed on Linux: `cargo test --locked --test tls_host_v4 --test
http_client_v4 --test tls_transport_v4` (6 host, 26 HTTP client, 11 TLS transport
tests, loopback permission enabled), `cargo +1.74.0 check --locked --all-targets`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`, formatting,
documentation links and diff checks. Full G14, standalone native HTTPS and other-OS
execution were not run. Changes remain local, unpushed and unmerged.

## 2026-12-14 — G14 cooperative caller checkpoints through TLS transport

Added checkpoint-aware reserved authentication and application exchange APIs,
preserving caller errors as outer results and transport failures as inner results.
Kept old APIs through infallible wrappers. Checkpoints cover admission, I/O,
packet processing, waits and result publication with stop/deadline rechecks;
cryptographic provider calls remain non-preemptible.

Tests prove unchanged caller error allocation identity, no ClientHello on
preflight failure, cancellation during an observed pending handshake with slot
release, and discarded output after an independent peer sends a partial TLS
application response. Existing HTTPS host behavior is included in the rerun.
This is transport support for VM integration, not a newly enabled source operation.
Next: thread the VM callback through the host helper, admit the exact HTTPS source
schema and validate VM result bounds/native execution. G14 remains partial.

Validation passed on Linux: `cargo test --locked --test tls_transport_v4 --test
tls_host_v4` (13 transport and 6 host tests, loopback permission enabled),
`cargo +1.74.0 check --locked --all-targets`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo fmt --all -- --check`, documentation links and diff checks. Full G14,
source/native HTTPS and other-OS runtime execution were not run. No push or merge.

## 2026-12-14 — G14 HTTPS source/VM operation and standalone acceptance

Registered exact `https.get` endpoint/target requests and threaded caller
checkpoints through host preflight, connection, TLS, parsing and publication.
Preserved outer VM/caller failures and the existing host-call JSON/materialization
admission. No destination/trust/header overrides or plaintext authority fallback
are accepted. Added the source reference and course exercise; updated capability
status and the G14 checklist without closing full qualification.

Actual Sovra execution proves explicit-grant success and default denial. VM
cancellation is triggered only after the independent peer verifies the HTTPS
request, and peer EOF proves cleanup. A 4096-byte authenticated body triggers an
actual materialization diagnostic under a 4096-byte VM text allowance. Request
schema override tests prove refusal before socket effects. CLI and native tests
passed; native execution uses external policy/trust after project deletion with
PATH cleared, and refuses without policy. The source/native test target completed
five cases in 101.02 seconds.

Added four TLS/source targets to the G14 qualification runner (23 Rust targets
including lib). Its 26 regression tests and unchanged source-capture bounds pass.
This is not a new full G14 qualification result. General Internet HTTPS, other OS
runtime qualification, production trust lifecycle and remaining G14 work stay open.

Validation commands: `cargo test --locked --test https_source_v4` (5 passed,
including CLI/native); the focused materialization test passed again after its
assertion was strengthened to require a materialization diagnostic;
`cargo test --locked --test network_host_v4 --test tls_host_v4 --test
tls_transport_v4 --test tls_policy_v4` (43/6/13/5 passed);
`cargo +1.74.0 check --locked --all-targets`;
`cargo clippy --locked --all-targets --all-features -- -D warnings`;
`cargo fmt --all -- --check`; `python3 -m unittest discover -s scripts/tests -p
test_qualify_g14.py` (26 passed); documentation links and diff checks. Socket tests
ran with loopback permission. Full frozen G14 and Windows/macOS runtime runs were
not performed. Changes remain local, unpushed and unmerged.

## 2026-12-19 — Record full expanded Linux G14 qualification

Completed `python3 scripts/qualify-g14.py` with offline Cargo and loopback network
permission on source commit `74acd22`. All 24 stages passed. The Rust suite passed
890 tests across 23 required targets (610 library tests), with zero failures,
ignored or filtered tests. TLS policy/transport/host and HTTPS source/VM/CLI/native
coverage are included. Formatting, strict Clippy, all-target checking, Rust 1.74,
CLI build, Sovra library/native consumers and security/language/catalog/link
scripts passed. Total run was 09:00:37–09:55:23 UTC, about 55 minutes.

Retained logs/report: `target/checked-evidence/g14-qualification/20261219T090037.235094Z`.
All stage hashes and the final source hash match the starting hash; the checkout
fingerprint was verified again before documentation edits. Exact source/compiler
hashes and tool versions are recorded in `docs/G14_QUALIFICATION.md`. Updated the
checklist, implementation status, backlog and TLS/completion documents to close
only this bounded Linux gate. No executable code changed; these documentation
edits are outside the tested hash and do not transfer results to future source.

Windows compile/runtime, macOS, browser/mobile and production deployment were
not run. G14 remains active; remote/DNS, inbound TLS, trust/identity lifecycle and
broader protocol/concurrency work remain open. Next: a reusable Sovra HTTPS
client-library helper above the now-qualified host operation, with independent
consumer tests and unchanged authority boundaries. Documentation link validation passed (387 Markdown files, 1,935 local links);
`git diff --check` passed. External URLs and heading fragments were not checked.
Nothing pushed or merged.

## 2026-12-19 — Reusable Sovra HTTPS client helper

Acceptance criteria recorded before editing: expose synchronous completed HTTPS
responses in the existing client package; JSON-encode both arguments; preserve
host errors and external endpoint/trust authority; leave plaintext helpers and
language semantics unchanged; exercise a separate CLI/native consumer with its
copied application/library removed before native launch.

Added `http::client::get_https(endpoint,target)`, delegating to the existing
`https.get` operation. Extended `https_source_v4` with copied-library consumers
and argument-encoding/error tests. The native consumer retains the independent
Python/OpenSSL peer, external policy/trust, cleared PATH and no-policy refusal.
Raw host-call VM cancellation/materialization coverage remains intact. Updated
package/API documentation and the G14 checklist; the last full qualification
continues to describe `74acd22`, not these subsequent edits.

During test development the first compile rejected an unavailable serde_json
reference; it was removed without adding dependencies. The next focused run
caught an unsupported direct call in a match subject; binding the result first
fixed the test source. The focused library test then passed. Existing Sovra
client tests (26) and response tests (6), Rust formatting, strict target Clippy,
and documentation links (387 files, 1,936 local links) passed. External links and
heading fragments were not checked. Full G14 and additional OS runs are not
repeated for this slice. Native/source acceptance results follow below.

`cargo test --locked --test https_source_v4 -- --test-threads=1` passed all six
tests with zero failures/ignored/filtered cases in 109.42 seconds, with loopback
permission. This includes the copied-library CLI and source-free native consumer.
`cargo clippy --locked --test https_source_v4 -- -D warnings`,
`cargo fmt --all -- --check`, both documented `svr test` consumer commands,
`node scripts/check-doc-links.mjs` and `git diff --check` passed. Next: exercise
library-level HTTPS failure/response-decoding paths against the independent peer.
Changes are local; nothing pushed or merged.

## 2026-12-19 — HTTPS library response and failure acceptance

Acceptance criteria before editing: decode authenticated HTTPS responses with the
existing text/bytes/header helpers, retain redirects as response data, preserve
host failures without partial responses, and leave compiler/network behavior
unchanged. Added two library-boundary tests to `https_source_v4`, using copied
Sovra packages and the existing independent Python/OpenSSL peer. Four scenarios
cover fixed-length, chunked, informational and redirect responses; five cover
conflicting lengths, extra bytes, short bodies, missing TLS close_notify and a
lower body allowance. Text/hex bytes, binary header lookup, status and strict JSON
decoder refusal are asserted through actual Sovra execution.

The first focused run passed two tests and rejected a new test's assignment to
an immutable local. Declaring that test local mutable fixed it; no language change
was needed. `cargo test --locked --test https_source_v4 library_https --
--test-threads=1` then passed all three matching tests in 1.59 seconds, with five
existing tests intentionally filtered out. Loopback network permission was used.
No product implementation changed. Full G14, native rebuild and other-platform
runs were not repeated; previous native evidence remains tied to its own revision.
Next: extend the independent library consumer to valid JSON and invalid UTF-8
payloads, keeping decoder and transport errors distinguishable. Nothing pushed
or merged.

Validation also passed: `cargo fmt --all -- --check`,
`cargo clippy --locked --test https_source_v4 -- -D warnings`,
`node scripts/check-doc-links.mjs` (387 files, 1,936 local links), and
`git diff --check`. External URLs and heading fragments were not checked.

## 2026-12-19 — HTTPS JSON and UTF-8 decoder acceptance

Acceptance criteria: preserve Unicode/exact JSON integers; distinguish successful
transport followed by UTF-8 or duplicate-key decoding errors; preserve raw bytes
and the response across repeated decoding. Added three independent Python/OpenSSL
peer payloads and a copied-package Sovra consumer test. The valid JSON contains
λ and 9007199254740993; error cases assert `utf8` and `json_duplicate` rather than
transport errors. Serialized descriptors and raw hex bytes match before/after
repeated decoding. No compiler, library, policy or transport implementation changed.

The first focused run rejected the new test's unparenthesized compound condition;
parenthesizing it fixed the test source without changing language semantics.
`cargo test --locked --test https_source_v4 library_https -- --test-threads=1`
passed four tests in 2.16 seconds with five existing cases intentionally filtered.
Loopback permission was enabled. Full G14, native rebuild and other OS runs were
not repeated. The nine-test target remains part of future G14 qualification.
Nothing pushed or merged. Next: return to the remaining G14 checklist gates;
this bounded HTTPS library decoder slice is complete.

Shared-fixture regression validation passed: `cargo test --locked --test
tls_host_v4 --test tls_transport_v4 -- --test-threads=1` (6 host and 13 transport
tests, no filtered cases). Formatting, strict Clippy for `https_source_v4`,
documentation links (387 files, 1,936 local links) and `git diff --check` passed.
External URLs and heading fragments were not checked.

## 2026-12-19 — Fixed-order JSON middleware composition

Reviewed the remaining G14 checklist after the HTTPS decoder slice. Selected a
bounded part of the open composition gate: `guard_json(request,max_bytes)` in
`stdlib/http-middleware`. Acceptance criteria before editing: body limit first;
return errors/413 without evaluating headers; otherwise preserve JSON media
400/415/None/errors; leave input unchanged and body parsing to the handler.
No compiler semantics, host authority, callbacks or concurrency changes.

Implemented the helper using existing named calls and Result/Option propagation.
Added independent consumer tests for malformed/missing headers hidden by a prior
413, inclusive body limit, media refusal/duplicates, configuration/field errors,
repeated calls and unchanged request serialization. Invalid JSON bytes deliberately
pass the media/body guard so later parsing retains its own error boundary.
Updated the CLI/native harness to require all 17 named tests and documented scope.
Direct `svr test --experimental-generics --experimental-data
tests/fixtures/http-middleware` passed all 17 tests. Native acceptance follows.

`python3 scripts/test-http-middleware.py` passed all 17 named tests, CLI execution,
and standalone native execution after copied app/library removal with PATH
cleared. Documentation-link validation passed (387 files, 1,937 local links),
as did `git diff --check`; external URLs and heading fragments were not checked.
Full G14 and additional-platform qualification were not rerun. Next: integrate
this explicit guard into the JSON-media reference route while preserving the
existing global body-limit ordering and other routes. Nothing pushed or merged.

## 2026-12-19 — Reference server consumes the JSON guard

Integrated `guard_json(request,1024)` into `/json-media`, preserving the global
body gate before target extraction. The route intentionally repeats bounded body
decoding to keep previous error precedence; other routes and host grants stay
unchanged. Acceptance: preserve existing media/handler behavior, accept exactly
1,024 UTF-8 body bytes and return 413 before duplicate Content-Type handling for
an oversized body. Added those two independent HTTP-client cases to the shared
CLI/native harness.

The initial CLI run failed because its fixture still stopped after 44 requests;
the expanded sequence requires 46. Corrected the fixture count, then
`cargo test --locked --test http_server_v4
sovra_cli_dispatches_http_json_routes_and_handler_failures -- --exact` passed
(1 test; 28 intentionally filtered). The initially launched native test also used
the older fixture and must be superseded by a run after that correction.

The old native run failed with the same request-count mismatch (109.58 seconds).
After correction, `cargo test --locked --test http_server_v4
native_http_handlers_run_without_project_or_node -- --exact` passed in 114.83
seconds (1 test; 28 intentionally filtered), including source-free native launch.
Both socket runs used loopback permission. Rust formatting, strict Clippy for
`http_server_v4`, documentation links (387 files, 1,937 local links) and diff
checks passed. External URLs and fragments were not checked. Full G14 and
additional-platform runs were not repeated. Nothing pushed or merged.

## 2026-12-19 — Prepare next substantive G14 authority decision

Reviewed current TLS policy snapshots, admitted connect path and open A09 gates.
Prepared G14_REMOTE_HTTPS_PLAN.md: separate exact IPv4 grants, existing certificate
identity/trust, global alias and grant bounds, one bounded connect attempt and
unchanged source API. Proposed max 250 ms connect timeout explicitly acknowledges
non-interruptible syscall latency. DNS, IPv6, proxies, retries and inbound TLS are
outside this proposal. Controlled non-loopback evidence is required separately
from local peer tests. Updated backlog/checklist and corrected the TLS plan's
stale top-level status while preserving its historical assessment.

No executable changes, dependencies or grants added. Founder approval is required
under the master directive's architectural-change review requirement before
implementation; current authorization covers the loopback strategy only. Next:
obtain approval for the concrete proposal, then implement policy snapshots first.

Validation: documentation link checker passed (388 files, 1,941 local links);
`git diff --check` passed. External URLs/fragments were not checked. Runtime tests
were not rerun for this documentation-only proposal. Nothing pushed or merged.

## 2026-12-19 — Approved remote HTTPS policy snapshots

Founder continuation after the explicit proposal approves its bounded strategy.
Implemented only milestone 1: separate `remote_tls_clients` metadata, strict IPv4
and 1–250 ms cap validation, combined 16-grant ceiling/global alias uniqueness and
address-aware identity deduplication. Both lists validate before trust I/O; trust
is captured using the existing guarded loader. New immutable getters expose the
address and optional remote cap. Local grants keep 127.0.0.1 and existing behavior.
A guard in the private TLS connect path returns `unsupported` for all remote-list
grants, including loopback addresses, before any socket attempt. No remote network
execution, dependencies or language changes were introduced.

Acceptance tests cover boundaries and malformed metadata, duplicate identities,
shared limits, missing-trust versus structural-error precedence, immutable trust
and no socket/slot/plaintext-authority effects. Existing five TLS policy tests
passed before adding four new cases. Then `cargo test --locked --test tls_policy_v4
--test network_policy_v4 --test tls_host_v4` passed 9/3/6 tests with loopback
permission. Milestones 2–5, actual non-loopback evidence, native remote execution,
DNS and additional platforms remain open. Full G14/native rebuild not rerun.

`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo +1.74.0 check --locked --all-targets`, formatting and documentation-link
checks passed (388 files, 1,942 local links; external URLs/fragments not checked).
An additional `cargo test --locked --lib data_host_policy` filter matched zero
unit tests (610 filtered), so it provides no coverage; the complete library suite
was run instead. Next implementation step: the owned remote connection path under
the approved timeout/deadline contract. Nothing pushed or merged.

`cargo test --locked --lib --quiet` completed with 609 passes and one failure:
`process_poll_retains_partial_streams_and_publishes_one_complete_result` reported
`Operation not permitted` under the default sandbox. An exact rerun of that test
with network-enabled additional permissions passed (1 pass, 609 filtered). These
are distinct results, not a fully green aggregate run. The integration tests above
all passed with those permissions. No unrelated process implementation was changed.

## 2026-12-19 — Owned exact-address TLS connections

Implemented milestone 2 of the approved remote HTTPS strategy. The private
admitted connection selects the captured IPv4 address/port with one attempt and
the minimum of grant cap (1–250 ms), network time allowance and remaining aggregate
deadline. Existing local calls keep 127.0.0.1 and the 50 ms cap. Time spent in the
pre-connect checkpoint consumes the attempt budget. Existing slot custody and
before/after callback error propagation remain; blocking connect cannot provide
a hard cancellation wall-clock guarantee.

The first independent 127.0.0.2 peer test correctly failed at the old transport's
127.0.0.1-only check. Added a private granted-peer adapter that compares both
address and port before TLS authentication. Public loopback adapters retain the
old restriction, names and signatures. No verification bypass, DNS, retries,
plaintext fallback, new dependency or language change was introduced. The owned
stream's historical public name remains for compatibility, with clarified docs.

`cargo test --locked --test tls_host_v4 --test tls_policy_v4 --test network_v4
--test tls_transport_v4` passed 8/9/11/13 tests after the adapter correction
(41 total). Tests cover independent matching/wrong-name/truncated TLS exchanges,
a distinct same-port 127.0.0.1 listener untouched by the 127.0.0.2 grant, resource
cleanup, zero stream/time limits, stop/caller error preservation and checkpoint
budget exhaustion before socket effects. The initial failed run did not complete
all targets and is superseded by this completed run. One additional public-adapter
compatibility case was added afterward and is checked separately.

This is loopback-host evidence for exact-address plumbing, not actual non-loopback
qualification. Source/native execution with remote policies, controlled remote
infrastructure, full frozen G14, and additional OS acceptance remain open. Next:
exercise the unchanged source/library API with explicit-address policies in CLI
and source-free native consumers. Nothing pushed or merged.

The additional public-loopback compatibility test passed (1 test, 8 filtered),
for 42 passing focused tests across the completed runs. All-target/all-feature
strict Clippy, Rust 1.74 all-target checking, formatting and documentation links
passed (388 files, 1,943 local links). External URLs/fragments were not checked;
`git diff --check` passed. Socket tests ran with network-enabled permissions.

## 2026-12-19 — Explicit-address source and native acceptance

Acceptance criteria: run the unchanged Sovra HTTPS library API under explicit
address grants; preserve successful descriptors and certificate/truncation errors;
reuse one standalone native binary under local and explicit-address policies after
project/library removal, with external trust and PATH cleared; refuse without
policy. No compiler, runtime, library implementation or dependency change.

Extended the existing HTTPS native harness to run both policy types and added
source-level success, wrong certificate name, truncated TLS response and absent
authority cases. The independent explicit-address peer binds 127.0.0.2. The target
now has ten tests and retains VM cancellation/materialization and decoder coverage.
Updated the course, references, plan and checklist to distinguish loopback-address
source/native acceptance from actual non-loopback and full qualification gates.

The environment restarted before the prior test result could be collected. No
success is inferred from that interrupted session. Reran the complete target with
output retained at `/tmp/sovra-explicit-https-source.log`. Formatting, strict
Clippy for `https_source_v4`, documentation links (388 files, 1,945 local links)
and diff checks passed. External URLs and heading fragments were not checked.

`cargo test --locked --test https_source_v4 -- --test-threads=1` passed all ten
tests in 117.24 seconds, with no failures, ignored or filtered cases, under
network-enabled permissions. This includes both policy types in CLI and in the
same source-free native binary, plus source-level TLS/authority failures. Full
G14, actual non-loopback and additional-platform qualification were not rerun.
Next: controlled non-loopback acceptance without treating 127.0.0.2 as remote
infrastructure. Nothing pushed or merged.

## 2026-12-23 — Controlled local-interface HTTPS evidence

Inspected Linux interfaces/routes and attempted an isolated user/network namespace.
`unshare --user --map-root-user --net ip -brief address` failed because
`/proc/self/uid_map` is read-only. Did not modify host networking or infer remote
acceptance. Added an opt-in runner requiring an explicit address assigned to a
local non-loopback interface, with bounded subprocess waits, independent TLS peer,
strict expected outcomes and retained failure/success reports.

`python3 scripts/test-https-local-interface.py --address 172.26.91.238` passed six
CLI cases: successful HTTP descriptor, wrong certificate identity, truncated TLS,
missing grants, destination override refusal and no inherited plaintext authority.
A watched listener received no connection from rejected requests. Reran after
adding compiler/platform/timestamp report metadata; final evidence is
`target/checked-evidence/https-local-interface/20261223T202601.545725Z` with identical
start/end source hashes. Six malformed/disallowed CLI address arguments all exited
2 before execution. The route was kernel-local: no cross-machine traffic, native
build or full qualification is claimed. The reference documents exact hashes and
limits. No runtime/compiler source changed. Next: obtain controlled routed/second-
host infrastructure for the remaining remote gate; full G14/packaging remains
independent work. Nothing pushed or merged.

Documentation links passed (389 files, 1,949 local links), as did
`git diff --check`. External URLs and heading fragments were not checked.

## 2026-12-23 — Record current Linux offline packaging acceptance

Recovered the completed retained report after workspace restart. Both
`python3 scripts/test-source-vendor-package.py` and `cargo test --locked --test
http_server_v4 relocated_offline_native_signal_server_runs_without_project_or_node
-- --exact` passed at `797329a`. The native test passed one case, 28 intentionally
filtered, in 114.38 seconds. Build used a relocated compiler/runtime payload,
empty Cargo home and offline Cargo. Native startup, embedded notices and signal
behavior passed after app/installation removal and PATH clearing. No HTTPS exchange
from that particular payload or cross-machine traffic was tested.

Evidence: `target/checked-evidence/g14-offline-packaging/20261223T211957.803493Z`.
Verified both stage exit codes, source start/stage-end/final hashes and current
checkout fingerprint before editing documentation. No source changed during the
run; no runtime/compiler code changed in this turn. Updated qualification, remote
plan and implementation status without promoting focused results to full G14.
Full expanded qualification remains next independent work; cross-machine testing
still needs a controlled second host or routed namespace. Nothing pushed or merged.

Documentation links passed (389 files, 1,951 local links) and `git diff --check`
passed. External URLs and heading fragments were not checked. No runtime tests
were repeated merely for the documentation-only evidence update.

## 2026-12-24 — Preserve timed-out expanded qualification and retry

Recovered the full qualification report at `206a481`. Six initial stages passed;
the Rust stage exited 124 at its configured 7,200-second limit, during a native
HTTP PATCH client case. Thirteen completed targets reported 768 passes and zero
failures; incomplete target output is not counted as full acceptance. All later
stages remained unrun. Source start/stage-end hash and current pre-edit checkout
matched. Retained evidence is `target/checked-evidence/g14-qualification/20261224T122458.162715Z`.
The runner killed its process group; listed descendants were defunct, not active.

Record failure without changing compiler/runtime semantics or masking coverage.
Retry using the runner's already supported `--rust-timeout 14400`, justified by
observed slower native compilation. Other stage limits, exact target coverage and
source freezing remain unchanged. No success claim is made for this retry until
its report completes. Nothing pushed or merged.

## 2026-12-24 — Complete expanded Linux G14 qualification

Recovered the completed four-hour-allowance retry at `08566d1` after workspace
restart. `python3 scripts/qualify-g14.py --rust-timeout 14400` passed all 24 stages,
903 Rust tests across 23 targets, with zero failures/ignored/filtered cases.
Rust took 7,259.409 seconds; the complete run finished at 20:43:03 UTC after about
2 hours 20 minutes. Verified start/stage-end/final source hashes and the current
checkout fingerprint before editing docs. Exact hashes, tool versions, commands
and scope are recorded in G14_QUALIFICATION.md. Evidence remains under
`target/checked-evidence/g14-qualification/20261224T182256.218189Z`.

Sovra library/helper suites and source-free native consumers, MSRV, strict Clippy,
formatting, security/language/catalog/link checks all passed. The earlier 7,200-
second timeout remains a failed attempt; the retry did not relax coverage/source
requirements. Updated current status/checklist/backlog/references while preserving
historical evidence. No executable changes in this turn. Cross-machine/routed-
network acceptance, other platforms and broader G14 features remain open; the
full Linux pass does not close G14. Nothing pushed or merged.

Documentation links passed (389 files, 1,956 local links), and `git diff --check`
passed. External URLs/fragments were not checked. Updated the course's current
qualification note; no runtime tests were repeated for this documentation-only
record. Next: arrange the controlled cross-machine/routed-network acceptance
without reopening completed Linux library work.
