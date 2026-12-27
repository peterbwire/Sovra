# HTTPS acceptance on a local non-loopback interface

Status: experimental Linux CLI evidence, **not cross-machine deployment acceptance**.
The opt-in [runner](../../scripts/test-https-local-interface.py) requires an exact
IPv4 address currently assigned to a local non-loopback interface. It never chooses
an external target, scans addresses or changes routing. It requires Python/ssl,
Linux `ip`, and an already built `target/debug/svr` (or explicit `--compiler`).

```sh
python3 scripts/test-https-local-interface.py --address YOUR_LOCAL_IPV4
```

The peer binds only that address on an OS-selected port and uses the committed
public test-only certificate/key for `fixture.test`. Do not reuse these credentials
for a real service. The operator-supplied address must satisfy the current TLS
policy restrictions; loopback, ambiguous and unassigned addresses refuse.

Six independent CLI cases cover a successful response, certificate-name rejection,
truncated TLS refusal, missing grants, rejected destination overrides and denial
of plaintext authority from a TLS grant. A watched listener verifies the refused
calls open no connection. The application is a temporary Sovra source consumer;
this runner does not build or execute a native binary.

Each run creates a unique directory below
`target/checked-evidence/https-local-interface/`, containing case/peer logs and
`verification.json`. The report records compiler and source hashes, start/end
source consistency, platform, Python, selected interface, local routes and case
exit codes. A failed run retains success=false; unavailable infrastructure is a
failure rather than a passing skip. These artifacts remain local unless published
separately. The full G14 suite does not automatically run this opt-in host-dependent
exercise, and its absence does not silently count as remote qualification.

## Recorded result — 2026-12-23

All six cases passed on `172.26.91.238`, assigned to eth0, with Linux x86_64 and
Python 3.12.14. Evidence:
`target/checked-evidence/https-local-interface/20261223T202601.545725Z`.
Start/end source SHA-256:
`129c6a2b94daa5109f353490d33753c3b46c93afdbe233e945dff23446994322`.
Compiler SHA-256:
`a50cfb8b209ea3d910709782356f838829e19becd2d2391427ef62086d0e2460`.
Later documentation edits are outside that tested source fingerprint.

The route was a kernel local route. This proves use of a non-loopback destination
address on one host, not traffic crossing a physical interface, router, firewall
or another machine. Six additional invalid/loopback CLI address arguments refused
before execution. No latency, production, OS-portability or Internet-readiness
claim follows.

Attempting an isolated user/network namespace failed because `/proc/self/uid_map`
was read-only. No host network configuration was changed. A controlled second
host or isolated routed namespace remains required for cross-machine acceptance,
including denied neighboring destinations and native execution. Full frozen-source
G14 and offline packaging qualification remain separate gates.

## Optional distinct client namespace

`--client-netns NAME` is reserved for the controlled [namespace harness](https-namespace-acceptance.md).
It verifies distinct namespace identities and a non-local client route, then runs
Sovra as the original unprivileged user inside that namespace. The report labels
this scope separately. Default local-interface mode is unchanged. Hosted Linux CLI topology execution passed on 2026-12-26; see the linked namespace
report for the exact revision and artifact. Native namespace acceptance also passed at the later `1c6b6db` checkpoint in that
report. Neighboring destination/port isolation subsequently passed at `a45d8cf` in that
namespace report. Broader remote qualification remains open.

## Same-host native checkpoint — 2026-12-26

`python3 scripts/test-https-local-interface.py --address 172.26.91.240 --native`
passed ten cases (six CLI, four native) at the source state committed as `1c6b6db`.
Evidence: `target/checked-evidence/https-local-interface/20261226T143620.876186Z`.
Native source projects were removed, external policy/trust retained, and launches
used an empty environment except `PATH=/nonexistent`. Native assertions check the
exact success response and TLS, I/O and authority errors. This same-host run used
the kernel local route; separate hosted namespace evidence is linked above.

Start/end source SHA-256:
`73514f6a6f65773bf28500c22e94e906b15480815310a80a699c5faec6281c60`.
Compiler SHA-256:
`a50cfb8b209ea3d910709782356f838829e19becd2d2391427ef62086d0e2460`.
Execution including builds ran from `2026-12-26T14:36:21.569656+00:00` through
`2026-12-26T14:51:56.996336+00:00`, Linux x86_64/glibc 2.41, Python 3.12.14.
The default invocation without `--native` also passed its original six cases,
retained at `20261226T143655.869418Z`. Documentation edits follow these fingerprints.
