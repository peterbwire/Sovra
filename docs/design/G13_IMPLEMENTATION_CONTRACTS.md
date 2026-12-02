# G13 implementation contracts

These contracts preserve implemented behavior and constraints. Historical status
notes record their original checkpoint. Use the [G checklist](../18_TASK_COMPLETION_CHECKLIST.md)
for current completion and remaining work.

<a id="0014-cli-input-and-io-foundation"></a>

## General-purpose CLI input and persistence foundation

Status: Stage 1 Accepted (2026-10-08); Stage 2 remains Proposed. The user
explicitly approved Stage 1 including the argument delimiter, explicit EOF
record and immediate output flushing. File persistence still needs review.

## Problem and existing behavior

The executable Sovra compiler has `String`, `Int`, records, functions, loops and
`print`, but programs cannot receive command-line arguments or stdin, and cannot
read or write files. `svr run <source>` consumes exactly one source path. The Rust
interpreter and JavaScript emitter both buffer Sovra `print` output; the Rust CLI
prints the collected lines only after successful execution. An interactive prompt
would therefore need a deliberate output and error contract. The repository-owned
task manager currently runs a fixed in-memory sequence and exits.

This decision is about general host APIs for any Sovra program. No task-manager
operation or storage format is a compiler primitive. The existing bare `print`
alias, source parsing and application syntax stay intact.

## Proposed staged contract

### Stage 1: process arguments and line input

- `svr run <source> -- <arg>...` passes arguments verbatim to the Sovra program.
  The delimiter separates source options from program data. The generated JS
  program uses its ordinary Node command-line arguments, so backend behavior is
  comparable. `svr build` and `svr check` do not execute or accept program data.
- `std::arg_count() -> Int` counts program arguments after `--` and
  `std::arg(index: Int) -> String` reads a zero-based argument. Invalid indices
  cause a defined runtime error in both engines; count is bounded by the host's
  process argument capacity. These names are Rust-owned standard-library entries.
- `std::read_line() -> InputLine` reads one UTF-8 line from stdin, removing one
  trailing LF and optional preceding CR. `InputLine` is a public nominal standard
  record with `eof: Bool` and `text: String`. An empty entered line is
  `{ eof: false, text: "" }`; EOF is `{ eof: true, text: "" }`. Invalid UTF-8,
  read failures and excessive line length are runtime errors with matching
  interpreter/JS categories. The initial line-size limit is **1 MiB of UTF-8**.
  Correctness clarification (2026-10-24): preserve a leading U+FEFF character as
  data on every line, matching the Rust host. It counts as three UTF-8 bytes;
  it is not a request to strip a stream signature or normalize input.
- Interactive output is emitted and flushed when `print` executes, in both
  engines. Earlier printed lines remain visible if a later read or computation
  fails. This changes the current CLI's buffered-output behavior and therefore
  needs explicit compatibility approval. `std::print` and `std::println` continue
  to produce one line per call as currently documented.

Stage 1 does not require a general `Option`, `Result`, file handle, ownership or
async model. The CLI and generated JS each own their process streams; the core
interpreter receives a host interface that tests can replace with deterministic
input. Source checks reject unknown names as before. No silent dynamic values.

### Stage 2: minimal file persistence

- `std::read_text(path: String) -> TextRead` and
  `std::write_text(path: String, contents: String) -> TextWrite` use public nominal
  standard records. `TextRead` has `ok: Bool`, `contents: String`, `error: String`;
  `TextWrite` has `ok: Bool`, `error: String`. File-not-found, permission failure
  and invalid UTF-8 return `ok: false`; other host failures do likewise unless
  resource limits are exceeded. No ambiguous empty-string sentinel.
- Paths resolve relative to the process working directory. This API does not
  provide a sandbox boundary or elevated permissions. Writing replaces the whole
  file. The first implementation must specify an atomicity policy before use for
  durable task storage; partial writes can corrupt data. The recommendation is
  same-directory temporary file, flush, then rename/replace with explicit
  cross-platform failure handling, but the exact durability guarantee requires
  implementation evidence.
- File content uses UTF-8 and a bounded byte count. The initial cap proposed
  for each read/write is **16 MiB**. Existing stdout limits remain separate.

Stage 2 is intentionally separate so argument/input support can be validated
before filesystem behavior is chosen. Binary files, append, directories,
transactions, async networking and persistent handles remain future API design.

## Alternatives and tradeoffs

