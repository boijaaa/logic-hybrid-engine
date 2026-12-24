# Logic Hybrid Engine

**A dual-layer architecture for structural abstraction, provenance preservation, and intervention selection.**

An exploratory research implementation in Rust and Haskell. The motivating question is whether structural information can be retained and used to select an intervention without first explicitly describing the intended convergence point.

## Architecture

```mermaid
flowchart LR
    A[Input and source records] --> R[Rust: parse and validate]
    R --> H[Haskell: pure structural transformation]
    R --> P[Provenance sidecar]
    H --> V[Rust: validate output and references]
    P --> V
    V --> O[Attributed result, conditional proposal, or deferred result]
```

The Haskell layer operates on typed, abstract representations; the Rust layer manages I/O, source attribution, and result checks. An opaque reference can retain provenance without exposing the source text or holder identity to the abstraction layer. "Ownership" here means attribution of a claim or observation, not memory ownership in the Rust language. No claim is made that these languages literally implement consciousness or human unconscious cognition.

## Implementations

| Module | Version | Function |
|---|---|---|
| `lexical` | 2.0 | Lexical graph and frequency comparison |
| `provenance` | 2.1 | Structural projection, deferred conjunction, and source attribution |
| `composition` | 2.2 | Bounded transitive composition with proof references |
| `analogy` | 2.3 | Typed partial graph mapping, relation transfer, and latent-variable proposals |
| `selection` | 2.4 | Train-only feature weights; held-out intervention ranking |
| `prospective` | 2.5 | Frozen prediction manifest and separate scoring |

The public repository includes artificial demonstration fixtures only. The earlier observations and scores are reported separately in [EXPERIMENTS.md](docs/EXPERIMENTS.md). The original participant data, story, raw model outputs, and participant-specific learned weights are not distributed.

## Run

On Linux or Windows Subsystem for Linux, install GHC, Rust and Python 3. No API key or external model service is needed for the synthetic demonstrations.

```bash
sudo apt-get update
sudo apt-get install -y ghc rustc python3

# Pure Python reference checks
bash scripts/test_reference.sh

# Compile the Rust and Haskell executables and compare outputs
bash scripts/run_native.sh
```

Each module keeps its own source, inputs and generated reports. Reference tests are included for all six modules. Native compilation on the sanitized fixtures is verified by GitHub Actions: on Ubuntu, all six modules compile with GHC and rustc, and their outputs match the Python reference or the frozen predictions.

## Scientific scope

- The attribution and composition tests are engineered demonstrations of explicit rules, not empirical evidence about cognition.
- Analogy outputs are hypotheses, not guaranteed factual conclusions.
- The ranking experiments use manually assigned features and constrained candidate sets. The prospective test did **not** demonstrate an advantage over a simple layer-switch baseline.
- The original question about the functional role of non-explicit structural representation remains open.
- This is an exploratory technical research repository, not a cognitive diagnosis, model-internal measurement, or claim of a novel general-intelligence architecture.

See [EXPERIMENTS.md](docs/EXPERIMENTS.md) for aggregate observations and limitations.

## License

[MIT](LICENSE)
