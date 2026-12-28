# G14 bounded DELETE and OPTIONS

Acceptance before implementation:

- Add http.delete/http.options with version/op/port/target and optional closed
  Accept. No request body, content_type, trailer-discard flag or arbitrary headers.
- Keep existing origin-form target rules: OPTIONS * is deliberately unsupported.
  Neither operation automatically probes, follows redirects, retries or interprets
  Allow/CORS headers. DELETE effects remain the application's responsibility.
- Preserve actual method spelling, bodyless request construction, port grants,
  generated-head limits, short writes, one deadline/poll budget and drain refusal.
- Responses use ordinary non-HEAD framing, not automatic empty-body handling.
- Add start_delete/start_options helpers. Test exact wire requests, Accept,
  refusal before connect, forbidden schemas, grants, budgets and cleanup; exercise
  checked-source/native peers with successful and rejected response cases.
