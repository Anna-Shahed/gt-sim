use thiserror::Error;

use crate::error::MathError;

/// Errors produced when constructing or evaluating a normal-form game.
#[derive(Debug, Error, PartialEq)]
pub enum GameError {
    /// A game, player, or action name was empty.
    #[error("{kind} name cannot be empty")]
    EmptyName {
        /// Type of entity with the invalid name.
        kind: &'static str,
    },

    /// A game must contain at least one player.
    #[error("a game must contain at least one player")]
    NoPlayers,

    /// Each player must have a corresponding action set.
    #[error(
        "expected {expected} action sets, received {actual}"
    )]
    PlayerActionSetCountMismatch {
        expected: usize,
        actual: usize,
    },

    /// A player must have at least one available action.
    #[error("player {player_index} has no available actions")]
    PlayerHasNoActions {
        player_index: usize,
    },

    /// Player identifiers must be unique.
    #[error("duplicate player identifier: {id}")]
    DuplicatePlayerId {
        id: u32,
    },

    /// Action identifiers must be unique within a game.
    #[error("duplicate action identifier: {id}")]
    DuplicateActionId {
        id: u32,
    },

    /// An action profile must contain one action per player.
    #[error(
        "invalid profile length: expected {expected}, received {actual}"
    )]
    InvalidProfileLength {
        expected: usize,
        actual: usize,
    },

    /// An action does not belong to the specified player's action set.
    #[error(
        "action {action_id} is not available to player {player_index}"
    )]
    InvalidProfileAction {
        player_index: usize,
        action_id: u32,
    },

    /// A payoff vector must contain one payoff per player.
    #[error(
        "invalid payoff count: expected {expected}, received {actual}"
    )]
    PayoffCountMismatch {
        expected: usize,
        actual: usize,
    },

    /// The same action profile was inserted more than once.
    #[error("duplicate action profile")]
    DuplicateProfile,

    /// The payoff table must define every possible action profile.
    #[error(
        "incomplete payoff table: expected {expected} profiles, received {actual}"
    )]
    IncompletePayoffTable {
        expected: usize,
        actual: usize,
    },

    /// The number of possible profiles exceeded the platform's capacity.
    #[error("number of action profiles overflowed")]
    ProfileCountOverflow,

    /// No payoff entry exists for the requested profile.
    #[error("payoff entry not found for the requested profile")]
    ProfileNotFound,

    /// A probability distribution was invalid.
    #[error(transparent)]
    Math(#[from] MathError),
}
