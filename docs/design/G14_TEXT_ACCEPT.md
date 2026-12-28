# G14 plain-text response negotiation

Acceptance before implementation:

- Extend the closed Accept choices with exact `text/plain` for all constructed
  client methods. Existing choices, omission and helper signatures stay unchanged.
- Refuse parameters, wildcards, case variants, lists, whitespace and injection
  before connecting. Charge the emitted line to the existing head limit.
- Accept remains advisory: return the actual response bytes and metadata without
  text decoding or Content-Type enforcement. Request content_type remains limited
  to JSON and binary; this change does not add text request bodies.
- Test exact wire output across all methods, strict preflight and composition,
  plus an independent CLI/native consumer using the existing GET helper.
- No new dependencies, authority, semantics, retry or lifecycle behavior.

Status: implemented and verified in the experimental Linux profile. See the
2026-12-05 plain-text Accept entry in ../DEVELOPMENT_LOG.md for test evidence
and remaining qualification limits.
