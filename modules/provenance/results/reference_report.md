# Logic Hybrid Engine v2.1 — reference run

Python reference only. Rust/GHC execution not performed in this environment.

| Case | Final drop | Final retain | Holders |
|---|---|---|---|
| different-holders | BLOCKED_NO_PROVENANCE | ACCEPT_MULTI_SOURCE | A,B |
| same-holder-conflict | BLOCKED_NO_PROVENANCE | BLOCKED_CONFLICT | A |
| different-times | BLOCKED_NO_PROVENANCE | ACCEPT_ATTRIBUTED | A |
| different-modes | BLOCKED_NO_PROVENANCE | ACCEPT_ATTRIBUTED | A |
| missing-owner | BLOCKED_NO_PROVENANCE | BLOCKED_UNKNOWN_OWNER | - |
| mixed-owner-same-policy | BLOCKED_NO_PROVENANCE | BLOCKED_MIXED_OWNERS | A,B |
| unresolved-seed | DEFERRED | DEFERRED | - |

- Cases: 7
- Premises: 12
- Projections per condition: 9
- Identical structural projections: 9/9
- Drop: {'BLOCKED_NO_PROVENANCE': 7, 'DEFERRED': 2}
- Retain: {'ACCEPT_MULTI_SOURCE': 1, 'BLOCKED_CONFLICT': 1, 'ACCEPT_ATTRIBUTED': 3, 'BLOCKED_UNKNOWN_OWNER': 1, 'DEFERRED': 2, 'BLOCKED_MIXED_OWNERS': 1}
- All 7 final expected dispositions match.
- Rejected foreign provenance; verified prefix independence.
- Acceptance is not a factual truth judgment or proof of entailment.
