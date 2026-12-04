# Task Manager pilot review packet

## Intended behavior and invariants
Add read-only `completed-count <path>`: `completed N` on stdout, exit 0.
Missing state is empty; corrupt/read failures retain existing errors.
Existing command output (including help), storage, task ordering/IDs/flags and
preferences stay unchanged. No compiler/runtime changes.

## Start reading
The product diff is eight added lines in `dogfood/01-task-manager/main.svr`.
Start at `main` (arity and dispatch), then `one_shot` (validated load followed
by an early return), then existing `matching_count` / `matches_view`
(completed mode, empty query). No save operation is added.
`pilot.patch` contains product code, README and public test only; benchmark
infrastructure is deliberately outside that review diff.

## Requirement → evidence
Run `node scripts/test-task-completed-count.mjs` from the repository root.
It builds JS and runs the same assertions in the interpreter and JS backend.

| Requirement | Public assertion/case |
| --- | --- |
| Missing state returns 0 and is not created | missing file + existsSync |
| Empty and mixed counts | empty, mixed (noncontiguous IDs; Unicode/pipe title) |
| Done flags determine count | all open, all done |
| Legacy support | legacy with empty slots |
| Repeated reads preserve state | three calls per case; bytes, mtimeNs, directory entries |
| Preferences ignored/preserved | nonmatching open-filter and page sidecars in every valid case |
| No success on malformed state | bad header, duplicate IDs, invalid flag, unterminated row |
| Read failure stays an error | invalid UTF-8, bytes unchanged |
| Arity validated | missing path and extra argument |
| Other persistence/GUI behavior | existing test-task-persistence.mjs and test-task-gui.mjs |

Source check and tests pass on Linux; see RESULTS.md for exact commands.
The feature test fails on the parent app because the command does not exist.
This is feature development, not a claimed pre-existing bug fix.

## Unverified / where to look for bugs
Review the early return before saves and the use of empty query/completed mode.
The helper assumes rows already passed decode; keep load validation in front.
Tests do not prove absence of all possible filesystem writes, races or resource
exhaustion. They observe final bytes/mtime/directory state. Permission errors,
all filesystem types, native executable launch and Windows/macOS were not tested
for this pilot. Existing generic read limits and host behavior are inherited.
Do not interpret this packet or passing tests as evidence of review speed or
absence of bugs. The oracle and reference controls need independent custodian
review before a blinded study.
