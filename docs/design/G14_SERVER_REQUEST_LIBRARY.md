# G14 server request reader foundation

Acceptance before implementation (2026-12-10):

- Add a pure Sovra local package exposing method, target, body, body_text and
  body_json readers for the version-four host's JSON request descriptions.
- Missing, null or wrongly typed selected fields return `http_request_value`.
  Method and target must be nonempty strings; preserve their exact contents.
  These readers do not validate HTTP syntax or the entire request envelope.
- Decode body using strict existing Base64, UTF-8 and JSON operations, preserving
  their errors. Empty bytes/text succeed; empty JSON fails. Never replace invalid
  text, normalize targets, infer media types, authenticate or grant authority.
- Repeated reads preserve the input. Test exact method/target, binary/Unicode,
  empty bodies, JSON values, malformed fields and each decoding failure layer.
- Exercise a separate temporary consumer importing the package through the CLI
  and native build, deleting all copied source before native launch.
- Keep reference-server behavior unchanged in this slice. Integration, response
  construction, headers and middleware remain separate work. No new dependency,
  host operation or language semantics.
