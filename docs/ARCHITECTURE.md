# gt-sim Architecture

## 1. Architectural objective

The architecture of `gt-sim` separates mathematical representations, strategic behavior, computational algorithms and user interfaces.

The central design requirement is that the game-theoretic engine remains independent of presentation layers.

## 2. Workspace organization

### gt-core

The mathematical and computational engine.

Responsibilities:

- Numerical infrastructure
- Game representations
- Players and actions
- Strategies and strategy profiles
- Agents and policies
- Equilibrium algorithms
- Learning algorithms
- Evolutionary dynamics
- Simulation
- Experiment management
- Statistical analysis

### gt-cli

The command-line interface.

Responsibilities:

- Game creation and inspection
- Solver execution
- Experiment execution
- Results export
- Configuration management

### gt-gui

The native desktop application.

Responsibilities:

- Game construction
- Interactive strategic analysis
- Agent configuration
- Experiment management
- Visualization
- Educational explanations

## 3. Mathematical infrastructure

The initial mathematical layer provides:

- `Vector`: dense one-dimensional numerical structure.
- `Matrix`: dense row-major two-dimensional numerical structure.
- `ProbabilityDistribution`: normalized probability representation.
- `Payoff`: finite numerical utility representation.
- `MathError`: structured mathematical error handling.

These types are intended to be reusable across different game classes.

## 4. Numerical conventions

The initial engine uses `f64` for numerical calculations.

Numerical comparisons use a default absolute tolerance of `1e-9`.

Probability distributions must be non-negative and sum to one within their configured tolerance.

NaN and infinite values are rejected by validated constructors.

## 5. Game representation principle

The engine will not force all game classes into payoff matrices.

Different mathematical structures require different representations.

Examples:

- Finite normal-form games use action sets and payoff functions.
- Extensive-form games use trees, information sets and terminal outcomes.
- Bayesian games use types, beliefs and type-dependent utilities.
- Cooperative games use coalitions and characteristic functions.
- Stochastic games require state transitions and reward structures.

## 6. Validation and serialization

Constructors validate the numerical values supplied through normal application APIs.

Deserialized data must also be validated before it is trusted. In particular, derived Serde deserialization does not automatically enforce the invariants checked by these constructors.

Future serialization interfaces must therefore perform explicit validation when loading external game or experiment files.

## 7. Future solver architecture

Solver implementations will be separated from game representations.

Every solver should document:

- Supported game classes
- Mathematical assumptions
- Input requirements
- Output guarantees
- Numerical tolerances
- Convergence conditions
- Computational complexity where known
- Failure and unsupported-case behavior

## 8. Development philosophy

The project will be developed incrementally.

An interface is not considered an implemented algorithm. A solver is not considered complete until its mathematical behavior has been tested against known examples and documented assumptions.
