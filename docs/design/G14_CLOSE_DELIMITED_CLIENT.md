# G14 close-delimited client responses

Acceptance before implementation:

- Incremental GET responses without Content-Length or Transfer-Encoding use
  connection EOF as their body delimiter. HEAD, informational and 204/304 rules
  take precedence; 205 continues to require explicit Content-Length: 0.
- Preserve pure borrowed parser behavior. Do not fall back from malformed,
  duplicate or unsupported framing to close delimiting.
- Keep body bytes binary and private until EOF. Empty bodies also require EOF.
  Every byte after the final head belongs to this body; response-looking bytes
  are not interpreted as another message. There is no connection reuse.
- Enforce body limits before appending subsequent fragments, share cumulative
  work and retain one deadline/poll budget. Over-limit, I/O failure, timeout and
  cancellation destroy the owner and never publish partial data.
- EOF inside a head, Content-Length body or chunked body remains truncation.
  EOF framing cannot detect an unintentionally shortened body; applications
  needing completeness guarantees must use framing/integrity information.
- Verify every split, binary/empty bodies, exact limits, sticky errors, no early
  publication, HEAD precedence and independent CLI/native peers that half-close
  only after sending their response body.

No language, dependency, remote grant or TLS change is included.

Status: implemented in the experimental Linux profile. Parser/host tests and
independent-peer CLI/native acceptance pass, including delayed EOF and preserved
HEAD completion. See the 2026-12-04 final acceptance entry in
../DEVELOPMENT_LOG.md for commands and unverified scope.
