# G14 HTTP library qualification evidence

Acceptance before implementation:

- A zero exit status alone must not qualify the HTTP library test stage.
- Require exactly one positive summary with zero failures, equal passed/total
  counts, and exactly that many unique PASS test names. Reject missing, empty,
  duplicate, contradictory or unknown output. Do not pin a numeric test threshold.
- Retain parsed test evidence and coverage validity in verification.json. Invalid
  evidence stops later stages and leaves success false; source-drift checks stay.
- Demonstrate the empty-success regression before fixing it, exercise malformed
  and valid outputs, and run the actual Sovra library suite through the parser.
- This validates observed execution evidence, not independent proof that every
  intended source test exists. No full G14 or production qualification claim.
