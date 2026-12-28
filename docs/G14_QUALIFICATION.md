# G14 loopback HTTP qualification

G14 has a repeatable qualification command for the experimental Linux loopback
subset. This records implemented socket/HTTP behavior; client authentication,
complete HTTP conformance and production server support remain open under the
[completion contract](design/G14_COMPLETION_CONTRACT.md).

## Latest result — 2026-12-24

The full expanded Linux HTTP/HTTPS profile passed at `08566d1`, using the existing
bounded four-hour Rust-stage allowance. All 24 stages exited zero. All 903 Rust
tests across 23 required targets passed, with zero failures, ignored or filtered
tests. Source hashes matched at the start, after every stage, at completion and
against the checkout before this documentation-only update:
`301b2b564ff4f7008fa7da1a39337ca73827c443af0ca53947ee65f0eaad7eee`.
Compiler SHA-256:
`a50cfb8b209ea3d910709782356f838829e19becd2d2391427ef62086d0e2460`.
Evidence: `target/checked-evidence/g14-qualification/20261224T182256.218189Z`,
including `verification.json` and stage logs. Artifacts remain local, not published.

Command: `python3 scripts/qualify-g14.py --rust-timeout 14400`, with offline Cargo
and network-enabled test permissions. Linux x86_64/glibc 2.41; Rust 1.99.1 and
1.74.0; Node 24.22.1; Python 3.12.14. Run: 18:22:56–20:43:03 UTC, about 2 hours
20 minutes. The Rust stage took 7,259.409 seconds; coverage and source checks were
unchanged. The prior two-hour timeout report remains a failed historical attempt.

Formatting, all-target check, strict Clippy, MSRV check, fresh CLI build and the
security/language/catalog/link scripts passed. Sovra client-library (26), response
(6), routing (5), server-helper (21) and middleware (17) tests and applicable
CLI/source-free native consumers passed. This covers the later HTTPS helper,
explicit-address policy/connection/source/native work and composed JSON guard
through the tested revision. Explicit-address peers in this suite remain on
127.0.0.2; the separate local-interface report records same-host routing only.

This closes the fresh full Linux qualification gate for this revision, not G14
as a whole. Cross-machine/routed-network HTTPS, broader protocol/concurrency and
production identity/deployment work remain open. Windows compile/runtime, macOS,
browser and mobile qualification were not requested or performed. Later source
changes require new evidence. Documentation edits here are outside the tested hash.

## Historical result — 2026-12-19

The expanded experimental Linux loopback HTTP/HTTPS run passed for commit
`74acd22`. Evidence: `target/checked-evidence/g14-qualification/20261219T090037.235094Z`
contains the stage logs and `verification.json`. All 24 stages exited zero and
all stage-end source hashes matched the starting hash:
`f182424b4473c10059ce21dc15f732e05163b372a3418e288515d61ef62e85dc`.
The built CLI SHA-256 was
`9f5f8a0a4756dc7a29154199552f9ae66891933f20460309bfee7dd577e3a7a2`.

All 890 Rust tests across 23 required targets passed, with zero failures,
ignored or filtered tests. This includes TLS policy (5), transport (13), host
(6), and HTTPS source/CLI/native (5) tests. The Rust stage took 2,835.600 seconds.
Formatting, all-target checking, strict Clippy, Rust 1.74 checking and CLI build
passed. Sovra client-library (26), response (6), routing (5), server-helper (21)
and middleware (15) tests and their applicable CLI/native consumers passed.
Security, language-test, example-catalog and documentation-link scripts passed.

Command: `python3 scripts/qualify-g14.py`, with offline Cargo and loopback network
permission. Host: Linux x86_64/glibc 2.41, Rust 1.99.1 and 1.74.0, Node 24.22.1,
Python 3.12.14. Run: 09:00:37–09:55:23 UTC (about 55 minutes).

This supersedes focused-only evidence through `74acd22`, including the expanded
HTTPS source operation and native execution after project removal. The report's
profile label remains “experimental Linux loopback HTTP subset”; its required
TLS targets establish the expanded coverage. This documentation-only update is
outside the tested source hash; executable source is unchanged. Reports remain
local artifacts under `target`, not published evidence downloads.

G14 remains partial. Remote/DNS grants, inbound TLS, production trust and identity
lifecycle, broader protocol/concurrency/deployment work and additional-platform
runtime qualification remain open. Windows compile checking was not requested
or run. This result does not establish whole-repository CI or production readiness.

