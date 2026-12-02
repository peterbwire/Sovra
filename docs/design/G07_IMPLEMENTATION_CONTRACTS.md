# G07 implementation contracts

These contracts preserve implemented behavior and constraints. Historical status
notes record their original checkpoint. Use the [G checklist](../18_TASK_COMPLETION_CHECKLIST.md)
for current completion and remaining work.

<a id="0007-compiler-structural-depth"></a>

## Bound compiler structural depth

Status: **Accepted option A; implemented for source parsing and application
inspection.** The user explicitly directed “do the 128 then.” Cross-platform
boundary evidence and public-AST/resource work remain outstanding.

Security follow-up (2026-11-10): executable parsing now counts active statement
depth before recursive descent. Unbraced `else`/`else if` bodies cannot bypass
the existing 128-level structural contract by keeping few delimiters open.
Mixed blocks and chains share the budget; rejection retains one E2007. See
[compiler security](../COMPILER_SECURITY.md) for the threat model and open work.

## Reproduced failure

The isolated `scripts/probe-compiler-depth.mjs` probe generates grouping, nested
calls and left-associated binary expressions. On the current Windows GNU debug
build, `check` and `build` succeeded at sampled depths 32, 128, 256 and 512, but
all six depth-2048 runs aborted with stack overflow (exit 3221225725). These are
sample points, not an exact crash threshold or a platform-independent bound.
The script records subprocess failures and timeouts; its own successful exit
means the probe finished, not that the compiler passed a safety gate.

The matching optimized build passed all 30 sampled checks through depth 2048.
Both builds used rustc 1.98.1, x86_64-pc-windows-gnu. This difference confirms
configuration sensitivity; it does not establish unlimited release-build safety.
Results are retained locally in target/depth-probe/results-debug.json and
results-release.json. Other operating systems and small-stack threads are unmeasured.

## Accepted option A: bounded source compilation

Enforce a fixed maximum structural depth of **128** for the supported source
pipeline, with a normal diagnostic instead of stack overflow. This is a
conservative starting ceiling below the sampled passing depth; it still requires
boundary verification on supported platforms and test-thread stacks.

- Bound active nested grouping/call parsing before entering recursive work.
  An iterative token preflight allows at most 128 open parentheses; application
  inspection separately allows 128 open braces including the outer body block.
  Strings and comments do not consume nesting depth.
  Follow-up for the implemented compound/control-flow syntax: source parsing
  also bounds open square brackets and braces to 128. Array/record constructors,
  field reads and indexing enforce retained-tree depth; source braces include
  enclosing module/function blocks. The semantic AST preflight visits nested
  branch/loop bodies and assignment targets, with a separate block-depth guard.
  Count source nesting separately from precedence-helper implementation frames.
- Bound retained expression-tree depth as well: leaves count as one; binary
  nodes count one plus maximum child depth; calls count one plus maximum callee
  and argument depth. Empty grouping disappears from AST but still consumes
  parser nesting. A flat binary chain must not evade the retained-tree guard.
- Reject before constructing the over-limit subtree; unwinding/dropping a huge
  already-built tree is too late. Preserve wide parameter/argument/statement
  lists when their depth is within bounds; this is not a file-size budget.
- Use E2007 for source-parser depth rejection, at the offending token, with
  the limit in the message. Stop that parse safely without a diagnostic cascade.
  The failed parse returns one E2007 without cascading recovery errors.
- Apply equivalent accounting to application inspection. Unsupported excessive
  depth must produce an explicit partial-inspection reason and CLI E4096, never
  success with omitted calls. Block nesting requires its own guarded counter.
- Existing parser entry points use the fixed bound. Do not add an unrestricted
  “disable safety” switch. A future configurable ceiling requires measured stack
  margins or iterative implementations, not an untested larger integer.

This changes compatibility for deeply nested sources that previously happened
to compile. Ordinary source syntax and meaning below the limit remain unchanged.
It does not bound total CPU, allocations, output, or runtime call count; the
existing 256 active runtime frames are a separate contract.

## Public AST and remaining production scope

Implemented follow-up: semantic analysis performs an iterative borrowed depth
check before recursive work or cloning, returning E3018 for over-depth ASTs.
`lower_program` inherits this check. No public stage signature changed; direct
`lower` still requires a semantically validated `TypedProgram`.

Manually constructed public ASTs can bypass the parser and have recursive
clone/traversal/drop paths. Source guards must not be advertised as a full public
AST safety guarantee. Audit these APIs separately, using iterative depth checks
before recursive semantic work and an ownership/drop design before promising
arbitrarily deep externally constructed trees are safe. Preserve existing stage
signatures; document any required additive checked entry points before coding.

## Alternative B: iterative compiler structures before imposing limits

