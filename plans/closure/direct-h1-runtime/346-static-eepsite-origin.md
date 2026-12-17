# Plan 346: Static eepsite origin verification

## Implementation

Only the opt-in minimal response policy changes Date behavior. Core's
`StaticEepsite` is classified as composition: it pins the static service,
retains one shared runtime, and drives caller-owned streams using the
existing direct H1 authority. It adds no dependency, listener, router
code, or capability to the standard CLI/Python frontends.

## Local evidence

- `cargo fmt --all -- --check` passed.
- The crate topology check and all 93 guard self-tests passed.
- The focused core suites passed (19 response privacy tests and three
  static eepsite tests): Linux wire comparisons cover 19 static/profile
  scenarios plus a separately injected generic 500; standard validators
  and Date-provider fixtures are positive controls. The eepsite suite
  uses only in-memory streams.

The named normal CI step runs the eepsite suite. Hosted CI has not run on
this patch. Router output, on-network timing, and distinguishability
between server implementations remain outside the qualification.
