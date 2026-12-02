# G05 implementation contracts

These contracts preserve implemented behavior and constraints. Historical status
notes record their original checkpoint. Use the [G checklist](../18_TASK_COMPLETION_CHECKLIST.md)
for current completion and remaining work.

<a id="0026-project-creation-cli"></a>

## Public console project creation command

Status: **Accepted and implemented (first slice).**

## Context

The first Windows toolchain ZIP installs `svr.exe` and a `svr-new.ps1` script.
That script creates a one-file console project, while `svr new` and `svr init`
are reserved and still report “not implemented.” The package-contained
self-test proves that the generated source checks and runs, including through
`svr run <directory>`. An installed compiler should eventually create projects
without a separate script or template path. This is a public CLI compatibility
decision; it does not change `.svr` syntax or runtime semantics.

## Proposed first contract

Implement only `svr new <path>` in the Rust CLI. Keep `svr init` reserved until
its separate in-place behavior is designed. Require exactly one path argument;
no default path, force flag, overwrite or interactive prompt in this slice.
Resolve relative paths against the process working directory. Reject an
existing destination, including an empty directory, before writing anything.
The basename becomes the manifest project name and must match
`[A-Za-z][A-Za-z0-9_-]*`, preserving the installed script's current naming
rule. Parent directories may be created; a creation failure must not leave a
partially generated project. Do not follow an existing destination symlink.

Generate exactly the existing console template:

```text
<path>/sovra.toml  [project] name = basename, version = "0.1.0", entry = "main.svr"
<path>/main.svr    fn main() { print("Hello, Sovra!"); }
```

The Rust binary should embed the template so `svr new` works from a standalone
compiler or Cargo source installation. Keep the packaged PowerShell script as
a compatibility wrapper that delegates to `svr new`; it should not maintain a
second generator. Successful creation exits 0; invocation errors exit 2;
I/O and project-creation errors exit 1. Errors go to stderr and name the path
without claiming that a partial project is valid. `svr --help` and
`svr new --help` must describe the implemented form. No change is proposed to
`svr check`, `svr run` or `svr build` behavior.

## Required tests and documentation

- Rust unit tests for project-name/path validation and no-partial-output on
  failures; CLI subprocess tests for help, missing/extra arguments, invalid
  names, existing destinations and successful creation.
- Check and run the generated source using the new binary; run the generated
  directory as a package; repeat through the installed Windows ZIP and the
  external-checkout test.
- Keep template bytes synchronized, or use one embedded source; update the
  spec only if any language-visible source changes (none proposed).
- Update `README.md`, toolchain guide, command help, roadmap, status and
  release qualification notes only after implementation passes.

## Decision

Approved: `svr new <path>` uses the existing ASCII name rule, refuses to
overwrite, embeds the template, and leaves `svr init` for a later decision.
The implementation lives in `src/project_new.rs` and is called by `src/cli.rs`.

## Failure cleanup hardening (2026-10-21)

Rollback records files whose exclusive `create_new` succeeded. It must not remove
a main/manifest file for which creation failed because another writer created it
after directory reservation. It removes only its recorded files and attempts a
nonrecursive directory removal; unrelated entries are preserved. This is failure
cleanup, not a filesystem transaction or lock against concurrent path replacement.
No naming, template, CLI or language contract changes.
<a id="0028-language-test-command"></a>

## First Sovra language test command

Status: **Accepted (2026-10-14).** The user approved the first-slice contract.
Implementation and validation are recorded in the development log.

## Context and implemented foundation

Before this milestone, `svr test` was reserved. The compiler already parses/checks ordinary functions,
and the trusted interpreter can execute their lowered bodies. The new Rust
`run_function_with_host_status` tooling API invokes a chosen zero-argument
lowered function without rewriting IR or replacing `main`. It preserves
existing helpers, function calls, host services and run semantics. An internal
`function_probe` example exercises source/package compilation and this API.

The public command needs explicit discovery, failure, effect and reporting
rules. It does not require new language syntax or a new memory model.

## Accepted first-slice contract

```text
svr test [--format human|json] SOURCE_OR_PACKAGE
```

- Parse and semantically check the entire source/local package before tests
  execute. Use existing package linking and privacy/type rules. This is executable
  compilation, never the partial application scanner.
- Discover only root-entry-file, top-level functions whose names start with
  `test_`. No implicit discovery in dependency packages or inline modules.
  Helpers retain ordinary functions and module calls.
- Discovered functions must have no parameters and return the existing Unit
  type (default Unit or annotations/aliases that resolve to Unit). Invalid test
  signatures fail the run before any test executes. This is a test convention,
  not a change to ordinary function typing. `main` is not required and is not
  automatically run; tests may explicitly call it with its existing semantics.
- Run tests sequentially in source order. Every test starts fresh call frames,
  local state and exit status. An ordinary successful return with status 0 passes;
  a runtime error or nonzero `std::set_exit_code` status fails. Continue with the
  next test after failures. Returned values are not interpreted as assertions.
