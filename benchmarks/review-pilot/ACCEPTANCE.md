# Pilot acceptance — written before implementation

Hypothesis: Sovra patches with concise evidence may take less active human
review time without increasing acceptance of behaviorally faulty patches.
This pilot calibrates artifacts; it is not a measured comparison.

Feature: Task Manager CLI `completed-count <path>` prints exactly
`completed N\n` and exits 0, counting every saved task whose done flag is true.
An absent file is an empty list and must not be created. A valid empty file
reports zero. Count ignores UI filter/search/page preferences.

Unchanged: existing commands and output, persistent v1/v2 format, task order,
IDs, titles, completion flags, next ID, task bytes and preference bytes.
Repeated reads must not modify files or create write locks or sidecars.
No compiler, syntax, runtime or UI behavior changes.

Failure: wrong arity prints `error: expected completed-count <path>\n`
and exits 1 before file access. Corrupt state uses existing
`error: invalid task file\n`, exit 1. Other read failures use existing
`error: load CATEGORY\n`, exit 1. No successful count is emitted on failure.

Public behavior checks: missing/empty, mixed and all-complete lists; repeated
reads preserving bytes/mtime/directory entries; bad arity; invalid state; v1;
preferences do not influence count. Exercise interpreter and emitted JS.
Run existing persistence and GUI regressions to check preserved behavior.

The existing general matching_count helper may be reused with completed mode
and an empty query. No additional storage parser or save path belongs in the
production patch. The user's explicit pilot overrides the older app freeze;
the no-publication instruction overrides the prior automatic push workflow.
