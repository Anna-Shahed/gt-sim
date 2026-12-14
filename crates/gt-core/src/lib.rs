#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! # gt-core
//!
//! The mathematical and computational foundation of gt-sim.
//!
//! This library provides reusable mathematical structures, foundational
//! identifiers, numerical utilities, and error handling.
//!
//! It is deliberately independent of the graphical interface and CLI.

/// Error types used throughout the core library.
pub mod error;

/// Foundational identifiers used by game-theoretic structures.
pub mod ids;

/// Mathematical structures and numerical utilities.
pub mod math;

pub use error::MathError;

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
