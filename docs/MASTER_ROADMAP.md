# Sovra master roadmap

Assessment date: 2026-11-30. This reconciles the founder's master directive with
the existing G01–G18 tasks and M0–M15 milestones. It proposes work; it does not
approve new syntax, a memory model, a backend dependency or a stable release.

Sovra remains an independent, general-purpose, open-source language for mobile,
desktop, web, servers, scripts, systems and human–AI collaboration. Native
applications must not acquire mandatory Node, Python, Java, compiler or AI-service
runtime dependencies. Rust remains the trusted implementation; reusable Sovra
libraries and tools should grow above explicit host/backend interfaces. Nova is
a separate future commercial product, never a prerequisite for the language.

## Current assessment documents

| Document | Purpose |
| --- | --- |
| [Implementation status](IMPLEMENTATION_STATUS.md) | Completed/experimental/partial/missing scope, baseline and evidence limitations. |
| [Capability matrix](CAPABILITY_MATRIX.md) | Directive-to-implementation gaps and G-task owners. |
| [Architecture](architecture.md) | Actual compiler/runtime boundaries, limitations and decisions. |
| [Engineering backlog](ENGINEERING_BACKLOG.md) | Priorities, acceptance criteria and affected components. |
| [18-task checklist](18_TASK_COMPLETION_CHECKLIST.md) | Existing task IDs and appended directive acceptance items. |

The requested architecture assessment updates the existing `docs/architecture.md`.
Do not also create `docs/ARCHITECTURE.md`: those names collide on common Windows
and macOS filesystems. Root `ARCHITECTURE.md` remains the architectural overview.
Historical status tables are dated evidence, not a substitute for this assessment.

## Phases mapped to existing tasks

| Directive phase | Existing owners | Milestone acceptance |
| --- | --- | --- |
| 1 Core foundation | G01–G03, G07–G11 | Green baseline; full supported application checking; reviewed semantics and compiler evidence. |
| 2 Native independence | G05, G08, G18 | Exact standalone artifacts on clean targets; backend evaluation; build-time and runtime requirements separated. |
| 3 Standard library | G13, G14 | Documented portable APIs plus explicit host permissions; independent Sovra consumers and failure tests. |
| 4 Servers | G14, G13 | Qualified lifecycle/concurrency, clients, TLS, databases and deployment under explicit authority. |
| 5 Developer ecosystem | G01, G05, G09–G12, G17–G18 | Supported CLI/IDE workflows and independently published/fetched reproducible packages. |
| 6 Application framework | G04, G15, G16 | Versioned shared UI contracts and genuine desktop/browser/mobile renderers with accessibility/lifecycle tests. |
| 7 AI-oriented tooling | G02, G06–G09, G17 | Provider-neutral versioned inspection/refactoring contracts and measured agent-task benefit, usable offline. |
| 8 Advanced computing | G06, G08, G13–G14, G18 | Approved numerical/parallel/accelerator boundaries, correctness and reproducible performance evidence. |
| 9 Nova | G17, with G08/G09 interfaces | Separate product architecture and commercial permissions; no paid-service dependency in Sovra. |
| 10 Self-hosting | G08, G13, G18 | Staged Sovra utilities/compiler libraries, reproducible bootstrap and independently checked output. |

Advanced computing, Nova and self-hosting are long-term extensions. Their absence
must not prevent a bounded experimental release or reopen the completed G13
experimental Linux contract. Existing release gates retain their own scope.
Task Manager feature expansion remains paused under the prior foundation rule.

## Architectural inspiration: evaluation, not syntax adoption

