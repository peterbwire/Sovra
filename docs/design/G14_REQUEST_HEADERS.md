# G14 request header lookup

Acceptance before editing: add `server::request::header_values(request,name)`
returning Result<[Bytes],Error> for the host's received-header object array
(`name` String, `value` Base64 String). This differs from response header pairs.

- Require ASCII HTTP token query names; return `http_header_name` otherwise.
- Preserve source-order duplicates, empty/binary values and input snapshots.
  Match ASCII case-insensitively, without joining or text decoding values.
- Empty arrays/missing matches return empty arrays; missing/non-array headers,
  malformed entries, invalid names and invalid Base64 refuse. Validate every
  entry before returning matches, including late/unmatched malformed entries.
- Bound the library to 64 headers, matching the current host ceiling; reject 65
  with `http_request_headers`. Existing VM/byte limits still apply.
- Host syntax, authentication, redaction and authority remain unchanged. This
  helper is not whole-request validation; synthetic JSON is not a trusted identity.
  No trailer merging or recovery of redacted Authorization values.
- Test duplicates/mixed case/binary/empty/misses/repeated reads, malformed input,
  query-name failures and 64/65 boundaries in the independent CLI/native consumer.
  Keep the live server unchanged; no new host or language semantics.
