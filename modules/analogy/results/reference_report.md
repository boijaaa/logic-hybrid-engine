# Logic Hybrid Engine v2.3 — reference run

Python reference only; native compilation not performed.

- Jobs: 14
- Nodes: 53
- Edges: 42
- Prefix states: 31
- Proposals checked: 14
- Expected final dispositions: 14/14
- All prefix independence checks passed
- Noninjective mapping rejected

| Proposal disposition | Count |
|---|---:|
| BLOCKED_SOURCE_CONFLICT | 1 |
| BLOCKED_SOURCE_MIXED_HOLDERS | 1 |
| BLOCKED_TARGET_CONFLICT | 1 |
| BLOCKED_TARGET_MIXED_HOLDERS | 1 |
| BLOCKED_TARGET_MIXED_MODES | 1 |
| BLOCKED_TARGET_MIXED_SCOPES | 1 |
| BLOCKED_TARGET_UNKNOWN_OWNER | 1 |
| CONDITIONAL_ANALOGY | 5 |
| LATENT_VARIABLE_HYPOTHESIS | 2 |

## Final prefixes

### ambiguous
- other cost inhibits other stimulus: CONDITIONAL_ANALOGY (source SourceA; target Target)
- cost inhibits stimulus: CONDITIONAL_ANALOGY (source SourceA; target Target)

### complete
- No new proposal.

### direction
- No new proposal.

### good
- cost inhibits stimulus: CONDITIONAL_ANALOGY (source SourceA; target Target)

### known
- No new proposal.

### latent
- queue elicits ?InternalState: LATENT_VARIABLE_HYPOTHESIS (source Source; target Target)

### mixed
- cost inhibits stimulus: BLOCKED_TARGET_MIXED_HOLDERS (source SourceA; target Other,Target)

### mode
- cost inhibits stimulus: BLOCKED_TARGET_MIXED_MODES (source SourceA; target Target)

### negative
- cost inhibits stimulus: BLOCKED_TARGET_CONFLICT (source SourceA; target Target)

### scope
- cost inhibits stimulus: BLOCKED_TARGET_MIXED_SCOPES (source SourceA; target Target)

### source-conflict
- cost inhibits stimulus: BLOCKED_SOURCE_CONFLICT (source SourceA; target Target)

### source-mixed
- cost inhibits stimulus: BLOCKED_SOURCE_MIXED_HOLDERS (source SourceA,SourceB; target Target)

### type
- No new proposal.

### unknown
- cost inhibits stimulus: BLOCKED_TARGET_UNKNOWN_OWNER (source SourceA; target ?,Target)
