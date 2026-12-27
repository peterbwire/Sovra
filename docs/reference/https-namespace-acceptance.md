# Isolated-network HTTPS acceptance

Status: **hosted Linux CLI/native and neighboring endpoint isolation passed on 2026-12-27**.
This is an opt-in CLI/native test, not production or physical cross-machine
acceptance. The [manual workflow](../../.github/workflows/g14-routed-https.yml)
builds the checked-out CLI and runs the fixture on disposable Ubuntu 24.04.
It is not automatically added to every PR or silently counted in full G14.

The [setup script](../../scripts/test-https-namespaces.sh) requires sudo from a
non-root user. It creates two uniquely named network namespaces and a veth pair,
assigns 192.0.2.1/29 to the client and 192.0.2.2/29 plus 192.0.2.3/29 to the peer,
and enables only that private connected route.
No host routes, default gateways, forwarding or external services are configured.
On exit it kills remaining fixture namespace processes, deletes the namespaces
and removes any link left by partial setup. It does not modify existing namespaces.

```sh
cargo build --locked --bin svr
sudo -n bash scripts/test-https-namespaces.sh
```

The ordinary-user acceptance runner lives in the peer namespace. Its optional
`--client-netns` argument enters the distinct client namespace through sudo, then
drops privileges with runuser before executing Sovra. Namespace names are bounded
and checked; namespace identity and the client's route must prove non-local link
use before tests start. Exact addresses and certificate identity are supplied by
external policy; test credentials remain public fixtures, never deployment keys.

The existing six CLI cases test success, wrong certificate name, truncated TLS,
missing authority, refused destination override and no plaintext grant inheritance.
A listener observes that denied requests do not connect. Reports retain topology,
source/compiler hashes, logs and case outcomes under
`target/checked-evidence/https-local-interface/`. The report's scope distinguishes
same-host default mode from separate-namespace mode. No infrastructure availability
check is converted into a successful skip. The workflow retains setup output and
evidence on failure, within its 30-minute job cap.

## Validation and remaining gate

Four unit tests exercise topology admission, including same-namespace, local,
missing, ambiguous and unreachable route refusals and invalid namespace names.
Three additional unit tests reject native build/launch failures and unexpected output,
and check environment clearing after namespace entry. Shell syntax checks pass;
the prior workflow YAML checks remain applicable (workflow YAML is unchanged). The existing same-host six-case
runner still passes after the opt-in extension.

