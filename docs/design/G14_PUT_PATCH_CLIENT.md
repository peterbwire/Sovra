# G14 bounded PUT and PATCH

Acceptance before implementation:

- Add http.put/http.patch with the same exact body/content_type schemas, port
  grants, target validation and body/head limits as POST. Bodies are required,
  including explicit empty bodies. Only binary/JSON media types are accepted.
- Request construction retains the actual method; never infer POST merely from
  body presence. Validate the method/body combination before constructing bytes.
- Reuse immutable queued writes, one exchange deadline and send/read poll budget.
  Non-HEAD response framing and default trailer refusal remain unchanged.
- Expose start_put/start_patch and JSON counterparts through the Sovra library.
  PATCH JSON is generic application/json, not JSON Patch or Merge Patch support.
- Verify exact binary/empty wire bodies, partial writes, denied/invalid requests,
  shared budgets and drain behavior. Independent CLI/native consumers must check
  both method spellings and UTF-8 JSON/binary body bytes.
- No automatic retries, arbitrary headers, redirects or broader authority.

Status: implemented in the experimental Linux profile. Focused host/parser and
Sovra library checks pass. Independent CLI/native peers qualify binary PUT and
UTF-8 JSON PATCH. See the 2026-12-05 final acceptance entry in
../DEVELOPMENT_LOG.md for exact commands and remaining qualification scope.
