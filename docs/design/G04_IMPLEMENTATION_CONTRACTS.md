# G04 implementation contracts

These contracts preserve implemented behavior and constraints. Historical status
notes record their original checkpoint. Use the [G checklist](../18_TASK_COMPLETION_CHECKLIST.md)
for current completion and remaining work.

<a id="0023-unified-ui-boundary"></a>

## Unified UI boundary and renderer contract

Status: **Proposed; approval required before a public UI API or protocol is
implemented.** Private Task Manager prototyping with existing language
features may proceed without changing compiler semantics.

## Context

The Node-hosted Task Manager runs real Sovra business operations but defines
its HTML, labels and actions in JavaScript. Sovra has no browser runtime,
cross-platform widget ABI, callbacks or asynchronous event loop. A reusable UI
framework needs one ownership boundary so web, desktop and mobile adapters do
not each redefine application behavior. See the detailed
[architecture plan](../architecture/SOVRA_UI.md).

## Proposed decision

Application components are Sovra functions that receive explicit state and
produce an immutable, versioned platform-neutral view. Named events return
explicit state/view outcomes. The renderer owns platform widgets and escaping;
the host owns process lifecycle, transport, scheduling and capability grants.
Application domain rules and persistence remain in Sovra. Stable component
keys and action identifiers connect events to views. Accessibility metadata is
part of the view contract, not optional renderer decoration.

The first renderer is a Node-hosted browser renderer using the existing
generated-JavaScript process bridge. A private, bounded view/event protocol
proves the idea in the Task Manager before choosing a public encoding, package
API or browser runtime. Desktop, Android and iOS adapters are future work and
must meet shared conformance tests before claiming support.

Public contract decisions still to settle: tree node and property set; key and
action identity; serialization and schema versioning; event ordering and
replay; state/session lifetime; navigation/history; effect/capability grants;
resource limits; error taxonomy; accessibility mapping; and compatibility
policy across renderer versions. This design decision proposes ownership but does not
silently select those details.

## Alternatives

- Put UI templates and application actions in each platform host. This makes
  adapters easy to start but duplicates application behavior and prevents
  Sovra-owned interfaces.
- Add DOM/window/native APIs to the compiler first. This requires language and
  runtime decisions before the existing process bridge has proven a reusable
  component contract.
- Compile directly to browser JavaScript now. The present backend assumes Node
  facilities, so this is a separate runtime target and compatibility decision.

## Consequences and acceptance

The renderer may vary while the application view/event behavior stays testable
in Sovra's interpreter and generated JavaScript. A process bridge adds startup
cost and limits interactive responsiveness; performance targets and a persistent
session protocol need later measurement. The private prototype is accepted only
when an unrelated component and the Task Manager use the same renderer, a real
browser event changes persisted state through Sovra, invalid input is rejected,
and both execution engines agree. Public API approval follows that evidence.

Any new syntax, type/memory semantics, callback or async model, compatibility
rule, browser target or native ABI requires its own approved design under
`AGENTS.md`. This design decision does not authorize those changes.
<a id="0029-desktop-ui-prototype"></a>

## Private Windows desktop UI prototype

Implementation follow-up (2026-10-20): private event execution uses a background
PowerShell runspace with data-only parameters and dispatcher-owned controls.
One event runs per window; close waits for completion rather than cancelling or
replaying it. Application failures stay visible. This is an adapter detail and
does not define a public UI lifecycle or a source-level async/callback model.

