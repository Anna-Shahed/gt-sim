# gt-sim

### Computational Game Theory Laboratory

**Construct the game. Introduce the players. Understand what emerges.**

`gt-sim` is a Rust-based computational game theory laboratory designed for constructing, analyzing, simulating and visualizing strategic interactions.

The project combines mathematical game theory, numerical computation and computational experimentation in one extensible environment.

## Project objectives

The long-term objective is to provide an environment for exploring:

- Classical non-cooperative game theory
- Repeated and dynamic games
- Extensive-form games
- Bayesian game theory
- Cooperative game theory
- Mechanism design
- Auction theory
- Evolutionary game theory
- Learning in games
- Behavioral game theory
- Network and congestion games
- Matching and allocation theory
- Voting and social choice
- Multi-agent computational systems

## Architecture

The repository is organized as a Rust workspace.

| Package | Responsibility |
|---|---|
| `gt-core` | Mathematical models, game representations, agents, solvers and simulation |
| `gt-cli` | Command-line interface |
| `gt-gui` | Native desktop application |

The core library is independent of the user interface. The CLI and GUI consume the same mathematical engine.

## Current development stage

**Stage 1 — Workspace**
- Cargo workspace configuration
- Package manifests
- Rust toolchain configuration
- Repository configuration

**Stage 2 — Mathematical core**
- Structured mathematical errors
- Strongly typed identifiers
- Scalar numerical utilities
- Dense numerical vectors
- Dense row-major matrices
- Probability distributions
- Payoff representations

## Technology

- Rust stable
- Cargo workspace
- Serde
- Thiserror
- Native Rust desktop interface planned
- Numerical and statistical computing planned

Dependencies are introduced incrementally as the corresponding components are implemented.

## Development

Run the complete workspace tests:

```bash
cargo test --workspace
```

Check compilation:

```bash
cargo check --workspace
```

Run formatting:

```bash
cargo fmt --all
```

Run Clippy:

```bash
cargo clippy --workspace --all-targets
```

## Design principles

1. Mathematical correctness takes priority over interface convenience.
2. Game representations must reflect their actual mathematical structures.
3. The mathematical engine must remain independent of the GUI.
4. Numerical assumptions and limitations must be explicit.
5. Experiments should be reproducible.
6. Solvers must distinguish exact solutions from approximations.
7. Tests must verify mathematical behavior, not merely successful compilation.

## License

MIT License. See `LICENSE` for details.