- First slice uses the Rust interpreter. Native/JavaScript test targets and
  subprocess/process-isolation contracts require later work.
- Capture print output per test so JSON stdout remains one report. Arguments
  are empty and stdin is unavailable: attempts to read a line produce a clear
  runtime error. Tests retain existing bounded text-file APIs and execute relative
  to the caller's working directory. No filesystem rollback or sandbox is promised;
  tests must use their own temporary/private paths for destructive operations.
- No new builtin assertion API. Tests can use ordinary comparisons/branches,
  print failure details and select a nonzero exit status. Reusable assertion
  helpers can be ordinary Sovra library functions.
- Exit 0 when at least one test exists and all pass; exit 1 for source/package
  errors, invalid signatures, no discovered tests or any test failure; exit 2
  for malformed invocation/options. A testless input must not look like evidence.
- Human output shows per-test PASS/FAIL and totals, with safe display of captured
  text. JSON uses a new test-report schema 1 with input identity, tests, captured
  output, exit status, runtime error or null, aggregate counts and success.
  Source compilation failures retain existing diagnostic codes and spans.

## Implementation milestones after approval

1. Shared discovery/Unit resolution behind compiler/tooling APIs, with valid and
   invalid signatures, alias/import coverage and no-execution-on-error tests.
2. Capture host and sequential runner preserving errors, status resets and
   file behavior; ordinary helper calls and explicit `main` calls remain correct.
3. CLI invocation, human/JSON output and subprocess regressions. Add a verified
   course lesson and template tests, then installed/out-of-repository acceptance.
4. Test existing reusable dogfood packages through real Sovra execution. Keep
   compiler Rust tests and application behavior independent and passing.

## Approval

The user approved this first command's invocation, discovery/signature convention,
execution/effect rules, status categories and reporting boundary together.
AGENTS.md requires pausing before compatibility decisions. The Rust execution
foundation and public command are implemented. Later test targets/process-isolation
contracts require their own reviewed extensions.
<a id="0031-toolchain-doctor"></a>

## Toolchain environment diagnostics

Status: **Accepted (2026-10-20).** The user approved the proposed command,
targets, exit statuses, schema and bounded read-only probe contract.
Implementation and validation are tracked in the development log.

## Context and inspected implementation

At proposal time the CLI supported new/check/run/test/build, with reserved future
commands listed in `src/compiler.rs`. Doctor was not registered. Runtime payload discovery
and version/hash validation are private functions in `src/native_build.rs`.
`toolchain/install.ps1` checks the complete package integrity manifest before
installation. `toolchain/verify-install.ps1` creates/checks/runs/tests a temporary
project, while `scripts/test-windows-toolchain.ps1` tests installation and runs
acceptance with a restricted process PATH. These are existing implementation,
not a portable Rust environment-diagnostics command.

The private Windows desktop host uses Windows PowerShell and WPF. It does not
require Node or Rust to run an already-built application. Native compilation
still requires Rust/Cargo and a compatible linker on the developer's machine.
Do not conflate installed-compiler health, optional backends, desktop hosting,
successful linking, clean-machine qualification or release approval.

## Accepted public contract

```text
svr doctor [--format human|json] [--target interpreter|js|exe|desktop]
```

- Default format is human; default target is interpreter. Both `--format=value`
  and `--format value` forms are accepted, likewise for target. Options may be
  ordered freely. Reject duplicate options, unknown values/options and positional
  inputs with exit 2. `svr doctor --help` documents the contract and exits 0;
  combining help with other arguments is malformed invocation, not a probe run.
- Exit 0 when required checks for the selected target pass, 1 when any required
  check fails, and 2 for malformed invocation. Missing optional tools produce
  warnings, not interpreter failures. A report describes only the checks performed;
  success does not certify a native build or desktop application.
- No installation, downloads, PATH changes, project writes, user-source execution,
  registry modification, window creation or automatic repairs. Runtime/toolchain
  files are read only. Remediation is text, never executable commands automatically
  applied by doctor. Explicit developer-facing command suggestions are permitted.
- Check the running executable using `current_exe`, not whichever `svr` happens
  to resolve on PATH. Report compiled version, host OS/architecture and actual
  executable path. Report source-checkout fallback explicitly; an installed copy
  must not silently validate against its builder's checkout.
- Run an in-memory parse/check/lower/interpreter self-test using captured output,
  no process/file/input APIs and no application-specific program recognition.
  Self-test failure is required for every target.
- Inspect optional tools for the inventory, but mark target requirements explicitly.
  Never call a tool simply named by a report or a source file. Resolve fixed tool
  names on PATH and launch explicit argument arrays without a shell. Windows
  probes resolve executable files, not `.cmd`/`.bat` wrappers.

## Target requirements and evidence

