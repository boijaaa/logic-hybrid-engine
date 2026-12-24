# Exploratory experiment record (v2.0–v2.5)

This document records **historical aggregate results** from the original exploratory work. The included synthetic fixtures exercise the implementation but cannot reproduce the historical numbers. Original inputs, individual responses, detailed logs, and fitted participant-specific weights are withheld.

## Structural modules

| Version | Original experiment | Aggregate result |
|---|---|---|
| 2.0 | Lexical continuation on 51 sequential instructions | Graph: 12/392 candidate matches; frequency: 43/392. Neither is a semantic intervention test. |
| 2.1 | Provenance drop vs. retain | 14 cases, 24 premises, 18 prefix states per condition. Same structural projections in 18/18. Retain: 11 accepted, 3 blocked, 4 deferred; drop: 14 blocked, 4 deferred. |
| 2.2 | Bounded target-free composition | 17 cases, 40 premises, 24 prefix states and 17 proof paths: 10 within-context derivations, 2 conditional multi-source derivations, 5 blocked. |
| 2.3 | Typed graph analogy | 14 jobs, 53 nodes, 42 edges, 31 prefix states and 14 proposals: 5 conditional analogies, 2 latent hypotheses, 7 blocked. |

The earlier native runs were performed on the original fixtures; the public synthetic fixtures have a separate reference-test record. The designed cases measure compliance with specified rules. They do not establish an empirical model of a participant's mental architecture.

## Intervention selection

The v2.4 classifier uses manually coded structural feature sets, with one observed selection and three model alternatives per set. Let the feature representation of candidate c be φ(c). A weight vector is formed by summing 3φ(chosen) minus the sum of the three alternatives for each training set. The candidate score is a sum of the weights of its features. Layer-only ablation retains layer and switch/multiple-layer indicators.

Tie-adjusted top-1 credit is 1/k when the selected option is among k tied top candidates, zero otherwise.

| Method | v2.4 training LOO (8) | v2.4 previously inspected holdout (4) | v2.5 prospective (12) |
|---|---:|---:|---:|
| Full ranker | 87.50% | 75.00% | 29.17% |
| Layer-only ranker | 66.67% | 100.00% | 33.33% |
| Switch baseline | 54.17% | 62.50% | 33.33% |
| Stay baseline | 12.50% | — | 0.00% |
| Uniform random (expected) | 25.00% | 25.00% | 25.00% |

The v2.4 holdout was previously inspected and cannot be interpreted as an independent confirmatory test. v2.5 used frozen reference predictions, then collected 12 responses with no out-of-set selections. Scoring was performed using the Python reference implementation. Candidates and tags were manually designed, and coding was not independently blinded. The switch baseline tied three alternatives in each prospective case. The primary ranker uniquely matched 4/12 responses, whereas the switch baseline has no unique hits but the same tie-adjusted credit. **The prospective experiment provides no evidence of a learned ranker advantage over the switch baseline.**

## Unresolved research question

Can the same available structure support different intervention choices when explicitly described before selection, described afterward, or not explicitly described?

A future controlled study should independently code features, precommit choice construction and scoring, compare against matched simple baselines, and use unseen tasks across domains. To test the non-explicit representation hypothesis, vary the timing of self-description while controlling access to structural information. The current experiments do not establish that non-explicit representation is caused by, or improves performance in connection with, any cognitive trait.

This work is descriptive and exploratory. Novelty relative to existing research has not been established.
