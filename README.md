# gt-sim

### Computational Game Theory Laboratory

**Construct the game. Introduce the players. Understand what emerges.**

`gt-sim` is a Rust-based computational game theory laboratory designed for constructing, analyzing, simulating, and visualizing strategic interactions.

The project brings together mathematical game theory, numerical computation, algorithmic analysis, and computational experimentation in one extensible environment.

Its objective is to provide a structured environment in which strategic systems can be represented mathematically, investigated computationally, and explored through interactive experimentation.

## Project Objectives

The long-term objective is to support a broad range of game-theoretic and multi-agent systems, including:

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

Each domain will be developed around its appropriate mathematical representation rather than forced into a single generic game structure.

## Architecture

The repository is organized as a Rust workspace containing three principal packages.

| Package | Responsibility |
|---|---|
| `gt-core` | Mathematical foundations, game representations, agents, strategic analysis, solvers, and simulation |
| `gt-cli` | Command-line interface for constructing and executing computational experiments |
| `gt-gui` | Native desktop interface for interactive game construction, analysis, and visualization |

The core library remains independent of the user interface. Both the CLI and GUI consume the same computational engine.

This separation is intended to preserve modularity, testability, and long-term extensibility.

## Development Roadmap

### Stage 1 — Workspace Foundation

- Cargo workspace configuration
- Package manifests
- Rust toolchain configuration
- Repository configuration
- Initial documentation

### Stage 2 — Mathematical Core

- Structured mathematical errors
- Strongly typed identifiers
- Scalar numerical utilities
- Dense numerical vectors
- Dense row-major matrices
- Probability distributions
- Payoff representations

### Stage 3 — Game Representation

- Player and action models
- Strategy profiles
- Normal-form game representation
- Payoff structures
- Game validation
- Asymmetric action spaces

### Stage 4 — Strategic Analysis

- Pure-strategy analysis
- Best-response computation
- Dominant and dominated strategies
- Nash equilibrium analysis
- Mixed-strategy foundations
- Solution verification

### Stage 5 — Agents and Simulation

- Agent abstractions
- Strategy and policy models
- Multi-agent interactions
- Repeated-game execution
- Simulation configuration
- Reproducible randomization

### Stage 6 — Experiments and Statistics

- Experiment configuration
- Outcome collection
- Statistical summaries
- Comparative analysis
- Exportable experiment results

### Stage 7 — Interfaces

- Command-line workflows
- Native desktop application
- Interactive game construction
- Strategy and payoff visualization
- Simulation controls

### Stage 8 — Testing and Documentation

- Mathematical correctness tests
- Property-based testing
- Integration testing
- Performance benchmarks
- API documentation
- User documentation

The roadmap describes intended functionality. Components are considered implemented only when their code, validation, and tests are in place.

## Technology

- Rust stable
- Cargo workspace
- Serde for serialization
- Thiserror for structured error handling
- Numerical computing libraries
- Native Rust desktop interface planned
- Statistical and parallel computation planned

Dependencies are introduced incrementally as corresponding components are implemented.

## Development

Run the complete workspace test suite:

```bash
cargo test --workspace
```

Check compilation:

```bash
cargo check --workspace
```

Format the codebase:

```bash
cargo fmt --all
```

Run Clippy:

```bash
cargo clippy --workspace --all-targets
```

## Design Principles

1. **Mathematical correctness:** Mathematical validity takes priority over interface convenience.
2. **Structural fidelity:** Game representations must reflect their actual mathematical structures.
3. **Modularity:** The computational engine must remain independent of the GUI and CLI.
4. **Numerical transparency:** Assumptions, tolerances, limitations, and approximation methods must be explicit.
5. **Reproducibility:** Computational experiments must preserve their configurations and random seeds.
6. **Solver accountability:** Exact solutions, approximations, incomplete results, and unsupported cases must be distinguished.
7. **Verification:** Tests must evaluate mathematical behavior, not merely successful compilation.
8. **Extensibility:** New game classes, algorithms, agents, and analytical methods should integrate without requiring fundamental architectural changes.

## License

MIT License. See `LICENSE` for details.