[Hosted run 51883302593](https://github.com/peterbwire/Sovra/actions/runs/51883302593)
passed on commit `3e5dafc3ce94382eb700b1b674d2b7143ce1f59b`. The CLI build, four
topology unit tests, privileged setup, six CLI cases and artifact upload succeeded.
Normal release-candidate jobs were intentionally skipped in this dispatch mode.
The setup command exited successfully through its cleanup trap; failure-path
cleanup is not exhaustively qualified by this successful run.

Artifact `sovra-g14-isolated-https` (ID `17885859739`) contains report directory
`20261226T022217.880448Z`, setup output and case/peer logs. The downloaded ZIP hash
matches GitHub's artifact digest:
`b72b8074d388c983dc27ddf15d559d390762bc63e97440ae92d292e2ba72d478`.
The report records success and all six case exit codes as zero. Client namespace
`net:[4026532313]` differs from peer `net:[4026532373]`; the client route uses
`gc3112`, source `192.0.2.1`, destination `192.0.2.2`, with peer interface `gp3112`.
Start/end source SHA-256 both equal
`6e3a7ecc43a30f0b1437156329d854c0c07a19acd29713379757d68b103e3557`;
compiler SHA-256 is
`6f4c5cec5b0ceb8c649392d7d41ce5c912dfd1774eaee957dbbabaf1dc3cc721`.
Execution ran from `2026-12-26T02:22:18.165003+00:00` to
`2026-12-26T02:22:18.791693+00:00`, Linux x86_64/glibc 2.39, Python 3.12.3.
Artifact retention expires 2027-03-26; this document preserves the bounded result,
not the complete logs after their expiry.

The original CLI-only run is superseded by the native and isolation checkpoints
below. Remaining packaging and full qualification follow the
[remote strategy](../design/G14_REMOTE_HTTPS_PLAN.md). Physical cross-machine
deployment, other operating systems, full-suite reruns and production qualification
remain separate. G14 and the broader remote acceptance gate remain open.

Before the new workflow is registered on the default branch, the existing manual
release-candidate workflow provides a branch-dispatch entry point:

```sh
gh workflow run release-candidate.yml --repo peterbwire/Sovra --ref YOUR_BRANCH -f g14_isolated_https=true
```

That explicit boolean runs only the reusable isolated-HTTPS workflow; ordinary
release-candidate jobs are disabled for this mode. The default remains false,
preserving normal release-candidate verification. This does not merge the branch
or publish a release. Both manual entry points use the same acceptance job.

## Native acceptance checkpoint — 2026-12-26

The namespace wrapper now opts into `--native`. The runner builds four release-mode
executables offline, each asserting its exact expected result: successful fixed
HTTP response, `error:tls` for wrong certificate identity, `error:io` for truncated
TLS, and `error:authority` for missing grants. It deletes each source project before
launch, copies public fixture trust into the distribution directory, and runs with
an empty environment except `PATH=/nonexistent`. Environment clearing happens
after namespace entry and privilege drop. Policy and trust remain external.
No compiler, source project or language runtime is invoked at application launch;
the compiler/toolchain remains installed on the test host. This is not an installed-
payload removal or cross-platform packaging test.

Acceptance requires all six existing CLI cases and four native cases to pass,
with exact native assertions, zero exit status and no unexpected output. Build,
launch, peer, topology or source-fingerprint failures leave the report unsuccessful;
none are converted into skips. Each native build has a 900-second cap, and logs
and executable hashes are retained. The workflow retains its 30-minute overall cap.
No compiler/runtime semantics, policy contract or dependency changed.

[Hosted run 51963117836](https://github.com/peterbwire/Sovra/actions/runs/51963117836)
passed on `1c6b6db988cf826a2947be17f2321864564db98e`: seven harness tests and ten
HTTPS cases. Normal candidate/MSRV jobs were intentionally skipped. Artifact
`sovra-g14-isolated-https`, ID `17918540243`, contains report directory
`20261226T144533.692837Z`. Its downloaded ZIP matches GitHub's SHA-256 digest:
`45e7f3159b1e54224bd25ea47e0e04a7706a556732b639a72889c733a00b3d1c`.
Retention expires 2027-03-26.

The report confirms distinct client `net:[4026532314]` and server
`net:[4026532373]`, with client route `192.0.2.1` to `192.0.2.2` via `gc2619`
and peer interface `gp2619`. Native source removal is true and all four native
output checks pass. Start/end source hashes both equal
`73514f6a6f65773bf28500c22e94e906b15480815310a80a699c5faec6281c60`.
Compiler SHA-256:
`6f4c5cec5b0ceb8c649392d7d41ce5c912dfd1774eaee957dbbabaf1dc3cc721`.
The run spans `2026-12-26T14:45:33.974540+00:00` through
`2026-12-26T14:51:37.049427+00:00`, Linux x86_64/glibc 2.39, Python 3.12.3.
Native executable SHA-256 values:

- Success: `a0ea9b924bcc2772c2326920d669c94e4428e07f393a7c25ca3cdbc0db7eb7f7`.
- Wrong identity: `667df806871f4405db0975e1ac1de4350fbe0f17369cb8c594c124f6f3abb036`.
- Truncated TLS: `fc6fcad379faaa74beb7c5a3c927c64191347bea91016ec40e9a2da75e3711ba`.
- Missing grant: `33103a392f453ba0848eeafbccf239f4cb8beaaa1cfd96e3816c8b01078599e8`.

This completed bounded native HTTPS namespace acceptance. Neighboring address/
port checks were still open at that checkpoint; the subsequent result below
closes those checks. The broader remote strategy's qualification remains separate. This does not qualify physical hosts,
other operating systems, production services or the full G14 suite.

## Neighboring endpoint isolation — hosted pass on 2026-12-27

The wrapper now uses a private `/29` link: client `192.0.2.1`, primary peer
`192.0.2.2`, and neighboring peer address `192.0.2.3`. It passes `--isolation
--neighbor-address 192.0.2.3`; no host/default route or forwarding is added.
Direct runner invocations retain their existing behavior unless `--isolation`
is supplied. A neighbor address must differ from the primary address, be assigned
to a local non-loopback interface, and have a validated client route in namespace
mode. `--isolation` alone checks a neighboring port.

Each fixture holds the requested `api` tuple bound but not listening. A watched
listener is reachable at either the same address/different port or a different
address/same port. The neighbor is explicitly granted under alias `neighbor`.
Requesting `api` must return `error:io`, without falling back to that other grant.
Removing the `api` grant must instead return `error:authority`; another alias's
grant cannot authorize the request. The watcher checks for unexpected queued TCP
connections after every case. Independent Python TCP probes from the client
context must connect before and after the cases, and their connections are consumed
separately. Unreachable observers, wrong errors and unexpected connections fail.

CLI and native execution use the same assertions. The existing native I/O-error
and authority-error executables are reused after source removal with their cleared
environment; no extra builds, runtime dependencies or language changes are added.
The complete namespace run now expects 18 cases: the previous ten plus eight
isolation cases. Reports retain actual granted/neighbor tuples, both probe results
and per-case observations. Hosted execution passed as recorded below.


[Hosted run 52105923966](https://github.com/peterbwire/Sovra/actions/runs/52105923966)
passed on `a45d8cfdfecfeb9b22ac019bbc27922bfaf4f1d4`: twelve harness tests and
18 cases (ten CLI, eight native). Normal candidate/MSRV jobs were intentionally
skipped. Artifact `sovra-g14-isolated-https`, ID `17975261507`, contains report
`20261227T120640.495136Z/verification.json` and retained logs. Its downloaded ZIP
matches GitHub's SHA-256:
`8c96f58c7a908b5074942f4cd202e06c1e1161918fc6f6eb78ce7dae9043386d`.
Artifact retention expires 2027-03-27.

The client namespace `net:[4026532265]` differs from peer `net:[4026532326]`.
Both `192.0.2.2` and `192.0.2.3` are reached from `192.0.2.1` via `gc2832`.
The port fixture reserved `192.0.2.2:54685` and watched `192.0.2.2:51255`;
the address fixture reserved `192.0.2.2:50981` and watched `192.0.2.3:50981`.
Both before/after probes passed for each observer. All eight isolation cases
record zero unexpected connections; all eighteen execution cases exit zero.
Native source removal and cleared-environment checks remain true. The four native
executable hashes match the preceding checkpoint's recorded values.

Start/end source SHA-256:
`7ec2d2585815bd1fff6a9f6348d7c1a34c445c43872c4572417ddd759400121d`.
Compiler SHA-256:
`6f4c5cec5b0ceb8c649392d7d41ce5c912dfd1774eaee957dbbabaf1dc3cc721`.
The report spans `2026-12-27T12:06:40.854932+00:00` through
`2026-12-27T12:13:49.535858+00:00`, Linux x86_64/glibc 2.39, Python 3.12.3.

This closes remote strategy milestone 4 for controlled Linux namespaces, including
native and neighboring endpoint checks. Next verify an actual HTTPS exchange from
a relocated offline toolchain payload and refresh the consolidated qualification.
G14 remains partial. Physical cross-machine deployment, other operating systems
and production readiness are not established by this evidence.
