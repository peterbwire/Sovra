# G14 bounded client Origin

Acceptance before implementation:

- Constructed client methods optionally accept one origin String validated using
  the existing server validator: at most 256 bytes, serialized http(s) authority,
  no path, credentials, query, fragment, opaque null or controls.
- Omission emits no Origin. Preserve exact bytes without normalization. Origin is
  caller metadata, not authenticated identity or evidence of TLS; destination
  remains explicitly granted plaintext loopback. No automatic CORS/preflight.
- Compose with Accept, content_type and GET trailer discard. Increase the object
  ceiling to eight while preserving exact schemas and duplicate refusal.
- Reject invalid input before connecting and charge the generated line to the
  head limit. Preserve Host/framing ownership and exchange cleanup/budgets.
- Add a GET helper. Test exact wire output across methods and options, malformed
  and duplicate inputs, limits/authority, and source/native helper consumption.
