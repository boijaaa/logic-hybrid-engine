# Logic Hybrid Engine v2.2 — reference run

Python reference; native compile/run not performed here.

- Cases: 15
- Premises: 36
- Prefix states: 21
- Validated proof paths: 15
- Prefix independence: all states passed
- Expected final dispositions: 15/15
- Corrupted proof rejected

| Proof disposition | Count |
|---|---:|
| BLOCKED_CONCLUSION_CONFLICT | 1 |
| BLOCKED_MODE_MISMATCH | 1 |
| BLOCKED_PREMISE_CONFLICT | 1 |
| BLOCKED_SCOPE_MISMATCH | 1 |
| BLOCKED_UNKNOWN_OWNER | 1 |
| CONDITIONAL_MULTI_SOURCE | 2 |
| DERIVED_IN_CONTEXT | 8 |

## Final prefixes

### alternative-proof
- a implies d: DERIVED_IN_CONTEXT (A)
- a implies d: CONDITIONAL_MULTI_SOURCE (A,B)

### association
- No composable proof.

### conflict-conclusion
- a implies c: BLOCKED_CONCLUSION_CONFLICT (A)

### conflict-premise
- a implies c: BLOCKED_PREMISE_CONFLICT (A)

### cycle
- b implies c: DERIVED_IN_CONTEXT (A)

### mixed-mode
- a implies c: BLOCKED_MODE_MISMATCH (A)

### mixed-owner
- a implies c: CONDITIONAL_MULTI_SOURCE (A,B)

### mixed-relation
- No composable proof.

### mixed-scope
- a implies c: BLOCKED_SCOPE_MISMATCH (A)

### negative-edge
- No composable proof.

### other-holder-negative
- a implies c: DERIVED_IN_CONTEXT (A)

### requires
- a requires c: DERIVED_IN_CONTEXT (A)

### three-link
- a implies c: DERIVED_IN_CONTEXT (A)
- a implies d: DERIVED_IN_CONTEXT (A)
- b implies d: DERIVED_IN_CONTEXT (A)

### unknown-owner
- a implies c: BLOCKED_UNKNOWN_OWNER (?,A)

### unresolved
- No composable proof.
