# G14 bounded chunked client responses

Acceptance before implementation:

- Incremental GET exchanges admit exactly one `Transfer-Encoding: chunked`
  (case-insensitive token), never Content-Length with transfer encoding.
  Other codings, duplicate fields, upgrades, HEAD and bodyless-status transfer
  encoding remain refused. Pure single-frame borrowed parsers remain unchanged.
- Reuse HttpChunkedDecoder; publish only a complete decoded binary body. Retain
  final headers in wire order. Do not retain the encoded body or merge trailers.
  Initially require an empty trailer section; nonempty trailers refuse.
- Share head/input/decoder work across all feeds and informational prefixes.
  Keep existing deadline/poll custody. Decoded bytes use body_bytes; chunk lines
  use line_bytes; encoded body is capped at min(2 MiB, 2*body_bytes+head_bytes),
  and at most 4096 nonempty chunks. These bounds can refuse framing-heavy bodies.
- Preserve sticky errors and original wire offsets. Truncated streams and bytes
  buffered after the terminating chunk refuse; complete frames need no peer EOF.
- Verify all split points, binary/empty bodies, malformed and ambiguous framing,
  work/byte limits, and source/native consumption against an independent peer.

No remote authority, compression, streaming application body access or new
language semantics are introduced.

Status: implemented for the experimental Linux client profile. Focused parsing,
limits and existing server regressions pass, as do independent-peer CLI/native
GET/HEAD checks. Exact commands and limitations are recorded in the 2026-12-04
chunked-client final acceptance entry in ../DEVELOPMENT_LOG.md.