| Language | Relevant principle and measurable decision gate |
| --- | --- |
| Rust | Explicit ownership/resource lifetimes and errors; preserve current value semantics until a reviewed memory-model decision. |
| C | A small auditable ABI for system/library access; approve the FFI and authority boundary first. |
| C++ | Deterministic resource cleanup and performance budgets; do not introduce C++ as a mandatory runtime. |
| Python | Readable scripting and small useful APIs; validate complete Sovra scripts without a Python runtime. |
| Go | Simple server APIs and bounded concurrent work; demonstrate fairness, cancellation and backpressure. |
| JavaScript | Browser-compatible output and asynchronous host boundaries; prove browser execution separately from Node. |
| TypeScript | Static tooling facts and useful completion; measure diagnostic/navigation correctness against checked symbols. |
| Java | Consistent portable execution contracts; qualify real targets without adding a mandatory JVM. |
| C# | Reusable framework/application lifecycle boundaries; separate shared Sovra UI from private WPF presentation. |
| Swift | Clear value/error semantics and ergonomics; require source compatibility and diagnostic tests. |
| Kotlin | Null-safe APIs and mobile lifecycle design; extend existing Option rather than adding a conflicting null model. |
| Dart | Shared declarative UI/state with renderer adapters; test the same component on actual targets. |
| Zig | Explicit allocation/cross-compilation tradeoffs; measure artifact/toolchain requirements before selecting a backend. |
| Julia | Numerical APIs and data locality; prioritize core correctness before scientific performance work. |
| Elixir | Isolation, supervision and fault recovery; define a bounded process/task model before distributed syntax. |
| Haskell | Algebraic types and exhaustive matching; build on the experimental enum/Result/Option foundation. |
| Lua | Lightweight scripting/embedding; preserve small explicit host authority and startup/resource budgets. |
| SQL | Declarative data access through reviewed libraries/drivers; do not turn business/database models into compiler primitives. |
| Mojo | Staged hardware/AI acceleration; require a stable core, reference results and reviewed interoperability. |
| Assembly | Optimize measured hotspots only, behind target-specific boundaries and parity tests. |

No proposal is accepted merely because another language has it. Each decision
must state user benefit, implementation/maintenance cost, compatibility, security
and evidence. Compiler, backend, memory, FFI, concurrency and major dependency
changes require the existing design decision/founder approval process.

## Immediate sequence for founder review

1. G05 / A00: fix the confirmed command-specific help regression and restore the
   CLI baseline without weakening exact help tests.
2. G14 / A01: qualify signal-driven pending-verifier cleanup through actual
   authenticated CLI/native server cases; retain the one-shot Linux boundary.
3. Collect fresh exact-revision hosted G14 results and clean supported installation
   evidence. Current builds/tests are not a universal deployment qualification.
4. Progress full application checking, package resolution and broader runtime/UI
   work using the dependencies and gates in the backlog.
5. Review a native backend options design decision before any LLVM/Cranelift or replacement
   code-generation implementation. The current working native path stays available.

This assessment is ready for founder review. It does not authorize implementing
all phases, silently changing existing semantics, or starting G15 without the
required push/PR transition.

## Developer outcomes and delivery order

| Developer outcome | Evidence for moving forward |
| --- | --- |
| Trust compiler feedback | Restore the CLI baseline. Exercise the same checked project through the CLI and editor and compare diagnostics. |
| Install Sovra and ship a program | On each advertised host, install the released toolchain, create and check a project, build it, then run the artifact on a clean host. Record build requirements separately from runtime requirements. |
| Run a Sovra service | Finish authenticated shutdown qualification on Linux. Retain evidence for admission closure, child cleanup and credential handling. Track TLS and remote deployment as separate capabilities. |
| Share code between applications | Build two consumers of a versioned library from their lockfiles. Verify package integrity and exercise an offline rebuild before promising reproducible remote dependencies. |
| Reuse application logic across screens | Exercise shared state and events with the existing renderer. Qualify each additional renderer with input, accessibility and packaging tests on its target. |
| Build with an AI assistant | Version the compiler's structured diagnostics and inspection outputs. Compare repair success on a fixed project suite and verify the compiler still works offline. |

Use the engineering backlog for individual changes. Record the source revision,
target, profile and result alongside each qualification claim. Compare native
backend candidates on the same reference applications before selecting a major
dependency. Schedule scientific computing, Nova and compiler bootstrapping after
the language and package interfaces they consume have stabilized.
