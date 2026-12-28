# G14 informational client responses

Status: implemented in the incremental reader under the existing client design.
The pure final-head parser retains its single-response contract.
Focused Rust tests pass; independent source/native acceptance is recorded in
the client reference and development log.

## Acceptance contract

The incremental client reader will accept up to eight informational response
heads before one final response. Status 101 remains an unsupported upgrade.
Each informational head must use valid HTTP/1.1 status and field syntax.
Content-Length and Transfer-Encoding on an informational response are refused,
including Content-Length: 0. No informational body is delivered.

Count all informational and final head bytes against one aggregate head-byte
ceiling. Retain one work allowance, poll-operation budget and original exchange
deadline through all heads. A ninth informational head fails with a limit error.
EOF after informational heads without a complete final response is truncation.
Malformed heads fail before final metadata or body publication.

The existing pure final-response APIs retain their single-final-response
contract. Add an internal shared parser mode for bodyless informational heads.
The incremental owner consumes validated informational heads and retains only
the final head/body for publication. Keep original wire offsets in errors even
if consumed prefixes are discarded. Informational headers must not be merged
into final headers. Completion still closes the connection without peer EOF.

## Required behavior checks

Feed 100 Continue and 103 Early Hints followed by a final binary response at
every split point, including delimiter boundaries and coalesced heads/body.
Assert the same final status, headers and binary body across fragmentations.
Test eight heads admitted and nine refused, exact aggregate-byte admission and
one-byte overflow, invalid status/field syntax, forbidden framing fields,
upgrade refusal and truncation before the final head/body.

Use an independent TCP peer for checked source and native consumers.
Hold the peer open after the final body. Verify terminal cleanup and a shared
deadline/poll budget across informational and final stages. Repeat existing
single-final-response, sticky-error and fragmented-large-body regressions.
Keep the existing pure parser's informational-refusal tests.

## Files affected

- src/compiler/v2/http_client_v4.rs for shared parsing and incremental state.
- tests/http_client_v4.rs for parser, fragmentation, limits and owner checks.
- scripts/test-http-client-library.py and tests/http_server_v4.rs for consumers.
- docs/reference/http-client-v4.md and docs/G14_QUALIFICATION.md for supported scope.

Implementation must retain incremental scanning and avoid reparsing the body
on fragmented input. Aggregate admission occurs before allocating retained
metadata. These criteria do not authorize remote transport, TLS or upgrades.
