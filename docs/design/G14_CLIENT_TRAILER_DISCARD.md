# G14 explicit client trailer discard

Acceptance before implementation:

- Keep default GET/HEAD/raw-reader refusal of nonempty trailers. Add optional
  Boolean discard_trailers to constructed http.get only, and an explicitly named
  Sovra helper. Invalid option types fail before connecting; no authority changes.
- Opt-in chunked GET validates and discards trailers through the existing decoder.
  Fields never merge into headers or become application metadata. Digests and
  signatures are not verified. Retention/integrity remain separate work.
- Inherit independent trailer byte/line/field ceilings from HTTP head limits;
  retain shared encoded-byte/work/deadline/poll budgets. Prohibited names use the
  existing conservative server list. Malformed, truncated or oversized trailers
  fail without publishing a body. The terminating empty CRLF is required.
- In discard mode validate an optional single Trailer declaration: bounded token
  list, OWS, no empty or prohibited names. Reject it on non-chunked responses.
  Declared names need not occur; undeclared permitted fields may be discarded.
- Verify default refusal, explicit success, non-merging, every split, inherited
  limits, declaration refusal, shared work, host preflight and CLI/native use.

Status: implemented in the experimental Linux profile. Parser/host/library tests
and independent-peer CLI/native default/opt-in/HEAD acceptance pass. See the
2026-12-04 final acceptance entry in ../DEVELOPMENT_LOG.md for exact commands and
unverified scope. This does not implement retained trailers or verified integrity.
