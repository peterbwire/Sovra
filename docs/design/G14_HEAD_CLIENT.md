# G14 constructed HEAD client

Acceptance recorded before implementation:

- Add `http.head` with the same exact port/target schema and authority as
  `http.get`. Construct HEAD on the wire and retain that method in the owned
  exchange. Raw response-only transfer remains GET-only.
- HEAD final responses complete at the header terminator with an empty body.
  Optional Content-Length is validated representation metadata, independent of
  the body allowance. Existing 204/205 and informational restrictions remain.
- Preserve duplicate/overflow/transfer-encoding refusals, original offsets,
  aggregate budgets, short writes, cancellation and consumption of owners.
- Add `start_head` to the Sovra package. No arbitrary method/header injection,
  new dependencies, network grants or language changes.
- Verify split points, informational prefixes, positive and malformed metadata,
  exact constructed request bytes, denied authority, and checked-source/native
  use with a peer held open. GET must retain its existing body framing.

Implemented in the experimental Linux profile. Split-point and host tests,
checked Sovra library tests and independent-peer CLI/native method acceptance
pass; see the 2026-12-04 final validation in ../DEVELOPMENT_LOG.md. Broader
qualification remains open.
