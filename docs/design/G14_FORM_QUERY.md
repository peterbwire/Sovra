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

## Query-inspection endpoint acceptance (2026-12-13)

Before editing: add `/query` and the explicit raw `/query?` prefix as application
route selection (no percent/path normalization). Return decoded ordered fields as
JSON arrays of [name,value], preserving duplicates. Convert query encoding/UTF-8
errors to fixed JSON 400 and query-limit errors to 414; propagate all other errors
through existing handler recovery. External policy remains exact raw-target
matching: the example grants `/query` and one duplicate-tag demonstration only.
Test fixtures explicitly grant additional test targets; an ungranted equivalent
escape spelling must remain 403. Existing routes and host policies are unchanged.
Verify CLI/native empty/duplicate/escaped/Unicode queries, malformed decoded UTF-8, field-limit
refusal and raw-authority distinction, plus auth/lifecycle regressions. No host,
compiler or language changes; no wildcard target grants.

Integration discovery: host policy already refuses malformed percent escapes and
raw-target grants above 256 bytes. The initial fixture was invalid and prevented
startup. Keep that policy unchanged; use valid percent escapes producing invalid
UTF-8 and a 33-field target within 256 bytes for application-level error tests.
Malformed escape/target-length boundaries remain covered by pure-library tests.
