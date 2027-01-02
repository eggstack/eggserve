# 356: Stable connection-overlap measurement

## Scope

The Plan 307 normalized overlap drift gate must measure ordered shared lines,
not the recursive greedy block choice of SequenceMatcher. A single intentional
H1 statement in Plan 355 splits a 32-line contiguous anchor, causing a
different, crossing 28-line anchor to be selected. The measured pipeline
drift jumps from 629 to 864 lines despite one addition.

Replace the metric for all eight frozen pairs with maximum exact in-order
matching (longest common subsequence), bounded row DP. Preserve every
existing remaining margin from the accepted exact base
`659d012ab233a2422cc29890ebcc2e4a33205dbb`, round similarity floors upward,
and never raise a changed-line ceiling. No semantic implementation changes,
pair removals, core-H1 ownership changes, dependencies, workflow changes or
release. Review independently of the H1 product change.

## Acceptance

- Exact base passes before and after; preserve existing normalization,
  pair-loss and zero-divergence negative/positive self-tests.
- Show exact source-derived base and one-line candidate differences. The
  optimal ordered pipeline match changes from 625 to 626 unmatched lines
  (ratio 0.725997 to 0.725679), with recalibrated ceiling 646/floor 0.701754.
- Crossing-anchor single-insertion witness; one-line increment within the
  budget, actual over-budget append rejected, and bounded-input refusal.
- Calibrate all eight pairs from the specified base, recording the metrics
  and same-slack ceilings in the topology ledger. No guard or test fallback.
