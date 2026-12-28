# G14 bodyless GET responses

Acceptance recorded before implementation:

- GET responses with status 204 or 304 complete at the header terminator with an
  empty body, without EOF. Informational prefixes retain their existing budgets.
- 204 forbids Content-Length, including zero. 304 permits one decimal
  Content-Length as representation metadata, not received-body size; it does not
  consume the body-byte allowance. Numeric overflow and duplicates still fail.
- Transfer-Encoding remains unsupported for both statuses in this profile.
- Extra bytes already received after the header terminator fail at their original
  wire offset. Completion closes the connection; future bytes are not inspected.
- Other status framing, port grants, owner cleanup and cumulative limits remain
  unchanged. HEAD, chunked and close-delimited responses remain separate work.

Verify every split, empty-body limits, retained metadata, malformed lengths,
trailing bytes, informational prefixes and source/native use against a peer that
keeps its write half open. No syntax, dependencies or network authority changes.

Implemented in the experimental Linux profile. Split-point, framing and
independent-peer CLI/native tests pass. A separate regression also corrected
205 nonzero-length acceptance; GET 205 now requires Content-Length: 0. See the
2026-12-04 final validation in ../DEVELOPMENT_LOG.md.
