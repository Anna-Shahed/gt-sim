#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! # gt-core
//!
//! The mathematical and computational foundation of gt-sim.
//!
//! This library contains reusable mathematical structures, game-theoretic
//! domain models, strategic representations, and game evaluation logic.
//!
//! It is independent of the graphical interface and command-line interface.

/// Available actions and action definitions.
pub mod actions;

/// Error types used throughout the core library.
pub mod error;

/// Game representations and evaluation.
pub mod games;

/// Foundational identifiers.
pub mod ids;

/// Mathematical structures and numerical utilities.
pub mod math;

/// Player definitions.
pub mod players;

/// Strategic representations.
pub mod strategies;

pub use actions::Action;
pub use error::MathError;

pub use games::normal_form::{
    ActionProfile,
    GameError,
    NormalFormGame,
    PayoffEntry,
};

pub use ids::{
    ActionId,
    GameId,
    PlayerId,
    StrategyId,
};

pub use math::{
    Matrix,
    Payoff,
    ProbabilityDistribution,
    Vector,
};

pub use players::Player;

pub use strategies::{
    MixedStrategy,
    PureStrategy,
};