## Historical result — 2026-12-12

The complete expanded experimental Linux loopback run passed for commit `5ef4cf2`.
Evidence: `target/checked-evidence/g14-qualification/20261212T081917.401269Z`.
All 24 stages exited zero, with identical source hashes throughout:
`7894e2cd7fdef14ecaa4c8c22a503ac0095583e4820649b23cad4c609ae58bc9`.
The built CLI SHA-256 was
`2d54a873a1420dd97705d60c7003be092f97dec4376273d6957e86f82f4c727b`.

All 857 Rust tests across 19 required targets passed, with no failures, ignored
or filtered tests. The Rust stage took 2,045.697 seconds. The run also passed
all-target checking, strict Clippy, Rust 1.74, formatting, a fresh CLI build,
26 client-library tests, six response tests, five routing tests, ten server-helper
tests and five middleware tests. Source-free native consumers and independent
HTTP peers passed, including native lifecycle, signals and relocation cases.
Security/language/catalog/link scripts passed; the catalog covered 39 directories.
Total run: 08:19:17–08:58:35 UTC (about 39 minutes).

This supersedes the earlier focused-only evidence for routing, response helpers,
request helpers and middleware through `5ef4cf2`. Full logs and verification.json
remain in the evidence directory. This documentation update is outside the tested
source hash; executable source is unchanged. The historical reports below remain
intact. G14 remains partial: broader HTTP/TLS, remote networking, production
identity/deployment and other-platform runtime gates are not established by this
experimental Linux result. Windows compile checking was not requested or run.

## Historical result — 2026-12-07

The complete experimental Linux loopback run passed for commit `f1b0d6e`.
Evidence directory: `target/checked-evidence/g14-qualification/20261207T112046.192305Z`.
All 16 stages exited zero. The runner verified identical start/end source SHA-256:
`330b2948e3db057bb5717909fd3819d887e582b9f71f8cf35c28f271ba441923`.
The built CLI SHA-256 was
`2d54a873a1420dd97705d60c7003be092f97dec4376273d6957e86f82f4c727b`.

The Rust stage passed all 854 tests across 19 required targets, with no failures,
ignored tests or filtering, in 2,197.866 seconds. All 26 named HTTP library tests,
the independent CLI peer, Rust 1.74 checking, formatting, all-target checking,
strict Clippy, compiler-security/language/catalog/link checks also passed.
The catalog covered all 37 example directories. Total run: 11:20:46–11:57:32 UTC.

This supersedes the outstanding rerun noted in historical entries below; both
failed reports remain unchanged. Only evidence documentation changed afterward.
This closes the restricted-profile rerun, not all G14 requirements. Windows
compile/runtime, macOS, mobile/browser, remote/DNS/TLS, general concurrency and
production deployment remain outside this result.

## Subsequent test-package organization

After the full checkpoint above, response decoder/lookup coverage was added and
then moved to `examples/http-client-responses`. The original consumer has 26 tests
and the response consumer has six; all assertions were preserved. The current
runner adds response check/test/native stages (19 total), validates positive
named evidence for both test packages, and executes the source-free native helper
script. These changes have focused evidence in DEVELOPMENT_LOG.md; the historical
16-stage full checkpoint does not qualify these later additions.

## Running qualification

```sh
python3 -m unittest discover -s scripts/tests -p test_qualify_g14.py
python3 scripts/qualify-g14.py
# Also requires the installed Rust Windows GNU standard library target:
python3 scripts/qualify-g14.py --windows-compile
```

Prerequisites are a supported Linux x86/x86_64/aarch64 host, procfs, Git, Python 3,
Node, Rust stable with rustfmt/Clippy and exact Rust 1.74.0. Loopback binds and
child processes must be permitted. Unsupported runtime hosts refuse, rather than
count cfg-disabled tests as acceptance. Windows compile checking is explicit and
never establishes Windows runtime support.

## Retained evidence

