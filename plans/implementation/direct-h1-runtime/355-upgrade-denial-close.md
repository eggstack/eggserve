# 355: H1 Upgrade denial with explicit connection close

## Scope

Add `TunnelCapability::close_after_denial(self)` for validated H1 Upgrade
only. An application returns an ordinary final response; after normal
framing and privacy handling, the direct H1 runtime closes the connection
after delivery. Keep ordinary ignored-capability reuse and accepted
upgrade separate, including header validation and the usual write budget.
A single atomic decision/commitment state prevents an acceptance,
rejection or late commitment race from winning twice. No generic
response flag, raw transport access, early cancellation, H2/H3 behavior,
dependency, release version or support tier change.

## Acceptance

- Gated actual H1 streamed denial: first chunk reaches the peer before the
  gate permits the second, wire framing completes, then EOF; pipelined
  next request never dispatches. Body and duplicate headers preserved.
- Ordinary ignored-capability H1 reuses the same connection; existing
  accepted handoff/read-ahead and admission tests remain unchanged.
- Failure after selecting close sends the sanitized runtime error and
  closes. Commitment, incompatible tunnel intent and competing decision
  negatives are checked. Compatibility H1 delegates to the same runtime.
- Use the existing ordinary CI gates; no publication or downstream
  activation until maintainer review.

## Private qualification

Focused local MSRV 1.89 direct tunnel integration 11/11, tunnel unit 8/8
(one existing manual test ignored), compatibility tunnel integration 10/10,
strict Clippy and formatting pass. The exact base topology guard passes;
this candidate's single inserted pipeline line causes a non-local greedy
matching discontinuity. Its topology gate remains blocked until the
separate measured guard maintenance is reviewed. The threshold is not
relaxed in this change.
