# Logic Hybrid Engine v2.4 — reference run

Python reference; native compilation not performed here.

- 12 choice sets, 48 candidates (12 chosen synthetic, 36 synthetic alternatives)
- Test labels excluded from fitting and prediction. Label alteration test passed.
- Synthetic catalog checked.
- Synthetic fixture only; closed choice, not free generation.

## train-loo (8 cases)

| Method | In top set | Unique correct | Tie-adjusted accuracy |
|---|---:|---:|---:|
| full | 2/8 | 2/8 | 25.00% |
| layer-only | 2/8 | 2/8 | 25.00% |
| stay | 8/8 | 0/8 | 25.00% |
| switch | 8/8 | 0/8 | 25.00% |
| Uniform random | — | — | 25.00% (expected) |

## test (4 cases)

| Method | In top set | Unique correct | Tie-adjusted accuracy |
|---|---:|---:|---:|
| full | 0/4 | 0/4 | 0.00% |
| layer-only | 0/4 | 0/4 | 0.00% |
| stay | 4/4 | 0/4 | 25.00% |
| switch | 4/4 | 0/4 | 25.00% |
| Uniform random | — | — | 25.00% (expected) |

## Test choices (full model)

| Case | Actual | Top candidates |
|---|---|---|
| s09 | s09-K4 | s09-K1 |
| s10 | s10-K3 | s10-K4 |
| s11 | s11-K2 | s11-K3 |
| s12 | s12-K1 | s12-K3 |

## Largest learned weights

- J:Context:inspect: +9
- J:Internal:inspect: +9
- L:Context: +9
- L:Internal: +9
- P:Context: +9
- P:Internal: +9
- J:Institution:inspect: -6
- J:Relation:inspect: -6
- J:Task:inspect: -6
- L:Institution: -6
- L:Relation: -6
- P:Institution: -6
