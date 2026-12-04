# Review benchmark protocol — not a result

## Question and estimand
Does a Sovra patch require less active human review time than an equivalent
established-language patch, without a higher probability of accepting a patch
that fails independent acceptance tests? This study compares Sovra with Python
3.12. Go was not available: /usr/bin/go is a different program and rejects
`go version`. Do not label this a Go comparison.

Hold the review-packet format constant. This cannot separately estimate the
benefit of packets themselves; that needs another randomized factor.
The real app pilot and its author-visible tests are calibration only. Do not
include this conversation, its author, or the published-in-workspace controls
as fresh blinded observations.

## Comparable starting point and eligibility
baseline/main.svr extracts the actual app's read/validate/list and counting
helpers, preserving v1/v2 storage semantics. baseline/main.py supplies the same
read-only surface and a count helper. Both initially support list only.
check_baselines.py checks ten concrete input/error cases and nonmutation.
The fixtures intentionally omit GUI, mutation and interactive commands in BOTH
languages. They are not a full Python port of Task Manager, and results cannot
be generalized to whole-app review from these fixtures.

Before enrollment, an independent maintainer must audit the translation and
extend parity checks (filesystem errors, boundaries, relevant platform behavior).
Freeze fixture/tool versions and hashes. Shared-case parity is evidence for
those cases, not proof of equivalent implementations. Keep parity failures out
of timed reviews; repair the setup first and retain the audit history.

## Separate roles and hidden material
1. Coordinator freezes requirements and independent executable tests BEFORE
   writers start. A second maintainer reviews the oracle. The supplied
   coordinator/oracle.py is a working calibration oracle authored by the same
   setup assistant; it is NOT an independently authored experiment oracle.
   Extend and approve it independently, including adversarial and failure cases.
2. Writers receive only one language fixture, TASK.md, public baseline checks,
   tool instructions and the packet template. Export into isolated containers
   with no repository/coordinator mount, shared agent history, network access,
   cross-language solution, or access to seeds/reference controls. Merely putting
   files in a coordinator directory is NOT a secrecy boundary. This repository
   layout is for the study owner; do not hand it wholesale to writers/reviewers.
3. Each language writer uses the exact same pinned model version, reasoning
   setting, sampling parameters and task text; record these, not a moving alias.
   Fresh contexts, identical CPU/memory, 64k total model-token ceiling,
   80 tool calls, 30-minute wall ceiling, no subagents. Apply the same limits
   to both, retain actual usage and all failures. Preinstall each toolchain;
   setup/download time is not charged as code-writing skill.
4. Collect patch, public tests, packet and tool logs. Freeze hashes before the
   coordinator runs hidden tests. Do not return oracle feedback to writers.
   No selective retries or dropping failed patches. Classify naturally occurring
   failures; preserve generated patches rather than silently repairing them.
5. Independently create faulty copies, outside product branches. The supplied
   paired counts-open and off-by-one patches are calibration seeds. Validate
   that controls compile and the oracle rejects them; validate correct controls.
   Before the real study, add subtle persistence/early-failure faults, match
   severity across languages, and avoid only obvious arithmetic mistakes.
   Keep labels, oracle outputs and seed maps coordinator-only.
6. Reviewers get one candidate, baseline, common packet and public tests. They
   may inspect/run tests and add their own. They cannot access hidden oracle
   output, fault labels, writer identity or the counterpart solution. Language
   cannot realistically be blinded. Do not announce which candidates are faulty.
   Use neutral randomized patch IDs and identical packet sections/verbosity.
   Require packet verification; include misleading AI packet statements as a
   possible natural failure, not ground truth.

No writers or human reviewers were recruited or run under this protocol here.
The setup author saw the public tests and calibration oracle; that fact prevents
calling these pilot artifacts a blinded comparison.

## Matched tasks and counterbalancing
Prepare independent resets of the read-only fixtures for at least six matched
tasks: completed count (ready), open count, total count, any-completed query,
count with a supplied title substring, and a missing-state handling regression
(the latter five are planned, not implemented). Define equivalent failure and
nonmutation criteria and freeze each oracle before generating candidates.
Include features and fixes, and vary difficulty. Do not stack edits sequentially.

Initial feasibility cohort: 24 consenting reviewers, stratified by familiarity
with each language; give equal practice on separate tasks. Each reviews six
distinct tasks, three per language. Use a randomized balanced Latin-square
assignment of task/order/language/fault status. Across reviewers each task
appears equally in both languages and early/late positions. A reviewer never
sees both language versions or multiple variants of one task. Counterbalance
clean/natural-fault/seeded-fault order and severity; retain random seed and
assignment before sessions. Do not pick participants or patches after seeing
results. This cohort is for variance/power estimation, not a guarantee of
enough evidence for a zero-increase safety claim.

## Measurements and analysis (pre-register)
Use a local monotonic session timer. Start on diff reveal; pause only for
documented interruptions or blocked machine waits under the same rule in both
arms. Retain start/stop/pause intervals, active seconds and elapsed seconds.
Record approve/reject/needs-changes, confidence, suspected locations, test
commands and navigation friction BEFORE revealing hidden results.
Use reviews.csv as an empty collection template; never fill it with invented
rows. Include incomplete/time-limited reviews as censored, not fast successes.

Primary outcomes: active review time and faulty-patch acceptance rate
(approvals / oracle-failing patches reviewed). Also report correct-patch
rejection, completion rate, defect detection by severity and locations.
Analyze seeded faults and naturally occurring writer bugs separately, with
their denominators; report any pooled analysis only secondarily.
Passing the oracle is not proof a patch is bug-free: allow independent expert
adjudication of reviewer discoveries, blinded to language/hypothesis where
possible, and version any oracle corrections without rewriting history.

Estimate paired/blocked time ratios with uncertainty; model task, reviewer and
language familiarity, clustering repeated reviews by reviewer/task. Report
medians, spread, timeouts and denominators, not just a pooled mean. Report
absolute faulty-acceptance differences with one-sided uncertainty intervals.
A favorable speed result alone is insufficient. Pre-register a strict zero
increase margin for missed bugs; do not silently substitute a positive margin.
Claim improvement only if the speed estimate and its interval favor Sovra AND
the pre-registered no-increase criterion is met, with severity-specific results
not contradicting it. A small cohort may be unable to establish that; report
inconclusive evidence, including zero observed misses with wide uncertainty.
Do not claim language superiority from one task, a synthetic seed set, or
self-review by an AI. Determine confirmatory sample size from feasibility
variance and baseline miss rates with a statistician before collecting it.

## Evidence-led tooling follow-up
Log: failure reproduction, time to changed function, time to diagnostic source,
navigation dead ends and wrong-location hypotheses. Require repeated instances
across reviewers/tasks and inspect recordings/logs before proposing a change.
First consider existing diagnostic locations, test command/output clarity or
navigation links. No syntax change is authorized by this benchmark.
If a specific change is warranted, freeze it and rerun the same protocol with
fresh isomorphic tasks/reviewers (or balanced independent cohorts) to avoid
learning effects; retain the original tool version as a concurrent control.
Use the same time and missed-bug criteria. Mixed/insufficient evidence means
no demonstrated improvement. No tooling change is proposed from this pilot.
