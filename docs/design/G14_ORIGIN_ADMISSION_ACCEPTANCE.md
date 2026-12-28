# G14 client/server Origin admission acceptance

Acceptance before editing:

- Exercise constructed Sovra client requests against the actual server host.
  Exact allowed Origin succeeds; missing Origin succeeds only when policy allows;
  mismatched origin, scheme, host case or explicit default port is denied with
  403 and no application handler publication. Destination Host still matters.
- Denial consumes the server stream and client response owner. Success retains
  existing response handling. Close all resources and verify zero remaining usage.
- Exercise the Sovra GET Origin helper against the Sovra HTTP reference app in
  CLI and standalone-native client modes with explicit server Origin admission.
- Preserve existing no-Origin acceptance. No compiler/runtime behavior or policy
  grammar changes; this slice adds integration evidence and documentation only.

Status: verified in the experimental Linux profile. The 2026-12-05 Origin
admission integration entry in ../DEVELOPMENT_LOG.md records commands, the
fixture failure/correction and limits of the native-client evidence.
