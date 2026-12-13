# G14 explicit form-query reader

Acceptance before editing: add `server::request::form_query(request)` returning
Result<[QueryField<String>],Error>, with exported QueryField<T> name/value records.
This opt-in application helper does not change raw-target routing or host parsing.

- Read the existing nonempty target string; allow at most 256 UTF-8 target bytes
  and 32 nonempty query fields. Excess returns `http_query_limit`.
- Split at the first '?'; leave the path untouched. No '?' or an empty query yields
  an empty array. Split query on raw '&', ignoring empty segments. Split each
  field on its first raw '='; absent '=' gives an empty value. Empty names are
  allowed, duplicates remain ordered, and later '='/'?' bytes remain literal.
- Explicit form semantics: raw '+' becomes space; percent escapes decode exactly
  once with either hex case. Split before decoding, so encoded '&'/'=' do not
  create separators. Strict UTF-8 decoding applies to names and values; do not
  replace invalid bytes. Bare/truncated/nonhex escapes return `http_query_encoding`
  with the original target byte offset. UTF-8 codec errors keep component-local
  decoded offsets. Raw '#' refuses as fragment syntax; encoded '%23' is data.
- Preserve inputs and all-or-error results, including late malformed duplicates.
  Do not infer path normalization, general URL validation, authorization or trusted
  business identifiers. No host call or language change. Existing routes unchanged.
- Test absent/empty query, empties/duplicates/order, plus/escaped delimiters, UTF-8,
  single decoding, malformed escapes/fragments/UTF-8 and 32/33, 256/257 limits.
  Run independent source tests and CLI/native after source removal.

The initial 1,024-byte proposal exceeded the current VM materialization budget
in its boundary test (including an array-scan variant). Revised the library cap
to 256 bytes before completion, retaining compiler budgets and a meaningful
accepted/exceeded boundary test. Larger query support remains future work.