Each run creates a unique UTC-named directory under
`target/checked-evidence/g14-qualification/`. It never overwrites an earlier run,
removes test executables or edits source files. Each stage retains its command,
exit status, duration and combined stdout/stderr log. `verification.json` starts
with `success:false`, is updated after each stage, and records failure or
interruption before exit. A failed command stops qualification. Non-Rust stages have a 20-minute timeout. The aggregate Rust suite defaults to
120 minutes because it serially rebuilds many standalone-native fixtures.
`--rust-timeout SECONDS` selects a bounded 1..14,400-second limit for that stage
only; each executed stage records timeout_seconds. Timeout/interrupt handling
terminates the process group and retains failure. Increasing this execution
budget does not change coverage requirements or any application deadline.

The source SHA-256 covers Git-tracked and nonignored new repository inputs,
including documentation, scripts, CI and source; ignored build artifacts and
Python bytecode do not enter it. Relative paths and executable bits contribute;
source symlinks and symlinked parent directories refuse. Source changes before/during/after a
stage invalidate success. Finish source edits before running qualification.
Initial source-capture failures also retain `success:false`, even before a source
hash is available. Tracked missing files and nonregular file substitutions refuse.
Linux capture opens each parent directory and file with no-follow descriptors;
nonblocking file opens prevent FIFO substitution from waiting for a writer.
Regular-file identity, size, mode and modification/change timestamps are checked
around reading and against a guarded path reopen. Replacement or growth refuses.
The Git manifest is capped at 4 MiB, source count at 10,000, each file at 16 MiB
and aggregate source bytes at 128 MiB. Reads stop at the admitted byte bounds.
These checks are not hard preemption of filesystem I/O or an atomic whole-tree
snapshot against a privileged malicious process.

The report retains exact toolchain version logs and the built CLI SHA-256.
This is evidence about observed inputs/outputs, not cryptographic attestation
or protection against a malicious privileged local process.

## Checked scope

The runner performs formatting, locked all-target checking, strict all-target/
all-feature Clippy, library and focused integration tests, exact MSRV checking,
a fresh CLI build and four Node security/language/catalog/documentation checks.
The optional Windows stage adds compile checking only. No test-count threshold
substitutes for coverage: every required Rust target must appear exactly once
with positive passing counts, no failures, no ignored tests and no filtering.
A missing or cfg-disabled target cannot pass qualification. The HTTP library
stage also requires a positive summary with zero failures, equal passed/total
counts and matching unique PASS test names. Missing, duplicate, contradictory or
unexpected output fails even when the command exits zero. Parsed names/counts
and coverage validity are retained in verification.json; later stages stop on
invalid evidence. This validates the observed report, not an independent source
test inventory. See [library evidence criteria](design/G14_LIBRARY_QUALIFICATION.md).

The Rust suite includes owned sockets, network host/policy, actual network CLI/
native clients, fixed/chunked framing, validated-discard trailers, Continue,
Host/Origin/method/target admission, the trusted Bearer-verifier embedding
boundary, strict external verifier command protocol/cleanup, aggregate HTTP admission
(counting/clock boundaries/pre-verifier 429) and independent
actual authenticated CLI/native HTTP/JSON clients. Current coverage includes
owned head/body/Continue/final/refusal polling, two-slot delayed-peer interleaving,
private process-state polls and two-job pending command verification with gated
independent clients and direct-child cleanup. Trusted-provider compatibility
defaults and blocking APIs remain synchronous.
Existing v3 host and data CLI/native workflows also run. Native tests delete
project files, clear the environment and remove Node/PATH availability. The
existing G13 complete-source suite and IDE host evidence remain separate.

Eighteen Python regressions test failure retention/stop behavior, absent commands,
timeouts, source edits/new files, target counting and silent skips, plus linked/
missing/special inputs, parent links, mid-read mutation/replacement and capture
limits. CI runs the
runner separately on Linux x86_64 and ARM64 and uploads reports even on failure.
Configured CI jobs are not proof of a hosted pass; collect actual uploaded
results before claiming hosted ARM64 acceptance.

## Hosted restricted-profile evidence (2026-11-25)

