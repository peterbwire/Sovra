# G14 bounded UTF-8 text requests

Acceptance before implementation:

- POST/PUT/PATCH accept exact content_type `text/plain; charset=utf-8` with
  canonical Base64 body bytes. UTF-8 validation occurs before connection;
  invalid bytes refuse, while empty and Unicode text are preserved.
- Existing binary/JSON defaults and validation stay unchanged. Content-Length
  and body limits count bytes, not characters. No newline normalization.
- Add start_post_text/start_put_text/start_patch_text String helpers that use
  existing UTF-8 byte conversion. Accept remains independent and advisory.
- Exercise all methods against a real peer with empty and Unicode bodies,
  explicit byte ceilings and invalid UTF-8 refusal without a socket effect.
- Reuse deadlines, partial writes, response parsing and cleanup. No semantics,
  dependency, authority, streaming or arbitrary-header changes.
