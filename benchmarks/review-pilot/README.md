# Review-speed pilot

**Status — closed local pilot, 4 December 2026.**

The Task Manager feature and automated calibration are complete for the recorded
scope. Both correct Sovra backend runs and the Python control passed. Fifteen
faulty executions across ten seeded patches were detected. Generated-state
checks passed 48 executions. Human reviews and controlled AI reviewer trials
remain at zero, so comparative review speed and accuracy remain unmeasured.

The founder directed development back to the G tasks. Further benchmark
expansion is deferred. G14 resumes with the reusable Sovra HTTP client library
above the implemented constructed-GET host API. The pilot remains unpublished.

- [Acceptance criteria](ACCEPTANCE.md) were saved before editing the app.
- [Product review packet](REVIEW_PACKET.md) and [focused diff](pilot.patch).
- [Actual checks and limitations](RESULTS.md).
- [Reusable benchmark protocol](BENCHMARK_PLAN.md).
- [Identical writer task](TASK.md) and [review packet template](PACKET_TEMPLATE.md).
- baseline/ contains matched read-only Sovra/Python starting fixtures.
- coordinator/ contains oracle and labeled correct/fault controls. Do NOT expose
  this directory or this full repository to future blinded writers/reviewers.
- reviews.csv and coordinator/outcomes.csv contain headers only: no invented data.

Run setup checks from the repository root:

```sh
python3 benchmarks/review-pilot/check_baselines.py
python3 benchmarks/review-pilot/coordinator/prepare_controls.py
node scripts/test-task-completed-count.mjs
```

These are calibration checks, not human review trials. Reference and faulty
patches apply only to fixture main.svr/main.py; never apply them to the real app.
Future studies need isolated workspaces, independent oracle review and human
participants before any speed/accuracy conclusion. Python is a valid established
language comparator; adding Go later requires a real Go toolchain and new parity
qualification, not relabeling these results.
