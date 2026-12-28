# G14 explicit duplicate-preserving header lookup

Acceptance before editing:

- Add header_values(response,name) -> Result<[Bytes],Error>. Match HTTP ASCII
  field names case-insensitively, return all values in wire order, and never
  comma-join, UTF-8 decode or overwrite duplicate values.
- Validate the lookup name as a nonempty ASCII HTTP token. Reject invalid queries
  with http_header_name. Validate every stored pair/name/Base64 value, including
  unmatched and later entries; malformed input cannot hide behind an early match.
- Empty header lists or no matches return an empty array. Preserve indexed header
  access and original spelling/raw bytes across repeated lookups.
- Use existing Sovra byte/array primitives and finite VM limits; no host/compiler
  semantics or network changes. Header value protocol checks remain the host's
  responsibility; manually built response values gain no HTTP-validity guarantee.
- Cover mixed case, duplicate/binary values, missing/empty fields, invalid query
  names and malformed later/unmatched entries in source and native consumers.
