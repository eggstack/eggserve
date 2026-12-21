# Plan 346: Static eepsite origin

## Scope

- Make Date omission part of the opt-in minimal response policy; preserve
  standard defaults and explicit Date overrides.
- Compose the direct H1 and static authorities in core without adding a
  listener, router dependency, or duplicate policy implementation.
- Keep the initial profile GET/HEAD static-only with a pinned root, safe
  filesystem defaults, no static validators, generic errors and a zero
  request-body limit. The caller retains stream admission and shutdown.

## Acceptance

Use the exported origin over in-memory byte streams. Compare raw response
bytes across independent roots, mtimes and Host values with identical
content. Cover redirects, conditional and range semantics, and errors.
Require absence of implementation identifiers, timestamps and error details.
Use positive controls with standard static validators and a chosen Date
provider. Run in normal CI without a TCP listener or a live I2P network.

Out of scope: router behavior, timing and cross-server distinguishability,
changes to standard hosting or frontend defaults, release and publication.
