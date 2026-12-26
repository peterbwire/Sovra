# Isolated-network HTTPS acceptance

Status: **harness implemented; hosted namespace execution not yet verified**.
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
runner still passes after the opt-in extension. These checks **do not execute**
the privileged topology or prove cleanup behavior on a real hosted runner.

This workspace has no sudo and cannot create the required namespace topology.
No hosted run has been triggered. After pushing, run the manual workflow on this
branch and inspect the retained setup/report before marking isolated-network
CLI acceptance complete. Then add native execution and destination/port isolation
cases as required by the [remote strategy](../design/G14_REMOTE_HTTPS_PLAN.md).
Physical cross-machine deployment, other operating systems and production
qualification remain separate even after an isolated-network pass.

Before the new workflow is registered on the default branch, the existing manual
release-candidate workflow provides a branch-dispatch entry point:

```sh
gh workflow run release-candidate.yml --repo peterbwire/Sovra --ref YOUR_BRANCH -f g14_isolated_https=true
```

That explicit boolean runs only the reusable isolated-HTTPS workflow; ordinary
release-candidate jobs are disabled for this mode. The default remains false,
preserving normal release-candidate verification. This does not merge the branch
or publish a release. Both manual entry points use the same acceptance job.