| Check | interpreter | js | exe | desktop |
| --- | --- | --- | --- | --- |
| Compiler identity and in-memory self-test | Required | Required | Required | Required |
| Installed package integrity, if a packaged layout is detected | Required | Required | Required | Required |
| Version-matched native runtime source | Optional | Optional | Required | Optional |
| Runnable Node, supported host version | Optional | Required | Optional | Optional |
| Runnable rustc and Cargo, supported version | Optional | Optional | Required | Optional |
| Linker/build environment evidence | Informational | Informational | Warning if unproven | Informational |
| Compatible Windows PowerShell and WPF load probe | Optional | Optional | Optional | Required |

`js` means execution of generated Node JavaScript, not code generation alone.
Use Node >=22 as the initial supported execution-host floor. Rust must satisfy
the declared Cargo minimum (currently 1.74); parse versions numerically and report
unrecognized version output as unverified, never guess. A desktop target on other
OSes fails with a clear unsupported-host result; it does not claim a portable UI.
Optional failures never turn into required failures merely because a tool is absent.

Use existing runtime discovery/hash/version checks after extracting a shared,
read-only helper; preserve native-build behavior and test its callers. Implement
package integrity checking as a reusable Rust validator matching the installer:
schema, safe relative paths, unique complete file inventory and hashes. Bound
manifest size and traversal; refuse links/reparse points and paths outside the
package root. A missing manifest in a detected packaged layout is a required
failure. A recognized source build reports package-integrity `not_checked`, not
`pass`. An arbitrary relocated bare EXE must report installation files missing
rather than identify itself as a source checkout.

Probe `node --version`, `rustc --version` and `cargo --version` using resolved
executables. Desktop probing uses the Windows system PowerShell path in a hidden
STA process, no profile, with a fixed WPF assembly-load script; never invoke a
browser or show a window. Missing/blocked tools, nonzero exit, invalid output,
timeout and output overflow are distinct details, with useful remediation.
Preserve OS execution policy: report blocks rather than bypass them.

Probes have a five-second deadline and a 64 KiB combined output limit. Capture
both output streams concurrently, terminate and reap the direct child on timeout
or overflow, and release capture resources. The implementation uses uniquely
owned OS-temporary capture files instead of pipe-reader threads, so inherited
handles cannot strand blocked reader threads. It checks aggregate file size
while polling and reads at most 64 KiB plus one overflow byte; disk output can
overshoot between polls. Cleanup failures are reported. These internal temporary
captures do not modify project or installation files. This is bounded diagnostics, not a general
process-tree sandbox. Do not perform linking or invoke Cargo build. Report linker
availability as evidence/unknown rather than an actual native-build result.
Reference the existing native build acceptance procedure for full verification.

## Accepted report schema 1

JSON stdout contains exactly one report and no child-tool chatter:

```json
{
  "schema_version": 1,
  "kind": "doctor",
  "target": "interpreter",
  "success": true,
  "compiler": {
    "version": "1.0.0",
    "executable": "C:/Sovra/bin/svr.exe",
    "host_os": "windows",
    "host_arch": "x86_64"
  },
  "checks": [
    {
      "id": "compiler.self_test",
      "required": true,
      "status": "pass",
      "message": "In-memory compiler/interpreter self-test passed",
      "remediation": null,
      "evidence": null
    }
  ]
}
```

Stable check IDs: `compiler.identity`, `compiler.self_test`, `install.integrity`,
`native.runtime`, `tools.node`, `tools.rustc`, `tools.cargo`, `native.linker`,
`desktop.host`. Status is `pass`, `warning`, `fail` or `not_checked`.
Required checks must pass for success. Source-build package integrity is the one
explicit non-required/not_checked case. `evidence` is nullable text, bounded and
JSON escaped; remediation is nullable text. Keep fixed check order as listed.
Do not dump environment variables, credentials, full PATH or arbitrary config.
Human output escapes terminal controls in paths and tool output. JSON preserves
text with normal JSON escaping. Malformed invocation writes a human error to
stderr and emits no report, consistent with current CLI usage failures.

## Implementation milestones after approval

1. Private Rust report/check model, injectable environment and bounded child
   runner. Tests cover deadlines, output limits, missing/blocked tools, nonzero
   status, version parsing, stable ordering and optional-versus-required failures.
2. Shared read-only runtime discovery and strict package integrity validator;
   fixture tests cover corruption, missing/extra/duplicate members, path traversal,
   links and source/installed/relocated identity. Preserve native builder tests.
3. Real environment probes, captured in-memory self-test, CLI parsing and human/
   JSON output. Document verification limits; no stubs reported as passing checks.
4. Installed, out-of-repository and restricted-PATH acceptance: interpreter doctor
   passes without Node/Rust; js/exe fail for missing required tools. Desktop probes
   test assembly loading without launching windows. Add CI only for deterministic
   assertions appropriate to each host. Retain existing compiler/dogfood suites.
5. Rebuild the Windows toolchain and test exact extracted artifacts; update course,
   command reference, spec, help, changelog and development log. Keep course out of
   distributable archives under the existing packaging policy.

## Approval

The user approved the command/options, target meanings, Node floor, exit statuses,
report schema and read-only probe behavior on 2026-10-20.
No language syntax, type semantics, memory behavior or application runtime changes
are proposed. Existing command contracts remain unchanged.