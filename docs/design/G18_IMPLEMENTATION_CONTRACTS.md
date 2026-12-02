# G18 implementation contracts

These contracts preserve implemented behavior and constraints. Historical status
notes record their original checkpoint. Use the [G checklist](../18_TASK_COMPLETION_CHECKLIST.md)
for current completion and remaining work.

<a id="0025-standalone-executable-strategy"></a>

## First standalone executable strategy

Status: **Accepted for N1 implementation (2026-10-12).** The user approved the
embedded checked-IR direction; public build syntax and deployment policy remain
separate decisions.

## Context

Sovra's Rust interpreter already executes checked IR with process I/O and
text-file operations. Generated JavaScript requires Node. The Task Manager
CLI works, while its GUI is Node-hosted. A user-installed Task Manager must
eventually run on compatible Windows without Node, Rust or `svr` installed.
See [the technical plan](../architecture/NODE_FREE_APPLICATIONS.md).

## Proposed decision

First emit a native Windows executable containing a bounded, checked Sovra IR
image and a linked Rust execution runtime. Compilation and linking happen on
the developer machine. The program is interpreted *inside* its standalone
native executable; this milestone does not claim native machine code for each
Sovra function. Reuse current `ProcessHost` and IR semantics, preserve all
current execution targets, and prove exact-artifact behavior on clean Windows.

This choice establishes a distribution and runtime boundary before selecting
Cranelift or LLVM. A subsequent codegen backend must share conformance tests
and receive separate value, ownership, error and host ABI approval. The private
IR image is not a public cross-version serialization contract.

## Alternatives and tradeoffs

- Embed source and run the full compiler at every launch: easiest packaging,
  but does not establish an ahead-of-time compiled program and carries more
  compiler code and startup work. Rejected for N1.
- Translate IR directly to Rust: creates native code but requires complete
  lowering/parity before the first executable. Deferred as an experiment.
- Introduce Cranelift or LLVM immediately: both can emit native objects but
  still need Sovra value/stdlib/runtime design. Deferred until the smaller
  executable proof validates the host boundary.
- Bundle Node with generated JS: avoids a separate Node installation but
  retains a JS runtime dependency and does not meet the standalone-language
  direction. Not selected.

## Acceptance before claiming implementation

The generated Task Manager executable must perform persistent add/list/
complete/delete on a clean compatible Windows image without Node, Rust or
`svr`; match current interpreter output, state bytes and exit statuses; and
pass malformed-state and I/O-failure cases. Inspect imports and document
all OS/runtime dependencies. Keep JS and interpreter regression suites green.
The GUI remains Node-hosted until a separate UI host decision is approved.

## Approval requested

Approve N1's AOT checked-IR executable container and Rust runtime reuse as
the first implementation direction. This does **not** approve the illustrated
CLI syntax, a public IR format, native codegen ABI, GUI toolkit, WebAssembly
host contract or any change to Sovra language semantics. Those require
concrete proposals before implementation under `AGENTS.md`.
<a id="0027-native-build-cli"></a>

## First public native build command

Status: **Accepted (2026-10-14).** The user approved the proposed first-slice
contract. Implementation and qualification evidence are tracked in the
development log and native capability matrix.

## Context

Accepted G18 implementation contract approves embedded checked IR with the trusted Rust runtime,
but leaves public native build syntax and deployment policy to a separate
decision. Internal tests now cover Task Manager, local packages and all current
builtins. A relocated runtime source payload builds Task Manager without the
Sovra checkout. The Windows toolchain packages that snapshot.

The next step is an installed compiler command invoking this same general
pipeline. It must not change existing IR/JS output or language semantics.

## Accepted contract

```text
svr build --emit exe --output PATH SOURCE_OR_PACKAGE
```

- `--emit exe` builds a host-native executable using checked source/local
  package IR and the embedded Rust interpreter. It does not promise native
  machine-code generation for each Sovra function.
- `--output PATH` is required for executable builds and names the final file.
  Windows paths must end in `.exe`; other host paths have no required suffix.
  Explicit output avoids changing stdout/default artifact assumptions.
- No `--target` or cross-compilation support in this first slice. The installed
  runtime snapshot, compiler and Rust/linker host must be compatible.
- Locate `runtime-source` beside the installed `bin` directory. Development
  builds may use the matching repository source; tests must cover both cases.
  Validate the payload's complete file list, hashes and compiler version before
  invoking its build tools. Missing/mismatched/damaged payloads fail clearly.
- Rust/Cargo and a compatible linker are developer build-time requirements.
  Document them and report missing tools; do not download/install them implicitly.
  Programs contain their runtime and checked program image at completion.
- Refuse an existing output file, directory or link. Build in an owned staging
  directory on the destination filesystem, publish only after successful linking,
  and enforce no-overwrite behavior at publication time. Failure leaves any
  existing file untouched and cleans owned staging. Parent directories may be
  created; unrelated files are never removed.
- Exit 0 on success, 1 for source/payload/build errors and 2 for usage errors,
  consistent with existing CLI categories. Print the final path on success;
  compiler/build diagnostics go to stderr. Retain structured source checking
  through `svr check --format json`; no new native JSON protocol in this slice.
- `build` without `--emit` and `--emit ir|js` retain current stdout behavior.
  `--output` is initially accepted only with `--emit exe`; unsupported combinations
  are usage errors rather than silently changing existing output rules.

## Acceptance before marking implemented

Test valid/invalid command combinations, existing-output refusal and publication
races, malformed source/packages, missing Cargo/linker, corrupted/missing/version
mismatched payloads and staging cleanup. From an installed toolchain outside the
checkout, build the console template, Task Manager and a local package consumer.
Remove source/runtime/build dependencies and verify exact executable output,
errors, status and files. Retain all interpreter/JS and installation tests.

Clean compatible Windows VM deployment and supported-host qualification remain
required before publishing a supported executable target. This command does not
add a UI renderer, registry, new memory model, public IR format or ABI.

## Approval

The user approved the invocation, required output/no-overwrite policy, initial host-only
target scope, runtime discovery/validation and build-time Rust/linker requirements
as one first-slice contract. AGENTS.md requires pausing before compatibility
decisions. This contract is approved; subsequent target/ABI changes require
their own review.