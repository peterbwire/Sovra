# G14 explicit response text and JSON decoding

Acceptance before editing:

- Add body_text(response) and body_json(response) to the Sovra client package.
  Reuse body(), strict UTF-8 conversion and the existing strict JSON parser.
- Propagate schema/Base64/UTF-8/JSON errors without replacement or normalization.
  Empty text succeeds; empty JSON fails. Preserve raw bytes and repeated reads.
- No implicit status/Content-Type validation, media sniffing, decompression or
  network behavior. These are explicit application decoding choices.
- Test Unicode/empty text, structured and scalar JSON, malformed inputs at each
  layer, duplicate JSON keys and repeated decoding without changing raw bytes.
- Execute the consumer tests and a standalone native decoder consumer. Preserve
  current health-probe behavior and compiler/language semantics.