[CI run 45604357126](https://github.com/peterbwire/Sovra/actions/runs/45604357126)
qualified revision `e47470d6fd608ebb0e155ec3a431d2a5557c8904` on both
Linux x86_64 and aarch64. Downloaded artifact reports were inspected, rather than
inferring acceptance from job configuration. Each passed 770 Rust tests and all
13 mandatory stages, with identical start/end source hash
`fa3054691e1a1131d84ee00066b59ecb46cb40910ab16e62f1990377c2ace3fe`.

| Host | Artifact ID | Report directory |
| --- | --- | --- |
| Linux x86_64 | 15017836497 | `20261125T112608.488540Z` |
| Linux aarch64 | 15017317466 | `20261125T112639.048690Z` |

The optional Windows compile stage was not requested by these hosted profiles;
its separate local evidence does not establish Windows runtime acceptance. The
same run passed broader macOS/Ubuntu Rust/tooling jobs and both supported G13
Linux profiles. The Windows job failed two formatter test expectations, addressed
in the subsequent follow-up; the whole CI run is not green. Later edits require
fresh evidence and do not change these reports' qualified revision.

## Refreshed hosted evidence (2026-11-25)

At revision `c567662`, [run 45676175402](https://github.com/peterbwire/Sovra/actions/runs/45676175402)
passed G14 on x86_64 and aarch64. Both downloaded reports were inspected: each
passes 773 Rust tests and all 13 mandatory stages with matching start/end source
hash `6892e113fad1946f5177d5cc152191b365b3c1c6cc26acfc97c896d50465cb65`.
The ARM64 artifact is 15052433443 (`20261125T183311.933756Z`); x64 is
15052419014 (`20261125T183806.043098Z`). This refresh includes verifier cleanup,
startup custody and default/one/zero admission through real CLI/native servers.
The optional Windows compile stage is separate; subsequent changes need their
own qualification. A G14 profile pass does not establish whole-CI or production
server completion.

## Consolidated local evidence (2026-11-25)

Revision `55451f1` passed all 14 stages of `--windows-compile` qualification,
including 773 Rust tests, strict Clippy, exact Rust 1.74 checking, Windows GNU
compilation and four Node checks. All 18 qualifier regressions passed separately.
The retained report is `target/checked-evidence/g14-qualification/20261125T182140.765554Z/`.
Its unchanged start/end source hash was independently rechecked after completion:
`7a638b426901be12746c7f5dd6c91681b72822aae66b4d636f0730645aee263e`.
This consolidates verifier startup/abandonment cleanup, configured zero/one/two
job admission, and actual CLI/native policy-transition acceptance.

Subsequent packaging/documentation edits do not change that qualified revision.
Windows hosted run 45673645777 passed Rust and formatter stages but failed
packaging because PowerShell resolved multiple Node installations into one
command path. Its follow-up selects the first executable in PATH order; fresh
Windows packaging execution remains required. Local compile checking never
establishes Windows runtime acceptance or production G14 completion.

## Combined follow-up evidence (2026-11-29)

Revision `88a0e64a4bca5132eb47c3f81abff272db067344` passed 783 Rust tests and
all 14 stages, including Windows compile checking. All 18 runner regressions
and separate VSIX admission regressions passed. The retained report is
`target/checked-evidence/g14-qualification/20261129T083210.809958Z/`.
The fingerprint was independently recomputed after completion and matched both
report hashes: `faf6ea1ce4d91432b7acab32e1749fac9e0c8995d758597c76d3d158f560a9f1`.
This consolidates drain controls, the actual shutdown driver and the current
process/verifier regressions. Later harness/documentation changes do not alter
that qualified revision.

[Hosted run 46242023500](https://github.com/peterbwire/Sovra/actions/runs/46242023500)
at `dc1c1dcea4cdff63eeaf00b1c2c3cab9ce1f6723` passed the complete Windows
Rust/formatter/build-install job, the downloaded Windows toolchain job, macOS/
Ubuntu checks and both supported G13/G14 Linux profiles. Its downloaded-native
application report records success with developer tools absent from PATH, but
that job failed because the PowerShell wrapper inherited an intentional negative
native exit status. The follow-up explicitly exits zero only after all assertions
and finally cleanup complete; failure paths still throw. Fresh Windows execution
of that harness fix remains required. The report keeps clean-machine qualification
false; passing these jobs does not establish Windows network runtime support or
production G14 completion.

## Completion boundaries

Implemented and locally qualified behavior covers the documented restricted
loopback HTTP lifecycle and independent CLI/native consumers. The following
remain open and must not be inferred from a passing report:

- Reviewed production credential backends, issuance/storage/lifecycle,
  identity/per-route authorization and deployment policy.
- Complete HTTP protocol/conformance coverage and retained/verified trailers.
- Production/preemptive scheduling, configurable readiness-driven pools, streaming,
  TLS and remote serving; bounded example I/O interleaving is implemented.
- Windows/macOS runtime, browser/mobile targets and release qualification.

Optional Host/Origin/method/target policies preserve the documented absent-policy
behavior and do not constrain explicitly granted raw socket protocols. A passing
runner neither enables these policies implicitly nor authenticates clients.

## Hosted acceptance after Windows harness fixes (2026-11-29)

[Run 46271776989](https://github.com/peterbwire/Sovra/actions/runs/46271776989)
at revision `3c29f1e` completed all ten jobs successfully: Windows/macOS/Ubuntu
checks, Rust 1.74, G13 and G14 Linux x64/ARM64 qualification, downloaded Windows
toolchain and downloaded standalone executable acceptance. This confirms the
Windows staging reset and explicit harness success exits on that revision.
It does not qualify Windows network runtime, clean-machine distribution or
production HTTP deployment. Later commits require their own hosted results.

## Focused Linux signal and offline dependency acceptance (2026-11-30)

The [explicit one-shot signal mode](reference/http-signal-launch-v4.md) now passes
local actual SIGINT/SIGTERM clients for CLI/native idle, graceful and forced
shutdown, repeated signals and unchanged default SIGTERM termination. A native
artifact built from a relocated checked payload with an empty Cargo home in a
socket-denied sandbox passes those cases after both project and payload removal,
with Node/Rust absent from runtime PATH. Retained evidence is under
`target/checked-evidence/g14-signals/20261130T093358.402294Z/`.

Strict all-target Clippy, exact Rust 1.74 offline checks, Windows GNU compilation,
28 network-host tests and five native-builder guards pass. Vendored-source and
source-archive refusal tests pass; an augmented actual Cargo source package
installs offline with an empty Cargo home and runs new/check/run without Node.
The source package, payload and new checksum-manifest hashes cover the selected
six-package dependency closure. No prior aggregate report is extended to this
revision; fresh hosted/full frozen-source qualification remains pending.

## Authenticated signal shutdown on Linux

The authenticated HTTP integration target now qualifies pending verifier cleanup
under actual SIGINT and SIGTERM for both CLI and standalone native launch. The
test checks graceful authorization and forced expiry independently. It removes
the native project before launch and verifies listener reuse and child cleanup.
The target already belongs to the G14 qualification suite. The focused run and
its prerequisites are described in [signal launch](reference/http-signal-launch-v4.md).
A02 still requires a fresh aggregate run on the selected revision.

## Local HTTP library qualification stages

The qualifier now runs checked-data Check/Test for examples/http-client-library
and the independent typed-client CLI script after building svr. The consumer
contains ten field/refusal tests. The CLI script exercises success, wrong status,
wrong body and completion without peer EOF. Existing http_server_v4 health
tests retain CLI/native integration. Cargo source packaging includes stdlib
so packaged integration tests can resolve their included library fixtures.

These stages were run individually on Linux alongside all 18 qualifier harness
tests. The entire frozen-source qualification was not rerun for this change.

Source-archive verification on 2026-12-04 created the Cargo archive offline,
extracted it under target/http-package-check, and successfully ran cargo check
for http_server_v4 against that extracted manifest. The archive contained 1060
files. The checkout compiler also checked the extracted health-client package
and passed all ten extracted library-consumer tests using archive-relative
dependencies. This establishes source inclusion and dependency resolution for
those checks. Cargo's automatic package verification was disabled in favor of
the explicit extracted-manifest check. Complete archive runtime/platform
qualification remains open.


## 2026-12-06 qualification attempt and timeout correction

The run at `target/checked-evidence/g14-qualification/20261206T100740.750821Z`
retains success:false. Source SHA-256 was
`2c295c9a9273ee149c2b8b14ac8475890ca0813578ed6fad603925d0dc67c2e7` and remained
unchanged through the Rust stage. Formatting, checking and Clippy passed.
The aggregate Rust stage hit the previous 1,200-second cap (exit 124) during
http_server_v4; no individual test failure was reported. Thirteen completed
target summaries contain 764 passes, including 606 library tests; these partial
counts do not establish complete Rust coverage. Later MSRV, fresh CLI, library
and Node qualification stages did not run. The original report is preserved.

The runner now supports the longer bounded Rust-stage budget described above.
Its 23 unit tests pass, including timeout retention, per-stage isolation,
argument bounds, source-drift refusal and library evidence validation. A fresh
full run with the corrected budget remains required. This is not G14 completion
or additional-platform qualification.


## 2026-12-07 recovered rerun and catalog correction

The retained run `20261206T114135.487616Z` completed the full required Rust stage:
854 passes across all 19 targets, no failures/ignored/filtered tests, in
2,177.837 seconds. MSRV, fresh CLI build, all 26 HTTP library tests, the independent
CLI peer script and Node security/language checks passed. Source fingerprint
`c5269c78c1be75df1b0b6cef355b0ed26c30b5ac869d6aad51a6b39b500bd232` remained stable.

Overall success stayed false: the example-catalog stage found the newly added
http-client-library directory unclassified, and the final link stage was skipped.
The catalog now classifies that consumer as experimental/data, Linux, execution
via tests. The existing catalog regression then passed for all 37 directories,
and documentation links passed separately. A first restricted local rerun hit
spawnSync EPERM; rerunning with qualification's sandbox permissions passed.

These are a complete Rust-stage result plus focused catalog/documentation
correction evidence, not a new all-green frozen-source report. The original
failed report is retained unchanged. No compiler/runtime code changed for this
correction, and no additional-platform or production qualification is claimed.


## Subsequent routing-library foundation

The current runner also checks/tests `examples/http-routing` and runs its
CLI/native consumer (22 stages total). Positive named test evidence is required
for the routing test stage. This foundation has focused evidence in the
2026-12-09 development log; it was added after the historical full checkpoint.
No new full frozen-source qualification is implied by adding stages.

## Server request reader library follow-up (2026-12-10)

The runner now adds `http-server-library` (23 stages total). Its independent
consumer harness requires exactly five named passing source tests, runs the CLI,
builds a native executable, removes app and library source, clears PATH, and runs
all five behaviors again through the executable. This stage covers pure request
field/decoding helpers, not live transport or server integration. Adding the stage
does not extend the dated full qualification checkpoint to current source.

The response-construction follow-up expands the same `http-server-library` stage
to ten named tests (five request and five response cases), including descriptor
shape, binary/text/JSON preservation, final-status limits and bodyless rejection.
Stage count remains 23. The standalone consumer runs all ten tests again in its
native entry point. This does not establish new live-server or full qualification.

## Middleware foundation follow-up (2026-12-12)

The runner adds `http-middleware` (24 stages total). It requires five named source
tests, CLI execution and a native consumer with app and both dependency packages
removed and PATH cleared. Coverage is the pure post-receive byte gate and explicit
short-circuit sequencing, not live HTTP integration or pre-body admission. The
historical full qualification checkpoint is unchanged.

## Request-header lookup follow-up

After the `5ef4cf2` full checkpoint, the server-helper consumer expands from ten
to fifteen named tests for received-header lookup and its 64-entry ceiling. The
same source-free native harness executes all fifteen. Stage count remains 24.
This later addition has focused evidence only; the dated full result does not
cover it.

The later Content-Type gate expands the middleware consumer to ten named tests,
including exact-value policy, duplicates, error propagation and short-circuiting.
Its focused CLI/native evidence does not extend the `5ef4cf2` full checkpoint;
the runner still has 24 stages.

The restricted JSON media follow-up expands the middleware consumer to fifteen
named tests, adding casing/OWS/quoted UTF-8, full-value refusal, 256/257 boundaries,
header errors and short-circuit behavior. The same native harness runs all fifteen.
These are focused results after `5ef4cf2`, not a replacement full qualification.

The later form-query helper expands the server-library consumer to twenty-one
named tests, including decoding/errors, duplicate order and 256-byte/32-field
boundaries. The existing source-free native harness executes all twenty-one.
The dated full `5ef4cf2` checkpoint does not cover this later addition.

## Historical HTTPS runner expansion — 2026-12-14

The runner now requires `tls_policy_v4`, `tls_transport_v4`, `tls_host_v4` and
`https_source_v4` in addition to its prior Rust targets (23 including the library).
The source target includes independent-peer VM/CLI execution, VM cancellation and
materialization refusal, and standalone native HTTPS after project deletion with
cleared PATH and external policy/trust. Existing source capture bounds remain
unchanged and admit the expanded checkout. Qualification-runner regressions pass.

At this checkpoint only runner expansion and targeted acceptance were complete.
The 2026-12-19 full Linux result above now covers TLS/source integration through
`74acd22`; platform-specific gates remain open. See the
[experimental HTTPS contract](reference/https-client-v4.md).

## HTTPS client-library helper — subsequent focused coverage

`http::client::get_https(endpoint,target)` now exposes the qualified host operation
through the existing Sovra package. `https_source_v4` additionally checks library
argument encoding and preserved errors; its CLI/native acceptance now imports a
copied local package removed with the application before native launch. The raw
host-call VM cases remain. The target now contains nine tests. These changes postdate
`74acd22`; the latest full-run totals above remain historical exact-revision evidence.

The subsequent library failure/decoding slice adds four authenticated response
scenarios and five exchange failures, all through copied Sovra package execution.
The focused `library_https` filter passes three tests and intentionally excludes
five existing source/native cases. No new full qualification is implied.

A further focused decoder case covers authenticated Unicode/exact-integer JSON,
invalid UTF-8 and duplicate JSON keys, with repeated reads preserving the response
and raw bytes. The `library_https` filter now runs four tests and excludes five
existing cases. These remain focused results after the last full qualification.

## Fixed-order middleware composition — subsequent focused coverage

The middleware consumer now includes `guard_json` ordering, error and immutability
checks (17 named tests). The existing mandatory middleware qualification stage
runs this consumer in CLI and source-free native modes. These source changes are
later than the recorded full qualification; historical totals are unchanged.

The reference `/json-media` server route now consumes `guard_json`, retaining the
earlier global body check. The independent server client adds an exact 1,024-byte
UTF-8 JSON body and an oversized body with duplicate Content-Type headers. Its
fixture accepts 46 connections for the expanded sequence. These changes require
fresh qualification; they do not alter the historical full-run evidence above.

## Remote TLS policy snapshots — subsequent focused coverage

The approved explicit-address strategy now has shared local/remote policy
validation and immutable snapshots. `tls_policy_v4` contains nine tests; staged
remote execution refuses before socket effects. These changes require fresh
full qualification and do not establish non-loopback connectivity. Existing
loopback TLS host acceptance is retained separately.

## Exact-address TLS connection path — subsequent focused coverage

The admitted TLS path now connects to captured address/port metadata with the
approved timeout cap, exact peer verification and existing shared ownership.
`tls_host_v4` adds three tests and `network_v4` adds a checkpoint-deadline test.
The independent address-selection peer uses 127.0.0.2: this is not non-loopback
qualification. Public loopback adapters retain their previous boundary. Full
frozen-source and explicit-address source/native acceptance remain outstanding.

## Explicit-address source/CLI/native acceptance

The HTTPS source target now contains ten tests. Its native harness builds once
and executes the same binary under local and explicit-address policies after
project/library deletion with PATH cleared. Source tests also preserve successful
response descriptors, certificate-name/truncation errors and absent-authority
refusal. The explicit-address peer binds 127.0.0.2, so actual non-loopback and
full frozen-source qualification remain open. Historical full-run totals remain
unchanged; this is subsequent focused acceptance.

## Non-loopback local-interface acceptance — 2026-12-23

Six opt-in CLI cases passed on an assigned eth0 IPv4 address. See the
[retained scope, hashes and command](reference/https-local-interface-acceptance.md).
Routing stayed on the same host. This is not cross-machine/native remote or full
G14 qualification. The host-dependent runner is deliberately separate from the
mandatory loopback suite; missing infrastructure never completes the remote gate.

## Relocated offline packaging recheck — 2026-12-23

The current implementation through `797329a` passed the source-vendor archive
checks and Linux relocated offline native signal-server test. Retained evidence:
`target/checked-evidence/g14-offline-packaging/20261223T211957.803493Z`.
Both stages exited zero. Start, stage-end, final and pre-documentation checkout
source hashes matched:
`c79574d3a751da0d66a5177b6e75bef591384c30c7df308567677b81cd809c68`.
Compiler SHA-256:
`a50cfb8b209ea3d910709782356f838829e19becd2d2391427ef62086d0e2460`.

Commands (offline Cargo, Linux loopback permission):

```sh
python3 scripts/test-source-vendor-package.py
cargo test --locked --test http_server_v4 relocated_offline_native_signal_server_runs_without_project_or_node -- --exact
```

Archive checks covered preserved bytes, duplicate vendor entries, traversal,
symlinks and atomic refusal. The native test passed one case with 28 intentionally
filtered cases in 114.38 seconds (115.263 seconds including command startup/build).
It copied the compiler and hashed runtime payload into an installation directory,
built offline with an empty Cargo home, deleted app/installation sources and ran
the native server with PATH cleared. Embedded Rustls/ring/license notices and
existing default/idle/graceful/forced signal behavior passed.

The retained report completed at 21:21:55 UTC. The environment restarted before
its output was collected; this record uses the completed report and test log,
not an inferred result. Documentation-only edits are outside the tested hash.
This is Linux packaging/startup evidence, not an HTTPS exchange from that relocated
payload, a new full G14 pass, cross-machine acceptance, Windows/macOS runtime
qualification or production readiness. Full G14 and cross-machine gates stay open.

## Expanded-run timeout — 2026-12-24

The full run at `206a481` did not pass. Retained evidence:
`target/checked-evidence/g14-qualification/20261224T122458.162715Z`.
Version checks, formatting, all-target check and strict Clippy passed. The Rust
stage reached its configured 7,200-second timeout (exit 124, 7,200.023 seconds)
while `http_server_v4` was running `typed_client_patch_in_cli_and_native`.
Thirteen completed Rust targets reported 768 passes and zero failures; these
partial counts do not establish full target coverage or a qualification pass.
Remaining Rust targets and all stages after Rust were not completed by this run.

Source hashes stayed unchanged through timeout and matched the checkout before
this documentation update:
`bea3f7c986203f2e1da5b9f862d60bb9354d8340618844a7ecf0dbbcde25e999`.
The runner terminated the command process group; observed descendants were defunct,
not active work. The retained failed report is not overwritten. Native compilation
was materially slower than the previous full checkpoint. Retry with the existing
bounded `--rust-timeout 14400` option; other stage timeouts and all coverage/source
checks remain unchanged. A retry must complete independently before success is
recorded. Full expanded and cross-machine gates remain open.

## Hosted CI budget alignment — 2026-12-25

The Linux x64/ARM64 G14 matrix now invokes the same bounded
`--rust-timeout 14400` option used by the successful expanded run. Its outer job
budget changes from 45 to 300 minutes, allowing four hours for Rust plus an hour
for setup, remaining stages and artifact upload. This is a ceiling, not a promised
runtime or an additional test requirement. Per-stage limits, mandatory target
coverage, source hashes, failure handling and always-upload evidence are unchanged.
The job label now describes HTTP/HTTPS coverage.

The previous 45-minute job cap was shorter than the observed 140-minute passing
run and could terminate qualification before an evidence artifact was uploaded.
The 26 qualification-runner regressions and YAML parsing/configuration checks
pass locally. Hosted execution of this workflow change is not yet verified;
local evidence does not establish ARM64 or cross-machine runtime acceptance.


## Opt-in native HTTPS namespace evidence — 2026-12-26

[Run 51963117836](https://github.com/peterbwire/Sovra/actions/runs/51963117836) passed
seven harness tests and ten HTTPS cases at `1c6b6db`, including four native
executables after source removal with an empty environment except a cleared PATH.
The [namespace acceptance record](reference/https-namespace-acceptance.md) retains
exact topology, fingerprints, artifact digest and limits. Normal candidate/MSRV
jobs were deliberately skipped. This separate manual check does not replace the
full frozen-source result or establish a new full-suite pass. Neighboring address/
port isolation, broader platform and production acceptance remain open.


## Neighboring endpoint namespace evidence — 2026-12-27

[Run 52105923966](https://github.com/peterbwire/Sovra/actions/runs/52105923966) passed
at `a45d8cf`: twelve harness tests and eighteen CLI/native execution cases. Both
neighboring address and port observers passed before/after reachability probes
and recorded no unexpected connections for all eight isolation cases. The
[acceptance record](reference/https-namespace-acceptance.md) retains exact hashes,
artifact identity, topology and counts. This supersedes the preceding pending
neighbor-isolation gate, completing remote strategy milestone 4's Linux namespace
scope. Normal candidate/MSRV jobs were intentionally skipped; this is not a new
full-suite pass. Relocated offline HTTPS execution and refreshed consolidated
qualification remain next, with platform/production gates separate.
