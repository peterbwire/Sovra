# G14 exact routing library foundation

Acceptance before editing:

- Add a reusable Sovra package with generic Route<T> records and select<T>.
  Return Result<Option<T>,Error>; match method and raw target byte-exactly.
- Bound tables to 64 entries. Reject empty method/target keys and duplicate
  method/target pairs across the entire table before publishing any selection.
  Methods/targets are opaque dispatch keys; HTTP syntax validation stays with
  the transport. This helper grants no authority and does not validate URLs.
- Missing routes return None. No case folding, query stripping, percent decoding,
  wildcard matching, trailing-slash normalization or implicit HEAD/GET fallback.
- Preserve caller-owned routes/payloads on repeated selection. Test empty and
  mixed tables, generic payloads, exact distinctions, late duplicates/empty keys
  and the 64/65 boundary. Run checked source and a standalone native consumer.
- This is a dispatch-library foundation, not server integration or middleware.
  Keep the current reference server behavior unchanged. No compiler changes.