Status: **Private implementation direction authorized (2026-10-15).** The user
requested that Sovra UI power the Task Manager in a desktop window. WPF is
selected for this internal Windows prototype. Implementation evidence must be
recorded separately; this decision does not approve the public UI contract in
[G04 implementation contract](G04_IMPLEMENTATION_CONTRACTS.md#0023-unified-ui-boundary).

## Context and inspected evidence

The existing Task Manager GUI is a Node-hosted browser application in
`dogfood/01-task-manager/gui/server.mjs`. It is not a desktop window. The native
executable produced under [G18 implementation contract](G18_IMPLEMENTATION_CONTRACTS.md#0027-native-build-cli) is a CLI; opening
it without arguments prints usage and exits. A terminal launcher does not
satisfy the user's desktop UI request.

The Task Manager already defines its interface and event behavior in Sovra.
`dogfood/01-task-manager/main.svr` emits a private `SVR-UI-1` view through
`ui-view STATE` and handles `ui-event STATE ACTION [VALUE]`. Headings, text,
Add inputs, Complete/Delete actions, task validation and persistence come from
Sovra. The existing generic decoder in `gui/ui-view.mjs` provides the current
64 KiB, 256-node bounds and heading/text/button/input grammar. These are useful
prototype inputs, not a published framework ABI.

There is no implemented native widget renderer or mobile toolchain in the
existing compiler. [G18 implementation contract](G18_IMPLEMENTATION_CONTRACTS.md#0025-standalone-executable-strategy) approved
the standalone CLI direction without selecting a GUI toolkit. Extending that
CLI packaging alone cannot supply a desktop interface.

## Private implementation decision

Use Windows Presentation Foundation through Windows PowerShell and .NET for
the smallest genuine desktop window. Keep reusable renderer functions in
`toolchain/ui/windows/renderer.ps1` and process/window startup in the adjacent
`host.ps1`. This adds no Rust dependencies, language syntax, compiler target,
public host API or runtime ABI. It does not launch a browser, require Node,
or introduce an HTTP server.

The renderer consumes the existing bounded private stream and creates native
WPF controls. Headings/text become text controls; buttons expose application
action identifiers; an input becomes a labelled text field and submit button.
The renderer owns generic layout, control creation, keyboard interaction,
focus and status display. It must not recognize task IDs, task commands,
storage rows or application-specific labels.

During development the host may invoke the real interpreter. The distribution
path invokes the existing standalone Sovra executable directly. Both paths
request `ui-view`, dispatch `ui-event`, then obtain a fresh view. An unrelated
Sovra component in `examples/ui-desktop/component.svr` must use the same
renderer and host. Source parsing, view construction and business execution
remain in the actual Sovra toolchain; the desktop host does not emulate Sovra.

Application state and file writes remain in Sovra. The host passes one
configured state path rather than accepting a path from a control. The
Task Manager retains its existing file format and single-writer limitations.
Host controls retain only temporary input/focus and the latest validated view.
Process startup cost is accepted for the first slice; persistent application
sessions and asynchronous execution need later design and measurement.

## Transport, validation and failure boundaries

- Validate the complete UTF-8 stream, version, node count, node grammar, text
  and action keys before rendering. Enforce the existing 64 KiB/256-node
  bounds. Reject unknown or malformed nodes rather than partially rendering.
- Treat view text, labels, file paths and input as data. Do not evaluate
  generated PowerShell, command-shell source or XAML. Launch a specified
  executable directly and preserve argument boundaries. On Windows PowerShell
  5.1, any required Windows argument encoding must correctly preserve quotes
  and backslashes; joining argument strings is insufficient.
- Serialize event dispatch and disable conflicting controls while an event
  runs. Only actions represented by the validated view may be dispatched;
  Sovra must still validate stale or invalid events. Do not retry a mutation
  automatically after an uncertain process result.
- Bound process output and execution, retain useful diagnostics, and surface
  launch failures, invalid views, rejected events and persistence errors in
  the window. A failed operation must not be displayed as success. Do not
  replace corrupt stored data with an empty successful view.
- Set accessible names from Sovra labels, preserve logical keyboard order and
  expose visible status/error messages. Verify these through the actual WPF
  controls. The current stream has no complete accessibility schema; full
  screen-reader, heading, live-region and focus behavior remain to qualify.

## Platform and distribution limits

This prototype requires compatible Windows, Windows PowerShell and WPF/.NET.
The packaged native application does not require Node, Rust or the Sovra
compiler at execution time, but the desktop host has those Windows platform
dependencies. Detect missing host components and show an actionable failure.
Document every launcher, renderer script and native executable required by a
desktop package; a CLI executable alone is not a desktop application package.

Keep the working CLI and browser GUI available. Do not change the native
compiler command, no-argument CLI behavior or standard library merely to
launch this adapter. Do not advertise Linux, macOS, Android, iOS, WebAssembly,
a public Sovra UI package or a general native desktop backend from this work.
The current node limit also restricts how many Task Manager rows this view can
display; a scrolling window does not remove the protocol bound.

## Acceptance and staged implementation

1. Decode valid/invalid fixture views and create native controls without
   application-specific renderer branches. Verify literal text, Unicode,
   labels, keyboard access and invalid-view rejection.
2. Run the unrelated Sovra component through the interpreter and standalone
   executable. Drive a WPF event through the same event handler used by a
   user click and verify the resulting view through real Sovra execution.
3. Render Task Manager, add a task, complete it and delete it through the
   shared desktop renderer. Restart the host and verify persisted state.
   Include quotes, backslashes and shell metacharacters in input to prove
   argument transport preserves data.
4. Exercise startup failure, application error, corrupt state, stale events,
   malformed/oversized views and process bounds. Verify errors remain visible
   and stored files are preserved. Retain existing interpreter, JavaScript,
   CLI, browser-GUI and native-executable tests.
5. Package the exact desktop artifacts and test them with Node, Rust and
   `svr` absent from PATH. Perform a visible window smoke test and later the
   clean compatible Windows VM test. Automated control tests alone are not
   proof of visual quality, screen-reader behavior or clean-machine support.

Mark only demonstrated slices implemented and record exact tests in the
development log. Public release qualification remains separate from this
private prototype.

## Alternatives and future decisions

A local browser host retains the browser workflow and does not satisfy this
desktop-window request. A WebView2/Wry wrapper could provide a desktop window,
but introduces a browser engine and a separate deployment decision. A Rust
widget toolkit could support more platforms, but introduces dependencies and
larger renderer work before this slice is proven. These remain alternatives,
not selected public backends.

Publishing `SVR-UI-1` or a replacement tree, adding component/lifecycle APIs,
native build-target flags, async callbacks, new platform capabilities,
cross-platform deployment contracts or a native ABI requires a separate
concrete approval under `AGENTS.md`. The user authorized this private desktop
prototype; it does not silently settle those compatibility decisions.
<a id="0030-private-grouped-ui-views"></a>

## Private grouped desktop UI views

Application follow-up (2026-10-23): ordinary Sovra logic now paginates Task
Manager's grouped view in 25-row pages and bounds displayed titles/queries.
Navigation is private application metadata, not a new host node or public UI
navigation API. Existing renderer limits and flat interfaces remain unchanged.

Status: **Private prototype design (2026-10-20)** within the user-authorized
desktop work in G04 implementation contract. This does not approve a public UI protocol or change
Sovra syntax, types, runtime semantics or compiler targets.

Keep `ui-view STATE` and `SVR-UI-1` unchanged for existing browser/desktop
consumers. Opt-in desktop profiles may request `ui-layout-view STATE`, producing
`SVR-UI-2`. Events remain `ui-event STATE ACTION [VALUE]`. No automatic probing
or fallback calls are made against a program that has not opted in.

The private v2 stream adds `group|KEY|vertical|card` (or `horizontal`, `plain`)
and matching `end|KEY` around existing heading/text/input/button nodes. Keys are
unique lowercase action-style identifiers. Nesting is limited to eight groups,
256 leaf nodes, 256 groups and 64 KiB UTF-8 output. Closing markers must match;
unknown properties, unbalanced groups and duplicate action IDs are errors.
The first node remains a heading. No arbitrary CSS, XAML or native properties
are accepted. The 256-leaf limit preserves v1's primitive-control capacity.

Sovra decides grouping and order. The generic renderer maps vertical groups to
native stacks, horizontal groups to wrapping rows and cards to bordered panels.
It must not recognize Task Manager titles, IDs, commands or row formats. Stable
action controls may move between groups without losing their drafts/focus.
Removed or kind-changed fields retain the existing discard rules.

Task Manager emits an input card and a task-list card with one horizontal group
per task. An unrelated component must use the same renderer. Old v1 rendering,
event behavior, persistence and browser tests must remain passing. Test malformed
streams, bounds, cross-group movement, async worker transport and exact native
packages before calling the slice implemented. Public tree/package contracts,
layout APIs and compatibility policy remain proposals under G04 implementation contract.
<a id="0033-compiled-desktop-host"></a>

## PowerShell-free private Windows desktop host

Status: **Private implementation direction authorized (2026-10-23)** by the
user's request for sustainable application execution without PowerShell.
This supersedes the PowerShell implementation choice for the replacement
adapter in G04 implementation contract; the existing adapter remains a compatibility baseline.
It approves no public framework ABI, new Sovra syntax or language semantics.

## Decision and boundary

Compile the platform host and generic renderer into a C#/WPF executable rather
than launching PowerShell scripts. Reuse the already selected Windows toolkit
and private profile/view/event contracts from design decisions 0029 and 0030. Keep business
logic, interface descriptions, events and persistence in the real Sovra program.
No task IDs, task storage format or application rules belong in the renderer.

The initial implementation uses .NET Framework/WPF on compatible Windows x64.
It removes a scripting-shell dependency, not the operating-system UI/runtime
dependency. This does not claim a self-contained native host, cross-platform
widgets or a replacement for the Rust-owned compiler/runtime. Development may
continue using PowerShell packaging scripts; deployed compiled packages contain
no PowerShell runtime scripts and do not launch a PowerShell child.

`Bridge.cs` owns Windows argument encoding, strict bounded UTF-8 process I/O,
timeout/exit handling, private v1/v2 decoding and fresh-view event authorization.
`DesktopWindow.cs` owns native controls, serial background execution, draft/focus/
selection/scroll retention and generic accessibility/keyboard behavior.
`ApplicationProfile.cs` reads the existing profile into a bounded snapshot and
validates its existing schema/identity/command fields. `Entry.cs` opens the
native window or displays a startup diagnostic and returns nonzero status.
`DesktopTheme.cs` maps ordinary/high-contrast presentation to platform brushes;
Windows setting notifications update presentation without invoking application
events. Its system-color tests do not certify actual OS theme transitions or DPI.
Background workers carry data only; completion returns explicitly to the WPF
dispatcher. No shell, generated XAML or evaluated script is involved.

Keep the existing 64 KiB per-stream bound, 256 leaves, 256 groups, eight group
levels, 30-second child timeout, one in-flight event and no automatic mutation
retry. A close request waits for success; an error keeps the window open.
Existing application IDs retain their LocalAppData state paths and Sovra formats.
The storage contract remains single-writer. Compiled hosts now hold an exclusive
per-directory `.desktop.lock` file handle before application startup, rejecting
a second cooperating host for the same profile. The OS releases the handle on
process termination; the marker is retained to avoid deletion/recreation races.
Independent profiles remain independent. This private ownership guard does not
add a language locking primitive or coordinate CLI/browser/legacy hosts.
Before any child starts, the host joins an unnamed Windows kill-on-close job
without breakaway. The non-inheritable job handle is deliberately retained until
process exit; explicitly disposing it would terminate the host itself. Windows
terminates descendants when that final handle closes, including on host crash.
Setup failure is a startup error, never a silent unprotected fallback. Existing
outer job restrictions are respected; no sandbox escape is requested. Managed
P/Invoke uses sequential structs and no unsafe code. This private adapter change
does not alter Sovra semantics or the view protocol. Windows 8+ nested jobs are
required. Atomic lease handoff/rollback and CLI/browser coordination remain
separate work.

For per-invocation cleanup, `InvocationWorker.cs` re-enters the same compiled
executable in a private worker mode. The worker joins its own nested kill-on-close
job before starting application code, preventing a start-then-assign race. It
passes stdout/stderr handles directly through and returns the application status.
The bridge's existing bounded reader/deadline supervises the worker. Killing it
on timeout or transport failure closes its job handle and terminates that tree;
worker exit after application completion also cleans up leftover descendants.
The GUI remains outside the worker's job and can dispatch later operations.
The worker mode is private adapter wiring, not a public command or cancellation
contract. No process enumeration, shell, extra deployed executable, mutation
retry or rollback is introduced. Existing enclosing job restrictions still apply.
The inheritance/kill-on-close behavior follows the Windows
[job object lifecycle](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects).

## Incremental delivery and validation

1. Implement the reusable compiled bridge and renderer beside the baseline.
2. Test malformed views, output limits, timeout and UTF-8 failures, real Sovra
   Task Manager events and an unrelated component, plus native-control behavior.
3. Offer internal `-CompiledHost` packaging without changing default packages.
   Verify ZIP integrity, absence of PowerShell scripts, direct EXE window
   ownership, native Sovra persistence and restart behavior under restricted PATH.
4. Retain both adapters' existing CI gates. Broaden parity, screen-reader,
   high-contrast/DPI and clean-Windows qualification before changing defaults.
5. Consider future desktop/mobile adapters separately against the renderer
   boundary. Publishing lifecycle, navigation, cancellation, capability APIs or
   compatibility promises requires approval under AGENTS.md and G04 implementation contract.

The compiler's interpreter, JavaScript backend, native output and source syntax
are unchanged. The compiled adapter is an implemented private candidate; neither
compilation nor local GUI tests certify release readiness.