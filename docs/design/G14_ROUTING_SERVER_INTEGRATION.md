# G14 routing reference-server integration

Acceptance before editing:

- Use the local exact-routing package to select the existing health/echo/failure
  handler IDs. Preserve target-only dispatch for every admitted request method:
  build the three table entries with the current validated method. Method grants
  still belong to HTTP access policy; do not silently narrow handler behavior.
- Preserve exact raw-target matching, route misses, JSON echo, HEAD framing,
  handler-error recovery, limits and cooperative lifecycle behavior.
- Update CLI/native and authentication fixtures to copy the actual routing package
  and resolve it locally. Keep test-only identity injection explicit.
- Verify source handler compatibility including PUT without policy narrowing,
  plus independent HTTP CLI/native and authenticated CLI/native regressions.
- No compiler/runtime change, dependency download, new HTTP authority or middleware.

## Native dependency-source removal follow-up

Before editing the tests: strengthen the ordinary and authenticated native-server
consumers to remove the copied routing package as well as the application before
launch. Keep policy/verifier/credential fixtures external, clear PATH, and retain
all independent peer assertions. This closes dependency-source availability for
these two native paths only; signal/relocation variants remain separately scoped.
No runtime/compiler behavior changes are intended.
