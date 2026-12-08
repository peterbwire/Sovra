# G14 client test package separation

Acceptance before editing:

- Preserve every existing assertion while moving the six response-decoding and
  header-lookup tests to a separate experimental data-profile consumer package.
- Keep each package below the existing 32-test limit; do not alter compiler
  limits, language semantics or library behavior.
- Classify the new example for real test execution. Qualification must check/test
  both packages, validate named positive execution evidence for both, and run
  the existing CLI/native response-helper consumer against its new source path.
- Preserve native startup after removal of app/library sources and cleared PATH.
- Verify 26 original plus six response tests, catalog, runner rejection of empty
  response-package evidence and CLI/native helper execution. Full frozen-source
  qualification remains separate from this focused change.
