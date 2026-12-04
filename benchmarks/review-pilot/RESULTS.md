# Observations — 3 December 2026

Checkout before pilot: f6c868b943fd280c8a0a356558c0c409c916dc6c.
Linux; svr 1.0.0, Node v24.22.1, Python 3.12.14.
No merge, commit, push, PR update or publication was performed for this pilot.

## Actual commands and outcomes

Commands ran from the repository root. Cargo environment:
`PATH=/workspace/.cargo/bin:$PATH CARGO_HOME=/workspace/.cargo
RUSTUP_HOME=/workspace/.rustup CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=1`.

| Command | Actual outcome |
| --- | --- |
| `cargo build --offline --locked --bin svr` | Pass, compiler rebuilt/checked by Cargo. |
| `target/debug/svr --version` | svr 1.0.0. |
| `target/debug/svr check dogfood/01-task-manager/main.svr` | Pass before and after app edit. |
| `target/debug/svr test dogfood/01-task-manager/main.svr` | Exit 1, E5002: no root-level test_ functions; zero tests. Not a test pass. |
| `node scripts/test-task-persistence.mjs` | Before: pass interpreter/JS. After initial edit: failed exact help-output assertion. Final: pass both. |
| `node scripts/test-task-completed-count.mjs` | Before edit: exit 1, unknown command vs expected success. Final: pass interpreter/JS, all cases. |
| `node scripts/test-task-gui.mjs` | Pass generated JS/interpreter workflows, escaping, controls, CSRF. |
| `python3 benchmarks/review-pilot/check_baselines.py` | Pass ten baseline cases per language; read-only scope only. |
| `python3 benchmarks/review-pilot/coordinator/prepare_controls.py` | Two correct controls pass; four seeded faulty controls fail oracle as intended. |
| `go version` | Failed: installed /usr/bin/go reports Unknown option: version; not a Go compiler. Python chosen instead. |
| `git diff --check` | Pass for tracked edits. |
| `git diff --no-index /dev/null scripts/test-task-completed-count.mjs` | Exit 1 means differences; used to append the new public test to pilot.patch, not a test failure. |

The first persistence attempt under the default sandbox failed with spawnSync
EPERM before executing the compiler. Re-running with the available additional
process/network permission succeeded; this was an environment restriction, not
an app result. Node tests run locally; no remote service was contacted.
Selected raw outputs are retained in evidence/*.txt.

The eight-line app change adds only read-only dispatch and counting via existing
validated loading/helpers. A proposed help line was removed after the existing
test caught changed output. README documents the command while help remains
unchanged, as required by the prewritten acceptance criteria.

## Seeded faults versus natural development findings
Coordinator calibration seeds: counts-open and off-by-one, in both languages.
Exact oracle failures are in coordinator/seeds/validation.json. Correct controls
also execute under the same oracle. These patches are fixture-only; no seeded
fault was put in the product patch.

Natural development finding: the initial help addition violated the unchanged
output criterion and failed an existing test. It was fixed before delivery.
This is an observed authoring regression, not a reviewer miss or a measured
naturally occurring writer-agent fault in the blinded experiment. No independent
writer-agent trials have been conducted.

## Not measured / not run
Human reviewers: 0. Controlled writer-agent trials: 0.
Active human review time, false acceptance, confidence intervals and comparative
advantage: not measured. Header-only CSVs deliberately contain no observations.
The two reference solutions were produced by the setup author, who saw tests;
they are calibration controls, not fair independent writer samples.
The oracle needs independent maintenance/review and isolated distribution
before a controlled experiment. Five additional matched tasks in the protocol
remain planned.

No native-executable, Windows/macOS, full repository, full dogfood, permission-
denied, huge-state/performance or concurrency qualification was run for this
small app edit. Rust/compiler semantics were not changed; no compiler test
suite was rerun beyond building and checking actual source. GUI regression
coverage is from the existing test, not a live desktop inspection.

No recurring human-review friction has been observed, so no diagnostic,
navigation, testing-framework or language-syntax change is justified here.
The hypothesis remains untested, and this pilot supports no speed/accuracy claim.

## Automated follow-up, 4 December 2026

Running `python3 benchmarks/review-pilot/coordinator/prepare_controls.py`
accepted both correct controls and detected all six seeded faults. The two new
controls returned the expected counts and exit codes while overwriting the
saved view preference inside a temporary fixture. The runner checked for exactly
six persistence failures in each language, covering missing, empty, mixed,
all-open, all-done and legacy task state. Counts and error handling passed in
both faulty variants. These are automated observations on deliberately seeded
faults. Human review speed and AI reviewer accuracy remain unmeasured.

## Wrong argument count and persistent state, 4 December 2026

The previous oracle accepted a Sovra fixture that overwrote the view file on
an extra argument and then returned the expected error. Its result contained
zero failures. The oracle now snapshots directory entries, bytes and modification
times around each wrong-argument invocation. Both the Sovra and Python versions
of that fault now fail exactly the extra-argument persistence check. Running
prepare_controls.py accepted two correct controls and rejected eight seeded
faults. Running oracle.py against the actual Task Manager interpreter command
also passed. The snapshots detect observable changes at command completion.

## Existing list command, 4 December 2026

A seeded Sovra patch inflated the total printed by list while correctly
implementing completed-count. The previous candidate oracle returned zero
failures for that patch. A mixed-list compatibility case now checks exact row
order, IDs, labels, total, exit status, stderr and the filesystem snapshot.
The paired Python and Sovra faults each failed only the list output check.
Both correct controls and the real interpreted Task Manager passed. The runner
detected all ten seeded faulty controls. This measures coverage for these
specific faults. Reviewer speed and accuracy remain unmeasured.

## Interpreter and JavaScript calibration, 4 December 2026

The control runner now compiles every Sovra candidate to JavaScript and executes
the same behavior oracle through both backends. Validation records include the
backend. Both Sovra correct-control runs and the Python correct control passed.
All five Sovra fault types were detected in both backends, and all five Python
faults were detected. This is fifteen faulty executions across ten distinct
faulty patches. Compilation failure raises an error before behavioral scoring.
The run passed with no human reviews or measured reviewer timing.

## Generated valid task states, 4 December 2026

check_generated.py passed 48 executions across the actual Task Manager
interpreter, its emitted JavaScript and the Python correct fixture. Eight
deterministic states use sizes 0, 1, 2, 3, 8, 25, 26 and 50, noncontiguous
unordered IDs, mixed completion flags and Unicode/pipe titles. Each backend
reads each state twice. Expected counts come from the generated Boolean flags.
Task/preference bytes, modification times and directory entries are checked
after every read. Seed 20261204 and case counts are retained in
coordinator/generated-validation.json. The script also reruns all calibration
controls before generating states. These checks exercise valid v2 state only.
Reviewer timing and accuracy remain unmeasured.
