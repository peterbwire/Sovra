# G14 TLS closure integration review — 2026-12-14

The approved Rustls 0.23.49/ring 0.17.14 candidate closure is now pinned in the
root Cargo lock and vendored. This installs dependencies only: no TLS operation,
root trust policy, remote grant or language semantics is introduced.

`resolved-features.txt` records the Linux Cargo feature tree. Rustls enables std
and ring, with its defaults disabled: no AWS-LC, TLS 1.2, logging or compression
feature is selected. Rustls transitively enables ring defaults, including
`dev_urandom_fallback`; disabling defaults on the direct ring dependency does not
subtract transitive features. The retained inventory covers conditional platform
packages too; the feature tree is a Linux observation, not all-target evidence.

All published license-named files are included in the notices. Ring's root
license index and BoringSSL/other-bits texts plus nested once_cell MIT/Apache
texts are retained. Other non-MIT-only dependencies include ISC webpki/untrusted
and BSD-3-Clause subtle. This records source notices, not a legal opinion.

`advisory-query.json` retains the exact OSV request, response and query timestamp
for all 30 registry package versions. No matching advisories were returned.
This is a dated database lookup, not a cryptographic or source security audit.

Ring introduces reviewed build-system requirements for platform C/assembly tools
through cc, find-msvc-tools and shlex. Its build script selects target-specific
source/assembly. Third-party unsafe code and native cryptographic implementation
remain part of the trusted dependency boundary; Sovra's own unsafe prohibition
is unchanged. No claim of exhaustive source audit, FIPS certification,
post-quantum protection or production TLS readiness follows from this review.

The closure contains 1,896 files including checksum manifests, 110,233,477 bytes;
the largest is 13,204,988 bytes. The combined src/vendor/config tree contains
2,099 files and 114,195,193 bytes before payload metadata/templates. Existing
10,000-file and 16 MiB-per-file payload limits are retained. The real relocated
payload test, rather than this approximate count, determines payload admission.

Build-time Rust and C tools are still required. Native application startup does
not thereby require those tools. The standalone provider probe demonstrates only
client construction, and the native server test exercises existing plaintext and
signal behavior. Certificate-chain/name/time rejection, handshakes, deadlines,
cleanup, explicit trust grants and no-fallback behavior must be tested when the
TLS owner is implemented. Windows/macOS builds remain unverified for this closure.