1. **Recommended:** approve Stage 1 with explicit EOF record and streaming output;
   keep Stage 2 proposed until its atomic-write contract is reviewed. This
   unlocks a genuinely interactive but still in-memory task manager and permits
   backend-parity tests before persistence.
2. Approve arguments only. A one-shot command can receive data, but without
   persistence it cannot manage tasks across invocations. This also avoids the
   current buffered-output compatibility change.
3. Preserve buffered output and add input without prompts. Programs could consume
   piped lines but an interactive CLI would not show a prompt before reading.

## Acceptance tests after approval

The Stage 1 implementation needs source syntax, semantic, IR and both runtime
paths covered with real subprocess tests for Unicode, zero/multiple arguments,
`--` delimiters, empty line versus EOF, CRLF, invalid UTF-8, long input, visible
prompt before input, failure after output and repeatable input in test hosts. The
task manager then needs interactive add/list/complete/delete behavior with
deterministic stdin transcripts. The existing batch dogfood scenario stays as a
regression. Stage 2 needs missing/permission/invalid-encoding tests and evidence
for interrupted and successful writes on all supported platforms before task
persistence is claimed.

## Approval boundary

AGENTS.md says to “Document and pause before fundamental syntax, memory-model,
type-semantics or compatibility decisions.” The new delimiter, nominal standard
records and output timing are public syntax/type/compatibility choices. The
user approved Stage 1 on 2026-10-08. Stage 2 filesystem guarantees and APIs
remain unapproved and must not be inferred from the Stage 1 decision.
<a id="0015-text-file-io-and-atomic-replacement"></a>

## Text-file I/O and atomic replacement

