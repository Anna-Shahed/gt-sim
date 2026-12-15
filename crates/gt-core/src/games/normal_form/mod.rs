/// Errors produced by normal-form games.
pub mod error;

/// Normal-form game definitions.
pub mod game;

/// Payoff table structures.
pub mod payoff_table;

/// Action profile structures.
pub mod profile;

pub use error::GameError;
pub use game::NormalFormGame;
pub use payoff_table::PayoffEntry;
pub use profile::ActionProfile;