Refactor parsing and every downstream recursive AST operation, including drop,
to explicit worklists or arena-backed storage, then define memory/work budgets.
This avoids a fixed source-depth restriction but is a larger architectural change
requiring API/ownership review. Fixing only parser recursion would leave the
measured binary-AST failure path unresolved.

## Required implementation validation

Boundary/boundary-plus-one tests for each depth counter; long flat chains,
nested calls, grouping and mixed shapes; supported shallow wide inputs; JSON
diagnostic locations; debug/release subprocess checks for the reproduced crashes;
Windows/Linux/macOS and MSRV CI. Re-run the probe and require normal diagnostic
exits at excess depth. Keep the full existing suite passing without skips.

## Decision boundary

AGENTS.md requires: “Document and pause before fundamental syntax, memory-model,
type-semantics or compatibility decisions.” Option A rejects previously accepted
deep programs. The user's explicit approval now authorizes option A.
Production-readiness intent alone was not treated as an implicit depth policy.
<a id="0035-frontend-resource-budgets"></a>

## Frontend resource budgets

Status: **Accepted and implemented for executable frontend and package-source defaults.**
The user approved 16 MiB/source, 1,000,000 tokens and 256 frontend diagnostics
on 2026-11-10, then separately approved 64 MiB aggregate package entry sources.
Executable-source reads are bounded. Manifest/edge and semantic/IR quotas remain
separate follow-up work.

## Problem

The existing structural-depth checks constrain recursive shapes, not total input
size or width. A shallow file can allocate arbitrarily many tokens or diagnostics.
Before this design decision, package graphs were capped at 1,024 packages without a total
source-byte budget, and CLI source reads allocated complete files before lexing.

## Implemented mechanism

`compiler::resources::FrontendLimits` lets Rust callers select source-byte,
non-EOF token and lexer/parser diagnostic budgets. `Lexer::tokenize_with_limits`
and `Parser::parse_source_with_limits` enforce them. Normal lexer/parser entry
points and executable CLI compilation now use FrontendLimits::DEFAULT. Explicit
with-limits APIs allow trusted Rust callers to choose their own budgets.
Lexical exhaustion returns E1003; parser diagnostic
exhaustion returns E2008. Exhaustion never returns a partial successful token
stream or program. Diagnostic capacity includes the terminal limit notice;
capacity zero is normalized to one so failure cannot appear successful.

Source size is checked before token allocation. The token check precedes scanning
the next token. EOF, whitespace and comments do not consume the token budget.
These APIs receive already allocated source strings. CLI source check/run/build,
language tests and executable package entry loading additionally use a shared
bounded reader: at most 16 MiB plus one detection byte, without trusting file
metadata. Package reads also honor the remaining aggregate source budget. These
limits do not constrain semantic diagnostics, total AST/IR size or CPU time.

## Approved default policy

1. Maximum **16 MiB UTF-8 per source file** and **1,000,000 non-EOF tokens per file**.
2. Maximum **256 lexer/parser diagnostics per stage/file**, including an exhaustion
   notice. Executable semantic error reports now have their own 256-entry cap;
   valid-input semantic work quotas remain a separate follow-up.
3. Bounded file reads read at most the byte ceiling plus one detection byte,
   regardless of metadata or concurrent file growth.
4. Maximum **64 MiB aggregate entry-source bytes per canonical package graph**,
   including the root. Shared dependencies and aliases count their package once.

Package imports consume tokens before import statements are removed; every
root/dependency entry receives the same per-file byte budget. Package diagnostics
retain the offending file identity. The formatter retains its existing stricter
1 MiB bounded input guard and uses the default token/diagnostic caps. Ordinary
scanner-only application project checks do not acquire a blanket read quota.

These are policy ceilings, not total process-memory or CPU guarantees. Oversized
files that previously compiled may now be rejected. Exact byte/token boundary
and overflow tests pass; broader performance/platform qualification remains open.

## Aggregate source implementation

The caller-selected mechanism is now implemented as
`project::packages::compile_with_source_limit(root, max_source_bytes)`. It counts
UTF-8 entry-source bytes once per canonical package, including the root, and reads
each source within the smaller of the remaining aggregate allowance and the
approved 16 MiB per-file limit, plus one detection byte. Aliases and diamonds do
not count the same package twice. Every source is loaded/parsed before body
checking/lowering, so aggregate exhaustion returns E1003 at the offending file
without producing linked IR. Empty sources consume zero bytes. Ordinary package
compilation and package CLI/language-test paths use the approved 64 MiB aggregate
default. Trusted Rust hosts can still select explicit source budgets. This does
not bound graph resolution, manifests, edges or cloned IR.