Status: Accepted and implemented (2026-10-09). Builds on approved
[G13 implementation contract Stage 1](G13_IMPLEMENTATION_CONTRACTS.md#0014-cli-input-and-io-foundation), whose input and output
APIs are implemented. This decision applies to general Sovra programs, including
the task manager and future file processor; no application-specific host calls.

## Problem

Sovra programs can now receive process arguments and stdin, but cannot persist
state or read a text file. A one-shot task manager loses tasks at process exit.
Directly truncating an existing file before a write finishes can also destroy
the last good state. Both Rust interpreter and generated Node.js need the same
source API, result types and failure categories.

## Decision: Option A, bounded UTF-8 operations with replacement

Add two Rust-owned standard-library functions:

```svr
let loaded: std::TextRead = std::read_text("tasks.txt")
if (loaded.ok) { print(loaded.text) }

let saved: std::TextWrite = std::write_text("tasks.txt", "content")
if (saved.ok == false) { print(saved.error) }
```

`std::TextRead` is a public nominal record with `ok: Bool`, `text: String`, and
`error: String`. `std::TextWrite` has `ok: Bool` and `error: String`. On success,
`error` is empty. On failure, `ok` is false, returned text is empty and `error`
is a stable category: `not_found`, `permission_denied`, `invalid_path`,
`invalid_utf8`, `too_large`, or `io`. A successful empty file is distinguishable
from failure. Invalid UTF-8 is a read failure, never lossy conversion.

Paths are host-native and relative paths resolve against the process working
directory. No sandbox or implicit project-root chdir is introduced. Empty paths,
NUL and platform-invalid path encodings return `invalid_path`. Parent directories
must already exist. Symlinks follow host behavior; the API makes no security
boundary. Reads and writes are limited to **16 MiB of UTF-8 bytes** per call.

`std::write_text` writes a new, uniquely created file in the same directory,
flushes and syncs it, then renames it over the destination. A failure before the
rename leaves an existing destination intact. Temporary files are removed on a
handled failure. If the host cannot replace the destination with a rename, the
call returns `io`; it does not delete the old file and retry. This guarantees
whole-file replacement to other readers on supported filesystems under normal
operation. It does **not** promise durability across sudden power loss or across
unsupported/network filesystems. Neither function creates directories.
The later [G13 implementation contract](G13_IMPLEMENTATION_CONTRACTS.md#0021-private-text-file-replacement) specifies Unix
owner-only creation mode for the replacement file.

No open handles, append, locks, transactions, binary files or async I/O are added.
The task manager will eventually store a versioned line format in a single text
file. This API alone does **not** complete that application: Sovra still lacks
general text splitting and fallible numeric parsing needed to decode the file.
Those pure string/number APIs need a follow-up design before persistence is
claimed. The file format belongs in the app; the compiler knows only UTF-8 files.

## Alternative Option B: direct overwrite

Use the same API but truncate and write the destination directly. This is easier
to implement, but a write error may leave a partially updated task file. The
task manager cannot claim durable state under this option without another
recovery protocol. It is not recommended for the first production-grade file API.

## Implementation and acceptance gate

The standard function registry, semantic checker, application checker, IR call
execution, interpreter host and generated Node.js backend must agree. Tests must
cover empty/missing/Unicode/invalid-UTF-8 files, relative paths, failed parent
directories, size boundaries, read-only/permission cases where reliably testable,
existing-file replacement, and errors after prior printed output. Run equivalent
subprocess tests in both backends and on Windows, Linux and macOS. Fault injection
must verify an existing destination remains intact on a pre-rename failure.
The first file-processor dogfood slice can exercise these APIs immediately.
Task-manager restart and malformed-storage tests become required when the
separately designed parsing helpers and persistence implementation land. Preserve
the existing batch and stdin transcripts throughout.

## Approval boundary

The user approved G13 implementation contract Option A on 2026-10-09, after Stage 1 of G13 implementation contract.
AGENTS.md requires documenting
and pausing before fundamental type-semantics and compatibility decisions. These
new nominal result records, stable error categories and replacement guarantees
are public contracts. Approving this design decision authorizes general text-file operations;
it does not decide text parsing, binary I/O, networking or a broader resource/
ownership model. It removes a necessary file-I/O blocker without falsely marking
the task manager persistent.
<a id="0016-text-decoding-primitives"></a>

## Pure text decoding primitives

Status: Accepted and implemented (approved by user on 2026-10-09).

## Context

G13 implementation contract gives programs bounded UTF-8 file reads and atomic replacement writes. A
program still cannot recover structured state from the resulting string: there is
no substring operation or fallible integer parser. The Task Manager dogfood app
therefore cannot safely reload saved tasks. These operations should be general
stdlib functions, with identical interpreter and JavaScript behavior.

## Proposal

Add two pure functions without changing language syntax or existing operations:

- `std::split_once(text: String, delimiter: String) -> std::SplitOnce`, whose
  nominal result has `found: Bool`, `before: String`, and `after: String`. It
  splits at the first exact occurrence. If absent, `found` is false, `before`
  is the original text, and `after` is empty. An empty delimiter matches at the
  beginning (`found` true, empty `before`, original `after`). Matching respects
  UTF-8 boundaries; the operation does not normalize Unicode.
- `std::parse_int(text: String) -> std::ParsedInt`, whose nominal result has
  `ok: Bool` and `value: Int`. It accepts only ASCII decimal text matching
  `-?(0|[1-9][0-9]*)` whose value fits signed 64-bit `Int`. Invalid text,
  whitespace, a plus sign, leading zeros, and overflow yield `ok: false` and
  `value: 0`. The grammar accepts `-0` as zero.

Both result records have public readable fields and follow existing nominal
record and value semantics. Calls may be made from source and dependency
packages, and both functions are available in interpreter and JS output.

The Task Manager may use these operations to define a versioned, strictly
validated file format in its own application code. This design decision does not prescribe
an application schema or add dynamic arrays, arbitrary slicing, or a general
serialization format. File size remains subject to G13 implementation contract's read bound.

## Validation required

Test valid and invalid calls, result-field typing, Unicode delimiters, empty
and absent delimiters, signed boundaries, overflow, malformed numbers, and
interpreter/JavaScript parity. Add a restart and malformed-file dogfood case
before claiming Task Manager persistence.
<a id="0018-float-text-rendering"></a>

## Float text rendering across execution engines

Status: Accepted and implemented (approved by user on 2026-10-09).

## Context

`print` and `std::to_string` render Float through Rust `f64::to_string` in the
interpreter and JavaScript `String(number)` in generated code. Numeric values
can agree while visible output differs: `0.0 / (0.0 - 1.0)` prints `-0` in
Rust and `0` in JavaScript. JavaScript also chooses exponent notation at
different thresholds. The production audit leaves Float formatting policy
unresolved; the new runtime matrix excludes this undefined boundary.

## Recommended decision: canonical Rust-style decimal rendering

- Define Float display as Rust `f64` Display text for `print`, `std::to_string`,
  and nested array/record display in every supported execution engine. This
  preserves the existing Rust-facing output contract.
- Preserve the sign of negative zero (`-0`). Use the same spelling for
  non-finite values as the interpreter (`NaN`, `inf`, `-inf`) if arithmetic
  produces them. Render finite values as shortest round-trippable decimal text
  without exponent notation, matching Rust Display.
- Implement a JavaScript formatter and validate it against Rust across signed
  zeros, powers of ten, threshold cases, subnormals, large finite values,
  infinities and NaNs. Check scalar and nested display, including `to_string`.
  A verified mismatch blocks acceptance of the formatter; do not normalize
  numeric values to conceal it. The initial differential corpus covers 131
  finite literals plus signed zero and arithmetic non-finite values.
- This changes generated JavaScript's visible text for some existing programs.
  It does not change Float arithmetic, comparison, parsing, or source syntax.

Alternative: leave each backend's native formatting in place and document
backend-specific text output. That avoids a compatibility change but leaves
observable behavior divergent, contrary to the production parity target.
<a id="0019-process-exit-status"></a>

## Explicit process exit status for executable programs

Status: Accepted and implemented (2026-10-09). The user approved the
recommended explicit process-status API.

## Problem

Sovra programs can read arguments and files and report application failures,
but `svr run` exits successfully when a program only prints an error. Generated
JavaScript has the same limitation. The Task Manager's direct commands are
therefore awkward to use in shell scripts: a failed save or malformed state
cannot be detected through the process status. This is a general executable
program contract, not a Task Manager primitive.

## Recommended contract

- Add `std::set_exit_code(code: Int) -> Unit`. It sets the eventual process
  status without ending execution. The initial status is 0; the last successful
  call wins. Valid codes are 0 through 125 inclusive on every supported host.
  An out-of-range code is a runtime error in both execution engines.
- `svr run` returns that status after successful program completion and after
  flushing already produced output. Generated JavaScript sets
  `process.exitCode` and allows ordinary completion and stream flushing.
- An uncaught runtime error remains a nonzero tool failure regardless of the
  last registered status. Compile/check errors keep their existing CLI behavior.
  The existing interpreter `run` and `run_with_host` APIs retain their
  output-only contracts; an additive status-returning API serves the CLI.
- The Task Manager sets status 1 for invalid commands, missing/duplicate titles,
  malformed files and I/O failures, leaving successful operations at 0.
  Output wording and the existing bare `print` alias remain unchanged.
- The builtin is registered under the exact `std::` name and participates in
  the established builtin-collision rule. It does not change `main`'s return
  type or reinterpret existing return values.

The 0–125 range is deliberately portable across POSIX and Windows, reserves
larger conventional shell statuses, and avoids host-specific truncation. It is
an application-selected status, not an exception or a way to bypass cleanup.

## Alternatives

- Interpret an `Int` result from `main` as the process status. This changes
  the meaning of existing non-Unit programs and requires a compatibility rule.
- Add `std::exit(code)` that terminates immediately. This can skip normal
  flushing and application cleanup, so it is less suitable for the current
  synchronous runtime.
- Leave error text as the only signal. Shell automation cannot reliably
  distinguish failures from successful output.

## Acceptance after approval

Test valid/invalid codes, last-call behavior, output before nonzero completion,
runtime errors after status selection, source diagnostics, interpreter host
isolation, generated JavaScript, Windows/Linux/macOS subprocess results, and
Task Manager failures through direct commands. Update the spec, stdlib lesson,
CLI reference, release notes and version-one gates. Preserve the existing
interpreter public APIs and all successful programs' default status 0.

## Approval boundary

AGENTS.md requires review before fundamental compatibility decisions. Process
exit status is externally observable behavior for every executable program and
adds a public standard-library name. The user approved this contract on
2026-10-09. Source, runtime, CLI and JavaScript tests cover the implementation.
<a id="0020-unique-lines-primitive"></a>

## Exact line-uniqueness text primitive

Status: Accepted and implemented (2026-10-09).

## Problem

The v1 Task Manager validates unique task IDs and titles when it loads a
versioned text file. Its current Sovra implementation compares every decoded
row with all earlier rows. On Windows, both execution engines exceed ten
seconds when listing 1,000 tasks. A temporary diagnostic copy that omits both
uniqueness checks handles 1,000 tasks in under a second and 5,000 in a few
seconds, but it permits malformed state and cannot be shipped.

The language has `std::split_once` and `std::parse_int`, but no collection or
text-set operation for checking uniqueness efficiently. Do not introduce
Task Manager-specific compiler behavior or weaken corruption detection.

## Recommended contract

Add pure `std::lines_unique(text: String) -> Bool`. It treats `text` as a
sequence of exact LF-terminated UTF-8 lines. A final LF terminates the last
line and does not add another empty line; an unterminated final line counts
as one line. An empty string has zero lines. CR is an ordinary character.
Two lines are equal only when their Unicode scalar sequences are identical;
there is no normalization, case folding or trimming. Empty lines participate
in duplicate detection. Both engines return true exactly when every line is
distinct.

The implementation scans once using a Rust `HashSet<&str>` in the interpreter
and a JavaScript `Set<string>` in generated code. It does not persist a set,
expose shared references, mutate the input or change array/record value
semantics. Interpreter and backend limits remain bounded by the input String
and host memory, as with other pure text operations.

The Task Manager will gather decoded IDs and titles into two LF-separated
strings, call this primitive once for each after validating individual rows,
and reject duplicate data exactly as before. The existing file format,
commands, error text and nominal type behavior stay intact. The primitive
itself is general-purpose for any line-oriented data.

## Alternatives

- General `Set<T>` collections. This is more flexible but requires new
  generic type, equality, construction and value-semantics contracts.
- Permit duplicate titles or defer corruption checks until a specific title
  is used. This weakens the current application contract.
- Keep quadratic checking and document a low capacity. This conflicts with
  the practical-capacity v1 gate.

## Acceptance

Cover empty, trailing-LF, empty-line, CR, Unicode and duplicate cases at
source, semantic, interpreter and generated-JavaScript levels. Benchmark the
unchanged Task Manager format at 100, 1,000 and 5,000 tasks in both engines;
assert malformed duplicate-ID/title files are still rejected. Update the
specification, text-decoding lesson, stdlib registry, dogfood status and log.

## Compatibility boundary

AGENTS.md requires review before compatibility decisions. This adds a public
`std::` callable, so existing user declarations with the same exact name
become builtin collisions under G08 implementation contract. The user approved the proposed
contract by directing implementation in the following turn.
<a id="0021-private-text-file-replacement"></a>

## Unix owner-only text-file replacement

Status: Accepted and implemented (2026-10-09).

## Problem

The approved G13 implementation contract `std::write_text` implementation creates a new temporary
file and renames it over the destination. On Unix the Rust and Node hosts use
the ordinary creation mode, typically `0666` masked by the process umask. If a
user previously restricted a task file to `0600`, an edit under a common `022`
umask can replace it with a `0644` file. Titles then become readable to other
local users when the containing directory permits access. This is a release
privacy concern for the Task Manager and any other Sovra text-file consumer.
The defaults and creation-mode controls are specified in the
[Rust Unix `OpenOptionsExt` documentation](https://doc.rust-lang.org/std/os/unix/fs/trait.OpenOptionsExt.html)
and [Node 22 `fs.openSync` documentation](https://nodejs.org/download/release/latest-jod/docs/api/fs.html#fsopensyncpath-flags-mode).

The replacement also has distinct symlink and concurrent-writer limitations.
This design decision does not claim to solve those: it changes only the mode of newly
created temporary files. Task Manager documentation already requires a regular
file in a private directory and one writer per file.

## Decision

For `std::write_text`, create each temporary file with owner read/write bits
only (`0600`) on Unix. The same mode applies to creation and replacement. A
restrictive umask may remove bits; the function does not add bits later. On
Unix this means a successful replacement cannot turn an owner-only task file
into a group- or world-readable file through mode bits. Replacing a previously
shared text file intentionally narrows its mode. Users who need group sharing
must arrange it outside this API or use a future explicit permission policy.

Use Rust's Unix `OpenOptionsExt::mode(0o600)` and Node's `openSync` mode argument
`0o600`. Keep exclusive creation, same-directory rename, 16 MiB bound,
result-record shape, error categories and pre-rename failure behavior unchanged.
This is a host file-creation policy, not a Sovra syntax or type change.

On Windows, these mode bits do not define an ACL privacy guarantee. Temporary
files inherit host directory security behavior; users must keep sensitive task
files in a private directory. Do not claim that this change preserves custom
Windows ACLs or prevents races. The source-level `std::write_text` contract
remains available in both engines, with the platform limit documented.

## Alternatives

- Keep the current host-default mode and require a private directory on every
  platform. This leaves the Unix `0600` to `0644` regression possible in a
  traversable directory.
- Preserve an existing file's mode. This can unintentionally grant access to a
  different inherited group after replacement; preserving owner/group and ACL
  metadata consistently across both hosts requires a larger design.
- Add a separate private-write API. This avoids changing `std::write_text`, but
  duplicates the file-write surface before version one is published.

## Acceptance

On Unix, test both hosts under a permissive `022` umask: new text files and
replacements of an existing `0600` file must remain no broader than `0600`.
Confirm contents, result records, and existing atomic failure tests remain
correct. On Windows, run existing text-file and Task Manager parity suites and
document the private-directory requirement. Keep symlink and concurrent-writer
limits explicit. Recheck source packaging and candidate artifact behavior.

## Approval boundary

AGENTS.md requires a pause before compatibility decisions. Narrowing mode bits
on successful `std::write_text` calls changes an observable public file-I/O
contract, even though it improves the default privacy behavior. The user
approved the recommended policy by directing implementation in the following
turn. Rust and Node hosts now request `0600` at temporary-file creation.
<a id="0022-terminal-safe-cli-text"></a>

## Terminal-safe display of untrusted CLI text

Status: Accepted and implemented (2026-10-11).

## Problem

The Task Manager accepts a title containing U+001B (ESC), stores it, and prints
it unchanged in `list`. A title such as `Safe` + ESC + `[2J` + `Spoofed` emits a
terminal clear-screen sequence. The same raw-output path exists for missing-title
errors and unknown interactive commands. This is reproducible with the current
interpreter and is relevant to generated JavaScript as well.

Line-break rejection does not cover these controls. A persisted file may contain
such a title even if new input is later restricted, so input checks alone cannot
make all output safe. This design decision does not change the text-file format or Unicode
identity of stored titles.

## Decision

Add a general `std::escape_terminal(text: String) -> String` function. It replaces
Unicode scalars U+0000 through U+001F and U+007F through U+009F with printable
ASCII `\u{XXXX}` notation, using uppercase hexadecimal digits and at least four
digits. All other scalars, including ordinary Unicode text and backslashes, pass
through unchanged. This is a display transformation, not a reversible encoding.
For example, ESC becomes the printable text `\u{001B}`.

Use that function for every Task Manager field sourced from a title or command
before printing it. Reject newly added titles containing one of those controls
with a static error message and nonzero status. Continue to decode existing
version-one files containing control characters; show their titles escaped and
leave their stored bytes intact until a normal edit. Exact title lookup remains
based on the original title, not its display form. Existing LF/CR title errors
retain their current message.

This changes Task Manager acceptance and display for control-bearing text. It
does not change Sovra string values, string equality, Unicode normalization,
`print`, or the file-I/O APIs. The standard function is useful to other CLI
programs and must have identical interpreter and generated-JavaScript behavior.

## Alternatives

- Reject control characters while loading a task file. This would make existing
  files unreadable instead of allowing users to inspect or repair their tasks.
- Escape only when stdout is a terminal. That requires a new terminal-detection
  contract and leaves redirected output unsafe for terminal viewers downstream.
- Continue raw output and document the risk. This is unsuitable for a
  production-quality Task Manager CLI.

## Acceptance

- A pre-fix regression demonstrates that ESC in a title reaches `list` output.
- Valid and invalid standard-call tests cover argument count and type; execution
  tests cover C0, DEL, C1, ordinary Unicode, and backslashes in both engines.
- Task Manager tests cover direct and interactive new-title rejection, safe
  listing of an older control-bearing file, missing-title and unknown-command
  errors, and preservation of stored bytes on read-only commands.
- Existing Task Manager transcripts, persistence migration, and package tests
  remain passing. Document the display rule and its compatibility effect.

## Approval boundary

AGENTS.md requires documenting and pausing before fundamental compatibility
decisions. Rejecting previously accepted title input and changing output for
stored titles are observable application contracts. This proposal needs user
approval before implementation. The user approved the recommended policy on
2026-10-11; the standard function and Task Manager policy are now implemented
in both execution engines.
<a id="0024-file-manager-filesystem-capabilities"></a>

## Filesystem capabilities for a full Sovra File Manager

Status: **Proposed; no new filesystem API approved or implemented.**

## Context

Approved G13 implementation contract supplies bounded UTF-8 `std::read_text` and atomic
replacement `std::write_text`. Those operations support the existing File
Processor and the new local File Manager Preview/Copy slice. The browser host
currently enumerates a user-selected trusted directory with Node.js; Sovra
executes file reads and copies. Sovra cannot enumerate directories, inspect
file kinds, move or remove files, or access binary content. Claiming a full
file manager would be inaccurate.

Directory enumeration also exposes a language-design gap: executable Sovra
arrays exist, but array types are not nameable in public function signatures.
A returning `DirectoryRead { entries: [DirEntry] }` API therefore cannot be
added as a routine standard-library function without a type-system decision.
An open-directory cursor would instead require a resource/ownership and
lifetime model, which is likewise undecided. Platform filename encodings,
symbolic links, race behavior and error categories need explicit contracts.

## Proposed sequence

1. Keep the browser host's directory listing as a **private adapter** for the
   current trusted-workspace prototype. It passes selected native paths to
   Sovra's already approved text APIs. It is not a sandbox or public Sovra API.
2. Before introducing `std::read_dir`, select a general way to return a
   bounded collection of nominal records, or approve a resource-backed cursor.
   Define sorting, maximum entries/bytes, Unicode/non-Unicode filenames,
   symlink representation, mutation during enumeration, path errors and both
   execution engines' behavior. A string-delimited filename protocol is not
   acceptable because filenames can contain separators.
3. Separately review `move` and `remove` operations: file versus directory,
   replacement policy, symlink handling, atomicity/durability, cross-device
   moves, permission failures and irreversible deletion. The File Manager must
   not implement these by silently composing read/write in a way that claims
   atomic move or safe deletion.
4. Only after those general contracts and cross-platform tests are accepted,
   move enumeration and lifecycle rules from the Node adapter into Sovra and
   expand the dogfood application to navigation, move and delete. Binary file
   I/O needs a separate type and resource proposal.

## Decision required under AGENTS.md

Approval is required before changing public type syntax, array-return
semantics, resource/memory behavior or filesystem compatibility rules. The
first choice is **bounded collection return versus resource cursor** for
directory enumeration. This design decision records the dependency and does not approve
either design. A concrete API and failure matrix must be reviewed before
implementation. The existing private browser prototype may continue using
Node directory listing within its documented trusted-workspace limit.
<a id="0034-conditional-text-file-replacement"></a>

## Conditional text-file replacement across execution hosts

Status: **Accepted (2026-10-23); implemented in Rust and generated JavaScript.**
The user approved the proposed API and fail-closed recovery policy. Local Windows
execution is recorded in the development log; hosted/other-platform and clean-VM
qualification remain separate.

## Observed gap

G13 implementation contract guarantees bounded whole-file replacement, not serialized updates.
Task Manager one-shot and UI operations load a snapshot and later call
`std::write_text`. Interactive edits recheck their snapshot, but a different
writer can still replace the file between that check and the write. The compiled
desktop lease excludes other cooperating desktop windows only. Adding more host
leases would not protect direct interpreter, generated JavaScript or native calls.

`node scripts/probe-text-write-conflict.mjs` deterministically demonstrates the
existing contract through real Sovra execution. Two processes read `base` before
either writes; the first saves `base|first`, then the second successfully replaces
it with `base|second`. Interpreter/interpreter, JavaScript/JavaScript and both mixed
orders reproduce the lost update. Evidence is written to
`target/text-write-conflict/observation.json`, explicitly labelled an observation
of a limitation, not a passing concurrency gate. No compiler bug is claimed: the
existing API never promised compare-and-replace behavior.

## Recommended decision: additive conditional replacement

Add a general-purpose function, preserving existing unconditional `std::write_text`:

```text
std::write_text_if(path: String, expected_exists: Bool,
                   expected_text: String, replacement: String) -> std::TextWrite
```

This is a callable signature description, not new Sovra declaration syntax. Reuse
the existing nominal result record. Existing error categories remain available;
the new function additionally returns `conflict`, `busy` or `invalid_snapshot`.

- Validate inputs before creating a marker or modifying the destination. Both
  text arguments retain the 16 MiB UTF-8 bound. An absent expected file requires
  empty `expected_text`; otherwise return `invalid_snapshot`.
- Exclusively create a sibling `<filename>.svr-write-lock` using create-new
  semantics. An existing marker means `busy`, with no wait or automatic retry.
  Use the same marker spelling and protocol in Rust and generated JavaScript.
  Neither runtime interprets tasks or application profiles.
- While owning the marker, read the destination using bounded strict UTF-8.
  Require an exact existence/content match with the expected snapshot. A mismatch
  returns `conflict` and leaves destination bytes intact. Ordinary read failures
  preserve their existing categories and never trigger an overwrite.
- On a match, use the existing same-directory exclusive temporary file,
  flush/sync and atomic replacement implementation. Preserve Unix owner-only
  creation, Windows directory-security limits and pre-rename failure behavior.
- Release only this call's marker after completion or a handled failure. Never
  remove a marker merely because it exists or because its timestamp is old.
  Replacement success remains success if subsequent marker cleanup fails: it
  means content was committed, not that later writes are guaranteed available.
  A retained marker blocks subsequent conditional writes with `busy`.

## Approved scope and recovery policy

The first slice is cooperative, fail-closed coordination of one regular file in
a private, local directory. Canonicalize its existing parent directory so ordinary
relative paths and symlinked parent aliases share the marker. Reject a symlink
destination or non-regular existing destination as `invalid_path`; do not change
G13 implementation contract's existing functions or promise filesystem sandboxing. Network shares,
hostile directory mutation, hard-link object identity and noncooperating writes
are outside the guarantee. Locks are per destination, not multi-file transactions.

Process termination can leave the create-new marker behind, including termination
by desktop cancellation. Return `busy` until an operator has stopped every writer,
inspected the state and deliberately removed the marker. Do not infer death from
PIDs, lock age or a timeout. The user accepted this availability tradeoff before
implementation. A marker is not proof that another process is currently alive.
Automatic crash recovery needs a separately reviewed portable locking strategy.

No open language handles, ownership rules, closures, new syntax or dependencies
are needed for this first implementation. A failed comparison is not retried
automatically: application decisions must be recomputed from fresh data.
Unconditional `std::write_text`, old application binaries and external editors
remain noncooperating and can defeat the guarantee. Migrating only the desktop
host is insufficient; do not describe this as universal file protection.

## Implementation and qualification sequence

1. Add the callable registry/type checks and default interpreter host method,
   Rust implementation, IR call support and generated-JavaScript parity. Keep
   Rust 1.74 and existing stage APIs; add no application-specific builtin.
2. Add focused unit fault tests for compare/commit/cleanup paths, invalid input,
   missing/empty/Unicode/bounded files, conflicts, busy markers and preservation
   of existing data. Retain all existing unconditional-write tests unchanged.
3. Add deterministic same-engine and mixed-engine process gates: two callers
   with the same snapshot must produce one commit and one conflict or busy
   result, never two successful stale commits. Test competing initial creation,
   independent destinations and post-release reuse. Kill an owned holder to
   verify fail-closed orphan-marker behavior rather than claiming auto-recovery.
4. Migrate every Task Manager task-state save, including interactive, direct and
   UI paths, to compare against the actual snapshot read, not re-encoded data.
   Fail visibly on conflict/busy, preserve drafts where applicable, and never
   replay a mutation. Preferences/page files require their own snapshots; no
   cross-file atomicity is promised. Keep the desktop lifetime lease.
5. Synchronize specification, verified course material, stdlib reference,
   dogfood documentation and release gates. Exercise interpreter/JavaScript,
   rebuilt native CLI and packaged desktop behavior before promotion. Verify
   Windows/Linux/macOS separately; local Windows validation does not qualify
   other hosts or a clean Windows VM.

Local validation now covers eight existing/absent same/mixed-engine snapshot
schedules, Rust competing writers and pre-rename fault injection, both-engine
boundaries/BOM/marker/path tests, Task Manager interactive/direct/UI/preference
busy rejection and recovery after deliberate owned-marker removal. Native
runtime tests cover all 15 builtins, and packaged native controls retain drafts
on busy rejection. See the development log for exact executed counts/artifacts.

## Alternatives and approval boundary

Keep the current single-writer policy: no API work, but cross-client updates stay
unsupported. Host-only locking cannot coordinate direct Sovra execution. OS file
locks could release on crash, but portable safe Rust 1.74 and supported Node hosts
need an evaluated implementation/dependency strategy; do not replace this with
racy post-start checks or stale-marker deletion and claim equivalence.

AGENTS.md requires: "Document and pause before fundamental syntax, memory-model,
type-semantics or compatibility decisions." The public function, new error
categories, pathname rules and crash/recovery behavior are compatibility choices.
The user's approval authorizes the additive API and its explicit cooperative,
fail-closed limits, not a general transaction or filesystem security API.