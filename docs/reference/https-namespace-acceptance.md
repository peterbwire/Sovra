# Isolated-network HTTPS acceptance

Status: **hosted Linux isolated-network CLI acceptance passed on 2026-12-26**.
This is an opt-in CLI test, not production, physical cross-machine or native
acceptance. The [manual workflow](../../.github/workflows/g14-routed-https.yml)
builds the checked-out CLI and runs the fixture on disposable Ubuntu 24.04.
It is not automatically added to every PR or silently counted in full G14.

The [setup script](../../scripts/test-https-namespaces.sh) requires sudo from a
non-root user. It creates two uniquely named network namespaces and a veth pair,
assigns 192.0.2.1/30 and 192.0.2.2/30, and enables only that private connected route.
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
Shell syntax and workflow YAML parse checks pass. The existing same-host six-case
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

Next add native execution and destination/port isolation cases required by the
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