Advisory measurement of the existing examples found one declared dependency
graph (examples/local-packages/app): two canonical packages, one dependency edge
and 765 entry-source bytes. This small sample is not production-size evidence
and cannot justify a universal safe CPU/memory budget. Tests use small caller
limits to verify exact/overflow behavior, UTF-8 accounting, deduplication, zero
allowance and preservation of the per-file limit. A command-level fixture tests
exactly 64 MiB with aliases and an empty dependency, then one-byte overflow through
check/run/build/JS/native build/test, with no native publication or source mutation.

## Remaining policy work

The existing 1,024-package ceiling is retained. Manifest/edge defaults are now
accepted under G12 implementation contract. Manifest/semantic error counts and guarded message
storage are capped separately. Transient formatting and semantic/IR work budgets
still need further design and measurement. These input ceilings are not a complete
compilation memory or CPU quota.

## Decision boundary

[AGENTS.md](../../AGENTS.md) requires: “Document and pause before fundamental
syntax, memory-model, type-semantics or compatibility decisions.” Making these
ceilings the default rejects previously accepted large files. The documented
per-file and aggregate policies were approved explicitly before adoption; no
further approval gate applies to implementing those approved scopes.

## Verification

Byte boundary/boundary-plus-one, multibyte input, token/EOF/comment accounting,
zero capacity, lexical error floods, parser recovery and generous-budget
compatibility are covered by ordinary tests. Deterministic source mutations also
compare generous-budget parsing with existing parsing. Coverage-guided source
fuzzing exercises bounded parsing without executing inputs.
<a id="0040-primary-project-scan-input-limits"></a>

## Primary project scan input quotas

Status: **Accepted and implemented.** User approved the primary-scan defaults.

## Implemented

`project::check_project_with_scan_limits(root, ProjectScanLimits)` bounds the
primary application-wiring scanner's discovery/read inputs. Ordinary
`check_project` and its CLI callers enforce the approved defaults below.
The existing manifest read ceiling remains independent.

- `max_source_bytes`: UTF-8 bytes per discovered `.svr` source path.
- `max_total_source_bytes`: cumulative source bytes across successful reads.
  Every discovered path counts separately, including symlinks to the same file.
- `max_source_files`: discovered source paths retained for scanning.
- `max_directories`: directories scheduled, including root and empty directories.
  Symlinked directories retain existing traversal behavior; no new following or
  containment policy is introduced.
- `max_directory_entries`: yielded entries across traversed directories,
  including non-source files and directory-iterator errors. The manifest itself
  counts as an entry even though its bytes use the separate manifest allowance.

Discovery checks each allowance before retaining an excess path. Reads use the
remaining aggregate allowance and per-file allowance, with at most one additional
detection byte. UTF-8 byte counts include comments/whitespace. Source paths retain
their existing sorted scan order; directory enumeration order is filesystem-led,
so the discovery entry that triggers exhaustion may vary between filesystems.

E4150 rejects exhaustion and identifies the resource/allowance and offending
path in bounded message text. Filesystem admission errors have no invented source
range/file location. No partial successful ProjectCheck is returned and later
wiring/import validation is skipped after stopping.

A failed bounded read may have consumed bytes before returning an I/O/UTF-8
error. Limited scans therefore stop on the first such error (E4009), rather than
reusing an uncharged allowance on later files. Default scans now use this same
fail-fast read-error policy. Zero bytes admit an empty source;
zero directories reject root admission; zero files reject a discovered source.

## Approved primary-scan defaults

- **16 MiB per source path**.
- **64 MiB total source bytes**.
- **4,096 source paths**.
- **4,096 scheduled directories, including root**.
- **100,000 yielded directory entries**.

These apply to primary `check_project` and its CLI callers. This is not
an equivalent quota for `--service-calls`: optional application body/contract
inspection rereads source through separate APIs and remains outside this slice.
Explicit callers can select their own primary scan allowances.

## Verification and limitations

Tests cover exact/overflow limits for all dimensions, zero/empty input, UTF-8
byte counting, ignored-file fan-out, fail-fast byte exhaustion, invalid-read
stopping, symlink read duplication on Unix, invocation independence and exact
valid ProjectCheck parity with prior scanner behavior. Default regressions cover
exact 16 MiB input, 4,096 source paths and 4,096 directories, overflow rejection,
larger explicit byte allowances and human/JSON/--service-calls CLI admission.

These input allowances do not bound aggregate error production, scanner metadata,
alias/type work, source-line/index copies, allocator overhead or runtime execution.
They do not close symlink/filesystem races or impose a new containment policy.
Discovery stores bounded path counts, not a complete path-byte/process-memory
budget. Existing ProjectCheck/public raw inspection structures remain compatible.
No Sovra source executes during the primary check.

## Decision boundary

[AGENTS.md](../../AGENTS.md) requires: “Document and pause before fundamental
syntax, memory-model, type-semantics or compatibility decisions.” Default adoption
rejects some previously accepted valid projects. The opt-in implementation was
complete and tested before review; the user explicitly approved activation.