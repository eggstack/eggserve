# 352: Core passive owner-task completion

## Scope

- Invariant: the owner task remains singular; cancellation of observation cannot
  detach it or alter shutdown admission. Existing active wait and force paths
  keep their graceful-stop semantics.
- Capability: embedders can await owner-task completion without triggering
  shutdown, including unexpected panic or cancellation.
- Infrastructure: observe the actual Tokio join instead of a redundant terminal
  broadcast. No dependency, TLS, protocol, listener, or version changes.
- Polish: document the select-based supervisor pattern on the new API.

## Acceptance

On Linux, macOS and Windows at MSRV, run the compatibility-handle tests with
the default feature profile and strict H1 TLS-capable profile. Exercise a
real loopback listener with an in-flight request, cancellation of passive
observation, clean graceful drain and listener close. An injected private owner
panic/cancellation must resolve within a bounded timeout without a terminal
notification. Active wait and forced shutdown retain their respective results.
Run ordinary workspace CI and retain evidence before closure. No publication.
